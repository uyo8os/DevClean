use crate::{
    database::{self, Settings},
    platform,
    providers::{self, Scope},
    scanner::{self, CANCEL, Control, IDLE, PAUSED, RUNNING, Summary},
};
use rusqlite::Connection;
use serde::Serialize;
use std::sync::{Arc, Mutex, atomic::Ordering::SeqCst};
use tauri::State;
pub struct App {
    db: Mutex<Connection>,
    results: Mutex<Option<(i64, Connection)>>,
    ctl: Control,
    portable: bool,
}
impl App {
    pub fn new(db: Connection, portable: bool) -> Self {
        Self {
            db: Mutex::new(db),
            results: Mutex::default(),
            ctl: Control::default(),
            portable,
        }
    }
    fn run(&self, scope: Scope, path: Option<String>) -> Result<Summary, String> {
        let roots = providers::detect(scope, path)?;
        let (id, threads) = {
            let c = self.db.lock().unwrap();
            let prefs = database::settings(&c).map_err(|e| e.to_string())?;
            c.execute(
                "INSERT INTO scan_tasks(scope,status) VALUES(?,'running')",
                [format!("{scope:?}")],
            )
            .map_err(|_| "无法创建扫描记录")?;
            (c.last_insert_rowid(), prefs.threads)
        };
        let free = platform::disks()
            .into_iter()
            .find(|d| d.system)
            .map(|d| d.free);
        let result = scanner::run(id, scope, roots, threads, &self.ctl, free);
        let mut c = self.db.lock().unwrap();
        match result {
            Ok((s, db)) => {
                database::finish(&mut c, id, "done", Some(&s)).map_err(|e| e.to_string())?;
                *self.results.lock().unwrap() = Some((id, db));
                Ok(s)
            }
            Err(e) => {
                database::finish(
                    &mut c,
                    id,
                    if self.ctl.flag.load(SeqCst) == CANCEL {
                        "cancelled"
                    } else {
                        "failed"
                    },
                    None,
                )
                .map_err(|e| e.to_string())?;
                Err(e)
            }
        }
    }
}
type Shared<'a> = State<'a, Arc<App>>;
#[derive(Serialize)]
pub struct Overview {
    settings: Settings,
    disks: Vec<platform::Disk>,
    history: Vec<Summary>,
    portable: bool,
}
#[tauri::command]
pub async fn overview(state: Shared<'_>) -> Result<Overview, String> {
    let app = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let disks = platform::disks();
        let c = app.db.lock().unwrap();
        Ok(Overview {
            disks,
            settings: database::settings(&c).map_err(|e| e.to_string())?,
            history: database::history(&c).map_err(|e| e.to_string())?,
            portable: app.portable,
        })
    })
    .await
    .map_err(|_| "磁盘查询失败")?
}
#[tauri::command]
pub fn save_settings(state: Shared<'_>, settings: Settings) -> Result<(), String> {
    database::save(&state.db.lock().unwrap(), &settings).map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn clear_history(state: Shared<'_>) -> Result<(), String> {
    let app = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let db = app.db.lock().unwrap();
        if app.ctl.flag.load(SeqCst) != IDLE {
            return Err("请等待扫描结束".into());
        }
        db.execute("DELETE FROM scan_tasks", [])
            .map_err(|_| "无法清空历史")?;
        *app.results.lock().unwrap() = None;
        Ok(())
    })
    .await
    .map_err(|_| "清空记录失败")?
}
#[tauri::command]
pub async fn scan(
    state: Shared<'_>,
    scope: Scope,
    path: Option<String>,
) -> Result<Summary, String> {
    let app = state.inner().clone();
    app.ctl
        .flag
        .compare_exchange(IDLE, RUNNING, SeqCst, SeqCst)
        .map_err(|_| "已有扫描正在运行")?;
    *app.ctl.progress.lock().unwrap() = Default::default();
    let task = tokio::task::spawn_blocking(move || app.run(scope, path)).await;
    state.ctl.flag.store(IDLE, SeqCst);
    task.map_err(|_| "扫描线程异常退出")?
}
#[tauri::command]
pub fn control(state: Shared<'_>, action: String) -> Result<(), String> {
    transition(&state.ctl, &action)
}

fn transition(ctl: &Control, action: &str) -> Result<(), String> {
    let mut current = ctl.flag.load(SeqCst);
    loop {
        let next = match (current, action) {
            (RUNNING, "pause") => PAUSED,
            (PAUSED, "resume") => RUNNING,
            (RUNNING | PAUSED, "cancel") => CANCEL,
            _ => return Err("任务状态已变化".into()),
        };
        match ctl.flag.compare_exchange(current, next, SeqCst, SeqCst) {
            Ok(_) => return Ok(()),
            Err(actual) => current = actual,
        }
    }
}

#[tauri::command]
pub fn progress(state: Shared<'_>) -> scanner::Progress {
    state.ctl.progress.lock().unwrap().clone()
}
#[tauri::command]
pub async fn page(
    state: Shared<'_>,
    id: i64,
    category: Option<String>,
    before: i64,
    offset: u32,
) -> Result<database::Page, String> {
    let app = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let guard = app.results.lock().unwrap();
        let (_, db) = guard
            .as_ref()
            .filter(|v| v.0 == id)
            .ok_or("请重新扫描以查看明细")?;
        database::page(db, category, before, offset).map_err(|e| e.to_string())
    })
    .await
    .map_err(|_| "查询失败")?
}
#[tauri::command]
pub async fn reveal(state: Shared<'_>, id: i64, row: i64) -> Result<(), String> {
    let app = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let path: String = {
            let guard = app.results.lock().unwrap();
            let (_, db) = guard.as_ref().filter(|v| v.0 == id).ok_or("结果已过期")?;
            db.query_row("SELECT path FROM files WHERE id=?", [row], |r| r.get(0))
                .map_err(|_| "找不到该记录")?
        };
        if !platform::safe(std::path::Path::new(&path)) {
            return Err("文件已移动或不可访问".into());
        }
        use windows::{
            Win32::{System::Com::*, UI::Shell::*},
            core::HSTRING,
        };
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(|_| "资源管理器不可用")?;
            let pidl = ILCreateFromPathW(&HSTRING::from(path));
            let ok = !pidl.is_null() && SHOpenFolderAndSelectItems(pidl, None, 0).is_ok();
            ILFree(Some(pidl));
            CoUninitialize();
            if ok {
                Ok(())
            } else {
                Err("无法在资源管理器定位文件，请复制路径".into())
            }
        }
    })
    .await
    .map_err(|_| "打开目录失败")?
}
#[cfg(test)]
mod integration {
    use super::*;
    use std::{env, fs, process::Command};
    #[test]
    fn scan_control_transitions() {
        let ctl = Control::default();
        assert!(transition(&ctl, "cancel").is_err());
        ctl.flag.store(RUNNING, SeqCst);
        assert!(transition(&ctl, "resume").is_err());
        transition(&ctl, "pause").unwrap();
        assert_eq!(ctl.flag.load(SeqCst), PAUSED);
        assert!(transition(&ctl, "pause").is_err());
        transition(&ctl, "resume").unwrap();
        assert_eq!(ctl.flag.load(SeqCst), RUNNING);
        transition(&ctl, "cancel").unwrap();
        assert!(transition(&ctl, "resume").is_err());
        assert_eq!(ctl.flag.load(SeqCst), CANCEL);
    }

    #[test]
    fn cancel_preserves_last_complete_scan() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().to_str().unwrap().to_owned();
        fs::write(tmp.path().join("sample"), b"123").unwrap();
        let mut db = Connection::open_in_memory().unwrap();
        database::init(&mut db).unwrap();
        let app = App::new(db, false);
        let first = app.run(Scope::Folder, Some(folder.clone())).unwrap();
        app.ctl.flag.store(PAUSED, SeqCst);
        std::thread::scope(|scope| {
            let scan = scope.spawn(|| app.run(Scope::Folder, Some(folder)));
            let start = std::time::Instant::now();
            let started = loop {
                let running = app
                    .db
                    .lock()
                    .unwrap()
                    .query_row(
                        "SELECT count(*) FROM scan_tasks WHERE status='running'",
                        [],
                        |r| r.get::<_, i64>(0),
                    )
                    .unwrap();
                if running == 1 {
                    break true;
                }
                if start.elapsed().as_secs() > 5 {
                    break false;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            };
            transition(&app.ctl, "cancel").unwrap();
            assert!(started);
            assert_eq!(scan.join().unwrap().err().as_deref(), Some("已取消扫描"));
        });
        let db = app.db.lock().unwrap();
        assert_eq!(database::history(&db).unwrap().len(), 1);
        assert_eq!(
            db.query_row(
                "SELECT status FROM scan_tasks ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "cancelled"
        );
        let cache = app.results.lock().unwrap();
        let (id, entries) = cache.as_ref().unwrap();
        assert_eq!(*id, first.id);
        assert_eq!(database::page(entries, None, i64::MAX, 0).unwrap().count, 1);
    }
    #[test]
    fn sandbox_providers() {
        let root = tempfile::tempdir().unwrap();
        for folder in [
            "Codex 测试/sessions",
            "Codex 测试/archived_sessions",
            ".cargo/registry",
            "npm-cache",
            "Composer",
            "go",
            "custom build",
        ] {
            let p = root.path().join(folder);
            fs::create_dir_all(&p).unwrap();
            fs::write(p.join("sample.jsonl"), b"1234").unwrap();
        }
        fs::write(
            root.path().join("go/env"),
            format!("GOCACHE={}\n", root.path().join("custom build").display()),
        )
        .unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "commands::integration::provider_child",
                "--ignored",
            ])
            .env_clear()
            .env("SystemRoot", env::var_os("SystemRoot").unwrap())
            .env("DEVCLEAN_FIXTURE", root.path())
            .env("TEMP", root.path())
            .env("LOCALAPPDATA", root.path())
            .env("APPDATA", root.path())
            .env("USERPROFILE", root.path())
            .env("CODEX_HOME", root.path().join("Codex 测试"))
            .status()
            .unwrap();
        assert!(status.success());
    }
    #[test]
    #[ignore = "only called in an isolated child process"]
    fn provider_child() {
        if env::var_os("DEVCLEAN_FIXTURE").is_none() {
            return;
        }
        let mut db = Connection::open_in_memory().unwrap();
        database::init(&mut db).unwrap();
        let app = App::new(db, false);
        let summary = app.run(Scope::All, None).unwrap();
        assert_eq!(summary.count, 6);
        assert_eq!(summary.bytes, 24);
        assert_eq!(summary.groups.iter().map(|g| g.sessions).sum::<i64>(), 2);
        assert_eq!(
            database::history(&app.db.lock().unwrap()).unwrap()[0].bytes,
            24
        );
        let guard = app.results.lock().unwrap();
        let db = &guard.as_ref().unwrap().1;
        assert_eq!(
            database::page(db, Some("Codex · 归档会话".into()), i64::MAX, 0)
                .unwrap()
                .count,
            1
        );
        assert_eq!(database::page(db, None, 0, 0).unwrap().count, 0);
    }
}

use crate::{
    database, platform,
    providers::{Root, Scope, category},
};
use rayon::prelude::*;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicU8, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const IDLE: u8 = 0;
pub const RUNNING: u8 = 1;
pub const PAUSED: u8 = 2;
pub const CANCEL: u8 = 3;
#[derive(Default)]
pub struct Control {
    pub flag: AtomicU8,
    pub progress: Mutex<Progress>,
}
impl Control {
    pub fn check(&self) -> Result<(), String> {
        while self.flag.load(Ordering::Acquire) == PAUSED {
            std::thread::sleep(Duration::from_millis(60))
        }
        if self.flag.load(Ordering::Acquire) == CANCEL {
            Err("已取消扫描".into())
        } else {
            Ok(())
        }
    }
}
#[derive(Default, Clone, Serialize)]
pub struct Progress {
    pub count: i64,
    pub bytes: i64,
    pub skipped: i64,
    pub duplicates: i64,
    pub current: String,
}
#[derive(Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    pub count: i64,
    pub bytes: i64,
    pub allocated: Option<i64>,
    pub sessions: i64,
}
#[derive(Serialize, Deserialize)]
pub struct Directory {
    pub path: String,
    pub bytes: i64,
}
#[derive(Serialize, Deserialize)]
pub struct Summary {
    pub id: i64,
    pub scope: Scope,
    pub created: i64,
    pub elapsed: i64,
    pub count: i64,
    pub bytes: i64,
    pub allocated: Option<i64>,
    pub skipped: i64,
    pub duplicates: i64,
    pub groups: Vec<Group>,
    pub roots: Vec<Directory>,
    pub free: Option<u64>,
}

struct Walker<'a> {
    db: Connection,
    control: &'a Control,
    pool: rayon::ThreadPool,
    stats: Progress,
    updated: Instant,
    batch: Vec<PathBuf>,
}
impl Walker<'_> {
    fn publish(&mut self, p: &Path) {
        if self.updated.elapsed() >= Duration::from_millis(150) {
            self.stats.current = p.to_string_lossy().into_owned();
            *self.control.progress.lock().unwrap() = self.stats.clone();
            self.updated = Instant::now();
        }
    }
    fn flush(&mut self, root: &Root) -> database::Result<()> {
        let entries = self.pool.install(|| {
            self.batch
                .par_iter()
                .map(|p| platform::inspect(p))
                .collect::<Vec<_>>()
        });
        let tx = self.db.transaction()?;
        {
            let mut q=tx.prepare_cached("INSERT INTO files(identity,path,category,size,allocated,modified) VALUES(?,?,?,?,?,?) ON CONFLICT(identity) DO NOTHING")?;
            for (path, entry) in self.batch.drain(..).zip(entries) {
                let Ok(e) = entry else {
                    self.stats.skipped += 1;
                    continue;
                };
                if q.execute(params![
                    e.id.as_slice(),
                    path.to_string_lossy(),
                    category(root, &path),
                    e.size as i64,
                    e.allocated.map(|n| n as i64),
                    e.modified
                ])? == 0
                {
                    self.stats.duplicates += 1;
                    continue;
                }
                self.stats.count += 1;
                self.stats.bytes += e.size as i64;
            }
        }
        tx.commit()?;
        Ok(())
    }
    fn walk(&mut self, root: &Root) -> Result<(), String> {
        self.control.check()?;
        if !platform::safe(&root.path) {
            self.stats.skipped += 1;
            return Ok(());
        }
        let Ok(dir) = root.path.read_dir() else {
            self.stats.skipped += 1;
            return Ok(());
        };
        let mut stack = vec![dir];
        while let Some(iter) = stack.last_mut() {
            self.control.check()?;
            let Some(item) = iter.next() else {
                stack.pop();
                continue;
            };
            let Ok(item) = item else {
                self.stats.skipped += 1;
                continue;
            };
            let Ok(m) = item.metadata() else {
                self.stats.skipped += 1;
                continue;
            };
            if !platform::allowed(&m) {
                self.stats.skipped += 1;
                continue;
            }
            let p = item.path();
            self.publish(p.parent().unwrap_or(&root.path));
            if m.is_dir() {
                if stack.len() < 512
                    && let Ok(d) = p.read_dir()
                {
                    stack.push(d)
                } else {
                    self.stats.skipped += 1
                }
            } else if m.is_file() {
                self.batch.push(p);
                if self.batch.len() == 256 {
                    self.flush(root).map_err(|e| e.to_string())?
                }
            }
        }
        self.flush(root).map_err(|e| e.to_string())
    }
}
fn groups(db: &Connection) -> database::Result<Vec<Group>> {
    let mut q=db.prepare("SELECT category,count(*),sum(size),CASE WHEN count(allocated)=count(*) THEN sum(allocated) END,sum(CASE WHEN category IN ('Codex · 历史会话','Codex · 归档会话') AND path LIKE '%.jsonl' THEN 1 ELSE 0 END) FROM files GROUP BY category ORDER BY sum(size) DESC")?;
    Ok(q.query_map([], |r| {
        Ok(Group {
            name: r.get(0)?,
            count: r.get(1)?,
            bytes: r.get(2)?,
            allocated: r.get(3)?,
            sessions: r.get(4)?,
        })
    })?
    .collect::<rusqlite::Result<_>>()?)
}
pub fn run(
    id: i64,
    scope: Scope,
    roots: Vec<Root>,
    threads: usize,
    control: &Control,
    free: Option<u64>,
) -> Result<(Summary, Connection), String> {
    let start = Instant::now();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads.clamp(1, 8))
        .build()
        .map_err(|_| "无法启动扫描线程")?;
    let mut w = Walker {
        db: database::spool().map_err(|e| e.to_string())?,
        pool,
        control,
        stats: Progress::default(),
        updated: start,
        batch: Vec::with_capacity(256),
    };
    let mut dirs = vec![];
    for root in &roots {
        let old = w.stats.bytes;
        w.walk(root)?;
        dirs.push(Directory {
            path: root.path.to_string_lossy().into_owned(),
            bytes: w.stats.bytes - old,
        });
    }
    dirs.sort_by_key(|d| std::cmp::Reverse(d.bytes));
    let groups = groups(&w.db).map_err(|e| e.to_string())?;
    control.check()?;
    let allocated = groups.iter().map(|g| g.allocated).sum();
    let s = Summary {
        id,
        scope,
        created: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64,
        elapsed: start.elapsed().as_millis() as i64,
        count: w.stats.count,
        bytes: w.stats.bytes,
        allocated,
        skipped: w.stats.skipped,
        duplicates: w.stats.duplicates,
        groups,
        roots: dirs,
        free,
    };
    tracing::info!(files = s.count, elapsed_ms = s.elapsed, "scan completed");
    Ok((s, w.db))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn unicode_long_path_hardlink_and_paging() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp
            .path()
            .join("中文 空格".repeat(33))
            .join("子".repeat(120));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("abc");
        fs::write(&p, b"abc").unwrap();
        fs::hard_link(&p, dir.join("link")).unwrap();
        for i in 0..260 {
            fs::write(dir.join(i.to_string()), b"a").unwrap()
        }
        let locked = dir.join("locked");
        fs::write(&locked, b"test").unwrap();
        use std::os::windows::fs::OpenOptionsExt;
        let _guard = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&locked)
            .unwrap();
        let mut perms = p.metadata().unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&p, perms).unwrap();
        let link = std::os::windows::fs::symlink_dir(&dir, tmp.path().join("cycle")).is_ok();
        let roots =
            crate::providers::detect(Scope::Folder, Some(tmp.path().to_str().unwrap().into()))
                .unwrap();
        let (s, db) = run(1, Scope::Folder, roots, 2, &Control::default(), None).unwrap();
        assert_eq!(s.duplicates, 1);
        assert!(s.bytes == 263 || s.bytes == 267);
        assert!(s.skipped >= i64::from(link));
        assert_eq!(
            database::page(&db, None, i64::MAX, 0).unwrap().rows.len(),
            100
        );
        assert_eq!(
            database::page(&db, None, i64::MAX, 200).unwrap().rows.len() as i64,
            s.count - 200
        );
        assert!(p.exists());
    }
    #[test]
    fn cancel_paused() {
        let c = Control::default();
        c.flag.store(PAUSED, Ordering::Release);
        std::thread::scope(|s| {
            let job = s.spawn(|| c.check());
            std::thread::sleep(Duration::from_millis(70));
            c.flag.store(CANCEL, Ordering::Release);
            assert!(job.join().unwrap().is_err());
        });
    }
}
#[cfg(test)]
mod benchmark {
    use super::*;
    #[test]
    #[ignore = "isolated benchmark"]
    fn ten_thousand_files() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..10000 {
            std::fs::write(dir.path().join(i.to_string()), [0; 128]).unwrap()
        }
        let roots = vec![Root {
            path: dir.path().into(),
            codex: false,
            label: "bench".into(),
        }];
        let (s, _) = run(1, Scope::Folder, roots, 2, &Control::default(), None).unwrap();
        assert_eq!(s.count, 10000);
        println!(
            "files={} elapsed_ms={} files_per_second={} ipc=0",
            s.count,
            s.elapsed,
            1000 * s.count / s.elapsed.max(1)
        );
    }
}

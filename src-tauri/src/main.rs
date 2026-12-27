#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod commands;
mod database;
mod platform;
mod providers;
mod scanner;

use std::path::PathBuf;
use tauri::Manager;
use tauri_plugin_window_state::{Builder, StateFlags};
use windows::{
    Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW},
    core::HSTRING,
};
fn alert(msg: &str) {
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(msg),
            &HSTRING::from("DevClean"),
            MB_ICONERROR,
        );
    }
}
fn main() {
    if tauri::webview_version().is_err() {
        alert(
            "缺少 Microsoft Edge WebView2。请从 https://developer.microsoft.com/microsoft-edge/webview2/ 安装 Evergreen Runtime x64 后重新启动。",
        );
        return;
    }
    let local = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .filter(|p| p.join("portable.flag").is_file())
        .map(|p| p.join("DevCleanData"));

    let mut app = tauri::Builder::default();
    if let Some(ref dir) = local {
        if std::fs::create_dir_all(dir).is_err() {
            alert("便携版目录不可写，请解压到可写目录。");
            return;
        }
        app = app.plugin(
            Builder::default()
                .with_filename(dir.join("window.json").to_string_lossy().into_owned())
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        );
    } else {
        app = app.plugin(
            Builder::default()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        );
    }
    let result = app
        .setup(move |app| {
            let portable = local.is_some();
            let dir = local.unwrap_or(app.path().app_local_data_dir()?);
            std::fs::create_dir_all(&dir)?;
            let mut db = rusqlite::Connection::open(dir.join("devclean.db"))?;
            database::init(&mut db)?;
            app.manage(std::sync::Arc::new(commands::App::new(db, portable)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::overview,
            commands::save_settings,
            commands::scan,
            commands::control,
            commands::progress,
            commands::page,
            commands::reveal,
            commands::clear_history
        ])
        .run(tauri::generate_context!());
    if result.is_err() {
        alert("启动失败，请检查应用数据目录权限、数据库版本和 WebView2 环境。")
    }
}

//! Tauri 桌面模式：单实例锁 → 进程内启动 axum 回环服务（端口 0）→ 窗口加载本地 URL。
//! 退出/关窗/信号时回收 HTTP 任务与所有工具进程组，不再有 Python sidecar 与端口握手协议。
use std::os::fd::AsRawFd;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ctf_toolkit_core::cli::{
    block_term_int, install_signal_handlers, signal_received, start_desktop_server,
};
use ctf_toolkit_core::http::Server;
use ctf_toolkit_core::paths::{find_root, Paths};
use ctf_toolkit_core::runner::{terminate_runs, Limits};
use ctf_toolkit_core::state::AppState;
use tauri::{WebviewUrl, WebviewWindowBuilder};

/// 单实例锁：flock 排它锁，拿到就返回 File（进程活着期间持有），拿不到返回 None。
/// 进程退出/崩溃时内核自动释放锁，不会有 PID 文件那种僵尸锁。
fn acquire_single_instance_lock() -> Option<std::fs::File> {
    let uid = unsafe { libc::getuid() };
    let path = std::env::temp_dir().join(format!("ctf-toolkit-{uid}.lock"));
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)
        .ok()?;
    let ret = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if ret != 0 {
        return None;
    }
    Some(file)
}

fn cleanup(slot: &Mutex<Option<Server>>, state: &Arc<AppState>) {
    block_term_int();
    let srv = {
        let mut g = slot.lock().unwrap_or_else(|e| e.into_inner());
        g.take()
    };
    if let Some(mut s) = srv {
        s.stop(Duration::from_millis(300));
    }
    terminate_runs(state, 2.0);
}

pub fn run() -> i32 {
    let _lock = match acquire_single_instance_lock() {
        Some(f) => f,
        None => {
            eprintln!("ctf-toolkit 已在运行（单实例锁）");
            return 0;
        }
    };

    let root = find_root();
    let paths = Paths::from_env(root);
    let state = match AppState::bootstrap(paths, Limits::default()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("错误: {}", e);
            return 1;
        }
    };
    let server = match start_desktop_server(&state) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("错误: {}", e);
            return 1;
        }
    };
    let port = server.port;
    state.set_port(port);
    install_signal_handlers();
    let url = format!("http://127.0.0.1:{}/", port);
    let server_slot = Arc::new(Mutex::new(Some(server)));

    let built = tauri::Builder::default()
        .setup(move |app| {
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                if signal_received() != 0 {
                    handle.exit(0);
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            });
            WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(url.parse().expect("后端 URL 合法")),
            )
            .title("CTF Toolkit")
            .inner_size(1440.0, 900.0)
            .min_inner_size(960.0, 600.0)
            .center()
            .build()?;
            Ok(())
        })
        .build(tauri::generate_context!());

    let app = match built {
        Ok(a) => a,
        Err(e) => {
            eprintln!("构建 Tauri 应用失败: {}", e);
            cleanup(&server_slot, &state);
            return 1;
        }
    };
    let slot_for_exit = server_slot.clone();
    let state_for_exit = state.clone();
    app.run(move |_app, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            cleanup(&slot_for_exit, &state_for_exit);
        }
    });
    // 若 Exit 事件未触发（异常路径），幂等兜底清理
    cleanup(&server_slot, &state);
    0
}

// CTF Toolkit 单二进制入口：
// - 无参数 → Tauri 桌面模式（进程内起 axum 回环服务，窗口直接加载）
// - 带服务 flags（--port/--no-browser/--host/--allow-remote）或子命令（new-challenge/test-challenge）→ 无 GUI 模式
mod desktop;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        std::process::exit(ctf_toolkit_core::cli::main(&args));
    }
    std::process::exit(desktop::run());
}

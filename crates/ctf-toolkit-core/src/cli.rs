//! 无 GUI 入口：服务模式（--port/--host/--no-browser/--allow-remote）与子命令分发。
use std::io::Write;
use std::net::TcpListener;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::challenge;
use crate::config::{app_get, cfg_tools};
use crate::http::Server;
use crate::paths::{find_root, Paths};
use crate::runner::{terminate_runs, Limits};
use crate::state::AppState;
use crate::util::parse_py_int;

static SIGNAL: AtomicI32 = AtomicI32::new(0);

extern "C" fn on_signal(sig: libc::c_int) {
    let _ = SIGNAL.compare_exchange(0, sig, Ordering::SeqCst, Ordering::SeqCst);
}

pub fn install_signal_handlers() {
    unsafe {
        libc::signal(
            libc::SIGTERM,
            on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t,
        );
        libc::signal(
            libc::SIGINT,
            on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t,
        );
    }
}

pub fn signal_received() -> i32 {
    SIGNAL.load(Ordering::SeqCst)
}

pub fn reset_signal() {
    SIGNAL.store(0, Ordering::SeqCst);
}

/// 清理期间屏蔽 SIGTERM/SIGINT：重复信号不能打断 terminate_runs 的宽限与兜底 KILL。
pub fn block_term_int() {
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTERM);
        libc::sigaddset(&mut set, libc::SIGINT);
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }
}

const SERVICE_USAGE: &str =
    "usage: ctf-toolkit [-h] [--port PORT] [--no-browser] [--host HOST] [--allow-remote]\n";
const SERVICE_HELP: &str = "usage: ctf-toolkit [-h] [--port PORT] [--no-browser] [--host HOST] [--allow-remote]\n\nCTF Toolkit 本地 Web 界面\n\noptions:\n  -h, --help            show this help message and exit\n  --port PORT           0 = 内核分配空闲端口（桌面壳用）\n  --no-browser\n  --host HOST           只允许回环地址；对外暴露需再加 --allow-remote\n  --allow-remote        允许绑定非回环地址（危险）\n\n子命令:\n  toolkit new-challenge <name> --cat pwn|web|crypto|misc|reverse [--dest DIR]\n  toolkit test-challenge <dir> [--timeout 300]\n";

struct ServiceArgs {
    port: Option<i64>,
    no_browser: bool,
    host: String,
    allow_remote: bool,
}

fn option_like(tok: &str) -> bool {
    if tok == "-" || !tok.starts_with('-') {
        return false;
    }
    let rest = &tok[1..];
    !rest
        .chars()
        .next()
        .map(|c| c.is_ascii_digit() || c == '.')
        .unwrap_or(false)
}

fn parse_service_args(args: &[String]) -> Result<ServiceArgs, i32> {
    let mut out = ServiceArgs {
        port: None,
        no_browser: false,
        host: "127.0.0.1".to_string(),
        allow_remote: false,
    };
    let mut extras: Vec<String> = Vec::new();
    let mut i = 0usize;
    let mut only_positional = false;
    let mut help = false;
    while i < args.len() {
        let tok = &args[i];
        if !only_positional && tok == "--" {
            only_positional = true;
            i += 1;
            continue;
        }
        if !only_positional && (tok == "-h" || tok == "--help") {
            help = true;
            break;
        }
        if !only_positional && tok == "--no-browser" {
            out.no_browser = true;
            i += 1;
            continue;
        }
        if !only_positional && tok == "--allow-remote" {
            out.allow_remote = true;
            i += 1;
            continue;
        }
        if !only_positional && (tok == "--port" || tok.starts_with("--port=")) {
            let val = if let Some(v) = tok.strip_prefix("--port=") {
                v.to_string()
            } else {
                if i + 1 >= args.len() || option_like(&args[i + 1]) {
                    eprintln!(
                        "{}ctf-toolkit: error: argument --port: expected one argument",
                        SERVICE_USAGE
                    );
                    return Err(2);
                }
                i += 1;
                args[i].clone()
            };
            match parse_py_int(&val) {
                Some(p) => out.port = Some(p),
                None => {
                    eprintln!(
                        "{}ctf-toolkit: error: argument --port: invalid int value: '{}'",
                        SERVICE_USAGE, val
                    );
                    return Err(2);
                }
            }
            i += 1;
            continue;
        }
        if !only_positional && (tok == "--host" || tok.starts_with("--host=")) {
            let val = if let Some(v) = tok.strip_prefix("--host=") {
                v.to_string()
            } else {
                if i + 1 >= args.len() || option_like(&args[i + 1]) {
                    eprintln!(
                        "{}ctf-toolkit: error: argument --host: expected one argument",
                        SERVICE_USAGE
                    );
                    return Err(2);
                }
                i += 1;
                args[i].clone()
            };
            out.host = val;
            i += 1;
            continue;
        }
        if !only_positional && option_like(tok) {
            extras.push(tok.clone());
            i += 1;
            continue;
        }
        extras.push(tok.clone());
        i += 1;
    }
    if help {
        print!("{}", SERVICE_HELP);
        let _ = std::io::stdout().flush();
        return Err(0);
    }
    if !extras.is_empty() {
        eprintln!(
            "{}ctf-toolkit: error: unrecognized arguments: {}",
            SERVICE_USAGE,
            extras.join(" ")
        );
        return Err(2);
    }
    Ok(out)
}

/// 运行一次服务模式；返回进程退出码。
fn run_service(args: ServiceArgs) -> i32 {
    let root = find_root();
    let paths = Paths::from_env(root);
    let state = match AppState::bootstrap(paths, Limits::default()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("错误: {}", e);
            return 1;
        }
    };
    let cfg = state.config.current();
    let default_port = match app_get(&cfg, "port") {
        None => 8787i64,
        Some(v) => match v {
            serde_json::Value::Number(n) => n.as_i64().unwrap_or(8787),
            serde_json::Value::String(s) => parse_py_int(s).unwrap_or(8787),
            _ => 8787,
        },
    };
    let port = args.port.unwrap_or(default_port);
    let host = args.host.as_str();
    let bind_host = if host == "localhost" {
        "127.0.0.1"
    } else {
        host
    };
    if !matches!(host, "127.0.0.1" | "localhost" | "::1") && !args.allow_remote {
        eprintln!(
            "拒绝绑定 {}：这个界面能在本机执行任意命令，只允许回环地址。",
            host
        );
        eprintln!("确实要对外暴露，加 --allow-remote（风险自负）。");
        return 2;
    }
    if !(0..=65535).contains(&port) {
        eprintln!("错误: 端口超出范围: {}", port);
        return 1;
    }
    install_signal_handlers();
    let listener = match TcpListener::bind((bind_host, port as u16)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("错误: 无法绑定 {}:{}: {}", host, port, e);
            return 1;
        }
    };
    let actual_port = match listener.local_addr() {
        Ok(a) => a.port(),
        Err(e) => {
            eprintln!("错误: 无法读取监听端口: {}", e);
            return 1;
        }
    };
    state.set_port(actual_port);
    let tool_count = cfg_tools(&state.config.current()).len();
    let url = format!("http://127.0.0.1:{}/", actual_port);
    {
        let stdout = std::io::stdout();
        let mut out = stdout.lock();
        let _ = writeln!(out, "ctf-toolkit · {} 个工具 · {}", tool_count, url);
        let _ = writeln!(out, "Ctrl-C 退出");
        let _ = out.flush();
    }
    if !args.no_browser {
        let u = url.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(600));
            let _ = std::process::Command::new("xdg-open")
                .arg(&u)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
        });
    }
    let mut server = match Server::start(listener, state.clone()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("错误: {}", e);
            return 1;
        }
    };
    while signal_received() == 0 {
        std::thread::sleep(Duration::from_millis(30));
    }
    let sig = signal_received();
    if sig == libc::SIGINT {
        println!("\nbye");
        let _ = std::io::stdout().flush();
    }
    block_term_int();
    server.stop(Duration::from_millis(300));
    terminate_runs(&state, 2.0);
    0
}

/// 无 GUI 入口：非空参数（服务选项或子命令）。
pub fn main(args: &[String]) -> i32 {
    if args.is_empty() {
        return 0;
    }
    if args[0] == "new-challenge" || args[0] == "test-challenge" {
        return challenge::cli(args);
    }
    match parse_service_args(args) {
        Ok(a) => run_service(a),
        Err(code) => code,
    }
}

/// 供桌面端启动进程内服务使用：绑定 127.0.0.1:0 并启动 HTTP 线程。
pub fn start_desktop_server(state: &Arc<AppState>) -> Result<Server, String> {
    let listener =
        TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("无法绑定 127.0.0.1:0: {}", e))?;
    Server::start(listener, state.clone())
}

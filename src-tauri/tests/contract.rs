//! 单二进制黑盒契约：首行端口握手、SIGTERM/双 SIGTERM 清理孤儿、绑定校验、
//! 单实例锁与不带 Python 的 new-challenge 子命令。
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ctf_toolkit_core::assemble::shell_quote;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ctf-toolkit")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .canonicalize()
        .unwrap()
}

struct ServerProc {
    child: Child,
    port: u16,
    lines_rx: mpsc::Receiver<String>,
    stderr: Arc<Mutex<Vec<u8>>>,
    _dir: tempfile::TempDir,
}

fn spawn_server(extra_args: &[&str]) -> ServerProc {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let state = dir.path().join("state");
    fs::create_dir_all(&home).unwrap();
    let mut cmd = Command::new(bin());
    cmd.args(["--no-browser", "--port", "0"])
        .args(extra_args)
        .env("TOOLKIT_ROOT", repo_root())
        .env("HOME", &home)
        .env("XDG_STATE_HOME", &state)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("启动 ctf-toolkit 失败");
    let stdout = child.stdout.take().unwrap();
    let stderr_pipe = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        let r = BufReader::new(stdout);
        for line in r.lines() {
            match line {
                Ok(l) => {
                    if tx.send(l).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
    let stderr_buf = Arc::new(Mutex::new(Vec::new()));
    let stderr_clone = stderr_buf.clone();
    std::thread::spawn(move || {
        let mut r = BufReader::new(stderr_pipe);
        let mut buf = [0u8; 4096];
        loop {
            match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => stderr_clone.lock().unwrap().extend_from_slice(&buf[..n]),
            }
        }
    });
    let first = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("10s 内没收到首行端口握手");
    assert!(
        first.starts_with("ctf-toolkit · 29 个工具 · http://127.0.0.1:"),
        "首行格式不符: {:?}",
        first
    );
    assert!(first.ends_with('/'), "首行 URL 应以 / 结尾: {:?}", first);
    let port_str = first.rsplit(':').next().unwrap().trim_end_matches('/');
    let port: u16 = port_str.parse().expect("端口数字");
    assert_ne!(port, 0);
    ServerProc {
        child,
        port,
        lines_rx: rx,
        stderr: stderr_buf,
        _dir: dir,
    }
}

fn wait_exit(child: &mut Child, timeout: Duration) -> Option<std::process::ExitStatus> {
    let start = Instant::now();
    loop {
        if let Ok(Some(st)) = child.try_wait() {
            return Some(st);
        }
        if start.elapsed() > timeout {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn send_signal(child: &Child, sig: i32) {
    let pid = child.id() as libc::pid_t;
    unsafe {
        libc::kill(pid, sig);
    }
}

struct HttpResp {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl HttpResp {
    fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap_or(serde_json::Value::Null)
    }
}

fn http(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&str>,
) -> HttpResp {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("连接服务失败");
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let payload = body.unwrap_or("");
    let mut req = format!(
        "{} {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n",
        method, path, port
    );
    for (k, v) in headers {
        req.push_str(&format!("{}: {}\r\n", k, v));
    }
    if body.is_some() {
        req.push_str(&format!("Content-Length: {}\r\n", payload.len()));
    }
    req.push_str("\r\n");
    req.push_str(payload);
    stream.write_all(req.as_bytes()).unwrap();
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();
    let pos = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("HTTP 响应缺少头部分隔");
    let head = String::from_utf8_lossy(&raw[..pos]).into_owned();
    let body = raw[pos + 4..].to_vec();
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or("");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut hs = Vec::new();
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            hs.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    HttpResp {
        status,
        headers: hs,
        body,
    }
}

fn post_json(port: u16, path: &str, body: &serde_json::Value) -> HttpResp {
    http(
        port,
        "POST",
        path,
        &[
            ("X-Requested-By", "toolkit"),
            ("Content-Type", "application/json"),
        ],
        Some(&body.to_string()),
    )
}

impl Drop for ServerProc {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            send_signal(&self.child, libc::SIGKILL);
            let _ = self.child.wait();
        }
    }
}

// ── DynamicPort 握手 + /api/state + SIGTERM 正常退出 ───────────────────────

#[test]
fn dynamic_port_handshake_state_and_sigterm_exit_zero() {
    let mut sp = spawn_server(&[]);
    // 第二行是 Ctrl-C 提示
    let second = sp
        .lines_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("应打印 Ctrl-C 退出提示");
    assert_eq!(second, "Ctrl-C 退出");
    let resp = http(sp.port, "GET", "/api/state", &[], None);
    assert_eq!(resp.status, 200);
    let st = resp.json();
    assert!(st["tools"].is_array());
    assert_eq!(st["tools"].as_array().unwrap().len(), 29);
    assert_eq!(st["app"]["port"], sp.port as i64);
    assert_eq!(st["app"]["root"], repo_root().to_string_lossy().as_ref());
    assert_eq!(st["app"]["title"], "CTF Toolkit");
    // Content-Type 与安全头
    let hs: std::collections::HashMap<_, _> = resp.headers.iter().cloned().collect();
    assert_eq!(
        hs.get("content-type").unwrap(),
        "application/json; charset=utf-8"
    );
    assert_eq!(hs.get("x-content-type-options").unwrap(), "nosniff");
    assert_eq!(hs.get("cache-control").unwrap(), "no-store");

    send_signal(&sp.child, libc::SIGTERM);
    let st = wait_exit(&mut sp.child, Duration::from_secs(5));
    assert!(st.is_some(), "SIGTERM 后应在 5s 内退出");
    let st = st.unwrap();
    assert_eq!(st.code(), Some(0), "SIGTERM 应以退出码 0 结束");
    let err = String::from_utf8_lossy(&sp.stderr.lock().unwrap()).into_owned();
    assert!(!err.contains("panicked"), "stderr 不应有 panic: {}", err);
}

// ── Ctrl-C（SIGINT）打印 bye 并清理退出 0 ──────────────────────────────────

#[test]
fn sigint_prints_bye_and_exits_zero() {
    let mut sp = spawn_server(&[]);
    let second = sp
        .lines_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("第二行 Ctrl-C 提示");
    assert_eq!(second, "Ctrl-C 退出");
    send_signal(&sp.child, libc::SIGINT);
    let mut saw_bye = false;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(3) {
        match sp.lines_rx.recv_timeout(Duration::from_millis(200)) {
            Ok(line) => {
                if line == "bye" {
                    saw_bye = true;
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => break,
        }
    }
    let st = wait_exit(&mut sp.child, Duration::from_secs(5));
    assert!(st.is_some(), "SIGINT 后应退出");
    assert_eq!(st.unwrap().code(), Some(0));
    assert!(saw_bye, "Ctrl-C 应打印 \\nbye");
}

fn pgrep_marker(marker: &str) -> String {
    Command::new("pgrep")
        .args(["-f", marker])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

// ── 双 SIGTERM：第二次信号不能打断 terminate_runs 的宽限与兜底 KILL ─────────

#[test]
fn double_sigterm_still_reaps_stubborn_child() {
    let mut sp = spawn_server(&[]);
    let marker = format!(
        "tk_stub_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    // 用 ready 标记文件同步：trap 安装完成（随后 exec 保留 SIG_IGN）后才写文件；
    // 不靠固定 sleep 赌 bash 启动时序。
    let ready = sp._dir.path().join("stubborn_ready");
    let run_body = serde_json::json!({
        "tool": "shell",
        "cwd": "/tmp",
        "values": [format!(
            "trap '' TERM; : > {}; exec -a {} sleep 300",
            shell_quote(&ready.to_string_lossy()),
            marker
        )],
    });
    let resp = post_json(sp.port, "/api/run", &run_body);
    assert_eq!(
        resp.status,
        200,
        "body={:?}",
        String::from_utf8_lossy(&resp.body)
    );
    let run_id = resp.json()["id"].as_str().unwrap().to_string();

    // 等 trap 安装完成
    let wait_start = Instant::now();
    while !ready.exists() {
        assert!(
            wait_start.elapsed() < Duration::from_secs(5),
            "bash 未在 5s 内安装 trap（ready 标记 {} 未出现）",
            ready.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // 等 exec -a 生效：sleep 300 以 marker 为名运行，并继承被忽略的 SIGTERM
    let wait_exec = Instant::now();
    while pgrep_marker(&marker).is_empty() {
        assert!(
            wait_exec.elapsed() < Duration::from_secs(5),
            "sleep 进程未在 5s 内以标记 {} 启动",
            marker
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let poll = http(
        sp.port,
        "GET",
        &format!("/api/poll?id={}&from=0", run_id),
        &[],
        None,
    );
    assert_eq!(poll.status, 200);
    assert_eq!(poll.json()["status"], "running", "工具应正在运行");

    send_signal(&sp.child, libc::SIGTERM);
    // 第一次 SIGTERM 后：忽略 TERM 的 sleep 仍在跑，后端必须进入 2s 宽限等待，
    // 此时（500ms 后）服务进程与其工具进程都应还活着；第二次 SIGTERM 落在宽限期内。
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        sp.child.try_wait().unwrap().is_none(),
        "第一次 SIGTERM 后应处于 2s 宽限清理中，而不是立刻退出"
    );
    assert!(
        !pgrep_marker(&marker).is_empty(),
        "忽略 SIGTERM 的工具进程不应在宽限期内被 TERM 杀掉"
    );
    send_signal(&sp.child, libc::SIGTERM);
    let st = wait_exit(&mut sp.child, Duration::from_secs(10));
    assert!(st.is_some(), "双 SIGTERM 后应在 10s 内退出");
    assert_eq!(st.unwrap().code(), Some(0));

    let left = pgrep_marker(&marker);
    if !left.is_empty() {
        // 清理残留避免污染环境，再断言失败
        for pid in left.split_whitespace() {
            if let Ok(p) = pid.parse::<i32>() {
                unsafe {
                    libc::kill(p, libc::SIGKILL);
                }
            }
        }
    }
    assert_eq!(
        left, "",
        "重复 SIGTERM 打断了兜底清理，工具进程变成孤儿: {}",
        left
    );
}

// ── 绑定非回环地址必须 --allow-remote，否则退出码 2 ────────────────────────

#[test]
fn host_validation_and_arg_errors() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let out = Command::new(bin())
        .args(["--host", "0.0.0.0", "--port", "0", "--no-browser"])
        .env("TOOLKIT_ROOT", repo_root())
        .env("HOME", &home)
        .env("XDG_STATE_HOME", dir.path().join("state"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("拒绝绑定 0.0.0.0"), "stderr={}", stderr);
    assert!(stderr.contains("--allow-remote"), "stderr={}", stderr);
    assert!(out.stdout.is_empty());

    // 非法 --port
    let out = Command::new(bin())
        .args(["--port", "abc"])
        .env("TOOLKIT_ROOT", repo_root())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("invalid int value: 'abc'"),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    // --help 退出 0 且不启动桌面
    let out = Command::new(bin()).arg("--help").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("ctf-toolkit"));
}

// ── 单实例锁：桌面模式（无参数）拿不到 flock 直接退出 0 ─────────────────────

#[test]
fn single_instance_lock_rejects_second_desktop_instance() {
    let uid = unsafe { libc::getuid() };
    let lock_path = std::env::temp_dir().join(format!("ctf-toolkit-{}.lock", uid));
    let f = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(&lock_path)
        .unwrap();
    let rc = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    assert_eq!(rc, 0, "测试无法取得单实例锁（可能已有桌面实例在跑）");
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(bin())
        .env("TOOLKIT_ROOT", repo_root())
        .env("HOME", dir.path())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let _ = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_UN) };
    assert_eq!(out.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("已在运行（单实例锁）"), "stderr={}", stderr);
}

// ── 子命令在单二进制里可用 ──────────────────────────────────────────────────

#[test]
fn new_challenge_subcommand_generates_all_categories() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();
    for (cat, name) in [
        ("pwn", "demo_pwn"),
        ("web", "demo-web"),
        ("crypto", "demo-crypto"),
        ("misc", "demo-misc"),
        ("reverse", "demo-reverse"),
    ] {
        let dest = dir.path().join(format!("out-{}", cat));
        let out = Command::new(bin())
            .args([
                "new-challenge",
                name,
                "--cat",
                cat,
                "--dest",
                dest.to_string_lossy().as_ref(),
            ])
            .current_dir(dir.path())
            .env("TOOLKIT_ROOT", repo_root())
            .env("HOME", &home)
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "cat={} stderr={}",
            cat,
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("已生成"));
        assert!(dest.join("challenge.json").is_file());
        assert!(dest.join("docker-compose.yml").is_file());
        assert!(dest.join(".dockerignore").is_file());
        assert!(dest.join("flag.txt.example").is_file());
        let cj: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(dest.join("challenge.json")).unwrap())
                .unwrap();
        assert_eq!(cj["title"], name);
    }
    // 重复生成被拒绝，退出码 2
    let out = Command::new(bin())
        .args([
            "new-challenge",
            "demo_pwn",
            "--cat",
            "pwn",
            "--dest",
            dir.path().join("out-pwn").to_string_lossy().as_ref(),
        ])
        .current_dir(dir.path())
        .env("TOOLKIT_ROOT", repo_root())
        .env("HOME", &home)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("目标已存在，不覆盖"));
    // test-challenge 不存在的目录 → 2
    let out = Command::new(bin())
        .args(["test-challenge", "no-such-dir"])
        .current_dir(dir.path())
        .env("TOOLKIT_ROOT", repo_root())
        .env("HOME", &home)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("目录不存在"));
}

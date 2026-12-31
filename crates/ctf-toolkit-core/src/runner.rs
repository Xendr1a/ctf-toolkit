//! 进程运行器：进程组、行缓冲读取、ANSI 剥离、内存/磁盘上限、并发信号量、停止与退出清理。
use std::collections::{HashMap, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::FromRawFd;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use regex::Regex;
use serde_json::{json, Value};
use tokio::sync::OwnedSemaphorePermit;

use crate::assemble::build;
use crate::config::{app_str, tool_id_str, tool_name_str};
use crate::runlog::trim_log_file;
use crate::state::AppState;
use crate::util::{
    now_epoch, py_os_error, py_strip, py_truthy, random_hex12, resolve_path, round1, which,
};

pub const MAX_LINES: usize = 60000;
pub const DROP_CHUNK: usize = 20000;
pub const MAX_LOG_BYTES: u64 = 32 * 1024 * 1024;
pub const KEEP_LOG_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_RUNS: usize = 40;
pub const KEEP_LOGS: usize = 200;
pub const MAX_CONCURRENT: usize = 20;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_lines: usize,
    pub drop_chunk: usize,
    pub max_log_bytes: u64,
    pub keep_log_bytes: u64,
    pub max_runs: usize,
    pub keep_logs: usize,
    pub max_concurrent: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_lines: MAX_LINES,
            drop_chunk: DROP_CHUNK,
            max_log_bytes: MAX_LOG_BYTES,
            keep_log_bytes: KEEP_LOG_BYTES,
            max_runs: MAX_RUNS,
            keep_logs: KEEP_LOGS,
            max_concurrent: MAX_CONCURRENT,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RunStatus {
    Running,
    Done,
    Failed,
    Killed,
}

impl RunStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            RunStatus::Running => "running",
            RunStatus::Done => "done",
            RunStatus::Failed => "failed",
            RunStatus::Killed => "killed",
        }
    }
}

pub struct RunState {
    pub status: RunStatus,
    pub rc: Option<i32>,
    pub ended: Option<f64>,
    pub lines: Vec<String>,
    pub dropped: usize,
    pub pid: i32,
}

pub struct Run {
    pub id: String,
    pub tool_id: String,
    pub title: String,
    pub cmdline: String,
    pub argv: Vec<String>,
    pub cwd: String,
    pub ok_codes: Vec<i32>,
    pub started: f64,
    pub log_path: PathBuf,
    max_lines: usize,
    drop_chunk: usize,
    state: Mutex<RunState>,
}

pub struct PollResult {
    pub lines: Vec<String>,
    pub next: i64,
    pub status: RunStatus,
    pub rc: Option<i32>,
    pub elapsed: f64,
}

impl Run {
    pub fn lock_state(&self) -> std::sync::MutexGuard<'_, RunState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn is_running(&self) -> bool {
        self.lock_state().status == RunStatus::Running
    }

    pub fn status(&self) -> RunStatus {
        self.lock_state().status
    }

    pub fn pid(&self) -> i32 {
        self.lock_state().pid
    }

    pub fn elapsed(&self) -> f64 {
        let g = self.lock_state();
        g.ended.unwrap_or_else(now_epoch) - self.started
    }

    fn push_locked(g: &mut RunState, max_lines: usize, drop_chunk: usize, line: String) {
        g.lines.push(line);
        if g.lines.len() > max_lines {
            let n = drop_chunk.min(g.lines.len());
            g.lines.drain(..n);
            g.dropped += drop_chunk;
        }
    }

    pub fn add_line(&self, line: String) {
        let mut g = self.lock_state();
        Self::push_locked(&mut g, self.max_lines, self.drop_chunk, line);
    }

    pub fn poll_from(&self, idx: i64) -> PollResult {
        let g = self.lock_state();
        let skip_i = idx.saturating_sub(g.dropped as i64);
        let skip = if skip_i <= 0 {
            0
        } else {
            (skip_i as usize).min(g.lines.len())
        };
        let lines = g.lines[skip..].to_vec();
        let next = g.dropped as i64 + g.lines.len() as i64;
        let elapsed = g.ended.unwrap_or_else(now_epoch) - self.started;
        PollResult {
            lines,
            next,
            status: g.status,
            rc: g.rc,
            elapsed,
        }
    }

    pub fn meta(&self) -> Value {
        self.meta_with_status(None)
    }

    fn meta_with_status(&self, status_override: Option<RunStatus>) -> Value {
        let g = self.lock_state();
        let elapsed = g.ended.unwrap_or_else(now_epoch) - self.started;
        let status = status_override.unwrap_or(g.status);
        json!({
            "id": self.id,
            "tool_id": self.tool_id,
            "title": self.title,
            "cmdline": self.cmdline,
            "cwd": self.cwd,
            "status": status.as_str(),
            "rc": g.rc,
            "started": self.started,
            "elapsed": round1(elapsed),
            "lines": g.dropped + g.lines.len(),
        })
    }
}

/// 读取子进程 stdout+stderr 合并管道的逐行读取器，复刻 Python text=True 的通用换行与容错解码：
/// \r\n / \r / \n 都是行结束（翻译为 \n），无效 UTF-8 用 U+FFFD 替换。
struct UniversalLines<R: Read> {
    r: R,
    raw_pending: Vec<u8>,
    chars: VecDeque<char>,
    eof: bool,
    pending_cr: bool,
    line: String,
    finished: bool,
}

impl<R: Read> UniversalLines<R> {
    fn new(r: R) -> Self {
        UniversalLines {
            r,
            raw_pending: Vec::new(),
            chars: VecDeque::new(),
            eof: false,
            pending_cr: false,
            line: String::new(),
            finished: false,
        }
    }

    fn decode(&mut self, eof: bool) {
        loop {
            let (valid, err_len) = match std::str::from_utf8(&self.raw_pending) {
                Ok(s) => {
                    self.chars.extend(s.chars());
                    self.raw_pending.clear();
                    return;
                }
                Err(e) => (e.valid_up_to(), e.error_len()),
            };
            if valid > 0 {
                let part = String::from_utf8_lossy(&self.raw_pending[..valid]).into_owned();
                self.chars.extend(part.chars());
            }
            if let Some(bad) = err_len {
                self.chars.push_back('\u{FFFD}');
                self.raw_pending.drain(..valid + bad);
            } else {
                self.raw_pending.drain(..valid);
                if eof && !self.raw_pending.is_empty() {
                    self.chars.push_back('\u{FFFD}');
                    self.raw_pending.clear();
                }
                return;
            }
        }
    }

    fn read_chunk(&mut self) {
        let mut buf = [0u8; 8192];
        match self.r.read(&mut buf) {
            Ok(0) => {
                self.eof = true;
                self.decode(true);
            }
            Ok(n) => {
                self.raw_pending.extend_from_slice(&buf[..n]);
                self.decode(false);
            }
            Err(_) => {
                self.eof = true;
                self.decode(true);
            }
        }
    }

    fn next_line(&mut self) -> Option<String> {
        if self.finished {
            return None;
        }
        loop {
            if let Some(c) = self.chars.pop_front() {
                if self.pending_cr {
                    self.pending_cr = false;
                    if c == '\n' {
                        self.line.push('\n');
                        return Some(std::mem::take(&mut self.line));
                    } else {
                        self.chars.push_front(c);
                        self.line.push('\n');
                        return Some(std::mem::take(&mut self.line));
                    }
                }
                match c {
                    '\r' => self.pending_cr = true,
                    '\n' => {
                        self.line.push('\n');
                        return Some(std::mem::take(&mut self.line));
                    }
                    _ => self.line.push(c),
                }
            } else if self.eof {
                self.finished = true;
                if self.pending_cr {
                    self.pending_cr = false;
                    self.line.push('\n');
                    return Some(std::mem::take(&mut self.line));
                }
                if !self.line.is_empty() {
                    return Some(std::mem::take(&mut self.line));
                }
                return None;
            } else {
                self.read_chunk();
            }
        }
    }
}

pub fn current_env_map() -> HashMap<String, String> {
    std::env::vars_os()
        .filter_map(|(k, v)| match (k.into_string(), v.into_string()) {
            (Ok(k), Ok(v)) => Some((k, v)),
            _ => None,
        })
        .collect()
}

/// 构造工具进程环境（纯函数，便于测试）：PATH 前插 ~/.local/bin、PYTHONUNBUFFERED=1、
/// TERM 默认 dumb、strip_proxy 删 8 个代理变量、否则按 app.proxy_env 补 4 个 http(s)_proxy。
pub fn prepare_env(
    base: &HashMap<String, String>,
    home: &Path,
    tool: &Value,
    proxy_env: &str,
) -> HashMap<String, String> {
    let mut env = base.clone();
    let base_path = base
        .get("PATH")
        .cloned()
        .unwrap_or_else(|| "/usr/bin:/bin".to_string());
    let local_bin = home.join(".local/bin");
    let path = format!("{}:{}", local_bin.to_string_lossy(), base_path);
    env.insert("PATH".to_string(), path);
    env.insert("PYTHONUNBUFFERED".to_string(), "1".to_string());
    if !env.contains_key("TERM") {
        env.insert("TERM".to_string(), "dumb".to_string());
    }
    let strip = tool.get("strip_proxy").map(py_truthy).unwrap_or(false);
    if strip {
        for k in [
            "http_proxy",
            "https_proxy",
            "all_proxy",
            "ftp_proxy",
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "FTP_PROXY",
        ] {
            env.remove(k);
        }
    } else if !proxy_env.is_empty() {
        let has_any = ["http_proxy", "HTTP_PROXY"]
            .iter()
            .any(|k| env.get(*k).map(|s| !s.is_empty()).unwrap_or(false));
        if !has_any {
            for k in ["http_proxy", "https_proxy", "HTTP_PROXY", "HTTPS_PROXY"] {
                env.insert(k.to_string(), proxy_env.to_string());
            }
        }
    }
    env
}

fn signal_group(pid: i32, sig: i32) -> i32 {
    if pid <= 0 {
        return -1;
    }
    unsafe { libc::killpg(pid, sig) }
}

fn killed_status(rc: i32, ok_codes: &[i32]) -> RunStatus {
    if ok_codes.contains(&rc) {
        RunStatus::Done
    } else if rc < 0 {
        RunStatus::Killed
    } else {
        RunStatus::Failed
    }
}

/// 启动工具进程；校验/拼装失败返回与 Python ValueError 相同的错误文案。
pub fn spawn_tool(
    state: &Arc<AppState>,
    tool: &Value,
    values: &[Value],
    extra: &str,
    target: &str,
    cwd: &str,
) -> Result<Arc<Run>, String> {
    let root = &state.paths.root;
    let built = build(tool, values, extra, target, root)?;

    let cmd_len = tool
        .get("cmd")
        .and_then(Value::as_array)
        .map(|a| a.len())
        .unwrap_or(0);
    let has_args = built.argv.len() > cmd_len
        && built.argv[cmd_len..]
            .iter()
            .any(|a| !py_strip(a).is_empty());
    if built.argv.is_empty() || !has_args {
        let allow_empty = tool.get("allow_empty").map(py_truthy).unwrap_or(false);
        if !allow_empty {
            return Err("没有任何参数——至少填一个字段或用预设".to_string());
        }
    }

    // cwd：os.path.expanduser(cwd or "~") → Path.resolve() → is_dir 校验
    let home_str = state.paths.home.to_string_lossy().into_owned();
    let raw_cwd = if cwd.is_empty() { "~" } else { cwd };
    let expanded = crate::util::expanduser(raw_cwd, &home_str);
    let cwd_p = resolve_path(Path::new(&expanded))
        .map_err(|e| py_os_error(&e, Some(Path::new(&expanded))))?;
    if !cwd_p.is_dir() {
        return Err(format!("工作目录不存在: {}", cwd_p.to_string_lossy()));
    }

    let ok_codes: Vec<i32> = match tool.get("ok_codes") {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|v| v.as_i64().map(|x| x as i32))
            .collect(),
        _ => vec![0],
    };

    if built.argv.is_empty() {
        return Err("启动失败: 命令为空".to_string());
    }

    // 并发信号量
    let permit = match state.slots.clone().try_acquire_owned() {
        Ok(p) => p,
        Err(_) => {
            return Err(format!(
                "并发已满（最多 {} 个同时跑），先停几个再试",
                state.limits.max_concurrent
            ))
        }
    };

    let cfg = state.config.current();
    let proxy_env = app_str(&cfg, "proxy_env").unwrap_or("");
    let base_env = current_env_map();
    let env = prepare_env(&base_env, &state.paths.home, tool, proxy_env);

    // 合并 stdout/stderr 到同一管道
    let mut fds = [0i32; 2];
    if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
        let e = io::Error::last_os_error();
        return Err(format!("启动失败: {}", py_os_error(&e, None)));
    }
    let read_file = unsafe { File::from_raw_fd(fds[0]) };
    let write_file = unsafe { File::from_raw_fd(fds[1]) };
    let write_file2 = match write_file.try_clone() {
        Ok(f) => f,
        Err(e) => return Err(format!("启动失败: {}", py_os_error(&e, None))),
    };

    let prog = built.argv[0].clone();
    let resolved_prog = if prog.contains('/') {
        prog.clone()
    } else {
        which(&prog, &env).unwrap_or_else(|| prog.clone())
    };
    let mut cmd = Command::new(&resolved_prog);
    if resolved_prog != prog {
        cmd.arg0(&prog);
    }
    cmd.args(&built.argv[1..])
        .current_dir(&cwd_p)
        .stdin(Stdio::null())
        .stdout(Stdio::from(write_file))
        .stderr(Stdio::from(write_file2))
        .env_clear()
        .envs(&env)
        .process_group(0);
    let child_res = cmd.spawn();
    drop(cmd); // 关闭父进程持有的管道写端
    let child = match child_res {
        Ok(c) => c,
        Err(e) => {
            drop(read_file);
            let kind = e.kind();
            let errno = e.raw_os_error();
            // 与 Python 一致：找不到命令 → 命令不存在: <cmd> ([Errno 2] No such file or directory: '<cmd>')
            let is_not_found = if prog.contains('/') {
                kind == io::ErrorKind::NotFound
            } else {
                // execvp 找不到时 ENOENT；PATH 中没有可执行项
                kind == io::ErrorKind::NotFound || errno == Some(libc::ENOENT)
            };
            if is_not_found {
                return Err(format!(
                    "命令不存在: {} ([Errno 2] No such file or directory: '{}')",
                    prog, prog
                ));
            }
            return Err(format!(
                "启动失败: {}",
                py_os_error(&e, Some(Path::new(&prog)))
            ));
        }
    };

    let pid = child.id() as i32;
    let (id, run) = {
        let mut runs = state.runs.lock().unwrap_or_else(|e| e.into_inner());
        let id = loop {
            let cand = random_hex12();
            if !runs.contains_key(&cand) {
                break cand;
            }
        };
        let started = now_epoch();
        let run = Arc::new(Run {
            id: id.clone(),
            tool_id: tool_id_str(tool),
            title: tool_name_str(tool),
            cmdline: built.pretty,
            argv: built.argv,
            cwd: cwd_p.to_string_lossy().into_owned(),
            ok_codes,
            started,
            log_path: state.paths.logs.join(format!("{}.log", id)),
            max_lines: state.limits.max_lines.max(1),
            drop_chunk: state.limits.drop_chunk,
            state: Mutex::new(RunState {
                status: RunStatus::Running,
                rc: None,
                ended: None,
                lines: Vec::new(),
                dropped: 0,
                pid,
            }),
        });
        runs.insert(id.clone(), run.clone());
        (id, run)
    };
    let _ = id;

    let run_p = run.clone();
    let state_p = state.clone();
    let ansi = state.ansi_re.clone();
    let limits = state.limits;
    // Child 在 pump 线程 wait；读端在 pump 线程消费
    std::thread::Builder::new()
        .name("ctf-toolkit-pump".to_string())
        .spawn(move || {
            pump(run_p, state_p, child, read_file, ansi, limits, permit);
        })
        .map_err(|e| {
            // 极罕见：线程创建失败；清理进程与注册表
            signal_group(pid, libc::SIGKILL);
            state
                .runs
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&run.id);
            format!("启动失败: {}", e)
        })?;
    Ok(run)
}

fn pump(
    run: Arc<Run>,
    state: Arc<AppState>,
    mut child: Child,
    read_file: File,
    ansi: Regex,
    limits: Limits,
    _permit: OwnedSemaphorePermit,
) {
    let mut log: Option<File> = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&run.log_path)
        .ok();
    let mut written: u64 = 0;
    let mut reader = UniversalLines::new(read_file);
    while let Some(line) = reader.next_line() {
        let stripped = ansi.replace_all(&line, "").into_owned();
        let cleaned = stripped.trim_end_matches(['\r', '\n']).to_string();
        run.add_line(cleaned);
        if let Some(f) = log.as_mut() {
            let _ = f.write_all(stripped.as_bytes());
            let _ = f.flush();
            written += stripped.len() as u64;
            if written > limits.max_log_bytes {
                drop(log.take());
                trim_log_file(&run.log_path, limits.max_log_bytes, limits.keep_log_bytes);
                log = OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(&run.log_path)
                    .ok();
                written = limits.keep_log_bytes;
            }
        }
    }
    let rc = match child.wait() {
        Ok(st) => match st.code() {
            Some(c) => c,
            None => -(st.signal().unwrap_or(0)),
        },
        Err(_) => -1,
    };
    let now = now_epoch();
    let status = killed_status(rc, &run.ok_codes);
    let elapsed = now - run.started;
    {
        let mut g = run.lock_state();
        g.rc = Some(rc);
        g.ended = Some(now);
        Run::push_locked(
            &mut g,
            run.max_lines,
            run.drop_chunk,
            format!(
                "\n[退出码 {}] {} · 耗时 {:.1}s",
                rc,
                status.as_str(),
                elapsed
            ),
        );
    }
    // 先落 history、再翻成非 running：轮询看到结束状态时结束摘要行与历史都已就绪
    let meta = run.meta_with_status(Some(status));
    {
        let mut hist = state.history.lock().unwrap_or_else(|e| e.into_inner());
        hist.append(meta);
    }
    {
        let mut g = run.lock_state();
        g.status = status;
    }
    trim_runs(&state);
    drop(log);
}

/// 只保留最近 max_runs 个 run（按 started 淘汰已结束的，绝不淘汰 running）。
pub fn trim_runs(state: &AppState) {
    let mut runs = state.runs.lock().unwrap_or_else(|e| e.into_inner());
    if runs.len() <= state.limits.max_runs {
        return;
    }
    let mut finished: Vec<(f64, String)> = runs
        .iter()
        .filter(|(_, r)| !r.is_running())
        .map(|(id, r)| (r.started, id.clone()))
        .collect();
    finished.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let remove_n = runs.len() - state.limits.max_runs;
    for (_, id) in finished.into_iter().take(remove_n) {
        runs.remove(&id);
    }
}

/// 退出时清理：先全部 SIGTERM，宽限期内不退再 SIGKILL（忽略 SIGTERM 的工具不会变孤儿）。
pub fn terminate_runs(state: &Arc<AppState>, grace: f64) {
    let snapshot: Vec<Arc<Run>> = state
        .runs
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .values()
        .cloned()
        .collect();
    let procs: Vec<Arc<Run>> = snapshot
        .into_iter()
        .filter(|r| r.is_running() && r.pid() > 0)
        .collect();
    for r in &procs {
        let _ = signal_group(r.pid(), libc::SIGTERM);
    }
    let deadline = Instant::now() + Duration::from_secs_f64(grace.max(0.0));
    while Instant::now() < deadline && procs.iter().any(|r| r.is_running()) {
        std::thread::sleep(Duration::from_millis(50));
    }
    for r in &procs {
        if r.is_running() {
            let _ = signal_group(r.pid(), libc::SIGKILL);
        }
    }
    let reap_deadline = Instant::now() + Duration::from_millis(500);
    while Instant::now() < reap_deadline && procs.iter().any(|r| r.is_running()) {
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// /api/stop：SIGTERM 进程组，3s 后若仍 running 则 SIGKILL。
pub fn stop_run(run: Arc<Run>) {
    let _ = signal_group(run.pid(), libc::SIGTERM);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        if run.is_running() {
            let _ = signal_group(run.pid(), libc::SIGKILL);
        }
    });
}

/// /api/stop_all：返回成功发出 SIGTERM 的数量，3s 后兜底 SIGKILL 所有仍在跑的。
pub fn stop_all(state: &Arc<AppState>) -> usize {
    let snapshot: Vec<Arc<Run>> = state
        .runs
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .values()
        .cloned()
        .collect();
    let mut stopped = 0usize;
    for r in &snapshot {
        if r.is_running() && r.pid() > 0 && signal_group(r.pid(), libc::SIGTERM) == 0 {
            stopped += 1;
        }
    }
    let state_c = state.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        let runs: Vec<Arc<Run>> = state_c
            .runs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .cloned()
            .collect();
        for r in runs {
            if r.is_running() {
                let _ = signal_group(r.pid(), libc::SIGKILL);
            }
        }
    });
    stopped
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_run(id: &str, status: RunStatus, started: f64) -> Arc<Run> {
        Arc::new(Run {
            id: id.to_string(),
            tool_id: "t".into(),
            title: "t".into(),
            cmdline: "cmd".into(),
            argv: vec!["true".into()],
            cwd: "/tmp".into(),
            ok_codes: vec![0],
            started,
            log_path: PathBuf::from("/tmp/nonexistent.log"),
            max_lines: MAX_LINES,
            drop_chunk: DROP_CHUNK,
            state: Mutex::new(RunState {
                status,
                rc: None,
                ended: None,
                lines: Vec::new(),
                dropped: 0,
                pid: 0,
            }),
        })
    }

    // 原 RunEvictionTest：保留最新、绝不淘汰 running
    #[test]
    fn trim_keeps_newest_and_never_running() {
        let dir = tempfile::tempdir().unwrap();
        let paths = crate::paths::Paths::custom(
            dir.path().to_path_buf(),
            dir.path().join("home"),
            dir.path().join("state"),
        );
        std::fs::create_dir_all(&paths.logs).unwrap();
        std::fs::write(paths.root.join("tools.toml"), "[app]\ntitle='x'\n").unwrap();
        let levels = Limits {
            max_runs: 3,
            ..Limits::default()
        };
        let state = AppState::bootstrap(paths, levels).unwrap();
        {
            let mut runs = state.runs.lock().unwrap();
            for i in 0..6 {
                let r = fake_run(&format!("r{}", i), RunStatus::Done, i as f64);
                runs.insert(r.id.clone(), r);
            }
            let hot = fake_run("hot", RunStatus::Running, -1.0);
            runs.insert(hot.id.clone(), hot);
        }
        trim_runs(&state);
        let runs = state.runs.lock().unwrap();
        assert!(runs.len() <= 4);
        assert!(runs.contains_key("hot"));
        let starts: Vec<f64> = runs.values().map(|r| r.started).collect();
        assert!(starts.contains(&5.0));
        assert!(!starts.contains(&0.0));
        assert!(!runs.contains_key("r0"));
    }

    #[test]
    fn run_slice_and_add_drop_chunks() {
        let run = Arc::new(Run {
            id: "x".into(),
            tool_id: "t".into(),
            title: "t".into(),
            cmdline: "cmd".into(),
            argv: vec![],
            cwd: "/tmp".into(),
            ok_codes: vec![0],
            started: 0.0,
            log_path: PathBuf::from("/tmp/nope.log"),
            max_lines: 5,
            drop_chunk: 2,
            state: Mutex::new(RunState {
                status: RunStatus::Running,
                rc: None,
                ended: None,
                lines: Vec::new(),
                dropped: 0,
                pid: 0,
            }),
        });
        for i in 0..10 {
            run.add_line(format!("l{}", i));
        }
        let g = run.lock_state();
        assert_eq!(g.dropped, 6);
        assert_eq!(g.lines, vec!["l6", "l7", "l8", "l9"]);
        drop(g);
        let p = run.poll_from(0);
        assert_eq!(p.lines, vec!["l6", "l7", "l8", "l9"]);
        assert_eq!(p.next, 10);
        let p = run.poll_from(10);
        assert!(p.lines.is_empty());
        assert_eq!(p.next, 10);
        let p = run.poll_from(-5);
        assert_eq!(p.lines.len(), 4);
    }

    #[test]
    fn universal_lines_python_newlines_and_replacement() {
        let data = b"a\r\nb\rc\nd\xff\xfee".to_vec();
        let mut ul = UniversalLines::new(io::Cursor::new(data));
        let mut lines = Vec::new();
        while let Some(l) = ul.next_line() {
            lines.push(l);
        }
        assert_eq!(lines, vec!["a\n", "b\n", "c\n", "d\u{FFFD}\u{FFFD}e"]);
        // 跨 chunk 的 UTF-8 与 \r\n
        let text = "你好\r\nx".as_bytes().to_vec();
        let mut ul = UniversalLines::new(ChunkReader {
            data: text,
            pos: 0,
            chunk: 2,
        });
        let mut lines = Vec::new();
        while let Some(l) = ul.next_line() {
            lines.push(l);
        }
        assert_eq!(lines, vec!["你好\n", "x"]);
    }

    struct ChunkReader {
        data: Vec<u8>,
        pos: usize,
        chunk: usize,
    }
    impl Read for ChunkReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.pos >= self.data.len() {
                return Ok(0);
            }
            let n = self.chunk.min(self.data.len() - self.pos).min(buf.len());
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    #[test]
    fn prepare_env_rules() {
        let mut base = HashMap::new();
        base.insert("PATH".into(), "/usr/bin:/bin".into());
        base.insert("HOME".into(), "/home/x".into());
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        let tool = json!({"id": "t"});
        let env = prepare_env(&base, &home, &tool, "http://127.0.0.1:7897");
        assert_eq!(
            env.get("PATH").unwrap(),
            &format!("{}/.local/bin:/usr/bin:/bin", home.display())
        );
        assert_eq!(env.get("PYTHONUNBUFFERED").unwrap(), "1");
        assert_eq!(env.get("TERM").unwrap(), "dumb");
        assert_eq!(env.get("http_proxy").unwrap(), "http://127.0.0.1:7897");
        assert_eq!(env.get("HTTPS_PROXY").unwrap(), "http://127.0.0.1:7897");
        // strip_proxy 会删掉全部 8 个代理变量（即使原来有）
        let mut base2 = base.clone();
        base2.insert("HTTP_PROXY".into(), "http://orig".into());
        base2.insert("TERM".into(), "xterm".into());
        let strip_tool = json!({"id": "t", "strip_proxy": true});
        let env2 = prepare_env(&base2, &home, &strip_tool, "http://p");
        for k in [
            "http_proxy",
            "https_proxy",
            "all_proxy",
            "ftp_proxy",
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "FTP_PROXY",
        ] {
            assert!(!env2.contains_key(k), "{} 应被删除", k);
        }
        assert_eq!(env2.get("TERM").unwrap(), "xterm");
        // 已有代理时不覆盖
        let env3 = prepare_env(&base2, &home, &tool, "http://new");
        assert_eq!(env3.get("HTTP_PROXY").unwrap(), "http://orig");
        assert!(!env3.contains_key("http_proxy"));
    }
}

//! 仓库根与状态目录布局（与旧 toolkit.py 一致）。
use std::ffi::CStr;
use std::path::PathBuf;

use crate::util::abspath_lexical;

#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
    pub home: PathBuf,
    pub state: PathBuf,
    pub logs: PathBuf,
}

impl Paths {
    pub fn from_env(root: PathBuf) -> Paths {
        let home = home_dir();
        let state_base = match std::env::var_os("XDG_STATE_HOME") {
            Some(v) if !v.is_empty() => PathBuf::from(v),
            _ => home.join(".local/state"),
        };
        let state = state_base.join("ctf-toolkit");
        let logs = state.join("logs");
        Paths {
            root,
            home,
            state,
            logs,
        }
    }

    /// 测试/内部使用：显式指定 root/home/state。
    pub fn custom(root: PathBuf, home: PathBuf, state: PathBuf) -> Paths {
        let logs = state.join("logs");
        Paths {
            root,
            home,
            state,
            logs,
        }
    }

    pub fn history_file(&self) -> PathBuf {
        self.state.join("history.jsonl")
    }
}

pub fn home_dir() -> PathBuf {
    if let Some(h) = std::env::var_os("HOME") {
        return PathBuf::from(h);
    }
    unsafe {
        let pw = libc::getpwuid(libc::getuid());
        if !pw.is_null() {
            return PathBuf::from(CStr::from_ptr((*pw).pw_dir).to_string_lossy().into_owned());
        }
    }
    PathBuf::from("/")
}

/// 仓库根查找：TOOLKIT_ROOT → 可执行文件祖先里的 tools.toml → 编译期仓库根。
pub fn find_root() -> PathBuf {
    if let Some(p) = std::env::var_os("TOOLKIT_ROOT") {
        let pb = PathBuf::from(p);
        return canonicalize_or(pb);
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors().skip(1) {
            if anc.join("tools.toml").is_file() {
                return canonicalize_or(anc.to_path_buf());
            }
        }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for anc in manifest.ancestors() {
        if anc.join("tools.toml").is_file() {
            return canonicalize_or(anc.to_path_buf());
        }
    }
    canonicalize_or(manifest)
}

pub fn canonicalize_or(p: PathBuf) -> PathBuf {
    std::fs::canonicalize(&p).unwrap_or_else(|_| {
        abspath_lexical(
            &p,
            &std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
        )
    })
}

//! 磁盘日志裁剪与尾部读取（与 toolkit.py trim_log_file/tail_lines 等价）。
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::util::py_splitlines;

pub const TAIL_READ_BYTES: u64 = 8 * 1024 * 1024;
pub const TRUNC_MARK: &[u8] = "[… 前部输出已丢弃（磁盘日志上限）…]\n".as_bytes();

/// 磁盘日志超限时只保留最后 keep_bytes，按行边界切（宁可多丢半行），原子替换。
/// 与 Python 一致：所有 I/O 错误静默吞掉。
pub fn trim_log_file(path: &Path, max_bytes: u64, keep_bytes: u64) {
    let _ = trim_log_file_inner(path, max_bytes, keep_bytes);
}

fn trim_log_file_inner(path: &Path, max_bytes: u64, keep_bytes: u64) -> io::Result<()> {
    let size = fs::metadata(path)?.len();
    if size <= max_bytes {
        return Ok(());
    }
    let mut f = File::open(path)?;
    let start = size.saturating_sub(keep_bytes);
    f.seek(SeekFrom::Start(start))?;
    let mut tail = Vec::new();
    f.read_to_end(&mut tail)?;
    if let Some(pos) = tail.iter().position(|&b| b == b'\n') {
        tail.drain(..=pos);
    }
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = path.with_file_name(format!("{}.tmp", file_name));
    let res = (|| -> io::Result<()> {
        let mut tf = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&tmp)?;
        tf.write_all(TRUNC_MARK)?;
        tf.write_all(&tail)?;
        tf.flush()?;
        drop(tf);
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res
}

/// 只读日志尾部：最多 max_bytes 字节、最多 max_lines 行。
pub fn tail_lines(path: &Path, max_bytes: u64, max_lines: usize) -> io::Result<Vec<String>> {
    let size = fs::metadata(path)?.len();
    let mut f = File::open(path)?;
    let cut = size > max_bytes;
    if cut {
        f.seek(SeekFrom::Start(size - max_bytes))?;
    }
    let mut data = Vec::new();
    f.read_to_end(&mut data)?;
    if cut {
        if let Some(pos) = data.iter().position(|&b| b == b'\n') {
            data.drain(..=pos);
        }
    }
    let text = String::from_utf8_lossy(&data);
    let mut lines = py_splitlines(&text);
    if max_lines > 0 && lines.len() > max_lines {
        lines.drain(..lines.len() - max_lines);
    }
    Ok(lines)
}

//! Single-ledger snapshots for the desktop runtime. Destination files are
//! self-contained databases, never raw copies of a live WAL's main file.
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rusqlite::{
    backup::{Backup, StepResult},
    Connection, OpenFlags,
};

use crate::{LedgerError, LedgerResult};

pub const ROLLING_LIMIT: usize = 12;
const UPGRADE: &str = "z1-before-upgrade-v1.db";
const PREFIX: &str = "z1-rolling-";

fn invalid(message: &str) -> LedgerError {
    LedgerError::InvalidArgument(message.into())
}

fn io_step(step: &'static str) -> impl FnOnce(std::io::Error) -> LedgerError {
    move |err| LedgerError::Io(std::io::Error::new(err.kind(), format!("{step}: {err}")))
}

/// One permanent rollback point per existing ledger before this schema revision.
/// Do not create a missing database. The caller decides whether first run is valid.
pub fn before_upgrade(source: &Path) -> LedgerResult<Option<PathBuf>> {
    if !source.try_exists()? {
        return Ok(None);
    }
    let target = source.with_file_name("backups").join(UPGRADE);
    if target.try_exists()? {
        if !target.is_file() || target.metadata()?.len() < 512 {
            return Err(invalid("invalid pre-upgrade snapshot"));
        }
        return Ok(None);
    }
    copy_ledger(source, &target, false)?;
    Ok(Some(target))
}

/// Called by one sequential worker. Keep only our own generations and never
/// evict a previous good snapshot to make room for an unverified new one.
pub fn rolling(source: &Path, extra_eth: bool) -> LedgerResult<Option<PathBuf>> {
    let dir = source.with_file_name("backups");
    let mut generations = Vec::new();
    if dir.try_exists()? {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(number) = name
                .to_str()
                .and_then(|n| n.strip_prefix(PREFIX))
                .and_then(|n| n.strip_suffix(".db"))
                .filter(|n| n.len() == 20 && n.bytes().all(|c| c.is_ascii_digit()))
                .and_then(|n| n.parse::<u64>().ok())
            else {
                continue;
            };
            if entry.file_type()?.is_file() {
                generations.push((number, entry.path()));
            }
        }
    }
    generations.sort_unstable();
    let next = generations
        .last()
        .map_or(0, |v| v.0)
        .checked_add(1)
        .ok_or_else(|| invalid("snapshot generation exhausted"))?;
    let target = dir.join(format!("{PREFIX}{next:020}.db"));
    if !copy_ledger(source, &target, extra_eth)? {
        return Ok(None);
    }
    let excess = (generations.len() + 1).saturating_sub(ROLLING_LIMIT);
    for (_, old) in generations.into_iter().take(excess) {
        fs::remove_file(old)?;
    }
    Ok(Some(target))
}

/// Create a permanent, self-contained verified archive snapshot of a retired bot ledger
/// under `<db_dir>/backups/archived/<clean_label>-<YYYYMMDDTHHMMSSmmmZ>.db` before wiping.
pub fn archive_retired(source: &Path, label: &str) -> LedgerResult<PathBuf> {
    if !source.try_exists()? {
        return Err(invalid("source ledger does not exist"));
    }
    let clean: String = label
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(32)
        .collect();
    let stem = if clean.is_empty() {
        "eth_bot".to_string()
    } else {
        clean
    };
    let dir = source.with_file_name("backups").join("archived");
    let ts = chrono::Utc::now().format("%Y%m%dT%H%M%S%3fZ");
    let mut target = dir.join(format!("{stem}-{ts}.db"));
    if target.try_exists()? {
        let mut found = None;
        for suffix in 1..=100u32 {
            let candidate = dir.join(format!("{stem}-{ts}-{suffix}.db"));
            if !candidate.try_exists()? {
                found = Some(candidate);
                break;
            }
        }
        target = found.ok_or_else(|| invalid("archive filename collision"))?;
    }
    copy_ledger(source, &target, false)?;
    Ok(target)
}

/// Remove only the private staging files created by this call on failure.
struct Staging(PathBuf);
impl Drop for Staging {
    fn drop(&mut self) {
        for suffix in ["", "-journal", "-wal", "-shm"] {
            let mut file = self.0.as_os_str().to_owned();
            file.push(suffix);
            let _ = fs::remove_file(file);
        }
    }
}

fn copy_ledger(source: &Path, target: &Path, extra_eth: bool) -> LedgerResult<bool> {
    let mut reader = Connection::open_with_flags(
        source,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    reader.busy_timeout(Duration::from_secs(2))?;
    // A separate read transaction pins a consistent snapshot even during active
    // writes. No lock on LedgerStore or the trading engine is held here.
    let read = reader.transaction()?;
    read.prepare("SELECT 1 FROM lots LIMIT 1")?;
    if extra_eth
        && !read.query_row(
            "SELECT EXISTS(SELECT 1 FROM meta WHERE key='eth_max_qty' AND value<>'')",
            [],
            |row| row.get::<_, bool>(0),
        )?
    {
        return Ok(false);
    }
    let dir = target
        .parent()
        .ok_or_else(|| invalid("invalid backup directory"))?;
    fs::create_dir_all(dir).map_err(io_step("create backup folder"))?;
    let name = format!(
        ".z1-{}-{}.part",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    );
    let temp = dir.join(name);
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    drop(opts.open(&temp).map_err(io_step("prepare snapshot"))?);
    let stage = Staging(temp);
    let mut out = Connection::open_with_flags(&stage.0, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    out.execute_batch("PRAGMA synchronous=FULL;")?;
    {
        let transfer = Backup::new(&read, &mut out)?;
        let start = Instant::now();
        loop {
            match transfer.step(256)? {
                StepResult::Done => break,
                StepResult::More => (),
                StepResult::Busy | StepResult::Locked => {
                    std::thread::sleep(Duration::from_millis(20))
                }
                _ => return Err(invalid("unexpected SQLite backup status")),
            }
            if start.elapsed() > Duration::from_secs(30) {
                return Err(invalid("snapshot copy timed out"));
            }
        }
    }
    read.commit()?;
    // A WAL source may have copied the WAL flag. Force a self-contained file.
    let mode: String = out.query_row("PRAGMA journal_mode=DELETE", [], |row| row.get(0))?;
    let result: String = out.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    if mode != "delete" || result != "ok" {
        return Err(invalid("SQLite backup verification failed"));
    }
    out.close().map_err(|(_, err)| err)?;
    OpenOptions::new()
        .write(true)
        .open(&stage.0)
        .map_err(io_step("reopen snapshot"))?
        .sync_all()
        .map_err(io_step("flush snapshot"))?;
    if target.try_exists()? {
        return Err(invalid("snapshot already exists"));
    }
    fs::rename(&stage.0, target).map_err(io_step("publish snapshot"))?;
    #[cfg(unix)]
    fs::File::open(dir)?.sync_all()?;
    Ok(true)
}

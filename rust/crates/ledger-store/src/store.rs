use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{backup::Backup, params, Connection, OpenFlags, OptionalExtension, Row};
use rust_decimal::Decimal;
use sha2::{Digest, Sha256};

use crate::analytics::compute_ledger_analytics_with_contract;
use crate::error::{LedgerError, LedgerResult};
use crate::models::{
    AuditEvent, CapitalAdjustment, CapitalEventRow, EquitySnapshotRow, EventRow, LedgerAnalytics,
    LedgerSummary, LotRecord, LotStatus, MatchedTradeRow, SeenTradeInput,
};

fn utc_now_str() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn utc_now_ms() -> i64 {
    Utc::now().timestamp_millis()
}

fn round_dp(val: f64, decimals: i32) -> f64 {
    let factor = 10_f64.powi(decimals);
    (val * factor).round() / factor
}

fn notional_usd(qty: f64, price: f64, contract_size_usd: Option<f64>) -> f64 {
    match contract_size_usd {
        Some(cs) if cs.is_finite() && cs > 0.0 => qty * cs,
        _ => qty * price,
    }
}

fn coinm_gross_pnl_coin(
    qty: f64,
    entry_price: f64,
    exit_or_mark_price: f64,
    contract_size_usd: f64,
) -> f64 {
    if qty > 0.0
        && entry_price > 0.0
        && exit_or_mark_price > 0.0
        && contract_size_usd > 0.0
        && entry_price.is_finite()
        && exit_or_mark_price.is_finite()
    {
        qty * contract_size_usd * (1.0 / entry_price - 1.0 / exit_or_mark_price)
    } else {
        0.0
    }
}

/// Thread-safe SQLite WAL Ledger matching Python `Z1Ledger` 1:1 + append-only `audit_events`.
pub struct LedgerStore {
    db_path: PathBuf,
    bot_prefix: String,
    contract_size_usd: Option<f64>,
    default_capital_usdc: f64,
    conn: Mutex<Connection>,
}

impl LedgerStore {
    pub fn open(db_path: impl AsRef<Path>, bot_prefix: impl Into<String>) -> LedgerResult<Self> {
        Self::open_with_options(db_path, bot_prefix, None, 750.0)
    }

    /// Open a ledger with explicit COIN-M inverse contract size (`Some(10.0)` for `SOLUSD_PERP`,
    /// `None` for USD-M linear contracts) and initial capital base default for newly created DBs.
    pub fn open_with_options(
        db_path: impl AsRef<Path>,
        bot_prefix: impl Into<String>,
        contract_size_usd: Option<f64>,
        default_capital_usdc: f64,
    ) -> LedgerResult<Self> {
        let path = db_path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let prefix = bot_prefix.into().trim().to_string();
        if prefix.is_empty() {
            return Err(LedgerError::InvalidArgument(
                "bot_prefix must be non-empty".into(),
            ));
        }
        if let Some(cs) = contract_size_usd {
            if !cs.is_finite() || cs <= 0.0 {
                return Err(LedgerError::InvalidArgument(
                    "contract_size_usd must be finite and positive".into(),
                ));
            }
        }
        // An unallocated ETH slot must not receive a copy of the primary capital.
        let default_cap = if default_capital_usdc == 0.0 && prefix.starts_with("Z1E00") {
            0.0
        } else if default_capital_usdc.is_finite() && default_capital_usdc >= 1.0 {
            default_capital_usdc
        } else {
            750.0
        };
        let conn = Connection::open(&path)?;
        let store = Self {
            db_path: path,
            bot_prefix: prefix,
            contract_size_usd,
            default_capital_usdc: default_cap,
            conn: Mutex::new(conn),
        };
        store.init_schema()?;
        Ok(store)
    }

    /// Open an existing SQLite ledger in strict read-only mode (used for archived sleeve rollups).
    /// Never writes, creates WAL files, or mutates schema on the archived database.
    pub fn open_readonly(
        db_path: impl AsRef<Path>,
        bot_prefix: impl Into<String>,
        contract_size_usd: Option<f64>,
    ) -> LedgerResult<Self> {
        let path = db_path.as_ref().to_path_buf();
        if !path.is_file() {
            return Err(LedgerError::InvalidArgument(format!(
                "Archived ledger not found: {}",
                path.display()
            )));
        }
        let prefix = bot_prefix.into().trim().to_string();
        if prefix.is_empty() {
            return Err(LedgerError::InvalidArgument(
                "bot_prefix must be non-empty".into(),
            ));
        }
        let conn = Connection::open_with_flags(
            &path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        conn.busy_timeout(Duration::from_secs(5))?;
        Ok(Self {
            db_path: path,
            bot_prefix: prefix,
            contract_size_usd,
            default_capital_usdc: 0.0,
            conn: Mutex::new(conn),
        })
    }

    #[must_use]
    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    #[must_use]
    pub fn bot_prefix(&self) -> &str {
        &self.bot_prefix
    }

    #[must_use]
    pub const fn contract_size_usd(&self) -> Option<f64> {
        self.contract_size_usd
    }

    #[must_use]
    pub const fn is_coinm(&self) -> bool {
        self.contract_size_usd.is_some()
    }

    /// Return total row count in `lots` table (used to decide whether to seed an empty paper DB).
    pub fn lot_count(&self) -> LedgerResult<usize> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM lots", [], |r| r.get(0))?;
        Ok(count.max(0) as usize)
    }

    /// List user-defined secondary index names in the SQLite schema for verification.
    pub fn index_names(&self) -> LedgerResult<Vec<String>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let mut stmt =
            conn.prepare("SELECT name FROM sqlite_master WHERE type='index' AND name LIKE 'idx_%' ORDER BY name ASC")?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Safely copy a consistent snapshot from a read-only legacy SQLite DB (e.g. live Python
    /// `data/live_z1/state.db`) into this ledger via SQLite's online Backup API without ever
    /// opening the source database for writing. Returns `Ok(true)` if synced, `Ok(false)` if skipped.
    pub fn sync_from_readonly_source(&self, source_path: impl AsRef<Path>) -> LedgerResult<bool> {
        let src = source_path.as_ref();
        if !src.exists() {
            return Ok(false);
        }
        if let (Ok(c_src), Ok(c_dst)) = (
            std::fs::canonicalize(src),
            std::fs::canonicalize(&self.db_path),
        ) {
            if c_src == c_dst {
                return Ok(false);
            }
        }

        let src_conn = Connection::open_with_flags(
            src,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        src_conn.busy_timeout(Duration::from_secs(5))?;

        {
            let mut dst_conn = self.conn.lock().expect("ledger mutex poisoned");
            let backup = Backup::new(&src_conn, &mut dst_conn)?;
            backup.run_to_completion(250, Duration::from_millis(2), None)?;
        }
        // Re-ensure Rust-specific tables (e.g. `audit_events`) exist even if source was an older Python DB.
        self.init_schema()?;
        Ok(true)
    }

    fn init_schema(&self) -> LedgerResult<()> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        conn.execute_batch(
            "
            PRAGMA journal_mode=WAL;
            PRAGMA synchronous=FULL;
            PRAGMA busy_timeout=5000;
            CREATE TABLE IF NOT EXISTS meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS lots (
                lot_id INTEGER PRIMARY KEY AUTOINCREMENT,
                client_buy_id TEXT UNIQUE NOT NULL,
                buy_order_id TEXT DEFAULT '',
                target_buy_price REAL NOT NULL,
                target_qty REAL NOT NULL,
                avg_entry_price REAL DEFAULT 0.0,
                filled_buy_qty REAL DEFAULT 0.0,
                buy_fee_usd REAL DEFAULT 0.0,
                tp_price REAL DEFAULT 0.0,
                client_sell_id TEXT DEFAULT '',
                sell_order_id TEXT DEFAULT '',
                filled_sell_qty REAL DEFAULT 0.0,
                avg_exit_price REAL DEFAULT 0.0,
                sell_fee_usd REAL DEFAULT 0.0,
                realized_pnl_usd REAL DEFAULT 0.0,
                status TEXT NOT NULL,
                created_utc TEXT NOT NULL,
                updated_utc TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS seen_trades (
                trade_id TEXT PRIMARY KEY,
                order_id TEXT NOT NULL,
                client_order_id TEXT DEFAULT '',
                lot_id INTEGER DEFAULT 0,
                side TEXT NOT NULL,
                qty REAL NOT NULL,
                price REAL NOT NULL,
                quote_qty REAL DEFAULT 0.0,
                commission REAL NOT NULL,
                realized_pnl REAL NOT NULL,
                is_maker INTEGER DEFAULT 1,
                trade_time_ms INTEGER DEFAULT 0,
                recorded_utc TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS equity_snapshots (
                snap_id INTEGER PRIMARY KEY AUTOINCREMENT,
                ts_ms INTEGER NOT NULL,
                ts_utc TEXT NOT NULL,
                eth_price REAL NOT NULL,
                bot_realized_cf REAL NOT NULL,
                bot_unrealized_pnl REAL NOT NULL,
                bot_equity_delta REAL NOT NULL,
                open_qty REAL NOT NULL,
                pending_buy_qty REAL NOT NULL,
                inventory_cost_usd REAL NOT NULL,
                pending_buy_usd REAL NOT NULL,
                cap_usd REAL NOT NULL
            );
            CREATE TABLE IF NOT EXISTS events (
                event_id INTEGER PRIMARY KEY AUTOINCREMENT,
                ts_utc TEXT NOT NULL,
                level TEXT NOT NULL,
                code TEXT NOT NULL,
                message TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS guardian_transfers (
                transfer_id INTEGER PRIMARY KEY AUTOINCREMENT,
                ts_utc TEXT NOT NULL,
                mode TEXT NOT NULL,
                route TEXT NOT NULL,
                asset TEXT NOT NULL,
                amount REAL NOT NULL,
                trigger_reason TEXT NOT NULL,
                uni_mmr REAL DEFAULT 0.0,
                available_before REAL DEFAULT 0.0,
                tran_id_1 TEXT DEFAULT '',
                tran_id_2 TEXT DEFAULT '',
                status TEXT NOT NULL,
                error TEXT DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS capital_events (
                event_id INTEGER PRIMARY KEY AUTOINCREMENT,
                ts_ms INTEGER NOT NULL,
                ts_utc TEXT NOT NULL,
                mode TEXT NOT NULL,
                delta_usdc REAL NOT NULL,
                capital_before_usdc REAL NOT NULL,
                capital_after_usdc REAL NOT NULL,
                note TEXT DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS audit_events (
                audit_id INTEGER PRIMARY KEY AUTOINCREMENT,
                ts_ms INTEGER NOT NULL,
                ts_utc TEXT NOT NULL,
                mode TEXT NOT NULL,
                event_type TEXT NOT NULL,
                client_order_id TEXT DEFAULT '',
                symbol TEXT DEFAULT '',
                decision TEXT NOT NULL,
                reason TEXT DEFAULT '',
                payload_json TEXT DEFAULT '{}'
            );
            CREATE INDEX IF NOT EXISTS idx_lots_status ON lots(status, lot_id DESC);
            CREATE INDEX IF NOT EXISTS idx_lots_client_sell_id ON lots(client_sell_id);
            CREATE INDEX IF NOT EXISTS idx_equity_snapshots_ts_ms ON equity_snapshots(ts_ms DESC);
            CREATE INDEX IF NOT EXISTS idx_seen_trades_order_id ON seen_trades(order_id);
            ",
        )?;

        let seen_cols = table_columns(&conn, "seen_trades")?;
        for (col, ddl) in [
            ("client_order_id", "TEXT DEFAULT ''"),
            ("lot_id", "INTEGER DEFAULT 0"),
            ("quote_qty", "REAL DEFAULT 0.0"),
            ("is_maker", "INTEGER DEFAULT 1"),
            ("trade_time_ms", "INTEGER DEFAULT 0"),
        ] {
            if !seen_cols.contains(col) {
                conn.execute(
                    &format!("ALTER TABLE seen_trades ADD COLUMN {col} {ddl}"),
                    [],
                )?;
            }
        }

        let lot_cols = table_columns(&conn, "lots")?;
        if !lot_cols.contains("model_spec") {
            conn.execute("ALTER TABLE lots ADD COLUMN model_spec TEXT DEFAULT ''", [])?;
        }

        let default_cap_str =
            if (self.default_capital_usdc - self.default_capital_usdc.round()).abs() < 1e-9 {
                format!("{}", self.default_capital_usdc.round() as i64)
            } else {
                format!("{:.2}", self.default_capital_usdc)
            };
        conn.execute(
            "INSERT OR IGNORE INTO meta(key, value) VALUES('initial_capital_usdc', ?1)",
            params![default_cap_str],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO meta(key, value) VALUES('next_seq', '1')",
            [],
        )?;
        Ok(())
    }

    /// 1:1 parity with `Z1Ledger.model_tag`.
    #[must_use]
    pub fn model_tag(model_spec: &str) -> String {
        if let Some(rest) = model_spec.strip_prefix("ID:") {
            return rest.to_string();
        }
        let signal = model_spec.split('@').next().unwrap_or_default().trim();
        if matches!(signal, "tf5m:spring_hooke_45_-0.5_0.6" | "B206" | "B-206") {
            return "B206".to_string();
        }
        if matches!(signal, "tf5m:ema_13_55" | "B529" | "B-529") {
            return "B529".to_string();
        }
        if matches!(signal, "tf30m:rsi_trend_28_50_50" | "B280" | "B-280") {
            return "B280".to_string();
        }
        if matches!(signal, "rsi_trend_28_50_50" | "B129" | "B-129") {
            return "B129".to_string();
        }
        if matches!(signal, "reynolds_lam_30_0.45" | "B179" | "B-179") {
            return "B179".to_string();
        }
        if matches!(signal, "tf5m:choppiness_grid_20_50" | "B927" | "B-927") {
            return "B927".to_string();
        }
        if matches!(signal, "B560" | "B-560")
            || model_spec.starts_with("tf30m:rsi_trend_21_50_50@asym_vol_45_2.4_5.0_0.2_1.4")
        {
            return "B560".to_string();
        }
        if matches!(signal, "B428" | "B-428")
            || model_spec == "tf30m:rsi_trend_21_50_50"
            || model_spec.starts_with("tf30m:rsi_trend_21_50_50@")
        {
            return "B428".to_string();
        }
        if model_spec.is_empty() || model_spec == "UNKNOWN" {
            return "UNK".to_string();
        }
        let digest = Sha256::digest(model_spec.as_bytes());
        format!("S{}", &hex::encode(digest)[..4])
    }

    /// Earliest recorded BUY execution time (ms) for a lot, used as the TP time-decay hold origin.
    pub fn first_buy_trade_ms(&self, lot_id: i64) -> LedgerResult<Option<i64>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let v: Option<i64> = conn.query_row(
            "SELECT MIN(trade_time_ms) FROM seen_trades WHERE lot_id=?1 AND UPPER(side)='BUY' AND trade_time_ms > 0",
            params![lot_id],
            |r| r.get(0),
        )?;
        Ok(v)
    }

    pub fn get_meta(&self, key: &str, default: &str) -> LedgerResult<String> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let val: Option<String> = conn
            .query_row("SELECT value FROM meta WHERE key=?1", params![key], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(val.unwrap_or_else(|| default.to_string()))
    }

    pub fn set_meta(&self, key: &str, value: &str) -> LedgerResult<()> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        conn.execute(
            "INSERT INTO meta(key, value) VALUES(?1, ?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// Generate monotonic, Binance-compliant `<= 36` char `clientOrderId` prefixed by `bot_prefix`.
    pub fn next_client_id(
        &self,
        suffix: &str,
        model_spec: &str,
        price: Option<Decimal>,
    ) -> LedgerResult<String> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let seq: u64 = conn
            .query_row("SELECT value FROM meta WHERE key='next_seq'", [], |r| {
                let s: String = r.get(0)?;
                Ok(s.parse::<u64>().unwrap_or(1))
            })
            .optional()?
            .unwrap_or(1);

        let cid = match price {
            None => format!("{}_{seq:06}_{suffix}", self.bot_prefix),
            Some(px) => {
                let norm = px.normalize().to_string().replace('.', "p");
                let intent = if suffix == "BUY" { "E" } else { "X" };
                format!(
                    "{}_{}_{intent}{norm}_{seq:x}_{suffix}",
                    self.bot_prefix,
                    Self::model_tag(model_spec)
                )
            }
        };
        if cid.len() > 36
            || !cid
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err(LedgerError::InvalidArgument(format!(
                "generated client_order_id {cid:?} violates exchange format limits"
            )));
        }
        if !model_spec.is_empty() {
            let meta_key = format!("model_spec_{}", Self::model_tag(model_spec));
            conn.execute(
                "INSERT OR IGNORE INTO meta(key, value) VALUES(?1, ?2)",
                params![meta_key, model_spec],
            )?;
        }
        conn.execute(
            "UPDATE meta SET value=?1 WHERE key='next_seq'",
            params![(seq + 1).to_string()],
        )?;
        Ok(cid)
    }

    /// Allocate an unused ledger exactly once. No network operations or fund transfers.
    pub fn allocate_eth_bot(
        &self,
        model_tag: &str,
        max_qty: &str,
        capital: f64,
    ) -> LedgerResult<()> {
        if !self.bot_prefix.starts_with("Z1E00") || !capital.is_finite() || capital < 1.0 {
            return Err(LedgerError::InvalidArgument(
                "Invalid ETH allocation".into(),
            ));
        }
        let mut conn = self.conn.lock().expect("ledger mutex poisoned");
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let busy: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM lots) OR EXISTS(SELECT 1 FROM meta WHERE key='eth_max_qty')",
            [],
            |row| row.get(0),
        )?;
        if busy {
            return Err(LedgerError::InvalidArgument(
                "ETH ledger already in use".into(),
            ));
        }
        let amount = format!("{capital:.2}");
        for (key, value) in [
            ("active_model", model_tag),
            ("initial_capital_usdc", amount.as_str()),
            ("eth_max_qty", max_qty),
        ] {
            tx.execute("INSERT INTO meta(key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![key,value])?;
        }
        tx.execute(
            "INSERT INTO capital_events(ts_ms,ts_utc,mode,delta_usdc,capital_before_usdc,capital_after_usdc,note)
             VALUES(?1,?2,'SET',?3,0,?3,'ETH bot capital base')",
            params![utc_now_ms(),utc_now_str(),round_dp(capital,2)],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Safely archive a retired secondary ETH ledger (`Z1E00*`) into `backups/archived/` and
    /// reset the slot back to an empty, unallocated ledger while preserving `eth_slot_prefix`
    /// and `next_seq` so future recycled orders never collide with historical `clientOrderId`s.
    ///
    /// Fail-closed: refuses primary/non-ETH ledgers, unallocated slots, and any ledger with
    /// active lots (`OPEN_BUY`, `HOLDING`, `OPEN_TP`).
    pub fn retire_eth_bot(&self, archive_label: &str) -> LedgerResult<PathBuf> {
        if !self.bot_prefix.starts_with("Z1E00") {
            return Err(LedgerError::InvalidArgument(
                "Only secondary ETH bots (Z1E00*) can be retired".into(),
            ));
        }
        let mut conn = self.conn.lock().expect("ledger mutex poisoned");
        let allocated: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM meta WHERE key='eth_max_qty' AND value<>'')",
            [],
            |row| row.get(0),
        )?;
        if !allocated {
            return Err(LedgerError::InvalidArgument(
                "ETH ledger is not configured".into(),
            ));
        }
        let active_lots: i64 = conn.query_row(
            "SELECT COUNT(*) FROM lots WHERE status IN ('OPEN_BUY','HOLDING','OPEN_TP')",
            [],
            |row| row.get(0),
        )?;
        if active_lots > 0 {
            return Err(LedgerError::InvalidArgument(format!(
                "Cannot retire ETH bot with {active_lots} active lot(s)"
            )));
        }

        // Archive a self-contained verified snapshot BEFORE mutating any table.
        // Holding `self.conn` with no active write transaction lets SQLite WAL's reader
        // capture a consistent snapshot while preventing concurrent writers on this store.
        let backup_path = crate::backup::archive_retired(&self.db_path, archive_label)?;

        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let active_recheck: i64 = tx.query_row(
            "SELECT COUNT(*) FROM lots WHERE status IN ('OPEN_BUY','HOLDING','OPEN_TP')",
            [],
            |row| row.get(0),
        )?;
        if active_recheck > 0 {
            return Err(LedgerError::InvalidArgument(format!(
                "Cannot retire ETH bot with {active_recheck} active lot(s)"
            )));
        }
        for table in [
            "lots",
            "seen_trades",
            "equity_snapshots",
            "events",
            "guardian_transfers",
            "capital_events",
            "audit_events",
        ] {
            tx.execute(&format!("DELETE FROM {table}"), [])?;
        }
        tx.execute(
            "DELETE FROM meta WHERE key NOT IN ('eth_slot_prefix', 'next_seq')",
            [],
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO meta(key, value) VALUES('next_seq', '1')",
            [],
        )?;
        tx.execute(
            "INSERT INTO meta(key, value) VALUES('initial_capital_usdc', '0') ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [],
        )?;
        tx.commit()?;
        Ok(backup_path)
    }

    /// Capture a verified standalone archive snapshot without wiping the live database.
    /// Used when archiving primary/standalone sleeves whose underlying slot remains mounted.
    pub fn archive_snapshot_only(&self, archive_label: &str) -> LedgerResult<PathBuf> {
        let _conn = self.conn.lock().expect("ledger mutex poisoned");
        crate::backup::archive_retired(&self.db_path, archive_label)
    }

    /// Restore a previously archived SQLite ledger into an unconfigured secondary ETH slot
    /// (`Z1E00*`) so the owner can resume a model's historical performance cleanly without
    /// duplicating P/L in the Master Portfolio.
    ///
    /// Preserves the target slot's `eth_slot_prefix` and monotonically advances `next_seq`
    /// past both the target slot's and archive's sequence counters so Binance `clientOrderId`s
    /// never collide.
    pub fn restore_from_archive(
        &self,
        archive_db_path: &Path,
        model_tag: &str,
        max_qty: &str,
        capital: f64,
    ) -> LedgerResult<()> {
        if !self.bot_prefix.starts_with("Z1E00") || !capital.is_finite() || capital < 1.0 {
            return Err(LedgerError::InvalidArgument(
                "Invalid ETH archive restore target or capital".into(),
            ));
        }
        if !archive_db_path.is_file() {
            return Err(LedgerError::InvalidArgument(format!(
                "Archive snapshot not found: {}",
                archive_db_path.display()
            )));
        }

        let current_seq: u64 = {
            let conn = self.conn.lock().expect("ledger mutex poisoned");
            let busy: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM lots) OR EXISTS(SELECT 1 FROM meta WHERE key='eth_max_qty' AND value<>'')",
                [],
                |row| row.get(0),
            )?;
            if busy {
                return Err(LedgerError::InvalidArgument(
                    "ETH ledger slot is already in use".into(),
                ));
            }
            conn.query_row("SELECT value FROM meta WHERE key='next_seq'", [], |row| {
                row.get::<_, String>(0)
            })
            .optional()?
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(1)
        };

        let src_conn = Connection::open_with_flags(
            archive_db_path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        src_conn.busy_timeout(Duration::from_secs(5))?;
        let active_in_archive: i64 = src_conn
            .query_row(
                "SELECT COUNT(*) FROM lots WHERE status IN ('OPEN_BUY','HOLDING','OPEN_TP')",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if active_in_archive > 0 {
            return Err(LedgerError::InvalidArgument(format!(
                "Archive snapshot contains {active_in_archive} active lot(s) and cannot be resumed"
            )));
        }
        let archived_seq: u64 = src_conn
            .query_row("SELECT value FROM meta WHERE key='next_seq'", [], |row| {
                row.get::<_, String>(0)
            })
            .optional()?
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(1);

        {
            let mut dst_conn = self.conn.lock().expect("ledger mutex poisoned");
            let backup = Backup::new(&src_conn, &mut dst_conn)?;
            backup.run_to_completion(250, Duration::from_millis(2), None)?;
        }
        self.init_schema()?;

        let safe_seq = current_seq.max(archived_seq).saturating_add(10);
        let amount = format!("{capital:.2}");
        let mut conn = self.conn.lock().expect("ledger mutex poisoned");
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let prev_cap: f64 = tx
            .query_row(
                "SELECT value FROM meta WHERE key='initial_capital_usdc'",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);
        for (key, value) in [
            ("eth_slot_prefix", self.bot_prefix.as_str()),
            ("next_seq", &safe_seq.to_string()),
            ("active_model", model_tag),
            ("initial_capital_usdc", amount.as_str()),
            ("eth_max_qty", max_qty),
        ] {
            tx.execute(
                "INSERT INTO meta(key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                params![key, value],
            )?;
        }
        tx.execute(
            "INSERT INTO capital_events(ts_ms,ts_utc,mode,delta_usdc,capital_before_usdc,capital_after_usdc,note)
             VALUES(?1,?2,'SET',?3,?4,?5,'Resumed from archived sleeve')",
            params![
                utc_now_ms(),
                utc_now_str(),
                round_dp(capital - prev_cap, 2),
                round_dp(prev_cap, 2),
                round_dp(capital, 2)
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn list_equity_snapshots(&self, limit: usize) -> LedgerResult<Vec<EquitySnapshotRow>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT snap_id, ts_ms, ts_utc, eth_price, bot_realized_cf, bot_unrealized_pnl, \
                    bot_equity_delta, open_qty, pending_buy_qty, inventory_cost_usd, \
                    pending_buy_usd, cap_usd \
             FROM equity_snapshots ORDER BY ts_ms ASC, snap_id ASC",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(EquitySnapshotRow {
                    snap_id: r.get(0)?,
                    ts_ms: r.get(1)?,
                    ts_utc: r.get(2)?,
                    eth_price: r.get(3)?,
                    bot_realized_cf: r.get(4)?,
                    bot_unrealized_pnl: r.get(5)?,
                    bot_equity_delta: r.get(6)?,
                    open_qty: r.get(7)?,
                    pending_buy_qty: r.get(8)?,
                    inventory_cost_usd: r.get(9)?,
                    pending_buy_usd: r.get(10)?,
                    cap_usd: r.get(11)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        if limit == 0 || rows.len() <= limit {
            return Ok(rows);
        }
        let start = rows.len() - limit;
        Ok(rows[start..].to_vec())
    }

    pub fn get_capital_base_usdc(&self) -> LedgerResult<f64> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        self.capital_on(&conn)
    }

    fn capital_on(&self, conn: &Connection) -> LedgerResult<f64> {
        let raw: String = conn
            .query_row(
                "SELECT value FROM meta WHERE key='initial_capital_usdc'",
                [],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or_else(|| format!("{:.2}", self.default_capital_usdc));
        let parsed = raw.parse::<f64>().unwrap_or(self.default_capital_usdc);
        if parsed.is_finite() && parsed > 0.0 {
            Ok(parsed)
        } else {
            Ok(self.default_capital_usdc)
        }
    }

    pub fn adjust_capital(
        &self,
        amount_usdc: f64,
        mode: &str,
        note: &str,
        ts_ms: Option<i64>,
    ) -> LedgerResult<CapitalAdjustment> {
        let op = mode.trim().to_ascii_lowercase();
        if op != "add" && op != "set" {
            return Err(LedgerError::InvalidArgument(
                "mode must be 'add' or 'set'".into(),
            ));
        }
        if !amount_usdc.is_finite() {
            return Err(LedgerError::InvalidArgument(
                "amount_usdc must be finite".into(),
            ));
        }
        let clean_note: String = note.trim().chars().take(120).collect();
        let now_utc = utc_now_str();
        let now_ms = ts_ms.unwrap_or_else(utc_now_ms);

        // Keep the read, balance, history and event in the same durable commit.
        let mut conn = self.conn.lock().expect("ledger mutex poisoned");
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let before = self.capital_on(&tx)?;
        let (after, delta) = if op == "add" {
            if amount_usdc.abs() < 1e-9 {
                return Err(LedgerError::InvalidArgument(
                    "amount_usdc must be non-zero when adding capital".into(),
                ));
            }
            (before + amount_usdc, amount_usdc)
        } else {
            if amount_usdc <= 0.0 {
                return Err(LedgerError::InvalidArgument(
                    "amount_usdc must be positive when setting capital".into(),
                ));
            }
            (amount_usdc, amount_usdc - before)
        };
        if !after.is_finite() || after < 1.0 {
            return Err(LedgerError::InvalidArgument(
                "resulting bot capital base must be >= 1.00 USDC".into(),
            ));
        }
        let before_r = round_dp(before, 2);
        let after_r = round_dp(after, 2);
        let delta_r = round_dp(delta, 2);

        tx.execute(
            "INSERT INTO meta(key, value) VALUES('initial_capital_usdc', ?1) \
                 ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![format!("{after_r:.2}")],
        )?;
        tx.execute(
            "INSERT INTO capital_events(\
                    ts_ms, ts_utc, mode, delta_usdc, capital_before_usdc, capital_after_usdc, note\
                 ) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                now_ms,
                now_utc,
                op.to_ascii_uppercase(),
                delta_r,
                before_r,
                after_r,
                clean_note
            ],
        )?;
        let sign = if delta_r >= 0.0 { "+" } else { "" };
        tx.execute(
            "INSERT INTO events(ts_utc, level, code, message) VALUES(?1, 'INFO', 'CAPITAL_UPDATED', ?2)",
            params![utc_now_str(), format!(
                "Bot capital base {}: ${before_r:.2} -> ${after_r:.2} ({sign}{delta_r:.2} USDC)",
                op.to_ascii_uppercase()
            )],
        )?;
        tx.commit()?;
        Ok(CapitalAdjustment {
            ts_ms: now_ms,
            ts_utc: now_utc,
            mode: op.to_ascii_uppercase(),
            delta_usdc: delta_r,
            capital_before_usdc: before_r,
            capital_after_usdc: after_r,
            note: clean_note,
        })
    }

    pub fn create_open_buy(
        &self,
        client_buy_id: &str,
        buy_order_id: &str,
        target_buy_price: f64,
        target_qty: f64,
        model_spec: &str,
    ) -> LedgerResult<i64> {
        let now = utc_now_str();
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        conn.execute(
            "INSERT INTO lots(\
                client_buy_id, buy_order_id, target_buy_price, target_qty, status, model_spec, created_utc, updated_utc\
             ) VALUES(?1, ?2, ?3, ?4, 'OPEN_BUY', ?5, ?6, ?6)",
            params![
                client_buy_id,
                buy_order_id,
                target_buy_price,
                target_qty,
                model_spec,
                now
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update_buy_order_id(&self, lot_id: i64, buy_order_id: &str) -> LedgerResult<()> {
        let now = utc_now_str();
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let n = conn.execute(
            "UPDATE lots SET buy_order_id=?1, updated_utc=?2 WHERE lot_id=?3",
            params![buy_order_id, now, lot_id],
        )?;
        if n == 0 {
            return Err(LedgerError::LotNotFound(lot_id));
        }
        Ok(())
    }

    /// Record the cumulative minimum executed quantity without releasing the
    /// OPEN_BUY reservation. Only an exact terminal status may promote this lot.
    pub fn observe_partial_buy(
        &self,
        lot_id: i64,
        client_id: &str,
        order_id: &str,
        filled_qty: f64,
    ) -> LedgerResult<bool> {
        if order_id.is_empty() || !filled_qty.is_finite() || filled_qty <= 0.0 {
            return Err(LedgerError::InvalidArgument("invalid partial BUY".into()));
        }
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        Ok(conn.execute(
            "UPDATE lots SET filled_buy_qty=?1, updated_utc=?2
             WHERE lot_id=?3 AND status='OPEN_BUY' AND client_buy_id=?4 AND buy_order_id=?5
             AND filled_buy_qty < ?1 AND ?1 <= target_qty",
            params![filled_qty, utc_now_str(), lot_id, client_id, order_id],
        )? == 1)
    }

    pub fn mark_buy_filled(
        &self,
        lot_id: i64,
        filled_qty: f64,
        avg_price: f64,
        buy_fee_usd: f64,
    ) -> LedgerResult<()> {
        let now = utc_now_str();
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let n = conn.execute(
            "UPDATE lots SET filled_buy_qty=?1, avg_entry_price=?2, buy_fee_usd=?3, status='HOLDING', updated_utc=?4
             WHERE lot_id=?5 AND status IN ('OPEN_BUY','CANCELED') AND filled_buy_qty <= ?1",
            params![filled_qty, avg_price, buy_fee_usd, now, lot_id],
        )?;
        if n == 0 {
            return Err(LedgerError::LotNotFound(lot_id));
        }
        Ok(())
    }

    pub fn mark_buy_canceled(&self, lot_id: i64) -> LedgerResult<()> {
        let now = utc_now_str();
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let n = conn.execute(
            "UPDATE lots SET status='CANCELED', updated_utc=?1 WHERE lot_id=?2
             AND status='OPEN_BUY' AND filled_buy_qty=0",
            params![now, lot_id],
        )?;
        if n == 0 {
            return Err(LedgerError::LotNotFound(lot_id));
        }
        Ok(())
    }

    /// Reserve the client's TP identifier before sending. A pending request stays HOLDING
    /// until the venue acknowledges it, including across a process restart.
    pub fn reserve_tp_submission(
        &self,
        lot_id: i64,
        cid: &str,
        price: f64,
        qty: f64,
    ) -> LedgerResult<bool> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        Ok(conn.execute(
            "UPDATE lots SET client_sell_id=?1, sell_order_id='', tp_price=?2, updated_utc=?3
             WHERE lot_id=?4 AND status='HOLDING' AND COALESCE(client_sell_id,'')=''
             AND ABS(filled_buy_qty-filled_sell_qty-?5)<0.000000001",
            params![cid, price, utc_now_str(), lot_id, qty],
        )? == 1)
    }

    pub fn confirm_tp_submission(
        &self,
        lot_id: i64,
        cid: &str,
        order_id: &str,
    ) -> LedgerResult<bool> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        Ok(conn.execute(
            "UPDATE lots SET sell_order_id=?1, status=CASE WHEN status='CLOSED' THEN status ELSE 'OPEN_TP' END, updated_utc=?2
             WHERE lot_id=?3 AND client_sell_id=?4 AND status IN ('HOLDING','OPEN_TP','CLOSED')",
            params![order_id, utc_now_str(), lot_id, cid],
        )? == 1)
    }

    pub fn attach_tp_order(
        &self,
        lot_id: i64,
        client_sell_id: &str,
        sell_order_id: &str,
        tp_price: f64,
    ) -> LedgerResult<()> {
        let now = utc_now_str();
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let n = conn.execute(
            "UPDATE lots SET client_sell_id=?1, sell_order_id=?2, tp_price=?3, status='OPEN_TP', updated_utc=?4 WHERE lot_id=?5",
            params![client_sell_id, sell_order_id, tp_price, now, lot_id],
        )?;
        if n == 0 {
            return Err(LedgerError::LotNotFound(lot_id));
        }
        Ok(())
    }

    /// A late REST or WS cancellation must never release a replacement or reopen a closed lot.
    /// An empty exchange ID only matches an outstanding reservation without an acknowledgement.
    pub fn clear_tp_if_current(
        &self,
        lot_id: i64,
        cid: &str,
        order_id: &str,
    ) -> LedgerResult<bool> {
        if cid.is_empty() {
            return Ok(false);
        }
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        Ok(conn.execute(
            "UPDATE lots SET client_sell_id='', sell_order_id='', status='HOLDING', updated_utc=?1
             WHERE lot_id=?2 AND client_sell_id=?3 AND COALESCE(sell_order_id,'')=?4
             AND status IN ('OPEN_TP','HOLDING') AND filled_buy_qty > filled_sell_qty",
            params![utc_now_str(), lot_id, cid, order_id],
        )? == 1)
    }

    pub fn clear_tp_order(&self, lot_id: i64) -> LedgerResult<()> {
        let lot = self
            .get_lot(lot_id)?
            .ok_or(LedgerError::LotNotFound(lot_id))?;
        if self.clear_tp_if_current(lot_id, &lot.client_sell_id, &lot.sell_order_id)? {
            Ok(())
        } else {
            Err(LedgerError::InvalidArgument(format!(
                "no current TP for lot {lot_id}"
            )))
        }
    }

    pub fn mark_tp_filled(
        &self,
        lot_id: i64,
        filled_sell_qty: f64,
        avg_exit_price: f64,
        sell_fee_usd: f64,
    ) -> LedgerResult<f64> {
        let now = utc_now_str();
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let row: Option<(f64, f64, f64, f64, f64, f64)> = conn
            .query_row(
                "SELECT filled_buy_qty, avg_entry_price, buy_fee_usd, filled_sell_qty, avg_exit_price, sell_fee_usd \
                 FROM lots WHERE lot_id=?1",
                params![lot_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
            )
            .optional()?;
        let Some((buy_qty, avg_entry, buy_fee, prev_sold, prev_exit, prev_sell_fee)) = row else {
            return Err(LedgerError::LotNotFound(lot_id));
        };

        let total_sold = prev_sold + filled_sell_qty;
        let weighted_exit = if total_sold > 1e-12 {
            (prev_sold * prev_exit + filled_sell_qty * avg_exit_price) / total_sold
        } else {
            avg_exit_price
        };
        let total_sell_fee = prev_sell_fee + sell_fee_usd;
        let realized = if let Some(cs) = self.contract_size_usd {
            // COIN-M inverse: fees (`buy_fee`, `total_sell_fee`) are denominated in base coin (e.g. SOL).
            // Net realized coin PnL is converted to USD equivalent at `weighted_exit` for `realized_pnl_usd`.
            let gross_coin = coinm_gross_pnl_coin(total_sold, avg_entry, weighted_exit, cs);
            let net_coin = gross_coin - buy_fee - total_sell_fee;
            if weighted_exit > 0.0 && weighted_exit.is_finite() {
                net_coin * weighted_exit
            } else {
                0.0
            }
        } else {
            let gross = (weighted_exit - avg_entry) * total_sold;
            gross - buy_fee - total_sell_fee
        };
        let closed = total_sold + 1e-9 >= buy_qty;
        let next_status = if closed { "CLOSED" } else { "HOLDING" };

        conn.execute(
            "UPDATE lots SET filled_sell_qty=?1, avg_exit_price=?2, sell_fee_usd=?3, realized_pnl_usd=?4, \
             status=?5, client_sell_id=CASE WHEN ?6 THEN client_sell_id ELSE '' END, \
             sell_order_id=CASE WHEN ?6 THEN sell_order_id ELSE '' END, updated_utc=?7 WHERE lot_id=?8",
            params![
                total_sold,
                weighted_exit,
                total_sell_fee,
                realized,
                next_status,
                closed,
                now,
                lot_id
            ],
        )?;
        Ok(realized)
    }

    /// Idempotent trade_id insertion: returns `Ok(true)` if new, `Ok(false)` if already seen.
    pub fn record_seen_trade(&self, trade: &SeenTradeInput) -> LedgerResult<bool> {
        let now = utc_now_str();
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let inserted = conn.execute(
            "INSERT OR IGNORE INTO seen_trades(\
                trade_id, order_id, client_order_id, lot_id, side, qty, price, quote_qty, \
                commission, realized_pnl, is_maker, trade_time_ms, recorded_utc\
             ) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                trade.trade_id,
                trade.order_id,
                trade.client_order_id,
                trade.lot_id,
                trade.side,
                trade.qty,
                trade.price,
                trade.quote_qty,
                trade.commission,
                trade.realized_pnl,
                i32::from(trade.is_maker),
                trade.trade_time_ms,
                now
            ],
        )?;
        Ok(inserted > 0)
    }

    /// Check whether `trade_id` is already present in `seen_trades` without mutating the database.
    pub fn has_seen_trade(&self, trade_id: &str) -> LedgerResult<bool> {
        if trade_id.is_empty() {
            return Ok(false);
        }
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM seen_trades WHERE trade_id=?1)",
            params![trade_id],
            |r| r.get(0),
        )?;
        Ok(exists)
    }

    /// Sum recorded commissions in `seen_trades` for `(order_id, side)`.
    pub fn sum_order_commission(&self, order_id: &str, side: &str) -> LedgerResult<f64> {
        if order_id.is_empty() {
            return Ok(0.0);
        }
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let total: f64 = conn.query_row(
            "SELECT COALESCE(SUM(commission), 0.0) FROM seen_trades WHERE order_id=?1 AND UPPER(side)=UPPER(?2)",
            params![order_id, side],
            |r| r.get(0),
        )?;
        Ok(total)
    }

    /// Sum recorded executed quantities in `seen_trades` for `(order_id, side)`.
    pub fn sum_order_qty(&self, order_id: &str, side: &str) -> LedgerResult<f64> {
        if order_id.is_empty() {
            return Ok(0.0);
        }
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let total: f64 = conn.query_row(
            "SELECT COALESCE(SUM(qty), 0.0) FROM seen_trades WHERE order_id=?1 AND UPPER(side)=UPPER(?2)",
            params![order_id, side],
            |r| r.get(0),
        )?;
        Ok(total)
    }

    pub fn list_lots(&self, statuses: Option<&[LotStatus]>) -> LedgerResult<Vec<LotRecord>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let sql = match statuses {
            None | Some([]) => "SELECT * FROM lots ORDER BY lot_id DESC".to_string(),
            Some(list) => {
                let quoted: Vec<String> =
                    list.iter().map(|s| format!("'{}'", s.as_str())).collect();
                format!(
                    "SELECT * FROM lots WHERE status IN ({}) ORDER BY lot_id DESC",
                    quoted.join(",")
                )
            }
        };
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt
            .query_map([], row_to_lot)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn get_lot(&self, lot_id: i64) -> LedgerResult<Option<LotRecord>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let row = conn
            .query_row(
                "SELECT * FROM lots WHERE lot_id=?1",
                params![lot_id],
                row_to_lot,
            )
            .optional()?;
        Ok(row)
    }

    pub fn find_lot_by_client_buy_id(
        &self,
        client_buy_id: &str,
    ) -> LedgerResult<Option<LotRecord>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let row = conn
            .query_row(
                "SELECT * FROM lots WHERE client_buy_id=?1",
                params![client_buy_id],
                row_to_lot,
            )
            .optional()?;
        Ok(row)
    }

    pub fn find_lot_by_client_sell_id(
        &self,
        client_sell_id: &str,
    ) -> LedgerResult<Option<LotRecord>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let row = conn
            .query_row(
                "SELECT * FROM lots WHERE client_sell_id=?1 ORDER BY lot_id DESC LIMIT 1",
                params![client_sell_id],
                row_to_lot,
            )
            .optional()?;
        Ok(row)
    }

    /// Idempotently adopt an exchange-side orphan bot BUY order so restart/reconcile never duplicates orders.
    pub fn adopt_orphan_buy_lot(
        &self,
        client_buy_id: &str,
        buy_order_id: &str,
        price: f64,
        qty: f64,
        model_spec: &str,
    ) -> LedgerResult<Option<i64>> {
        if self.find_lot_by_client_buy_id(client_buy_id)?.is_some() {
            return Ok(None);
        }
        let lot_id = self.create_open_buy(client_buy_id, buy_order_id, price, qty, model_spec)?;
        Ok(Some(lot_id))
    }

    /// Always retains ALL active lots (`OPEN_BUY`, `HOLDING`, `OPEN_TP`) plus latest `closed_limit` CLOSED lots
    /// (never truncated by CANCELED rows).
    pub fn list_snapshot_lots(&self, closed_limit: usize) -> LedgerResult<Vec<LotRecord>> {
        let mut active = self.list_lots(Some(&[
            LotStatus::OpenBuy,
            LotStatus::Holding,
            LotStatus::OpenTp,
        ]))?;
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let mut stmt =
            conn.prepare("SELECT * FROM lots WHERE status='CLOSED' ORDER BY lot_id DESC LIMIT ?1")?;
        let closed = stmt
            .query_map(params![closed_limit as i64], row_to_lot)?
            .collect::<Result<Vec<_>, _>>()?;
        active.extend(closed);
        active.sort_by_key(|a| std::cmp::Reverse(a.lot_id));
        Ok(active)
    }

    pub fn list_matched_trades(&self, limit: usize) -> LedgerResult<Vec<MatchedTradeRow>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT trade_id, order_id, client_order_id, lot_id, side, qty, price, \
                    quote_qty, commission, realized_pnl, is_maker, trade_time_ms, recorded_utc \
             FROM seen_trades \
             ORDER BY CASE WHEN trade_time_ms > 0 THEN trade_time_ms ELSE 0 END DESC, rowid DESC \
             LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(MatchedTradeRow {
                    trade_id: r.get(0)?,
                    order_id: r.get(1)?,
                    client_order_id: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    lot_id: r.get::<_, Option<i64>>(3)?.unwrap_or(0),
                    side: r.get(4)?,
                    qty: r.get(5)?,
                    price: r.get(6)?,
                    quote_qty: r.get::<_, Option<f64>>(7)?.unwrap_or(0.0),
                    commission: r.get(8)?,
                    realized_pnl: r.get(9)?,
                    is_maker: r.get::<_, Option<i32>>(10)?.unwrap_or(1),
                    trade_time_ms: r.get::<_, Option<i64>>(11)?.unwrap_or(0),
                    recorded_utc: r.get(12)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_equity_snapshot(
        &self,
        ts_ms: i64,
        eth_price: f64,
        _max_open_qty: f64,
        _zone_low: f64,
        _zone_high: f64,
        min_interval_ms: i64,
        force: bool,
    ) -> LedgerResult<bool> {
        if !eth_price.is_finite() || eth_price <= 0.0 {
            return Ok(false);
        }
        {
            let conn = self.conn.lock().expect("ledger mutex poisoned");
            let last: Option<(i64, f64)> = conn
                .query_row(
                    "SELECT ts_ms, eth_price FROM equity_snapshots ORDER BY snap_id DESC LIMIT 1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            if !force {
                if let Some((last_ts, last_px)) = last {
                    let dt = ts_ms.saturating_sub(last_ts);
                    let px_move = (eth_price - last_px).abs() / last_px.max(1e-9);
                    if dt < min_interval_ms && px_move < 0.0025 {
                        return Ok(false);
                    }
                }
            }
        }

        let summary = self.summary(eth_price)?;
        let active = self.list_lots(Some(&[
            LotStatus::OpenBuy,
            LotStatus::Holding,
            LotStatus::OpenTp,
        ]))?;
        let mut inv_cost_usd = 0.0;
        let mut pending_buy_usd = 0.0;
        let mut unr_pnl = 0.0;
        for lot in &active {
            match lot.status.as_str() {
                "OPEN_BUY" => {
                    pending_buy_usd +=
                        notional_usd(lot.target_qty, lot.target_buy_price, self.contract_size_usd);
                }
                "HOLDING" | "OPEN_TP" => {
                    let rem = (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0);
                    inv_cost_usd += notional_usd(rem, lot.avg_entry_price, self.contract_size_usd);
                    if let Some(cs) = self.contract_size_usd {
                        let lot_coin =
                            coinm_gross_pnl_coin(rem, lot.avg_entry_price, eth_price, cs);
                        unr_pnl += lot_coin * eth_price;
                    } else if lot.avg_entry_price > 0.0 {
                        unr_pnl += (eth_price - lot.avg_entry_price) * rem;
                    }
                }
                _ => {}
            }
        }
        let open_qty = summary.bot_open_qty;
        let pending_buy_qty = summary.bot_pending_buy_qty;
        let realized_cf = summary.bot_realized_cashflow;
        let cap_usd = self.get_capital_base_usdc()?;
        let ts_utc = DateTime::from_timestamp_millis(ts_ms)
            .map(|dt| dt.to_rfc3339_opts(SecondsFormat::Secs, true))
            .unwrap_or_else(utc_now_str);

        let conn = self.conn.lock().expect("ledger mutex poisoned");
        conn.execute(
            "INSERT INTO equity_snapshots(\
                ts_ms, ts_utc, eth_price, bot_realized_cf, bot_unrealized_pnl, bot_equity_delta, \
                open_qty, pending_buy_qty, inventory_cost_usd, pending_buy_usd, cap_usd\
             ) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                ts_ms,
                ts_utc,
                eth_price,
                realized_cf,
                unr_pnl,
                realized_cf + unr_pnl,
                open_qty,
                pending_buy_qty,
                inv_cost_usd,
                pending_buy_usd,
                cap_usd
            ],
        )?;
        Ok(true)
    }

    pub fn analytics(
        &self,
        current_price: f64,
        max_open_qty: f64,
        zone_low: f64,
        zone_high: f64,
        bin_size: f64,
    ) -> LedgerResult<LedgerAnalytics> {
        let lots = {
            let conn = self.conn.lock().expect("ledger mutex poisoned");
            let mut stmt = conn.prepare("SELECT * FROM lots ORDER BY lot_id ASC")?;
            let rows = stmt
                .query_map([], row_to_lot)?
                .collect::<Result<Vec<_>, _>>()?;
            rows
        };
        let trades = {
            let conn = self.conn.lock().expect("ledger mutex poisoned");
            let mut stmt = conn.prepare(
                "SELECT trade_id, order_id, client_order_id, lot_id, side, qty, price, \
                        quote_qty, commission, realized_pnl, is_maker, trade_time_ms, recorded_utc \
                 FROM seen_trades ORDER BY rowid ASC",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(MatchedTradeRow {
                        trade_id: r.get(0)?,
                        order_id: r.get(1)?,
                        client_order_id: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                        lot_id: r.get::<_, Option<i64>>(3)?.unwrap_or(0),
                        side: r.get(4)?,
                        qty: r.get(5)?,
                        price: r.get(6)?,
                        quote_qty: r.get::<_, Option<f64>>(7)?.unwrap_or(0.0),
                        commission: r.get(8)?,
                        realized_pnl: r.get(9)?,
                        is_maker: r.get::<_, Option<i32>>(10)?.unwrap_or(1),
                        trade_time_ms: r.get::<_, Option<i64>>(11)?.unwrap_or(0),
                        recorded_utc: r.get(12)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            rows
        };
        let snaps = {
            let conn = self.conn.lock().expect("ledger mutex poisoned");
            let mut stmt = conn.prepare(
                "SELECT snap_id, ts_ms, ts_utc, eth_price, bot_realized_cf, bot_unrealized_pnl, \
                        bot_equity_delta, open_qty, pending_buy_qty, inventory_cost_usd, \
                        pending_buy_usd, cap_usd \
                 FROM equity_snapshots ORDER BY ts_ms ASC, snap_id ASC",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(EquitySnapshotRow {
                        snap_id: r.get(0)?,
                        ts_ms: r.get(1)?,
                        ts_utc: r.get(2)?,
                        eth_price: r.get(3)?,
                        bot_realized_cf: r.get(4)?,
                        bot_unrealized_pnl: r.get(5)?,
                        bot_equity_delta: r.get(6)?,
                        open_qty: r.get(7)?,
                        pending_buy_qty: r.get(8)?,
                        inventory_cost_usd: r.get(9)?,
                        pending_buy_usd: r.get(10)?,
                        cap_usd: r.get(11)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            rows
        };
        let cap_base = self.get_capital_base_usdc()?;
        let cap_events = self.list_capital_events(25)?;
        Ok(compute_ledger_analytics_with_contract(
            &lots,
            &trades,
            &snaps,
            cap_events,
            cap_base,
            current_price,
            max_open_qty,
            zone_low,
            zone_high,
            bin_size,
            self.contract_size_usd,
        ))
    }

    /// Exact 1:1 parity with Python `Z1Ledger.summary(current_price)`, using `idx_lots_status`
    /// so historical `CANCELED` rows are never scanned or heap-allocated on hot market ticks.
    pub fn summary(&self, current_price: f64) -> LedgerResult<LedgerSummary> {
        let active = self.list_lots(Some(&[
            LotStatus::OpenBuy,
            LotStatus::Holding,
            LotStatus::OpenTp,
        ]))?;
        let (closed_count, realized_cf, realized_cf_coin) = {
            let conn = self.conn.lock().expect("ledger mutex poisoned");
            if let Some(cs) = self.contract_size_usd {
                let (cnt, cf, cf_coin): (i64, f64, f64) = conn.query_row(
                    "SELECT COUNT(*), COALESCE(SUM(realized_pnl_usd), 0.0), \
                            COALESCE(SUM(CASE WHEN avg_entry_price > 0.0 AND avg_exit_price > 0.0 \
                            THEN (filled_sell_qty * ?1 * (1.0 / avg_entry_price - 1.0 / avg_exit_price)) - buy_fee_usd - sell_fee_usd \
                            ELSE 0.0 END), 0.0) \
                     FROM lots WHERE status='CLOSED'",
                    params![cs],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )?;
                (cnt.max(0) as usize, cf, cf_coin)
            } else {
                let (cnt, cf): (i64, f64) = conn.query_row(
                    "SELECT COUNT(*), COALESCE(SUM(realized_pnl_usd), 0.0) FROM lots WHERE status='CLOSED'",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                (cnt.max(0) as usize, cf, 0.0)
            }
        };

        let mut open_qty = 0.0;
        let mut pending_buy_qty = 0.0;
        let mut unr_pnl = 0.0;
        let mut unr_pnl_coin = 0.0;
        let mut open_buy_count = 0usize;
        let mut open_tp_count = 0usize;
        let mut holding_count = 0usize;

        for lot in &active {
            match lot.status.as_str() {
                "OPEN_BUY" => {
                    pending_buy_qty += lot.target_qty;
                    open_buy_count += 1;
                }
                "HOLDING" | "OPEN_TP" => {
                    let rem = (lot.filled_buy_qty - lot.filled_sell_qty).max(0.0);
                    open_qty += rem;
                    if current_price > 0.0 && lot.avg_entry_price > 0.0 {
                        if let Some(cs) = self.contract_size_usd {
                            let lot_coin =
                                coinm_gross_pnl_coin(rem, lot.avg_entry_price, current_price, cs);
                            unr_pnl_coin += lot_coin;
                            unr_pnl += lot_coin * current_price;
                        } else {
                            unr_pnl += (current_price - lot.avg_entry_price) * rem;
                        }
                    }
                    if lot.status == "OPEN_TP" {
                        open_tp_count += 1;
                    } else {
                        holding_count += 1;
                    }
                }
                _ => {}
            }
        }

        Ok(LedgerSummary {
            bot_open_qty: round_dp(open_qty, 6),
            bot_pending_buy_qty: round_dp(pending_buy_qty, 6),
            bot_committed_qty: round_dp(open_qty + pending_buy_qty, 6),
            bot_unrealized_pnl: round_dp(unr_pnl, 4),
            bot_realized_cashflow: round_dp(realized_cf, 4),
            bot_unrealized_pnl_coin: round_dp(unr_pnl_coin, 6),
            bot_realized_cf_coin: round_dp(realized_cf_coin, 6),
            closed_trades: closed_count,
            open_buy_orders: open_buy_count,
            open_tp_orders: open_tp_count,
            holding_lots: holding_count,
        })
    }

    pub fn list_capital_events(&self, limit: usize) -> LedgerResult<Vec<CapitalEventRow>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT event_id, ts_ms, ts_utc, mode, delta_usdc, capital_before_usdc, capital_after_usdc, note \
             FROM capital_events ORDER BY event_id DESC LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(CapitalEventRow {
                    event_id: r.get(0)?,
                    ts_ms: r.get(1)?,
                    ts_utc: r.get(2)?,
                    mode: r.get(3)?,
                    delta_usdc: r.get(4)?,
                    capital_before_usdc: r.get(5)?,
                    capital_after_usdc: r.get(6)?,
                    note: r.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn log_event(&self, level: &str, code: &str, message: &str) -> LedgerResult<()> {
        let now = utc_now_str();
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        conn.execute(
            "INSERT INTO events(ts_utc, level, code, message) VALUES(?1, ?2, ?3, ?4)",
            params![now, level, code, message],
        )?;
        Ok(())
    }

    pub fn recent_events(&self, limit: usize) -> LedgerResult<Vec<EventRow>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT event_id, ts_utc, level, code, message FROM events ORDER BY event_id DESC LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(EventRow {
                    event_id: r.get(0)?,
                    ts_utc: r.get(1)?,
                    level: r.get(2)?,
                    code: r.get(3)?,
                    message: r.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Append an immutable RiskGate / Shadow / Execution audit record (`audit_events` is append-only).
    #[allow(clippy::too_many_arguments)]
    pub fn append_audit_event(
        &self,
        mode: &str,
        event_type: &str,
        client_order_id: &str,
        symbol: &str,
        decision: &str,
        reason: &str,
        payload_json: &str,
    ) -> LedgerResult<i64> {
        let now_ms = utc_now_ms();
        let now_utc = utc_now_str();
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        conn.execute(
            "INSERT INTO audit_events(\
                ts_ms, ts_utc, mode, event_type, client_order_id, symbol, decision, reason, payload_json\
             ) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                now_ms,
                now_utc,
                mode,
                event_type,
                client_order_id,
                symbol,
                decision,
                reason,
                payload_json
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn recent_audit_events(&self, limit: usize) -> LedgerResult<Vec<AuditEvent>> {
        let conn = self.conn.lock().expect("ledger mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT audit_id, ts_ms, ts_utc, mode, event_type, client_order_id, symbol, decision, reason, payload_json \
             FROM audit_events ORDER BY audit_id DESC LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(AuditEvent {
                    audit_id: r.get(0)?,
                    ts_ms: r.get(1)?,
                    ts_utc: r.get(2)?,
                    mode: r.get(3)?,
                    event_type: r.get(4)?,
                    client_order_id: r.get(5)?,
                    symbol: r.get(6)?,
                    decision: r.get(7)?,
                    reason: r.get(8)?,
                    payload_json: r.get(9)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}

fn table_columns(conn: &Connection, table: &str) -> LedgerResult<HashSet<String>> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let cols = stmt
        .query_map([], |r| r.get::<_, String>(1))?
        .collect::<Result<HashSet<_>, _>>()?;
    Ok(cols)
}

fn row_to_lot(r: &Row<'_>) -> rusqlite::Result<LotRecord> {
    Ok(LotRecord {
        lot_id: r.get("lot_id")?,
        client_buy_id: r.get("client_buy_id")?,
        buy_order_id: r
            .get::<_, Option<String>>("buy_order_id")?
            .unwrap_or_default(),
        target_buy_price: r.get("target_buy_price")?,
        target_qty: r.get("target_qty")?,
        avg_entry_price: r.get::<_, Option<f64>>("avg_entry_price")?.unwrap_or(0.0),
        filled_buy_qty: r.get::<_, Option<f64>>("filled_buy_qty")?.unwrap_or(0.0),
        buy_fee_usd: r.get::<_, Option<f64>>("buy_fee_usd")?.unwrap_or(0.0),
        tp_price: r.get::<_, Option<f64>>("tp_price")?.unwrap_or(0.0),
        client_sell_id: r
            .get::<_, Option<String>>("client_sell_id")?
            .unwrap_or_default(),
        sell_order_id: r
            .get::<_, Option<String>>("sell_order_id")?
            .unwrap_or_default(),
        filled_sell_qty: r.get::<_, Option<f64>>("filled_sell_qty")?.unwrap_or(0.0),
        avg_exit_price: r.get::<_, Option<f64>>("avg_exit_price")?.unwrap_or(0.0),
        sell_fee_usd: r.get::<_, Option<f64>>("sell_fee_usd")?.unwrap_or(0.0),
        realized_pnl_usd: r.get::<_, Option<f64>>("realized_pnl_usd")?.unwrap_or(0.0),
        status: r.get("status")?,
        model_spec: r
            .get::<_, Option<String>>("model_spec")?
            .unwrap_or_default(),
        created_utc: r.get("created_utc")?,
        updated_utc: r.get("updated_utc")?,
    })
}

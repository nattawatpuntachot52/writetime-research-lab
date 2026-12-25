use std::{fs, path::Path};

use ledger_store::{
    backup::{before_upgrade, rolling, ROLLING_LIMIT},
    LedgerStore,
};
use rusqlite::{Connection, OpenFlags};
use tempfile::tempdir;

fn snapshot_capital(path: &Path) -> f64 {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let check: String = db
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .unwrap();
    assert_eq!(check, "ok");
    let mode: String = db
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "delete");
    db.query_row(
        "SELECT CAST(value AS REAL) FROM meta WHERE key='initial_capital_usdc'",
        [],
        |r| r.get(0),
    )
    .unwrap()
}

#[test]
fn backup_includes_wal_commits_and_excludes_uncommitted_writes() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("state.db");
    let store = LedgerStore::open(&db, "Z1B218").unwrap();
    store.adjust_capital(2600.0, "set", "test", None).unwrap();
    store.set_meta("active_model", "B280").unwrap();
    assert!(dir.path().join("state.db-wal").is_file());
    let other = Connection::open(&db).unwrap();
    other
        .execute_batch(
            "BEGIN IMMEDIATE; UPDATE meta SET value='9999' WHERE key='initial_capital_usdc'",
        )
        .unwrap();
    let saved = rolling(&db, false).unwrap().unwrap();
    other.execute_batch("ROLLBACK").unwrap();
    assert_eq!(snapshot_capital(&saved), 2600.0);
    assert_eq!(fs::read_dir(saved.parent().unwrap()).unwrap().count(), 1);
    // Independent recovery drill using only the published file.
    let restored = dir.path().join("restored.db");
    fs::copy(saved, &restored).unwrap();
    let recovered = LedgerStore::open(restored, "Z1B218").unwrap();
    assert_eq!(recovered.get_capital_base_usdc().unwrap(), 2600.0);
    assert_eq!(recovered.get_meta("active_model", "").unwrap(), "B280");
    assert_eq!(recovered.list_capital_events(3).unwrap().len(), 1);
}

#[test]
fn only_allocated_extras_roll_and_pinned_snapshot_survives_rotation() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("state.db");
    let store = LedgerStore::open_with_options(&db, "Z1E002", None, 0.0).unwrap();
    assert!(rolling(&db, true).unwrap().is_none());
    assert!(!dir.path().join("backups").exists());
    store.allocate_eth_bot("B529", "0.50", 300.0).unwrap();
    let pinned = before_upgrade(&db).unwrap().unwrap();
    let extra = pinned.with_file_name("z1-rolling-not-mine.db");
    fs::write(&extra, b"keep").unwrap();
    let mut paths = Vec::new();
    for i in 1..=ROLLING_LIMIT + 2 {
        store.adjust_capital(1.0, "add", "test", None).unwrap();
        let path = rolling(&db, true).unwrap().unwrap();
        assert_eq!(snapshot_capital(&path), 300.0 + i as f64);
        paths.push(path);
    }
    assert!(before_upgrade(&db).unwrap().is_none());
    assert_eq!(snapshot_capital(&pinned), 300.0);
    assert!(paths[..2].iter().all(|p| !p.exists()));
    assert!(paths[2..].iter().all(|p| p.is_file()));
    assert_eq!(fs::read(extra).unwrap(), b"keep");
    assert_eq!(
        fs::read_dir(pinned.parent().unwrap()).unwrap().count(),
        ROLLING_LIMIT + 2
    );
}

#[test]
fn missing_invalid_or_unwritable_inputs_never_publish_or_create_a_source() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("state.db");
    let folder = dir.path().join("backups");
    assert!(before_upgrade(&db).unwrap().is_none());
    assert!(rolling(&db, false).is_err());
    assert!(!db.exists());
    fs::write(&db, b"not a ledger").unwrap();
    assert!(before_upgrade(&db).is_err());
    assert!(!folder.exists());
    assert_eq!(fs::read(&db).unwrap(), b"not a ledger");
    let other = tempdir().unwrap();
    let real_db = other.path().join("state.db");
    let store = LedgerStore::open(&real_db, "Z1B218").unwrap();
    fs::write(other.path().join("backups"), b"existing file").unwrap();
    assert!(before_upgrade(&real_db).is_err());
    assert!(rolling(&real_db, false).is_err());
    assert_eq!(store.get_capital_base_usdc().unwrap(), 750.0);
}

#[test]
fn failed_capital_event_rolls_back_balance_and_history() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("state.db");
    let store = LedgerStore::open(&db, "Z1B218").unwrap();
    let control = Connection::open(&db).unwrap();
    control
        .execute_batch(
            "CREATE TRIGGER fail_event BEFORE INSERT ON events
      WHEN NEW.code='CAPITAL_UPDATED' BEGIN SELECT RAISE(ABORT,'synthetic logging failure'); END;",
        )
        .unwrap();
    assert!(store.adjust_capital(30.0, "add", "test", None).is_err());
    assert_eq!(store.get_capital_base_usdc().unwrap(), 750.0);
    assert!(store.list_capital_events(1).unwrap().is_empty());
    control.execute_batch("DROP TRIGGER fail_event").unwrap();
    store.adjust_capital(30.0, "add", "test", None).unwrap();
    assert_eq!(store.get_capital_base_usdc().unwrap(), 780.0);
    assert_eq!(store.list_capital_events(1).unwrap().len(), 1);
}

#[test]
fn retire_eth_bot_archives_verified_snapshot_and_preserves_prefix_and_next_seq() {
    let dir = tempdir().unwrap();

    // Primary ETH bot must NEVER be retired.
    let primary_db = dir.path().join("primary.db");
    let primary = LedgerStore::open(&primary_db, "Z1B218").unwrap();
    assert!(primary.retire_eth_bot("eth_z1").is_err());

    // Secondary ETH bot lifecycle: allocate -> trade -> block while active -> archive & recycle.
    let db = dir.path().join("state.db");
    let store = LedgerStore::open_with_options(&db, "Z1E002", None, 0.0).unwrap();
    store.set_meta("eth_slot_prefix", "Z1E002").unwrap();
    assert!(store.retire_eth_bot("eth_02").is_err()); // unconfigured

    store.allocate_eth_bot("B529", "0.50", 300.0).unwrap();
    let cid1 = store.next_client_id("BUY", "B529", None).unwrap();
    let lot1 = store
        .create_open_buy(&cid1, "1001", 1500.0, 0.02, "B529")
        .unwrap();
    // Active OPEN_BUY blocks retirement.
    assert!(store.retire_eth_bot("eth_02").is_err());
    store.mark_buy_filled(lot1, 0.02, 1500.0, 0.01).unwrap();
    // Active HOLDING blocks retirement.
    assert!(store.retire_eth_bot("eth_02").is_err());
    store
        .attach_tp_order(lot1, "Z1E002_B529_X1530_TP1", "1002", 1530.0)
        .unwrap();
    // Active OPEN_TP blocks retirement.
    assert!(store.retire_eth_bot("eth_02").is_err());
    store.mark_tp_filled(lot1, 0.02, 1530.0, 0.01).unwrap();

    // Advance next_seq once more to verify exact high-water mark preservation.
    let _cid2 = store.next_client_id("BUY", "B529", None).unwrap();
    let seq_before = store.get_meta("next_seq", "").unwrap();
    assert_eq!(seq_before, "3");

    let archive_path = store.retire_eth_bot("eth_02").unwrap();
    assert!(archive_path.is_file());
    assert_eq!(
        archive_path.parent().unwrap(),
        dir.path().join("backups").join("archived")
    );
    assert_eq!(snapshot_capital(&archive_path), 300.0);
    // Archived DB retains the historical closed lot.
    let archived_store = LedgerStore::open(&archive_path, "Z1E002").unwrap();
    assert_eq!(archived_store.lot_count().unwrap(), 1);
    assert_eq!(archived_store.get_meta("active_model", "").unwrap(), "B529");
    drop(archived_store);

    // Live DB is cleanly recycled while preserving eth_slot_prefix & next_seq!
    assert_eq!(store.lot_count().unwrap(), 0);
    assert_eq!(store.get_meta("eth_max_qty", "").unwrap(), "");
    assert_eq!(store.get_meta("active_model", "").unwrap(), "");
    assert_eq!(store.get_meta("initial_capital_usdc", "").unwrap(), "0");
    assert_eq!(store.get_meta("eth_slot_prefix", "").unwrap(), "Z1E002");
    assert_eq!(store.get_meta("next_seq", "").unwrap(), "3");

    // Re-allocation succeeds immediately and continues monotonic clientOrderId sequence.
    store.allocate_eth_bot("B280", "0.25", 200.0).unwrap();
    let cid_after = store.next_client_id("BUY", "B280", None).unwrap();
    assert!(
        cid_after.starts_with("Z1E002_000003_"),
        "expected next_seq=3 after recycle, got {cid_after}"
    );
    assert_ne!(cid_after, cid1);
}

use std::str::FromStr;

use ledger_store::{LedgerStore, LotStatus, SeenTradeInput};
use rust_decimal::Decimal;
use tempfile::tempdir;

#[test]
fn full_lot_lifecycle_idempotency_capital_and_audit() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("state.db");
    let store = LedgerStore::open(&db_path, "Z1B218").expect("open store");

    // 1. Capital base & audit log
    assert!((store.get_capital_base_usdc().unwrap() - 750.0).abs() < 1e-9);
    let adj = store
        .adjust_capital(
            1850.0,
            "add",
            "owner topup to 2600",
            Some(1_796_200_000_000),
        )
        .expect("adjust capital");
    assert!((adj.capital_after_usdc - 2600.0).abs() < 1e-9);
    assert_eq!(store.list_capital_events(10).unwrap().len(), 1);

    // 2. Monotonic descriptive clientOrderId matching Python Z1Ledger format
    let cid_buy = store
        .next_client_id(
            "BUY",
            "tf5m:spring_hooke_45_-0.5_0.6",
            Some(Decimal::from_str("1327.86").unwrap()),
        )
        .expect("cid_buy");
    assert_eq!(cid_buy, "Z1B218_B206_E1327p86_1_BUY");
    assert!(cid_buy.len() <= 36);

    // 3. OPEN_BUY -> HOLDING -> OPEN_TP -> CLOSED lifecycle
    let lot_id = store
        .create_open_buy(
            &cid_buy,
            "9001",
            1327.86,
            0.031,
            "tf5m:spring_hooke_45_-0.5_0.6",
        )
        .expect("create_open_buy");
    let sum1 = store.summary(1330.0).unwrap();
    assert_eq!(sum1.open_buy_orders, 1);
    assert!((sum1.bot_pending_buy_qty - 0.031).abs() < 1e-9);

    store
        .mark_buy_filled(lot_id, 0.031, 1327.86, 0.0082)
        .expect("mark_buy_filled");
    let sum2 = store.summary(1340.0).unwrap();
    assert_eq!(sum2.holding_lots, 1);
    assert!((sum2.bot_open_qty - 0.031).abs() < 1e-9);

    let cid_tp = store
        .next_client_id(
            &format!("TP{lot_id}"),
            "tf5m:spring_hooke_45_-0.5_0.6",
            Some(Decimal::from_str("1345.00").unwrap()),
        )
        .expect("cid_tp");
    assert!(cid_tp.starts_with("Z1B218_B206_X1345_2_TP"));
    store
        .attach_tp_order(lot_id, &cid_tp, "9002", 1345.00)
        .expect("attach_tp_order");
    assert_eq!(store.summary(1340.0).unwrap().open_tp_orders, 1);

    let realized = store
        .mark_tp_filled(lot_id, 0.031, 1345.00, 0.0083)
        .expect("mark_tp_filled");
    let expected_realized = (1345.00 - 1327.86) * 0.031 - 0.0082 - 0.0083;
    assert!((realized - expected_realized).abs() < 1e-6);

    let sum3 = store.summary(1345.0).unwrap();
    assert_eq!(sum3.closed_trades, 1);
    assert_eq!(sum3.open_tp_orders, 0);
    assert!((sum3.bot_realized_cashflow - expected_realized).abs() < 1e-4);

    // 4. Trade ID idempotency
    let trade = SeenTradeInput {
        trade_id: "TR-1001".into(),
        order_id: "9002".into(),
        client_order_id: cid_tp.clone(),
        lot_id,
        side: "SELL".into(),
        qty: 0.031,
        price: 1345.0,
        quote_qty: 41.695,
        commission: 0.0083,
        realized_pnl: realized,
        is_maker: true,
        trade_time_ms: 1_796_200_100_000,
    };
    assert!(store.record_seen_trade(&trade).unwrap());
    assert!(!store.record_seen_trade(&trade).unwrap());

    // 5. Append-only audit events & crash recovery reopen
    store
        .append_audit_event(
            "SHADOW",
            "RISK_EVAL",
            &cid_buy,
            "ETHUSDC",
            "APPROVED",
            "all invariants passed",
            r#"{"qty":"0.031"}"#,
        )
        .unwrap();
    drop(store);

    let reopened = LedgerStore::open(&db_path, "Z1B218").expect("reopen WAL store");
    assert_eq!(
        reopened
            .list_lots(Some(&[LotStatus::Closed]))
            .unwrap()
            .len(),
        1
    );
    assert_eq!(reopened.recent_audit_events(10).unwrap().len(), 1);
    assert!((reopened.get_capital_base_usdc().unwrap() - 2600.0).abs() < 1e-9);

    // 6. Read-only online backup sync clones full history to a separate shadow/paper DB
    let shadow_path = dir.path().join("shadow_mirror.db");
    let shadow_store = LedgerStore::open(&shadow_path, "Z1B218").expect("open shadow store");
    assert_eq!(shadow_store.lot_count().unwrap(), 0);
    assert!(shadow_store.sync_from_readonly_source(&db_path).unwrap());
    assert_eq!(shadow_store.lot_count().unwrap(), 1);
    assert!((shadow_store.get_capital_base_usdc().unwrap() - 2600.0).abs() < 1e-9);
    // Self-sync guard must safely no-op
    assert!(!shadow_store
        .sync_from_readonly_source(&shadow_path)
        .unwrap());
}

#[test]
fn coinm_inverse_lot_lifecycle_pnl_notional_and_analytics_parity() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("sol_state.db");
    let store =
        LedgerStore::open_with_options(&db_path, "Z1B428", Some(10.0), 600.0).expect("open coinm");

    assert_eq!(store.contract_size_usd(), Some(10.0));
    assert!(store.is_coinm());
    assert!((store.get_capital_base_usdc().unwrap() - 600.0).abs() < 1e-9);

    let cid_buy = store
        .next_client_id(
            "BUY",
            "tf30m:rsi_trend_21_50_50",
            Some(Decimal::from_str("60.00").unwrap()),
        )
        .expect("cid_buy");
    assert_eq!(cid_buy, "Z1B428_B428_E60_1_BUY");

    // 1 contract ($10 notional) bought @ $60.00 with 0.00003333 SOL maker fee (~0.02%)
    let lot_id = store
        .create_open_buy(&cid_buy, "7001", 60.0, 1.0, "tf30m:rsi_trend_21_50_50")
        .unwrap();
    let ana_pending = store.analytics(60.0, 30.0, 28.0, 120.0, 5.0).unwrap();
    // CRITICAL COIN-M CHECK: 1 contract pending buy is $10 notional, NOT $60!
    assert!((ana_pending.capital_utilization.pending_buy_usd - 10.0).abs() < 1e-6);

    let buy_fee_sol = (10.0 / 60.0) * 0.0002;
    store
        .mark_buy_filled(lot_id, 1.0, 60.0, buy_fee_sol)
        .unwrap();
    // Mark @ $61.50 -> unrealized coin PnL = 1 * 10 * (1/60 - 1/61.5) SOL, USD = coin * 61.5
    let expected_unr_coin = 10.0 * (1.0 / 60.0 - 1.0 / 61.5);
    let expected_unr_usd = expected_unr_coin * 61.5;
    let sum_hold = store.summary(61.5).unwrap();
    assert!((sum_hold.bot_open_qty - 1.0).abs() < 1e-9);
    assert!((sum_hold.bot_unrealized_pnl_coin - expected_unr_coin).abs() < 1e-5);
    assert!((sum_hold.bot_unrealized_pnl - expected_unr_usd).abs() < 1e-3);

    // Equity snapshot & analytics inventory cost MUST be $10 (NOT $60!)
    assert!(store
        .record_equity_snapshot(1_796_200_000_000, 61.5, 30.0, 28.0, 120.0, 0, true)
        .unwrap());
    let ana_hold = store.analytics(61.5, 30.0, 28.0, 120.0, 5.0).unwrap();
    assert!((ana_hold.capital_utilization.inventory_cost_usd - 10.0).abs() < 1e-6);
    assert!((ana_hold.beta.instant_exposure_beta - (10.0 / 600.0)).abs() < 1e-4);

    // Close via TP @ $61.00 with 0.02% maker fee in SOL
    let sell_fee_sol = (10.0 / 61.0) * 0.0002;
    let realized_usd = store
        .mark_tp_filled(lot_id, 1.0, 61.0, sell_fee_sol)
        .unwrap();
    let expected_net_coin = 10.0 * (1.0 / 60.0 - 1.0 / 61.0) - buy_fee_sol - sell_fee_sol;
    let expected_net_usd = expected_net_coin * 61.0;
    assert!((realized_usd - expected_net_usd).abs() < 1e-6);

    let sum_closed = store.summary(61.0).unwrap();
    assert_eq!(sum_closed.closed_trades, 1);
    assert!((sum_closed.bot_realized_cf_coin - expected_net_coin).abs() < 1e-5);
    assert!((sum_closed.bot_realized_cashflow - expected_net_usd).abs() < 1e-3);

    // Weekly volume for 1 contract round-trip MUST be $20 ($10 entry + $10 exit), NOT $121!
    let ana_closed = store.analytics(61.0, 30.0, 28.0, 120.0, 5.0).unwrap();
    assert_eq!(ana_closed.weekly_realized_cf.len(), 1);
    assert!((ana_closed.weekly_realized_cf[0].volume_usdc - 20.0).abs() < 1e-6);
}

#[test]
fn sum_order_commission_qty_and_has_seen_trade_aggregate_strictly_by_order_and_side() {
    let dir = tempdir().unwrap();
    let store = LedgerStore::open(dir.path().join("fees.db"), "Z1B218").unwrap();
    let lot_id = store
        .create_open_buy("Z1B218_B529_E1500_1_BUY", "ORD-1", 1500.0, 0.03, "B529")
        .unwrap();

    assert!(!store.has_seen_trade("T-1").unwrap());
    assert!(!store.has_seen_trade("").unwrap());
    assert_eq!(store.sum_order_commission("", "BUY").unwrap(), 0.0);
    assert_eq!(store.sum_order_commission("ORD-1", "BUY").unwrap(), 0.0);
    assert_eq!(store.sum_order_qty("ORD-1", "BUY").unwrap(), 0.0);

    for (tid, oid, side, qty, fee) in [
        ("T-1", "ORD-1", "BUY", 0.010, 0.0030),
        ("T-2", "ORD-1", "BUY", 0.020, 0.0060),
        ("T-3", "ORD-1", "SELL", 0.030, 0.0091),
        ("T-4", "ORD-2", "BUY", 0.015, 0.0045),
    ] {
        assert!(store
            .record_seen_trade(&SeenTradeInput {
                trade_id: tid.into(),
                order_id: oid.into(),
                client_order_id: "Z1B218_B529_E1500_1_BUY".into(),
                lot_id,
                side: side.into(),
                qty,
                price: 1500.0,
                quote_qty: qty * 1500.0,
                commission: fee,
                realized_pnl: 0.0,
                is_maker: true,
                trade_time_ms: 1_796_200_000_000,
            })
            .unwrap());
    }

    assert!(store.has_seen_trade("T-1").unwrap());
    assert!(!store.has_seen_trade("T-999").unwrap());
    assert!((store.sum_order_commission("ORD-1", "BUY").unwrap() - 0.0090).abs() < 1e-12);
    assert!((store.sum_order_commission("ORD-1", "buy").unwrap() - 0.0090).abs() < 1e-12);
    assert!((store.sum_order_commission("ORD-1", "SELL").unwrap() - 0.0091).abs() < 1e-12);
    assert!((store.sum_order_commission("ORD-2", "BUY").unwrap() - 0.0045).abs() < 1e-12);
    assert!((store.sum_order_qty("ORD-1", "BUY").unwrap() - 0.030).abs() < 1e-12);
    assert!((store.sum_order_qty("ORD-1", "SELL").unwrap() - 0.030).abs() < 1e-12);
}

#[test]
fn executed_volume_breaks_down_by_utc_month_and_matches_all_time_totals() {
    let dir = tempdir().unwrap();
    let store = LedgerStore::open(dir.path().join("monthly_vol.db"), "Z1B218").unwrap();
    let lot_id = store
        .create_open_buy("Z1B218_B529_E1500_1_BUY", "ORD-M1", 1500.0, 0.05, "B529")
        .unwrap();

    // 2026-11-28T10:00:00Z = 1795773600000 ms
    // 2026-12-15T12:00:00Z = 1797336000000 ms
    // 2027-01-01T08:00:00Z = 1798790400000 ms
    let trades = [
        (
            "TM-1",
            "BUY",
            0.020,
            1500.0,
            30.0,
            0.006,
            true,
            1_795_773_600_000_i64,
        ),
        (
            "TM-2",
            "SELL",
            0.020,
            1550.0,
            31.0,
            0.0062,
            true,
            1_797_336_000_000_i64,
        ),
        (
            "TM-3",
            "BUY",
            0.030,
            1600.0,
            48.0,
            0.0192,
            false,
            1_797_336_600_000_i64,
        ),
        (
            "TM-4",
            "SELL",
            0.030,
            1650.0,
            49.5,
            0.0099,
            true,
            1_798_790_400_000_i64,
        ),
    ];
    for (tid, side, qty, price, quote_qty, fee, is_maker, ts_ms) in trades {
        assert!(store
            .record_seen_trade(&SeenTradeInput {
                trade_id: tid.into(),
                order_id: format!("ORD-{tid}"),
                client_order_id: "Z1B218_B529_E1500_1_BUY".into(),
                lot_id,
                side: side.into(),
                qty,
                price,
                quote_qty,
                commission: fee,
                realized_pnl: 0.0,
                is_maker,
                trade_time_ms: ts_ms,
            })
            .unwrap());
    }

    let ana = store.analytics(1650.0, 0.30, 1000.0, 2000.0, 20.0).unwrap();
    let vol = &ana.executed_volume;
    assert_eq!(vol.monthly.len(), 3);
    assert_eq!(vol.monthly[0].month, "2026-11");
    assert_eq!(vol.monthly[1].month, "2026-12");
    assert_eq!(vol.monthly[2].month, "2027-01");

    // 2026-11: BUY 0.020 ($30)
    assert!((vol.monthly[0].buy_volume_eth - 0.020).abs() < 1e-9);
    assert!((vol.monthly[0].sell_volume_eth - 0.0).abs() < 1e-9);
    assert!((vol.monthly[0].total_turnover_usdc - 30.0).abs() < 1e-6);
    assert_eq!(vol.monthly[0].matched_trade_count, 1);
    assert_eq!(vol.monthly[0].maker_trade_count, 1);

    // 2026-12: BUY 0.030 ($48) + SELL 0.020 ($31) = 0.050 ($79), 1 maker / 2 fills
    assert!((vol.monthly[1].buy_volume_eth - 0.030).abs() < 1e-9);
    assert!((vol.monthly[1].sell_volume_eth - 0.020).abs() < 1e-9);
    assert!((vol.monthly[1].total_volume_eth - 0.050).abs() < 1e-9);
    assert!((vol.monthly[1].total_turnover_usdc - 79.0).abs() < 1e-6);
    assert_eq!(vol.monthly[1].matched_trade_count, 2);
    assert_eq!(vol.monthly[1].maker_trade_count, 1);

    // 2027-01: SELL 0.030 ($49.50)
    assert!((vol.monthly[2].sell_volume_eth - 0.030).abs() < 1e-9);
    assert!((vol.monthly[2].total_turnover_usdc - 49.5).abs() < 1e-6);

    // Exact sum parity between monthly rows and all-time ExecutedVolumeSummary totals
    let sum_qty: f64 = vol.monthly.iter().map(|m| m.total_volume_eth).sum();
    let sum_turn: f64 = vol.monthly.iter().map(|m| m.total_turnover_usdc).sum();
    let sum_fees: f64 = vol.monthly.iter().map(|m| m.total_fees_usdc).sum();
    let sum_fills: usize = vol.monthly.iter().map(|m| m.matched_trade_count).sum();
    let sum_maker: usize = vol.monthly.iter().map(|m| m.maker_trade_count).sum();
    assert!((sum_qty - vol.total_volume_eth).abs() < 1e-6);
    assert!((sum_turn - vol.total_turnover_usdc).abs() < 1e-2);
    assert!((sum_fees - vol.total_fees_usdc).abs() < 1e-6);
    assert_eq!(sum_fills, vol.matched_trade_count);
    assert_eq!(sum_maker, vol.maker_trade_count);
}

#[test]
#[ignore = "reads temp copy of live data/live_z1/state.db supplied via Z1_PARITY_DB_COPY"]
fn live_db_copy_parity_summary_prints_json() {
    let db_path = std::env::var("Z1_PARITY_DB_COPY").expect("Z1_PARITY_DB_COPY env var required");
    let store = LedgerStore::open(&db_path, "Z1B218").expect("open backup copy");
    let summary = store.summary(1430.0).expect("summary");
    let cap = store.get_capital_base_usdc().expect("capital base");
    let out = serde_json::json!({
        "capital_base_usdc": cap,
        "summary": summary,
    });
    println!("RUST_LIVE_DB_PARITY={out}");
}

//! Integration tests for the 3-Tier Master Portfolio -> Immutable Model Sub-Account architecture:
//! - First-boot auto-migration (ETH + SOL Masters, idle closed eth_03 auto-archived with P/L preserved)
//! - Capital Reserve & Master O12 conservation (409 rejection on over-allocation)
//! - Resume Archived vs Fresh Start (zero double-counting invariant)
//! - Drain-Only lifecycle (cancels BUY, blocks new BUY, lets TP close, then Archive)
//! - Per-Sleeve O12 enforcement independent of Master O12 headroom.

use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::http::{header, Request, StatusCode};
use exchange_binance::{AccountType, BookTicker};
use ledger_store::{LedgerStore, LotStatus};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use tower::ServiceExt;
use trading_core::{ProductType, SymbolFilters};
use z1_runtime::{
    build_router, AppState, EngineSlot, ExecutionMode, LiveBuyAction, PortfolioExposureBook,
    RuntimeConfig, StrategyModel, Z1RuntimeEngine,
};

fn eth_filters() -> SymbolFilters {
    SymbolFilters {
        symbol: "ETHUSDC".into(),
        tick_size: Decimal::new(1, 2),
        step_size: Decimal::new(1, 3),
        min_qty: Decimal::new(1, 3),
        min_notional: Decimal::from(20),
        pct_up: Decimal::new(105, 2),
        pct_down: Decimal::new(95, 2),
        quote_asset: "USDC".into(),
        product_type: ProductType::UsdM,
    }
}

fn sol_filters() -> SymbolFilters {
    SymbolFilters {
        symbol: "SOLUSD_PERP".into(),
        tick_size: Decimal::new(1, 3),
        step_size: Decimal::ONE,
        min_qty: Decimal::ONE,
        min_notional: Decimal::from(10),
        pct_up: Decimal::new(105, 2),
        pct_down: Decimal::new(95, 2),
        quote_asset: "USD".into(),
        product_type: ProductType::CoinM {
            contract_size_usd: Decimal::from(10),
        },
    }
}

fn seed_closed_lot(
    ledger: &LedgerStore,
    prefix: &str,
    model: &str,
    idx: u32,
    entry: f64,
    qty: f64,
    exit: f64,
) {
    let cid = format!("{prefix}_{model}_E{idx}_BUY");
    let id = ledger
        .create_open_buy(&cid, &format!("O{idx}"), entry, qty, model)
        .unwrap();
    ledger.mark_buy_filled(id, qty, entry, 0.0).unwrap();
    ledger
        .attach_tp_order(
            id,
            &format!("{prefix}_{model}_E{idx}_TP"),
            &format!("T{idx}"),
            exit,
        )
        .unwrap();
    ledger.mark_tp_filled(id, qty, exit, 0.0).unwrap();
}

fn build_four_slot_fleet(dir: &std::path::Path, mode: ExecutionMode) -> Arc<AppState> {
    let book = Arc::new(PortfolioExposureBook::new());

    // 1. Primary eth_z1 (B206, $2,600 capital, 2 closed lots -> +$42.53, 1 open lot)
    let mut cfg1 = RuntimeConfig {
        mode,
        max_open_qty: Decimal::new(30, 2),
        initial_capital_usdc: 2600.0,
        max_portfolio_loss_usd: Decimal::from(1000),
        start_paused: true,
        ..RuntimeConfig::default()
    };
    StrategyModel::B206.apply(&mut cfg1);
    let l1 = Arc::new(
        LedgerStore::open_with_options(dir.join("state.db"), "Z1B218", None, 2600.0).unwrap(),
    );
    // 0.1 ETH bought at 2000 sold at 2425.30 -> +$42.53 realized
    seed_closed_lot(&l1, "Z1B218", "B206", 1, 2000.0, 0.1, 2425.30);
    let open1 = l1
        .create_open_buy("Z1B218_B206_E2_BUY", "O2", 2000.0, 0.05, "B206")
        .unwrap();
    l1.mark_buy_filled(open1, 0.05, 2000.0, 0.0).unwrap();
    l1.attach_tp_order(open1, "Z1B218_B206_E2_TP", "T2", 2050.0)
        .unwrap();
    let mut e1 = Z1RuntimeEngine::new(cfg1, eth_filters(), l1.clone()).unwrap();
    e1.portfolio_book = book.clone();
    e1.exposure_key = "eth_z1".into();
    let s1 = EngineSlot::new(
        "eth_z1",
        "ETHUSDC · B-206 · USD-M",
        "B-206",
        AccountType::PortfolioMargin,
        e1,
    );

    // 2. eth_02 (B560, $1,000 capital, 1 closed lot -> +$26.47, 1 open lot)
    let mut cfg2 = RuntimeConfig::eth_b560_usdm_default();
    cfg2.mode = mode;
    cfg2.client_prefix = "Z1E002".into();
    cfg2.max_open_qty = Decimal::ONE;
    cfg2.initial_capital_usdc = 1000.0;
    cfg2.max_portfolio_loss_usd = Decimal::from(1000);
    let l2 = Arc::new(
        LedgerStore::open_with_options(dir.join("eth_02").join("state.db"), "Z1E002", None, 0.0)
            .unwrap(),
    );
    l2.allocate_eth_bot("B560", "1.0", 1000.0).unwrap();
    seed_closed_lot(&l2, "Z1E002", "B560", 1, 2000.0, 0.1, 2264.70);
    let open2 = l2
        .create_open_buy("Z1E002_B560_E2_BUY", "O2", 2000.0, 0.05, "B560")
        .unwrap();
    l2.mark_buy_filled(open2, 0.05, 2000.0, 0.0).unwrap();
    l2.attach_tp_order(open2, "Z1E002_B560_E2_TP", "T2", 2050.0)
        .unwrap();
    let mut e2 = Z1RuntimeEngine::new(cfg2, eth_filters(), l2.clone()).unwrap();
    e2.portfolio_book = book.clone();
    e2.exposure_key = "eth_02".into();
    let s2 = EngineSlot::new(
        "eth_02",
        "ETH 02 · B-560 · USD-M",
        "B-560",
        AccountType::PortfolioMargin,
        e2,
    );

    // 3. eth_03 (B560, $300 capital, 1 closed lot -> +$9.69, 0 open lots, stopped -> auto-archive!)
    let mut cfg3 = RuntimeConfig::eth_b560_usdm_default();
    cfg3.mode = mode;
    cfg3.client_prefix = "Z1E003".into();
    cfg3.max_open_qty = Decimal::new(20, 2);
    cfg3.initial_capital_usdc = 300.0;
    cfg3.max_portfolio_loss_usd = Decimal::from(1000);
    let l3 = Arc::new(
        LedgerStore::open_with_options(dir.join("eth_03").join("state.db"), "Z1E003", None, 0.0)
            .unwrap(),
    );
    l3.allocate_eth_bot("B560", "0.2", 300.0).unwrap();
    seed_closed_lot(&l3, "Z1E003", "B560", 1, 2000.0, 0.1, 2096.90);
    let mut e3 = Z1RuntimeEngine::new(cfg3, eth_filters(), l3.clone()).unwrap();
    e3.portfolio_book = book.clone();
    e3.exposure_key = "eth_03".into();
    let s3 = EngineSlot::new(
        "eth_03",
        "ETH 03 · B-560 · USD-M",
        "B-560",
        AccountType::PortfolioMargin,
        e3,
    );

    // 4. sol_b428 (COIN-M B428, $600 capital, 1 closed lot -> +$0.78, 1 open lot)
    let mut cfg4 = RuntimeConfig::sol_b428_coinm_default();
    cfg4.mode = mode;
    let l4 = Arc::new(
        LedgerStore::open_with_options(
            dir.join("sol").join("state.db"),
            "Z1B428",
            Some(10.0),
            600.0,
        )
        .unwrap(),
    );
    // 10 contracts ($100 notional): bought @ 100.0, sold @ 100.78613... -> ~$0.78 USD realized
    seed_closed_lot(&l4, "Z1B428", "B428", 1, 100.0, 10.0, 100.7862);
    let open4 = l4
        .create_open_buy("Z1B428_B428_E2_BUY", "O2", 90.0, 3.0, "B428")
        .unwrap();
    l4.mark_buy_filled(open4, 3.0, 90.0, 0.0).unwrap();
    l4.attach_tp_order(open4, "Z1B428_B428_E2_TP", "T2", 92.0)
        .unwrap();
    let mut e4 = Z1RuntimeEngine::new(cfg4, sol_filters(), l4).unwrap();
    e4.portfolio_book = book;
    e4.exposure_key = "sol_b428".into();
    let s4 = EngineSlot::new(
        "sol_b428",
        "SOLUSD_PERP · B-428 · COIN-M",
        "B-428",
        AccountType::PortfolioMarginCoinM,
        e4,
    );

    AppState::new_multi(vec![s1, s2, s3, s4], AccountType::PortfolioMargin)
}

async fn get_json(state: &Arc<AppState>, uri: &str) -> (StatusCode, Value) {
    let app = build_router(state.clone());
    let resp = app
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

async fn post_json(state: &Arc<AppState>, uri: &str, body: Value) -> (StatusCode, Value) {
    let app = build_router(state.clone());
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::HOST, "127.0.0.1:8790")
                .header("X-Z1-CSRF", &state.csrf_token)
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn auto_migration_conservation_and_resume_vs_fresh_no_double_count() {
    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Shadow);

    let (status, ov) = get_json(&state, "/api/portfolio/overview").await;
    assert_eq!(status, StatusCode::OK);

    // 1. Check Grand Total conservation across both Masters + Archived eth_03.
    let gt = &ov["grand_total"];
    assert_eq!(gt["total_capital_usd"].as_f64().unwrap(), 4500.0);
    assert_eq!(gt["allocated_capital_usd"].as_f64().unwrap(), 4200.0);
    assert_eq!(gt["unallocated_reserve_usd"].as_f64().unwrap(), 300.0);
    assert_eq!(gt["closed_lots"].as_u64().unwrap(), 4);
    assert_eq!(gt["active_sleeves_count"].as_u64().unwrap(), 3);
    assert_eq!(gt["archived_sleeves_count"].as_u64().unwrap(), 1);
    let initial_grand_realized = gt["realized_pnl_usd"].as_f64().unwrap();
    assert!(
        (initial_grand_realized - 79.47).abs() < 0.02,
        "Expected ~$79.47 realized across 4 sleeves, got {initial_grand_realized}"
    );
    // Consolidated analytics must populate weekly/daily CF, profit metrics, and utilization for Grand Total & Masters.
    assert!(
        !gt["analytics"]["weekly_realized_cf"]
            .as_array()
            .unwrap()
            .is_empty(),
        "Grand Total analytics must include weekly_realized_cf"
    );
    assert_eq!(
        gt["analytics"]["profit_metrics"]["closed_lots"]
            .as_u64()
            .unwrap(),
        4
    );
    assert_eq!(
        gt["analytics"]["capital_base_usd"].as_f64().unwrap(),
        4500.0
    );

    // 2. Master ETH & Master SOL separated cleanly with eth_03 archived & slot freed.
    let masters = ov["masters"].as_array().unwrap();
    assert_eq!(masters.len(), 2);
    let m_eth = masters
        .iter()
        .find(|m| m["master_id"] == "master_eth")
        .unwrap();
    let m_sol = masters
        .iter()
        .find(|m| m["master_id"] == "master_sol")
        .unwrap();
    assert_eq!(m_eth["capital_usd"].as_f64().unwrap(), 3900.0);
    assert_eq!(m_eth["o12_cap_usd"].as_f64().unwrap(), 3900.0);
    assert_eq!(m_eth["allocated_capital_usd"].as_f64().unwrap(), 3600.0);
    assert_eq!(m_eth["o12_allocated_usd"].as_f64().unwrap(), 3600.0);
    assert_eq!(m_eth["unallocated_reserve_usd"].as_f64().unwrap(), 300.0);
    assert_eq!(m_eth["o12_unallocated_usd"].as_f64().unwrap(), 300.0);
    assert!((m_eth["realized_pnl_usd"].as_f64().unwrap() - 78.69).abs() < 0.01);
    assert_eq!(m_eth["free_slots"], json!(["eth_03"]));
    assert_eq!(m_sol["capital_usd"].as_f64().unwrap(), 600.0);
    assert_eq!(m_sol["o12_cap_usd"].as_f64().unwrap(), 600.0);
    assert!((m_sol["realized_pnl_usd"].as_f64().unwrap() - 0.78).abs() < 0.02);

    // 3. Over-allocation & shrinking Master below allocated MUST reject with 409.
    let (st_over, _) = post_json(
        &state,
        "/api/portfolio/sleeves",
        json!({
            "master_id": "master_eth",
            "model": "B560",
            "allocated_capital_usd": 400.0,
            "max_open_qty": 0.2,
            "o12_cap_usd": 50.0,
            "history_mode": "fresh"
        }),
    )
    .await;
    assert_eq!(st_over, StatusCode::CONFLICT);

    let (st_shrink, _) = post_json(
        &state,
        "/api/portfolio/masters",
        json!({
            "master_id": "master_eth",
            "capital_usd": 3500.0
        }),
    )
    .await;
    assert_eq!(st_shrink, StatusCode::CONFLICT);

    // 4. RESUME archived B-560 sleeve -> 1x Buying Budget ($250) auto-bound from Master Reserve without any manual O12 step!
    let archived_id = ov["archived_by_model"]["master_eth:B560"][0]["sleeve_id"]
        .as_str()
        .unwrap()
        .to_string();
    let (st_res, res_body) = post_json(
        &state,
        "/api/portfolio/sleeves",
        json!({
            "master_id": "master_eth",
            "model": "B560",
            "allocated_capital_usd": 250.0,
            "max_open_qty": 0.25,
            "history_mode": "resume",
            "resume_sleeve_id": archived_id
        }),
    )
    .await;
    assert_eq!(st_res, StatusCode::OK, "Resume failed: {res_body}");
    assert_eq!(res_body["sleeve"]["o12_cap_usd"].as_f64().unwrap(), 250.0);
    let gt_after_resume = &res_body["overview"]["grand_total"];
    assert_eq!(
        gt_after_resume["unallocated_reserve_usd"].as_f64().unwrap(),
        50.0
    );
    assert_eq!(
        gt_after_resume["archived_sleeves_count"].as_u64().unwrap(),
        0
    );
    assert_eq!(gt_after_resume["closed_lots"].as_u64().unwrap(), 4);
    assert!(
        (gt_after_resume["realized_pnl_usd"].as_f64().unwrap() - initial_grand_realized).abs()
            < 1e-4,
        "Resume MUST NOT double-count historical P/L"
    );

    // 5. Re-Archive then FRESH START -> old sleeve stays archived (+$9.69), new starts at $0, zero double-count!
    let (st_arch, arch_body) = post_json(
        &state,
        "/api/portfolio/sleeves/archive",
        json!({ "sleeve_id": archived_id }),
    )
    .await;
    assert_eq!(st_arch, StatusCode::OK, "Re-archive failed: {arch_body}");
    assert_eq!(
        arch_body["overview"]["grand_total"]["unallocated_reserve_usd"]
            .as_f64()
            .unwrap(),
        300.0
    );

    let (st_fresh, fresh_body) = post_json(
        &state,
        "/api/portfolio/sleeves",
        json!({
            "master_id": "master_eth",
            "model": "B560",
            "allocated_capital_usd": 200.0,
            "max_open_qty": 0.20,
            "o12_cap_usd": 100.0,
            "history_mode": "fresh"
        }),
    )
    .await;
    assert_eq!(st_fresh, StatusCode::OK, "Fresh start failed: {fresh_body}");
    let gt_after_fresh = &fresh_body["overview"]["grand_total"];
    assert_eq!(
        gt_after_fresh["unallocated_reserve_usd"].as_f64().unwrap(),
        100.0
    );
    assert_eq!(
        gt_after_fresh["archived_sleeves_count"].as_u64().unwrap(),
        1
    );
    assert_eq!(gt_after_fresh["active_sleeves_count"].as_u64().unwrap(), 4);
    assert_eq!(gt_after_fresh["closed_lots"].as_u64().unwrap(), 4);
    assert!(
        (gt_after_fresh["realized_pnl_usd"].as_f64().unwrap() - initial_grand_realized).abs()
            < 1e-4,
        "Fresh start MUST preserve archived P/L without double-counting"
    );
}

#[tokio::test]
async fn drain_only_cancels_open_buy_allows_tp_close_and_sleeve_o12_gates_entries() {
    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Paper);

    // Put an OPEN_BUY on eth_02 in addition to its existing OPEN_TP lot, and mark it running.
    let s2 = state.slot("eth_02").unwrap();
    {
        let mut eng = s2.engine.lock().unwrap();
        eng.ledger
            .create_open_buy("Z1E002_B560_E9_BUY", "O9", 1900.0, 0.02, "B560")
            .unwrap();
        eng.telemetry.running = true;
    }

    // 1. Enable Drain-Only -> resting OPEN_BUY is canceled immediately while OPEN_TP survives.
    let sleeve_id = state.portfolio.sleeve_for_slot("eth_02").unwrap().sleeve_id;
    let (st_drain, drain_res) = post_json(
        &state,
        "/api/portfolio/sleeves/drain",
        json!({ "sleeve_id": sleeve_id, "drain_only": true }),
    )
    .await;
    assert_eq!(st_drain, StatusCode::OK);
    assert_eq!(
        drain_res["drain_cancel"]["canceled_buys"].as_u64().unwrap(),
        1
    );

    // 2. While running in Drain-Only: new BUY is blocked, but TP at 2050 fills when bid >= 2050!
    {
        let mut eng = s2.engine.lock().unwrap();
        let now_ms = 1_797_900_000_000_i64;
        eng.telemetry.ws_connected = true;
        eng.telemetry.last_tick_ms = now_ms - 100;
        let bt_low = BookTicker {
            symbol: "ETHUSDC".into(),
            bid: Decimal::from(1950),
            ask: Decimal::from(1951),
            event_time_ms: now_ms,
        };
        let dec = eng.on_book_ticker(&bt_low, now_ms);
        assert_eq!(eng.telemetry.entry_gate_reason, "DRAIN_ONLY");
        assert!(matches!(dec, z1_runtime::EngineDecision::NoAction(ref r) if r == "DRAIN_ONLY"));

        // Now price hits TP (2050) -> OPEN_TP fills & closes, still no new BUY!
        let bt_tp = BookTicker {
            symbol: "ETHUSDC".into(),
            bid: Decimal::from(2055),
            ask: Decimal::from(2056),
            event_time_ms: now_ms + 500,
        };
        let _ = eng.on_book_ticker(&bt_tp, now_ms + 500);
        let remaining = eng
            .ledger
            .list_lots(Some(&[
                LotStatus::OpenBuy,
                LotStatus::Holding,
                LotStatus::OpenTp,
            ]))
            .unwrap();
        assert!(
            remaining.is_empty(),
            "TP must close during Drain-Only without opening new BUYs"
        );
    }
    let (st_stop, _) = post_json(&state, "/api/stop?engine=eth_02", json!({})).await;
    assert_eq!(st_stop, StatusCode::OK);

    // 3. Now that inventory drained to 0 and engine stopped -> Archive succeeds cleanly!
    let (st_arch, _) = post_json(
        &state,
        "/api/portfolio/sleeves/archive",
        json!({ "sleeve_id": sleeve_id }),
    )
    .await;
    assert_eq!(st_arch, StatusCode::OK);

    // 4. Per-Sleeve 1x Buying Budget check via /api/state risk_budget on eth_z1:
    // Set Sleeve 1x Buying Budget = $5 while Master Buying Budget = $1,000.
    // Holding 0.05 ETH @ $2,000 consumes $100 own 1x buying budget -> must clamp ($95 over)!
    let s1 = state.slot("eth_z1").unwrap();
    {
        let mut eng = s1.engine.lock().unwrap();
        eng.config.sleeve_o12_loss_cap_usd = Some(Decimal::from(5));
        eng.config.max_portfolio_loss_usd = Decimal::from(1000);
        eng.telemetry.running = true;
        eng.telemetry.ws_connected = true;
        eng.telemetry.awaiting_quote = false;
        let now_ms = chrono::Utc::now().timestamp_millis();
        eng.telemetry.last_tick_ms = now_ms - 50;
        eng.portfolio_book.record_snapshot(
            exchange_binance::PortfolioRiskSnapshot {
                equity_usd: Decimal::from(10_000),
                uni_mmr: Decimal::from(10),
                positions_usd: std::collections::BTreeMap::new(),
                orders_usd: std::collections::BTreeMap::new(),
            },
            now_ms,
        );
        eng.telemetry.next_target_buy_price = 1950.0;
        eng.telemetry.next_order_qty = 0.015;
    }
    let (st_state, st_body) = get_json(&state, "/api/state?engine=eth_z1").await;
    assert_eq!(st_state, StatusCode::OK);
    let dash = &st_body["risk_budget"];
    assert_eq!(dash["mode"], json!("buying_budget_1x"));
    assert_eq!(dash["sleeve_cap_usd"], json!(5.0));
    assert_eq!(dash["own_usd"], json!(100.0));
    assert_eq!(dash["sleeve_remaining_usd"], json!(0.0));
    assert_eq!(dash["sleeve_over_usd"], json!(95.0));
    assert_eq!(dash["effective_remaining_usd"], json!(0.0));

    // Also test direct plan_live_buy_action rejection with a PureGrid-style armed engine:
    let d_o12 = tempfile::tempdir().unwrap();
    let mut cfg = RuntimeConfig {
        mode: ExecutionMode::Paper,
        max_open_qty: Decimal::ONE,
        zone_low: Decimal::from(1000),
        zone_high: Decimal::from(2500),
        max_portfolio_loss_usd: Decimal::from(1000),
        sleeve_o12_loss_cap_usd: Some(Decimal::from(10)),
        signal_spec: "pure_grid".into(),
        ..RuntimeConfig::default()
    };
    cfg.start_paused = false;
    let l = Arc::new(LedgerStore::open(d_o12.path().join("o12.db"), "Z1B218").unwrap());
    let mut eng = Z1RuntimeEngine::new(cfg, eth_filters(), l).unwrap();
    eng.on_closed_bar(&trading_core::Bar {
        open_time_ms: 1_797_900_000_000,
        close_time_ms: 1_797_900_059_999,
        open: 2000.0,
        high: 2005.0,
        low: 1995.0,
        close: 2000.0,
        volume: 10.0,
    });
    eng.telemetry.running = true;
    eng.telemetry.ws_connected = true;
    let now_ms = 1_797_900_020_000_i64;
    eng.telemetry.last_tick_ms = now_ms - 50;
    let bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: Decimal::from(2000),
        ask: Decimal::from(2001),
        event_time_ms: now_ms,
    };
    // 0.012 ETH @ ~$1,993 -> ~$23.92 notional > $10 sleeve 1x buying budget (even though < $1,000 master budget!)
    let act = eng.plan_live_buy_action(&bt, Decimal::from(2000), now_ms);
    assert_eq!(
        act,
        LiveBuyAction::NoOp("SLEEVE_BUDGET_CAP_EXCEEDED".into()),
        "Per-sleeve 1x Buying Budget MUST block entry even when Master budget has headroom"
    );
}

#[tokio::test]
async fn cashflow_ledger_deposit_withdraw_profit_transfer_twr_and_audit_void() {
    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Shadow);

    // 1. Opening Balance auto-seeded (schema v2) & immutable.
    let (st0, ov0) = get_json(&state, "/api/portfolio/overview").await;
    assert_eq!(st0, StatusCode::OK);
    assert_eq!(ov0["schema_version"].as_u64().unwrap(), 2);
    let m_eth0 = ov0["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_eth")
        .unwrap();
    assert_eq!(m_eth0["opening_capital_usd"].as_f64().unwrap(), 3900.0);
    assert_eq!(m_eth0["net_principal_usd"].as_f64().unwrap(), 3900.0);
    assert_eq!(m_eth0["profit_withdrawn_usd"].as_f64().unwrap(), 0.0);
    let initial_eth_twr = m_eth0["twr_roi_pct"].as_f64().unwrap();
    let initial_eth_realized = m_eth0["realized_pnl_usd"].as_f64().unwrap();
    let initial_eth_nav = m_eth0["nav_usd"].as_f64().unwrap();
    assert!(
        (initial_eth_twr - 2.02).abs() < 0.02,
        "Expected ~2.02% initial ETH TWR on $78.69/$3,900, got {initial_eth_twr}"
    );
    assert!((initial_eth_nav - (3900.0 + initial_eth_realized)).abs() < 0.02);

    // Cannot void Opening Balance.
    let (st_void_open, _) = post_json(
        &state,
        "/api/portfolio/cashflow/void",
        json!({ "entry_id": "cf_open_master_eth", "reason": "test" }),
    )
    .await;
    assert_eq!(st_void_open, StatusCode::CONFLICT);

    // Direct arbitrary capital_usd overwrite on /api/portfolio/masters MUST reject with 409.
    let (st_direct_cap, _) = post_json(
        &state,
        "/api/portfolio/masters",
        json!({ "master_id": "master_eth", "capital_usd": 5000.0 }),
    )
    .await;
    assert_eq!(st_direct_cap, StatusCode::CONFLICT);

    // 2. Deposit +$3,900 into master_eth -> Principal doubles to $7,800, Reserve = $4,200,
    //    Simple ROI halves (~1.01%), while TWR %ROI MUST stay unchanged (~2.02%)!
    let (st_dep, dep_res) = post_json(
        &state,
        "/api/portfolio/cashflow",
        json!({
            "master_id": "master_eth",
            "kind": "DEPOSIT",
            "amount_usd": 3900.0,
            "note": "เติมทุนรอบ 2"
        }),
    )
    .await;
    assert_eq!(st_dep, StatusCode::OK, "Deposit failed: {dep_res}");
    let dep_entry_id = dep_res["entry"]["entry_id"].as_str().unwrap().to_string();
    let m_eth_dep = dep_res["overview"]["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_eth")
        .unwrap();
    assert_eq!(m_eth_dep["net_principal_usd"].as_f64().unwrap(), 7800.0);
    assert_eq!(m_eth_dep["o12_cap_usd"].as_f64().unwrap(), 7800.0);
    assert_eq!(
        state
            .slot("eth_z1")
            .unwrap()
            .engine
            .lock()
            .unwrap()
            .config
            .max_portfolio_loss_usd,
        Decimal::from(7800),
        "Depositing principal must auto-propagate 1x Master Buying Budget to ETH engine slots"
    );
    assert_eq!(
        m_eth_dep["unallocated_reserve_usd"].as_f64().unwrap(),
        4200.0
    );
    assert!((m_eth_dep["nav_usd"].as_f64().unwrap() - (initial_eth_nav + 3900.0)).abs() < 0.02);
    assert!(
        (m_eth_dep["twr_roi_pct"].as_f64().unwrap() - initial_eth_twr).abs() < 0.01,
        "TWR must NOT shrink when depositing principal (got {}, expected {})",
        m_eth_dep["twr_roi_pct"],
        initial_eth_twr
    );
    assert!(
        (m_eth_dep["simple_roi_pct"].as_f64().unwrap() - 1.01).abs() < 0.02,
        "Simple ROI should reflect halved ratio (~1.01%), got {}",
        m_eth_dep["simple_roi_pct"]
    );

    // Close a new lot on eth_z1 earning +$78.79 (~1.00% on post-deposit equity $7,878.69).
    // Chain-linked TWR must compound: (1.020177) * (1.01) - 1 ≈ +3.04%!
    {
        let s1 = state.slot("eth_z1").unwrap();
        let eng = s1.engine.lock().unwrap();
        seed_closed_lot(&eng.ledger, "Z1B218", "B206", 99, 2000.0, 0.1, 2787.90);
    }
    let (_, ov_after_trade) = get_json(&state, "/api/portfolio/overview").await;
    let m_eth_t2 = ov_after_trade["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_eth")
        .unwrap();
    let twr_t2 = m_eth_t2["twr_roi_pct"].as_f64().unwrap();
    assert!(
        (twr_t2 - 3.04).abs() < 0.03,
        "Chain-linked TWR should compound to ~3.04%, got {twr_t2}"
    );

    // 3. Profit Withdrawal: over-withdrawing rejected (409), valid -$50.00 reduces NAV & Retained
    //    WITHOUT altering Principal, Reserve, Lifetime Realized, or TWR %ROI!
    let (st_pw_over, _) = post_json(
        &state,
        "/api/portfolio/cashflow",
        json!({
            "master_id": "master_eth",
            "kind": "WITHDRAW_PROFIT",
            "amount_usd": 500.0
        }),
    )
    .await;
    assert_eq!(st_pw_over, StatusCode::CONFLICT);

    let (st_pw, pw_res) = post_json(
        &state,
        "/api/portfolio/cashflow",
        json!({
            "master_id": "master_eth",
            "kind": "WITHDRAW_PROFIT",
            "amount_usd": 50.0,
            "note": "ถอนกำไรใช้จ่าย"
        }),
    )
    .await;
    assert_eq!(st_pw, StatusCode::OK, "Profit withdraw failed: {pw_res}");
    let m_eth_pw = pw_res["overview"]["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_eth")
        .unwrap();
    assert_eq!(m_eth_pw["net_principal_usd"].as_f64().unwrap(), 7800.0);
    assert_eq!(
        m_eth_pw["unallocated_reserve_usd"].as_f64().unwrap(),
        4200.0
    );
    assert_eq!(m_eth_pw["profit_withdrawn_usd"].as_f64().unwrap(), 50.0);
    assert!(
        (m_eth_pw["retained_realized_usd"].as_f64().unwrap()
            - (m_eth_pw["realized_pnl_usd"].as_f64().unwrap() - 50.0))
            .abs()
            < 1e-3
    );
    assert!(
        (m_eth_pw["nav_usd"].as_f64().unwrap() - (m_eth_t2["nav_usd"].as_f64().unwrap() - 50.0))
            .abs()
            < 0.02
    );
    assert!((m_eth_pw["twr_roi_pct"].as_f64().unwrap() - twr_t2).abs() < 0.01);

    // 4. Principal Withdrawal: over-reserve rejected (409), valid -$1,000 succeeds.
    let (st_wp_over, _) = post_json(
        &state,
        "/api/portfolio/cashflow",
        json!({
            "master_id": "master_eth",
            "kind": "WITHDRAW_PRINCIPAL",
            "amount_usd": 5000.0
        }),
    )
    .await;
    assert_eq!(st_wp_over, StatusCode::CONFLICT);

    let (st_wp, wp_res) = post_json(
        &state,
        "/api/portfolio/cashflow",
        json!({
            "master_id": "master_eth",
            "kind": "WITHDRAW_PRINCIPAL",
            "amount_usd": 1000.0,
            "note": "ถอนเงินต้นบางส่วน"
        }),
    )
    .await;
    assert_eq!(st_wp, StatusCode::OK, "Principal withdraw failed: {wp_res}");
    let gt_before_xfer = wp_res["overview"]["grand_total"].clone();
    assert_eq!(
        gt_before_xfer["total_capital_usd"].as_f64().unwrap(),
        7400.0
    );

    // 5. Internal Transfer: $200 from master_eth -> master_sol.
    //    Grand Total capital, NAV, deposits, and TWR MUST change by $0.00!
    let (st_xf_same, _) = post_json(
        &state,
        "/api/portfolio/cashflow/transfer",
        json!({
            "from_master_id": "master_eth",
            "to_master_id": "master_eth",
            "amount_usd": 100.0
        }),
    )
    .await;
    assert_eq!(st_xf_same, StatusCode::CONFLICT);

    let (st_xf, xf_res) = post_json(
        &state,
        "/api/portfolio/cashflow/transfer",
        json!({
            "from_master_id": "master_eth",
            "to_master_id": "master_sol",
            "amount_usd": 200.0,
            "note": "โยก Reserve ไปเติม SOL"
        }),
    )
    .await;
    assert_eq!(st_xf, StatusCode::OK, "Transfer failed: {xf_res}");
    let xf_out_id = xf_res["entries"][0]["entry_id"]
        .as_str()
        .unwrap()
        .to_string();
    let gt_after_xfer = &xf_res["overview"]["grand_total"];
    assert_eq!(
        gt_after_xfer["total_capital_usd"].as_f64().unwrap(),
        gt_before_xfer["total_capital_usd"].as_f64().unwrap()
    );
    assert_eq!(
        gt_after_xfer["grand_nav_usd"].as_f64().unwrap(),
        gt_before_xfer["grand_nav_usd"].as_f64().unwrap()
    );
    assert_eq!(
        gt_after_xfer["twr_roi_pct"].as_f64().unwrap(),
        gt_before_xfer["twr_roi_pct"].as_f64().unwrap()
    );
    let m_sol_xf = xf_res["overview"]["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_sol")
        .unwrap();
    assert_eq!(m_sol_xf["net_principal_usd"].as_f64().unwrap(), 800.0);
    assert_eq!(m_sol_xf["unallocated_reserve_usd"].as_f64().unwrap(), 200.0);

    // 6. Backdate validation: future rejected, pre-opening rejected.
    let (st_future, _) = post_json(
        &state,
        "/api/portfolio/cashflow",
        json!({
            "master_id": "master_sol",
            "kind": "DEPOSIT",
            "amount_usd": 50.0,
            "effective_utc": "2099-01-01T00:00:00Z"
        }),
    )
    .await;
    assert_eq!(st_future, StatusCode::CONFLICT);
    let (st_pre_open, _) = post_json(
        &state,
        "/api/portfolio/cashflow",
        json!({
            "master_id": "master_sol",
            "kind": "DEPOSIT",
            "amount_usd": 50.0,
            "effective_utc": "2020-01-01T00:00:00Z"
        }),
    )
    .await;
    assert_eq!(st_pre_open, StatusCode::CONFLICT);

    // 7. Audit-Safe VOID:
    //    (a) Voiding ONE leg of the Transfer atomically voids BOTH legs!
    let (st_vx, vx_res) = post_json(
        &state,
        "/api/portfolio/cashflow/void",
        json!({ "entry_id": xf_out_id, "reason": "โอนผิดฝั่ง" }),
    )
    .await;
    assert_eq!(st_vx, StatusCode::OK, "Transfer void failed: {vx_res}");
    assert_eq!(vx_res["voided_entry_ids"].as_array().unwrap().len(), 2);
    let m_sol_post_v = vx_res["overview"]["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_sol")
        .unwrap();
    assert_eq!(m_sol_post_v["net_principal_usd"].as_f64().unwrap(), 600.0);
    assert_eq!(
        m_sol_post_v["unallocated_reserve_usd"].as_f64().unwrap(),
        0.0
    );

    //    (b) Post-void conservation guard: voiding the +$3,900 Deposit AFTER -$1,000 Principal Withdraw
    //        would leave master_eth principal at $2,900 < $3,600 allocated -> MUST REJECT (409)!
    let (st_v_dep_fail, _) = post_json(
        &state,
        "/api/portfolio/cashflow/void",
        json!({ "entry_id": dep_entry_id, "reason": "should fail conservation" }),
    )
    .await;
    assert_eq!(st_v_dep_fail, StatusCode::CONFLICT);

    // 8. Verify full disk persistence on reload (including voided audit trail & v2 schema).
    let expected_eth_cap = 6800.0; // 3900 + 3900 - 1000 (transfer voided)
    let reloaded = z1_runtime::PortfolioRegistry::load_or_bootstrap(&state.engines);
    let ov_reloaded = reloaded.build_overview(&state.engines, state.binance_pm_health());
    let m_eth_rel = ov_reloaded["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_eth")
        .unwrap();
    assert_eq!(
        m_eth_rel["net_principal_usd"].as_f64().unwrap(),
        expected_eth_cap
    );
    assert_eq!(m_eth_rel["profit_withdrawn_usd"].as_f64().unwrap(), 50.0);
    let voided_cnt = ov_reloaded["cashflow_ledger"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["voided"].as_bool() == Some(true))
        .count();
    assert_eq!(
        voided_cnt, 2,
        "Both voided transfer legs must remain in audit ledger"
    );
}

#[tokio::test]
async fn legacy_v1_manifest_auto_migrates_cleanly_to_v2_cashflow_ledger() {
    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Shadow);

    // Overwrite portfolio_manifest.json with a strict v1 JSON (no cashflow_ledger key).
    let manifest_path = dir.path().join("portfolio_manifest.json");
    let mut raw: Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
    raw["schema_version"] = json!(1);
    raw.as_object_mut().unwrap().remove("cashflow_ledger");
    std::fs::write(&manifest_path, serde_json::to_string_pretty(&raw).unwrap()).unwrap();

    // Reload registry -> must auto-upgrade cleanly to schema v2 with Opening Balances intact!
    let migrated = z1_runtime::PortfolioRegistry::load_or_bootstrap(&state.engines);
    let ov = migrated.build_overview(&state.engines, state.binance_pm_health());
    assert_eq!(ov["schema_version"].as_u64().unwrap(), 2);
    assert_eq!(
        ov["grand_total"]["total_capital_usd"].as_f64().unwrap(),
        4500.0
    );
    let ledger = ov["cashflow_ledger"].as_array().unwrap();
    assert_eq!(
        ledger.len(),
        2,
        "Must seed exactly 2 Opening Balance entries (ETH + SOL)"
    );
    assert!(ledger
        .iter()
        .all(|e| e["kind"] == "OPENING_BALANCE" && e["voided"] == false));
}

#[tokio::test]
async fn edit_opening_balance_rebases_real_capital_and_twr_without_fake_withdrawal() {
    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Shadow);

    // Initially Master ETH = $3,900 (allocated $3,600 = B-206 $2,600 + B-529 $1,000), Master SOL = $600.
    // 1. Attempting to lower Opening Balance to $2,000 while allocated is $3,600 MUST reject (409).
    let (st_too_low, _) = post_json(
        &state,
        "/api/portfolio/cashflow/opening",
        json!({ "master_id": "master_eth", "amount_usd": 2000.0 }),
    )
    .await;
    assert_eq!(st_too_low, StatusCode::CONFLICT);

    // 2. Reduce B-206 sleeve budget from $2,600 -> $1,000 so Master ETH allocated = $2,000 ($1,000 + $1,000).
    let eth_z1_sleeve_id = state.portfolio.sleeve_for_slot("eth_z1").unwrap().sleeve_id;
    let (st_bud, _) = post_json(
        &state,
        "/api/portfolio/sleeves/budget",
        json!({ "sleeve_id": eth_z1_sleeve_id, "allocated_capital_usd": 1000.0 }),
    )
    .await;
    assert_eq!(st_bud, StatusCode::OK);

    // 3. Edit Master ETH Opening Balance $3,900 -> $2,000 (Grand Total = $2,600 real invested capital!).
    let (st_open, open_res) = post_json(
        &state,
        "/api/portfolio/cashflow/opening",
        json!({
            "master_id": "master_eth",
            "amount_usd": 2000.0,
            "note": "ปรับยอดตั้งต้นเป็นเงินลงทุนจริง $2,000"
        }),
    )
    .await;
    assert_eq!(st_open, StatusCode::OK, "Edit opening failed: {open_res}");
    let gt = &open_res["overview"]["grand_total"];
    assert_eq!(gt["total_capital_usd"].as_f64().unwrap(), 2600.0);
    assert_eq!(gt["opening_capital_usd"].as_f64().unwrap(), 2600.0);
    assert_eq!(
        gt["principal_withdrawn_usd"].as_f64().unwrap(),
        0.0,
        "MUST NOT create fake withdrawal"
    );
    assert_eq!(gt["unallocated_reserve_usd"].as_f64().unwrap(), 0.0);
    let m_eth = open_res["overview"]["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_eth")
        .unwrap();
    assert_eq!(m_eth["opening_capital_usd"].as_f64().unwrap(), 2000.0);
    assert_eq!(m_eth["net_principal_usd"].as_f64().unwrap(), 2000.0);
    // Realized $78.69 / $2,000 = +3.93% TWR (re-based cleanly from +2.02% on $3,900!)
    let rebased_eth_twr = m_eth["twr_roi_pct"].as_f64().unwrap();
    assert!(
        (rebased_eth_twr - 3.93).abs() < 0.03,
        "Expected re-based ETH TWR ~3.93% on $2,000, got {rebased_eth_twr}"
    );
    // Grand Total: $79.47 / $2,600 = +3.06% TWR
    let rebased_gt_twr = gt["twr_roi_pct"].as_f64().unwrap();
    assert!(
        (rebased_gt_twr - 3.06).abs() < 0.03,
        "Expected re-based Grand TWR ~3.06% on $2,600, got {rebased_gt_twr}"
    );

    // 4. Verify persistence across restart.
    let reloaded = z1_runtime::PortfolioRegistry::load_or_bootstrap(&state.engines);
    let ov_rel = reloaded.build_overview(&state.engines, state.binance_pm_health());
    assert_eq!(
        ov_rel["grand_total"]["total_capital_usd"].as_f64().unwrap(),
        2600.0
    );
    assert_eq!(
        ov_rel["grand_total"]["opening_capital_usd"]
            .as_f64()
            .unwrap(),
        2600.0
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_state_polling_and_cashflow_mutations_never_deadlock() {
    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Shadow);

    let result = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        let s_poll1 = Arc::clone(&state);
        let s_poll2 = Arc::clone(&state);
        let s_mut = Arc::clone(&state);

        let poller_state = tokio::spawn(async move {
            for _ in 0..80 {
                let (st, _) = get_json(&s_poll1, "/api/state?engine=eth_z1").await;
                assert_eq!(st, StatusCode::OK);
                let (st2, _) = get_json(&s_poll1, "/api/state?engine=sol_b428").await;
                assert_eq!(st2, StatusCode::OK);
            }
        });
        let poller_ov = tokio::spawn(async move {
            for _ in 0..40 {
                let (st, _) = get_json(&s_poll2, "/api/portfolio/overview").await;
                assert_eq!(st, StatusCode::OK);
            }
        });
        let mutator = tokio::spawn(async move {
            for i in 0..10 {
                let (sd, dep) = post_json(
                    &s_mut,
                    "/api/portfolio/cashflow",
                    json!({
                        "master_id": "master_eth",
                        "kind": "DEPOSIT",
                        "amount_usd": 100.0,
                        "note": format!("stress-dep-{i}")
                    }),
                )
                .await;
                assert_eq!(sd, StatusCode::OK, "Deposit failed: {dep}");
                let (sx, xf) = post_json(
                    &s_mut,
                    "/api/portfolio/cashflow/transfer",
                    json!({
                        "from_master_id": "master_eth",
                        "to_master_id": "master_sol",
                        "amount_usd": 50.0,
                        "note": format!("stress-xf-{i}")
                    }),
                )
                .await;
                assert_eq!(sx, StatusCode::OK, "Transfer failed: {xf}");
                let out_id = xf["entries"][0]["entry_id"].as_str().unwrap().to_string();
                let (sv, vres) = post_json(
                    &s_mut,
                    "/api/portfolio/cashflow/void",
                    json!({ "entry_id": out_id, "reason": "stress-void" }),
                )
                .await;
                assert_eq!(sv, StatusCode::OK, "Void failed: {vres}");
            }
        });

        poller_state.await.unwrap();
        poller_ov.await.unwrap();
        mutator.await.unwrap();
    })
    .await;

    assert!(
        result.is_ok(),
        "Deadlock detected between /api/state polling and cashflow mutations!"
    );
}

#[tokio::test]
async fn b560_sub_account_create_size_scale_warmup_and_retired_models_pruned() {
    use std::str::FromStr;
    use trading_core::Bar;

    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Shadow);

    // 1. Overview exposes ONLY B206 & B560 on Master ETH, and B428 on Master SOL
    let (st, ov) = get_json(&state, "/api/portfolio/overview").await;
    assert_eq!(st, StatusCode::OK);
    let eth = ov["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_eth")
        .unwrap();
    let model_ids: Vec<&str> = eth["model_options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["id"].as_str().unwrap())
        .collect();
    assert_eq!(model_ids, vec!["B206", "B560"]);

    let sol = ov["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_sol")
        .unwrap();
    let sol_ids: Vec<&str> = sol["model_options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["id"].as_str().unwrap())
        .collect();
    assert_eq!(sol_ids, vec!["B428"]);

    // 2. All retired ETH models (B280, B529, B129, B179, B927) are rejected on sub-account creation
    for retired in ["B280", "B529", "B129", "B179", "B927"] {
        let (sr, _) = post_json(
            &state,
            "/api/portfolio/sleeves",
            json!({
                "master_id": "master_eth",
                "model": retired,
                "allocated_capital_usd": 200.0,
                "max_open_qty": 0.25
            }),
        )
        .await;
        assert_eq!(sr, StatusCode::BAD_REQUEST, "retired {retired} must reject");
    }

    // 3. Create B-560 Sub-Account directly from Master Reserve (1x Buying Budget auto-bound!)
    let (s, res) = post_json(
        &state,
        "/api/portfolio/sleeves",
        json!({
            "master_id": "master_eth",
            "model": "B560",
            "allocated_capital_usd": 250.0,
            "max_open_qty": 0.30,
            "history_mode": "fresh"
        }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "Create B-560 failed: {res}");
    assert_eq!(res["sleeve"]["o12_cap_usd"].as_f64().unwrap(), 250.0);
    let slot_id = res["sleeve"]["slot_id"].as_str().unwrap().to_string();

    let (st_ok, st_body) = get_json(&state, &format!("/api/state?engine={slot_id}")).await;
    assert_eq!(st_ok, StatusCode::OK);
    assert_eq!(st_body["active_model"], "B560");
    assert_eq!(st_body["config"]["signal_spec"], "tf30m:rsi_trend_21_50_50");
    assert_eq!(
        st_body["config"]["spacing_spec"],
        "asym_vol_45_2.4_5.0_0.2_1.4"
    );
    assert_eq!(st_body["config"]["tp_spec"], "net_fixed_0.8");
    assert_eq!(st_body["config"]["size_spec"], "size_prog_0.015_0.05");

    // 4. Rejects manual base_order_qty, accepts size_multiplier (0.5..=3.0)
    let (bad_s, _) = post_json(
        &state,
        &format!("/api/sizing?engine={slot_id}"),
        json!({ "base_order_qty": 0.02 }),
    )
    .await;
    assert_eq!(bad_s, StatusCode::BAD_REQUEST);
    let (ok_s, scaled) = post_json(
        &state,
        &format!("/api/sizing?engine={slot_id}"),
        json!({ "size_multiplier": 1.5 }),
    )
    .await;
    assert_eq!(
        ok_s,
        StatusCode::OK,
        "B-560 size_multiplier failed: {scaled}"
    );
    assert!((scaled["config"]["size_multiplier"].as_f64().unwrap() - 1.5).abs() < 1e-9);

    // 5. Direct runtime check: B-560 enforces 30d progressive warmup, then places _B560_ tagged order
    let dec = |s: &str| Decimal::from_str(s).unwrap();
    let db = Arc::new(LedgerStore::open(dir.path().join("direct_b560.db"), "Z1B218").unwrap());
    let mut cfg = RuntimeConfig::eth_b560_usdm_default();
    cfg.mode = ExecutionMode::Live;
    cfg.max_open_qty = dec("0.50");
    cfg.start_paused = false;
    let mut eng = Z1RuntimeEngine::new(cfg, eth_filters(), Arc::clone(&db)).unwrap();
    eng.telemetry.running = true;

    let base_ts: i64 = 1_796_000_100_000;
    for i in 0..43_199i64 {
        let px = 1400.0 + (i as f64 / 43_200.0) * 100.0 + if i % 2 == 0 { 0.3 } else { -0.3 };
        eng.on_closed_bar(&Bar {
            open_time_ms: base_ts + i * 60_000,
            open: px - 0.1,
            high: px + 0.5,
            low: px - 0.5,
            close: px,
            volume: 50.0,
            close_time_ms: base_ts + i * 60_000 + 59_999,
        });
    }
    let pre_ms = base_ts + 43_199 * 60_000;
    eng.portfolio_uni_mmr = dec("10");
    eng.portfolio_cash_usd = dec("5000");
    eng.update_portfolio_equity(10_000.0, 10_000.0, pre_ms);
    eng.portfolio_book.record_snapshot(
        exchange_binance::PortfolioRiskSnapshot {
            equity_usd: dec("10000"),
            uni_mmr: dec("10"),
            ..Default::default()
        },
        pre_ms,
    );
    let pre_bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1499.90"),
        ask: dec("1500.00"),
        event_time_ms: pre_ms,
    };
    assert!(matches!(
        eng.plan_live_buy_action(&pre_bt, dec("1499.95"), pre_ms),
        LiveBuyAction::NoOp(r) if r.starts_with("B560_WARMUP")
    ));

    // Complete 43,200th bar -> ready and places _B560_ order in [0.015, 0.050] ETH!
    eng.on_closed_bar(&Bar {
        open_time_ms: pre_ms,
        open: 1500.0,
        high: 1500.8,
        low: 1499.5,
        close: 1500.4,
        volume: 50.0,
        close_time_ms: pre_ms + 59_999,
    });
    let ready_ms = pre_ms + 60_000;
    eng.update_portfolio_equity(10_000.0, 10_000.0, ready_ms);
    eng.portfolio_book.record_snapshot(
        exchange_binance::PortfolioRiskSnapshot {
            equity_usd: dec("10000"),
            uni_mmr: dec("10"),
            ..Default::default()
        },
        ready_ms,
    );
    let ready_bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1500.00"),
        ask: dec("1500.10"),
        event_time_ms: ready_ms,
    };
    match eng.plan_live_buy_action(&ready_bt, dec("1500.05"), ready_ms) {
        LiveBuyAction::PlaceOrder(approved) => {
            assert!(
                approved.order().client_order_id.contains("_B560_"),
                "expected B560 tag in {}",
                approved.order().client_order_id
            );
            assert!(
                approved.order().qty >= dec("0.015") && approved.order().qty <= dec("0.050"),
                "unexpected B560 qty {}",
                approved.order().qty
            );
        }
        other => panic!("expected B-560 PlaceOrder after 30d warmup, got {other:?}"),
    }
}

#[tokio::test]
async fn unified_transfer_all_four_routes_and_accounting_conservation() {
    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Shadow);

    // Inspect initial sleeves & re-base to exact $0-Reserve live scenario:
    // Master ETH = $2,000 (eth_z1 = $800, eth_02 = $1,200, Reserve = $0)
    // Master SOL = $600  (sol_b428 = $600, Reserve = $0)
    let (st0, ov0) = get_json(&state, "/api/portfolio/overview").await;
    assert_eq!(st0, StatusCode::OK);
    let find_sleeve = |ov: &Value, slot_id: &str| -> Value {
        ov["masters"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|m| m["sleeves"].as_array().unwrap().iter())
            .find(|s| s["slot_id"].as_str() == Some(slot_id))
            .unwrap()
            .clone()
    };
    let find_master = |ov: &Value, mid: &str| -> Value {
        ov["masters"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["master_id"].as_str() == Some(mid))
            .unwrap()
            .clone()
    };

    let slv_eth1 = find_sleeve(&ov0, "eth_z1")["sleeve_id"]
        .as_str()
        .unwrap()
        .to_string();
    let slv_eth2 = find_sleeve(&ov0, "eth_02")["sleeve_id"]
        .as_str()
        .unwrap()
        .to_string();
    let slv_sol = find_sleeve(&ov0, "sol_b428")["sleeve_id"]
        .as_str()
        .unwrap()
        .to_string();

    // Set eth_z1 -> $800, eth_02 -> $1,200, Master ETH opening -> $2,000, sol_b428 -> $600, Master SOL opening -> $600
    assert_eq!(
        post_json(
            &state,
            "/api/portfolio/sleeves/budget",
            json!({ "sleeve_id": slv_eth1, "allocated_capital_usd": 800.0 })
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        post_json(
            &state,
            "/api/portfolio/sleeves/budget",
            json!({ "sleeve_id": slv_eth2, "allocated_capital_usd": 1200.0 })
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        post_json(
            &state,
            "/api/portfolio/cashflow/opening",
            json!({ "master_id": "master_eth", "amount_usd": 2000.0 })
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        post_json(
            &state,
            "/api/portfolio/sleeves/budget",
            json!({ "sleeve_id": slv_sol, "allocated_capital_usd": 600.0 })
        )
        .await
        .0,
        StatusCode::OK
    );
    let (st_setup, ov_setup) = post_json(
        &state,
        "/api/portfolio/cashflow/opening",
        json!({ "master_id": "master_sol", "amount_usd": 600.0 }),
    )
    .await;
    assert_eq!(st_setup, StatusCode::OK, "setup failed: {ov_setup}");
    assert_eq!(
        find_master(&ov_setup["overview"], "master_eth")["unallocated_reserve_usd"]
            .as_f64()
            .unwrap(),
        0.0
    );
    assert_eq!(
        find_master(&ov_setup["overview"], "master_sol")["unallocated_reserve_usd"]
            .as_f64()
            .unwrap(),
        0.0
    );
    let ledger_len_0 = ov_setup["overview"]["cashflow_ledger"]
        .as_array()
        .unwrap()
        .len();

    // ROUTE A: Same-Master Sub-Account -> Sub-Account (eth_z1 -> eth_02, $350) even when Reserve = $0!
    let (st_a, res_a) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "SLEEVE",
            "from_id": slv_eth1,
            "to_kind": "SLEEVE",
            "to_id": slv_eth2,
            "amount_usd": 350.0,
            "note": "ย้ายงบ B-206 -> B-560"
        }),
    )
    .await;
    assert_eq!(st_a, StatusCode::OK, "Route A failed: {res_a}");
    assert_eq!(
        res_a["transfer"]["transfer_kind"],
        "SAME_MASTER_SLEEVE_TO_SLEEVE"
    );
    assert_eq!(res_a["transfer"]["cross_master"], false);
    assert!(res_a["transfer"]["entries"].as_array().unwrap().is_empty());
    assert_eq!(
        res_a["overview"]["cashflow_ledger"]
            .as_array()
            .unwrap()
            .len(),
        ledger_len_0,
        "Same-master sleeve transfer must not create fake cashflow entries"
    );
    assert_eq!(
        find_sleeve(&res_a["overview"], "eth_z1")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        450.0
    );
    assert_eq!(
        find_sleeve(&res_a["overview"], "eth_02")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        1550.0
    );
    assert_eq!(
        find_master(&res_a["overview"], "master_eth")["capital_usd"]
            .as_f64()
            .unwrap(),
        2000.0
    );
    // Verify live EngineSlot & SQLite capital_base + sleeve_o12_cap updated immediately.
    {
        let s1 = state.slot("eth_z1").unwrap();
        let e1 = s1.engine.lock().unwrap();
        assert_eq!(e1.config.initial_capital_usdc, 450.0);
        assert_eq!(e1.ledger.get_capital_base_usdc().unwrap(), 450.0);
        assert_eq!(e1.config.sleeve_o12_loss_cap_usd, Some(Decimal::from(450)));
    }
    {
        let s2 = state.slot("eth_02").unwrap();
        let e2 = s2.engine.lock().unwrap();
        assert_eq!(e2.config.initial_capital_usdc, 1550.0);
        assert_eq!(e2.ledger.get_capital_base_usdc().unwrap(), 1550.0);
        assert_eq!(e2.config.sleeve_o12_loss_cap_usd, Some(Decimal::from(1550)));
    }

    // ROUTE B: Cross-Master Sub-Account -> Sub-Account (sol_b428 -> eth_02, $300) when BOTH Reserves = $0!
    let (st_b, res_b) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "SLEEVE",
            "from_id": slv_sol,
            "to_kind": "SLEEVE",
            "to_id": slv_eth2,
            "amount_usd": 300.0
        }),
    )
    .await;
    assert_eq!(st_b, StatusCode::OK, "Route B failed: {res_b}");
    assert_eq!(
        res_b["transfer"]["transfer_kind"],
        "CROSS_MASTER_SLEEVE_TO_SLEEVE"
    );
    assert_eq!(res_b["transfer"]["cross_master"], true);
    assert!(res_b["transfer"]["transfer_group_id"].is_string());
    assert_eq!(res_b["transfer"]["entries"].as_array().unwrap().len(), 2);
    assert_eq!(
        res_b["overview"]["cashflow_ledger"]
            .as_array()
            .unwrap()
            .len(),
        ledger_len_0 + 2
    );
    assert_eq!(
        find_sleeve(&res_b["overview"], "sol_b428")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        300.0
    );
    assert_eq!(
        find_sleeve(&res_b["overview"], "eth_02")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        1850.0
    );
    assert_eq!(
        find_master(&res_b["overview"], "master_sol")["capital_usd"]
            .as_f64()
            .unwrap(),
        300.0
    );
    assert_eq!(
        find_master(&res_b["overview"], "master_eth")["capital_usd"]
            .as_f64()
            .unwrap(),
        2300.0
    );
    assert_eq!(
        res_b["overview"]["grand_total"]["total_capital_usd"]
            .as_f64()
            .unwrap(),
        2600.0
    );
    // Verify Master buying budget propagated to live RiskGate on both ETH & SOL slots.
    {
        let s2 = state.slot("eth_02").unwrap();
        let e2 = s2.engine.lock().unwrap();
        assert_eq!(e2.config.max_portfolio_loss_usd, Decimal::from(2300));
        assert_eq!(e2.config.sleeve_o12_loss_cap_usd, Some(Decimal::from(1850)));
    }
    {
        let ss = state.slot("sol_b428").unwrap();
        let es = ss.engine.lock().unwrap();
        assert_eq!(es.config.max_portfolio_loss_usd, Decimal::from(300));
        assert_eq!(es.config.sleeve_o12_loss_cap_usd, Some(Decimal::from(300)));
        assert_eq!(es.ledger.get_capital_base_usdc().unwrap(), 300.0);
    }

    // ROUTE C1: Same-Master Sleeve -> Master Reserve (eth_z1 -> master_eth Reserve, $50)
    let (st_c1, res_c1) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "SLEEVE",
            "from_id": slv_eth1,
            "to_kind": "MASTER_RESERVE",
            "to_id": "master_eth",
            "amount_usd": 50.0
        }),
    )
    .await;
    assert_eq!(st_c1, StatusCode::OK, "Route C1 failed: {res_c1}");
    assert_eq!(
        res_c1["transfer"]["transfer_kind"],
        "SAME_MASTER_SLEEVE_TO_RESERVE"
    );
    assert_eq!(
        find_sleeve(&res_c1["overview"], "eth_z1")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        400.0
    );
    assert_eq!(
        find_master(&res_c1["overview"], "master_eth")["unallocated_reserve_usd"]
            .as_f64()
            .unwrap(),
        50.0
    );

    // ROUTE C2: Cross-Master Sleeve -> Master Reserve (sol_b428 -> master_eth Reserve, $100)
    let (st_c2, res_c2) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "SLEEVE",
            "from_id": slv_sol,
            "to_kind": "MASTER_RESERVE",
            "to_id": "master_eth",
            "amount_usd": 100.0
        }),
    )
    .await;
    assert_eq!(st_c2, StatusCode::OK, "Route C2 failed: {res_c2}");
    assert_eq!(
        res_c2["transfer"]["transfer_kind"],
        "CROSS_MASTER_SLEEVE_TO_RESERVE"
    );
    assert_eq!(
        find_sleeve(&res_c2["overview"], "sol_b428")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        200.0
    );
    assert_eq!(
        find_master(&res_c2["overview"], "master_eth")["capital_usd"]
            .as_f64()
            .unwrap(),
        2400.0
    );
    assert_eq!(
        find_master(&res_c2["overview"], "master_eth")["unallocated_reserve_usd"]
            .as_f64()
            .unwrap(),
        150.0
    );

    // ROUTE D1: Same-Master Reserve -> Sleeve (master_eth Reserve -> eth_02, $50)
    let (st_d1, res_d1) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "MASTER_RESERVE",
            "from_id": "master_eth",
            "to_kind": "SLEEVE",
            "to_id": slv_eth2,
            "amount_usd": 50.0
        }),
    )
    .await;
    assert_eq!(st_d1, StatusCode::OK, "Route D1 failed: {res_d1}");
    assert_eq!(
        res_d1["transfer"]["transfer_kind"],
        "SAME_MASTER_RESERVE_TO_SLEEVE"
    );
    assert_eq!(
        find_sleeve(&res_d1["overview"], "eth_02")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        1900.0
    );
    assert_eq!(
        find_master(&res_d1["overview"], "master_eth")["unallocated_reserve_usd"]
            .as_f64()
            .unwrap(),
        100.0
    );

    // ROUTE D2: Cross-Master Reserve -> Sleeve (master_eth Reserve -> sol_b428, $60)
    let (st_d2, res_d2) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "MASTER_RESERVE",
            "from_id": "master_eth",
            "to_kind": "SLEEVE",
            "to_id": slv_sol,
            "amount_usd": 60.0
        }),
    )
    .await;
    assert_eq!(st_d2, StatusCode::OK, "Route D2 failed: {res_d2}");
    assert_eq!(
        res_d2["transfer"]["transfer_kind"],
        "CROSS_MASTER_RESERVE_TO_SLEEVE"
    );
    assert_eq!(
        find_sleeve(&res_d2["overview"], "sol_b428")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        260.0
    );
    assert_eq!(
        find_master(&res_d2["overview"], "master_eth")["unallocated_reserve_usd"]
            .as_f64()
            .unwrap(),
        40.0
    );

    // ROUTE D3: Cross-Master Reserve -> Reserve (master_eth Reserve -> master_sol Reserve, $40)
    let (st_d3, res_d3) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "MASTER_RESERVE",
            "from_id": "master_eth",
            "to_kind": "MASTER_RESERVE",
            "to_id": "master_sol",
            "amount_usd": 40.0
        }),
    )
    .await;
    assert_eq!(st_d3, StatusCode::OK, "Route D3 failed: {res_d3}");
    assert_eq!(
        res_d3["transfer"]["transfer_kind"],
        "CROSS_MASTER_RESERVE_TO_RESERVE"
    );
    assert_eq!(
        find_master(&res_d3["overview"], "master_eth")["unallocated_reserve_usd"]
            .as_f64()
            .unwrap(),
        0.0
    );
    assert_eq!(
        find_master(&res_d3["overview"], "master_sol")["unallocated_reserve_usd"]
            .as_f64()
            .unwrap(),
        40.0
    );
    assert_eq!(
        res_d3["overview"]["grand_total"]["total_capital_usd"]
            .as_f64()
            .unwrap(),
        2600.0
    );

    // Backward compatibility: legacy POST /api/portfolio/cashflow/transfer still works!
    let (st_leg, res_leg) = post_json(
        &state,
        "/api/portfolio/cashflow/transfer",
        json!({
            "from_master_id": "master_sol",
            "to_master_id": "master_eth",
            "amount_usd": 40.0,
            "note": "legacy route check"
        }),
    )
    .await;
    assert_eq!(st_leg, StatusCode::OK, "Legacy route failed: {res_leg}");
    assert_eq!(
        find_master(&res_leg["overview"], "master_eth")["capital_usd"]
            .as_f64()
            .unwrap(),
        2340.0
    );
    assert_eq!(
        find_master(&res_leg["overview"], "master_sol")["capital_usd"]
            .as_f64()
            .unwrap(),
        260.0
    );

    // Persistence across restart check.
    let reloaded = z1_runtime::PortfolioRegistry::load_or_bootstrap(&state.engines);
    let ov_rel = reloaded.build_overview(&state.engines, state.binance_pm_health());
    assert_eq!(
        ov_rel["grand_total"]["total_capital_usd"].as_f64().unwrap(),
        2600.0
    );
    assert_eq!(
        find_sleeve(&ov_rel, "eth_z1")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        400.0
    );
    assert_eq!(
        find_sleeve(&ov_rel, "eth_02")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        1900.0
    );
    assert_eq!(
        find_sleeve(&ov_rel, "sol_b428")["allocated_capital_usd"]
            .as_f64()
            .unwrap(),
        260.0
    );
}

#[tokio::test]
async fn unified_transfer_safe_guard_override_and_error_cases() {
    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Shadow);

    // Add a pending OPEN_BUY of 0.10 ETH @ $2,000 ($200) on eth_z1 alongside its existing $100 OPEN_TP.
    // Total used_buying_usd = $300; allocated = $2,600 -> safe_transferable = $2,300, hard = $2,599.
    {
        let s1 = state.slot("eth_z1").unwrap();
        let eng = s1.engine.lock().unwrap();
        eng.ledger
            .create_open_buy("Z1B218_B206_PEND_BUY", "OP99", 2000.0, 0.10, "B206")
            .unwrap();
    }

    let (st0, ov0) = get_json(&state, "/api/portfolio/overview").await;
    assert_eq!(st0, StatusCode::OK);
    let eth1 = ov0["masters"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["sleeves"].as_array().unwrap().iter())
        .find(|s| s["slot_id"].as_str() == Some("eth_z1"))
        .unwrap()
        .clone();
    let eth2_id = ov0["masters"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["sleeves"].as_array().unwrap().iter())
        .find(|s| s["slot_id"].as_str() == Some("eth_02"))
        .unwrap()["sleeve_id"]
        .as_str()
        .unwrap()
        .to_string();
    let eth3_arch_id = ov0["masters"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["sleeves"].as_array().unwrap().iter())
        .find(|s| s["status"].as_str() == Some("ARCHIVED"))
        .unwrap()["sleeve_id"]
        .as_str()
        .unwrap()
        .to_string();
    let eth1_id = eth1["sleeve_id"].as_str().unwrap().to_string();

    assert_eq!(eth1["inventory_cost_usd"].as_f64().unwrap(), 100.0);
    assert_eq!(eth1["pending_buy_usd"].as_f64().unwrap(), 200.0);
    assert_eq!(eth1["used_buying_usd"].as_f64().unwrap(), 300.0);
    assert_eq!(eth1["safe_transferable_usd"].as_f64().unwrap(), 2300.0);
    assert_eq!(eth1["hard_transferable_usd"].as_f64().unwrap(), 2599.0);

    // 1. Default Safe Guard blocks over-transferring ($2,301 > $2,300 safe max).
    let (st_block, err_block) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "SLEEVE",
            "from_id": eth1_id,
            "to_kind": "SLEEVE",
            "to_id": eth2_id,
            "amount_usd": 2301.0
        }),
    )
    .await;
    assert_eq!(
        st_block,
        StatusCode::CONFLICT,
        "expected safe guard block: {err_block}"
    );

    // 2. ACTIVE running bot blocks override even when allow_below_inventory = true.
    {
        let s1 = state.slot("eth_z1").unwrap();
        let mut eng = s1.engine.lock().unwrap();
        eng.telemetry.running = true;
        eng.config.drain_only = false;
    }
    let (st_act, err_act) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "SLEEVE",
            "from_id": eth1_id,
            "to_kind": "SLEEVE",
            "to_id": eth2_id,
            "amount_usd": 2350.0,
            "allow_below_inventory": true
        }),
    )
    .await;
    assert_eq!(
        st_act,
        StatusCode::CONFLICT,
        "ACTIVE bot must block override: {err_act}"
    );

    // 3. DRAIN_ONLY allows explicit override down to >= $1.00 floor!
    {
        let s1 = state.slot("eth_z1").unwrap();
        let mut eng = s1.engine.lock().unwrap();
        eng.config.drain_only = true;
    }
    let (st_drain_ok, res_drain) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "SLEEVE",
            "from_id": eth1_id,
            "to_kind": "SLEEVE",
            "to_id": eth2_id,
            "amount_usd": 2350.0,
            "allow_below_inventory": true
        }),
    )
    .await;
    assert_eq!(
        st_drain_ok,
        StatusCode::OK,
        "DRAIN_ONLY override should succeed: {res_drain}"
    );
    // eth_z1 now has $250.00 left; cannot drop below $1.00 floor ($249.50 must fail).
    let (st_floor, _) = post_json(
        &state,
        "/api/portfolio/transfer",
        json!({
            "from_kind": "SLEEVE",
            "from_id": eth1_id,
            "to_kind": "SLEEVE",
            "to_id": eth2_id,
            "amount_usd": 249.50,
            "allow_below_inventory": true
        }),
    )
    .await;
    assert_eq!(st_floor, StatusCode::CONFLICT);

    // 4. Reject identical endpoints, archived sleeves, and invalid endpoint kind.
    assert_eq!(
        post_json(
            &state,
            "/api/portfolio/transfer",
            json!({
                "from_kind": "SLEEVE",
                "from_id": eth1_id,
                "to_kind": "SLEEVE",
                "to_id": eth1_id,
                "amount_usd": 10.0
            })
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        post_json(
            &state,
            "/api/portfolio/transfer",
            json!({
                "from_kind": "MASTER_RESERVE",
                "from_id": "master_eth",
                "to_kind": "MASTER_RESERVE",
                "to_id": "master_eth",
                "amount_usd": 10.0
            })
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        post_json(
            &state,
            "/api/portfolio/transfer",
            json!({
                "from_kind": "SLEEVE",
                "from_id": eth3_arch_id,
                "to_kind": "SLEEVE",
                "to_id": eth2_id,
                "amount_usd": 10.0
            })
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        post_json(
            &state,
            "/api/portfolio/transfer",
            json!({
                "from_kind": "UNKNOWN",
                "from_id": eth1_id,
                "to_kind": "SLEEVE",
                "to_id": eth2_id,
                "amount_usd": 10.0
            })
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_state_polling_and_unified_transfers_never_deadlock() {
    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Shadow);

    let (st0, ov0) = get_json(&state, "/api/portfolio/overview").await;
    assert_eq!(st0, StatusCode::OK);
    let get_slv = |slot: &str| -> String {
        ov0["masters"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|m| m["sleeves"].as_array().unwrap().iter())
            .find(|s| s["slot_id"].as_str() == Some(slot))
            .unwrap()["sleeve_id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let eth1 = get_slv("eth_z1");
    let eth2 = get_slv("eth_02");
    let sol = get_slv("sol_b428");

    let result = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        let s_poll1 = Arc::clone(&state);
        let s_poll2 = Arc::clone(&state);
        let s_mut = Arc::clone(&state);

        let poller_state = tokio::spawn(async move {
            for _ in 0..80 {
                let (st1, _) = get_json(&s_poll1, "/api/state?engine=eth_z1").await;
                assert_eq!(st1, StatusCode::OK);
                let (st2, _) = get_json(&s_poll1, "/api/state?engine=sol_b428").await;
                assert_eq!(st2, StatusCode::OK);
            }
        });
        let poller_ov = tokio::spawn(async move {
            for _ in 0..40 {
                let (st, _) = get_json(&s_poll2, "/api/portfolio/overview").await;
                assert_eq!(st, StatusCode::OK);
            }
        });
        let mutator = tokio::spawn(async move {
            for i in 0..8 {
                let (s1, r1) = post_json(
                    &s_mut,
                    "/api/portfolio/transfer",
                    json!({
                        "from_kind": "SLEEVE",
                        "from_id": eth1,
                        "to_kind": "SLEEVE",
                        "to_id": eth2,
                        "amount_usd": 25.0,
                        "note": format!("stress-same-{i}")
                    }),
                )
                .await;
                assert_eq!(s1, StatusCode::OK, "same-master transfer failed: {r1}");
                let (s2, r2) = post_json(
                    &s_mut,
                    "/api/portfolio/transfer",
                    json!({
                        "from_kind": "SLEEVE",
                        "from_id": eth2,
                        "to_kind": "SLEEVE",
                        "to_id": sol,
                        "amount_usd": 20.0,
                        "note": format!("stress-cross-out-{i}")
                    }),
                )
                .await;
                assert_eq!(s2, StatusCode::OK, "cross-master out failed: {r2}");
                let (s3, r3) = post_json(
                    &s_mut,
                    "/api/portfolio/transfer",
                    json!({
                        "from_kind": "SLEEVE",
                        "from_id": sol,
                        "to_kind": "SLEEVE",
                        "to_id": eth1,
                        "amount_usd": 20.0,
                        "note": format!("stress-cross-back-{i}")
                    }),
                )
                .await;
                assert_eq!(s3, StatusCode::OK, "cross-master back failed: {r3}");
            }
        });

        poller_state.await.unwrap();
        poller_ov.await.unwrap();
        mutator.await.unwrap();
    })
    .await;

    assert!(
        result.is_ok(),
        "Deadlock detected between /api/state polling and unified transfers!"
    );
}

#[tokio::test]
async fn consolidated_analytics_aggregates_monthly_matched_volume_across_sleeves_and_masters() {
    let dir = tempfile::tempdir().unwrap();
    let state = build_four_slot_fleet(dir.path(), ExecutionMode::Paper);

    // Seed seen trades across 2026-12 and 2027-01 across ETH sleeves (eth_z1 + eth_02) and SOL (sol_b428)
    let ts_dec = 1_797_336_000_000_i64; // 2026-12-15T12:00:00Z
    let ts_jan = 1_798_790_400_000_i64; // 2027-01-01T08:00:00Z
    {
        let s1 = state.slot("eth_z1").unwrap();
        let eng = s1.engine.lock().unwrap();
        eng.ledger
            .record_seen_trade(&ledger_store::SeenTradeInput {
                trade_id: "E1-DEC-B".into(),
                order_id: "OE1-1".into(),
                client_order_id: "Z1B218_B206_E1_BUY".into(),
                lot_id: 1,
                side: "BUY".into(),
                qty: 0.10,
                price: 2000.0,
                quote_qty: 200.0,
                commission: 0.04,
                realized_pnl: 0.0,
                is_maker: true,
                trade_time_ms: ts_dec,
            })
            .unwrap();
        eng.ledger
            .record_seen_trade(&ledger_store::SeenTradeInput {
                trade_id: "E1-JAN-S".into(),
                order_id: "OE1-2".into(),
                client_order_id: "Z1B218_B206_E1_TP".into(),
                lot_id: 1,
                side: "SELL".into(),
                qty: 0.10,
                price: 2425.30,
                quote_qty: 242.53,
                commission: 0.0485,
                realized_pnl: 42.53,
                is_maker: true,
                trade_time_ms: ts_jan,
            })
            .unwrap();
    }
    {
        let s2 = state.slot("eth_02").unwrap();
        let eng = s2.engine.lock().unwrap();
        eng.ledger
            .record_seen_trade(&ledger_store::SeenTradeInput {
                trade_id: "E2-DEC-B".into(),
                order_id: "OE2-1".into(),
                client_order_id: "Z1E002_B560_E1_BUY".into(),
                lot_id: 1,
                side: "BUY".into(),
                qty: 0.05,
                price: 2000.0,
                quote_qty: 100.0,
                commission: 0.04,
                realized_pnl: 0.0,
                is_maker: false,
                trade_time_ms: ts_dec + 60_000,
            })
            .unwrap();
    }
    {
        let s_sol = state.slot("sol_b428").unwrap();
        let eng = s_sol.engine.lock().unwrap();
        // COIN-M 3 contracts @ $10/contract = $30 turnover
        eng.ledger
            .record_seen_trade(&ledger_store::SeenTradeInput {
                trade_id: "SOL-JAN-B".into(),
                order_id: "OS1-1".into(),
                client_order_id: "Z1S428_B428_E1_BUY".into(),
                lot_id: 1,
                side: "BUY".into(),
                qty: 3.0,
                price: 100.0,
                quote_qty: 30.0,
                commission: 0.0001,
                realized_pnl: 0.0,
                is_maker: true,
                trade_time_ms: ts_jan + 60_000,
            })
            .unwrap();
    }

    let (st, ov) = get_json(&state, "/api/portfolio/overview").await;
    assert_eq!(st, StatusCode::OK);

    // 1. ETH Master consolidated monthly volume merges eth_z1 + eth_02 in 2026-12 and keeps 2027-01 separate
    let eth_master = ov["masters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["master_id"] == "master_eth")
        .unwrap();
    let eth_vol = &eth_master["analytics"]["executed_volume"];
    let eth_m = eth_vol["monthly"].as_array().unwrap();
    assert_eq!(eth_m.len(), 2);
    assert_eq!(eth_m[0]["month"], "2026-12");
    assert_eq!(eth_m[1]["month"], "2027-01");
    assert!((eth_m[0]["buy_vol_qty"].as_f64().unwrap() - 0.15).abs() < 1e-6);
    assert!((eth_m[0]["total_turnover_usdc"].as_f64().unwrap() - 300.0).abs() < 1e-2);
    assert_eq!(eth_m[0]["matched_trade_count"].as_u64().unwrap(), 2);
    assert_eq!(eth_m[0]["maker_trade_count"].as_u64().unwrap(), 1);
    assert!((eth_m[1]["sell_vol_qty"].as_f64().unwrap() - 0.10).abs() < 1e-6);
    assert!((eth_m[1]["total_turnover_usdc"].as_f64().unwrap() - 242.53).abs() < 1e-2);

    // Exact sum parity for ETH Master
    let eth_turn_sum: f64 = eth_m
        .iter()
        .map(|r| r["total_turnover_usdc"].as_f64().unwrap())
        .sum();
    assert!((eth_turn_sum - eth_vol["total_turnover_usdc"].as_f64().unwrap()).abs() < 1e-2);

    // 2. Grand Total merges ETH + SOL across months ($300 in 2026-12, $242.53 + $30 = $272.53 in 2027-01)
    let gt_vol = &ov["grand_total"]["analytics"]["executed_volume"];
    let gt_m = gt_vol["monthly"].as_array().unwrap();
    assert_eq!(gt_m.len(), 2);
    assert_eq!(gt_m[0]["month"], "2026-12");
    assert_eq!(gt_m[1]["month"], "2027-01");
    assert!((gt_m[0]["total_turnover_usdc"].as_f64().unwrap() - 300.0).abs() < 1e-2);
    assert!((gt_m[1]["total_turnover_usdc"].as_f64().unwrap() - 272.53).abs() < 1e-2);
    assert_eq!(gt_m[1]["matched_trade_count"].as_u64().unwrap(), 2);
    let gt_turn_sum: f64 = gt_m
        .iter()
        .map(|r| r["total_turnover_usdc"].as_f64().unwrap())
        .sum();
    assert!((gt_turn_sum - gt_vol["total_turnover_usdc"].as_f64().unwrap()).abs() < 1e-2);
}

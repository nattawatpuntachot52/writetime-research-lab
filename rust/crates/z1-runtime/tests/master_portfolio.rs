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
        .attach_tp_order(id, &format!("{prefix}_{model}_E{idx}_TP"), &format!("T{idx}"), exit)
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
    let l1 = Arc::new(LedgerStore::open_with_options(dir.join("state.db"), "Z1B218", None, 2600.0).unwrap());
    // 0.1 ETH bought at 2000 sold at 2425.30 -> +$42.53 realized
    seed_closed_lot(&l1, "Z1B218", "B206", 1, 2000.0, 0.1, 2425.30);
    let open1 = l1.create_open_buy("Z1B218_B206_E2_BUY", "O2", 2000.0, 0.05, "B206").unwrap();
    l1.mark_buy_filled(open1, 0.05, 2000.0, 0.0).unwrap();
    l1.attach_tp_order(open1, "Z1B218_B206_E2_TP", "T2", 2050.0).unwrap();
    let mut e1 = Z1RuntimeEngine::new(cfg1, eth_filters(), l1.clone()).unwrap();
    e1.portfolio_book = book.clone();
    e1.exposure_key = "eth_z1".into();
    let s1 = EngineSlot::new("eth_z1", "ETHUSDC · B-206 · USD-M", "B-206", AccountType::PortfolioMargin, e1);

    // 2. eth_02 (B529, $1,000 capital, 1 closed lot -> +$26.47, 1 open lot)
    let mut cfg2 = RuntimeConfig::eth_b529_usdm_default();
    cfg2.mode = mode;
    cfg2.client_prefix = "Z1E002".into();
    cfg2.max_open_qty = Decimal::ONE;
    cfg2.initial_capital_usdc = 1000.0;
    cfg2.max_portfolio_loss_usd = Decimal::from(1000);
    let l2 = Arc::new(
        LedgerStore::open_with_options(dir.join("eth_02").join("state.db"), "Z1E002", None, 0.0)
            .unwrap(),
    );
    l2.allocate_eth_bot("B529", "1.0", 1000.0).unwrap();
    seed_closed_lot(&l2, "Z1E002", "B529", 1, 2000.0, 0.1, 2264.70);
    let open2 = l2.create_open_buy("Z1E002_B529_E2_BUY", "O2", 2000.0, 0.05, "B529").unwrap();
    l2.mark_buy_filled(open2, 0.05, 2000.0, 0.0).unwrap();
    l2.attach_tp_order(open2, "Z1E002_B529_E2_TP", "T2", 2050.0).unwrap();
    let mut e2 = Z1RuntimeEngine::new(cfg2, eth_filters(), l2.clone()).unwrap();
    e2.portfolio_book = book.clone();
    e2.exposure_key = "eth_02".into();
    let s2 = EngineSlot::new("eth_02", "ETH 02 · B-529 · USD-M", "B-529", AccountType::PortfolioMargin, e2);

    // 3. eth_03 (B280, $300 capital, 1 closed lot -> +$9.69, 0 open lots, stopped -> auto-archive!)
    let mut cfg3 = RuntimeConfig::eth_b280_usdm_default();
    cfg3.mode = mode;
    cfg3.client_prefix = "Z1E003".into();
    cfg3.max_open_qty = Decimal::new(20, 2);
    cfg3.initial_capital_usdc = 300.0;
    cfg3.max_portfolio_loss_usd = Decimal::from(1000);
    let l3 = Arc::new(
        LedgerStore::open_with_options(dir.join("eth_03").join("state.db"), "Z1E003", None, 0.0)
            .unwrap(),
    );
    l3.allocate_eth_bot("B280", "0.2", 300.0).unwrap();
    seed_closed_lot(&l3, "Z1E003", "B280", 1, 2000.0, 0.1, 2096.90);
    let mut e3 = Z1RuntimeEngine::new(cfg3, eth_filters(), l3.clone()).unwrap();
    e3.portfolio_book = book.clone();
    e3.exposure_key = "eth_03".into();
    let s3 = EngineSlot::new("eth_03", "ETH 03 · B-280 · USD-M", "B-280", AccountType::PortfolioMargin, e3);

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
    let open4 = l4.create_open_buy("Z1B428_B428_E2_BUY", "O2", 90.0, 3.0, "B428").unwrap();
    l4.mark_buy_filled(open4, 3.0, 90.0, 0.0).unwrap();
    l4.attach_tp_order(open4, "Z1B428_B428_E2_TP", "T2", 92.0).unwrap();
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
        gt["analytics"]["profit_metrics"]["closed_lots"].as_u64().unwrap(),
        4
    );
    assert_eq!(
        gt["analytics"]["capital_base_usd"].as_f64().unwrap(),
        4500.0
    );

    // 2. Master ETH & Master SOL separated cleanly with eth_03 archived & slot freed.
    let masters = ov["masters"].as_array().unwrap();
    assert_eq!(masters.len(), 2);
    let m_eth = masters.iter().find(|m| m["master_id"] == "master_eth").unwrap();
    let m_sol = masters.iter().find(|m| m["master_id"] == "master_sol").unwrap();
    assert_eq!(m_eth["capital_usd"].as_f64().unwrap(), 3900.0);
    assert_eq!(m_eth["allocated_capital_usd"].as_f64().unwrap(), 3600.0);
    assert_eq!(m_eth["unallocated_reserve_usd"].as_f64().unwrap(), 300.0);
    assert!((m_eth["realized_pnl_usd"].as_f64().unwrap() - 78.69).abs() < 0.01);
    assert_eq!(m_eth["free_slots"], json!(["eth_03"]));
    assert_eq!(m_sol["capital_usd"].as_f64().unwrap(), 600.0);
    assert!((m_sol["realized_pnl_usd"].as_f64().unwrap() - 0.78).abs() < 0.02);

    // 3. Over-allocation & shrinking Master below allocated MUST reject with 409.
    let (st_over, _) = post_json(
        &state,
        "/api/portfolio/sleeves",
        json!({
            "master_id": "master_eth",
            "model": "B280",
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

    // Increase Master ETH O12 to $1,200 so there is $200 unallocated O12 room for resumed sleeve.
    let (st_m_o12, _) = post_json(
        &state,
        "/api/portfolio/masters",
        json!({
            "master_id": "master_eth",
            "o12_cap_usd": 1200.0
        }),
    )
    .await;
    assert_eq!(st_m_o12, StatusCode::OK);

    // 4. RESUME archived B-280 sleeve -> zero double-count invariant!
    let archived_id = ov["archived_by_model"]["master_eth:B280"][0]["sleeve_id"]
        .as_str()
        .unwrap()
        .to_string();
    let (st_res, res_body) = post_json(
        &state,
        "/api/portfolio/sleeves",
        json!({
            "master_id": "master_eth",
            "model": "B280",
            "allocated_capital_usd": 250.0,
            "max_open_qty": 0.25,
            "o12_cap_usd": 100.0,
            "history_mode": "resume",
            "resume_sleeve_id": archived_id
        }),
    )
    .await;
    assert_eq!(st_res, StatusCode::OK, "Resume failed: {res_body}");
    let gt_after_resume = &res_body["overview"]["grand_total"];
    assert_eq!(gt_after_resume["unallocated_reserve_usd"].as_f64().unwrap(), 50.0);
    assert_eq!(gt_after_resume["archived_sleeves_count"].as_u64().unwrap(), 0);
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
            "model": "B280",
            "allocated_capital_usd": 200.0,
            "max_open_qty": 0.20,
            "o12_cap_usd": 100.0,
            "history_mode": "fresh"
        }),
    )
    .await;
    assert_eq!(st_fresh, StatusCode::OK, "Fresh start failed: {fresh_body}");
    let gt_after_fresh = &fresh_body["overview"]["grand_total"];
    assert_eq!(gt_after_fresh["unallocated_reserve_usd"].as_f64().unwrap(), 100.0);
    assert_eq!(gt_after_fresh["archived_sleeves_count"].as_u64().unwrap(), 1);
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
            .create_open_buy("Z1E002_B529_E9_BUY", "O9", 1900.0, 0.02, "B529")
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
    assert_eq!(drain_res["drain_cancel"]["canceled_buys"].as_u64().unwrap(), 1);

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
            .list_lots(Some(&[LotStatus::OpenBuy, LotStatus::Holding, LotStatus::OpenTp]))
            .unwrap();
        assert!(remaining.is_empty(), "TP must close during Drain-Only without opening new BUYs");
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

    // 4. Per-Sleeve O12 check via /api/state risk_budget on eth_z1:
    // Set Sleeve O12 = $5 while Master O12 = $1,000.
    // Holding 0.05 ETH @ 2000 with zone_low = 1000 already consumes $50 own O12 -> must clamp!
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
    assert_eq!(dash["sleeve_cap_usd"], json!(5.0));
    assert_eq!(dash["sleeve_remaining_usd"], json!(0.0));
    assert_eq!(dash["sleeve_over_usd"], json!(45.0));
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
    // 0.012 ETH @ ~1993 to zone_low 1000 -> ~$11.92 loss > $10 sleeve O12 (even though < $1,000 master O12!)
    let act = eng.plan_live_buy_action(&bt, Decimal::from(2000), now_ms);
    assert_eq!(
        act,
        LiveBuyAction::NoOp("SLEEVE_O12_CAP_EXCEEDED".into()),
        "Per-sleeve O12 MUST block entry even when Master O12 has $988+ headroom"
    );
}

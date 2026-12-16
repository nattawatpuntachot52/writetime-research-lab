use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use exchange_binance::{
    AccountSummary, BookTicker, ExchangeError, ExchangeOrder, ExchangeResult, ExchangeVenue,
    OptionQuote, OrderBookLevel, OrderBookSnapshot, OrderReceipt, OrderTradeUpdate, UserTrade,
    UserWsEvent,
};
use ledger_store::{LedgerStore, LotStatus};
use risk_gate::{ApprovedOrder, KillSwitchState, OrderSide, RiskRejection, ThetaStackProposal};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use tempfile::tempdir;
use tower::ServiceExt;
use trading_core::{Bar, OptionKind, ProductType, SignalValue, SymbolFilters, SyntheticChoice};
use z1_runtime::{
    build_router, cancel_all_owned_with_venue, evaluate_gate_h_options_cycle,
    execute_live_buy_tick, handle_live_user_ws_event, reconcile_with_venue,
    sync_holding_tps_with_venue, AppState, EngineDecision, ExecutionMode, GateHOptionsInput,
    RuntimeConfig, Z1RuntimeEngine,
};

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal")
}

fn ethusdc_filters() -> SymbolFilters {
    SymbolFilters {
        symbol: "ETHUSDC".into(),
        tick_size: dec("0.01"),
        step_size: dec("0.001"),
        min_qty: dec("0.001"),
        min_notional: dec("20"),
        pct_up: dec("1.05"),
        pct_down: dec("0.95"),
        quote_asset: "USDC".into(),
        product_type: ProductType::UsdM,
    }
}

#[tokio::test]
async fn axum_serves_embedded_warroom_ui_enforces_csrf_and_persists_capital() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let engine = Z1RuntimeEngine::new(RuntimeConfig::default(), ethusdc_filters(), ledger).unwrap();
    let state = AppState::new(engine);
    let csrf = state.csrf_token.clone();
    let app = build_router(state);

    // 1. GET / serves embedded HTML with injected CSRF token and security headers
    let resp = app
        .clone()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(resp.headers().get("x-frame-options").unwrap(), "DENY");
    let html = String::from_utf8(
        axum::body::to_bytes(resp.into_body(), 2 * 1024 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(html.contains(&csrf));
    assert!(!html.contains("__Z1_CSRF_TOKEN__"));
    assert!(html.contains("shadow_readonly"));
    assert!(html.contains("chartMarket"));
    assert!(html.contains("connectModal"));
    assert!(html.contains("brokerOrderbookPanel"));

    // 2. POST /api/capital without CSRF -> 403 FORBIDDEN
    let forbidden = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/capital")
                .header("host", "127.0.0.1:8789")
                .body(Body::from(r#"{"amount_usdc":500,"mode":"add"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    // 3. POST /api/capital with valid CSRF -> 200 OK & persisted to SQLite WAL
    let ok = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/capital")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(
                    r#"{"amount_usdc":2600,"mode":"set","note":"rust_test","max_open_qty":1.0}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(ok.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    let parsed: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(
        parsed["state"]["analytics"]["capital_base_usd"],
        json!(2600.0)
    );
    assert_eq!(parsed["state"]["runtime_engine"], json!("rust-z1-runtime"));
    assert_eq!(parsed["state"]["logged_in"], json!(false));
    assert_eq!(
        parsed["state"]["rust_runtime"]["shadow_readonly"],
        json!(true)
    );
    assert_eq!(parsed["state"]["telemetry"]["fast_poll_ms"], json!(0.0));
    assert_eq!(parsed["state"]["telemetry"]["last_loop_ms"], json!(0.0));

    // 4. GET /api/health returns live engine telemetry
    let health = app
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(health.status(), StatusCode::OK);
}

#[test]
fn shadow_mode_canary_cap_watchdog_and_duplicate_ws_fill_chaos() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("state.db");
    let ledger = Arc::new(LedgerStore::open(&db_path, "Z1B218").unwrap());

    // Verify Canary hard ceiling clamps requested max_open_qty = 1.00 down to 0.05 ETH
    let canary_cfg = RuntimeConfig {
        mode: ExecutionMode::Canary,
        max_open_qty: dec("1.00"),
        canary_max_open_qty: dec("0.05"),
        ..RuntimeConfig::default()
    };
    assert_eq!(canary_cfg.effective_max_open_qty(), dec("0.05"));

    // Shadow mode full cycle with deterministic falling bars -> Hooke 5m ARMED (+1)
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Shadow,
        max_open_qty: dec("1.00"),
        ..RuntimeConfig::default()
    };
    let mut engine = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();

    let base_ts = 1_796_200_200_000i64;
    let mut last_sig = SignalValue::Neutral;
    for i in 0..80 {
        let px = 1450.0 - (i as f64) * 0.45;
        let bar = Bar {
            open_time_ms: base_ts + i * 60_000,
            open: px + 0.5,
            high: px + 2.0,
            low: px - 2.0,
            close: px,
            volume: 100.0,
            close_time_ms: base_ts + i * 60_000 + 59_999,
        };
        last_sig = engine.on_closed_bar(&bar);
    }
    assert_eq!(last_sig, SignalValue::Armed);

    let now_ms = base_ts + 80 * 60_000;
    let bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1414.00"),
        ask: dec("1414.01"),
        event_time_ms: now_ms,
    };
    match engine.on_book_ticker(&bt, now_ms) {
        EngineDecision::ShadowWouldBuy { price, qty, .. } => {
            assert_eq!(price, dec("1414.00"));
            assert!(qty > Decimal::ZERO);
        }
        other => panic!("expected ShadowWouldBuy, got {other:?}"),
    }
    assert_eq!(engine.telemetry.shadow_would_buy_count, 1);
    assert!(!engine.telemetry.last_bar_open_utc.is_empty());
    assert!(engine.telemetry.last_loop_ms > 0.0);
    assert!(engine.telemetry.fast_poll_ms > 0.0);

    // CHAOS 1: Stale feed > 5s triggers Watchdog SoftKillCarry automatically
    assert!(engine.check_watchdog(now_ms + 6_500));
    assert_eq!(engine.telemetry.kill_switch, KillSwitchState::SoftKillCarry);
    assert!(matches!(
        engine.on_book_ticker(&bt, now_ms + 6_600),
        EngineDecision::RejectedByRiskGate(RiskRejection::SoftKillCarryActive)
    ));

    // CHAOS 2: WebSocket BUY fill still generates Reduce-Only TP even during SoftKillCarry,
    // AND duplicate replay of the same trade_id is idempotently ignored!
    let ws_fill = OrderTradeUpdate {
        symbol: "ETHUSDC".into(),
        client_order_id: "Z1B218_B206_E1414_1_BUY".into(),
        order_id: "555101".into(),
        side: "BUY".into(),
        execution_type: "TRADE".into(),
        order_status: "FILLED".into(),
        last_filled_qty: dec("0.015"),
        cumulative_filled_qty: dec("0.015"),
        last_filled_price: dec("1414.00"),
        avg_price: dec("1414.00"),
        commission: dec("0.004"),
        realized_profit: dec("0"),
        trade_id: "T-CHAOS-999".into(),
        is_maker: true,
        event_time_ms: now_ms + 6_700,
    };
    let first = engine.on_user_trade_update(&ws_fill, now_ms + 6_700);
    assert!(matches!(
        first,
        Some(EngineDecision::SubmitApprovedOrder(ref ord)) if ord.order().reduce_only
    ));

    // Duplicate replay with identical trade_id MUST be ignored
    let dup = engine.on_user_trade_update(&ws_fill, now_ms + 6_750);
    assert_eq!(
        dup,
        Some(EngineDecision::NoAction("DUPLICATE_TRADE_IGNORED".into()))
    );

    // CHAOS 3: Crash recovery â€” reopen WAL DB and verify audit trail persisted cleanly
    drop(engine);
    drop(ledger);
    let reopened = LedgerStore::open(&db_path, "Z1B218").unwrap();
    let audits = reopened.recent_audit_events(20).unwrap();
    assert!(audits.iter().any(|a| a.event_type == "SHADOW_WOULD_BUY"));
    assert!(audits.iter().any(|a| a.event_type == "KILL_SWITCH"));
}

#[tokio::test]
async fn dashboard_excludes_put_calculator_and_options_route() {
    let html = include_str!("../assets/warroom_ui.html");
    assert!(html.contains("combinedCap"));
    for removed in [
        "putPlan",
        "putUnits",
        "putDifference",
        "Long Put",
        "/api/options/evaluate",
    ] {
        assert!(
            !html.contains(removed),
            "unexpected UI reference: {removed}"
        );
    }
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let engine = Z1RuntimeEngine::new(RuntimeConfig::default(), ethusdc_filters(), ledger).unwrap();
    let response = build_router(AppState::new(engine))
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/options/evaluate")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test]
fn gate_h_options_cycle_validates_o3_surface_synthetic_and_o13_o14_theta_stack() {
    let clean_chain = vec![
        OptionQuote {
            underlying: "ETH".into(),
            expiry_utc: "2026-12-25T08:00:00Z".into(),
            strike: dec("1400"),
            kind: OptionKind::Call,
            bid: dec("255"),
            ask: dec("265"),
        },
        OptionQuote {
            underlying: "ETH".into(),
            expiry_utc: "2026-12-25T08:00:00Z".into(),
            strike: dec("1600"),
            kind: OptionKind::Call,
            bid: dec("115"),
            ask: dec("125"),
        },
        OptionQuote {
            underlying: "ETH".into(),
            expiry_utc: "2026-12-25T08:00:00Z".into(),
            strike: dec("1800"),
            kind: OptionKind::Call,
            bid: dec("35"),
            ask: dec("45"),
        },
    ];

    let ok_input = GateHOptionsInput {
        spot_0: dec("1600"),
        strike_ref: dec("1600"),
        ref_call_mid: dec("135"),
        ref_put_mid: dec("120"),
        discount_factor: dec("1"),
        friction_cost_usd: dec("5"),
        surface_tolerance: dec("0.01"),
        chain_quotes: clean_chain.clone(),
        stack_proposal: ThetaStackProposal {
            core_theta_daily_usd: dec("-12"),
            carry_theta_daily_usd: dec("10"),
            max_negative_theta_budget_daily_usd: dec("4"),
            core_premium_usd: dec("250"),
            segregated_cashflow_reserve_usd: dec("100"),
            stack_worst_case_loss_usd: dec("250"),
            max_portfolio_loss_usd: dec("400"),
            has_naked_short_leg: false,
        },
    };
    let dec_ok = evaluate_gate_h_options_cycle(&ok_input);
    assert!(dec_ok.approved);
    assert_eq!(dec_ok.recommended_kill_switch, KillSwitchState::Normal);
    assert_eq!(
        dec_ok.synthetic_long_call_choice,
        SyntheticChoice::SyntheticLongCallViaFuturesAndPut
    );

    // Corrupt O3 convexity -> must reject and recommend SoftKillCarry (protecting convex core)
    let mut bad_input = ok_input;
    bad_input.chain_quotes[1].bid = dec("210");
    bad_input.chain_quotes[1].ask = dec("220");
    let dec_bad = evaluate_gate_h_options_cycle(&bad_input);
    assert!(!dec_bad.approved);
    assert_eq!(
        dec_bad.recommended_kill_switch,
        KillSwitchState::SoftKillCarry
    );
    assert_eq!(dec_bad.rejection, Some(RiskRejection::SurfaceSanityFailed));
}

#[test]
fn paper_mode_full_cycle_buy_fill_tp_close_analytics_and_sector_heatmap() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Paper,
        max_open_qty: dec("0.20"),
        ..RuntimeConfig::default()
    };
    let mut engine = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();

    // Warm up with falling 1m bars -> Hooke 5m ARMED (+1)
    let base_ts = 1_796_200_200_000i64;
    for i in 0..80 {
        let px = 1450.0 - (i as f64) * 0.45;
        engine.on_closed_bar(&Bar {
            open_time_ms: base_ts + i * 60_000,
            open: px + 0.5,
            high: px + 2.0,
            low: px - 2.0,
            close: px,
            volume: 100.0,
            close_time_ms: base_ts + i * 60_000 + 59_999,
        });
    }
    assert_eq!(engine.telemetry.signal_value, 1);

    // Tick 1: Place resting simulated BUY @ 1414.00
    let t1 = base_ts + 80 * 60_000;
    let d1 = engine.on_book_ticker(
        &BookTicker {
            symbol: "ETHUSDC".into(),
            bid: dec("1414.00"),
            ask: dec("1414.01"),
            event_time_ms: t1,
        },
        t1,
    );
    assert!(matches!(d1, EngineDecision::SubmitApprovedOrder(_)));
    let open_buys = ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap();
    assert_eq!(open_buys.len(), 1);
    assert!((open_buys[0].target_buy_price - 1414.00).abs() < 1e-6);

    // Tick 2: Ask drops to 1413.95 <= 1414.00 -> passive Maker BUY fills & auto-posts OPEN_TP
    let t2 = t1 + 1_000;
    let _ = engine.on_book_ticker(
        &BookTicker {
            symbol: "ETHUSDC".into(),
            bid: dec("1413.94"),
            ask: dec("1413.95"),
            event_time_ms: t2,
        },
        t2,
    );
    let open_tps = ledger.list_lots(Some(&[LotStatus::OpenTp])).unwrap();
    assert_eq!(open_tps.len(), 1, "expected BUY fill to auto-post OPEN_TP");
    let tp_px = open_tps[0].tp_price;
    assert!(tp_px > 1414.00);

    // Tick 3: Bid rises above tp_px -> passive Maker TP fills & closes lot with net positive CF
    let t3 = t2 + 60_000;
    let exit_bid = Decimal::from_str(&format!("{:.2}", tp_px + 0.50)).unwrap();
    let _ = engine.on_book_ticker(
        &BookTicker {
            symbol: "ETHUSDC".into(),
            bid: exit_bid,
            ask: exit_bid + dec("0.01"),
            event_time_ms: t3,
        },
        t3,
    );
    let closed = ledger.list_lots(Some(&[LotStatus::Closed])).unwrap();
    assert_eq!(closed.len(), 1);
    assert!(
        closed[0].realized_pnl_usd > 0.0,
        "expected positive realized net CF, got {}",
        closed[0].realized_pnl_usd
    );

    // Verify full native Rust analytics & Sector Heatmap
    let ana = ledger
        .analytics(1430.0, 0.20, 1000.0, 2000.0, 20.0)
        .unwrap();
    assert_eq!(ana.weekly_realized_cf.len(), 1);
    assert_eq!(ana.accumulated_cf_series.len(), 1);
    assert_eq!(ana.executed_volume.matched_trade_count, 2);
    assert_eq!(ana.executed_volume.maker_trade_count, 2);
    assert!(ana.price_zone_profile.poc_bin.is_some());
    assert!(ana.price_zone_profile.top_cf_bin.is_some());
    assert_eq!(ana.price_zone_profile.total_entries, 1);
    assert_eq!(ana.price_zone_profile.total_exits, 1);
}

#[derive(Default)]
struct MockExchangeState {
    fail_open_read: bool,
    submit_calls: u32,
    next_oid: u64,
    next_submit_rejection: Option<i64>,
    open_orders: HashMap<String, ExchangeOrder>,
    all_orders: HashMap<String, ExchangeOrder>,
    trades: Vec<UserTrade>,
    account: Option<AccountSummary>,
    prefix: String,
}

struct MockExchange {
    inner: Mutex<MockExchangeState>,
}

impl MockExchange {
    fn new(prefix: &str) -> Self {
        let mut st = MockExchangeState {
            next_oid: 10_000,
            prefix: prefix.to_string(),
            account: Some(AccountSummary {
                account_type: "TESTNET".into(),
                equity_usd: dec("2500.00"),
                wallet_balance_usd: dec("2500.00"),
                available_balance_usd: dec("1800.00"),
                uni_mmr: dec("8.50"),
                position_qty: dec("0"),
                unrealized_pnl_usd: dec("0"),
            }),
            ..MockExchangeState::default()
        };
        // Seed a foreign manual order that MANAGED_ONLY must NEVER cancel!
        st.open_orders.insert(
            "MANUAL_USER_ORDER_999".into(),
            ExchangeOrder {
                order_id: "999".into(),
                client_order_id: "MANUAL_USER_ORDER_999".into(),
                symbol: "ETHUSDC".into(),
                side: "BUY".into(),
                status: "NEW".into(),
                price: dec("1200.00"),
                orig_qty: dec("0.500"),
                executed_qty: dec("0"),
                avg_price: dec("0"),
                reduce_only: false,
            },
        );
        Self {
            inner: Mutex::new(st),
        }
    }
}

#[async_trait]
impl ExchangeVenue for MockExchange {
    async fn fetch_symbol_filters(&self, _symbol: &str) -> ExchangeResult<SymbolFilters> {
        Ok(ethusdc_filters())
    }
    async fn fetch_klines_1m(&self, _symbol: &str, _limit: usize) -> ExchangeResult<Vec<Bar>> {
        Ok(vec![])
    }
    async fn fetch_book_ticker(&self, symbol: &str) -> ExchangeResult<BookTicker> {
        Ok(BookTicker {
            symbol: symbol.into(),
            bid: dec("1414.00"),
            ask: dec("1414.01"),
            event_time_ms: 1_796_205_000_000,
        })
    }
    async fn fetch_mark_price(&self, _symbol: &str) -> ExchangeResult<Decimal> {
        Ok(dec("1414.00"))
    }
    async fn fetch_account_summary(&self, _symbol: &str) -> ExchangeResult<AccountSummary> {
        Ok(self.inner.lock().unwrap().account.clone().unwrap())
    }
    async fn fetch_owned_open_orders(&self, _symbol: &str) -> ExchangeResult<Vec<ExchangeOrder>> {
        let st = self.inner.lock().unwrap();
        if st.fail_open_read {
            return Err(ExchangeError::InvalidConfig(
                "test: signed read unavailable".into(),
            ));
        }
        Ok(st
            .open_orders
            .values()
            .filter(|o| o.client_order_id.starts_with(&st.prefix))
            .cloned()
            .collect())
    }
    async fn fetch_order_by_client_id(
        &self,
        _symbol: &str,
        client_order_id: &str,
        _order_id: Option<&str>,
    ) -> ExchangeResult<Option<ExchangeOrder>> {
        let st = self.inner.lock().unwrap();
        if !client_order_id.starts_with(&st.prefix) {
            return Err(ExchangeError::PrefixOwnershipViolation {
                cid: client_order_id.into(),
                prefix: st.prefix.clone(),
            });
        }
        Ok(st.all_orders.get(client_order_id).cloned())
    }
    async fn fetch_user_trades(
        &self,
        _symbol: &str,
        _limit: usize,
    ) -> ExchangeResult<Vec<UserTrade>> {
        Ok(self.inner.lock().unwrap().trades.clone())
    }
    async fn submit_order(&self, approved: ApprovedOrder) -> ExchangeResult<OrderReceipt> {
        // A real submit yields while the exchange decides; exercise the same overlap in tests.
        tokio::task::yield_now().await;
        let ord = approved.order();
        let mut st = self.inner.lock().unwrap();
        st.submit_calls += 1;
        if let Some(code) = st.next_submit_rejection.take() {
            return Err(ExchangeError::Api {
                status: 400,
                code: Some(code),
                msg: "test rejection".into(),
                path: "/order".into(),
            });
        }
        st.next_oid += 1;
        let oid = st.next_oid.to_string();
        let ex_ord = ExchangeOrder {
            order_id: oid.clone(),
            client_order_id: ord.client_order_id.clone(),
            symbol: ord.symbol.clone(),
            side: match ord.side {
                OrderSide::Buy => "BUY".into(),
                OrderSide::Sell => "SELL".into(),
            },
            status: "NEW".into(),
            price: ord.price,
            orig_qty: ord.qty,
            executed_qty: Decimal::ZERO,
            avg_price: Decimal::ZERO,
            reduce_only: ord.reduce_only,
        };
        st.open_orders
            .insert(ord.client_order_id.clone(), ex_ord.clone());
        st.all_orders.insert(ord.client_order_id.clone(), ex_ord);
        Ok(OrderReceipt {
            order_id: oid,
            client_order_id: ord.client_order_id.clone(),
            status: "NEW".into(),
            price: ord.price,
            orig_qty: ord.qty,
            executed_qty: Decimal::ZERO,
        })
    }
    async fn cancel_owned_order(
        &self,
        _symbol: &str,
        client_order_id: &str,
    ) -> ExchangeResult<OrderReceipt> {
        let mut st = self.inner.lock().unwrap();
        if !client_order_id.starts_with(&st.prefix) {
            return Err(ExchangeError::PrefixOwnershipViolation {
                cid: client_order_id.into(),
                prefix: st.prefix.clone(),
            });
        }
        let removed = st.open_orders.remove(client_order_id);
        if let Some(o) = st.all_orders.get_mut(client_order_id) {
            o.status = "CANCELED".into();
        }
        let (oid, px, orig_q, exec_q) = removed.map_or(
            ("0".into(), Decimal::ZERO, Decimal::ZERO, Decimal::ZERO),
            |o| (o.order_id, o.price, o.orig_qty, o.executed_qty),
        );
        Ok(OrderReceipt {
            order_id: oid,
            client_order_id: client_order_id.into(),
            status: "CANCELED".into(),
            price: px,
            orig_qty: orig_q,
            executed_qty: exec_q,
        })
    }
}

#[tokio::test]
async fn tp_4118_requires_reconcile_and_cooldown_without_preflight_delay() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let config = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let engine =
        Mutex::new(Z1RuntimeEngine::new(config, ethusdc_filters(), ledger.clone()).unwrap());
    let venue = MockExchange::new("Z1B218");
    let now = 1_796_205_000_000;
    let id = ledger
        .create_open_buy("Z1B218_B206_IN1", "1", 1426.54, 0.022, "B206")
        .unwrap();
    ledger.mark_buy_filled(id, 0.022, 1426.54, 0.).unwrap();
    venue.inner.lock().unwrap().next_submit_rejection = Some(-4118);

    // First attempt hits -4118: keeps reserved client_sell_id and activates 15s cooldown.
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        0
    );
    assert!(engine.lock().unwrap().active_error().contains("-4118"));
    assert!(!ledger
        .get_lot(id)
        .unwrap()
        .unwrap()
        .client_sell_id
        .is_empty());

    // Even before reconciliation clears the reservation, no duplicate submit occurs.
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now + 5_000)
            .await
            .unwrap(),
        0
    );
    assert_eq!(venue.inner.lock().unwrap().submit_calls, 1);

    // Reconciliation confirms the rejected ID is absent on exchange and releases reservation.
    reconcile_with_venue(&engine, &venue, now + 6_000)
        .await
        .unwrap();
    assert!(ledger
        .get_lot(id)
        .unwrap()
        .unwrap()
        .client_sell_id
        .is_empty());

    // A second consecutive -4118 engages the 15s reactive cooldown.
    venue.inner.lock().unwrap().next_submit_rejection = Some(-4118);
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now + 6_001)
            .await
            .unwrap(),
        0
    );
    assert_eq!(venue.inner.lock().unwrap().submit_calls, 2);
    reconcile_with_venue(&engine, &venue, now + 10_000)
        .await
        .unwrap();
    // Cooldown (15s from second failure at now+6001 -> now+21001) prevents immediate retry spam.
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now + 12_000)
            .await
            .unwrap(),
        0
    );
    assert_eq!(venue.inner.lock().unwrap().submit_calls, 2);

    // Once cooldown expires, TP submits directly (no pre-flight REST block) and clears error.
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now + 22_000)
            .await
            .unwrap(),
        1
    );
    assert!(engine.lock().unwrap().active_error().is_empty());
    let lot = ledger.get_lot(id).unwrap().unwrap();
    let st = venue.inner.lock().unwrap();
    assert_eq!(st.submit_calls, 3);
    assert!(st.open_orders.contains_key("MANUAL_USER_ORDER_999"));
    assert!(st.open_orders[&lot.client_sell_id].reduce_only);
    assert_eq!(st.open_orders[&lot.client_sell_id].orig_qty, dec("0.022"));
}

#[tokio::test]
async fn concurrent_tp_workers_submit_once_and_only_resolved_lot_alerts_clear() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let config = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let engine =
        Mutex::new(Z1RuntimeEngine::new(config, ethusdc_filters(), ledger.clone()).unwrap());
    let venue = MockExchange::new("Z1B218");
    let now = 1_796_205_000_000;
    let add_lot = |cid: &str| {
        let id = ledger
            .create_open_buy(cid, "1", 1426.54, 0.022, "B206")
            .unwrap();
        ledger.mark_buy_filled(id, 0.022, 1426.54, 0.0).unwrap();
        id
    };
    let first = add_lot("Z1B218_BUY_1");
    let (a, b) = tokio::join!(
        sync_holding_tps_with_venue(&engine, &venue, now),
        sync_holding_tps_with_venue(&engine, &venue, now)
    );
    assert_eq!(a.unwrap() + b.unwrap(), 1);
    assert_eq!(venue.inner.lock().unwrap().next_oid, 10_001);
    assert_eq!(ledger.get_lot(first).unwrap().unwrap().status, "OPEN_TP");

    let second = add_lot("Z1B218_BUY_2");
    venue.inner.lock().unwrap().next_submit_rejection = Some(-4118);
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        0
    );
    assert!(engine.lock().unwrap().active_error().contains("-4118"));
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        0
    );
    // Allow a different lot to succeed while the rejected one awaits a signed status check.
    add_lot("Z1B218_BUY_3");
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        1
    );
    assert!(engine.lock().unwrap().active_error().contains("-4118"));
    reconcile_with_venue(&engine, &venue, now).await.unwrap();
    let holding = ledger.get_lot(second).unwrap().unwrap();
    assert_eq!(holding.status, "HOLDING");
    assert!(holding.client_sell_id.is_empty());
    assert!(engine.lock().unwrap().active_error().contains("-4118"));
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        1
    );
    assert!(engine.lock().unwrap().active_error().is_empty());
    assert!(ledger
        .recent_events(20)
        .unwrap()
        .iter()
        .any(|e| e.code == "TP_SUBMIT_ERR"));

    // A previous attempt can already be resting on the venue when it rejects another
    // reduce-only sell. Adopt the confirmed order instead of retrying or hiding an open risk.
    let fourth = add_lot("Z1B218_BUY_4");
    venue.inner.lock().unwrap().next_submit_rejection = Some(-4118);
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        0
    );
    let pending = ledger.get_lot(fourth).unwrap().unwrap();
    let original = ledger.get_lot(first).unwrap().unwrap();
    {
        let mut st = venue.inner.lock().unwrap();
        let mut resting = st.open_orders[&original.client_sell_id].clone();
        resting.client_order_id = pending.client_sell_id.clone();
        resting.order_id = "confirmed-on-venue".into();
        st.open_orders
            .insert(pending.client_sell_id.clone(), resting);
    }
    reconcile_with_venue(&engine, &venue, now).await.unwrap();
    assert!(engine.lock().unwrap().active_error().is_empty());
    assert_eq!(
        ledger.get_lot(fourth).unwrap().unwrap().sell_order_id,
        "confirmed-on-venue"
    );
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, now)
            .await
            .unwrap(),
        0
    );
}

#[test]
fn late_tp_acknowledgement_records_the_order_id_without_reopening_a_filled_lot() {
    let dir = tempdir().unwrap();
    let ledger = LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap();
    let id = ledger
        .create_open_buy("Z1B218_BUY_1", "1", 1426.54, 0.022, "B206")
        .unwrap();
    ledger.mark_buy_filled(id, 0.022, 1426.54, 0.0).unwrap();
    let cid = "Z1B218_B206_X1431p44_TP1";
    assert!(ledger
        .reserve_tp_submission(id, cid, 1431.44, 0.022)
        .unwrap());
    assert!(!ledger
        .reserve_tp_submission(id, cid, 1431.44, 0.022)
        .unwrap());
    assert_eq!(
        ledger
            .find_lot_by_client_sell_id(cid)
            .unwrap()
            .unwrap()
            .lot_id,
        id
    );
    ledger.mark_tp_filled(id, 0.022, 1431.44, 0.0).unwrap();
    assert!(ledger.confirm_tp_submission(id, cid, "456").unwrap());
    let filled = ledger.get_lot(id).unwrap().unwrap();
    assert_eq!(filled.status, "CLOSED");
    assert_eq!(filled.sell_order_id, "456");
}

#[tokio::test]
async fn maker_only_buy_rejections_stay_in_history_without_masking_active_errors() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let config = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let mut eng = Z1RuntimeEngine::new(config, ethusdc_filters(), ledger.clone()).unwrap();
    eng.telemetry.running = true;
    // Portfolio 5x guard fails closed without real account equity (venue snapshot in production).
    seed_signed_risk(&mut eng, 1_796_205_000_000);
    eng.telemetry.signal_value = 1;
    let state = AppState::new(eng);
    let venue = MockExchange::new("Z1B218");
    let now = 1_796_205_000_000;
    let bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1414.00"),
        ask: dec("1414.01"),
        event_time_ms: now,
    };

    for code in [-5022, -2019, -5022] {
        venue.inner.lock().unwrap().next_submit_rejection = Some(code);
        let result = execute_live_buy_tick(&state.engine, &venue, &bt, now).await;
        if code == -5022 {
            assert!(result.unwrap().starts_with("POST_ONLY_REJECTED:"));
        } else {
            assert!(result.is_err());
        }
        let audits = ledger.recent_audit_events(10).unwrap();
        assert!(audits
            .iter()
            .any(|a| a.event_type == "LIVE_BUY_REJECTED" && a.reason.contains(&code.to_string())));
        let app = build_router(state.clone());
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/api/state")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let body = axum::body::to_bytes(resp.into_body(), 2 * 1024 * 1024)
            .await
            .unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();
        let banner = json["telemetry"]["last_error"].as_str().unwrap();
        assert!(!banner.contains("-5022"));
        let has_margin_rejection = audits.iter().any(|a| a.reason.contains("-2019"));
        assert_eq!(banner.contains("-2019"), has_margin_rejection);
    }
    let events = ledger.recent_events(20).unwrap();
    assert_eq!(
        events
            .iter()
            .filter(|e| e.code == "BUY_POST_ONLY_REJECTED" && e.level == "INFO")
            .count(),
        2
    );
    assert_eq!(
        ledger
            .list_lots(Some(&[LotStatus::Canceled]))
            .unwrap()
            .len(),
        3
    );
    state.engine.lock().unwrap().telemetry.last_error = "unrelated TP error".into();
    assert!(execute_live_buy_tick(&state.engine, &venue, &bt, now)
        .await
        .unwrap()
        .starts_with("PLACED:"));
    let mut eng = state.engine.lock().unwrap();
    assert_eq!(eng.active_error(), "unrelated TP error");
    eng.telemetry.last_error.clear();
    assert_eq!(eng.active_error(), "");
}

#[tokio::test]
async fn live_dispatcher_mock_exchange_full_lifecycle_user_ws_and_managed_only() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Canary,
        max_open_qty: dec("1.00"),
        canary_max_open_qty: dec("0.05"),
        ..RuntimeConfig::default()
    };
    let mut raw_eng = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    raw_eng.telemetry.running = true;
    // Portfolio 5x guard fails closed without real account equity (venue snapshot in production).
    seed_signed_risk(&mut raw_eng, 1_796_200_200_000 + 80 * 60_000);

    let base_ts = 1_796_200_200_000i64;
    for i in 0..80 {
        let px = 1450.0 - (i as f64) * 0.45;
        raw_eng.on_closed_bar(&Bar {
            open_time_ms: base_ts + i * 60_000,
            open: px + 0.5,
            high: px + 2.0,
            low: px - 2.0,
            close: px,
            volume: 100.0,
            close_time_ms: base_ts + i * 60_000 + 59_999,
        });
    }
    let engine = Mutex::new(raw_eng);
    let venue = MockExchange::new("Z1B218");

    // 1. Live Canary tick places BUY through RiskGate + write-ahead SQLite
    let now_ms = base_ts + 80 * 60_000;
    let bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1414.00"),
        ask: dec("1414.01"),
        event_time_ms: now_ms,
    };
    let res = execute_live_buy_tick(&engine, &venue, &bt, now_ms)
        .await
        .unwrap();
    assert!(res.starts_with("PLACED:Z1B218_"));

    let open_buys = ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap();
    assert_eq!(open_buys.len(), 1);
    let buy_cid = open_buys[0].client_buy_id.clone();
    let buy_oid = open_buys[0].buy_order_id.clone();
    assert!(!buy_oid.is_empty());

    // 2. User WS BUY FILLED -> marks lot HOLDING and IMMEDIATELY auto-submits Maker TP!
    let fill_upd = OrderTradeUpdate {
        symbol: "ETHUSDC".into(),
        client_order_id: buy_cid.clone(),
        order_id: buy_oid.clone(),
        side: "BUY".into(),
        execution_type: "TRADE".into(),
        order_status: "FILLED".into(),
        last_filled_qty: dec("0.015"),
        cumulative_filled_qty: dec("0.015"),
        last_filled_price: dec("1414.00"),
        avg_price: dec("1414.00"),
        commission: dec("0.0042"),
        realized_profit: dec("0"),
        trade_id: "MOCK-T-101".into(),
        is_maker: true,
        event_time_ms: now_ms + 500,
    };
    handle_live_user_ws_event(
        &engine,
        &venue,
        UserWsEvent::OrderTradeUpdate(Box::new(fill_upd.clone())),
        now_ms + 500,
    )
    .await
    .unwrap();

    // Duplicate WS replay must be safely ignored
    handle_live_user_ws_event(
        &engine,
        &venue,
        UserWsEvent::OrderTradeUpdate(Box::new(fill_upd)),
        now_ms + 600,
    )
    .await
    .unwrap();

    let open_tps = ledger.list_lots(Some(&[LotStatus::OpenTp])).unwrap();
    assert_eq!(open_tps.len(), 1);
    assert!(open_tps[0].client_sell_id.ends_with("_TP1"));
    assert!(!open_tps[0].sell_order_id.is_empty());
    let tp_cid = open_tps[0].client_sell_id.clone();
    let tp_oid = open_tps[0].sell_order_id.clone();
    let tp_px_dec = Decimal::from_str(&format!("{:.2}", open_tps[0].tp_price)).unwrap();

    // 3. User WS TP FILLED -> closes lot with positive realized PnL
    let tp_fill = OrderTradeUpdate {
        symbol: "ETHUSDC".into(),
        client_order_id: tp_cid,
        order_id: tp_oid,
        side: "SELL".into(),
        execution_type: "TRADE".into(),
        order_status: "FILLED".into(),
        last_filled_qty: dec("0.015"),
        cumulative_filled_qty: dec("0.015"),
        last_filled_price: tp_px_dec,
        avg_price: tp_px_dec,
        commission: dec("0.0042"),
        realized_profit: dec("0.15"),
        trade_id: "MOCK-T-102".into(),
        is_maker: true,
        event_time_ms: now_ms + 5_000,
    };
    handle_live_user_ws_event(
        &engine,
        &venue,
        UserWsEvent::OrderTradeUpdate(Box::new(tp_fill)),
        now_ms + 5_000,
    )
    .await
    .unwrap();
    let closed = ledger.list_lots(Some(&[LotStatus::Closed])).unwrap();
    assert_eq!(closed.len(), 1);
    assert!(closed[0].realized_pnl_usd > 0.0);

    // 4. Cancel all owned orders must cancel bot orders ONLY and preserve MANUAL_USER_ORDER_999
    let stale = execute_live_buy_tick(&engine, &venue, &bt, now_ms + 6_000)
        .await
        .unwrap();
    assert!(stale.contains("StaleMarketFeed"));
    let fresh = BookTicker {
        event_time_ms: now_ms + 6_000,
        ..bt
    };
    let _ = execute_live_buy_tick(&engine, &venue, &fresh, now_ms + 6_000)
        .await
        .unwrap();
    let canceled = cancel_all_owned_with_venue(&engine, &venue).await.unwrap();
    assert!(canceled >= 1);
    let foreign_still_open = venue
        .inner
        .lock()
        .unwrap()
        .open_orders
        .contains_key("MANUAL_USER_ORDER_999");
    assert!(
        foreign_still_open,
        "MANAGED_ONLY violated: foreign manual order disappeared!"
    );
}

#[tokio::test]
async fn watchdog_resumes_only_its_own_pause_after_stable_quotes_and_verified_orders() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let config = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let engine = Mutex::new(Z1RuntimeEngine::new(config, ethusdc_filters(), ledger).unwrap());
    let venue = MockExchange::new("Z1B218");
    let report = reconcile_with_venue(&engine, &venue, 1_000_000)
        .await
        .unwrap();
    let mut eng = engine.lock().unwrap();
    eng.telemetry.running = true;
    eng.telemetry.ws_connected = true;
    eng.telemetry.ws_kline_connected = true;
    eng.telemetry.user_ws_connected = true;
    let quote = |eng: &mut Z1RuntimeEngine, receipt: i64, exchange: i64| {
        eng.on_book_ticker(
            &BookTicker {
                symbol: "ETHUSDC".into(),
                bid: dec("1400.00"),
                ask: dec("1400.01"),
                event_time_ms: exchange,
            },
            receipt,
        );
    };
    quote(&mut eng, 1_000_000, 1_000_000);
    assert!(!eng.check_watchdog(1_005_000));
    assert!(eng.check_watchdog(1_005_001));
    // Replayed quotes or two good quotes separated by an outage cannot accumulate a window.
    for t in (1_006_000..=1_041_000).step_by(1000) {
        quote(&mut eng, t, 1_006_000);
    }
    assert!(!report.recover_feed_pause(&mut eng, 1_041_000, 1_041_000));
    quote(&mut eng, 1_042_000, 1_042_000);
    for t in (1_050_000..=1_080_000).step_by(1000) {
        quote(&mut eng, t, t);
        if t < 1_080_000 {
            assert!(!report.recover_feed_pause(&mut eng, t, t));
        }
    }
    let end = 1_080_000;
    assert!(!report.recover_feed_pause(&mut eng, end - 1, end));
    assert!(!report.recover_feed_pause(&mut eng, end, end + 5_001));
    let mut partial = report.clone();
    partial.account = None;
    assert!(!partial.recover_feed_pause(&mut eng, end, end));
    let mut unknown = venue.inner.lock().unwrap().open_orders["MANUAL_USER_ORDER_999"].clone();
    unknown.client_order_id = "Z1B218_UNKNOWN_BUY".into();
    let mut mismatched = report.clone();
    mismatched.owned_open_orders.push(unknown);
    assert!(!mismatched.recover_feed_pause(&mut eng, end, end));
    eng.telemetry.user_ws_connected = false;
    assert!(!report.recover_feed_pause(&mut eng, end, end));
    eng.telemetry.user_ws_connected = true;
    eng.telemetry.running = false;
    assert!(!report.recover_feed_pause(&mut eng, end, end));
    assert!(!eng.telemetry.running);
    eng.telemetry.running = true;
    assert!(report.recover_feed_pause(&mut eng, end, end));
    assert_eq!(eng.telemetry.kill_switch, KillSwitchState::Normal);
    assert!(!report.recover_feed_pause(&mut eng, end, end));

    assert!(eng.check_watchdog(end + 6_000));
    for manual in [KillSwitchState::SoftKillCarry, KillSwitchState::HardKillAll] {
        eng.set_kill_switch(manual, "manual");
        for t in (end + 7_000..=end + 38_000).step_by(1000) {
            quote(&mut eng, t, t);
        }
        assert!(!report.recover_feed_pause(&mut eng, end + 38_000, end + 38_000));
        assert_eq!(eng.telemetry.kill_switch, manual);
    }
}

#[tokio::test]
async fn startup_reconcile_adopts_orphans_and_recovers_missed_offline_fills() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Canary,
        ..RuntimeConfig::default()
    };
    let eng = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();

    // Seed local OPEN_BUY (lot #1) that filled while bot was offline
    let offline_buy_lot = ledger
        .create_open_buy(
            "Z1B218_OFFLINE_BUY_1",
            "55001",
            1410.0,
            0.02,
            "tf5m:spring_hooke_45_-0.5_0.6",
        )
        .unwrap();
    // Seed local OPEN_TP (lot #2) whose exchange TP was canceled while offline
    let offline_tp_lot = ledger
        .create_open_buy(
            "Z1B218_OFFLINE_BUY_2",
            "55002",
            1400.0,
            0.02,
            "tf5m:spring_hooke_45_-0.5_0.6",
        )
        .unwrap();
    ledger
        .mark_buy_filled(offline_tp_lot, 0.02, 1400.0, 0.005)
        .unwrap();
    ledger
        .attach_tp_order(offline_tp_lot, "Z1B218_OFFLINE_TP2", "55003", 1412.0)
        .unwrap();

    let venue = MockExchange::new("Z1B218");
    {
        let mut st = venue.inner.lock().unwrap();
        // Exchange has an orphan bot BUY absent from SQLite
        st.open_orders.insert(
            "Z1B218_ORPHAN_BUY_9".into(),
            ExchangeOrder {
                order_id: "77001".into(),
                client_order_id: "Z1B218_ORPHAN_BUY_9".into(),
                symbol: "ETHUSDC".into(),
                side: "BUY".into(),
                status: "NEW".into(),
                price: dec("1395.00"),
                orig_qty: dec("0.015"),
                executed_qty: dec("0"),
                avg_price: dec("0"),
                reduce_only: false,
            },
        );
        // Exchange history says Z1B218_OFFLINE_BUY_1 FILLED
        st.all_orders.insert(
            "Z1B218_OFFLINE_BUY_1".into(),
            ExchangeOrder {
                order_id: "55001".into(),
                client_order_id: "Z1B218_OFFLINE_BUY_1".into(),
                symbol: "ETHUSDC".into(),
                side: "BUY".into(),
                status: "FILLED".into(),
                price: dec("1410.00"),
                orig_qty: dec("0.020"),
                executed_qty: dec("0.020"),
                avg_price: dec("1410.00"),
                reduce_only: false,
            },
        );
        st.trades.push(UserTrade {
            trade_id: "OFFLINE-TR-1".into(),
            order_id: "55001".into(),
            symbol: "ETHUSDC".into(),
            side: "BUY".into(),
            qty: dec("0.020"),
            price: dec("1410.00"),
            quote_qty: dec("28.20"),
            base_qty: None,
            commission: dec("0.0056"),
            realized_pnl: dec("0"),
            is_maker: true,
            time_ms: 1_796_205_000_000,
        });
        // Exchange history says Z1B218_OFFLINE_TP2 was CANCELED
        st.all_orders.insert(
            "Z1B218_OFFLINE_TP2".into(),
            ExchangeOrder {
                order_id: "55003".into(),
                client_order_id: "Z1B218_OFFLINE_TP2".into(),
                symbol: "ETHUSDC".into(),
                side: "SELL".into(),
                status: "CANCELED".into(),
                price: dec("1412.00"),
                orig_qty: dec("0.020"),
                executed_qty: dec("0"),
                avg_price: dec("0"),
                reduce_only: true,
            },
        );
    }

    let engine = Mutex::new(eng);
    let rep = reconcile_with_venue(&engine, &venue, 1_796_205_100_000)
        .await
        .unwrap();
    assert_eq!(rep.adopted_orphans, 1);
    assert_eq!(rep.recovered_fills, 1);
    assert_eq!(rep.canceled_missing, 1);
    assert!(rep.account.is_some());

    // Verify SQLite state matches exact crash recovery
    assert_eq!(
        ledger.get_lot(offline_buy_lot).unwrap().unwrap().status,
        "HOLDING"
    );
    assert_eq!(
        ledger.get_lot(offline_tp_lot).unwrap().unwrap().status,
        "HOLDING"
    );
    assert!(ledger
        .find_lot_by_client_buy_id("Z1B218_ORPHAN_BUY_9")
        .unwrap()
        .is_some());
}

#[tokio::test]
async fn axum_control_endpoints_speed_sizing_cancel_owned_and_analytics() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let engine = Z1RuntimeEngine::new(RuntimeConfig::default(), ethusdc_filters(), ledger).unwrap();
    let state = AppState::new(engine);
    let csrf = state.csrf_token.clone();
    let app = build_router(state);

    // Update speed
    let spd = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/speed")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(r#"{"poll_interval_sec":0.5}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(spd.status(), StatusCode::OK);

    // Update sizing + TP mode
    let sz = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sizing")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(
                    r#"{"auto_min_notional":true,"min_notional_usdc":30,"tp_mode":"net_dyn","max_open_qty":0.5}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sz.status(), StatusCode::OK);
    let body = axum::body::to_bytes(sz.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    let parsed: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(parsed["config"]["poll_interval_sec"], json!(0.5));
    assert!(parsed["analytics"]["price_zone_profile"].is_object());
    assert!(parsed["analytics"]["capital_utilization"].is_object());
    assert!(parsed["analytics"]["executed_volume"].is_object());
    assert!(parsed["analytics"]["beta"].is_object());

    // Cancel owned in Shadow/Paper mode returns 200 OK cleanly
    let cancel = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/cancel-owned")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cancel.status(), StatusCode::OK);
}

#[tokio::test]
async fn axum_candles_endpoint_aggregates_timeframes_and_returns_pending_markers() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Paper,
        max_open_qty: dec("0.20"),
        ..RuntimeConfig::default()
    };
    let mut engine = Z1RuntimeEngine::new(cfg, ethusdc_filters(), ledger).unwrap();

    // Feed 80 aligned falling 1m bars -> Hooke 5m ARMED (+1)
    let base_ts = 1_796_200_200_000i64;
    for i in 0..80 {
        let px = 1450.0 - (i as f64) * 0.45;
        engine.on_closed_bar(&Bar {
            open_time_ms: base_ts + i * 60_000,
            open: px + 0.5,
            high: px + 2.0,
            low: px - 2.0,
            close: px,
            volume: 100.0,
            close_time_ms: base_ts + i * 60_000 + 59_999,
        });
    }
    let tick_ts = base_ts + 80 * 60_000 + 15_000;
    let _ = engine.on_book_ticker(
        &BookTicker {
            symbol: "ETHUSDC".into(),
            bid: dec("1414.00"),
            ask: dec("1414.01"),
            event_time_ms: tick_ts,
        },
        tick_ts,
    );

    let state = AppState::new(engine);
    let app = build_router(state);

    // 5m timeframe candles + pending BUY marker
    let resp_5m = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/candles?tf=5m&limit=100")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_5m.status(), StatusCode::OK);
    let bytes_5m = axum::body::to_bytes(resp_5m.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    let json_5m: Value = serde_json::from_slice(&bytes_5m).unwrap();
    assert_eq!(json_5m["tf"], json!("5m"));
    assert_eq!(json_5m["symbol"], json!("ETHUSDC"));
    assert!(
        json_5m["candles"].as_array().unwrap().len() >= 16,
        "expected >= 16 aggregated 5m bars"
    );
    assert!(json_5m["live_price"].as_f64().unwrap() > 1400.0);
    assert!(json_5m["next_target_buy_price"].as_f64().unwrap() > 1000.0);
    assert_eq!(json_5m["pending_buys"].as_array().unwrap().len(), 1);
    assert!(json_5m["open_tps"].is_array());
    assert!(json_5m["holdings"].is_array());

    // 15m timeframe aggregation
    let resp_15m = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/candles?tf=15m&limit=100")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_15m.status(), StatusCode::OK);
    let bytes_15m = axum::body::to_bytes(resp_15m.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    let json_15m: Value = serde_json::from_slice(&bytes_15m).unwrap();
    assert_eq!(json_15m["tf"], json!("15m"));
    assert!(json_15m["candles"].as_array().unwrap().len() >= 5);
}

#[tokio::test]
async fn axum_orderbook_endpoint_returns_l2_depth_and_my_order_ladder() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap());
    // Seed 2 OPEN_TP lots and 1 OPEN_BUY lot to verify descending broker DOM ladder
    let lot_tp1 = ledger
        .create_open_buy("Z1B218_OB_BUY1", "1001", 1540.0, 0.015, "tf5m:hooke")
        .unwrap();
    ledger
        .mark_buy_filled(lot_tp1, 0.015, 1540.0, 0.004)
        .unwrap();
    ledger
        .attach_tp_order(lot_tp1, "Z1B218_OB_TP1", "1002", 1560.0)
        .unwrap();

    let lot_tp2 = ledger
        .create_open_buy("Z1B218_OB_BUY2", "1003", 1600.0, 0.020, "tf5m:hooke")
        .unwrap();
    ledger
        .mark_buy_filled(lot_tp2, 0.020, 1600.0, 0.005)
        .unwrap();
    ledger
        .attach_tp_order(lot_tp2, "Z1B218_OB_TP2", "1004", 1630.0)
        .unwrap();

    let _lot_buy = ledger
        .create_open_buy("Z1B218_OB_BUY3", "1005", 1455.0, 0.014, "tf5m:hooke")
        .unwrap();

    let mut engine =
        Z1RuntimeEngine::new(RuntimeConfig::default(), ethusdc_filters(), ledger).unwrap();
    engine.telemetry.mark_price = 1464.25;
    engine.telemetry.best_bid = 1464.25;
    engine.telemetry.best_ask = 1464.26;
    engine.on_order_book(OrderBookSnapshot {
        symbol: "ETHUSDC".into(),
        event_time_ms: 1_796_205_000_000,
        bids: vec![
            OrderBookLevel {
                price: 1464.25,
                qty: 12.5,
            },
            OrderBookLevel {
                price: 1464.20,
                qty: 8.0,
            },
        ],
        asks: vec![
            OrderBookLevel {
                price: 1464.26,
                qty: 4.2,
            },
            OrderBookLevel {
                price: 1464.30,
                qty: 9.1,
            },
        ],
    });

    let state = AppState::new(engine);
    let app = build_router(state);
    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/orderbook")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(resp.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    let ob: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(ob["symbol"], json!("ETHUSDC"));
    assert_eq!(ob["bids"].as_array().unwrap().len(), 2);
    assert_eq!(ob["asks"].as_array().unwrap().len(), 2);
    let sells = ob["my_sell_orders"].as_array().unwrap();
    assert_eq!(sells.len(), 2);
    // Broker DOM descending order: higher TP ($1630) on top of lower TP ($1560)
    assert!((sells[0]["price"].as_f64().unwrap() - 1630.0).abs() < 1e-6);
    assert!((sells[1]["price"].as_f64().unwrap() - 1560.0).abs() < 1e-6);
    let buys = ob["my_buy_orders"].as_array().unwrap();
    assert_eq!(buys.len(), 1);
    assert!((buys[0]["price"].as_f64().unwrap() - 1455.0).abs() < 1e-6);
    assert!(ob["spread_usd"].as_f64().unwrap() > 0.0);
}

#[tokio::test]
async fn audit_regressions_watchdog_lag_tp_5022_o12_loss_partial_cancel_and_1500_warmup() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("state.db");
    let ledger = Arc::new(LedgerStore::open(&db_path, "Z1B218").unwrap());

    // F1: Verify SQLite secondary indexes exist on open and summary skips CANCELED rows accurately
    let idx_names = ledger.index_names().unwrap();
    assert!(idx_names.contains(&"idx_lots_status".to_string()));
    assert!(idx_names.contains(&"idx_lots_client_sell_id".to_string()));
    assert!(idx_names.contains(&"idx_equity_snapshots_ts_ms".to_string()));
    assert!(idx_names.contains(&"idx_seen_trades_order_id".to_string()));

    // F1 Watchdog lag regression: continuous ticks arriving with fresh local receipt time
    // but lagging exchange event_time_ms (> 5000ms) MUST trip SoftKillCarry immediately.
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        max_open_qty: dec("1.00"),
        max_portfolio_loss_usd: dec("400"),
        ..RuntimeConfig::default()
    };
    let mut eng = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    eng.telemetry.running = true;
    // Portfolio 5x guard fails closed without real account equity (venue snapshot in production).
    seed_signed_risk(&mut eng, 1_796_200_200_000 + 1500 * 60_000 + 8_000);

    // F5: 1,500 closed 1m bars retained for full 25h Hooke 5m warmup + 100 x 15m candles
    let base_ts = 1_796_200_200_000i64;
    for i in 0..1500 {
        let px = 1520.0 - (i as f64) * 0.06;
        eng.on_closed_bar(&Bar {
            open_time_ms: base_ts + i * 60_000,
            open: px + 0.2,
            high: px + 1.5,
            low: px - 1.5,
            close: px,
            volume: 50.0,
            close_time_ms: base_ts + i * 60_000 + 59_999,
        });
    }
    assert_eq!(eng.aggregated_candles(15, 100).len(), 100);
    assert_eq!(eng.telemetry.signal_value, 1); // ARMED (+1)

    let t0 = base_ts + 1500 * 60_000;
    let _ = eng.on_book_ticker(
        &BookTicker {
            symbol: "ETHUSDC".into(),
            bid: dec("1430.00"),
            ask: dec("1430.01"),
            event_time_ms: t0,
        },
        t0,
    );
    assert_eq!(eng.telemetry.kill_switch, KillSwitchState::Normal);

    // Simulate TCP queue backpressure: local receipt is t0 + 6_200ms, exchange event is t0 + 500ms (age 5_700ms > 5_000ms)
    let _ = eng.on_book_ticker(
        &BookTicker {
            symbol: "ETHUSDC".into(),
            bid: dec("1429.90"),
            ask: dec("1429.91"),
            event_time_ms: t0 + 500,
        },
        t0 + 6_200,
    );
    assert_eq!(
        eng.telemetry.kill_switch,
        KillSwitchState::SoftKillCarry,
        "Watchdog must trip SoftKillCarry when exchange event_time_ms lags > 5s behind receipt wall-clock"
    );
    eng.set_kill_switch(KillSwitchState::Normal, "reset_for_next_assertions");

    // F2: Maker-only TP -5022 rejection clears reservation immediately for next-tick reprice
    let engine = Mutex::new(eng);
    let venue = MockExchange::new("Z1B218");
    let tp_lot = ledger
        .create_open_buy("Z1B218_TP5022_BUY", "2001", 1420.0, 0.020, "B206")
        .unwrap();
    ledger.mark_buy_filled(tp_lot, 0.020, 1420.0, 0.0).unwrap();
    venue.inner.lock().unwrap().next_submit_rejection = Some(-5022);
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, t0 + 7_000)
            .await
            .unwrap(),
        0
    );
    let after_5022 = ledger.get_lot(tp_lot).unwrap().unwrap();
    assert_eq!(after_5022.status, "HOLDING");
    assert!(
        after_5022.client_sell_id.is_empty(),
        "-5022 TP rejection must clear client_sell_id immediately"
    );
    assert!(engine.lock().unwrap().active_error().is_empty());
    // Next tick immediately places TP without needing reconcile_with_venue
    assert_eq!(
        sync_holding_tps_with_venue(&engine, &venue, t0 + 7_500)
            .await
            .unwrap(),
        1
    );
    assert_eq!(ledger.get_lot(tp_lot).unwrap().unwrap().status, "OPEN_TP");

    // F4A: Partial fill before REST cancel promotes filled qty to HOLDING -> OPEN_TP (zero orphan inventory)
    let now_live = t0 + 8_000;
    let fresh_bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1405.00"),
        ask: dec("1405.01"),
        event_time_ms: now_live,
    };
    let placed = execute_live_buy_tick(&engine, &venue, &fresh_bt, now_live)
        .await
        .unwrap();
    assert!(placed.starts_with("PLACED:"));
    let open_buy = ledger
        .list_lots(Some(&[LotStatus::OpenBuy]))
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    // Simulate 0.014 ETH partial fill on exchange before signal flips to PAUSED (-1)
    {
        let mut st = venue.inner.lock().unwrap();
        let ex_ord = st.open_orders.get_mut(&open_buy.client_buy_id).unwrap();
        ex_ord.status = "PARTIALLY_FILLED".into();
        ex_ord.executed_qty = dec("0.014");
        ex_ord.avg_price = dec("1405.00");
        let oid = ex_ord.order_id.clone();
        st.trades.push(UserTrade {
            trade_id: "PARTIAL-TR-77".into(),
            order_id: oid,
            symbol: "ETHUSDC".into(),
            side: "BUY".into(),
            qty: dec("0.014"),
            price: dec("1405.00"),
            quote_qty: dec("19.67"),
            base_qty: None,
            commission: dec("0"),
            realized_pnl: dec("0"),
            is_maker: true,
            time_ms: now_live + 100,
        });
    }
    {
        let mut e = engine.lock().unwrap();
        e.telemetry.signal_value = -1;
        e.telemetry.signal_label = "PAUSED (-1)".into();
    }
    let cancel_res = execute_live_buy_tick(&engine, &venue, &fresh_bt, now_live + 200)
        .await
        .unwrap();
    assert!(
        cancel_res.starts_with("PARTIAL_FILLED_ON_CANCEL:"),
        "got {cancel_res}"
    );
    let recovered_lot = ledger.get_lot(open_buy.lot_id).unwrap().unwrap();
    assert_eq!(recovered_lot.status, "OPEN_TP");
    assert!((recovered_lot.filled_buy_qty - 0.014).abs() < 1e-9);
    assert!(!recovered_lot.sell_order_id.is_empty());

    // F4B: User WS CANCELED frame carrying cumulative_filled_qty > 0 also promotes & attaches TP
    let ws_buy_lot = ledger
        .create_open_buy("Z1B218_WS_PARTIAL_BUY", "3001", 1390.0, 0.030, "B206")
        .unwrap();
    let ws_partial_cancel = OrderTradeUpdate {
        symbol: "ETHUSDC".into(),
        client_order_id: "Z1B218_WS_PARTIAL_BUY".into(),
        order_id: "3001".into(),
        side: "BUY".into(),
        execution_type: "CANCELED".into(),
        order_status: "CANCELED".into(),
        last_filled_qty: dec("0"),
        cumulative_filled_qty: dec("0.012"),
        last_filled_price: dec("1390.00"),
        avg_price: dec("1390.00"),
        commission: dec("0"),
        realized_profit: dec("0"),
        trade_id: "WS-PARTIAL-CANC-1".into(),
        is_maker: true,
        event_time_ms: now_live + 300,
    };
    handle_live_user_ws_event(
        &engine,
        &venue,
        UserWsEvent::OrderTradeUpdate(Box::new(ws_partial_cancel)),
        now_live + 300,
    )
    .await
    .unwrap();
    let ws_lot_after = ledger.get_lot(ws_buy_lot).unwrap().unwrap();
    assert_eq!(ws_lot_after.status, "OPEN_TP");
    assert!((ws_lot_after.filled_buy_qty - 0.012).abs() < 1e-9);

    // F3: O12 Portfolio L_max ($400) accounts for existing open inventory worst-case loss to zone_low ($1000)
    let heavy_lot = ledger
        .create_open_buy("Z1B218_HEAVY_LOT", "4001", 1600.0, 0.650, "B206")
        .unwrap();
    ledger
        .mark_buy_filled(heavy_lot, 0.650, 1600.0, 0.0)
        .unwrap();
    ledger
        .attach_tp_order(heavy_lot, "Z1B218_HEAVY_TP", "4002", 1620.0)
        .unwrap();
    // Existing loss to $1000 = 0.650 * 600 + 0.020 * 420 + 0.014 * 405 + 0.012 * 390 = $408.75 > $400 L_max
    {
        let mut e = engine.lock().unwrap();
        e.telemetry.signal_value = 1;
        e.telemetry.signal_label = "ARMED (+1)".into();
    }
    let lmax_res = execute_live_buy_tick(&engine, &venue, &fresh_bt, now_live + 400)
        .await
        .unwrap();
    assert!(
        lmax_res.contains("WorstCaseLossExceeded"),
        "expected O12 WorstCaseLossExceeded rejection, got {lmax_res}"
    );

    // F5: Login symbol mismatch guard rejects pair change without mutating launch symbol
    let eng_unwrapped = engine.into_inner().unwrap();
    let state = AppState::new(eng_unwrapped);
    let csrf = state.csrf_token.clone();
    let app = build_router(Arc::clone(&state));
    let bad_sym = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/login")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(
                    r#"{"api_key":"k12345678","api_secret":"s12345678","symbol":"BTCUSDT"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_sym.status(), StatusCode::BAD_REQUEST);
    assert_eq!(state.engine.lock().unwrap().config.symbol, "ETHUSDC");
}

fn seed_signed_risk(eng: &mut Z1RuntimeEngine, now: i64) {
    eng.portfolio_uni_mmr = Decimal::from(10);
    eng.portfolio_cash_usd = Decimal::from(1000);
    eng.update_portfolio_equity(10_000.0, 10_000.0, now);
    eng.portfolio_book.record_snapshot(
        exchange_binance::PortfolioRiskSnapshot {
            equity_usd: Decimal::from(10_000),
            uni_mmr: Decimal::from(10),
            ..Default::default()
        },
        now,
    );
}

fn risk_tick_engine(dir: &std::path::Path, slot: &str, now: i64) -> Mutex<Z1RuntimeEngine> {
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let ledger =
        Arc::new(LedgerStore::open(dir.join(format!("{slot}.db")), &cfg.client_prefix).unwrap());
    let mut eng = Z1RuntimeEngine::new(cfg, ethusdc_filters(), ledger).unwrap();
    eng.telemetry.running = true;
    eng.telemetry.signal_value = 1;
    eng.exposure_key = slot.into();
    seed_signed_risk(&mut eng, now);
    Mutex::new(eng)
}

#[tokio::test]
async fn live_buy_checks_exchange_tp_after_reservation_and_before_submission() {
    for problem in [
        "post_only",
        "missing",
        "identity",
        "quantity",
        "price",
        "reduce_only",
        "status",
        "read_error",
        "unknown",
        "valid",
    ] {
        let dir = tempdir().unwrap();
        let venue = MockExchange::new("Z1B218");
        let bt = venue.fetch_book_ticker("ETHUSDC").await.unwrap();
        let now = bt.event_time_ms;
        let engine = risk_tick_engine(dir.path(), "guard", now);
        let ledger = engine.lock().unwrap().ledger.clone();
        let id = ledger
            .create_open_buy("Z1B218_B206_E1510_BUY", "1201", 1510.0, 0.02, "B206")
            .unwrap();
        ledger.mark_buy_filled(id, 0.02, 1510.0, 0.0).unwrap();
        if problem == "post_only" {
            venue.inner.lock().unwrap().next_submit_rejection = Some(-5022);
        } else {
            assert_eq!(
                sync_holding_tps_with_venue(&engine, &venue, now)
                    .await
                    .unwrap(),
                1
            );
            let mut state = venue.inner.lock().unwrap();
            let cid = ledger.get_lot(id).unwrap().unwrap().client_sell_id;
            let o = state.open_orders.get_mut(&cid).unwrap();
            match problem {
                "missing" => {
                    state.open_orders.remove(&cid);
                }
                "identity" => o.order_id = "unrelated".into(),
                "quantity" => o.executed_qty = dec("0.001"),
                "price" => o.price += dec("0.01"),
                "reduce_only" => o.reduce_only = false,
                "status" => o.status = "EXPIRED".into(),
                "read_error" => state.fail_open_read = true,
                "unknown" => {
                    let mut extra = o.clone();
                    extra.client_order_id = "Z1B218_UNKNOWN_TP999".into();
                    extra.order_id = "999".into();
                    state
                        .open_orders
                        .insert(extra.client_order_id.clone(), extra);
                }
                "valid" => (),
                _ => unreachable!(),
            }
        }
        let outcome = execute_live_buy_tick(&engine, &venue, &bt, now)
            .await
            .unwrap();
        if problem == "valid" {
            assert!(outcome.starts_with("PLACED:"), "{outcome}");
        } else {
            assert!(outcome.starts_with("TP_"), "{problem}: {outcome}");
            assert!(
                ledger
                    .list_lots(Some(&[LotStatus::OpenBuy]))
                    .unwrap()
                    .is_empty(),
                "{problem}"
            );
            assert!(!venue
                .inner
                .lock()
                .unwrap()
                .open_orders
                .values()
                .any(|o| o.side == "BUY" && o.client_order_id.starts_with("Z1B218_")));
        }
    }
}

#[tokio::test]
async fn off_step_remainder_never_rounds_up_or_opens_another_buy() {
    let dir = tempdir().unwrap();
    let venue = MockExchange::new("Z1B218");
    let bt = venue.fetch_book_ticker("ETHUSDC").await.unwrap();
    let engine = risk_tick_engine(dir.path(), "dust", bt.event_time_ms);
    let ledger = engine.lock().unwrap().ledger.clone();
    let lot = ledger
        .create_open_buy("Z1B218_E1510_BUY", "1", 1510.0, 0.02, "B206")
        .unwrap();
    ledger.mark_buy_filled(lot, 0.0009999, 1510.0, 0.0).unwrap();
    let result = execute_live_buy_tick(&engine, &venue, &bt, bt.event_time_ms)
        .await
        .unwrap();
    assert_eq!(result, "TP_AWAITING_PROTECTION");
    assert_eq!(ledger.get_lot(lot).unwrap().unwrap().status, "HOLDING");
    assert!(engine
        .lock()
        .unwrap()
        .active_error()
        .contains("TP_QTY_REVIEW"));
    assert!(venue
        .fetch_owned_open_orders("ETHUSDC")
        .await
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn simultaneous_engines_must_not_spend_the_same_headroom() {
    let dir = tempdir().unwrap();
    let venue = MockExchange::new("Z1B218");
    let bt = venue.fetch_book_ticker("ETHUSDC").await.unwrap();
    let now = bt.event_time_ms;
    let a = risk_tick_engine(dir.path(), "a", now);
    let b = risk_tick_engine(dir.path(), "b", now);
    let book = a.lock().unwrap().portfolio_book.clone();
    b.lock().unwrap().portfolio_book = book.clone();
    // USD 30 headroom permits one ~21 USD order. Mock submit yields while in flight.
    book.record_snapshot(
        exchange_binance::PortfolioRiskSnapshot {
            equity_usd: dec("100"),
            uni_mmr: dec("4"),
            orders_usd: [(("BTCUSDT".into(), "other".into()), dec("470"))].into(),
            ..Default::default()
        },
        now,
    );
    let (x, y) = tokio::join!(
        execute_live_buy_tick(&a, &venue, &bt, now),
        execute_live_buy_tick(&b, &venue, &bt, now)
    );
    let results = [x.unwrap(), y.unwrap()];
    assert_eq!(
        results.iter().filter(|r| r.starts_with("PLACED")).count(),
        1,
        "{results:?}"
    );
    assert_eq!(
        results
            .iter()
            .filter(|r| r.contains("PORTFOLIO_5X_LIMIT"))
            .count(),
        1,
        "{results:?}"
    );
}

#[tokio::test]
async fn resting_buy_loses_permission_on_low_mmr_or_stale_equity() {
    for stale in [true, false] {
        let dir = tempdir().unwrap();
        let venue = MockExchange::new("Z1B218");
        let mut bt = venue.fetch_book_ticker("ETHUSDC").await.unwrap();
        let now = bt.event_time_ms;
        let eng = risk_tick_engine(dir.path(), "a", now);
        assert!(execute_live_buy_tick(&eng, &venue, &bt, now)
            .await
            .unwrap()
            .starts_with("PLACED"));
        assert!(execute_live_buy_tick(&eng, &venue, &bt, now)
            .await
            .unwrap()
            .starts_with("RESTING_BUY"));
        if stale {
            bt.event_time_ms += 12_001;
        } else {
            eng.lock().unwrap().portfolio_uni_mmr = dec("2.49");
        }
        let outcome = execute_live_buy_tick(&eng, &venue, &bt, bt.event_time_ms)
            .await
            .unwrap();
        assert!(outcome.starts_with("CANCELED"), "{outcome}");
        assert!(venue
            .fetch_owned_open_orders("ETHUSDC")
            .await
            .unwrap()
            .is_empty());
        assert!(venue
            .inner
            .lock()
            .unwrap()
            .open_orders
            .contains_key("MANUAL_USER_ORDER_999"));
    }
}

#[tokio::test]
async fn unknown_buy_status_keeps_wal_and_prevents_duplicate_entry() {
    let dir = tempdir().unwrap();
    let venue = MockExchange::new("Z1B218");
    let bt = venue.fetch_book_ticker("ETHUSDC").await.unwrap();
    let now = bt.event_time_ms;
    let eng = risk_tick_engine(dir.path(), "a", now);
    venue.inner.lock().unwrap().next_submit_rejection = Some(-1007);
    assert!(execute_live_buy_tick(&eng, &venue, &bt, now).await.is_err());
    reconcile_with_venue(&eng, &venue, now).await.unwrap();
    let outcome = execute_live_buy_tick(&eng, &venue, &bt, now).await.unwrap();
    assert!(!outcome.starts_with("PLACED"));
    assert_eq!(
        eng.lock()
            .unwrap()
            .ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .unwrap()
            .len(),
        1
    );
    assert!(venue
        .fetch_owned_open_orders("ETHUSDC")
        .await
        .unwrap()
        .is_empty());
}

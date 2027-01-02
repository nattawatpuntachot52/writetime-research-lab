//! Comprehensive offline regression tests for P1 #1-#3 fixes, Feature A (stop cancels BUY only),
//! and Feature B (progressive size multiplier 0.5x-3.0x for B-529 and B-280).
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use exchange_binance::{
    parse_user_ws_frame, AccountSummary, AccountType, BinanceClient, BinanceEndpoints, BookTicker,
    ExchangeError, ExchangeOrder, ExchangeResult, ExchangeVenue, MarketKind, OrderReceipt,
    OrderTradeUpdate, PortfolioRiskSnapshot, UserTrade, UserWsEvent, ZeroizedCredentials,
};
use ledger_store::{LedgerStore, LotStatus, SeenTradeInput};
use risk_gate::{ApprovedOrder, KillSwitchState, OrderSide};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use tempfile::tempdir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tower::ServiceExt;
use trading_core::{Bar, ProductType, SignalValue, SymbolFilters};
use z1_runtime::{
    build_router, cancel_open_buys_on_stop_with_venue, eth_bot_launch_preset,
    execute_live_buy_tick, handle_live_user_ws_event, quantize_size_multiplier,
    reconcile_with_venue, sol_b428_launch_preset, start_runtime_server, valid_size_multiplier,
    AppState, EngineDecision, ExecutionMode, LiveBuyAction, RuntimeConfig, RuntimeLaunchConfig,
    StrategyModel, Z1RuntimeEngine,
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

fn solusd_perp_filters() -> SymbolFilters {
    SymbolFilters {
        symbol: "SOLUSD_PERP".into(),
        tick_size: dec("0.001"),
        step_size: dec("1"),
        min_qty: dec("1"),
        min_notional: dec("10"),
        pct_up: dec("1.05"),
        pct_down: dec("0.95"),
        quote_asset: "USD".into(),
        product_type: ProductType::CoinM {
            contract_size_usd: dec("10"),
        },
    }
}

fn seed_signed_risk(eng: &mut Z1RuntimeEngine, now: i64) {
    eng.portfolio_uni_mmr = dec("10");
    eng.portfolio_cash_usd = dec("2000");
    eng.update_portfolio_equity(10_000.0, 10_000.0, now);
    eng.portfolio_book.record_snapshot(
        PortfolioRiskSnapshot {
            equity_usd: dec("10000"),
            uni_mmr: dec("10"),
            ..Default::default()
        },
        now,
    );
}

async fn post_json(state: &Arc<AppState>, uri: &str, body: Value) -> (StatusCode, Value) {
    let response = build_router(Arc::clone(state))
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("content-type", "application/json")
                .header("x-z1-csrf", &state.csrf_token)
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

// ============================================================================
// P1 #1 — sol_b428 COIN-M WATCHDOG_STALE_FEED 20s threshold vs ETH 5s threshold
// ============================================================================

#[test]
fn p1_1_sol_b428_watchdog_allows_6s_quiet_gap_and_trips_after_20s_while_eth_trips_after_5s() {
    let dir = tempdir().unwrap();

    // SOL B-428 COIN-M default = 20_000 ms
    let sol_cfg = RuntimeConfig::sol_b428_coinm_default();
    assert_eq!(sol_cfg.max_feed_stale_ms, 20_000);
    let sol_ledger = Arc::new(
        LedgerStore::open_with_options(dir.path().join("sol.db"), "Z1B428", Some(10.0), 600.0)
            .unwrap(),
    );
    let mut sol = Z1RuntimeEngine::new(sol_cfg, solusd_perp_filters(), sol_ledger).unwrap();
    sol.telemetry.running = true;

    let t0 = 1_796_300_000_000i64;
    let _ = sol.on_book_ticker(
        &BookTicker {
            symbol: "SOLUSD_PERP".into(),
            bid: dec("60.100"),
            ask: dec("60.105"),
            event_time_ms: t0,
        },
        t0,
    );
    // 6s quiet BBO window must NOT trip SoftKillCarry on SOL COIN-M
    assert!(!sol.check_watchdog(t0 + 6_000));
    assert_eq!(sol.telemetry.kill_switch, KillSwitchState::Normal);
    // Boundary: exactly 20s does not trip; 20.001s DOES trip
    assert!(!sol.check_watchdog(t0 + 20_000));
    assert_eq!(sol.telemetry.kill_switch, KillSwitchState::Normal);
    assert!(sol.check_watchdog(t0 + 20_001));
    assert_eq!(sol.telemetry.kill_switch, KillSwitchState::SoftKillCarry);

    // USD-M ETH default stays strictly 5_000 ms
    let eth_cfg = RuntimeConfig::default();
    assert_eq!(eth_cfg.max_feed_stale_ms, 5_000);
    let eth_ledger = Arc::new(LedgerStore::open(dir.path().join("eth.db"), "Z1B218").unwrap());
    let mut eth = Z1RuntimeEngine::new(eth_cfg, ethusdc_filters(), eth_ledger).unwrap();
    eth.telemetry.running = true;
    let _ = eth.on_book_ticker(
        &BookTicker {
            symbol: "ETHUSDC".into(),
            bid: dec("1500.00"),
            ask: dec("1500.01"),
            event_time_ms: t0,
        },
        t0,
    );
    assert!(!eth.check_watchdog(t0 + 5_000));
    assert_eq!(eth.telemetry.kill_switch, KillSwitchState::Normal);
    assert!(eth.check_watchdog(t0 + 5_001));
    assert_eq!(eth.telemetry.kill_switch, KillSwitchState::SoftKillCarry);
}

// ============================================================================
// P1 #2 — WS BUY trade_id="0" normalization, FILL_ALREADY_ACCOUNTED ordering,
//         and multi-fill WS commission/qty accounting
// ============================================================================

#[test]
fn p1_2_ws_buy_canceled_zero_trade_id_never_inserts_zero_or_drops_subsequent_partials() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("ws_zero.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::eth_b560_usdm_default()
    };
    let mut eng = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    let now = 1_796_301_000_000i64;

    // 1. Lot #1 was ALREADY finalized via REST cancel (recorded real trade_id, moved to OPEN_TP).
    let lot1 = ledger
        .create_open_buy("Z1B218_B529_E1500_1_BUY", "5001", 1500.0, 0.030, "B529")
        .unwrap();
    ledger
        .record_seen_trade(&SeenTradeInput {
            trade_id: "REAL-TR-1".into(),
            order_id: "5001".into(),
            client_order_id: "Z1B218_B529_E1500_1_BUY".into(),
            lot_id: lot1,
            side: "BUY".into(),
            qty: 0.014,
            price: 1500.0,
            quote_qty: 21.0,
            commission: 0.0042,
            realized_pnl: 0.0,
            is_maker: true,
            trade_time_ms: now - 500,
        })
        .unwrap();
    ledger.mark_buy_filled(lot1, 0.014, 1500.0, 0.0042).unwrap();
    ledger
        .attach_tp_order(lot1, "Z1B218_B529_X1524_TP1", "5002", 1524.0)
        .unwrap();

    // Delayed WS BUY CANCELED frame arrives with raw Binance "t": 0 (normalized to "")
    // AND defensive check with directly constructed trade_id="0":
    let raw_cancel = r#"{"e":"ORDER_TRADE_UPDATE","E":1796301000100,"o":{"s":"ETHUSDC","c":"Z1B218_B529_E1500_1_BUY","S":"BUY","x":"CANCELED","X":"CANCELED","i":5001,"l":"0","z":"0.014","L":"0","ap":"1500.00","n":"0","rp":"0","t":0,"m":true}}"#;
    let Some(UserWsEvent::OrderTradeUpdate(parsed_upd)) = parse_user_ws_frame(raw_cancel) else {
        panic!("expected parsed ORDER_TRADE_UPDATE");
    };
    assert_eq!(parsed_upd.trade_id, "");
    let dec1 = eng.on_user_trade_update(&parsed_upd, now);
    assert_eq!(
        dec1,
        Some(EngineDecision::NoAction("FILL_ALREADY_ACCOUNTED".into()))
    );
    let mut direct_zero = (*parsed_upd).clone();
    direct_zero.trade_id = "0".into();
    let dec1b = eng.on_user_trade_update(&direct_zero, now + 10);
    assert_eq!(
        dec1b,
        Some(EngineDecision::NoAction("FILL_ALREADY_ACCOUNTED".into()))
    );
    // CRITICAL: zero synthetic or "0" rows inserted into seen_trades!
    let trades_after_1 = ledger.list_matched_trades(20).unwrap();
    assert_eq!(trades_after_1.len(), 1);
    assert_eq!(trades_after_1[0].trade_id, "REAL-TR-1");
    assert!(!ledger.has_seen_trade("0").unwrap());

    // 2. Two independent BUY orders partially fill then cancel with trade_id="0"
    let lot2 = ledger
        .create_open_buy("Z1B218_B529_E1490_2_BUY", "6001", 1490.0, 0.030, "B529")
        .unwrap();
    let lot3 = ledger
        .create_open_buy("Z1B218_B529_E1480_3_BUY", "6002", 1480.0, 0.030, "B529")
        .unwrap();

    for (cid, oid, px, qty, ts, lot_id) in [
        (
            "Z1B218_B529_E1490_2_BUY",
            "6001",
            "1490.00",
            "0.015",
            now + 100,
            lot2,
        ),
        (
            "Z1B218_B529_E1480_3_BUY",
            "6002",
            "1480.00",
            "0.016",
            now + 200,
            lot3,
        ),
    ] {
        let upd = OrderTradeUpdate {
            symbol: "ETHUSDC".into(),
            client_order_id: cid.into(),
            order_id: oid.into(),
            side: "BUY".into(),
            execution_type: "CANCELED".into(),
            order_status: "CANCELED".into(),
            last_filled_qty: Decimal::ZERO,
            cumulative_filled_qty: dec(qty),
            last_filled_price: Decimal::ZERO,
            avg_price: dec(px),
            commission: Decimal::ZERO,
            realized_profit: Decimal::ZERO,
            trade_id: "0".into(),
            is_maker: true,
            event_time_ms: ts,
        };
        let decision = eng.on_user_trade_update(&upd, ts);
        assert!(
            matches!(decision, Some(EngineDecision::SubmitApprovedOrder(_))),
            "partial-then-cancel {cid} must NOT be dropped as duplicate: {decision:?}"
        );
        let lot = ledger.get_lot(lot_id).unwrap().unwrap();
        assert_eq!(lot.status, "HOLDING");
        assert!((lot.filled_buy_qty - qty.parse::<f64>().unwrap()).abs() < 1e-9);
    }
    assert!(!ledger.has_seen_trade("0").unwrap());
    let all_trades = ledger.list_matched_trades(20).unwrap();
    assert_eq!(all_trades.len(), 3);
    assert!(all_trades.iter().all(|t| t.trade_id != "0"));
}

#[test]
fn p1_2_ws_multifill_buy_and_sell_preserve_exact_per_trade_qty_and_total_commission() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("multifill.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::eth_b560_usdm_default()
    };
    let mut eng = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    let now = 1_796_302_000_000i64;

    // 1. Multi-fill BUY: fill 1 (0.010, fee 0.0030) + fill 2 (0.020, fee 0.0060) = 0.030, fee 0.0090
    let lot_id = ledger
        .create_open_buy("Z1B218_B280_E1500_1_BUY", "7001", 1500.0, 0.030, "B280")
        .unwrap();

    let buy_p1 = OrderTradeUpdate {
        symbol: "ETHUSDC".into(),
        client_order_id: "Z1B218_B280_E1500_1_BUY".into(),
        order_id: "7001".into(),
        side: "BUY".into(),
        execution_type: "TRADE".into(),
        order_status: "PARTIALLY_FILLED".into(),
        last_filled_qty: dec("0.010"),
        cumulative_filled_qty: dec("0.010"),
        last_filled_price: dec("1500.00"),
        avg_price: dec("1500.00"),
        commission: dec("0.0030"),
        realized_profit: Decimal::ZERO,
        trade_id: "MF-B1".into(),
        is_maker: true,
        event_time_ms: now,
    };
    assert_eq!(
        eng.on_user_trade_update(&buy_p1, now),
        Some(EngineDecision::NoAction("WS_PARTIAL_TRADE_RECORDED".into()))
    );
    // Must NOT mark lot filled yet
    assert_eq!(ledger.get_lot(lot_id).unwrap().unwrap().status, "OPEN_BUY");

    let buy_p2 = OrderTradeUpdate {
        order_status: "FILLED".into(),
        last_filled_qty: dec("0.020"),
        cumulative_filled_qty: dec("0.030"),
        commission: dec("0.0060"),
        trade_id: "MF-B2".into(),
        event_time_ms: now + 100,
        ..buy_p1
    };
    let buy_dec = eng.on_user_trade_update(&buy_p2, now + 100);
    assert!(matches!(
        buy_dec,
        Some(EngineDecision::SubmitApprovedOrder(_))
    ));

    let lot = ledger.get_lot(lot_id).unwrap().unwrap();
    assert_eq!(lot.status, "HOLDING");
    assert!((lot.filled_buy_qty - 0.030).abs() < 1e-9);
    assert!(
        (lot.buy_fee_usd - 0.0090).abs() < 1e-9,
        "expected combined buy_fee_usd=0.0090, got {}",
        lot.buy_fee_usd
    );

    let buy_trades: HashMap<String, f64> = ledger
        .list_matched_trades(10)
        .unwrap()
        .into_iter()
        .map(|t| (t.trade_id, t.qty))
        .collect();
    assert!((buy_trades["MF-B1"] - 0.010).abs() < 1e-9);
    assert!(
        (buy_trades["MF-B2"] - 0.020).abs() < 1e-9,
        "terminal FILLED row must store last_filled_qty=0.020, not cumulative 0.030"
    );

    // 2. Multi-fill SELL TP: fill 1 (0.010, fee 0.0031) + fill 2 (0.020, fee 0.0062) = 0.030, fee 0.0093
    ledger
        .attach_tp_order(lot_id, "Z1B218_B280_X1524_TP1", "8001", 1524.0)
        .unwrap();
    let sell_p1 = OrderTradeUpdate {
        symbol: "ETHUSDC".into(),
        client_order_id: "Z1B218_B280_X1524_TP1".into(),
        order_id: "8001".into(),
        side: "SELL".into(),
        execution_type: "TRADE".into(),
        order_status: "PARTIALLY_FILLED".into(),
        last_filled_qty: dec("0.010"),
        cumulative_filled_qty: dec("0.010"),
        last_filled_price: dec("1524.00"),
        avg_price: dec("1524.00"),
        commission: dec("0.0031"),
        realized_profit: dec("0.24"),
        trade_id: "MF-S1".into(),
        is_maker: true,
        event_time_ms: now + 2_000,
    };
    assert_eq!(
        eng.on_user_trade_update(&sell_p1, now + 2_000),
        Some(EngineDecision::NoAction("WS_PARTIAL_TRADE_RECORDED".into()))
    );
    assert_eq!(ledger.get_lot(lot_id).unwrap().unwrap().status, "OPEN_TP");

    let sell_p2 = OrderTradeUpdate {
        order_status: "FILLED".into(),
        last_filled_qty: dec("0.020"),
        cumulative_filled_qty: dec("0.030"),
        commission: dec("0.0062"),
        realized_profit: dec("0.48"),
        trade_id: "MF-S2".into(),
        event_time_ms: now + 2_100,
        ..sell_p1
    };
    assert_eq!(
        eng.on_user_trade_update(&sell_p2, now + 2_100),
        Some(EngineDecision::NoAction(format!("TP_CLOSED_LOT_{lot_id}")))
    );
    let closed = ledger.get_lot(lot_id).unwrap().unwrap();
    assert_eq!(closed.status, "CLOSED");
    assert!((closed.sell_fee_usd - 0.0093).abs() < 1e-9);
    let all_trades: HashMap<String, f64> = ledger
        .list_matched_trades(10)
        .unwrap()
        .into_iter()
        .map(|t| (t.trade_id, t.qty))
        .collect();
    assert!((all_trades["MF-S1"] - 0.010).abs() < 1e-9);
    assert!((all_trades["MF-S2"] - 0.020).abs() < 1e-9);

    // 3. PARTIALLY_FILLED (real trade) followed by CANCELED (trade_id="0") preserves fee & avoids duplicate seen_trades row
    let lot2 = ledger
        .create_open_buy("Z1B218_B280_E1490_2_BUY", "7002", 1490.0, 0.030, "B280")
        .unwrap();
    let p_fill = OrderTradeUpdate {
        symbol: "ETHUSDC".into(),
        client_order_id: "Z1B218_B280_E1490_2_BUY".into(),
        order_id: "7002".into(),
        side: "BUY".into(),
        execution_type: "TRADE".into(),
        order_status: "PARTIALLY_FILLED".into(),
        last_filled_qty: dec("0.012"),
        cumulative_filled_qty: dec("0.012"),
        last_filled_price: dec("1490.00"),
        avg_price: dec("1490.00"),
        commission: dec("0.0036"),
        realized_profit: Decimal::ZERO,
        trade_id: "MF-B3".into(),
        is_maker: true,
        event_time_ms: now + 3_000,
    };
    let _ = eng.on_user_trade_update(&p_fill, now + 3_000);
    let p_cancel = OrderTradeUpdate {
        execution_type: "CANCELED".into(),
        order_status: "CANCELED".into(),
        last_filled_qty: Decimal::ZERO,
        last_filled_price: Decimal::ZERO,
        commission: Decimal::ZERO,
        trade_id: "0".into(),
        event_time_ms: now + 3_100,
        ..p_fill
    };
    let _ = eng.on_user_trade_update(&p_cancel, now + 3_100);
    let lot2_after = ledger.get_lot(lot2).unwrap().unwrap();
    assert_eq!(lot2_after.status, "HOLDING");
    assert!((lot2_after.buy_fee_usd - 0.0036).abs() < 1e-9);
    let lot2_rows: Vec<_> = ledger
        .list_matched_trades(20)
        .unwrap()
        .into_iter()
        .filter(|t| t.order_id == "7002")
        .collect();
    assert_eq!(
        lot2_rows.len(),
        1,
        "non-trade CANCELED must not insert duplicate synthetic trade row"
    );
    assert_eq!(lot2_rows[0].trade_id, "MF-B3");
}

// ============================================================================
// Deterministic Venue stub for P1 #3 & Feature A
// ============================================================================

#[derive(Default)]
struct StubVenueState {
    next_oid: u64,
    next_submit_error: Option<i64>,
    next_cancel_error: Option<ExchangeError>,
    fail_cancel: bool,
    open_orders: HashMap<String, ExchangeOrder>,
    all_orders: HashMap<String, ExchangeOrder>,
    trades: Vec<UserTrade>,
    canceled_cids: Vec<String>,
    submitted_sells: Vec<OrderReceipt>,
}

struct StubVenue {
    prefix: String,
    inner: Mutex<StubVenueState>,
}

impl StubVenue {
    fn new(prefix: &str) -> Self {
        Self {
            prefix: prefix.into(),
            inner: Mutex::new(StubVenueState {
                next_oid: 90_000,
                ..StubVenueState::default()
            }),
        }
    }
}

#[async_trait]
impl ExchangeVenue for StubVenue {
    async fn fetch_symbol_filters(&self, _: &str) -> ExchangeResult<SymbolFilters> {
        Ok(ethusdc_filters())
    }
    async fn fetch_klines_1m(&self, _: &str, _: usize) -> ExchangeResult<Vec<Bar>> {
        Ok(vec![])
    }
    async fn fetch_book_ticker(&self, symbol: &str) -> ExchangeResult<BookTicker> {
        Ok(BookTicker {
            symbol: symbol.into(),
            bid: dec("1500.00"),
            ask: dec("1500.01"),
            event_time_ms: 1_796_305_000_000,
        })
    }
    async fn fetch_mark_price(&self, _: &str) -> ExchangeResult<Decimal> {
        Ok(dec("1500.00"))
    }
    async fn fetch_account_summary(&self, _: &str) -> ExchangeResult<AccountSummary> {
        Ok(AccountSummary {
            account_type: "PORTFOLIO_MARGIN".into(),
            equity_usd: dec("10000"),
            wallet_balance_usd: dec("10000"),
            available_balance_usd: dec("5000"),
            uni_mmr: dec("10"),
            position_qty: Decimal::ZERO,
            unrealized_pnl_usd: Decimal::ZERO,
        })
    }
    async fn fetch_owned_open_orders(&self, _: &str) -> ExchangeResult<Vec<ExchangeOrder>> {
        let st = self.inner.lock().unwrap();
        Ok(st
            .open_orders
            .values()
            .filter(|o| o.client_order_id.starts_with(&self.prefix))
            .cloned()
            .collect())
    }
    async fn fetch_order_by_client_id(
        &self,
        _: &str,
        cid: &str,
        _: Option<&str>,
    ) -> ExchangeResult<Option<ExchangeOrder>> {
        Ok(self.inner.lock().unwrap().all_orders.get(cid).cloned())
    }
    async fn fetch_user_trades(&self, _: &str, _: usize) -> ExchangeResult<Vec<UserTrade>> {
        Ok(self.inner.lock().unwrap().trades.clone())
    }
    async fn submit_order(&self, approved: ApprovedOrder) -> ExchangeResult<OrderReceipt> {
        let ord = approved.order();
        let mut st = self.inner.lock().unwrap();
        if let Some(code) = st.next_submit_error.take() {
            return Err(ExchangeError::Api {
                status: 400,
                code: Some(code),
                msg: format!("simulated {code}"),
                path: "/papi/v1/um/order".into(),
            });
        }
        st.next_oid += 1;
        let oid = st.next_oid.to_string();
        let ex = ExchangeOrder {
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
            .insert(ord.client_order_id.clone(), ex.clone());
        st.all_orders.insert(ord.client_order_id.clone(), ex);
        let receipt = OrderReceipt {
            order_id: oid,
            client_order_id: ord.client_order_id.clone(),
            status: "NEW".into(),
            price: ord.price,
            orig_qty: ord.qty,
            executed_qty: Decimal::ZERO,
        };
        if ord.side == OrderSide::Sell {
            st.submitted_sells.push(receipt.clone());
        }
        Ok(receipt)
    }
    async fn cancel_owned_order(&self, _: &str, cid: &str) -> ExchangeResult<OrderReceipt> {
        let mut st = self.inner.lock().unwrap();
        if let Some(err) = st.next_cancel_error.take() {
            return Err(err);
        }
        if st.fail_cancel {
            return Err(ExchangeError::InvalidConfig(
                "simulated cancel failure".into(),
            ));
        }
        st.canceled_cids.push(cid.to_string());
        let removed = st.open_orders.remove(cid);
        if let Some(o) = st.all_orders.get_mut(cid) {
            o.status = "CANCELED".into();
        }
        let (oid, px, orig_qty, executed_qty) = removed.map_or(
            ("0".into(), Decimal::ZERO, Decimal::ZERO, Decimal::ZERO),
            |o| (o.order_id, o.price, o.orig_qty, o.executed_qty),
        );
        Ok(OrderReceipt {
            order_id: oid,
            client_order_id: cid.to_string(),
            status: "CANCELED".into(),
            price: px,
            orig_qty,
            executed_qty,
        })
    }
}

// ============================================================================
// P1 #2 (Dispatcher integration) — WS partial fill + t=0 CANCELED via handle_live_user_ws_event
// ============================================================================

#[tokio::test]
async fn p1_2_dispatcher_ws_partial_then_zero_tid_cancel_records_real_fill_and_protects_tp() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("ws_disp.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::eth_b560_usdm_default()
    };
    let mut raw = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    let t0 = 1_796_304_000_000i64;
    raw.telemetry.running = true;
    raw.telemetry.best_bid = 1500.0;
    seed_signed_risk(&mut raw, t0);
    let cid = "Z1B218_B280_E1500_9_BUY";
    let lot_id = ledger
        .create_open_buy(cid, "9901", 1500.0, 0.030, "B280")
        .unwrap();

    let engine = Mutex::new(raw);
    let venue = StubVenue::new("Z1B218");
    {
        let mut st = venue.inner.lock().unwrap();
        let ex = ExchangeOrder {
            order_id: "9901".into(),
            client_order_id: cid.into(),
            symbol: "ETHUSDC".into(),
            side: "BUY".into(),
            status: "PARTIALLY_FILLED".into(),
            price: dec("1500.00"),
            orig_qty: dec("0.030"),
            executed_qty: dec("0.012"),
            avg_price: dec("1500.00"),
            reduce_only: false,
        };
        st.open_orders.insert(cid.into(), ex.clone());
        st.all_orders.insert(cid.into(), ex);
    }

    // 1. Real Binance JSON frame for PARTIALLY_FILLED (t = 90123)
    let partial_raw = format!(
        r#"{{"e":"ORDER_TRADE_UPDATE","E":{t0},"o":{{"s":"ETHUSDC","c":"{cid}","S":"BUY","x":"TRADE","X":"PARTIALLY_FILLED","i":9901,"l":"0.012","z":"0.012","L":"1500.00","ap":"1500.00","n":"0.0036","rp":"0","t":90123,"m":true}}}}"#
    );
    let partial_ev = parse_user_ws_frame(&partial_raw).expect("valid partial frame");
    handle_live_user_ws_event(&engine, &venue, partial_ev, t0)
        .await
        .unwrap();

    // Individual fill recorded, lot transitioned via partial_buy::service -> protected with TP
    assert!(ledger.has_seen_trade("90123").unwrap());
    assert!(!ledger.has_seen_trade("0").unwrap());
    let lot_after_partial = ledger.get_lot(lot_id).unwrap().unwrap();
    assert_eq!(lot_after_partial.status, "OPEN_TP");
    assert!((lot_after_partial.filled_buy_qty - 0.012).abs() < 1e-9);
    assert!((lot_after_partial.buy_fee_usd - 0.0036).abs() < 1e-9);
    assert_eq!(venue.inner.lock().unwrap().submitted_sells.len(), 1);

    // 2. Late WS CANCELED frame with t=0 after partial_buy::service already settled the lot
    let cancel_raw = format!(
        r#"{{"e":"ORDER_TRADE_UPDATE","E":{},"o":{{"s":"ETHUSDC","c":"{cid}","S":"BUY","x":"CANCELED","X":"CANCELED","i":9901,"l":"0","z":"0.012","L":"0","ap":"1500.00","n":"0","rp":"0","t":0,"m":false}}}}"#,
        t0 + 250
    );
    let cancel_ev = parse_user_ws_frame(&cancel_raw).expect("valid cancel frame");
    handle_live_user_ws_event(&engine, &venue, cancel_ev, t0 + 250)
        .await
        .unwrap();

    assert!(!ledger.has_seen_trade("0").unwrap());
    let rows: Vec<_> = ledger
        .list_matched_trades(20)
        .unwrap()
        .into_iter()
        .filter(|t| t.order_id == "9901")
        .collect();
    assert_eq!(
        rows.len(),
        1,
        "late WS CANCELED with t=0 must never insert synthetic or trade_id=0 row"
    );
    assert_eq!(rows[0].trade_id, "90123");
}

// ============================================================================
// P1 #3 — Bounded expiry for unacked OPEN_BUY on persistent -2013 + release
// ============================================================================

#[tokio::test]
async fn p1_3_unacked_buy_expires_after_3_misses_and_60s_while_confirmed_never_expires() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("p1_3.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let mut raw = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    let t0 = 1_796_305_000_000i64;
    raw.telemetry.running = true;
    raw.telemetry.signal_value = 1;
    seed_signed_risk(&mut raw, t0);

    let engine = Mutex::new(raw);
    let venue = StubVenue::new("Z1B218");
    let bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1500.00"),
        ask: dec("1500.01"),
        event_time_ms: t0,
    };

    // Trigger -1007 timeout: WAL OPEN_BUY created with empty buy_order_id + portfolio reservation
    venue.inner.lock().unwrap().next_submit_error = Some(-1007);
    assert!(execute_live_buy_tick(&engine, &venue, &bt, t0)
        .await
        .is_err());
    let open_buys = ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap();
    assert_eq!(open_buys.len(), 1);
    assert!(open_buys[0].buy_order_id.is_empty());
    assert!(engine.lock().unwrap().active_error().contains("unknown"));

    // Reconcile 1 at t0: stays OPEN_BUY (fail-closed)
    let r1 = reconcile_with_venue(&engine, &venue, t0).await.unwrap();
    assert_eq!(r1.canceled_missing, 0);
    assert_eq!(
        ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap().len(),
        1
    );

    // Reconcile 2 at t0 + 30s: still < 3 misses and < 60s -> stays OPEN_BUY
    let r2 = reconcile_with_venue(&engine, &venue, t0 + 30_000)
        .await
        .unwrap();
    assert_eq!(r2.canceled_missing, 0);
    assert_eq!(
        ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap().len(),
        1
    );

    // Reconcile 3 at t0 + 59_999ms: 3 misses, but < 60s -> stays OPEN_BUY
    let r3 = reconcile_with_venue(&engine, &venue, t0 + 59_999)
        .await
        .unwrap();
    assert_eq!(r3.canceled_missing, 0);
    assert_eq!(
        ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap().len(),
        1
    );

    // Reconcile 4 at t0 + 60_000ms: >= 3 misses AND >= 60s -> transitions to CANCELED!
    let r4 = reconcile_with_venue(&engine, &venue, t0 + 60_000)
        .await
        .unwrap();
    assert_eq!(r4.canceled_missing, 1);
    assert!(ledger
        .list_lots(Some(&[LotStatus::OpenBuy]))
        .unwrap()
        .is_empty());
    assert_eq!(
        ledger.get_lot(open_buys[0].lot_id).unwrap().unwrap().status,
        "CANCELED"
    );
    assert!(
        engine.lock().unwrap().active_error().is_empty(),
        "buy_submit_error for expired cid must clear"
    );
    assert!(ledger
        .recent_events(10)
        .unwrap()
        .iter()
        .any(|e| e.code == "BUY_CANCELED_RECONCILED" && e.message.contains("NOT_FOUND_EXPIRED")));

    // Model switching is now unblocked!
    {
        let mut eng = engine.lock().unwrap();
        eng.telemetry.running = false;
        eng.switch_model(StrategyModel::B560).unwrap();
        eng.switch_model(StrategyModel::B206).unwrap();
        eng.telemetry.running = true;
        seed_signed_risk(&mut eng, t0 + 60_000);
    }
    // New BUY entry is now unblocked!
    let fresh_bt = BookTicker {
        event_time_ms: t0 + 60_000,
        ..bt
    };
    let placed = execute_live_buy_tick(&engine, &venue, &fresh_bt, t0 + 60_000)
        .await
        .unwrap();
    assert!(placed.starts_with("PLACED:"), "got {placed}");

    // Negative invariant: a CONFIRMED OPEN_BUY (non-empty buy_order_id) returning Ok(None)
    // across 5 reconciles / 120s must NEVER auto-expire!
    let confirmed_lot = ledger
        .create_open_buy("Z1B218_B206_E1450_CONF_BUY", "88888", 1450.0, 0.02, "B206")
        .unwrap();
    for step in 0..5 {
        let ts = t0 + 100_000 + step * 30_000;
        reconcile_with_venue(&engine, &venue, ts).await.unwrap();
    }
    assert_eq!(
        ledger.get_lot(confirmed_lot).unwrap().unwrap().status,
        "OPEN_BUY",
        "confirmed OPEN_BUY must never auto-expire on Ok(None)"
    );
}

// ============================================================================
// Feature A — Stopping bot cancels owned BUY only (never TP SELL), protects
//             partial fills, and stops immediately even when cancel fails
// ============================================================================

#[tokio::test]
async fn feature_a_stop_cancels_owned_buys_preserves_tps_and_protects_partial_fills() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("stop.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let mut raw = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    let now = 1_796_306_000_000i64;
    raw.telemetry.running = false; // post_stop sets running=false BEFORE calling cancel
    raw.telemetry.best_bid = 1500.0;
    raw.telemetry.best_ask = 1500.01;
    let engine = Mutex::new(raw);
    let venue = StubVenue::new("Z1B218");

    // Seed:
    // 1. Owned resting BUY (lot 1)
    let buy_lot = ledger
        .create_open_buy("Z1B218_B206_E1490_1_BUY", "101", 1490.0, 0.020, "B206")
        .unwrap();
    // 2. Owned resting SELL TP (lot 2) — MUST NEVER BE TOUCHED!
    let tp_lot = ledger
        .create_open_buy("Z1B218_B206_E1480_2_BUY", "102", 1480.0, 0.020, "B206")
        .unwrap();
    ledger.mark_buy_filled(tp_lot, 0.020, 1480.0, 0.0).unwrap();
    ledger
        .attach_tp_order(tp_lot, "Z1B218_B206_X1510_TP2", "103", 1510.0)
        .unwrap();

    {
        let mut st = venue.inner.lock().unwrap();
        st.open_orders.insert(
            "Z1B218_B206_E1490_1_BUY".into(),
            ExchangeOrder {
                order_id: "101".into(),
                client_order_id: "Z1B218_B206_E1490_1_BUY".into(),
                symbol: "ETHUSDC".into(),
                side: "BUY".into(),
                status: "NEW".into(),
                price: dec("1490.00"),
                orig_qty: dec("0.020"),
                executed_qty: Decimal::ZERO,
                avg_price: Decimal::ZERO,
                reduce_only: false,
            },
        );
        st.open_orders.insert(
            "Z1B218_B206_X1510_TP2".into(),
            ExchangeOrder {
                order_id: "103".into(),
                client_order_id: "Z1B218_B206_X1510_TP2".into(),
                symbol: "ETHUSDC".into(),
                side: "SELL".into(),
                status: "NEW".into(),
                price: dec("1510.00"),
                orig_qty: dec("0.020"),
                executed_qty: Decimal::ZERO,
                avg_price: Decimal::ZERO,
                reduce_only: true,
            },
        );
        // Foreign manual BUY — MUST NEVER BE TOUCHED!
        st.open_orders.insert(
            "MANUAL_USER_BUY_999".into(),
            ExchangeOrder {
                order_id: "999".into(),
                client_order_id: "MANUAL_USER_BUY_999".into(),
                symbol: "ETHUSDC".into(),
                side: "BUY".into(),
                status: "NEW".into(),
                price: dec("1400.00"),
                orig_qty: dec("0.500"),
                executed_qty: Decimal::ZERO,
                avg_price: Decimal::ZERO,
                reduce_only: false,
            },
        );
    }

    let rep = cancel_open_buys_on_stop_with_venue(&engine, &venue, now).await;
    assert_eq!(rep.canceled_buys, 1);
    assert_eq!(rep.partial_filled_buys, 0);
    assert_eq!(rep.failed_buys, 0);
    assert!(rep.error.is_none());
    assert_eq!(ledger.get_lot(buy_lot).unwrap().unwrap().status, "CANCELED");
    assert_eq!(ledger.get_lot(tp_lot).unwrap().unwrap().status, "OPEN_TP");
    {
        let st = venue.inner.lock().unwrap();
        assert_eq!(st.canceled_cids, vec!["Z1B218_B206_E1490_1_BUY"]);
        assert!(st.open_orders.contains_key("Z1B218_B206_X1510_TP2"));
        assert!(st.open_orders.contains_key("MANUAL_USER_BUY_999"));
    }

    // Part 2: Resting BUY partially filled right before stop cancel -> promoted + TP placed!
    let partial_lot = ledger
        .create_open_buy("Z1B218_B206_E1495_3_BUY", "201", 1495.0, 0.030, "B206")
        .unwrap();
    {
        let mut st = venue.inner.lock().unwrap();
        st.open_orders.insert(
            "Z1B218_B206_E1495_3_BUY".into(),
            ExchangeOrder {
                order_id: "201".into(),
                client_order_id: "Z1B218_B206_E1495_3_BUY".into(),
                symbol: "ETHUSDC".into(),
                side: "BUY".into(),
                status: "PARTIALLY_FILLED".into(),
                price: dec("1495.00"),
                orig_qty: dec("0.030"),
                executed_qty: dec("0.015"),
                avg_price: dec("1495.00"),
                reduce_only: false,
            },
        );
        st.trades.push(UserTrade {
            trade_id: "STOP-PARTIAL-T1".into(),
            order_id: "201".into(),
            symbol: "ETHUSDC".into(),
            side: "BUY".into(),
            qty: dec("0.015"),
            price: dec("1495.00"),
            quote_qty: dec("22.425"),
            base_qty: None,
            commission: dec("0.0045"),
            realized_pnl: Decimal::ZERO,
            is_maker: true,
            time_ms: now + 100,
        });
    }
    let rep2 = cancel_open_buys_on_stop_with_venue(&engine, &venue, now + 200).await;
    assert_eq!(rep2.partial_filled_buys, 1);
    assert_eq!(rep2.failed_buys, 0);
    let lot_after = ledger.get_lot(partial_lot).unwrap().unwrap();
    assert_eq!(lot_after.status, "OPEN_TP");
    assert!((lot_after.filled_buy_qty - 0.015).abs() < 1e-9);
    assert!(!lot_after.sell_order_id.is_empty());

    // Part 3: Already-marked partial BUY in SQLite settled even while running=false!
    let marked_lot = ledger
        .create_open_buy("Z1B218_B206_E1492_4_BUY", "301", 1492.0, 0.030, "B206")
        .unwrap();
    ledger
        .observe_partial_buy(marked_lot, "Z1B218_B206_E1492_4_BUY", "301", 0.010)
        .unwrap();
    {
        let mut st = venue.inner.lock().unwrap();
        let ex = ExchangeOrder {
            order_id: "301".into(),
            client_order_id: "Z1B218_B206_E1492_4_BUY".into(),
            symbol: "ETHUSDC".into(),
            side: "BUY".into(),
            status: "PARTIALLY_FILLED".into(),
            price: dec("1492.00"),
            orig_qty: dec("0.030"),
            executed_qty: dec("0.014"),
            avg_price: dec("1492.00"),
            reduce_only: false,
        };
        st.open_orders
            .insert("Z1B218_B206_E1492_4_BUY".into(), ex.clone());
        st.all_orders.insert("Z1B218_B206_E1492_4_BUY".into(), ex);
    }
    let rep3 = cancel_open_buys_on_stop_with_venue(&engine, &venue, now + 300).await;
    assert_eq!(rep3.partial_filled_buys, 1);
    assert_eq!(rep3.failed_buys, 0);
    let lot3_after = ledger.get_lot(marked_lot).unwrap().unwrap();
    assert_eq!(lot3_after.status, "OPEN_TP");
    assert!((lot3_after.filled_buy_qty - 0.014).abs() < 1e-9);
}

#[tokio::test]
async fn feature_a_post_stop_http_handles_live_cancel_failure_paper_and_shadow_modes() {
    // 1. Live mode with failing exchange DELETE: running MUST become false immediately and return 200 OK with error
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let cancel_attempted = Arc::new(AtomicBool::new(false));
    let sell_cancel_attempted = Arc::new(AtomicUsize::new(0));
    let cancel_flag = Arc::clone(&cancel_attempted);
    let sell_flag = Arc::clone(&sell_cancel_attempted);
    let mock_srv = tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let mut buf = vec![0u8; 4096];
            let n = sock.read(&mut buf).await.unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let first_line = req.lines().next().unwrap_or("");
            let (status, body) = if first_line.starts_with("DELETE ") {
                cancel_flag.store(true, Ordering::SeqCst);
                if first_line.contains("_TP") {
                    sell_flag.fetch_add(1, Ordering::SeqCst);
                }
                (
                    "500 Internal Server Error",
                    r#"{"code":-1001,"msg":"simulated exchange cancel outage"}"#,
                )
            } else if first_line.contains("/openOrders") {
                (
                    "200 OK",
                    r#"[{"orderId":101,"clientOrderId":"Z1B218_B206_E1490_1_BUY","symbol":"ETHUSDC","side":"BUY","status":"NEW","price":"1490.00","origQty":"0.020","executedQty":"0","avgPrice":"0","reduceOnly":false},{"orderId":102,"clientOrderId":"Z1B218_B206_X1520_TP2","symbol":"ETHUSDC","side":"SELL","status":"NEW","price":"1520.00","origQty":"0.020","executedQty":"0","avgPrice":"0","reduceOnly":true}]"#,
                )
            } else if first_line.contains("/account") {
                (
                    "200 OK",
                    r#"{"accountEquity":"1000","actualEquity":"1000","virtualMaxWithdrawAmount":"500","uniMMR":"10"}"#,
                )
            } else {
                ("200 OK", "[]")
            };
            let resp = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = sock.write_all(resp.as_bytes()).await;
        }
    });

    let dir = tempdir().unwrap();
    let live_ledger = Arc::new(LedgerStore::open(dir.path().join("live.db"), "Z1B218").unwrap());
    let _live_buy = live_ledger
        .create_open_buy("Z1B218_B206_E1490_1_BUY", "101", 1490.0, 0.020, "B206")
        .unwrap();
    let live_cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let mut live_eng = Z1RuntimeEngine::new(live_cfg, ethusdc_filters(), live_ledger).unwrap();
    live_eng.telemetry.running = true;
    let state = AppState::new(live_eng);
    let ep = BinanceEndpoints {
        market_rest_base: format!("http://{addr}"),
        trade_rest_base: format!("http://{addr}"),
        public_ws_base: format!("ws://{addr}"),
        market_ws_base: format!("ws://{addr}"),
        user_ws_base: format!("ws://{addr}"),
        order_prefix_path: "/papi/v1/um".into(),
        market_api_prefix: "/fapi/v1".into(),
        market_kind: MarketKind::UsdM,
    };
    let creds = ZeroizedCredentials::new("k_test", "s_test").unwrap();
    let client = Arc::new(
        BinanceClient::with_endpoints(AccountType::PortfolioMargin, ep, "Z1B218", Some(creds))
            .unwrap(),
    );
    *state.primary_slot().signed_client.lock().unwrap() = Some(client);

    let (status, reply) = post_json(&state, "/api/stop", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reply["telemetry"]["running"], json!(false));
    assert!(cancel_attempted.load(Ordering::SeqCst));
    assert_eq!(
        sell_cancel_attempted.load(Ordering::SeqCst),
        0,
        "POST /api/stop must NEVER attempt to cancel TP SELL orders"
    );
    assert_eq!(reply["stop_cancel"]["failed_buys"], json!(1));
    assert!(reply["stop_cancel"]["error"].as_str().is_some());
    assert!(!reply["telemetry"]["last_error"]
        .as_str()
        .unwrap()
        .is_empty());
    mock_srv.abort();

    // 2. Paper mode: cancels local OPEN_BUY only, leaves OPEN_TP untouched
    let paper_ledger = Arc::new(LedgerStore::open(dir.path().join("paper.db"), "Z1B218").unwrap());
    let pb = paper_ledger
        .create_open_buy("Z1B218_B206_E1490_1_BUY", "P1", 1490.0, 0.02, "B206")
        .unwrap();
    let pt = paper_ledger
        .create_open_buy("Z1B218_B206_E1480_2_BUY", "P2", 1480.0, 0.02, "B206")
        .unwrap();
    paper_ledger.mark_buy_filled(pt, 0.02, 1480.0, 0.0).unwrap();
    paper_ledger
        .attach_tp_order(pt, "Z1B218_B206_X1510_TP2", "P3", 1510.0)
        .unwrap();
    let paper_cfg = RuntimeConfig {
        mode: ExecutionMode::Paper,
        ..RuntimeConfig::default()
    };
    let paper_eng =
        Z1RuntimeEngine::new(paper_cfg, ethusdc_filters(), Arc::clone(&paper_ledger)).unwrap();
    let paper_state = AppState::new(paper_eng);
    let (status, reply) = post_json(&paper_state, "/api/stop", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reply["telemetry"]["running"], json!(false));
    assert_eq!(reply["stop_cancel"]["canceled_buys"], json!(1));
    assert_eq!(
        paper_ledger.get_lot(pb).unwrap().unwrap().status,
        "CANCELED"
    );
    assert_eq!(paper_ledger.get_lot(pt).unwrap().unwrap().status, "OPEN_TP");

    // 3. Shadow mode: strictly read-only, zero ledger mutation
    let shadow_ledger =
        Arc::new(LedgerStore::open(dir.path().join("shadow.db"), "Z1B218").unwrap());
    let sb = shadow_ledger
        .create_open_buy("Z1B218_B206_E1490_1_BUY", "S1", 1490.0, 0.02, "B206")
        .unwrap();
    let shadow_eng = Z1RuntimeEngine::new(
        RuntimeConfig::default(),
        ethusdc_filters(),
        Arc::clone(&shadow_ledger),
    )
    .unwrap();
    let shadow_state = AppState::new(shadow_eng);
    let (status, reply) = post_json(&shadow_state, "/api/stop", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reply["telemetry"]["running"], json!(false));
    assert_eq!(reply["stop_cancel"]["canceled_buys"], json!(0));
    assert_eq!(
        shadow_ledger.get_lot(sb).unwrap().unwrap().status,
        "OPEN_BUY",
        "Shadow mode stop must never mutate ledger"
    );
}

// ============================================================================
// Feature B — Progressive Size Multiplier (0.5x-3.0x, step 0.1x) for B-529 & B-280
// ============================================================================

#[test]
fn feature_b_multiplier_validation_and_scaled_ranges() {
    for good in [0.5, 0.6, 1.0, 1.5, 2.3, 3.0] {
        assert!(valid_size_multiplier(good), "expected valid: {good}");
        assert!(quantize_size_multiplier(good).is_some());
    }
    for bad in [0.0, -1.0, 0.4, 3.1, 1.25, 1.01, f64::NAN, f64::INFINITY] {
        assert!(!valid_size_multiplier(bad), "expected invalid: {bad}");
        assert!(quantize_size_multiplier(bad).is_none());
    }

    let step = dec("0.001");
    assert_eq!(
        StrategyModel::B560.scaled_progressive_order_range(dec("1.5"), step),
        Some(dec("0.022")..=dec("0.075"))
    );
    assert_eq!(
        StrategyModel::B560.scaled_progressive_order_range(dec("3.0"), step),
        Some(dec("0.045")..=dec("0.150"))
    );
    assert_eq!(
        StrategyModel::B560.scaled_progressive_order_range(dec("0.5"), step),
        Some(dec("0.007")..=dec("0.025"))
    );
    assert_eq!(
        StrategyModel::B206.scaled_progressive_order_range(dec("1.5"), step),
        None
    );
}

#[tokio::test]
async fn feature_b_sizing_endpoint_persistence_legacy_compat_and_logout_unconfigured_slot() {
    let dir = tempdir().unwrap();

    // 1. Backward compatibility: legacy production SavedSettings JSON WITHOUT size_multiplier
    {
        let db_path = dir.path().join("legacy_compat.db");
        let ledger = Arc::new(LedgerStore::open(&db_path, "Z1B218").unwrap());
        let cfg = RuntimeConfig {
            mode: ExecutionMode::Live,
            ..RuntimeConfig::eth_b560_usdm_default()
        };
        ledger
            .set_meta(
                "z1_v1:LIVE:ETHUSDC:Z1B218:settings",
                r#"{"max_open_qty":"0.35","zone_low":"1100","zone_high":"2200","poll_interval_sec":0.5}"#,
            )
            .unwrap();
        let eng = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
        assert_eq!(eng.config.max_open_qty, dec("0.35"));
        assert!((eng.config.size_multiplier - 1.0).abs() < 1e-12);
        assert_eq!(eng.config.max_order_qty, Some(dec("0.050")));
    }

    // 2. Full HTTP API validation across B-529, B-280, B-206, SOL B-428, and restart persistence
    let mut launch = RuntimeLaunchConfig {
        mode: ExecutionMode::Live,
        data_dir: dir.path().join("eth"),
        offline: true,
        port: 0,
        primary_config: Some(RuntimeConfig::eth_b560_usdm_default()),
        ..RuntimeLaunchConfig::default()
    };
    launch
        .extra_engines
        .push(eth_bot_launch_preset(2, &launch).unwrap());
    launch.extra_engines.push(sol_b428_launch_preset(
        ExecutionMode::Live,
        launch.account_type,
        dir.path().join("sol"),
        true,
    ));
    let mut srv = start_runtime_server(launch).await.unwrap();
    let state = &srv.state;

    // Invalid multipliers rejected with 400
    for bad in [json!(0.4), json!(3.1), json!(1.25), json!(0.0), json!(-1.0)] {
        let (st, _) = post_json(state, "/api/sizing", json!({"size_multiplier": bad})).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "expected 400 for {bad}");
    }
    // scaled_min > max_open_qty rejected with 400 (B-529 at 3.0x has min 0.045 > 0.040)
    let (st, _) = post_json(
        state,
        "/api/sizing",
        json!({"size_multiplier": 3.0, "max_open_qty": 0.040}),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // Valid 1.5x on B-529 succeeds & updates config + max_order_qty
    let (st, reply) = post_json(
        state,
        "/api/sizing",
        json!({"size_multiplier": 1.5, "max_open_qty": 0.50}),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(reply["config"]["size_multiplier"], json!(1.5));
    assert_eq!(
        state.engine.lock().unwrap().config.max_order_qty,
        Some(dec("0.075"))
    );

    // SOL B-428 (non-progressive) rejects size_multiplier != 1.0
    let (st, _) = post_json(
        state,
        "/api/sizing?engine=sol_b428",
        json!({"size_multiplier": 1.5}),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // Switch primary to B-206 -> non-progressive rejects size_multiplier != 1.0
    let (st, _) = post_json(state, "/api/model", json!({"model": "B206"})).await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = post_json(state, "/api/sizing", json!({"size_multiplier": 1.5})).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // Switch back to B-560 and save 1.5x for restart persistence verification
    let (st, _) = post_json(state, "/api/model", json!({"model": "B560"})).await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = post_json(
        state,
        "/api/sizing",
        json!({"size_multiplier": 1.5, "max_open_qty": 0.50}),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // POST /api/logout targeting an UNCONFIGURED spare slot (eth_02) must still succeed (resolve_slot)
    let (st, _) = post_json(state, "/api/logout?engine=eth_02", json!({})).await;
    assert_eq!(st, StatusCode::OK);

    srv.shutdown().await;
    drop(srv);

    // Restart from same SQLite DB -> size_multiplier=1.5 and max_order_qty=0.075 restored!
    let mut restarted = start_runtime_server(RuntimeLaunchConfig {
        mode: ExecutionMode::Live,
        data_dir: dir.path().join("eth"),
        offline: true,
        port: 0,
        ..RuntimeLaunchConfig::default()
    })
    .await
    .unwrap();
    {
        let eng = restarted.state.engine.lock().unwrap();
        assert_eq!(eng.active_model(), Some(StrategyModel::B560));
        assert!((eng.config.size_multiplier - 1.5).abs() < 1e-12);
        assert_eq!(eng.config.max_order_qty, Some(dec("0.075")));
        assert_eq!(eng.config.max_open_qty, dec("0.50"));
    }
    restarted.shutdown().await;
}

#[test]
fn feature_b_live_planner_and_risk_gate_scale_orders_for_b560() {
    for (model, base_min_1p5) in [(StrategyModel::B560, dec("0.022"))] {
        let dir = tempdir().unwrap();
        let mut cfg = RuntimeConfig {
            mode: ExecutionMode::Live,
            max_open_qty: dec("1.0"),
            size_multiplier: 1.5,
            ..RuntimeConfig::default()
        };
        model.apply(&mut cfg);
        assert_eq!(cfg.max_order_qty, Some(dec("0.075")));
        let ledger = Arc::new(LedgerStore::open(dir.path().join("scale.db"), "Z1B218").unwrap());
        let mut eng = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
        eng.telemetry.running = true;

        // Warm full 30d (43,200 1m bars) uptrend -> ARMED (+1), price right at rolling high (dd = 0%)
        let base_ts = 1_796_000_100_000i64;
        let mut sig = SignalValue::Neutral;
        for i in 0..43_200i64 {
            let px = 1400.0 + (i as f64 / 43_200.0) * 100.0 + if i % 2 == 0 { 0.3 } else { -0.3 };
            sig = eng.on_closed_bar(&Bar {
                open_time_ms: base_ts + i * 60_000,
                open: px - 0.1,
                high: px + 0.5,
                low: px - 0.5,
                close: px,
                volume: 50.0,
                close_time_ms: base_ts + i * 60_000 + 59_999,
            });
        }
        assert_eq!(sig, SignalValue::Armed, "{model:?} should be ARMED");
        let now = base_ts + 43_200 * 60_000;
        seed_signed_risk(&mut eng, now);

        // 1. At rolling high (dd=0, inv=0): scales base min by 1.5x (0.022 for B-529, 0.015 for B-280)
        let bt = BookTicker {
            symbol: "ETHUSDC".into(),
            bid: dec("1500.00"),
            ask: dec("1500.01"),
            event_time_ms: now,
        };
        match eng.plan_live_buy_action(&bt, dec("1500.00"), now) {
            LiveBuyAction::PlaceOrder(approved) => {
                assert_eq!(
                    approved.order().qty,
                    base_min_1p5,
                    "{model:?} at 1.5x near high"
                );
            }
            other => panic!("{model:?}: expected PlaceOrder near high, got {other:?}"),
        }

        // 2. Near max inventory (open=0.90 / cap=1.00, inv=0.90) + deep drawdown (1000 vs 1500 high = 33%+):
        //    scales up to 0.075 ETH (1.5x of 0.050) and PASSES RiskGate (not blocked by unscaled 0.050 cap!)
        let lot = ledger
            .create_open_buy("Z1B218_HOLD_1", "1", 1050.0, 0.90, model.signal_spec())
            .unwrap();
        ledger.mark_buy_filled(lot, 0.90, 1050.0, 0.0).unwrap();
        eng.config.max_portfolio_loss_usd = dec("5000");
        let deep_bt = BookTicker {
            symbol: "ETHUSDC".into(),
            bid: dec("1010.00"),
            ask: dec("1010.01"),
            event_time_ms: now,
        };
        match eng.plan_live_buy_action(&deep_bt, dec("1010.00"), now) {
            LiveBuyAction::PlaceOrder(approved) => {
                assert!(
                    approved.order().qty > dec("0.050") && approved.order().qty <= dec("0.075"),
                    "{model:?}: expected scaled qty in (0.050, 0.075], got {}",
                    approved.order().qty
                );
            }
            other => {
                panic!("{model:?}: expected scaled PlaceOrder at deep drawdown, got {other:?}")
            }
        }

        // 3a. At low price where min_notional floor exceeds remaining headroom -> NEVER places order
        //     (blocked by SIZE_OUTSIDE_RANGE or RiskGate ExposureCapExceeded).
        eng.config.max_open_qty = dec("0.910");
        let capped_low_px = eng.plan_live_buy_action(&deep_bt, dec("1010.00"), now);
        assert!(
            matches!(capped_low_px, LiveBuyAction::NoOp(_)),
            "{model:?}: must remain hard-capped at max_open_qty=0.910, got {capped_low_px:?}"
        );

        // 3b. When remaining headroom satisfies min_notional ($21+) but is < scaled_min (0.015/0.022)
        //     -> {TAG}_SIZE_OUTSIDE_RANGE and entry_gate_reason updated!
        eng.config.max_open_qty = dec("0.911"); // headroom = 0.011 ETH (~$21.3 at $1950) < 0.015/0.022
        let high_bt = BookTicker {
            symbol: "ETHUSDC".into(),
            bid: dec("1950.00"),
            ask: dec("1950.01"),
            event_time_ms: now,
        };
        let res = eng.plan_live_buy_action(&high_bt, dec("1950.00"), now);
        assert!(
            matches!(res, LiveBuyAction::NoOp(ref r) if r == &format!("{}_SIZE_OUTSIDE_RANGE", model.tag())),
            "{model:?}: got {res:?}"
        );
        assert_eq!(
            eng.telemetry.entry_gate_reason,
            format!("{}_SIZE_OUTSIDE_RANGE", model.tag())
        );
    }
}

#[tokio::test]
async fn feature_a_stop_aborts_cancel_if_restarted_before_entry_gate() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("stop_race.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let mut raw = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    let now = 1_796_306_500_000i64;
    // Simulate a concurrent /api/start flipping running back to true before entry_gate is acquired.
    raw.telemetry.running = true;
    let engine = Mutex::new(raw);
    let venue = StubVenue::new("Z1B218");

    let buy_lot = ledger
        .create_open_buy("Z1B218_B206_E1490_9_BUY", "901", 1490.0, 0.020, "B206")
        .unwrap();
    venue.inner.lock().unwrap().open_orders.insert(
        "Z1B218_B206_E1490_9_BUY".into(),
        ExchangeOrder {
            order_id: "901".into(),
            client_order_id: "Z1B218_B206_E1490_9_BUY".into(),
            symbol: "ETHUSDC".into(),
            side: "BUY".into(),
            status: "NEW".into(),
            price: dec("1490.00"),
            orig_qty: dec("0.020"),
            executed_qty: Decimal::ZERO,
            avg_price: Decimal::ZERO,
            reduce_only: false,
        },
    );

    let rep = cancel_open_buys_on_stop_with_venue(&engine, &venue, now).await;
    assert_eq!(rep.canceled_buys, 0);
    assert_eq!(rep.partial_filled_buys, 0);
    assert_eq!(rep.failed_buys, 0);
    assert!(rep.error.is_none());
    assert_eq!(ledger.get_lot(buy_lot).unwrap().unwrap().status, "OPEN_BUY");
    assert!(venue
        .inner
        .lock()
        .unwrap()
        .open_orders
        .contains_key("Z1B218_B206_E1490_9_BUY"));
}

#[test]
fn p1_and_feature_b_warroom_ui_exposes_size_multiplier_and_stop_cancel_feedback() {
    let html = include_str!("../assets/warroom_ui.html");
    for needle in [
        "setSizeMult",
        "setMaxCap",
        "setZoneLow",
        "setZoneHigh",
        "setPreset",
        "btnRetireEth",
        "/api/eth-bots/retire",
        "size_multiplier",
        "stop_cancel",
        "formatScaledProgRange",
        "หยุดบอทและยกเลิก BUY Limit เรียบร้อย",
    ] {
        assert!(html.contains(needle), "warroom_ui.html missing {needle}");
    }
    for removed in [
        "quickSizingBar",
        "liveSizeMult",
        "liveCapInput",
        "btnSaveCapQty",
        "mMaxCap",
        "mCapital",
        "id=\"engineSwitcher\"",
    ] {
        assert!(
            !html.contains(removed),
            "warroom_ui.html should not contain removed redundant element {removed}"
        );
    }
    assert!(
        html.contains("activeDashAlert"),
        "warroom_ui.html must include live feed outage banner helper activeDashAlert"
    );
}

// ============================================================================
// Release 2.7 — Transient cancel error auto-clear + -2011 cancel/replace reconciliation
// ============================================================================

#[tokio::test]
async fn release_2_7_transient_cancel_error_shows_red_while_active_and_clears_on_success() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("r27_cancel.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let mut raw = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    let t0 = 1_798_700_000_000i64;
    raw.telemetry.running = true;
    raw.telemetry.signal_value = -1; // Signal paused -> engine wants to cancel resting BUY
    raw.telemetry.ws_connected = true;
    seed_signed_risk(&mut raw, t0);

    let cid = "Z1B218_B206_E1500_R27_BUY";
    let lot_id = ledger
        .create_open_buy(cid, "7001", 1500.0, 0.020, "B206")
        .unwrap();
    let engine = Mutex::new(raw);
    let venue = StubVenue::new("Z1B218");
    {
        let mut st = venue.inner.lock().unwrap();
        let ex = ExchangeOrder {
            order_id: "7001".into(),
            client_order_id: cid.into(),
            symbol: "ETHUSDC".into(),
            side: "BUY".into(),
            status: "NEW".into(),
            price: dec("1500.00"),
            orig_qty: dec("0.020"),
            executed_qty: Decimal::ZERO,
            avg_price: Decimal::ZERO,
            reduce_only: false,
        };
        st.open_orders.insert(cid.into(), ex.clone());
        st.all_orders.insert(cid.into(), ex);
        st.next_cancel_error = Some(ExchangeError::Http(
            "request error on https://papi.binance.com/papi/v1/um/order (connection reset)".into(),
        ));
    }

    let bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1520.00"),
        ask: dec("1520.01"),
        event_time_ms: t0,
    };

    // 1. First cancel attempt hits transport error -> MUST show red banner & record BUY_CANCEL_ERR
    assert!(execute_live_buy_tick(&engine, &venue, &bt, t0)
        .await
        .is_err());
    {
        let eng = engine.lock().unwrap();
        assert!(
            eng.active_error().contains("Cancel failed"),
            "active cancel error must remain visible while unresolved: {}",
            eng.active_error()
        );
        assert!(
            eng.telemetry.last_error.is_empty(),
            "cancel error must not pollute sticky telemetry.last_error"
        );
        assert!(!eng.active_error().contains("signature="));
    }

    // 2. Next tick cancels cleanly -> active_error MUST auto-clear while permanent event stays!
    let res = execute_live_buy_tick(&engine, &venue, &bt, t0 + 1_000)
        .await
        .unwrap();
    assert_eq!(res, format!("CANCELED:{cid}"));
    assert_eq!(ledger.get_lot(lot_id).unwrap().unwrap().status, "CANCELED");
    assert!(
        engine.lock().unwrap().active_error().is_empty(),
        "red banner must auto-clear once BUY cancel succeeds"
    );
    assert!(ledger
        .recent_events(20)
        .unwrap()
        .iter()
        .any(|e| e.code == "BUY_CANCEL_ERR"));
}

#[tokio::test]
async fn release_2_7_replace_cancel_2011_on_filled_buy_reconciles_attaches_tp_without_red_error() {
    let dir = tempdir().unwrap();
    let ledger =
        Arc::new(LedgerStore::open(dir.path().join("r27_2011_fill.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let mut raw = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    let t0 = 1_798_701_000_000i64;
    raw.telemetry.running = true;
    raw.telemetry.signal_value = 1;
    raw.telemetry.ws_connected = true;
    raw.telemetry.best_bid = 1580.0;
    raw.telemetry.best_ask = 1580.01;
    seed_signed_risk(&mut raw, t0);

    // Resting BUY far below current target so plan_live_buy_action emits ReplaceOrder
    let cid = "Z1B218_B206_E1500_56bfd_BUY";
    let lot_id = ledger
        .create_open_buy(cid, "8746", 1500.0, 0.020, "B206")
        .unwrap();

    let engine = Mutex::new(raw);
    let venue = StubVenue::new("Z1B218");
    {
        let mut st = venue.inner.lock().unwrap();
        // Order already FILLED on Binance right before ReplaceOrder tried to cancel it!
        st.all_orders.insert(
            cid.into(),
            ExchangeOrder {
                order_id: "8746".into(),
                client_order_id: cid.into(),
                symbol: "ETHUSDC".into(),
                side: "BUY".into(),
                status: "FILLED".into(),
                price: dec("1500.00"),
                orig_qty: dec("0.020"),
                executed_qty: dec("0.020"),
                avg_price: dec("1500.00"),
                reduce_only: false,
            },
        );
        st.trades.push(UserTrade {
            trade_id: "T-8746-1".into(),
            order_id: "8746".into(),
            symbol: "ETHUSDC".into(),
            side: "BUY".into(),
            qty: dec("0.020"),
            price: dec("1500.00"),
            quote_qty: dec("30.00"),
            base_qty: None,
            commission: dec("0.006"),
            realized_pnl: Decimal::ZERO,
            is_maker: true,
            time_ms: t0 - 100,
        });
        st.next_cancel_error = Some(ExchangeError::Api {
            status: 400,
            code: Some(-2011),
            msg: "Unknown order sent.".into(),
            path: "/papi/v1/um/order".into(),
        });
    }

    let bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1580.00"),
        ask: dec("1580.01"),
        event_time_ms: t0,
    };

    let res = execute_live_buy_tick(&engine, &venue, &bt, t0)
        .await
        .expect("-2011 on already-filled BUY must reconcile cleanly instead of erroring");
    assert_eq!(res, format!("FILLED_ON_REPLACE_2011:{cid}"));

    let lot = ledger.get_lot(lot_id).unwrap().unwrap();
    assert_eq!(
        lot.status, "OPEN_TP",
        "filled BUY discovered via -2011 must immediately receive protective TP"
    );
    assert!((lot.filled_buy_qty - 0.020).abs() < 1e-9);
    assert_eq!(venue.inner.lock().unwrap().submitted_sells.len(), 1);
    assert!(
        ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .unwrap()
            .is_empty(),
        "must not immediately place replacement BUY on same tick when old lot filled"
    );
    assert!(
        engine.lock().unwrap().active_error().is_empty(),
        "resolved -2011 fill must not leave a stuck red error"
    );
    assert!(ledger
        .recent_events(20)
        .unwrap()
        .iter()
        .any(|e| e.code == "BUY_CANCEL_2011_RECONCILED"));
}

#[tokio::test]
async fn release_2_7_replace_cancel_2011_on_canceled_buy_places_replacement_and_keeps_error_clear()
{
    let dir = tempdir().unwrap();
    let ledger = Arc::new(LedgerStore::open(dir.path().join("r27_2011_cxl.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let mut raw = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    let t0 = 1_798_702_000_000i64;
    raw.telemetry.running = true;
    raw.telemetry.signal_value = 1;
    raw.telemetry.ws_connected = true;
    seed_signed_risk(&mut raw, t0);

    let cid = "Z1B218_B206_E1500_CXL_BUY";
    let old_lot = ledger
        .create_open_buy(cid, "8801", 1500.0, 0.020, "B206")
        .unwrap();

    let engine = Mutex::new(raw);
    let venue = StubVenue::new("Z1B218");
    {
        let mut st = venue.inner.lock().unwrap();
        st.all_orders.insert(
            cid.into(),
            ExchangeOrder {
                order_id: "8801".into(),
                client_order_id: cid.into(),
                symbol: "ETHUSDC".into(),
                side: "BUY".into(),
                status: "CANCELED".into(),
                price: dec("1500.00"),
                orig_qty: dec("0.020"),
                executed_qty: Decimal::ZERO,
                avg_price: Decimal::ZERO,
                reduce_only: false,
            },
        );
        st.next_cancel_error = Some(ExchangeError::Api {
            status: 400,
            code: Some(-2011),
            msg: "Unknown order sent.".into(),
            path: "/papi/v1/um/order".into(),
        });
    }

    let bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1580.00"),
        ask: dec("1580.01"),
        event_time_ms: t0,
    };

    let res = execute_live_buy_tick(&engine, &venue, &bt, t0)
        .await
        .expect("-2011 on already-canceled BUY should proceed to place replacement");
    assert!(res.starts_with("PLACED:"), "got {res}");
    assert_eq!(ledger.get_lot(old_lot).unwrap().unwrap().status, "CANCELED");
    assert_eq!(
        ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap().len(),
        1
    );
    assert!(engine.lock().unwrap().active_error().is_empty());
}

#[tokio::test]
async fn release_2_7_cancel_2011_when_order_not_found_stays_red_until_reconciled() {
    let dir = tempdir().unwrap();
    let ledger =
        Arc::new(LedgerStore::open(dir.path().join("r27_2011_none.db"), "Z1B218").unwrap());
    let cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let mut raw = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    let t0 = 1_798_703_000_000i64;
    raw.telemetry.running = true;
    raw.telemetry.signal_value = -1; // wants to cancel
    raw.telemetry.ws_connected = true;
    seed_signed_risk(&mut raw, t0);

    let cid = "Z1B218_B206_E1500_MISS_BUY";
    let lot_id = ledger
        .create_open_buy(cid, "8899", 1500.0, 0.020, "B206")
        .unwrap();

    let engine = Mutex::new(raw);
    let venue = StubVenue::new("Z1B218");
    // Order is absent from venue.all_orders -> fetch_order_by_client_id returns Ok(None)
    venue.inner.lock().unwrap().next_cancel_error = Some(ExchangeError::Api {
        status: 400,
        code: Some(-2011),
        msg: "Unknown order sent.".into(),
        path: "/papi/v1/um/order".into(),
    });

    let bt = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: dec("1520.00"),
        ask: dec("1520.01"),
        event_time_ms: t0,
    };

    // Fail-closed: cannot silently hide unresolved -2011 when order isn't confirmed
    assert!(execute_live_buy_tick(&engine, &venue, &bt, t0)
        .await
        .is_err());
    assert_eq!(ledger.get_lot(lot_id).unwrap().unwrap().status, "OPEN_BUY");
    assert!(
        engine.lock().unwrap().active_error().contains("-2011"),
        "unresolved -2011 must stay visible in active_error"
    );

    // Once exchange status is confirmed CANCELED and reconcile runs -> auto-clears!
    venue.inner.lock().unwrap().all_orders.insert(
        cid.into(),
        ExchangeOrder {
            order_id: "8899".into(),
            client_order_id: cid.into(),
            symbol: "ETHUSDC".into(),
            side: "BUY".into(),
            status: "CANCELED".into(),
            price: dec("1500.00"),
            orig_qty: dec("0.020"),
            executed_qty: Decimal::ZERO,
            avg_price: Decimal::ZERO,
            reduce_only: false,
        },
    );
    reconcile_with_venue(&engine, &venue, t0 + 5_000)
        .await
        .unwrap();
    assert_eq!(ledger.get_lot(lot_id).unwrap().unwrap().status, "CANCELED");
    assert!(
        engine.lock().unwrap().active_error().is_empty(),
        "red error must clear automatically once reconcile confirms order CANCELED"
    );
}

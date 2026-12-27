use std::collections::HashMap;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use exchange_binance::{
    AccountSummary, AccountType, BinanceEndpoints, BookTicker, ExchangeError, ExchangeOrder,
    ExchangeResult, ExchangeVenue, MarketKind, OrderReceipt, OrderTradeUpdate, UserTrade,
    UserWsDemuxer, UserWsEvent,
};
use ledger_store::{LedgerStore, LotStatus};
use risk_gate::{ApprovedOrder, OrderSide, RiskRejection};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde_json::{json, Value};
use tempfile::tempdir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Notify;
use tower::ServiceExt;
use trading_core::{Bar, ProductType, SignalValue, SymbolFilters};
use z1_runtime::{
    build_router, handle_live_user_ws_event, reconcile_with_venue, resolve_slot_account_type,
    sol_b428_launch_preset, start_runtime_server, EngineDecision, ExecutionMode, RuntimeConfig,
    RuntimeLaunchConfig, Z1RuntimeEngine,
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

struct DualVenueStub {
    symbol: String,
    prefix: String,
    filters: SymbolFilters,
    inner: Mutex<DualVenueState>,
}

#[derive(Default)]
struct DualVenueState {
    next_oid: u64,
    open_orders: HashMap<String, ExchangeOrder>,
    all_orders: HashMap<String, ExchangeOrder>,
    trades: Vec<UserTrade>,
}

impl DualVenueStub {
    fn new(symbol: &str, prefix: &str, filters: SymbolFilters) -> Self {
        Self {
            symbol: symbol.into(),
            prefix: prefix.into(),
            filters,
            inner: Mutex::new(DualVenueState {
                next_oid: 20_000,
                ..DualVenueState::default()
            }),
        }
    }
}

#[async_trait]
impl ExchangeVenue for DualVenueStub {
    async fn fetch_symbol_filters(&self, _symbol: &str) -> ExchangeResult<SymbolFilters> {
        Ok(self.filters.clone())
    }
    async fn fetch_klines_1m(&self, _symbol: &str, _limit: usize) -> ExchangeResult<Vec<Bar>> {
        Ok(vec![])
    }
    async fn fetch_book_ticker(&self, symbol: &str) -> ExchangeResult<BookTicker> {
        let px = if self.filters.product_type.is_coin_m() {
            dec("60.000")
        } else {
            dec("1420.00")
        };
        Ok(BookTicker {
            symbol: symbol.into(),
            bid: px,
            ask: px + self.filters.tick_size,
            event_time_ms: 1_796_250_000_000,
        })
    }
    async fn fetch_mark_price(&self, _symbol: &str) -> ExchangeResult<Decimal> {
        Ok(if self.filters.product_type.is_coin_m() {
            dec("60.000")
        } else {
            dec("1420.00")
        })
    }
    async fn fetch_account_summary(&self, _symbol: &str) -> ExchangeResult<AccountSummary> {
        Ok(AccountSummary {
            account_type: "PORTFOLIO_MARGIN".into(),
            equity_usd: dec("3200.00"),
            wallet_balance_usd: dec("3200.00"),
            available_balance_usd: dec("2500.00"),
            uni_mmr: dec("9.50"),
            position_qty: dec("0"),
            unrealized_pnl_usd: dec("0"),
        })
    }
    async fn fetch_owned_open_orders(&self, _symbol: &str) -> ExchangeResult<Vec<ExchangeOrder>> {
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
        _symbol: &str,
        client_order_id: &str,
        _order_id: Option<&str>,
    ) -> ExchangeResult<Option<ExchangeOrder>> {
        if !client_order_id.starts_with(&self.prefix) {
            return Err(ExchangeError::PrefixOwnershipViolation {
                cid: client_order_id.into(),
                prefix: self.prefix.clone(),
            });
        }
        Ok(self
            .inner
            .lock()
            .unwrap()
            .all_orders
            .get(client_order_id)
            .cloned())
    }
    async fn fetch_user_trades(
        &self,
        _symbol: &str,
        _limit: usize,
    ) -> ExchangeResult<Vec<UserTrade>> {
        Ok(self.inner.lock().unwrap().trades.clone())
    }
    async fn submit_order(&self, approved: ApprovedOrder) -> ExchangeResult<OrderReceipt> {
        let ord = approved.order();
        if ord.symbol != self.symbol {
            return Err(ExchangeError::InvalidConfig(format!(
                "wrong venue symbol: expected {}, got {}",
                self.symbol, ord.symbol
            )));
        }
        let mut st = self.inner.lock().unwrap();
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
        if !client_order_id.starts_with(&self.prefix) {
            return Err(ExchangeError::PrefixOwnershipViolation {
                cid: client_order_id.into(),
                prefix: self.prefix.clone(),
            });
        }
        let mut st = self.inner.lock().unwrap();
        let removed = st.open_orders.remove(client_order_id);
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
async fn multi_engine_bootstrap_isolation_and_http_contract() {
    let eth_dir = tempdir().unwrap();
    let sol_dir = tempdir().unwrap();

    let mut srv = start_runtime_server(RuntimeLaunchConfig {
        mode: ExecutionMode::Shadow,
        account_type: AccountType::PortfolioMargin,
        host: "127.0.0.1".into(),
        port: 0,
        data_dir: eth_dir.path().to_path_buf(),
        symbol: "ETHUSDC".into(),
        canary_max_qty: "0.10".into(),
        offline: true,
        seed_from_db: None,
        live_mirror_sync_sec: 0,
        primary_config: None,
        extra_engines: vec![sol_b428_launch_preset(
            ExecutionMode::Shadow,
            AccountType::PortfolioMargin,
            sol_dir.path().to_path_buf(),
            true,
        )],
    })
    .await
    .unwrap();

    let state = Arc::clone(&srv.state);
    let csrf = state.csrf_token.clone();
    let app = build_router(Arc::clone(&state));

    // Seed 60 1m bars + 1 OPEN_BUY lot into SOL slot so we verify 30m candles and COIN-M $10 orderbook notional
    {
        let sol_slot = state.slot("sol_b428").expect("sol_b428 slot registered");
        let mut eng = sol_slot.engine.lock().unwrap();
        assert!(
            !eng.telemetry.running,
            "SOL B-428 MUST boot paused (running == false)"
        );
        let base_ts = 1_796_200_200_000i64;
        for i in 0..60 {
            let px = 60.0 + (i as f64) * 0.05;
            eng.on_closed_bar(&Bar {
                open_time_ms: base_ts + i * 60_000,
                open: px,
                high: px + 0.2,
                low: px - 0.2,
                close: px + 0.05,
                volume: 1000.0,
                close_time_ms: base_ts + i * 60_000 + 59_999,
            });
        }
        eng.ledger
            .create_open_buy(
                "Z1B428_B428_E61_1_BUY",
                "501",
                61.0,
                1.0,
                "tf30m:rsi_trend_21_50_50",
            )
            .unwrap();
    }

    // 1. GET / serves War Room HTML containing multi-engine switcher + 30M button
    let html_resp = app
        .clone()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(html_resp.status(), StatusCode::OK);
    let html = String::from_utf8(
        axum::body::to_bytes(html_resp.into_body(), 2 * 1024 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(html.contains("engineSwitcher"));
    assert!(html.contains("/api/engines"));
    assert!(html.contains("data-tf=\"30m\""));

    // 2. GET /api/engines lists both ETHUSDC (USD-M) and SOLUSD_PERP (COIN-M)
    let eng_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/engines")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(eng_resp.status(), StatusCode::OK);
    let eng_json: Value = serde_json::from_slice(
        &axum::body::to_bytes(eng_resp.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(eng_json["primary_engine_id"], json!("eth_z1"));
    let list = eng_json["engines"].as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0]["engine_id"], json!("eth_z1"));
    assert_eq!(list[0]["product_type"], json!("USD_M"));
    assert_eq!(list[0]["client_prefix"], json!("Z1B218"));
    assert_eq!(list[1]["engine_id"], json!("sol_b428"));
    assert_eq!(list[1]["symbol"], json!("SOLUSD_PERP"));
    assert_eq!(list[1]["product_type"], json!("COIN_M"));
    assert_eq!(list[1]["contract_size_usd"], json!(10.0));
    assert_eq!(list[1]["running"], json!(false));
    assert_eq!(list[1]["max_open_qty"], json!(30.0));
    assert_eq!(list[1]["client_prefix"], json!("Z1B428"));

    // 3. Omitted ?engine= defaults to primary eth_z1 for 100% backward compatibility
    let eth_state_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/state")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(eth_state_resp.status(), StatusCode::OK);
    let eth_state: Value = serde_json::from_slice(
        &axum::body::to_bytes(eth_state_resp.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(eth_state["engine_id"], json!("eth_z1"));
    assert_eq!(eth_state["product_type"], json!("USD_M"));
    assert_eq!(eth_state["qty_unit"], json!("ETH"));
    assert_eq!(eth_state["settlement_unit"], json!("USDC"));
    assert_eq!(eth_state["config"]["symbol"], json!("ETHUSDC"));
    assert_eq!(eth_state["engines"].as_array().unwrap().len(), 2);

    // 4. ?engine=sol_b428 returns isolated SOL COIN-M state with $600 base and net_fixed_1.5
    let sol_state_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/state?engine=sol_b428")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sol_state_resp.status(), StatusCode::OK);
    let sol_state: Value = serde_json::from_slice(
        &axum::body::to_bytes(sol_state_resp.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(sol_state["engine_id"], json!("sol_b428"));
    assert_eq!(sol_state["product_type"], json!("COIN_M"));
    assert_eq!(sol_state["contract_size_usd"], json!(10.0));
    assert_eq!(sol_state["qty_unit"], json!("CTS"));
    assert_eq!(sol_state["settlement_unit"], json!("SOL"));
    assert_eq!(sol_state["config"]["tp_spec"], json!("net_fixed_1.5"));
    assert_eq!(sol_state["analytics"]["capital_base_usd"], json!(600.0));
    assert_eq!(sol_state["telemetry"]["running"], json!(false));
    assert_eq!(sol_state["bot_realized_cf_coin"], json!(0.0));
    assert_eq!(sol_state["bot_unrealized_pnl_coin"], json!(0.0));

    // 5. Unknown ?engine=bogus MUST fail-closed with HTTP 404 (never silently fall back to ETH!)
    for bad_uri in [
        "/api/state?engine=bogus",
        "/api/candles?tf=30m&engine=bogus",
        "/api/orderbook?engine=bogus",
        "/api/health?engine=bogus",
    ] {
        let resp = app
            .clone()
            .oneshot(Request::builder().uri(bad_uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(
            resp.status(),
            StatusCode::NOT_FOUND,
            "expected 404 fail-closed on {bad_uri}"
        );
    }

    let bad_post = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/start?engine=bogus")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_post.status(), StatusCode::NOT_FOUND);

    // Conflicting query vs body engine selector -> 400 BAD_REQUEST
    let conflict = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/start?engine=sol_b428")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(r#"{"engine_id":"eth_z1"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(conflict.status(), StatusCode::BAD_REQUEST);

    // 6. Control isolation: Start + SoftKill + Capital on sol_b428 MUST NOT mutate eth_z1!
    let start_sol = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/start?engine=sol_b428")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(start_sol.status(), StatusCode::OK);
    let start_sol_json: Value = serde_json::from_slice(
        &axum::body::to_bytes(start_sol.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(start_sol_json["telemetry"]["running"], json!(true));

    let ks_sol = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/kill-switch")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(
                    r#"{"engine_id":"sol_b428","state":"SoftKillCarry","reason":"sol_isolation_test"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ks_sol.status(), StatusCode::OK);

    let cap_sol = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/capital?engine=sol_b428")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(
                    r#"{"amount_usdc":100,"mode":"add","note":"sol_topup"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cap_sol.status(), StatusCode::OK);

    // Verify eth_z1 remained 100% isolated (Normal kill switch, $750 capital, 0 lots)
    let eth_after_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/state?engine=eth_z1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let eth_after: Value = serde_json::from_slice(
        &axum::body::to_bytes(eth_after_resp.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(eth_after["rust_runtime"]["kill_switch"], json!("Normal"));
    assert_eq!(eth_after["analytics"]["capital_base_usd"], json!(750.0));
    assert_eq!(eth_after["lots"].as_array().unwrap().len(), 0);

    // Verify sol_b428 has SoftKillCarry + $700 capital + 1 lot
    let sol_after_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/state?engine=sol_b428")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let sol_after: Value = serde_json::from_slice(
        &axum::body::to_bytes(sol_after_resp.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        sol_after["rust_runtime"]["kill_switch"],
        json!("SoftKillCarry")
    );
    assert_eq!(sol_after["analytics"]["capital_base_usd"], json!(700.0));
    assert_eq!(sol_after["lots"].as_array().unwrap().len(), 1);

    // 7. Verify 30m candles + COIN-M orderbook notional ($10, NOT $61!)
    let c30_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/candles?tf=30m&engine=sol_b428")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(c30_resp.status(), StatusCode::OK);
    let c30: Value = serde_json::from_slice(
        &axum::body::to_bytes(c30_resp.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(c30["tf"], json!("30m"));
    assert_eq!(c30["symbol"], json!("SOLUSD_PERP"));
    assert!(c30["candles"].as_array().unwrap().len() >= 2);

    let ob_resp = app
        .oneshot(
            Request::builder()
                .uri("/api/orderbook?engine=sol_b428")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ob_resp.status(), StatusCode::OK);
    let ob: Value = serde_json::from_slice(
        &axum::body::to_bytes(ob_resp.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(ob["product_type"], json!("COIN_M"));
    let buys = ob["my_buy_orders"].as_array().unwrap();
    assert_eq!(buys.len(), 1);
    assert!(
        (buys[0]["notional_usd"].as_f64().unwrap() - 10.0).abs() < 1e-6,
        "COIN-M 1-contract notional must be $10.00, got {}",
        buys[0]["notional_usd"]
    );

    // Confirm separate SQLite files exist on disk
    assert!(eth_dir.path().join("state.db").exists());
    assert!(sol_dir.path().join("state.db").exists());

    srv.shutdown().await;
}

#[tokio::test]
async fn shared_papi_user_ws_demuxer_end_to_end_routes_isolated_fills_with_coinm_pnl() {
    let eth_dir = tempdir().unwrap();
    let sol_dir = tempdir().unwrap();

    let eth_ledger =
        Arc::new(LedgerStore::open(eth_dir.path().join("state.db"), "Z1B218").unwrap());
    let sol_ledger = Arc::new(
        LedgerStore::open_with_options(
            sol_dir.path().join("state.db"),
            "Z1B428",
            Some(10.0),
            600.0,
        )
        .unwrap(),
    );

    let eth_cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::default()
    };
    let sol_cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::sol_b428_coinm_default()
    };

    let eth_eng = Mutex::new(
        Z1RuntimeEngine::new(eth_cfg, ethusdc_filters(), Arc::clone(&eth_ledger)).unwrap(),
    );
    let sol_eng = Mutex::new(
        Z1RuntimeEngine::new(sol_cfg, solusd_perp_filters(), Arc::clone(&sol_ledger)).unwrap(),
    );
    let eth_venue = DualVenueStub::new("ETHUSDC", "Z1B218", ethusdc_filters());
    let sol_venue = DualVenueStub::new("SOLUSD_PERP", "Z1B428", solusd_perp_filters());

    // ONE shared PAPI UserWsDemuxer routing strictly by (symbol, client_prefix)
    let demux = UserWsDemuxer::new();
    let mut eth_rx = demux.subscribe("ETHUSDC", "Z1B218", 64).unwrap();
    let mut sol_rx = demux.subscribe("SOLUSD_PERP", "Z1B428", 64).unwrap();

    let now_ms = 1_796_250_000_000i64;

    // 1. Lifecycle Connected propagates to BOTH engines
    assert_eq!(demux.dispatch(UserWsEvent::Connected).await, 2);
    handle_live_user_ws_event(&eth_eng, &eth_venue, eth_rx.recv().await.unwrap(), now_ms)
        .await
        .unwrap();
    handle_live_user_ws_event(&sol_eng, &sol_venue, sol_rx.recv().await.unwrap(), now_ms)
        .await
        .unwrap();
    assert!(eth_eng.lock().unwrap().telemetry.user_ws_connected);
    assert!(sol_eng.lock().unwrap().telemetry.user_ws_connected);

    // 2. SOLUSD_PERP BUY fill routes ONLY to sol_b428, auto-submits COIN-M net_fixed_1.5 TP
    let buy_fee_sol = dec("0.000033");
    let sol_buy_fill = OrderTradeUpdate {
        symbol: "SOLUSD_PERP".into(),
        client_order_id: "Z1B428_B428_E60_1_BUY".into(),
        order_id: "CM-8801".into(),
        side: "BUY".into(),
        execution_type: "TRADE".into(),
        order_status: "FILLED".into(),
        last_filled_qty: dec("1"),
        cumulative_filled_qty: dec("1"),
        last_filled_price: dec("60.000"),
        avg_price: dec("60.000"),
        commission: buy_fee_sol,
        realized_profit: dec("0"),
        trade_id: "CM-T-1".into(),
        is_maker: true,
        event_time_ms: now_ms + 100,
    };
    assert_eq!(
        demux
            .dispatch(UserWsEvent::OrderTradeUpdate(Box::new(sol_buy_fill)))
            .await,
        1
    );
    assert!(
        eth_rx.try_recv().is_err(),
        "SOLUSD_PERP fill leaked into ETHUSDC subscriber!"
    );
    let sol_ev = sol_rx.try_recv().expect("SOL subscriber must receive fill");
    handle_live_user_ws_event(&sol_eng, &sol_venue, sol_ev, now_ms + 100)
        .await
        .unwrap();

    assert_eq!(
        eth_ledger.lot_count().unwrap(),
        0,
        "ETH ledger must remain completely untouched by SOL fill"
    );
    let sol_tps = sol_ledger.list_lots(Some(&[LotStatus::OpenTp])).unwrap();
    assert_eq!(sol_tps.len(), 1);
    let tp_lot = &sol_tps[0];
    assert!(tp_lot.client_sell_id.starts_with("Z1B428_B428_X"));
    // Verify net_fixed_1.5 COIN-M inverse TP formula:
    // cost = 10/60 = 0.1666667 SOL; denom = cost * (1 - 0.015) - 0.000033 = 0.16413367;
    // threshold = 10 * 1.0005 / 0.16413367 = 60.9564 -> rounded up to 0.001 tick = 60.957
    assert!(
        (tp_lot.tp_price - 60.957).abs() < 0.002,
        "expected COIN-M net_fixed_1.5 TP ~60.957, got {}",
        tp_lot.tp_price
    );
    // Verify seen_trades recorded exact $10 COIN-M notional (NOT $60!)
    let sol_trades = sol_ledger.list_matched_trades(10).unwrap();
    assert_eq!(sol_trades.len(), 1);
    assert!((sol_trades[0].quote_qty - 10.0).abs() < 1e-6);

    // 3. ETHUSDC BUY fill routes ONLY to eth_z1, never touches sol_b428
    let eth_buy_fill = OrderTradeUpdate {
        symbol: "ETHUSDC".into(),
        client_order_id: "Z1B218_B206_E1420_1_BUY".into(),
        order_id: "UM-9901".into(),
        side: "BUY".into(),
        execution_type: "TRADE".into(),
        order_status: "FILLED".into(),
        last_filled_qty: dec("0.015"),
        cumulative_filled_qty: dec("0.015"),
        last_filled_price: dec("1420.00"),
        avg_price: dec("1420.00"),
        commission: dec("0.0042"),
        realized_profit: dec("0"),
        trade_id: "UM-T-1".into(),
        is_maker: true,
        event_time_ms: now_ms + 200,
    };
    assert_eq!(
        demux
            .dispatch(UserWsEvent::OrderTradeUpdate(Box::new(eth_buy_fill)))
            .await,
        1
    );
    assert!(
        sol_rx.try_recv().is_err(),
        "ETHUSDC fill leaked into SOLUSD_PERP subscriber!"
    );
    let eth_ev = eth_rx.try_recv().expect("ETH subscriber must receive fill");
    handle_live_user_ws_event(&eth_eng, &eth_venue, eth_ev, now_ms + 200)
        .await
        .unwrap();
    assert_eq!(
        eth_ledger
            .list_lots(Some(&[LotStatus::OpenTp]))
            .unwrap()
            .len(),
        1
    );
    assert_eq!(sol_ledger.lot_count().unwrap(), 1);

    // 4. Foreign manual order is ignored by BOTH engines
    let manual_ord = OrderTradeUpdate {
        symbol: "SOLUSD_PERP".into(),
        client_order_id: "MANUAL_OWNER_TRADE_77".into(),
        order_id: "CM-MAN-77".into(),
        side: "BUY".into(),
        execution_type: "TRADE".into(),
        order_status: "FILLED".into(),
        last_filled_qty: dec("5"),
        cumulative_filled_qty: dec("5"),
        last_filled_price: dec("60.500"),
        avg_price: dec("60.500"),
        commission: dec("0.0001"),
        realized_profit: dec("0"),
        trade_id: "CM-MAN-T77".into(),
        is_maker: false,
        event_time_ms: now_ms + 250,
    };
    assert_eq!(
        demux
            .dispatch(UserWsEvent::OrderTradeUpdate(Box::new(manual_ord)))
            .await,
        0
    );
    assert_eq!(demux.ignored_events(), 1);

    // 5. SOLUSD_PERP TP fill closes lot #1 with exact COIN-M inverse SOL & USD PnL
    let sell_fee_sol = dec("0.000033");
    let tp_px_dec = Decimal::from_str(&format!("{:.3}", tp_lot.tp_price)).unwrap();
    let sol_tp_fill = OrderTradeUpdate {
        symbol: "SOLUSD_PERP".into(),
        client_order_id: tp_lot.client_sell_id.clone(),
        order_id: tp_lot.sell_order_id.clone(),
        side: "SELL".into(),
        execution_type: "TRADE".into(),
        order_status: "FILLED".into(),
        last_filled_qty: dec("1"),
        cumulative_filled_qty: dec("1"),
        last_filled_price: tp_px_dec,
        avg_price: tp_px_dec,
        commission: sell_fee_sol,
        realized_profit: dec("0.0026"),
        trade_id: "CM-T-2".into(),
        is_maker: true,
        event_time_ms: now_ms + 5_000,
    };
    assert_eq!(
        demux
            .dispatch(UserWsEvent::OrderTradeUpdate(Box::new(sol_tp_fill)))
            .await,
        1
    );
    let sol_tp_ev = sol_rx.try_recv().unwrap();
    handle_live_user_ws_event(&sol_eng, &sol_venue, sol_tp_ev, now_ms + 5_000)
        .await
        .unwrap();

    let expected_net_coin = 10.0 * (1.0 / 60.0 - 1.0 / tp_lot.tp_price)
        - buy_fee_sol.to_f64().unwrap()
        - sell_fee_sol.to_f64().unwrap();
    let expected_net_usd = expected_net_coin * tp_lot.tp_price;

    let sol_sum = sol_ledger.summary(tp_lot.tp_price).unwrap();
    assert_eq!(sol_sum.closed_trades, 1);
    assert!(
        (sol_sum.bot_realized_cf_coin - expected_net_coin).abs() < 1e-5,
        "expected coin CF {expected_net_coin:.6}, got {:.6}",
        sol_sum.bot_realized_cf_coin
    );
    assert!(
        (sol_sum.bot_realized_cashflow - expected_net_usd).abs() < 1e-3,
        "expected USD CF {expected_net_usd:.4}, got {:.4}",
        sol_sum.bot_realized_cashflow
    );
    assert_eq!(eth_ledger.summary(1420.0).unwrap().closed_trades, 0);

    // 6. ListenKeyExpired propagates to BOTH engines
    assert_eq!(demux.dispatch(UserWsEvent::ListenKeyExpired).await, 2);
    handle_live_user_ws_event(
        &eth_eng,
        &eth_venue,
        eth_rx.recv().await.unwrap(),
        now_ms + 6_000,
    )
    .await
    .unwrap();
    handle_live_user_ws_event(
        &sol_eng,
        &sol_venue,
        sol_rx.recv().await.unwrap(),
        now_ms + 6_000,
    )
    .await
    .unwrap();
    assert!(!eth_eng.lock().unwrap().telemetry.user_ws_connected);
    assert!(!sol_eng.lock().unwrap().telemetry.user_ws_connected);
}

#[test]
fn sol_b428_coinm_risk_gate_and_execution_invariants() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(
        LedgerStore::open_with_options(dir.path().join("sol.db"), "Z1B428", Some(10.0), 600.0)
            .unwrap(),
    );

    // Verify Canary cap clamps 30 contracts down to 5 contracts
    let canary_sol = RuntimeConfig {
        mode: ExecutionMode::Canary,
        ..RuntimeConfig::sol_b428_coinm_default()
    };
    assert_eq!(canary_sol.effective_max_open_qty(), dec("5"));
    assert_eq!(canary_sol.max_order_qty, Some(dec("1")));

    // Boot in Paper mode -> MUST start paused (running == false)
    let paper_cfg = RuntimeConfig {
        mode: ExecutionMode::Paper,
        ..RuntimeConfig::sol_b428_coinm_default()
    };
    let mut eng =
        Z1RuntimeEngine::new(paper_cfg, solusd_perp_filters(), Arc::clone(&ledger)).unwrap();
    assert!(
        !eng.telemetry.running,
        "SOL B-428 must boot paused even in Paper mode"
    );
    assert!((eng.telemetry.effective_tp_pct - 1.5).abs() < 1e-9);

    // Warm up 900 gently rising 1m bars (30 x 30m bars) -> RSI(21) > 50 -> ARMED (+1)
    let base_ts = 1_796_200_200_000i64;
    let mut last_sig = SignalValue::Neutral;
    for i in 0..900 {
        let wave = ((i as f64) * 0.13).sin() * 0.25;
        let px = 55.0 + (i as f64) * 0.012 + wave;
        last_sig = eng.on_closed_bar(&Bar {
            open_time_ms: base_ts + i * 60_000,
            open: px - 0.05,
            high: px + 0.15,
            low: px - 0.15,
            close: px,
            volume: 500.0,
            close_time_ms: base_ts + i * 60_000 + 59_999,
        });
    }
    assert_eq!(last_sig, SignalValue::Armed);
    assert!(
        (1.5..=4.0).contains(&eng.telemetry.spacing_pct),
        "asym_vol_45_2.4_5.0_1.5_4.0 spacing must stay in [1.5, 4.0], got {}",
        eng.telemetry.spacing_pct
    );
    assert!(
        (eng.telemetry.effective_tp_pct - 1.5).abs() < 1e-9,
        "net_fixed_1.5 must lock effective_tp_pct to 1.5%, got {}",
        eng.telemetry.effective_tp_pct
    );

    // Manually engage engine and run full Paper BUY -> TP cycle
    eng.telemetry.running = true;
    let t1 = base_ts + 900 * 60_000;
    let d1 = eng.on_book_ticker(
        &BookTicker {
            symbol: "SOLUSD_PERP".into(),
            bid: dec("65.800"),
            ask: dec("65.805"),
            event_time_ms: t1,
        },
        t1,
    );
    match d1 {
        EngineDecision::SubmitApprovedOrder(ord) => {
            assert_eq!(ord.order().qty, dec("1"));
            assert!(ord.order().client_order_id.starts_with("Z1B428_B428_"));
        }
        other => panic!("expected SubmitApprovedOrder(1 contract), got {other:?}"),
    }

    // Fill passive Paper BUY -> auto-posts OPEN_TP
    let t2 = t1 + 1_000;
    let _ = eng.on_book_ticker(
        &BookTicker {
            symbol: "SOLUSD_PERP".into(),
            bid: dec("65.790"),
            ask: dec("65.795"),
            event_time_ms: t2,
        },
        t2,
    );
    let open_tps = ledger.list_lots(Some(&[LotStatus::OpenTp])).unwrap();
    assert_eq!(open_tps.len(), 1);
    let tp_px = open_tps[0].tp_price;
    assert!(
        tp_px > 66.80 && tp_px < 67.20,
        "unexpected COIN-M 1.5% TP: {tp_px}"
    );

    // Fill passive Paper TP -> closes lot with exact COIN-M positive SOL & USD cashflow
    let t3 = t2 + 2_000;
    let exit_bid = Decimal::from_str(&format!("{:.3}", tp_px + 0.050)).unwrap();
    let _ = eng.on_book_ticker(
        &BookTicker {
            symbol: "SOLUSD_PERP".into(),
            bid: exit_bid,
            ask: exit_bid + dec("0.005"),
            event_time_ms: t3,
        },
        t3,
    );
    let sum = ledger.summary(tp_px).unwrap();
    assert_eq!(sum.closed_trades, 1);
    assert!(sum.bot_realized_cf_coin > 0.0);
    assert!(sum.bot_realized_cashflow > 0.10 && sum.bot_realized_cashflow < 0.25);

    // Clear any resting Paper OPEN_BUY placed on the TP-fill tick before testing exact Shadow boundaries
    for ob in ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap() {
        ledger.mark_buy_canceled(ob.lot_id).unwrap();
    }

    // Switch to Shadow evaluation to assert exact RiskRejection codes directly
    eng.config.mode = ExecutionMode::Shadow;

    // 1. Zone Low ($28) hard stop: price $27.50 MUST be rejected with OutsideZone
    let t4 = t3 + 1_000;
    let below_zone = eng.on_book_ticker(
        &BookTicker {
            symbol: "SOLUSD_PERP".into(),
            bid: dec("27.500"),
            ask: dec("27.505"),
            event_time_ms: t4,
        },
        t4,
    );
    assert!(
        matches!(
            below_zone,
            EngineDecision::RejectedByRiskGate(RiskRejection::OutsideZone { .. })
        ),
        "expected OutsideZone below $28, got {below_zone:?}"
    );

    // 2. Cap 30 ceiling: seed 30 holding contracts @ $60 -> 1x buying budget used =
    //    30 * $10 = $300 <= $600 (passes buying budget!), so ExposureCapExceeded (31 > 30) triggers!
    for idx in 1..=30 {
        let lid = ledger
            .create_open_buy(
                &format!("Z1B428_CAP_{idx}"),
                &format!("C{idx}"),
                60.0,
                1.0,
                "B428",
            )
            .unwrap();
        ledger.mark_buy_filled(lid, 1.0, 60.0, 0.0).unwrap();
    }
    let t5 = t4 + 1_000;
    let at_cap = eng.on_book_ticker(
        &BookTicker {
            symbol: "SOLUSD_PERP".into(),
            bid: dec("64.000"),
            ask: dec("64.005"),
            event_time_ms: t5,
        },
        t5,
    );
    assert!(
        matches!(
            at_cap,
            EngineDecision::RejectedByRiskGate(RiskRejection::ExposureCapExceeded {
                projected,
                max_open_qty
            }) if projected == dec("31") && max_open_qty == dec("30")
        ),
        "expected ExposureCapExceeded(31 > 30), got {at_cap:?}"
    );

    // 3. 1x Buying Budget ($600) COIN-M bound: raise cap to 70 and add 30 contracts ($300)
    //    -> total 60 contracts * $10 = $600; next 1 contract projects $610 > $600 budget!
    eng.config.max_open_qty = dec("70");
    for idx in 31..=60 {
        let lid = ledger
            .create_open_buy(
                &format!("Z1B428_LMAX_{idx}"),
                &format!("L{idx}"),
                115.0,
                1.0,
                "B428",
            )
            .unwrap();
        ledger.mark_buy_filled(lid, 1.0, 115.0, 0.0).unwrap();
    }
    let t6 = t5 + 1_000;
    let over_lmax = eng.on_book_ticker(
        &BookTicker {
            symbol: "SOLUSD_PERP".into(),
            bid: dec("68.000"),
            ask: dec("68.005"),
            event_time_ms: t6,
        },
        t6,
    );
    assert!(
        matches!(
            over_lmax,
            EngineDecision::RejectedByRiskGate(RiskRejection::WorstCaseLossExceeded { .. })
        ),
        "expected WorstCaseLossExceeded above $600 1x buying budget, got {over_lmax:?}"
    );
}

#[tokio::test]
async fn coinm_reconcile_computes_vwap_price_not_contract_size() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(
        LedgerStore::open_with_options(dir.path().join("sol_rec.db"), "Z1B428", Some(10.0), 600.0)
            .unwrap(),
    );
    let sol_cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::sol_b428_coinm_default()
    };
    let engine = Mutex::new(
        Z1RuntimeEngine::new(sol_cfg, solusd_perp_filters(), Arc::clone(&ledger)).unwrap(),
    );
    let lot_id = ledger
        .create_open_buy(
            "Z1B428_B428_E86p5_1_BUY",
            "CM-5001",
            86.50,
            1.0,
            "tf30m:rsi_trend_21_50_50",
        )
        .unwrap();

    let venue = DualVenueStub::new("SOLUSD_PERP", "Z1B428", solusd_perp_filters());
    {
        let mut st = venue.inner.lock().unwrap();
        // Order history reports avg_price == 0 so dispatcher MUST fall back to userTrades VWAP.
        st.all_orders.insert(
            "Z1B428_B428_E86p5_1_BUY".into(),
            ExchangeOrder {
                order_id: "CM-5001".into(),
                client_order_id: "Z1B428_B428_E86p5_1_BUY".into(),
                symbol: "SOLUSD_PERP".into(),
                side: "BUY".into(),
                status: "FILLED".into(),
                price: dec("86.500"),
                orig_qty: dec("1"),
                executed_qty: dec("1"),
                avg_price: dec("0"),
                reduce_only: false,
            },
        );
        st.trades.push(UserTrade {
            trade_id: "CM-REC-T1".into(),
            order_id: "CM-5001".into(),
            symbol: "SOLUSD_PERP".into(),
            side: "BUY".into(),
            qty: dec("1"),
            price: dec("86.500"),
            quote_qty: dec("10"), // COIN-M $10 notional per contract!
            base_qty: Some(dec("0.11560694")),
            commission: dec("0.00002312"),
            realized_pnl: dec("0"),
            is_maker: true,
            time_ms: 1_796_250_100_000,
        });
    }

    let rep = reconcile_with_venue(&engine, &venue, 1_796_250_200_000)
        .await
        .unwrap();
    assert_eq!(rep.recovered_fills, 1);

    let lot = ledger.get_lot(lot_id).unwrap().unwrap();
    assert_eq!(lot.status, "HOLDING");
    assert!(
        (lot.avg_entry_price - 86.50).abs() < 1e-6,
        "COIN-M reconcile MUST compute VWAP $86.50 (NOT quote_qty/qty = $10!), got {}",
        lot.avg_entry_price
    );
}

async fn spawn_local_papi_http_mock(
    fail_cm: Arc<AtomicBool>,
    delete_lk_delay_ms: u64,
    delete_lk_started: Arc<Notify>,
) -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://{addr}");

    let handle = tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let fail_cm = Arc::clone(&fail_cm);
            let delete_lk_started = Arc::clone(&delete_lk_started);
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                if n == 0 {
                    return;
                }
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let mut parts = first_line.split_whitespace();
                let method = parts.next().unwrap_or("GET");
                let raw_path = parts.next().unwrap_or("/");
                let path = raw_path.split('?').next().unwrap_or("/");

                let (status, body) = if (path.starts_with("/dapi/")
                    || path.starts_with("/papi/v1/cm/"))
                    && fail_cm.load(Ordering::SeqCst)
                {
                    (
                        "400 Bad Request",
                        r#"{"code":-2015,"msg":"CM permission disabled on API key"}"#.to_string(),
                    )
                } else if path == "/fapi/v1/time" || path == "/dapi/v1/time" {
                    ("200 OK", r#"{"serverTime":1796250000000}"#.to_string())
                } else if path == "/fapi/v1/exchangeInfo" {
                    (
                        "200 OK",
                        r#"{"symbols":[{"symbol":"ETHUSDC","quoteAsset":"USDC","filters":[{"filterType":"PRICE_FILTER","tickSize":"0.01"},{"filterType":"LOT_SIZE","stepSize":"0.001","minQty":"0.001"},{"filterType":"MIN_NOTIONAL","notional":"20"},{"filterType":"PERCENT_PRICE","multiplierUp":"1.05","multiplierDown":"0.95"}]}]}"#.to_string(),
                    )
                } else if path == "/dapi/v1/exchangeInfo" {
                    (
                        "200 OK",
                        r#"{"symbols":[{"symbol":"SOLUSD_PERP","quoteAsset":"USD","contractSize":10,"filters":[{"filterType":"PRICE_FILTER","tickSize":"0.001"},{"filterType":"LOT_SIZE","stepSize":"1","minQty":"1"},{"filterType":"PERCENT_PRICE","multiplierUp":"1.05","multiplierDown":"0.95"}]}]}"#.to_string(),
                    )
                } else if path == "/papi/v1/account" {
                    (
                        "200 OK",
                        r#"{"accountEquity":"3200.00","actualEquity":"3200.00","virtualMaxWithdrawAmount":"2400.00","uniMMR":"9.50"}"#.to_string(),
                    )
                } else if path == "/papi/v1/um/account" {
                    (
                        "200 OK",
                        r#"{"positions":[{"symbol":"ETHUSDC","positionAmt":"0","unrealizedProfit":"0"}]}"#.to_string(),
                    )
                } else if path == "/papi/v1/cm/positionRisk" {
                    (
                        "200 OK",
                        r#"[{"symbol":"SOLUSD_PERP","positionAmt":"0","markPrice":"60.000","unRealizedProfit":"0"}]"#.to_string(),
                    )
                } else if path.ends_with("/openOrders") || path.ends_with("/userTrades") {
                    ("200 OK", "[]".to_string())
                } else if path == "/papi/v1/listenKey" && method == "POST" {
                    ("200 OK", r#"{"listenKey":"mock_lk_papi_1"}"#.to_string())
                } else if path == "/papi/v1/listenKey" && method == "DELETE" {
                    delete_lk_started.notify_waiters();
                    if delete_lk_delay_ms > 0 {
                        tokio::time::sleep(Duration::from_millis(delete_lk_delay_ms)).await;
                    }
                    ("200 OK", "{}".to_string())
                } else {
                    (
                        "404 Not Found",
                        r#"{"error":"unexpected path"}"#.to_string(),
                    )
                };

                let resp = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.shutdown().await;
            });
        }
    });
    (base_url, handle)
}

#[tokio::test]
async fn b1_testnet_never_routes_sol_b428_to_mainnet_dapi() {
    assert_eq!(
        resolve_slot_account_type(MarketKind::CoinM, AccountType::Testnet),
        AccountType::Testnet,
        "Testnet COIN-M MUST stay AccountType::Testnet (never StandardCoinM mainnet dapi!)"
    );
    assert_eq!(
        resolve_slot_account_type(MarketKind::CoinM, AccountType::PortfolioMargin),
        AccountType::PortfolioMarginCoinM
    );

    let eth_dir = tempdir().unwrap();
    let sol_dir = tempdir().unwrap();
    let mut srv = start_runtime_server(RuntimeLaunchConfig {
        mode: ExecutionMode::Shadow,
        account_type: AccountType::Testnet,
        host: "127.0.0.1".into(),
        port: 0,
        data_dir: eth_dir.path().to_path_buf(),
        symbol: "ETHUSDC".into(),
        canary_max_qty: "0.10".into(),
        offline: true,
        seed_from_db: None,
        live_mirror_sync_sec: 0,
        primary_config: None,
        extra_engines: vec![sol_b428_launch_preset(
            ExecutionMode::Shadow,
            AccountType::Testnet,
            sol_dir.path().to_path_buf(),
            false, // even with offline=false, Testnet COIN-M MUST fail closed offline and NEVER touch dapi.binance.com
        )],
    })
    .await
    .unwrap();

    let state = Arc::clone(&srv.state);
    let sol_slot = state.slot("sol_b428").expect("sol_b428 slot exists");
    {
        let eng = sol_slot.engine.lock().unwrap();
        assert!(!eng.telemetry.running);
        assert!(
            eng.telemetry.last_error.contains("fail-closed")
                || eng.telemetry.last_error.contains("unsupported"),
            "expected explicit Testnet COIN-M fail-closed message, got: {}",
            eng.telemetry.last_error
        );
    }

    // Attempting POST /api/login?engine=sol_b428 on TESTNET must fail closed with 400 BAD_REQUEST
    let app = build_router(Arc::clone(&state));
    let csrf = state.csrf_token.clone();
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/login?engine=sol_b428")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(
                    r#"{"api_key":"test_key_123456","api_secret":"test_sec_123456","account_type":"TESTNET"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    assert!(sol_slot.signed_client.lock().unwrap().is_none());

    srv.shutdown().await;
}

#[tokio::test]
async fn b2_login_isolates_secondary_cm_failure_and_never_mutates_on_preflight_error() {
    let fail_cm = Arc::new(AtomicBool::new(true));
    let notify = Arc::new(Notify::new());
    let (mock_base, mock_handle) =
        spawn_local_papi_http_mock(Arc::clone(&fail_cm), 0, Arc::clone(&notify)).await;
    let mock_ws = mock_base.replace("http://", "ws://");

    let eth_dir = tempdir().unwrap();
    let sol_dir = tempdir().unwrap();
    let mut srv = start_runtime_server(RuntimeLaunchConfig {
        mode: ExecutionMode::Live,
        account_type: AccountType::PortfolioMargin,
        host: "127.0.0.1".into(),
        port: 0,
        data_dir: eth_dir.path().to_path_buf(),
        symbol: "ETHUSDC".into(),
        canary_max_qty: "0.10".into(),
        offline: true,
        seed_from_db: None,
        live_mirror_sync_sec: 0,
        primary_config: None,
        extra_engines: vec![sol_b428_launch_preset(
            ExecutionMode::Live,
            AccountType::PortfolioMargin,
            sol_dir.path().to_path_buf(),
            true,
        )],
    })
    .await
    .unwrap();

    let state = Arc::clone(&srv.state);
    let eth_slot = state.slot("eth_z1").unwrap();
    let sol_slot = state.slot("sol_b428").unwrap();
    eth_slot.set_custom_endpoints(Some(BinanceEndpoints {
        market_rest_base: mock_base.clone(),
        trade_rest_base: mock_base.clone(),
        public_ws_base: mock_ws.clone(),
        market_ws_base: mock_ws.clone(),
        user_ws_base: format!("{mock_ws}/pm/ws"),
        order_prefix_path: "/papi/v1/um".into(),
        market_api_prefix: "/fapi/v1".into(),
        market_kind: MarketKind::UsdM,
    }));
    sol_slot.set_custom_endpoints(Some(BinanceEndpoints {
        market_rest_base: mock_base.clone(),
        trade_rest_base: mock_base.clone(),
        public_ws_base: mock_ws.clone(),
        market_ws_base: mock_ws.clone(),
        user_ws_base: format!("{mock_ws}/pm/ws"),
        order_prefix_path: "/papi/v1/cm".into(),
        market_api_prefix: "/dapi/v1".into(),
        market_kind: MarketKind::CoinM,
    }));

    let app = build_router(Arc::clone(&state));
    let csrf = state.csrf_token.clone();

    let orig_eth_zone_low = eth_slot.engine.lock().unwrap().config.zone_low;
    assert_eq!(orig_eth_zone_low, dec("1000"));

    // 1. Invalid zone_low >= zone_high -> 400 with ZERO mutation to config or capital
    let bad_zone = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/login?engine=eth_z1")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(
                    r#"{"api_key":"k12345678","api_secret":"s12345678","account_type":"PORTFOLIO_MARGIN","zone_low":2500.0,"zone_high":2000.0,"initial_capital_usdc":9999.0}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_zone.status(), StatusCode::BAD_REQUEST);
    {
        let eng = eth_slot.engine.lock().unwrap();
        assert_eq!(eng.config.zone_low, orig_eth_zone_low);
        assert!((eng.ledger.get_capital_base_usdc().unwrap() - 750.0).abs() < 1e-6);
    }

    // 2. Target slot (sol_b428) fails CM preflight -> 400 AND ZERO mutation to sol_b428 config/capital!
    let target_fail = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/login?engine=sol_b428")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(
                    r#"{"api_key":"k12345678","api_secret":"s12345678","account_type":"PORTFOLIO_MARGIN","zone_low":33.0,"zone_high":110.0,"initial_capital_usdc":1234.0}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(target_fail.status(), StatusCode::BAD_REQUEST);
    {
        let eng = sol_slot.engine.lock().unwrap();
        assert_eq!(
            eng.config.zone_low,
            dec("28"),
            "failed preflight MUST NOT mutate target config!"
        );
        assert!(
            (eng.ledger.get_capital_base_usdc().unwrap() - 600.0).abs() < 1e-6,
            "failed preflight MUST NOT mutate SQLite capital!"
        );
    }

    // 3. Target slot (eth_z1) succeeds while secondary sol_b428 fails CM preflight:
    //    eth_z1 MUST log in cleanly (200 OK), while sol_b428 error is strictly isolated!
    let partial_ok = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/login?engine=eth_z1")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(
                    r#"{"api_key":"k12345678","api_secret":"s12345678","account_type":"PORTFOLIO_MARGIN"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(partial_ok.status(), StatusCode::OK);
    let body_json: Value = serde_json::from_slice(
        &axum::body::to_bytes(partial_ok.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert!(eth_slot.signed_client.lock().unwrap().is_some());
    assert!(state.signed_client.lock().unwrap().is_some());
    assert!(
        sol_slot.signed_client.lock().unwrap().is_none(),
        "failed secondary sol_b428 must stay logged out"
    );
    {
        let sol_eng = sol_slot.engine.lock().unwrap();
        assert!(!sol_eng.telemetry.running);
        assert!(
            sol_eng.telemetry.last_error.contains("Secondary login"),
            "expected isolated error on sol_b428, got: {}",
            sol_eng.telemetry.last_error
        );
    }
    let results = body_json["login_results"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0]["engine_id"], json!("eth_z1"));
    assert_eq!(results[0]["status"], json!("OK"));
    assert_eq!(results[1]["engine_id"], json!("sol_b428"));
    assert_eq!(results[1]["status"], json!("ERROR"));

    srv.shutdown().await;
    mock_handle.abort();
}

#[tokio::test]
async fn b3_logout_stops_engines_and_revokes_clients_before_close_listen_key_completes() {
    let fail_cm = Arc::new(AtomicBool::new(false));
    let delete_started = Arc::new(Notify::new());
    let (mock_base, mock_handle) =
        spawn_local_papi_http_mock(Arc::clone(&fail_cm), 350, Arc::clone(&delete_started)).await;
    let mock_ws = mock_base.replace("http://", "ws://");

    let eth_dir = tempdir().unwrap();
    let sol_dir = tempdir().unwrap();
    let mut srv = start_runtime_server(RuntimeLaunchConfig {
        mode: ExecutionMode::Live,
        account_type: AccountType::PortfolioMargin,
        host: "127.0.0.1".into(),
        port: 0,
        data_dir: eth_dir.path().to_path_buf(),
        symbol: "ETHUSDC".into(),
        canary_max_qty: "0.10".into(),
        offline: true,
        seed_from_db: None,
        live_mirror_sync_sec: 0,
        primary_config: None,
        extra_engines: vec![sol_b428_launch_preset(
            ExecutionMode::Live,
            AccountType::PortfolioMargin,
            sol_dir.path().to_path_buf(),
            true,
        )],
    })
    .await
    .unwrap();

    let state = Arc::clone(&srv.state);
    let eth_slot = state.slot("eth_z1").unwrap();
    let sol_slot = state.slot("sol_b428").unwrap();
    for (slot, order_pfx, mkt_pfx, mk) in [
        (&eth_slot, "/papi/v1/um", "/fapi/v1", MarketKind::UsdM),
        (&sol_slot, "/papi/v1/cm", "/dapi/v1", MarketKind::CoinM),
    ] {
        slot.set_custom_endpoints(Some(BinanceEndpoints {
            market_rest_base: mock_base.clone(),
            trade_rest_base: mock_base.clone(),
            public_ws_base: mock_ws.clone(),
            market_ws_base: mock_ws.clone(),
            user_ws_base: format!("{mock_ws}/pm/ws"),
            order_prefix_path: order_pfx.into(),
            market_api_prefix: mkt_pfx.into(),
            market_kind: mk,
        }));
    }

    let app = build_router(Arc::clone(&state));
    let csrf = state.csrf_token.clone();

    // Login both engines and start both
    let login_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/login?engine=eth_z1")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(
                    r#"{"api_key":"k12345678","api_secret":"s12345678","account_type":"PORTFOLIO_MARGIN"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(login_resp.status(), StatusCode::OK);
    eth_slot.engine.lock().unwrap().telemetry.running = true;
    sol_slot.engine.lock().unwrap().telemetry.running = true;
    assert!(eth_slot.signed_client.lock().unwrap().is_some());
    assert!(sol_slot.signed_client.lock().unwrap().is_some());

    // Fire POST /api/logout in background; inspect state WHILE DELETE /papi/v1/listenKey is IN-FLIGHT!
    let notified = delete_started.notified();
    let logout_app = app.clone();
    let logout_csrf = csrf.clone();
    let logout_task = tokio::spawn(async move {
        logout_app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/logout?engine=eth_z1")
                    .header("host", "127.0.0.1:8789")
                    .header("origin", "http://127.0.0.1:8789")
                    .header("x-z1-csrf", &logout_csrf)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap()
    });

    tokio::time::timeout(Duration::from_secs(3), notified)
        .await
        .expect("DELETE /papi/v1/listenKey must have started");

    // CRITICAL B3 ASSERTION: WHILE close_listen_key().await is still blocked on network I/O,
    // ALL engines MUST already be stopped AND ALL signed_clients MUST already be None!
    assert!(
        !eth_slot.engine.lock().unwrap().telemetry.running,
        "eth_z1 must be stopped BEFORE close_listen_key completes"
    );
    assert!(
        !sol_slot.engine.lock().unwrap().telemetry.running,
        "sol_b428 must be stopped BEFORE close_listen_key completes"
    );
    assert!(
        eth_slot.signed_client.lock().unwrap().is_none(),
        "eth_z1 signed_client must be revoked BEFORE close_listen_key completes"
    );
    assert!(
        sol_slot.signed_client.lock().unwrap().is_none(),
        "sol_b428 signed_client must be revoked BEFORE close_listen_key completes"
    );
    assert!(
        state.signed_client.lock().unwrap().is_none(),
        "primary state.signed_client must be revoked BEFORE close_listen_key completes"
    );

    let logout_resp = logout_task.await.unwrap();
    assert_eq!(logout_resp.status(), StatusCode::OK);

    srv.shutdown().await;
    mock_handle.abort();
}

#[tokio::test]
async fn b5_tp_exits_bypass_max_order_qty_log_rejections_and_post_sizing_caps_base_qty() {
    let dir = tempdir().unwrap();
    let ledger = Arc::new(
        LedgerStore::open_with_options(dir.path().join("sol_b5.db"), "Z1B428", Some(10.0), 600.0)
            .unwrap(),
    );
    let sol_cfg = RuntimeConfig {
        mode: ExecutionMode::Live,
        ..RuntimeConfig::sol_b428_coinm_default()
    };
    assert_eq!(sol_cfg.max_order_qty, Some(dec("1")));
    let mut eng =
        Z1RuntimeEngine::new(sol_cfg, solusd_perp_filters(), Arc::clone(&ledger)).unwrap();

    // Seed a HOLDING lot with qty=3 contracts (> max_order_qty=1!)
    let lot_id = ledger
        .create_open_buy("Z1B428_B428_BIG3_BUY", "CM-777", 60.0, 3.0, "B428")
        .unwrap();
    ledger.mark_buy_filled(lot_id, 3.0, 60.0, 0.0001).unwrap();

    // 1. With valid timestamp, reduce_only TP of 3 contracts MUST be approved (not blocked by max_order_qty=1!)
    let planned = eng.plan_holding_tp_orders(1_796_250_000_000);
    assert_eq!(planned.len(), 1);
    assert_eq!(planned[0].0, lot_id);
    assert_eq!(planned[0].1.order().qty, dec("3"));
    assert!(planned[0].1.order().reduce_only);

    // 2. When RiskGate DOES reject a TP (e.g. now_ms=0 triggers StaleMarketFeed),
    //    plan_holding_tp_orders MUST record/log the rejection instead of silently dropping it!
    let before_rejs = eng.telemetry.risk_rejections_count;
    let rejected = eng.plan_holding_tp_orders(0);
    assert!(rejected.is_empty());
    assert_eq!(eng.telemetry.risk_rejections_count, before_rejs + 1);
    assert!(
        eng.telemetry.last_error.contains("rejected by RiskGate"),
        "expected TP rejection recorded in last_error, got: {}",
        eng.telemetry.last_error
    );
    let events = ledger.recent_events(10).unwrap();
    assert!(
        events.iter().any(|e| e.code == "TP_RISK_REJECTED"),
        "expected TP_RISK_REJECTED event in SQLite ledger"
    );

    // 3. POST /api/sizing?engine=sol_b428 rejects base_order_qty > max_order_qty (1) with 400 BAD_REQUEST
    let eth_dir = tempdir().unwrap();
    let sol_srv_dir = tempdir().unwrap();
    let mut srv = start_runtime_server(RuntimeLaunchConfig {
        mode: ExecutionMode::Shadow,
        account_type: AccountType::PortfolioMargin,
        host: "127.0.0.1".into(),
        port: 0,
        data_dir: eth_dir.path().to_path_buf(),
        symbol: "ETHUSDC".into(),
        canary_max_qty: "0.10".into(),
        offline: true,
        seed_from_db: None,
        live_mirror_sync_sec: 0,
        primary_config: None,
        extra_engines: vec![sol_b428_launch_preset(
            ExecutionMode::Shadow,
            AccountType::PortfolioMargin,
            sol_srv_dir.path().to_path_buf(),
            true,
        )],
    })
    .await
    .unwrap();

    let state = Arc::clone(&srv.state);
    let csrf = state.csrf_token.clone();
    let app = build_router(Arc::clone(&state));

    let bad_sizing = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sizing?engine=sol_b428")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(r#"{"base_order_qty":2,"max_open_qty":30}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_sizing.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        state
            .slot("sol_b428")
            .unwrap()
            .engine
            .lock()
            .unwrap()
            .config
            .base_order_qty,
        dec("1"),
        "rejected sizing update must not mutate base_order_qty"
    );

    let ok_sizing = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sizing?engine=sol_b428")
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &csrf)
                .body(Body::from(r#"{"base_order_qty":1,"max_open_qty":20}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok_sizing.status(), StatusCode::OK);
    assert_eq!(
        state
            .slot("sol_b428")
            .unwrap()
            .engine
            .lock()
            .unwrap()
            .config
            .max_open_qty,
        dec("20")
    );

    srv.shutdown().await;
}

#[tokio::test]
async fn one_mock_login_can_start_a_second_eth_bot_while_the_first_keeps_running() {
    let (http, mock) =
        spawn_local_papi_http_mock(Arc::new(AtomicBool::new(false)), 0, Arc::new(Notify::new()))
            .await;
    let ws = http.replace("http://", "ws://");
    let dir = tempdir().unwrap();
    let mut launch = RuntimeLaunchConfig {
        mode: ExecutionMode::Live,
        account_type: AccountType::PortfolioMargin,
        data_dir: dir.path().to_owned(),
        offline: true,
        live_mirror_sync_sec: 0,
        port: 0,
        ..RuntimeLaunchConfig::default()
    };
    let spare = z1_runtime::eth_bot_launch_preset(2, &launch).unwrap();
    launch.extra_engines.push(spare);
    let mut srv = start_runtime_server(launch).await.unwrap();
    let state = Arc::clone(&srv.state);
    let primary = state.slot("eth_z1").unwrap();
    let second = state.slot("eth_02").unwrap();
    for slot in [&primary, &second] {
        slot.set_custom_endpoints(Some(BinanceEndpoints {
            market_rest_base: http.clone(),
            trade_rest_base: http.clone(),
            public_ws_base: ws.clone(),
            market_ws_base: ws.clone(),
            user_ws_base: format!("{ws}/pm/ws"),
            order_prefix_path: "/papi/v1/um".into(),
            market_api_prefix: "/fapi/v1".into(),
            market_kind: MarketKind::UsdM,
        }));
    }
    let app = build_router(Arc::clone(&state));
    let post = |uri: &'static str, body: Value| {
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header("host", "127.0.0.1:8789")
            .header("origin", "http://127.0.0.1:8789")
            .header("x-z1-csrf", &state.csrf_token)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let router = app.clone();
        async move {
            let response = router.oneshot(req).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK, "{uri}");
        }
    };
    post(
        "/api/login",
        json!({"engine_id":"eth_z1","api_key":"mock_key","api_secret":"mock_secret"}),
    )
    .await;
    post("/api/start", json!({"engine_id":"eth_z1"})).await;
    let signed = primary.signed_client.lock().unwrap().clone().unwrap();
    assert!(primary.engine.lock().unwrap().telemetry.running);
    assert!(!second.engine.lock().unwrap().is_configured());
    post(
        "/api/eth-bots",
        json!({"engine_id":"eth_02","model":"B280","max_open_qty":0.18,"initial_capital_usdc":150}),
    )
    .await;
    assert!(primary.engine.lock().unwrap().telemetry.running);
    assert!(!second.engine.lock().unwrap().telemetry.running);
    post("/api/start", json!({"engine_id":"eth_02"})).await;
    assert!(Arc::ptr_eq(
        &signed,
        primary.signed_client.lock().unwrap().as_ref().unwrap()
    ));
    assert!(second.signed_client.lock().unwrap().is_some());
    for slot in [&primary, &second] {
        let engine = slot.engine.lock().unwrap();
        assert!(engine.telemetry.running);
        assert_eq!(engine.ledger.lot_count().unwrap(), 0);
    }
    post("/api/logout", json!({"engine_id":"eth_z1"})).await;
    srv.shutdown().await;
    mock.abort();
}

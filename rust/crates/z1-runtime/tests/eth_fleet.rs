//! Multi-ETH integration tests use in-process HTTP, temporary ledgers and synthetic ticks only.
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use exchange_binance::{BinanceEndpoints, BookTicker, PortfolioRiskSnapshot};
use ledger_store::LotStatus;
use rust_decimal::Decimal;
use serde_json::{json, Value};
use tempfile::tempdir;
use tower::ServiceExt;
use trading_core::Bar;
use z1_runtime::{
    build_router, eth_bot_launch_preset, sol_b428_launch_preset, start_runtime_server, AppState,
    ExecutionMode, LiveBuyAction, RuntimeConfig, RuntimeLaunchConfig, StrategyModel,
};

const ETH: [(&str, &str); 3] = [
    ("eth_z1", "Z1B218"),
    ("eth_02", "Z1E002"),
    ("eth_03", "Z1E003"),
];

fn fleet(dir: &Path, mode: ExecutionMode) -> RuntimeLaunchConfig {
    let mut launch = RuntimeLaunchConfig {
        mode,
        port: 0,
        offline: true,
        data_dir: dir.join("eth"),
        seed_from_db: Some(dir.join("no-external-seed.db")),
        live_mirror_sync_sec: 0,
        primary_config: Some(RuntimeConfig::eth_b560_usdm_default()),
        ..RuntimeLaunchConfig::default()
    };
    for index in [2, 3] {
        let extra = eth_bot_launch_preset(index, &launch).unwrap();
        assert!(extra.offline && extra.config.start_paused);
        assert!(extra.seed_from_db.is_none());
        assert_eq!(extra.live_mirror_sync_sec, 0);
        launch.extra_engines.push(extra);
    }
    launch.extra_engines.push(sol_b428_launch_preset(
        mode,
        launch.account_type,
        dir.join("sol"),
        true,
    ));
    launch
}

async fn request(state: &Arc<AppState>, uri: &str, data: Option<Value>) -> (StatusCode, Value) {
    let req = Request::builder()
        .uri(uri)
        .method(if data.is_some() { "POST" } else { "GET" })
        .header("host", "127.0.0.1:8789")
        .header("origin", "http://127.0.0.1:8789")
        .header("content-type", "application/json")
        .header("x-z1-csrf", &state.csrf_token)
        .body(data.map_or_else(Body::empty, |v| Body::from(v.to_string())))
        .unwrap();
    let response = build_router(Arc::clone(state)).oneshot(req).await.unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

async fn read(state: &Arc<AppState>, id: &str) -> Value {
    let (status, data) = request(state, &format!("/api/state?engine={id}"), None).await;
    assert_eq!(status, StatusCode::OK, "{data}");
    assert_eq!(data["engine_id"], id);
    data
}

async fn apply(state: &Arc<AppState>, uri: &str, data: Value) -> Value {
    let (status, reply) = request(state, uri, Some(data)).await;
    assert_eq!(status, StatusCode::OK, "{uri}: {reply}");
    reply
}

async fn reject(state: &Arc<AppState>, uri: &str, data: Value) {
    let (status, _) = request(state, uri, Some(data)).await;
    assert!(status.is_client_error(), "{uri} returned {status}");
}

fn setup(id: &str) -> Value {
    json!({"engine_id":id, "model":"B560", "max_open_qty":0.18, "initial_capital_usdc":150.0})
}

#[tokio::test]
async fn setup_is_explicit_one_time_and_never_starts_an_engine() {
    let dir = tempdir().unwrap();
    let mut srv = start_runtime_server(fleet(dir.path(), ExecutionMode::Paper))
        .await
        .unwrap();
    let state = &srv.state;
    let primary = read(state, "eth_z1").await;
    let sol = read(state, "sol_b428").await;
    for id in ["eth_02", "eth_03"] {
        let spare = read(state, id).await;
        assert_eq!(spare["configured"], false);
        assert_eq!(spare["telemetry"]["running"], false);
        assert_eq!(spare["model_options"].as_array().unwrap().len(), 2);
    }
    for (uri, data) in [
        ("/api/start", json!({"engine_id":"eth_02"})),
        ("/api/model", json!({"engine_id":"eth_02","model":"B206"})),
        (
            "/api/sizing",
            json!({"engine_id":"eth_02","max_open_qty":0.25}),
        ),
        ("/api/eth-bots?engine=eth_03", setup("eth_02")),
    ] {
        reject(state, uri, data).await;
    }
    for id in ["", "eth_z1", "eth_99", "sol_b428"] {
        reject(state, "/api/eth-bots", setup(id)).await;
    }
    for (field, value) in [
        ("engine_id", Value::Null),
        ("model", json!("B428")),
        ("max_open_qty", json!(-1)),
        ("max_open_qty", json!(0)),
        ("max_open_qty", json!(0.00000001)),
        ("initial_capital_usdc", json!(-50)),
    ] {
        let mut invalid = setup("eth_02");
        invalid[field] = value;
        reject(state, "/api/eth-bots", invalid).await;
    }
    assert_eq!(read(state, "eth_02").await["configured"], false);

    // Two dashboard tabs race to initialize the same slot. Exactly one may commit.
    let (a, b) = tokio::join!(
        request(state, "/api/eth-bots", Some(setup("eth_02"))),
        request(state, "/api/eth-bots", Some(setup("eth_02"))),
    );
    let (ok, err) = if a.0.is_success() { (a, b) } else { (b, a) };
    assert!(ok.0.is_success() && err.0.is_client_error());
    assert_eq!(ok.1["engine_id"], "eth_02");
    assert_eq!(ok.1["configured"], true);
    assert_eq!(ok.1["telemetry"]["running"], false);
    let mut overwrite = setup("eth_02");
    overwrite["initial_capital_usdc"] = json!(900);
    overwrite["model"] = json!("B206");
    reject(state, "/api/eth-bots", overwrite).await;
    let slot = state.slot("eth_02").unwrap();
    {
        let eng = slot.engine.lock().unwrap();
        assert_eq!(eng.active_model(), Some(StrategyModel::B560));
        assert_eq!(eng.config.max_open_qty, Decimal::new(18, 2));
        assert_eq!(eng.ledger.get_capital_base_usdc().unwrap(), 150.0);
    }
    assert_eq!(read(state, "eth_03").await["configured"], false);
    let mut different = setup("eth_03");
    different["model"] = json!("B206");
    different["max_open_qty"] = json!(0.12);
    different["initial_capital_usdc"] = json!(100);
    let other = apply(state, "/api/eth-bots", different).await;
    assert_eq!(other["active_model"], "B206");
    assert_eq!(
        other["config"]["signal_spec"],
        StrategyModel::B206.signal_spec()
    );
    assert_eq!(other["telemetry"]["running"], false);
    assert_eq!(read(state, "eth_02").await["active_model"], "B560");
    for before in [primary, sol] {
        let after = read(state, before["engine_id"].as_str().unwrap()).await;
        assert_eq!(before["config"], after["config"]);
        assert_eq!(after["telemetry"]["running"], false);
    }
    srv.shutdown().await;
}

#[tokio::test]
async fn three_paper_bots_trade_the_same_signal_with_independent_order_ids_and_controls() {
    let dir = tempdir().unwrap();
    let mut srv = start_runtime_server(fleet(dir.path(), ExecutionMode::Paper))
        .await
        .unwrap();
    let state = &srv.state;
    for (id, _) in ETH {
        if id != "eth_z1" {
            apply(state, "/api/eth-bots", setup(id)).await;
        }
        apply(state, "/api/start", json!({"engine_id":id})).await;
    }
    // Same market, model, quote and signal time, but independent paper entries.
    let start = 1_800_000_000_000_i64;
    for (id, prefix) in ETH {
        let slot = state.slot(id).unwrap();
        let mut engine = slot.engine.lock().unwrap();
        assert!(engine.telemetry.running);
        assert_eq!(engine.active_model(), Some(StrategyModel::B560));
        assert_eq!(engine.exposure_key, id);
        for minute in 0..1800 {
            let px = 1400.0 + minute as f64 / 20.0;
            let open = start + minute * 60_000;
            engine.on_closed_bar(&Bar {
                open_time_ms: open,
                open: px - 0.01,
                high: px + 0.5,
                low: px - 0.5,
                close: px,
                volume: 50.0,
                close_time_ms: open + 59_999,
            });
        }
        let now = start + 1800 * 60_000;
        let outcome = engine.on_book_ticker(
            &BookTicker {
                symbol: "ETHUSDC".into(),
                bid: Decimal::from(1490),
                ask: Decimal::new(149001, 2),
                event_time_ms: now,
            },
            now,
        );
        let buys = engine
            .ledger
            .list_lots(Some(&[LotStatus::OpenBuy]))
            .unwrap();
        assert_eq!(buys.len(), 1, "{id}: {outcome:?}");
        assert!(buys[0]
            .client_buy_id
            .starts_with(&format!("{prefix}_B560_")));
    }
    let stopped = apply(state, "/api/stop", json!({"engine_id":"eth_03"})).await;
    assert_eq!(stopped["stop_cancel"]["canceled_buys"], 1);
    assert_eq!(stopped["bot_ledger"]["open_buy_orders"], 0);
    reject(
        state,
        "/api/model",
        json!({"engine_id":"eth_02","model":"B206"}),
    )
    .await;
    apply(
        state,
        "/api/model",
        json!({"engine_id":"eth_03","model":"B206"}),
    )
    .await;
    apply(
        state,
        "/api/sizing",
        json!({"engine_id":"eth_03","max_open_qty":0.25}),
    )
    .await;
    let primary = read(state, "eth_z1").await;
    assert_eq!(primary["telemetry"]["running"], true);
    assert_eq!(primary["bot_ledger"]["open_buy_orders"], 1);
    let sol = read(state, "sol_b428").await;
    assert_eq!(sol["model_label"], "B-428");
    assert_eq!(sol["telemetry"]["running"], false);
    assert_eq!(sol["bot_ledger"]["open_buy_orders"], 0);
    srv.shutdown().await;
    drop(srv);

    let mut restarted = start_runtime_server(fleet(dir.path(), ExecutionMode::Paper))
        .await
        .unwrap();
    for (id, model, cap, buys) in [
        ("eth_02", StrategyModel::B560, 18, 1),
        ("eth_03", StrategyModel::B206, 25, 0),
    ] {
        let slot = restarted.state.slot(id).unwrap();
        let engine = slot.engine.lock().unwrap();
        assert!(engine.is_configured());
        assert!(!engine.telemetry.running);
        assert_eq!(engine.active_model(), Some(model));
        assert_eq!(engine.config.max_open_qty, Decimal::new(cap, 2));
        assert_eq!(engine.ledger.get_capital_base_usdc().unwrap(), 150.0);
        assert_eq!(engine.ledger.summary(1490.0).unwrap().open_buy_orders, buys);
    }
    restarted.shutdown().await;
}

#[tokio::test]
async fn one_account_counts_all_eth_lots_and_deduplicates_overlapping_venue_orders() {
    let dir = tempdir().unwrap();
    let mut srv = start_runtime_server(fleet(dir.path(), ExecutionMode::Live))
        .await
        .unwrap();
    let state = &srv.state;
    let now = 1_800_000_000_000;
    let tick = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: Decimal::new(149999, 2),
        ask: Decimal::new(150001, 2),
        event_time_ms: now,
    };
    let book = Arc::clone(&state.engine.lock().unwrap().portfolio_book);
    for (i, (id, prefix)) in ETH.into_iter().enumerate() {
        if i != 0 {
            apply(state, "/api/eth-bots", setup(id)).await;
        }
        // Without a signed session no Live slot may start, even after successful setup.
        reject(state, "/api/start", json!({"engine_id":id})).await;
        let slot = state.slot(id).unwrap();
        let mut engine = slot.engine.lock().unwrap();
        assert!(Arc::ptr_eq(&book, &engine.portfolio_book));
        let qty = (i + 2) as f64 / 100.0;
        let spec = StrategyModel::B560.ledger_model_spec();
        let lot = engine
            .ledger
            .create_open_buy(&format!("{prefix}_B560_E1_BUY"), "1", 1500.0, qty, spec)
            .unwrap();
        engine
            .ledger
            .mark_buy_filled(lot, qty, 1500.0, 0.0)
            .unwrap();
        if i > 0 {
            engine
                .ledger
                .create_open_buy(&format!("{prefix}_B560_E2_BUY"), "2", 1500.0, 0.01, spec)
                .unwrap();
        }
        engine.on_book_ticker(&tick, now);
    }
    // Local holdings total $135. Use max(local, venue), then add two distinct
    // $15 BUY orders and one manual $30 order. The same pending id is counted once.
    for (venue, expected) in [(90, 195.0), (200, 260.0)] {
        book.record_snapshot(
            PortfolioRiskSnapshot {
                equity_usd: Decimal::from(300),
                uni_mmr: Decimal::from(10),
                positions_usd: [("ETHUSDC".into(), Decimal::from(venue))].into(),
                orders_usd: [
                    (
                        ("ETHUSDC".into(), "Z1E002_B560_E2_BUY".into()),
                        Decimal::from(15),
                    ),
                    (("ETHUSDC".into(), "manual".into()), Decimal::from(30)),
                ]
                .into(),
            },
            now,
        );
        for (id, _) in ETH {
            let slot = state.slot(id).unwrap();
            let mut engine = slot.engine.lock().unwrap();
            engine.on_book_ticker(&tick, now);
            let actual = engine.telemetry.portfolio_gross_exposure_usd;
            assert!(
                (actual - expected).abs() < 1e-8,
                "{id}: {actual} vs {expected}"
            );
            assert!(!engine.telemetry.running);
        }
    }
    srv.shutdown().await;
}

#[tokio::test]
async fn a_paused_peers_holding_can_exhaust_the_shared_eth_loss_budget() {
    // 0.50 ETH x $1,500 entry = the full $750 1x buying budget.
    // Selling 0.03 ETH releases $45 of buying budget for the ~$30 (0.02 ETH) entry.
    check_peer_entry_limit(ExecutionMode::Live, 0.50, 0.03, "WorstCaseLossExceeded").await;
}

#[tokio::test]
async fn canary_allows_exactly_point_one_eth_combined_but_not_one_step_more() {
    // 0.081 ETH plus the requested 0.020 breaches the shared 0.10 canary cap.
    // A 0.001 ETH partial exit brings the combined exposure exactly to the cap.
    check_peer_entry_limit(ExecutionMode::Canary, 0.081, 0.001, "ETH_CANARY_LIMIT").await;
}

async fn check_peer_entry_limit(mode: ExecutionMode, held: f64, sold: f64, expected: &str) {
    let dir = tempdir().unwrap();
    let mut launch = fleet(dir.path(), mode);
    launch.primary_config = Some(RuntimeConfig {
        start_paused: true,
        auto_min_notional: false,
        base_order_qty: Decimal::new(2, 2),
        ..RuntimeConfig::default()
    });
    let mut srv = start_runtime_server(launch).await.unwrap();
    let mut peer = setup("eth_02");
    peer["max_open_qty"] = if mode == ExecutionMode::Canary {
        json!(0.1)
    } else {
        json!(1.0)
    };
    apply(&srv.state, "/api/eth-bots", peer).await;
    let slot = srv.state.slot("eth_02").unwrap();
    let ledger = Arc::clone(&slot.engine.lock().unwrap().ledger);
    let now = 1_800_000_000_000;
    let tick = BookTicker {
        symbol: "ETHUSDC".into(),
        bid: Decimal::new(149999, 2),
        ask: Decimal::new(150001, 2),
        event_time_ms: now,
    };
    let plan = || {
        let mut eng = srv.state.engine.lock().unwrap();
        // Only the offline planner runs. No signed client, exchange or dispatcher.
        eng.telemetry.running = true;
        eng.telemetry.signal_value = 1;
        eng.portfolio_cash_usd = Decimal::from(1000);
        eng.portfolio_uni_mmr = Decimal::from(10);
        eng.update_portfolio_equity(1250.0, 1250.0, now);
        eng.portfolio_book.record_snapshot(
            PortfolioRiskSnapshot {
                equity_usd: Decimal::from(1250),
                uni_mmr: Decimal::from(10),
                ..Default::default()
            },
            now,
        );
        let result = eng.plan_live_buy_action(&tick, Decimal::from(1500), now);
        eng.telemetry.running = false;
        result
    };
    let assert_allowed = |action| match action {
        LiveBuyAction::PlaceOrder(approved) => assert_eq!(approved.order().qty, Decimal::new(2, 2)),
        other => panic!("unexpected entry result {other:?}"),
    };
    assert_allowed(plan());
    // Change only the other bot's ledger, without waiting for another market tick.
    let id = ledger
        .create_open_buy(
            "Z1E002_B560_E1_BUY",
            "1",
            1500.0,
            held,
            StrategyModel::B560.ledger_model_spec(),
        )
        .unwrap();
    ledger.mark_buy_filled(id, held, 1500.0, 0.0).unwrap();
    match plan() {
        LiveBuyAction::NoOp(reason) => assert!(reason.starts_with(expected), "{reason}"),
        other => panic!("peer must block this entry, got {other:?}"),
    }
    ledger
        .attach_tp_order(id, "Z1E002_B560_X1525_TP1", "2", 1525.0)
        .unwrap();
    ledger.mark_tp_filled(id, sold, 1525.0, 0.0).unwrap();
    assert_allowed(plan());
    assert!(!slot.engine.lock().unwrap().telemetry.running);
    assert_eq!(
        srv.state.engine.lock().unwrap().ledger.lot_count().unwrap(),
        0
    );
    srv.shutdown().await;
}

#[tokio::test]
async fn a_running_live_peer_blocks_replacing_the_shared_login_before_preflight() {
    let dir = tempdir().unwrap();
    let mut srv = start_runtime_server(fleet(dir.path(), ExecutionMode::Live))
        .await
        .unwrap();
    apply(&srv.state, "/api/eth-bots", setup("eth_02")).await;
    // Invalid endpoint schemes prevent a regression from contacting any venue.
    for s in &srv.state.engines {
        let mut ep = BinanceEndpoints::for_account_type(*s.account_type.lock().unwrap());
        ep.market_rest_base = "offline://fixture".into();
        ep.trade_rest_base = "offline://fixture".into();
        ep.user_ws_base = "offline://fixture".into();
        ep.market_ws_base = "offline://fixture".into();
        ep.public_ws_base = "offline://fixture".into();
        s.set_custom_endpoints(Some(ep));
    }
    let peer = srv.state.slot("eth_02").unwrap();
    peer.engine.lock().unwrap().telemetry.running = true;
    let before = srv.state.engine.lock().unwrap().config.clone();
    let (status, _) = request(
        &srv.state,
        "/api/login",
        Some(json!({
            "engine_id":"eth_z1","api_key":"offline_test_key","api_secret":"offline_test_secret",
            "max_open_qty":0.42
        })),
    )
    .await;
    let still_running = {
        let mut eng = peer.engine.lock().unwrap();
        let running = eng.telemetry.running;
        eng.telemetry.running = false;
        running
    };
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(still_running);
    assert_eq!(srv.state.engine.lock().unwrap().config, before);
    srv.shutdown().await;
}

#[tokio::test]
async fn ambiguous_or_mirrored_launch_cannot_start_a_duplicate_eth_bot() {
    let dir = tempdir().unwrap();
    let base = fleet(dir.path(), ExecutionMode::Paper);
    for slot in [0, 1, 9] {
        assert!(eth_bot_launch_preset(slot, &base).is_err());
    }
    for kind in ["id", "prefix", "ledger", "seed", "mirror"] {
        let mut launch = base.clone();
        let first = launch.extra_engines[0].clone();
        let second = &mut launch.extra_engines[1];
        match kind {
            "id" => second.engine_id = first.engine_id,
            "prefix" => second.config.client_prefix = first.config.client_prefix,
            "ledger" => second.data_dir = first.data_dir,
            "seed" => second.seed_from_db = Some(launch.data_dir.join("state.db")),
            "mirror" => second.live_mirror_sync_sec = 10,
            _ => unreachable!(),
        }
        assert!(
            start_runtime_server(launch).await.is_err(),
            "accepted unsafe {kind} configuration"
        );
    }
}

#[tokio::test]
async fn retire_eth_bot_endpoint_enforces_guards_archives_recycles_and_survives_restart() {
    let dir = tempdir().unwrap();
    let mut srv = start_runtime_server(fleet(dir.path(), ExecutionMode::Paper))
        .await
        .unwrap();

    // Allocate eth_02 as B560, update zone/sizing, record closed trade, and advance next_seq.
    let alloc = json!({
        "engine_id": "eth_02",
        "model": "B560",
        "max_open_qty": 0.30,
        "initial_capital_usdc": 400.0
    });
    apply(&srv.state, "/api/eth-bots", alloc).await;
    apply(
        &srv.state,
        "/api/sizing",
        json!({
            "engine_id": "eth_02",
            "max_open_qty": 0.35,
            "size_multiplier": 1.5,
            "zone_low": 1150.0,
            "zone_high": 2150.0,
            "poll_interval_sec": 1.0
        }),
    )
    .await;

    let slot2 = srv.state.slot("eth_02").unwrap();
    let (closed_lot_id, active_lot_id) = {
        let eng = slot2.engine.lock().unwrap();
        let c1 = eng.ledger.next_client_id("BUY", "B560", None).unwrap();
        let l1 = eng
            .ledger
            .create_open_buy(&c1, "2001", 1500.0, 0.02, "B560")
            .unwrap();
        eng.ledger.mark_buy_filled(l1, 0.02, 1500.0, 0.01).unwrap();
        eng.ledger
            .attach_tp_order(l1, "Z1E002_B560_X1530_TP1", "2002", 1530.0)
            .unwrap();
        eng.ledger.mark_tp_filled(l1, 0.02, 1530.0, 0.01).unwrap();

        let c2 = eng.ledger.next_client_id("BUY", "B560", None).unwrap();
        let l2 = eng
            .ledger
            .create_open_buy(&c2, "2003", 1450.0, 0.02, "B560")
            .unwrap();
        (l1, l2)
    };
    assert!(closed_lot_id > 0);

    // Guards: primary/SOL/unconfigured/unknown/running/active-lot MUST be rejected.
    let (st_primary, _) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "eth_z1"})),
    )
    .await;
    assert_eq!(st_primary, StatusCode::BAD_REQUEST);

    let (st_sol, _) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "sol_b428"})),
    )
    .await;
    assert_eq!(st_sol, StatusCode::BAD_REQUEST);

    let (st_unconf, _) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "eth_03"})),
    )
    .await;
    assert_eq!(st_unconf, StatusCode::CONFLICT);

    let (st_unknown, _) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "eth_99"})),
    )
    .await;
    assert_eq!(st_unknown, StatusCode::NOT_FOUND);

    // Running bot -> 409 CONFLICT.
    slot2.engine.lock().unwrap().telemetry.running = true;
    let (st_running, _) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "eth_02"})),
    )
    .await;
    assert_eq!(st_running, StatusCode::CONFLICT);
    slot2.engine.lock().unwrap().telemetry.running = false;

    // Active OPEN_BUY lot -> 409 CONFLICT.
    let (st_active_buy, _) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "eth_02"})),
    )
    .await;
    assert_eq!(st_active_buy, StatusCode::CONFLICT);

    // Cancel active BUY lot (closed history remains) -> retire succeeds!
    slot2
        .engine
        .lock()
        .unwrap()
        .ledger
        .mark_buy_canceled(active_lot_id)
        .unwrap();

    let (st_ok, resp) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "eth_02"})),
    )
    .await;
    assert_eq!(st_ok, StatusCode::OK, "{resp}");
    assert_eq!(resp["retired_engine_id"], "eth_02");
    assert_eq!(resp["state"]["engine_id"], "eth_z1");
    let backup_path = std::path::PathBuf::from(resp["backup_path"].as_str().unwrap());
    assert!(backup_path.is_file(), "missing archive {:?}", backup_path);
    let archived = ledger_store::LedgerStore::open(&backup_path, "Z1E002").unwrap();
    assert_eq!(archived.lot_count().unwrap(), 2); // closed + canceled preserved
    assert_eq!(archived.get_capital_base_usdc().unwrap(), 400.0);
    drop(archived);

    // eth_02 is now cleanly recycled back to unconfigured spare slot with preserved next_seq & prefix.
    assert_eq!(read(&srv.state, "eth_02").await["configured"], false);
    {
        let eng = slot2.engine.lock().unwrap();
        assert_eq!(
            eng.ledger.get_meta("eth_slot_prefix", "").unwrap(),
            "Z1E002"
        );
        assert_eq!(eng.ledger.get_meta("next_seq", "").unwrap(), "3");
    }

    // Immediate re-allocation without restart works & keeps monotonic clientOrderId sequence!
    let re = apply(
        &srv.state,
        "/api/eth-bots",
        json!({"engine_id": "eth_02", "model": "B560", "max_open_qty": 0.22, "initial_capital_usdc": 250.0}),
    )
    .await;
    assert_eq!(re["configured"], true);
    assert_eq!(re["active_model"], "B560");
    let next_cid = slot2
        .engine
        .lock()
        .unwrap()
        .ledger
        .next_client_id("BUY", "B560", None)
        .unwrap();
    assert!(next_cid.starts_with("Z1E002_000003_"), "got {next_cid}");

    // Retire a second time, shutdown, and verify clean cold restart with unconfigured eth_02.
    let (st_ok2, resp2) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "eth_02"})),
    )
    .await;
    assert_eq!(st_ok2, StatusCode::OK, "{resp2}");
    srv.shutdown().await;

    let mut restarted = start_runtime_server(fleet(dir.path(), ExecutionMode::Paper))
        .await
        .unwrap();
    assert_eq!(read(&restarted.state, "eth_02").await["configured"], false);
    let eng_after = restarted.state.slot("eth_02").unwrap();
    assert_eq!(
        eng_after
            .engine
            .lock()
            .unwrap()
            .ledger
            .get_meta("eth_slot_prefix", "")
            .unwrap(),
        "Z1E002"
    );
    assert_eq!(
        eng_after
            .engine
            .lock()
            .unwrap()
            .ledger
            .get_meta("next_seq", "")
            .unwrap(),
        "4"
    );
    restarted.shutdown().await;
}

#[tokio::test]
async fn retire_eth_bot_live_mode_requires_login_and_zero_exchange_open_orders() {
    use axum::routing::get;
    use exchange_binance::{AccountType, BinanceClient, ZeroizedCredentials};
    use std::sync::atomic::{AtomicBool, Ordering};

    let dir = tempdir().unwrap();
    let mut srv = start_runtime_server(fleet(dir.path(), ExecutionMode::Live))
        .await
        .unwrap();
    apply(&srv.state, "/api/eth-bots", setup("eth_02")).await;

    // 1. Not logged in in Live mode -> fail-closed 401 UNAUTHORIZED.
    let (st_unauth, _) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "eth_02"})),
    )
    .await;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);

    // 2. Attach local mock Binance server returning openOrders controlled by an atomic flag.
    let has_open_order = Arc::new(AtomicBool::new(true));
    let flag = Arc::clone(&has_open_order);
    let mock_app = axum::Router::new().route(
        "/papi/v1/um/openOrders",
        get(move || {
            let f = Arc::clone(&flag);
            async move {
                if f.load(Ordering::SeqCst) {
                    axum::Json(json!([{
                        "orderId": 777001,
                        "clientOrderId": "Z1E002_B560_E1400_1_BUY",
                        "symbol": "ETHUSDC",
                        "side": "BUY",
                        "status": "NEW",
                        "price": "1400.00",
                        "origQty": "0.020",
                        "executedQty": "0.000",
                        "avgPrice": "0.00",
                        "reduceOnly": false
                    }]))
                } else {
                    axum::Json(json!([]))
                }
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let mock_task = tokio::spawn(async move {
        let _ = axum::serve(listener, mock_app).await;
    });

    let mut ep = BinanceEndpoints::for_account_type(AccountType::PortfolioMargin);
    let base = format!("http://{addr}");
    ep.market_rest_base = base.clone();
    ep.trade_rest_base = base;
    let creds = ZeroizedCredentials::new("test_key_123456", "test_secret_123456").unwrap();
    let cli = Arc::new(
        BinanceClient::with_endpoints(AccountType::PortfolioMargin, ep, "Z1E002", Some(creds))
            .unwrap(),
    );
    let slot2 = srv.state.slot("eth_02").unwrap();
    *slot2.signed_client.lock().unwrap() = Some(cli);

    // Resting order on Binance -> 409 CONFLICT, slot stays configured.
    let (st_open, _) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "eth_02"})),
    )
    .await;
    assert_eq!(st_open, StatusCode::CONFLICT);
    assert_eq!(read(&srv.state, "eth_02").await["configured"], true);

    // Clear exchange open order -> 200 OK & archive verified.
    has_open_order.store(false, Ordering::SeqCst);
    let (st_ok, resp) = request(
        &srv.state,
        "/api/eth-bots/retire",
        Some(json!({"engine_id": "eth_02"})),
    )
    .await;
    assert_eq!(st_ok, StatusCode::OK, "{resp}");
    assert_eq!(read(&srv.state, "eth_02").await["configured"], false);

    mock_task.abort();
    srv.shutdown().await;
}

#[tokio::test]
async fn atomic_sizing_updates_zone_poll_and_capital_validates_max_open_qty() {
    let dir = tempdir().unwrap();
    let mut srv = start_runtime_server(fleet(dir.path(), ExecutionMode::Live))
        .await
        .unwrap();

    // Invalid zone bounds & invalid poll_interval_sec rejected cleanly.
    reject(
        &srv.state,
        "/api/sizing",
        json!({"engine_id": "eth_z1", "zone_low": 2200.0, "zone_high": 2000.0}),
    )
    .await;
    reject(
        &srv.state,
        "/api/sizing",
        json!({"engine_id": "eth_z1", "zone_low": -10.0, "zone_high": 2000.0}),
    )
    .await;
    reject(
        &srv.state,
        "/api/sizing",
        json!({"engine_id": "eth_z1", "poll_interval_sec": 0.05}),
    )
    .await;
    reject(
        &srv.state,
        "/api/sizing",
        json!({"engine_id": "eth_z1", "poll_interval_sec": 25.0}),
    )
    .await;

    // Atomic update of zone_low, zone_high, poll_interval_sec, max_open_qty & size_multiplier in ONE call.
    let updated = apply(
        &srv.state,
        "/api/sizing",
        json!({
            "engine_id": "eth_z1",
            "max_open_qty": 0.60,
            "size_multiplier": 1.5,
            "zone_low": 1250.0,
            "zone_high": 2350.0,
            "poll_interval_sec": 1.0
        }),
    )
    .await;
    assert_eq!(updated["config"]["zone_low"], "1250");
    assert_eq!(updated["config"]["zone_high"], "2350");
    assert_eq!(updated["config"]["poll_interval_sec"], 1.0);
    assert_eq!(updated["config"]["size_multiplier"], 1.5);
    assert_eq!(updated["config"]["max_open_qty"], "0.600000");

    // POST /api/capital must reject invalid max_open_qty (negative, zero, or below scaled progressive min).
    // At 1.5x B-280, scaled min order qty = 0.015 ETH -> cap 0.010 must be rejected!
    reject(
        &srv.state,
        "/api/capital",
        json!({"engine_id": "eth_z1", "max_open_qty": -1.0}),
    )
    .await;
    reject(
        &srv.state,
        "/api/capital",
        json!({"engine_id": "eth_z1", "max_open_qty": 0.0}),
    )
    .await;
    reject(
        &srv.state,
        "/api/capital",
        json!({"engine_id": "eth_z1", "max_open_qty": 0.010}),
    )
    .await;

    // Shutdown and restart to confirm zone_low/zone_high/poll_interval_sec/size_multiplier persist cleanly.
    srv.shutdown().await;
    let mut restarted = start_runtime_server(fleet(dir.path(), ExecutionMode::Live))
        .await
        .unwrap();
    let restored = read(&restarted.state, "eth_z1").await;
    assert_eq!(restored["config"]["zone_low"], "1250");
    assert_eq!(restored["config"]["zone_high"], "2350");
    assert_eq!(restored["config"]["poll_interval_sec"], 1.0);
    assert_eq!(restored["config"]["size_multiplier"], 1.5);
    assert_eq!(restored["config"]["max_open_qty"], "0.600000");
    restarted.shutdown().await;
}

#[tokio::test]
async fn monitoring_exposes_price_age_and_o12_without_trading_or_a_login() {
    let dir = tempdir().unwrap();
    let mut srv = start_runtime_server(fleet(dir.path(), ExecutionMode::Live))
        .await
        .unwrap();
    let state = &srv.state;
    apply(state, "/api/eth-bots", setup("eth_02")).await;
    {
        let slot = state.slot("eth_02").unwrap();
        let e = slot.engine.lock().unwrap();
        e.ledger
            .create_open_buy(
                "Z1E002_B560_E1_BUY",
                "5",
                1500.,
                0.1,
                StrategyModel::B560.ledger_model_spec(),
            )
            .unwrap();
    }
    {
        let mut e = state.engine.lock().unwrap();
        e.telemetry.ws_connected = true;
        e.telemetry.last_tick_ms = chrono::Utc::now().timestamp_millis() - 7000;
    }
    let snap = read(state, "eth_z1").await;
    assert_eq!(snap["feed"]["connected"], true);
    assert_eq!(snap["feed"]["fresh"], false);
    assert_eq!(snap["feed"]["timeout_ms"], 5000);
    assert_eq!(snap["risk_budget"]["remaining_usd"], json!(600.0));
    assert!(snap["risk_budget"]["projection"].is_null());
    assert_eq!(snap["telemetry"]["running"], false);
    let sol = read(state, "sol_b428").await;
    assert_eq!(sol["risk_budget"]["remaining_usd"], json!(600.0));
    assert_eq!(sol["feed"]["timeout_ms"], 20000);
    let (status, health) = request(state, "/api/health?engine=eth_z1", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["feed"]["fresh"], false);
    srv.shutdown().await;
}

//! Offline regression tests for model selection, shared ETH ownership and REST controls.
use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use ledger_store::LedgerStore;
use rust_decimal::Decimal;
use serde_json::{json, Value};
use tempfile::tempdir;
use tower::ServiceExt;
use z1_runtime::{
    build_router, start_runtime_server, AppState, ExecutionMode, RuntimeConfig,
    RuntimeLaunchConfig, StrategyModel,
};

async fn post(state: &Arc<AppState>, uri: &str, body: Value) -> (StatusCode, Value) {
    let response = build_router(Arc::clone(state))
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header("host", "127.0.0.1:8789")
                .header("origin", "http://127.0.0.1:8789")
                .header("x-z1-csrf", &state.csrf_token)
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

fn offline_launch(dir: &std::path::Path) -> RuntimeLaunchConfig {
    RuntimeLaunchConfig {
        mode: ExecutionMode::Live,
        data_dir: dir.to_owned(),
        offline: true,
        port: 0,
        ..RuntimeLaunchConfig::default()
    }
}

#[tokio::test]
async fn pending_entry_blocks_switch_and_cannot_be_canceled_locally_in_live_mode() {
    let dir = tempdir().unwrap();
    let mut srv = start_runtime_server(offline_launch(dir.path()))
        .await
        .unwrap();
    let ledger = Arc::clone(&srv.state.engine.lock().unwrap().ledger);
    let id = ledger
        .create_open_buy(
            "Z1B218_B206_E1_BUY",
            "",
            1500.0,
            0.025,
            StrategyModel::B206.signal_spec(),
        )
        .unwrap();
    let (status, _) = post(&srv.state, "/api/cancel-owned", json!({})).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(ledger.get_lot(id).unwrap().unwrap().status, "OPEN_BUY");
    let change = json!({"model":"B-529","engine_id":"eth_z1"});
    let (status, reply) = post(&srv.state, "/api/model", change.clone()).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(reply["error"].as_str().unwrap().contains("pending BUY"));
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "");
    assert_eq!(
        srv.state.engine.lock().unwrap().active_model(),
        Some(StrategyModel::B206)
    );

    // Confirmed fills may be inherited by a new model, without changing ownership.
    ledger.mark_buy_filled(id, 0.025, 1500.0, 0.0).unwrap();
    let (status, reply) = post(&srv.state, "/api/model", change).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reply["active_model"], "B529");
    assert_eq!(reply["telemetry"]["running"], false);
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "B529");
    assert_eq!(
        ledger.get_lot(id).unwrap().unwrap().model_spec,
        StrategyModel::B206.signal_spec()
    );
    srv.shutdown().await;
}

#[tokio::test]
async fn progressive_models_reject_stale_fixed_controls_without_mutating_the_cap() {
    let dir = tempdir().unwrap();
    let mut srv = start_runtime_server(offline_launch(dir.path()))
        .await
        .unwrap();
    for tag in ["B529", "B280"] {
        let (status, reply) = post(&srv.state, "/api/model", json!({"model":tag})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(reply["active_model"], tag);
        assert_eq!(reply["telemetry"]["running"], false);
        let options = reply["model_options"].as_array().unwrap();
        assert_eq!(options.len(), 5);
        assert!(options.contains(&json!({
            "id":"B280", "label":"B-280", "signal_spec":"tf30m:rsi_trend_28_50_50"
        })));
        let before = srv.state.engine.lock().unwrap().config.clone();
        for stale in [
            json!({"base_order_qty":0.03,"max_open_qty":1}),
            json!({"auto_min_notional":false,"max_open_qty":1}),
            json!({"min_notional_usdc":120,"max_open_qty":1}),
            json!({"tp_mode":"fixed","max_open_qty":1}),
            json!({"tp_net_pct":0.1,"max_open_qty":1}),
        ] {
            let (status, _) = post(&srv.state, "/api/sizing", stale).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            let eng = srv.state.engine.lock().unwrap();
            assert_eq!(eng.config, before);
            assert_eq!(eng.ledger.get_meta("active_model", "").unwrap(), tag);
        }
        let (status, _) = post(&srv.state, "/api/sizing", json!({"max_open_qty":0.15})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            srv.state.engine.lock().unwrap().config.max_open_qty,
            Decimal::new(15, 2)
        );
    }
    let (status, reply) = post(&srv.state, "/api/model", json!({"model":"B-206"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reply["active_model"], "B206");
    let (status, _) = post(
        &srv.state,
        "/api/sizing",
        json!({"tp_mode":"fixed","base_order_qty":0.03}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    srv.shutdown().await;
}

#[tokio::test]
async fn saved_b280_stays_paused_and_recovers_alias_on_simulated_restart() {
    let dir = tempdir().unwrap();
    let ledger = LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap();
    ledger.set_meta("active_model", "B280").unwrap();
    let id = ledger
        .create_open_buy(
            "Z1B218_B-280_E1_BUY",
            "123",
            1500.0,
            0.03,
            StrategyModel::B529.signal_spec(),
        )
        .unwrap();
    for mode in [ExecutionMode::Paper, ExecutionMode::Shadow] {
        let mut launch = offline_launch(dir.path());
        launch.mode = mode;
        launch.seed_from_db = Some(dir.path().join("no-external-seed.db"));
        launch.live_mirror_sync_sec = 0;
        let mut srv = start_runtime_server(launch).await.unwrap();
        {
            let eng = srv.state.engine.lock().unwrap();
            assert_eq!(eng.active_model(), Some(StrategyModel::B280));
            assert!(!eng.telemetry.running);
            assert!(eng
                .format_tp_client_id(id, Decimal::from(1524))
                .starts_with("Z1B218_B280_"));
        }
        srv.shutdown().await;
    }
}

#[tokio::test]
async fn b280_restart_refuses_an_unknown_pending_owner_without_mutating_the_order() {
    let dir = tempdir().unwrap();
    let ledger = LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap();
    ledger.set_meta("active_model", "B280").unwrap();
    let id = ledger
        .create_open_buy("Z1B218_UNK_E1_BUY", "123", 1500.0, 0.03, "UNKNOWN")
        .unwrap();
    let err = start_runtime_server(offline_launch(dir.path()))
        .await
        .err()
        .expect("unknown pending owner must block B-280 startup");
    assert!(err.to_string().contains("pending BUY"));
    assert_eq!(ledger.get_lot(id).unwrap().unwrap().status, "OPEN_BUY");
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "B280");
}

#[tokio::test]
async fn restart_restores_the_pending_orders_model_and_refuses_a_conflicting_pin() {
    check_pending_restart(
        StrategyModel::B529,
        "net_decay_1.5_0.30_36",
        RuntimeConfig::default(),
    )
    .await;
    check_pending_restart(
        StrategyModel::B280,
        "net_fixed_1.5",
        RuntimeConfig::eth_b529_usdm_default(),
    )
    .await;
}

async fn check_pending_restart(model: StrategyModel, tp_spec: &str, pin: RuntimeConfig) {
    let dir = tempdir().unwrap();
    {
        let ledger = LedgerStore::open(dir.path().join("state.db"), "Z1B218").unwrap();
        ledger.set_meta("active_model", model.tag()).unwrap();
        ledger
            .adjust_capital(875.0, "set", "offline test", None)
            .unwrap();
        ledger
            .create_open_buy(
                &format!("Z1B218_{}_E1_BUY", model.tag()),
                "123",
                1500.0,
                0.03,
                // Simulate legacy orphan adoption with a stale B-206 fallback on restart.
                StrategyModel::B206.signal_spec(),
            )
            .unwrap();
    }
    let mut conflicting = offline_launch(dir.path());
    conflicting.primary_config = Some(pin);
    let err = start_runtime_server(conflicting)
        .await
        .err()
        .expect("conflicting pin must fail");
    assert!(err.to_string().contains("pending BUY"));

    let mut srv = start_runtime_server(offline_launch(dir.path()))
        .await
        .unwrap();
    {
        let eng = srv.state.engine.lock().unwrap();
        assert_eq!(eng.active_model(), Some(model));
        assert_eq!(eng.config.tp_spec, tp_spec);
        assert!(!eng.telemetry.running);
        assert_eq!(eng.ledger.get_capital_base_usdc().unwrap(), 875.0);
        assert_eq!(eng.ledger.summary(1500.0).unwrap().open_buy_orders, 1);
    }
    srv.shutdown().await;
}

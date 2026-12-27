//! Multi-model runtime integration (`B-206`, `B-560`, and `SOL B-428`):
//! model registry + switching on the SAME portfolio, per-lot TP logic for inherited and legacy
//! (`B-280` / `B-529`) lots, time-decay TP repricing for legacy resting TPs, entry sizing/tagging,
//! non-collision between ETH `B-560` and COIN-M SOL `B-428` (`tf30m:rsi_trend_21_50_50`), and the
//! portfolio-wide 5x gross-exposure guard.

use std::str::FromStr;
use std::sync::Arc;

use exchange_binance::BookTicker;
use ledger_store::{LedgerStore, LotStatus, SeenTradeInput};
use rust_decimal::Decimal;
use tempfile::tempdir;
use trading_core::{Bar, ProductType, SignalValue, SymbolFilters};
use z1_runtime::{
    EngineDecision, ExecutionMode, LiveBuyAction, PortfolioExposureBook, RuntimeConfig,
    StrategyModel, Z1RuntimeEngine,
};

const B206_SPEC: &str = "tf5m:spring_hooke_45_-0.5_0.6";
const B560_SIG_SPEC: &str = "tf30m:rsi_trend_21_50_50";
const B280_LEGACY_SPEC: &str = "tf30m:rsi_trend_28_50_50";
const B529_LEGACY_SPEC: &str = "tf5m:ema_13_55";
const HOUR_MS: i64 = 3_600_000;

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

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

fn engine_with(
    mode: ExecutionMode,
    model: StrategyModel,
    dir: &std::path::Path,
) -> (Z1RuntimeEngine, Arc<LedgerStore>) {
    let mut cfg = RuntimeConfig {
        mode,
        max_open_qty: dec("1"),
        ..RuntimeConfig::default()
    };
    model.apply(&mut cfg);
    let ledger = Arc::new(LedgerStore::open(dir.join("state.db"), &cfg.client_prefix).unwrap());
    let engine = Z1RuntimeEngine::new(cfg, ethusdc_filters(), Arc::clone(&ledger)).unwrap();
    (engine, ledger)
}

fn feed(
    engine: &mut Z1RuntimeEngine,
    base_ts: i64,
    legs: &[(f64, f64, usize)],
) -> (SignalValue, i64, f64) {
    let mut i: i64 = 0;
    let mut sig = SignalValue::Neutral;
    let mut last = 0.0;
    for &(from, to, n) in legs {
        for k in 0..n {
            let t = k as f64 / n as f64;
            let wiggle = if k % 2 == 0 { 0.4 } else { -0.4 };
            let px = from + (to - from) * t + wiggle;
            sig = engine.on_closed_bar(&Bar {
                open_time_ms: base_ts + i * 60_000,
                open: px - 0.1,
                high: px + 0.8,
                low: px - 0.8,
                close: px,
                volume: 50.0,
                close_time_ms: base_ts + i * 60_000 + 59_999,
            });
            last = px;
            i += 1;
        }
    }
    (sig, base_ts + i * 60_000, last)
}

fn uptrend(engine: &mut Z1RuntimeEngine) -> (SignalValue, i64, f64) {
    feed(engine, 1_796_000_100_000, &[(1400.0, 1480.0, 43_200)])
}

#[test]
fn b560_requires_a_fresh_contiguous_month_of_distinct_closed_bars() {
    let dir = tempdir().unwrap();
    let (mut engine, _) = engine_with(ExecutionMode::Live, StrategyModel::B560, dir.path());
    let (_, now, _) = feed(&mut engine, 1_796_000_100_000, &[(1400.0, 1480.0, 43_199)]);
    assert!(!engine.model_history_ready(now));
    let price = engine.telemetry.last_price;
    feed(&mut engine, now - 120_000, &[(1850.0, 1900.0, 2)]);
    assert_eq!(engine.telemetry.last_price, price);
    assert!(!engine.model_history_ready(now));
    let (_, end, _) = feed(&mut engine, now, &[(1480.0, 1481.0, 1)]);
    assert!(!engine.model_history_ready(end - 1));
    assert!(engine.model_history_ready(end));
    assert!(engine.model_history_ready(end + 89_999));
    assert!(!engine.model_history_ready(end + 90_000));
    let (_, after_gap, _) = feed(&mut engine, end + 60_000, &[(1480.0, 1481.0, 1)]);
    assert!(!engine.model_history_ready(after_gap));
}

fn ticker(close: f64, now: i64) -> BookTicker {
    let bid = dec(&format!("{close:.2}"));
    BookTicker {
        symbol: "ETHUSDC".into(),
        bid,
        ask: bid + dec("0.01"),
        event_time_ms: now,
    }
}

fn seed_filled_lot(
    ledger: &LedgerStore,
    cid: &str,
    px: f64,
    qty: f64,
    spec: &str,
    buy_ms: Option<i64>,
) -> i64 {
    let lot = ledger.create_open_buy(cid, "1", px, qty, spec).unwrap();
    ledger.mark_buy_filled(lot, qty, px, 0.0).unwrap();
    if let Some(ms) = buy_ms {
        ledger
            .record_seen_trade(&SeenTradeInput {
                trade_id: format!("T-{lot}"),
                order_id: "1".into(),
                client_order_id: cid.into(),
                lot_id: lot,
                side: "BUY".into(),
                qty,
                price: px,
                quote_qty: qty * px,
                commission: 0.0,
                realized_pnl: 0.0,
                is_maker: true,
                trade_time_ms: ms,
            })
            .unwrap();
    }
    lot
}

fn net_pct(tp: f64, entry: f64) -> f64 {
    (tp / entry - 1.0) * 100.0
}

#[test]
fn b560_preset_and_registry_match_owner_spec_and_prune_all_retired_models() {
    assert_eq!(
        StrategyModel::ALL,
        [StrategyModel::B206, StrategyModel::B560]
    );
    let cfg = RuntimeConfig::eth_b560_usdm_default();
    assert_eq!(cfg.symbol, "ETHUSDC");
    assert_eq!(cfg.signal_spec, B560_SIG_SPEC);
    assert_eq!(cfg.spacing_spec, "asym_vol_45_2.4_5.0_0.2_1.4");
    assert_eq!(cfg.tp_spec, "net_fixed_0.8");
    assert_eq!(cfg.size_spec.as_deref(), Some("size_prog_0.015_0.05"));
    let defaults = RuntimeConfig::default();
    assert_eq!(cfg.max_open_qty, defaults.max_open_qty);
    assert_eq!(cfg.initial_capital_usdc, defaults.initial_capital_usdc);
    assert_eq!(cfg.max_portfolio_loss_usd, defaults.max_portfolio_loss_usd);
    assert_eq!(cfg.max_order_qty, Some(dec("0.05")));
    assert_eq!(cfg.client_prefix, "Z1B218");
    assert!(cfg.start_paused);
    assert_eq!(cfg.active_eth_model(), Some(StrategyModel::B560));

    // Ledger tag separation: ETH B-560 full spec -> B560, bare SOL spec -> B428.
    assert_eq!(
        LedgerStore::model_tag(StrategyModel::B560.ledger_model_spec()),
        "B560"
    );
    assert_eq!(LedgerStore::model_tag("B560"), "B560");
    assert_eq!(LedgerStore::model_tag("B-560"), "B560");
    assert_eq!(LedgerStore::model_tag("tf30m:rsi_trend_21_50_50"), "B428");
    let sol_cfg = RuntimeConfig::sol_b428_coinm_default();
    assert_eq!(sol_cfg.active_eth_model(), None);

    // B-206 default untouched.
    let legacy = RuntimeConfig::default();
    assert_eq!(legacy.signal_spec, B206_SPEC);
    assert!(legacy.size_spec.is_none());
    assert_eq!(LedgerStore::model_tag(&legacy.signal_spec), "B206");

    for raw in ["B-560", "b560", "560", " B560 "] {
        assert_eq!(
            StrategyModel::parse(raw),
            Some(StrategyModel::B560),
            "{raw}"
        );
    }
    for raw in ["B-206", "206", "b206"] {
        assert_eq!(
            StrategyModel::parse(raw),
            Some(StrategyModel::B206),
            "{raw}"
        );
    }
    // Every pruned model is strictly unselectable via StrategyModel::parse.
    for retired in [
        "B-280", "B280", "280", "B-529", "B529", "529", "B-129", "B129", "129", "B-179", "B179",
        "179", "B-927", "B927", "927",
    ] {
        assert_eq!(StrategyModel::parse(retired), None, "{retired}");
        assert!(StrategyModel::is_retired_eth_model(retired), "{retired}");
    }
}

#[test]
fn model_switch_swaps_logic_keeps_portfolio_and_never_bleeds_into_sol_b428() {
    let dir = tempdir().unwrap();
    let (mut engine, ledger) = engine_with(ExecutionMode::Paper, StrategyModel::B206, dir.path());
    assert_eq!(engine.active_model(), Some(StrategyModel::B206));
    let available = engine.available_models();
    assert_eq!(available, vec![StrategyModel::B206, StrategyModel::B560]);
    let (cap, prefix, zone_low) = (
        engine.config.max_open_qty,
        engine.config.client_prefix.clone(),
        engine.config.zone_low,
    );

    let (_s, _t, _c) = uptrend(&mut engine);

    // Running -> refuse.
    engine.telemetry.running = true;
    assert!(engine.switch_model(StrategyModel::B560).is_err());
    assert_eq!(engine.active_model(), Some(StrategyModel::B206));

    // Stopped -> switch to B-560, portfolio settings untouched.
    engine.telemetry.running = false;
    engine.switch_model(StrategyModel::B560).unwrap();
    assert_eq!(engine.active_model(), Some(StrategyModel::B560));
    assert_eq!(engine.telemetry.active_model, "B-560");
    assert_eq!(engine.config.signal_spec, B560_SIG_SPEC);
    assert_eq!(engine.config.spacing_spec, "asym_vol_45_2.4_5.0_0.2_1.4");
    assert_eq!(engine.config.tp_spec, "net_fixed_0.8");
    assert_eq!(
        engine.config.size_spec.as_deref(),
        Some("size_prog_0.015_0.05")
    );
    assert_eq!(
        (
            engine.config.max_open_qty,
            engine.config.client_prefix.clone(),
            engine.config.zone_low
        ),
        (cap, prefix, zone_low)
    );
    assert_eq!(
        engine.telemetry.signal_label, "ARMED (+1)",
        "standby B-560 was warm on the uptrend"
    );
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "B560");
    assert_eq!(engine.available_models(), available);

    // Switch back to B-206.
    engine.switch_model(StrategyModel::B560).unwrap();
    engine.switch_model(StrategyModel::B206).unwrap();
    assert_eq!(engine.config.signal_spec, B206_SPEC);
    assert_eq!(engine.config.tp_spec, "net_dyn");
    assert!(engine.config.size_spec.is_none());
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "B206");

    // Non-switchable slot (SOL B-428, same tf30m:rsi_trend_21_50_50 signal!) stays isolated as None.
    let dir2 = tempdir().unwrap();
    let cfg = RuntimeConfig::sol_b428_coinm_default();
    let l2 = Arc::new(LedgerStore::open(dir2.path().join("s.db"), &cfg.client_prefix).unwrap());
    let mut sol = Z1RuntimeEngine::new(
        cfg,
        SymbolFilters {
            symbol: "SOLUSD_PERP".into(),
            tick_size: dec("0.001"),
            step_size: dec("1"),
            min_qty: dec("1"),
            min_notional: dec("0"),
            pct_up: dec("1.05"),
            pct_down: dec("0.95"),
            quote_asset: "USD".into(),
            product_type: ProductType::CoinM {
                contract_size_usd: dec("10"),
            },
        },
        l2,
    )
    .unwrap();
    assert_eq!(sol.active_model(), None);
    assert!(sol.available_models().is_empty());
    assert!(sol.switch_model(StrategyModel::B560).is_err());
    assert!(sol.switch_model(StrategyModel::B206).is_err());
}

#[test]
fn warm_b560_can_take_over_b206_and_must_resolve_its_buy_before_switching_back() {
    let dir = tempdir().unwrap();
    let (mut engine, ledger) = engine_with(ExecutionMode::Paper, StrategyModel::B206, dir.path());
    let (_, now, close) = uptrend(&mut engine);
    engine.telemetry.running = false;
    engine.switch_model(StrategyModel::B560).unwrap();
    assert_eq!(engine.telemetry.active_model, "B-560");
    assert_eq!(engine.telemetry.signal_label, "ARMED (+1)");
    assert!((engine.telemetry.effective_tp_pct - 0.8).abs() < 1e-9);
    assert_eq!(engine.config.signal_spec, B560_SIG_SPEC);
    assert_eq!(engine.config.tp_spec, "net_fixed_0.8");
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "B560");

    engine.telemetry.running = true;
    let decision = engine.on_book_ticker(&ticker(close, now), now);
    assert!(
        matches!(decision, EngineDecision::SubmitApprovedOrder(_)),
        "got {decision:?}"
    );
    let buys = ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap();
    assert_eq!(buys.len(), 1);
    let lot = &buys[0];
    assert!(
        lot.client_buy_id.starts_with("Z1B218_B560_"),
        "got {}",
        lot.client_buy_id
    );
    assert_eq!(LedgerStore::model_tag(&lot.model_spec), "B560");
    assert!((0.015 - 1e-9..=0.05 + 1e-9).contains(&lot.target_qty));

    engine.telemetry.running = false;
    let err = engine.switch_model(StrategyModel::B206).unwrap_err();
    assert!(err.contains("pending BUY"));
    assert_eq!(engine.active_model(), Some(StrategyModel::B560));

    ledger
        .mark_buy_filled(lot.lot_id, lot.target_qty, lot.target_buy_price, 0.0)
        .unwrap();
    engine.switch_model(StrategyModel::B206).unwrap();
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "B206");
    assert!(engine
        .format_tp_client_id(lot.lot_id, dec("1503.20"))
        .starts_with("Z1B218_B560_"));
}

#[test]
fn b560_live_planning_requires_30_days_and_enforces_both_size_limits() {
    let dir = tempdir().unwrap();
    let (mut engine, ledger) = engine_with(ExecutionMode::Live, StrategyModel::B560, dir.path());
    engine.telemetry.running = true;
    let (sig, now, _) = feed(&mut engine, 1_796_000_100_000, &[(1400.0, 1480.0, 43_199)]);
    assert_eq!(sig, SignalValue::Armed);
    let plan = |engine: &mut Z1RuntimeEngine, ts| {
        engine.portfolio_cash_usd = dec("450");
        engine.portfolio_uni_mmr = dec("38.8");
        engine.update_portfolio_equity(1252.0, 1252.25, ts);
        engine.portfolio_book.record_snapshot(
            exchange_binance::PortfolioRiskSnapshot {
                equity_usd: dec("1252"),
                uni_mmr: dec("38.8"),
                ..Default::default()
            },
            ts,
        );
        engine.plan_live_buy_action(&ticker(1499.99, ts), dec("1500"), ts)
    };
    assert!(matches!(
        plan(&mut engine, now),
        LiveBuyAction::NoOp(r) if r.starts_with("B560_WARMUP")
    ));
    let (_, end, _) = feed(&mut engine, now, &[(1480.0, 1481.0, 1)]);
    match plan(&mut engine, end) {
        LiveBuyAction::PlaceOrder(approved) => {
            let order = approved.order();
            assert!((dec("0.015")..=dec("0.05")).contains(&order.qty));
            assert!(order.qty * order.price >= dec("20"));
            assert!(order.client_order_id.starts_with("Z1B218_B560_"));
        }
        other => panic!("expected an eligible B-560 buy, got {other:?}"),
    }
    engine.filters.min_notional = dec("100");
    assert!(matches!(
        plan(&mut engine, end),
        LiveBuyAction::NoOp(r) if r.starts_with("B560_SIZE_OUTSIDE_RANGE")
    ));
    engine.filters.min_notional = dec("1");
    engine.config.max_open_qty = dec("0.015");
    assert!(matches!(
        plan(&mut engine, end),
        LiveBuyAction::PlaceOrder(approved) if approved.order().qty == dec("0.015")
    ));
    engine.config.max_open_qty = dec("0.014");
    assert!(matches!(
        plan(&mut engine, end),
        LiveBuyAction::NoOp(r) if r.starts_with("B560_SIZE_OUTSIDE_RANGE")
    ));
    engine.config.max_open_qty = dec("1");
    engine.filters.min_notional = dec("20");
    assert!(matches!(
        plan(&mut engine, end + 90_000),
        LiveBuyAction::NoOp(r) if r.starts_with("B560_WARMUP")
    ));
    assert_eq!(ledger.summary(1500.0).unwrap().open_buy_orders, 0);
}

#[test]
fn inherited_b206_b560_and_retired_b280_b529_lots_keep_their_exact_tp_policies() {
    let dir = tempdir().unwrap();
    let (mut engine, ledger) = engine_with(ExecutionMode::Paper, StrategyModel::B560, dir.path());
    engine.telemetry.running = true;
    let (_s, now, close) = uptrend(&mut engine);
    let _ = engine.on_book_ticker(&ticker(close, now), now);
    let wall = now_ms();
    let entry: f64 = close.round();

    let l560 = seed_filled_lot(
        &ledger,
        "Z1B218_B560_E1_BUY",
        entry,
        0.05,
        StrategyModel::B560.ledger_model_spec(),
        None,
    );
    let l206 = seed_filled_lot(&ledger, "Z1B218_B206_E1_BUY", entry, 0.05, B206_SPEC, None);
    let l280 = seed_filled_lot(
        &ledger,
        "Z1B218_B280_E1_BUY",
        entry,
        0.05,
        B280_LEGACY_SPEC,
        Some(wall - 72 * HOUR_MS),
    );
    let l529_old = seed_filled_lot(
        &ledger,
        "Z1B218_B529_E2_BUY",
        entry,
        0.05,
        B529_LEGACY_SPEC,
        Some(wall - 72 * HOUR_MS),
    );

    let planned = engine.plan_holding_tp_orders(wall);
    let px = |lot: i64| -> f64 {
        planned
            .iter()
            .find(|(id, _)| *id == lot)
            .unwrap_or_else(|| panic!("TP not planned for lot {lot}"))
            .1
            .order()
            .price
            .to_string()
            .parse()
            .unwrap()
    };

    let p560 = net_pct(px(l560), entry);
    let p206 = net_pct(px(l206), entry);
    let p280 = net_pct(px(l280), entry);
    let p529_old = net_pct(px(l529_old), entry);

    // B-560 active lot: 0.80% NET (+0.05% exit buffer = ~0.85%).
    assert!((p560 - 0.85).abs() < 0.08, "B-560 TP {p560:.3}%");
    // Legacy B-280 lot: 1.50% NET (+0.05% exit buffer = ~1.55%).
    assert!((p280 - 1.55).abs() < 0.08, "legacy B-280 TP {p280:.3}%");
    // Legacy B-529 lot held 72h: decayed to 0.60% NET (+0.05% = ~0.65%).
    assert!(
        (p529_old - 0.65).abs() < 0.08,
        "decayed legacy B-529 TP {p529_old:.3}%"
    );
    // Inherited B-206 lot keeps net_dyn.
    assert!(p206 > 0.20 && p206 < 1.30, "B-206 TP {p206:.3}%");

    // Legacy aged B-529 OPEN_TP resting at +1.55% still releases for downward reprice while B-560 is active!
    let tp_1p55 = (entry * 1.0155 * 100.0).round() / 100.0;
    ledger
        .attach_tp_order(
            l529_old,
            &format!("Z1B218_B529_X1_TP{l529_old}"),
            "91",
            tp_1p55,
        )
        .unwrap();
    ledger
        .attach_tp_order(l560, &format!("Z1B218_B560_X2_TP{l560}"), "92", tp_1p55)
        .unwrap();
    let released = engine.plan_decay_tp_reprices(wall);
    let ids: Vec<i64> = released.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, vec![l529_old]);
}

#[test]
fn portfolio_gross_guard_blocks_new_buys_above_5x_equity_across_all_engines() {
    let dir = tempdir().unwrap();
    let (mut engine, _ledger) = engine_with(ExecutionMode::Live, StrategyModel::B560, dir.path());
    let book = Arc::new(PortfolioExposureBook::new());
    engine.portfolio_book = Arc::clone(&book);
    engine.telemetry.running = true;
    let (sig, now, close) = uptrend(&mut engine);
    assert_eq!(sig, SignalValue::Armed);
    let bt = ticker(close, now);
    let mid = (bt.bid + bt.ask) / Decimal::from(2);

    match engine.plan_live_buy_action(&bt, mid, now) {
        LiveBuyAction::NoOp(r) => assert!(r.contains("PORTFOLIO_EQUITY_UNKNOWN"), "{r}"),
        other => panic!("expected equity-unknown block, got {other:?}"),
    }

    engine.portfolio_cash_usd = Decimal::from(500);
    engine.portfolio_uni_mmr = Decimal::from(8);
    engine.update_portfolio_equity(100.0, 100.0, now);
    let risk = |eq: i64, sol: i64| exchange_binance::PortfolioRiskSnapshot {
        equity_usd: Decimal::from(eq),
        uni_mmr: Decimal::from(8),
        positions_usd: [("SOLUSD_PERP".into(), Decimal::from(sol))].into(),
        ..Default::default()
    };
    book.record_snapshot(risk(100, 495), now);
    match engine.plan_live_buy_action(&bt, mid, now) {
        LiveBuyAction::NoOp(r) => assert!(r.contains("PORTFOLIO_5X_LIMIT"), "{r}"),
        other => panic!("expected 5x block, got {other:?}"),
    }

    book.record_snapshot(risk(100, 400), now);
    match engine.plan_live_buy_action(&bt, mid, now) {
        LiveBuyAction::PlaceOrder(_) | LiveBuyAction::ReplaceOrder { .. } => {}
        other => panic!("expected an allowed BUY under the cap, got {other:?}"),
    }
}

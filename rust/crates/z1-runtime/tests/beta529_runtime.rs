//! Multi-model runtime integration: model registry + switching on the SAME portfolio,
//! per-lot TP logic for inherited lots, time-decay TP repricing, entry sizing/tagging, and the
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
const B280_SPEC: &str = "tf30m:rsi_trend_28_50_50";
const B529_SPEC: &str = "tf5m:ema_13_55";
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

/// Portfolio engine on the shared Z1B218 ledger; B-206 is the default logic.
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

/// Piecewise-linear 1m close path ending at `base_ts + n*60s`.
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
fn b529_requires_a_fresh_contiguous_month_of_distinct_closed_bars() {
    let dir = tempdir().unwrap();
    let (mut engine, _) = engine_with(ExecutionMode::Live, StrategyModel::B529, dir.path());
    let (_, now, _) = feed(&mut engine, 1_796_000_100_000, &[(1400.0, 1480.0, 43_199)]);
    assert!(!engine.b529_history_ready(now));
    // Duplicate and late websocket replays may not advance sizing, EMA, or readiness.
    let price = engine.telemetry.last_price;
    feed(&mut engine, now - 120_000, &[(1850.0, 1900.0, 2)]);
    assert_eq!(engine.telemetry.last_price, price);
    assert!(!engine.b529_history_ready(now));
    let (_, end, _) = feed(&mut engine, now, &[(1480.0, 1481.0, 1)]);
    assert!(!engine.b529_history_ready(end - 1));
    assert!(engine.b529_history_ready(end));
    assert!(engine.b529_history_ready(end + 89_999));
    assert!(!engine.b529_history_ready(end + 90_000));
    let (_, after_gap, _) = feed(&mut engine, end + 60_000, &[(1480.0, 1481.0, 1)]);
    assert!(!engine.b529_history_ready(after_gap));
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
fn b529_preset_and_registry_match_owner_spec() {
    let cfg = RuntimeConfig::eth_b529_usdm_default();
    assert_eq!(cfg.symbol, "ETHUSDC");
    assert_eq!(cfg.signal_spec, "tf5m:ema_13_55");
    assert_eq!(cfg.spacing_spec, "inv_convex_0.3_3.2_4.5_0.3_2.0");
    assert_eq!(cfg.tp_spec, "net_decay_1.5_0.30_36");
    assert_eq!(cfg.size_spec.as_deref(), Some("size_prog_0.015_0.05"));
    let defaults = RuntimeConfig::default();
    assert_eq!(cfg.max_open_qty, defaults.max_open_qty);
    assert_eq!(cfg.initial_capital_usdc, defaults.initial_capital_usdc);
    assert_eq!(cfg.max_portfolio_loss_usd, defaults.max_portfolio_loss_usd);
    assert_eq!(cfg.max_order_qty, Some(dec("0.05")));
    assert_eq!(
        cfg.client_prefix, "Z1B218",
        "same portfolio prefix as B-206"
    );
    assert!(cfg.start_paused, "never auto-trades on boot");
    assert!((cfg.max_portfolio_gross_leverage - 5.0).abs() < 1e-12);
    assert_eq!(LedgerStore::model_tag(&cfg.signal_spec), "B529");
    // Legacy B-206 default untouched.
    let legacy = RuntimeConfig::default();
    assert_eq!(legacy.signal_spec, B206_SPEC);
    assert!(legacy.size_spec.is_none());
    assert_eq!(LedgerStore::model_tag(&legacy.signal_spec), "B206");
    // Registry parsing.
    for raw in ["B-529", "b529", "529", " B529 "] {
        assert_eq!(
            StrategyModel::parse(raw),
            Some(StrategyModel::B529),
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
    assert_eq!(StrategyModel::parse("B-281"), None);
    assert_eq!(
        StrategyModel::from_signal_spec(B529_SPEC),
        Some(StrategyModel::B529)
    );
    assert_eq!(
        StrategyModel::from_signal_spec("tf30m:rsi_trend_21_50_50"),
        None
    );
}

#[test]
fn b280_preset_and_registry_match_the_eth_strategy() {
    let cfg = RuntimeConfig::eth_b280_usdm_default();
    assert_eq!(cfg.symbol, "ETHUSDC");
    assert_eq!(cfg.client_prefix, "Z1B218");
    assert!(cfg.start_paused);
    assert_eq!(cfg.signal_spec, B280_SPEC);
    assert_eq!(cfg.spacing_spec, "ewma_logret_30_3.5_1.6_0.1_1.4");
    assert_eq!(cfg.tp_spec, "net_fixed_1.5");
    assert_eq!(cfg.size_spec.as_deref(), Some("size_prog_0.01_0.05"));
    assert_eq!(cfg.max_order_qty, Some(dec("0.05")));
    let defaults = RuntimeConfig::default();
    assert_eq!(cfg.max_open_qty, defaults.max_open_qty);
    assert_eq!(cfg.initial_capital_usdc, defaults.initial_capital_usdc);
    assert_eq!(cfg.max_portfolio_loss_usd, defaults.max_portfolio_loss_usd);
    assert!((cfg.max_portfolio_gross_leverage - 5.0).abs() < 1e-12);
    for raw in ["B-280", "b280", "280", " B280 "] {
        assert_eq!(
            StrategyModel::parse(raw),
            Some(StrategyModel::B280),
            "{raw}"
        );
    }
    assert_eq!(StrategyModel::B280.label(), "B-280");
    assert_eq!(StrategyModel::B280.tag(), "B280");
    let full = format!(
        "{}@{}@{}@{}",
        cfg.signal_spec,
        cfg.spacing_spec,
        cfg.tp_spec,
        cfg.size_spec.unwrap()
    );
    for spec in [B280_SPEC, full.as_str()] {
        assert_eq!(
            StrategyModel::from_signal_spec(spec),
            Some(StrategyModel::B280)
        );
        assert_eq!(LedgerStore::model_tag(spec), "B280");
    }
}

#[test]
fn model_switch_swaps_logic_keeps_portfolio_and_requires_stopped_bot() {
    let dir = tempdir().unwrap();
    let (mut engine, ledger) = engine_with(ExecutionMode::Paper, StrategyModel::B206, dir.path());
    assert_eq!(engine.active_model(), Some(StrategyModel::B206));
    let available = engine.available_models();
    assert_eq!(available.len(), 6);
    for model in [
        StrategyModel::B206,
        StrategyModel::B280,
        StrategyModel::B529,
        StrategyModel::B129,
        StrategyModel::B179,
        StrategyModel::B927,
    ] {
        assert!(available.contains(&model));
    }
    let (cap, prefix, zone_low) = (
        engine.config.max_open_qty,
        engine.config.client_prefix.clone(),
        engine.config.zone_low,
    );

    // Warm the engine on an uptrend (all models are fed in lock-step).
    let (_s, _t, _c) = uptrend(&mut engine);

    // Running -> refuse.
    engine.telemetry.running = true;
    assert!(engine.switch_model(StrategyModel::B280).is_err());
    assert!(engine.switch_model(StrategyModel::B529).is_err());
    assert_eq!(engine.active_model(), Some(StrategyModel::B206));

    // Stopped -> switch, portfolio settings untouched.
    engine.telemetry.running = false;
    engine.switch_model(StrategyModel::B529).unwrap();
    assert_eq!(engine.active_model(), Some(StrategyModel::B529));
    assert_eq!(engine.telemetry.active_model, "B-529");
    assert_eq!(engine.config.signal_spec, B529_SPEC);
    assert_eq!(engine.config.tp_spec, "net_decay_1.5_0.30_36");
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
        "standby B-529 was warm on the uptrend"
    );
    assert_eq!(
        ledger.get_meta("active_model", "").unwrap(),
        "B529",
        "choice persisted"
    );
    assert_eq!(engine.available_models(), available, "can switch back");

    // Same-model switch is a no-op; switch back restores B-206 logic.
    engine.switch_model(StrategyModel::B529).unwrap();
    engine.switch_model(StrategyModel::B206).unwrap();
    assert_eq!(engine.config.signal_spec, B206_SPEC);
    assert_eq!(engine.config.tp_spec, "net_dyn");
    assert!(engine.config.size_spec.is_none());
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "B206");

    // Non-switchable slot (SOL B-428) refuses.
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
    assert!(sol.available_models().is_empty());
    assert!(sol.switch_model(StrategyModel::B280).is_err());
    assert!(sol.switch_model(StrategyModel::B529).is_err());
}

#[test]
fn warm_b280_can_take_over_b529_and_must_resolve_its_buy_before_switching_back() {
    let dir = tempdir().unwrap();
    let (mut engine, ledger) = engine_with(ExecutionMode::Paper, StrategyModel::B529, dir.path());
    let (_, now, close) = uptrend(&mut engine);
    let original = engine.config.clone();
    engine.telemetry.running = false;
    engine.switch_model(StrategyModel::B280).unwrap();
    assert_eq!(engine.telemetry.active_model, "B-280");
    assert_eq!(engine.telemetry.signal_label, "ARMED (+1)");
    assert!((engine.telemetry.effective_tp_pct - 1.5).abs() < 1e-9);
    assert_eq!(engine.config.signal_spec, B280_SPEC);
    assert_eq!(engine.config.tp_spec, "net_fixed_1.5");
    assert_eq!(engine.config.max_open_qty, original.max_open_qty);
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "B280");

    engine.telemetry.running = true;
    let decision = engine.on_book_ticker(&ticker(close, now), now);
    assert!(
        matches!(decision, EngineDecision::SubmitApprovedOrder(_)),
        "got {decision:?}"
    );
    let buys = ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap();
    assert_eq!(buys.len(), 1);
    let lot = &buys[0];
    assert!(lot.client_buy_id.starts_with("Z1B218_B280_"));
    assert_eq!(LedgerStore::model_tag(&lot.model_spec), "B280");
    assert!((0.01..=0.05).contains(&lot.target_qty));

    engine.telemetry.running = false;
    let err = engine.switch_model(StrategyModel::B529).unwrap_err();
    assert!(err.contains("pending BUY"));
    assert_eq!(engine.active_model(), Some(StrategyModel::B280));
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "B280");
    assert_eq!(ledger.summary(close).unwrap().open_buy_orders, 1);

    ledger
        .mark_buy_filled(lot.lot_id, lot.target_qty, lot.target_buy_price, 0.0)
        .unwrap();
    engine.switch_model(StrategyModel::B529).unwrap();
    assert_eq!(engine.config, original);
    assert_eq!(ledger.get_meta("active_model", "").unwrap(), "B529");
    assert_eq!(engine.telemetry.signal_label, "ARMED (+1)");
    assert!(engine
        .format_tp_client_id(lot.lot_id, dec("1503.20"))
        .starts_with("Z1B218_B280_"));
}

#[test]
fn b280_live_planning_requires_30_days_and_enforces_both_size_limits() {
    let dir = tempdir().unwrap();
    let (mut engine, ledger) = engine_with(ExecutionMode::Live, StrategyModel::B280, dir.path());
    engine.telemetry.running = true;
    let (sig, now, _) = feed(&mut engine, 1_796_000_100_000, &[(1400.0, 1480.0, 43_199)]);
    assert_eq!(sig, SignalValue::Armed);
    // Only plan actions against synthetic market and account snapshots.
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
        LiveBuyAction::NoOp(r) if r.starts_with("B280_WARMUP")
    ));
    let (_, end, _) = feed(&mut engine, now, &[(1480.0, 1481.0, 1)]);
    match plan(&mut engine, end) {
        LiveBuyAction::PlaceOrder(approved) => {
            let order = approved.order();
            assert!((dec("0.01")..=dec("0.05")).contains(&order.qty));
            assert!(order.qty * order.price >= dec("20"));
            assert!(order.client_order_id.starts_with("Z1B218_B280_"));
        }
        other => panic!("expected an eligible B-280 buy, got {other:?}"),
    }
    engine.filters.min_notional = dec("100");
    assert!(matches!(
        plan(&mut engine, end),
        LiveBuyAction::NoOp(r) if r.starts_with("B280_SIZE_OUTSIDE_RANGE")
    ));
    // Less than 0.01 ETH of headroom must never produce a partial entry.
    engine.filters.min_notional = dec("1");
    engine.config.max_open_qty = dec("0.01");
    assert!(matches!(
        plan(&mut engine, end),
        LiveBuyAction::PlaceOrder(approved) if approved.order().qty == dec("0.01")
    ));
    engine.config.max_open_qty = dec("0.009");
    assert!(matches!(
        plan(&mut engine, end),
        LiveBuyAction::NoOp(r) if r.starts_with("B280_SIZE_OUTSIDE_RANGE")
    ));
    engine.config.max_open_qty = dec("1");
    engine.filters.min_notional = dec("20");
    assert!(matches!(
        plan(&mut engine, end + 90_000),
        LiveBuyAction::NoOp(r) if r.starts_with("B280_WARMUP")
    ));
    assert_eq!(ledger.summary(1500.0).unwrap().open_buy_orders, 0);
}

#[test]
fn b529_paper_entry_is_sized_tagged_and_not_blocked_by_portfolio_guard() {
    let dir = tempdir().unwrap();
    let (mut engine, ledger) = engine_with(ExecutionMode::Paper, StrategyModel::B529, dir.path());
    engine.telemetry.running = true;
    let (sig, now, close) = uptrend(&mut engine);
    assert_eq!(sig, SignalValue::Armed);
    let decision = engine.on_book_ticker(&ticker(close, now), now);
    assert!(
        matches!(decision, EngineDecision::SubmitApprovedOrder(_)),
        "got {decision:?}"
    );
    let buys = ledger.list_lots(Some(&[LotStatus::OpenBuy])).unwrap();
    assert_eq!(buys.len(), 1);
    let lot = &buys[0];
    assert!(
        lot.client_buy_id.starts_with("Z1B218_B529_"),
        "{}",
        lot.client_buy_id
    );
    assert!(
        lot.target_qty >= 0.015 - 1e-9 && lot.target_qty <= 0.05 + 1e-9,
        "qty {}",
        lot.target_qty
    );
    assert_eq!(LedgerStore::model_tag(&lot.model_spec), "B529");
}

#[test]
fn inherited_lots_keep_their_own_tp_logic_and_b529_time_decay_applies_to_b529_lots() {
    let dir = tempdir().unwrap();
    let (mut engine, ledger) = engine_with(ExecutionMode::Paper, StrategyModel::B529, dir.path());
    engine.telemetry.running = true;
    let (_s, now, close) = uptrend(&mut engine);
    let _ = engine.on_book_ticker(&ticker(close, now), now); // refresh best bid/ask
    let wall = now_ms();

    // Entry at the current price so the maker floor (bid + tick) does not mask the NET target.
    let entry: f64 = close.round();
    // The tagged B-280 entry must override a stale B-529 spec from orphan adoption.
    let l280 = seed_filled_lot(
        &ledger,
        "Z1B218_B280_E1_BUY",
        entry,
        0.05,
        B529_SPEC,
        Some(wall - 72 * HOUR_MS),
    );
    let l206 = seed_filled_lot(&ledger, "Z1B218_B206_E1_BUY", entry, 0.05, B206_SPEC, None);
    let l529_new = seed_filled_lot(&ledger, "Z1B218_B529_E1_BUY", entry, 0.05, B529_SPEC, None);
    let l529_old = seed_filled_lot(
        &ledger,
        "Z1B218_B529_E2_BUY",
        entry,
        0.05,
        B529_SPEC,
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
    let (p206, p_new, p_old) = (
        net_pct(px(l206), entry),
        net_pct(px(l529_new), entry),
        net_pct(px(l529_old), entry),
    );
    let p280 = net_pct(px(l280), entry);
    assert!((p280 - 1.55).abs() < 0.08, "fixed B-280 TP {p280:.3}%");
    assert!(engine
        .format_tp_client_id(l280, dec("1503.20"))
        .starts_with("Z1B218_B280_"));
    // B-529 fresh lot: 1.5% NET target (+0.05% exit-fee buffer).
    assert!((p_new - 1.55).abs() < 0.08, "fresh B-529 TP {p_new:.3}%");
    // B-529 lot held 72h (2 half-lives): 0.30 + 1.2*0.25 = 0.60% NET (+buffer) => clearly lower.
    assert!((p_old - 0.65).abs() < 0.08, "decayed B-529 TP {p_old:.3}%");
    // Inherited B-206 lot keeps net_dyn (<= 1.20% NET cap), NOT the B-529 1.5% target.
    assert!(p206 < 1.30 && p206 > 0.2, "inherited B-206 TP {p206:.3}%");
    assert!(
        p206 < p_new - 0.15,
        "B-206 TP must differ from B-529 fresh TP"
    );
}

#[test]
fn time_decay_reprice_releases_only_stale_b529_tps() {
    let dir = tempdir().unwrap();
    let (mut engine, ledger) = engine_with(ExecutionMode::Live, StrategyModel::B529, dir.path());
    engine.telemetry.running = true;
    let (_s, now, close) = uptrend(&mut engine);
    let _ = engine.on_book_ticker(&ticker(close, now), now);
    let wall = now_ms();
    let entry: f64 = close.round();
    let tp_1p55 = (entry * 1.0155 * 100.0).round() / 100.0;

    // Old B-529 lot resting at the un-decayed 1.55% price -> must be released for repricing.
    let old = seed_filled_lot(
        &ledger,
        "Z1B218_B529_E3_BUY",
        entry,
        0.05,
        B529_SPEC,
        Some(wall - 72 * HOUR_MS),
    );
    ledger
        .attach_tp_order(old, &format!("Z1B218_B529_X1_TP{old}"), "91", tp_1p55)
        .unwrap();
    // Fresh B-529 lot at its correct 1.55% price -> keep.
    let fresh = seed_filled_lot(
        &ledger,
        "Z1B218_B529_E4_BUY",
        entry,
        0.05,
        B529_SPEC,
        Some(wall - 60_000),
    );
    ledger
        .attach_tp_order(fresh, &format!("Z1B218_B529_X2_TP{fresh}"), "92", tp_1p55)
        .unwrap();
    // Inherited B-206 lot resting high -> never touched by the decay logic.
    let l206 = seed_filled_lot(
        &ledger,
        "Z1B218_B206_E4_BUY",
        entry,
        0.05,
        B206_SPEC,
        Some(wall - 72 * HOUR_MS),
    );
    ledger
        .attach_tp_order(l206, &format!("Z1B218_B206_X3_TP{l206}"), "93", tp_1p55)
        .unwrap();
    let l280 = seed_filled_lot(
        &ledger,
        "Z1B218_B280_E4_BUY",
        entry,
        0.05,
        B280_SPEC,
        Some(wall - 72 * HOUR_MS),
    );
    ledger
        .attach_tp_order(l280, &format!("Z1B218_B280_X4_TP{l280}"), "94", tp_1p55)
        .unwrap();

    let released = engine.plan_decay_tp_reprices(wall);
    let ids: Vec<i64> = released.iter().map(|(id, _)| *id).collect();
    assert_eq!(
        ids,
        vec![old],
        "only the stale-high B-529 TP is released, got {ids:?}"
    );
    engine.telemetry.running = false;
    engine.switch_model(StrategyModel::B280).unwrap();
    assert_eq!(engine.plan_decay_tp_reprices(wall), released);

    // 8h cadence: due once per UTC bucket.
    assert!(engine.decay_reprice_due(wall));
    assert!(!engine.decay_reprice_due(wall + 1_000));
    assert!(engine.decay_reprice_due(wall + 9 * HOUR_MS));
}

#[test]
fn portfolio_gross_guard_blocks_new_buys_above_5x_equity_across_all_engines() {
    let dir = tempdir().unwrap();
    let (mut engine, _ledger) = engine_with(ExecutionMode::Live, StrategyModel::B529, dir.path());
    let book = Arc::new(PortfolioExposureBook::new());
    engine.portfolio_book = Arc::clone(&book);
    engine.telemetry.running = true;
    let (sig, now, close) = uptrend(&mut engine);
    assert_eq!(sig, SignalValue::Armed);
    let bt = ticker(close, now);
    let mid = (bt.bid + bt.ask) / Decimal::from(2);

    // 1. Equity unknown -> fail closed.
    match engine.plan_live_buy_action(&bt, mid, now) {
        LiveBuyAction::NoOp(r) => assert!(r.contains("PORTFOLIO_EQUITY_UNKNOWN"), "{r}"),
        other => panic!("expected equity-unknown block, got {other:?}"),
    }

    // 2. Equity 100 USD -> cap 500 USD. Another bot already holds 495 USD -> new ~21 USD buy blocked.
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
    assert!(engine.telemetry.portfolio_gross_leverage > 4.9);
    assert!((engine.telemetry.portfolio_equity_usd - 100.0).abs() < 1e-9);

    // 3. Other bot at 400 USD -> headroom 100 USD -> a ~21 USD buy is allowed.
    book.record_snapshot(risk(100, 400), now);
    match engine.plan_live_buy_action(&bt, mid, now) {
        LiveBuyAction::PlaceOrder(_) | LiveBuyAction::ReplaceOrder { .. } => {}
        other => panic!("expected an allowed BUY under the cap, got {other:?}"),
    }

    // 4. Cap scales with REAL equity: with 1,000 USD equity even a 495 USD book is fine.
    engine.update_portfolio_equity(1000.0, 1000.0, now);
    book.record_snapshot(risk(1000, 495), now);
    assert!(matches!(
        engine.plan_live_buy_action(&bt, mid, now),
        LiveBuyAction::PlaceOrder(_) | LiveBuyAction::ReplaceOrder { .. }
    ));
}

#[test]
fn b529_counts_all_positions_and_pending_orders_at_the_shared_5x_limit() {
    let dir = tempdir().unwrap();
    let (mut engine, _) = engine_with(ExecutionMode::Live, StrategyModel::B529, dir.path());
    engine.telemetry.running = true;
    let (signal, now, _) = uptrend(&mut engine);
    assert_eq!(signal, SignalValue::Armed);
    let mut bt = ticker(1499.99, now);
    bt.ask = dec("1500.01");
    let mid = dec("1500");
    engine.portfolio_cash_usd = dec("450");
    engine.portfolio_uni_mmr = dec("38.8");
    engine.update_portfolio_equity(1252.0, 1252.25, now);
    let book = Arc::clone(&engine.portfolio_book);

    // A healthy per-engine account summary alone cannot authorize a BUY.
    assert!(matches!(
        engine.plan_live_buy_action(&bt, mid, now),
        LiveBuyAction::NoOp(r) if r.starts_with("PORTFOLIO_EQUITY_UNKNOWN")
    ));
    let mut risk = exchange_binance::PortfolioRiskSnapshot {
        equity_usd: dec("1252"),
        uni_mmr: dec("38.8"),
        positions_usd: [
            ("ETHUSDC".into(), dec("700")),
            ("SOLUSD_PERP".into(), dec("60")),
        ]
        .into(),
        ..Default::default()
    };
    book.record_snapshot(risk.clone(), now);
    let incoming = match engine.plan_live_buy_action(&bt, mid, now) {
        LiveBuyAction::PlaceOrder(approved) => approved.order().qty * mid,
        other => panic!("expected an allowed BUY, got {other:?}"),
    };
    assert_eq!(engine.telemetry.portfolio_gross_exposure_usd, 760.0);
    assert_eq!(engine.telemetry.portfolio_equity_usd, 1252.0);

    // 1,252 * 5 - 700 - 60 = 5,500 USD for pending orders plus this BUY.
    let key = (String::from("BTCUSDT"), String::from("manual"));
    let pending = dec("5500") - incoming;
    risk.orders_usd.insert(key.clone(), pending);
    book.record_snapshot(risk.clone(), now);
    assert!(matches!(
        engine.plan_live_buy_action(&bt, mid, now),
        LiveBuyAction::PlaceOrder(_)
    ));
    risk.orders_usd.insert(key, pending + dec("0.01"));
    book.record_snapshot(risk.clone(), now);
    assert!(matches!(
        engine.plan_live_buy_action(&bt, mid, now),
        LiveBuyAction::NoOp(r) if r.starts_with("PORTFOLIO_5X_LIMIT")
    ));

    // A low account-wide uniMMR blocks even with ample headroom and a healthy slot.
    risk.orders_usd.clear();
    risk.uni_mmr = dec("2.49");
    book.record_snapshot(risk, now);
    assert!(matches!(
        engine.plan_live_buy_action(&bt, mid, now),
        LiveBuyAction::NoOp(r) if r.starts_with("PORTFOLIO_MMR_LOW")
    ));
}

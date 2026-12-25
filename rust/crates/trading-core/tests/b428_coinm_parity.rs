use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use rust_decimal::Decimal;
use serde::Deserialize;
use trading_core::{
    compute_coinm_long_pnl_coin, compute_coinm_tp_threshold, compute_safe_order_qty,
    compute_tp_price, create_signal_provider, create_spacing_provider, create_tp_policy, round_up,
    AsymmetricDownsideVolSpacing, Bar, CoreError, ProductType, RsiTrendSignal, SignalProvider,
    SignalValue, SymbolFilters, TpMode,
};

#[derive(Deserialize)]
struct B428GoldenFixture {
    bar_series: Vec<B428BarCase>,
    coinm_threshold_cases: Vec<CoinmThresholdCase>,
    coinm_tp_price_cases: Vec<CoinmTpPriceCase>,
    coinm_pnl_cases: Vec<CoinmPnlCase>,
}

#[derive(Deserialize)]
struct B428BarCase {
    open_time_ms: i64,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: f64,
    close_time_ms: i64,
    expected_rsi_1m: i8,
    expected_rsi_band_1m: i8,
    expected_rsi_30m: i8,
    expected_asym_b428: f64,
    expected_asym_tight: f64,
    expected_asym_default: f64,
}

#[derive(Deserialize)]
struct CoinmThresholdCase {
    open_qty: String,
    contract_size_usd: String,
    cost_basis_coin: String,
    entry_fee_coin: String,
    funding_open_coin: String,
    net_profit_pct: String,
    exit_fee_buffer_pct: String,
    extra_buffer_coin: String,
    include_funding_cost: bool,
    allow_funding_credit_to_reduce_tp: bool,
    expected_threshold: String,
}

#[derive(Deserialize)]
struct CoinmTpPriceCase {
    tp_mode: String,
    avg_entry: String,
    qty: String,
    filled_buy_qty: String,
    raw_buy_fee: String,
    eff_tp_pct: f64,
    tp_net_pct: String,
    tp_fee_buffer_pct: String,
    bid: String,
    expected_tp_price: String,
}

#[derive(Deserialize)]
struct CoinmPnlCase {
    qty: String,
    contract_size_usd: String,
    entry_price: String,
    exit_price: String,
    expected_pnl_coin: String,
}

fn load_b428_fixture() -> B428GoldenFixture {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("tests/fixtures/b428_coinm_golden_parity_v1.json");
    let raw = fs::read_to_string(&path).expect("failed to read b428_coinm_golden_parity_v1.json");
    serde_json::from_str(&raw).expect("failed to parse b428_coinm_golden_parity_v1.json")
}

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

fn solusd_perp_filters() -> SymbolFilters {
    SymbolFilters {
        symbol: "SOLUSD_PERP".into(),
        tick_size: dec("0.01"),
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

#[test]
fn golden_parity_1500_bars_rsi_trend_30m_and_asym_vol_spacing() {
    let fx = load_b428_fixture();
    assert_eq!(fx.bar_series.len(), 1500);

    let mut rsi_1m = create_signal_provider("rsi_trend_21_50_50").expect("rsi_1m");
    let mut rsi_band = create_signal_provider("rsi_trend_14_40_60").expect("rsi_band");
    let mut rsi_30m = create_signal_provider("tf30m:rsi_trend_21_50_50").expect("rsi_30m");
    let mut rsi_30m_full_spec = create_signal_provider(
        "tf30m:rsi_trend_21_50_50@asym_vol_45_2.4_5.0_1.5_4.0@net_fixed_1.5",
    )
    .expect("full B-428 spec");

    let mut asym_b428 = create_spacing_provider("asym_vol_45_2.4_5.0_1.5_4.0").expect("asym_b428");
    let mut asym_tight =
        create_spacing_provider("asym_vol_45_2.4_5.0_0.2_1.4").expect("asym_tight");
    let mut asym_default = create_spacing_provider("asym_vol_45_2.4_5.0").expect("asym_default");

    assert_eq!(rsi_1m.name(), "rsi_trend_21_50_50");
    assert_eq!(rsi_30m.name(), "tf30m:rsi_trend_21_50_50");
    assert_eq!(rsi_30m_full_spec.name(), "tf30m:rsi_trend_21_50_50");
    assert_eq!(asym_b428.name(), "asym_vol_45_2.4_5.0_1.5_4.0");
    assert!((asym_b428.min_spacing_pct() - 1.5).abs() < 1e-12);
    assert!((asym_b428.max_spacing_pct() - 4.0).abs() < 1e-12);
    assert!((asym_tight.min_spacing_pct() - 0.2).abs() < 1e-12);
    assert!((asym_tight.max_spacing_pct() - 1.4).abs() < 1e-12);
    assert!((asym_default.min_spacing_pct() - 0.2).abs() < 1e-12);
    assert!((asym_default.max_spacing_pct() - 1.6).abs() < 1e-12);

    // Warmup default check before any bars: 0.5 * (min + max)
    assert!((asym_b428.current_spacing_pct(0.0) - 2.75).abs() < 1e-12);
    assert!((asym_tight.current_spacing_pct(0.0) - 0.8).abs() < 1e-12);
    assert!((asym_default.current_spacing_pct(0.0) - 0.9).abs() < 1e-12);

    for (idx, row) in fx.bar_series.iter().enumerate() {
        let bar = Bar {
            open_time_ms: row.open_time_ms,
            open: row.open,
            high: row.high,
            low: row.low,
            close: row.close,
            volume: row.volume,
            close_time_ms: row.close_time_ms,
        };

        let s1 = rsi_1m.on_closed_bar(&bar);
        assert_eq!(
            s1.as_i8(),
            row.expected_rsi_1m,
            "rsi_trend_21_50_50 1m mismatch at idx={idx}"
        );

        let sb = rsi_band.on_closed_bar(&bar);
        assert_eq!(
            sb.as_i8(),
            row.expected_rsi_band_1m,
            "rsi_trend_14_40_60 1m mismatch at idx={idx}"
        );

        let s30 = rsi_30m.on_closed_bar(&bar);
        let s30_full = rsi_30m_full_spec.on_closed_bar(&bar);
        assert_eq!(
            s30.as_i8(),
            row.expected_rsi_30m,
            "tf30m:rsi_trend_21_50_50 mismatch at idx={idx} ts={}",
            row.open_time_ms
        );
        assert_eq!(s30_full, s30);

        asym_b428.on_closed_bar(&bar);
        let got_b428 = asym_b428.current_spacing_pct(0.0);
        assert!(
            (got_b428 - row.expected_asym_b428).abs() <= 1e-9,
            "asym_vol_45_2.4_5.0_1.5_4.0 mismatch at idx={idx}: got={got_b428} expected={}",
            row.expected_asym_b428
        );

        asym_tight.on_closed_bar(&bar);
        let got_tight = asym_tight.current_spacing_pct(0.0);
        assert!(
            (got_tight - row.expected_asym_tight).abs() <= 1e-9,
            "asym_vol_45_2.4_5.0_0.2_1.4 mismatch at idx={idx}: got={got_tight} expected={}",
            row.expected_asym_tight
        );

        asym_default.on_closed_bar(&bar);
        let got_def = asym_default.current_spacing_pct(0.0);
        assert!(
            (got_def - row.expected_asym_default).abs() <= 1e-9,
            "asym_vol_45_2.4_5.0 mismatch at idx={idx}: got={got_def} expected={}",
            row.expected_asym_default
        );
    }

    // Verify reset() produces identical deterministic replay
    rsi_30m.reset();
    asym_b428.reset();
    assert!((asym_b428.current_spacing_pct(0.0) - 2.75).abs() < 1e-12);
    for (idx, row) in fx.bar_series.iter().take(120).enumerate() {
        let bar = Bar {
            open_time_ms: row.open_time_ms,
            open: row.open,
            high: row.high,
            low: row.low,
            close: row.close,
            volume: row.volume,
            close_time_ms: row.close_time_ms,
        };
        assert_eq!(
            rsi_30m.on_closed_bar(&bar).as_i8(),
            row.expected_rsi_30m,
            "post-reset rsi_30m mismatch at idx={idx}"
        );
        asym_b428.on_closed_bar(&bar);
        assert!(
            (asym_b428.current_spacing_pct(0.0) - row.expected_asym_b428).abs() <= 1e-9,
            "post-reset asym_b428 mismatch at idx={idx}"
        );
    }
}

#[test]
fn golden_parity_coinm_tp_threshold_tp_price_and_long_pnl() {
    let fx = load_b428_fixture();
    let sol_filters = solusd_perp_filters();
    sol_filters.validate().expect("valid SOLUSD_PERP filters");

    let rel_tol = Decimal::new(1, 20); // >= 20 significant decimal digits parity across 96-bit Decimal vs Python 28-digit Decimal
    let abs_tol = Decimal::new(1, 20);

    for (idx, c) in fx.coinm_threshold_cases.iter().enumerate() {
        let got = compute_coinm_tp_threshold(
            dec(&c.open_qty),
            dec(&c.cost_basis_coin),
            dec(&c.entry_fee_coin),
            dec(&c.funding_open_coin),
            dec(&c.contract_size_usd),
            dec(&c.net_profit_pct),
            dec(&c.exit_fee_buffer_pct),
            dec(&c.extra_buffer_coin),
            c.include_funding_cost,
            c.allow_funding_credit_to_reduce_tp,
        )
        .expect("compute_coinm_tp_threshold")
        .expect("positive open_qty must yield Some threshold");
        let expected = dec(&c.expected_threshold);
        let rel_err = (got - expected).abs() / expected.abs().max(Decimal::ONE);
        assert!(
            rel_err <= rel_tol,
            "COIN-M threshold mismatch at case {idx}: got={got} expected={expected} rel_err={rel_err}"
        );
        assert_eq!(
            round_up(got, dec("0.01")).unwrap(),
            round_up(expected, dec("0.01")).unwrap(),
            "COIN-M tick-rounded threshold mismatch at case {idx}"
        );
    }

    let policy_b428 = create_tp_policy("net_fixed_1.5").expect("net_fixed_1.5");
    assert!((policy_b428.target_net_pct(2.5, 0.5, 0.0) - 1.5).abs() < 1e-12);

    for (idx, c) in fx.coinm_tp_price_cases.iter().enumerate() {
        let mode = match c.tp_mode.as_str() {
            "net_dyn" => TpMode::NetDyn,
            "fixed" => TpMode::Fixed,
            other => panic!("unexpected tp_mode {other}"),
        };
        let got_tp = compute_tp_price(
            &sol_filters,
            mode,
            &policy_b428,
            dec(&c.avg_entry),
            dec(&c.qty),
            dec(&c.filled_buy_qty),
            dec(&c.raw_buy_fee),
            c.eff_tp_pct,
            dec(&c.tp_net_pct),
            dec(&c.tp_fee_buffer_pct),
            dec(&c.bid),
        )
        .expect("compute_tp_price COIN-M");
        assert_eq!(
            got_tp,
            dec(&c.expected_tp_price),
            "COIN-M TP price mismatch at case {idx}"
        );

        // Fundamental net-profit invariant: selling at got_tp guarantees net SOL profit >= target %
        let q = dec(&c.qty);
        let cs = dec("10");
        let cost_basis = (q * cs) / dec(&c.avg_entry);
        let exit_basis = (q * cs) / got_tp;
        let pro_rata_buy_fee = dec(&c.raw_buy_fee) * (q / dec(&c.filled_buy_qty));
        let exit_fee = exit_basis * dec(&c.tp_fee_buffer_pct) / Decimal::from(100);
        let net_coin = (cost_basis - exit_basis) - pro_rata_buy_fee - exit_fee;
        let required_net_coin = cost_basis * dec(&c.tp_net_pct) / Decimal::from(100);
        assert!(
            net_coin >= required_net_coin,
            "COIN-M net profit invariant breached at case {idx}: net={net_coin} < req={required_net_coin}"
        );
    }

    for (idx, c) in fx.coinm_pnl_cases.iter().enumerate() {
        let qty = dec(&c.qty);
        let cs = dec(&c.contract_size_usd);
        let entry = dec(&c.entry_price);
        let exit = dec(&c.exit_price);
        let expected = dec(&c.expected_pnl_coin);

        let got_fn = compute_coinm_long_pnl_coin(qty, cs, entry, exit).expect("pnl fn");
        let got_pt = ProductType::CoinM {
            contract_size_usd: cs,
        }
        .long_pnl(qty, entry, exit)
        .expect("pnl product_type");

        assert_eq!(got_fn, got_pt);
        assert!(
            (got_fn - expected).abs() <= abs_tol,
            "COIN-M PnL mismatch at case {idx}: got={got_fn} expected={expected}"
        );
    }
}

#[test]
fn coinm_notional_safe_order_qty_and_validation_guards() {
    let sol = solusd_perp_filters();

    // Notional is contracts * contract_size_usd, completely independent of SOL price
    assert_eq!(sol.quote_notional(dec("1"), dec("85.00")), dec("10"));
    assert_eq!(sol.quote_notional(dec("30"), dec("250.00")), dec("300"));
    assert_eq!(
        ProductType::UsdM.quote_notional(dec("0.031"), dec("1400.00")),
        dec("43.400")
    );

    // Safe order quantity NEVER divides $10 by SOL price across extreme price levels ($8 -> $500)
    for px in ["8.00", "85.00", "135.50", "500.00"] {
        let q_manual = compute_safe_order_qty(dec(px), &sol, dec("1"), dec("10"), false).unwrap();
        assert_eq!(q_manual, dec("1"), "manual qty mismatch at SOL=${px}");

        let q_auto_10 = compute_safe_order_qty(dec(px), &sol, dec("1"), dec("10"), true).unwrap();
        assert_eq!(q_auto_10, dec("1"), "auto $10 qty mismatch at SOL=${px}");

        let q_auto_25 = compute_safe_order_qty(dec(px), &sol, dec("1"), dec("25"), true).unwrap();
        assert_eq!(q_auto_25, dec("3"), "auto $25 qty mismatch at SOL=${px}");

        let q_sub_min =
            compute_safe_order_qty(dec(px), &sol, dec("0.2"), dec("10"), false).unwrap();
        assert_eq!(
            q_sub_min,
            dec("1"),
            "sub-min qty clamp mismatch at SOL=${px}"
        );
    }

    // Division-by-zero & invalid parameter guards
    assert!(matches!(
        compute_coinm_long_pnl_coin(dec("1"), dec("10"), dec("0"), dec("100")),
        Err(CoreError::InvalidParameter(_))
    ));
    assert!(matches!(
        compute_coinm_long_pnl_coin(dec("1"), dec("10"), dec("100"), dec("0")),
        Err(CoreError::InvalidParameter(_))
    ));
    assert!(matches!(
        compute_coinm_long_pnl_coin(dec("1"), dec("0"), dec("100"), dec("110")),
        Err(CoreError::InvalidParameter(_))
    ));
    assert_eq!(
        compute_coinm_long_pnl_coin(dec("0"), dec("10"), dec("100"), dec("110")).unwrap(),
        Decimal::ZERO
    );
    assert_eq!(
        compute_coinm_tp_threshold(
            dec("0"),
            dec("0.1"),
            dec("0"),
            dec("0"),
            dec("10"),
            dec("1.5"),
            dec("0.05"),
            dec("0"),
            false,
            false
        )
        .unwrap(),
        None
    );
    // Fee consuming entire cost basis -> non-positive denominator must fail closed
    assert!(matches!(
        compute_coinm_tp_threshold(
            dec("1"),
            dec("0.1"),
            dec("0.1"),
            dec("0"),
            dec("10"),
            dec("1.5"),
            dec("0.05"),
            dec("0"),
            false,
            false
        ),
        Err(CoreError::NumericInvariant(_))
    ));
    assert!(RsiTrendSignal::new(1, 50.0, 50.0, None).is_err());
    assert!(RsiTrendSignal::new(21, 60.0, 40.0, None).is_err());
    assert!(AsymmetricDownsideVolSpacing::new(4, 2.4, 5.0, 1.5, 4.0, None).is_err());
    assert!(AsymmetricDownsideVolSpacing::new(45, 2.4, 5.0, 4.0, 1.5, None).is_err());
}

#[test]
fn rsi_trend_edge_cases_flat_all_gains_and_all_losses() {
    let mk = |idx: i64, close: f64| Bar {
        open_time_ms: idx * 60_000,
        open: close,
        high: close,
        low: close,
        close,
        volume: 10.0,
        close_time_ms: idx * 60_000 + 59_999,
    };

    // Flat prices: avg_gain == 0 && avg_loss == 0 => RSI == 50.0 => Neutral (0)
    let mut flat = RsiTrendSignal::new(5, 50.0, 50.0, None).unwrap();
    for i in 0..10 {
        assert_eq!(flat.on_closed_bar(&mk(i, 100.0)), SignalValue::Neutral);
    }
    assert!((flat.rsi().unwrap() - 50.0).abs() < 1e-12);

    // Strictly rising prices: avg_loss == 0, avg_gain > 0 => RSI == 100.0 => Armed (+1)
    let mut up = RsiTrendSignal::new(5, 50.0, 50.0, None).unwrap();
    for i in 0..5 {
        assert_eq!(
            up.on_closed_bar(&mk(i, 100.0 + i as f64)),
            SignalValue::Neutral
        );
    }
    assert_eq!(up.on_closed_bar(&mk(5, 105.0)), SignalValue::Armed);
    assert!((up.rsi().unwrap() - 100.0).abs() < 1e-12);

    // Strictly falling prices: avg_gain == 0, avg_loss > 0 => RSI == 0.0 => Paused (-1)
    let mut dn = RsiTrendSignal::new(5, 50.0, 50.0, None).unwrap();
    for i in 0..5 {
        assert_eq!(
            dn.on_closed_bar(&mk(i, 200.0 - i as f64)),
            SignalValue::Neutral
        );
    }
    assert_eq!(dn.on_closed_bar(&mk(5, 195.0)), SignalValue::Paused);
    assert!((dn.rsi().unwrap() - 0.0).abs() < 1e-12);

    // Default `rsi_trend` shorthand alias resolves to period 14, 50/50
    let default_sig = create_signal_provider("rsi_trend").unwrap();
    assert_eq!(default_sig.name(), "rsi_trend_14_50_50");
}

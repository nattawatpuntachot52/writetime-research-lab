//! Beta-927 component parity: Rust trading-core vs Python reference providers (`lgb154.py`).
//!
//! Fixture generated from real Binance Vision ETHUSDT 1m bars + crash/rebound stress bars.

use std::fs;
use std::path::PathBuf;

use serde::Deserialize;
use trading_core::{
    create_signal_provider, create_size_provider, create_spacing_provider, create_tp_policy, Bar,
};

#[derive(Deserialize)]
struct ModelSpecs {
    signal_spec: String,
    spacing_spec: String,
    tp_spec: String,
    size_spec: String,
}

#[derive(Deserialize)]
struct TpCase {
    entry_sp: f64,
    rho: f64,
    hold_h: f64,
    live_sp: Option<f64>,
    expected: f64,
}

#[derive(Deserialize)]
struct Row {
    t: i64,
    o: f64,
    h: f64,
    l: f64,
    c: f64,
    v: f64,
    ct: i64,
    sig: i8,
    sp0: f64,
    sp35: f64,
    sp85: f64,
    sz: f64,
}

#[derive(Deserialize)]
struct Fixture {
    b927: ModelSpecs,
    tp_cases: Vec<TpCase>,
    size_edge_cases: Vec<[f64; 2]>,
    bars: Vec<Row>,
}

fn load() -> Fixture {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("../../fixtures/beta927_parity_v1.json");
    let raw = fs::read_to_string(&path).expect("read beta927_parity_v1.json");
    serde_json::from_str(&raw).expect("parse beta927_parity_v1.json")
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn beta927_matches_python_bar_by_bar_across_signal_spacing_tp_and_size() {
    let fx = load();
    assert!(fx.bars.len() >= 1500);

    let mut sig = create_signal_provider(&fx.b927.signal_spec).expect("b927 signal");
    let mut sp = create_spacing_provider(&fx.b927.spacing_spec).expect("b927 spacing");
    let mut sz = create_size_provider(&fx.b927.size_spec).expect("b927 size");
    let tp = create_tp_policy(&fx.b927.tp_spec).expect("b927 tp");

    assert!((tp.rho_accel_gain - 2.5).abs() < 1e-12);
    assert!((tp.inv_relief_factor - 0.25).abs() < 1e-12);

    // Exhaustive net_vdecay matrix: entry spacing x rho x hold hours x live spacing
    for (idx, tc) in fx.tp_cases.iter().enumerate() {
        let got = tp.target_net_pct_with_live_spacing(tc.entry_sp, tc.rho, tc.hold_h, tc.live_sp);
        assert!(
            close(got, tc.expected),
            "B-927 net_vdecay mismatch at case #{idx}: rust={got} py={}",
            tc.expected
        );
    }

    let (mut armed, mut paused) = (0usize, 0usize);
    for (i, r) in fx.bars.iter().enumerate() {
        let bar = Bar {
            open_time_ms: r.t,
            open: r.o,
            high: r.h,
            low: r.l,
            close: r.c,
            volume: r.v,
            close_time_ms: r.ct,
        };
        let s = sig.on_closed_bar(&bar).as_i8();
        sp.on_closed_bar(&bar);
        sz.on_closed_bar(&bar);

        assert_eq!(s, r.sig, "B-927 signal mismatch at bar #{i}");
        match s {
            1 => armed += 1,
            -1 => paused += 1,
            _ => {}
        }
        let gsp0 = sp.current_spacing_pct(0.0);
        let gsp35 = sp.current_spacing_pct(0.35);
        let gsp85 = sp.current_spacing_pct(0.85);
        assert!(
            close(gsp0, r.sp0),
            "B-927 spacing(0.0) mismatch at bar #{i}: rust={gsp0} py={}",
            r.sp0
        );
        assert!(
            close(gsp35, r.sp35),
            "B-927 spacing(0.35) mismatch at bar #{i}: rust={gsp35} py={}",
            r.sp35
        );
        assert!(
            close(gsp85, r.sp85),
            "B-927 spacing(0.85) mismatch at bar #{i}: rust={gsp85} py={}",
            r.sp85
        );
        let gsz = sz.compute_order_qty(r.c, 0.0);
        assert!(
            close(gsz, r.sz),
            "B-927 size mismatch at bar #{i}: rust={gsz} py={}",
            r.sz
        );
    }

    for [px, exp] in &fx.size_edge_cases {
        let got = sz.compute_order_qty(*px, 0.0);
        assert!(
            close(got, *exp),
            "B-927 edge size px={px}: rust={got} py={exp}"
        );
    }

    assert!(
        armed > 0 && paused > 0,
        "expected both armed and paused regimes"
    );
}

#[test]
fn beta927_full_spec_and_invalid_params() {
    let full = "tf5m:choppiness_grid_20_50@asym_convex_0.1_1.8_4.2_3.0_0.1_1.4@net_vdecay_1.8_0.35_1.8_0.22_20@size_usd_35_0.01_0.05";
    let p: Vec<&str> = full.split('@').collect();
    assert_eq!(
        create_signal_provider(full).unwrap().name(),
        "tf5m:choppiness_grid_20_50"
    );
    let sp = create_spacing_provider(p[1]).unwrap();
    assert!((sp.min_spacing_pct() - 0.1).abs() < 1e-12);
    assert!((sp.max_spacing_pct() - 1.4).abs() < 1e-12);
    let tp = create_tp_policy(p[2]).unwrap();
    assert!((tp.decay_halflife_hours - 20.0).abs() < 1e-12);
    assert!((tp.decay_floor_pct - 0.22).abs() < 1e-12);
    assert!((tp.rho_accel_gain - 2.5).abs() < 1e-12);
    let sz = create_size_provider(p[3]).unwrap();
    assert!((sz.min_order_qty() - 0.01).abs() < 1e-12);
    assert!((sz.max_order_qty() - 0.05).abs() < 1e-12);

    // Invalid params rejected cleanly
    assert!(create_signal_provider("choppiness_grid_4_50").is_err());
    assert!(create_signal_provider("choppiness_grid_20_19").is_err());
    assert!(create_signal_provider("choppiness_grid_20_81").is_err());
    assert!(create_spacing_provider("asym_convex_0_1.8_4.2_3.0").is_err());
    assert!(create_spacing_provider("asym_convex_0.1_-1_4.2_3.0").is_err());
    assert!(create_spacing_provider("asym_convex_0.1_1.8_4.2_3.0_1.5_0.5").is_err());
    assert!(create_tp_policy("net_vdecay_0_0.35_1.8_0.22_20").is_err());
    assert!(create_tp_policy("net_vdecay_1.8_0.35_1.8_0.40_20").is_err());
    assert!(create_tp_policy("net_vdecay_1.8_0.35_1.8_0.22_0.5").is_err());
}

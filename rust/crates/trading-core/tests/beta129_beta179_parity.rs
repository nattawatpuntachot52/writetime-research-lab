//! Beta-129 and Beta-179 component parity: Rust trading-core vs Python reference providers (`lgb154.py`).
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
    tp_net_pct: f64,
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
    sig129: i8,
    sig179: i8,
    sp129: f64,
    sp179: f64,
    sz129: f64,
    sz179: f64,
}

#[derive(Deserialize)]
struct Fixture {
    b129: ModelSpecs,
    b179: ModelSpecs,
    size_edge_cases: Vec<[f64; 3]>,
    bars: Vec<Row>,
}

fn load() -> Fixture {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("../../fixtures/beta129_beta179_parity_v1.json");
    let raw = fs::read_to_string(&path).expect("read beta129_beta179_parity_v1.json");
    serde_json::from_str(&raw).expect("parse beta129_beta179_parity_v1.json")
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn beta129_and_beta179_match_python_bar_by_bar() {
    let fx = load();
    assert!(fx.bars.len() >= 1500);

    let mut sig129 = create_signal_provider(&fx.b129.signal_spec).expect("b129 signal");
    let mut sp129 = create_spacing_provider(&fx.b129.spacing_spec).expect("b129 spacing");
    let mut sz129 = create_size_provider(&fx.b129.size_spec).expect("b129 size");
    let tp129 = create_tp_policy(&fx.b129.tp_spec).expect("b129 tp");

    let mut sig179 = create_signal_provider(&fx.b179.signal_spec).expect("b179 signal");
    let mut sp179 = create_spacing_provider(&fx.b179.spacing_spec).expect("b179 spacing");
    let mut sz179 = create_size_provider(&fx.b179.size_spec).expect("b179 size");
    let tp179 = create_tp_policy(&fx.b179.tp_spec).expect("b179 tp");

    assert!(close(
        tp129.target_net_pct(1.0, 0.0, 0.0),
        fx.b129.tp_net_pct
    ));
    assert!(close(
        tp179.target_net_pct(0.4, 0.0, 0.0),
        fx.b179.tp_net_pct
    ));

    let (mut armed129, mut paused129, mut neutral129) = (0usize, 0usize, 0usize);
    let (mut armed179, mut paused179) = (0usize, 0usize);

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
        let s129 = sig129.on_closed_bar(&bar).as_i8();
        sp129.on_closed_bar(&bar);
        sz129.on_closed_bar(&bar);

        let s179 = sig179.on_closed_bar(&bar).as_i8();
        sp179.on_closed_bar(&bar);
        sz179.on_closed_bar(&bar);

        assert_eq!(s129, r.sig129, "B-129 signal mismatch at bar #{i}");
        assert_eq!(s179, r.sig179, "B-179 signal mismatch at bar #{i}");
        match s129 {
            1 => armed129 += 1,
            -1 => paused129 += 1,
            _ => neutral129 += 1,
        }
        match s179 {
            1 => armed179 += 1,
            -1 => paused179 += 1,
            _ => {}
        }
        let gsp129 = sp129.current_spacing_pct(0.0);
        let gsp179 = sp179.current_spacing_pct(0.0);
        assert!(
            close(gsp129, r.sp129),
            "B-129 spacing mismatch at bar #{i}: rust={gsp129} py={}",
            r.sp129
        );
        assert!(
            close(gsp179, r.sp179),
            "B-179 spacing mismatch at bar #{i}: rust={gsp179} py={}",
            r.sp179
        );
        let gsz129 = sz129.compute_order_qty(r.c, 0.0);
        let gsz179 = sz179.compute_order_qty(r.c, 0.0);
        assert!(
            close(gsz129, r.sz129),
            "B-129 size mismatch at bar #{i}: rust={gsz129} py={}",
            r.sz129
        );
        assert!(
            close(gsz179, r.sz179),
            "B-179 size mismatch at bar #{i}: rust={gsz179} py={}",
            r.sz179
        );
    }

    for [px, exp129, exp179] in &fx.size_edge_cases {
        let got129 = sz129.compute_order_qty(*px, 0.0);
        let got179 = sz179.compute_order_qty(*px, 0.0);
        assert!(
            close(got129, *exp129),
            "B-129 edge size px={px}: rust={got129} py={exp129}"
        );
        assert!(
            close(got179, *exp179),
            "B-179 edge size px={px}: rust={got179} py={exp179}"
        );
    }

    assert!(armed129 > 0 && paused129 > 0 && neutral129 > 0);
    assert!(armed179 > 0 && paused179 > 0);
}

#[test]
fn beta129_and_beta179_full_specs_and_invalid_params() {
    let spec129 = "rsi_trend_28_50_50@fixed_1.0@net_fixed_4.0@size_usd_85";
    let p129: Vec<&str> = spec129.split('@').collect();
    assert_eq!(
        create_signal_provider(spec129).unwrap().name(),
        "rsi_trend_28_50_50"
    );
    assert!(
        (create_spacing_provider(p129[1])
            .unwrap()
            .current_spacing_pct(0.0)
            - 1.0)
            .abs()
            < 1e-12
    );
    assert!(
        (create_tp_policy(p129[2])
            .unwrap()
            .target_net_pct(1.0, 0.0, 0.0)
            - 4.0)
            .abs()
            < 1e-12
    );
    let sz129 = create_size_provider(p129[3]).unwrap();
    assert!((sz129.min_order_qty() - 0.005).abs() < 1e-12);
    assert!((sz129.max_order_qty() - 0.250).abs() < 1e-12);

    let spec179 = "reynolds_lam_30_0.45@fixed_0.40@net_fixed_1.0@size_usd_25_0.005_0.03";
    let p179: Vec<&str> = spec179.split('@').collect();
    assert_eq!(
        create_signal_provider(spec179).unwrap().name(),
        "reynolds_lam_30_0.45"
    );
    assert!(
        (create_spacing_provider(p179[1])
            .unwrap()
            .current_spacing_pct(0.0)
            - 0.40)
            .abs()
            < 1e-12
    );
    assert!(
        (create_tp_policy(p179[2])
            .unwrap()
            .target_net_pct(0.4, 0.0, 0.0)
            - 1.0)
            .abs()
            < 1e-12
    );
    let sz179 = create_size_provider(p179[3]).unwrap();
    assert!((sz179.min_order_qty() - 0.005).abs() < 1e-12);
    assert!((sz179.max_order_qty() - 0.030).abs() < 1e-12);

    // Invalid params rejected cleanly
    assert!(create_signal_provider("reynolds_lam_4_0.45").is_err());
    assert!(create_signal_provider("reynolds_lam_30_0").is_err());
    assert!(create_signal_provider("reynolds_lam_30_-0.1").is_err());
    assert!(create_size_provider("size_usd_0").is_err());
    assert!(create_size_provider("size_usd_-25").is_err());
    assert!(create_size_provider("size_usd_85_0.05_0.01").is_err());
}

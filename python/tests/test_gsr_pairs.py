"""Unit, causality, accounting, pass-only storage, and CLI tests for GSR Pairs Alpha Mining."""

from __future__ import annotations

import contextlib
import importlib.util
import io
import json
import math
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path
from unittest.mock import patch

REPO_ROOT = Path(__file__).resolve().parents[2]
PYTHON_SRC = REPO_ROOT / "python"
if str(PYTHON_SRC) not in sys.path:
    sys.path.insert(0, str(PYTHON_SRC))

from alpha_mining.ml.surrogate_search import extract_alpha_features  # noqa: E402
from alpha_mining.research.alpha_backtest import AlphaBacktestOptions  # noqa: E402
from alpha_mining.research.alpha_innovator import generate_novel_alpha_specs  # noqa: E402
from alpha_mining.research.alpha_signals import TIMEFRAME_MS, build_positions  # noqa: E402
from alpha_mining.research.alpha_spec import (  # noqa: E402
    GSR_HEDGE_MODES,
    GSR_SIZE_MODES,
    GSR_SPLIT_MODES,
    GSR_TWO_LEG_FAMILIES,
    parse_spec,
)
from alpha_mining.research.alpha_store import AlphaModelStore, spec_key_hash  # noqa: E402
from alpha_mining.research.gsr_pairs import (  # noqa: E402
    DEFAULT_GSR_DAYS_BY_TIMEFRAME,
    PairBrokerSpecs,
    PairSeries,
    build_gsr_ladder_context,
    build_gsr_positions,
    compute_causal_hedge_weights,
    compute_causal_size_scalars,
    load_gsr_pair_series,
    run_gsr_pairs_backtest,
    with_generic_venue_costs,
)
from alpha_mining.research.portal_hub import humanize_alpha_model  # noqa: E402


def _make_synthetic_pair(
    n: int = 320,
    tf: str = "1h",
    *,
    specs: PairBrokerSpecs | None = None,
) -> PairSeries:
    tf_ms = TIMEFRAME_MS[tf]
    # 2025-01-06T00:00:00Z is Monday
    t0 = int(datetime(2025, 1, 6, 0, 0, tzinfo=timezone.utc).timestamp() * 1000)
    ts: list[int] = []
    ao, ah, al, ac, av, asp = [], [], [], [], [], []
    bo, bh, bl, bc, bv, bsp = [], [], [], [], [], []
    pa = 3000.0
    pb = 36.0
    for i in range(n):
        # Common precious-metals factor (Silver has ~2x volatility of Gold) + mean-reverting ratio spread
        factor = 0.004 * math.sin(i / 6.0) + 0.002 * math.cos(i / 13.0)
        spread_osc = 0.006 * math.sin(i / 5.0)
        na = pa * math.exp(factor + 0.5 * spread_osc)
        nb = pb * math.exp(2.0 * factor - 0.5 * spread_osc)
        ts.append(t0 + i * tf_ms)
        ao.append(pa)
        ah.append(max(pa, na) * 1.001)
        al.append(min(pa, na) * 0.999)
        ac.append(na)
        av.append(120.0)
        asp.append(28.0)

        bo.append(pb)
        bh.append(max(pb, nb) * 1.002)
        bl.append(min(pb, nb) * 0.998)
        bc.append(nb)
        bv.append(90.0)
        bsp.append(50.0)
        pa, pb = na, nb
    return PairSeries(
        t=tuple(ts),
        a_o=tuple(ao),
        a_h=tuple(ah),
        a_l=tuple(al),
        a_c=tuple(ac),
        a_v=tuple(av),
        a_sp=tuple(asp),
        b_o=tuple(bo),
        b_h=tuple(bh),
        b_l=tuple(bl),
        b_c=tuple(bc),
        b_v=tuple(bv),
        b_sp=tuple(bsp),
        tf_ms=tf_ms,
        broker_specs=specs or PairBrokerSpecs(),
    )


class TestGsrPairsEngineAndCausality(unittest.TestCase):
    def test_hedge_weights_are_strictly_causal_and_gross_exposure_1x(self) -> None:
        pair = _make_synthetic_pair(280, tf="1h")
        cut = 180
        pref = pair.truncate(cut)
        for mode in GSR_HEDGE_MODES:
            wa_full, wb_full = compute_causal_hedge_weights(pair, hedge_mode=mode, hedge_window=60)
            wa_pref, wb_pref = compute_causal_hedge_weights(pref, hedge_mode=mode, hedge_window=60)
            self.assertEqual(wa_full[:cut], wa_pref, f"lookahead in w_a for {mode}")
            self.assertEqual(wb_full[:cut], wb_pref, f"lookahead in w_b for {mode}")
            for i in range(len(pair)):
                self.assertAlmostEqual(wa_full[i] + wb_full[i], 1.0, places=12)
                self.assertGreaterEqual(wa_full[i], 0.20 - 1e-12)
                self.assertLessEqual(wa_full[i], 0.80 + 1e-12)

        # Since Silver has ~2x Gold volatility in _make_synthetic_pair, vol-aware hedge modes weight Gold > Silver.
        for hm in ("vol_parity", "ols_beta", "min_var", "tls_pca", "atr_parity", "kalman_beta"):
            wa_hm, _ = compute_causal_hedge_weights(pair, hedge_mode=hm, hedge_window=60)
            self.assertGreater(wa_hm[-1], 0.55, f"expected Gold weight > 0.55 for {hm}, got {wa_hm[-1]}")
        wa_dn, _ = compute_causal_hedge_weights(pair, hedge_mode="dollar_neutral", hedge_window=60)
        self.assertAlmostEqual(wa_dn[-1], 0.50, places=12)

        # Symmetry invariant: tls_pca must be exactly invariant to swapping legs A <-> B!
        swapped = PairSeries(
            t=pair.t,
            a_o=pair.b_o, a_h=pair.b_h, a_l=pair.b_l, a_c=pair.b_c, a_v=pair.b_v, a_sp=pair.b_sp,
            b_o=pair.a_o, b_h=pair.a_h, b_l=pair.a_l, b_c=pair.a_c, b_v=pair.a_v, b_sp=pair.a_sp,
            tf_ms=pair.tf_ms, broker_specs=pair.broker_specs,
        )
        wa_orig, wb_orig = compute_causal_hedge_weights(pair, hedge_mode="tls_pca", hedge_window=60)
        wa_swap, wb_swap = compute_causal_hedge_weights(swapped, hedge_mode="tls_pca", hedge_window=60)
        for i in range(len(pair)):
            self.assertAlmostEqual(wa_orig[i], wb_swap[i], places=10)
            self.assertAlmostEqual(wb_orig[i], wa_swap[i], places=10)

    def test_dynamic_risk_sizing_and_two_leg_families_are_strictly_causal(self) -> None:
        pair = _make_synthetic_pair(300, tf="1h")
        cut = 210
        pref = pair.truncate(cut)

        # 1. All 4 dynamic risk-sizing modes are strictly causal & bounded in [min_size, 1.0].
        wa_full, wb_full = compute_causal_hedge_weights(pair, hedge_mode="ols_beta", hedge_window=60)
        wa_pref, wb_pref = compute_causal_hedge_weights(pref, hedge_mode="ols_beta", hedge_window=60)
        for sm in GSR_SIZE_MODES:
            s_full = compute_causal_size_scalars(
                pair, wa_full, wb_full, size_mode=sm, size_window=60, target_vol_ann=8.0, min_size=0.25
            )
            s_pref = compute_causal_size_scalars(
                pref, wa_pref, wb_pref, size_mode=sm, size_window=60, target_vol_ann=8.0, min_size=0.25
            )
            self.assertEqual(s_full[:cut], s_pref, f"lookahead in size_mode={sm}")
            for val in s_full:
                self.assertGreaterEqual(val, 0.25 - 1e-12)
                self.assertLessEqual(val, 1.0 + 1e-12)

        # 2. All 12 native 2-leg venue-agnostic strategy families (incl. Physics, Nuclear & Modern Math) are strictly causal & respect direction masks.
        family_params = {
            "gsr_coint_residual": {"estimator": "ols", "window": 60, "z_entry": 1.6, "z_exit": 0.2, "min_corr": 0.3},
            "gsr_regime_switch": {"estimator": "ols", "window": 60, "z_entry": 1.6, "z_exit": 0.2, "corr_min": 0.3, "vol_shock_max": 2.0, "shock_mode": "flat"},
            "gsr_shock_overreaction": {"shock_bars": 3, "window": 60, "z_entry": 1.6, "z_exit": 0.2, "min_corr": 0.3, "max_hold": 16},
            "gsr_vol_spread_divergence": {"vol_window": 20, "z_window": 60, "mom_window": 20, "vol_z_entry": 1.0, "mom_z_entry": 0.8, "max_hold": 20, "mode": "fade_blowoff"},
            "gsr_squeeze_breakout": {"window": 20, "bb_mult": 2.0, "kc_mult": 1.5, "min_squeeze": 3, "mom_window": 12, "exit_bars": 20},
            "gsr_macro_percentile_grid": {"window": 90, "entry_pct": 0.15, "exit_pct": 0.48, "min_corr": 0.2},
            "gsr_cross_leg_momentum": {"mom_window": 16, "vol_window": 40, "entry_th": 1.0, "exit_th": 0.15, "max_hold": 20, "mode": "relative_trend"},
            "gsr_session_orb": {"open_hour_utc": 7, "or_bars": 3, "eod_hour_utc": 20, "buffer_atr": 0.1, "max_hold": 12, "mode": "breakout"},
            "gsr_carry_regime_trend": {"fast": 10, "slow": 36, "drift_window": 36, "long_tstat": 1.0, "short_hurdle_mult": 1.3, "exit_tstat": 0.2},
            "gsr_nuclear_decay_cascade": {"window": 60, "fast_vol_win": 14, "z_entry": 1.5, "z_exit": 0.2, "k_crit": 1.4, "min_halflife": 1.5, "max_halflife": 45.0, "mode": "subcritical_scram"},
            "gsr_quantum_potential_well": {"window": 60, "z_entry": 1.5, "z_exit": 0.2, "anharmonic_alpha": 0.15, "tunnel_max": 0.5, "mode": "bound_well"},
            "gsr_modern_math_manifold": {"fast_win": 16, "slow_win": 72, "fr_entry": 1.2, "fr_exit": 0.25, "w1_min": 0.3, "rough_max": 0.55, "mode": "geodesic_reversion"},
        }
        self.assertEqual(set(family_params.keys()), set(GSR_TWO_LEG_FAMILIES))
        for fam, prm in family_params.items():
            pos_full = build_gsr_positions(pair, fam, prm, "long_short")
            pos_pref = build_gsr_positions(pref, fam, prm, "long_short")
            self.assertEqual(pos_full[:cut], pos_pref, f"lookahead in 2-leg family {fam}")
            pos_lo = build_gsr_positions(pair, fam, prm, "long_only")
            pos_so = build_gsr_positions(pair, fam, prm, "short_only")
            self.assertTrue(all(x in (0, 1) for x in pos_lo))
            self.assertTrue(all(x in (0, -1) for x in pos_so))

            # Non-GSR single-asset symbols must reject 2-leg GSR families cleanly.
            with self.assertRaises(Exception):
                parse_spec({"symbol": "XAUUSD", "timeframe": "1h", "family": fam, "params": prm, "direction": "long_short"})

        # Verify causal ladder contexts for all new Physics/Nuclear/Modern-Math/Macro-Percentile ladder families
        for lfam in ("gsr_macro_percentile_grid", "gsr_nuclear_decay_cascade", "gsr_quantum_potential_well", "gsr_modern_math_manifold"):
            lctx_full = build_gsr_ladder_context(pair, lfam, family_params[lfam], "long_short")
            lctx_pref = build_gsr_ladder_context(pref, lfam, family_params[lfam], "long_short")
            self.assertIsNotNone(lctx_full, f"expected ladder context for {lfam}")
            self.assertIsNotNone(lctx_pref, f"expected ladder context for {lfam}")
            self.assertEqual(lctx_full.z[:cut], lctx_pref.z, f"ladder lookahead in {lfam}")  # type: ignore[union-attr]
            self.assertEqual(lctx_full.force_exit[:cut], lctx_pref.force_exit, f"force_exit lookahead in {lfam}")  # type: ignore[union-attr]

        # 3. Generic venue cost helper enforces zero swap, flat bps/side friction & Full-Cash 1x collateral ceiling.
        gen = with_generic_venue_costs(pair, cost_bps_per_side=2.0)
        des = [1 if 80 <= i < 140 else 0 for i in range(len(pair))]
        res_gen = run_gsr_pairs_backtest(
            gen,
            des,
            AlphaBacktestOptions(cost_bps_per_side=0.0, oos_fraction=0.0, initial_capital=8000.0),
            hedge_mode="kalman_beta",
            size_mode="corr_vol_damp",
            target_vol_ann=8.0,
            min_size=0.25,
            timeframe="1h",
            direction="long_short",
        )
        self.assertEqual(res_gen.metrics["total_swap_pnl_pct"], 0.0)
        self.assertEqual(res_gen.metrics["total_swap_usd"], 0.0)
        self.assertAlmostEqual(res_gen.metrics["avg_rt_spread_bps"], 4.0, places=2)
        self.assertEqual(res_gen.metrics["size_mode"], "corr_vol_damp")
        self.assertEqual(res_gen.metrics["accounting_mode"], "inventory_cap_oz")
        self.assertTrue(res_gen.metrics["full_cash_1x"])
        self.assertLessEqual(res_gen.metrics["peak_entry_leverage"], 1.0001)
        self.assertEqual(res_gen.metrics["oos_days"], 0)
        self.assertLessEqual(res_gen.metrics["avg_gross_scale"], 1.0)
        self.assertLessEqual(res_gen.metrics["peak_oz_xau"], 1.0 + 1e-9)
        self.assertLessEqual(res_gen.metrics["peak_oz_xag"], 100.0 + 1e-9)

        # 4. 4-year default lookback across all GSR timeframes + Type-A split modes are strictly causal & honor 1oz/100oz + 1x cash cap.
        for tf_k, d_val in DEFAULT_GSR_DAYS_BY_TIMEFRAME.items():
            self.assertEqual(d_val, 1460, f"GSR {tf_k} default lookback must be 4 years (1460d)")

        ou_params = {"window": 60, "z_entry": 1.4, "z_exit": 0.2, "min_halflife": 1.5, "max_halflife": 45.0}
        ctx_full = build_gsr_ladder_context(pair, "gsr_ou_halflife", ou_params, "long_short")
        ctx_pref = build_gsr_ladder_context(pref, "gsr_ou_halflife", ou_params, "long_short")
        self.assertIsNotNone(ctx_full)
        self.assertIsNotNone(ctx_pref)
        self.assertEqual(ctx_full.z[:cut], ctx_pref.z)  # type: ignore[union-attr]
        self.assertEqual(ctx_full.force_exit[:cut], ctx_pref.force_exit)  # type: ignore[union-attr]

        des_ou = build_gsr_positions(pair, "gsr_ou_halflife", ou_params, "long_short")
        for spm in GSR_SPLIT_MODES:
            res_sp = run_gsr_pairs_backtest(
                pair,
                des_ou,
                AlphaBacktestOptions(cost_bps_per_side=0.0, oos_fraction=0.0, initial_capital=8000.0),
                hedge_mode="ols_beta",
                size_mode="corr_vol_damp",
                split_mode=spm,
                ladder_context=ctx_full if spm != "single_1x" else None,
                max_oz_xau=1.0,
                max_oz_xag=100.0,
                full_cash_1x=True,
                timeframe="1h",
                direction="long_short",
            )
            self.assertEqual(res_sp.metrics["split_mode"], spm)
            self.assertLessEqual(res_sp.metrics["peak_oz_xau"], 1.0 + 1e-9)
            self.assertLessEqual(res_sp.metrics["peak_oz_xag"], 100.0 + 1e-9)
            self.assertLessEqual(res_sp.metrics["peak_entry_leverage"], 1.0001)

        # Reject invalid split_mode on non-ladder family or non-GSR symbol
        with self.assertRaises(Exception):
            parse_spec({"symbol": "GSR", "timeframe": "4h", "family": "gsr_ratio_trend", "params": {"split_mode": "equal_3x"}, "direction": "long_short"})
        with self.assertRaises(Exception):
            parse_spec({"symbol": "XAUUSD", "timeframe": "4h", "family": "gsr_ou_halflife", "params": {"split_mode": "equal_3x"}, "direction": "long_short"})

    def test_exact_2leg_pnl_spread_and_wednesday_3x_swap_accounting(self) -> None:
        # 2025-01-08 is Wednesday (weekday=2); rollover into 2025-01-09 (Thu) incurs 3x swap on MT5 rollover3days=3.
        tf_ms = TIMEFRAME_MS["1h"]
        t0 = int(datetime(2025, 1, 8, 0, 0, tzinfo=timezone.utc).timestamp() * 1000)
        n = 72  # Wed 00:00 -> Fri 23:00
        ts = tuple(t0 + i * tf_ms for i in range(n))
        # Flat prices everywhere EXCEPT Gold +2% and Silver -2% during bars 10..30 (crossing Wed->Thu at bar 24).
        ao = [3000.0] * n
        ac = [3000.0] * n
        bo = [40.0] * n
        bc = [40.0] * n
        for i in range(11, n):
            ao[i] = 3060.0 if i >= 30 else 3000.0
            ac[i] = 3060.0 if i >= 29 else 3000.0
            bo[i] = 39.2 if i >= 30 else 40.0
            bc[i] = 39.2 if i >= 29 else 40.0

        specs = PairBrokerSpecs(
            point_a=0.01,
            point_b=0.001,
            default_spread_pts_a=30.0,
            default_spread_pts_b=40.0,
            swap_long_a=-23.7,
            swap_short_a=0.0,
            rollover3days_a=3,
            swap_long_b=-8.2,
            swap_short_b=0.0,
            rollover3days_b=3,
            extra_slippage_bps_per_side=0.0,
        )
        pair = PairSeries(
            t=ts,
            a_o=tuple(ao),
            a_h=tuple(ao),
            a_l=tuple(ao),
            a_c=tuple(ac),
            a_v=tuple([100.0] * n),
            a_sp=tuple([30.0] * n),
            b_o=tuple(bo),
            b_h=tuple(bo),
            b_l=tuple(bo),
            b_c=tuple(bc),
            b_v=tuple([100.0] * n),
            b_sp=tuple([40.0] * n),
            tf_ms=tf_ms,
            broker_specs=specs,
        )
        # Enter Long GSR (+1) at bar 10 open (signal at bar 9), exit at bar 30 open (signal 0 at bar 29).
        # Crosses Wed->Thu rollover ONCE at bar 24 -> 3x swap on Long XAU (-23.7 pts) + 0 on Short XAG.
        desired = [1 if 9 <= i < 29 else 0 for i in range(n)]

        # A) Default Physical Box Inventory Cap + 1x Full-Cash Collateral ($8,000, Max 1 oz XAU / 100 oz XAG, oos_fraction=0.0)
        # Under dollar_neutral (50/50 notional) at XAU=$3000, XAG=$40:
        # 1.0 oz XAU ($3,000) + 75.0 oz XAG ($3,000) = $6,000 <= $8,000 full cash -> exact 1.0 oz & 75.0 oz (0.75x entry lev)!
        res_box = run_gsr_pairs_backtest(
            pair,
            desired,
            AlphaBacktestOptions(cost_bps_per_side=0.0, oos_fraction=0.0, initial_capital=8000.0),
            hedge_mode="dollar_neutral",
            max_oz_xau=1.0,
            max_oz_xag=100.0,
            full_cash_1x=True,
            timeframe="1h",
            direction="long_short",
        )
        # Gross USD = +1 * (1.0*(3060-3000) - 75.0*(39.2-40.0)) = +60 + 60 = +$120.00
        # Entry+Exit spread USD = 1.0*(30*0.01) + 75.0*(40*0.001) = $0.30 + $3.00 = $3.30
        # Wed 3x swap USD = 3 * (-23.7 * 0.01) * 1.0 = -$0.711
        expected_net_usd = 120.0 - 3.30 - 0.711
        self.assertEqual(res_box.metrics["trades"], 1)
        self.assertEqual(res_box.metrics["accounting_mode"], "inventory_cap_oz")
        self.assertTrue(res_box.metrics["full_cash_1x"])
        self.assertAlmostEqual(res_box.metrics["peak_oz_xau"], 1.0, places=4)
        self.assertAlmostEqual(res_box.metrics["peak_oz_xag"], 75.0, places=4)
        self.assertAlmostEqual(res_box.metrics["peak_entry_leverage"], 0.75, places=4)
        self.assertEqual(res_box.metrics["cash_scaled_entries"], 0)
        self.assertAlmostEqual(res_box.metrics["net_pnl_usd"], expected_net_usd, places=2)
        self.assertAlmostEqual(res_box.metrics["total_spread_usd"], 3.30, places=2)
        self.assertAlmostEqual(res_box.metrics["total_swap_usd"], -0.71, places=2)
        self.assertAlmostEqual(res_box.metrics["total_return_pct"], expected_net_usd / 8000.0 * 100.0, places=2)

        # A2) High-Price Spike Auto-Scale Test: when cash=$4,000 < $6,000 (1 oz + 75 oz),
        # full_cash_1x=True MUST scale BOTH legs proportionally by 4000/6000 (2/3) so entry leverage == 1.000x!
        res_scaled = run_gsr_pairs_backtest(
            pair,
            desired,
            AlphaBacktestOptions(cost_bps_per_side=0.0, oos_fraction=0.0, initial_capital=4000.0),
            hedge_mode="dollar_neutral",
            max_oz_xau=1.0,
            max_oz_xag=100.0,
            full_cash_1x=True,
            timeframe="1h",
            direction="long_short",
        )
        self.assertAlmostEqual(res_scaled.metrics["peak_oz_xau"], 2.0 / 3.0, places=4)
        self.assertAlmostEqual(res_scaled.metrics["peak_oz_xag"], 50.0, places=4)
        self.assertAlmostEqual(res_scaled.metrics["peak_entry_leverage"], 1.0, places=4)
        self.assertEqual(res_scaled.metrics["cash_scaled_entries"], 1)
        self.assertAlmostEqual(res_scaled.metrics["net_pnl_usd"], expected_net_usd * (2.0 / 3.0), places=2)

        # B) Opt-in legacy equity_simplex mode still matches exact fractional math
        res = run_gsr_pairs_backtest(
            pair,
            desired,
            AlphaBacktestOptions(cost_bps_per_side=0.0, oos_fraction=0.30),
            hedge_mode="dollar_neutral",
            accounting_mode="equity_simplex",
            timeframe="1h",
            direction="long_short",
        )
        entry_cost = 0.5 * (0.5 * 0.30 / 3000.0) + 0.5 * (0.5 * 0.040 / 40.0)
        exit_cost = 0.5 * (0.5 * 0.30 / 3060.0) + 0.5 * (0.5 * 0.040 / 39.2)
        wed_swap = 3.0 * (-23.7 * 0.01 / 3000.0) * 0.5
        expected_net_pct = (0.02 - entry_cost - exit_cost + wed_swap) * 100.0
        self.assertEqual(res.metrics["trades"], 1)
        self.assertAlmostEqual(res.metrics["total_return_pct"], expected_net_pct, places=3)
        self.assertAlmostEqual(res.metrics["total_swap_pnl_pct"], wed_swap * 100.0, places=3)

        # Intraday EOD-flat closes before UTC day rollover -> strictly 0 overnight trades and 0 swap!
        res_eod = run_gsr_pairs_backtest(
            pair,
            desired,
            AlphaBacktestOptions(cost_bps_per_side=0.0, eod_flat_hour_utc=20, oos_fraction=0.0, initial_capital=8000.0),
            hedge_mode="dollar_neutral",
            timeframe="1h",
            direction="long_short",
        )
        self.assertEqual(res_eod.metrics["overnight_trades"], 0)
        self.assertEqual(res_eod.metrics["total_swap_usd"], 0.0)

    def test_loader_inner_joins_strictly_and_floors_zero_historical_spreads(self) -> None:
        tf_ms = TIMEFRAME_MS["1h"]
        t0 = int(datetime(2025, 1, 1, 0, 0, tzinfo=timezone.utc).timestamp() * 1000)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            xau_lines = ["open_time_ms,open,high,low,close,volume,spread"]
            xag_lines = ["open_time_ms,open,high,low,close,volume,spread"]
            for i in range(260):
                ts = t0 + i * tf_ms
                xau_lines.append(f"{ts},3000.00,3005.00,2995.00,3002.00,100,0")
                if i != 50:  # drop bar 50 from XAGUSD -> inner join MUST drop bar 50 (no forward-fill!)
                    xag_lines.append(f"{ts},40.000,40.200,39.800,40.050,80,0")
            (root / "XAUUSD_1h.csv").write_text("\n".join(xau_lines) + "\n", encoding="utf-8")
            (root / "XAGUSD_1h.csv").write_text("\n".join(xag_lines) + "\n", encoding="utf-8")

            pair, meta = load_gsr_pair_series("1h", days=365, local_dir=root)
            self.assertEqual(len(pair), 259, "missing Silver bar must be dropped via strict inner join")
            self.assertEqual(meta["spread_floor_applied_bars"], {"xau": 259, "xag": 259})
            self.assertTrue(all(sp == pair.broker_specs.default_spread_pts_a for sp in pair.a_sp))
            self.assertTrue(all(sp == pair.broker_specs.default_spread_pts_b for sp in pair.b_sp))


class TestPassOnlyStorageAndGsrCLI(unittest.TestCase):
    def test_gsr_queue_and_innovator_cover_all_three_hedge_modes(self) -> None:
        qpath = REPO_ROOT / "config" / "alpha_mining" / "gsr_queue.json"
        self.assertTrue(qpath.is_file())
        q = json.loads(qpath.read_text(encoding="utf-8"))
        self.assertEqual(q["symbols"], ["GSR"])
        self.assertEqual(q["rounds_per_day"], 5)
        seen: set[str] = set()
        hedges: set[str] = set()
        sizes: set[str] = set()
        splits: set[str] = set()
        fams: set[str] = set()
        tfs: set[str] = set()
        for entry in q["candidates"]:
            spec = parse_spec(entry)
            self.assertEqual(spec.symbol, "GSR")
            k = spec.key()
            self.assertNotIn(k, seen, f"duplicate spec in gsr_queue.json: {entry}")
            seen.add(k)
            hedges.add(str(spec.params.get("hedge_mode", "")))
            sizes.add(str(spec.params.get("size_mode", "fixed_1x")))
            splits.add(str(spec.params.get("split_mode", "single_1x")))
            fams.add(spec.family)
            tfs.add(spec.timeframe)
        self.assertEqual(hedges, set(GSR_HEDGE_MODES))
        self.assertEqual(sizes, set(GSR_SIZE_MODES))
        self.assertEqual(splits, set(GSR_SPLIT_MODES))
        self.assertTrue(set(GSR_TWO_LEG_FAMILIES).issubset(fams))
        self.assertEqual(tfs, {"15m", "30m", "1h", "4h", "1d"})
        self.assertNotIn("1m", tfs)
        self.assertNotIn("5m", tfs)

        # GSR enforces M15 minimum in both spec parser and pair data loader (1m & 5m rejected).
        for bad_tf in ("1m", "5m"):
            with self.assertRaises(Exception):
                parse_spec(
                    {
                        "symbol": "GSR",
                        "timeframe": bad_tf,
                        "family": "gsr_zscore_reversion",
                        "params": {"window": 48, "z_entry": 2.0, "hedge_mode": "vol_parity"},
                        "direction": "long_short",
                    }
                )
            with self.assertRaises(ValueError):
                load_gsr_pair_series(bad_tf)

        # Check surrogate features & humanized naming include hedge_mode
        sample = parse_spec(q["candidates"][0])
        feats = extract_alpha_features(sample)
        self.assertEqual(feats.get("hedge_mode:vol_parity"), 1.0)
        self.assertEqual(feats.get("ix:sym=GSR|hedge_mode=vol_parity"), 1.0)
        label = humanize_alpha_model(
            {
                "model_id": "alpha_901_gsr_1h_gsr_zscore_reversion_vp",
                "trial_number": 901,
                "symbol": "GSR",
                "timeframe": "1h",
                "family": "gsr_zscore_reversion",
                "direction": "long_short",
                "params": {"hedge_mode": "vol_parity"},
            }
        )
        self.assertIn("[VP]", label)
        self.assertIn("GSR 1H", label)

        # Innovator yields diverse unmined GSR specs across all 3 hedge modes & skips rejected hashes
        with tempfile.TemporaryDirectory() as tmp:
            store = AlphaModelStore(Path(tmp) / "store")
            specs1 = generate_novel_alpha_specs(store, "GSR", 12, min_intraday_share=0.50)
            self.assertEqual(len(specs1), 12)
            self.assertEqual({s.params.get("hedge_mode") for s in specs1}, set(GSR_HEDGE_MODES))
            self.assertTrue(all(s.timeframe not in {"1m", "5m"} for s in specs1))
            # Mark first 6 as rejected without writing model folders
            store.record_rejected_trials([s.key() for s in specs1[:6]])
            self.assertEqual(store.load_catalog()["total_trials"], 6)
            self.assertEqual(len(store.list_model_ids()), 0)
            specs2 = generate_novel_alpha_specs(store, "GSR", 12, min_intraday_share=0.50)
            rej_hashes = {spec_key_hash(s.key()) for s in specs1[:6]}
            for s in specs2:
                self.assertNotIn(spec_key_hash(s.key()), rej_hashes)

    def test_store_passed_only_and_per_symbol_round_isolation(self) -> None:
        module_spec = importlib.util.spec_from_file_location(
            "alpha_cli_gsr_test", REPO_ROOT / "scripts" / "alpha_mining.py"
        )
        cli = importlib.util.module_from_spec(module_spec)
        module_spec.loader.exec_module(cli)

        pair = _make_synthetic_pair(260, tf="1h")
        calls = {"n": 0}

        def controlled_gsr_bt(p, des, opt, **kwargs):
            res = run_gsr_pairs_backtest(p, des, opt, **kwargs)
            calls["n"] += 1
            # Only the 3rd attempt passes gate -> attempts 1 & 2 must be rejected cleanly with zero model folders!
            if calls["n"] == 3:
                res.metrics.update(
                    liquidated=False,
                    trades=45,
                    max_drawdown_pct=12.0,
                    total_return_pct=6.5,
                    sharpe_daily_ann=1.45,
                    oos_return_pct=6.5,
                    oos_sharpe_ann=1.45,
                )
            else:
                res.metrics.update(
                    liquidated=False,
                    trades=45,
                    max_drawdown_pct=18.0,
                    total_return_pct=-2.5,
                    sharpe_daily_ann=-0.6,
                    oos_return_pct=-2.5,
                    oos_sharpe_ann=-0.6,
                )
            return res

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            store_dir = root / "store"
            q = root / "gsr_q.json"
            q.write_text(
                json.dumps(
                    {
                        "auto_innovate": False,
                        "candidates": [
                            {
                                "symbol": "GSR",
                                "timeframe": "1h",
                                "family": "gsr_zscore_reversion",
                                "params": {"window": 48, "z_entry": 1.8, "z_exit": 0.2, "hedge_mode": hm},
                                "direction": "long_short",
                            }
                            for hm in GSR_HEDGE_MODES
                        ],
                    }
                ),
                encoding="utf-8",
            )
            with patch.object(cli, "load_gsr_pair_series", return_value=(pair, {"source": "synthetic-mt5"})), \
                 patch.object(cli, "run_gsr_pairs_backtest", side_effect=controlled_gsr_bt), \
                 contextlib.redirect_stdout(io.StringIO()):
                rc = cli.main(
                    [
                        "--store-dir", str(store_dir), "run-daily",
                        "--date", "2026-12-23", "--queue-file", str(q),
                        "--symbols", "GSR", "--per-symbol", "1",
                        "--max-rounds", "5", "--require-gate-pass", "--store-passed-only",
                        "--max-attempts-per-symbol", "3", "--min-trades", "30", "--max-dd-gate", "50",
                    ]
                )
            self.assertEqual(rc, 0)
            store = AlphaModelStore(store_dir)
            # Only the 1 passing model has a folder; total_trials == 3 (honest DSR); 2 hashes in rejected_keys.json!
            self.assertEqual(len(store.list_model_ids()), 1)
            self.assertEqual(store.load_catalog()["total_trials"], 3)
            self.assertEqual(len(store.load_rejected_key_hashes()), 2)
            batch = store.load_daily_batch("2026-12-23")
            self.assertEqual(batch["model_count"], 1)
            self.assertEqual(batch["rounds_by_symbol"], {"GSR": [1]})

            # Verify dashboard contains GSR pill & passes offline zero-CDN check
            dash = (store_dir / "daily" / "2026-12-23" / "dashboard.html").read_text(encoding="utf-8")
            self.assertNotIn("https://", dash)
            self.assertNotIn("http://", dash)
            self.assertIn("#sym=GSR", dash)
            self.assertIn("ALPHA · GSR (XAU/XAG)", dash)

            # Verify per-symbol round isolation: GSR hitting --max-rounds 1 skips GSR,
            # while Core (XAUUSD) is NOT blocked because XAUUSD has 0 rounds on 2026-12-23!
            out_buf = io.StringIO()
            with contextlib.redirect_stdout(out_buf):
                rc_skip = cli.main(
                    [
                        "--store-dir", str(store_dir), "run-daily",
                        "--date", "2026-12-23", "--queue-file", str(q),
                        "--symbols", "GSR", "--per-symbol", "1", "--max-rounds", "1",
                    ]
                )
            self.assertEqual(rc_skip, 0)
            self.assertIn("nothing to mine", out_buf.getvalue())

    def test_z_prog_4x_and_corr_freeze_floor_spec_causality_and_backcompat(self) -> None:
        from alpha_mining.research.alpha_signals import AlphaSpecError
        from alpha_mining.research.alpha_spec import parse_spec
        from alpha_mining.research.gsr_pairs import (
            SPLIT_MODE_CONFIGS,
            SPLIT_MODES,
            build_gsr_ladder_context,
            build_gsr_positions,
            run_gsr_pairs_backtest,
        )

        self.assertIn("z_prog_4x", SPLIT_MODES)
        fracs, step_z, ptp = SPLIT_MODE_CONFIGS["z_prog_4x"]
        self.assertEqual(len(fracs), 4)
        self.assertAlmostEqual(sum(fracs), 1.0, places=4)
        self.assertTrue(fracs[0] < fracs[1] < fracs[2] < fracs[3])
        self.assertEqual(step_z, 0.5)
        self.assertFalse(ptp)

        # Spec validation accepts z_prog_4x + corr_freeze_floor and rejects invalid values
        sp = parse_spec(
            {
                "symbol": "GSR",
                "timeframe": "4h",
                "family": "gsr_ou_halflife",
                "params": {
                    "window": 48,
                    "z_entry": 1.6,
                    "z_exit": 0.15,
                    "min_halflife": 2.0,
                    "max_halflife": 30.0,
                    "hedge_mode": "ols_beta",
                    "hedge_window": 48,
                    "size_mode": "corr_vol_damp",
                    "size_window": 60,
                    "split_mode": "z_prog_4x",
                    "corr_freeze_floor": 0.72,
                },
                "direction": "long_only",
            }
        )
        self.assertIn("zp4", sp.slug())
        self.assertIn("cf0_72", sp.slug())
        with self.assertRaises(AlphaSpecError):
            parse_spec({**sp.to_dict(), "params": {**sp.params, "corr_freeze_floor": 1.0}})
        with self.assertRaises(AlphaSpecError):
            parse_spec(
                {
                    "symbol": "XAUUSD",
                    "timeframe": "4h",
                    "family": "rsi_reversion",
                    "params": {"corr_freeze_floor": 0.72},
                    "direction": "long_only",
                }
            )

        # Causality & backwards compatibility on synthetic GSR series
        pair = _make_synthetic_pair(n=420, tf="4h")
        ratio = pair.as_ratio_series()
        params = {
            "window": 40,
            "z_entry": 1.4,
            "z_exit": 0.15,
            "min_halflife": 1.0,
            "max_halflife": 80.0,
            "hedge_mode": "ols_beta",
            "hedge_window": 40,
            "size_mode": "corr_vol_damp",
            "size_window": 40,
        }
        desired = build_gsr_positions(pair, "gsr_ou_halflife", params, "long_short", ratio_series=ratio)
        ctx = build_gsr_ladder_context(pair, "gsr_ou_halflife", params, "long_short", ratio_series=ratio)
        opt = AlphaBacktestOptions(oos_fraction=0.0, initial_capital=8000.0)

        # Default corr_freeze_floor == 0.0 is identical to explicit 0.0
        r_def = run_gsr_pairs_backtest(
            pair, desired, opt, hedge_mode="ols_beta", hedge_window=40,
            size_mode="corr_vol_damp", size_window=40, split_mode="z_prog_4x",
            ladder_context=ctx, timeframe="4h", direction="long_short",
        )
        r_zero = run_gsr_pairs_backtest(
            pair, desired, opt, hedge_mode="ols_beta", hedge_window=40,
            size_mode="corr_vol_damp", size_window=40, split_mode="z_prog_4x",
            corr_freeze_floor=0.0, ladder_context=ctx, timeframe="4h", direction="long_short",
        )
        self.assertEqual(r_def.metrics, r_zero.metrics)
        self.assertEqual(r_def.metrics["split_mode"], "z_prog_4x")
        self.assertEqual(r_def.metrics["corr_freeze_floor"], 0.0)

        # High corr_freeze_floor (0.999) genuinely blocks entries on synthetic oscillating pair
        r_strict = run_gsr_pairs_backtest(
            pair, desired, opt, hedge_mode="ols_beta", hedge_window=40,
            size_mode="corr_vol_damp", size_window=40, split_mode="single_1x",
            corr_freeze_floor=0.999, ladder_context=None, timeframe="4h", direction="long_short",
        )
        self.assertEqual(r_strict.metrics["trades"], 0)
        self.assertEqual(r_strict.metrics["corr_freeze_floor"], 0.999)

        # Humanized tag surfaces ZP4 for z_prog_4x
        lbl_zp4 = humanize_alpha_model(
            {
                "model_id": "alpha_999_gsr_4h_gsr_ou_halflife_ols_cvd_zp4",
                "trial_number": 999,
                "symbol": "GSR",
                "timeframe": "4h",
                "family": "gsr_ou_halflife",
                "direction": "long_only",
                "params": {"hedge_mode": "ols_beta", "size_mode": "corr_vol_damp", "split_mode": "z_prog_4x"},
            }
        )
        self.assertIn("[OLS/CVD/ZP4]", lbl_zp4)

        # Strict causality: truncating future tail leaves prefix daily_series bit-identical
        r_full = run_gsr_pairs_backtest(
            pair, desired, opt, hedge_mode="ols_beta", hedge_window=40,
            size_mode="corr_vol_damp", size_window=40, split_mode="z_prog_4x",
            corr_freeze_floor=0.72, ladder_context=ctx, timeframe="4h", direction="long_short",
        )
        pair_cut = pair.truncate(300)
        ratio_cut = pair_cut.as_ratio_series()
        des_cut = build_gsr_positions(pair_cut, "gsr_ou_halflife", params, "long_short", ratio_series=ratio_cut)
        ctx_cut = build_gsr_ladder_context(pair_cut, "gsr_ou_halflife", params, "long_short", ratio_series=ratio_cut)
        r_cut = run_gsr_pairs_backtest(
            pair_cut, des_cut, opt, hedge_mode="ols_beta", hedge_window=40,
            size_mode="corr_vol_damp", size_window=40, split_mode="z_prog_4x",
            corr_freeze_floor=0.72, ladder_context=ctx_cut, timeframe="4h", direction="long_short",
        )
        # Every full calendar day strictly before the truncation bar matches bit-for-bit
        n_check = max(1, len(r_cut.daily_series["strategy_bp"]) - 2)
        self.assertEqual(r_full.daily_series["strategy_bp"][:n_check], r_cut.daily_series["strategy_bp"][:n_check])


if __name__ == "__main__":
    unittest.main()

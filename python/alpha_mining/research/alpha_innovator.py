"""Autonomous Signal-Only Hypothesis Generator for Alpha Mining (`sl_pct=0, tp_pct=0, time_stop_bars=0`).

Eliminates stale `top_leaders_refresh` repetition when the static queue finishes by synthesizing
strictly unmined, economically interpretable causal Signal candidates across:
1. Statistical Regime Switchers (`hurst_variance_regime`, `kalman_efficiency_trend`, `asymmetric_semivariance`)
2. Volume & Liquidity Microstructure (`vwap_volume_dislocation`, `liquidity_sweep_reversal`)
3. Open-Ended Two-Layer Compositional Signals (`compositional_signal` pairing Regime Gates x Entry Triggers)
4. OOS-Winner-Guided Signal Horizon Mutations (mutating Signal structure only — execution/sizing locked!)
"""

from __future__ import annotations

from collections import Counter
from typing import Iterator

from ..ml.surrogate_search import (
    alpha_quality_and_pass,
    build_alpha_surrogate_from_store,
    extract_alpha_features,
)
from ..ml.symbolic_gp import evolve_gp_formulas, format_gp_formula
from .alpha_spec import (
    AlphaSpec,
    GSR_ALLOWED_TIMEFRAMES,
    GSR_HEDGE_MODES,
    GSR_INTRADAY_TIMEFRAMES,
    GSR_SIZE_MODES,
    GSR_SPLIT_MODES,
    INTRADAY_TIMEFRAMES,
    parse_spec,
)
from .alpha_store import AlphaModelStore, spec_key_hash


def _extract_historical_alpha_gp_records(
    store: AlphaModelStore,
    symbol: str,
) -> tuple[list[tuple[str, float]], set[str]]:
    """Extract `(dna, oos_quality)` and mined DNA set for `symbolic_gp` trials in AlphaModelStore."""
    import json

    records: list[tuple[str, float]] = []
    mined_dnas: set[str] = set()
    catalog = store.load_catalog()
    for mid, info in (catalog.get("models") or {}).items():
        if str(info.get("family", "")) != "symbolic_gp":
            continue
        sp_path = store.models_dir / mid / "spec.json"
        m_path = store.models_dir / mid / "latest_metrics.json"
        dna = ""
        if sp_path.is_file():
            try:
                sp = json.loads(sp_path.read_text(encoding="utf-8"))
                dna = str((sp.get("params") or {}).get("dna", "")).strip().lower()
            except OSError:
                dna = ""
        if not dna:
            continue
        if str(info.get("symbol", "")).upper() == symbol.upper():
            mined_dnas.add(dna)
        if m_path.is_file():
            try:
                lm = json.loads(m_path.read_text(encoding="utf-8"))
                qual, _p = alpha_quality_and_pass(lm)
                # Bonus weight when matching the target symbol & short_only downside-protection mode
                if str(info.get("symbol", "")).upper() == symbol.upper():
                    qual += 0.15
                if str(info.get("direction", "")) == "short_only":
                    qual += 0.10
                records.append((dna, qual))
            except OSError:
                pass
    return records, mined_dnas


def _build_evolved_gp_alpha_specs(
    store: AlphaModelStore,
    symbol: str,
    preferred_tfs: tuple[str, ...],
    mined_keys: set[str],
    count: int = 24,
    *,
    intraday_only: bool = False,
) -> list[AlphaSpec]:
    """Evolve Symbolic GP directional signal formulas (`short_only` downside hedge timing + `long_short` / `long_only`)."""
    allow_funding = symbol.upper() in {"ETHUSDT", "NASDAQ"}
    hist_records, mined_dnas = _extract_historical_alpha_gp_records(store, symbol)
    total_trials = int((store.load_catalog().get("total_trials") or 0))
    trees = evolve_gp_formulas(
        hist_records,
        count,
        allow_funding=allow_funding,
        exclude_dnas=mined_dnas,
        seed_tag=f"alpha_{'intra_' if intraday_only else ''}{symbol}_{total_trials}_{len(mined_keys)}",
    )
    is_gsr = symbol.upper() == "GSR"
    if intraday_only:
        tfs = list(GSR_INTRADAY_TIMEFRAMES if is_gsr else INTRADAY_TIMEFRAMES)
    else:
        raw_tfs = list(dict.fromkeys([*preferred_tfs, "1h", "4h", "30m", "15m"]))
        tfs = [t for t in raw_tfs if (not is_gsr or t in GSR_ALLOWED_TIMEFRAMES)] or ["1h", "4h", "30m", "15m"]
    # Prioritize downside-protection timing (`short_only`) alongside `long_short` and `long_only`
    dir_cycle = ("short_only", "short_only", "long_short", "long_only")
    th_cycle: tuple[tuple[float, float, int], ...] = (
        (0.35, 0.10, 0),
        (0.45, 0.12, 18),
        (0.30, 0.08, 24),
        (0.50, 0.15, 0),
    )
    eod_cycle = (20, 21, 22, 0)
    out: list[AlphaSpec] = []
    for i, tree in enumerate(trees):
        dna = tree.to_dna()
        tf = tfs[i % len(tfs)]
        direction = ("long_short", "long_short", "long_only", "short_only")[i % 4] if is_gsr else dir_cycle[i % len(dir_cycle)]
        entry_th, exit_th, max_hold = th_cycle[i % len(th_cycle)]
        eod_flat = eod_cycle[i % len(eod_cycle)] if intraday_only else None
        formula_str = format_gp_formula(tree)
        mode_note = (
            "Downside Hedge Signal Timing (-1 downside / 0 flat)"
            if direction == "short_only"
            else ("Upside Signal Timing (+1 upside / 0 flat)" if direction == "long_only" else "Bidirectional Symbolic GP Signal Timing")
        )
        gp_params: dict[str, object] = {
            "dna": dna,
            "entry_th": entry_th,
            "exit_th": exit_th,
            "max_hold": max_hold,
        }
        hedge_note = ""
        if is_gsr:
            hm = GSR_HEDGE_MODES[i % len(GSR_HEDGE_MODES)]
            gp_params["hedge_mode"] = hm
            gp_params["hedge_window"] = 72
            hedge_note = f", hedge={hm}"
        entry_dict: dict[str, object] = {
            "symbol": symbol,
            "timeframe": tf,
            "family": "symbolic_gp",
            "params": gp_params,
            "direction": direction,
            "theme": (
                "innov_intraday_symbolic_gp"
                if intraday_only
                else ("innov_symbolic_gp_downside" if direction == "short_only" else "innov_symbolic_gp")
            ),
            "hypothesis": (
                f"{'Intraday EOD-flat ' if intraday_only else ''}{mode_note} on {symbol} {tf}: score={formula_str} "
                f"(entry_th={entry_th}, exit_th={exit_th}, max_hold={max_hold}{hedge_note}; "
                f"nodes={tree.node_count}, depth={tree.depth})."
            ),
        }
        if eod_flat is not None:
            entry_dict["eod_flat_hour_utc"] = eod_flat
        spec = parse_spec(entry_dict)
        if spec.key() not in mined_keys:
            out.append(spec)
    return out


def _gsr_intraday_candidate_stream() -> Iterator[AlphaSpec]:
    """Dedicated EOD-flat (zero overnight Valetax swap) intraday GSR Pairs candidate generator across all 3 hedge modes (M15/M30 only)."""
    intra_tfs = GSR_INTRADAY_TIMEFRAMES  # ("15m", "30m") — 1m/5m disabled for GSR
    dirs = ("long_short", "long_only", "short_only")
    streams: list[list[AlphaSpec]] = []

    # 1. Native 2-Leg Cointegration Residual (2D Kalman / OLS, intraday EOD-flat)
    s_coint_in: list[AlphaSpec] = []
    for tf in intra_tfs:
        for est in ("ols", "kalman"):
            for sm in ("corr_vol_damp", "vol_target", "fixed_1x"):
                for z_e in (1.9, 2.2):
                    for d in dirs:
                        for hm in GSR_HEDGE_MODES:
                            s_coint_in.append(
                                parse_spec(
                                    {
                                        "symbol": "GSR",
                                        "timeframe": tf,
                                        "family": "gsr_coint_residual",
                                        "params": {
                                            "estimator": est,
                                            "window": 60,
                                            "z_entry": z_e,
                                            "z_exit": 0.2,
                                            "min_corr": 0.55,
                                            "max_hold": 20,
                                            "hedge_mode": hm,
                                            "hedge_window": 60,
                                            "size_mode": sm,
                                            "target_vol_ann": 8.0,
                                            "min_size": 0.25,
                                        },
                                        "direction": d,
                                        "eod_flat_hour_utc": 21,
                                        "theme": f"innov_gsr_intraday_coint_{hm}_{sm}",
                                        "hypothesis": (
                                            f"Venue-agnostic intraday 2-leg cointegration residual ({est}, z={z_e}) "
                                            f"with {hm} hedge and {sm} risk sizing on {tf}."
                                        ),
                                    }
                                )
                            )
    streams.append(s_coint_in)

    # 1b. Intraday Zero-Swap London/NY Opening Range Breakout & Fade (gsr_session_orb)
    s_orb_in: list[AlphaSpec] = []
    for tf in intra_tfs:
        for mode_orb in ("breakout", "fade"):
            for open_h, or_b in ((7, 4), (12, 4), (7, 6)):
                for sm in ("corr_vol_damp", "vol_target", "fixed_1x"):
                    for hm in GSR_HEDGE_MODES:
                        for d in dirs:
                            s_orb_in.append(
                                parse_spec(
                                    {
                                        "symbol": "GSR",
                                        "timeframe": tf,
                                        "family": "gsr_session_orb",
                                        "params": {
                                            "open_hour_utc": open_h,
                                            "or_bars": or_b,
                                            "eod_hour_utc": 20,
                                            "buffer_atr": 0.15,
                                            "max_hold": 16,
                                            "mode": mode_orb,
                                            "hedge_mode": hm,
                                            "hedge_window": 80,
                                            "size_mode": sm,
                                            "target_vol_ann": 8.0,
                                            "min_size": 0.25,
                                        },
                                        "direction": d,
                                        "eod_flat_hour_utc": 20,
                                        "theme": f"innov_gsr_intraday_orb_{mode_orb}_{hm}",
                                        "hypothesis": (
                                            f"Intraday Zero-Swap London/NY ORB ({mode_orb}, open={open_h} UTC, {or_b}b) "
                                            f"with {hm} hedge & {sm} sizing on {tf}."
                                        ),
                                    }
                                )
                            )
    streams.append(s_orb_in)

    # 2. Intraday GSR Z-score Reversion (EOD-flat)
    s_z: list[AlphaSpec] = []
    for tf in intra_tfs:
        for win in (36, 48, 72, 96):
            for z_e, z_x, mh in ((1.8, 0.2, 16), (2.1, 0.15, 24), (2.4, 0.25, 20), (2.0, 0.0, 0)):
                for sess_s, eod in ((7, 21), (12, 20), (0, 21)):
                    for d in dirs:
                        for hm in GSR_HEDGE_MODES:
                            s_z.append(
                                parse_spec(
                                    {
                                        "symbol": "GSR",
                                        "timeframe": tf,
                                        "family": "gsr_zscore_reversion",
                                        "params": {
                                            "window": win,
                                            "z_entry": z_e,
                                            "z_exit": z_x,
                                            "max_hold": mh,
                                            "session_start_hour_utc": sess_s,
                                            "eod_hour_utc": eod,
                                            "hedge_mode": hm,
                                            "hedge_window": max(60, win),
                                        },
                                        "direction": d,
                                        "eod_flat_hour_utc": eod,
                                        "theme": f"innov_gsr_intraday_z_{hm}",
                                        "hypothesis": (
                                            f"Intraday EOD-flat GSR Z-score reversion ({win}b, z={z_e}/{z_x}, "
                                            f"{sess_s}-{eod} UTC) using {hm} gross exposure on {tf}."
                                        ),
                                    }
                                )
                            )
    streams.append(s_z)

    # 2. Intraday OU Half-Life Gated Spread Mean Reversion
    s_ou: list[AlphaSpec] = []
    for tf in intra_tfs:
        for win in (60, 96, 120):
            for z_e, max_hl in ((1.8, 30.0), (2.1, 45.0), (2.3, 25.0)):
                for hm in GSR_HEDGE_MODES:
                    for d in dirs:
                        s_ou.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_ou_halflife",
                                    "params": {
                                        "window": win,
                                        "z_entry": z_e,
                                        "z_exit": 0.2,
                                        "min_halflife": 2.0,
                                        "max_halflife": max_hl,
                                        "max_hold": 24,
                                        "hedge_mode": hm,
                                        "hedge_window": win,
                                    },
                                    "direction": d,
                                    "eod_flat_hour_utc": 21,
                                    "theme": f"innov_gsr_intraday_ou_{hm}",
                                    "hypothesis": (
                                        f"Intraday EOD-flat GSR OU half-life spread reversion ({win}b, HL<={max_hl}, "
                                        f"z={z_e}) using {hm} 1.0x gross exposure on {tf}."
                                    ),
                                }
                            )
                        )
    streams.append(s_ou)

    # 3. Intraday 1D Kalman Filter Spread (reversion & velocity trend)
    s_kf: list[AlphaSpec] = []
    for tf in intra_tfs:
        for q_n, r_n in ((0.0001, 0.01), (0.00025, 0.01), (0.00005, 0.005)):
            for mode in ("reversion", "trend"):
                for z_e in (1.6, 2.0, 2.3):
                    for hm in GSR_HEDGE_MODES:
                        for d in dirs:
                            s_kf.append(
                                parse_spec(
                                    {
                                        "symbol": "GSR",
                                        "timeframe": tf,
                                        "family": "gsr_kalman_spread",
                                        "params": {
                                            "q_noise": q_n,
                                            "r_noise": r_n,
                                            "z_entry": z_e,
                                            "z_exit": 0.2,
                                            "max_hold": 20,
                                            "mode": mode,
                                            "hedge_mode": hm,
                                            "hedge_window": 96,
                                        },
                                        "direction": d,
                                        "eod_flat_hour_utc": 21,
                                        "theme": f"innov_gsr_intraday_kf_{mode}_{hm}",
                                        "hypothesis": (
                                            f"Intraday EOD-flat GSR Kalman {mode} (q={q_n}, r={r_n}, z={z_e}) "
                                            f"using {hm} 1.0x gross exposure on {tf}."
                                        ),
                                    }
                                )
                            )
    streams.append(s_kf)

    # 4. Intraday Daily Anchored VWAP & Session RSI Exhaustion on GSR Ratio
    s_sess: list[AlphaSpec] = []
    for tf in intra_tfs:
        for hm in GSR_HEDGE_MODES:
            for z_e in (1.7, 2.1):
                for mode in ("mean_reversion", "trend_pullback"):
                    for d in dirs:
                        s_sess.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "daily_anchored_vwap",
                                    "params": {
                                        "anchor_hour_utc": 0,
                                        "session_start_hour_utc": 7,
                                        "eod_hour_utc": 21,
                                        "z_entry": z_e,
                                        "z_exit": 0.2,
                                        "min_bars": 6,
                                        "max_hold": 18,
                                        "mode": mode,
                                        "hedge_mode": hm,
                                        "hedge_window": 96,
                                    },
                                    "direction": d,
                                    "eod_flat_hour_utc": 21,
                                    "theme": f"innov_gsr_intraday_avwap_{hm}",
                                    "hypothesis": f"Intraday EOD-flat GSR Daily Anchored VWAP ({mode}, z={z_e}) with {hm} on {tf}.",
                                }
                            )
                        )
            for rp, os_th, ob_th in ((8, 24.0, 76.0), (12, 28.0, 72.0)):
                for d in dirs:
                    s_sess.append(
                        parse_spec(
                            {
                                "symbol": "GSR",
                                "timeframe": tf,
                                "family": "session_gated_reversal",
                                "params": {
                                    "start_hour_utc": 7,
                                    "end_hour_utc": 20,
                                    "rsi_period": rp,
                                    "oversold": os_th,
                                    "overbought": ob_th,
                                    "exit_mid": 50.0,
                                    "ibs_confirm": 0.35,
                                    "hold_bars": 12,
                                    "hedge_mode": hm,
                                    "hedge_window": 96,
                                },
                                "direction": d,
                                "eod_flat_hour_utc": 20,
                                "theme": f"innov_gsr_intraday_rsi_{hm}",
                                "hypothesis": f"Intraday EOD-flat GSR Session RSI({rp}) exhaustion reversal with {hm} on {tf}.",
                            }
                        )
                    )
    streams.append(s_sess)

    max_len = max(len(st) for st in streams)
    for idx in range(max_len):
        for st in streams:
            if idx < len(st):
                yield st[idx]


def _gsr_swing_candidate_stream(preferred_tfs: tuple[str, ...]) -> Iterator[AlphaSpec]:
    """Dedicated multi-TF swing/macro GSR Pairs candidate stream competing vol_parity, ols_beta & dollar_neutral (M15–D1 only)."""
    tfs = [
        t
        for t in dict.fromkeys([*preferred_tfs, "1h", "4h", "30m", "15m", "1d"])
        if t in GSR_ALLOWED_TIMEFRAMES
    ]
    dirs = ("long_short", "long_only", "short_only")
    streams: list[list[AlphaSpec]] = []

    # Stream 0A: Venue-Agnostic 2-Leg Dynamic Cointegration Residual (2D Kalman / Rolling OLS)
    s_coint: list[AlphaSpec] = []
    for sm in GSR_SIZE_MODES:
        for est in ("kalman", "ols"):
            for tf in tfs:
                for win, z_e, z_x, max_hl in ((60, 1.8, 0.2, 35.0), (80, 2.0, 0.15, 0.0), (48, 1.9, 0.2, 30.0)):
                    for hm in GSR_HEDGE_MODES:
                        for d in dirs:
                            s_coint.append(
                                parse_spec(
                                    {
                                        "symbol": "GSR",
                                        "timeframe": tf,
                                        "family": "gsr_coint_residual",
                                        "params": {
                                            "estimator": est,
                                            "window": win,
                                            "z_entry": z_e,
                                            "z_exit": z_x,
                                            "min_corr": 0.55,
                                            "max_halflife": max_hl,
                                            "hedge_mode": hm,
                                            "hedge_window": win,
                                            "size_mode": sm,
                                            "target_vol_ann": 8.0,
                                            "min_size": 0.25,
                                        },
                                        "direction": d,
                                        "theme": f"innov_gsr_coint_{est}_{hm}_{sm}",
                                        "hypothesis": (
                                            f"Venue-agnostic 2-leg {est} cointegration residual ({win}b, z={z_e}/{z_x}, "
                                            f"HL<={max_hl}) using {hm} hedge & {sm} sizing on {tf}."
                                        ),
                                    }
                                )
                            )
    streams.append(s_coint)

    # Stream 0B: Venue-Agnostic 2-Leg Structural Regime Switcher (Cointegrated Reversion vs Shock Flat/Trend)
    s_reg: list[AlphaSpec] = []
    for shock_m in ("flat", "trend"):
        for sm in ("corr_vol_damp", "vol_target", "dd_throttle", "fixed_1x"):
            for tf in tfs:
                for hm in GSR_HEDGE_MODES:
                    for d in dirs:
                        s_reg.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_regime_switch",
                                    "params": {
                                        "window": 60,
                                        "z_entry": 1.8,
                                        "z_exit": 0.2,
                                        "corr_min": 0.65,
                                        "vol_shock_max": 1.8,
                                        "fast_ema": 10,
                                        "slow_ema": 36,
                                        "shock_mode": shock_m,
                                        "hedge_mode": hm,
                                        "hedge_window": 60,
                                        "size_mode": sm,
                                        "target_vol_ann": 8.0,
                                        "min_size": 0.25,
                                    },
                                    "direction": d,
                                    "theme": f"innov_gsr_regime_{shock_m}_{hm}_{sm}",
                                    "hypothesis": (
                                        f"Venue-agnostic 2-leg structural regime switcher (shock={shock_m}) "
                                        f"with {hm} hedge & {sm} sizing on {tf}."
                                    ),
                                }
                            )
                        )
    streams.append(s_reg)

    # Stream 0C: Venue-Agnostic 2-Leg Lead-Lag & Silver Overreaction Fade
    s_shock: list[AlphaSpec] = []
    for sb in (3, 5, 2):
        for sm in ("vol_target", "corr_vol_damp", "fixed_1x"):
            for tf in tfs:
                for hm in GSR_HEDGE_MODES:
                    for d in dirs:
                        s_shock.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_shock_overreaction",
                                    "params": {
                                        "shock_bars": sb,
                                        "window": 72,
                                        "z_entry": 2.1,
                                        "z_exit": 0.25,
                                        "min_corr": 0.55,
                                        "max_hold": 18,
                                        "hedge_mode": hm,
                                        "hedge_window": 60,
                                        "size_mode": sm,
                                        "target_vol_ann": 8.0,
                                        "min_size": 0.25,
                                    },
                                    "direction": d,
                                    "theme": f"innov_gsr_shock_{hm}_{sm}",
                                    "hypothesis": (
                                        f"Venue-agnostic 2-leg Silver beta-excess shock fade (L={sb}) "
                                        f"with {hm} hedge & {sm} sizing on {tf}."
                                    ),
                                }
                            )
                        )
    streams.append(s_shock)

    # Stream 0D: Venue-Agnostic 2-Leg Cross-Leg Vol Ratio & Momentum Divergence
    s_vdiv: list[AlphaSpec] = []
    for mode in ("fade_blowoff", "breakout"):
        for sm in ("corr_vol_damp", "dd_throttle", "fixed_1x"):
            for tf in tfs:
                for hm in GSR_HEDGE_MODES:
                    for d in dirs:
                        s_vdiv.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_vol_spread_divergence",
                                    "params": {
                                        "vol_window": 24,
                                        "z_window": 72,
                                        "mom_window": 24,
                                        "vol_z_entry": 1.4,
                                        "mom_z_entry": 1.2,
                                        "max_hold": 24,
                                        "mode": mode,
                                        "hedge_mode": hm,
                                        "hedge_window": 60,
                                        "size_mode": sm,
                                        "target_vol_ann": 8.0,
                                        "min_size": 0.25,
                                    },
                                    "direction": d,
                                    "theme": f"innov_gsr_volspread_{mode}_{hm}_{sm}",
                                    "hypothesis": (
                                        f"Venue-agnostic 2-leg cross-leg vol-ratio divergence ({mode}) "
                                        f"with {hm} hedge & {sm} sizing on {tf}."
                                    ),
                                }
                            )
                        )
    streams.append(s_vdiv)

    # Stream 0E: Type-A Staggered Split-Entry & Grid Partial-TP Ladders (Max 1 oz XAU / 100 oz XAG)
    s_type_a: list[AlphaSpec] = []
    for spm in ("equal_3x", "pyramid_3x", "grid_4x_tp"):
        for sm in ("corr_vol_damp", "fixed_1x", "vol_target", "dd_throttle"):
            for tf in tfs:
                for hm in GSR_HEDGE_MODES:
                    for d in dirs:
                        prm_ou: dict[str, object] = {
                            "window": 60,
                            "z_entry": 1.7,
                            "z_exit": 0.2,
                            "min_halflife": 2.0,
                            "max_halflife": 35.0,
                            "hedge_mode": hm,
                            "hedge_window": 60,
                            "size_mode": sm,
                            "target_vol_ann": 10.0,
                            "min_size": 0.25,
                            "split_mode": spm,
                            "split_step_z": 0.4 if spm == "grid_4x_tp" else 0.5,
                        }
                        if spm == "grid_4x_tp":
                            prm_ou["grid_tp_z"] = 0.6
                        s_type_a.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_ou_halflife",
                                    "params": prm_ou,
                                    "direction": d,
                                    "theme": f"innov_gsr_type_a_{spm}_{hm}_{sm}",
                                    "hypothesis": (
                                        f"Type-A {spm} staggered ladder on GSR OU half-life (Max 1 oz XAU / 100 oz XAG) "
                                        f"with {hm} hedge & {sm} sizing on {tf}."
                                    ),
                                }
                            )
                        )
                        prm_coint: dict[str, object] = {
                            "estimator": "ols",
                            "window": 72,
                            "z_entry": 1.8,
                            "z_exit": 0.15,
                            "min_corr": 0.50,
                            "max_halflife": 0.0,
                            "hedge_mode": hm,
                            "hedge_window": 60,
                            "size_mode": sm,
                            "target_vol_ann": 8.0,
                            "min_size": 0.25,
                            "split_mode": spm,
                            "split_step_z": 0.4 if spm == "grid_4x_tp" else 0.5,
                        }
                        if spm == "grid_4x_tp":
                            prm_coint["grid_tp_z"] = 0.6
                        s_type_a.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_coint_residual",
                                    "params": prm_coint,
                                    "direction": d,
                                    "theme": f"innov_gsr_type_a_coint_{spm}_{hm}_{sm}",
                                    "hypothesis": (
                                        f"Type-A {spm} staggered ladder on 2-leg OLS cointegration residual "
                                        f"with {hm} hedge & {sm} sizing on {tf}."
                                    ),
                                }
                            )
                        )
    streams.append(s_type_a)

    # Stream 0F: Nuclear Physics (Radioactive Decay + Criticality k_eff), Quantum Potential Well, Modern Math Manifold
    s_phys_math: list[AlphaSpec] = []
    for tf in tfs:
        for spm in ("single_1x", "equal_3x", "pyramid_3x", "grid_4x_tp"):
            for sm in ("corr_vol_damp", "fixed_1x", "vol_target"):
                for hm in GSR_HEDGE_MODES:
                    for d in dirs:
                        p_nuc: dict[str, object] = {
                            "window": 72,
                            "fast_vol_win": 16,
                            "z_entry": 1.7,
                            "z_exit": 0.2,
                            "k_crit": 1.35,
                            "min_halflife": 2.0,
                            "max_halflife": 40.0,
                            "mode": "subcritical_scram",
                            "hedge_mode": hm,
                            "hedge_window": 60,
                            "size_mode": sm,
                            "target_vol_ann": 10.0,
                            "min_size": 0.25,
                        }
                        if spm != "single_1x":
                            p_nuc["split_mode"] = spm
                            p_nuc["split_step_z"] = 0.4 if spm == "grid_4x_tp" else 0.5
                            if spm == "grid_4x_tp":
                                p_nuc["grid_tp_z"] = 0.6
                        s_phys_math.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_nuclear_decay_cascade",
                                    "params": p_nuc,
                                    "direction": d,
                                    "theme": f"innov_gsr_nuclear_{spm}_{hm}",
                                    "hypothesis": (
                                        f"Nuclear Physics radioactive half-life decay + k_eff SCRAM ({spm}) "
                                        f"with {hm} hedge & {sm} sizing on {tf} (1x Full-Cash $8,000)."
                                    ),
                                }
                            )
                        )
                        p_q: dict[str, object] = {
                            "window": 80,
                            "z_entry": 1.7,
                            "z_exit": 0.2,
                            "anharmonic_alpha": 0.15,
                            "tunnel_max": 0.45,
                            "mode": "bound_well",
                            "hedge_mode": hm,
                            "hedge_window": 60,
                            "size_mode": sm,
                            "target_vol_ann": 10.0,
                            "min_size": 0.25,
                        }
                        if spm != "single_1x":
                            p_q["split_mode"] = spm
                            p_q["split_step_z"] = 0.4 if spm == "grid_4x_tp" else 0.5
                            if spm == "grid_4x_tp":
                                p_q["grid_tp_z"] = 0.6
                        s_phys_math.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_quantum_potential_well",
                                    "params": p_q,
                                    "direction": d,
                                    "theme": f"innov_gsr_quantum_{spm}_{hm}",
                                    "hypothesis": (
                                        f"Physics anharmonic potential well Hamiltonian H=T+V + WKB tunneling ({spm}) "
                                        f"with {hm} hedge & {sm} sizing on {tf}."
                                    ),
                                }
                            )
                        )
                        p_mm: dict[str, object] = {
                            "fast_win": 20,
                            "slow_win": 96,
                            "fr_entry": 1.4,
                            "fr_exit": 0.25,
                            "w1_min": 0.45,
                            "rough_max": 0.52,
                            "mode": "geodesic_reversion",
                            "hedge_mode": hm,
                            "hedge_window": 60,
                            "size_mode": sm,
                            "target_vol_ann": 10.0,
                            "min_size": 0.25,
                        }
                        if spm != "single_1x":
                            p_mm["split_mode"] = spm
                            p_mm["split_step_z"] = 0.4 if spm == "grid_4x_tp" else 0.5
                            if spm == "grid_4x_tp":
                                p_mm["grid_tp_z"] = 0.6
                        s_phys_math.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_modern_math_manifold",
                                    "params": p_mm,
                                    "direction": d,
                                    "theme": f"innov_gsr_modern_math_{spm}_{hm}",
                                    "hypothesis": (
                                        f"Modern Math Fisher-Rao geodesic + 1D Wasserstein-1 Optimal Transport + Fractal Roughness ({spm}) "
                                        f"with {hm} hedge & {sm} sizing on {tf}."
                                    ),
                                }
                            )
                        )
    streams.append(s_phys_math)

    # Stream 0G: Diverse Non-OU Archetypes (Squeeze Breakout, Macro Percentile Grid, Cross-Leg Momentum, Carry Regime Trend)
    s_diverse: list[AlphaSpec] = []
    for tf in tfs:
        for sm in ("corr_vol_damp", "fixed_1x", "vol_target"):
            for hm in GSR_HEDGE_MODES:
                for d in dirs:
                    s_diverse.append(
                        parse_spec(
                            {
                                "symbol": "GSR",
                                "timeframe": tf,
                                "family": "gsr_squeeze_breakout",
                                "params": {
                                    "window": 20,
                                    "bb_mult": 2.0,
                                    "kc_mult": 1.5,
                                    "min_squeeze": 4,
                                    "mom_window": 12,
                                    "exit_bars": 24,
                                    "hedge_mode": hm,
                                    "hedge_window": 60,
                                    "size_mode": sm,
                                    "target_vol_ann": 10.0,
                                    "min_size": 0.25,
                                },
                                "direction": d,
                                "theme": f"innov_gsr_squeeze_{hm}_{sm}",
                                "hypothesis": f"Volatility BB/Keltner Squeeze Breakout on GSR {tf} ({hm}, {sm}).",
                            }
                        )
                    )
                    s_diverse.append(
                        parse_spec(
                            {
                                "symbol": "GSR",
                                "timeframe": tf,
                                "family": "gsr_macro_percentile_grid",
                                "params": {
                                    "window": 240,
                                    "entry_pct": 0.15,
                                    "exit_pct": 0.48,
                                    "min_corr": 0.45,
                                    "hedge_mode": hm,
                                    "hedge_window": 60,
                                    "size_mode": sm,
                                    "target_vol_ann": 10.0,
                                    "min_size": 0.25,
                                    "split_mode": "equal_3x",
                                    "split_step_z": 0.35,
                                },
                                "direction": d,
                                "theme": f"innov_gsr_macro_pct_grid_{hm}_{sm}",
                                "hypothesis": f"Macro Empirical-CDF Value-Zone Percentile Grid (240b, equal_3x) on GSR {tf} ({hm}, {sm}).",
                            }
                        )
                    )
                    s_diverse.append(
                        parse_spec(
                            {
                                "symbol": "GSR",
                                "timeframe": tf,
                                "family": "gsr_cross_leg_momentum",
                                "params": {
                                    "mom_window": 24,
                                    "vol_window": 48,
                                    "entry_th": 1.2,
                                    "exit_th": 0.15,
                                    "max_hold": 24,
                                    "mode": "relative_trend",
                                    "hedge_mode": hm,
                                    "hedge_window": 60,
                                    "size_mode": sm,
                                    "target_vol_ann": 10.0,
                                    "min_size": 0.25,
                                },
                                "direction": d,
                                "theme": f"innov_gsr_cross_mom_{hm}_{sm}",
                                "hypothesis": f"Dual-Leg volatility-normalized relative strength momentum on GSR {tf} ({hm}, {sm}).",
                            }
                        )
                    )
                    s_diverse.append(
                        parse_spec(
                            {
                                "symbol": "GSR",
                                "timeframe": tf,
                                "family": "gsr_carry_regime_trend",
                                "params": {
                                    "fast": 12,
                                    "slow": 48,
                                    "drift_window": 48,
                                    "long_tstat": 1.2,
                                    "short_hurdle_mult": 1.35,
                                    "exit_tstat": 0.2,
                                    "hedge_mode": hm,
                                    "hedge_window": 60,
                                    "size_mode": sm,
                                    "target_vol_ann": 10.0,
                                    "min_size": 0.25,
                                },
                                "direction": d,
                                "theme": f"innov_gsr_carry_trend_{hm}_{sm}",
                                "hypothesis": f"Carry-aware asymmetric drift t-stat regime trend on GSR {tf} ({hm}, {sm}).",
                            }
                        )
                    )
    streams.append(s_diverse)

    # Stream 0H: Physical-Timescale-Invariant 1H & 30M Short-TF Ladders (8-12 day horizons on 1h/30m bars)
    s_short_phys: list[AlphaSpec] = []
    for tf_s, win_s, fvol_s, min_hl_s, max_hl_s in (
        ("1h", 240, 48, 6.0, 140.0),
        ("1h", 288, 56, 8.0, 160.0),
        ("1h", 192, 40, 5.0, 120.0),
        ("30m", 480, 96, 12.0, 280.0),
    ):
        for spm in ("pyramid_3x", "equal_3x", "single_1x"):
            for sm in ("corr_vol_damp", "vol_target", "dd_throttle"):
                for hm in GSR_HEDGE_MODES:
                    for d in dirs:
                        p_ou_s: dict[str, object] = {
                            "window": win_s,
                            "z_entry": 1.9 if d == "long_short" else 1.7,
                            "z_exit": 0.2 if d == "long_short" else 0.15,
                            "min_halflife": min_hl_s,
                            "max_halflife": max_hl_s,
                            "hedge_mode": hm,
                            "hedge_window": min(win_s, 240) if tf_s == "1h" else win_s,
                            "size_mode": sm,
                            "size_window": min(win_s, 240) if tf_s == "1h" else win_s,
                            "target_vol_ann": 10.0,
                            "min_size": 0.25,
                        }
                        if spm != "single_1x":
                            p_ou_s["split_mode"] = spm
                            p_ou_s["split_step_z"] = 0.5
                        s_short_phys.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf_s,
                                    "family": "gsr_ou_halflife",
                                    "params": p_ou_s,
                                    "direction": d,
                                    "theme": f"innov_gsr_short_phys_ou_{tf_s}_{spm}_{hm}",
                                    "hypothesis": f"Physical-timescale {tf_s} ({win_s}b) OU Half-Life ({spm}) with {hm} & {sm}.",
                                }
                            )
                        )
                        p_nuc_s: dict[str, object] = {
                            "window": win_s,
                            "fast_vol_win": fvol_s,
                            "z_entry": 1.9 if d == "long_short" else 1.7,
                            "z_exit": 0.2 if d == "long_short" else 0.15,
                            "k_crit": 2.0,
                            "min_halflife": min_hl_s,
                            "max_halflife": max_hl_s,
                            "mode": "subcritical_scram",
                            "hedge_mode": hm,
                            "hedge_window": min(win_s, 240) if tf_s == "1h" else win_s,
                            "size_mode": sm,
                            "size_window": min(win_s, 240) if tf_s == "1h" else win_s,
                            "target_vol_ann": 10.0,
                            "min_size": 0.25,
                        }
                        if spm != "single_1x":
                            p_nuc_s["split_mode"] = spm
                            p_nuc_s["split_step_z"] = 0.5
                        s_short_phys.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf_s,
                                    "family": "gsr_nuclear_decay_cascade",
                                    "params": p_nuc_s,
                                    "direction": d,
                                    "theme": f"innov_gsr_short_phys_nuc_{tf_s}_{spm}_{hm}",
                                    "hypothesis": f"Physical-timescale {tf_s} ({win_s}b) Nuclear Decay k_eff SCRAM ({spm}) with {hm} & {sm}.",
                                }
                            )
                        )
    streams.append(s_short_phys)

    # Stream 1: GSR Log-Ratio Z-Score Mean Reversion (with optional z_stop & trend_window)
    s_z: list[AlphaSpec] = []
    for tf in tfs:
        for win in (36, 48, 72, 96, 144):
            for z_e, z_x, z_s in ((1.6, 0.1, 0.0), (2.0, 0.2, 0.0), (2.3, 0.0, 3.8), (1.8, 0.25, 3.5)):
                for tw in (0, 120):
                    for hm in GSR_HEDGE_MODES:
                        for d in dirs:
                            s_z.append(
                                parse_spec(
                                    {
                                        "symbol": "GSR",
                                        "timeframe": tf,
                                        "family": "gsr_zscore_reversion",
                                        "params": {
                                            "window": win,
                                            "z_entry": z_e,
                                            "z_exit": z_x,
                                            "z_stop": z_s,
                                            "trend_window": tw,
                                            "hedge_mode": hm,
                                            "hedge_window": max(40, min(120, win)),
                                        },
                                        "direction": d,
                                        "theme": f"innov_gsr_zscore_{hm}",
                                        "hypothesis": (
                                            f"GSR log-ratio Z-score reversion ({win}b, z={z_e}/{z_x}, z_stop={z_s}, "
                                            f"tw={tw}) using {hm} 1.0x gross exposure on {tf}."
                                        ),
                                    }
                                )
                            )
    streams.append(s_z)

    # Stream 2: Ornstein-Uhlenbeck Half-Life Gated Spread Mean Reversion
    s_ou: list[AlphaSpec] = []
    for tf in tfs:
        for win in (48, 72, 100, 140):
            for z_e, z_x, max_hl in ((1.6, 0.15, 30.0), (1.9, 0.2, 45.0), (2.2, 0.0, 60.0)):
                for hm in GSR_HEDGE_MODES:
                    for d in dirs:
                        s_ou.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_ou_halflife",
                                    "params": {
                                        "window": win,
                                        "z_entry": z_e,
                                        "z_exit": z_x,
                                        "min_halflife": 2.0,
                                        "max_halflife": max_hl,
                                        "hedge_mode": hm,
                                        "hedge_window": max(40, min(120, win)),
                                    },
                                    "direction": d,
                                    "theme": f"innov_gsr_ou_{hm}",
                                    "hypothesis": (
                                        f"GSR Ornstein-Uhlenbeck AR(1) stationary reversion ({win}b, HL<={max_hl}, "
                                        f"z={z_e}/{z_x}) using {hm} on {tf}."
                                    ),
                                }
                            )
                        )
    streams.append(s_ou)

    # Stream 3: 1D Kalman Filter Equilibrium Spread (Reversion & Trend)
    s_kf: list[AlphaSpec] = []
    for tf in tfs:
        for q_n, r_n in ((0.00005, 0.01), (0.0001, 0.01), (0.0003, 0.01), (0.0001, 0.004)):
            for mode in ("reversion", "trend"):
                for z_e, z_x in ((1.5, 0.15), (1.9, 0.2), (2.3, 0.1)):
                    for hm in GSR_HEDGE_MODES:
                        for d in dirs:
                            s_kf.append(
                                parse_spec(
                                    {
                                        "symbol": "GSR",
                                        "timeframe": tf,
                                        "family": "gsr_kalman_spread",
                                        "params": {
                                            "q_noise": q_n,
                                            "r_noise": r_n,
                                            "z_entry": z_e,
                                            "z_exit": z_x,
                                            "mode": mode,
                                            "hedge_mode": hm,
                                            "hedge_window": 72,
                                        },
                                        "direction": d,
                                        "theme": f"innov_gsr_kalman_{mode}_{hm}",
                                        "hypothesis": (
                                            f"GSR 1D Kalman {mode} (q={q_n}, r={r_n}, z={z_e}/{z_x}) using {hm} on {tf}."
                                        ),
                                    }
                                )
                            )
    streams.append(s_kf)

    # Stream 4: Secular GSR Ratio Trend Following & Regime Breakouts
    s_tr: list[AlphaSpec] = []
    for tf in tfs:
        for fast, slow in ((8, 32), (12, 48), (16, 64), (20, 80)):
            for er_min, bz in ((0.18, 0.0), (0.25, 0.1), (0.32, 0.2)):
                for hm in GSR_HEDGE_MODES:
                    for d in dirs:
                        s_tr.append(
                            parse_spec(
                                {
                                    "symbol": "GSR",
                                    "timeframe": tf,
                                    "family": "gsr_ratio_trend",
                                    "params": {
                                        "fast": fast,
                                        "slow": slow,
                                        "er_period": max(12, fast * 2),
                                        "er_min": er_min,
                                        "band_z": bz,
                                        "hedge_mode": hm,
                                        "hedge_window": slow,
                                    },
                                    "direction": d,
                                    "theme": f"innov_gsr_trend_{hm}",
                                    "hypothesis": (
                                        f"GSR secular ratio trend (EMA {fast}/{slow}, ER>={er_min}, band={bz}) "
                                        f"using {hm} on {tf}."
                                    ),
                                }
                            )
                        )
    streams.append(s_tr)

    # Stream 5: Physics / Statistical Regime & Compositional Cross-Pollination on GSR Ratio
    s_phys: list[AlphaSpec] = []
    for tf in tfs:
        for hm in GSR_HEDGE_MODES:
            for d in dirs:
                for eq_p, damp, z_e in ((24, 1.5, 1.6), (36, 1.8, 1.9)):
                    s_phys.append(
                        parse_spec(
                            {
                                "symbol": "GSR",
                                "timeframe": tf,
                                "family": "damped_oscillator_reversion",
                                "params": {
                                    "eq_period": eq_p,
                                    "atr_period": 14,
                                    "k": 1.0,
                                    "damping": damp,
                                    "z_entry": z_e,
                                    "hedge_mode": hm,
                                    "hedge_window": 60,
                                },
                                "direction": d,
                                "theme": f"innov_gsr_hooke_{hm}",
                                "hypothesis": f"GSR Hooke damped spring reversion (eq={eq_p}, z={z_e}) with {hm} on {tf}.",
                            }
                        )
                    )
                for win, vr_b, z_e in ((36, 0.10, 1.6), (48, 0.14, 1.8)):
                    s_phys.append(
                        parse_spec(
                            {
                                "symbol": "GSR",
                                "timeframe": tf,
                                "family": "hurst_variance_regime",
                                "params": {
                                    "lag_q": 4,
                                    "window": win,
                                    "vr_band": vr_b,
                                    "z_entry": z_e,
                                    "hedge_mode": hm,
                                    "hedge_window": 60,
                                },
                                "direction": d,
                                "theme": f"innov_gsr_hurst_{hm}",
                                "hypothesis": f"GSR Hurst VR regime switcher ({win}b, band={vr_b}) with {hm} on {tf}.",
                            }
                        )
                    )
                for ent, ex in ((20, 8), (35, 14), (50, 20)):
                    s_phys.append(
                        parse_spec(
                            {
                                "symbol": "GSR",
                                "timeframe": tf,
                                "family": "donchian_breakout",
                                "params": {"entry": ent, "exit": ex, "hedge_mode": hm, "hedge_window": 60},
                                "direction": d,
                                "theme": f"innov_gsr_donchian_{hm}",
                                "hypothesis": f"GSR Donchian {ent}/{ex} ratio breakout with {hm} on {tf}.",
                            }
                        )
                    )
    streams.append(s_phys)

    max_len = max(len(st) for st in streams)
    for idx in range(max_len):
        for st in streams:
            if idx < len(st):
                yield st[idx]


def _intraday_candidate_stream_for_symbol(symbol: str) -> Iterator[AlphaSpec]:
    """Dedicated round-robin generator of pure Intraday (`5m`/`15m`/`30m`, EOD-flat) strategies.

    Covers Opening Range Breakout (London/NY/Asia), Daily Anchored VWAP, Session-Gated Reversal,
    Asia Box Breakout, PDH/PDL Breakout & Turtle-Soup Sweep Fade, Intraday Volatility Squeeze,
    Intraday Cumulative Volume Delta (Trend/Divergence), Overnight Drift Fade/Drive, and
    EOD-flat Compositional Intraday Regimes.
    """
    if symbol.upper() == "GSR":
        yield from _gsr_intraday_candidate_stream()
        return
    intra_tfs = INTRADAY_TIMEFRAMES  # ("5m", "15m", "30m")
    dirs_all = ("long_short", "long_only", "short_only")
    streams: list[list[AlphaSpec]] = []

    # 1. London / NY / Asia Opening Range Breakout (ORB — breakout & retest)
    s_orb: list[AlphaSpec] = []
    orb_presets = [
        (7, 0, 60, 20, "london_1h"),
        (7, 0, 30, 19, "london_30m"),
        (13, 30, 30, 21, "ny_cash_30m"),
        (13, 0, 60, 21, "ny_1h"),
        (0, 0, 60, 18, "asia_1h"),
    ]
    for tf in intra_tfs:
        for sh, sm, dur, eod, tag in orb_presets:
            if tf == "30m" and sm % 30 != 0:
                continue
            for mode in ("breakout", "retest"):
                for buf, max_r in ((0.0, 0.0), (0.15, 1.5), (0.0, 1.0)):
                    for d in dirs_all:
                        s_orb.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "intraday_orb",
                                    "params": {
                                        "orb_start_hour_utc": sh,
                                        "orb_start_min_utc": sm,
                                        "orb_minutes": dur,
                                        "eod_hour_utc": eod,
                                        "buffer_frac": buf,
                                        "max_range_pct": max_r,
                                        "mode": mode,
                                        "max_trades_per_day": 1,
                                    },
                                    "direction": d,
                                    "eod_flat_hour_utc": eod,
                                    "theme": f"innov_intraday_orb_{tag}",
                                    "hypothesis": (
                                        f"Intraday {tag.upper()} ORB ({mode}, buf={buf}, max_rng={max_r}%) "
                                        f"on {symbol} {tf}, flat at {eod}:00 UTC."
                                    ),
                                }
                            )
                        )
    streams.append(s_orb)

    # 2. Daily / Session Anchored VWAP (mean_reversion & trend_pullback)
    s_avwap: list[AlphaSpec] = []
    for tf in intra_tfs:
        for anchor_h, sess_s, eod in ((0, 0, 21), (0, 7, 21), (7, 7, 20), (13, 13, 21)):
            for mode in ("mean_reversion", "trend_pullback"):
                for z_e, z_x, mh in ((1.6, 0.2, 12), (2.0, 0.1, 18), (2.3, 0.3, 0)):
                    for d in dirs_all:
                        s_avwap.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "daily_anchored_vwap",
                                    "params": {
                                        "anchor_hour_utc": anchor_h,
                                        "session_start_hour_utc": sess_s,
                                        "eod_hour_utc": eod,
                                        "z_entry": z_e,
                                        "z_exit": z_x,
                                        "min_bars": 6,
                                        "max_hold": mh,
                                        "mode": mode,
                                    },
                                    "direction": d,
                                    "eod_flat_hour_utc": eod,
                                    "theme": f"innov_intraday_avwap_{mode[:4]}",
                                    "hypothesis": (
                                        f"Daily Anchored VWAP (anchor={anchor_h}UTC, {mode}, z={z_e}/{z_x}) "
                                        f"on {symbol} {tf}, flat at {eod}:00 UTC."
                                    ),
                                }
                            )
                        )
    streams.append(s_avwap)

    # 3. Session-Gated Intraday Reversal
    s_rev: list[AlphaSpec] = []
    for tf in intra_tfs:
        for sh, eh, stag in ((7, 13, "london"), (13, 20, "ny"), (12, 18, "overlap"), (7, 20, "active")):
            for rp, os_th, ob_th, ibs_c in ((8, 22.0, 78.0, 0.30), (10, 25.0, 75.0, 0.35), (14, 28.0, 72.0, 0.0)):
                for hb in (8, 14):
                    for d in dirs_all:
                        s_rev.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "session_gated_reversal",
                                    "params": {
                                        "start_hour_utc": sh,
                                        "end_hour_utc": eh,
                                        "rsi_period": rp,
                                        "oversold": os_th,
                                        "overbought": ob_th,
                                        "exit_mid": 50.0,
                                        "ibs_confirm": ibs_c,
                                        "hold_bars": hb,
                                    },
                                    "direction": d,
                                    "eod_flat_hour_utc": eh,
                                    "theme": f"innov_intraday_sessrev_{stag}",
                                    "hypothesis": (
                                        f"Session-gated {stag} ({sh}-{eh} UTC) RSI({rp}) exhaustion reversal "
                                        f"(ibs<={ibs_c}) on {symbol} {tf}, flat at {eh}:00 UTC."
                                    ),
                                }
                            )
                        )
    streams.append(s_rev)

    # 4. Asia Box Breakout Variants
    s_asia: list[AlphaSpec] = []
    for tf in intra_tfs:
        for r0, r1, eod in ((0, 7, 20), (0, 6, 18), (0, 7, 17), (1, 8, 21), (0, 8, 20)):
            for max_r in (0.0, 0.8, 1.2, 1.8):
                for d in dirs_all:
                    s_asia.append(
                        parse_spec(
                            {
                                "symbol": symbol,
                                "timeframe": tf,
                                "family": "asia_range_breakout",
                                "params": {
                                    "range_start_hour_utc": r0,
                                    "range_end_hour_utc": r1,
                                    "eod_hour_utc": eod,
                                    "max_range_pct": max_r,
                                },
                                "direction": d,
                                "eod_flat_hour_utc": eod,
                                "theme": "innov_intraday_asia_box",
                                "hypothesis": (
                                    f"Asia Box ({r0:02d}-{r1:02d} UTC, max_rng={max_r}%) breakout "
                                    f"on {symbol} {tf}, flat at {eod}:00 UTC."
                                ),
                            }
                        )
                    )
    streams.append(s_asia)

    # 5. Institutional PDH/PDL Breakout & Turtle-Soup Liquidity-Sweep Fade
    s_pdhl: list[AlphaSpec] = []
    for tf in intra_tfs:
        for mode in ("sweep_fade", "breakout"):
            for ss, eod in ((7, 21), (13, 21), (0, 22)):
                for hb, mt in ((10, 1), (16, 2), (24, 2)):
                    for d in dirs_all:
                        s_pdhl.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "prev_day_hl_intraday",
                                    "params": {
                                        "session_start_hour_utc": ss,
                                        "eod_hour_utc": eod,
                                        "mode": mode,
                                        "hold_bars": hb,
                                        "max_trades_per_day": mt,
                                    },
                                    "direction": d,
                                    "eod_flat_hour_utc": eod,
                                    "theme": f"innov_intraday_pdhl_{mode[:5]}",
                                    "hypothesis": (
                                        f"Previous-Day High/Low {mode} ({ss}-{eod} UTC, hold={hb}) "
                                        f"on {symbol} {tf}, flat at {eod}:00 UTC."
                                    ),
                                }
                            )
                        )
    streams.append(s_pdhl)

    # 6. Intraday Volatility Compression Squeeze Breakout
    s_sqz: list[AlphaSpec] = []
    for tf in intra_tfs:
        for ss, eod in ((6, 21), (12, 21), (0, 22)):
            for bb_p, bb_k, kc_m in ((16, 1.8, 1.5), (20, 2.0, 1.5), (24, 1.6, 1.3)):
                for vm, hb in ((1.2, 12), (1.5, 18), (0.0, 16)):
                    for d in dirs_all:
                        s_sqz.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "intraday_squeeze_breakout",
                                    "params": {
                                        "session_start_hour_utc": ss,
                                        "eod_hour_utc": eod,
                                        "bb_period": bb_p,
                                        "bb_k": bb_k,
                                        "kc_mult": kc_m,
                                        "vol_mult": vm,
                                        "hold_bars": hb,
                                    },
                                    "direction": d,
                                    "eod_flat_hour_utc": eod,
                                    "theme": "innov_intraday_squeeze",
                                    "hypothesis": (
                                        f"Intraday BB({bb_p},{bb_k})/KC({kc_m}) squeeze breakout (vol>={vm}x) "
                                        f"on {symbol} {tf}, flat at {eod}:00 UTC."
                                    ),
                                }
                            )
                        )
    streams.append(s_sqz)

    # 7. Intraday Cumulative Volume Delta (Order-Flow Trend & Divergence)
    s_cvd: list[AlphaSpec] = []
    for tf in intra_tfs:
        for mode in ("trend", "divergence"):
            for anchor_h, ss, eod in ((0, 7, 21), (0, 13, 21), (7, 7, 20)):
                for lb, z_th, hb in ((12, 1.4, 10), (16, 1.6, 14), (24, 1.8, 18)):
                    for d in dirs_all:
                        s_cvd.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "intraday_cvd_imbalance",
                                    "params": {
                                        "anchor_hour_utc": anchor_h,
                                        "session_start_hour_utc": ss,
                                        "eod_hour_utc": eod,
                                        "lookback": lb,
                                        "z_thresh": z_th,
                                        "hold_bars": hb,
                                        "mode": mode,
                                    },
                                    "direction": d,
                                    "eod_flat_hour_utc": eod,
                                    "theme": f"innov_intraday_cvd_{mode[:4]}",
                                    "hypothesis": (
                                        f"Intraday CVD order-flow {mode} (anchor={anchor_h}UTC, lb={lb}, z={z_th}) "
                                        f"on {symbol} {tf}, flat at {eod}:00 UTC."
                                    ),
                                }
                            )
                        )
    streams.append(s_cvd)

    # 8. Overnight / Pre-Session Drift Fade & Opening Drive
    s_gap: list[AlphaSpec] = []
    for tf in intra_tfs:
        for ref_h, open_h, eod, tag in ((20, 7, 20, "ldn"), (20, 13, 21, "ny"), (6, 13, 21, "preny")):
            for mode in ("fade", "drive"):
                for min_d, mh in ((0.30, 0), (0.50, 16), (0.80, 24)):
                    for d in dirs_all:
                        s_gap.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "overnight_gap_intraday",
                                    "params": {
                                        "ref_hour_utc": ref_h,
                                        "open_hour_utc": open_h,
                                        "eod_hour_utc": eod,
                                        "min_drift_pct": min_d,
                                        "max_drift_pct": 4.5,
                                        "max_hold": mh,
                                        "mode": mode,
                                    },
                                    "direction": d,
                                    "eod_flat_hour_utc": eod,
                                    "theme": f"innov_intraday_gap_{tag}_{mode}",
                                    "hypothesis": (
                                        f"Overnight drift {mode} ({ref_h}->{open_h} UTC, >={min_d}%) "
                                        f"on {symbol} {tf}, flat at {eod}:00 UTC."
                                    ),
                                }
                            )
                        )
    streams.append(s_gap)

    # 9. EOD-Flat Intraday Compositional Pairs (Daily Anchored VWAP / Kalman x Microstructure Triggers)
    s_icomp: list[AlphaSpec] = []
    intra_gates = [
        ("daily_anchored_vwap", {"anchor_hour_utc": 0, "session_start_hour_utc": 7, "eod_hour_utc": 21, "z_entry": 1.6, "z_exit": 0.2, "mode": "trend_pullback"}),
        ("kalman_efficiency_trend", {"er_period": 14, "slope_bars": 4, "slope_atr_thresh": 0.25}),
        ("intraday_cvd_imbalance", {"anchor_hour_utc": 0, "session_start_hour_utc": 7, "eod_hour_utc": 21, "lookback": 14, "z_thresh": 1.3, "hold_bars": 14, "mode": "trend"}),
    ]
    intra_triggers = [
        ("session_gated_reversal", {"start_hour_utc": 7, "end_hour_utc": 20, "rsi_period": 10, "oversold": 28.0, "overbought": 72.0, "ibs_confirm": 0.35, "hold_bars": 10}, "dip_in_regime"),
        ("prev_day_hl_intraday", {"session_start_hour_utc": 7, "eod_hour_utc": 21, "mode": "sweep_fade", "hold_bars": 12, "max_trades_per_day": 2}, "agree"),
        ("liquidity_sweep_reversal", {"lookback": 18, "min_wick_ratio": 0.28, "hold_bars": 8}, "dip_in_regime"),
        ("intraday_squeeze_breakout", {"session_start_hour_utc": 7, "eod_hour_utc": 21, "bb_period": 18, "bb_k": 1.8, "kc_mult": 1.5, "vol_mult": 1.2, "hold_bars": 14}, "filter"),
    ]
    for tf in intra_tfs:
        for gf, gp in intra_gates:
            for ef, ep, comb in intra_triggers:
                if gf == ef:
                    continue
                for d in dirs_all:
                    s_icomp.append(
                        parse_spec(
                            {
                                "symbol": symbol,
                                "timeframe": tf,
                                "family": "compositional_signal",
                                "params": {
                                    "gate_family": gf,
                                    "gate_params": gp,
                                    "entry_family": ef,
                                    "entry_params": ep,
                                    "combine": comb,
                                },
                                "direction": d,
                                "eod_flat_hour_utc": 21,
                                "theme": "innov_intraday_compositional",
                                "hypothesis": (
                                    f"Intraday EOD-flat Compositional ({gf} [{comb}] {ef}) "
                                    f"on {symbol} {tf}, flat at 21:00 UTC."
                                ),
                            }
                        )
                    )
    streams.append(s_icomp)

    max_len = max(len(st) for st in streams)
    for idx in range(max_len):
        for st in streams:
            if idx < len(st):
                cand = st[idx]
                assert cand.sl_pct == 0.0 and cand.tp_pct == 0.0 and cand.time_stop_bars == 0
                yield cand


def _candidate_stream_for_symbol(symbol: str, preferred_tfs: tuple[str, ...]) -> Iterator[AlphaSpec]:
    """Deterministic, open-ended generator of Signal-only AlphaSpecs (`sl=0, tp=0, time_stop=0`)."""
    if symbol.upper() == "GSR":
        yield from _gsr_swing_candidate_stream(preferred_tfs)
        return
    tfs = list(dict.fromkeys([*preferred_tfs, "1h", "4h", "30m", "15m", "1d", "5m"]))
    dirs_for_sym = ("short_only", "long_short", "long_only")

    # 1. Interleaved round-robin streams across all novel & compositional mechanisms
    streams: list[list[AlphaSpec]] = []

    # Stream A: Hurst Variance-Ratio Statistical Regime Switchers
    s_hurst: list[AlphaSpec] = []
    for tf in tfs:
        for lag_q in (3, 4, 6, 8):
            for win in (36, 48, 72, 96):
                if win < lag_q * 4:
                    continue
                for band, z_e in ((0.12, 1.6), (0.16, 1.8), (0.20, 2.0)):
                    for d in dirs_for_sym:
                        s_hurst.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "hurst_variance_regime",
                                    "params": {"lag_q": lag_q, "window": win, "vr_band": band, "z_entry": z_e},
                                    "direction": d,
                                    "theme": "innov_hurst_variance_regime",
                                    "hypothesis": (
                                        f"Signal-only Variance-Ratio VR({lag_q},{win}) on {symbol} {tf}: "
                                        f"follows momentum when VR>{1+band:.2f}, fades |z|>={z_e} when VR<{1-band:.2f}, flat in random walk."
                                    ),
                                }
                            )
                        )
    streams.append(s_hurst)

    # Stream B: Rolling VWAP + Volume Surge Dislocation (Absorption vs Thrust)
    s_vwap: list[AlphaSpec] = []
    for tf in tfs:
        for mode in ("absorption_reversion", "thrust_breakout"):
            for win in (20, 32, 48, 72):
                for z_v, v_m in ((1.6, 1.25), (2.0, 1.45), (2.3, 1.70)):
                    for hold in (6, 12):
                        for d in dirs_for_sym:
                            s_vwap.append(
                                parse_spec(
                                    {
                                        "symbol": symbol,
                                        "timeframe": tf,
                                        "family": "vwap_volume_dislocation",
                                        "params": {
                                            "window": win,
                                            "z_vwap": z_v,
                                            "vol_mult": v_m,
                                            "mode": mode,
                                            "max_hold": hold,
                                        },
                                        "direction": d,
                                        "theme": f"innov_vwap_{mode[:6]}",
                                        "hypothesis": (
                                            f"Signal-only VWAP({win}) {mode} on {symbol} {tf}: "
                                            f"requires |z|>={z_v} with relative volume >={v_m}x."
                                        ),
                                    }
                                )
                            )
    streams.append(s_vwap)

    # Stream C: Adaptive Kalman-Efficiency Signal-to-Noise Trend Filter
    s_kalman: list[AlphaSpec] = []
    for tf in tfs:
        for er_p in (12, 18, 28, 40):
            for sl_b in (3, 5, 8):
                for sl_th in (0.25, 0.40, 0.55):
                    for d in dirs_for_sym:
                        s_kalman.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "kalman_efficiency_trend",
                                    "params": {
                                        "er_period": er_p,
                                        "slope_bars": sl_b,
                                        "slope_atr_thresh": sl_th,
                                        "fast": 3,
                                        "slow": 30,
                                    },
                                    "direction": d,
                                    "theme": "innov_kalman_efficiency",
                                    "hypothesis": (
                                        f"Signal-only Adaptive Kalman-ER({er_p}) on {symbol} {tf}: "
                                        f"enters only when {sl_b}-bar normalized slope >= {sl_th} ATR."
                                    ),
                                }
                            )
                        )
    streams.append(s_kalman)

    # Stream D: Stop-Hunt / Liquidity Sweep Microstructure & Semivariance Skew
    s_micro: list[AlphaSpec] = []
    for tf in tfs:
        for lb in (16, 24, 40, 60):
            for wk in (0.28, 0.38):
                for hold in (6, 10, 16):
                    for d in dirs_for_sym:
                        s_micro.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "liquidity_sweep_reversal",
                                    "params": {"lookback": lb, "min_wick_ratio": wk, "hold_bars": hold},
                                    "direction": d,
                                    "theme": "innov_liquidity_sweep",
                                    "hypothesis": (
                                        f"Signal-only {lb}-bar liquidity sweep rejection (wick>={wk:.0%}) on {symbol} {tf}."
                                    ),
                                }
                            )
                        )
        for sw in (24, 36, 60):
            for sth in (0.22, 0.32, 0.42):
                for smode in ("momentum", "contrarian"):
                    for d in dirs_for_sym:
                        s_micro.append(
                            parse_spec(
                                {
                                    "symbol": symbol,
                                    "timeframe": tf,
                                    "family": "asymmetric_semivariance",
                                    "params": {"window": sw, "skew_thresh": sth, "mode": smode},
                                    "direction": d,
                                    "theme": "innov_semivariance_skew",
                                    "hypothesis": (
                                        f"Signal-only realized semivariance skew ({sw}b, thresh={sth}, {smode}) on {symbol} {tf}."
                                    ),
                                }
                            )
                        )
    streams.append(s_micro)

    # Stream E: Open-Ended Two-Layer Compositional Signals (Regime Gate x Trigger)
    s_comp: list[AlphaSpec] = []
    gates = [
        ("kalman_efficiency_trend", {"er_period": 16, "slope_bars": 4, "slope_atr_thresh": 0.25}),
        ("hurst_variance_regime", {"lag_q": 4, "window": 48, "vr_band": 0.12, "z_entry": 1.6}),
        ("asymmetric_semivariance", {"window": 36, "skew_thresh": 0.24, "mode": "momentum"}),
        ("rsi_regime", {"period": 14, "upper": 54, "mid": 50, "lower": 46}),
        ("heiken_ma_cross", {"ma": "ema", "fast": 9, "slow": 26}),
    ]
    triggers = [
        ("liquidity_sweep_reversal", {"lookback": 20, "min_wick_ratio": 0.28, "hold_bars": 8}, "dip_in_regime"),
        ("vwap_volume_dislocation", {"window": 24, "z_vwap": 1.6, "vol_mult": 1.25, "mode": "absorption_reversion", "max_hold": 8}, "dip_in_regime"),
        ("vwap_volume_dislocation", {"window": 24, "z_vwap": 1.5, "vol_mult": 1.30, "mode": "thrust_breakout", "max_hold": 10}, "filter"),
        ("donchian_breakout", {"entry": 24, "exit": 10}, "filter"),
        ("ibs_reversion", {"low_threshold": 0.20, "high_threshold": 0.80, "exit_long": 0.65, "exit_short": 0.35, "max_hold": 6}, "dip_in_regime"),
        ("impulse_efficiency", {"k": 3, "w": 20, "z_threshold": 1.8, "er_threshold": 0.72, "hold_bars": 10, "mode": "continuation"}, "agree"),
    ]
    for tf in tfs:
        for g_fam, g_p in gates:
            for e_fam, e_p, comb in triggers:
                if g_fam == e_fam:
                    continue
                for d in dirs_for_sym:
                    s_comp.append(
                        parse_spec(
                            {
                                "symbol": symbol,
                                "timeframe": tf,
                                "family": "compositional_signal",
                                "params": {
                                    "gate_family": g_fam,
                                    "gate_params": g_p,
                                    "entry_family": e_fam,
                                    "entry_params": e_p,
                                    "combine": comb,
                                },
                                "direction": d,
                                "theme": "innov_compositional_signal",
                                "hypothesis": (
                                    f"Compositional Signal ({g_fam} [{comb}] {e_fam}) on {symbol} {tf} — pure Signal innovation."
                                ),
                            }
                        )
                    )
    streams.append(s_comp)

    # Stream F: Physics-Inspired OHLC Signals (Kinematics, Damped Oscillator, Thermo Entropy, Fluid Reynolds)
    s_physics: list[AlphaSpec] = []
    for tf in tfs:
        for d in dirs_for_sym:
            for v_p, a_p, v_th in ((8, 5, 0.12), (12, 6, 0.15)):
                s_physics.append(
                    parse_spec(
                        {
                            "symbol": symbol,
                            "timeframe": tf,
                            "family": "kinematic_jerk_momentum",
                            "params": {"vel_period": v_p, "acc_period": a_p, "atr_period": 14, "v_thresh": v_th},
                            "direction": d,
                            "theme": "innov_physics_kinematic",
                            "hypothesis": f"Physics Kinematic Momentum (v={v_p}, a={a_p}, thr={v_th}) on {symbol} {tf}.",
                        }
                    )
                )
            for eq_p, c_d, z_e in ((24, 1.5, 1.5), (36, 1.8, 1.8)):
                s_physics.append(
                    parse_spec(
                        {
                            "symbol": symbol,
                            "timeframe": tf,
                            "family": "damped_oscillator_reversion",
                            "params": {"eq_period": eq_p, "atr_period": 14, "k": 1.0, "damping": c_d, "z_entry": z_e},
                            "direction": d,
                            "theme": "innov_physics_oscillator",
                            "hypothesis": f"Physics Hooke Damped Oscillator (eq={eq_p}, damp={c_d}, z={z_e}) on {symbol} {tf}.",
                        }
                    )
                )
            for win, h_m, dr_m in ((30, 1.25, 0.15), (45, 1.20, 0.25)):
                s_physics.append(
                    parse_spec(
                        {
                            "symbol": symbol,
                            "timeframe": tf,
                            "family": "thermo_entropy_regime",
                            "params": {"window": win, "entropy_max": h_m, "drift_min": dr_m},
                            "direction": d,
                            "theme": "innov_physics_entropy",
                            "hypothesis": f"Physics Thermo Shannon Entropy (win={win}, H<={h_m}) on {symbol} {tf}.",
                        }
                    )
                )
            for f_n, s_n, re_c in ((8, 28, 0.35), (10, 36, 0.45)):
                s_physics.append(
                    parse_spec(
                        {
                            "symbol": symbol,
                            "timeframe": tf,
                            "family": "fluid_reynolds_breakout",
                            "params": {"fast": f_n, "slow": s_n, "visc_period": 20, "re_crit": re_c},
                            "direction": d,
                            "theme": "innov_physics_reynolds",
                            "hypothesis": f"Physics Fluid Reynolds Breakout (fast={f_n}, slow={s_n}, Re>={re_c}) on {symbol} {tf}.",
                        }
                    )
                )
    streams.insert(0, s_physics)

    max_len = max(len(st) for st in streams)
    for idx in range(max_len):
        for st in streams:
            if idx < len(st):
                cand = st[idx]
                assert cand.sl_pct == 0.0 and cand.tp_pct == 0.0 and cand.time_stop_bars == 0
                yield cand


def _select_diverse_from_pool(
    pool: list[AlphaSpec],
    quota: int,
    *,
    surrogate: object | None,
    mined_fam_dir: Counter[tuple[str, str]],
    mined_keys: set[str],
    tf_penalty: float = 3.0,
    seed_hedge_counts: Counter[str] | None = None,
) -> list[AlphaSpec]:
    if quota <= 0 or not pool:
        return []
    ucb_by_key = {
        spec.key(): (surrogate.predict(extract_alpha_features(spec)).ucb_score if surrogate is not None else 0.0)
        for spec in pool
    }
    fam_counts: Counter[str] = Counter()
    tf_counts: Counter[str] = Counter()
    dir_counts: Counter[str] = Counter()
    hedge_counts: Counter[str] = Counter(seed_hedge_counts or {})
    size_counts: Counter[str] = Counter()
    combo_counts: Counter[tuple[str, str]] = Counter()

    remaining = [s for s in pool if s.key() not in mined_keys]
    picked: list[AlphaSpec] = []
    while len(picked) < quota and remaining:
        best_idx = 0
        best_score = float("inf")
        for idx, spec in enumerate(remaining):
            k = spec.key()
            hm = str((spec.params or {}).get("hedge_mode", "")).lower()
            sm = str((spec.params or {}).get("size_mode", "")).lower()
            novel_bonus = 0.0
            if mined_fam_dir[(spec.family, spec.direction)] < 5:
                if spec.family == "symbolic_gp" and spec.direction == "short_only" and dir_counts["short_only"] == 0:
                    novel_bonus = 12.0
                elif fam_counts[spec.family] == 0:
                    novel_bonus = 8.0
            score = (
                12.0 * combo_counts[(spec.family, spec.timeframe)]
                + 6.0 * fam_counts[spec.family]
                + tf_penalty * tf_counts[spec.timeframe]
                + 1.5 * dir_counts[spec.direction]
                + (8.0 * hedge_counts[hm] if hm else 0.0)
                + (2.5 * size_counts[sm] if sm else 0.0)
                - 4.0 * ucb_by_key[k]
                - novel_bonus
                + idx * 1e-6
            )
            if score < best_score:
                best_score = score
                best_idx = idx
        chosen = remaining.pop(best_idx)
        mined_keys.add(chosen.key())
        fam_counts[chosen.family] += 1
        tf_counts[chosen.timeframe] += 1
        dir_counts[chosen.direction] += 1
        ch_hm = str((chosen.params or {}).get("hedge_mode", "")).lower()
        if ch_hm:
            hedge_counts[ch_hm] += 1
        ch_sm = str((chosen.params or {}).get("size_mode", "")).lower()
        if ch_sm:
            size_counts[ch_sm] += 1
        combo_counts[(chosen.family, chosen.timeframe)] += 1
        picked.append(chosen)
    return picked


def generate_novel_alpha_specs(
    store: AlphaModelStore,
    symbol: str,
    quota: int,
    *,
    exclude_keys: set[str] | None = None,
    use_surrogate: bool = True,
    min_intraday_share: float = 0.40,
) -> list[AlphaSpec]:
    """Generate `quota` strictly unmined Signal-only AlphaSpecs guided by Bayesian Ridge UCB surrogate.

    Enforces a dedicated Intraday (`5m`/`15m`/`30m`, EOD-flat) slice controlled by ``min_intraday_share``
    (default 40%), balanced evenly across `5m`, `15m`, and `30m`, interleaved with swing candidates so
    higher-timeframe Sharpe bias never starves intraday discovery.
    """
    if quota <= 0:
        return []
    catalog = store.load_catalog()
    mined_keys = {str(info.get("spec_key", "")) for info in (catalog.get("models") or {}).values()}
    rejected_hashes = store.load_rejected_key_hashes() if hasattr(store, "load_rejected_key_hashes") else set()
    if exclude_keys:
        mined_keys |= set(exclude_keys)

    def _is_tried(spec_k: str) -> bool:
        return (spec_k in mined_keys) or (bool(rejected_hashes) and spec_key_hash(spec_k) in rejected_hashes)

    # Inspect OOS Sharpe by timeframe for this symbol so high-signal timeframes are prioritized first
    tf_scores: dict[str, list[float]] = {}
    for mid, info in (catalog.get("models") or {}).items():
        if info.get("symbol") != symbol:
            continue
        m_path = store.models_dir / mid / "latest_metrics.json"
        if m_path.is_file():
            try:
                import json

                m = json.loads(m_path.read_text(encoding="utf-8"))
                tf = str(m.get("timeframe", ""))
                oos_sr = float(m.get("oos_sharpe_ann", 0.0))
                if tf:
                    tf_scores.setdefault(tf, []).append(oos_sr)
            except OSError:
                pass
    preferred_tfs = tuple(
        tf for tf, vals in sorted(tf_scores.items(), key=lambda kv: -(sum(kv[1]) / max(1, len(kv[1]))))
    ) or ("1h", "4h", "30m")

    surrogate = None
    if use_surrogate:
        ranker, _f, _q, _p = build_alpha_surrogate_from_store(store)
        if ranker.is_ready:
            surrogate = ranker

    mined_fam_dir: Counter[tuple[str, str]] = Counter(
        (str(info.get("family", "")), str(info.get("direction", "")))
        for info in (catalog.get("models") or {}).values()
    )

    # 1. Dedicated Intraday Track (5m / 15m / 30m, EOD-flat) — guaranteed share every round!
    share = max(0.0, min(1.0, float(min_intraday_share)))
    intra_quota = min(quota, max(1 if (share > 0.0 and quota >= 2) else 0, int(round(quota * share))))
    intra_picked: list[AlphaSpec] = []
    if intra_quota > 0:
        intra_pool_cap = min(540, max(180, intra_quota * 20))
        intra_pool: list[AlphaSpec] = []
        seen_intra: set[str] = set()
        intra_gp = _build_evolved_gp_alpha_specs(
            store,
            symbol,
            GSR_INTRADAY_TIMEFRAMES if symbol.upper() == "GSR" else INTRADAY_TIMEFRAMES,
            mined_keys,
            count=max(9, intra_quota),
            intraday_only=True,
        )
        for spec in intra_gp:
            k = spec.key()
            if not _is_tried(k) and k not in seen_intra:
                seen_intra.add(k)
                intra_pool.append(spec)
        for spec in _intraday_candidate_stream_for_symbol(symbol):
            k = spec.key()
            if _is_tried(k) or k in seen_intra:
                continue
            seen_intra.add(k)
            intra_pool.append(spec)
            if len(intra_pool) >= intra_pool_cap:
                break
        # High TF penalty (9.0) guarantees balanced rotation across ALL THREE 5m, 15m, and 30m!
        intra_picked = _select_diverse_from_pool(
            intra_pool,
            intra_quota,
            surrogate=surrogate,
            mined_fam_dir=mined_fam_dir,
            mined_keys=mined_keys,
            tf_penalty=9.0,
        )

    # 2. General / Swing + Multi-TF Track for remaining quota
    rem_quota = quota - len(intra_picked)
    general_picked: list[AlphaSpec] = []
    if rem_quota > 0:
        gp_specs = _build_evolved_gp_alpha_specs(store, symbol, preferred_tfs, mined_keys, count=max(12, rem_quota * 2))
        if surrogate is None and symbol.upper() != "GSR":
            gp_iter = iter(gp_specs)
            det_iter = _candidate_stream_for_symbol(symbol, preferred_tfs)
            turn = 0
            while len(general_picked) < rem_quota:
                turn += 1
                spec = next(gp_iter, None) if (turn % 3 == 1) else None
                if spec is None:
                    spec = next(det_iter, None)
                if spec is None:
                    spec = next(gp_iter, None)
                if spec is None:
                    break
                k = spec.key()
                if _is_tried(k):
                    continue
                mined_keys.add(k)
                general_picked.append(spec)
        else:
            pool_cap = min(750, max(240, rem_quota * 25))
            pool: list[AlphaSpec] = []
            seen_pool: set[str] = set()
            for spec in gp_specs:
                k = spec.key()
                if not _is_tried(k) and k not in seen_pool:
                    seen_pool.add(k)
                    pool.append(spec)
            for spec in _candidate_stream_for_symbol(symbol, preferred_tfs):
                k = spec.key()
                if _is_tried(k) or k in seen_pool:
                    continue
                seen_pool.add(k)
                pool.append(spec)
                if len(pool) >= pool_cap:
                    break
            seed_hm: Counter[str] = Counter(
                str((s.params or {}).get("hedge_mode", "")).lower()
                for s in intra_picked
                if (s.params or {}).get("hedge_mode")
            )
            general_picked = _select_diverse_from_pool(
                pool,
                rem_quota,
                surrogate=surrogate,
                mined_fam_dir=mined_fam_dir,
                mined_keys=mined_keys,
                tf_penalty=3.0,
                seed_hedge_counts=seed_hm,
            )

    # 3. Interleave intraday and general candidates so intraday always runs early in every round
    merged: list[AlphaSpec] = []
    i_idx = 0
    g_idx = 0
    while i_idx < len(intra_picked) or g_idx < len(general_picked):
        if i_idx < len(intra_picked):
            merged.append(intra_picked[i_idx])
            i_idx += 1
        if g_idx < len(general_picked):
            merged.append(general_picked[g_idx])
            g_idx += 1
    return merged

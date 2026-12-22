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
from .alpha_spec import AlphaSpec, INTRADAY_TIMEFRAMES, parse_spec
from .alpha_store import AlphaModelStore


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
    if intraday_only:
        tfs = list(INTRADAY_TIMEFRAMES)
    else:
        tfs = list(dict.fromkeys([*preferred_tfs, "1h", "4h", "30m", "15m"]))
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
        direction = dir_cycle[i % len(dir_cycle)]
        entry_th, exit_th, max_hold = th_cycle[i % len(th_cycle)]
        eod_flat = eod_cycle[i % len(eod_cycle)] if intraday_only else None
        formula_str = format_gp_formula(tree)
        mode_note = (
            "Downside Hedge Signal Timing (-1 downside / 0 flat)"
            if direction == "short_only"
            else ("Upside Signal Timing (+1 upside / 0 flat)" if direction == "long_only" else "Bidirectional Symbolic GP Signal Timing")
        )
        entry_dict: dict[str, object] = {
            "symbol": symbol,
            "timeframe": tf,
            "family": "symbolic_gp",
            "params": {
                "dna": dna,
                "entry_th": entry_th,
                "exit_th": exit_th,
                "max_hold": max_hold,
            },
            "direction": direction,
            "theme": (
                "innov_intraday_symbolic_gp"
                if intraday_only
                else ("innov_symbolic_gp_downside" if direction == "short_only" else "innov_symbolic_gp")
            ),
            "hypothesis": (
                f"{'Intraday EOD-flat ' if intraday_only else ''}{mode_note} on {symbol} {tf}: score={formula_str} "
                f"(entry_th={entry_th}, exit_th={exit_th}, max_hold={max_hold}; "
                f"nodes={tree.node_count}, depth={tree.depth})."
            ),
        }
        if eod_flat is not None:
            entry_dict["eod_flat_hour_utc"] = eod_flat
        spec = parse_spec(entry_dict)
        if spec.key() not in mined_keys:
            out.append(spec)
    return out


def _intraday_candidate_stream_for_symbol(symbol: str) -> Iterator[AlphaSpec]:
    """Dedicated round-robin generator of pure Intraday (`5m`/`15m`/`30m`, EOD-flat) strategies.

    Covers Opening Range Breakout (London/NY/Asia), Daily Anchored VWAP, Session-Gated Reversal,
    Asia Box Breakout, PDH/PDL Breakout & Turtle-Soup Sweep Fade, Intraday Volatility Squeeze,
    Intraday Cumulative Volume Delta (Trend/Divergence), Overnight Drift Fade/Drive, and
    EOD-flat Compositional Intraday Regimes.
    """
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
    combo_counts: Counter[tuple[str, str]] = Counter()

    remaining = [s for s in pool if s.key() not in mined_keys]
    picked: list[AlphaSpec] = []
    while len(picked) < quota and remaining:
        best_idx = 0
        best_score = float("inf")
        for idx, spec in enumerate(remaining):
            k = spec.key()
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
    if exclude_keys:
        mined_keys |= set(exclude_keys)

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
            INTRADAY_TIMEFRAMES,
            mined_keys,
            count=max(9, intra_quota),
            intraday_only=True,
        )
        for spec in intra_gp:
            k = spec.key()
            if k not in mined_keys and k not in seen_intra:
                seen_intra.add(k)
                intra_pool.append(spec)
        for spec in _intraday_candidate_stream_for_symbol(symbol):
            k = spec.key()
            if k in mined_keys or k in seen_intra:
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
        if surrogate is None:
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
                if k in mined_keys:
                    continue
                mined_keys.add(k)
                general_picked.append(spec)
        else:
            pool_cap = min(750, max(240, rem_quota * 25))
            pool: list[AlphaSpec] = []
            seen_pool: set[str] = set()
            for spec in gp_specs:
                k = spec.key()
                if k not in mined_keys and k not in seen_pool:
                    seen_pool.add(k)
                    pool.append(spec)
            for spec in _candidate_stream_for_symbol(symbol, preferred_tfs):
                k = spec.key()
                if k in mined_keys or k in seen_pool:
                    continue
                seen_pool.add(k)
                pool.append(spec)
                if len(pool) >= pool_cap:
                    break
            general_picked = _select_diverse_from_pool(
                pool,
                rem_quota,
                surrogate=surrogate,
                mined_fam_dir=mined_fam_dir,
                mined_keys=mined_keys,
                tf_penalty=3.0,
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

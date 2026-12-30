"""Clean, zero-redundancy Home Portal (`index.html`) organized into 3 crystal-clear categories:

1. ALPHA — ทองคำ (XAUUSD)      -> 1-click direct to Alpha Dashboard filtered to XAUUSD
2. ALPHA — คริปโต (ETHUSDT)    -> 1-click direct to Alpha Dashboard filtered to ETHUSDT
3. BETA  — Grid Cashflow (ETH) -> 1-click direct to Beta Dashboard

Eliminates intermediate sub-hubs, duplicate archive/ranking tables, noisy technical IDs, and
multi-row navigation clutter. 100% self-contained / zero-CDN.
"""

from __future__ import annotations

import html
import json
import re
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

_SAFE_DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")

_FAMILY_LABELS = {
    "momentum_roc": "Momentum",
    "ma_cross": "MA Cross",
    "heiken_ma_cross": "Heikin MA",
    "donchian_breakout": "Donchian",
    "session_time": "Session",
    "impulse_efficiency": "Impulse ER",
    "ibs_reversion": "IBS Reversion",
    "rsi_reversion": "RSI Reversion",
    "rsi_regime": "RSI Trend",
    "bollinger_reversion": "Bollinger",
    "vol_expansion_breakout": "ATR Breakout",
    "asia_range_breakout": "Asia Breakout",
    "calendar_turn": "Calendar",
    "hurst_variance_regime": "Hurst VR",
    "vwap_volume_dislocation": "VWAP Surge",
    "liquidity_sweep_reversal": "Sweep Reversal",
    "kalman_efficiency_trend": "Kalman Trend",
    "asymmetric_semivariance": "Semivar Skew",
    "compositional_signal": "2-Layer Combo",
    "kinematic_jerk_momentum": "Kinematic Jerk",
    "damped_oscillator_reversion": "Hooke Spring",
    "thermo_entropy_regime": "Thermo Entropy",
    "fluid_reynolds_breakout": "Reynolds Flow",
    "symbolic_gp": "Symbolic GP",
    "intraday_orb": "Intraday ORB",
    "daily_anchored_vwap": "Daily Anchored VWAP",
    "session_gated_reversal": "Session Reversal",
    "prev_day_hl_intraday": "Prev-Day HL",
    "intraday_squeeze_breakout": "Intraday Squeeze",
    "intraday_cvd_imbalance": "Intraday CVD",
    "overnight_gap_intraday": "Overnight Gap",
    "gsr_zscore_reversion": "GSR Z-Score",
    "gsr_ou_halflife": "GSR OU Half-Life",
    "gsr_kalman_spread": "GSR Kalman",
    "gsr_ratio_trend": "GSR Trend",
    "gsr_coint_residual": "GSR 2-Leg Coint",
    "gsr_regime_switch": "GSR Regime Switch",
    "gsr_shock_overreaction": "GSR Shock Fade",
    "gsr_vol_spread_divergence": "GSR Vol Spread",
    "gsr_squeeze_breakout": "GSR Squeeze Breakout",
    "gsr_macro_percentile_grid": "GSR Macro Percentile Grid",
    "gsr_cross_leg_momentum": "GSR Cross-Leg Momentum",
    "gsr_session_orb": "GSR Session ORB",
    "gsr_carry_regime_trend": "GSR Carry Trend",
    "gsr_nuclear_decay_cascade": "Nuclear Decay (k_eff)",
    "gsr_quantum_potential_well": "Quantum Potential Well",
    "gsr_modern_math_manifold": "Fisher-Rao + W1 Manifold",
}

_DIR_LABELS = {
    "long_only": "Buy อย่างเดียว",
    "short_only": "Sell อย่างเดียว",
    "long_short": "Buy & Sell",
}

_DIR_SHORT = {
    "long_only": "L",
    "short_only": "S",
    "long_short": "L/S",
}


def _now_utc_iso() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def _safe_inline_json(payload: Any) -> str:
    return (
        json.dumps(payload, separators=(",", ":"), ensure_ascii=False)
        .replace("<", "\\u003c")
        .replace("\u2028", "\\u2028")
        .replace("\u2029", "\\u2029")
    )


def _read_json(path: Path) -> dict[str, Any]:
    if not path.is_file():
        return {}
    return json.loads(path.read_text(encoding="utf-8"))


def _extract_trial_code(prefix: str, trial_num: Any, model_id: str, pattern: str) -> str:
    n = 0
    if trial_num is not None:
        try:
            n = int(trial_num)
        except (TypeError, ValueError):
            n = 0
    if n <= 0 and model_id:
        m = re.match(pattern, str(model_id).strip())
        if m:
            n = int(m.group(1))
    return f"{prefix}-{n:03d}" if n > 0 else ""


def humanize_alpha_model(row: dict[str, Any]) -> str:
    """Option 1 Alpha display name: `A-290 · Kalman Trend · NASDAQ 4H (L/S)`."""
    mid = str(row.get("model_id", ""))
    code = _extract_trial_code("A", row.get("trial_number"), mid, r"^alpha_(\d+)")
    fam = str(row.get("family", ""))
    params = row.get("params") if isinstance(row.get("params"), dict) else {}
    sym = str(row.get("symbol", "")).upper()
    tf = str(row.get("timeframe", "")).upper()
    dir_tag = _DIR_SHORT.get(str(row.get("direction", "")), "")

    base = _FAMILY_LABELS.get(fam, fam.replace("_", " ").title() or mid)
    strat = base
    if fam in {"ma_cross", "heiken_ma_cross"} and "fast" in params and "slow" in params:
        ma = str(params.get("ma", "MA")).upper()
        core = f"{ma} {params['fast']}/{params['slow']}"
        strat = f"Heikin {core}" if fam == "heiken_ma_cross" else core
    elif fam == "compositional_signal":
        gf = _FAMILY_LABELS.get(str(params.get("gate_family", "")), str(params.get("gate_family", ""))[:10])
        ef = _FAMILY_LABELS.get(str(params.get("entry_family", "")), str(params.get("entry_family", ""))[:10])
        if gf and ef:
            strat = f"Combo ({gf} → {ef})"
    elif fam == "symbolic_gp" and params.get("dna"):
        from ..ml.symbolic_gp import SymbolicGpError, format_gp_formula

        try:
            strat = f"GP [{format_gp_formula(str(params['dna']), compact=True)}]"
        except SymbolicGpError:
            strat = "Symbolic GP"
    elif fam == "momentum_roc" and "lookback" in params:
        strat = f"Momentum {params['lookback']}"
    elif fam == "donchian_breakout" and "entry" in params and "exit" in params:
        strat = f"Donchian {params['entry']}/{params['exit']}"
    elif fam == "session_time" and "start_hour_utc" in params and "end_hour_utc" in params:
        strat = f"Session {int(params['start_hour_utc']):02d}–{int(params['end_hour_utc']):02d} UTC"
    elif fam == "calendar_turn" and params.get("days_of_month"):
        rng = params["days_of_month"][0]
        strat = f"Calendar D{rng[0]}–{rng[1]}"
    elif fam in {"rsi_reversion", "rsi_regime"} and "period" in params:
        kind = "Rev" if fam == "rsi_reversion" else "Trend"
        strat = f"RSI({params['period']}) {kind}"

    if sym == "GSR":
        hm = str(row.get("hedge_mode") or params.get("hedge_mode") or "").lower()
        hm_tag = {
            "vol_parity": "VP",
            "ols_beta": "OLS",
            "dollar_neutral": "DN",
            "min_var": "MV",
            "tls_pca": "TLS",
            "atr_parity": "ATR",
            "kalman_beta": "KF",
        }.get(hm, "")
        sm = str(row.get("size_mode") or params.get("size_mode") or "").lower()
        sm_tag = {"vol_target": "VT", "corr_vol_damp": "CVD", "dd_throttle": "DDT"}.get(sm, "")
        spm = str(row.get("split_mode") or params.get("split_mode") or "").lower()
        spm_tag = {"equal_3x": "EQ3", "pyramid_3x": "PYR3", "z_prog_4x": "ZP4", "grid_4x_tp": "G4TP"}.get(spm, "")
        tag_parts = [t for t in (hm_tag, sm_tag, spm_tag) if t]
        if tag_parts:
            strat = f"{strat} [{'/'.join(tag_parts)}]"

    ctx_parts = [p for p in (sym, tf) if p]
    ctx = " ".join(ctx_parts)
    if dir_tag:
        ctx = f"{ctx} ({dir_tag})" if ctx else f"({dir_tag})"
    parts = [p for p in (code, strat, ctx) if p]
    return " · ".join(parts) if parts else mid


def humanize_beta_signal(signal_name: str, model_id: str = "") -> str:
    """Format LGB154 Beta signal name cleanly with timeframe badge (e.g. `Reynolds [5m]`)."""
    raw = (signal_name or "").strip()
    if not raw and "@" in model_id:
        raw = model_id.split("@", 1)[0]
    s = raw or model_id.strip()
    low = s.lower()
    if low.startswith("tf") and ":" in low:
        tf_part, inner = s.split(":", 1)
        tf_lbl = tf_part[2:].lower()
        return f"{humanize_beta_signal(inner)} [{tf_lbl}]"
    if low in {"pure_grid", "always_on", "grid_only"}:
        return "Pure Grid"
    if low in {"ha", "baseline"}:
        return "Heikin-Ashi"
    if low == "ha_1m":
        return "Heikin-Ashi [1m]"
    if low.startswith("spring_hooke_"):
        return "Hooke Spring"
    if low.startswith("reynolds_lam_"):
        return "Reynolds"
    if low.startswith("kinematic_brake_"):
        return "Kinematic Brake"
    if low.startswith("thermo_grid_"):
        return "Thermo Entropy"
    if low.startswith("asym_skew_"):
        return "Semivar Skew"
    if low.startswith("squeeze_pulse_"):
        return "Vol Squeeze"
    if low.startswith("hawkes_flow_"):
        return "Hawkes Flow"
    if low.startswith("kalman_er_"):
        return "Kalman ER"
    if low.startswith("vwap_z_"):
        return "VWAP Z"
    if low.startswith("sweep_rev_"):
        return "Liquidity Sweep"
    if low == "ema_cross":
        return "EMA 9/21"
    if low.startswith("ema_"):
        parts = low.split("_")
        if len(parts) == 3:
            return f"EMA {parts[1]}/{parts[2]}"
    if low == "supertrend":
        return "Supertrend 10/3"
    if low.startswith("supertrend_"):
        parts = s.split("_")
        if len(parts) == 3:
            return f"Supertrend {parts[1]}/{parts[2]}"
    if low.startswith("rsi_reversion_"):
        parts = low.split("_")
        if len(parts) == 5:
            return f"RSI({parts[2]}) Rev"
    if low.startswith("rsi_trend_"):
        parts = low.split("_")
        if len(parts) == 5:
            return f"RSI({parts[2]}) Trend"
    if low.startswith("gp_"):
        gp_parts = low.split("_", 3)
        if len(gp_parts) == 4 and gp_parts[3]:
            from ..ml.symbolic_gp import SymbolicGpError, format_gp_formula

            try:
                return f"GP({format_gp_formula(gp_parts[3], compact=True)})"
            except SymbolicGpError:
                return "Symbolic GP"
    return s


def _fmt_beta_spacing(sp_spec: str, row: dict[str, Any]) -> str:
    low = sp_spec.strip().lower()
    if low.startswith("fixed_"):
        val = low.replace("fixed_", "").rstrip("0").rstrip(".") or low.replace("fixed_", "")
        return f"กริด {val}%"
    if low.startswith("atr_"):
        return "กริด ATR"
    if low.startswith("parkinson_"):
        return "กริด Park"
    if low.startswith("logret_"):
        return "กริด LogRet"
    if low.startswith("ewma_"):
        return "กริด EWMA"
    if low.startswith("inv_step_"):
        return "กริด Inv"
    if low.startswith("inv_convex_"):
        return "กริด InvConvex"
    if low.startswith("asym_vol_"):
        return "กริด AsymVol"
    if low.startswith("asym_convex_"):
        return "กริด AsymConvex"
    sp_avg = row.get("effective_spacing_avg_pct") or row.get("spacing_pct")
    if sp_avg is not None:
        return f"กริด {float(sp_avg):g}%"
    return sp_spec or "กริด"


def _fmt_beta_tp(tp_spec: str) -> str:
    low = tp_spec.strip().lower()
    if low.startswith("net_fixed_"):
        val = low.replace("net_fixed_", "").rstrip("0").rstrip(".") or low.replace("net_fixed_", "")
        return f"TP +{val}%"
    if low.startswith("net_vdecay_"):
        return "TP VolDecay"
    if low.startswith("net_decay_"):
        return "TP Decay"
    if low.startswith("net_dyn"):
        return "TP Dyn"
    if "legacy" in low or low == "ppc":
        return "TP Legacy"
    return f"TP {tp_spec}" if tp_spec else "TP"


def _fmt_beta_size(sz_spec: str) -> str:
    low = sz_spec.strip().lower()
    parts = low.split("_")
    if len(parts) >= 3 and parts[0] == "size" and parts[1] == "fixed":
        return parts[2]
    if len(parts) >= 3 and parts[0] == "size" and parts[1] == "usd":
        bounds = f" ({parts[3]}–{parts[4]})" if len(parts) >= 5 else ""
        return f"${parts[2]}{bounds}"
    if len(parts) >= 4 and parts[0] == "size" and parts[1] == "prog":
        depth = f" · Full DD {parts[5]}%" if len(parts) == 6 else ""
        return f"Prog {parts[2]}–{parts[3]}{depth}"
    if len(parts) >= 3 and parts[0] == "size" and parts[1] == "invvol":
        return f"InvVol {parts[2]}"
    if len(parts) >= 6 and parts[0] == "size" and parts[1] == "valbar":
        return f"ValBar ${parts[2]} ({parts[4]}–{parts[5]})"
    if len(parts) >= 5 and parts[0] == "size" and parts[1] == "usddd":
        return f"USD-DD ${parts[2]}"
    if len(parts) >= 3 and parts[0] == "size" and parts[1] == "eqpct":
        return f"Eq {parts[2]}%"
    return sz_spec


def humanize_beta_model(row: dict[str, Any], *, short: bool = False) -> str:
    """Option 1 Beta display name: `B-212 · Reynolds [5m] · กริด 0.4% | TP +1% | $35 (0.01–0.05)`."""
    mid = str(row.get("model_id", ""))
    code = _extract_trial_code("B", row.get("trial_number"), mid, r"^beta_(\d+)")
    raw_spec = str(row.get("signal_spec") or "")
    parts = [p.strip() for p in raw_spec.split("@")] if raw_spec else []
    sig_raw = str(row.get("signal_name") or (parts[0] if parts else "") or mid)
    sig_lbl = humanize_beta_signal(sig_raw, mid)
    if "[" not in sig_lbl:
        sig_lbl = f"{sig_lbl} [1m]"

    sp_spec = str(row.get("spacing_spec") or (parts[1] if len(parts) >= 2 else ""))
    tp_spec = str(row.get("tp_mode_label") or (parts[2] if len(parts) >= 3 else ""))
    sz_spec = str(row.get("size_spec") or (parts[3] if len(parts) >= 4 else ""))

    sp_txt = _fmt_beta_spacing(sp_spec, row)
    if short:
        sp_short = sp_txt.replace("กริด ", "")
        return " ".join(p for p in (code, sig_lbl, sp_short) if p)

    spec_bits = [b for b in (sp_txt, _fmt_beta_tp(tp_spec), _fmt_beta_size(sz_spec)) if b]
    spec_str = " | ".join(spec_bits)
    return " · ".join(p for p in (code, sig_lbl, spec_str) if p)


def _clean_days(raw_days: Any) -> list[dict[str, Any]]:
    if not isinstance(raw_days, list):
        return []
    out = [
        dict(d)
        for d in raw_days
        if isinstance(d, dict) and _SAFE_DATE_RE.fullmatch(str(d.get("batch_date", "")).strip())
    ]
    out.sort(key=lambda x: str(x["batch_date"]), reverse=True)
    return out


def _slim_alpha_item(r: dict[str, Any], *, qualified: bool) -> dict[str, Any]:
    params = r.get("params") if isinstance(r.get("params"), dict) else {}
    return {
        "rank": int(r.get("rank", 0)),
        "model_id": str(r.get("model_id", "")),
        "title": humanize_alpha_model(r),
        "symbol": str(r.get("symbol", "")),
        "timeframe": str(r.get("timeframe", "")).upper(),
        "direction_label": _DIR_LABELS.get(str(r.get("direction", "")), str(r.get("direction", ""))),
        "hedge_mode": str(params.get("hedge_mode") or r.get("hedge_mode") or ""),
        "size_mode": str(params.get("size_mode") or r.get("size_mode") or ""),
        "split_mode": str(params.get("split_mode") or r.get("split_mode") or ""),
        "accounting_mode": str(r.get("accounting_mode") or ""),
        "net_pnl_usd": round(float(r["net_pnl_usd"]), 2) if r.get("net_pnl_usd") is not None else None,
        "max_dd_usd": round(float(r["max_dd_usd"]), 2) if r.get("max_dd_usd") is not None else None,
        "pnl_to_dd_ratio": round(float(r["pnl_to_dd_ratio"]), 2) if r.get("pnl_to_dd_ratio") is not None else None,
        "sharpe_daily_ann": round(float(r.get("sharpe_daily_ann", 0.0)), 2),
        "oos_sharpe_ann": round(float(r.get("oos_sharpe_ann", r.get("sharpe_daily_ann", 0.0))), 2),
        "oos_return_pct": round(float(r.get("oos_return_pct", r.get("total_return_pct", 0.0))), 1),
        "total_return_pct": round(float(r.get("total_return_pct", 0.0)), 1),
        "max_drawdown_pct": round(float(r.get("max_drawdown_pct", 0.0)), 1),
        "trades": int(r.get("trades", 0)),
        "qualified": qualified,
    }


def _slim_beta_item(r: dict[str, Any]) -> dict[str, Any]:
    sig = str(r.get("signal_name", ""))
    mid = str(r.get("model_id", ""))
    return {
        "rank": int(r.get("rank", 0)),
        "model_id": mid,
        "title": humanize_beta_model(r),
        "signal_label": humanize_beta_signal(sig, mid),
        "cashflow_net_usd": round(float(r.get("cashflow_net_usd", 0.0)), 2),
        "cashflow_pct": round(float(r.get("cashflow_pct", 0.0)), 1),
        "avg_weekly_cf_usd": round(float(r.get("avg_weekly_cf_usd", 0.0)), 2),
        "max_drawdown_pct": round(float(r.get("max_drawdown_pct", 0.0)), 1),
        "cashflow_to_dd_ratio": round(float(r.get("cashflow_to_dd_ratio", 0.0)), 2),
    }


def _leaders_for_symbol(alpha_rank: dict[str, Any], symbol: str, limit: int = 3) -> tuple[list[dict[str, Any]], int]:
    by_sym = (alpha_rank.get("top_ranked_by_symbol") or {}).get(symbol) or []
    qual_rows = [_slim_alpha_item(r, qualified=True) for r in by_sym[:limit]]
    qual_total = len(by_sym)
    if len(qual_rows) < limit:
        # Show best Full-Backtest candidates transparently when fewer than `limit` passed all hard gates
        disq = [
            d for d in (alpha_rank.get("disqualified") or [])
            if d.get("symbol") == symbol and float(d.get("total_return_pct", 0.0)) > 0 and not bool(d.get("liquidated", False))
        ]
        disq.sort(key=lambda x: -float(x.get("sharpe_daily_ann", -999.0)))
        for d in disq[: limit - len(qual_rows)]:
            qual_rows.append(_slim_alpha_item(d, qualified=False))
    return qual_rows, qual_total


def collect_unified_portal_payload(
    *,
    alpha_dir: Path,
    beta_dir: Path,
    alpha_prefix: str = "alpha",
    beta_prefix: str = "beta",
) -> dict[str, Any]:
    """Collect clean, non-redundant category summaries for XAUUSD Alpha, ETH Alpha, and ETH Beta."""
    alpha_idx = _read_json(alpha_dir / "daily" / "index.json")
    alpha_rank = _read_json(alpha_dir / "ranking_top9.json")
    beta_idx = _read_json(beta_dir / "daily" / "index.json")
    beta_rank = _read_json(beta_dir / "ranking_top9.json")

    alpha_days = _clean_days(alpha_idx.get("days"))
    beta_days = _clean_days(beta_idx.get("days"))

    alpha_latest = str(alpha_idx.get("latest_date", "")).strip()
    if not _SAFE_DATE_RE.fullmatch(alpha_latest):
        alpha_latest = alpha_days[0]["batch_date"] if alpha_days else ""
    beta_latest = str(beta_idx.get("latest_date", "")).strip()
    if not _SAFE_DATE_RE.fullmatch(beta_latest):
        beta_latest = beta_days[0]["batch_date"] if beta_days else ""

    latest_overall = max([d for d in (alpha_latest, beta_latest) if d], default="")

    xau_leaders, xau_qual_top = _leaders_for_symbol(alpha_rank, "XAUUSD", limit=3)
    eth_leaders, eth_qual_top = _leaders_for_symbol(alpha_rank, "ETHUSDT", limit=3)
    nas_leaders, nas_qual_top = _leaders_for_symbol(alpha_rank, "NASDAQ", limit=3)
    gsr_leaders, gsr_qual_top = _leaders_for_symbol(alpha_rank, "GSR", limit=3)

    rank_tot_by_sym = alpha_rank.get("total_by_symbol") if isinstance(alpha_rank.get("total_by_symbol"), dict) else {}
    rank_qual_by_sym = alpha_rank.get("qualified_by_symbol") if isinstance(alpha_rank.get("qualified_by_symbol"), dict) else {}
    alpha_cat = _read_json(alpha_dir / "catalog.json")
    cat_models = alpha_cat.get("models") if isinstance(alpha_cat.get("models"), dict) else {}
    disq_ids = {str(d.get("model_id")) for d in (alpha_rank.get("disqualified") or []) if d.get("model_id")}

    sym_totals: dict[str, int] = {"XAUUSD": 0, "ETHUSDT": 0, "NASDAQ": 0, "GSR": 0}
    sym_quals: dict[str, int] = {"XAUUSD": 0, "ETHUSDT": 0, "NASDAQ": 0, "GSR": 0}

    if rank_tot_by_sym and rank_qual_by_sym:
        for s in sym_totals:
            sym_totals[s] = int(rank_tot_by_sym.get(s, 0))
            sym_quals[s] = int(rank_qual_by_sym.get(s, 0))
    elif cat_models:
        for mid, info in cat_models.items():
            if not isinstance(info, dict):
                continue
            s = str(info.get("symbol") or "").upper()
            if s in sym_totals:
                sym_totals[s] += 1
                if str(mid) not in disq_ids:
                    sym_quals[s] += 1
    elif (alpha_dir / "models").is_dir():
        for mdir in (alpha_dir / "models").iterdir():
            if not mdir.is_dir():
                continue
            mm = _read_json(mdir / "latest_metrics.json")
            if not mm:
                continue
            s = str(mm.get("symbol") or "").upper()
            mid = str(mm.get("model_id") or mdir.name)
            if s in sym_totals:
                sym_totals[s] += 1
                if mid not in disq_ids:
                    sym_quals[s] += 1
    else:
        seen_ids: set[str] = set()
        merged_alpha: list[dict[str, Any]] = []
        for row in list(alpha_rank.get("top_ranked") or []) + [
            r for rows in (alpha_rank.get("top_ranked_by_symbol") or {}).values() for r in (rows or [])
        ] + list(alpha_rank.get("disqualified") or []):
            mid = str(row.get("model_id") or "")
            if mid and mid not in seen_ids:
                seen_ids.add(mid)
                merged_alpha.append(row)
        for s, q_fb in (("XAUUSD", xau_qual_top), ("ETHUSDT", eth_qual_top), ("NASDAQ", nas_qual_top), ("GSR", gsr_qual_top)):
            sym_totals[s] = sum(1 for m in merged_alpha if m.get("symbol") == s)
            sym_quals[s] = q_fb

    xau_total, xau_qual = sym_totals["XAUUSD"], sym_quals["XAUUSD"]
    eth_total, eth_qual = sym_totals["ETHUSDT"], sym_quals["ETHUSDT"]
    nas_total, nas_qual = sym_totals["NASDAQ"], sym_quals["NASDAQ"]
    gsr_total, gsr_qual = sym_totals["GSR"], sym_quals["GSR"]

    all_dates = sorted(
        {d["batch_date"] for d in alpha_days} | {d["batch_date"] for d in beta_days},
        reverse=True,
    )
    alpha_by_date = {d["batch_date"]: int(d.get("model_count", 0)) for d in alpha_days}
    beta_by_date = {d["batch_date"]: int(d.get("model_count", 0)) for d in beta_days}
    history = [
        {
            "date": dt,
            "alpha_count": alpha_by_date.get(dt, 0),
            "beta_count": beta_by_date.get(dt, 0),
        }
        for dt in all_dates[:14]
    ]

    beta_top_list = list(beta_rank.get("top_ranked") or [])
    beta_ref = beta_top_list[0] if beta_top_list else (beta_days[0] if beta_days else {})
    beta_win_start = str(beta_ref.get("window_start_utc", ""))[:10]
    beta_win_end = str(beta_ref.get("window_end_utc", ""))[:10]
    beta_days_cov = int(round(float(beta_ref.get("days_covered", 0.0) or 0.0)))
    if beta_win_start and beta_win_end and beta_days_cov > 0:
        beta_window_badge = f"Full {beta_win_start} → {beta_win_end} ({beta_days_cov:,} วัน)"
    elif beta_days_cov > 0:
        beta_window_badge = f"Full Backtest · {beta_days_cov:,} วัน"
    else:
        beta_window_badge = "Full Backtest (Fixed Epoch)"

    return {
        "generated_at_utc": _now_utc_iso(),
        "latest_date": latest_overall,
        "alpha": {
            "prefix": alpha_prefix.strip("/"),
            "latest_date": alpha_latest,
            "total_days": len(alpha_days),
            "total_trials": int(alpha_rank.get("total_trials", 0)),
            "total_models": int(alpha_rank.get("total_models", 0)),
            "qualified_count": int(alpha_rank.get("qualified_count", 0)),
            "xau": {"total": xau_total, "qualified": xau_qual, "leaders": xau_leaders},
            "eth": {"total": eth_total, "qualified": eth_qual, "leaders": eth_leaders},
            "nas": {"total": nas_total, "qualified": nas_qual, "leaders": nas_leaders},
            "gsr": {"total": gsr_total, "qualified": gsr_qual, "leaders": gsr_leaders},
        },
        "beta": {
            "prefix": beta_prefix.strip("/"),
            "latest_date": beta_latest,
            "total_days": len(beta_days),
            "total_trials": int(beta_rank.get("total_trials", 0)),
            "total_models": int(beta_rank.get("total_models", 0)),
            "qualified_count": int(beta_rank.get("qualified_count", 0)),
            "window_badge": beta_window_badge,
            "leaders": [_slim_beta_item(r) for r in beta_top_list[:3]],
        },
        "history": history,
    }


def render_unified_portal_html(payload: dict[str, Any]) -> str:
    """Render WriteTime Research Lab Home Portal (`index.html`) with Research Matrix & 4 Track Dashboards."""
    safe_json = _safe_inline_json(payload)
    alpha = payload.get("alpha") or {}
    beta = payload.get("beta") or {}
    a_pref = html.escape(str(alpha.get("prefix", "alpha")))
    b_pref = html.escape(str(beta.get("prefix", "beta")))
    a_latest = html.escape(str(alpha.get("latest_date", "")))
    b_latest = html.escape(str(beta.get("latest_date", "")))

    a_base = f"{a_pref}/daily/{a_latest}/dashboard.html" if a_latest else f"{a_pref}/index.html"
    b_base = f"{b_pref}/daily/{b_latest}/dashboard.html" if b_latest else f"{b_pref}/index.html"
    b_win_badge = html.escape(str(beta.get("window_badge") or "Full Backtest (Fixed Epoch)"))

    return f"""<!DOCTYPE html>
<html lang="th">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>WriteTime Research Lab — Quantitative Research Portal (Alpha &amp; Beta)</title>
  <link rel="icon" type="image/png" href="writetime_logo.png">
  <style>
    :root {{
      --bg: #090d14;
      --nav: #0e141f;
      --card: #111824;
      --surf: #162030;
      --surf-hi: #1c293d;
      --bd: #223044;
      --bd-hi: #324663;
      --fg: #eef3fa;
      --fg-2: #c5d2e3;
      --mut: #8b9eb7;
      --gold: #eab308;
      --gold-soft: rgba(234, 179, 8, 0.13);
      --cyan: #06b6d4;
      --cyan-soft: rgba(6, 182, 212, 0.13);
      --blue: #3b82f6;
      --blue-soft: rgba(59, 130, 246, 0.14);
      --purple: #a855f7;
      --purple-soft: rgba(168, 85, 247, 0.14);
      --teal: #14b8a6;
      --teal-soft: rgba(20, 184, 166, 0.14);
      --ok: #22c55e;
      --ok-soft: rgba(34, 197, 94, 0.13);
      --warn: #eab308;
      --err: #ef4444;
      --mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
      --sans: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Noto Sans Thai", sans-serif;
    }}
    body.light {{
      --bg: #f5f7fb;
      --nav: #ffffff;
      --card: #ffffff;
      --surf: #f0f4f9;
      --surf-hi: #e6edf6;
      --bd: #d7e0ec;
      --bd-hi: #b8c7dc;
      --fg: #0f172a;
      --fg-2: #334155;
      --mut: #52637a;
      --gold: #b45309;
      --gold-soft: rgba(180, 83, 9, 0.10);
      --cyan: #0e7490;
      --cyan-soft: rgba(14, 116, 144, 0.10);
      --blue: #1d4ed8;
      --blue-soft: rgba(29, 78, 216, 0.10);
      --purple: #7e22ce;
      --purple-soft: rgba(126, 34, 206, 0.10);
      --teal: #0f766e;
      --teal-soft: rgba(15, 118, 110, 0.10);
      --ok: #15803d;
      --ok-soft: rgba(21, 128, 61, 0.10);
      --warn: #a16207;
      --err: #b91c1c;
    }}
    * {{ box-sizing: border-box; }}
    html {{ color-scheme: dark; }}
    body.light {{ color-scheme: light; }}
    body {{
      margin: 0;
      background: var(--bg);
      color: var(--fg);
      font: 14px/1.55 var(--sans);
      -webkit-font-smoothing: antialiased;
    }}
    a {{ color: inherit; }}
    :focus-visible {{ outline: 2px solid var(--cyan); outline-offset: 2px; border-radius: 6px; }}
    @media (prefers-reduced-motion: reduce) {{
      *, *::before, *::after {{ transition: none !important; animation: none !important; }}
    }}

    /* Top Navigation */
    .topnav {{
      position: sticky; top: 0; z-index: 20;
      background: var(--nav); border-bottom: 1px solid var(--bd);
      padding: 12px 24px;
    }}
    body.in-iframe .topnav {{ display: none !important; }}
    body.in-iframe .wrap {{ margin-top: 14px; }}
    .topnav-in {{
      max-width: 1340px; margin: 0 auto;
      display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 12px;
    }}
    .brand {{
      display: inline-flex; align-items: center; gap: 10px;
      text-decoration: none; color: var(--fg);
    }}
    .brand-mark {{
      width: 30px; height: 30px; border-radius: 8px;
      background: var(--surf-hi); border: 1px solid var(--bd-hi);
      display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
    }}
    .brand-text {{ display: flex; flex-direction: column; line-height: 1.15; }}
    .brand-name {{ font-size: 15px; font-weight: 800; letter-spacing: -0.01em; }}
    .brand-tag {{ font-size: 10.5px; font-weight: 600; color: var(--mut); letter-spacing: 0.04em; text-transform: uppercase; }}
    .menu {{ display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }}
    .m-link {{
      padding: 7px 13px; border-radius: 8px; border: 1px solid transparent;
      color: var(--fg-2); text-decoration: none;
      font-size: 13px; font-weight: 600; transition: background 0.15s ease, border-color 0.15s ease, color 0.15s ease;
    }}
    .m-link:hover {{ background: var(--surf); border-color: var(--bd); color: var(--fg); }}
    .m-link.active {{ background: var(--fg); color: var(--bg); border-color: var(--fg); font-weight: 700; }}
    .theme-btn {{
      cursor: pointer; padding: 7px 12px; min-height: 32px; border-radius: 8px;
      border: 1px solid var(--bd); background: var(--surf); color: var(--fg-2);
      font-weight: 600; font-size: 12px; transition: border-color 0.15s ease, color 0.15s ease;
    }}
    .theme-btn:hover {{ border-color: var(--bd-hi); color: var(--fg); }}

    /* Layout */
    .wrap {{
      max-width: 1340px; margin: 24px auto 56px; padding: 0 24px;
      display: flex; flex-direction: column; gap: 24px;
    }}
    .wrap > * {{ min-width: 0; max-width: 100%; }}
    .cat {{ min-width: 0; }}
    @media (max-width: 640px) {{
      .topnav {{ padding: 10px 14px; }}
      .wrap {{ padding: 0 12px; margin-top: 14px; gap: 16px; }}
    }}

    /* Lab Masthead */
    .masthead {{
      display: flex; flex-wrap: wrap; justify-content: space-between; align-items: flex-end; gap: 18px;
      padding-bottom: 18px; border-bottom: 1px solid var(--bd);
    }}
    .masthead h1 {{
      margin: 0; font-size: 26px; font-weight: 800; letter-spacing: -0.02em; text-wrap: balance;
    }}
    .masthead p {{
      margin: 6px 0 0; color: var(--mut); font-size: 14px; max-width: 68ch; text-wrap: pretty;
    }}
    .mast-actions {{ display: flex; flex-wrap: wrap; gap: 10px; }}
    .btn-pri {{
      display: inline-flex; align-items: center; gap: 8px;
      padding: 10px 16px; border-radius: 9px;
      background: var(--blue); border: 1px solid var(--blue); color: #ffffff;
      text-decoration: none; font-size: 13.5px; font-weight: 700;
      transition: filter 0.15s ease;
    }}
    .btn-pri:hover {{ filter: brightness(1.1); }}
    .btn-sec {{
      display: inline-flex; align-items: center; gap: 8px;
      padding: 10px 16px; border-radius: 9px;
      background: var(--surf); border: 1px solid var(--bd); color: var(--fg);
      text-decoration: none; font-size: 13.5px; font-weight: 700;
      transition: border-color 0.15s ease, background 0.15s ease;
    }}
    .btn-sec:hover {{ border-color: var(--bd-hi); background: var(--surf-hi); }}

    /* Top KPI Strip */
    .kpi-strip {{
      display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px;
    }}
    @media (max-width: 900px) {{ .kpi-strip {{ grid-template-columns: repeat(2, minmax(0, 1fr)); }} }}
    @media (max-width: 520px) {{ .kpi-strip {{ grid-template-columns: 1fr; }} }}
    .kpi-box {{
      background: var(--card); border: 1px solid var(--bd); border-radius: 12px;
      padding: 14px 16px; display: flex; flex-direction: column; gap: 4px;
    }}
    .kpi-l {{ font-size: 12px; color: var(--mut); font-weight: 600; }}
    .kpi-v {{ font-size: 22px; font-weight: 800; font-family: var(--mono); letter-spacing: -0.02em; }}
    .kpi-s {{ font-size: 12px; color: var(--mut); font-family: var(--mono); }}

    /* Section Header */
    .sec-hdr {{
      display: flex; flex-wrap: wrap; justify-content: space-between; align-items: baseline; gap: 10px;
      margin-bottom: 10px;
    }}
    .sec-hdr h2 {{ margin: 0; font-size: 16px; font-weight: 800; letter-spacing: -0.01em; }}
    .sec-hdr span {{ font-size: 12.5px; color: var(--mut); }}

    /* Research Matrix — Zero-Overflow 7-Column Compound Layout */
    .matrix-card {{
      background: var(--card); border: 1px solid var(--bd); border-radius: 14px; overflow: hidden;
    }}
    .tw {{ width: 100%; overflow-x: hidden; }}
    table.mx {{
      width: 100%; table-layout: fixed; border-collapse: collapse; font-size: 12.5px;
      font-variant-numeric: tabular-nums;
    }}
    table.mx th, table.mx td {{
      padding: 10px 10px; border-bottom: 1px solid var(--bd); text-align: right; vertical-align: middle;
    }}
    table.mx th {{
      background: var(--surf); color: var(--mut); font-size: 11px; font-weight: 700;
      text-transform: uppercase; letter-spacing: 0.03em;
      white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    }}
    table.mx th.l, table.mx td.l {{ text-align: left; }}
    table.mx tbody tr:last-child td {{ border-bottom: none; }}
    table.mx tbody tr:hover {{ background: var(--surf); }}
    .mx-link {{
      display: block; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
      color: var(--fg); text-decoration: none; font-weight: 700;
    }}
    .mx-link:hover {{ color: var(--cyan); text-decoration: underline; }}
    .mx-sub {{
      display: block; font-size: 11px; color: var(--mut); margin-top: 2px;
      overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    }}
    .mx-bar {{
      width: 100%; height: 4px; border-radius: 999px; background: var(--surf-hi);
      overflow: hidden; margin-top: 4px;
    }}
    .mx-bar-fill {{ height: 100%; border-radius: 999px; background: var(--ok); }}
    .mx-actions {{ display: inline-flex; gap: 5px; align-items: center; justify-content: flex-end; }}
    .mx-pill {{
      display: inline-flex; align-items: center; justify-content: center;
      padding: 5px 8px; min-height: 32px; border-radius: 7px; border: 1px solid var(--bd);
      background: var(--surf); color: var(--fg-2); text-decoration: none;
      font-size: 11px; font-weight: 700; transition: border-color 0.15s ease, color 0.15s ease;
      white-space: nowrap;
    }}
    .mx-pill:hover {{ border-color: var(--cyan); color: var(--cyan); }}
    @media (max-width: 820px) {{
      .tw {{ overflow-x: auto; }}
      table.mx {{ min-width: 780px; }}
    }}

    /* Track Cards Grid */
    .cats {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; align-items: stretch; }}
    @media (max-width: 1020px) {{ .cats {{ grid-template-columns: 1fr; }} }}
    .cat {{
      background: var(--card); border: 1px solid var(--bd); border-radius: 14px;
      padding: 20px; display: flex; flex-direction: column; justify-content: space-between; gap: 16px;
      transition: border-color 0.15s ease;
    }}
    .cat:hover {{ border-color: var(--bd-hi); }}
    .cat-top {{ display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; }}
    .badge {{
      display: inline-flex; align-items: center; gap: 6px;
      padding: 4px 10px; border-radius: 6px;
      font-size: 11px; font-weight: 800; letter-spacing: 0.03em;
    }}
    .badge.gold {{ background: var(--gold-soft); color: var(--gold); }}
    .badge.cyan {{ background: var(--cyan-soft); color: var(--cyan); }}
    .badge.purple {{ background: var(--purple-soft); color: var(--purple); }}
    .badge.teal {{ background: var(--teal-soft); color: var(--teal); }}
    .badge.blue {{ background: var(--blue-soft); color: var(--blue); }}
    .cat h3 {{ margin: 10px 0 4px; font-size: 18px; font-weight: 800; letter-spacing: -0.01em; }}
    .cat-sub {{ margin: 0; color: var(--mut); font-size: 13px; }}
    .stat-strip {{
      display: grid; grid-template-columns: repeat(2, 1fr); gap: 10px; margin-top: 14px;
    }}
    .st {{ background: var(--surf); border: 1px solid var(--bd); border-radius: 10px; padding: 10px 12px; }}
    .st-l {{ color: var(--mut); font-size: 11.5px; font-weight: 600; }}
    .st-v {{ font-size: 17px; font-weight: 800; font-family: var(--mono); margin-top: 2px; }}
    .leader-list {{ display: flex; flex-direction: column; gap: 7px; }}
    .leader-hdr {{ font-size: 12px; font-weight: 700; color: var(--mut); display: flex; justify-content: space-between; }}
    .lrow {{
      background: var(--surf); border: 1px solid var(--bd); border-radius: 10px;
      padding: 10px 12px; display: flex; justify-content: space-between; align-items: center; gap: 10px;
      text-decoration: none; transition: border-color 0.15s ease, background 0.15s ease;
    }}
    a.lrow:hover {{ border-color: var(--bd-hi); background: var(--surf-hi); }}
    .l-name {{ font-weight: 700; font-size: 13px; color: var(--fg); }}
    .l-sub {{ color: var(--mut); font-size: 11.5px; margin-top: 2px; }}
    .l-val {{ text-align: right; font-family: var(--mono); flex-shrink: 0; }}
    .pos {{ color: var(--ok); font-weight: 800; }}
    .neg {{ color: var(--err); font-weight: 800; }}
    .mono {{ font-family: var(--mono); }}
    .cta-row {{ display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }}
    @media (max-width: 560px) {{ .cta-row {{ grid-template-columns: 1fr; }} }}
    .cta {{
      display: flex; align-items: center; justify-content: center; text-align: center;
      padding: 10px 14px; border-radius: 9px;
      text-decoration: none; font-size: 13px; font-weight: 700; transition: filter 0.15s ease, border-color 0.15s ease;
    }}
    .cta:hover {{ filter: brightness(1.08); }}
    .cta.sub-cta {{
      background: var(--surf); color: var(--fg); border: 1px solid var(--bd);
    }}
    .cta.sub-cta:hover {{ border-color: var(--bd-hi); }}
    .cta.gold {{ background: var(--gold); color: #090d14; }}
    .cta.cyan {{ background: var(--cyan); color: #061318; }}
    .cta.purple {{ background: var(--purple); color: #ffffff; }}
    .cta.teal {{ background: var(--teal); color: #041514; }}
    .cta.blue {{ background: var(--blue); color: #ffffff; }}

    /* Model Library Spotlight & Archive */
    .lib-banner {{
      background: var(--card); border: 1px solid var(--bd); border-radius: 14px;
      padding: 18px 22px; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 16px;
    }}
    .lib-banner-l {{ display: flex; flex-direction: column; gap: 4px; max-width: 72ch; }}
    .lib-banner-t {{ font-size: 16px; font-weight: 800; }}
    .lib-banner-s {{ font-size: 13px; color: var(--mut); }}
    .history {{
      background: var(--card); border: 1px solid var(--bd); border-radius: 14px;
      padding: 16px 20px; display: flex; flex-direction: column; gap: 12px;
    }}
    .h-title {{ font-weight: 800; font-size: 14px; display: flex; justify-content: space-between; align-items: center; }}
    .h-days {{ display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }}
    .h-group {{
      display: inline-flex; align-items: center; gap: 6px;
      background: var(--surf); border: 1px solid var(--bd); border-radius: 8px; padding: 6px 10px;
      font-size: 12px; font-family: var(--mono);
    }}
    .h-btn {{
      display: inline-flex; align-items: center; justify-content: center;
      padding: 5px 10px; min-height: 32px; border-radius: 6px; text-decoration: none; font-weight: 700; font-size: 11.5px;
    }}
    .h-btn.a {{ background: var(--gold-soft); color: var(--gold); }}
    .h-btn.b {{ background: var(--blue-soft); color: var(--blue); }}
    .h-btn:hover {{ filter: brightness(1.12); }}
    footer.lab-foot {{
      margin-top: 8px; padding-top: 16px; border-top: 1px solid var(--bd);
      display: flex; flex-wrap: wrap; justify-content: space-between; gap: 10px;
      font-size: 12px; color: var(--mut);
    }}
  </style>
</head>
<body>
  <nav class="topnav">
    <div class="topnav-in">
      <a class="brand" href="index.html">
        <span class="brand-mark" aria-hidden="true" style="padding:0;overflow:hidden;background:#000;border-color:#2d384e;">
          <img src="writetime_logo.png" alt="WRITE TIME" style="width:100%;height:100%;object-fit:cover;display:block;">
        </span>
        <span class="brand-text">
          <span class="brand-name">WriteTime Research Lab</span>
          <span class="brand-tag">Quantitative Strategy &amp; Grid Research</span>
        </span>
      </a>
      <div class="menu">
        <a class="m-link active" href="index.html">หน้าหลัก</a>
        <a class="m-link" href="library.html">ห้องสมุดโมเดล</a>
        <a class="m-link" href="{a_base}#sym=XAUUSD">ALPHA · ทองคำ (XAUUSD)</a>
        <a class="m-link" href="{a_base}#sym=ETHUSDT">ALPHA · ETH</a>
        <a class="m-link" href="{a_base}#sym=NASDAQ">ALPHA · NASDAQ</a>
        <a class="m-link" href="{a_base}#sym=GSR">ALPHA · GSR (XAU/XAG)</a>
        <a class="m-link" href="{b_base}">BETA · ETH Grid</a>
        <button id="theme-toggle" type="button" class="theme-btn">สลับโหมดสี</button>
      </div>
    </div>
  </nav>

  <main class="wrap">
    <header class="masthead">
      <div>
        <h1>WriteTime Research Lab</h1>
        <p id="intro-sub">ศูนย์รวมงานวิจัยกลยุทธ์เชิงปริมาณ แยกสาย Alpha (XAUUSD / ETH / NASDAQ / GSR Pairs) และ Beta (ETH Grid Cashflow) พร้อมตาราง Matrix สรุปผลงานและ Dashboard รายโมเดลแบบละเอียด</p>
      </div>
      <div class="mast-actions">
        <a class="btn-pri" href="library.html">เปิดห้องสมุดโมเดล &amp; Dashboard รายตัว →</a>
        <a class="btn-sec" href="{b_base}">เข้าดู BETA 9-Panel ล่าสุด</a>
      </div>
    </header>

    <section class="kpi-strip" id="lab-kpis"></section>

    <section>
      <div class="sec-hdr">
        <h2>Research Performance Matrix</h2>
        <span>ตารางเปรียบเทียบผลงานทุกหมวดวิจัย — คลิกชื่อโมเดลเพื่อเปิด Dashboard รายละเอียดได้ทันที</span>
      </div>
      <div class="matrix-card">
        <div class="tw">
          <table class="mx">
            <colgroup>
              <col style="width:21%" />
              <col style="width:13%" />
              <col style="width:26%" />
              <col style="width:10.5%" />
              <col style="width:11.5%" />
              <col style="width:7%" />
              <col style="width:11%" />
            </colgroup>
            <thead>
              <tr>
                <th class="l">หมวดวิจัย / สินทรัพย์</th>
                <th>ผ่านเกณฑ์ / สะสม</th>
                <th class="l">ผู้นำอันดับ 1 (คลิกดูสเปก)</th>
                <th>ผลงานเด่น</th>
                <th>Sharpe / CF÷Wk</th>
                <th>Max DD</th>
                <th>ทางลัด</th>
              </tr>
            </thead>
            <tbody id="matrix-body"></tbody>
          </table>
        </div>
      </div>
    </section>

    <section>
      <div class="sec-hdr">
        <h2>Research Tracks &amp; Top Leaders</h2>
        <span>คลิกที่รายชื่อโมเดลเด่นเพื่อเจาะลึก Dashboard รายตัว หรือเปิดกราฟ 9-Panel ของแต่ละหมวด</span>
      </div>
      <div class="cats">
        <!-- 1. ALPHA TRACK: XAUUSD -->
        <article class="cat">
          <div>
            <div class="cat-top">
              <span class="badge gold">ALPHA TRACK · XAUUSD</span>
              <span class="mono" style="font-size:11.5px;color:var(--mut);">M5–D1 · 3 รอบ/วัน</span>
            </div>
            <h3>ทองคำ — จับทิศทาง (XAUUSD)</h3>
            <p class="cat-sub">กลยุทธ์จับทิศทางและกลับตัวบนทองคำ ประเมินผลแบบ Full Backtest (ไม่แบ่ง IS/OOS)</p>
            <div class="stat-strip" id="stat-xau"></div>
          </div>
          <div class="leader-list">
            <div class="leader-hdr"><span>โมเดลเด่น (เรียงตาม Full Sharpe)</span><span>คลิกเพื่อดู Dashboard</span></div>
            <div id="list-xau" class="leader-list"></div>
          </div>
          <div class="cta-row">
            <a class="cta gold" href="{a_base}#sym=XAUUSD">เข้าดูกราฟ ALPHA ทองคำ →</a>
            <a class="cta sub-cta" href="{a_base}#sym=XAUUSD&amp;tab=ranking">ดูอันดับ Top 9 แบบ 9-Panel →</a>
          </div>
        </article>

        <!-- 2. ALPHA TRACK: ETHUSDT -->
        <article class="cat">
          <div>
            <div class="cat-top">
              <span class="badge cyan">ALPHA TRACK · ETHUSDT</span>
              <span class="mono" style="font-size:11.5px;color:var(--mut);">M5–D1 · 3 รอบ/วัน</span>
            </div>
            <h3>คริปโต — จับทิศทาง (ETHUSDT)</h3>
            <p class="cat-sub">โมเดลจับโมเมนตัมและฟิสิกส์ราคาบน ETHUSDT พร้อมวัดความนิ่ง Equity R²</p>
            <div class="stat-strip" id="stat-eth"></div>
          </div>
          <div class="leader-list">
            <div class="leader-hdr"><span>โมเดลเด่น (เรียงตาม Full Sharpe)</span><span>คลิกเพื่อดู Dashboard</span></div>
            <div id="list-eth" class="leader-list"></div>
          </div>
          <div class="cta-row">
            <a class="cta cyan" href="{a_base}#sym=ETHUSDT">เข้าดูกราฟ ALPHA คริปโต →</a>
            <a class="cta sub-cta" href="{a_base}#sym=ETHUSDT&amp;tab=ranking">ดูอันดับ Top 9 แบบ 9-Panel →</a>
          </div>
        </article>

        <!-- 3. ALPHA TRACK: NASDAQ -->
        <article class="cat">
          <div>
            <div class="cat-top">
              <span class="badge purple">ALPHA TRACK · NASDAQ</span>
              <span class="mono" style="font-size:11.5px;color:var(--mut);">M5–D1 · 3 รอบ/วัน</span>
            </div>
            <h3>ดัชนีหุ้นสหรัฐฯ — จับทิศทาง (NASDAQ)</h3>
            <p class="cat-sub">ทดสอบกลยุทธ์บนดัชนี NASDAQ (QQQUSDT proxy) แบบ Full Backtest</p>
            <div class="stat-strip" id="stat-nas"></div>
          </div>
          <div class="leader-list">
            <div class="leader-hdr"><span>โมเดลเด่น (เรียงตาม Full Sharpe)</span><span>คลิกเพื่อดู Dashboard</span></div>
            <div id="list-nas" class="leader-list"></div>
          </div>
          <div class="cta-row">
            <a class="cta purple" href="{a_base}#sym=NASDAQ">เข้าดูกราฟ ALPHA NASDAQ →</a>
            <a class="cta sub-cta" href="{a_base}#sym=NASDAQ&amp;tab=ranking">ดูอันดับ Top 9 แบบ 9-Panel →</a>
          </div>
        </article>

        <!-- 3b. ALPHA TRACK: GSR PAIRS -->
        <article class="cat">
          <div>
            <div class="cat-top">
              <span class="badge teal">ALPHA TRACK · GSR PAIRS</span>
              <span class="mono" style="font-size:11.5px;color:var(--mut);">M15–D1 · 4Y · 1x Full Cash $8,000</span>
            </div>
            <h3>Gold/Silver Ratio — Pairs Trading (GSR)</h3>
            <p class="cat-sub">4-Year Full Backtest เงินเต็มจำนวน 1x ($8,000 · Max 1 oz XAU / 100 oz XAG · Zero Leverage) รวมกลยุทธ์ 20 สายทั้ง Trend, Grid, Intraday, ฟิสิกส์, นิวเคลียร์ และ Modern Math</p>
            <div class="stat-strip" id="stat-gsr"></div>
          </div>
          <div class="leader-list">
            <div class="leader-hdr"><span>โมเดลเด่น 4 ปี (เรียงตาม Full Sharpe)</span><span>คลิกเพื่อดู Dashboard</span></div>
            <div id="list-gsr" class="leader-list"></div>
          </div>
          <div class="cta-row">
            <a class="cta teal" href="{a_base}#sym=GSR">เข้าดูกราฟ ALPHA GSR Pairs →</a>
            <a class="cta sub-cta" href="{a_base}#sym=GSR&amp;tab=ranking">ดูอันดับ Top 9 แบบ 9-Panel →</a>
          </div>
        </article>

        <!-- 4. BETA TRACK: ETH GRID -->
        <article class="cat">
          <div>
            <div class="cat-top">
              <span class="badge blue">BETA TRACK · ETH GRID</span>
              <span class="mono" style="font-size:11.5px;color:var(--mut);">LGB154 · {b_win_badge}</span>
            </div>
            <h3>ETH Grid — สร้างกระแสเงินสด</h3>
            <p class="cat-sub">ระบบกริดโซน 5000→500 วัด Realized Cashflow, Crash Stress และอัตราส่วน CF÷DD</p>
            <div class="stat-strip" id="stat-beta"></div>
          </div>
          <div class="leader-list">
            <div class="leader-hdr"><span>3 อันดับกระแสเงินสดสูงสุด (DD ≤ 40%)</span><span>คลิกเพื่อดู Dashboard</span></div>
            <div id="list-beta" class="leader-list"></div>
          </div>
          <div class="cta-row">
            <a class="cta blue" href="{b_base}">เข้าดูกราฟ BETA Grid →</a>
            <a class="cta sub-cta" href="{b_base}#mode=top9">ดูอันดับ Top 9 แบบ 9-Panel →</a>
          </div>
        </article>
      </div>
    </section>

    <section class="lib-banner">
      <div class="lib-banner-l">
        <div class="lib-banner-t">ห้องสมุดโมเดล &amp; Dashboard รายโมเดล (Model Library)</div>
        <div class="lib-banner-s">เจาะลึกโมเดลทุกตัวใน WriteTime Research Lab แบบเจาะจง — ดูกราฟ Equity vs Benchmark, Drawdown, Cashflow/Inventory, Full Backtest (Alpha &amp; GSR 4Y 1oz/100oz), Full-Epoch Cashflow/DD (Beta) และเงื่อนไขสเปกครบชุด</div>
      </div>
      <a class="btn-pri" href="library.html">เปิดห้องสมุดโมเดลทั้งหมด →</a>
    </section>

    <section class="history">
      <div class="h-title">
        <span>ประวัติผลทดสอบรายวัน (Daily Research Archive)</span>
        <span style="display:inline-flex;align-items:center;gap:10px;flex-wrap:wrap;">
          <a class="h-btn a" href="{a_pref}/archive.html">สารบัญรายวัน Alpha ทั้งหมด →</a>
          <a class="h-btn b" href="{b_pref}/archive.html">สารบัญรายวัน Beta ทั้งหมด →</a>
          <span class="mono" style="font-size:12px;color:var(--mut);" id="hist-meta"></span>
        </span>
      </div>
      <div class="h-days" id="history-row"></div>
    </section>

    <footer class="lab-foot">
      <span>WriteTime Research Lab · Offline-First Quantitative Research Portal</span>
      <span class="mono" id="gen-ts"></span>
    </footer>
    <div style="display:none"><a href="{a_pref}/index.html">alpha</a><a href="{b_pref}/index.html">beta</a></div>
  </main>

  <script>
    try {{ if (typeof window !== "undefined" && window.parent && window.parent !== window) document.body.classList.add("in-iframe"); }} catch (_e) {{}}
    const DATA = {safe_json};
    const $ = (id) => document.getElementById(id);
    const esc = (s) => String(s == null ? "" : s).replace(/[&<>"']/g, (c) => ({{"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}}[c]));
    const A_BASE = {json.dumps(a_base)};
    const B_BASE = {json.dumps(b_base)};

    function modelHref(mid) {{
      return mid ? ("library.html#model=" + encodeURIComponent(mid)) : "library.html";
    }}

    function renderLabKpis() {{
      const a = DATA.alpha || {{}};
      const b = DATA.beta || {{}};
      const totalModels = Number(a.total_models || 0) + Number(b.total_models || 0);
      const totalQual = Number(a.qualified_count || 0) + Number(b.qualified_count || 0);
      const days = Math.max(Number(a.total_days || 0), Number(b.total_days || 0));
      $("lab-kpis").innerHTML = `
        <div class="kpi-box">
          <div class="kpi-l">โมเดลวิจัยสะสมทั้งหมด</div>
          <div class="kpi-v">${{totalModels.toLocaleString()}}</div>
          <div class="kpi-s">Alpha ${{Number(a.total_models || 0)}} · Beta ${{Number(b.total_models || 0)}}</div>
        </div>
        <div class="kpi-box">
          <div class="kpi-l">ผ่านเกณฑ์คัดกรอง (Qualified)</div>
          <div class="kpi-v pos">${{totalQual.toLocaleString()}}</div>
          <div class="kpi-s">Alpha ${{Number(a.qualified_count || 0)}} · Beta ${{Number(b.qualified_count || 0)}}</div>
        </div>
        <div class="kpi-box">
          <div class="kpi-l">รอบวันทดสอบสะสม</div>
          <div class="kpi-v">${{days}} วัน</div>
          <div class="kpi-s">Alpha ${{a.total_days || 0}}d · Beta ${{b.total_days || 0}}d</div>
        </div>
        <div class="kpi-box">
          <div class="kpi-l">อัปเดตแบตช์ล่าสุด</div>
          <div class="kpi-v" style="font-size:18px;">${{esc(DATA.latest_date || "-")}}</div>
          <div class="kpi-s">Alpha ${{esc(a.latest_date || "-")}} · Beta ${{esc(b.latest_date || "-")}}</div>
        </div>
      `;
      if ($("gen-ts")) $("gen-ts").textContent = "Generated UTC: " + (DATA.generated_at_utc || "-");
    }}

    function renderMatrix() {{
      const a = DATA.alpha || {{}};
      const b = DATA.beta || {{}};
      const rows = [
        {{
          badge: `<span class="badge gold">ALPHA · XAU</span>`,
          asset: "XAUUSD (Directional M5–D1)",
          total: (a.xau && a.xau.total) || 0,
          qual: (a.xau && a.xau.qualified) || 0,
          top: (a.xau && a.xau.leaders && a.xau.leaders[0]) || null,
          isBeta: false,
          dashHref: A_BASE + "#sym=XAUUSD",
          libHref: "library.html#cat=ALPHA_XAUUSD"
        }},
        {{
          badge: `<span class="badge cyan">ALPHA · ETH</span>`,
          asset: "ETHUSDT (Directional M5–D1)",
          total: (a.eth && a.eth.total) || 0,
          qual: (a.eth && a.eth.qualified) || 0,
          top: (a.eth && a.eth.leaders && a.eth.leaders[0]) || null,
          isBeta: false,
          dashHref: A_BASE + "#sym=ETHUSDT",
          libHref: "library.html#cat=ALPHA_ETHUSDT"
        }},
        {{
          badge: `<span class="badge purple">ALPHA · NASDAQ</span>`,
          asset: "NASDAQ / QQQUSDT (M5–D1)",
          total: (a.nas && a.nas.total) || 0,
          qual: (a.nas && a.nas.qualified) || 0,
          top: (a.nas && a.nas.leaders && a.nas.leaders[0]) || null,
          isBeta: false,
          dashHref: A_BASE + "#sym=NASDAQ",
          libHref: "library.html#cat=ALPHA_NASDAQ"
        }},
        {{
          badge: `<span class="badge teal">ALPHA · GSR Pairs</span>`,
          asset: "XAUUSD / XAGUSD 4Y Box Cap (1oz / 100oz)",
          total: (a.gsr && a.gsr.total) || 0,
          qual: (a.gsr && a.gsr.qualified) || 0,
          top: (a.gsr && a.gsr.leaders && a.gsr.leaders[0]) || null,
          isBeta: false,
          dashHref: A_BASE + "#sym=GSR",
          libHref: "library.html#cat=ALPHA_GSR"
        }},
        {{
          badge: `<span class="badge blue">BETA · Grid</span>`,
          asset: "ETHUSDT Grid Cashflow (LGB154)",
          total: b.total_models || 0,
          qual: b.qualified_count || 0,
          top: (b.leaders && b.leaders[0]) || null,
          isBeta: true,
          dashHref: B_BASE,
          libHref: "library.html#cat=BETA_ETH_GRID"
        }}
      ];
      $("matrix-body").innerHTML = rows.map((row) => {{
        const t = row.top;
        const gsrParts = t ? [t.split_mode && t.split_mode !== "single_1x" ? t.split_mode : "", t.hedge_mode || "", t.size_mode || ""].filter(Boolean) : [];
        const gsrMeta = gsrParts.join(" · ");
        const topCell = t
          ? `<a class="mx-link" href="${{modelHref(t.model_id)}}" title="${{esc(t.title)}}">${{esc(t.title)}}</a>${{gsrMeta ? `<span class="mx-sub" style="color:var(--teal);font-family:var(--mono);">${{esc(gsrMeta)}}</span>` : `<span class="mx-sub" style="font-family:var(--mono);">${{esc(t.model_id)}}</span>`}}`
          : `<span style="color:var(--mut);">กำลังสะสมผล</span>`;
        const isGsrUsd = t && t.symbol === "GSR" && t.net_pnl_usd != null;
        const perfCell = !t ? "–" : (row.isBeta
          ? `<span class="pos">+$${{Number(t.cashflow_net_usd || 0).toFixed(0)}}</span><span class="mx-sub">${{Number(t.cashflow_pct || 0).toFixed(1)}}% CF</span>`
          : (isGsrUsd
            ? `<span class="${{t.net_pnl_usd >= 0 ? 'pos' : 'neg'}}">${{t.net_pnl_usd >= 0 ? '+$' : '-$'}}${{Math.abs(Number(t.net_pnl_usd)).toFixed(0)}}</span><span class="mx-sub">${{t.total_return_pct >= 0 ? '+' : ''}}${{Number(t.total_return_pct || 0).toFixed(1)}}% (4Y)</span>`
            : `<span class="${{t.total_return_pct >= 0 ? 'pos' : 'neg'}}">${{t.total_return_pct >= 0 ? '+' : ''}}${{Number(t.total_return_pct || 0).toFixed(1)}}%</span><span class="mx-sub">Full Backtest</span>`));
        const ratioCell = !t ? "–" : (row.isBeta
          ? `<span class="pos">+$${{Number(t.avg_weekly_cf_usd || 0).toFixed(1)}}/wk</span><span class="mx-sub">${{Number(t.cashflow_to_dd_ratio || 0).toFixed(2)}}x CF/DD</span>`
          : `<b>Sh ${{Number(t.sharpe_daily_ann || 0).toFixed(2)}}</b><span class="mx-sub">${{isGsrUsd && t.pnl_to_dd_ratio != null ? (Number(t.pnl_to_dd_ratio).toFixed(2) + "x PnL/DD") : ((t.trades || 0) + " เทรด")}}</span>`);
        const ddCell = !t ? "–" : (isGsrUsd && t.max_dd_usd != null
          ? `<span class="neg">-${{Number(t.max_drawdown_pct || 0).toFixed(1)}}%</span><span class="mx-sub">-$${{Number(t.max_dd_usd).toFixed(0)}}</span>`
          : `<span class="neg">-${{Number(t.max_drawdown_pct || 0).toFixed(1)}}%</span>`);
        const passPct = row.total > 0 ? Math.min(100, Math.round((row.qual / row.total) * 100)) : 0;
        return `<tr>
          <td class="l">${{row.badge}}<span class="mx-sub" title="${{esc(row.asset)}}">${{esc(row.asset)}}</span></td>
          <td class="mono"><span class="pos">${{Number(row.qual).toLocaleString()}}</span> <span style="color:var(--mut);">/ ${{Number(row.total).toLocaleString()}}</span><div class="mx-bar"><div class="mx-bar-fill" style="width:${{passPct}}%"></div></div></td>
          <td class="l">${{topCell}}</td>
          <td class="mono">${{perfCell}}</td>
          <td class="mono">${{ratioCell}}</td>
          <td class="mono">${{ddCell}}</td>
          <td><span class="mx-actions"><a class="mx-pill" href="${{esc(row.dashHref)}}">9-Panel</a><a class="mx-pill" href="${{esc(row.libHref)}}">Library</a></span></td>
        </tr>`;
      }}).join("");
    }}

    function renderAlphaCard(boxStat, boxList, block) {{
      const total = (block && block.total) || 0;
      const qual = (block && block.qualified) || 0;
      $(boxStat).innerHTML = `
        <div class="st"><div class="st-l">ทดสอบสะสม</div><div class="st-v">${{Number(total).toLocaleString()}} โมเดล</div></div>
        <div class="st"><div class="st-l">ผ่านเกณฑ์ทั้งหมด</div><div class="st-v pos">${{Number(qual).toLocaleString()}} โมเดล</div></div>
      `;
      const rows = (block && block.leaders) || [];
      if (!rows.length) {{
        $(boxList).innerHTML = `<div class="lrow"><span class="l-sub">กำลังสะสมผลรอบถัดไป</span></div>`;
        return;
      }}
      $(boxList).innerHTML = rows.map((r, idx) => {{
        const gsrBits = [r.split_mode && r.split_mode !== "single_1x" ? r.split_mode : "", r.hedge_mode || "", r.size_mode || ""].filter(Boolean);
        const gsrInfo = gsrBits.length ? (" · " + gsrBits.join("/")) : "";
        const isGsrUsd = r.symbol === "GSR" && r.net_pnl_usd != null;
        const valMain = isGsrUsd
          ? `<div class="${{r.net_pnl_usd >= 0 ? 'pos' : 'neg'}}">${{r.net_pnl_usd >= 0 ? "+$" : "-$"}}${{Math.abs(Number(r.net_pnl_usd)).toFixed(0)}}</div>`
          : `<div class="${{r.total_return_pct >= 0 ? 'pos' : 'neg'}}">${{r.total_return_pct >= 0 ? "+" : ""}}${{Number(r.total_return_pct || 0).toFixed(1)}}%</div>`;
        const valSub = isGsrUsd && r.max_dd_usd != null
          ? `Sh ${{Number(r.sharpe_daily_ann || 0).toFixed(2)}} · DD -$${{Number(r.max_dd_usd).toFixed(0)}}`
          : `Sh ${{Number(r.sharpe_daily_ann || 0).toFixed(2)}} · DD ${{Number(r.max_drawdown_pct || 0).toFixed(1)}}%`;
        return `
        <a class="lrow" href="${{modelHref(r.model_id)}}">
          <div style="min-width:0;">
            <div class="l-name" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">#${{idx + 1}} ${{esc(r.title)}}</div>
            <div class="l-sub">${{esc(r.direction_label)}}${{esc(gsrInfo)}} · ${{r.qualified ? "ผ่านเกณฑ์" : "รอคุม DD (" + r.max_drawdown_pct + "%)"}}</div>
          </div>
          <div class="l-val">
            ${{valMain}}
            <div class="l-sub">${{valSub}}</div>
          </div>
        </a>
      `;
      }}).join("");
    }}

    function renderBetaCard() {{
      const b = DATA.beta || {{}};
      $("stat-beta").innerHTML = `
        <div class="st"><div class="st-l">ทดสอบสะสม</div><div class="st-v">${{b.total_models || 0}} โมเดล</div></div>
        <div class="st"><div class="st-l">ผ่านเกณฑ์ (DD ≤ 40%)</div><div class="st-v pos">${{b.qualified_count || 0}} โมเดล</div></div>
      `;
      const rows = b.leaders || [];
      if (!rows.length) {{
        $("list-beta").innerHTML = `<div class="lrow"><span class="l-sub">ยังไม่มีข้อมูล</span></div>`;
        return;
      }}
      $("list-beta").innerHTML = rows.map((r) => `
        <a class="lrow" href="${{modelHref(r.model_id)}}">
          <div>
            <div class="l-name">#${{r.rank}} ${{esc(r.title)}}</div>
            <div class="l-sub">เฉลี่ย +$${{r.avg_weekly_cf_usd.toFixed(1)}}/สัปดาห์ · CF/DD ${{r.cashflow_to_dd_ratio.toFixed(2)}}x</div>
          </div>
          <div class="l-val">
            <div class="pos">+$${{r.cashflow_net_usd.toFixed(0)}}</div>
            <div class="l-sub">DD ${{r.max_drawdown_pct.toFixed(1)}}%</div>
          </div>
        </a>
      `).join("");
    }}

    function renderHistory() {{
      const aPref = (DATA.alpha && DATA.alpha.prefix) || "alpha";
      const bPref = (DATA.beta && DATA.beta.prefix) || "beta";
      const hist = DATA.history || [];
      if ($("hist-meta")) $("hist-meta").textContent = hist.length ? ("ล่าสุด " + hist.length + " วัน") : "";
      $("history-row").innerHTML = hist.map((h) => `
        <span class="h-group">
          <b>${{esc(h.date)}}</b>
          ${{h.alpha_count ? `<a class="h-btn a" href="${{esc(aPref)}}/daily/${{esc(h.date)}}/dashboard.html">Alpha (${{h.alpha_count}})</a>` : ""}}
          ${{h.beta_count ? `<a class="h-btn b" href="${{esc(bPref)}}/daily/${{esc(h.date)}}/dashboard.html">Beta (${{h.beta_count}})</a>` : ""}}
        </span>
      `).join("") || `<span class="l-sub">ยังไม่มีประวัติรายวัน</span>`;
    }}

    $("theme-toggle").addEventListener("click", () => {{
      document.body.classList.toggle("light");
      try {{ localStorage.setItem("wt_lab_theme", document.body.classList.contains("light") ? "light" : "dark"); }} catch (_e) {{}}
    }});
    try {{ if (localStorage.getItem("wt_lab_theme") === "light") document.body.classList.add("light"); }} catch (_e) {{}}

    renderLabKpis();
    renderMatrix();
    renderAlphaCard("stat-xau", "list-xau", DATA.alpha && DATA.alpha.xau);
    renderAlphaCard("stat-eth", "list-eth", DATA.alpha && DATA.alpha.eth);
    renderAlphaCard("stat-nas", "list-nas", DATA.alpha && DATA.alpha.nas);
    renderAlphaCard("stat-gsr", "list-gsr", DATA.alpha && DATA.alpha.gsr);
    renderBetaCard();
    renderHistory();

    (function () {{
      if (!window.parent || window.parent === window) return;
      document.documentElement.style.minHeight = "0";
      document.documentElement.style.height = "auto";
      document.body.style.minHeight = "0";
      document.body.style.height = "auto";
      document.body.style.overflowY = "hidden";
      let lastH = 0;
      function postH(force) {{
        const main = document.querySelector(".wrap") || document.body;
        const rectBottom = main ? Math.ceil(main.getBoundingClientRect().bottom + 24) : 0;
        const h = Math.ceil(Math.max(document.body.offsetHeight || 0, rectBottom));
        if (h > 0 && (force || Math.abs(h - lastH) > 4)) {{
          lastH = h;
          try {{ window.parent.postMessage({{ type: "writetime-lab-height", height: h }}, "*"); }} catch (_e) {{}}
        }}
      }}
      window.addEventListener("load", () => postH(true));
      window.addEventListener("resize", () => postH(false));
      if (typeof ResizeObserver !== "undefined") {{
        const ro = new ResizeObserver(() => postH(false));
        ro.observe(document.body);
        const main = document.querySelector(".wrap");
        if (main && main !== document.body) ro.observe(main);
      }}
      setTimeout(() => postH(true), 120);
      setTimeout(() => postH(true), 500);
    }})();
  </script>
</body>
</html>
"""

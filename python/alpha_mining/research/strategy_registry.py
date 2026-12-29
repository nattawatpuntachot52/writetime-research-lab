"""Canonical Per-Family Strategy ID Taxonomy & Conflict-Free Sharded Track Registry (v2).

Implements `<TRACK>-<FAM>-<SEQ>` IDs (e.g. `GSR-OU-042`, `GSR-NUC-008`, `GRID-RSIT-048`,
`XAU-GP-211`) across all research tracks with 100% lossless migration of both PASS and FAIL
models and bidirectional legacy aliases (`A-11502`, `B-529`, `B-206`, `B-927`, full legacy IDs).

Sharded storage layout under `registry/`:
- `registry/tracks/<track>/counters.json`  — immutable per-family sequence counters
- `registry/tracks/<track>/catalog.json`   — conflict-free per-track strategy index (single source of truth)

Global bidirectional aliases are derived dynamically from `registry/tracks/*/catalog.json`
via `build_aliases_payload()` / `resolve_strategy_alias()` so isolated daily mining PRs
never collide on or drift against a shared static `aliases.json` file.
"""

from __future__ import annotations

import json
import os
import re
import tempfile
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Iterable, Sequence

SCHEMA_VERSION = "2.0.0"

TRACK_ORDER: tuple[str, ...] = ("gsr", "grid", "xau", "eth", "nas")

_STRATEGY_ID_RE = re.compile(r"^[A-Z0-9]+-[A-Z0-9]+-\d{3,}$")
_SAFE_DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")


@dataclass(frozen=True)
class TrackSpec:
    track: str
    prefix: str
    source: str  # "alpha" or "beta"
    symbol: str
    title: str
    title_th: str
    subtitle: str
    default_rank_mode: str
    max_dd_gate_pct: float


TRACK_DEFINITIONS: dict[str, TrackSpec] = {
    "gsr": TrackSpec(
        track="gsr",
        prefix="GSR",
        source="alpha",
        symbol="GSR",
        title="GSR Pairs",
        title_th="GSR ทอง/เงิน (2-Leg Pairs)",
        subtitle="Gold/Silver 2-Leg · 1x Full-Cash $8,000 · Max 1 oz / 100 oz",
        default_rank_mode="sharpe",
        max_dd_gate_pct=50.0,
    ),
    "grid": TrackSpec(
        track="grid",
        prefix="GRID",
        source="beta",
        symbol="ETHUSDT",
        title="ETH Grid",
        title_th="ETH Grid Cashflow (LGB154)",
        subtitle="LGB154 ETHUSDT · Realized Cashflow / Week & Crash Stress",
        default_rank_mode="weekly_cf",
        max_dd_gate_pct=40.0,
    ),
    "xau": TrackSpec(
        track="xau",
        prefix="XAU",
        source="alpha",
        symbol="XAUUSD",
        title="XAU Directional",
        title_th="ทองคำทิศทาง (XAUUSD)",
        subtitle="Gold Directional · PAXG Proxy · Full Backtest",
        default_rank_mode="sharpe",
        max_dd_gate_pct=50.0,
    ),
    "eth": TrackSpec(
        track="eth",
        prefix="ETH",
        source="alpha",
        symbol="ETHUSDT",
        title="ETH Directional",
        title_th="คริปโตทิศทาง (ETHUSDT)",
        subtitle="ETHUSDT Directional · Binance USD-M Perp · Full Backtest",
        default_rank_mode="sharpe",
        max_dd_gate_pct=50.0,
    ),
    "nas": TrackSpec(
        track="nas",
        prefix="NAS",
        source="alpha",
        symbol="NASDAQ",
        title="NASDAQ Directional",
        title_th="หุ้นเทคทิศทาง (NASDAQ)",
        subtitle="NASDAQ Directional · QQQUSDT Perp Proxy · Full Backtest",
        default_rank_mode="sharpe",
        max_dd_gate_pct=50.0,
    ),
}

SYMBOL_TO_ALPHA_TRACK: dict[str, str] = {
    "GSR": "gsr",
    "XAUUSD": "xau",
    "ETHUSDT": "eth",
    "NASDAQ": "nas",
}

# Canonical 2-5 char family codes across all 42+ Alpha & GSR strategy families
ALPHA_FAMILY_CODES: dict[str, str] = {
    # GSR Pairs & Physics / Nuclear / Modern-Math families
    "gsr_ou_halflife": "OU",
    "gsr_nuclear_decay_cascade": "NUC",
    "gsr_quantum_potential_well": "QNT",
    "gsr_modern_math_manifold": "MATH",
    "gsr_coint_residual": "COINT",
    "gsr_zscore_reversion": "ZSC",
    "gsr_kalman_spread": "KLM",
    "gsr_ratio_trend": "TRND",
    "gsr_carry_regime_trend": "CARY",
    "gsr_regime_switch": "REG",
    "gsr_shock_overreaction": "SHK",
    "gsr_vol_spread_divergence": "VSP",
    "gsr_squeeze_breakout": "SQZ",
    "gsr_macro_percentile_grid": "PGRD",
    "gsr_cross_leg_momentum": "XMOM",
    "gsr_session_orb": "SORB",
    # Directional & Intraday Alpha families
    "symbolic_gp": "GP",
    "compositional_signal": "COMP",
    "kalman_efficiency_trend": "KLM",
    "vwap_volume_dislocation": "VWAP",
    "hurst_variance_regime": "HURST",
    "liquidity_sweep_reversal": "SWEEP",
    "asymmetric_semivariance": "ASEM",
    "kinematic_jerk_momentum": "JERK",
    "damped_oscillator_reversion": "HOOK",
    "thermo_entropy_regime": "THERM",
    "fluid_reynolds_breakout": "REYN",
    "asia_range_breakout": "ASIA",
    "prev_day_hl_intraday": "PDHL",
    "overnight_gap_intraday": "GAP",
    "intraday_orb": "ORB",
    "intraday_cvd_imbalance": "CVD",
    "session_gated_reversal": "SESS",
    "donchian_breakout": "DONC",
    "ma_cross": "MAC",
    "daily_anchored_vwap": "AVWP",
    "intraday_squeeze_breakout": "SQZ",
    "momentum_roc": "ROC",
    "impulse_efficiency": "IMP",
    "ibs_reversion": "IBS",
    "heiken_ma_cross": "HA",
    "session_time": "TIME",
    "rsi_regime": "RSIT",
    "rsi_reversion": "RSIR",
    "bollinger_reversion": "BB",
    "calendar_turn": "CAL",
    "vol_expansion_breakout": "VOLB",
}

# Canonical 2-5 char family codes across all 21 normalized Beta Grid signal families
BETA_FAMILY_CODES: dict[str, str] = {
    "rsi_trend": "RSIT",
    "ema": "EMA",
    "supertrend": "SUPT",
    "spring_hooke": "HOOK",
    "vwap_z": "VWAP",
    "rsi_reversion": "RSIR",
    "thermo_grid": "THERM",
    "kalman_er": "KLM",
    "asym_skew": "ASEM",
    "reynolds_lam": "REYN",
    "ha": "HA",
    "squeeze_pulse": "SQZ",
    "hawkes_flow": "HAWK",
    "sweep_rev": "SWEEP",
    "kinematic_brake": "JERK",
    "choppiness_grid": "CHOP",
    "hurst_vr": "HURST",
    "mtf_brake": "MTF",
    "gp": "GP",
    "amihud_abs": "AMIH",
    "pure_grid": "PURE",
}

BETA_FAMILY_LABELS: dict[str, str] = {
    "rsi_trend": "RSI Trend",
    "ema": "EMA Cross",
    "supertrend": "Supertrend",
    "spring_hooke": "Hooke Spring",
    "vwap_z": "VWAP Z-Score",
    "rsi_reversion": "RSI Reversion",
    "thermo_grid": "Thermo Entropy",
    "kalman_er": "Kalman ER",
    "asym_skew": "Semivar Skew",
    "reynolds_lam": "Reynolds Flow",
    "ha": "Heikin-Ashi",
    "squeeze_pulse": "Vol Squeeze",
    "hawkes_flow": "Hawkes Flow",
    "sweep_rev": "Liquidity Sweep",
    "kinematic_brake": "Kinematic Brake",
    "choppiness_grid": "Choppiness",
    "hurst_vr": "Hurst VR",
    "mtf_brake": "MTF Brake",
    "gp": "Symbolic GP",
    "amihud_abs": "Amihud Illiq",
    "pure_grid": "Pure Grid",
}

_BETA_TWO_TOKEN_FAMILIES: tuple[str, ...] = (
    "spring_hooke",
    "vwap_z",
    "thermo_grid",
    "kalman_er",
    "asym_skew",
    "reynolds_lam",
    "squeeze_pulse",
    "hawkes_flow",
    "sweep_rev",
    "kinematic_brake",
    "choppiness_grid",
    "hurst_vr",
    "mtf_brake",
    "amihud_abs",
)


def _now_utc_iso() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def _atomic_write_json(path: Path, payload: Any) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    text = json.dumps(payload, indent=2, ensure_ascii=False, sort_keys=False) + "\n"
    fd, tmp_name = tempfile.mkstemp(prefix=".tmp_", suffix=".json", dir=str(path.parent))
    try:
        with os.fdopen(fd, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        os.replace(tmp_name, path)
    except Exception:
        try:
            os.unlink(tmp_name)
        except OSError:
            pass
        raise


def _read_json(path: Path) -> dict[str, Any]:
    if not path.is_file():
        return {}
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except (OSError, json.JSONDecodeError):
        return {}


def validate_strategy_id(strategy_id: str) -> str:
    sid = str(strategy_id or "").strip().upper()
    if not _STRATEGY_ID_RE.fullmatch(sid):
        raise ValueError(f"Invalid canonical strategy_id: {strategy_id!r}")
    return sid


def alpha_track_for_symbol(symbol: str) -> str:
    sym = str(symbol or "").strip().upper()
    if sym in SYMBOL_TO_ALPHA_TRACK:
        return SYMBOL_TO_ALPHA_TRACK[sym]
    slug = re.sub(r"[^a-z0-9]+", "", sym.lower())
    return slug[:6] or "alpha"


def normalize_beta_family(signal_name: str, model_id: str = "") -> str:
    """Normalize a raw Beta Grid signal_name (e.g. `tf15m:supertrend_10_3`) to canonical family key."""
    raw = str(signal_name or "").strip()
    if not raw and "@" in str(model_id or ""):
        raw = str(model_id).split("@", 1)[0]
    s = raw.lower().strip()
    if s.startswith("tf") and ":" in s:
        s = s.split(":", 1)[1].strip()
    if "@" in s:
        s = s.split("@", 1)[0].strip()

    if not s or s in {"pure_grid", "always_on", "grid_only"}:
        return "pure_grid"
    if s in {"ha", "ha_1m", "baseline"} or s.startswith("ha_"):
        return "ha"
    if s.startswith("supertrend"):
        return "supertrend"
    if s.startswith("rsi_trend"):
        return "rsi_trend"
    if s.startswith("rsi_reversion"):
        return "rsi_reversion"
    if s == "ema" or s.startswith("ema_"):
        return "ema"
    if s == "gp" or s.startswith("gp_"):
        return "gp"
    for prefix in _BETA_TWO_TOKEN_FAMILIES:
        if s == prefix or s.startswith(prefix + "_"):
            return prefix
    parts = [p for p in re.split(r"[^a-z0-9]+", s) if p]
    if len(parts) >= 2:
        return f"{parts[0]}_{parts[1]}"
    return parts[0] if parts else "grid"


def family_code_for(track: str, family: str) -> str:
    """Return canonical 2-5 char uppercase family code for `<TRACK>-<FAM>-<SEQ>`."""
    t = str(track or "").strip().lower()
    fam = str(family or "").strip().lower()
    if t == "grid":
        norm = normalize_beta_family(fam)
        if norm in BETA_FAMILY_CODES:
            return BETA_FAMILY_CODES[norm]
        base = norm
    else:
        if fam in ALPHA_FAMILY_CODES:
            return ALPHA_FAMILY_CODES[fam]
        base = fam[4:] if fam.startswith("gsr_") else fam

    tokens = [tok for tok in re.split(r"[^a-z0-9]+", base) if tok]
    if not tokens:
        return "GEN"
    if len(tokens) == 1:
        code = re.sub(r"[^A-Z0-9]", "", tokens[0].upper())[:5]
    else:
        code = re.sub(r"[^A-Z0-9]", "", (tokens[0][:3] + tokens[1][:2]).upper())[:5]
    return code if len(code) >= 2 else (code + "X")[:2]


def extract_short_alias(source: str, trial_number: Any, legacy_id: str) -> str:
    """Extract canonical legacy short alias (`A-11502`, `B-529`, `B-206`, `B-927`)."""
    prefix = "B" if str(source).lower() in {"beta", "grid"} else "A"
    pattern = r"^beta_(\d+)" if prefix == "B" else r"^alpha_(\d+)"
    n = 0
    if trial_number is not None:
        try:
            n = int(trial_number)
        except (TypeError, ValueError):
            n = 0
    if n <= 0 and legacy_id:
        m = re.match(pattern, str(legacy_id).strip())
        if m:
            n = int(m.group(1))
    return f"{prefix}-{n:03d}" if n > 0 else ""


def evaluate_alpha_gate(
    metrics: dict[str, Any],
    *,
    max_dd_pct: float = 50.0,
    min_trades: int = 30,
) -> tuple[str, list[str]]:
    """Mirror AlphaModelStore.compute_ranking hard gates exactly."""
    reasons: list[str] = []
    if bool(metrics.get("liquidated")):
        reasons.append("LIQUIDATED")
    if int(metrics.get("trades", 0) or 0) < min_trades:
        reasons.append(f"TRADES_LT_{min_trades}")
    if float(metrics.get("max_drawdown_pct", 0.0) or 0.0) > max_dd_pct:
        reasons.append(f"MAX_DD_EXCEEDS_{max_dd_pct:g}PCT")
    if float(metrics.get("total_return_pct", 0.0) or 0.0) <= 0.0:
        reasons.append("RETURN_NOT_PROFITABLE")
    if float(metrics.get("sharpe_daily_ann", 0.0) or 0.0) <= 0.0:
        reasons.append("SHARPE_LE_0")
    return ("PASS" if not reasons else "FAIL"), reasons


def evaluate_beta_gate(
    metrics: dict[str, Any],
    *,
    max_dd_pct: float = 40.0,
    min_active_trading_pct: float = 70.0,
) -> tuple[str, list[str]]:
    """Mirror BetaModelStore.evaluate_hard_gates (max_dd<=40%, no liquidation, active>=70%, positive CF)."""
    reasons: list[str] = []
    if bool(metrics.get("would_liquidate")):
        reasons.append("LIQUIDATED")
    if float(metrics.get("max_drawdown_pct", 0.0) or 0.0) > max_dd_pct:
        reasons.append(f"MAX_DD_EXCEEDS_{max_dd_pct:g}PCT")
    if float(metrics.get("cashflow_net_usd", 0.0) or 0.0) <= 0.0:
        reasons.append("NON_POSITIVE_CASHFLOW")
    if min_active_trading_pct > 0.0:
        act_val = float(metrics.get("active_trading_pct", metrics.get("weekly_positive_cf_pct", 0.0)) or 0.0)
        wk_cnt = int(metrics.get("weekly_count", 0) or 0)
        closed_cnt = int(metrics.get("closed_trades_count", 0) or 0)
        if (wk_cnt > 0 or closed_cnt == 0) and act_val < min_active_trading_pct:
            reasons.append(f"ACTIVE_TRADING_BELOW_{min_active_trading_pct:g}PCT")
    return ("PASS" if not reasons else "FAIL"), reasons


def _track_prefix(track: str) -> str:
    spec = TRACK_DEFINITIONS.get(track)
    return spec.prefix if spec else track.upper()


def _format_strategy_id(prefix: str, fam_code: str, seq: int) -> str:
    return f"{prefix}-{fam_code}-{int(seq):03d}"


def _parse_seq(strategy_id: str) -> int:
    parts = str(strategy_id).split("-")
    if len(parts) >= 3 and parts[-1].isdigit():
        return int(parts[-1])
    return 0


def _collect_alpha_records(alpha_dir: Path, target_tracks: set[str]) -> dict[str, list[dict[str, Any]]]:
    by_track: dict[str, list[dict[str, Any]]] = {t: [] for t in target_tracks if t != "grid"}
    if not by_track:
        return by_track
    models_dir = alpha_dir / "models"
    if not models_dir.is_dir():
        return by_track
    cat_models = (_read_json(alpha_dir / "catalog.json").get("models") or {})

    for mdir in sorted(models_dir.iterdir()):
        if not mdir.is_dir():
            continue
        mid = mdir.name
        metrics = _read_json(mdir / "latest_metrics.json")
        if not metrics:
            continue
        spec = _read_json(mdir / "spec.json")
        cat_row = cat_models.get(mid) if isinstance(cat_models, dict) else None
        cat_row = cat_row if isinstance(cat_row, dict) else {}

        sym = str(metrics.get("symbol") or spec.get("symbol") or cat_row.get("symbol") or "XAUUSD").upper()
        track = alpha_track_for_symbol(sym)
        if track not in by_track:
            continue

        family = str(metrics.get("family") or spec.get("family") or cat_row.get("family") or "unknown").strip().lower()
        trial_num = int(metrics.get("trial_number") or spec.get("trial_number") or cat_row.get("trial_number") or 0)
        bdate = str(metrics.get("batch_date") or cat_row.get("latest_batch_date") or "").strip()
        if not _SAFE_DATE_RE.fullmatch(bdate):
            bdate = str(cat_row.get("created_batch_date") or "").strip()
        gate_status, reasons = evaluate_alpha_gate(metrics)
        by_track[track].append(
            {
                "track": track,
                "source": "alpha",
                "legacy_id": mid,
                "short_alias": extract_short_alias("alpha", trial_num, mid),
                "trial_number": trial_num,
                "symbol": sym,
                "timeframe": str(metrics.get("timeframe") or spec.get("timeframe") or "").upper(),
                "direction": str(metrics.get("direction") or spec.get("direction") or ""),
                "family": family,
                "family_code": family_code_for(track, family),
                "batch_date": bdate,
                "model_path": f"alpha_mining/models/{mid}",
                "gate_status": gate_status,
                "disqualify_reasons": reasons,
                "primary_metric": round(float(metrics.get("sharpe_daily_ann", 0.0) or 0.0), 4),
                "max_drawdown_pct": round(float(metrics.get("max_drawdown_pct", 0.0) or 0.0), 4),
                "updated_at_utc": str(metrics.get("recorded_at_utc") or cat_row.get("updated_at_utc") or ""),
            }
        )
    return by_track


def _collect_beta_records(beta_dir: Path) -> list[dict[str, Any]]:
    models_dir = beta_dir / "models"
    if not models_dir.is_dir():
        return []
    cat_models = (_read_json(beta_dir / "catalog.json").get("models") or {})
    out: list[dict[str, Any]] = []

    for mdir in sorted(models_dir.iterdir()):
        if not mdir.is_dir():
            continue
        mid = mdir.name
        metrics = _read_json(mdir / "latest_metrics.json")
        if not metrics:
            continue
        spec = _read_json(mdir / "spec.json")
        cat_row = cat_models.get(mid) if isinstance(cat_models, dict) else None
        cat_row = cat_row if isinstance(cat_row, dict) else {}

        sig = str(metrics.get("signal_name") or spec.get("signal_name") or cat_row.get("signal_name") or "")
        sig_spec = str(spec.get("signal_spec") or metrics.get("signal_spec") or cat_row.get("signal_spec") or sig)
        family = normalize_beta_family(sig or sig_spec, mid)
        trial_num = int(metrics.get("trial_number") or spec.get("trial_number") or cat_row.get("trial_number") or 0)
        tf = (sig.split(":", 1)[0][2:].upper() if sig.lower().startswith("tf") and ":" in sig else "1M")
        bdate = str(metrics.get("batch_date") or cat_row.get("latest_batch_date") or "").strip()
        if not _SAFE_DATE_RE.fullmatch(bdate):
            bdate = str(cat_row.get("created_batch_date") or "").strip()
        gate_status, reasons = evaluate_beta_gate(metrics)
        out.append(
            {
                "track": "grid",
                "source": "beta",
                "legacy_id": mid,
                "short_alias": extract_short_alias("beta", trial_num, mid),
                "trial_number": trial_num,
                "symbol": str(metrics.get("symbol") or "ETHUSDT").upper(),
                "timeframe": tf,
                "direction": "grid_long",
                "family": family,
                "family_code": family_code_for("grid", family),
                "batch_date": bdate,
                "model_path": f"beta_mining/models/{mid}",
                "gate_status": gate_status,
                "disqualify_reasons": reasons,
                "primary_metric": round(float(metrics.get("avg_weekly_cf_usd", 0.0) or 0.0), 4),
                "max_drawdown_pct": round(float(metrics.get("max_drawdown_pct", 0.0) or 0.0), 4),
                "updated_at_utc": str(metrics.get("recorded_at_utc") or cat_row.get("updated_at_utc") or ""),
            }
        )
    return out


def _assign_track_ids(
    track: str,
    records: list[dict[str, Any]],
    existing_catalog: dict[str, Any],
    existing_counters: dict[str, Any],
) -> tuple[dict[str, Any], dict[str, Any], int]:
    """Deterministically assign immutable `<TRACK>-<FAM>-<SEQ>` IDs for one track."""
    prefix = _track_prefix(track)
    existing_models = existing_catalog.get("models") if isinstance(existing_catalog.get("models"), dict) else {}
    counters: dict[str, int] = {
        str(k): int(v)
        for k, v in (existing_counters.get("families") or {}).items()
        if str(k) and isinstance(v, (int, float))
    }

    # Preserve existing legacy_id -> strategy_id immutably
    legacy_to_existing: dict[str, dict[str, Any]] = {}
    used_ids: set[str] = set()
    for sid, row in existing_models.items():
        if not isinstance(row, dict):
            continue
        lid = str(row.get("legacy_id") or "")
        if lid:
            legacy_to_existing[lid] = row
        used_ids.add(str(sid))
        fcode = str(row.get("family_code") or "")
        seq_val = int(row.get("seq") or _parse_seq(sid))
        if fcode and seq_val > counters.get(fcode, 0):
            counters[fcode] = seq_val

    # Sort deterministically by chronological trial_number, then legacy_id
    ordered = sorted(records, key=lambda r: (int(r.get("trial_number") or 0), str(r.get("legacy_id") or "")))
    new_models: dict[str, dict[str, Any]] = {}
    newly_minted = 0

    for rec in ordered:
        lid = str(rec["legacy_id"])
        prev = legacy_to_existing.get(lid)
        if prev and prev.get("strategy_id"):
            sid = str(prev["strategy_id"])
            fcode = str(prev.get("family_code") or rec["family_code"])
            seq_val = int(prev.get("seq") or _parse_seq(sid))
        else:
            fcode = str(rec["family_code"])
            seq_val = counters.get(fcode, 0) + 1
            sid = _format_strategy_id(prefix, fcode, seq_val)
            while sid in used_ids:
                seq_val += 1
                sid = _format_strategy_id(prefix, fcode, seq_val)
            counters[fcode] = seq_val
            used_ids.add(sid)
            newly_minted += 1

        new_models[sid] = {
            "strategy_id": sid,
            "track": track,
            "source": rec["source"],
            "family": rec["family"],
            "family_code": fcode,
            "seq": seq_val,
            "legacy_id": lid,
            "short_alias": rec["short_alias"],
            "trial_number": rec["trial_number"],
            "symbol": rec["symbol"],
            "timeframe": rec["timeframe"],
            "direction": rec["direction"],
            "batch_date": rec["batch_date"],
            "model_path": rec["model_path"],
            "gate_status": rec["gate_status"],
            "disqualify_reasons": list(rec["disqualify_reasons"]),
            "primary_metric": rec["primary_metric"],
            "max_drawdown_pct": rec["max_drawdown_pct"],
            "updated_at_utc": rec["updated_at_utc"],
        }

    # Sort catalog deterministically by (family_code, seq)
    sorted_models = dict(
        sorted(new_models.items(), key=lambda kv: (str(kv[1]["family_code"]), int(kv[1]["seq"]), kv[0]))
    )
    pass_count = sum(1 for r in sorted_models.values() if r["gate_status"] == "PASS")
    fail_count = len(sorted_models) - pass_count
    ts = _now_utc_iso()

    cat_payload = {
        "schema_version": SCHEMA_VERSION,
        "track": track,
        "prefix": prefix,
        "updated_at_utc": ts,
        "total_models": len(sorted_models),
        "passed_models": pass_count,
        "failed_models": fail_count,
        "family_count": len({r["family_code"] for r in sorted_models.values()}),
        "models": sorted_models,
    }
    ctr_payload = {
        "schema_version": SCHEMA_VERSION,
        "track": track,
        "prefix": prefix,
        "updated_at_utc": ts,
        "families": dict(sorted(counters.items())),
    }
    return cat_payload, ctr_payload, newly_minted


def build_aliases_payload(registry_dir: Path) -> dict[str, Any]:
    """Assemble global bidirectional `aliases.json` from all per-track sharded catalogs."""
    by_legacy: dict[str, str] = {}
    by_short: dict[str, str] = {}
    by_strategy: dict[str, dict[str, str]] = {}

    tracks_root = registry_dir / "tracks"
    if tracks_root.is_dir():
        for track in TRACK_ORDER:
            cat_path = tracks_root / track / "catalog.json"
            if not cat_path.is_file():
                continue
            doc = _read_json(cat_path)
            models = doc.get("models") if isinstance(doc.get("models"), dict) else {}
            for sid, row in models.items():
                if not isinstance(row, dict):
                    continue
                lid = str(row.get("legacy_id") or "")
                short = str(row.get("short_alias") or "")
                if lid:
                    by_legacy[lid] = sid
                if short:
                    by_short[short] = sid
                by_strategy[sid] = {
                    "legacy_id": lid,
                    "short_alias": short,
                    "track": str(row.get("track") or track),
                    "family": str(row.get("family") or ""),
                    "gate_status": str(row.get("gate_status") or "PASS"),
                }

    return {
        "schema_version": SCHEMA_VERSION,
        "updated_at_utc": _now_utc_iso(),
        "total_models": len(by_strategy),
        "by_legacy_id": dict(sorted(by_legacy.items())),
        "by_short_alias": dict(sorted(by_short.items())),
        "by_strategy_id": dict(sorted(by_strategy.items())),
    }


def sync_strategy_registry(
    *,
    alpha_dir: Path,
    beta_dir: Path,
    registry_dir: Path,
    tracks: Sequence[str] | None = None,
    write_aliases: bool = False,
) -> dict[str, Any]:
    """Sync canonical `<TRACK>-<FAM>-<SEQ>` shards for the selected tracks (conflict-free)."""
    target_tracks = [t.strip().lower() for t in (tracks or TRACK_ORDER) if t.strip()]
    for t in target_tracks:
        if t not in TRACK_DEFINITIONS:
            raise ValueError(f"Unknown research track: {t!r} (expected one of {TRACK_ORDER})")
    target_set = set(target_tracks)

    alpha_by_track = _collect_alpha_records(alpha_dir, target_set)
    beta_records = _collect_beta_records(beta_dir) if "grid" in target_set else []

    summary: dict[str, Any] = {
        "schema_version": SCHEMA_VERSION,
        "registry_dir": str(registry_dir),
        "tracks": {},
        "total_models": 0,
        "newly_minted": 0,
    }

    for track in target_tracks:
        records = beta_records if track == "grid" else alpha_by_track.get(track, [])
        tdir = registry_dir / "tracks" / track
        existing_cat = _read_json(tdir / "catalog.json")
        existing_ctr = _read_json(tdir / "counters.json")
        cat_payload, ctr_payload, minted = _assign_track_ids(track, records, existing_cat, existing_ctr)
        _atomic_write_json(tdir / "catalog.json", cat_payload)
        _atomic_write_json(tdir / "counters.json", ctr_payload)
        summary["tracks"][track] = {
            "total": cat_payload["total_models"],
            "passed": cat_payload["passed_models"],
            "failed": cat_payload["failed_models"],
            "families": cat_payload["family_count"],
            "newly_minted": minted,
        }
        summary["total_models"] += cat_payload["total_models"]
        summary["newly_minted"] += minted

    if write_aliases:
        aliases_payload = build_aliases_payload(registry_dir)
        _atomic_write_json(registry_dir / "aliases.json", aliases_payload)
        summary["aliases_total"] = aliases_payload["total_models"]

    return summary


def load_or_build_registry_map(
    *,
    alpha_dir: Path,
    beta_dir: Path,
    registry_dir: Path | None = None,
) -> dict[str, dict[str, Any]]:
    """Return `legacy_id -> registry_entry` for all Alpha & Beta models without mutating disk.

    Reads persisted shards from `registry_dir/tracks/<track>/catalog.json` when present and
    deterministically mints ephemeral IDs in-memory for any newly added or un-synced models
    (for example in isolated unit tests with temp stores).
    """
    existing_by_track: dict[str, dict[str, Any]] = {}
    counters_by_track: dict[str, dict[str, Any]] = {}
    if registry_dir is not None and (registry_dir / "tracks").is_dir():
        for track in TRACK_ORDER:
            tdir = registry_dir / "tracks" / track
            existing_by_track[track] = _read_json(tdir / "catalog.json")
            counters_by_track[track] = _read_json(tdir / "counters.json")

    alpha_by_track = _collect_alpha_records(alpha_dir, set(TRACK_ORDER) - {"grid"})
    beta_records = _collect_beta_records(beta_dir)

    by_legacy: dict[str, dict[str, Any]] = {}
    for track in TRACK_ORDER:
        records = beta_records if track == "grid" else alpha_by_track.get(track, [])
        cat_payload, _, _ = _assign_track_ids(
            track,
            records,
            existing_by_track.get(track, {}),
            counters_by_track.get(track, {}),
        )
        for row in cat_payload["models"].values():
            by_legacy[str(row["legacy_id"])] = row
    return by_legacy


def resolve_strategy_alias(query: str, registry_dir: Path) -> dict[str, Any] | None:
    """Resolve a canonical strategy_id (`GSR-OU-042`), short alias (`A-11502`, `B-529`), or legacy_id.

    Always derives the live lookup table from `registry/tracks/*/catalog.json` (single source of truth)
    so newly minted strategies in isolated track shards are immediately resolvable with zero staleness.
    """
    q = str(query or "").strip()
    if not q:
        return None
    aliases = build_aliases_payload(registry_dir)

    q_up = q.upper()
    sid = ""
    if q_up in (aliases.get("by_strategy_id") or {}):
        sid = q_up
    elif q_up in (aliases.get("by_short_alias") or {}):
        sid = str(aliases["by_short_alias"][q_up])
    elif q in (aliases.get("by_legacy_id") or {}):
        sid = str(aliases["by_legacy_id"][q])
    else:
        # Also allow bare numbers like B529 -> B-529
        m = re.fullmatch(r"([AB])-?(\d+)", q_up)
        if m:
            norm_short = f"{m.group(1)}-{int(m.group(2)):03d}"
            sid = str((aliases.get("by_short_alias") or {}).get(norm_short, ""))

    if not sid:
        return None
    meta = (aliases.get("by_strategy_id") or {}).get(sid)
    if not isinstance(meta, dict):
        return None
    track = str(meta.get("track") or "")
    cat = _read_json(registry_dir / "tracks" / track / "catalog.json")
    entry = (cat.get("models") or {}).get(sid)
    return dict(entry) if isinstance(entry, dict) else {"strategy_id": sid, **meta}


__all__ = [
    "ALPHA_FAMILY_CODES",
    "BETA_FAMILY_CODES",
    "BETA_FAMILY_LABELS",
    "SCHEMA_VERSION",
    "SYMBOL_TO_ALPHA_TRACK",
    "TRACK_DEFINITIONS",
    "TRACK_ORDER",
    "TrackSpec",
    "alpha_track_for_symbol",
    "build_aliases_payload",
    "evaluate_alpha_gate",
    "evaluate_beta_gate",
    "extract_short_alias",
    "family_code_for",
    "load_or_build_registry_map",
    "normalize_beta_family",
    "resolve_strategy_alias",
    "sync_strategy_registry",
    "validate_strategy_id",
]

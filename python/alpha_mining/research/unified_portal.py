"""Unified Research Platform v2 — Single Dashboard App & Sharded Static JSON Builder.

Replaces 6 redundant HTML pages (`index.html`, `library.html` ~60 MB, and 63 historical
`daily/*/dashboard.html` files ~562 MB) with ONE zero-CDN modular application:
  - `index.html` (~4 KB shell) + `assets/unified_app.css` + `assets/unified_app.js`
  - `data/overview.json` (5-track matrix + family stats + instant global alias index)
  - `data/tracks/<track>.json` (lazy-loaded compact catalog per track: gsr, grid, xau, eth, nas)
  - `data/series/<STRATEGY_ID>.json` (lazy-loaded full series + spec JSON per model, ~3-5 KB)
  - Lightweight zero-CDN redirect stubs at `library.html`, `alpha/index.html`, `beta/index.html`,
    and `*/daily/<date>/dashboard.html` so existing bookmarks land inside the Unified App.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import stat
import tempfile
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from .alpha_store import deflated_sharpe_approx, expected_max_sharpe
from .model_library import (
    _alpha_series_pack,
    _beta_series_pack,
    _describe_alpha_conditions,
    _describe_alpha_details,
    _describe_beta_conditions,
    _describe_beta_details,
)
from .portal_hub import _FAMILY_LABELS, humanize_alpha_model, humanize_beta_model
from .stability import stability_from_alpha_series, stability_from_beta_series
from .strategy_registry import (
    BETA_FAMILY_LABELS,
    SCHEMA_VERSION,
    TRACK_DEFINITIONS,
    TRACK_ORDER,
    load_or_build_registry_map,
    validate_strategy_id,
)

_SAFE_DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
_ASSETS_DIR = Path(__file__).resolve().parent / "assets"

_ALPHA_SERIES_FIELDS = ("start_date", "strategy_bp", "underlying_bp", "oos_start_index")
_BETA_SERIES_FIELDS = (
    "dates",
    "eth_return",
    "equity",
    "cf",
    "dd",
    "inventory",
    "capital",
    "weeks",
    "weekly",
    "daily_returns",
    "eth_daily_returns",
)


def _now_utc_iso() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def _read_json(path: Path) -> dict[str, Any]:
    if not path.is_file():
        return {}
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except (OSError, json.JSONDecodeError):
        return {}


def _linked(path: Path) -> bool:
    if not path.exists() and not path.is_symlink():
        return False
    info = path.lstat()
    attrs = getattr(info, "st_file_attributes", 0)
    return stat.S_ISLNK(info.st_mode) or bool(attrs and attrs & stat.FILE_ATTRIBUTE_REPARSE_POINT)


def _write_json_compact(path: Path, payload: Any) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    text = json.dumps(payload, separators=(",", ":"), ensure_ascii=False, allow_nan=False)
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


def _write_text_atomic(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(prefix=".tmp_", suffix=".tmp", dir=str(path.parent))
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


def _downsample(vals: list[float], max_pts: int = 36) -> list[float]:
    n = len(vals)
    if n <= max_pts:
        return [round(float(v), 2) for v in vals]
    step = (n - 1) / (max_pts - 1)
    return [round(float(vals[min(n - 1, round(i * step))]), 2) for i in range(max_pts)]


def _safe_float(val: Any, default: float = 0.0, ndigits: int = 4) -> float:
    try:
        f = float(val)
        if f != f or f in (float("inf"), float("-inf")):
            return default
        return round(f, ndigits)
    except (TypeError, ValueError):
        return default


def _opt_float(val: Any, ndigits: int = 4) -> float | None:
    if val is None:
        return None
    try:
        f = float(val)
        if f != f or f in (float("inf"), float("-inf")):
            return None
        return round(f, ndigits)
    except (TypeError, ValueError):
        return None


def _family_label(track: str, family: str) -> str:
    if track == "grid":
        return BETA_FAMILY_LABELS.get(family, family.replace("_", " ").title())
    return _FAMILY_LABELS.get(family, family.replace("_", " ").title())


def _render_index_shell_html() -> str:
    return """<!DOCTYPE html>
<html lang="th">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>WRITE TIME · Unified Research Lab v2</title>
  <link rel="icon" type="image/png" href="./writetime_logo.png">
  <link rel="stylesheet" href="./assets/unified_app.css?_r=2026123103">
</head>
<body>
  <header class="topbar" id="topbar">
    <div class="topbar-inner">
      <div class="brand" id="brandHome" title="กลับหน้า Overview">
        <img src="./writetime_logo.png" alt="WRITE TIME" onerror="this.style.display='none'">
        <div>
          <div class="brand-title">WRITE TIME <span class="topbar-brand-extra">· Research Lab v2</span></div>
          <div class="brand-sub" id="brandMeta">Unified Single Dashboard</div>
        </div>
      </div>
      <nav class="nav-pills" id="navPills" aria-label="Research Tracks"></nav>
      <div class="topbar-tools">
        <div class="global-search-wrap">
          <span class="search-ico" aria-hidden="true">&#128269;</span>
          <input id="globalSearch" class="global-search" type="search" autocomplete="off"
                 placeholder="ค้นหา ID / Alias (GSR-NUC-007, A-11502, B-529)..." aria-label="Global Model Search">
          <div id="globalSearchDrop" class="search-drop" role="listbox"></div>
        </div>
        <button id="themeToggle" class="icon-btn" type="button" title="สลับธีม Dark / Light">Light</button>
      </div>
    </div>
  </header>

  <main class="wrap" id="appRoot">
    <div class="empty-state">กำลังโหลดข้อมูล Unified Research Lab v2...</div>
  </main>

  <div class="drawer-backdrop" id="drawerBackdrop" aria-hidden="true">
    <aside class="drawer" id="drawerPanel" role="dialog" aria-modal="true" aria-label="Model Tearsheet"></aside>
  </div>

  <div class="col-picker-pop" id="colPickerPop" role="dialog" aria-label="เลือกคอลัมน์แสดงผล" hidden></div>
  <div class="chart-tooltip" id="chartTooltip" role="tooltip" hidden></div>
  <div class="toast" id="toastBox" role="status" aria-live="polite"></div>

  <script src="./assets/unified_app.js?_r=2026123103"></script>
</body>
</html>
"""


def _render_redirect_stub(
    target_rel: str, title: str, *, map_sym_hash: bool = False, library_route: bool = False
) -> str:
    if map_sym_hash:
        script = (
            "(function(){var h=location.hash||'';"
            "var m=h.match(/sym=([A-Z0-9]+)/i);"
            "var map={GSR:'gsr',XAUUSD:'xau',ETHUSDT:'eth',NASDAQ:'nas'};"
            "var t=m&&map[m[1].toUpperCase()]?map[m[1].toUpperCase()]:'gsr';"
            f"location.replace('{target_rel}#track='+t);"
            "})();"
        )
    elif library_route:
        script = (
            "(function(){var h=location.hash||'';"
            "if(/^#compare/i.test(h)){"
            "var rest=h.slice(8);"
            "var q='';"
            "if(rest.charAt(0)==='='&&rest.length>1){q='&compare='+rest.slice(1);}"
            "else if(rest.charAt(0)==='?'&&rest.length>1){q='&'+rest.slice(1);}"
            "else if(rest.charAt(0)==='&'&&rest.length>1){q=rest;}"
            "location.replace('./index.html#view=compare'+q);"
            "}else if(h&&(h.indexOf('view=')>=0||h.indexOf('track=')>=0||h.indexOf('model=')>=0)){"
            "location.replace('./index.html'+h);"
            "}else{"
            f"location.replace('{target_rel}');"
            "}})();"
        )
    else:
        script = (
            "(function(){var h=location.hash||'';"
            f"var base='{target_rel}';"
            "if(!h||base.indexOf('#')>=0){location.replace(base);}else{location.replace(base+h);}"
            "})();"
        )
    return (
        f'<!DOCTYPE html><html lang="th"><head><meta charset="UTF-8">'
        f'<link rel="icon" href="data:,">'
        f"<title>{title}</title>"
        f"<script>{script}</script>"
        f'<meta http-equiv="refresh" content="0;url={target_rel}">'
        f'</head><body style="background:#070b12;color:#edf3fc;font-family:sans-serif;padding:24px">'
        f'<p>Redirecting to <a style="color:#38bdf8" href="{target_rel}">{title}</a>...</p>'
        f"</body></html>\n"
    )


def _export_series_file(
    series_dir: Path,
    strategy_id: str,
    model_dir: Path,
    source: str,
    series: dict[str, Any],
    spec: dict[str, Any],
    conditions: list[str],
    details: dict[str, str],
    hypothesis: str,
    reuse_cmd: str,
) -> bool:
    sid = validate_strategy_id(strategy_id)
    if _linked(model_dir) or _linked(model_dir.parent):
        raise ValueError(f"Refusing symlink/reparse model source: {model_dir}")
    series_file = model_dir / "latest_series.json"
    if series_file.exists() and _linked(series_file):
        raise ValueError(f"Refusing symlink/reparse series source: {series_file}")

    fields = _ALPHA_SERIES_FIELDS if source == "alpha" else _BETA_SERIES_FIELDS
    payload: dict[str, Any] = {
        "strategy_id": sid,
        "source": source,
        "conditions": conditions,
        "hypothesis": hypothesis,
        "entry_rule": details.get("entry_rule", ""),
        "exit_rule": details.get("exit_rule", ""),
        "size_rule": details.get("size_rule", ""),
        "signal_formula": details.get("signal_formula", ""),
        "reuse_cmd": reuse_cmd,
        "spec": spec,
    }
    for k in fields:
        if k in series:
            payload[k] = series[k]

    out_path = series_dir / f"{sid}.json"
    _write_json_compact(out_path, payload)
    return True


def _pick_track_leader(track: str, rows: list[dict[str, Any]]) -> dict[str, Any] | None:
    passed = [r for r in rows if r["gate_status"] == "PASS"]
    pool = passed or rows
    if not pool:
        return None
    if track == "grid":
        return max(
            pool,
            key=lambda r: (
                float(r.get("avg_weekly_cf_usd") or 0.0),
                float(r.get("cashflow_net_usd") or 0.0),
                -float(r.get("max_drawdown_pct") or 999.0),
            ),
        )
    return max(
        pool,
        key=lambda r: (
            float(r.get("sharpe") or -999.0),
            float(r.get("pnl_to_dd") or 0.0),
            -float(r.get("max_drawdown_pct") or 999.0),
        ),
    )


def build_unified_portal(
    *,
    alpha_dir: Path,
    beta_dir: Path,
    out_dir: Path,
    registry_dir: Path | None = None,
    write_series: bool = True,
) -> dict[str, Any]:
    """Build the complete zero-CDN Unified Research Platform v2 site into `out_dir`."""
    out_dir.mkdir(parents=True, exist_ok=True)
    assets_out = out_dir / "assets"
    data_out = out_dir / "data"
    tracks_out = data_out / "tracks"
    series_out = data_out / "series"
    assets_out.mkdir(parents=True, exist_ok=True)
    tracks_out.mkdir(parents=True, exist_ok=True)
    if write_series:
        series_out.mkdir(parents=True, exist_ok=True)

    # 1. Copy static shell assets (CSS, JS, logo)
    for asset_name in ("unified_app.css", "unified_app.js"):
        src = _ASSETS_DIR / asset_name
        if not src.is_file():
            raise FileNotFoundError(f"Missing unified portal asset: {src}")
        shutil.copyfile(src, assets_out / asset_name)
    logo_src = _ASSETS_DIR / "writetime_logo.png"
    if logo_src.is_file():
        shutil.copyfile(logo_src, out_dir / "writetime_logo.png")

    _write_text_atomic(out_dir / "index.html", _render_index_shell_html())

    # 2. Load canonical registry map (persisted shards or deterministic in-memory fallback)
    reg_map = load_or_build_registry_map(
        alpha_dir=alpha_dir,
        beta_dir=beta_dir,
        registry_dir=registry_dir,
    )

    alpha_idx = _read_json(alpha_dir / "daily" / "index.json")
    beta_idx = _read_json(beta_dir / "daily" / "index.json")
    alpha_latest = str(alpha_idx.get("latest_date", "")).strip()
    beta_latest = str(beta_idx.get("latest_date", "")).strip()

    track_models: dict[str, list[dict[str, Any]]] = {t: [] for t in TRACK_ORDER}
    global_search_index: list[list[Any]] = []  # Compact tuples: [sid, alias, track, fam_code, tf, gate, primary, legacy_id]
    series_exported = 0

    # 3. Scan Alpha models (GSR, XAU, ETH, NAS)
    alpha_models_dir = alpha_dir / "models"
    if alpha_models_dir.is_dir():
        for mdir in sorted(alpha_models_dir.iterdir()):
            if not mdir.is_dir():
                continue
            mid = mdir.name
            reg = reg_map.get(mid)
            if not reg:
                continue
            metrics = _read_json(mdir / "latest_metrics.json")
            if not metrics:
                continue
            spec = _read_json(mdir / "spec.json")
            series = _read_json(mdir / "latest_series.json")
            stab = stability_from_alpha_series(series)
            spack = _alpha_series_pack(series)

            track = str(reg["track"])
            sid = str(reg["strategy_id"])
            short_alias = str(reg["short_alias"])
            fam = str(reg["family"])
            fcode = str(reg["family_code"])
            bdate = str(reg.get("batch_date") or metrics.get("batch_date") or "").strip()
            safe_bdate = bdate if _SAFE_DATE_RE.fullmatch(bdate) else alpha_latest
            sym = str(metrics.get("symbol") or spec.get("symbol") or reg.get("symbol") or "").upper()
            tf = str(metrics.get("timeframe") or spec.get("timeframe") or "").upper()
            direction = str(metrics.get("direction") or spec.get("direction") or "")

            row_for_title = dict(metrics)
            if "params" not in row_for_title and isinstance(spec.get("params"), dict):
                row_for_title["params"] = spec["params"]
            details = _describe_alpha_details(spec, metrics)
            conditions = _describe_alpha_conditions(spec, metrics)
            params = spec.get("params") if isinstance(spec.get("params"), dict) else {}

            has_series = False
            hyp_txt = str(spec.get("hypothesis") or metrics.get("hypothesis") or "")
            cmd_txt = f"python3 scripts/alpha_mining.py show {mid}"
            if write_series and series.get("start_date") and series.get("strategy_bp"):
                has_series = _export_series_file(
                    series_out, sid, mdir, "alpha", series, spec, conditions, details, hyp_txt, cmd_txt
                )
                if has_series:
                    series_exported += 1

            sharpe_v = _safe_float(metrics.get("sharpe_daily_ann"), 0.0, 3)
            dd_v = _safe_float(metrics.get("max_drawdown_pct"), 0.0, 2)
            ret_v = _safe_float(metrics.get("total_return_pct"), 0.0, 2)
            bh_v = _safe_float(metrics.get("buy_hold_return_pct"), 0.0, 2)
            exc_raw = metrics.get("excess_vs_buy_hold_pct")
            psr_raw = _opt_float(metrics.get("psr_vs_zero"), 4)
            item: dict[str, Any] = {
                "id": sid,
                "alias": short_alias,
                "legacy_id": mid,
                "track": track,
                "source": "alpha",
                "title": humanize_alpha_model(row_for_title),
                "symbol": sym,
                "tf": tf,
                "dir": direction,
                "family": fam,
                "family_code": fcode,
                "family_label": _family_label(track, fam),
                "batch_date": safe_bdate,
                "round_no": int(metrics.get("round_no") or 0),
                "trial_number": int(reg.get("trial_number") or 0),
                "gate_status": str(reg["gate_status"]),
                "disqualify_reasons": list(reg.get("disqualify_reasons") or []),
                "liquidated": bool(metrics.get("liquidated", False)),
                "sharpe": sharpe_v,
                "_daily_sharpe_raw": _safe_float(metrics.get("daily_sharpe_raw"), 0.0, 6),
                "psr_pct": round(psr_raw * 100.0, 1) if psr_raw is not None else None,
                "sortino": _safe_float(metrics.get("sortino_daily_ann"), 0.0, 2),
                "calmar": _safe_float(metrics.get("calmar_ratio"), 0.0, 2),
                "return_pct": ret_v,
                "cagr_pct": _safe_float(metrics.get("cagr_pct"), 0.0, 2),
                "buy_hold_pct": bh_v,
                "excess_pct": _safe_float(exc_raw, round(ret_v - bh_v, 2), 2),
                "ending_equity_usd": _opt_float(metrics.get("ending_equity_usd"), 2),
                "max_drawdown_pct": dd_v,
                "ann_vol_pct": _safe_float(stab.get("ann_vol_pct"), 0.0, 2),
                "ulcer_index_pct": _safe_float(stab.get("ulcer_index_pct"), 0.0, 2),
                "equity_r2": _safe_float(stab.get("equity_r2"), 0.0, 3),
                "trades": int(metrics.get("trades") or 0),
                "long_trades": int(metrics.get("long_trades") or 0),
                "short_trades": int(metrics.get("short_trades") or 0),
                "win_rate_pct": _safe_float(metrics.get("win_rate_pct"), 0.0, 1),
                "profit_factor": _safe_float(metrics.get("profit_factor"), 0.0, 2),
                "exposure_pct": _safe_float(metrics.get("exposure_pct"), 0.0, 1),
                "beta": _safe_float(metrics.get("beta_to_underlying"), 0.0, 2),
                "corr": _safe_float(metrics.get("corr_to_underlying"), 0.0, 2),
                "avg_trade_pct": _safe_float(metrics.get("avg_trade_pct"), 0.0, 3),
                "avg_hold_bars": _safe_float(metrics.get("avg_hold_bars"), 0.0, 1),
                "sl_pct": _opt_float(metrics.get("sl_pct", params.get("sl_pct")), 2),
                "tp_pct": _opt_float(metrics.get("tp_pct", params.get("tp_pct")), 2),
                "time_stop_bars": int(metrics.get("time_stop_bars") or params.get("time_stop_bars") or 0),
                "cost_bps": _opt_float(metrics.get("cost_bps_per_side"), 2),
                "window_start": str(metrics.get("window_start_utc") or "")[:10],
                "window_end": str(metrics.get("window_end_utc") or "")[:10],
                "days_covered": _safe_float(metrics.get("days_covered"), 0.0, 1),
                "reuse_cmd": cmd_txt,
                "spark": _downsample(spack.get("spark") or [], 24),
                "has_series": has_series,
            }
            if track == "gsr":
                item.update(
                    {
                        "hedge_mode": str(params.get("hedge_mode") or metrics.get("hedge_mode") or ""),
                        "size_mode": str(params.get("size_mode") or metrics.get("size_mode") or ""),
                        "split_mode": str(params.get("split_mode") or metrics.get("split_mode") or ""),
                        "corr_freeze_floor": _opt_float(
                            params.get("corr_freeze_floor", metrics.get("corr_freeze_floor")), 2
                        ),
                        "accounting_mode": str(metrics.get("accounting_mode") or ""),
                        "full_cash_1x": bool(metrics.get("full_cash_1x", False)),
                        "initial_capital": _safe_float(metrics.get("initial_capital"), 8000.0, 2),
                        "safe_cash_100x_usd": _opt_float(metrics.get("safe_cash_100x_usd"), 0),
                        "peak_margin_100x_usd": _opt_float(metrics.get("peak_margin_100x_usd"), 0),
                        "net_pnl_usd": _opt_float(metrics.get("net_pnl_usd"), 2),
                        "max_dd_usd": _opt_float(metrics.get("max_dd_usd"), 2),
                        "pnl_to_dd": _opt_float(metrics.get("pnl_to_dd_ratio"), 2),
                        "peak_oz_xau": _opt_float(metrics.get("peak_oz_xau"), 2),
                        "peak_oz_xag": _opt_float(metrics.get("peak_oz_xag"), 1),
                        "avg_oz_xau": _opt_float(metrics.get("avg_oz_xau"), 3),
                        "avg_oz_xag": _opt_float(metrics.get("avg_oz_xag"), 2),
                        "max_oz_xau": _opt_float(metrics.get("max_oz_xau"), 2),
                        "max_oz_xag": _opt_float(metrics.get("max_oz_xag"), 1),
                        "avg_w_xau": _opt_float(metrics.get("avg_w_xau"), 1),
                        "avg_w_xag": _opt_float(metrics.get("avg_w_xag"), 1),
                        "peak_notional_usd": _opt_float(metrics.get("peak_notional_usd"), 0),
                        "peak_entry_leverage": _opt_float(metrics.get("peak_entry_leverage"), 2),
                        "avg_gross_scale": _opt_float(metrics.get("avg_gross_scale"), 2),
                        "beta_xau": _opt_float(metrics.get("beta_to_xau"), 3),
                        "beta_xag": _opt_float(metrics.get("beta_to_xag"), 3),
                        "corr_xau": _opt_float(metrics.get("corr_to_xau"), 3),
                        "corr_xag": _opt_float(metrics.get("corr_to_xag"), 3),
                        "avg_hold_hours": _opt_float(metrics.get("avg_hold_hours"), 1),
                        "overnight_trades": int(metrics.get("overnight_trades") or 0),
                        "avg_rt_spread_bps": _opt_float(metrics.get("avg_rt_spread_bps"), 2),
                        "total_spread_usd": _opt_float(metrics.get("total_spread_usd"), 2),
                        "total_swap_usd": _opt_float(metrics.get("total_swap_usd"), 2),
                        "total_spread_pct": _opt_float(metrics.get("total_spread_cost_pct"), 2),
                        "total_swap_pct": _opt_float(metrics.get("total_swap_pnl_pct"), 2),
                        "worst_trade_usd": _opt_float(metrics.get("worst_trade_usd"), 2),
                        "cash_scaled_entries": int(metrics.get("cash_scaled_entries") or 0),
                    }
                )
            track_models[track].append(item)
            global_search_index.append(
                [sid, short_alias, track, fcode, tf, 1 if reg["gate_status"] == "PASS" else 0, sharpe_v]
            )

    # 4. Scan Beta Grid models (GRID)
    beta_models_dir = beta_dir / "models"
    if beta_models_dir.is_dir():
        for mdir in sorted(beta_models_dir.iterdir()):
            if not mdir.is_dir():
                continue
            mid = mdir.name
            reg = reg_map.get(mid)
            if not reg:
                continue
            metrics = _read_json(mdir / "latest_metrics.json")
            if not metrics:
                continue
            spec = _read_json(mdir / "spec.json")
            series = _read_json(mdir / "latest_series.json")
            stab = stability_from_beta_series(series)
            spack = _beta_series_pack(series)

            sid = str(reg["strategy_id"])
            short_alias = str(reg["short_alias"])
            fam = str(reg["family"])
            fcode = str(reg["family_code"])
            bdate = str(reg.get("batch_date") or metrics.get("batch_date") or "").strip()
            safe_bdate = bdate if _SAFE_DATE_RE.fullmatch(bdate) else beta_latest
            sig = str(metrics.get("signal_name") or spec.get("signal_spec") or "")
            tf = str(reg.get("timeframe") or "1M")
            beta_row = {**spec, **metrics, "model_id": mid, "signal_name": sig}
            details = _describe_beta_details(spec, metrics)
            conditions = _describe_beta_conditions(spec, metrics)
            crash = metrics.get("crash_stress") if isinstance(metrics.get("crash_stress"), dict) else {}

            has_series = False
            hyp_txt = str(spec.get("hypothesis") or metrics.get("hypothesis") or "")
            cmd_txt = f"python3 scripts/beta_mining.py show {mid}"
            if write_series and series.get("dates") and series.get("equity"):
                has_series = _export_series_file(
                    series_out, sid, mdir, "beta", series, spec, conditions, details, hyp_txt, cmd_txt
                )
                if has_series:
                    series_exported += 1

            wk_cf = _safe_float(metrics.get("avg_weekly_cf_usd"), 0.0, 2)
            cf_usd = _safe_float(metrics.get("cashflow_net_usd"), 0.0, 2)
            dd_v = _safe_float(metrics.get("max_drawdown_pct"), 0.0, 2)
            item = {
                "id": sid,
                "alias": short_alias,
                "legacy_id": mid,
                "track": "grid",
                "source": "beta",
                "title": humanize_beta_model(beta_row),
                "symbol": str(metrics.get("symbol") or "ETHUSDT").upper(),
                "tf": tf,
                "dir": "grid_long",
                "family": fam,
                "family_code": fcode,
                "family_label": _family_label("grid", fam),
                "signal_name": sig,
                "batch_date": safe_bdate,
                "round_no": int(metrics.get("round_no") or 0),
                "trial_number": int(reg.get("trial_number") or 0),
                "gate_status": str(reg["gate_status"]),
                "disqualify_reasons": list(reg.get("disqualify_reasons") or []),
                "liquidated": bool(metrics.get("would_liquidate", False)),
                "avg_weekly_cf_usd": wk_cf,
                "cashflow_per_30d_usd": _safe_float(metrics.get("cashflow_per_30d_usd"), round(wk_cf * 4.2857, 2), 2),
                "cashflow_net_usd": cf_usd,
                "cashflow_pct": _safe_float(metrics.get("cashflow_pct"), 0.0, 2),
                "cashflow_to_dd": _safe_float(metrics.get("cashflow_to_dd_ratio"), 0.0, 2),
                "unrealized_end_usd": _safe_float(metrics.get("unrealized_end_usd"), 0.0, 2),
                "worst_unrealized_usd": _opt_float(metrics.get("worst_unrealized_usd"), 2),
                "mtm_pnl_usd": _safe_float(metrics.get("mtm_pnl_usd"), 0.0, 2),
                "return_pct": _safe_float(metrics.get("mtm_return_pct"), 0.0, 2),
                "max_drawdown_pct": dd_v,
                "max_drawdown_abs": _safe_float(metrics.get("max_drawdown_abs"), 0.0, 2),
                "crash_dd_pct": _opt_float(crash.get("max_drawdown_pct"), 2),
                "active_trading_pct": _safe_float(
                    metrics.get("active_trading_pct", metrics.get("weekly_positive_cf_pct")), 0.0, 1
                ),
                "weekly_count": int(metrics.get("weekly_count") or 0),
                "weekly_positive_cf_pct": _safe_float(metrics.get("weekly_positive_cf_pct"), 0.0, 1),
                "weekly_median_cf_usd": _safe_float(metrics.get("weekly_median_cf_usd"), 0.0, 2),
                "weekly_cv": _opt_float(metrics.get("weekly_cv"), 2),
                "weekly_top5_tail_pct": _opt_float(metrics.get("weekly_top5_tail_pct"), 1),
                "sharpe": _safe_float(metrics.get("sharpe_daily_ann"), 0.0, 3),
                "sortino": _safe_float(metrics.get("sortino_daily_ann"), 0.0, 2),
                "calmar": _safe_float(metrics.get("calmar_ratio"), 0.0, 2),
                "ann_vol_pct": _safe_float(stab.get("ann_vol_pct", metrics.get("ann_vol_pct")), 0.0, 2),
                "ulcer_index_pct": _safe_float(stab.get("ulcer_index_pct", metrics.get("ulcer_index_pct")), 0.0, 2),
                "equity_r2": _safe_float(stab.get("equity_r2", metrics.get("equity_r2")), 0.0, 3),
                "trades": int(metrics.get("closed_trades_count") or 0),
                "buy_fills": int(metrics.get("buy_fills") or 0),
                "sell_fills": int(metrics.get("sell_fills") or 0),
                "buy_volume_eth": _safe_float(metrics.get("buy_volume_eth"), 0.0, 3),
                "sell_volume_eth": _safe_float(metrics.get("sell_volume_eth"), 0.0, 3),
                "total_volume_eth": _safe_float(metrics.get("total_volume_eth"), 0.0, 3),
                "turnover_usd": _safe_float(metrics.get("turnover_usd"), 0.0, 0),
                "win_rate_pct": _safe_float(metrics.get("win_rate_pct"), 0.0, 1),
                "profit_factor": _safe_float(metrics.get("profit_factor"), 0.0, 2),
                "beta": _safe_float(metrics.get("beta_to_eth"), 0.0, 2),
                "corr": _safe_float(metrics.get("corr_to_eth"), 0.0, 2),
                "total_fees_paid": _safe_float(metrics.get("total_fees_paid"), 0.0, 2),
                "total_funding_pnl": _safe_float(metrics.get("total_funding_pnl"), 0.0, 2),
                "ending_open_qty": _safe_float(metrics.get("ending_open_qty"), 0.0, 4),
                "max_open_qty": _safe_float(metrics.get("max_open_qty"), 0.0, 3),
                "max_open_notional": _safe_float(metrics.get("max_open_notional"), 0.0, 2),
                "max_utilization_pct": _safe_float(metrics.get("max_utilization_pct"), 0.0, 1),
                "initial_capital": _safe_float(metrics.get("initial_capital"), 10000.0, 2),
                "zone_high": _opt_float(metrics.get("zone_high"), 0),
                "zone_low": _opt_float(metrics.get("zone_low"), 0),
                "spacing_mode": str(metrics.get("spacing_mode") or ""),
                "spacing_spec": str(metrics.get("spacing_spec") or ""),
                "eff_spacing_min": _opt_float(metrics.get("effective_spacing_min_pct"), 3),
                "eff_spacing_avg": _opt_float(metrics.get("effective_spacing_avg_pct"), 3),
                "eff_spacing_max": _opt_float(metrics.get("effective_spacing_max_pct"), 3),
                "tp_mode_label": str(metrics.get("tp_mode_label") or ""),
                "size_mode": str(metrics.get("size_mode") or ""),
                "size_spec": str(metrics.get("size_spec") or ""),
                "eff_size_min": _opt_float(metrics.get("effective_size_min_qty"), 4),
                "eff_size_avg": _opt_float(metrics.get("effective_size_avg_qty"), 4),
                "eff_size_max": _opt_float(metrics.get("effective_size_max_qty"), 4),
                "avg_hold_minutes": _opt_float(metrics.get("avg_hold_minutes"), 1),
                "window_start": str(metrics.get("window_start_utc") or "")[:10],
                "window_end": str(metrics.get("window_end_utc") or "")[:10],
                "days_covered": _safe_float(metrics.get("days_covered"), 0.0, 1),
                "reuse_cmd": cmd_txt,
                "spark": _downsample(spack.get("spark") or [], 24),
                "has_series": has_series,
            }
            track_models["grid"].append(item)
            global_search_index.append(
                [sid, short_alias, "grid", fcode, tf, 1 if reg["gate_status"] == "PASS" else 0, wk_cf]
            )

    # 5. Compute Per-Track Robust DSR for Alpha tracks & write sharded per-track JSON files
    alpha_cat_meta = _read_json(alpha_dir / "catalog.json")
    alpha_stored_total = sum(len(track_models[t]) for t in TRACK_ORDER if t != "grid")
    alpha_n_trials_total = max(int(alpha_cat_meta.get("total_trials") or 0), alpha_stored_total)
    alpha_extra_rej = max(0, alpha_n_trials_total - alpha_stored_total)

    ts = _now_utc_iso()
    overview_tracks: list[dict[str, Any]] = []
    total_all = 0
    total_passed = 0
    total_failed = 0
    total_liquidated = 0

    for track in TRACK_ORDER:
        spec_def = TRACK_DEFINITIONS[track]
        rows = track_models[track]
        track_sr0_daily: float | None = None
        if track != "grid" and rows:
            n_tr_track = len(rows) + round(alpha_extra_rej * len(rows) / max(1, alpha_stored_total))
            raw_list = [float(r.get("_daily_sharpe_raw") or 0.0) for r in rows]
            track_sr0_daily = expected_max_sharpe(raw_list, n_tr_track, robust=True)
            for r in rows:
                raw_sr = float(r.pop("_daily_sharpe_raw", 0.0) or 0.0)
                r["dsr_pct"] = round(
                    deflated_sharpe_approx(raw_sr, track_sr0_daily, float(r.get("days_covered") or 0.0)) * 100.0,
                    1,
                )
        else:
            for r in rows:
                r.pop("_daily_sharpe_raw", None)
        if track == "grid":
            rows.sort(
                key=lambda r: (
                    0 if r["gate_status"] == "PASS" else 1,
                    -float(r.get("avg_weekly_cf_usd") or 0.0),
                    float(r.get("max_drawdown_pct") or 999.0),
                    r["id"],
                )
            )
        else:
            rows.sort(
                key=lambda r: (
                    0 if r["gate_status"] == "PASS" else 1,
                    -float(r.get("sharpe") or -999.0),
                    float(r.get("max_drawdown_pct") or 999.0),
                    r["id"],
                )
            )

        passed_rows = [r for r in rows if r["gate_status"] == "PASS"]
        failed_rows = [r for r in rows if r["gate_status"] != "PASS"]
        liq_cnt = sum(1 for r in rows if r.get("liquidated"))
        neg_mtm_pass_cnt = (
            sum(1 for r in passed_rows if float(r.get("mtm_pnl_usd") or 0.0) < 0.0) if track == "grid" else 0
        )

        fam_stats_map: dict[str, dict[str, Any]] = {}
        for r in rows:
            fc = r["family_code"]
            st = fam_stats_map.setdefault(
                fc,
                {
                    "code": fc,
                    "family": r["family"],
                    "label": r["family_label"],
                    "total": 0,
                    "passed": 0,
                    "failed": 0,
                    "best_metric": None,
                },
            )
            st["total"] += 1
            if r["gate_status"] == "PASS":
                st["passed"] += 1
                mval = float(r.get("avg_weekly_cf_usd") if track == "grid" else r.get("sharpe") or 0.0)
                if st["best_metric"] is None or mval > st["best_metric"]:
                    st["best_metric"] = round(mval, 3)
            else:
                st["failed"] += 1

        families_list = sorted(
            fam_stats_map.values(),
            key=lambda x: (-x["passed"], -x["total"], x["code"]),
        )
        fail_reasons = Counter(reason for r in failed_rows for reason in (r.get("disqualify_reasons") or []))
        dates_list = sorted({r["batch_date"] for r in rows if r.get("batch_date")}, reverse=True)
        tfs_list = sorted({r["tf"] for r in rows if r.get("tf")})
        leader = _pick_track_leader(track, rows)

        track_payload = {
            "schema_version": SCHEMA_VERSION,
            "generated_at_utc": ts,
            "track": track,
            "prefix": spec_def.prefix,
            "title": spec_def.title,
            "title_th": spec_def.title_th,
            "subtitle": spec_def.subtitle,
            "default_rank_mode": spec_def.default_rank_mode,
            "max_dd_gate_pct": spec_def.max_dd_gate_pct,
            "total": len(rows),
            "passed": len(passed_rows),
            "failed": len(failed_rows),
            "liquidated": liq_cnt,
            "neg_mtm_passed": neg_mtm_pass_cnt,
            "dsr_hurdle_ann": round(track_sr0_daily * (365.0 ** 0.5), 2) if track_sr0_daily is not None else None,
            "dates": dates_list,
            "timeframes": tfs_list,
            "families": families_list,
            "fail_reason_counts": dict(fail_reasons.most_common()),
            "models": rows,
        }
        _write_json_compact(tracks_out / f"{track}.json", track_payload)

        leader_summary = None
        if leader:
            leader_summary = {
                "id": leader["id"],
                "alias": leader["alias"],
                "family_code": leader["family_code"],
                "family_label": leader["family_label"],
                "tf": leader["tf"],
                "gate_status": leader["gate_status"],
                "sharpe": leader.get("sharpe"),
                "return_pct": leader.get("return_pct"),
                "max_drawdown_pct": leader.get("max_drawdown_pct"),
                "trades": leader.get("trades"),
                "net_pnl_usd": leader.get("net_pnl_usd"),
                "max_dd_usd": leader.get("max_dd_usd"),
                "pnl_to_dd": leader.get("pnl_to_dd"),
                "avg_weekly_cf_usd": leader.get("avg_weekly_cf_usd"),
                "cashflow_net_usd": leader.get("cashflow_net_usd"),
                "cashflow_to_dd": leader.get("cashflow_to_dd"),
            }

        overview_tracks.append(
            {
                "track": track,
                "prefix": spec_def.prefix,
                "title": spec_def.title,
                "title_th": spec_def.title_th,
                "subtitle": spec_def.subtitle,
                "default_rank_mode": spec_def.default_rank_mode,
                "total": len(rows),
                "passed": len(passed_rows),
                "failed": len(failed_rows),
                "liquidated": liq_cnt,
                "family_count": len(families_list),
                "latest_date": dates_list[0] if dates_list else "",
                "dates_count": len(dates_list),
                "top_families": families_list[:5],
                "leader": leader_summary,
            }
        )
        total_all += len(rows)
        total_passed += len(passed_rows)
        total_failed += len(failed_rows)
        total_liquidated += liq_cnt

    overview_payload = {
        "schema_version": SCHEMA_VERSION,
        "generated_at_utc": ts,
        "totals": {
            "models": total_all,
            "passed": total_passed,
            "failed": total_failed,
            "liquidated": total_liquidated,
            "tracks": len(overview_tracks),
            "latest_date": max((t["latest_date"] for t in overview_tracks if t["latest_date"]), default=""),
        },
        "tracks": overview_tracks,
        "search_index": global_search_index,
    }
    _write_json_compact(data_out / "overview.json", overview_payload)

    # 6. Write lightweight zero-CDN legacy bookmark redirect stubs
    _write_text_atomic(
        out_dir / "library.html",
        _render_redirect_stub("./index.html#view=library", "Model Library — Unified Lab v2.5", library_route=True),
    )
    _write_text_atomic(
        out_dir / "alpha" / "index.html",
        _render_redirect_stub("../index.html", "Alpha Research — Unified Lab v2", map_sym_hash=True),
    )
    _write_text_atomic(
        out_dir / "alpha" / "archive.html",
        _render_redirect_stub("../index.html#track=gsr&tab=daily", "Alpha Daily Archive — Unified Lab v2"),
    )
    _write_text_atomic(
        out_dir / "beta" / "index.html",
        _render_redirect_stub("../index.html#track=grid", "ETH Grid — Unified Lab v2"),
    )
    _write_text_atomic(
        out_dir / "beta" / "archive.html",
        _render_redirect_stub("../index.html#track=grid&tab=daily", "ETH Grid Daily Archive — Unified Lab v2"),
    )

    # Preserve compact daily JSON/MD indexes + tiny redirect stubs for old /daily/<date>/dashboard.html bookmarks
    for src_dir, web_prefix, default_track in (
        (alpha_dir, "alpha", "gsr"),
        (beta_dir, "beta", "grid"),
    ):
        idx_src = src_dir / "daily" / "index.json"
        if idx_src.is_file():
            dst_idx = out_dir / web_prefix / "daily" / "index.json"
            dst_idx.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(idx_src, dst_idx)
            if web_prefix == "beta":
                (out_dir / "daily").mkdir(parents=True, exist_ok=True)
                shutil.copyfile(idx_src, out_dir / "daily" / "index.json")
            idx_doc = _read_json(idx_src)
            for bdate in idx_doc.get("dates") or []:
                if not _SAFE_DATE_RE.fullmatch(str(bdate)):
                    continue
                target_url = f"../../../index.html#track={default_track}&tab=daily&date={bdate}"
                _write_text_atomic(
                    out_dir / web_prefix / "daily" / bdate / "dashboard.html",
                    _render_redirect_stub(target_url, f"Daily Batch {bdate} — Unified Lab v2"),
                )
                md_src = src_dir / "daily" / bdate / "daily_summary.md"
                if md_src.is_file():
                    shutil.copyfile(md_src, out_dir / web_prefix / "daily" / bdate / "daily_summary.md")
                if web_prefix == "beta":
                    _write_text_atomic(
                        out_dir / "daily" / bdate / "dashboard.html",
                        _render_redirect_stub(
                            f"../../index.html#track=grid&tab=daily&date={bdate}",
                            f"Daily Batch {bdate} — Unified Lab v2",
                        ),
                    )
                    if md_src.is_file():
                        shutil.copyfile(md_src, out_dir / "daily" / bdate / "daily_summary.md")
        rank_src = src_dir / "ranking_top9.json"
        if rank_src.is_file():
            shutil.copyfile(rank_src, out_dir / web_prefix / "ranking_top9.json")
            if web_prefix == "beta":
                shutil.copyfile(rank_src, out_dir / "ranking_top9.json")

    return {
        "schema_version": SCHEMA_VERSION,
        "out_dir": str(out_dir),
        "total_models": total_all,
        "passed_models": total_passed,
        "failed_models": total_failed,
        "series_exported": series_exported,
        "tracks": {t["track"]: t["total"] for t in overview_tracks},
    }


__all__ = ["build_unified_portal"]

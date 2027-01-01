"""Causal 2-leg Gold/Silver Ratio (GSR = XAUUSD / XAGUSD) Pairs Trading engine.

Execution & Accounting Model (zero lookahead, Venue-Agnostic Strategy Alpha, Gross Exposure <= 1.0x):
    * Position ``pos in {-1, 0, +1}`` decided at bar ``i`` close and filled at bar ``i + 1`` open:
        - ``pos = +1`` (Long GSR):  Long  ``s * w_a`` of XAUUSD + Short ``s * w_b`` of XAGUSD
        - ``pos = -1`` (Short GSR): Short ``s * w_a`` of XAUUSD + Long  ``s * w_b`` of XAGUSD
    * Unit-simplex cross-leg weights satisfy ``|w_a| + |w_b| == 1.0`` and optional causal dynamic
      risk scaling ``s in [min_size, 1.0]`` keeps Gross Exposure strictly ``<= 1.0x`` (directly
      comparable to single-asset ``1x`` Alpha models on the unified dashboard).
    * Seven venue-agnostic causal hedge-ratio modes compete head-to-head:
        - ``vol_parity``:     inverse rolling return volatility ``w_a = sig_b / (sig_a + sig_b)``
        - ``ols_beta``:       causal rolling OLS beta ``beta = cov(r_a, r_b) / var(r_b)``
        - ``dollar_neutral``: static ``50% / 50%`` notional control baseline
        - ``min_var``:        analytical minimum-variance simplex hedge minimizing ``Var(w*r_a - (1-w)*r_b)``
        - ``tls_pca``:        symmetric orthogonal / Total Least Squares (PCA) hedge ratio
        - ``atr_parity``:     inverse rolling True Range (ATR%) parity capturing intrabar shock risk
        - ``kalman_beta``:    2D causal Kalman Filter cointegration hedge ratio on centered log prices
      Weights & risk scale are computed strictly from bars ``<= j - 1`` and locked at trade entry.
    * Four venue-agnostic causal dynamic position sizing modes test risk reduction:
        - ``fixed_1x``:       static 1.0x gross exposure (default baseline)
        - ``vol_target``:     inverse realized pair-spread volatility targeting (capped at 1.0x)
        - ``corr_vol_damp``:  vol-target multiplied by rolling XAU-XAG correlation confidence damper
        - ``dd_throttle``:    vol-target with causal equity drawdown risk-budget throttle
    * Four native 2-leg venue-agnostic strategy families consume both XAUUSD and XAGUSD legs directly:
        - ``gsr_coint_residual``:        2D Kalman / Rolling OLS dynamic beta-adjusted cointegration residual
        - ``gsr_regime_switch``:         correlation + volatility regime switcher (reversion vs flat/trend)
        - ``gsr_shock_overreaction``:    lead-lag / Silver beta-excess overreaction mean reversion
        - ``gsr_vol_spread_divergence``: cross-leg volatility ratio + beta-neutral momentum divergence
    * Broker execution friction (spread + swap) is strictly isolated inside the accounting layer so
      the same venue-agnostic strategies can be audited under MT5, Futures, or generic ECN cost models.
"""

from __future__ import annotations

import bisect
import csv
import json
import math
import statistics
from dataclasses import dataclass
from datetime import date, datetime, timedelta, timezone
from pathlib import Path
from typing import Any, Sequence

from .alpha_backtest import AlphaBacktestOptions, AlphaResult, _beta_corr, _iso, _psr, _stats
from .alpha_signals import DAY_MS, DIRECTIONS, HOUR_MS, TIMEFRAME_MS, AlphaSpecError, Series, build_positions, rolling_std, sma

HEDGE_MODES: tuple[str, ...] = (
    "vol_parity",
    "ols_beta",
    "dollar_neutral",
    "min_var",
    "tls_pca",
    "atr_parity",
    "kalman_beta",
)
SIZE_MODES: tuple[str, ...] = (
    "fixed_1x",
    "vol_target",
    "corr_vol_damp",
    "dd_throttle",
)
SPLIT_MODES: tuple[str, ...] = (
    "single_1x",
    "equal_3x",
    "pyramid_3x",
    "z_prog_4x",
    "grid_4x_tp",
)
GSR_LADDER_FAMILIES: tuple[str, ...] = (
    "gsr_ou_halflife",
    "gsr_zscore_reversion",
    "gsr_coint_residual",
    "gsr_kalman_spread",
    "gsr_macro_percentile_grid",
    "gsr_nuclear_decay_cascade",
    "gsr_quantum_potential_well",
    "gsr_modern_math_manifold",
)
SPLIT_MODE_CONFIGS: dict[str, tuple[tuple[float, ...], float, bool]] = {
    # split_mode -> (tranche_fractions, default_step_z, partial_tp_enabled)
    "single_1x": ((1.0,), 0.0, False),
    "equal_3x": ((0.33, 0.33, 0.34), 0.5, False),
    "pyramid_3x": ((0.20, 0.30, 0.50), 0.5, False),
    # 4-tranche depth-progressive schedule adapted from B-529 DepthProgressiveSize (power 1.25, 3.33x ratio)
    "z_prog_4x": ((0.120049, 0.190996, 0.288791, 0.400164), 0.5, False),
    "grid_4x_tp": ((0.25, 0.25, 0.25, 0.25), 0.4, True),
}
GSR_ALLOWED_TIMEFRAMES: tuple[str, ...] = ("15m", "30m", "1h", "4h", "1d")
GSR_INTRADAY_TIMEFRAMES: tuple[str, ...] = ("15m", "30m")
DEFAULT_GSR_HEDGE_MODE = "vol_parity"
DEFAULT_GSR_HEDGE_WINDOW = 60
DEFAULT_GSR_SIZE_MODE = "fixed_1x"
DEFAULT_GSR_SIZE_WINDOW = 60
DEFAULT_GSR_TARGET_VOL_ANN = 8.0
DEFAULT_GSR_MIN_SIZE = 0.25
DEFAULT_GSR_SPLIT_MODE = "single_1x"
DEFAULT_GSR_MAX_OZ_XAU = 1.0
DEFAULT_GSR_MAX_OZ_XAG = 100.0
DEFAULT_GSR_INITIAL_CAPITAL = 8000.0
DEFAULT_GSR_FULL_CASH_1X = True

# Owner-standardized 4-year (1,460d) lookback across all GSR timeframes (M15 uses max available history).
DEFAULT_GSR_DAYS_BY_TIMEFRAME: dict[str, int] = {
    "15m": 1460,
    "30m": 1460,
    "1h": 1460,
    "4h": 1460,
    "1d": 1460,
}

# ValetaxIntl-Live5 verified defaults (overridden automatically when broker_specs.json is present).
DEFAULT_VALETAX_SPECS_DICT: dict[str, Any] = {
    "broker_name": "ValetaxIntl-Live5",
    "point_a": 0.01,
    "point_b": 0.001,
    "default_spread_pts_a": 28.0,
    "default_spread_pts_b": 50.0,
    "swap_long_a": -23.7,
    "swap_short_a": 0.0,
    "rollover3days_a": 3,
    "swap_long_b": -8.2,
    "swap_short_b": 0.0,
    "rollover3days_b": 3,
    "extra_slippage_bps_per_side": 0.5,
}


@dataclass(frozen=True)
class PairBrokerSpecs:
    broker_name: str = "ValetaxIntl-Live5"
    point_a: float = 0.01
    point_b: float = 0.001
    default_spread_pts_a: float = 28.0
    default_spread_pts_b: float = 50.0
    swap_long_a: float = -23.7
    swap_short_a: float = 0.0
    rollover3days_a: int = 3
    swap_long_b: float = -8.2
    swap_short_b: float = 0.0
    rollover3days_b: int = 3
    extra_slippage_bps_per_side: float = 0.5

    @staticmethod
    def from_broker_specs_json(doc: dict[str, Any]) -> "PairBrokerSpecs":
        legs = doc.get("legs") if isinstance(doc.get("legs"), dict) else {}
        xa = legs.get("XAUUSD") if isinstance(legs.get("XAUUSD"), dict) else {}
        xb = legs.get("XAGUSD") if isinstance(legs.get("XAGUSD"), dict) else {}
        sb = doc.get("source_broker") if isinstance(doc.get("source_broker"), dict) else {}

        def _med_live_spread(leg: dict[str, Any], fallback: float) -> float:
            tfs = leg.get("timeframes") if isinstance(leg.get("timeframes"), dict) else {}
            for tf_k in ("15m", "30m", "1h", "4h"):
                info = tfs.get(tf_k)
                if isinstance(info, dict):
                    val = float(info.get("median_spread_pts", 0.0) or 0.0)
                    if val > 0.0:
                        return val
            snap = float(leg.get("snapshot_spread_pts", 0.0) or 0.0)
            return snap if snap > 0.0 else fallback

        return PairBrokerSpecs(
            broker_name=str(sb.get("server") or DEFAULT_VALETAX_SPECS_DICT["broker_name"]),
            point_a=float(xa.get("point") or DEFAULT_VALETAX_SPECS_DICT["point_a"]),
            point_b=float(xb.get("point") or DEFAULT_VALETAX_SPECS_DICT["point_b"]),
            default_spread_pts_a=_med_live_spread(xa, float(DEFAULT_VALETAX_SPECS_DICT["default_spread_pts_a"])),
            default_spread_pts_b=_med_live_spread(xb, float(DEFAULT_VALETAX_SPECS_DICT["default_spread_pts_b"])),
            swap_long_a=float(xa.get("swap_long", DEFAULT_VALETAX_SPECS_DICT["swap_long_a"])),
            swap_short_a=float(xa.get("swap_short", DEFAULT_VALETAX_SPECS_DICT["swap_short_a"])),
            rollover3days_a=int(xa.get("swap_rollover3days", DEFAULT_VALETAX_SPECS_DICT["rollover3days_a"])),
            swap_long_b=float(xb.get("swap_long", DEFAULT_VALETAX_SPECS_DICT["swap_long_b"])),
            swap_short_b=float(xb.get("swap_short", DEFAULT_VALETAX_SPECS_DICT["swap_short_b"])),
            rollover3days_b=int(xb.get("swap_rollover3days", DEFAULT_VALETAX_SPECS_DICT["rollover3days_b"])),
            extra_slippage_bps_per_side=float(DEFAULT_VALETAX_SPECS_DICT["extra_slippage_bps_per_side"]),
        )


@dataclass(frozen=True)
class PairSeries:
    """Strictly inner-joined 2-leg OHLCV + per-bar spread series for GSR (XAUUSD / XAGUSD)."""

    t: tuple[int, ...]
    a_o: tuple[float, ...]
    a_h: tuple[float, ...]
    a_l: tuple[float, ...]
    a_c: tuple[float, ...]
    a_v: tuple[float, ...]
    a_sp: tuple[float, ...]
    b_o: tuple[float, ...]
    b_h: tuple[float, ...]
    b_l: tuple[float, ...]
    b_c: tuple[float, ...]
    b_v: tuple[float, ...]
    b_sp: tuple[float, ...]
    tf_ms: int
    broker_specs: PairBrokerSpecs = PairBrokerSpecs()

    def __len__(self) -> int:
        return len(self.t)

    def truncate(self, n: int) -> "PairSeries":
        return PairSeries(
            t=self.t[:n],
            a_o=self.a_o[:n],
            a_h=self.a_h[:n],
            a_l=self.a_l[:n],
            a_c=self.a_c[:n],
            a_v=self.a_v[:n],
            a_sp=self.a_sp[:n],
            b_o=self.b_o[:n],
            b_h=self.b_h[:n],
            b_l=self.b_l[:n],
            b_c=self.b_c[:n],
            b_v=self.b_v[:n],
            b_sp=self.b_sp[:n],
            tf_ms=self.tf_ms,
            broker_specs=self.broker_specs,
        )

    def as_ratio_series(self) -> Series:
        """Build causal synthetic GSR = XAUUSD / XAGUSD OHLCV Series for signal evaluation.

        Uses matched synchronous bar points (O_a/O_b, C_a/C_b, H_a/H_b, L_a/L_b) rather than
        asynchronous H_a/L_b extremes so ratio intrabar wicks are never artificially inflated.
        """
        n = len(self.t)
        ro = [0.0] * n
        rh = [0.0] * n
        rl = [0.0] * n
        rc = [0.0] * n
        rv = [0.0] * n
        ao, ah, al, ac, av = self.a_o, self.a_h, self.a_l, self.a_c, self.a_v
        bo, bh, bl, bc, bv = self.b_o, self.b_h, self.b_l, self.b_c, self.b_v
        for i in range(n):
            r_o = ao[i] / bo[i]
            r_c = ac[i] / bc[i]
            r_h = ah[i] / bh[i]
            r_l = al[i] / bl[i]
            ro[i] = r_o
            rc[i] = r_c
            rh[i] = max(r_o, r_c, r_h, r_l)
            rl[i] = min(r_o, r_c, r_h, r_l)
            rv[i] = min(av[i], bv[i])
        return Series(
            t=self.t,
            o=tuple(ro),
            h=tuple(rh),
            l=tuple(rl),
            c=tuple(rc),
            tf_ms=self.tf_ms,
            v=tuple(rv),
        )


def _read_mt5_csv(path: Path) -> dict[int, tuple[float, float, float, float, float, float]]:
    """Read MT5 OHLCV(+spread) CSV into a map ``open_time_ms -> (o, h, l, c, v, spread_pts)``."""
    out: dict[int, tuple[float, float, float, float, float, float]] = {}
    with path.open("r", encoding="utf-8", newline="") as fh:
        reader = csv.reader(fh)
        header = next(reader, None)
        if header is None:
            return out
        # Support both headered and headerless CSVs cleanly
        first_is_header = False
        try:
            int(header[0])
        except (ValueError, IndexError):
            first_is_header = True
        if not first_is_header:
            rows_iter = [header, *reader]
        else:
            rows_iter = reader
        for row in rows_iter:
            if len(row) < 5:
                continue
            try:
                ts_ms = int(float(row[0]))
                if ts_ms < 10_000_000_000:
                    ts_ms *= 1000
                o = float(row[1])
                h = float(row[2])
                l = float(row[3])
                c = float(row[4])
                v = float(row[5]) if len(row) >= 6 and row[5] != "" else 0.0
                sp = float(row[6]) if len(row) >= 7 and row[6] != "" else 0.0
            except ValueError:
                continue
            if o > 0.0 and h > 0.0 and l > 0.0 and c > 0.0 and h >= l:
                out[ts_ms] = (o, h, l, c, max(0.0, v), max(0.0, sp))
    return out


def _resample_mt5_map(
    rows_map: dict[int, tuple[float, float, float, float, float, float]],
    tf_ms: int,
) -> dict[int, tuple[float, float, float, float, float, float]]:
    """Causally resample ascending lower-TF OHLCV+spread rows into UTC epoch-aligned ``tf_ms`` buckets."""
    out: dict[int, tuple[float, float, float, float, float, float]] = {}
    cur_bucket: int | None = None
    o = h = l = c = v = sp_open = 0.0
    for ts_ms in sorted(rows_map):
        ro, rh, rl, rc, rv, rsp = rows_map[ts_ms]
        bucket = (ts_ms // tf_ms) * tf_ms
        if bucket != cur_bucket:
            if cur_bucket is not None:
                out[cur_bucket] = (o, h, l, c, v, sp_open)
            cur_bucket = bucket
            o, h, l, c, v, sp_open = ro, rh, rl, rc, rv, rsp
        else:
            h = max(h, rh)
            l = min(l, rl)
            c = rc
            v += rv
    if cur_bucket is not None:
        out[cur_bucket] = (o, h, l, c, v, sp_open)
    return out


def resolve_gsr_data_dir(
    *,
    local_dir: Path | None = None,
    cache_dir: Path | None = None,
    repo_root: Path | None = None,
) -> Path | None:
    """Find the extracted Valetax MT5 GSR dataset directory across explicit, cache, and staging paths."""
    candidates: list[Path] = []
    if local_dir is not None:
        candidates.append(local_dir)
    if cache_dir is not None:
        candidates.append(cache_dir / "mt5_gsr_valetax_v1")
        candidates.append(cache_dir)
    root = repo_root or Path(__file__).resolve().parents[3]
    candidates.append(root / ".vault_staging" / "mt5_gsr_valetax_v1")
    candidates.append(root / "data" / "cache" / "gsr_vault")
    for cand in candidates:
        if cand.is_dir():
            has_xau = any(cand.glob("XAUUSD_*.csv"))
            has_xag = any(cand.glob("XAGUSD_*.csv"))
            if has_xau and has_xag:
                return cand
    return None


def load_gsr_pair_series(
    timeframe: str,
    *,
    days: int | None = None,
    end_date: date | None = None,
    cache_dir: Path | None = None,
    local_dir: Path | None = None,
    repo_root: Path | None = None,
) -> tuple[PairSeries, dict[str, Any]]:
    """Load strictly inner-joined Valetax MT5 ``XAUUSD`` + ``XAGUSD`` bars for ``GSR`` pairs trading."""
    if timeframe not in GSR_ALLOWED_TIMEFRAMES:
        raise ValueError(
            f"unsupported GSR timeframe {timeframe!r}; minimum timeframe is 15m (allowed: {GSR_ALLOWED_TIMEFRAMES})"
        )
    tf_ms = TIMEFRAME_MS[timeframe]

    data_dir = resolve_gsr_data_dir(local_dir=local_dir, cache_dir=cache_dir, repo_root=repo_root)
    if data_dir is None:
        raise FileNotFoundError(
            "GSR MT5 dataset directory not found (need XAUUSD_<tf>.csv and XAGUSD_<tf>.csv). "
            "Hydrate the Google Drive Vault manifest 'workflows/vault_manifests/mt5_gsr_valetax_v1.manifest.json' "
            "or pass --local-dir pointing to the extracted Valetax MT5 dataset."
        )

    specs_path = data_dir / "broker_specs.json"
    if specs_path.is_file():
        specs_doc = json.loads(specs_path.read_text(encoding="utf-8"))
        broker_specs = PairBrokerSpecs.from_broker_specs_json(specs_doc)
    else:
        broker_specs = PairBrokerSpecs()

    def _load_leg(leg: str) -> tuple[dict[int, tuple[float, float, float, float, float, float]], str]:
        native = data_dir / f"{leg}_{timeframe}.csv"
        if native.is_file():
            return _read_mt5_csv(native), f"native:{native.name}"
        for base_tf in ("15m", "30m", "1h"):
            base_ms = TIMEFRAME_MS[base_tf]
            base_file = data_dir / f"{leg}_{base_tf}.csv"
            if base_ms < tf_ms and base_file.is_file():
                return _resample_mt5_map(_read_mt5_csv(base_file), tf_ms), f"resampled_{base_tf}:{base_file.name}"
        raise FileNotFoundError(f"Missing {leg}_{timeframe}.csv (and lower-TF resample source) in {data_dir}")

    map_a, src_a = _load_leg("XAUUSD")
    map_b, src_b = _load_leg("XAGUSD")
    common_ts = sorted(set(map_a.keys()) & set(map_b.keys()))
    if not common_ts:
        raise RuntimeError(f"zero overlapping XAUUSD/XAGUSD timestamps in {data_dir} for {timeframe}")

    n_days = int(days or DEFAULT_GSR_DAYS_BY_TIMEFRAME[timeframe])
    if end_date is not None:
        end_ms = int(datetime(end_date.year, end_date.month, end_date.day, 23, 59, 59, tzinfo=timezone.utc).timestamp() * 1000)
    else:
        end_ms = common_ts[-1]
    start_ms = end_ms - max(2, n_days) * DAY_MS

    filtered_ts = [ts for ts in common_ts if start_ms <= ts <= end_ms]
    # If requested end_date is after dataset end or window too tight, fall back to last n_days of dataset.
    if len(filtered_ts) < 200 and end_date is not None:
        latest_ts = common_ts[-1]
        filtered_ts = [ts for ts in common_ts if (latest_ts - max(2, n_days) * DAY_MS) <= ts <= latest_ts]
    if len(filtered_ts) < 200:
        raise RuntimeError(
            f"insufficient overlapping GSR {timeframe} bars ({len(filtered_ts)} < 200) in {data_dir}"
        )

    def_sp_a = broker_specs.default_spread_pts_a
    def_sp_b = broker_specs.default_spread_pts_b
    ao: list[float] = []
    ah: list[float] = []
    al: list[float] = []
    ac: list[float] = []
    av: list[float] = []
    asp: list[float] = []
    bo: list[float] = []
    bh: list[float] = []
    bl: list[float] = []
    bc: list[float] = []
    bv: list[float] = []
    bsp: list[float] = []

    zero_sp_a_floored = 0
    zero_sp_b_floored = 0
    for ts in filtered_ts:
        ra = map_a[ts]
        rb = map_b[ts]
        ao.append(ra[0])
        ah.append(ra[1])
        al.append(ra[2])
        ac.append(ra[3])
        av.append(ra[4])
        if ra[5] > 0.0:
            asp.append(ra[5])
        else:
            asp.append(def_sp_a)
            zero_sp_a_floored += 1

        bo.append(rb[0])
        bh.append(rb[1])
        bl.append(rb[2])
        bc.append(rb[3])
        bv.append(rb[4])
        if rb[5] > 0.0:
            bsp.append(rb[5])
        else:
            bsp.append(def_sp_b)
            zero_sp_b_floored += 1

    pair = PairSeries(
        t=tuple(filtered_ts),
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
        broker_specs=broker_specs,
    )
    med_sp_a = statistics.median(asp)
    med_sp_b = statistics.median(bsp)
    med_px_a = statistics.median(ac)
    med_px_b = statistics.median(bc)
    meta: dict[str, Any] = {
        "asset": "GSR",
        "pair": "XAUUSD/XAGUSD",
        "timeframe": timeframe,
        "requested_days": n_days,
        "source": f"mt5_vault:{broker_specs.broker_name}",
        "leg_a_source": src_a,
        "leg_b_source": src_b,
        "is_proxy": False,
        "bars": len(pair),
        "first_bar_utc": datetime.fromtimestamp(pair.t[0] / 1000, tz=timezone.utc).isoformat().replace("+00:00", "Z"),
        "last_bar_utc": datetime.fromtimestamp(pair.t[-1] / 1000, tz=timezone.utc).isoformat().replace("+00:00", "Z"),
        "xau_median_spread_bps_rt": round((med_sp_a * broker_specs.point_a / med_px_a) * 10_000.0, 3),
        "xag_median_spread_bps_rt": round((med_sp_b * broker_specs.point_b / med_px_b) * 10_000.0, 3),
        "swap_long_xau_pts": broker_specs.swap_long_a,
        "swap_short_xau_pts": broker_specs.swap_short_a,
        "swap_long_xag_pts": broker_specs.swap_long_b,
        "swap_short_xag_pts": broker_specs.swap_short_b,
        "spread_floor_applied_bars": {"xau": zero_sp_a_floored, "xag": zero_sp_b_floored},
    }
    return pair, meta


def with_generic_venue_costs(
    pair: PairSeries,
    *,
    cost_bps_per_side: float = 2.0,
    venue_name: str = "GenericVenue_ZeroSwap",
) -> PairSeries:
    """Return a copy of ``pair`` priced under generic venue-agnostic friction (flat bps/side, 0 swap).

    Used to audit strategy edge across non-MT5 venues (e.g. CME GC/SI futures, ECN, or crypto perps)
    without changing a single price bar or signal rule.
    """
    n = len(pair)
    zeros = (0.0,) * n
    specs = PairBrokerSpecs(
        broker_name=venue_name,
        point_a=pair.broker_specs.point_a,
        point_b=pair.broker_specs.point_b,
        default_spread_pts_a=0.0,
        default_spread_pts_b=0.0,
        swap_long_a=0.0,
        swap_short_a=0.0,
        rollover3days_a=3,
        swap_long_b=0.0,
        swap_short_b=0.0,
        rollover3days_b=3,
        extra_slippage_bps_per_side=max(0.0, float(cost_bps_per_side)),
    )
    return PairSeries(
        t=pair.t,
        a_o=pair.a_o,
        a_h=pair.a_h,
        a_l=pair.a_l,
        a_c=pair.a_c,
        a_v=pair.a_v,
        a_sp=zeros,
        b_o=pair.b_o,
        b_h=pair.b_h,
        b_l=pair.b_l,
        b_c=pair.b_c,
        b_v=pair.b_v,
        b_sp=zeros,
        tf_ms=pair.tf_ms,
        broker_specs=specs,
    )


def _kalman_2d_log_coint(
    pair: PairSeries,
    *,
    q_alpha: float = 1e-5,
    q_beta: float = 2e-5,
    r_obs: float = 5e-4,
    init_beta: float = 0.55,
) -> tuple[list[float], list[float], list[float], list[float]]:
    """Strictly causal 2D Kalman Filter tracking centered log-price cointegration.

    Model:
        ``y_t = alpha_t + beta_t * x_t + e_t``
        where ``y_t = log(XAU_t / XAU_0)`` and ``x_t = log(XAG_t / XAG_0)``.

    Returns ``(alpha_hat, beta_hat, innovation, innov_var)`` of length ``len(pair)``.
    Each index ``i`` depends ONLY on bars ``0..i`` (zero lookahead).
    """
    n = len(pair)
    if n == 0:
        return [], [], [], []
    ac, bc = pair.a_c, pair.b_c
    a0 = max(ac[0], 1e-12)
    b0 = max(bc[0], 1e-12)
    alphas = [0.0] * n
    betas = [init_beta] * n
    innovs = [0.0] * n
    s_vars = [max(r_obs, 1e-12)] * n

    alpha = 0.0
    beta = float(init_beta)
    p00 = 0.05
    p01 = 0.0
    p11 = 0.25
    qa = max(1e-12, float(q_alpha))
    qb = max(1e-12, float(q_beta))
    ro = max(1e-12, float(r_obs))

    for i in range(n):
        y = math.log(max(ac[i], 1e-12) / a0)
        x = math.log(max(bc[i], 1e-12) / b0)

        # Predict covariance
        p00_p = p00 + qa
        p01_p = p01
        p11_p = p11 + qb

        # Pre-update innovation (strictly 1-step-ahead causal residual)
        e = y - (alpha + beta * x)
        v0 = p00_p + x * p01_p
        v1 = p01_p + x * p11_p
        s_var = max(v0 + x * v1 + ro, 1e-12)

        k0 = v0 / s_var
        k1 = v1 / s_var
        alpha += k0 * e
        beta += k1 * e

        p00 = max(1e-12, p00_p - v0 * k0)
        p11 = max(1e-12, p11_p - v1 * k1)
        p01_raw = p01_p - v0 * k1
        lim01 = math.sqrt(p00 * p11) * 0.9999
        p01 = max(-lim01, min(lim01, p01_raw))

        alphas[i] = alpha
        betas[i] = beta
        innovs[i] = e
        s_vars[i] = s_var

    return alphas, betas, innovs, s_vars


def compute_causal_hedge_weights(
    pair: PairSeries,
    hedge_mode: str = DEFAULT_GSR_HEDGE_MODE,
    hedge_window: int = DEFAULT_GSR_HEDGE_WINDOW,
    *,
    min_leg_weight: float = 0.20,
) -> tuple[list[float], list[float]]:
    """Compute strictly causal 2-leg weights ``(w_a[i], w_b[i])`` normalized to ``w_a + w_b == 1.0``.

    ``w_a[i]`` and ``w_b[i]`` depend ONLY on bars ``0..i`` (zero lookahead).
    """
    mode = str(hedge_mode or DEFAULT_GSR_HEDGE_MODE).strip().lower()
    if mode not in HEDGE_MODES:
        raise ValueError(f"unknown hedge_mode {hedge_mode!r}; expected one of {HEDGE_MODES}")
    win = max(10, int(hedge_window))
    lo_w = max(0.05, min(0.45, float(min_leg_weight)))
    hi_w = 1.0 - lo_w
    n = len(pair)
    if mode == "dollar_neutral" or n < 3:
        return [0.5] * n, [0.5] * n

    w_a = [0.5] * n
    w_b = [0.5] * n

    if mode == "atr_parity":
        # Causal rolling True Range (%) parity — captures intrabar gap/wick shock risk on both legs.
        ao, ah, al, ac = pair.a_o, pair.a_h, pair.a_l, pair.a_c
        bo, bh, bl, bc = pair.b_o, pair.b_h, pair.b_l, pair.b_c
        tra = [0.0] * n
        trb = [0.0] * n
        for i in range(n):
            if i == 0:
                tr_a_raw = ah[0] - al[0]
                tr_b_raw = bh[0] - bl[0]
            else:
                tr_a_raw = max(ah[i] - al[i], abs(ah[i] - ac[i - 1]), abs(al[i] - ac[i - 1]))
                tr_b_raw = max(bh[i] - bl[i], abs(bh[i] - bc[i - 1]), abs(bl[i] - bc[i - 1]))
            tra[i] = max(0.0, tr_a_raw) / max(ac[i], 1e-12)
            trb[i] = max(0.0, tr_b_raw) / max(bc[i], 1e-12)
        sa_sum = 0.0
        sb_sum = 0.0
        cnt = 0
        for i in range(n):
            sa_sum += tra[i]
            sb_sum += trb[i]
            cnt += 1
            if cnt > win:
                sa_sum -= tra[i - win]
                sb_sum -= trb[i - win]
                cnt = win
            if cnt < 10:
                w_a[i] = 0.5
                w_b[i] = 0.5
                continue
            denom = sa_sum + sb_sum
            wa = min(hi_w, max(lo_w, sb_sum / denom)) if denom > 1e-12 else 0.5
            w_a[i] = wa
            w_b[i] = 1.0 - wa
        return w_a, w_b

    if mode == "kalman_beta":
        # 2D Causal Kalman Filter cointegration beta on centered log prices.
        q_scale = max(0.25, min(4.0, 60.0 / float(win)))
        _, betas, _, _ = _kalman_2d_log_coint(
            pair,
            q_alpha=1e-5 * q_scale,
            q_beta=2e-5 * q_scale,
            r_obs=5e-4,
            init_beta=0.55,
        )
        vp_a, _ = compute_causal_hedge_weights(pair, hedge_mode="vol_parity", hedge_window=win, min_leg_weight=min_leg_weight)
        for i in range(n):
            if i < 10:
                w_a[i] = 0.5
                w_b[i] = 0.5
                continue
            b_val = betas[i]
            if math.isfinite(b_val) and b_val > 0.05:
                wa = min(hi_w, max(lo_w, 1.0 / (1.0 + b_val)))
            else:
                wa = vp_a[i]
            w_a[i] = wa
            w_b[i] = 1.0 - wa
        return w_a, w_b

    # Causal log returns r_a[i], r_b[i] for i >= 1 (shared by vol_parity, ols_beta, min_var, tls_pca)
    ra = [0.0] * n
    rb = [0.0] * n
    ac, bc = pair.a_c, pair.b_c
    for i in range(1, n):
        ra[i] = math.log(ac[i] / ac[i - 1])
        rb[i] = math.log(bc[i] / bc[i - 1])

    sum_a = 0.0
    sum_b = 0.0
    sum_a2 = 0.0
    sum_b2 = 0.0
    sum_ab = 0.0
    count = 0

    for i in range(1, n):
        x = ra[i]
        y = rb[i]
        sum_a += x
        sum_b += y
        sum_a2 += x * x
        sum_b2 += y * y
        sum_ab += x * y
        count += 1
        if count > win:
            old_x = ra[i - win]
            old_y = rb[i - win]
            sum_a -= old_x
            sum_b -= old_y
            sum_a2 -= old_x * old_x
            sum_b2 -= old_y * old_y
            sum_ab -= old_x * old_y
            count = win

        if count < 10:
            w_a[i] = 0.5
            w_b[i] = 0.5
            continue

        inv_c = 1.0 / count
        ma = sum_a * inv_c
        mb = sum_b * inv_c
        va = max(sum_a2 * inv_c - ma * ma, 0.0)
        vb = max(sum_b2 * inv_c - mb * mb, 0.0)
        cov = sum_ab * inv_c - ma * mb
        sa = math.sqrt(va)
        sb = math.sqrt(vb)
        vp_fallback = min(hi_w, max(lo_w, sb / (sa + sb))) if (sa + sb) > 1e-12 else 0.5

        if mode == "vol_parity":
            wa = vp_fallback
        elif mode == "ols_beta":
            # R_pair = w_a * r_a - w_b * r_b, neutral when w_b = beta * w_a, beta = cov(r_a, r_b) / var(r_b)
            if vb > 1e-15 and cov > 0.0:
                beta = cov / vb
                wa = min(hi_w, max(lo_w, 1.0 / (1.0 + beta)))
            else:
                wa = vp_fallback
        elif mode == "min_var":
            # Exact analytical minimum-variance hedge on unit simplex:
            # argmin_w Var(w*r_a - (1-w)*r_b) = (var_b + cov) / (var_a + var_b + 2*cov)
            denom = va + vb + 2.0 * cov
            if denom > 1e-15:
                wa = min(hi_w, max(lo_w, (vb + cov) / denom))
            else:
                wa = vp_fallback
        else:  # tls_pca: symmetric orthogonal regression slope beta_tls (invariant to swapping legs A <-> B)
            if cov > 1e-15:
                diff = vb - va
                disc = math.sqrt(diff * diff + 4.0 * cov * cov)
                beta_tls = (diff + disc) / (2.0 * cov)  # slope of r_b on r_a
                if math.isfinite(beta_tls) and beta_tls > 0.0:
                    wa = min(hi_w, max(lo_w, beta_tls / (1.0 + beta_tls)))
                else:
                    wa = vp_fallback
            else:
                wa = vp_fallback

        w_a[i] = wa
        w_b[i] = 1.0 - wa

    return w_a, w_b


def compute_causal_pair_diagnostics(
    pair: PairSeries,
    w_a: Sequence[float],
    w_b: Sequence[float],
    window: int = DEFAULT_GSR_SIZE_WINDOW,
) -> tuple[list[float], list[float]]:
    """Compute strictly causal rolling hedged pair annualized vol (%) and XAU-XAG return correlation.

    Both arrays at index ``i`` depend ONLY on bars ``0..i`` (zero lookahead).
    """
    n = len(pair)
    win = max(10, int(window))
    # Metals trade ~252 trading days x ~23h/day (~5796 1h bars/yr).
    bars_per_year = 252.0 if pair.tf_ms >= DAY_MS else (252.0 * (23.0 * HOUR_MS / float(pair.tf_ms)))
    ann_mult = math.sqrt(max(1.0, bars_per_year)) * 100.0

    vol_ann = [0.0] * n
    corr_ab = [0.0] * n
    if n < 3:
        return vol_ann, corr_ab

    ac, bc = pair.a_c, pair.b_c
    ra = [0.0] * n
    rb = [0.0] * n
    rp = [0.0] * n
    for i in range(1, n):
        ra[i] = math.log(ac[i] / ac[i - 1])
        rb[i] = math.log(bc[i] / bc[i - 1])
        # Use bar i-1 weights so rp[i] is the true causal hedged pair return realized at bar i
        rp[i] = w_a[i - 1] * ra[i] - w_b[i - 1] * rb[i]

    sa = sb = sa2 = sb2 = sab = 0.0
    sp = sp2 = 0.0
    cnt = 0
    for i in range(1, n):
        x, y, p_r = ra[i], rb[i], rp[i]
        sa += x
        sb += y
        sa2 += x * x
        sb2 += y * y
        sab += x * y
        sp += p_r
        sp2 += p_r * p_r
        cnt += 1
        if cnt > win:
            ox, oy, op = ra[i - win], rb[i - win], rp[i - win]
            sa -= ox
            sb -= oy
            sa2 -= ox * ox
            sb2 -= oy * oy
            sab -= ox * oy
            sp -= op
            sp2 -= op * op
            cnt = win
        if cnt < 10:
            continue
        inv_c = 1.0 / cnt
        ma = sa * inv_c
        mb = sb * inv_c
        mp = sp * inv_c
        va = max(sa2 * inv_c - ma * ma, 0.0)
        vb = max(sb2 * inv_c - mb * mb, 0.0)
        vp = max(sp2 * inv_c - mp * mp, 0.0)
        vol_ann[i] = math.sqrt(vp) * ann_mult
        denom = math.sqrt(va * vb)
        if denom > 1e-15:
            corr_ab[i] = max(-1.0, min(1.0, (sab * inv_c - ma * mb) / denom))

    return vol_ann, corr_ab


def compute_causal_size_scalars(
    pair: PairSeries,
    w_a: Sequence[float],
    w_b: Sequence[float],
    *,
    size_mode: str = DEFAULT_GSR_SIZE_MODE,
    size_window: int = DEFAULT_GSR_SIZE_WINDOW,
    target_vol_ann: float = DEFAULT_GSR_TARGET_VOL_ANN,
    min_size: float = DEFAULT_GSR_MIN_SIZE,
) -> list[float]:
    """Compute strictly causal pre-drawdown gross-exposure scale factors ``s[i] in [min_size, 1.0]``."""
    sm = str(size_mode or DEFAULT_GSR_SIZE_MODE).strip().lower()
    if sm not in SIZE_MODES:
        raise ValueError(f"unknown size_mode {size_mode!r}; expected one of {SIZE_MODES}")
    n = len(pair)
    if sm == "fixed_1x" or n < 3:
        return [1.0] * n

    lo = max(0.05, min(1.0, float(min_size)))
    tgt = max(1.0, float(target_vol_ann))
    vol_ann, corr_ab = compute_causal_pair_diagnostics(pair, w_a, w_b, window=size_window)
    out = [1.0] * n
    for i in range(n):
        v = vol_ann[i]
        if v <= 1e-9:
            out[i] = 1.0
            continue
        vol_scale = min(1.0, max(lo, tgt / v))
        if sm == "corr_vol_damp":
            # Dampen gross size smoothly when Gold-Silver correlation decays below 0.85 toward 0.45 floor
            c = corr_ab[i]
            corr_mult = min(1.0, max(0.20, (c - 0.45) / (0.85 - 0.45)))
            out[i] = min(1.0, max(lo, vol_scale * corr_mult))
        else:  # vol_target or dd_throttle (dd_throttle applies causal equity DD factor inside loop)
            out[i] = vol_scale
    return out


# ---------------------------------------------------------------------------
# Native Venue-Agnostic 2-Leg Gold/Silver Strategy Families
# ---------------------------------------------------------------------------

def _p2(p: dict[str, Any], key: str, default: float, cast: type = float) -> Any:
    val = p.get(key, default)
    if isinstance(val, bool):
        raise AlphaSpecError(f"invalid boolean for numeric parameter {key!r}")
    try:
        out = cast(val)
    except (TypeError, ValueError) as exc:
        raise AlphaSpecError(f"invalid value for {key!r}: {val!r}") from exc
    if isinstance(out, float) and not math.isfinite(out):
        raise AlphaSpecError(f"non-finite value for {key!r}: {val!r}")
    return out


def _mask_dir2(pos: list[int], allow_long: bool, allow_short: bool) -> list[int]:
    if allow_long and allow_short:
        return pos
    if allow_long:
        return [1 if x > 0 else 0 for x in pos]
    if allow_short:
        return [-1 if x < 0 else 0 for x in pos]
    return [0] * len(pos)


def _rolling_ols_coint_resid(pair: PairSeries, win: int) -> tuple[list[float], list[float], list[float]]:
    """Causal rolling OLS on centered log prices ``y = a + b*x + e`` -> ``(resid, beta, corr_ret)``."""
    n = len(pair)
    if n == 0:
        return [], [], []
    ac, bc = pair.a_c, pair.b_c
    a0 = max(ac[0], 1e-12)
    b0 = max(bc[0], 1e-12)
    ys = [math.log(max(ac[i], 1e-12) / a0) for i in range(n)]
    xs = [math.log(max(bc[i], 1e-12) / b0) for i in range(n)]
    ra = [0.0] + [ys[i] - ys[i - 1] for i in range(1, n)]
    rb = [0.0] + [xs[i] - xs[i - 1] for i in range(1, n)]

    resid = [0.0] * n
    betas = [0.55] * n
    corrs = [0.0] * n

    sx = sy = sxx = sxy = 0.0
    sra = srb = sra2 = srb2 = srab = 0.0
    cnt = 0
    for i in range(n):
        x, y = xs[i], ys[i]
        sx += x
        sy += y
        sxx += x * x
        sxy += x * y
        if i >= 1:
            sra += ra[i]
            srb += rb[i]
            sra2 += ra[i] * ra[i]
            srb2 += rb[i] * rb[i]
            srab += ra[i] * rb[i]
        cnt += 1
        if cnt > win:
            ox, oy = xs[i - win], ys[i - win]
            sx -= ox
            sy -= oy
            sxx -= ox * ox
            sxy -= ox * oy
            if i - win >= 1:
                ora, orb = ra[i - win], rb[i - win]
                sra -= ora
                srb -= orb
                sra2 -= ora * ora
                srb2 -= orb * orb
                srab -= ora * orb
            cnt = win
        if cnt < max(15, win // 2):
            continue
        inv_c = 1.0 / cnt
        mx = sx * inv_c
        my = sy * inv_c
        vx = max(sxx * inv_c - mx * mx, 0.0)
        cov_xy = sxy * inv_c - mx * my
        beta = (cov_xy / vx) if vx > 1e-15 else 0.55
        beta = max(0.10, min(2.0, beta))
        alpha = my - beta * mx
        betas[i] = beta
        resid[i] = y - (alpha + beta * x)

        rcnt = min(i, win)
        if rcnt >= 10:
            ir = 1.0 / rcnt
            mra = sra * ir
            mrb = srb * ir
            vra = max(sra2 * ir - mra * mra, 0.0)
            vrb = max(srb2 * ir - mrb * mrb, 0.0)
            den = math.sqrt(vra * vrb)
            if den > 1e-15:
                corrs[i] = max(-1.0, min(1.0, (srab * ir - mra * mrb) / den))

    return resid, betas, corrs


def sig_gsr_coint_residual(
    pair: PairSeries,
    p: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """2-Leg Venue-Agnostic Dynamic Beta-Adjusted Cointegration Residual Mean Reversion.

    Computes ``e_t = log(XAU_t/XAU_0) - (alpha_t + beta_t * log(XAG_t/XAG_0))`` via either a
    2D Kalman Filter (``estimator="kalman"``) or Rolling OLS (``estimator="ols"``), avoiding the
    static beta=1 bias of raw ``XAU/XAG``. Optionally gates entries on causal return correlation
    (``min_corr``) and causal AR(1) OU stationarity (``max_halflife``).
    """
    est = str(p.get("estimator", "ols")).strip().lower()
    win = _p2(p, "window", 72, int)
    z_entry = _p2(p, "z_entry", 2.0)
    z_exit = _p2(p, "z_exit", 0.2)
    z_stop = _p2(p, "z_stop", 0.0)
    min_corr = _p2(p, "min_corr", 0.55)
    max_hl = _p2(p, "max_halflife", 0.0)
    max_hold = _p2(p, "max_hold", 0, int)
    q_beta = _p2(p, "q_beta", 2e-6)
    r_obs = _p2(p, "r_obs", 5e-3)
    if est not in {"kalman", "ols"}:
        raise AlphaSpecError(f"unknown gsr_coint_residual estimator {est!r}; expected 'kalman' or 'ols'")
    if win < 20 or z_entry <= 0.0 or z_exit < -1.0 or z_stop < 0.0 or max_hl < 0.0 or max_hold < 0:
        raise AlphaSpecError("invalid gsr_coint_residual parameters")
    if z_stop > 0.0 and z_stop <= z_entry:
        raise AlphaSpecError("gsr_coint_residual requires z_stop > z_entry when set")
    if not (-1.0 <= min_corr <= 0.99):
        raise AlphaSpecError("gsr_coint_residual min_corr must be in [-1.0, 0.99]")

    n = len(pair)
    if n < win + 5:
        return [0] * n

    # Causal rolling XAU-XAG return correlation (shared across both estimators)
    _, _, corrs = _rolling_ols_coint_resid(pair, win)
    if est == "kalman":
        _, _, resid, _ = _kalman_2d_log_coint(pair, q_alpha=q_beta * 0.5, q_beta=q_beta, r_obs=r_obs, init_beta=0.55)
    else:
        resid, _, _ = _rolling_ols_coint_resid(pair, win)

    out = [0] * n
    pos = 0
    held = 0
    stopped_dir = 0

    # O(N) rolling stats on resid for both Z-score and AR(1) OU half-life
    sx = sy = sxx = sxy = syy = 0.0
    cnt = 0
    for i in range(1, n):
        x = resid[i - 1]
        y = resid[i]
        sx += x
        sy += y
        sxx += x * x
        sxy += x * y
        syy += y * y
        cnt += 1
        if cnt > win:
            ox = resid[i - win - 1]
            oy = resid[i - win]
            sx -= ox
            sy -= oy
            sxx -= ox * ox
            sxy -= ox * oy
            syy -= oy * oy
            cnt = win
        if cnt < win:
            continue

        inv_c = 1.0 / cnt
        mx = sx * inv_c
        my = sy * inv_c
        vx = max(sxx * inv_c - mx * mx, 0.0)
        vy = max(syy * inv_c - my * my, 0.0)
        sd = math.sqrt(vy)
        if sd <= 1e-12:
            continue
        z = (y - my) / sd

        is_stat = True
        ou_ok = True
        if max_hl > 0.0:
            if vx <= 1e-15:
                is_stat = False
                ou_ok = False
            else:
                phi = (sxy * inv_c - mx * my) / vx
                is_stat = 0.0 < phi < 0.995
                hl = (-math.log(2.0) / math.log(phi)) if is_stat else 1e9
                ou_ok = is_stat and (1.5 <= hl <= max_hl)

        corr_ok = corrs[i] >= min_corr
        if stopped_dir != 0 and abs(z) < max(0.5, z_exit):
            stopped_dir = 0

        if pos != 0:
            held += 1
            if max_hold > 0 and held >= max_hold:
                pos = 0
                held = 0
            elif max_hl > 0.0 and not is_stat:
                pos = 0
                held = 0
            elif z_stop > 0.0 and ((pos == 1 and z <= -z_stop) or (pos == -1 and z >= z_stop)):
                stopped_dir = pos
                pos = 0
                held = 0
            elif (pos == 1 and z >= -z_exit) or (pos == -1 and z <= z_exit):
                pos = 0
                held = 0

        if pos == 0 and corr_ok and ou_ok:
            if allow_long and stopped_dir != 1 and z <= -z_entry:
                pos = 1
                held = 0
            elif allow_short and stopped_dir != -1 and z >= z_entry:
                pos = -1
                held = 0
        out[i] = pos

    return _mask_dir2(out, allow_long, allow_short)


def sig_gsr_regime_switch(
    pair: PairSeries,
    p: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """2-Leg Venue-Agnostic Structural Regime Switcher (Cointegrated Reversion vs Shock Flat/Trend).

    Monitors causal rolling XAU-XAG return correlation ``corr`` and causal Gold-Silver spread
    volatility shock ratio ``vol_short / vol_long``:
      * Cointegrated & calm regime (``corr >= corr_min`` and ``vol_ratio <= vol_shock_max``):
        executes 2D Kalman cointegration residual mean reversion.
      * Decoupled / macro-shock regime: immediately disables mean reversion and either goes
        flat (``shock_mode="flat"``) or flips to causal log-ratio EMA trend following
        (``shock_mode="trend"``) to avoid cointegration-breakdown drawdowns.
    """
    win = _p2(p, "window", 60, int)
    z_entry = _p2(p, "z_entry", 1.9)
    z_exit = _p2(p, "z_exit", 0.2)
    corr_min = _p2(p, "corr_min", 0.65)
    vol_shock_max = _p2(p, "vol_shock_max", 1.8)
    fast_ema = _p2(p, "fast_ema", 10, int)
    slow_ema = _p2(p, "slow_ema", 36, int)
    shock_mode = str(p.get("shock_mode", "flat")).strip().lower()
    est = str(p.get("estimator", "ols")).strip().lower()
    if shock_mode not in {"flat", "trend"}:
        raise AlphaSpecError(f"unknown gsr_regime_switch shock_mode {shock_mode!r}; expected 'flat' or 'trend'")
    if est not in {"ols", "kalman"}:
        raise AlphaSpecError(f"unknown gsr_regime_switch estimator {est!r}; expected 'ols' or 'kalman'")
    if win < 20 or z_entry <= 0.0 or vol_shock_max <= 1.0 or fast_ema < 2 or slow_ema <= fast_ema:
        raise AlphaSpecError("invalid gsr_regime_switch parameters")

    n = len(pair)
    if n < max(win, slow_ema) + 5:
        return [0] * n

    ols_resid, _, corrs = _rolling_ols_coint_resid(pair, win)
    if est == "kalman":
        _, _, resid, _ = _kalman_2d_log_coint(pair, q_alpha=1e-6, q_beta=2e-6, r_obs=5e-3, init_beta=0.55)
    else:
        resid = ols_resid

    # Causal log-ratio EMAs for shock trend mode
    ac, bc = pair.a_c, pair.b_c
    log_r = [math.log(max(ac[i], 1e-12) / max(bc[i], 1e-12)) for i in range(n)]
    af = 2.0 / (fast_ema + 1.0)
    as_ = 2.0 / (slow_ema + 1.0)
    ef = [log_r[0]] * n
    es = [log_r[0]] * n
    for i in range(1, n):
        ef[i] = af * log_r[i] + (1.0 - af) * ef[i - 1]
        es[i] = as_ * log_r[i] + (1.0 - as_) * es[i - 1]

    # Causal short vs long spread return volatility ratio
    d_lr = [0.0] + [abs(log_r[i] - log_r[i - 1]) for i in range(1, n)]
    short_w = max(8, win // 4)
    long_w = max(win * 2, 40)

    out = [0] * n
    pos = 0
    mode_state = 0  # 0=none, 1=reversion, 2=trend
    sr = sr2 = 0.0
    s_short = s_long = 0.0
    cnt_r = cnt_s = cnt_l = 0
    warmup = max(win, slow_ema)

    for i in range(n):
        e = resid[i]
        sr += e
        sr2 += e * e
        cnt_r += 1
        if cnt_r > win:
            oe = resid[i - win]
            sr -= oe
            sr2 -= oe * oe
            cnt_r = win

        s_short += d_lr[i]
        cnt_s += 1
        if cnt_s > short_w:
            s_short -= d_lr[i - short_w]
            cnt_s = short_w

        s_long += d_lr[i]
        cnt_l += 1
        if cnt_l > long_w:
            s_long -= d_lr[i - long_w]
            cnt_l = long_w

        if i < warmup or cnt_r < win:
            continue

        mu = sr / cnt_r
        sd = math.sqrt(max(sr2 / cnt_r - mu * mu, 0.0))
        if sd <= 1e-12:
            continue
        z = (e - mu) / sd
        vol_s = s_short / max(1, cnt_s)
        vol_l = s_long / max(1, cnt_l)
        vol_ratio = (vol_s / vol_l) if vol_l > 1e-12 else 1.0

        coint_calm = (corrs[i] >= corr_min) and (vol_ratio <= vol_shock_max)
        if coint_calm:
            # Exiting any shock-trend leg cleanly on return to calm regime
            if mode_state == 2:
                pos = 0
                mode_state = 0
            if pos != 0 and ((pos == 1 and z >= -z_exit) or (pos == -1 and z <= z_exit)):
                pos = 0
                mode_state = 0
            if pos == 0:
                if allow_long and z <= -z_entry:
                    pos = 1
                    mode_state = 1
                elif allow_short and z >= z_entry:
                    pos = -1
                    mode_state = 1
        else:
            # Cointegration broken or vol shock -> kill any open mean-reversion leg immediately
            if mode_state == 1:
                pos = 0
                mode_state = 0
            if shock_mode == "flat":
                pos = 0
                mode_state = 0
            else:
                diff_ema = ef[i] - es[i]
                if pos == 1 and diff_ema < 0.0:
                    pos = 0
                    mode_state = 0
                elif pos == -1 and diff_ema > 0.0:
                    pos = 0
                    mode_state = 0
                if pos == 0:
                    if allow_long and diff_ema > 0.0:
                        pos = 1
                        mode_state = 2
                    elif allow_short and diff_ema < 0.0:
                        pos = -1
                        mode_state = 2
        out[i] = pos

    return _mask_dir2(out, allow_long, allow_short)


def sig_gsr_shock_overreaction(
    pair: PairSeries,
    p: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """2-Leg Venue-Agnostic Lead-Lag & Silver Beta-Excess Overreaction Reversion.

    Measures multi-bar cumulative Silver excess return beyond its causal beta response to Gold:
        ``u_t = r_XAG(L) - beta_{t-L} * r_XAU(L)``
    When Silver overshoots upward (``z_u >= z_entry``) while Gold-Silver correlation holds
    (``corr >= min_corr``), enters Long GSR (+1: Long XAU / Short XAG) to harvest the pullback;
    symmetrically enters Short GSR (-1) on Silver panic undershoots.
    """
    shock_bars = _p2(p, "shock_bars", 3, int)
    win = _p2(p, "window", 72, int)
    z_entry = _p2(p, "z_entry", 2.2)
    z_exit = _p2(p, "z_exit", 0.3)
    min_corr = _p2(p, "min_corr", 0.55)
    max_hold = _p2(p, "max_hold", 18, int)
    if shock_bars < 1 or shock_bars > 24 or win < 20 or z_entry <= 0.0 or max_hold < 1:
        raise AlphaSpecError("invalid gsr_shock_overreaction parameters")

    n = len(pair)
    if n < win + shock_bars + 5:
        return [0] * n

    ac, bc = pair.a_c, pair.b_c
    ra = [0.0] + [math.log(max(ac[i], 1e-12) / max(ac[i - 1], 1e-12)) for i in range(1, n)]
    rb = [0.0] + [math.log(max(bc[i], 1e-12) / max(bc[i - 1], 1e-12)) for i in range(1, n)]

    # Causal rolling beta of Silver on Gold (beta_ba = cov(ra, rb) / var(ra)) & correlation
    beta_ba = [1.7] * n
    corrs = [0.0] * n
    sa = sb = sa2 = sb2 = sab = 0.0
    cnt = 0
    for i in range(1, n):
        x, y = ra[i], rb[i]
        sa += x
        sb += y
        sa2 += x * x
        sb2 += y * y
        sab += x * y
        cnt += 1
        if cnt > win:
            ox, oy = ra[i - win], rb[i - win]
            sa -= ox
            sb -= oy
            sa2 -= ox * ox
            sb2 -= oy * oy
            sab -= ox * oy
            cnt = win
        if cnt < 15:
            continue
        inv_c = 1.0 / cnt
        ma = sa * inv_c
        mb = sb * inv_c
        va = max(sa2 * inv_c - ma * ma, 0.0)
        vb = max(sb2 * inv_c - mb * mb, 0.0)
        cov = sab * inv_c - ma * mb
        if va > 1e-15 and cov > 0.0:
            beta_ba[i] = max(0.5, min(3.5, cov / va))
        den = math.sqrt(va * vb)
        if den > 1e-15:
            corrs[i] = max(-1.0, min(1.0, cov / den))

    # Multi-bar cumulative Silver excess return u[i]
    u_arr = [0.0] * n
    for i in range(shock_bars, n):
        cum_a = math.log(max(ac[i], 1e-12) / max(ac[i - shock_bars], 1e-12))
        cum_b = math.log(max(bc[i], 1e-12) / max(bc[i - shock_bars], 1e-12))
        b_lag = beta_ba[i - shock_bars]
        u_arr[i] = cum_b - b_lag * cum_a

    # Rolling Z-score of u_arr
    out = [0] * n
    pos = 0
    held = 0
    su = su2 = 0.0
    ucnt = 0
    for i in range(shock_bars, n):
        u = u_arr[i]
        su += u
        su2 += u * u
        ucnt += 1
        if ucnt > win:
            ou = u_arr[i - win]
            su -= ou
            su2 -= ou * ou
            ucnt = win
        if ucnt < win:
            continue
        mu = su / ucnt
        sd = math.sqrt(max(su2 / ucnt - mu * mu, 0.0))
        if sd <= 1e-12:
            continue
        z_u = (u - mu) / sd

        if pos != 0:
            held += 1
            if held >= max_hold:
                pos = 0
                held = 0
            elif (pos == 1 and z_u <= z_exit) or (pos == -1 and z_u >= -z_exit):
                pos = 0
                held = 0

        if pos == 0 and corrs[i] >= min_corr:
            # Positive z_u -> Silver overshot UP relative to Gold -> Long GSR (+1: Long XAU / Short XAG)
            if allow_long and z_u >= z_entry:
                pos = 1
                held = 0
            elif allow_short and z_u <= -z_entry:
                pos = -1
                held = 0
        out[i] = pos

    return _mask_dir2(out, allow_long, allow_short)


def sig_gsr_vol_spread_divergence(
    pair: PairSeries,
    p: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """2-Leg Venue-Agnostic Cross-Leg Volatility Ratio & Beta-Neutral Momentum Divergence.

    Tracks causal log volatility ratio ``V_t = log(vol_XAG / vol_XAU)`` standardized over
    ``vol_z_window``, paired with beta-neutral relative return momentum ``M_t``.
      * ``mode="fade_blowoff"``: when Silver vol spikes abnormally (``z_v >= vol_z_entry``)
        and Silver has stretched relative to Gold, fades crowded Silver excess (Long GSR on
        upward Silver blow-off, Short GSR on capitulation).
      * ``mode="breakout"``: rides GSR breakouts confirmed by expanding cross-leg vol divergence.
    """
    vol_win = _p2(p, "vol_window", 24, int)
    z_win = _p2(p, "z_window", 72, int)
    mom_win = _p2(p, "mom_window", 24, int)
    vol_z_entry = _p2(p, "vol_z_entry", 1.5)
    mom_z_entry = _p2(p, "mom_z_entry", 1.2)
    max_hold = _p2(p, "max_hold", 24, int)
    mode = str(p.get("mode", "fade_blowoff")).strip().lower()
    if mode not in {"fade_blowoff", "breakout"}:
        raise AlphaSpecError(f"unknown gsr_vol_spread_divergence mode {mode!r}")
    if vol_win < 8 or z_win < 20 or mom_win < 6 or vol_z_entry <= 0.0 or mom_z_entry <= 0.0 or max_hold < 1:
        raise AlphaSpecError("invalid gsr_vol_spread_divergence parameters")

    n = len(pair)
    if n < max(vol_win, mom_win) + z_win + 5:
        return [0] * n

    ac, bc = pair.a_c, pair.b_c
    ra = [0.0] + [math.log(max(ac[i], 1e-12) / max(ac[i - 1], 1e-12)) for i in range(1, n)]
    rb = [0.0] + [math.log(max(bc[i], 1e-12) / max(bc[i - 1], 1e-12)) for i in range(1, n)]

    # Causal rolling log(vol_XAG / vol_XAU) and beta-neutral relative return
    vr_arr = [0.0] * n
    rel_arr = [0.0] * n
    sa = sb = sa2 = sb2 = 0.0
    cnt_v = 0
    for i in range(1, n):
        x, y = ra[i], rb[i]
        sa += x
        sb += y
        sa2 += x * x
        sb2 += y * y
        cnt_v += 1
        if cnt_v > vol_win:
            ox, oy = ra[i - vol_win], rb[i - vol_win]
            sa -= ox
            sb -= oy
            sa2 -= ox * ox
            sb2 -= oy * oy
            cnt_v = vol_win
        if cnt_v >= vol_win:
            inv_v = 1.0 / cnt_v
            ma = sa * inv_v
            mb = sb * inv_v
            sd_a = math.sqrt(max(sa2 * inv_v - ma * ma, 1e-14))
            sd_b = math.sqrt(max(sb2 * inv_v - mb * mb, 1e-14))
            vr_arr[i] = math.log(sd_b / sd_a)
            if i >= mom_win:
                ca = math.log(max(ac[i], 1e-12) / max(ac[i - mom_win], 1e-12))
                cb = math.log(max(bc[i], 1e-12) / max(bc[i - mom_win], 1e-12))
                # Vol-normalized relative momentum: positive => Gold outperforming Silver
                rel_arr[i] = (ca / sd_a) - (cb / sd_b)

    out = [0] * n
    pos = 0
    held = 0
    sv = sv2 = sm = sm2 = 0.0
    zcnt = 0
    start_i = max(vol_win, mom_win)
    for i in range(start_i, n):
        v = vr_arr[i]
        m = rel_arr[i]
        sv += v
        sv2 += v * v
        sm += m
        sm2 += m * m
        zcnt += 1
        if zcnt > z_win:
            ov = vr_arr[i - z_win]
            om = rel_arr[i - z_win]
            sv -= ov
            sv2 -= ov * ov
            sm -= om
            sm2 -= om * om
            zcnt = z_win
        if zcnt < z_win:
            continue
        mv = sv / zcnt
        sdv = math.sqrt(max(sv2 / zcnt - mv * mv, 0.0))
        mm = sm / zcnt
        sdm = math.sqrt(max(sm2 / zcnt - mm * mm, 0.0))
        if sdv <= 1e-12 or sdm <= 1e-12:
            continue
        z_v = (v - mv) / sdv
        z_m = (m - mm) / sdm  # positive => Gold outperformed Silver; negative => Silver outperformed Gold

        if pos != 0:
            held += 1
            if held >= max_hold:
                pos = 0
                held = 0
            elif mode == "fade_blowoff":
                if (pos == 1 and z_m >= 0.0) or (pos == -1 and z_m <= 0.0):
                    pos = 0
                    held = 0
            else:
                if (pos == 1 and z_m < 0.0) or (pos == -1 and z_m > 0.0):
                    pos = 0
                    held = 0

        if pos == 0 and z_v >= vol_z_entry:
            if mode == "fade_blowoff":
                # Silver vol exploded & Silver stretched up (z_m <= -mom_z_entry) -> fade via Long GSR (+1)
                if allow_long and z_m <= -mom_z_entry:
                    pos = 1
                    held = 0
                elif allow_short and z_m >= mom_z_entry:
                    pos = -1
                    held = 0
            else:
                # Vol divergence + relative breakout confirmation
                if allow_long and z_m >= mom_z_entry:
                    pos = 1
                    held = 0
                elif allow_short and z_m <= -mom_z_entry:
                    pos = -1
                    held = 0
        out[i] = pos

    return _mask_dir2(out, allow_long, allow_short)


def _causal_pair_log_ratio_and_tr(pair: PairSeries) -> tuple[list[float], list[float]]:
    """Return strictly causal log(XAU/XAG) close series and synchronous intrabar log True Range."""
    n = len(pair)
    lr = [0.0] * n
    tr = [0.0] * n
    ao, ah, al, ac = pair.a_o, pair.a_h, pair.a_l, pair.a_c
    bo, bh, bl, bc = pair.b_o, pair.b_h, pair.b_l, pair.b_c
    for i in range(n):
        ro = math.log(max(ao[i], 1e-12) / max(bo[i], 1e-12))
        rc = math.log(max(ac[i], 1e-12) / max(bc[i], 1e-12))
        rh = math.log(max(ah[i], 1e-12) / max(bh[i], 1e-12))
        rl = math.log(max(al[i], 1e-12) / max(bl[i], 1e-12))
        hi = max(ro, rc, rh, rl)
        lo = min(ro, rc, rh, rl)
        lr[i] = rc
        if i == 0:
            tr[i] = hi - lo
        else:
            prev = lr[i - 1]
            tr[i] = max(hi - lo, abs(hi - prev), abs(lo - prev))
    return lr, tr


def _causal_ab_return_corr(pair: PairSeries, window: int) -> list[float]:
    """Return strictly causal rolling Pearson correlation of XAU and XAG log returns."""
    n = len(pair)
    win = max(10, int(window))
    corrs = [0.0] * n
    if n < 3:
        return corrs
    ac, bc = pair.a_c, pair.b_c
    ra = [0.0] * n
    rb = [0.0] * n
    for i in range(1, n):
        ra[i] = math.log(max(ac[i], 1e-12) / max(ac[i - 1], 1e-12))
        rb[i] = math.log(max(bc[i], 1e-12) / max(bc[i - 1], 1e-12))
    sa = sb = sa2 = sb2 = sab = 0.0
    cnt = 0
    for i in range(1, n):
        x, y = ra[i], rb[i]
        sa += x
        sb += y
        sa2 += x * x
        sb2 += y * y
        sab += x * y
        cnt += 1
        if cnt > win:
            ox, oy = ra[i - win], rb[i - win]
            sa -= ox
            sb -= oy
            sa2 -= ox * ox
            sb2 -= oy * oy
            sab -= ox * oy
            cnt = win
        if cnt >= 10:
            ic = 1.0 / cnt
            ma = sa * ic
            mb = sb * ic
            va = max(sa2 * ic - ma * ma, 0.0)
            vb = max(sb2 * ic - mb * mb, 0.0)
            denom = math.sqrt(va * vb)
            if denom > 1e-15:
                corrs[i] = max(-1.0, min(1.0, (sab * ic - ma * mb) / denom))
    return corrs


def sig_gsr_squeeze_breakout(
    pair: PairSeries,
    params: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """Volatility Compression / BB-Keltner Squeeze Breakout on causal log(XAU/XAG)."""
    win = _p2(params, "window", 20, int)
    bb_mult = _p2(params, "bb_mult", 2.0)
    kc_mult = _p2(params, "kc_mult", 1.5)
    min_sq = _p2(params, "min_squeeze", 4, int)
    mom_win = _p2(params, "mom_window", 12, int)
    exit_bars = _p2(params, "exit_bars", 24, int)
    if win < 8 or bb_mult <= 0.0 or kc_mult <= 0.0 or min_sq < 1 or mom_win < 3 or exit_bars < 2:
        raise AlphaSpecError("invalid gsr_squeeze_breakout parameters")

    n = len(pair)
    out = [0] * n
    if n < max(win, mom_win) + 5:
        return out
    lr, tr = _causal_pair_log_ratio_and_tr(pair)

    s1 = s2 = str_sum = smom = 0.0
    cnt = mcnt = 0
    sq_streak = 0
    recent_sq = 0
    pos = 0
    held = 0
    for i in range(n):
        v = lr[i]
        tv = tr[i]
        s1 += v
        s2 += v * v
        str_sum += tv
        cnt += 1
        if cnt > win:
            ov = lr[i - win]
            s1 -= ov
            s2 -= ov * ov
            str_sum -= tr[i - win]
            cnt = win
        smom += v
        mcnt += 1
        if mcnt > mom_win:
            smom -= lr[i - mom_win]
            mcnt = mom_win
        if cnt < win or mcnt < mom_win:
            continue

        mean_v = s1 / cnt
        sd_v = math.sqrt(max(s2 / cnt - mean_v * mean_v, 0.0))
        atr_v = str_sum / cnt
        mom = v - (smom / mcnt)
        sq_on = (bb_mult * sd_v) < (kc_mult * atr_v)
        if sq_on:
            sq_streak += 1
            recent_sq = sq_streak
        else:
            if sq_streak > 0:
                recent_sq = sq_streak
            sq_streak = 0

        if pos != 0:
            held += 1
            if held >= exit_bars or (pos == 1 and mom <= 0.0) or (pos == -1 and mom >= 0.0):
                pos = 0
                held = 0

        if pos == 0 and (not sq_on) and recent_sq >= min_sq and sd_v > 1e-12:
            if allow_long and mom > 0.25 * sd_v:
                pos = 1
                held = 0
                recent_sq = 0
            elif allow_short and mom < -0.25 * sd_v:
                pos = -1
                held = 0
                recent_sq = 0
        out[i] = pos
    return _mask_dir2(out, allow_long, allow_short)


def _compute_macro_percentile_arrays(
    pair: PairSeries,
    window: int,
    min_corr: float,
) -> tuple[list[float], list[bool], list[bool]]:
    """Compute strictly causal rolling empirical CDF score z_val in [-3, +3] and coupling gate."""
    n = len(pair)
    lr, _ = _causal_pair_log_ratio_and_tr(pair)
    corrs = _causal_ab_return_corr(pair, min(window, 72))
    z_arr = [0.0] * n
    valid = [False] * n
    ok = [False] * n
    sorted_win: list[float] = []
    for i in range(n):
        v = lr[i]
        bisect.insort(sorted_win, v)
        if len(sorted_win) > window:
            old_v = lr[i - window]
            del_idx = bisect.bisect_left(sorted_win, old_v)
            if del_idx < len(sorted_win):
                sorted_win.pop(del_idx)
        if len(sorted_win) < window:
            continue
        # Causal empirical CDF rank using midpoint rank
        lo_i = bisect.bisect_left(sorted_win, v)
        hi_i = bisect.bisect_right(sorted_win, v)
        pct = 0.5 * (lo_i + hi_i) / float(len(sorted_win))
        z_arr[i] = (pct - 0.5) * 6.0  # -3.0 at 0th percentile .. +3.0 at 100th percentile
        valid[i] = True
        ok[i] = corrs[i] >= min_corr
    return z_arr, valid, ok


def sig_gsr_macro_percentile_grid(
    pair: PairSeries,
    params: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """Macro Structural Value-Zone Percentile Grid on rolling empirical CDF of log(XAU/XAG)."""
    win = _p2(params, "window", 240, int)
    entry_pct = _p2(params, "entry_pct", 0.15)
    exit_pct = _p2(params, "exit_pct", 0.48)
    min_corr = _p2(params, "min_corr", 0.45)
    max_hold = _p2(params, "max_hold", 0, int)
    if win < 30 or not (0.02 <= entry_pct < 0.45) or not (entry_pct < exit_pct <= 0.55) or max_hold < 0:
        raise AlphaSpecError("invalid gsr_macro_percentile_grid parameters")

    z_entry = (0.5 - entry_pct) * 6.0
    z_exit = max(0.0, (0.5 - exit_pct) * 6.0)
    z_arr, valid, ok = _compute_macro_percentile_arrays(pair, win, min_corr)
    n = len(pair)
    out = [0] * n
    pos = 0
    held = 0
    for i in range(n):
        if not valid[i]:
            continue
        z = z_arr[i]
        if pos != 0:
            held += 1
            if (max_hold > 0 and held >= max_hold) or (pos == 1 and z >= -z_exit) or (pos == -1 and z <= z_exit):
                pos = 0
                held = 0
        if pos == 0 and ok[i]:
            if allow_long and z <= -z_entry:
                pos = 1
                held = 0
            elif allow_short and z >= z_entry:
                pos = -1
                held = 0
        out[i] = pos
    return _mask_dir2(out, allow_long, allow_short)


def sig_gsr_cross_leg_momentum(
    pair: PairSeries,
    params: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """Dual-Leg Volatility-Normalized Relative Strength & Gold-Lead-Silver Catch-Up."""
    mom_win = _p2(params, "mom_window", 24, int)
    vol_win = _p2(params, "vol_window", 48, int)
    entry_th = _p2(params, "entry_th", 1.2)
    exit_th = _p2(params, "exit_th", 0.15)
    lead_th = _p2(params, "lead_th", 1.5)
    lag_max = _p2(params, "lag_max", 0.6)
    max_hold = _p2(params, "max_hold", 24, int)
    mode = str(params.get("mode", "relative_trend")).strip().lower()
    if mode not in {"relative_trend", "laggard_catchup"}:
        raise AlphaSpecError(f"gsr_cross_leg_momentum mode must be relative_trend/laggard_catchup, got {mode!r}")
    if mom_win < 3 or vol_win < 10 or entry_th <= 0.0 or lead_th <= 0.0 or lag_max <= 0.0 or max_hold < 1:
        raise AlphaSpecError("invalid gsr_cross_leg_momentum parameters")

    n = len(pair)
    out = [0] * n
    if n < max(mom_win, vol_win) + 5:
        return out
    ac, bc = pair.a_c, pair.b_c
    ra = [0.0] * n
    rb = [0.0] * n
    for i in range(1, n):
        ra[i] = math.log(max(ac[i], 1e-12) / max(ac[i - 1], 1e-12))
        rb[i] = math.log(max(bc[i], 1e-12) / max(bc[i - 1], 1e-12))

    sa = sa2 = sb = sb2 = 0.0
    cnt = 0
    sqrt_m = math.sqrt(float(mom_win))
    pos = 0
    held = 0
    for i in range(1, n):
        xa, xb = ra[i], rb[i]
        sa += xa
        sa2 += xa * xa
        sb += xb
        sb2 += xb * xb
        cnt += 1
        if cnt > vol_win:
            oxa, oxb = ra[i - vol_win], rb[i - vol_win]
            sa -= oxa
            sa2 -= oxa * oxa
            sb -= oxb
            sb2 -= oxb * oxb
            cnt = vol_win
        if cnt < vol_win or i < mom_win:
            continue
        ma = sa / cnt
        mb = sb / cnt
        sda = math.sqrt(max(sa2 / cnt - ma * ma, 0.0))
        sdb = math.sqrt(max(sb2 / cnt - mb * mb, 0.0))
        if sda <= 1e-12 or sdb <= 1e-12:
            continue
        za = math.log(max(ac[i], 1e-12) / max(ac[i - mom_win], 1e-12)) / (sda * sqrt_m)
        zb = math.log(max(bc[i], 1e-12) / max(bc[i - mom_win], 1e-12)) / (sdb * sqrt_m)
        rel_z = za - zb

        if pos != 0:
            held += 1
            if held >= max_hold:
                pos = 0
                held = 0
            elif mode == "relative_trend":
                if (pos == 1 and rel_z <= exit_th) or (pos == -1 and rel_z >= -exit_th):
                    pos = 0
                    held = 0
            else:
                if (pos == 1 and rel_z >= -exit_th) or (pos == -1 and rel_z <= exit_th):
                    pos = 0
                    held = 0

        if pos == 0:
            if mode == "relative_trend":
                if allow_long and rel_z >= entry_th:
                    pos = 1
                    held = 0
                elif allow_short and rel_z <= -entry_th:
                    pos = -1
                    held = 0
            else:
                # Gold broke out first while Silver lagged -> play Silver catch-up spread convergence
                if allow_short and za >= lead_th and abs(zb) <= lag_max:
                    pos = -1
                    held = 0
                elif allow_long and za <= -lead_th and abs(zb) <= lag_max:
                    pos = 1
                    held = 0
        out[i] = pos
    return _mask_dir2(out, allow_long, allow_short)


def sig_gsr_session_orb(
    pair: PairSeries,
    params: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """Intraday Zero-Swap London / NY Opening Range Breakout & Fade on log(XAU/XAG)."""
    open_h = _p2(params, "open_hour_utc", 7, int)
    or_bars = _p2(params, "or_bars", 4, int)
    eod_h = _p2(params, "eod_hour_utc", 20, int)
    buf_atr = _p2(params, "buffer_atr", 0.15)
    max_hold = _p2(params, "max_hold", 16, int)
    mode = str(params.get("mode", "breakout")).strip().lower()
    if mode not in {"breakout", "fade"}:
        raise AlphaSpecError(f"gsr_session_orb mode must be breakout/fade, got {mode!r}")
    if not (0 <= open_h <= 22) or or_bars < 1 or not (open_h < eod_h <= 23) or buf_atr < 0.0 or max_hold < 1:
        raise AlphaSpecError("invalid gsr_session_orb parameters")

    n = len(pair)
    out = [0] * n
    if n < 30 or pair.tf_ms >= DAY_MS:
        return out
    lr, tr = _causal_pair_log_ratio_and_tr(pair)
    t_ = pair.t

    atr_win = 32
    tr_sum = 0.0
    tr_cnt = 0
    cur_day = -1
    or_count = 0
    or_hi = -1e18
    or_lo = 1e18
    traded_today = False
    pos = 0
    held = 0

    for i in range(n):
        tr_sum += tr[i]
        tr_cnt += 1
        if tr_cnt > atr_win:
            tr_sum -= tr[i - atr_win]
            tr_cnt = atr_win
        atr_v = (tr_sum / tr_cnt) if tr_cnt >= 10 else 0.0

        day_i = t_[i] // DAY_MS
        hour_i = (t_[i] // HOUR_MS) % 24
        if day_i != cur_day:
            cur_day = day_i
            or_count = 0
            or_hi = -1e18
            or_lo = 1e18
            traded_today = False
            pos = 0
            held = 0

        if hour_i >= eod_h:
            pos = 0
            held = 0
            out[i] = 0
            continue

        if hour_i < open_h:
            out[i] = 0
            continue

        if or_count < or_bars:
            or_hi = max(or_hi, lr[i])
            or_lo = min(or_lo, lr[i])
            or_count += 1
            out[i] = 0
            continue

        or_mid = 0.5 * (or_hi + or_lo)
        if pos != 0:
            held += 1
            if held >= max_hold:
                pos = 0
                held = 0
            elif mode == "breakout":
                if (pos == 1 and lr[i] < or_mid) or (pos == -1 and lr[i] > or_mid):
                    pos = 0
                    held = 0
            else:
                if (pos == 1 and lr[i] >= or_mid) or (pos == -1 and lr[i] <= or_mid):
                    pos = 0
                    held = 0

        if pos == 0 and (not traded_today) and atr_v > 1e-12:
            buf = buf_atr * atr_v
            if mode == "breakout":
                if allow_long and lr[i] > or_hi + buf:
                    pos = 1
                    held = 0
                    traded_today = True
                elif allow_short and lr[i] < or_lo - buf:
                    pos = -1
                    held = 0
                    traded_today = True
            else:
                # Fade false breakout when bar shows deceleration back toward range
                if allow_short and lr[i] > or_hi + buf and i > 0 and lr[i] <= lr[i - 1]:
                    pos = -1
                    held = 0
                    traded_today = True
                elif allow_long and lr[i] < or_lo - buf and i > 0 and lr[i] >= lr[i - 1]:
                    pos = 1
                    held = 0
                    traded_today = True
        out[i] = pos
    return _mask_dir2(out, allow_long, allow_short)


def sig_gsr_carry_regime_trend(
    pair: PairSeries,
    params: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """Carry-Aware Asymmetric Regime Trend exploiting metals Long-GSR vs Short-GSR swap asymmetry."""
    fast = _p2(params, "fast", 12, int)
    slow = _p2(params, "slow", 48, int)
    drift_win = _p2(params, "drift_window", 48, int)
    long_tstat = _p2(params, "long_tstat", 1.2)
    short_mult = _p2(params, "short_hurdle_mult", 1.35)
    exit_tstat = _p2(params, "exit_tstat", 0.2)
    max_hold = _p2(params, "max_hold", 0, int)
    if fast < 2 or slow <= fast or drift_win < 12 or long_tstat <= 0.0 or short_mult < 1.0 or max_hold < 0:
        raise AlphaSpecError("invalid gsr_carry_regime_trend parameters")

    n = len(pair)
    out = [0] * n
    if n < max(slow, drift_win) + 5:
        return out
    lr, _ = _causal_pair_log_ratio_and_tr(pair)
    dlr = [0.0] * n
    for i in range(1, n):
        dlr[i] = lr[i] - lr[i - 1]

    af = 2.0 / (fast + 1.0)
    as_ = 2.0 / (slow + 1.0)
    ef = lr[0]
    es = lr[0]
    s1 = s2 = 0.0
    cnt = 0
    sqrt_w = math.sqrt(float(drift_win))
    short_tstat = long_tstat * short_mult
    pos = 0
    held = 0
    for i in range(1, n):
        ef += af * (lr[i] - ef)
        es += as_ * (lr[i] - es)
        d = dlr[i]
        s1 += d
        s2 += d * d
        cnt += 1
        if cnt > drift_win:
            od = dlr[i - drift_win]
            s1 -= od
            s2 -= od * od
            cnt = drift_win
        if i < slow or cnt < drift_win:
            continue
        mu = s1 / cnt
        sd = math.sqrt(max(s2 / cnt - mu * mu, 0.0))
        t_stat = (mu / sd) * sqrt_w if sd > 1e-12 else 0.0

        if pos != 0:
            held += 1
            if max_hold > 0 and held >= max_hold:
                pos = 0
                held = 0
            elif pos == 1 and (ef < es or t_stat < exit_tstat):
                pos = 0
                held = 0
            elif pos == -1 and (ef > es or t_stat > -exit_tstat):
                pos = 0
                held = 0

        if pos == 0:
            if allow_long and ef > es and t_stat >= long_tstat:
                pos = 1
                held = 0
            elif allow_short and ef < es and t_stat <= -short_tstat:
                pos = -1
                held = 0
        out[i] = pos
    return _mask_dir2(out, allow_long, allow_short)


def _compute_nuclear_decay_arrays(
    pair: PairSeries,
    window: int,
    fast_vol_win: int,
    k_crit: float,
    min_hl: float,
    max_hl: float,
) -> tuple[list[float], list[float], list[bool], list[bool], list[bool]]:
    """Nuclear Physics state arrays: z-score, criticality k_eff, valid, subcritical_decay_ok, scram."""
    n = len(pair)
    lr, _ = _causal_pair_log_ratio_and_tr(pair)
    dlr = [0.0] * n
    for i in range(1, n):
        dlr[i] = lr[i] - lr[i - 1]

    z_arr = [0.0] * n
    k_eff_arr = [1.0] * n
    valid = [False] * n
    subcrit_ok = [False] * n
    scram = [False] * n

    sx = sy = sxx = sxy = syy = 0.0
    cnt = 0
    # Slow & fast return variance + fast lag-1 autocorrelation for neutron multiplication factor k_eff
    sd1 = sd2 = 0.0
    scnt = 0
    fd1 = fd2 = fxy = fx = fy = fx2 = fy2 = 0.0
    fcnt = 0
    for i in range(2, n):
        x = lr[i - 1]
        y = lr[i]
        sx += x
        sy += y
        sxx += x * x
        sxy += x * y
        syy += y * y
        cnt += 1
        if cnt > window:
            ox = lr[i - window - 1]
            oy = lr[i - window]
            sx -= ox
            sy -= oy
            sxx -= ox * ox
            sxy -= ox * oy
            syy -= oy * oy
            cnt = window

        d_cur = dlr[i]
        d_prev = dlr[i - 1]
        sd1 += d_cur
        sd2 += d_cur * d_cur
        scnt += 1
        if scnt > window:
            od = dlr[i - window]
            sd1 -= od
            sd2 -= od * od
            scnt = window

        fd1 += d_cur
        fd2 += d_cur * d_cur
        fx += d_prev
        fy += d_cur
        fx2 += d_prev * d_prev
        fy2 += d_cur * d_cur
        fxy += d_prev * d_cur
        fcnt += 1
        if fcnt > fast_vol_win:
            od_c = dlr[i - fast_vol_win]
            od_p = dlr[i - fast_vol_win - 1]
            fd1 -= od_c
            fd2 -= od_c * od_c
            fx -= od_p
            fy -= od_c
            fx2 -= od_p * od_p
            fy2 -= od_c * od_c
            fxy -= od_p * od_c
            fcnt = fast_vol_win

        if cnt < window or fcnt < fast_vol_win:
            continue

        ic = 1.0 / cnt
        mx = sx * ic
        my = sy * ic
        vx = max(sxx * ic - mx * mx, 0.0)
        vy = max(syy * ic - my * my, 0.0)
        sd_y = math.sqrt(vy)
        if vx <= 1e-15 or sd_y <= 1e-12:
            continue

        phi = (sxy * ic - mx * my) / vx
        is_stat = 0.0 < phi < 0.995
        hl = (-math.log(2.0) / math.log(phi)) if is_stat else 1e9

        # Neutron multiplication factor k_eff = (fast_var / slow_var) * (1 + max(0, lag1_autocorr))
        ms = sd1 / scnt
        vs = max(sd2 / scnt - ms * ms, 1e-15)
        mf = fd1 / fcnt
        vf = max(fd2 / fcnt - mf * mf, 0.0)
        mfx = fx / fcnt
        mfy = fy / fcnt
        vfx = max(fx2 / fcnt - mfx * mfx, 0.0)
        vfy = max(fy2 / fcnt - mfy * mfy, 0.0)
        ac_denom = math.sqrt(vfx * vfy)
        rho1 = max(-1.0, min(1.0, (fxy / fcnt - mfx * mfy) / ac_denom)) if ac_denom > 1e-15 else 0.0
        k_eff = (vf / vs) * (1.0 + max(0.0, rho1))

        # Bateman daughter stability check: shock is decelerating (not compounding explosively)
        k_eff_arr[i] = k_eff
        z_arr[i] = (y - my) / sd_y
        valid[i] = True
        subcrit_ok[i] = is_stat and (min_hl <= hl <= max_hl) and (k_eff < k_crit)
        scram[i] = (not is_stat) or (k_eff >= k_crit)
    return z_arr, k_eff_arr, valid, subcrit_ok, scram


def sig_gsr_nuclear_decay_cascade(
    pair: PairSeries,
    params: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """Nuclear Physics: Radioactive Half-Life Decay + Neutron Criticality k_eff (SCRAM or Dual Fission)."""
    win = _p2(params, "window", 72, int)
    fast_vol = _p2(params, "fast_vol_win", 16, int)
    z_entry = _p2(params, "z_entry", 1.7)
    z_exit = _p2(params, "z_exit", 0.2)
    k_crit = _p2(params, "k_crit", 1.35)
    min_hl = _p2(params, "min_halflife", 2.0)
    max_hl = _p2(params, "max_halflife", 40.0)
    max_hold = _p2(params, "max_hold", 0, int)
    mode = str(params.get("mode", "subcritical_scram")).strip().lower()
    if mode not in {"subcritical_scram", "dual_criticality"}:
        raise AlphaSpecError(f"gsr_nuclear_decay_cascade mode must be subcritical_scram/dual_criticality, got {mode!r}")
    if win < 24 or fast_vol < 6 or fast_vol >= win or z_entry <= 0.0 or k_crit <= 0.5 or min_hl <= 0.0 or max_hl <= min_hl or max_hold < 0:
        raise AlphaSpecError("invalid gsr_nuclear_decay_cascade parameters")

    z_arr, k_eff_arr, valid, subcrit_ok, scram = _compute_nuclear_decay_arrays(
        pair, win, fast_vol, k_crit, min_hl, max_hl
    )
    n = len(pair)
    out = [0] * n
    pos = 0
    pos_regime = 0  # 1 = subcritical decay reversion, 2 = supercritical fission ride
    held = 0
    for i in range(n):
        if not valid[i]:
            continue
        z = z_arr[i]
        ke = k_eff_arr[i]
        if pos != 0:
            held += 1
            if max_hold > 0 and held >= max_hold:
                pos = 0
                pos_regime = 0
                held = 0
            elif pos_regime == 1:
                if scram[i] or (pos == 1 and z >= -z_exit) or (pos == -1 and z <= z_exit):
                    pos = 0
                    pos_regime = 0
                    held = 0
            else:
                # Supercritical fission trend exits once neutron flux drops subcritical or reverses
                if ke < k_crit * 0.85 or (pos == 1 and z <= 0.0) or (pos == -1 and z >= 0.0):
                    pos = 0
                    pos_regime = 0
                    held = 0

        if pos == 0:
            if subcrit_ok[i]:
                if allow_long and z <= -z_entry:
                    pos = 1
                    pos_regime = 1
                    held = 0
                elif allow_short and z >= z_entry:
                    pos = -1
                    pos_regime = 1
                    held = 0
            elif mode == "dual_criticality" and ke >= k_crit:
                z_fis = z_entry * 0.85
                if allow_long and z >= z_fis:
                    pos = 1
                    pos_regime = 2
                    held = 0
                elif allow_short and z <= -z_fis:
                    pos = -1
                    pos_regime = 2
                    held = 0
        out[i] = pos
    return _mask_dir2(out, allow_long, allow_short)


def _compute_quantum_well_arrays(
    pair: PairSeries,
    window: int,
    z_entry: float,
    alpha: float,
    tunnel_max: float,
) -> tuple[list[float], list[float], list[float], list[bool], list[bool], list[bool]]:
    """Quantum/Statistical Physics arrays: displacement x, velocity v, P_tunnel, valid, bound_ok, escaped."""
    n = len(pair)
    lr, _ = _causal_pair_log_ratio_and_tr(pair)
    dlr = [0.0] * n
    for i in range(1, n):
        dlr[i] = lr[i] - lr[i - 1]

    x_arr = [0.0] * n
    v_arr = [0.0] * n
    ptun_arr = [0.0] * n
    valid = [False] * n
    bound_ok = [False] * n
    escaped = [False] * n

    z_bar = z_entry + 1.5
    v_barrier = 0.5 * z_bar * z_bar + 0.25 * alpha * (z_bar ** 4)
    esc_th = min(0.90, tunnel_max + 0.25)
    fast_w = max(8, window // 5)

    s1 = s2 = 0.0
    cnt = 0
    ds1 = ds2 = df1 = df2 = 0.0
    dsc = dfc = 0
    for i in range(1, n):
        val = lr[i]
        s1 += val
        s2 += val * val
        cnt += 1
        if cnt > window:
            ov = lr[i - window]
            s1 -= ov
            s2 -= ov * ov
            cnt = window

        dv = dlr[i]
        ds1 += dv
        ds2 += dv * dv
        dsc += 1
        if dsc > window:
            od = dlr[i - window]
            ds1 -= od
            ds2 -= od * od
            dsc = window

        df1 += dv
        df2 += dv * dv
        dfc += 1
        if dfc > fast_w:
            odf = dlr[i - fast_w]
            df1 -= odf
            df2 -= odf * odf
            dfc = fast_w

        if cnt < window or dfc < fast_w:
            continue

        mu = s1 / cnt
        sd = math.sqrt(max(s2 / cnt - mu * mu, 0.0))
        if sd <= 1e-12:
            continue
        x = (val - mu) / sd
        v = dv / sd
        # Anharmonic Potential V(x) + Kinetic T(v) -> Total Hamiltonian H
        v_pot = 0.5 * x * x + 0.25 * alpha * (x ** 4)
        t_kin = 0.5 * v * v
        ham = v_pot + t_kin

        # Local thermal diffusion temperature D_t = fast_var / slow_var
        ms = ds1 / dsc
        vs = max(ds2 / dsc - ms * ms, 1e-15)
        mf = df1 / dfc
        vf = max(df2 / dfc - mf * mf, 0.0)
        temp_d = max(0.10, vf / vs)

        # WKB / Kramers tunneling escape probability
        gap = max(v_barrier - ham, 0.0)
        p_tunnel = math.exp(-2.0 * gap / temp_d) if gap > 0.0 else 1.0

        x_arr[i] = x
        v_arr[i] = v
        ptun_arr[i] = p_tunnel
        valid[i] = True
        # Bound state inside well + velocity decelerating (not accelerating outward)
        decel = (x * v) <= 0.6 * abs(x)
        bound_ok[i] = (p_tunnel <= tunnel_max) and decel
        escaped[i] = p_tunnel >= esc_th
    return x_arr, v_arr, ptun_arr, valid, bound_ok, escaped


def sig_gsr_quantum_potential_well(
    pair: PairSeries,
    params: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """Physics: Anharmonic Potential Well Hamiltonian H = T + V & WKB/Kramers Tunneling Escape."""
    win = _p2(params, "window", 80, int)
    z_entry = _p2(params, "z_entry", 1.7)
    z_exit = _p2(params, "z_exit", 0.2)
    alpha = _p2(params, "anharmonic_alpha", 0.15)
    tunnel_max = _p2(params, "tunnel_max", 0.45)
    max_hold = _p2(params, "max_hold", 0, int)
    mode = str(params.get("mode", "bound_well")).strip().lower()
    if mode not in {"bound_well", "tunnel_escape"}:
        raise AlphaSpecError(f"gsr_quantum_potential_well mode must be bound_well/tunnel_escape, got {mode!r}")
    if win < 20 or z_entry <= 0.0 or alpha < 0.0 or not (0.05 <= tunnel_max <= 0.95) or max_hold < 0:
        raise AlphaSpecError("invalid gsr_quantum_potential_well parameters")

    x_arr, v_arr, ptun_arr, valid, bound_ok, escaped = _compute_quantum_well_arrays(
        pair, win, z_entry, alpha, tunnel_max
    )
    n = len(pair)
    out = [0] * n
    pos = 0
    held = 0
    for i in range(n):
        if not valid[i]:
            continue
        x = x_arr[i]
        v = v_arr[i]
        pt = ptun_arr[i]
        if pos != 0:
            held += 1
            if max_hold > 0 and held >= max_hold:
                pos = 0
                held = 0
            elif mode == "bound_well":
                if escaped[i] or (pos == 1 and x >= -z_exit) or (pos == -1 and x <= z_exit):
                    pos = 0
                    held = 0
            else:
                if pt < tunnel_max * 0.65 or (pos == 1 and x <= 0.0) or (pos == -1 and x >= 0.0):
                    pos = 0
                    held = 0

        if pos == 0:
            if mode == "bound_well":
                if bound_ok[i]:
                    if allow_long and x <= -z_entry:
                        pos = 1
                        held = 0
                    elif allow_short and x >= z_entry:
                        pos = -1
                        held = 0
            else:
                # Quantum tunneling escape: high tunneling prob + outward kinetic impulse
                if pt >= tunnel_max and (x * v) > 0.0:
                    if allow_long and x >= z_entry:
                        pos = 1
                        held = 0
                    elif allow_short and x <= -z_entry:
                        pos = -1
                        held = 0
        out[i] = pos
    return _mask_dir2(out, allow_long, allow_short)


def _compute_modern_math_manifold_arrays(
    pair: PairSeries,
    fast_win: int,
    slow_win: int,
    w1_min: float,
    rough_max: float,
) -> tuple[list[float], list[float], list[float], list[bool], list[bool], list[bool]]:
    """Modern Math arrays: signed Fisher-Rao geodesic z_fr, normalized W1 distance, Hurst H, valid, rev_ok, force_exit."""
    n = len(pair)
    lr, _ = _causal_pair_log_ratio_and_tr(pair)
    dlr = [0.0] * n
    for i in range(1, n):
        dlr[i] = lr[i] - lr[i - 1]

    z_fr_arr = [0.0] * n
    w1_arr = [0.0] * n
    h_arr = [0.5] * n
    valid = [False] * n
    rev_ok = [False] * n
    f_exit = [False] * n

    f_sorted: list[float] = []
    s_sorted: list[float] = []
    f_sum = f_sum2 = 0.0
    s_sum = s_sum2 = 0.0
    # Lag-4 Variance Ratio rolling accumulators for causal fractal roughness H_t
    d1_sum = d1_sum2 = d4_sum = d4_sum2 = 0.0
    dcnt = d4cnt = 0
    d4_vals = [0.0] * n
    for i in range(4, n):
        d4_vals[i] = lr[i] - lr[i - 4]

    sqrt2 = math.sqrt(2.0)
    two_ln4 = 2.0 * math.log(4.0)
    quantiles = (0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9)

    for i in range(n):
        v = lr[i]
        bisect.insort(f_sorted, v)
        f_sum += v
        f_sum2 += v * v
        if len(f_sorted) > fast_win:
            ov = lr[i - fast_win]
            f_sum -= ov
            f_sum2 -= ov * ov
            idx = bisect.bisect_left(f_sorted, ov)
            if idx < len(f_sorted):
                f_sorted.pop(idx)

        bisect.insort(s_sorted, v)
        s_sum += v
        s_sum2 += v * v
        if len(s_sorted) > slow_win:
            ov = lr[i - slow_win]
            s_sum -= ov
            s_sum2 -= ov * ov
            idx = bisect.bisect_left(s_sorted, ov)
            if idx < len(s_sorted):
                s_sorted.pop(idx)

        if i >= 1:
            d1 = dlr[i]
            d1_sum += d1
            d1_sum2 += d1 * d1
            dcnt += 1
            if dcnt > slow_win:
                od1 = dlr[i - slow_win]
                d1_sum -= od1
                d1_sum2 -= od1 * od1
                dcnt = slow_win
        if i >= 4:
            d4 = d4_vals[i]
            d4_sum += d4
            d4_sum2 += d4 * d4
            d4cnt += 1
            if d4cnt > slow_win:
                od4 = d4_vals[i - slow_win]
                d4_sum -= od4
                d4_sum2 -= od4 * od4
                d4cnt = slow_win

        if len(s_sorted) < slow_win or len(f_sorted) < fast_win or d4cnt < slow_win:
            continue

        mf = f_sum / fast_win
        ms = s_sum / slow_win
        sf = math.sqrt(max(f_sum2 / fast_win - mf * mf, 1e-18))
        ss = math.sqrt(max(s_sum2 / slow_win - ms * ms, 1e-18))
        if sf <= 1e-9 or ss <= 1e-9:
            continue

        # 1. Exact Fisher-Rao Information-Geometric Geodesic Distance on 1D Gaussian Manifold
        arg = 1.0 + ((mf - ms) ** 2 + 2.0 * ((sf - ss) ** 2)) / (4.0 * sf * ss)
        d_fr = sqrt2 * math.acosh(max(1.0, arg))
        sign_dir = 1.0 if (mf - ms) >= 0.0 else -1.0
        z_fr = sign_dir * d_fr

        # 2. Normalized 1D Optimal Transport Wasserstein-1 Distance across 9 empirical deciles
        nf = len(f_sorted) - 1
        ns = len(s_sorted) - 1
        w1_sum = 0.0
        for u in quantiles:
            qf = f_sorted[int(u * nf)]
            qs = s_sorted[int(u * ns)]
            w1_sum += abs(qf - qs)
        w1_norm = (w1_sum / float(len(quantiles))) / ss

        # 3. Causal Fractal Roughness / Local Hurst Exponent via lag-4 Variance Ratio
        m1 = d1_sum / dcnt
        v1 = max(d1_sum2 / dcnt - m1 * m1, 1e-18)
        m4 = d4_sum / d4cnt
        v4 = max(d4_sum2 / d4cnt - m4 * m4, 1e-18)
        vr4 = max(0.05, (v4 / (4.0 * v1)))
        h_exp = max(0.05, min(0.95, 0.5 + math.log(vr4) / two_ln4))

        z_fr_arr[i] = z_fr
        w1_arr[i] = w1_norm
        h_arr[i] = h_exp
        valid[i] = True
        rev_ok[i] = (h_exp <= rough_max) and (w1_norm >= w1_min)
        f_exit[i] = h_exp > 0.68
    return z_fr_arr, w1_arr, h_arr, valid, rev_ok, f_exit


def sig_gsr_modern_math_manifold(
    pair: PairSeries,
    params: dict[str, Any],
    allow_long: bool,
    allow_short: bool,
) -> list[int]:
    """Modern Mathematics: Fisher-Rao Information Geometry + 1D Wasserstein-1 Optimal Transport + Fractal Roughness."""
    fast_win = _p2(params, "fast_win", 20, int)
    slow_win = _p2(params, "slow_win", 96, int)
    fr_entry = _p2(params, "fr_entry", 1.4)
    fr_exit = _p2(params, "fr_exit", 0.25)
    w1_min = _p2(params, "w1_min", 0.45)
    rough_max = _p2(params, "rough_max", 0.52)
    max_hold = _p2(params, "max_hold", 0, int)
    mode = str(params.get("mode", "geodesic_reversion")).strip().lower()
    if mode not in {"geodesic_reversion", "transport_regime"}:
        raise AlphaSpecError(f"gsr_modern_math_manifold mode must be geodesic_reversion/transport_regime, got {mode!r}")
    if fast_win < 8 or slow_win <= fast_win + 10 or fr_entry <= 0.0 or w1_min < 0.0 or not (0.2 <= rough_max <= 0.8) or max_hold < 0:
        raise AlphaSpecError("invalid gsr_modern_math_manifold parameters")

    z_fr_arr, w1_arr, h_arr, valid, rev_ok, f_exit = _compute_modern_math_manifold_arrays(
        pair, fast_win, slow_win, w1_min, rough_max
    )
    n = len(pair)
    out = [0] * n
    pos = 0
    pos_kind = 0  # 1 = geodesic reversion, 2 = optimal-transport trend
    held = 0
    trend_h = min(0.75, rough_max + 0.08)
    for i in range(n):
        if not valid[i]:
            continue
        z = z_fr_arr[i]
        w1 = w1_arr[i]
        h_val = h_arr[i]
        if pos != 0:
            held += 1
            if max_hold > 0 and held >= max_hold:
                pos = 0
                pos_kind = 0
                held = 0
            elif pos_kind == 1:
                if f_exit[i] or (pos == 1 and z >= -fr_exit) or (pos == -1 and z <= fr_exit):
                    pos = 0
                    pos_kind = 0
                    held = 0
            else:
                if h_val < rough_max or (pos == 1 and z <= 0.0) or (pos == -1 and z >= 0.0):
                    pos = 0
                    pos_kind = 0
                    held = 0

        if pos == 0:
            if rev_ok[i]:
                if allow_long and z <= -fr_entry:
                    pos = 1
                    pos_kind = 1
                    held = 0
                elif allow_short and z >= fr_entry:
                    pos = -1
                    pos_kind = 1
                    held = 0
            elif mode == "transport_regime" and h_val >= trend_h and w1 >= w1_min:
                if allow_long and z >= fr_entry * 0.85:
                    pos = 1
                    pos_kind = 2
                    held = 0
                elif allow_short and z <= -fr_entry * 0.85:
                    pos = -1
                    pos_kind = 2
                    held = 0
        out[i] = pos
    return _mask_dir2(out, allow_long, allow_short)


GSR_TWO_LEG_FAMILIES: dict[str, Any] = {
    "gsr_coint_residual": sig_gsr_coint_residual,
    "gsr_regime_switch": sig_gsr_regime_switch,
    "gsr_shock_overreaction": sig_gsr_shock_overreaction,
    "gsr_vol_spread_divergence": sig_gsr_vol_spread_divergence,
    "gsr_squeeze_breakout": sig_gsr_squeeze_breakout,
    "gsr_macro_percentile_grid": sig_gsr_macro_percentile_grid,
    "gsr_cross_leg_momentum": sig_gsr_cross_leg_momentum,
    "gsr_session_orb": sig_gsr_session_orb,
    "gsr_carry_regime_trend": sig_gsr_carry_regime_trend,
    "gsr_nuclear_decay_cascade": sig_gsr_nuclear_decay_cascade,
    "gsr_quantum_potential_well": sig_gsr_quantum_potential_well,
    "gsr_modern_math_manifold": sig_gsr_modern_math_manifold,
}


def build_gsr_positions(
    pair: PairSeries,
    family: str,
    params: dict[str, Any],
    direction: str,
    *,
    ratio_series: Series | None = None,
) -> list[int]:
    """Compute causal desired positions for either native 2-leg GSR families or 1D ratio families."""
    if direction not in DIRECTIONS:
        raise AlphaSpecError(f"invalid direction {direction!r}")
    fn2 = GSR_TWO_LEG_FAMILIES.get(family)
    if fn2 is not None:
        allow_long = direction in {"long_only", "long_short"}
        allow_short = direction in {"short_only", "long_short"}
        return fn2(pair, params, allow_long, allow_short)
    rser = ratio_series if ratio_series is not None else pair.as_ratio_series()
    return build_positions(rser, family, params, direction)


@dataclass(frozen=True)
class GsrLadderContext:
    """Strictly causal per-bar Z-score & regime context for Type-A split-entry / grid ladders."""

    z: tuple[float, ...]
    valid: tuple[bool, ...]
    entry_ok_long: tuple[bool, ...]
    entry_ok_short: tuple[bool, ...]
    force_exit: tuple[bool, ...]
    z_entry: float
    z_exit: float
    z_stop: float
    max_hold: int
    allow_long: bool
    allow_short: bool


def build_gsr_ladder_context(
    pair: PairSeries,
    family: str,
    params: dict[str, Any],
    direction: str,
    *,
    ratio_series: Series | None = None,
) -> GsrLadderContext | None:
    """Build strictly causal Z-score / stationarity / session context for Type-A split-entry ladders.

    Matches the exact causal signal mathematics of ``gsr_ou_halflife``, ``gsr_zscore_reversion``,
    ``gsr_coint_residual``, and ``gsr_kalman_spread`` (reversion mode) — including defensive
    non-stationary exits on OU/cointegration families.
    """
    if direction not in DIRECTIONS:
        raise AlphaSpecError(f"invalid direction {direction!r}")
    if family not in GSR_LADDER_FAMILIES:
        return None
    allow_long = direction in {"long_only", "long_short"}
    allow_short = direction in {"short_only", "long_short"}
    n = len(pair)
    z_arr = [0.0] * n
    valid_arr = [False] * n
    ok_l = [False] * n
    ok_s = [False] * n
    f_exit = [False] * n

    if family == "gsr_ou_halflife":
        rser = ratio_series if ratio_series is not None else pair.as_ratio_series()
        win = _p2(params, "window", 80, int)
        z_entry = _p2(params, "z_entry", 1.8)
        z_exit = _p2(params, "z_exit", 0.2)
        min_hl = _p2(params, "min_halflife", 2.0)
        max_hl = _p2(params, "max_halflife", 45.0)
        max_hold = _p2(params, "max_hold", 0, int)
        if win < 20 or z_entry <= 0.0 or min_hl <= 0.0 or max_hl <= min_hl or max_hold < 0:
            raise AlphaSpecError("invalid gsr_ou_halflife parameters")
        log_c = [math.log(max(c, 1e-12)) for c in rser.c]
        sx = sy = sxx = sxy = syy = 0.0
        cnt = 0
        for i in range(1, n):
            x = log_c[i - 1]
            y = log_c[i]
            sx += x
            sy += y
            sxx += x * x
            sxy += x * y
            syy += y * y
            cnt += 1
            if cnt > win:
                ox = log_c[i - win - 1]
                oy = log_c[i - win]
                sx -= ox
                sy -= oy
                sxx -= ox * ox
                sxy -= ox * oy
                syy -= oy * oy
                cnt = win
            if cnt < win:
                continue
            inv_c = 1.0 / cnt
            mx = sx * inv_c
            my = sy * inv_c
            vx = max(sxx * inv_c - mx * mx, 0.0)
            vy = max(syy * inv_c - my * my, 0.0)
            cov = sxy * inv_c - mx * my
            sd = math.sqrt(vy)
            if vx <= 1e-15 or sd <= 1e-12:
                continue
            phi = cov / vx
            is_stat = 0.0 < phi < 0.995
            hl = (-math.log(2.0) / math.log(phi)) if is_stat else 1e9
            ou_ok = is_stat and (min_hl <= hl <= max_hl)
            z_arr[i] = (y - my) / sd
            valid_arr[i] = True
            ok_l[i] = ou_ok
            ok_s[i] = ou_ok
            f_exit[i] = not is_stat
        return GsrLadderContext(
            z=tuple(z_arr),
            valid=tuple(valid_arr),
            entry_ok_long=tuple(ok_l),
            entry_ok_short=tuple(ok_s),
            force_exit=tuple(f_exit),
            z_entry=z_entry,
            z_exit=z_exit,
            z_stop=0.0,
            max_hold=max_hold,
            allow_long=allow_long,
            allow_short=allow_short,
        )

    if family == "gsr_zscore_reversion":
        rser = ratio_series if ratio_series is not None else pair.as_ratio_series()
        win = _p2(params, "window", 72, int)
        z_entry = _p2(params, "z_entry", 2.0)
        z_exit = _p2(params, "z_exit", 0.2)
        z_stop = _p2(params, "z_stop", 0.0)
        trend_win = _p2(params, "trend_window", 0, int)
        max_hold = _p2(params, "max_hold", 0, int)
        sess_start = _p2(params, "session_start_hour_utc", -1, int)
        eod_h = _p2(params, "eod_hour_utc", -1, int)
        if win < 10 or z_entry <= 0.0 or z_stop < 0.0 or max_hold < 0:
            raise AlphaSpecError("invalid gsr_zscore_reversion parameters")
        if z_stop > 0.0 and z_stop <= z_entry:
            raise AlphaSpecError("gsr_zscore_reversion requires z_stop > z_entry when set")
        log_c = [math.log(max(c, 1e-12)) for c in rser.c]
        mu = sma(log_c, win)
        sd = rolling_std(log_c, win)
        trend_ma = sma(log_c, trend_win) if trend_win >= 2 else [math.nan] * n
        use_sess = 0 <= sess_start < eod_h <= 24
        for i in range(n):
            if use_sess:
                nxt = rser.t[i] + rser.tf_ms
                nxt_day = nxt // DAY_MS
                day = rser.t[i] // DAY_MS
                nxt_hour = (nxt // HOUR_MS) % 24
                if nxt_day != day or nxt_hour < sess_start or nxt_hour >= eod_h:
                    f_exit[i] = True
                    continue
            if not (math.isfinite(mu[i]) and math.isfinite(sd[i])) or sd[i] <= 1e-12:
                continue
            z_arr[i] = (log_c[i] - mu[i]) / sd[i]
            valid_arr[i] = True
            ok_l[i] = (trend_win < 2) or (not math.isfinite(trend_ma[i])) or (log_c[i] >= trend_ma[i] - 2.5 * sd[i])
            ok_s[i] = (trend_win < 2) or (not math.isfinite(trend_ma[i])) or (log_c[i] <= trend_ma[i] + 2.5 * sd[i])
        return GsrLadderContext(
            z=tuple(z_arr),
            valid=tuple(valid_arr),
            entry_ok_long=tuple(ok_l),
            entry_ok_short=tuple(ok_s),
            force_exit=tuple(f_exit),
            z_entry=z_entry,
            z_exit=z_exit,
            z_stop=z_stop,
            max_hold=max_hold,
            allow_long=allow_long,
            allow_short=allow_short,
        )

    if family == "gsr_coint_residual":
        est = str(params.get("estimator", "ols")).strip().lower()
        win = _p2(params, "window", 72, int)
        z_entry = _p2(params, "z_entry", 2.0)
        z_exit = _p2(params, "z_exit", 0.2)
        z_stop = _p2(params, "z_stop", 0.0)
        min_corr = _p2(params, "min_corr", 0.55)
        max_hl = _p2(params, "max_halflife", 0.0)
        max_hold = _p2(params, "max_hold", 0, int)
        q_beta = _p2(params, "q_beta", 2e-6)
        r_obs = _p2(params, "r_obs", 5e-3)
        if est not in {"kalman", "ols"}:
            raise AlphaSpecError(f"unknown gsr_coint_residual estimator {est!r}")
        if n < win + 5:
            return GsrLadderContext(
                z=tuple(z_arr), valid=tuple(valid_arr), entry_ok_long=tuple(ok_l),
                entry_ok_short=tuple(ok_s), force_exit=tuple(f_exit),
                z_entry=z_entry, z_exit=z_exit, z_stop=z_stop, max_hold=max_hold,
                allow_long=allow_long, allow_short=allow_short,
            )
        ols_resid, _, corrs = _rolling_ols_coint_resid(pair, win)
        if est == "kalman":
            _, _, resid, _ = _kalman_2d_log_coint(pair, q_alpha=q_beta * 0.5, q_beta=q_beta, r_obs=r_obs, init_beta=0.55)
        else:
            resid = ols_resid
        sx = sy = sxx = sxy = syy = 0.0
        cnt = 0
        for i in range(1, n):
            x = resid[i - 1]
            y = resid[i]
            sx += x
            sy += y
            sxx += x * x
            sxy += x * y
            syy += y * y
            cnt += 1
            if cnt > win:
                ox = resid[i - win - 1]
                oy = resid[i - win]
                sx -= ox
                sy -= oy
                sxx -= ox * ox
                sxy -= ox * oy
                syy -= oy * oy
                cnt = win
            if cnt < win:
                continue
            inv_c = 1.0 / cnt
            mx = sx * inv_c
            my = sy * inv_c
            vx = max(sxx * inv_c - mx * mx, 0.0)
            vy = max(syy * inv_c - my * my, 0.0)
            sd = math.sqrt(vy)
            if sd <= 1e-12:
                continue
            is_stat = True
            ou_ok = True
            if max_hl > 0.0:
                if vx <= 1e-15:
                    is_stat = False
                    ou_ok = False
                else:
                    phi = (sxy * inv_c - mx * my) / vx
                    is_stat = 0.0 < phi < 0.995
                    hl = (-math.log(2.0) / math.log(phi)) if is_stat else 1e9
                    ou_ok = is_stat and (1.5 <= hl <= max_hl)
            corr_ok = corrs[i] >= min_corr
            z_arr[i] = (y - my) / sd
            valid_arr[i] = True
            ok_l[i] = corr_ok and ou_ok
            ok_s[i] = corr_ok and ou_ok
            f_exit[i] = (max_hl > 0.0) and (not is_stat)
        return GsrLadderContext(
            z=tuple(z_arr),
            valid=tuple(valid_arr),
            entry_ok_long=tuple(ok_l),
            entry_ok_short=tuple(ok_s),
            force_exit=tuple(f_exit),
            z_entry=z_entry,
            z_exit=z_exit,
            z_stop=z_stop,
            max_hold=max_hold,
            allow_long=allow_long,
            allow_short=allow_short,
        )

    if family == "gsr_macro_percentile_grid":
        win = _p2(params, "window", 240, int)
        entry_pct = _p2(params, "entry_pct", 0.15)
        exit_pct = _p2(params, "exit_pct", 0.48)
        min_corr = _p2(params, "min_corr", 0.45)
        max_hold = _p2(params, "max_hold", 0, int)
        z_entry = (0.5 - entry_pct) * 6.0
        z_exit = max(0.0, (0.5 - exit_pct) * 6.0)
        z_m, valid_m, ok_m = _compute_macro_percentile_arrays(pair, win, min_corr)
        return GsrLadderContext(
            z=tuple(z_m),
            valid=tuple(valid_m),
            entry_ok_long=tuple(ok_m),
            entry_ok_short=tuple(ok_m),
            force_exit=tuple([False] * n),
            z_entry=z_entry,
            z_exit=z_exit,
            z_stop=0.0,
            max_hold=max_hold,
            allow_long=allow_long,
            allow_short=allow_short,
        )

    if family == "gsr_nuclear_decay_cascade":
        mode_n = str(params.get("mode", "subcritical_scram")).strip().lower()
        if mode_n != "subcritical_scram":
            return None
        win = _p2(params, "window", 72, int)
        fast_vol = _p2(params, "fast_vol_win", 16, int)
        z_entry = _p2(params, "z_entry", 1.7)
        z_exit = _p2(params, "z_exit", 0.2)
        k_crit = _p2(params, "k_crit", 1.35)
        min_hl = _p2(params, "min_halflife", 2.0)
        max_hl = _p2(params, "max_halflife", 40.0)
        max_hold = _p2(params, "max_hold", 0, int)
        z_n, _ke, valid_n, sub_ok, scram_n = _compute_nuclear_decay_arrays(
            pair, win, fast_vol, k_crit, min_hl, max_hl
        )
        return GsrLadderContext(
            z=tuple(z_n),
            valid=tuple(valid_n),
            entry_ok_long=tuple(sub_ok),
            entry_ok_short=tuple(sub_ok),
            force_exit=tuple(scram_n),
            z_entry=z_entry,
            z_exit=z_exit,
            z_stop=0.0,
            max_hold=max_hold,
            allow_long=allow_long,
            allow_short=allow_short,
        )

    if family == "gsr_quantum_potential_well":
        mode_q = str(params.get("mode", "bound_well")).strip().lower()
        if mode_q != "bound_well":
            return None
        win = _p2(params, "window", 80, int)
        z_entry = _p2(params, "z_entry", 1.7)
        z_exit = _p2(params, "z_exit", 0.2)
        alpha = _p2(params, "anharmonic_alpha", 0.15)
        tunnel_max = _p2(params, "tunnel_max", 0.45)
        max_hold = _p2(params, "max_hold", 0, int)
        x_q, _vq, _pt, valid_q, b_ok, esc_q = _compute_quantum_well_arrays(
            pair, win, z_entry, alpha, tunnel_max
        )
        return GsrLadderContext(
            z=tuple(x_q),
            valid=tuple(valid_q),
            entry_ok_long=tuple(b_ok),
            entry_ok_short=tuple(b_ok),
            force_exit=tuple(esc_q),
            z_entry=z_entry,
            z_exit=z_exit,
            z_stop=0.0,
            max_hold=max_hold,
            allow_long=allow_long,
            allow_short=allow_short,
        )

    if family == "gsr_modern_math_manifold":
        mode_mm = str(params.get("mode", "geodesic_reversion")).strip().lower()
        if mode_mm != "geodesic_reversion":
            return None
        fast_win = _p2(params, "fast_win", 20, int)
        slow_win = _p2(params, "slow_win", 96, int)
        fr_entry = _p2(params, "fr_entry", 1.4)
        fr_exit = _p2(params, "fr_exit", 0.25)
        w1_min = _p2(params, "w1_min", 0.45)
        rough_max = _p2(params, "rough_max", 0.52)
        max_hold = _p2(params, "max_hold", 0, int)
        z_mm, _w1, _hm, valid_mm, rev_ok, fex_mm = _compute_modern_math_manifold_arrays(
            pair, fast_win, slow_win, w1_min, rough_max
        )
        return GsrLadderContext(
            z=tuple(z_mm),
            valid=tuple(valid_mm),
            entry_ok_long=tuple(rev_ok),
            entry_ok_short=tuple(rev_ok),
            force_exit=tuple(fex_mm),
            z_entry=fr_entry,
            z_exit=fr_exit,
            z_stop=0.0,
            max_hold=max_hold,
            allow_long=allow_long,
            allow_short=allow_short,
        )

    # gsr_kalman_spread (reversion mode only)
    mode = str(params.get("mode", "reversion")).strip().lower()
    if mode != "reversion":
        return None
    rser = ratio_series if ratio_series is not None else pair.as_ratio_series()
    q_noise = _p2(params, "q_noise", 1e-4)
    r_noise = _p2(params, "r_noise", 1e-2)
    z_entry = _p2(params, "z_entry", 1.8)
    z_exit = _p2(params, "z_exit", 0.2)
    max_hold = _p2(params, "max_hold", 0, int)
    if n == 0:
        return None
    log_c = [math.log(max(c, 1e-12)) for c in rser.c]
    x_hat = log_c[0]
    p_var = r_noise
    for i in range(1, n):
        p_pred = p_var + q_noise
        innov = log_c[i] - x_hat
        s_var = p_pred + r_noise
        k_gain = p_pred / s_var
        x_hat = x_hat + k_gain * innov
        p_var = (1.0 - k_gain) * p_pred
        if i < 20:
            continue
        z_arr[i] = innov / math.sqrt(max(s_var, 1e-15))
        valid_arr[i] = True
        ok_l[i] = True
        ok_s[i] = True
    return GsrLadderContext(
        z=tuple(z_arr),
        valid=tuple(valid_arr),
        entry_ok_long=tuple(ok_l),
        entry_ok_short=tuple(ok_s),
        force_exit=tuple(f_exit),
        z_entry=z_entry,
        z_exit=z_exit,
        z_stop=0.0,
        max_hold=max_hold,
        allow_long=allow_long,
        allow_short=allow_short,
    )


@dataclass
class _OpenPairLot:
    side: int
    tranche_k: int
    qa: float
    qb: float
    ea: float
    eb: float
    entry_cost_usd: float
    swap_usd: float
    entry_i: int
    entry_z: float
    tp_z: float | None
    raw_wa: float
    scale: float


def run_gsr_pairs_backtest(
    pair: PairSeries,
    desired: Sequence[int],
    opt: AlphaBacktestOptions,
    *,
    hedge_mode: str = DEFAULT_GSR_HEDGE_MODE,
    hedge_window: int = DEFAULT_GSR_HEDGE_WINDOW,
    size_mode: str = DEFAULT_GSR_SIZE_MODE,
    size_window: int = DEFAULT_GSR_SIZE_WINDOW,
    target_vol_ann: float = DEFAULT_GSR_TARGET_VOL_ANN,
    min_size: float = DEFAULT_GSR_MIN_SIZE,
    split_mode: str = DEFAULT_GSR_SPLIT_MODE,
    split_step_z: float | None = None,
    grid_tp_z: float = 0.6,
    corr_freeze_floor: float = 0.0,
    ladder_context: GsrLadderContext | None = None,
    accounting_mode: str = "inventory_cap_oz",
    max_oz_xau: float = DEFAULT_GSR_MAX_OZ_XAU,
    max_oz_xag: float = DEFAULT_GSR_MAX_OZ_XAG,
    full_cash_1x: bool = DEFAULT_GSR_FULL_CASH_1X,
    timeframe: str = "",
    direction: str = "long_short",
) -> AlphaResult:
    """Execute a strictly causal 2-leg GSR Pairs Trading backtest.

    Default ``accounting_mode="inventory_cap_oz"`` enforces the owner-defined physical Box
    Inventory Cap (``max_oz_xau=1.0 oz XAU`` / ``max_oz_xag=100.0 oz XAG``) while preserving exact
    causal cross-leg hedge ratios ``w_a : w_b``, dynamic risk scaling ``s in [min_size, 1.0]``,
    and optional Type-A staggered split-entry / partial-TP ladders (``single_1x``, ``equal_3x``,
    ``pyramid_3x``, ``grid_4x_tp``), reporting real USD PnL, Max DD USD, Margin, and Peak oz.
    """
    opt.validate()
    n = len(pair)
    if n < 50:
        raise ValueError(f"insufficient bars for GSR pairs backtest ({n} < 50)")
    if len(desired) != n:
        raise ValueError("desired positions length must equal number of bars")

    mode = str(hedge_mode or DEFAULT_GSR_HEDGE_MODE).strip().lower()
    if mode not in HEDGE_MODES:
        raise ValueError(f"unknown hedge_mode {hedge_mode!r}; expected one of {HEDGE_MODES}")
    smode = str(size_mode or DEFAULT_GSR_SIZE_MODE).strip().lower()
    if smode not in SIZE_MODES:
        raise ValueError(f"unknown size_mode {size_mode!r}; expected one of {SIZE_MODES}")
    sp_mode = str(split_mode or DEFAULT_GSR_SPLIT_MODE).strip().lower()
    if sp_mode not in SPLIT_MODES:
        raise ValueError(f"unknown split_mode {split_mode!r}; expected one of {SPLIT_MODES}")
    acct_mode = str(accounting_mode or "inventory_cap_oz").strip().lower()
    if acct_mode not in {"inventory_cap_oz", "equity_simplex"}:
        raise ValueError(f"unknown accounting_mode {accounting_mode!r}")
    if max_oz_xau <= 0.0 or max_oz_xag <= 0.0:
        raise ValueError("max_oz_xau and max_oz_xag must be > 0")
    cf_floor = float(corr_freeze_floor or 0.0)
    if not math.isfinite(cf_floor) or not (0.0 <= cf_floor < 1.0):
        raise ValueError(f"corr_freeze_floor must be finite in [0.0, 1.0), got {corr_freeze_floor!r}")

    w_a_arr, w_b_arr = compute_causal_hedge_weights(pair, hedge_mode=mode, hedge_window=hedge_window)
    base_scales = compute_causal_size_scalars(
        pair,
        w_a_arr,
        w_b_arr,
        size_mode=smode,
        size_window=size_window,
        target_vol_ann=target_vol_ann,
        min_size=min_size,
    )
    corr_ab_arr: list[float] | None = (
        compute_causal_pair_diagnostics(pair, w_a_arr, w_b_arr, window=size_window)[1]
        if cf_floor > 0.0
        else None
    )
    lo_size = max(0.05, min(1.0, float(min_size)))
    specs = pair.broker_specs
    pt_a = specs.point_a
    pt_b = specs.point_b
    extra_slip = specs.extra_slippage_bps_per_side / 10_000.0
    sl = opt.sl_pct / 100.0
    tp = opt.tp_pct / 100.0

    t_ = pair.t
    ao, ac, asp = pair.a_o, pair.a_c, pair.a_sp
    bo, bc, bsp = pair.b_o, pair.b_c, pair.b_sp

    eod_h = opt.eod_flat_hour_utc if (opt.eod_flat_hour_utc is not None and pair.tf_ms < DAY_MS) else None
    liquidated = False

    wa_samples: list[float] = []
    scale_samples: list[float] = []
    rt_spread_bps_samples: list[float] = []
    exposure_bars = 0
    cap_usd = max(float(opt.initial_capital), 1.0)

    if acct_mode == "equity_simplex":
        # Legacy relative equity-simplex accounting (opt-in backward compatibility)
        cur_eq = 1.0
        peak_eq_causal = 1.0
        eq = [1.0] * n
        pos = 0
        eq_entry = 1.0
        entry_a = 0.0
        entry_b = 0.0
        entry_wa = 0.5
        entry_wb = 0.5
        entry_scale = 1.0
        entry_cost = 0.0
        trade_swap = 0.0
        entry_i = 0
        bars_in = 0
        blocked = 0
        total_spread_cost = 0.0
        total_swap_pnl = 0.0
        trades: list[tuple[int, int, int, float]] = []

        def _half_cost(idx: int, wa: float, wb: float, px_a: float, px_b: float) -> float:
            ca = 0.5 * (asp[idx] * pt_a) / px_a + extra_slip
            cb = 0.5 * (bsp[idx] * pt_b) / px_b + extra_slip
            return wa * ca + wb * cb

        def _close_trade(px_a: float, px_b: float, idx: int) -> None:
            nonlocal cur_eq, pos, total_spread_cost, total_swap_pnl
            exit_cost = _half_cost(idx, entry_wa, entry_wb, px_a, px_b)
            ret_a = (px_a / entry_a) - 1.0
            ret_b = (px_b / entry_b) - 1.0
            gross_r = pos * (entry_wa * ret_a - entry_wb * ret_b)
            r_net = gross_r - entry_cost - exit_cost + trade_swap
            cur_eq = max(eq_entry * (1.0 + r_net), 0.0)
            total_spread_cost += entry_cost + exit_cost
            total_swap_pnl += trade_swap
            unit_scale = max(entry_scale, 1e-9)
            rt_spread_bps_samples.append(((entry_cost + exit_cost) / unit_scale) * 10_000.0)
            trades.append((entry_i, idx, pos, r_net))
            pos = 0

        for j in range(1, n):
            if liquidated:
                eq[j] = 0.0
                continue
            want = int(desired[j - 1])
            day_j = t_[j] // DAY_MS
            prev_day = t_[j - 1] // DAY_MS
            if pos != 0 and day_j != prev_day:
                prev_wd = date.fromordinal(prev_day + 719163).weekday()
                mult_a = 3.0 if prev_wd == (specs.rollover3days_a - 1) else 1.0
                mult_b = 3.0 if prev_wd == (specs.rollover3days_b - 1) else 1.0
                sw_a_pts = specs.swap_long_a if pos == 1 else specs.swap_short_a
                sw_b_pts = specs.swap_short_b if pos == 1 else specs.swap_long_b
                trade_swap += mult_a * (sw_a_pts * pt_a / ao[j]) * entry_wa + mult_b * (sw_b_pts * pt_b / bo[j]) * entry_wb
            if eod_h is not None and day_j != prev_day:
                blocked = 0
            if want != blocked:
                blocked = 0
            if blocked != 0 and want == blocked:
                want = 0
            if eod_h is not None:
                hour_j = (t_[j] // HOUR_MS) % 24
                if day_j != prev_day and pos != 0:
                    _close_trade(ao[j], bo[j], j)
                if eod_h > 0 and hour_j >= eod_h:
                    if pos != 0:
                        _close_trade(ao[j], bo[j], j)
                    want = 0
            if pos != 0 and want != pos:
                _close_trade(ao[j], bo[j], j)
                if cur_eq <= 0.0:
                    liquidated = True
                    eq[j] = 0.0
                    continue
            if pos == 0 and want != 0 and cur_eq > 0.0:
                pos = want
                eq_entry = cur_eq
                entry_a = ao[j]
                entry_b = bo[j]
                raw_wa = w_a_arr[j - 1]
                raw_wb = w_b_arr[j - 1]
                scale = base_scales[j - 1]
                if smode == "dd_throttle":
                    dd_cur = max(0.0, 1.0 - (cur_eq / peak_eq_causal)) if peak_eq_causal > 0.0 else 0.0
                    dd_mult = max(0.35, 1.0 - (dd_cur / 0.15) * 0.65)
                    scale = min(1.0, max(lo_size, scale * dd_mult))
                entry_scale = scale
                entry_wa = scale * raw_wa
                entry_wb = scale * raw_wb
                entry_cost = _half_cost(j, entry_wa, entry_wb, entry_a, entry_b)
                trade_swap = 0.0
                entry_i = j
                bars_in = 0
                wa_samples.append(raw_wa)
                scale_samples.append(scale)
            if pos != 0:
                exposure_bars += 1
                bars_in += 1
                ret_a_c = (ac[j] / entry_a) - 1.0
                ret_b_c = (bc[j] / entry_b) - 1.0
                mtm_r = pos * (entry_wa * ret_a_c - entry_wb * ret_b_c) - entry_cost + trade_swap
                stop_hit = (sl > 0.0 and mtm_r <= -sl) or (tp > 0.0 and mtm_r >= tp)
                time_hit = opt.time_stop_bars > 0 and bars_in >= opt.time_stop_bars
                if stop_hit or time_hit:
                    side = pos
                    _close_trade(ac[j], bc[j], j)
                    blocked = side
                else:
                    cur_eq = max(eq_entry * (1.0 + mtm_r), 0.0)
                    if cur_eq <= 0.0:
                        _close_trade(ac[j], bc[j], j)
                        liquidated = True
            eq[j] = cur_eq
            if cur_eq > peak_eq_causal:
                peak_eq_causal = cur_eq
        if pos != 0:
            _close_trade(ac[-1], bc[-1], n - 1)
            eq[-1] = cur_eq

        net_pnl_usd = (eq[-1] - 1.0) * cap_usd
        peak_eq_u = 1.0
        max_dd_usd = 0.0
        for v in eq:
            peak_eq_u = max(peak_eq_u, v)
            max_dd_usd = max(max_dd_usd, (peak_eq_u - v) * cap_usd)
        total_spread_usd = total_spread_cost * cap_usd
        total_swap_usd = total_swap_pnl * cap_usd
        avg_oz_xau = 0.0
        avg_oz_xag = 0.0
        peak_oz_xau = 0.0
        peak_oz_xag = 0.0
        peak_notional_usd = cap_usd
        peak_entry_leverage = 1.0
        peak_gross_leverage = 1.0
        cash_scaled_entries = 0
        worst_trade_usd = min((tr[3] * cap_usd for tr in trades), default=0.0)
    else:
        # Canonical Physical Box Inventory Cap Accounting: Max 1 oz XAU / Max 100 oz XAG
        # with optional strict 1.0x Full-Cash Gross Collateral Ceiling (default True on $8,000).
        tranche_fracs, default_step_z, partial_tp = SPLIT_MODE_CONFIGS[sp_mode]
        step_z = float(split_step_z) if (split_step_z is not None and split_step_z > 0.0) else default_step_z
        use_ladder = (sp_mode != "single_1x") and (ladder_context is not None)
        if use_ladder and len(ladder_context.z) != n:  # type: ignore[union-attr]
            raise ValueError("ladder_context length must equal number of bars")

        cash_usd = cap_usd
        cur_eq = 1.0
        peak_eq_causal = 1.0
        peak_eq_usd = cap_usd
        max_dd_usd = 0.0
        eq = [1.0] * n
        open_lots: list[_OpenPairLot] = []
        fired_k_cycle: set[int] = set()
        first_entry_i = 0
        bars_in = 0
        blocked = 0
        stopped_dir = 0

        total_spread_usd = 0.0
        total_swap_usd = 0.0
        oz_a_samples: list[float] = []
        oz_b_samples: list[float] = []
        peak_oz_xau = 0.0
        peak_oz_xag = 0.0
        peak_notional_usd = 0.0
        peak_entry_leverage = 0.0
        peak_gross_leverage = 0.0
        cash_scaled_entries = 0
        trades = []
        trade_pnls_usd: list[float] = []

        def _half_cost_usd(idx: int, qa: float, qb: float, px_a: float, px_b: float) -> float:
            ca = qa * (0.5 * asp[idx] * pt_a + px_a * extra_slip)
            cb = qb * (0.5 * bsp[idx] * pt_b + px_b * extra_slip)
            return ca + cb

        def _box_cap_oz(idx: int, raw_wa: float, raw_wb: float, scale: float) -> tuple[float, float]:
            pa = max(ao[idx], 1e-12)
            pb = max(bo[idx], 1e-12)
            ratio_w = raw_wa / max(raw_wb, 1e-9)
            oz_a_cap = min(max_oz_xau, max_oz_xag * ratio_w * (pb / pa))
            oz_a = min(max_oz_xau, scale * oz_a_cap)
            oz_b = min(max_oz_xag, oz_a * (raw_wb / max(raw_wa, 1e-9)) * (pa / pb))
            return oz_a, oz_b

        def _open_equity_usd(idx: int) -> float:
            if not open_lots:
                return cash_usd
            mtm = 0.0
            pa_o, pb_o = ao[idx], bo[idx]
            for lot in open_lots:
                mtm += (
                    lot.side * (lot.qa * (pa_o - lot.ea) - lot.qb * (pb_o - lot.eb))
                    - lot.entry_cost_usd
                    + lot.swap_usd
                )
            return max(cash_usd + mtm, 0.0)

        def _apply_full_cash_cap(idx: int, qa: float, qb: float, avail_usd: float) -> tuple[float, float, bool]:
            if not full_cash_1x:
                return qa, qb, False
            want_not = qa * ao[idx] + qb * bo[idx]
            if want_not <= 1e-12:
                return 0.0, 0.0, False
            if avail_usd <= 1e-9:
                return 0.0, 0.0, True
            if want_not <= avail_usd:
                return qa, qb, False
            ratio = avail_usd / want_not
            return qa * ratio, qb * ratio, True

        def _close_lot(lot: _OpenPairLot, px_a: float, px_b: float, idx: int) -> None:
            nonlocal cash_usd, total_spread_usd, total_swap_usd
            exit_cost = _half_cost_usd(idx, lot.qa, lot.qb, px_a, px_b)
            gross_usd = lot.side * (lot.qa * (px_a - lot.ea) - lot.qb * (px_b - lot.eb))
            net_usd = gross_usd - lot.entry_cost_usd - exit_cost + lot.swap_usd
            cash_usd = max(cash_usd + net_usd, 0.0)
            total_spread_usd += lot.entry_cost_usd + exit_cost
            total_swap_usd += lot.swap_usd
            notional_avg = 0.5 * ((lot.qa * lot.ea + lot.qb * lot.eb) + (lot.qa * px_a + lot.qb * px_b))
            rt_spread_bps_samples.append(((lot.entry_cost_usd + exit_cost) / max(notional_avg, 1e-9)) * 10_000.0)
            trades.append((lot.entry_i, idx, lot.side, net_usd / cap_usd))
            trade_pnls_usd.append(net_usd)

        def _close_all(px_a: float, px_b: float, idx: int) -> None:
            nonlocal open_lots, fired_k_cycle, bars_in
            for lot in open_lots:
                _close_lot(lot, px_a, px_b, idx)
            open_lots = []
            fired_k_cycle = set()
            bars_in = 0

        def _causal_scale(idx: int) -> float:
            sc = base_scales[idx - 1]
            if smode == "dd_throttle":
                dd_cur = max(0.0, 1.0 - (cur_eq / peak_eq_causal)) if peak_eq_causal > 0.0 else 0.0
                dd_mult = max(0.35, 1.0 - (dd_cur / 0.15) * 0.65)
                sc = min(1.0, max(lo_size, sc * dd_mult))
            return sc

        for j in range(1, n):
            if liquidated:
                eq[j] = 0.0
                continue
            day_j = t_[j] // DAY_MS
            prev_day = t_[j - 1] // DAY_MS

            # 1. Overnight UTC day rollover swap across all open lots (exact Valetax USD/oz/night + Wed 3x)
            if open_lots and day_j != prev_day:
                prev_wd = date.fromordinal(prev_day + 719163).weekday()
                mult_a = 3.0 if prev_wd == (specs.rollover3days_a - 1) else 1.0
                mult_b = 3.0 if prev_wd == (specs.rollover3days_b - 1) else 1.0
                for lot in open_lots:
                    sw_a_pts = specs.swap_long_a if lot.side == 1 else specs.swap_short_a
                    sw_b_pts = specs.swap_short_b if lot.side == 1 else specs.swap_long_b
                    lot.swap_usd += mult_a * (sw_a_pts * pt_a) * lot.qa + mult_b * (sw_b_pts * pt_b) * lot.qb

            # 2. EOD-flat enforcement
            eod_allow_entry = True
            if eod_h is not None:
                if day_j != prev_day:
                    blocked = 0
                    if open_lots:
                        _close_all(ao[j], bo[j], j)
                hour_j = (t_[j] // HOUR_MS) % 24
                if eod_h > 0 and hour_j >= eod_h:
                    if open_lots:
                        _close_all(ao[j], bo[j], j)
                    eod_allow_entry = False

            if cash_usd <= 0.0:
                liquidated = True
                eq[j] = 0.0
                continue

            # 3. Signal Exits & Entries at bar j open (strictly causal: bar j-1 signal & weights)
            if not use_ladder:
                want = int(desired[j - 1])
                if want != blocked:
                    blocked = 0
                if blocked != 0 and want == blocked:
                    want = 0
                if not eod_allow_entry:
                    want = 0

                open_side = open_lots[0].side if open_lots else 0
                if open_side != 0 and want != open_side:
                    _close_all(ao[j], bo[j], j)
                    if cash_usd <= 0.0:
                        liquidated = True
                        eq[j] = 0.0
                        continue

                if (
                    not open_lots
                    and want != 0
                    and cash_usd > 0.0
                    and (corr_ab_arr is None or corr_ab_arr[j - 1] >= cf_floor)
                ):
                    raw_wa = w_a_arr[j - 1]
                    raw_wb = w_b_arr[j - 1]
                    scale = _causal_scale(j)
                    qa_raw, qb_raw = _box_cap_oz(j, raw_wa, raw_wb, scale)
                    qa, qb, was_scaled = _apply_full_cash_cap(j, qa_raw, qb_raw, cash_usd)
                    if was_scaled:
                        cash_scaled_entries += 1
                    if qa > 1e-6 and qb > 1e-6:
                        entry_notional = qa * ao[j] + qb * bo[j]
                        peak_entry_leverage = max(peak_entry_leverage, entry_notional / max(cash_usd, 1e-9))
                        e_cost = _half_cost_usd(j, qa, qb, ao[j], bo[j])
                        open_lots.append(
                            _OpenPairLot(
                                side=want,
                                tranche_k=0,
                                qa=qa,
                                qb=qb,
                                ea=ao[j],
                                eb=bo[j],
                                entry_cost_usd=e_cost,
                                swap_usd=0.0,
                                entry_i=j,
                                entry_z=0.0,
                                tp_z=None,
                                raw_wa=raw_wa,
                                scale=scale,
                            )
                        )
                        first_entry_i = j
                        bars_in = 0
                        wa_samples.append(raw_wa)
                        scale_samples.append(scale)
                        oz_a_samples.append(qa)
                        oz_b_samples.append(qb)
            else:
                ctx = ladder_context  # type: ignore[assignment]
                assert ctx is not None
                z_prev = ctx.z[j - 1]
                valid_prev = ctx.valid[j - 1]
                fexit_prev = ctx.force_exit[j - 1]

                if stopped_dir != 0 and valid_prev and abs(z_prev) < max(0.5, ctx.z_exit):
                    stopped_dir = 0

                # Exit phase
                if open_lots:
                    open_side = open_lots[0].side
                    full_exit = False
                    if fexit_prev:
                        full_exit = True
                    elif ctx.max_hold > 0 and (j - first_entry_i) >= ctx.max_hold:
                        full_exit = True
                    elif valid_prev and ctx.z_stop > 0.0 and (
                        (open_side == 1 and z_prev <= -ctx.z_stop) or (open_side == -1 and z_prev >= ctx.z_stop)
                    ):
                        stopped_dir = open_side
                        full_exit = True
                    elif valid_prev and (
                        (open_side == 1 and z_prev >= -ctx.z_exit) or (open_side == -1 and z_prev <= ctx.z_exit)
                    ):
                        full_exit = True

                    if full_exit:
                        _close_all(ao[j], bo[j], j)
                    elif partial_tp and valid_prev:
                        survivors: list[_OpenPairLot] = []
                        for lot in open_lots:
                            hit_tp = lot.tp_z is not None and (
                                (lot.side == 1 and z_prev >= lot.tp_z) or (lot.side == -1 and z_prev <= lot.tp_z)
                            )
                            if hit_tp:
                                _close_lot(lot, ao[j], bo[j], j)
                            else:
                                survivors.append(lot)
                        open_lots = survivors
                        if not open_lots:
                            fired_k_cycle = set()
                            bars_in = 0

                if cash_usd <= 0.0:
                    liquidated = True
                    eq[j] = 0.0
                    continue

                # Staggered Tranche Entry phase (strictly capped to Max 1 oz XAU / 100 oz XAG)
                if valid_prev and not fexit_prev and eod_allow_entry and cash_usd > 0.0:
                    cand_side = 0
                    if open_lots:
                        cand_side = open_lots[0].side
                    else:
                        if ctx.allow_long and stopped_dir != 1 and ctx.entry_ok_long[j - 1] and z_prev <= -ctx.z_entry:
                            cand_side = 1
                        elif ctx.allow_short and stopped_dir != -1 and ctx.entry_ok_short[j - 1] and z_prev >= ctx.z_entry:
                            cand_side = -1

                    if cand_side != 0 and stopped_dir != cand_side:
                        raw_wa = w_a_arr[j - 1]
                        raw_wb = w_b_arr[j - 1]
                        scale = _causal_scale(j)
                        oz_a_box, oz_b_box = _box_cap_oz(j, raw_wa, raw_wb, scale)
                        eq_open_usd = _open_equity_usd(j)
                        # Fit full ladder target inside 1.0x full-cash budget so tranche weights stay proportional
                        oz_a_full, oz_b_full, full_scaled = _apply_full_cash_cap(j, oz_a_box, oz_b_box, eq_open_usd)
                        open_k_set = {lot.tranche_k for lot in open_lots}
                        cur_oz_a = sum(lot.qa for lot in open_lots)
                        cur_oz_b = sum(lot.qb for lot in open_lots)
                        cur_notional_open = cur_oz_a * ao[j] + cur_oz_b * bo[j]

                        for k_idx, frac in enumerate(tranche_fracs):
                            if k_idx in open_k_set:
                                continue
                            if (not partial_tp) and (k_idx in fired_k_cycle):
                                continue
                            if corr_ab_arr is not None and k_idx >= 1 and corr_ab_arr[j - 1] < cf_floor:
                                continue
                            trig_z = ctx.z_entry + k_idx * step_z
                            triggered = (cand_side == 1 and z_prev <= -trig_z) or (cand_side == -1 and z_prev >= trig_z)
                            if not triggered:
                                continue
                            rem_a = max(0.0, max_oz_xau - cur_oz_a)
                            rem_b = max(0.0, max_oz_xag - cur_oz_b)
                            if rem_a <= 1e-6 or rem_b <= 1e-6:
                                break
                            qa_want = oz_a_full * frac
                            qb_want = oz_b_full * frac
                            cap_ratio = min(1.0, rem_a / max(qa_want, 1e-12), rem_b / max(qb_want, 1e-12))
                            rem_scaled = False
                            if full_cash_1x:
                                rem_cash = max(0.0, eq_open_usd - cur_notional_open)
                                want_not_k = qa_want * ao[j] + qb_want * bo[j]
                                if rem_cash <= 1e-6:
                                    break
                                if want_not_k * cap_ratio > rem_cash:
                                    cap_ratio = rem_cash / max(want_not_k, 1e-12)
                                    rem_scaled = True
                            qa = qa_want * cap_ratio
                            qb = qb_want * cap_ratio
                            if qa <= 1e-6 or qb <= 1e-6:
                                continue
                            if full_scaled or rem_scaled:
                                cash_scaled_entries += 1
                            cur_notional_open += qa * ao[j] + qb * bo[j]
                            peak_entry_leverage = max(peak_entry_leverage, cur_notional_open / max(eq_open_usd, 1e-9))
                            e_cost = _half_cost_usd(j, qa, qb, ao[j], bo[j])
                            tp_lvl = (z_prev + grid_tp_z if cand_side == 1 else z_prev - grid_tp_z) if partial_tp else None
                            if not open_lots:
                                first_entry_i = j
                                bars_in = 0
                            open_lots.append(
                                _OpenPairLot(
                                    side=cand_side,
                                    tranche_k=k_idx,
                                    qa=qa,
                                    qb=qb,
                                    ea=ao[j],
                                    eb=bo[j],
                                    entry_cost_usd=e_cost,
                                    swap_usd=0.0,
                                    entry_i=j,
                                    entry_z=z_prev,
                                    tp_z=tp_lvl,
                                    raw_wa=raw_wa,
                                    scale=scale,
                                )
                            )
                            open_k_set.add(k_idx)
                            fired_k_cycle.add(k_idx)
                            cur_oz_a += qa
                            cur_oz_b += qb
                            wa_samples.append(raw_wa)
                            scale_samples.append(scale)
                            oz_a_samples.append(qa)
                            oz_b_samples.append(qb)

            # 4. Bar-close MTM, SL/TP/Time-stop, peak oz & liquidation check
            if open_lots:
                exposure_bars += 1
                bars_in += 1
                tot_oz_a = sum(lot.qa for lot in open_lots)
                tot_oz_b = sum(lot.qb for lot in open_lots)
                bar_notional_usd = tot_oz_a * ac[j] + tot_oz_b * bc[j]
                peak_oz_xau = max(peak_oz_xau, tot_oz_a)
                peak_oz_xag = max(peak_oz_xag, tot_oz_b)
                peak_notional_usd = max(peak_notional_usd, bar_notional_usd)

                mtm_unreal_usd = 0.0
                for lot in open_lots:
                    mtm_unreal_usd += (
                        lot.side * (lot.qa * (ac[j] - lot.ea) - lot.qb * (bc[j] - lot.eb))
                        - lot.entry_cost_usd
                        + lot.swap_usd
                    )
                mtm_r = mtm_unreal_usd / cap_usd
                stop_hit = (sl > 0.0 and mtm_r <= -sl) or (tp > 0.0 and mtm_r >= tp)
                time_hit = opt.time_stop_bars > 0 and bars_in >= opt.time_stop_bars
                if stop_hit or time_hit:
                    side_b = open_lots[0].side
                    _close_all(ac[j], bc[j], j)
                    blocked = side_b
                    cur_eq_usd = cash_usd
                else:
                    cur_eq_usd = max(cash_usd + mtm_unreal_usd, 0.0)
                    if cur_eq_usd <= 0.0:
                        _close_all(ac[j], bc[j], j)
                        cash_usd = 0.0
                        cur_eq_usd = 0.0
                        liquidated = True
                    else:
                        peak_gross_leverage = max(peak_gross_leverage, bar_notional_usd / max(cur_eq_usd, 1e-9))
            else:
                cur_eq_usd = cash_usd

            if cur_eq_usd > peak_eq_usd:
                peak_eq_usd = cur_eq_usd
            max_dd_usd = max(max_dd_usd, peak_eq_usd - cur_eq_usd)
            cur_eq = cur_eq_usd / cap_usd
            eq[j] = cur_eq
            if cur_eq > peak_eq_causal:
                peak_eq_causal = cur_eq

        if open_lots:
            _close_all(ac[-1], bc[-1], n - 1)
            cur_eq_usd = cash_usd
            if cur_eq_usd > peak_eq_usd:
                peak_eq_usd = cur_eq_usd
            max_dd_usd = max(max_dd_usd, peak_eq_usd - cur_eq_usd)
            eq[-1] = cur_eq_usd / cap_usd

        net_pnl_usd = cash_usd - cap_usd
        total_spread_cost = total_spread_usd / cap_usd
        total_swap_pnl = total_swap_usd / cap_usd
        avg_oz_xau = statistics.fmean(oz_a_samples) if oz_a_samples else 0.0
        avg_oz_xag = statistics.fmean(oz_b_samples) if oz_b_samples else 0.0
        worst_trade_usd = min(trade_pnls_usd) if trade_pnls_usd else 0.0

    # ---- bar-level max drawdown
    peak = 0.0
    max_dd = 0.0
    for v in eq:
        peak = max(peak, v)
        if peak > 0.0:
            max_dd = max(max_dd, 1.0 - v / peak)

    # ---- daily aggregation (UTC) for strategy, GSR ratio benchmark, XAU leg, and XAG leg
    last_eq: dict[int, float] = {}
    last_ratio: dict[int, float] = {}
    last_a: dict[int, float] = {}
    last_b: dict[int, float] = {}
    for i in range(n):
        d = t_[i] // DAY_MS
        last_eq[d] = eq[i]
        last_ratio[d] = ac[i] / bc[i]
        last_a[d] = ac[i]
        last_b[d] = bc[i]

    d0, d1 = min(last_eq), max(last_eq)
    daily_eq: list[float] = []
    daily_ratio: list[float] = []
    daily_a: list[float] = []
    daily_b: list[float] = []
    pe_d, pr_d, pa_d, pb_d = 1.0, ac[0] / bc[0], ac[0], bc[0]
    for d in range(d0, d1 + 1):
        pe_d = last_eq.get(d, pe_d)
        pr_d = last_ratio.get(d, pr_d)
        pa_d = last_a.get(d, pa_d)
        pb_d = last_b.get(d, pb_d)
        daily_eq.append(pe_d)
        daily_ratio.append(pr_d)
        daily_a.append(pa_d)
        daily_b.append(pb_d)

    rets: list[float] = []
    bh_ratio: list[float] = []
    rets_a: list[float] = []
    rets_b: list[float] = []
    pe, pr, pa, pb = 1.0, ac[0] / bc[0], ac[0], bc[0]
    for e, r_px, a_px, b_px in zip(daily_eq, daily_ratio, daily_a, daily_b):
        rets.append(e / pe - 1.0 if pe > 0.0 else 0.0)
        bh_ratio.append(r_px / pr - 1.0 if pr > 0.0 else 0.0)
        rets_a.append(a_px / pa - 1.0 if pa > 0.0 else 0.0)
        rets_b.append(b_px / pb - 1.0 if pb > 0.0 else 0.0)
        pe, pr, pa, pb = e, r_px, a_px, b_px

    ppy = opt.periods_per_year
    total_ret, sharpe, _ = _stats(rets, ppy)
    bh_total = (ac[-1] / bc[-1]) / (ac[0] / bc[0]) - 1.0
    days = max(len(rets), 1)
    years = days / 365.25
    end_eq = max(eq[-1], 0.0)
    cagr = (end_eq ** (1.0 / years) - 1.0) if (years >= 0.25 and end_eq > 0.0) else total_ret
    downside = [min(r, 0.0) for r in rets]
    dd_dev = math.sqrt(sum(x * x for x in downside) / len(downside)) if downside else 0.0
    sortino = (statistics.fmean(rets) / dd_dev * math.sqrt(ppy)) if dd_dev > 1e-12 else 0.0
    calmar = (cagr / max_dd) if max_dd > 1e-9 else 0.0

    if opt.oos_fraction <= 0.0:
        split_day = 0
        is_ret, is_sharpe, is_dd = total_ret, sharpe, max_dd
        oos_ret, oos_sharpe, oos_dd = total_ret, sharpe, max_dd
        oos_days_cnt = 0
    else:
        split_bar = int(n * (1.0 - opt.oos_fraction))
        split_day = t_[split_bar] // DAY_MS - d0
        is_rets, oos_rets = rets[:split_day], rets[split_day:]
        is_ret, is_sharpe, is_dd = _stats(is_rets, ppy)
        oos_ret, oos_sharpe, oos_dd = _stats(oos_rets, ppy)
        oos_days_cnt = len(oos_rets)

    beta_ratio, corr_ratio = _beta_corr(rets, bh_ratio)
    beta_xau, corr_xau = _beta_corr(rets, rets_a)
    beta_xag, corr_xag = _beta_corr(rets, rets_b)

    tr_rets = [tr[3] for tr in trades]
    wins = [r for r in tr_rets if r > 0.0]
    losses = [r for r in tr_rets if r < 0.0]
    gross_w, gross_l = sum(wins), -sum(losses)
    profit_factor = (gross_w / gross_l) if gross_l > 1e-12 else (999.0 if gross_w > 0.0 else 0.0)
    avg_hold_bars = statistics.fmean([tr[1] - tr[0] for tr in trades]) if trades else 0.0
    avg_hold_hours = avg_hold_bars * (pair.tf_ms / float(HOUR_MS))
    overnight_trades = 0
    for e_idx, x_idx, _side, _r in trades:
        day_e = t_[e_idx] // DAY_MS
        day_x = t_[x_idx] // DAY_MS
        if eod_h == 0:
            if day_x > day_e + 1 or (day_x == day_e + 1 and (t_[x_idx] % DAY_MS) > 0):
                overnight_trades += 1
        elif day_x > day_e:
            overnight_trades += 1

    long_n = sum(1 for tr in trades if tr[2] == 1)
    avg_wa = statistics.fmean(wa_samples) if wa_samples else statistics.fmean(w_a_arr)
    avg_rt_bps = statistics.fmean(rt_spread_bps_samples) if rt_spread_bps_samples else 0.0
    sd_rets = statistics.pstdev(rets) if len(rets) > 1 else 0.0
    peak_margin_100x = peak_notional_usd / 100.0
    safe_cash_100x = peak_margin_100x + max_dd_usd * 2.0
    pnl_to_dd = (net_pnl_usd / max_dd_usd) if max_dd_usd > 1e-9 else (99.0 if net_pnl_usd > 0.0 else 0.0)

    metrics: dict[str, Any] = {
        "total_return_pct": round(total_ret * 100.0, 4),
        "cagr_pct": round(cagr * 100.0, 4),
        "max_drawdown_pct": round(max_dd * 100.0, 4),
        "sharpe_daily_ann": round(sharpe, 4),
        "sortino_daily_ann": round(sortino, 4),
        "calmar_ratio": round(calmar, 4),
        "psr_vs_zero": round(_psr(rets), 4),
        "daily_sharpe_raw": round((statistics.fmean(rets) / sd_rets) if sd_rets > 1e-12 else 0.0, 6),
        "trades": len(trades),
        "long_trades": long_n,
        "short_trades": len(trades) - long_n,
        "win_rate_pct": round(len(wins) / len(trades) * 100.0, 2) if trades else 0.0,
        "profit_factor": round(profit_factor, 4),
        "avg_trade_pct": round(statistics.fmean(tr_rets) * 100.0, 4) if tr_rets else 0.0,
        "avg_hold_bars": round(avg_hold_bars, 2),
        "avg_hold_hours": round(avg_hold_hours, 2),
        "overnight_trades": overnight_trades,
        "exposure_pct": round(exposure_bars / (n - 1) * 100.0, 2),
        "buy_hold_return_pct": round(bh_total * 100.0, 4),
        "excess_vs_buy_hold_pct": round((total_ret - bh_total) * 100.0, 4),
        "beta_to_underlying": round(beta_ratio, 4),
        "corr_to_underlying": round(corr_ratio, 4),
        "is_return_pct": round(is_ret * 100.0, 4),
        "is_sharpe_ann": round(is_sharpe, 4),
        "is_max_drawdown_pct": round(is_dd * 100.0, 4),
        "oos_return_pct": round(oos_ret * 100.0, 4),
        "oos_sharpe_ann": round(oos_sharpe, 4),
        "oos_max_drawdown_pct": round(oos_dd * 100.0, 4),
        "oos_fraction": opt.oos_fraction,
        "oos_days": oos_days_cnt,
        "initial_capital": opt.initial_capital,
        "ending_equity_usd": round(opt.initial_capital * end_eq, 2),
        "cost_bps_per_side": round(avg_rt_bps * 0.5, 3),
        "sl_pct": opt.sl_pct,
        "tp_pct": opt.tp_pct,
        "time_stop_bars": opt.time_stop_bars,
        "eod_flat_hour_utc": opt.eod_flat_hour_utc,
        "liquidated": bool(liquidated or end_eq <= 0.0),
        # Pair-trading specific diagnostics (Box Inventory Cap + Type-A Ladders + real USD accounting)
        "execution_model": "gsr_pairs_2leg",
        "accounting_mode": acct_mode,
        "full_cash_1x": bool(full_cash_1x) if acct_mode == "inventory_cap_oz" else False,
        "split_mode": sp_mode,
        "corr_freeze_floor": round(cf_floor, 4),
        "max_oz_xau": round(float(max_oz_xau), 4),
        "max_oz_xag": round(float(max_oz_xag), 4),
        "net_pnl_usd": round(net_pnl_usd, 2),
        "max_dd_usd": round(max_dd_usd, 2),
        "pnl_to_dd_ratio": round(pnl_to_dd, 4),
        "avg_oz_xau": round(avg_oz_xau, 4),
        "avg_oz_xag": round(avg_oz_xag, 4),
        "peak_oz_xau": round(peak_oz_xau, 4),
        "peak_oz_xag": round(peak_oz_xag, 4),
        "peak_notional_usd": round(peak_notional_usd, 2),
        "peak_entry_leverage": round(peak_entry_leverage, 4),
        "peak_gross_leverage": round(peak_gross_leverage, 4),
        "cash_scaled_entries": int(cash_scaled_entries),
        "peak_margin_100x_usd": round(peak_margin_100x, 2),
        "safe_cash_100x_usd": round(safe_cash_100x, 2),
        "total_spread_usd": round(total_spread_usd, 2),
        "total_swap_usd": round(total_swap_usd, 2),
        "worst_trade_usd": round(worst_trade_usd, 2),
        "hedge_mode": mode,
        "hedge_window": int(hedge_window),
        "size_mode": smode,
        "avg_gross_scale": round(statistics.fmean(scale_samples) if scale_samples else 1.0, 4),
        "min_gross_scale": round(min(scale_samples) if scale_samples else 1.0, 4),
        "max_gross_scale": round(max(scale_samples) if scale_samples else 1.0, 4),
        "target_vol_ann": round(float(target_vol_ann), 3) if smode != "fixed_1x" else 0.0,
        "gross_exposure": round(statistics.fmean(scale_samples) if scale_samples else 1.0, 4),
        "avg_w_xau": round(avg_wa, 4),
        "avg_w_xag": round(1.0 - avg_wa, 4),
        "beta_to_xau": round(beta_xau, 4),
        "corr_to_xau": round(corr_xau, 4),
        "beta_to_xag": round(beta_xag, 4),
        "corr_to_xag": round(corr_xag, 4),
        "avg_rt_spread_bps": round(avg_rt_bps, 3),
        "total_spread_cost_pct": round(total_spread_cost * 100.0, 3),
        "total_swap_pnl_pct": round(total_swap_pnl * 100.0, 3),
        "broker_name": specs.broker_name,
    }
    daily_series = {
        "start_date": _iso(t_[0]),
        "strategy_bp": [int(round(r * 10_000.0)) for r in rets],
        "underlying_bp": [int(round(r * 10_000.0)) for r in bh_ratio],
        "oos_start_index": max(split_day, 0),
    }
    return AlphaResult(
        symbol="GSR",
        timeframe=timeframe,
        direction=direction,
        bar_count=n,
        start_utc=_iso(t_[0]),
        end_utc=_iso(t_[-1]),
        days_covered=float(len(rets)),
        metrics=metrics,
        daily_series=daily_series,
    )


__all__ = [
    "DEFAULT_GSR_DAYS_BY_TIMEFRAME",
    "DEFAULT_GSR_FULL_CASH_1X",
    "DEFAULT_GSR_HEDGE_MODE",
    "DEFAULT_GSR_HEDGE_WINDOW",
    "DEFAULT_GSR_INITIAL_CAPITAL",
    "DEFAULT_GSR_MAX_OZ_XAG",
    "DEFAULT_GSR_MAX_OZ_XAU",
    "DEFAULT_GSR_MIN_SIZE",
    "DEFAULT_GSR_SIZE_MODE",
    "DEFAULT_GSR_SIZE_WINDOW",
    "DEFAULT_GSR_SPLIT_MODE",
    "DEFAULT_GSR_TARGET_VOL_ANN",
    "GSR_ALLOWED_TIMEFRAMES",
    "GSR_INTRADAY_TIMEFRAMES",
    "GSR_LADDER_FAMILIES",
    "GSR_TWO_LEG_FAMILIES",
    "GsrLadderContext",
    "HEDGE_MODES",
    "PairBrokerSpecs",
    "PairSeries",
    "SIZE_MODES",
    "SPLIT_MODES",
    "SPLIT_MODE_CONFIGS",
    "build_gsr_ladder_context",
    "build_gsr_positions",
    "compute_causal_hedge_weights",
    "compute_causal_pair_diagnostics",
    "compute_causal_size_scalars",
    "load_gsr_pair_series",
    "resolve_gsr_data_dir",
    "run_gsr_pairs_backtest",
    "sig_gsr_carry_regime_trend",
    "sig_gsr_coint_residual",
    "sig_gsr_cross_leg_momentum",
    "sig_gsr_macro_percentile_grid",
    "sig_gsr_modern_math_manifold",
    "sig_gsr_nuclear_decay_cascade",
    "sig_gsr_quantum_potential_well",
    "sig_gsr_regime_switch",
    "sig_gsr_session_orb",
    "sig_gsr_shock_overreaction",
    "sig_gsr_squeeze_breakout",
    "sig_gsr_vol_spread_divergence",
    "with_generic_venue_costs",
]

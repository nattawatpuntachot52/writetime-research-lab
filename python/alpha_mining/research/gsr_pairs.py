"""Causal 2-leg Gold/Silver Ratio (GSR = XAUUSD / XAGUSD) Pairs Trading engine.

Execution & Accounting Model (zero lookahead, Gross Exposure = 1.0x):
    * Position ``pos in {-1, 0, +1}`` decided at bar ``i`` close and filled at bar ``i + 1`` open:
        - ``pos = +1`` (Long GSR):  Long  ``w_a`` of XAUUSD + Short ``w_b`` of XAGUSD
        - ``pos = -1`` (Short GSR): Short ``w_a`` of XAUUSD + Long  ``w_b`` of XAGUSD
    * Gross Exposure is strictly normalized to ``|w_a| + |w_b| == 1.0`` (directly comparable to
      single-asset ``1x`` Alpha models on the unified dashboard).
    * Three causal hedge-ratio sizing modes compete head-to-head as strategy parameters:
        - ``vol_parity``:     inverse rolling volatility parity ``w_a = sig_b / (sig_a + sig_b)``
        - ``ols_beta``:       causal rolling OLS beta-neutral ``beta = cov(r_a, r_b) / var(r_b)``,
                              ``w_a = 1 / (1 + beta)``, ``w_b = beta / (1 + beta)``
        - ``dollar_neutral``: static ``50% / 50%`` notional split
      Weights are computed strictly from bars ``<= j - 1`` and locked at trade entry (no free
      intrabar rebalancing).
    * Real broker execution friction on BOTH legs (Valetax MT5 ``XAUUSD.vxc`` & ``XAGUSD.vxc``):
        - Entry & exit half-spread from each bar's recorded MT5 ``spread`` column (with a
          conservative floor at the broker median live spread whenever historical bars record 0)
          plus an explicit per-side safety slippage buffer.
        - Asymmetric daily overnight swap carry applied at UTC day rollovers with Wednesday 3x
          triple-swap rollover (``swap_rollover3days = 3``). Intraday EOD-flat strategies avoid
          overnight rollover and incur zero swap carry.
    * Strictly inner-joined timestamps across XAUUSD & XAGUSD (never forward-fills a missing leg).
"""

from __future__ import annotations

import csv
import json
import math
import statistics
from dataclasses import dataclass
from datetime import date, datetime, timedelta, timezone
from pathlib import Path
from typing import Any, Sequence

from .alpha_backtest import AlphaBacktestOptions, AlphaResult, _beta_corr, _iso, _psr, _stats
from .alpha_signals import DAY_MS, HOUR_MS, TIMEFRAME_MS, Series

HEDGE_MODES: tuple[str, ...] = ("vol_parity", "ols_beta", "dollar_neutral")
GSR_ALLOWED_TIMEFRAMES: tuple[str, ...] = ("15m", "30m", "1h", "4h", "1d")
GSR_INTRADAY_TIMEFRAMES: tuple[str, ...] = ("15m", "30m")
DEFAULT_GSR_HEDGE_MODE = "vol_parity"
DEFAULT_GSR_HEDGE_WINDOW = 60

# Calibrated to dense Valetax MT5 overlapping history (M15 minimum; 1m and 5m disabled).
DEFAULT_GSR_DAYS_BY_TIMEFRAME: dict[str, int] = {
    "15m": 730,
    "30m": 730,
    "1h": 730,
    "4h": 1460,
    "1d": 2190,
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


def compute_causal_hedge_weights(
    pair: PairSeries,
    hedge_mode: str = DEFAULT_GSR_HEDGE_MODE,
    hedge_window: int = DEFAULT_GSR_HEDGE_WINDOW,
    *,
    min_leg_weight: float = 0.20,
) -> tuple[list[float], list[float]]:
    """Compute strictly causal 2-leg weights ``(w_a[i], w_b[i])`` normalized to ``w_a + w_b == 1.0``.

    ``w_a[i]`` and ``w_b[i]`` depend ONLY on closes ``0..i`` (zero lookahead).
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

    # Causal log returns r_a[i], r_b[i] for i >= 1
    ra = [0.0] * n
    rb = [0.0] * n
    ac, bc = pair.a_c, pair.b_c
    for i in range(1, n):
        ra[i] = math.log(ac[i] / ac[i - 1])
        rb[i] = math.log(bc[i] / bc[i - 1])

    w_a = [0.5] * n
    w_b = [0.5] * n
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

        if mode == "vol_parity":
            sa = math.sqrt(va)
            sb = math.sqrt(vb)
            denom = sa + sb
            if denom > 1e-12:
                wa_raw = sb / denom
                wa = min(hi_w, max(lo_w, wa_raw))
            else:
                wa = 0.5
        else:  # ols_beta: R_pair = w_a * r_a - w_b * r_b, neutral when w_b = beta * w_a, beta = cov(r_a, r_b) / var(r_b)
            cov = sum_ab * inv_c - ma * mb
            if vb > 1e-15 and cov > 0.0:
                beta = cov / vb
                wa_raw = 1.0 / (1.0 + beta)
                wa = min(hi_w, max(lo_w, wa_raw))
            else:
                # Fallback to vol_parity if rolling covariance is non-positive
                sa = math.sqrt(va)
                sb = math.sqrt(vb)
                wa = min(hi_w, max(lo_w, sb / (sa + sb))) if (sa + sb) > 1e-12 else 0.5

        w_a[i] = wa
        w_b[i] = 1.0 - wa

    return w_a, w_b


def run_gsr_pairs_backtest(
    pair: PairSeries,
    desired: Sequence[int],
    opt: AlphaBacktestOptions,
    *,
    hedge_mode: str = DEFAULT_GSR_HEDGE_MODE,
    hedge_window: int = DEFAULT_GSR_HEDGE_WINDOW,
    timeframe: str = "",
    direction: str = "long_short",
) -> AlphaResult:
    """Execute a strictly causal 2-leg GSR Pairs Trading backtest at Gross Exposure = 1.0x."""
    opt.validate()
    n = len(pair)
    if n < 50:
        raise ValueError(f"insufficient bars for GSR pairs backtest ({n} < 50)")
    if len(desired) != n:
        raise ValueError("desired positions length must equal number of bars")

    mode = str(hedge_mode or DEFAULT_GSR_HEDGE_MODE).strip().lower()
    if mode not in HEDGE_MODES:
        raise ValueError(f"unknown hedge_mode {hedge_mode!r}; expected one of {HEDGE_MODES}")

    w_a_arr, w_b_arr = compute_causal_hedge_weights(pair, hedge_mode=mode, hedge_window=hedge_window)
    specs = pair.broker_specs
    pt_a = specs.point_a
    pt_b = specs.point_b
    extra_slip = specs.extra_slippage_bps_per_side / 10_000.0
    sl = opt.sl_pct / 100.0
    tp = opt.tp_pct / 100.0

    t_ = pair.t
    ao, ac, asp = pair.a_o, pair.a_c, pair.a_sp
    bo, bc, bsp = pair.b_o, pair.b_c, pair.b_sp

    cur_eq = 1.0
    eq = [1.0] * n
    pos = 0
    eq_entry = 1.0
    entry_a = 0.0
    entry_b = 0.0
    entry_wa = 0.5
    entry_wb = 0.5
    entry_cost = 0.0
    trade_swap = 0.0
    entry_i = 0
    bars_in = 0
    blocked = 0
    exposure_bars = 0

    total_spread_cost = 0.0
    total_swap_pnl = 0.0
    wa_samples: list[float] = []
    rt_spread_bps_samples: list[float] = []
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
        rt_spread_bps_samples.append((entry_cost + exit_cost) * 10_000.0)
        trades.append((entry_i, idx, pos, r_net))
        pos = 0

    eod_h = opt.eod_flat_hour_utc if (opt.eod_flat_hour_utc is not None and pair.tf_ms < DAY_MS) else None
    liquidated = False

    for j in range(1, n):
        if liquidated:
            eq[j] = 0.0
            continue
        want = int(desired[j - 1])
        day_j = t_[j] // DAY_MS
        prev_day = t_[j - 1] // DAY_MS

        # Apply real Valetax overnight swap carry ONLY when an open position crosses UTC day rollover.
        if pos != 0 and day_j != prev_day:
            prev_wd = date.fromordinal(prev_day + 719163).weekday()  # 0=Mon, 1=Tue, 2=Wed, 3=Thu, 4=Fri
            # MT5 swap_rollover3days == 3 means Wednesday triple swap (weekday 2).
            mult_a = 3.0 if prev_wd == (specs.rollover3days_a - 1) else 1.0
            mult_b = 3.0 if prev_wd == (specs.rollover3days_b - 1) else 1.0
            sw_a_pts = specs.swap_long_a if pos == 1 else specs.swap_short_a
            sw_b_pts = specs.swap_short_b if pos == 1 else specs.swap_long_b
            carry_a = mult_a * (sw_a_pts * pt_a / ao[j]) * entry_wa
            carry_b = mult_b * (sw_b_pts * pt_b / bo[j]) * entry_wb
            trade_swap += carry_a + carry_b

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
            entry_wa = w_a_arr[j - 1]
            entry_wb = w_b_arr[j - 1]
            entry_cost = _half_cost(j, entry_wa, entry_wb, entry_a, entry_b)
            trade_swap = 0.0
            entry_i = j
            bars_in = 0
            wa_samples.append(entry_wa)

        if pos != 0:
            exposure_bars += 1
            bars_in += 1
            ret_a_c = (ac[j] / entry_a) - 1.0
            ret_b_c = (bc[j] / entry_b) - 1.0
            gross_c = pos * (entry_wa * ret_a_c - entry_wb * ret_b_c)
            mtm_r = gross_c - entry_cost + trade_swap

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

    if pos != 0:
        _close_trade(ac[-1], bc[-1], n - 1)
        eq[-1] = cur_eq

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

    split_bar = int(n * (1.0 - opt.oos_fraction))
    split_day = t_[split_bar] // DAY_MS - d0
    is_rets, oos_rets = rets[:split_day], rets[split_day:]
    is_ret, is_sharpe, is_dd = _stats(is_rets, ppy)
    oos_ret, oos_sharpe, oos_dd = _stats(oos_rets, ppy)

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
        "oos_days": len(oos_rets),
        "initial_capital": opt.initial_capital,
        "ending_equity_usd": round(opt.initial_capital * end_eq, 2),
        "cost_bps_per_side": round(avg_rt_bps * 0.5, 3),
        "sl_pct": opt.sl_pct,
        "tp_pct": opt.tp_pct,
        "time_stop_bars": opt.time_stop_bars,
        "eod_flat_hour_utc": opt.eod_flat_hour_utc,
        "liquidated": bool(liquidated or end_eq <= 0.0),
        # Pair-trading specific diagnostics (market-neutrality + broker carry transparency)
        "execution_model": "gsr_pairs_2leg",
        "hedge_mode": mode,
        "hedge_window": int(hedge_window),
        "gross_exposure": 1.0,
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
    "DEFAULT_GSR_HEDGE_MODE",
    "DEFAULT_GSR_HEDGE_WINDOW",
    "GSR_ALLOWED_TIMEFRAMES",
    "GSR_INTRADAY_TIMEFRAMES",
    "HEDGE_MODES",
    "PairBrokerSpecs",
    "PairSeries",
    "compute_causal_hedge_weights",
    "load_gsr_pair_series",
    "resolve_gsr_data_dir",
    "run_gsr_pairs_backtest",
]

"""Causal directional Alpha signal families for the Daily Alpha Mining Factory.

Every family returns ``desired[i] in {-1, 0, +1}``: the position the strategy WANTS to hold during
bar ``i + 1`` using ONLY information available at the close of bar ``i`` (zero lookahead). The
backtest engine fills it at the open of bar ``i + 1``. Causality is enforced by a unit test that
truncates the series and verifies the prefix of the signal never changes.

Families (all multi-timeframe, usable on XAUUSD and ETHUSDT):
    momentum_roc, ma_cross, heiken_ma_cross, donchian_breakout, session_time, impulse_efficiency,
    ibs_reversion, rsi_reversion, rsi_regime, bollinger_reversion, vol_expansion_breakout,
    asia_range_breakout, calendar_turn
"""

from __future__ import annotations

import math
from collections import deque
from dataclasses import dataclass
from datetime import date
from typing import Any, Callable, Sequence

NAN = float("nan")
DAY_MS = 86_400_000
HOUR_MS = 3_600_000

TIMEFRAME_MS: dict[str, int] = {
    "1m": 60_000,
    "5m": 300_000,
    "15m": 900_000,
    "30m": 1_800_000,
    "1h": 3_600_000,
    "4h": 14_400_000,
    "1d": 86_400_000,
}

DIRECTIONS = ("long_only", "short_only", "long_short")


class AlphaSpecError(ValueError):
    """Raised for an invalid alpha strategy spec."""


@dataclass(frozen=True)
class Series:
    """Struct-of-arrays OHLCV series (UTC bar open times in ms)."""

    t: tuple[int, ...]
    o: tuple[float, ...]
    h: tuple[float, ...]
    l: tuple[float, ...]
    c: tuple[float, ...]
    tf_ms: int
    v: tuple[float, ...] = ()
    f: tuple[float, ...] = ()

    def __len__(self) -> int:
        return len(self.c)

    @staticmethod
    def from_bars(
        bars: Sequence[Any],
        tf_ms: int,
        *,
        funding: Sequence[float] = (),
    ) -> "Series":
        return Series(
            t=tuple(int(b.open_time_ms) for b in bars),
            o=tuple(float(b.open) for b in bars),
            h=tuple(float(b.high) for b in bars),
            l=tuple(float(b.low) for b in bars),
            c=tuple(float(b.close) for b in bars),
            tf_ms=int(tf_ms),
            v=tuple(float(getattr(b, "volume", 0.0)) for b in bars),
            f=tuple(float(x) for x in funding) if funding else (),
        )

    def truncate(self, n: int) -> "Series":
        return Series(
            self.t[:n],
            self.o[:n],
            self.h[:n],
            self.l[:n],
            self.c[:n],
            self.tf_ms,
            self.v[:n] if self.v else (),
            self.f[:n] if self.f else (),
        )


# --------------------------------------------------------------------------- indicators


def sma(vals: Sequence[float], n: int) -> list[float]:
    out = [NAN] * len(vals)
    if n < 1:
        raise AlphaSpecError("sma period must be >= 1")
    s = 0.0
    for i, v in enumerate(vals):
        s += v
        if i >= n:
            s -= vals[i - n]
        if i >= n - 1:
            out[i] = s / n
    return out


def ema(vals: Sequence[float], n: int) -> list[float]:
    out = [NAN] * len(vals)
    if n < 1:
        raise AlphaSpecError("ema period must be >= 1")
    if not vals:
        return out
    a = 2.0 / (n + 1.0)
    cur = vals[0]
    for i, v in enumerate(vals):
        cur = v if i == 0 else a * v + (1.0 - a) * cur
        if i >= n - 1:
            out[i] = cur
    return out


def rolling_std(vals: Sequence[float], n: int) -> list[float]:
    out = [NAN] * len(vals)
    s = 0.0
    s2 = 0.0
    for i, v in enumerate(vals):
        s += v
        s2 += v * v
        if i >= n:
            old = vals[i - n]
            s -= old
            s2 -= old * old
        if i >= n - 1:
            m = s / n
            var = max(s2 / n - m * m, 0.0)
            out[i] = math.sqrt(var)
    return out


def prev_window_extreme(vals: Sequence[float], n: int, *, is_max: bool) -> list[float]:
    """Extreme of ``vals[i-n .. i-1]`` (previous n bars, excluding bar i)."""
    out = [NAN] * len(vals)
    dq: deque[int] = deque()
    for i in range(len(vals)):
        # window for i is [i-n, i-1]
        while dq and dq[0] < i - n:
            dq.popleft()
        if i >= n and dq:
            out[i] = vals[dq[0]]
        # push i for future windows
        if is_max:
            while dq and vals[dq[-1]] <= vals[i]:
                dq.pop()
        else:
            while dq and vals[dq[-1]] >= vals[i]:
                dq.pop()
        dq.append(i)
    return out


def true_range(h: Sequence[float], l: Sequence[float], c: Sequence[float]) -> list[float]:
    tr = [h[0] - l[0]] if h else []
    for i in range(1, len(c)):
        tr.append(max(h[i] - l[i], abs(h[i] - c[i - 1]), abs(l[i] - c[i - 1])))
    return tr


def atr_wilder(h: Sequence[float], l: Sequence[float], c: Sequence[float], n: int) -> list[float]:
    tr = true_range(h, l, c)
    out = [NAN] * len(tr)
    if len(tr) < n:
        return out
    cur = sum(tr[:n]) / n
    out[n - 1] = cur
    for i in range(n, len(tr)):
        cur = (cur * (n - 1) + tr[i]) / n
        out[i] = cur
    return out


def rsi_wilder(c: Sequence[float], n: int) -> list[float]:
    out = [NAN] * len(c)
    if len(c) <= n:
        return out
    gain = 0.0
    loss = 0.0
    for i in range(1, n + 1):
        d = c[i] - c[i - 1]
        gain += max(d, 0.0)
        loss += max(-d, 0.0)
    avg_g = gain / n
    avg_l = loss / n
    out[n] = 100.0 if avg_l == 0 else 100.0 - 100.0 / (1.0 + avg_g / avg_l)
    for i in range(n + 1, len(c)):
        d = c[i] - c[i - 1]
        avg_g = (avg_g * (n - 1) + max(d, 0.0)) / n
        avg_l = (avg_l * (n - 1) + max(-d, 0.0)) / n
        out[i] = 100.0 if avg_l == 0 else 100.0 - 100.0 / (1.0 + avg_g / avg_l)
    return out


def heiken_ashi_close_open(s: Series) -> tuple[list[float], list[float]]:
    ha_c = [(s.o[i] + s.h[i] + s.l[i] + s.c[i]) / 4.0 for i in range(len(s))]
    ha_o = [0.0] * len(s)
    for i in range(len(s)):
        ha_o[i] = (s.o[i] + s.c[i]) / 2.0 if i == 0 else (ha_o[i - 1] + ha_c[i - 1]) / 2.0
    return ha_c, ha_o


# --------------------------------------------------------------------------- calendar helpers


def _next_bar_epoch_days_hours(s: Series) -> tuple[list[int], list[int]]:
    """Epoch-day index and UTC hour of the NEXT bar's open (the bar the decision applies to)."""
    days: list[int] = []
    hours: list[int] = []
    for t in s.t:
        nt = t + s.tf_ms
        days.append(nt // DAY_MS)
        hours.append((nt // HOUR_MS) % 24)
    return days, hours


_DATE_CACHE: dict[int, date] = {}


def _date_of_epoch_day(d: int) -> date:
    cached = _DATE_CACHE.get(d)
    if cached is None:
        cached = date.fromordinal(d + 719163)
        _DATE_CACHE[d] = cached
    return cached


def _weekday_of_epoch_day(d: int) -> int:
    return (d + 3) % 7  # Monday=0 ... Sunday=6 (1970-01-01 was a Thursday)


def _in_hour_window(hour: int, start: int, end: int) -> bool:
    if start == end:
        return True
    if start < end:
        return start <= hour < end
    return hour >= start or hour < end


# --------------------------------------------------------------------------- family helpers


def _p(p: dict[str, Any], key: str, default: Any, cast: Callable[[Any], Any] = float) -> Any:
    val = p.get(key, default)
    try:
        out = cast(val)
    except (TypeError, ValueError) as exc:
        raise AlphaSpecError(f"invalid parameter {key}={val!r}") from exc
    if isinstance(out, float) and not math.isfinite(out):
        raise AlphaSpecError(f"non-finite parameter {key}={val!r}")
    return out


def _finite(*xs: float) -> bool:
    return all(not math.isnan(x) for x in xs)


def _state_cross(
    fast: Sequence[float],
    slow: Sequence[float],
    allow_long: bool,
    allow_short: bool,
    block_entry_weekdays: Sequence[int],
    next_days: Sequence[int],
) -> list[int]:
    """Event-based crossover machine (MT5-faithful): act only on a fast/slow cross.

    Cross up   -> close short; open long if allowed and the next bar's weekday is not blocked.
    Cross down -> close long;  open short if allowed and the next bar's weekday is not blocked.
    Blocked-weekday entries stay flat until the next cross (they are NOT re-attempted).
    """
    n = len(fast)
    out = [0] * n
    pos = 0
    prev_state = 0
    blocked = set(int(x) for x in block_entry_weekdays)
    for i in range(n):
        f, s_ = fast[i], slow[i]
        if _finite(f, s_):
            state = 1 if f > s_ else (-1 if f < s_ else prev_state)
            if prev_state != 0 and state != prev_state:
                day_blocked = bool(blocked) and _weekday_of_epoch_day(next_days[i]) in blocked
                if state == 1:
                    pos = 1 if (allow_long and not day_blocked) else 0
                else:
                    pos = -1 if (allow_short and not day_blocked) else 0
            prev_state = state
        out[i] = pos
    return out


# --------------------------------------------------------------------------- families


def sig_momentum_roc(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    k = _p(p, "lookback", 14, int)
    thr = _p(p, "threshold_pct", 0.0) / 100.0
    if k < 1:
        raise AlphaSpecError("lookback must be >= 1")
    c = s.c
    out = [0] * len(c)
    for i in range(k, len(c)):
        roc = c[i] / c[i - k] - 1.0
        if roc > thr and allow_long:
            out[i] = 1
        elif roc < -thr and allow_short:
            out[i] = -1
    return out


def _ma(kind: str, vals: Sequence[float], n: int) -> list[float]:
    if kind == "sma":
        return sma(vals, n)
    if kind == "ema":
        return ema(vals, n)
    raise AlphaSpecError(f"unknown ma kind {kind!r}")


def sig_ma_cross(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    kind = str(p.get("ma", "sma")).lower()
    fast_n = _p(p, "fast", 20, int)
    slow_n = _p(p, "slow", 50, int)
    if fast_n >= slow_n:
        raise AlphaSpecError("fast must be < slow")
    fast = _ma(kind, s.c, fast_n)
    slow = _ma(kind, s.c, slow_n)
    nd, _ = _next_bar_epoch_days_hours(s)
    return _state_cross(fast, slow, allow_long, allow_short, list(p.get("block_entry_weekdays", [])), nd)


def sig_heiken_ma_cross(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    kind = str(p.get("ma", "sma")).lower()
    fast_n = _p(p, "fast", 12, int)
    slow_n = _p(p, "slow", 26, int)
    if fast_n >= slow_n:
        raise AlphaSpecError("fast must be < slow")
    ha_c, _ = heiken_ashi_close_open(s)
    fast = _ma(kind, ha_c, fast_n)
    slow = _ma(kind, ha_c, slow_n)
    nd, _ = _next_bar_epoch_days_hours(s)
    return _state_cross(fast, slow, allow_long, allow_short, list(p.get("block_entry_weekdays", [])), nd)


def sig_donchian_breakout(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    entry_n = _p(p, "entry", 40, int)
    exit_n = _p(p, "exit", 10, int)
    atr_n = _p(p, "atr_period", 14, int)
    squeeze = _p(p, "squeeze_ratio", 0.0)
    if entry_n < 2 or exit_n < 1:
        raise AlphaSpecError("entry must be >= 2 and exit >= 1")
    hh = prev_window_extreme(s.h, entry_n, is_max=True)
    ll = prev_window_extreme(s.l, entry_n, is_max=False)
    xh = prev_window_extreme(s.h, exit_n, is_max=True)
    xl = prev_window_extreme(s.l, exit_n, is_max=False)
    atr_fast = atr_wilder(s.h, s.l, s.c, atr_n) if squeeze > 0 else []
    atr_slow = sma(atr_fast, atr_n * 4) if squeeze > 0 else []
    c = s.c
    out = [0] * len(c)
    pos = 0
    for i in range(len(c)):
        if not _finite(hh[i], ll[i], xh[i], xl[i]):
            continue
        if pos == 1 and c[i] < xl[i]:
            pos = 0
        elif pos == -1 and c[i] > xh[i]:
            pos = 0
        if pos == 0:
            ok = True
            if squeeze > 0:
                a, b = atr_fast[i - 1] if i else NAN, atr_slow[i - 1] if i else NAN
                ok = _finite(a, b) and b > 0 and a <= squeeze * b
            if ok and allow_long and c[i] > hh[i]:
                pos = 1
            elif ok and allow_short and c[i] < ll[i]:
                pos = -1
        out[i] = pos
    return out


def sig_session_time(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    start = _p(p, "start_hour_utc", 20, int) % 24
    end = _p(p, "end_hour_utc", 4, int) % 24
    mode = str(p.get("mode", "long_inside"))
    weekdays = set(int(x) for x in p.get("weekdays", []))
    if mode not in {"long_inside", "short_inside", "long_inside_short_outside"}:
        raise AlphaSpecError(f"unknown session mode {mode!r}")
    days, hours = _next_bar_epoch_days_hours(s)
    out = [0] * len(s)
    for i in range(len(s)):
        inside = _in_hour_window(hours[i], start, end)
        if weekdays and _weekday_of_epoch_day(days[i]) not in weekdays:
            inside = False
        if mode == "long_inside":
            out[i] = 1 if inside else 0
        elif mode == "short_inside":
            out[i] = -1 if inside else 0
        else:
            out[i] = 1 if inside else -1
        if out[i] == 1 and not allow_long:
            out[i] = 0
        if out[i] == -1 and not allow_short:
            out[i] = 0
    return out


def sig_impulse_efficiency(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    k = _p(p, "k", 3, int)
    w = _p(p, "w", 20, int)
    z_th = _p(p, "z_threshold", 2.0)
    er_th = _p(p, "er_threshold", 0.75)
    hold = _p(p, "hold_bars", 12, int)
    mode = str(p.get("mode", "continuation"))
    if mode not in {"continuation", "reversal"}:
        raise AlphaSpecError(f"unknown impulse mode {mode!r}")
    c = s.c
    n = len(c)
    ret1 = [0.0] * n
    for i in range(1, n):
        ret1[i] = math.log(c[i] / c[i - 1]) if c[i - 1] > 0 and c[i] > 0 else 0.0
    absd = [0.0] * n
    for i in range(1, n):
        absd[i] = abs(c[i] - c[i - 1])
    out = [0] * n
    remaining = 0
    side = 0
    cum_abs = [0.0] * n
    run = 0.0
    for i in range(n):
        run += absd[i]
        cum_abs[i] = run
    for i in range(k + w, n):
        # pre-move volatility uses bars strictly BEFORE the impulse window: (i-k-w, i-k]
        seg = ret1[i - k - w + 1 : i - k + 1]
        rms = math.sqrt(sum(x * x for x in seg) / w)
        move = math.log(c[i] / c[i - k]) if c[i - k] > 0 else 0.0
        path = cum_abs[i] - cum_abs[i - k]
        er = abs(c[i] - c[i - k]) / path if path > 0 else 0.0
        z = move / (rms * math.sqrt(k)) if rms > 0 else 0.0
        if abs(z) >= z_th and er >= er_th:
            direction = 1 if z > 0 else -1
            if mode == "reversal":
                direction = -direction
            if (direction == 1 and allow_long) or (direction == -1 and allow_short):
                side = direction
                remaining = hold
        if remaining > 0:
            out[i] = side
            remaining -= 1
    return out


def sig_ibs_reversion(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    low_th = _p(p, "low_threshold", 0.2)
    high_th = _p(p, "high_threshold", 0.8)
    exit_long = _p(p, "exit_long", 0.7)
    exit_short = _p(p, "exit_short", 0.3)
    trend_n = _p(p, "trend_sma", 0, int)
    max_hold = _p(p, "max_hold", 10, int)
    trend = sma(s.c, trend_n) if trend_n > 0 else []
    out = [0] * len(s)
    pos = 0
    held = 0
    for i in range(len(s)):
        rng = s.h[i] - s.l[i]
        ibs = (s.c[i] - s.l[i]) / rng if rng > 0 else 0.5
        if pos != 0:
            held += 1
            if (pos == 1 and ibs >= exit_long) or (pos == -1 and ibs <= exit_short) or held >= max_hold:
                pos = 0
        if pos == 0:
            ok_trend_long = ok_trend_short = True
            if trend_n > 0:
                if math.isnan(trend[i]):
                    ok_trend_long = ok_trend_short = False
                else:
                    ok_trend_long = s.c[i] > trend[i]
                    ok_trend_short = s.c[i] < trend[i]
            if allow_long and ibs <= low_th and ok_trend_long:
                pos, held = 1, 0
            elif allow_short and ibs >= high_th and ok_trend_short:
                pos, held = -1, 0
        out[i] = pos
    return out


def sig_rsi_reversion(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    n = _p(p, "period", 14, int)
    buy_below = _p(p, "buy_below", 30.0)
    sell_above = _p(p, "sell_above", 70.0)
    exit_long = _p(p, "exit_long", 50.0)
    exit_short = _p(p, "exit_short", 50.0)
    rsi = rsi_wilder(s.c, n)
    out = [0] * len(s)
    pos = 0
    for i in range(len(s)):
        r = rsi[i]
        if math.isnan(r):
            continue
        if pos == 1 and r >= exit_long:
            pos = 0
        elif pos == -1 and r <= exit_short:
            pos = 0
        if pos == 0:
            if allow_long and r <= buy_below:
                pos = 1
            elif allow_short and r >= sell_above:
                pos = -1
        out[i] = pos
    return out


def sig_rsi_regime(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    n = _p(p, "period", 14, int)
    hi = _p(p, "upper", 55.0)
    mid = _p(p, "mid", 50.0)
    lo = _p(p, "lower", 45.0)
    rsi = rsi_wilder(s.c, n)
    out = [0] * len(s)
    pos = 0
    for i in range(len(s)):
        r = rsi[i]
        if math.isnan(r):
            continue
        if pos == 1 and r < mid:
            pos = 0
        elif pos == -1 and r > mid:
            pos = 0
        if pos == 0:
            if allow_long and r > hi:
                pos = 1
            elif allow_short and r < lo:
                pos = -1
        out[i] = pos
    return out


def sig_bollinger_reversion(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    n = _p(p, "period", 20, int)
    k = _p(p, "k", 2.0)
    exit_z = _p(p, "exit_z", 0.0)
    mean = sma(s.c, n)
    sd = rolling_std(s.c, n)
    out = [0] * len(s)
    pos = 0
    for i in range(len(s)):
        if not _finite(mean[i], sd[i]) or sd[i] <= 0:
            continue
        z = (s.c[i] - mean[i]) / sd[i]
        if pos == 1 and z >= exit_z:
            pos = 0
        elif pos == -1 and z <= -exit_z:
            pos = 0
        if pos == 0:
            if allow_long and z <= -k:
                pos = 1
            elif allow_short and z >= k:
                pos = -1
        out[i] = pos
    return out


def sig_vol_expansion_breakout(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    n = _p(p, "atr_period", 14, int)
    k = _p(p, "k_atr", 1.5)
    hold = _p(p, "hold_bars", 6, int)
    atr = atr_wilder(s.h, s.l, s.c, n)
    out = [0] * len(s)
    remaining = 0
    side = 0
    for i in range(1, len(s)):
        a = atr[i - 1]
        if not math.isnan(a) and a > 0:
            d = s.c[i] - s.c[i - 1]
            if d > k * a and allow_long:
                side, remaining = 1, hold
            elif d < -k * a and allow_short:
                side, remaining = -1, hold
        if remaining > 0:
            out[i] = side
            remaining -= 1
    return out


def sig_asia_range_breakout(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    r0 = _p(p, "range_start_hour_utc", 0, int)
    r1 = _p(p, "range_end_hour_utc", 7, int)
    eod = _p(p, "eod_hour_utc", 20, int)
    max_range_pct = _p(p, "max_range_pct", 0.0) / 100.0
    if not (0 <= r0 < r1 <= eod <= 24):
        raise AlphaSpecError("require 0 <= range_start < range_end <= eod <= 24 (same UTC day)")
    out = [0] * len(s)
    cur_day = -1
    hi = NAN
    lo = NAN
    pos = 0
    traded = False
    for i in range(len(s)):
        t_ = s.t[i]
        day = t_ // DAY_MS
        hour = (t_ // HOUR_MS) % 24
        if day != cur_day:
            cur_day, hi, lo, pos, traded = day, NAN, NAN, 0, False
        if r0 <= hour < r1:
            hi = s.h[i] if math.isnan(hi) else max(hi, s.h[i])
            lo = s.l[i] if math.isnan(lo) else min(lo, s.l[i])
        nxt = t_ + s.tf_ms
        next_day = nxt // DAY_MS
        next_hour = (nxt // HOUR_MS) % 24
        if next_day != day or next_hour >= eod or next_hour < r1:
            pos = 0
            out[i] = 0
            continue
        if pos == 0 and not traded and hour >= r1 and _finite(hi, lo):
            width_ok = max_range_pct <= 0 or (hi - lo) / s.c[i] <= max_range_pct
            if width_ok:
                if allow_long and s.c[i] > hi:
                    pos, traded = 1, True
                elif allow_short and s.c[i] < lo:
                    pos, traded = -1, True
        out[i] = pos
    return out


def sig_calendar_turn(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    ranges = [tuple(int(x) for x in r) for r in p.get("days_of_month", [])]
    weekdays = set(int(x) for x in p.get("weekdays", []))
    side = -1 if str(p.get("side", "long")).lower() == "short" else 1
    if side == 1 and not allow_long:
        return [0] * len(s)
    if side == -1 and not allow_short:
        return [0] * len(s)
    if not ranges and not weekdays:
        raise AlphaSpecError("calendar_turn needs days_of_month and/or weekdays")
    days, _ = _next_bar_epoch_days_hours(s)
    out = [0] * len(s)
    for i in range(len(s)):
        d = _date_of_epoch_day(days[i])
        ok_dom = True
        if ranges:
            ok_dom = any((a <= d.day <= b) if a <= b else (d.day >= a or d.day <= b) for a, b in ranges)
        ok_wd = (not weekdays) or (_weekday_of_epoch_day(days[i]) in weekdays)
        out[i] = side if (ok_dom and ok_wd) else 0
    return out


def sig_hurst_variance_regime(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Statistical Lo-MacKinlay Variance Ratio regime switcher (trend when VR > 1+band, mean-revert when VR < 1-band, flat in noise)."""
    q = max(2, _p(p, "lag_q", 4, int))
    w = max(q * 4, _p(p, "window", 48, int))
    band = max(0.02, _p(p, "vr_band", 0.14))
    z_entry = max(0.5, _p(p, "z_entry", 1.6))
    n = len(s)
    out = [0] * n
    if n <= w + q:
        return out

    r1 = [0.0] * n
    rq = [0.0] * n
    for i in range(1, n):
        r1[i] = math.log(max(s.c[i], 1e-9) / max(s.c[i - 1], 1e-9))
        if i >= q:
            rq[i] = math.log(max(s.c[i], 1e-9) / max(s.c[i - q], 1e-9))

    v1 = rolling_std(r1, w)
    vq = rolling_std(rq, w)
    mean_c = sma(s.c, q * 3)
    sd_c = rolling_std(s.c, q * 3)

    pos = 0
    for i in range(w + q, n):
        s1 = v1[i]
        sq = vq[i]
        mc = mean_c[i]
        sc = sd_c[i]
        if not _finite(s1, sq, mc, sc) or s1 <= 1e-12 or sc <= 1e-12:
            continue
        vr = (sq * sq) / (q * s1 * s1)
        z = (s.c[i] - mc) / sc
        if vr > 1.0 + band:
            mom = rq[i]
            if mom > 0 and allow_long:
                pos = 1
            elif mom < 0 and allow_short:
                pos = -1
            else:
                pos = 0
        elif vr < 1.0 - band:
            if pos == 1 and z >= 0.0:
                pos = 0
            elif pos == -1 and z <= 0.0:
                pos = 0
            if pos == 0:
                if z <= -z_entry and allow_long:
                    pos = 1
                elif z >= z_entry and allow_short:
                    pos = -1
        else:
            pos = 0
        out[i] = pos
    return out


def sig_vwap_volume_dislocation(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Rolling VWAP dislocation gated by relative volume surge (absorption_reversion or thrust_breakout)."""
    w = max(5, _p(p, "window", 24, int))
    k = max(0.3, _p(p, "z_vwap", 1.8))
    vol_mult = max(0.5, _p(p, "vol_mult", 1.3))
    mode = str(p.get("mode", "absorption_reversion")).lower()
    hold = max(1, _p(p, "max_hold", 10, int))
    if mode not in {"absorption_reversion", "thrust_breakout"}:
        raise AlphaSpecError(f"invalid vwap_volume_dislocation mode {mode!r}")

    n = len(s)
    vols = list(s.v) if len(s.v) == n and any(v > 0 for v in s.v) else [max(s.h[i] - s.l[i], 1e-9) for i in range(n)]
    typ = [(s.h[i] + s.l[i] + s.c[i]) / 3.0 for i in range(n)]
    vol_ma = sma(vols, w)

    pv_sum = 0.0
    p2v_sum = 0.0
    v_sum = 0.0
    out = [0] * n
    pos = 0
    held = 0
    for i in range(n):
        vi = max(vols[i], 1e-9)
        pi = typ[i]
        pv_sum += pi * vi
        p2v_sum += pi * pi * vi
        v_sum += vi
        if i >= w:
            vo = max(vols[i - w], 1e-9)
            po = typ[i - w]
            pv_sum -= po * vo
            p2v_sum -= po * po * vo
            v_sum -= vo
        if i < w - 1 or v_sum <= 1e-12 or not _finite(vol_ma[i]) or vol_ma[i] <= 1e-12:
            continue
        vwap = pv_sum / v_sum
        var_vw = max(0.0, p2v_sum / v_sum - vwap * vwap)
        sd_vw = math.sqrt(var_vw)
        if sd_vw <= 1e-12:
            continue
        z = (s.c[i] - vwap) / sd_vw
        rel_v = vols[i] / vol_ma[i]

        if pos != 0:
            held += 1
            if mode == "absorption_reversion" and ((pos == 1 and z >= 0.0) or (pos == -1 and z <= 0.0) or held >= hold):
                pos, held = 0, 0
            elif mode == "thrust_breakout" and ((pos == 1 and z < 0.0) or (pos == -1 and z > 0.0) or held >= hold):
                pos, held = 0, 0

        if pos == 0 and rel_v >= vol_mult:
            if mode == "absorption_reversion":
                if z <= -k and s.c[i] > s.l[i] + 0.25 * (s.h[i] - s.l[i]) and allow_long:
                    pos, held = 1, 0
                elif z >= k and s.c[i] < s.h[i] - 0.25 * (s.h[i] - s.l[i]) and allow_short:
                    pos, held = -1, 0
            else:
                if z >= k and allow_long:
                    pos, held = 1, 0
                elif z <= -k and allow_short:
                    pos, held = -1, 0
        out[i] = pos
    return out


def sig_liquidity_sweep_reversal(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Stop-hunt / liquidity-sweep microstructure signal: wick sweeps prior N-bar extreme and closes back inside."""
    lb = max(5, _p(p, "lookback", 24, int))
    wick_min = _p(p, "min_wick_ratio", 0.30)
    hold = max(1, _p(p, "hold_bars", 8, int))
    prev_hi = prev_window_extreme(s.h, lb, is_max=True)
    prev_lo = prev_window_extreme(s.l, lb, is_max=False)

    out = [0] * len(s)
    side = 0
    rem = 0
    for i in range(len(s)):
        ph, pl = prev_hi[i], prev_lo[i]
        rng = s.h[i] - s.l[i]
        if _finite(ph, pl) and rng > 1e-12:
            lower_wick = (min(s.o[i], s.c[i]) - s.l[i]) / rng
            upper_wick = (s.h[i] - max(s.o[i], s.c[i])) / rng
            if s.l[i] < pl and s.c[i] > pl and lower_wick >= wick_min and allow_long:
                side, rem = 1, hold
            elif s.h[i] > ph and s.c[i] < ph and upper_wick >= wick_min and allow_short:
                side, rem = -1, hold
        if rem > 0:
            out[i] = side
            rem -= 1
    return out


def sig_kalman_efficiency_trend(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Adaptive Signal-to-Noise (Efficiency-Ratio Kalman Gain) filter entering only on normalized slope thrusts."""
    er_n = max(4, _p(p, "er_period", 16, int))
    slope_lb = max(2, _p(p, "slope_bars", 4, int))
    slope_z = max(0.05, _p(p, "slope_atr_thresh", 0.35))
    fast_sc = 2.0 / (max(2, _p(p, "fast", 3, int)) + 1.0)
    slow_sc = 2.0 / (max(10, _p(p, "slow", 30, int)) + 1.0)

    n = len(s)
    out = [0] * n
    if n <= er_n + slope_lb:
        return out
    atr = atr_wilder(s.h, s.l, s.c, er_n)
    k_est = [NAN] * n
    diff_abs = [0.0] + [abs(s.c[i] - s.c[i - 1]) for i in range(1, n)]
    vol_sum = sum(diff_abs[1 : er_n + 1])
    est = s.c[er_n]
    k_est[er_n] = est

    for i in range(er_n + 1, n):
        vol_sum += diff_abs[i] - diff_abs[i - er_n]
        net_d = abs(s.c[i] - s.c[i - er_n])
        er = (net_d / vol_sum) if vol_sum > 1e-12 else 0.0
        gain = (er * (fast_sc - slow_sc) + slow_sc) ** 2
        est = est + gain * (s.c[i] - est)
        k_est[i] = est

    pos = 0
    for i in range(er_n + slope_lb, n):
        a = atr[i]
        e_now = k_est[i]
        e_prev = k_est[i - slope_lb]
        if not _finite(a, e_now, e_prev) or a <= 1e-12:
            continue
        norm_slope = (e_now - e_prev) / a
        if norm_slope >= slope_z and allow_long:
            pos = 1
        elif norm_slope <= -slope_z and allow_short:
            pos = -1
        elif (pos == 1 and norm_slope <= 0.0) or (pos == -1 and norm_slope >= 0.0):
            pos = 0
        out[i] = pos
    return out


def sig_asymmetric_semivariance(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Upside vs Downside Realized Semivariance Asymmetry (detects quiet accumulation vs distribution skew)."""
    w = max(8, _p(p, "window", 36, int))
    thresh = max(0.05, _p(p, "skew_thresh", 0.30))
    mode = str(p.get("mode", "momentum")).lower()
    if mode not in {"momentum", "contrarian"}:
        raise AlphaSpecError(f"invalid asymmetric_semivariance mode {mode!r}")

    n = len(s)
    out = [0] * n
    if n <= w:
        return out
    up_sq = [0.0] * n
    dn_sq = [0.0] * n
    for i in range(1, n):
        r = math.log(max(s.c[i], 1e-9) / max(s.c[i - 1], 1e-9))
        if r > 0:
            up_sq[i] = r * r
        elif r < 0:
            dn_sq[i] = r * r

    u_sum = sum(up_sq[1 : w + 1])
    d_sum = sum(dn_sq[1 : w + 1])
    pos = 0
    for i in range(w, n):
        if i > w:
            u_sum += up_sq[i] - up_sq[i - w]
            d_sum += dn_sq[i] - dn_sq[i - w]
        su = math.sqrt(max(u_sum / w, 0.0)) + 1e-8
        sd = math.sqrt(max(d_sum / w, 0.0)) + 1e-8
        ratio = math.log(su / sd)
        if mode == "contrarian":
            ratio = -ratio
        if ratio >= thresh and allow_long:
            pos = 1
        elif ratio <= -thresh and allow_short:
            pos = -1
        elif abs(ratio) < thresh * 0.25:
            pos = 0
        out[i] = pos
    return out


def sig_compositional_signal(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Compositional two-layer Signal Combinator (Regime Gate x Trigger Signal) — strictly Signal-only."""
    gate_fam = str(p.get("gate_family", ""))
    entry_fam = str(p.get("entry_family", ""))
    combine = str(p.get("combine", "filter")).lower()
    if gate_fam == "compositional_signal" or entry_fam == "compositional_signal":
        raise AlphaSpecError("nested compositional_signal is disallowed")
    if gate_fam not in FAMILIES or entry_fam not in FAMILIES:
        raise AlphaSpecError(f"unknown compositional component(s): gate={gate_fam!r}, entry={entry_fam!r}")
    if combine not in {"agree", "filter", "dip_in_regime"}:
        raise AlphaSpecError(f"invalid combine mode {combine!r}")
    gate_params = p.get("gate_params") or {}
    entry_params = p.get("entry_params") or {}
    if not isinstance(gate_params, dict) or not isinstance(entry_params, dict):
        raise AlphaSpecError("gate_params and entry_params must be dicts")

    gate_vec = FAMILIES[gate_fam](s, dict(gate_params), True, True)
    entry_vec = FAMILIES[entry_fam](s, dict(entry_params), True, True)
    n = len(s)
    out = [0] * n
    pos = 0
    for i in range(n):
        g = gate_vec[i]
        e = entry_vec[i]
        if combine == "agree":
            raw = e if (g == e and e != 0) else 0
        elif combine == "filter":
            if pos != 0 and (e == 0 or g == -pos):
                pos = 0
            if pos == 0 and e != 0 and g == e:
                pos = e
            raw = pos
        else:  # dip_in_regime: mean-reversion trigger aligned with structural regime
            if pos == 1 and (e == -1 or g == -1):
                pos = 0
            elif pos == -1 and (e == 1 or g == 1):
                pos = 0
            if pos == 0:
                if g == 1 and e == 1:
                    pos = 1
                elif g == -1 and e == -1:
                    pos = -1
            raw = pos

        if raw == 1 and not allow_long:
            raw = 0
        elif raw == -1 and not allow_short:
            raw = 0
        out[i] = raw
    return out


def _mask_direction(desired: list[int], allow_long: bool, allow_short: bool) -> list[int]:
    return [
        (1 if (v == 1 and allow_long) else (-1 if (v == -1 and allow_short) else 0))
        for v in desired
    ]


def sig_kinematic_jerk_momentum(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Classical mechanics: normalized velocity v, acceleration a, and jerk j of log-price."""
    n_vel = max(2, _p(p, "vel_period", 8, int))
    n_acc = max(2, _p(p, "acc_period", 5, int))
    atr_n = max(2, _p(p, "atr_period", 14, int))
    v_thresh = _p(p, "v_thresh", 0.12)

    n = len(s)
    c = s.c
    atr = atr_wilder(s.h, s.l, c, atr_n)
    raw_v = [0.0] * n
    for i in range(1, n):
        a = atr[i]
        if _finite(a) and a > 0.0:
            raw_v[i] = (c[i] - c[i - 1]) / a
    vel = ema(raw_v, n_vel)
    raw_a = [0.0] * n
    for i in range(1, n):
        if _finite(vel[i], vel[i - 1]):
            raw_a[i] = vel[i] - vel[i - 1]
    acc = ema(raw_a, n_acc)

    desired = [0] * n
    for i in range(max(n_vel, atr_n) + n_acc, n):
        if not _finite(vel[i], acc[i]):
            continue
        if vel[i] > v_thresh and acc[i] > 0.0:
            desired[i] = 1
        elif vel[i] < -v_thresh and acc[i] < 0.0:
            desired[i] = -1
    return _mask_direction(desired, allow_long, allow_short)


def sig_damped_oscillator_reversion(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Hooke's law damped harmonic oscillator: F = -k*x - c*v around EMA equilibrium."""
    eq_n = max(5, _p(p, "eq_period", 24, int))
    atr_n = max(2, _p(p, "atr_period", 14, int))
    k_spring = _p(p, "k", 1.0)
    c_damp = _p(p, "damping", 1.5)
    z_entry = _p(p, "z_entry", 1.5)

    n = len(s)
    c = s.c
    eq = ema(c, eq_n)
    atr = atr_wilder(s.h, s.l, c, atr_n)

    out = [0] * n
    pos = 0
    for i in range(max(eq_n, atr_n), n):
        a = atr[i]
        e = eq[i]
        if not (_finite(a, e) and a > 0.0):
            out[i] = 0
            continue
        disp = (c[i] - e) / a
        vel = (c[i] - c[i - 1]) / a
        force = -k_spring * disp - c_damp * vel

        if pos == 1 and (disp >= 0.0 or force < -0.5):
            pos = 0
        elif pos == -1 and (disp <= 0.0 or force > 0.5):
            pos = 0

        if pos == 0:
            if disp <= -z_entry and force > 0.0 and allow_long:
                pos = 1
            elif disp >= z_entry and force < 0.0 and allow_short:
                pos = -1
        out[i] = pos
    return out


def sig_thermo_entropy_regime(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Statistical mechanics: Shannon entropy of bar returns + drift in low-entropy ordered flow."""
    win = max(12, _p(p, "window", 30, int))
    h_max = _p(p, "entropy_max", 1.25)
    drift_min = _p(p, "drift_min", 0.15)

    n = len(s)
    c = s.c
    atr = atr_wilder(s.h, s.l, c, min(14, win))
    desired = [0] * n
    for i in range(win, n):
        a = atr[i]
        if not (_finite(a) and a > 0.0):
            continue
        # 4 thermodynamic microstates: strong down, mild down, mild up, strong up
        counts = [0, 0, 0, 0]
        net = (c[i] - c[i - win]) / a
        for j in range(i - win + 1, i + 1):
            r = (c[j] - c[j - 1]) / a
            if r <= -0.5:
                counts[0] += 1
            elif r < 0.0:
                counts[1] += 1
            elif r < 0.5:
                counts[2] += 1
            else:
                counts[3] += 1
        entropy = 0.0
        for cnt in counts:
            if cnt > 0:
                prob = cnt / win
                entropy -= prob * math.log(prob)
        if entropy <= h_max:
            if net >= drift_min:
                desired[i] = 1
            elif net <= -drift_min:
                desired[i] = -1
    return _mask_direction(desired, allow_long, allow_short)


def sig_fluid_reynolds_breakout(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Fluid dynamics: Reynolds-like ratio (inertial directional flow / turbulent viscosity)."""
    fast_n = max(3, _p(p, "fast", 8, int))
    slow_n = max(fast_n + 2, _p(p, "slow", 28, int))
    visc_n = max(5, _p(p, "visc_period", 20, int))
    re_crit = _p(p, "re_crit", 0.35)

    n = len(s)
    c = s.c
    f_ema = ema(c, fast_n)
    s_ema = ema(c, slow_n)
    atr = atr_wilder(s.h, s.l, c, visc_n)

    desired = [0] * n
    for i in range(max(slow_n, visc_n), n):
        a = atr[i]
        fe = f_ema[i]
        se = s_ema[i]
        if not (_finite(a, fe, se) and a > 0.0):
            continue
        inertial = fe - se
        path = 0.0
        for j in range(i - visc_n + 1, i + 1):
            path += abs(c[j] - c[j - 1])
        re_num = (abs(inertial) / a) * (abs(c[i] - c[i - visc_n]) / max(path, 1e-12))
        if re_num >= re_crit:
            desired[i] = 1 if inertial > 0.0 else -1
    return _mask_direction(desired, allow_long, allow_short)


def sig_symbolic_gp(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Evolved Symbolic / Genetic Programming directional signal formula (`symbolic_gp`).

    Evaluates a complexity-capped (`depth<=3, nodes<=9`) causal expression tree over dimensionless
    OHLCV + settled 8h Funding-Rate primitives (`-1` downside signal when score `<= -entry_th`,
    `+1` upside signal when score `>= entry_th`, exiting to `0` on `exit_th` recovery or `max_hold`).
    """
    from ..ml.symbolic_gp import SymbolicGpError, canonicalize_tree, evaluate_gp_series, is_nontrivial_tree, parse_gp_dna

    dna_raw = str(p.get("dna", "")).strip().lower()
    if not dna_raw:
        raise AlphaSpecError("symbolic_gp requires non-empty params['dna']")
    try:
        node = canonicalize_tree(parse_gp_dna(dna_raw))
    except SymbolicGpError as exc:
        raise AlphaSpecError(f"invalid symbolic_gp dna {dna_raw!r}: {exc}") from exc
    if not is_nontrivial_tree(node, allow_funding=True):
        raise AlphaSpecError(f"trivial symbolic_gp dna {dna_raw!r}")

    entry_th = _p(p, "entry_th", 0.35)
    exit_th = _p(p, "exit_th", 0.10)
    max_hold = _p(p, "max_hold", 0, int)
    if entry_th <= 0.0 or entry_th > 4.0:
        raise AlphaSpecError(f"symbolic_gp entry_th must be in (0, 4], got {entry_th!r}")
    if exit_th < -1.0 or exit_th >= entry_th:
        raise AlphaSpecError(f"symbolic_gp exit_th ({exit_th!r}) must be < entry_th ({entry_th!r})")

    scores = evaluate_gp_series(s.o, s.h, s.l, s.c, s.v, s.f, node_or_dna=node)
    n = len(s)
    desired = [0] * n
    pos = 0
    held = 0
    for i, sc in enumerate(scores):
        if pos == -1:
            held += 1
            if sc >= -exit_th or (max_hold > 0 and held >= max_hold):
                pos = 0
                held = 0
        elif pos == 1:
            held += 1
            if sc <= exit_th or (max_hold > 0 and held >= max_hold):
                pos = 0
                held = 0

        if pos == 0:
            if allow_short and sc <= -entry_th:
                pos = -1
                held = 0
            elif allow_long and sc >= entry_th:
                pos = 1
                held = 0
        desired[i] = pos
    return _mask_direction(desired, allow_long, allow_short)


# ---------------------------------------------------------------------------
# Pure Intraday / Session-Aware Signal Families (O(N), strictly causal)
# ---------------------------------------------------------------------------


def sig_intraday_orb(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """London / NY / Asia Opening Range Breakout (ORB) with optional retest & EOD flat."""
    start_h = _p(p, "orb_start_hour_utc", 7, int)
    start_m = _p(p, "orb_start_min_utc", 0, int)
    orb_min = _p(p, "orb_minutes", 60, int)
    eod_h = _p(p, "eod_hour_utc", 20, int)
    buf_frac = _p(p, "buffer_frac", 0.0)
    max_rng_pct = _p(p, "max_range_pct", 0.0) / 100.0
    max_trades = _p(p, "max_trades_per_day", 1, int)
    mode = str(p.get("mode", "breakout")).strip().lower()
    if not (0 <= start_h <= 22) or not (0 <= start_m <= 59):
        raise AlphaSpecError("invalid orb_start_hour_utc / orb_start_min_utc")
    if orb_min < 5 or orb_min > 360:
        raise AlphaSpecError("orb_minutes must be in [5, 360]")
    orb_start = start_h * 60 + start_m
    orb_end = orb_start + orb_min
    eod_min = eod_h * 60
    if not (orb_start < orb_end < eod_min <= 24 * 60):
        raise AlphaSpecError("require orb_start < orb_end < eod_hour_utc * 60 <= 1440")
    if mode not in {"breakout", "retest"}:
        raise AlphaSpecError(f"unknown intraday_orb mode {mode!r}")
    if max_trades < 1 or max_trades > 5:
        raise AlphaSpecError("max_trades_per_day must be in 1..5")

    n = len(s)
    out = [0] * n
    cur_day = -1
    hi = NAN
    lo = NAN
    pos = 0
    trades_today = 0
    armed = 0
    for i in range(n):
        t_i = s.t[i]
        day = t_i // DAY_MS
        min_of_day = (t_i % DAY_MS) // 60_000
        if day != cur_day:
            cur_day = day
            hi = NAN
            lo = NAN
            pos = 0
            trades_today = 0
            armed = 0

        if orb_start <= min_of_day < orb_end:
            hi = s.h[i] if math.isnan(hi) else max(hi, s.h[i])
            lo = s.l[i] if math.isnan(lo) else min(lo, s.l[i])

        nxt = t_i + s.tf_ms
        nxt_day = nxt // DAY_MS
        nxt_min = (nxt % DAY_MS) // 60_000
        if nxt_day != day or nxt_min >= eod_min or nxt_min < orb_end:
            pos = 0
            out[i] = 0
            continue

        if min_of_day >= orb_end and _finite(hi, lo) and hi > lo:
            width = hi - lo
            buf = width * max(0.0, buf_frac)
            width_ok = (max_rng_pct <= 0.0) or (width / max(s.c[i], 1e-12) <= max_rng_pct)
            if pos == 0 and trades_today < max_trades and width_ok:
                if mode == "breakout":
                    if allow_long and s.c[i] > hi + buf:
                        pos = 1
                        trades_today += 1
                    elif allow_short and s.c[i] < lo - buf:
                        pos = -1
                        trades_today += 1
                else:
                    if armed == 0:
                        if allow_long and s.c[i] > hi + buf:
                            armed = 1
                        elif allow_short and s.c[i] < lo - buf:
                            armed = -1
                    elif armed == 1 and s.l[i] <= hi + 0.25 * width and s.c[i] > hi:
                        pos = 1
                        trades_today += 1
                        armed = 0
                    elif armed == -1 and s.h[i] >= lo - 0.25 * width and s.c[i] < lo:
                        pos = -1
                        trades_today += 1
                        armed = 0
            elif pos == 1 and s.c[i] < lo:
                pos = 0
            elif pos == -1 and s.c[i] > hi:
                pos = 0
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


def sig_daily_anchored_vwap(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Daily/Session-Anchored VWAP (`mean_reversion` or `trend_pullback`), reset every 24h at anchor_hour_utc."""
    anchor_h = _p(p, "anchor_hour_utc", 0, int)
    sess_start = _p(p, "session_start_hour_utc", 0, int)
    eod_h = _p(p, "eod_hour_utc", 21, int)
    z_entry = _p(p, "z_entry", 1.8)
    z_exit = _p(p, "z_exit", 0.2)
    min_bars = _p(p, "min_bars", 6, int)
    max_hold = _p(p, "max_hold", 0, int)
    mode = str(p.get("mode", "mean_reversion")).strip().lower()
    if not (0 <= anchor_h <= 23) or not (0 <= sess_start <= 23) or not (1 <= eod_h <= 24):
        raise AlphaSpecError("invalid daily_anchored_vwap hour bounds")
    if z_entry <= 0.0 or z_exit < 0.0 or min_bars < 2:
        raise AlphaSpecError("invalid daily_anchored_vwap thresholds")
    if mode not in {"mean_reversion", "trend_pullback"}:
        raise AlphaSpecError(f"unknown daily_anchored_vwap mode {mode!r}")

    n = len(s)
    out = [0] * n
    has_vol = len(s.v) == n
    anchor_ms = anchor_h * HOUR_MS
    cur_sess = -1
    sum_v = 0.0
    sum_pv = 0.0
    sum_p2v = 0.0
    bars_in_sess = 0
    vwap_hist: deque[float] = deque(maxlen=6)
    pos = 0
    held = 0
    for i in range(n):
        t_i = s.t[i]
        sess_id = (t_i - anchor_ms) // DAY_MS
        if sess_id != cur_sess:
            cur_sess = sess_id
            sum_v = 0.0
            sum_pv = 0.0
            sum_p2v = 0.0
            bars_in_sess = 0
            vwap_hist.clear()
            pos = 0
            held = 0

        tp = (s.h[i] + s.l[i] + s.c[i]) / 3.0
        vol = float(s.v[i]) if (has_vol and s.v[i] > 0.0) else 1.0
        sum_v += vol
        sum_pv += tp * vol
        sum_p2v += tp * tp * vol
        bars_in_sess += 1
        vwap = sum_pv / sum_v
        var = max(sum_p2v / sum_v - vwap * vwap, 0.0)
        sd = math.sqrt(var)
        vwap_hist.append(vwap)

        nxt = t_i + s.tf_ms
        nxt_sess = (nxt - anchor_ms) // DAY_MS
        nxt_hour = (nxt // HOUR_MS) % 24
        in_sess = (nxt_sess == cur_sess) and _in_hour_window(nxt_hour, sess_start, eod_h % 24 if eod_h == 24 else eod_h)
        if eod_h == 24:
            in_sess = (nxt_sess == cur_sess) and (nxt_hour >= sess_start)
        if not in_sess:
            pos = 0
            held = 0
            out[i] = 0
            continue

        if bars_in_sess >= min_bars and sd > 1e-12:
            z = (s.c[i] - vwap) / sd
            if pos != 0:
                held += 1
                if max_hold > 0 and held >= max_hold:
                    pos = 0
                    held = 0
                elif mode == "mean_reversion":
                    if (pos == 1 and z >= -z_exit) or (pos == -1 and z <= z_exit):
                        pos = 0
                        held = 0
                else:
                    if (pos == 1 and z <= -z_exit - 0.35) or (pos == -1 and z >= z_exit + 0.35):
                        pos = 0
                        held = 0

            if pos == 0:
                if mode == "mean_reversion":
                    if allow_long and z <= -z_entry:
                        pos = 1
                        held = 0
                    elif allow_short and z >= z_entry:
                        pos = -1
                        held = 0
                else:
                    slope_up = len(vwap_hist) >= 4 and vwap_hist[-1] > vwap_hist[0]
                    slope_dn = len(vwap_hist) >= 4 and vwap_hist[-1] < vwap_hist[0]
                    # Pullback into daily VWAP and reclaim in slope direction
                    if allow_long and slope_up and s.l[i] <= vwap + 0.25 * sd and s.c[i] > vwap and z <= z_entry:
                        pos = 1
                        held = 0
                    elif allow_short and slope_dn and s.h[i] >= vwap - 0.25 * sd and s.c[i] < vwap and z >= -z_entry:
                        pos = -1
                        held = 0
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


def sig_session_gated_reversal(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Session-gated intraday RSI + IBS/wick exhaustion reversal that flattens strictly at session end."""
    start_h = _p(p, "start_hour_utc", 7, int) % 24
    end_h = _p(p, "end_hour_utc", 20, int)
    rsi_p = _p(p, "rsi_period", 10, int)
    oversold = _p(p, "oversold", 25.0)
    overbought = _p(p, "overbought", 75.0)
    exit_mid = _p(p, "exit_mid", 50.0)
    ibs_confirm = _p(p, "ibs_confirm", 0.35)
    hold_bars = _p(p, "hold_bars", 12, int)
    if rsi_p < 2 or not (0.0 < oversold < overbought < 100.0) or hold_bars < 1:
        raise AlphaSpecError("invalid session_gated_reversal parameters")
    if not (1 <= end_h <= 24):
        raise AlphaSpecError("end_hour_utc must be in 1..24")

    r = rsi_wilder(s.c, rsi_p)
    n = len(s)
    out = [0] * n
    pos = 0
    held = 0
    for i in range(n):
        nxt = s.t[i] + s.tf_ms
        nxt_hour = (nxt // HOUR_MS) % 24
        in_sess = (nxt_hour >= start_h) if end_h == 24 else _in_hour_window(nxt_hour, start_h, end_h % 24)
        if not in_sess:
            pos = 0
            held = 0
            out[i] = 0
            continue
        rv = r[i]
        if not _finite(rv):
            out[i] = 0
            continue
        if pos != 0:
            held += 1
            if held >= hold_bars or (pos == 1 and rv >= exit_mid) or (pos == -1 and rv <= exit_mid):
                pos = 0
                held = 0
        if pos == 0:
            rng = s.h[i] - s.l[i]
            ibs = (s.c[i] - s.l[i]) / rng if rng > 1e-12 else 0.5
            long_ok = ibs_confirm <= 0.0 or ibs <= ibs_confirm
            short_ok = ibs_confirm <= 0.0 or ibs >= (1.0 - ibs_confirm)
            if allow_long and rv <= oversold and long_ok:
                pos = 1
                held = 0
            elif allow_short and rv >= overbought and short_ok:
                pos = -1
                held = 0
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


def sig_prev_day_hl_intraday(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Institutional Previous-Day High/Low (PDH/PDL) breakout or Turtle-Soup liquidity-sweep fade."""
    sess_start = _p(p, "session_start_hour_utc", 7, int)
    eod_h = _p(p, "eod_hour_utc", 21, int)
    mode = str(p.get("mode", "sweep_fade")).strip().lower()
    hold_bars = _p(p, "hold_bars", 16, int)
    max_trades = _p(p, "max_trades_per_day", 2, int)
    if not (0 <= sess_start < eod_h <= 24) or hold_bars < 1 or not (1 <= max_trades <= 6):
        raise AlphaSpecError("invalid prev_day_hl_intraday parameters")
    if mode not in {"breakout", "sweep_fade"}:
        raise AlphaSpecError(f"unknown prev_day_hl_intraday mode {mode!r}")

    n = len(s)
    out = [0] * n
    cur_day = -1
    day_hi = NAN
    day_lo = NAN
    prev_hi = NAN
    prev_lo = NAN
    pos = 0
    held = 0
    trades_today = 0
    for i in range(n):
        t_i = s.t[i]
        day = t_i // DAY_MS
        if day != cur_day:
            if cur_day != -1 and _finite(day_hi, day_lo):
                prev_hi = day_hi
                prev_lo = day_lo
            cur_day = day
            day_hi = s.h[i]
            day_lo = s.l[i]
            pos = 0
            held = 0
            trades_today = 0
        else:
            day_hi = max(day_hi, s.h[i])
            day_lo = min(day_lo, s.l[i])

        nxt = t_i + s.tf_ms
        nxt_day = nxt // DAY_MS
        nxt_hour = (nxt // HOUR_MS) % 24
        if nxt_day != day or nxt_hour < sess_start or nxt_hour >= eod_h or not _finite(prev_hi, prev_lo):
            pos = 0
            held = 0
            out[i] = 0
            continue

        mid = 0.5 * (prev_hi + prev_lo)
        if pos != 0:
            held += 1
            if held >= hold_bars:
                pos = 0
                held = 0
            elif mode == "sweep_fade" and ((pos == 1 and s.c[i] >= mid) or (pos == -1 and s.c[i] <= mid)):
                pos = 0
                held = 0
            elif mode == "breakout" and ((pos == 1 and s.c[i] < mid) or (pos == -1 and s.c[i] > mid)):
                pos = 0
                held = 0

        if pos == 0 and trades_today < max_trades:
            if mode == "sweep_fade":
                # Liquidity sweep above PDH closing back inside -> short; below PDL closing inside -> long
                if allow_short and s.h[i] > prev_hi and s.c[i] < prev_hi:
                    pos = -1
                    held = 0
                    trades_today += 1
                elif allow_long and s.l[i] < prev_lo and s.c[i] > prev_lo:
                    pos = 1
                    held = 0
                    trades_today += 1
            else:
                if allow_long and s.c[i] > prev_hi:
                    pos = 1
                    held = 0
                    trades_today += 1
                elif allow_short and s.c[i] < prev_lo:
                    pos = -1
                    held = 0
                    trades_today += 1
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


def sig_intraday_squeeze_breakout(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Intraday Bollinger-inside-Keltner compression squeeze + volume expansion breakout, flat at EOD."""
    sess_start = _p(p, "session_start_hour_utc", 6, int)
    eod_h = _p(p, "eod_hour_utc", 21, int)
    bb_p = _p(p, "bb_period", 20, int)
    bb_k = _p(p, "bb_k", 1.8)
    kc_mult = _p(p, "kc_mult", 1.5)
    vol_mult = _p(p, "vol_mult", 1.2)
    hold_bars = _p(p, "hold_bars", 16, int)
    if not (0 <= sess_start < eod_h <= 24) or bb_p < 5 or bb_k <= 0.0 or kc_mult <= 0.0 or hold_bars < 1:
        raise AlphaSpecError("invalid intraday_squeeze_breakout parameters")

    mid = sma(s.c, bb_p)
    sd = rolling_std(s.c, bb_p)
    atr = atr_wilder(s.h, s.l, s.c, bb_p)
    n = len(s)
    has_vol = len(s.v) == n and any(v > 0.0 for v in s.v[: min(n, 200)])
    vol_ma = sma(s.v, bb_p) if has_vol else [1.0] * n

    out = [0] * n
    sqz_recent = 0
    pos = 0
    held = 0
    for i in range(n):
        nxt = s.t[i] + s.tf_ms
        day = s.t[i] // DAY_MS
        nxt_day = nxt // DAY_MS
        nxt_hour = (nxt // HOUR_MS) % 24
        if _finite(mid[i], sd[i], atr[i]) and atr[i] > 1e-12:
            if (bb_k * sd[i]) <= (kc_mult * atr[i]):
                sqz_recent = 3
            elif sqz_recent > 0:
                sqz_recent -= 1
        if nxt_day != day or nxt_hour < sess_start or nxt_hour >= eod_h:
            pos = 0
            held = 0
            out[i] = 0
            continue
        if not _finite(mid[i], sd[i], atr[i]):
            out[i] = 0
            continue
        if pos != 0:
            held += 1
            if held >= hold_bars or (pos == 1 and s.c[i] < mid[i]) or (pos == -1 and s.c[i] > mid[i]):
                pos = 0
                held = 0
        if pos == 0 and sqz_recent > 0:
            v_ok = (not has_vol) or vol_mult <= 0.0 or (
                _finite(vol_ma[i]) and vol_ma[i] > 1e-12 and s.v[i] >= vol_mult * vol_ma[i]
            )
            if v_ok:
                up = mid[i] + bb_k * sd[i]
                dn = mid[i] - bb_k * sd[i]
                if allow_long and s.c[i] > up:
                    pos = 1
                    held = 0
                elif allow_short and s.c[i] < dn:
                    pos = -1
                    held = 0
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


def sig_intraday_cvd_imbalance(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Intraday OHLCV Cumulative Volume Delta (`trend` or `divergence`), daily reset & flat at EOD."""
    anchor_h = _p(p, "anchor_hour_utc", 0, int)
    sess_start = _p(p, "session_start_hour_utc", 7, int)
    eod_h = _p(p, "eod_hour_utc", 21, int)
    lb = _p(p, "lookback", 16, int)
    z_th = _p(p, "z_thresh", 1.5)
    hold_bars = _p(p, "hold_bars", 12, int)
    mode = str(p.get("mode", "trend")).strip().lower()
    if not (0 <= anchor_h <= 23) or not (0 <= sess_start < eod_h <= 24) or lb < 4 or z_th <= 0.0 or hold_bars < 1:
        raise AlphaSpecError("invalid intraday_cvd_imbalance parameters")
    if mode not in {"trend", "divergence"}:
        raise AlphaSpecError(f"unknown intraday_cvd_imbalance mode {mode!r}")

    n = len(s)
    has_vol = len(s.v) == n
    anchor_ms = anchor_h * HOUR_MS
    cvd = [0.0] * n
    cur_sess = -1
    acc = 0.0
    for i in range(n):
        sess = (s.t[i] - anchor_ms) // DAY_MS
        if sess != cur_sess:
            cur_sess = sess
            acc = 0.0
        rng = s.h[i] - s.l[i]
        body_ratio = (s.c[i] - s.o[i]) / rng if rng > 1e-12 else 0.0
        vol = float(s.v[i]) if (has_vol and s.v[i] > 0.0) else 1.0
        acc += vol * body_ratio
        cvd[i] = acc

    cvd_ma = sma(cvd, lb)
    cvd_sd = rolling_std(cvd, lb)
    px_ma = sma(s.c, lb)
    px_hi = prev_window_extreme(s.h, lb, is_max=True)
    px_lo = prev_window_extreme(s.l, lb, is_max=False)
    cvd_hi = prev_window_extreme(cvd, lb, is_max=True)
    cvd_lo = prev_window_extreme(cvd, lb, is_max=False)

    out = [0] * n
    pos = 0
    held = 0
    for i in range(n):
        day = s.t[i] // DAY_MS
        nxt = s.t[i] + s.tf_ms
        nxt_day = nxt // DAY_MS
        nxt_hour = (nxt // HOUR_MS) % 24
        if nxt_day != day or nxt_hour < sess_start or nxt_hour >= eod_h:
            pos = 0
            held = 0
            out[i] = 0
            continue
        if not _finite(cvd_ma[i], cvd_sd[i], px_ma[i]):
            out[i] = 0
            continue
        z_cvd = (cvd[i] - cvd_ma[i]) / cvd_sd[i] if cvd_sd[i] > 1e-12 else 0.0
        if pos != 0:
            held += 1
            if held >= hold_bars or (mode == "trend" and ((pos == 1 and z_cvd < 0.0) or (pos == -1 and z_cvd > 0.0))):
                pos = 0
                held = 0
        if pos == 0:
            if mode == "trend":
                if allow_long and z_cvd >= z_th and s.c[i] > px_ma[i]:
                    pos = 1
                    held = 0
                elif allow_short and z_cvd <= -z_th and s.c[i] < px_ma[i]:
                    pos = -1
                    held = 0
            else:
                if _finite(px_hi[i], px_lo[i], cvd_hi[i], cvd_lo[i]):
                    if allow_short and s.h[i] > px_hi[i] and cvd[i] < cvd_hi[i] and z_cvd < z_th:
                        pos = -1
                        held = 0
                    elif allow_long and s.l[i] < px_lo[i] and cvd[i] > cvd_lo[i] and z_cvd > -z_th:
                        pos = 1
                        held = 0
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


def sig_overnight_gap_intraday(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Overnight/pre-session drift fade or opening-drive continuation measured from ref_hour_utc to open_hour_utc."""
    ref_h = _p(p, "ref_hour_utc", 20, int)
    open_h = _p(p, "open_hour_utc", 13, int)
    eod_h = _p(p, "eod_hour_utc", 20, int)
    min_drift = _p(p, "min_drift_pct", 0.35) / 100.0
    max_drift = _p(p, "max_drift_pct", 4.0) / 100.0
    max_hold = _p(p, "max_hold", 0, int)
    mode = str(p.get("mode", "fade")).strip().lower()
    if not (0 <= ref_h <= 23) or not (0 <= open_h < eod_h <= 24):
        raise AlphaSpecError("invalid overnight_gap_intraday hour parameters")
    if min_drift <= 0.0 or max_drift <= min_drift:
        raise AlphaSpecError("require 0 < min_drift_pct < max_drift_pct")
    if mode not in {"fade", "drive"}:
        raise AlphaSpecError(f"unknown overnight_gap_intraday mode {mode!r}")

    n = len(s)
    out = [0] * n
    last_ref_px = NAN
    cur_day = -1
    day_ref_px = NAN
    pos = 0
    held = 0
    traded = False
    for i in range(n):
        t_i = s.t[i]
        day = t_i // DAY_MS
        hour = (t_i // HOUR_MS) % 24
        if day != cur_day:
            cur_day = day
            day_ref_px = last_ref_px if ref_h >= open_h else NAN
            pos = 0
            held = 0
            traded = False
        if hour == ref_h:
            last_ref_px = s.c[i]
            if ref_h < open_h:
                day_ref_px = s.c[i]

        nxt = t_i + s.tf_ms
        nxt_day = nxt // DAY_MS
        nxt_hour = (nxt // HOUR_MS) % 24
        if nxt_day != day or nxt_hour < open_h or nxt_hour >= eod_h:
            pos = 0
            held = 0
            out[i] = 0
            continue

        if pos != 0:
            held += 1
            if max_hold > 0 and held >= max_hold:
                pos = 0
                held = 0
            elif mode == "fade" and _finite(day_ref_px):
                if (pos == 1 and s.c[i] >= day_ref_px) or (pos == -1 and s.c[i] <= day_ref_px):
                    pos = 0
                    held = 0
        if pos == 0 and not traded and hour == open_h and _finite(day_ref_px) and day_ref_px > 1e-12:
            drift = (s.c[i] - day_ref_px) / day_ref_px
            if min_drift <= abs(drift) <= max_drift:
                if mode == "fade":
                    if allow_short and drift > 0.0:
                        pos = -1
                        held = 0
                        traded = True
                    elif allow_long and drift < 0.0:
                        pos = 1
                        held = 0
                        traded = True
                else:
                    if allow_long and drift > 0.0 and s.c[i] > s.o[i]:
                        pos = 1
                        held = 0
                        traded = True
                    elif allow_short and drift < 0.0 and s.c[i] < s.o[i]:
                        pos = -1
                        held = 0
                        traded = True
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


def sig_gsr_zscore_reversion(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Causal log-ratio Z-score spread mean reversion for GSR Pairs Trading (with optional trend gate & EOD flat)."""
    win = _p(p, "window", 60, int)
    z_entry = _p(p, "z_entry", 2.0)
    z_exit = _p(p, "z_exit", 0.25)
    z_stop = _p(p, "z_stop", 0.0)
    max_hold = _p(p, "max_hold", 0, int)
    trend_win = _p(p, "trend_window", 0, int)
    sess_start = _p(p, "session_start_hour_utc", -1, int)
    eod_h = _p(p, "eod_hour_utc", -1, int)
    if win < 10 or z_entry <= 0.0 or z_exit < -1.0 or z_stop < 0.0 or max_hold < 0 or trend_win < 0:
        raise AlphaSpecError("invalid gsr_zscore_reversion parameters")
    if z_stop > 0.0 and z_stop <= z_entry:
        raise AlphaSpecError("gsr_zscore_reversion requires z_stop > z_entry when set")

    n = len(s)
    log_c = [math.log(max(c, 1e-12)) for c in s.c]
    mu = sma(log_c, win)
    sd = rolling_std(log_c, win)
    trend_ma = ema(log_c, trend_win) if trend_win >= 2 else []

    out = [0] * n
    pos = 0
    held = 0
    stopped_dir = 0
    use_sess = 0 <= sess_start < eod_h <= 24
    for i in range(n):
        if use_sess:
            nxt = s.t[i] + s.tf_ms
            nxt_day = nxt // DAY_MS
            day = s.t[i] // DAY_MS
            nxt_hour = (nxt // HOUR_MS) % 24
            if nxt_day != day or nxt_hour < sess_start or nxt_hour >= eod_h:
                pos = 0
                held = 0
                stopped_dir = 0
                out[i] = 0
                continue
        if not _finite(mu[i], sd[i]) or sd[i] <= 1e-12:
            out[i] = 0
            continue
        z = (log_c[i] - mu[i]) / sd[i]
        if stopped_dir != 0 and abs(z) < max(0.5, z_exit):
            stopped_dir = 0

        if pos != 0:
            held += 1
            if max_hold > 0 and held >= max_hold:
                pos = 0
                held = 0
            elif z_stop > 0.0 and ((pos == 1 and z <= -z_stop) or (pos == -1 and z >= z_stop)):
                stopped_dir = pos
                pos = 0
                held = 0
            elif (pos == 1 and z >= -z_exit) or (pos == -1 and z <= z_exit):
                pos = 0
                held = 0

        if pos == 0:
            long_trend_ok = (trend_win < 2) or (not _finite(trend_ma[i])) or (log_c[i] >= trend_ma[i] - 2.5 * sd[i])
            short_trend_ok = (trend_win < 2) or (not _finite(trend_ma[i])) or (log_c[i] <= trend_ma[i] + 2.5 * sd[i])
            if allow_long and stopped_dir != 1 and long_trend_ok and z <= -z_entry:
                pos = 1
                held = 0
            elif allow_short and stopped_dir != -1 and short_trend_ok and z >= z_entry:
                pos = -1
                held = 0
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


def sig_gsr_ou_halflife(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Causal Ornstein-Uhlenbeck (AR(1) rolling half-life gated) spread mean reversion on log-ratio."""
    win = _p(p, "window", 80, int)
    z_entry = _p(p, "z_entry", 1.8)
    z_exit = _p(p, "z_exit", 0.2)
    min_hl = _p(p, "min_halflife", 2.0)
    max_hl = _p(p, "max_halflife", 45.0)
    max_hold = _p(p, "max_hold", 0, int)
    if win < 20 or z_entry <= 0.0 or min_hl <= 0.0 or max_hl <= min_hl or max_hold < 0:
        raise AlphaSpecError("invalid gsr_ou_halflife parameters")

    n = len(s)
    log_c = [math.log(max(c, 1e-12)) for c in s.c]
    out = [0] * n
    pos = 0
    held = 0

    # O(N) rolling sums for AR(1): y_k = log_c[k], x_k = log_c[k-1]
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
            out[i] = 0
            continue

        inv_c = 1.0 / cnt
        mx = sx * inv_c
        my = sy * inv_c
        vx = max(sxx * inv_c - mx * mx, 0.0)
        vy = max(syy * inv_c - my * my, 0.0)
        cov = sxy * inv_c - mx * my
        sd = math.sqrt(vy)
        if vx <= 1e-15 or sd <= 1e-12:
            out[i] = 0
            continue
        phi = cov / vx
        is_stationary = 0.0 < phi < 0.995
        hl = (-math.log(2.0) / math.log(phi)) if is_stationary else 1e9
        ou_ok = is_stationary and (min_hl <= hl <= max_hl)
        z = (y - my) / sd

        if pos != 0:
            held += 1
            if max_hold > 0 and held >= max_hold:
                pos = 0
                held = 0
            elif not is_stationary:
                # Flatten defensively if spread enters a non-stationary runaway regime
                pos = 0
                held = 0
            elif (pos == 1 and z >= -z_exit) or (pos == -1 and z <= z_exit):
                pos = 0
                held = 0

        if pos == 0 and ou_ok:
            if allow_long and z <= -z_entry:
                pos = 1
                held = 0
            elif allow_short and z >= z_entry:
                pos = -1
                held = 0
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


def sig_gsr_kalman_spread(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Causal 1D Kalman Filter tracking equilibrium log(GSR) with residual reversion or velocity trend mode."""
    q_noise = _p(p, "q_noise", 1e-4)
    r_noise = _p(p, "r_noise", 1e-2)
    z_entry = _p(p, "z_entry", 1.8)
    z_exit = _p(p, "z_exit", 0.2)
    max_hold = _p(p, "max_hold", 0, int)
    mode = str(p.get("mode", "reversion")).strip().lower()
    if q_noise <= 0.0 or r_noise <= 0.0 or z_entry <= 0.0 or max_hold < 0:
        raise AlphaSpecError("invalid gsr_kalman_spread parameters")
    if mode not in {"reversion", "trend"}:
        raise AlphaSpecError(f"unknown gsr_kalman_spread mode {mode!r}")

    n = len(s)
    if n == 0:
        return []
    log_c = [math.log(max(c, 1e-12)) for c in s.c]
    out = [0] * n
    x_hat = log_c[0]
    p_var = r_noise
    pos = 0
    held = 0
    warmup = 20

    for i in range(1, n):
        # Predict
        p_pred = p_var + q_noise
        # Innovation
        innov = log_c[i] - x_hat
        s_var = p_pred + r_noise
        k_gain = p_pred / s_var
        x_hat = x_hat + k_gain * innov
        p_var = (1.0 - k_gain) * p_pred
        if i < warmup:
            out[i] = 0
            continue
        z_innov = innov / math.sqrt(max(s_var, 1e-15))

        if pos != 0:
            held += 1
            if max_hold > 0 and held >= max_hold:
                pos = 0
                held = 0
            elif mode == "reversion":
                if (pos == 1 and z_innov >= -z_exit) or (pos == -1 and z_innov <= z_exit):
                    pos = 0
                    held = 0
            else:
                if (pos == 1 and z_innov <= -z_exit) or (pos == -1 and z_innov >= z_exit):
                    pos = 0
                    held = 0

        if pos == 0:
            if mode == "reversion":
                if allow_long and z_innov <= -z_entry:
                    pos = 1
                    held = 0
                elif allow_short and z_innov >= z_entry:
                    pos = -1
                    held = 0
            else:
                if allow_long and z_innov >= z_entry:
                    pos = 1
                    held = 0
                elif allow_short and z_innov <= -z_entry:
                    pos = -1
                    held = 0
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


def sig_gsr_ratio_trend(s: Series, p: dict[str, Any], allow_long: bool, allow_short: bool) -> list[int]:
    """Causal log-ratio dual-EMA trend follower gated by Efficiency Ratio for secular GSR shifts."""
    fast = _p(p, "fast", 12, int)
    slow = _p(p, "slow", 48, int)
    er_period = _p(p, "er_period", 20, int)
    er_min = _p(p, "er_min", 0.25)
    band_z = _p(p, "band_z", 0.0)
    if fast < 2 or slow <= fast or er_period < 4 or not (0.0 <= er_min < 1.0) or band_z < 0.0:
        raise AlphaSpecError("invalid gsr_ratio_trend parameters")

    n = len(s)
    log_c = [math.log(max(c, 1e-12)) for c in s.c]
    ef = ema(log_c, fast)
    es = ema(log_c, slow)
    sd = rolling_std(log_c, slow)
    abs_diff = [0.0] + [abs(log_c[i] - log_c[i - 1]) for i in range(1, n)]

    out = [0] * n
    pos = 0
    path_sum = 0.0
    for i in range(1, n):
        path_sum += abs_diff[i]
        if i > er_period:
            path_sum -= abs_diff[i - er_period]
        if i < max(slow, er_period) or not _finite(ef[i], es[i], sd[i]):
            out[i] = 0
            continue
        net = abs(log_c[i] - log_c[i - er_period])
        er = (net / path_sum) if path_sum > 1e-12 else 0.0
        spread_ema = ef[i] - es[i]
        thresh = band_z * sd[i]

        if pos == 1 and spread_ema < 0.0:
            pos = 0
        elif pos == -1 and spread_ema > 0.0:
            pos = 0

        if pos == 0 and er >= er_min:
            if allow_long and spread_ema > thresh:
                pos = 1
            elif allow_short and spread_ema < -thresh:
                pos = -1
        out[i] = pos
    return _mask_direction(out, allow_long, allow_short)


FAMILIES: dict[str, Callable[[Series, dict[str, Any], bool, bool], list[int]]] = {
    "momentum_roc": sig_momentum_roc,
    "ma_cross": sig_ma_cross,
    "heiken_ma_cross": sig_heiken_ma_cross,
    "donchian_breakout": sig_donchian_breakout,
    "session_time": sig_session_time,
    "impulse_efficiency": sig_impulse_efficiency,
    "ibs_reversion": sig_ibs_reversion,
    "rsi_reversion": sig_rsi_reversion,
    "rsi_regime": sig_rsi_regime,
    "bollinger_reversion": sig_bollinger_reversion,
    "vol_expansion_breakout": sig_vol_expansion_breakout,
    "asia_range_breakout": sig_asia_range_breakout,
    "calendar_turn": sig_calendar_turn,
    "hurst_variance_regime": sig_hurst_variance_regime,
    "vwap_volume_dislocation": sig_vwap_volume_dislocation,
    "liquidity_sweep_reversal": sig_liquidity_sweep_reversal,
    "kalman_efficiency_trend": sig_kalman_efficiency_trend,
    "asymmetric_semivariance": sig_asymmetric_semivariance,
    "compositional_signal": sig_compositional_signal,
    "kinematic_jerk_momentum": sig_kinematic_jerk_momentum,
    "damped_oscillator_reversion": sig_damped_oscillator_reversion,
    "thermo_entropy_regime": sig_thermo_entropy_regime,
    "fluid_reynolds_breakout": sig_fluid_reynolds_breakout,
    "symbolic_gp": sig_symbolic_gp,
    "intraday_orb": sig_intraday_orb,
    "daily_anchored_vwap": sig_daily_anchored_vwap,
    "session_gated_reversal": sig_session_gated_reversal,
    "prev_day_hl_intraday": sig_prev_day_hl_intraday,
    "intraday_squeeze_breakout": sig_intraday_squeeze_breakout,
    "intraday_cvd_imbalance": sig_intraday_cvd_imbalance,
    "overnight_gap_intraday": sig_overnight_gap_intraday,
    "gsr_zscore_reversion": sig_gsr_zscore_reversion,
    "gsr_ou_halflife": sig_gsr_ou_halflife,
    "gsr_kalman_spread": sig_gsr_kalman_spread,
    "gsr_ratio_trend": sig_gsr_ratio_trend,
}


def build_positions(series: Series, family: str, params: dict[str, Any], direction: str) -> list[int]:
    """Compute the causal desired-position vector for a spec."""
    fn = FAMILIES.get(family)
    if fn is None:
        raise AlphaSpecError(f"unknown signal family {family!r}; known: {sorted(FAMILIES)}")
    if direction not in DIRECTIONS:
        raise AlphaSpecError(f"invalid direction {direction!r}; expected one of {DIRECTIONS}")
    allow_long = direction in {"long_only", "long_short"}
    allow_short = direction in {"short_only", "long_short"}
    pos = fn(series, dict(params), allow_long, allow_short)
    if len(pos) != len(series):
        raise AlphaSpecError(f"family {family} returned {len(pos)} signals for {len(series)} bars")
    return pos

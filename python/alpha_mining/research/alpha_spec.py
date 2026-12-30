"""Alpha strategy spec parsing, canonical identity (dedupe key) and model-id generation."""

from __future__ import annotations

import json
import math
import re
from dataclasses import dataclass
from typing import Any, Mapping

from .alpha_signals import DIRECTIONS, FAMILIES, TIMEFRAME_MS, AlphaSpecError

KNOWN_SYMBOLS = ("XAUUSD", "ETHUSDT", "NASDAQ", "GSR")
CORE_SYMBOLS = ("XAUUSD", "ETHUSDT", "NASDAQ")
INTRADAY_TIMEFRAMES = ("5m", "15m", "30m")
GSR_ALLOWED_TIMEFRAMES = ("15m", "30m", "1h", "4h", "1d")
GSR_INTRADAY_TIMEFRAMES = ("15m", "30m")
GSR_HEDGE_MODES = (
    "vol_parity",
    "ols_beta",
    "dollar_neutral",
    "min_var",
    "tls_pca",
    "atr_parity",
    "kalman_beta",
)
GSR_SIZE_MODES = (
    "fixed_1x",
    "vol_target",
    "corr_vol_damp",
    "dd_throttle",
)
GSR_SPLIT_MODES = (
    "single_1x",
    "equal_3x",
    "pyramid_3x",
    "z_prog_4x",
    "grid_4x_tp",
)
GSR_LADDER_FAMILIES = (
    "gsr_ou_halflife",
    "gsr_zscore_reversion",
    "gsr_coint_residual",
    "gsr_kalman_spread",
    "gsr_macro_percentile_grid",
    "gsr_nuclear_decay_cascade",
    "gsr_quantum_potential_well",
    "gsr_modern_math_manifold",
)
GSR_TWO_LEG_FAMILIES = (
    "gsr_coint_residual",
    "gsr_regime_switch",
    "gsr_shock_overreaction",
    "gsr_vol_spread_divergence",
    "gsr_squeeze_breakout",
    "gsr_macro_percentile_grid",
    "gsr_cross_leg_momentum",
    "gsr_session_orb",
    "gsr_carry_regime_trend",
    "gsr_nuclear_decay_cascade",
    "gsr_quantum_potential_well",
    "gsr_modern_math_manifold",
)
_HEDGE_CODE = {
    "vol_parity": "vp",
    "ols_beta": "ols",
    "dollar_neutral": "dn",
    "min_var": "mv",
    "tls_pca": "tls",
    "atr_parity": "atr",
    "kalman_beta": "kf",
}
_SIZE_CODE = {
    "fixed_1x": "f1",
    "vol_target": "vt",
    "corr_vol_damp": "cvd",
    "dd_throttle": "ddt",
}
_SPLIT_CODE = {
    "single_1x": "s1",
    "equal_3x": "eq3",
    "pyramid_3x": "pyr3",
    "z_prog_4x": "zp4",
    "grid_4x_tp": "g4tp",
}
_DIR_CODE = {"long_only": "lo", "short_only": "so", "long_short": "ls"}


@dataclass(frozen=True)
class AlphaSpec:
    symbol: str
    timeframe: str
    family: str
    params: dict[str, Any]
    direction: str
    sl_pct: float = 0.0
    tp_pct: float = 0.0
    time_stop_bars: int = 0
    eod_flat_hour_utc: int | None = None
    days: int = 0
    theme: str = ""
    hypothesis: str = ""

    @property
    def is_intraday(self) -> bool:
        return self.timeframe in INTRADAY_TIMEFRAMES or self.eod_flat_hour_utc is not None

    def key(self) -> str:
        """Canonical identity: two specs with the same key are the SAME trial (never re-counted)."""
        payload: dict[str, Any] = {
            "symbol": self.symbol,
            "timeframe": self.timeframe,
            "family": self.family,
            "params": self.params,
            "direction": self.direction,
            "sl_pct": self.sl_pct,
            "tp_pct": self.tp_pct,
            "time_stop_bars": self.time_stop_bars,
        }
        if self.eod_flat_hour_utc is not None:
            payload["eod_flat_hour_utc"] = self.eod_flat_hour_utc
        return json.dumps(payload, sort_keys=True, separators=(",", ":"), ensure_ascii=False)

    def slug(self) -> str:
        if self.family == "compositional_signal":
            gf = str(self.params.get("gate_family", "g"))[:10]
            ef = str(self.params.get("entry_family", "e"))[:10]
            cb = str(self.params.get("combine", "f"))[:6]
            bits = ["comp", gf, ef, cb]
        elif self.family == "symbolic_gp":
            dna = str(self.params.get("dna", "gp"))[:24]
            eth = str(self.params.get("entry_th", ""))
            bits = ["gp", dna, eth]
        else:
            bits = [self.family]
            if "hedge_mode" in self.params:
                hm = str(self.params["hedge_mode"]).lower()
                bits.append(_HEDGE_CODE.get(hm, hm))
            if "size_mode" in self.params:
                sm = str(self.params["size_mode"]).lower()
                if sm != "fixed_1x":
                    bits.append(_SIZE_CODE.get(sm, sm))
            if "split_mode" in self.params:
                spm = str(self.params["split_mode"]).lower()
                if spm != "single_1x":
                    bits.append(_SPLIT_CODE.get(spm, spm))
            for k, v in self.params.items():
                if k in {"hedge_mode", "size_mode", "split_mode"}:
                    continue
                if k == "hedge_window":
                    bits.append(f"hw{v}")
                elif k == "size_window":
                    bits.append(f"sw{v}")
                elif k == "target_vol_ann":
                    bits.append(f"tv{v}")
                elif k == "min_size":
                    bits.append(f"ms{v}")
                elif k == "split_step_z":
                    bits.append(f"sz{v}")
                elif k == "grid_tp_z":
                    bits.append(f"gtp{v}")
                elif k == "corr_freeze_floor":
                    bits.append(f"cf{v}")
                elif isinstance(v, (list, tuple, dict)):
                    bits.append("x")
                else:
                    bits.append(str(v))
        if self.family in {"compositional_signal", "symbolic_gp"}:
            if "hedge_mode" in self.params:
                hm = str(self.params["hedge_mode"]).lower()
                bits.append(_HEDGE_CODE.get(hm, hm))
            if "size_mode" in self.params:
                sm = str(self.params["size_mode"]).lower()
                if sm != "fixed_1x":
                    bits.append(_SIZE_CODE.get(sm, sm))
            if "split_mode" in self.params:
                spm = str(self.params["split_mode"]).lower()
                if spm != "single_1x":
                    bits.append(_SPLIT_CODE.get(spm, spm))
        bits.append(_DIR_CODE[self.direction])
        if self.sl_pct > 0 or self.tp_pct > 0:
            bits.append(f"sl{self.sl_pct:g}tp{self.tp_pct:g}")
        if self.time_stop_bars > 0:
            bits.append(f"ts{self.time_stop_bars}")
        if self.eod_flat_hour_utc is not None:
            bits.append(f"eod{self.eod_flat_hour_utc}")
        return re.sub(r"[^a-z0-9]+", "_", "_".join(bits).lower()).strip("_")

    def to_dict(self) -> dict[str, Any]:
        out: dict[str, Any] = {
            "symbol": self.symbol,
            "timeframe": self.timeframe,
            "family": self.family,
            "params": self.params,
            "direction": self.direction,
            "sl_pct": self.sl_pct,
            "tp_pct": self.tp_pct,
            "time_stop_bars": self.time_stop_bars,
            "days": self.days,
            "theme": self.theme,
            "hypothesis": self.hypothesis,
        }
        if self.eod_flat_hour_utc is not None:
            out["eod_flat_hour_utc"] = self.eod_flat_hour_utc
        return out


def _num(entry: Mapping[str, Any], key: str, default: float, *, lo: float = 0.0) -> float:
    v = entry.get(key, default)
    if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(float(v)) or float(v) < lo:
        raise AlphaSpecError(f"{key} must be a finite number >= {lo}, got {v!r}")
    return float(v)


def parse_spec(entry: Mapping[str, Any]) -> AlphaSpec:
    symbol = str(entry.get("symbol", "")).upper()
    if symbol not in KNOWN_SYMBOLS:
        raise AlphaSpecError(f"unknown symbol {symbol!r}; known: {KNOWN_SYMBOLS}")
    tf = str(entry.get("timeframe", "")).lower()
    if tf not in TIMEFRAME_MS:
        raise AlphaSpecError(f"unknown timeframe {tf!r}; known: {sorted(TIMEFRAME_MS)}")
    if symbol == "GSR" and tf not in GSR_ALLOWED_TIMEFRAMES:
        raise AlphaSpecError(
            f"GSR minimum timeframe is 15m (1m/5m disabled), got {tf!r}; allowed: {GSR_ALLOWED_TIMEFRAMES}"
        )
    family = str(entry.get("family", ""))
    if family in GSR_TWO_LEG_FAMILIES:
        if symbol != "GSR":
            raise AlphaSpecError(f"2-leg GSR family {family!r} requires symbol='GSR', got {symbol!r}")
    elif family not in FAMILIES:
        raise AlphaSpecError(f"unknown family {family!r}; known: {sorted(FAMILIES)}")
    direction = str(entry.get("direction", "long_only"))
    if direction not in DIRECTIONS:
        raise AlphaSpecError(f"invalid direction {direction!r}")
    params = entry.get("params", {})
    if not isinstance(params, dict):
        raise AlphaSpecError("params must be an object")
    if "hedge_mode" in params:
        hm = str(params["hedge_mode"]).strip().lower()
        if hm not in GSR_HEDGE_MODES:
            raise AlphaSpecError(f"invalid hedge_mode {params['hedge_mode']!r}; expected one of {GSR_HEDGE_MODES}")
    if "hedge_window" in params:
        hw = params["hedge_window"]
        if isinstance(hw, bool) or not isinstance(hw, int) or hw < 10:
            raise AlphaSpecError(f"hedge_window must be an integer >= 10, got {hw!r}")
    if "size_mode" in params:
        sm = str(params["size_mode"]).strip().lower()
        if sm not in GSR_SIZE_MODES:
            raise AlphaSpecError(f"invalid size_mode {params['size_mode']!r}; expected one of {GSR_SIZE_MODES}")
    if "size_window" in params:
        sw = params["size_window"]
        if isinstance(sw, bool) or not isinstance(sw, int) or sw < 10:
            raise AlphaSpecError(f"size_window must be an integer >= 10, got {sw!r}")
    if "target_vol_ann" in params:
        tv = params["target_vol_ann"]
        if isinstance(tv, bool) or not isinstance(tv, (int, float)) or not math.isfinite(float(tv)) or float(tv) < 1.0:
            raise AlphaSpecError(f"target_vol_ann must be a finite number >= 1.0, got {tv!r}")
    if "min_size" in params:
        ms = params["min_size"]
        if isinstance(ms, bool) or not isinstance(ms, (int, float)) or not math.isfinite(float(ms)) or not (0.05 <= float(ms) <= 1.0):
            raise AlphaSpecError(f"min_size must be a finite number in [0.05, 1.0], got {ms!r}")
    if "split_mode" in params:
        spm = str(params["split_mode"]).strip().lower()
        if spm not in GSR_SPLIT_MODES:
            raise AlphaSpecError(f"invalid split_mode {params['split_mode']!r}; expected one of {GSR_SPLIT_MODES}")
        if spm != "single_1x":
            if symbol != "GSR":
                raise AlphaSpecError(f"split_mode {spm!r} requires symbol='GSR', got {symbol!r}")
            if family not in GSR_LADDER_FAMILIES:
                raise AlphaSpecError(
                    f"split_mode {spm!r} requires a Z-score ladder family in {GSR_LADDER_FAMILIES}, got {family!r}"
                )
    if "split_step_z" in params:
        ssz = params["split_step_z"]
        if isinstance(ssz, bool) or not isinstance(ssz, (int, float)) or not math.isfinite(float(ssz)) or not (0.1 <= float(ssz) <= 3.0):
            raise AlphaSpecError(f"split_step_z must be a finite number in [0.1, 3.0], got {ssz!r}")
    if "grid_tp_z" in params:
        gtz = params["grid_tp_z"]
        if isinstance(gtz, bool) or not isinstance(gtz, (int, float)) or not math.isfinite(float(gtz)) or not (0.1 <= float(gtz) <= 4.0):
            raise AlphaSpecError(f"grid_tp_z must be a finite number in [0.1, 4.0], got {gtz!r}")
    if "corr_freeze_floor" in params:
        cff = params["corr_freeze_floor"]
        if isinstance(cff, bool) or not isinstance(cff, (int, float)) or not math.isfinite(float(cff)) or not (0.0 <= float(cff) < 1.0):
            raise AlphaSpecError(f"corr_freeze_floor must be a finite number in [0.0, 1.0), got {cff!r}")
        if float(cff) > 0.0 and symbol != "GSR":
            raise AlphaSpecError(f"corr_freeze_floor requires symbol='GSR', got {symbol!r}")
    sl = _num(entry, "sl_pct", 0.0)
    if sl >= 100.0:
        raise AlphaSpecError("sl_pct must be < 100")
    raw_eod = entry.get("eod_flat_hour_utc")
    eod_flat: int | None = None
    if raw_eod is not None:
        if isinstance(raw_eod, bool) or not isinstance(raw_eod, int) or not (0 <= raw_eod <= 23):
            raise AlphaSpecError(f"eod_flat_hour_utc must be an integer in 0..23 or None, got {raw_eod!r}")
        if tf == "1d":
            raise AlphaSpecError("eod_flat_hour_utc cannot be set on daily (1d) timeframe")
        eod_flat = int(raw_eod)
    return AlphaSpec(
        symbol=symbol,
        timeframe=tf,
        family=family,
        params=dict(params),
        direction=direction,
        sl_pct=sl,
        tp_pct=_num(entry, "tp_pct", 0.0),
        time_stop_bars=int(_num(entry, "time_stop_bars", 0)),
        eod_flat_hour_utc=eod_flat,
        days=int(_num(entry, "days", 0)),
        theme=str(entry.get("theme", "")),
        hypothesis=str(entry.get("hypothesis", "")),
    )


def make_model_id(index: int, spec: AlphaSpec) -> str:
    return f"alpha_{index:03d}_{spec.symbol.lower()}_{spec.timeframe}_{spec.slug()}"[:64].rstrip("_")

"""Model Library (`library.html`) — searchable archive of ALL mined Alpha & Beta models
with full backtest report metrics, stability measurements (Vol / Ulcer / R²),
human-readable + raw strategy conditions, mini equity curve preview, and direct report links.

Self-contained catalog and detail views. Compare loads only selected history from the same site.
"""

from __future__ import annotations

import html
import json
import re
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from .compare_data import publish_compare_series
from .portal_hub import humanize_alpha_model, humanize_beta_model, humanize_beta_signal
from .stability import stability_from_alpha_series, stability_from_beta_series

_SAFE_DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")

_DIR_LABELS = {
    "long_only": "Buy อย่างเดียว (Long Only)",
    "short_only": "Sell อย่างเดียว (Short Only)",
    "long_short": "Buy & Sell (Long/Short)",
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
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except Exception:
        return {}


def _downsample(vals: list[float], max_pts: int = 90) -> list[float]:
    n = len(vals)
    if n <= max_pts:
        return [round(float(v), 2) for v in vals]
    step = (n - 1) / (max_pts - 1)
    return [round(float(vals[min(n - 1, round(i * step))]), 2) for i in range(max_pts)]


def _alpha_series_pack(series_doc: dict[str, Any]) -> dict[str, Any]:
    bps = series_doc.get("strategy_bp")
    if not isinstance(bps, list) or not bps:
        return {"spark": [], "bench_spark": [], "dd_spark": [], "oos_ratio": None}
    eq = 1.0
    peak = 1.0
    pts: list[float] = []
    dds: list[float] = []
    for bp in bps:
        eq *= max(1e-6, 1.0 + float(bp) / 1e4)
        if eq > peak:
            peak = eq
        pts.append((eq - 1.0) * 100.0)
        dds.append(((eq / peak) - 1.0) * 100.0 if peak > 0 else 0.0)

    ubps = series_doc.get("underlying_bp")
    bpts: list[float] = []
    if isinstance(ubps, list) and ubps:
        beq = 1.0
        for bp in ubps:
            beq *= max(1e-6, 1.0 + float(bp) / 1e4)
            bpts.append((beq - 1.0) * 100.0)

    oos_idx = series_doc.get("oos_start_index")
    oos_ratio = None
    if isinstance(oos_idx, (int, float)) and len(bps) > 1 and 0 < int(oos_idx) < len(bps):
        oos_ratio = round(int(oos_idx) / (len(bps) - 1), 4)

    return {
        "spark": _downsample(pts, 72),
        "bench_spark": _downsample(bpts, 72) if bpts else [],
        "dd_spark": _downsample(dds, 72),
        "oos_ratio": oos_ratio,
    }


def _beta_series_pack(series_doc: dict[str, Any]) -> dict[str, Any]:
    eq = series_doc.get("equity")
    eth = series_doc.get("eth_return")
    cf = series_doc.get("cf")
    dd = series_doc.get("dd")
    inv = series_doc.get("inventory")
    return {
        "spark": _downsample([float(v) for v in eq], 72) if isinstance(eq, list) and eq else [],
        "bench_spark": _downsample([float(v) for v in eth], 72) if isinstance(eth, list) and eth else [],
        "cf_spark": _downsample([float(v) for v in cf], 72) if isinstance(cf, list) and cf else [],
        "dd_spark": _downsample([float(v) for v in dd], 72) if isinstance(dd, list) and dd else [],
        "inv_spark": _downsample([float(v) for v in inv], 72) if isinstance(inv, list) and inv else [],
    }


_ALPHA_SIGNAL_EXPLAINERS: dict[str, str] = {
    "momentum_roc": "คำนวณอัตราการเปลี่ยนแปลงราคา (Close[t] / Close[t-N] - 1) เข้าตามทิศโมเมนตัมเมื่อค่า ROC ข้ามศูนย์",
    "ma_cross": "คำนวณเส้นค่าเฉลี่ยเร็วตัดช้า (EMA/SMA Fast vs Slow) เข้า Long เมื่อเส้นเร็วตัดขึ้น และ Short เมื่อตัดลง",
    "heiken_ma_cross": "แปลงแท่งเทียนเป็น Heikin-Ashi เพื่อลด Noise แล้วใช้เส้นค่าเฉลี่ยเร็วตัดช้าหาจุดกลับตัว",
    "donchian_breakout": "คำนวณกรอบสูงสุด/ต่ำสุดย้อนหลัง N แท่ง (Donchian Channel) เข้าเมื่อราคาเบรกกรอบและออกเมื่อหลุดกรอบสั้น",
    "session_time": "เข้า-ออกตามช่วงเวลา UTC (Session Effect) เช่น ช่วงตลาดเอเชีย/ลอนดอน/นิวยอร์ก",
    "impulse_efficiency": "วัดแรงกระแทก (Z-score ของผลตอบแทน) คูณกับ Efficiency Ratio (ระยะสุทธิ / ระยะทางรวม) เพื่อแยกเทรนด์จริงจากแกว่งหลอก",
    "ibs_reversion": "คำนวณ Internal Bar Strength = (Close - Low) / (High - Low) เข้าซื้อเมื่อปิดใกล้ Low และขายเมื่อดีดใกล้ High",
    "rsi_reversion": "คำนวณ Wilder RSI(N) เข้าสวนเมื่อ Oversold/Overbought และปิดเมื่อกลับมาโซนสมดุล",
    "rsi_regime": "ใช้ RSI แบ่งสภาวะตลาด (Bull/Bear Regime) เข้าเทรดตามทิศเมื่อ RSI ทะลุกรอบบน/ล่าง",
    "bollinger_reversion": "คำนวณ Z-score ของราคาเทียบค่าเฉลี่ย SMA ± k×SD เข้าสวนเมื่อราคาเบี่ยงเบนเกิน k เท่าของส่วนเบี่ยงเบนมาตรฐาน",
    "vol_expansion_breakout": "วัดการขยายตัวของช่วงราคาเทียบ ATR(N) เข้าตามทิศเมื่อแท่งราคาทะลุเกิน k×ATR",
    "asia_range_breakout": "คำนวณ High-Low ช่วงเซสชันเอเชีย แล้วเข้าเทรดเมื่อราคาเบรกกรอบเอเชียในเซสชันถัดไป",
    "calendar_turn": "จับจังหวะผลตอบแทนตามปฏิทิน (Turn-of-Month / วันในเดือน)",
    "hurst_variance_regime": "คำนวณ Variance Ratio VR(q) = Var(r_q) / (q·Var(r_1)) แยกตลาดเทรนด์ (VR>1) กับตลาดเด้งกลับ (VR<1) อัตโนมัติ",
    "vwap_volume_dislocation": "คำนวณ Rolling VWAP ถ่วงน้ำหนักด้วย Volume และ Z-score ของราคาเทียบ VWAP + ปริมาณซื้อขายผิดปกติ",
    "liquidity_sweep_reversal": "ตรวจจับแท่งกวาด Liquidity (ไส้เทียนยาวทะลุ Low/High เก่าแล้วดึงกลับปิดในกรอบ)",
    "kalman_efficiency_trend": "ใช้ Efficiency Ratio ปรับค่าคงที่การลู่ (Adaptive Kalman Gain) เพื่อลดความหน่วงเวลาเป็นเทรนด์และนิ่งเวลาไซด์เวย์",
    "asymmetric_semivariance": "แยกความผันผวนขาขึ้น (Upside Semivariance) กับขาลง (Downside Semivariance) วัดความเบ้ของแรงซื้อ-ขาย",
    "compositional_signal": "รวมสัญญาณ 2 ชั้น: ใช้ตัวกรองสภาวะตลาด (Regime Gate) คุมทิศ แล้วรอจังหวะเข้าจากตัวกระตุ้น (Entry Trigger)",
    "kinematic_jerk_momentum": "ฟิสิกส์จลนศาสตร์: วัดความเร็ว v = ΔClose/ATR และความเร่ง a = Δv เข้าตามแรงส่งและออกเมื่อแรงเร่งหมด",
    "damped_oscillator_reversion": "ฟิสิกส์กฎของฮุค: จำลองแรงดึงกลับสปริงแบบหน่วง F = -k·x - c·v รอบสมดุล EMA เพื่อจับจังหวะดีดกลับ",
    "thermo_entropy_regime": "ฟิสิกส์อุณหพลศาสตร์: วัด Shannon Entropy ของการกระจาย Return เพื่อเข้าเทรดเฉพาะช่วงตลาดมีระเบียบ (Entropy ต่ำ)",
    "fluid_reynolds_breakout": "ฟิสิกส์พลศาสตร์ของไหล: วัดเลขเรย์โนลด์ (แรงเฉื่อย EMA / ความหนืดของราคา) จับจังหวะทะลุจากไซด์เวย์สู่การไหล Laminar",
    "symbolic_gp": "วิวัฒนาการสมการสัญญาณอัตโนมัติ (Symbolic GP Expression Tree, depth≤3, nodes≤9): ผสมตัวแปรดิบไร้มิติ (Return/ATR, Vol Ratio, Volume Surge, Wick Imbalance, Body Efficiency, Settled Funding Z) เพื่อค้นหาจุดเข้า-ออกสัญญาณทิศทางแบบ Causal",
    "intraday_orb": "Opening Range Breakout (London/NY/Asia ORB): จับกรอบ High-Low ช่วงเปิดเซสชัน (30–60 นาที) เข้าเมื่อราคาเบรกหรือ Retest กรอบและบังคับปิดไม้จบวัน (EOD Flat)",
    "daily_anchored_vwap": "Daily Anchored VWAP (รีเซ็ตทุกรายวัน/เปิดเซสชัน): เทรด Mean Reversion เมื่อราคาเบี่ยงจาก VWAP รายวันเกิน Z-score หรือ Trend Pullback เมื่อราคาย่อแตะแล้วดีดยืนเหนือ VWAP และปิดจบวัน",
    "session_gated_reversal": "Session-Gated Exhaustion Reversal: เข้าสวนจังหวะ Oversold/Overbought (Wilder RSI + IBS) เฉพาะในชั่วโมงเซสชันที่กำหนด (London/NY/Overlap) และปิดไม้ทันทีเมื่อหมดเซสชัน",
    "prev_day_hl_intraday": "Previous-Day High/Low (PDH/PDL) Intraday: เทรดตาม Institutional Breakout เมื่อราคาทะลุ High/Low วันก่อน หรือ Turtle-Soup Liquidity Sweep Fade เมื่อกวาดไส้ทะลุแล้วดึงกลับเข้ากรอบวันก่อน",
    "intraday_squeeze_breakout": "Intraday Volatility Squeeze Breakout: ตรวจจับช่วงบีบตัวของความผันผวน (Bollinger อยู่ใน Keltner) ระหว่างวัน แล้วเข้าตามทิศเบรกเอาต์เมื่อปริมาณซื้อขายขยายตัว ปิดจบวัน",
    "intraday_cvd_imbalance": "Intraday Cumulative Volume Delta (CVD): สะสมแรงซื้อ-ขายสุทธิรายวันจากสัดส่วนเนื้อเทียน×Volume เพื่อจับแรงไหล Order-Flow (Trend) หรือสัญญาณขัดแย้งราคา-แรงซื้อ (Divergence) ปิดจบวัน",
    "overnight_gap_intraday": "Overnight Drift Fade / Opening Drive: วัดระยะห่างราคาเปิดเซสชันเทียบราคาปิดอ้างอิงวันก่อน เพื่อเทรดดึงกลับ (Gap Fade) หรือตามแรงเปิดตลาด (Opening Drive) และปิดจบวัน",
    "gsr_zscore_reversion": "GSR Pairs Log-Ratio Z-Score Mean Reversion: คำนวณ Z-score ของ ln(XAU/XAG) แบบ Causal เข้าเปิดคู่ 2 ขา (Long XAU+Short XAG เมื่อ Z ≤ -z_entry หรือ Short XAU+Long XAG เมื่อ Z ≥ +z_entry) ที่ Gross Exposure ≤ 1.0x",
    "gsr_ou_halflife": "GSR Ornstein-Uhlenbeck Half-Life Reversion: ประมาณค่า AR(1) Half-Life แบบ Causal ยอมเปิดคู่ Mean Reversion เฉพาะช่วง Spread มีคุณสมบัติ Stationary และบังคับปิดเมื่อสภาวะหลุดกรอบเทรนด์",
    "gsr_kalman_spread": "GSR 1D Kalman Filter Spread: ติดตามจุดสมดุล ln(XAU/XAG) แบบปรับตัว (Kalman Gain) เทรดส่วนต่างนวัตกรรม (Residual Reversion) หรือแรงส่งความเร็ว (Velocity Trend) บนคู่ 2 ขา",
    "gsr_ratio_trend": "GSR Secular Ratio Trend: จับเทรนด์ระยะกลาง-ยาวของอัตราส่วนทอง/เงินด้วย Dual-EMA บน ln(XAU/XAG) กรองด้วย Efficiency Ratio เพื่อเกาะรอบที่เงินหรือทองวิ่งนำต่อเนื่อง",
    "gsr_coint_residual": "GSR 2-Leg Dynamic Cointegration Residual: ประมาณค่าความสัมพันธ์ ln(XAU) = α_t + β_t·ln(XAG) + e_t ด้วย 2D Kalman/OLS แบบ Causal เพื่อเทรดส่วนต่างผิดราคาแท้จริง (ไม่ติดเบต้าแฝง β=1) พร้อมตัวกรอง Correlation/OU",
    "gsr_regime_switch": "GSR 2-Leg Structural Regime Switch: แยกสภาวะตลาดจาก Correlation และ Vol Shock ของ 2 ขา เล่น Cointegration Reversion ช่วงสัมพันธ์แน่น และพักหรือสลับเป็น Trend ช่วง Cointegration แตก",
    "gsr_shock_overreaction": "GSR 2-Leg Lead-Lag & Overreaction Fade: วัดแรงกระชากส่วนเกินของ Silver ที่เลยค่าเบต้าปกติเทียบ Gold (u_t = r_XAG - β·r_XAU) แล้วเข้าสวนเมื่อสภาพคล่องเงินดีดเกินจริง",
    "gsr_vol_spread_divergence": "GSR 2-Leg Cross-Leg Vol Ratio & Momentum Divergence: ผสม Z-score ของอัตราส่วนความผันผวน ln(σ_XAG/σ_XAU) กับโมเมนตัมปรับความผันผวนเพื่อจับจังหวะ Silver Vol Blow-off หรือ Divergence Breakout",
    "gsr_squeeze_breakout": "GSR BB/Keltner Volatility Squeeze Breakout: ตรวจจับช่วงความผันผวนบีบแคบ (Bollinger อยู่ใน Keltner) บน ln(XAU/XAG) แล้วเข้าตามแรงส่งโมเมนตัมเมื่อบีบตัวระเบิดออก",
    "gsr_macro_percentile_grid": "GSR Macro Structural Value-Zone Percentile Grid: คำนวณ Empirical CDF Percentile ย้อนหลังระยะยาว (180–360 แท่ง) ของ ln(XAU/XAG) เพื่อทยอยเข้าตามโซนถูก/แพงระดับมหภาคด้วย Type-A Ladder",
    "gsr_cross_leg_momentum": "GSR Dual-Leg Relative Strength & Gold-Lead-Silver Catch-Up: เปรียบเทียบโมเมนตัมปรับความผันผวนแยก 2 ขา (Z_XAU vs Z_XAG) เล่นตามขาที่แกร่งกว่า (relative_trend) หรือจังหวะ Silver วิ่งไล่ตาม Gold (laggard_catchup)",
    "gsr_session_orb": "GSR Intraday Zero-Swap Session ORB: สร้างกรอบ Opening Range ช่วงเปิดตลาด London/NY (M15/M30) เล่น Breakout หรือ False-Break Fade และปิดพอร์ตก่อนจบวันทุกครั้ง (Swap = $0)",
    "gsr_carry_regime_trend": "GSR Carry-Aware Asymmetric Regime Trend: ใช้ Dual-EMA + Drift t-statistic บน ln(XAU/XAG) โดยกำหนดด่านความแรงฝั่ง Short GSR สูงกว่าฝั่ง Long เพื่อชดเชยความต่างต้นทุน Swap ข้ามคืน",
    "gsr_nuclear_decay_cascade": "Nuclear Physics — Radioactive Half-Life Decay & Neutron Criticality k_eff: จำลอง Spread Shock เป็นสถานะกัมมันตรังสีที่สลายตัวแบบเอ็กซ์โปเนนเชียล ใช้ค่าวิกฤตนิวตรอน k_eff = (σ_fast²/σ_slow²)·(1+max(0,ρ₁)) คุมแท่งควบคุม SCRAM ตัดหนีทันทีเมื่อเกิด Fission Shock หรือสลับขี่คลื่น Supercritical",
    "gsr_quantum_potential_well": "Physics — Anharmonic Quantum Potential Well & WKB/Kramers Tunneling: คำนวณพลังงานศักย์ V(x)=½x²+¼αx⁴ + พลังงานจลน์ T=½v² = Hamiltonian H และโอกาสทะลุกำแพงศักย์ WKB P_tunnel เพื่อเข้า Mean Reversion เฉพาะสถานะถูกขังในบ่อศักย์ (Bound State) หรือจับจังหวะ Tunneling Breakout",
    "gsr_modern_math_manifold": "Modern Mathematics — Fisher-Rao Information Geometry + 1D Wasserstein-1 Optimal Transport + Fractal Roughness: วัดระยะ Geodesic บน Statistical Manifold (μ,σ) ประกอบระยะเคลื่อนย้ายการแจกแจง 1D Wasserstein-1 และดัชนีความขรุขระแฟร็กทัล (Hurst Roughness) เพื่อแยก Geodesic Reversion ออกจาก Optimal-Transport Trend",
}


def _explain_beta_signal(sig_name: str) -> str:
    k = sig_name.strip().lower()
    if k.startswith("tf") and ":" in k:
        tf_part, inner = sig_name.strip().split(":", 1)
        tf_lbl = tf_part[2:].upper()
        return f"[สัญญาณปิดแท่ง {tf_lbl} · จับคู่กริด/DD บน 1m] {_explain_beta_signal(inner)}"
    if k in {"pure_grid", "always_on", "grid_only"}:
        return "Pure Grid (ไม่มีตัวกรอง): วาง Bid/Ask พร้อมกันสองฝั่งตลอดเวลา เพื่อปั่น Cashflow ทุกรอบที่ราคาแกว่ง"
    if k.startswith("spring_hooke_"):
        return f"ฟิสิกส์กฎของฮุค ({sig_name}): วัดระยะยืดของราคาเทียบสมดุล EMA/ATR เปิดรับซื้อเมื่อสปริงถูกกด และพักซื้อด้านบนเมื่อตึงเกิน"
    if k.startswith("reynolds_lam_"):
        return f"ฟิสิกส์เลขเรย์โนลด์ ({sig_name}): วัดอัตราส่วนการไหลตรงเทียบระยะทางรวม ปั่นกริดช่วงตลาดแกว่ง และเบรกเมื่อไหลลงเป็นเส้นตรง (Laminar Crash)"
    if k.startswith("kinematic_brake_"):
        return f"ฟิสิกส์เบรกจลนศาสตร์ ({sig_name}): วัดความเร็วและความเร่งขาลง พักรับมีดตอนเร่งลงแรง และเปิดรับเมื่อความเร่งเริ่มเบรก"
    if k.startswith("thermo_grid_"):
        return f"ฟิสิกส์อุณหพลศาสตร์ ({sig_name}): วัด Shannon Entropy ของ Return แยกช่วงตลาดมีระเบียบ vs พายุความผันผวน"
    if k.startswith("asym_skew_"):
        return f"Asymmetric Semivariance ({sig_name}): แยกความผันผวนฝั่งขึ้น (RV+) เทียบฝั่งลง (RV-) คุมรับซื้อเมื่อแรงขายนำขาด"
    if k.startswith("squeeze_pulse_"):
        return f"Bollinger/Keltner Squeeze ({sig_name}): จับจังหวะบีบอัดความผันผวนเพื่อปั่นกริดและพักรับเมื่อหลุดขอบ Keltner ล่าง"
    if k.startswith("hawkes_flow_"):
        return f"Hawkes Shock Exhaustion ({sig_name}): จำลองแรงกระแทกสะสมฝั่งขาย หยุดรับช่วง Panic และเปิดรับทันทีเมื่อแรงขายหมด"
    if k.startswith("kalman_er_"):
        return f"Adaptive Kalman ER ({sig_name}): ใช้ Efficiency Ratio แยกช่วงไซด์เวย์กับเทรนด์ขาลงแรง"
    if k.startswith("vwap_z_"):
        return f"VWAP Z-Score ({sig_name}): วัดระยะเบี่ยงเบนของราคาจาก Rolling VWAP เปิดรับซื้อเมื่อราคาต่ำกว่า/ใกล้ VWAP"
    if k.startswith("sweep_rev_"):
        return f"Liquidity Sweep ({sig_name}): รอสัญญาณแท่งเทียนกวาดไส้ล่างแล้วดึงกลับเพื่อเปิดรอบซื้อ"
    if k.startswith("rsi_trend") or k.startswith("rsi_reversion"):
        return f"RSI Filter ({sig_name}): ใช้ Wilder RSI กรองโซนซื้อ-หยุดซื้อ"
    if k.startswith("ema_"):
        return f"EMA Cross ({sig_name}): ใช้เส้นค่าเฉลี่ยเร็วตัดช้าคุมจังหวะเปิด-พักฝั่งซื้อ"
    if k.startswith("supertrend"):
        return f"Supertrend ({sig_name}): ใช้แถบ ATR Trend กรองทิศทางก่อนวางกริด"
    if k in {"ha_1m", "ha", "baseline"}:
        return "Heikin-Ashi: แปลงแท่งเทียนเป็น Heikin-Ashi เพื่อกรองแนวโน้มระยะสั้น"
    if k.startswith("gp_"):
        gp_parts = k.split("_", 3)
        if len(gp_parts) == 4 and gp_parts[3]:
            from ..ml.symbolic_gp import SymbolicGpError, format_gp_formula

            try:
                f_txt = format_gp_formula(gp_parts[3], compact=False)
                return f"วิวัฒนาการสมการ Symbolic GP: S = {f_txt} (เปิดรับซื้อเมื่อ S ≥ {gp_parts[1]}, พักรับมีด/ตั้งขาย TP เมื่อ S ≤ -{gp_parts[2]})"
            except SymbolicGpError:
                pass
    return f"Signal ({sig_name}): คำนวณจากแท่งเทียนปิดล่าสุดแบบ Causal (ไม่มองอนาคต)"


def _describe_alpha_details(spec: dict[str, Any], metrics: dict[str, Any]) -> dict[str, str]:
    sym = str(spec.get("symbol") or metrics.get("symbol") or "")
    tf = str(spec.get("timeframe") or metrics.get("timeframe") or "").upper()
    fam = str(spec.get("family") or metrics.get("family") or "")
    direction = _DIR_LABELS.get(str(spec.get("direction") or metrics.get("direction") or ""), str(spec.get("direction") or ""))
    params = spec.get("params") if isinstance(spec.get("params"), dict) else {}
    param_str = ", ".join(f"{k}={v}" for k, v in params.items()) if params else "ค่ามาตรฐาน"
    if fam == "symbolic_gp" and params.get("dna"):
        from ..ml.symbolic_gp import SymbolicGpError, format_gp_formula

        try:
            f_txt = format_gp_formula(str(params["dna"]), compact=False)
            param_str = f"S = {f_txt}, entry_th={params.get('entry_th', 0.35)}, exit_th={params.get('exit_th', 0.10)}, max_hold={params.get('max_hold', 0)}"
        except SymbolicGpError:
            pass
    sl = spec.get("sl_pct")
    tp = spec.get("tp_pct")
    ts = spec.get("time_stop_bars")
    risk_parts = []
    if sl:
        risk_parts.append(f"SL -{sl}%")
    if tp:
        risk_parts.append(f"TP +{tp}%")
    if ts:
        risk_parts.append(f"Time-Stop {ts} แท่ง")
    exit_txt = " · ".join(risk_parts) if risk_parts else "ออกตามสัญญาณกลับทิศ / หมดเงื่อนไข (Signal Exit)"
    if sym == "GSR":
        hm = str(metrics.get("hedge_mode") or params.get("hedge_mode") or "vol_parity")
        sm = str(metrics.get("size_mode") or params.get("size_mode") or "fixed_1x")
        spm = str(metrics.get("split_mode") or params.get("split_mode") or "single_1x")
        spm_txt = {
            "single_1x": "Single-Shot ยิง 1 ไม้เต็มกรอบ",
            "equal_3x": "Type-A Equal 3-Tranche (0.33/0.33/0.34 แบ่งเข้าทุก +0.5Z)",
            "pyramid_3x": "Type-A Pyramid 3-Tranche (0.20/0.30/0.50 แบ่งเข้าทุก +0.5Z)",
            "z_prog_4x": "Type-A Progressive 4-Tranche (0.12/0.19/0.29/0.40 แบ่งเข้าทุก +0.5Z)",
            "grid_4x_tp": "Type-A Grid 4-Tranche Partial-TP (0.25×4 แบ่งเข้าทุก +0.4Z ปิดทำกำไรทีละไม้)",
        }.get(spm, spm)
        avg_scale = float(metrics.get("avg_gross_scale", 1.0) or 1.0)
        wa = float(metrics.get("avg_w_xau", 0.65) or 0.65) * 100.0
        wb = float(metrics.get("avg_w_xag", 0.35) or 0.35) * 100.0
        rt_sp = float(metrics.get("avg_rt_spread_bps", 0.0) or 0.0)
        if str(metrics.get("accounting_mode") or "") == "inventory_cap_oz":
            max_a = float(metrics.get("max_oz_xau", 1.0) or 1.0)
            max_b = float(metrics.get("max_oz_xag", 100.0) or 100.0)
            pk_a = float(metrics.get("peak_oz_xau", 0.0) or 0.0)
            pk_b = float(metrics.get("peak_oz_xag", 0.0) or 0.0)
            pk_not = float(metrics.get("peak_notional_usd", 0.0) or 0.0)
            pk_lev = float(metrics.get("peak_entry_leverage", 0.0) or 0.0)
            init_c = float(metrics.get("initial_capital", 8000.0) or 8000.0)
            sp_usd = float(metrics.get("total_spread_usd", 0.0) or 0.0)
            sw_usd = float(metrics.get("total_swap_usd", 0.0) or 0.0)
            fc_tag = f"1x Full-Cash ${init_c:,.0f} (Peak Lev {pk_lev:.2f}x · Notional ${pk_not:,.0f})" if metrics.get("full_cash_1x") else f"Cap ${init_c:,.0f}"
            return {
                "entry_rule": f"Pairs 2 ขา (XAUUSD / XAGUSD) {spm_txt} · ปิดแท่ง {tf} → เข้า Open แท่งถัดไป ({direction})",
                "exit_rule": f"{exit_txt} · Spread จริง -${sp_usd:,.0f} ({rt_sp:.1f} bps RT) + Swap สุทธิ ${sw_usd:+,.0f}",
                "size_rule": f"{fc_tag} · Box Cap Max {max_a:g} oz XAU / {max_b:g} oz XAG (Peak {pk_a:.2f}oz / {pk_b:.1f}oz · Scale {avg_scale:.2f}x · Size={sm}) · Hedge={hm} (XAU {wa:.1f}% / XAG {wb:.1f}%)",
                "signal_formula": f"{_ALPHA_SIGNAL_EXPLAINERS.get(fam, fam)} | พารามิเตอร์: {param_str}",
            }
        sw_pnl = float(metrics.get("total_swap_pnl_pct", 0.0) or 0.0)
        return {
            "entry_rule": f"Pairs 2 ขาแบบ Venue-Agnostic (XAUUSD / XAGUSD) ปิดแท่ง {tf} → เข้าที่ Open แท่งถัดไปพร้อมกัน ({direction})",
            "exit_rule": f"{exit_txt} · Spread เฉลี่ย {rt_sp:.1f} bps RT + Swap สุทธิ {sw_pnl:+.2f}%",
            "size_rule": f"Gross Exposure ≤ 1.0x (เฉลี่ย {avg_scale:.2f}x · Size={sm}) · Hedge={hm} (XAU {wa:.1f}% / XAG {wb:.1f}% · Beta XAU {float(metrics.get('beta_to_xau', 0.0)):+.2f})",
            "signal_formula": f"{_ALPHA_SIGNAL_EXPLAINERS.get(fam, fam)} | พารามิเตอร์: {param_str}",
        }
    cost = "2 bps/ขา (PAXG proxy)" if sym == "XAUUSD" else ("5 bps/ขา (QQQUSDT proxy)" if sym == "NASDAQ" else "5 bps/ขา")
    return {
        "entry_rule": f"ปิดแท่ง {tf} แล้วเข้าที่ Open แท่งถัดไป ({direction}) · {sym}",
        "exit_rule": f"{exit_txt} · ค่าธรรมเนียม {cost}",
        "size_rule": "1x เต็มพอร์ต (100% Allocation ต่อไม้, ไม่ใช้ Leverage)",
        "signal_formula": f"{_ALPHA_SIGNAL_EXPLAINERS.get(fam, fam)} | พารามิเตอร์: {param_str}",
    }


def _describe_beta_details(spec: dict[str, Any], metrics: dict[str, Any]) -> dict[str, str]:
    raw_spec = str(spec.get("signal_spec") or metrics.get("signal_spec") or metrics.get("signal_name") or "")
    parts = [p.strip() for p in raw_spec.split("@")] if raw_spec else []
    sig_name = str(metrics.get("signal_name") or (parts[0] if len(parts) >= 1 else raw_spec))
    sp_spec = str(metrics.get("spacing_spec") or (parts[1] if len(parts) >= 2 else "fixed_0.20"))
    tp_spec = str(metrics.get("tp_mode_label") or (parts[2] if len(parts) >= 3 else "legacy_ppc"))
    sz_spec = str(metrics.get("size_spec") or (parts[3] if len(parts) >= 4 else "size_fixed_0.01"))
    sz_mode = str(metrics.get("size_mode") or "")

    sp_min = metrics.get("effective_spacing_min_pct")
    sp_avg = metrics.get("effective_spacing_avg_pct")
    sp_max = metrics.get("effective_spacing_max_pct")
    if sp_spec.startswith("fixed_"):
        entry_txt = f"วางกริดคงที่ทุกๆ {sp_spec.replace('fixed_', '')}% ({sp_spec})"
    elif sp_avg is not None:
        entry_txt = f"กริดยืดหยุ่น (Dynamic) เฉลี่ย {float(sp_avg):.2f}% (ช่วง {float(sp_min or sp_avg):.2f}%–{float(sp_max or sp_avg):.2f}%) · {sp_spec}"
    else:
        entry_txt = f"ระยะกริด {sp_spec}"

    if tp_spec.startswith("net_fixed_"):
        exit_txt = f"TP สุทธิ +{tp_spec.replace('net_fixed_', '')}% ต่อไม้ (หลังหักค่าธรรมเนียมแล้ว)"
    elif tp_spec == "net_dyn":
        exit_txt = "TP ยืดหยุ่นตามระยะกริด (Dynamic NET TP หลังหักค่าธรรมเนียม)"
    else:
        exit_txt = f"TP {tp_spec}"

    q_min = metrics.get("effective_size_min_qty")
    q_avg = metrics.get("effective_size_avg_qty")
    q_max = metrics.get("effective_size_max_qty")
    cfg = spec.get("config_snapshot") if isinstance(spec.get("config_snapshot"), dict) else {}
    max_pos = cfg.get("max_position_quantity") or "2.0"
    if q_min is not None and q_max is not None:
        if abs(float(q_min) - float(q_max)) < 1e-6:
            size_txt = f"คงที่ {float(q_avg or q_min):.4g} ETH/ไม้ ({sz_spec}) · เพดานพอร์ต ≤ {max_pos} ETH"
        else:
            size_txt = f"{sz_mode or 'Dynamic'} ({sz_spec}): {float(q_min):.4g}–{float(q_max):.4g} ETH/ไม้ (เฉลี่ย {float(q_avg or q_min):.4g} ETH) · เพดาน ≤ {max_pos} ETH"
    else:
        size_txt = f"{sz_spec} · เพดานพอร์ต ≤ {max_pos} ETH"

    return {
        "entry_rule": entry_txt,
        "exit_rule": exit_txt,
        "size_rule": size_txt,
        "signal_formula": _explain_beta_signal(sig_name),
    }


def _describe_alpha_conditions(spec: dict[str, Any], metrics: dict[str, Any]) -> list[str]:
    sym = str(spec.get("symbol") or metrics.get("symbol") or "")
    tf = str(spec.get("timeframe") or metrics.get("timeframe") or "").upper()
    fam = str(spec.get("family") or metrics.get("family") or "")
    direction = _DIR_LABELS.get(str(spec.get("direction") or metrics.get("direction") or ""), str(spec.get("direction") or ""))
    params = spec.get("params") if isinstance(spec.get("params"), dict) else {}
    param_str = ", ".join(f"{k}={v}" for k, v in params.items()) if params else "ค่ามาตรฐาน"
    if fam == "symbolic_gp" and params.get("dna"):
        from ..ml.symbolic_gp import SymbolicGpError, format_gp_formula

        try:
            f_txt = format_gp_formula(str(params["dna"]), compact=False)
            param_str = f"S = {f_txt}, entry_th={params.get('entry_th', 0.35)}, exit_th={params.get('exit_th', 0.10)}, max_hold={params.get('max_hold', 0)}"
        except SymbolicGpError:
            pass
    sl = spec.get("sl_pct")
    tp = spec.get("tp_pct")
    ts = spec.get("time_stop_bars")
    risk_parts = []
    if sl:
        risk_parts.append(f"SL {sl}%")
    if tp:
        risk_parts.append(f"TP {tp}%")
    if ts:
        risk_parts.append(f"Time-Stop {ts} แท่ง")
    risk_txt = " · ".join(risk_parts) if risk_parts else "ออกตามสัญญาณกลับทิศ (Signal Exit)"
    cost = (
        "Real Valetax MT5 2-leg per-bar Spread + Asymmetric Swap (3x Wed)"
        if sym == "GSR"
        else ("2 bps/ขา (PAXG proxy)" if sym == "XAUUSD" else ("5 bps/ขา (QQQUSDT Binance USD-M Perp proxy)" if sym == "NASDAQ" else "5 bps/ขา (Binance USD-M Perp)"))
    )
    return [
        f"สินทรัพย์ / Timeframe: {sym} · {tf} · {direction}",
        f"ตระกูลสัญญาณ: {fam} ({param_str})",
        f"การบริหารความเสี่ยง: {risk_txt}",
        f"สมมติฐานการทำงาน: Causal ปิดแท่งตัดสินใจ → เข้าที่ราคาเปิดแท่งถัดไป · ค่าธรรมเนียม {cost} · Full Backtest (ไม่แบ่ง IS/OOS)",
    ]


def _describe_beta_conditions(spec: dict[str, Any], metrics: dict[str, Any]) -> list[str]:
    sig = str(spec.get("signal_spec") or metrics.get("signal_name") or "")
    cfg = spec.get("config_snapshot") if isinstance(spec.get("config_snapshot"), dict) else {}
    high = cfg.get("high") or metrics.get("zone_high") or 5000
    low = cfg.get("low") or metrics.get("zone_low") or 500
    details = _describe_beta_details(spec, metrics)
    max_not = cfg.get("max_notional_usdt") or "10000"
    init_cap = cfg.get("initial_capital") or metrics.get("initial_capital") or 10000
    fill = cfg.get("fill_mode") or "strict_cross"
    rec = cfg.get("recovery_mode") or "partial_only"
    tf_sig = sig.split("@")[0].split(":", 1)[0][2:].upper() if sig.lower().startswith("tf") and ":" in sig else ""
    tf_badge = f"Execution 1m · Signal {tf_sig}" if tf_sig else "1m"
    return [
        f"ระบบกริด: LGB154 ETHUSDT ({tf_badge}) · โซนราคา {high} → {low} · {details['entry_rule']}",
        f"ระยะออก & ขนาดไม้: {details['exit_rule']} · {details['size_rule']}",
        f"วิธีคำนวณสัญญาณ ({sig}): {details['signal_formula']}",
        f"ทุนเริ่มต้น ${init_cap} · Max Notional ${max_not} · fill_mode={fill} · recovery_mode={rec} · รวม Funding 8h และค่าธรรมเนียมแล้ว",
    ]


def collect_model_library_payload(
    *,
    alpha_dir: Path,
    beta_dir: Path,
    alpha_prefix: str = "alpha",
    beta_prefix: str = "beta",
    compare_dir: Path | None = None,
) -> dict[str, Any]:
    """Scan all isolated Alpha & Beta model folders and assemble the complete Library catalog."""
    a_pref = alpha_prefix.strip("/")
    b_pref = beta_prefix.strip("/")
    alpha_idx = _read_json(alpha_dir / "daily" / "index.json")
    beta_idx = _read_json(beta_dir / "daily" / "index.json")
    alpha_latest = str(alpha_idx.get("latest_date", "")).strip()
    beta_latest = str(beta_idx.get("latest_date", "")).strip()

    items: list[dict[str, Any]] = []

    # 1. Alpha models
    alpha_models_dir = alpha_dir / "models"
    if alpha_models_dir.is_dir():
        for mdir in sorted(alpha_models_dir.iterdir()):
            if not mdir.is_dir():
                continue
            metrics = _read_json(mdir / "latest_metrics.json")
            if not metrics:
                continue
            spec = _read_json(mdir / "spec.json")
            series = _read_json(mdir / "latest_series.json")
            stab = stability_from_alpha_series(series)
            bdate = str(metrics.get("batch_date", "")).strip()
            safe_bdate = bdate if _SAFE_DATE_RE.fullmatch(bdate) else alpha_latest
            sym = str(metrics.get("symbol") or spec.get("symbol") or "XAUUSD").upper()
            mid = str(metrics.get("model_id") or mdir.name)
            row_for_title = dict(metrics)
            if "params" not in row_for_title and isinstance(spec.get("params"), dict):
                row_for_title["params"] = spec["params"]
            items.append(
                {
                    "track": "alpha",
                    "category": f"ALPHA_{sym}",
                    "model_id": mid,
                    "title": humanize_alpha_model(row_for_title),
                    "symbol": sym,
                    "timeframe": str(metrics.get("timeframe") or spec.get("timeframe") or "").upper(),
                    "direction": str(metrics.get("direction") or spec.get("direction") or ""),
                    "family": str(metrics.get("family") or spec.get("family") or ""),
                    "batch_date": safe_bdate,
                    "trial_number": int(metrics.get("trial_number") or 0),
                    "hypothesis": str(spec.get("hypothesis") or metrics.get("hypothesis") or ""),
                    **_describe_alpha_details(spec, metrics),
                    "conditions": _describe_alpha_conditions(spec, metrics),
                    "spec": spec,
                    "hedge_mode": str((spec.get("params") or {}).get("hedge_mode") or metrics.get("hedge_mode") or ""),
                    "size_mode": str((spec.get("params") or {}).get("size_mode") or metrics.get("size_mode") or ""),
                    "split_mode": str((spec.get("params") or {}).get("split_mode") or metrics.get("split_mode") or ""),
                    "accounting_mode": str(metrics.get("accounting_mode") or ""),
                    "full_cash_1x": bool(metrics.get("full_cash_1x", False)),
                    "initial_capital": float(metrics.get("initial_capital") or 0.0),
                    "net_pnl_usd": float(metrics["net_pnl_usd"]) if metrics.get("net_pnl_usd") is not None else None,
                    "max_dd_usd": float(metrics["max_dd_usd"]) if metrics.get("max_dd_usd") is not None else None,
                    "pnl_to_dd_ratio": float(metrics["pnl_to_dd_ratio"]) if metrics.get("pnl_to_dd_ratio") is not None else None,
                    "peak_oz_xau": float(metrics["peak_oz_xau"]) if metrics.get("peak_oz_xau") is not None else None,
                    "peak_oz_xag": float(metrics["peak_oz_xag"]) if metrics.get("peak_oz_xag") is not None else None,
                    "peak_notional_usd": float(metrics["peak_notional_usd"]) if metrics.get("peak_notional_usd") is not None else None,
                    "peak_entry_leverage": float(metrics["peak_entry_leverage"]) if metrics.get("peak_entry_leverage") is not None else None,
                    "peak_gross_leverage": float(metrics["peak_gross_leverage"]) if metrics.get("peak_gross_leverage") is not None else None,
                    "cash_scaled_entries": int(metrics.get("cash_scaled_entries") or 0),
                    "peak_margin_100x_usd": float(metrics["peak_margin_100x_usd"]) if metrics.get("peak_margin_100x_usd") is not None else None,
                    "safe_cash_100x_usd": float(metrics["safe_cash_100x_usd"]) if metrics.get("safe_cash_100x_usd") is not None else None,
                    "total_spread_usd": float(metrics["total_spread_usd"]) if metrics.get("total_spread_usd") is not None else None,
                    "total_swap_usd": float(metrics["total_swap_usd"]) if metrics.get("total_swap_usd") is not None else None,
                    "worst_trade_usd": float(metrics["worst_trade_usd"]) if metrics.get("worst_trade_usd") is not None else None,
                    "reuse_cmd": f"python3 scripts/alpha_mining.py show {mid}",
                    "dashboard_href": f"{a_pref}/daily/{safe_bdate}/dashboard.html#sym={sym}" if safe_bdate else f"{a_pref}/index.html",
                    "top9_href": f"{a_pref}/daily/{alpha_latest or safe_bdate}/dashboard.html#sym={sym}&tab=ranking" if (alpha_latest or safe_bdate) else f"{a_pref}/index.html",
                    "report_href": f"{a_pref}/daily/{safe_bdate}/daily_summary.md" if safe_bdate else "",
                    **_alpha_series_pack(series),
                    **publish_compare_series(compare_dir, mdir, mid, "alpha", series),
                    # Full-Backtest ranking inputs (no IS/OOS split).
                    "primary_return_pct": float(metrics.get("total_return_pct", 0.0)),
                    "total_return_pct": float(metrics.get("total_return_pct", 0.0)),
                    "cagr_pct": float(metrics.get("cagr_pct", 0.0)),
                    "oos_sharpe_ann": float(metrics.get("oos_sharpe_ann", metrics.get("sharpe_daily_ann", 0.0))),
                    "is_sharpe_ann": float(metrics.get("is_sharpe_ann", metrics.get("sharpe_daily_ann", 0.0))),
                    "is_return_pct": round(float(metrics.get("is_return_pct", metrics.get("total_return_pct", 0.0))), 2),
                    "is_max_drawdown_pct": round(float(metrics.get("is_max_drawdown_pct", metrics.get("max_drawdown_pct", 0.0))), 2),
                    "oos_max_drawdown_pct": round(float(metrics.get("oos_max_drawdown_pct", metrics.get("max_drawdown_pct", 0.0))), 2),
                    "oos_days": int(metrics.get("oos_days", 0) or 0),
                    "sharpe_daily_ann": float(metrics.get("sharpe_daily_ann", 0.0)),
                    "sortino_daily_ann": round(float(metrics.get("sortino_daily_ann", 0.0)), 2),
                    "calmar_ratio": round(float(metrics.get("calmar_ratio", 0.0)), 2),
                    "psr_vs_zero": round(float(metrics.get("psr_vs_zero", 0.0)), 3),
                    "buy_hold_return_pct": round(float(metrics.get("buy_hold_return_pct", 0.0)), 2),
                    "excess_vs_buy_hold_pct": round(float(metrics.get("excess_vs_buy_hold_pct", 0.0)), 2),
                    "avg_trade_pct": round(float(metrics.get("avg_trade_pct", 0.0)), 3),
                    "avg_hold_bars": round(float(metrics.get("avg_hold_bars", 0.0)), 2),
                    "long_trades": int(metrics.get("long_trades", 0) or 0),
                    "short_trades": int(metrics.get("short_trades", 0) or 0),
                    "window_start": str(metrics.get("window_start_utc") or "")[:10],
                    "window_end": str(metrics.get("window_end_utc") or "")[:10],
                    "days_covered": round(float(metrics.get("days_covered", 0.0) or 0.0), 1),
                    "max_drawdown_pct": float(metrics.get("max_drawdown_pct", 0.0)),
                    "ann_vol_pct": stab["ann_vol_pct"],
                    "ulcer_index_pct": stab["ulcer_index_pct"],
                    "equity_r2": stab["equity_r2"],
                    "trades": int(metrics.get("trades", 0)),
                    "win_rate_pct": round(float(metrics.get("win_rate_pct", 0.0)), 1),
                    "profit_factor": round(float(metrics.get("profit_factor", 0.0)), 2),
                    "exposure_pct": round(float(metrics.get("exposure_pct", 0.0)), 1),
                    "beta": round(float(metrics.get("beta_to_underlying", 0.0)), 2),
                    "corr": round(float(metrics.get("corr_to_underlying", 0.0)), 2),
                    "would_liquidate": bool(metrics.get("liquidated", False)),
                    "cashflow_net_usd": 0.0,
                    "avg_weekly_cf_usd": 0.0,
                    "cashflow_to_dd_ratio": 0.0,
                }
            )

    # 2. Beta models
    beta_models_dir = beta_dir / "models"
    if beta_models_dir.is_dir():
        for mdir in sorted(beta_models_dir.iterdir()):
            if not mdir.is_dir():
                continue
            metrics = _read_json(mdir / "latest_metrics.json")
            if not metrics:
                continue
            spec = _read_json(mdir / "spec.json")
            series = _read_json(mdir / "latest_series.json")
            stab = stability_from_beta_series(series)
            bdate = str(metrics.get("batch_date", "")).strip()
            safe_bdate = bdate if _SAFE_DATE_RE.fullmatch(bdate) else beta_latest
            mid = str(metrics.get("model_id") or mdir.name)
            sig = str(metrics.get("signal_name") or spec.get("signal_spec") or "")
            beta_row = {**spec, **metrics, "model_id": mid, "signal_name": sig}
            items.append(
                {
                    "track": "beta",
                    "category": "BETA_ETH_GRID",
                    "model_id": mid,
                    "title": humanize_beta_model(beta_row),
                    "symbol": str(metrics.get("symbol") or "ETHUSDT").upper(),
                    "timeframe": (sig.split(":", 1)[0][2:].upper() if sig.lower().startswith("tf") and ":" in sig else "1M"),
                    "direction": "Grid Cashflow",
                    "family": humanize_beta_signal(sig, mid),
                    "batch_date": safe_bdate,
                    "trial_number": int(metrics.get("trial_number") or 0),
                    "hypothesis": str(spec.get("hypothesis") or metrics.get("hypothesis") or ""),
                    **_describe_beta_details(spec, metrics),
                    "conditions": _describe_beta_conditions(spec, metrics),
                    "spec": spec,
                    "hedge_mode": "",
                    "size_mode": "",
                    "reuse_cmd": f"python3 scripts/beta_mining.py show {mid}",
                    "dashboard_href": f"{b_pref}/daily/{safe_bdate}/dashboard.html" if safe_bdate else f"{b_pref}/index.html",
                    "top9_href": f"{b_pref}/daily/{beta_latest or safe_bdate}/dashboard.html#mode=top9" if (beta_latest or safe_bdate) else f"{b_pref}/index.html",
                    "report_href": f"{b_pref}/daily/{safe_bdate}/daily_summary.md" if safe_bdate else "",
                    **_beta_series_pack(series),
                    **publish_compare_series(compare_dir, mdir, mid, "beta", series),
                    "mtm_pnl_usd": metrics.get("mtm_pnl_usd"),
                    "active_trading_pct": metrics.get("active_trading_pct"),
                    "buy_volume_eth": metrics.get("buy_volume_eth"),
                    "sell_volume_eth": metrics.get("sell_volume_eth"),
                    "initial_capital": metrics.get("initial_capital"),
                    "primary_return_pct": float(metrics.get("cashflow_pct", 0.0)),
                    "total_return_pct": float(metrics.get("mtm_return_pct", 0.0)),
                    "cagr_pct": 0.0,
                    "oos_sharpe_ann": 0.0,
                    "is_sharpe_ann": 0.0,
                    "sharpe_daily_ann": float(metrics.get("sharpe_daily_ann", 0.0)),
                    "sortino_daily_ann": round(float(metrics.get("sortino_daily_ann", 0.0)), 2),
                    "calmar_ratio": round(float(metrics.get("calmar_ratio", 0.0)), 2),
                    "cashflow_per_30d_usd": round(float(metrics.get("cashflow_per_30d_usd", 0.0)), 2),
                    "weekly_positive_cf_pct": round(float(metrics.get("weekly_positive_cf_pct", 0.0)), 1),
                    "avg_hold_minutes": round(float(metrics.get("avg_hold_minutes", 0.0)), 1),
                    "turnover_usd": round(float(metrics.get("turnover_usd", 0.0)), 0),
                    "max_open_qty": round(float(metrics.get("max_open_qty", 0.0)), 3),
                    "ending_open_qty": round(float(metrics.get("ending_open_qty", 0.0)), 3),
                    "unrealized_end_usd": round(float(metrics.get("unrealized_end_usd", 0.0)), 2),
                    "worst_unrealized_usd": round(float(metrics.get("worst_unrealized_usd", 0.0)), 2),
                    "window_start": str(metrics.get("window_start_utc") or "")[:10],
                    "window_end": str(metrics.get("window_end_utc") or "")[:10],
                    "days_covered": round(float(metrics.get("days_covered", 0.0) or 0.0), 1),
                    "max_drawdown_pct": float(metrics.get("max_drawdown_pct", 0.0)),
                    "ann_vol_pct": stab["ann_vol_pct"],
                    "ulcer_index_pct": stab["ulcer_index_pct"],
                    "equity_r2": stab["equity_r2"],
                    "trades": int(metrics.get("closed_trades_count", 0)),
                    "win_rate_pct": round(float(metrics.get("win_rate_pct", 0.0)), 1),
                    "profit_factor": 0.0,
                    "exposure_pct": round(float(metrics.get("max_utilization_pct", 0.0)), 1),
                    "beta": round(float(metrics.get("beta_to_eth", 0.0)), 2),
                    "corr": round(float(metrics.get("corr_to_eth", 0.0)), 2),
                    "would_liquidate": bool(metrics.get("would_liquidate", False)),
                    "cashflow_net_usd": float(metrics["cashflow_net_usd"]) if metrics.get("cashflow_net_usd") is not None else 0.0,
                    "avg_weekly_cf_usd": float(metrics["avg_weekly_cf_usd"]) if metrics.get("avg_weekly_cf_usd") is not None else 0.0,
                    "cashflow_to_dd_ratio": float(metrics["cashflow_to_dd_ratio"]) if metrics.get("cashflow_to_dd_ratio") is not None else 0.0,
                    "crash_dd_pct": round(float((metrics.get("crash_stress") or {}).get("max_drawdown_pct", 0.0)), 2)
                    if isinstance(metrics.get("crash_stress"), dict)
                    else None,
                    "fees_paid": round(float(metrics.get("total_fees_paid", 0.0)), 2),
                    "funding_pnl": round(float(metrics.get("total_funding_pnl", 0.0)), 2),
                }
            )

    return {
        "generated_at_utc": _now_utc_iso(),
        "alpha_prefix": a_pref,
        "beta_prefix": b_pref,
        "alpha_latest": alpha_latest,
        "beta_latest": beta_latest,
        "total_models": len(items),
        "alpha_count": sum(1 for x in items if x["track"] == "alpha"),
        "beta_count": sum(1 for x in items if x["track"] == "beta"),
        "models": items,
    }


def render_model_library_html(payload: dict[str, Any]) -> str:
    """Render the catalog, individual dashboards and selection-based ranking in library.html."""
    assets = Path(__file__).with_name("assets")
    safe_json = _safe_inline_json(payload)
    a_pref = html.escape(str(payload.get("alpha_prefix", "alpha")))
    b_pref = html.escape(str(payload.get("beta_prefix", "beta")))
    a_latest = html.escape(str(payload.get("alpha_latest", "")))
    b_latest = html.escape(str(payload.get("beta_latest", "")))
    a_base = f"{a_pref}/daily/{a_latest}/dashboard.html" if a_latest else f"{a_pref}/index.html"
    b_base = f"{b_pref}/daily/{b_latest}/dashboard.html" if b_latest else f"{b_pref}/index.html"

    return f"""<!DOCTYPE html>
<html lang="th">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>WriteTime Research Lab — ห้องสมุดโมเดล &amp; Dashboard รายโมเดล</title>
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
      --err: #ef4444;
      --err-soft: rgba(239, 68, 68, 0.13);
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
      --err: #b91c1c;
      --err-soft: rgba(185, 28, 28, 0.10);
    }}
    * {{ box-sizing: border-box; }}
    html {{ color-scheme: dark; }}
    body.light {{ color-scheme: light; }}
    body {{
      margin: 0; background: var(--bg); color: var(--fg);
      font: 13.5px/1.5 var(--sans); -webkit-font-smoothing: antialiased;
    }}
    :focus-visible {{ outline: 2px solid var(--cyan); outline-offset: 2px; border-radius: 6px; }}
    @media (prefers-reduced-motion: reduce) {{
      *, *::before, *::after {{ transition: none !important; animation: none !important; }}
    }}
    .hidden {{ display: none !important; }}

    /* Top Nav */
    .topnav {{
      position: sticky; top: 0; z-index: 20;
      background: var(--nav); border-bottom: 1px solid var(--bd);
      padding: 12px 24px;
    }}
    body.in-iframe .topnav {{ display: none !important; }}
    body.in-iframe .wrap {{ margin-top: 12px; }}
    .topnav-in {{
      max-width: 1440px; margin: 0 auto;
      display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 12px;
    }}
    .brand {{ display: inline-flex; align-items: center; gap: 10px; text-decoration: none; color: var(--fg); }}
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
      color: var(--fg-2); text-decoration: none; font-size: 13px; font-weight: 600;
      transition: background 0.15s ease, border-color 0.15s ease, color 0.15s ease;
    }}
    .m-link:hover {{ background: var(--surf); border-color: var(--bd); color: var(--fg); }}
    .m-link.active {{ background: var(--fg); color: var(--bg); border-color: var(--fg); font-weight: 700; }}
    .theme-btn {{
      cursor: pointer; padding: 7px 12px; min-height: 32px; border-radius: 8px;
      border: 1px solid var(--bd); background: var(--surf); color: var(--fg-2); font-weight: 600; font-size: 12px;
    }}
    .theme-btn:hover {{ border-color: var(--bd-hi); color: var(--fg); }}

    .wrap {{
      max-width: 1440px; margin: 22px auto 56px; padding: 0 24px;
      display: flex; flex-direction: column; gap: 18px;
    }}
    .wrap > * {{ min-width: 0; max-width: 100%; }}
    h1 {{ margin: 0; font-size: 22px; font-weight: 800; letter-spacing: -0.02em; }}
    h2 {{ margin: 0; font-size: 16px; font-weight: 800; letter-spacing: -0.01em; }}
    .sub {{ margin: 4px 0 0; color: var(--mut); font-size: 13.5px; max-width: 74ch; }}

    .kpis {{ display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; }}
    .kpis-6 {{ display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 10px; }}
    @media (max-width: 1120px) {{ .kpis-6 {{ grid-template-columns: repeat(3, minmax(0, 1fr)); }} }}
    @media (max-width: 820px) {{ .kpis {{ grid-template-columns: repeat(2, minmax(0, 1fr)); }} .kpis-6 {{ grid-template-columns: repeat(2, minmax(0, 1fr)); }} }}
    @media (max-width: 520px) {{ .kpis, .kpis-6 {{ grid-template-columns: minmax(0, 1fr); }} .mgrid {{ grid-template-columns: repeat(2, minmax(0, 1fr)); }} }}

    .card {{
      background: var(--card); border: 1px solid var(--bd); border-radius: 12px; padding: 14px 16px;
      min-width: 0; overflow-wrap: anywhere;
    }}
    .kl {{ color: var(--mut); font-size: 11.5px; font-weight: 600; }}
    .kv {{ font-size: 19px; font-weight: 800; font-family: var(--mono); margin-top: 3px; letter-spacing: -0.01em; }}
    .ks {{ color: var(--mut); font-size: 11.5px; font-family: var(--mono); margin-top: 2px; overflow-wrap: anywhere; }}

    /* Filter Toolbar */
    .toolbar {{ display: flex; flex-wrap: wrap; gap: 10px; align-items: center; justify-content: space-between; }}
    .grp {{ display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }}
    .pill {{
      cursor: pointer; padding: 6px 12px; min-height: 32px; border-radius: 8px;
      border: 1px solid var(--bd); background: var(--surf); color: var(--fg-2);
      font-size: 12px; font-weight: 700; display: inline-flex; align-items: center; gap: 5px;
      transition: border-color 0.15s ease, background 0.15s ease, color 0.15s ease;
    }}
    .pill:hover {{ border-color: var(--bd-hi); color: var(--fg); }}
    .pill.on {{ background: var(--blue); border-color: var(--blue); color: #ffffff; }}
    .pill.on.gold {{ background: var(--gold); border-color: var(--gold); color: #090d14; }}
    .pill.on.cyan {{ background: var(--cyan); border-color: var(--cyan); color: #061318; }}
    .pill.on.nas {{ background: var(--purple); border-color: var(--purple); color: #ffffff; }}
    .pill.on.gsr {{ background: var(--teal); border-color: var(--teal); color: #041514; }}
    input[type="search"], select {{
      padding: 7px 11px; min-height: 34px; border-radius: 8px; border: 1px solid var(--bd);
      background: var(--surf); color: var(--fg); font-size: 12.5px; font-family: var(--sans);
    }}
    input[type="search"] {{ min-width: 240px; flex: 1 1 240px; max-width: 360px; }}
    input[type="range"] {{ width: 96px; accent-color: var(--blue); }}
    .lbl {{ display: inline-flex; align-items: center; gap: 6px; font-size: 12px; color: var(--fg-2); min-height: 32px; }}

    /* Segmented Sort & Page Size Pills */
    .seg-row {{
      display: flex; flex-wrap: wrap; gap: 10px; align-items: center; justify-content: space-between;
      margin-top: 10px; padding-top: 10px; border-top: 1px solid var(--bd);
    }}
    .seg-bar {{
      display: inline-flex; flex-wrap: wrap; max-width: 100%; gap: 4px;
      background: var(--surf); border: 1px solid var(--bd); border-radius: 9px; padding: 3px;
    }}
    .seg-btn {{
      cursor: pointer; border: 0; border-radius: 7px; padding: 5px 11px; min-height: 32px;
      background: transparent; color: var(--fg-2); font-size: 12px; font-weight: 700; font-family: var(--sans);
      display: inline-flex; align-items: center; gap: 5px; transition: background 0.14s ease, color 0.14s ease;
    }}
    .seg-btn:hover {{ color: var(--fg); background: var(--surf-hi); }}
    .seg-btn.active {{ background: var(--blue); color: #ffffff; }}
    .seg-btn.active.wcf {{ background: var(--ok); color: #05160c; }}

    /* Full-Width Zero-Overflow Compound Catalog Table */
    .board-card {{ padding: 0; overflow: hidden; }}
    .tw {{ width: 100%; overflow-x: hidden; }}
    table.lib-tbl {{
      border-collapse: collapse; width: 100%; table-layout: fixed; font-size: 12px;
      font-variant-numeric: tabular-nums;
    }}
    table.lib-tbl th, table.lib-tbl td {{
      padding: 9px 8px; border-bottom: 1px solid var(--bd); text-align: right; vertical-align: middle;
    }}
    table.lib-tbl th {{
      background: var(--surf); color: var(--mut);
      font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.03em;
      white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    }}
    table.lib-tbl th.l, table.lib-tbl td.l {{ text-align: left; }}
    table.lib-tbl th.c, table.lib-tbl td.c {{ text-align: center; }}
    .lib-name {{ display: block; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; line-height: 1.32; }}
    .sub-line {{
      display: block; font-size: 11px; color: var(--mut); font-family: var(--mono);
      overflow: hidden; text-overflow: ellipsis; white-space: nowrap; margin-top: 2px;
    }}
    .gsr-tags {{ display: inline-flex; flex-wrap: wrap; gap: 4px; margin-top: 3px; }}
    .gsr-chip {{
      display: inline-block; padding: 1px 6px; border-radius: 5px;
      background: var(--teal-soft); color: var(--teal); font: 700 10.5px/1.35 var(--mono);
    }}
    .pbar {{
      width: 100%; height: 4px; border-radius: 999px; background: var(--surf-hi);
      overflow: hidden; margin-top: 4px;
    }}
    .pbar-fill {{ height: 100%; border-radius: 999px; background: var(--blue); }}
    .pbar-fill.ok {{ background: var(--ok); }}
    .pbar-fill.err {{ background: var(--err); }}
    table.lib-tbl tbody tr {{ cursor: pointer; transition: background 0.12s ease; }}
    table.lib-tbl tbody tr:hover {{ background: var(--surf); }}
    table.lib-tbl tbody tr.sel {{ background: var(--blue-soft); }}
    @media (max-width: 820px) {{
      .tw {{ overflow-x: auto; }}
      table.lib-tbl {{ min-width: 860px; }}
    }}

    /* Virtual Pagination Bar */
    .pager-bar {{
      display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 10px;
      padding: 11px 16px; background: var(--surf); border-top: 1px solid var(--bd); font-size: 12px;
    }}
    .pg-btn {{
      cursor: pointer; padding: 6px 12px; min-height: 32px; border-radius: 8px;
      border: 1px solid var(--bd); background: var(--card); color: var(--fg);
      font-size: 12px; font-weight: 700;
    }}
    .pg-btn:hover:not(:disabled) {{ border-color: var(--cyan); color: var(--cyan); }}
    .pg-btn:disabled {{ opacity: 0.42; cursor: default; }}

    .badge {{ display: inline-block; padding: 3px 7px; border-radius: 6px; font-size: 11px; font-weight: 700; white-space: nowrap; }}
    .b-xau {{ background: var(--gold-soft); color: var(--gold); }}
    .b-eth {{ background: var(--cyan-soft); color: var(--cyan); }}
    .b-nas {{ background: var(--purple-soft); color: var(--purple); }}
    .b-gsr {{ background: var(--teal-soft); color: var(--teal); }}
    .b-beta {{ background: var(--blue-soft); color: var(--blue); }}
    .b-pass {{ background: var(--ok-soft); color: var(--ok); }}
    .b-fail {{ background: var(--err-soft); color: var(--err); }}
    .pos {{ color: var(--ok); font-weight: 700; }}
    .neg {{ color: var(--err); font-weight: 700; }}
    .mut {{ color: var(--mut); }}
    .mono {{ font-family: var(--mono); }}

    .act-cell {{ display: inline-flex; gap: 5px; align-items: center; justify-content: flex-end; }}
    .open-mini {{
      cursor: pointer; padding: 5px 8px; min-height: 32px; border-radius: 7px;
      border: 1px solid var(--bd); background: var(--surf); color: var(--fg);
      font-size: 11px; font-weight: 700; display: inline-flex; align-items: center; justify-content: center;
    }}
    .open-mini:hover {{ border-color: var(--cyan); color: var(--cyan); }}
    .open-mini.pri {{ background: var(--blue-soft); border-color: rgba(59,130,246,0.4); color: var(--fg); }}

    /* Slide-Over Quick Dossier Drawer */
    .drawer-backdrop {{
      position: fixed; inset: 0; z-index: 60; background: rgba(6, 10, 18, 0.62);
      backdrop-filter: blur(2px); display: none; justify-content: flex-end;
    }}
    .drawer-backdrop.open {{ display: flex; }}
    .dossier-drawer {{
      width: min(500px, 94vw); height: 100%; overflow-y: auto; border-radius: 0;
      border-top: 0; border-right: 0; border-bottom: 0; border-left: 1px solid var(--bd-hi);
      padding: 18px 20px 28px; display: flex; flex-direction: column; gap: 12px;
      box-shadow: -14px 0 38px rgba(0, 0, 0, 0.48);
    }}
    .drawer-close {{
      cursor: pointer; padding: 5px 10px; min-height: 32px; border-radius: 8px;
      border: 1px solid var(--bd); background: var(--surf); color: var(--fg-2);
      font-size: 12px; font-weight: 700;
    }}
    .drawer-close:hover {{ border-color: var(--err); color: var(--err); }}
    .d-head {{ border-bottom: 1px solid var(--bd); padding-bottom: 10px; }}
    .d-title {{ font-size: 16px; font-weight: 800; margin: 6px 0 2px; line-height: 1.3; }}
    .spark-box {{ width: 100%; height: 155px; background: var(--surf); border: 1px solid var(--bd); border-radius: 10px; padding: 6px; }}
    .spark-box canvas {{ width: 100%; height: 100%; display: block; }}
    .mgrid {{ display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }}
    .sgrid {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }}
    @media (max-width: 680px) {{ .sgrid {{ grid-template-columns: 1fr; }} }}
    .mbox {{ background: var(--surf); border: 1px solid var(--bd); border-radius: 9px; padding: 9px 11px; min-width: 0; overflow-wrap: anywhere; }}
    .sbox {{ background: var(--surf); border: 1px solid var(--bd); border-radius: 9px; padding: 10px 12px; min-width: 0; overflow-wrap: anywhere; }}
    .sbox-full {{ grid-column: 1 / -1; }}
    .sv {{ font-size: 12.5px; line-height: 1.48; font-weight: 600; margin-top: 4px; color: var(--fg); }}
    .ml {{ color: var(--mut); font-size: 11px; font-weight: 600; }}
    .mv {{ font-family: var(--mono); font-weight: 800; font-size: 14px; margin-top: 2px; }}
    .cond-list {{ margin: 6px 0 0; padding-left: 18px; display: flex; flex-direction: column; gap: 5px; font-size: 12.5px; color: var(--fg-2); }}
    pre.code {{
      margin: 0; padding: 10px 12px; border-radius: 9px;
      background: var(--surf); border: 1px solid var(--bd);
      font: 11.5px/1.45 var(--mono); overflow-x: auto; max-height: 220px;
      white-space: pre-wrap; word-break: break-word; color: var(--fg-2);
    }}
    .btn-row {{ display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }}
    .btn {{
      cursor: pointer; display: inline-flex; align-items: center; justify-content: center; gap: 6px;
      padding: 8px 13px; min-height: 34px; border-radius: 8px; text-decoration: none;
      font-size: 12.5px; font-weight: 700; border: 1px solid var(--bd);
      background: var(--surf); color: var(--fg); transition: border-color 0.15s ease, filter 0.15s ease;
    }}
    .btn:hover {{ border-color: var(--bd-hi); filter: brightness(1.06); }}
    .btn.pri {{ background: var(--blue); border-color: var(--blue); color: #ffffff; }}
    .btn.cyan {{ background: var(--cyan); border-color: var(--cyan); color: #061318; }}

    /* Full Per-Model Detailed Dashboard */
    .detail-bar {{
      display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 12px;
      padding-bottom: 14px; border-bottom: 1px solid var(--bd);
    }}
    .detail-title {{ font-size: 22px; font-weight: 800; letter-spacing: -0.02em; margin: 6px 0 2px; }}
    .chart-grid {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; }}
    @media (max-width: 960px) {{ .chart-grid {{ grid-template-columns: 1fr; }} }}
    .chart-card {{
      background: var(--card); border: 1px solid var(--bd); border-radius: 12px; padding: 14px 16px;
      display: flex; flex-direction: column; gap: 8px;
    }}
    .chart-hdr {{ display: flex; justify-content: space-between; align-items: baseline; gap: 8px; flex-wrap: wrap; }}
    .chart-t {{ font-size: 13.5px; font-weight: 800; }}
    .chart-sub {{ font-size: 11.5px; color: var(--mut); font-family: var(--mono); }}
    .chart-box {{ width: 100%; height: 220px; background: var(--surf); border: 1px solid var(--bd); border-radius: 9px; padding: 6px; }}
    .chart-box canvas {{ width: 100%; height: 100%; display: block; }}

    .matrix-3 {{ display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px; }}
    @media (max-width: 1020px) {{ .matrix-3 {{ grid-template-columns: 1fr; }} }}
    table.kv-tbl {{ width: 100%; border-collapse: collapse; font-size: 12.5px; }}
    table.kv-tbl td {{ padding: 7px 4px; border-bottom: 1px solid var(--bd); }}
    table.kv-tbl tr:last-child td {{ border-bottom: none; }}
    table.kv-tbl td:first-child {{ color: var(--mut); }}
    table.kv-tbl td:last-child {{ text-align: right; font-family: var(--mono); font-weight: 700; }}

    .detail-2 {{ display: grid; grid-template-columns: 1.2fr 1fr; gap: 14px; }}
    @media (max-width: 1020px) {{ .detail-2 {{ grid-template-columns: 1fr; }} }}
    {(assets / "library_compare.css").read_text(encoding="utf-8")}
    {(assets / "compare_charts.css").read_text(encoding="utf-8")}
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
          <span class="brand-tag">Model Library &amp; Deep-Dive Tearsheet</span>
        </span>
      </a>
      <div class="menu">
        <a class="m-link" href="index.html">หน้าหลัก</a>
        <a class="m-link active" href="library.html" id="nav-lib">ห้องสมุดโมเดล</a>
        <a class="m-link" href="#compare" id="nav-compare">Compare <span class="cmp-number">0</span></a>
        <a class="m-link" href="{a_base}#sym=XAUUSD">ALPHA · ทองคำ (XAUUSD)</a>
        <a class="m-link" href="{a_base}#sym=ETHUSDT">ALPHA · ETH</a>
        <a class="m-link" href="{a_base}#sym=NASDAQ">ALPHA · NASDAQ</a>
        <a class="m-link" href="{a_base}#sym=GSR">ALPHA · GSR (XAU/XAG)</a>
        <a class="m-link" href="{b_base}">BETA · ETH Grid</a>
        <button id="theme-toggle" type="button" class="theme-btn">สลับโหมดสี</button>
      </div>
    </div>
  </nav>

  <!-- VIEW A: MODEL LIBRARY CATALOG -->
  <main class="wrap" id="catalog-view">
    <div>
      <h1>ห้องสมุดโมเดล (Model Library)</h1>
      <p class="sub">เลือกโมเดลในตารางเพื่อเปรียบเทียบ หรือกด Dashboard เพื่อดูผลรายตัว</p>
    </div>

    <section class="kpis" id="kpis"></section>

    <section class="card">
      <div class="toolbar">
        <div class="grp" id="cat-pills">
          <button type="button" class="pill on" data-cat="ALL">ทั้งหมด</button>
          <button type="button" class="pill gold" data-cat="ALPHA_XAUUSD">ALPHA · XAUUSD</button>
          <button type="button" class="pill cyan" data-cat="ALPHA_ETHUSDT">ALPHA · ETHUSDT</button>
          <button type="button" class="pill nas" data-cat="ALPHA_NASDAQ">ALPHA · NASDAQ</button>
          <button type="button" class="pill gsr" data-cat="ALPHA_GSR">ALPHA · GSR Pairs</button>
          <button type="button" class="pill" data-cat="BETA_ETH_GRID">BETA · ETH Grid</button>
        </div>
        <div class="grp">
          <input id="q-search" type="search" placeholder="ค้นหาชื่อโมเดล, B-529, hedge_mode, signal, TF..." />
          <div class="seg-bar" id="page-size-pills" role="group" aria-label="จำนวนแถวต่อหน้า">
            <button type="button" class="seg-btn active" data-ps="30">Top 30</button>
            <button type="button" class="seg-btn" data-ps="50">50 / หน้า</button>
            <button type="button" class="seg-btn" data-ps="100">100 / หน้า</button>
          </div>
        </div>
      </div>

      <div class="seg-row">
        <div class="grp">
          <span class="mut" style="font-size:12px;font-weight:700;">จัดอันดับ:</span>
          <div class="seg-bar" id="sort-pills" role="group" aria-label="โหมดจัดเรียงโมเดล">
            <button type="button" class="seg-btn wcf" data-sort="weekly_cf">★ CF / Week สูงสุด → ต่ำสุด</button>
            <button type="button" class="seg-btn" data-sort="primary">กำไรหลัก / Cashflow</button>
            <button type="button" class="seg-btn active" data-sort="stability">ความนิ่ง (R² → Vol)</button>
            <button type="button" class="seg-btn" data-sort="dd">Max DD ต่ำสุด</button>
            <button type="button" class="seg-btn" data-sort="newest">ล่าสุด</button>
          </div>
        </div>
        <div class="grp">
          <select id="q-sort" aria-label="ตัวเลือกจัดเรียงทั้งหมด">
            <option value="weekly_cf">★ CF / Week สูงสุด → ต่ำสุด (Beta $/wk)</option>
            <option value="primary">กำไรหลัก / Cashflow รวมสูงสุด</option>
            <option value="stability" selected>ความนิ่ง (R² สูง → Vol ต่ำ)</option>
            <option value="dd">Max DD ต่ำสุด</option>
            <option value="vol">ความแกว่ง (Vol/ปี) ต่ำสุด</option>
            <option value="newest">วันที่ทดสอบล่าสุด</option>
          </select>
        </div>
      </div>

      <div class="seg-row">
        <div class="grp">
          <label class="lbl"><span class="mut">Max DD ≤</span><input id="f-dd" type="range" min="5" max="100" step="1" value="50" /><b id="f-dd-v" class="mono">50%</b></label>
          <label class="lbl"><span class="mut">Vol/ปี ≤</span><input id="f-vol" type="range" min="5" max="100" step="1" value="60" /><b id="f-vol-v" class="mono">60%</b></label>
          <label class="lbl"><span class="mut">R² ≥</span><input id="f-r2" type="range" min="0" max="0.95" step="0.05" value="0" /><b id="f-r2-v" class="mono">0.00</b></label>
          <label class="lbl"><input id="f-pass" type="checkbox" /><span>เฉพาะผ่าน Gate</span></label>
        </div>
        <div class="grp">
          <span id="f-count" class="mut mono" style="font-size:12px;"></span>
          <button id="f-reset" type="button" class="pill">รีเซ็ตตัวกรอง</button>
        </div>
      </div>
    </section>

    <section id="cmp-tray" class="cmp-tray" aria-label="ชุดเปรียบเทียบ">
      <b>เลือกเทียบ <span id="cmp-count">0 / 30</span></b>
      <div id="cmp-picks" class="cmp-picks"></div>
      <button type="button" class="btn" data-show-all hidden>แสดงทั้งหมด</button>
      <button type="button" class="cmp-clear" data-clear hidden>ล้างทั้งหมด</button>
      <a class="btn pri" id="cmp-open" href="#compare">Compare →</a>
    </section>

    <section class="card board-card">
      <div class="tw">
        <table class="lib-tbl" id="catalog-table">
          <colgroup>
            <col style="width:4%" />
            <col style="width:11%" />
            <col style="width:25.5%" />
            <col style="width:13%" />
            <col style="width:11.5%" />
            <col style="width:8.5%" />
            <col style="width:9.5%" />
            <col style="width:6.5%" />
            <col style="width:10.5%" />
          </colgroup>
          <thead>
            <tr>
              <th class="cmp-col" scope="col">เลือก</th>
              <th class="l">หมวด / วันที่</th>
              <th class="l">โมเดล / กลยุทธ์</th>
              <th>★ CF / Week · Sharpe</th>
              <th>ผลตอบแทน / CF</th>
              <th>Max DD</th>
              <th>R² · Vol/ปี</th>
              <th class="c">Gate</th>
              <th>เจาะลึก</th>
            </tr>
          </thead>
          <tbody id="lib-body"></tbody>
        </table>
      </div>
      <div class="pager-bar" id="lib-pager"></div>
    </section>

    <div class="drawer-backdrop" id="dossier-backdrop" aria-hidden="true">
      <aside class="card dossier-drawer" id="dossier" role="dialog" aria-label="สรุปสเปกโมเดล">
        <div class="mut">คลิกที่โมเดลในตารางเพื่อดูสรุปสเปก หรือกดเปิด Dashboard ละเอียดรายตัว</div>
      </aside>
    </div>
  </main>

  <!-- VIEW B: PER-MODEL DETAILED DASHBOARD -->
  <main class="wrap hidden" id="detail-view"></main>
  {(assets / "library_compare.html").read_text(encoding="utf-8")}

  <script>
    try {{ if (typeof window !== "undefined" && window.parent && window.parent !== window) document.body.classList.add("in-iframe"); }} catch (_e) {{}}
    const DATA = {safe_json};
    const MODELS = DATA.models || [];
    const $ = (id) => document.getElementById(id);
    const esc = (s) => String(s == null ? "" : s).replace(/[&<>"']/g, (c) => ({{"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}}[c]));
    const num = (v, d = 2) => (v == null || Number.isNaN(Number(v))) ? "–" : Number(v).toFixed(d);
    const usd = (v, d = 2) => {{
      if (v == null || Number.isNaN(Number(v))) return "–";
      const n = Number(v);
      return (n >= 0 ? "+$" : "-$") + Math.abs(n).toFixed(d);
    }};
    const sgnPct = (v, d = 2) => {{
      if (v == null || Number.isNaN(Number(v))) return "–";
      const n = Number(v);
      return (n >= 0 ? "+" : "-") + Math.abs(n).toFixed(d) + "%";
    }};
    const tone = (v) => Number(v || 0) >= 0 ? "pos" : "neg";

    const ST = {{
      cat: "ALL",
      q: "",
      sort: "stability",
      maxDd: 50,
      maxVol: 60,
      minR2: 0,
      onlyPass: false,
      pageSize: 30,
      page: 1,
      selectedId: (MODELS[0] && MODELS[0].model_id) || "",
      detailId: "",
      filteredList: []
    }};

    {(assets / "compare_charts.js").read_text(encoding="utf-8")}
    {(assets / "library_compare.js").read_text(encoding="utf-8")}

    function catBadge(m) {{
      if (m.category === "ALPHA_XAUUSD") return `<span class="badge b-xau">ALPHA · XAU</span>`;
      if (m.category === "ALPHA_ETHUSDT") return `<span class="badge b-eth">ALPHA · ETH</span>`;
      if (m.category === "ALPHA_NASDAQ") return `<span class="badge b-nas">ALPHA · NASDAQ</span>`;
      if (m.category === "ALPHA_GSR") return `<span class="badge b-gsr">ALPHA · GSR</span>`;
      return `<span class="badge b-beta">BETA · Grid</span>`;
    }}

    function accentColor(m) {{
      if (m.category === "ALPHA_XAUUSD") return "#eab308";
      if (m.category === "ALPHA_ETHUSDT") return "#06b6d4";
      if (m.category === "ALPHA_NASDAQ") return "#a855f7";
      if (m.category === "ALPHA_GSR") return "#14b8a6";
      return "#3b82f6";
    }}

    function evalGate(m) {{
      const reasons = [];
      if (m.would_liquidate) reasons.push("LIQ");
      if (Number(m.max_drawdown_pct || 0) > ST.maxDd) reasons.push(`DD>${{ST.maxDd}}%`);
      if (ST.maxVol < 100 && Number(m.ann_vol_pct || 0) > ST.maxVol) reasons.push(`VOL>${{ST.maxVol}}%`);
      if (ST.minR2 > 0 && Number(m.equity_r2 || 0) < ST.minR2) reasons.push(`R2<${{ST.minR2.toFixed(2)}}`);
      if (m.track === "alpha" && Number(m.total_return_pct || 0) <= 0) reasons.push("RET<=0%");
      return {{ pass: reasons.length === 0, reasons }};
    }}

    function prepCanvas(canvas) {{
      if (!canvas) return null;
      const r = canvas.getBoundingClientRect();
      const d = window.devicePixelRatio || 1;
      const w = Math.max(200, r.width);
      const h = Math.max(120, r.height);
      canvas.width = Math.round(w * d);
      canvas.height = Math.round(h * d);
      const ctx = canvas.getContext("2d");
      ctx.setTransform(d, 0, 0, d, 0, 0);
      ctx.clearRect(0, 0, w, h);
      return {{ ctx, w, h }};
    }}

    function drawMultiLine(canvas, seriesList, opts) {{
      const box = prepCanvas(canvas);
      if (!box) return;
      const {{ ctx, w, h }} = box;
      const valid = (seriesList || []).filter((s) => s.pts && s.pts.length >= 2);
      if (!valid.length) {{
        ctx.fillStyle = "#8b9eb7";
        ctx.font = "12px sans-serif";
        ctx.fillText("ไม่มีข้อมูลเส้นกราฟสำหรับโมเดลนี้", 16, h / 2);
        return;
      }}
      const unit = (opts && opts.unit) || "%";
      const allVals = [];
      valid.forEach((s) => s.pts.forEach((v) => allVals.push(Number(v))));
      if (!opts || opts.includeZero !== false) allVals.push(0);
      let y0 = Math.min(...allVals), y1 = Math.max(...allVals);
      if (Math.abs(y1 - y0) < 1e-6) {{ y0 -= 1; y1 += 1; }}
      const pad = (y1 - y0) * 0.08;
      y0 -= pad; y1 += pad;
      const ml = 54, mr = 14, mt = 14, mb = 24;
      const plotW = w - ml - mr, plotH = h - mt - mb;
      const Y = (v) => mt + ((y1 - v) / (y1 - y0)) * plotH;

      // Grid lines
      ctx.strokeStyle = "rgba(148,163,184,0.16)";
      ctx.lineWidth = 1;
      for (let k = 0; k <= 4; k++) {{
        const v = y0 + (y1 - y0) * k / 4;
        const y = Y(v);
        ctx.beginPath(); ctx.moveTo(ml, y); ctx.lineTo(w - mr, y); ctx.stroke();
        ctx.fillStyle = "#8b9eb7";
        ctx.font = "10.5px ui-monospace, Menlo, monospace";
        ctx.textAlign = "right";
        const lbl = unit === "$" ? ("$" + v.toFixed(0)) : (unit === "ETH" ? v.toFixed(2) : (v.toFixed(1) + unit));
        ctx.fillText(lbl, ml - 6, y + 3.5);
      }}

      // Zero line
      if (y0 < 0 && y1 > 0) {{
        ctx.save();
        ctx.strokeStyle = "rgba(148,163,184,0.42)";
        ctx.setLineDash([4, 4]);
        ctx.beginPath(); ctx.moveTo(ml, Y(0)); ctx.lineTo(w - mr, Y(0)); ctx.stroke();
        ctx.restore();
      }}

      // Optional IS|OOS split marker
      if (opts && opts.oosRatio != null && opts.oosRatio > 0 && opts.oosRatio < 1) {{
        const ox = ml + opts.oosRatio * plotW;
        ctx.save();
        ctx.strokeStyle = "rgba(234,179,8,0.65)";
        ctx.setLineDash([4, 3]);
        ctx.lineWidth = 1.3;
        ctx.beginPath(); ctx.moveTo(ox, mt); ctx.lineTo(ox, h - mb); ctx.stroke();
        ctx.fillStyle = "#eab308";
        ctx.font = "10px ui-monospace, Menlo, monospace";
        ctx.textAlign = "left";
        ctx.fillText("OOS →", ox + 5, mt + 11);
        ctx.restore();
      }}

      // Series
      valid.forEach((ser) => {{
        const pts = ser.pts;
        const X = (i) => ml + (i / (pts.length - 1)) * plotW;
        if (ser.fill) {{
          ctx.save();
          ctx.fillStyle = ser.fill;
          ctx.beginPath();
          const baseVal = ser.fillToZero ? Math.max(y0, Math.min(y1, 0)) : y0;
          ctx.moveTo(X(0), Y(baseVal));
          pts.forEach((v, i) => ctx.lineTo(X(i), Y(v)));
          ctx.lineTo(X(pts.length - 1), Y(baseVal));
          ctx.closePath();
          ctx.fill();
          ctx.restore();
        }}
        ctx.save();
        ctx.strokeStyle = ser.color || "#3b82f6";
        ctx.lineWidth = ser.width || 2;
        if (ser.dashed) ctx.setLineDash([5, 4]);
        ctx.beginPath();
        pts.forEach((v, i) => {{
          const px = X(i), py = Y(v);
          i ? ctx.lineTo(px, py) : ctx.moveTo(px, py);
        }});
        ctx.stroke();
        ctx.restore();
      }});

      // Bottom legend
      if (opts && opts.windowLabel) {{
        ctx.fillStyle = "#8b9eb7";
        ctx.font = "10px ui-monospace, Menlo, monospace";
        ctx.textAlign = "left";
        ctx.fillText(opts.windowLabel, ml, h - 7);
      }}
    }}

    function drawCompareBars(canvas, items) {{
      const box = prepCanvas(canvas);
      if (!box) return;
      const {{ ctx, w, h }} = box;
      if (!items || !items.length) return;
      const vals = items.map((it) => Number(it.val || 0));
      vals.push(0);
      let y0 = Math.min(...vals), y1 = Math.max(...vals);
      if (Math.abs(y1 - y0) < 1e-6) {{ y0 = -1; y1 = 1; }}
      const pad = (y1 - y0) * 0.14;
      y0 -= pad; y1 += pad;
      const ml = 48, mr = 14, mt = 18, mb = 28;
      const plotW = w - ml - mr, plotH = h - mt - mb;
      const Y = (v) => mt + ((y1 - v) / (y1 - y0)) * plotH;
      const zeroY = Y(0);

      ctx.strokeStyle = "rgba(148,163,184,0.28)";
      ctx.lineWidth = 1;
      ctx.beginPath(); ctx.moveTo(ml, zeroY); ctx.lineTo(w - mr, zeroY); ctx.stroke();

      const step = plotW / items.length;
      const barW = Math.max(18, Math.min(54, step * 0.56));
      items.forEach((it, i) => {{
        const v = Number(it.val || 0);
        const bx = ml + i * step + (step - barW) / 2;
        const by = Y(v);
        const bh = Math.max(2, Math.abs(zeroY - by));
        ctx.fillStyle = it.color || (v >= 0 ? "#22c55e" : "#ef4444");
        ctx.fillRect(bx, v >= 0 ? by : zeroY, barW, bh);
        ctx.fillStyle = "#eef3fa";
        ctx.font = "10.5px ui-monospace, Menlo, monospace";
        ctx.textAlign = "center";
        ctx.fillText(it.valText || v.toFixed(1), bx + barW / 2, v >= 0 ? (by - 5) : (zeroY + bh + 12));
        ctx.fillStyle = "#8b9eb7";
        ctx.font = "10.5px sans-serif";
        ctx.fillText(it.label, bx + barW / 2, h - 8);
      }});
    }}

    function openModelDetail(modelId) {{
      if (!modelId) return;
      closeDossierDrawer();
      ST.detailId = modelId;
      ST.selectedId = modelId;
      try {{ window.location.hash = "model=" + encodeURIComponent(modelId); }} catch (_e) {{}}
      renderDetailView();
      window.scrollTo({{ top: 0, behavior: "instant" }});
    }}

    function openDossierDrawer(modelId) {{
      const m = MODELS.find((x) => x.model_id === modelId);
      if (!m) return;
      ST.selectedId = modelId;
      const bd = $("dossier-backdrop");
      if (bd) {{
        bd.classList.add("open");
        bd.setAttribute("aria-hidden", "false");
      }}
      renderDossier(m);
    }}

    function closeDossierDrawer() {{
      const bd = $("dossier-backdrop");
      if (bd) {{
        bd.classList.remove("open");
        bd.setAttribute("aria-hidden", "true");
      }}
    }}

    function closeModelDetail() {{
      ST.detailId = "";
      try {{ history.replaceState(null, "", window.location.pathname + window.location.search); }} catch (_e) {{ window.location.hash = ""; }}
      $("detail-view").classList.add("hidden");
      $("catalog-view").classList.remove("hidden");
      Compare.leave();
      render();
    }}

    function renderDetailView() {{
      const m = MODELS.find((x) => x.model_id === ST.detailId);
      if (!m) {{
        closeModelDetail();
        return;
      }}
      Compare.leave();
      $("catalog-view").classList.add("hidden");
      $("detail-view").classList.remove("hidden");

      const g = evalGate(m);
      const isAlpha = m.track === "alpha";
      const col = accentColor(m);
      const list = ST.filteredList.length ? ST.filteredList : MODELS;
      const idx = list.findIndex((x) => x.model_id === m.model_id);
      const prevM = idx > 0 ? list[idx - 1] : null;
      const nextM = (idx >= 0 && idx < list.length - 1) ? list[idx + 1] : null;
      const winText = (m.window_start && m.window_end) ? `${{m.window_start}} → ${{m.window_end}} (${{num(m.days_covered, 0)}} วัน)` : `Batch ${{m.batch_date}}`;

      const isGsrBox = isAlpha && m.symbol === "GSR" && m.accounting_mode === "inventory_cap_oz" && m.net_pnl_usd != null;
      const kpi6 = isAlpha ? (isGsrBox ? `
        <div class="card"><div class="kl">Net PnL (4Y · 1x Full Cash)</div><div class="kv ${{tone(m.net_pnl_usd)}}">${{usd(m.net_pnl_usd, 0)}}</div><div class="ks">${{sgnPct(m.total_return_pct, 1)}} · Capital $${{num(m.initial_capital || 8000, 0)}}</div></div>
        <div class="card"><div class="kl">Full Sharpe / PnL÷DD</div><div class="kv">${{num(m.sharpe_daily_ann, 2)}}</div><div class="ks">PnL÷DD ${{num(m.pnl_to_dd_ratio, 2)}}x · Sortino ${{num(m.sortino_daily_ann, 2)}}</div></div>
        <div class="card"><div class="kl">Max DD ($ / %)</div><div class="kv neg">-${{num(m.max_dd_usd, 0)}}</div><div class="ks">-${{num(m.max_drawdown_pct, 1)}}% · Worst Lot ${{usd(m.worst_trade_usd, 1)}}</div></div>
        <div class="card"><div class="kl">Peak Box (1oz / 100oz)</div><div class="kv">${{num(m.peak_oz_xau, 2)}} oz</div><div class="ks">XAG ${{num(m.peak_oz_xag, 1)}} oz · Peak Lev ${{num(m.peak_entry_leverage || 1, 2)}}x</div></div>
        <div class="card"><div class="kl">ความนิ่ง R² / Vol</div><div class="kv">${{num(m.equity_r2, 2)}}</div><div class="ks">Vol ${{num(m.ann_vol_pct, 1)}}%/yr · Ulcer ${{num(m.ulcer_index_pct, 1)}}%</div></div>
        <div class="card"><div class="kl">Profit Factor / Win</div><div class="kv">${{num(m.profit_factor, 2)}}</div><div class="ks">${{m.trades}} trades · Win ${{num(m.win_rate_pct, 1)}}%</div></div>
      ` : `
        <div class="card"><div class="kl">ผลตอบแทนรวม (Full)</div><div class="kv ${{m.total_return_pct >= 0 ? 'pos' : 'neg'}}">${{m.total_return_pct >= 0 ? '+' : ''}}${{num(m.total_return_pct, 2)}}%</div><div class="ks">CAGR ${{num(m.cagr_pct, 1)}}% · B&amp;H ${{num(m.buy_hold_return_pct, 1)}}%</div></div>
        <div class="card"><div class="kl">Full Sharpe (Ann)</div><div class="kv">${{num(m.sharpe_daily_ann, 2)}}</div><div class="ks">Sortino ${{num(m.sortino_daily_ann, 2)}} · Calmar ${{num(m.calmar_ratio, 2)}}</div></div>
        <div class="card"><div class="kl">Excess vs Buy &amp; Hold</div><div class="kv ${{m.excess_vs_buy_hold_pct >= 0 ? 'pos' : 'neg'}}">${{m.excess_vs_buy_hold_pct >= 0 ? '+' : ''}}${{num(m.excess_vs_buy_hold_pct, 1)}}%</div><div class="ks">B&amp;H ${{num(m.buy_hold_return_pct, 1)}}% · ${{num(m.days_covered, 0)}}d</div></div>
        <div class="card"><div class="kl">Max Drawdown</div><div class="kv neg">-${{num(m.max_drawdown_pct, 2)}}%</div><div class="ks">Ulcer ${{num(m.ulcer_index_pct, 1)}}%</div></div>
        <div class="card"><div class="kl">ความนิ่ง R² / Vol</div><div class="kv">${{num(m.equity_r2, 2)}}</div><div class="ks">Vol ${{num(m.ann_vol_pct, 1)}}%/yr · PSR ${{num(m.psr_vs_zero, 2)}}</div></div>
        <div class="card"><div class="kl">Profit Factor / Win</div><div class="kv">${{num(m.profit_factor, 2)}}</div><div class="ks">${{m.trades}} trades · Win ${{num(m.win_rate_pct, 1)}}%</div></div>
      `) : `
        <div class="card"><div class="kl">Realized Cashflow</div><div class="kv ${{tone(m.cashflow_net_usd)}}">${{usd(m.cashflow_net_usd, 2)}}</div><div class="ks">${{sgnPct(m.primary_return_pct, 2)}} · ${{usd(m.cashflow_per_30d_usd, 1)}}/30d</div></div>
        <div class="card"><div class="kl">AVG Weekly CF</div><div class="kv ${{tone(m.avg_weekly_cf_usd)}}">${{usd(m.avg_weekly_cf_usd, 2)}}</div><div class="ks">Positive weeks: ${{num(m.weekly_positive_cf_pct, 1)}}%</div></div>
        <div class="card"><div class="kl">MTM Return / CF÷DD</div><div class="kv">${{num(m.total_return_pct, 2)}}%</div><div class="ks">Ratio CF/DD: ${{num(m.cashflow_to_dd_ratio, 2)}}x</div></div>
        <div class="card"><div class="kl">Max MTM DD</div><div class="kv neg">-${{num(m.max_drawdown_pct, 2)}}%</div><div class="ks">Crash Stress: ${{m.crash_dd_pct != null ? "-" + num(m.crash_dd_pct, 1) + "%" : "N/A"}}</div></div>
        <div class="card"><div class="kl">ความนิ่ง R² / Vol</div><div class="kv">${{num(m.equity_r2, 2)}}</div><div class="ks">Vol ${{num(m.ann_vol_pct, 1)}}%/yr · Ulcer ${{num(m.ulcer_index_pct, 1)}}%</div></div>
        <div class="card"><div class="kl">Closed Lots / Beta</div><div class="kv">${{Number(m.trades || 0).toLocaleString()}}</div><div class="ks">Beta ${{num(m.beta, 2)}} · Corr ${{num(m.corr, 2)}}</div></div>
      `;

      const chartsHtml = isAlpha ? `
        <div class="chart-card">
          <div class="chart-hdr"><span class="chart-t">Cumulative Equity (%) vs Underlying Benchmark</span><span class="chart-sub">Solid: Strategy · Dashed: Buy &amp; Hold</span></div>
          <div class="chart-box"><canvas id="det-c1"></canvas></div>
        </div>
        <div class="chart-card">
          <div class="chart-hdr"><span class="chart-t">Underwater Drawdown (%)</span><span class="chart-sub">Max DD -${{num(m.max_drawdown_pct, 2)}}% · Ulcer ${{num(m.ulcer_index_pct, 2)}}%</span></div>
          <div class="chart-box"><canvas id="det-c2"></canvas></div>
        </div>
        <div class="chart-card">
          <div class="chart-hdr"><span class="chart-t">Risk-Adjusted Ratios (Full Backtest)</span><span class="chart-sub">Sharpe · Sortino · Calmar · Profit Factor</span></div>
          <div class="chart-box"><canvas id="det-c3"></canvas></div>
        </div>
        <div class="chart-card">
          <div class="chart-hdr"><span class="chart-t">Strategy vs Buy &amp; Hold Return Profile</span><span class="chart-sub">Excess Return: ${{m.excess_vs_buy_hold_pct >= 0 ? '+' : ''}}${{num(m.excess_vs_buy_hold_pct, 1)}}%</span></div>
          <div class="chart-box"><canvas id="det-c4"></canvas></div>
        </div>
      ` : `
        <div class="chart-card">
          <div class="chart-hdr"><span class="chart-t">MTM Equity Return (%) vs ETH Benchmark</span><span class="chart-sub">Solid: Strategy MTM · Dashed: ETH Spot</span></div>
          <div class="chart-box"><canvas id="det-c1"></canvas></div>
        </div>
        <div class="chart-card">
          <div class="chart-hdr"><span class="chart-t">Accumulated Realized Cashflow (USD)</span><span class="chart-sub">Net ${{usd(m.cashflow_net_usd, 2)}} · Avg ${{usd(m.avg_weekly_cf_usd, 2)}}/wk</span></div>
          <div class="chart-box"><canvas id="det-c2"></canvas></div>
        </div>
        <div class="chart-card">
          <div class="chart-hdr"><span class="chart-t">Underwater MTM Drawdown (%)</span><span class="chart-sub">Max DD -${{num(m.max_drawdown_pct, 2)}}% · Crash DD ${{m.crash_dd_pct != null ? "-" + num(m.crash_dd_pct, 1) + "%" : "N/A"}}</span></div>
          <div class="chart-box"><canvas id="det-c3"></canvas></div>
        </div>
        <div class="chart-card">
          <div class="chart-hdr"><span class="chart-t">Inventory Exposure Over Time (ETH)</span><span class="chart-sub">Max ${{num(m.max_open_qty, 3)}} ETH · End ${{num(m.ending_open_qty, 3)}} ETH</span></div>
          <div class="chart-box"><canvas id="det-c4"></canvas></div>
        </div>
      `;

      const mReturnRows = isAlpha ? `
        <tr><td>Total Cumulative Return</td><td class="${{m.total_return_pct >= 0 ? 'pos' : 'neg'}}">${{m.total_return_pct >= 0 ? '+' : ''}}${{num(m.total_return_pct, 2)}}%</td></tr>
        ${{isGsrBox ? `<tr><td>Net PnL / Max DD (USD)</td><td class="${{tone(m.net_pnl_usd)}}">${{usd(m.net_pnl_usd, 2)}} / -$${{num(m.max_dd_usd, 2)}}</td></tr>` : ""}}
        ${{isGsrBox ? `<tr><td>PnL ÷ Max DD / Peak Lev</td><td>${{num(m.pnl_to_dd_ratio, 2)}}x / ${{num(m.peak_entry_leverage || 1, 2)}}x (Cap $${{num(m.initial_capital || 8000, 0)}})</td></tr>` : ""}}
        <tr><td>CAGR (Annualized)</td><td>${{num(m.cagr_pct, 2)}}%</td></tr>
        <tr><td>Buy &amp; Hold Return</td><td>${{num(m.buy_hold_return_pct, 2)}}%</td></tr>
        <tr><td>Excess vs Buy &amp; Hold</td><td class="${{m.excess_vs_buy_hold_pct >= 0 ? 'pos' : 'neg'}}">${{m.excess_vs_buy_hold_pct >= 0 ? '+' : ''}}${{num(m.excess_vs_buy_hold_pct, 2)}}%</td></tr>
        <tr><td>Sharpe / Sortino / Calmar</td><td>${{num(m.sharpe_daily_ann, 2)}} / ${{num(m.sortino_daily_ann, 2)}} / ${{num(m.calmar_ratio, 2)}}</td></tr>
      ` : `
        <tr><td>Realized Net Cashflow</td><td class="${{tone(m.cashflow_net_usd)}}">${{usd(m.cashflow_net_usd, 2)}} (${{sgnPct(m.primary_return_pct, 2)}})</td></tr>
        <tr><td>Cashflow per 30 Days</td><td class="${{tone(m.cashflow_per_30d_usd)}}">${{usd(m.cashflow_per_30d_usd, 2)}}</td></tr>
        <tr><td>Average Weekly Cashflow</td><td class="${{tone(m.avg_weekly_cf_usd)}}">${{usd(m.avg_weekly_cf_usd, 2)}} (${{num(m.weekly_positive_cf_pct, 1)}}% +wk)</td></tr>
        <tr><td>MTM Return (Net Equity)</td><td>${{num(m.total_return_pct, 2)}}%</td></tr>
        <tr><td>Cashflow ÷ Max DD Ratio</td><td>${{num(m.cashflow_to_dd_ratio, 2)}}x</td></tr>
        <tr><td>Sharpe / Sortino / Calmar</td><td>${{num(m.sharpe_daily_ann, 2)}} / ${{num(m.sortino_daily_ann, 2)}} / ${{num(m.calmar_ratio, 2)}}</td></tr>
        <tr><td>Unrealized End / Worst</td><td>$${{num(m.unrealized_end_usd, 2)}} / $${{num(m.worst_unrealized_usd, 2)}}</td></tr>
      `;

      const mRiskRows = isAlpha ? `
        <tr><td>Max Drawdown (Full)</td><td class="neg">-${{num(m.max_drawdown_pct, 2)}}%</td></tr>
        ${{isGsrBox ? `<tr><td>Spread / Swap (USD)</td><td>-$${{num(m.total_spread_usd, 2)}} / $${{num(m.total_swap_usd, 2)}}</td></tr>` : ""}}
        <tr><td>Annualized Volatility</td><td>${{num(m.ann_vol_pct, 2)}}%</td></tr>
        <tr><td>Ulcer Index</td><td>${{num(m.ulcer_index_pct, 2)}}%</td></tr>
        <tr><td>Equity Smoothness (R²)</td><td>${{num(m.equity_r2, 3)}}</td></tr>
        <tr><td>PSR vs Zero</td><td>${{num(m.psr_vs_zero, 3)}}</td></tr>
        <tr><td>Beta / Correlation</td><td>${{num(m.beta, 2)}} / ${{num(m.corr, 2)}}</td></tr>
      ` : `
        <tr><td>Max MTM Drawdown</td><td class="neg">-${{num(m.max_drawdown_pct, 2)}}%</td></tr>
        <tr><td>Crash Stress Max DD</td><td>${{m.crash_dd_pct != null ? "-" + num(m.crash_dd_pct, 2) + "%" : "N/A"}}</td></tr>
        <tr><td>Liquidation Check</td><td class="${{m.would_liquidate ? 'neg' : 'pos'}}">${{m.would_liquidate ? "LIQUIDATED" : "SURVIVED"}}</td></tr>
        <tr><td>Annualized Volatility</td><td>${{num(m.ann_vol_pct, 2)}}%</td></tr>
        <tr><td>Ulcer Index</td><td>${{num(m.ulcer_index_pct, 2)}}%</td></tr>
        <tr><td>Equity Smoothness (R²)</td><td>${{num(m.equity_r2, 3)}}</td></tr>
        <tr><td>Beta / Corr vs ETH</td><td>${{num(m.beta, 2)}} / ${{num(m.corr, 2)}}</td></tr>
      `;

      const mExecRows = isAlpha ? `
        <tr><td>Total Trades (L / S)</td><td>${{m.trades}} (${{m.long_trades || 0}} / ${{m.short_trades || 0}})</td></tr>
        <tr><td>Win Rate</td><td>${{num(m.win_rate_pct, 1)}}%</td></tr>
        <tr><td>Profit Factor</td><td>${{num(m.profit_factor, 2)}}</td></tr>
        <tr><td>Avg Trade Return</td><td>${{num(m.avg_trade_pct, 3)}}%</td></tr>
        <tr><td>Avg Hold Duration</td><td>${{num(m.avg_hold_bars, 1)}} bars</td></tr>
        <tr><td>Market Exposure</td><td>${{num(m.exposure_pct, 1)}}%</td></tr>
        <tr><td>Window / Timeframe</td><td>${{esc(m.timeframe)}} · ${{num(m.days_covered, 0)}}d</td></tr>
      ` : `
        <tr><td>Closed Grid Lots</td><td>${{Number(m.trades || 0).toLocaleString()}}</td></tr>
        <tr><td>Win Rate (Closed Lots)</td><td class="pos">${{num(m.win_rate_pct, 1)}}%</td></tr>
        <tr><td>Avg Hold Time</td><td>${{num(m.avg_hold_minutes, 0)}} min</td></tr>
        <tr><td>Max Capital Utilization</td><td>${{num(m.exposure_pct, 1)}}%</td></tr>
        <tr><td>Total Turnover</td><td>$${{Number(m.turnover_usd || 0).toLocaleString()}}</td></tr>
        <tr><td>Total Fees Paid</td><td>$${{num(m.fees_paid, 2)}}</td></tr>
        <tr><td>Cumulative Funding PnL</td><td>$${{num(m.funding_pnl, 2)}}</td></tr>
      `;

      const conds = (m.conditions || []).map((c) => `<li>${{esc(c)}}</li>`).join("");
      const repBtn = m.report_href ? `<a class="btn" href="${{esc(m.report_href)}}" target="_blank" rel="noopener">เปิด Report (.md)</a>` : "";

      $("detail-view").innerHTML = `
        <div class="detail-bar">
          <div>
            <div class="btn-row" style="margin-bottom:6px;">
              <button type="button" class="btn" id="btn-back-lib">← กลับหน้าห้องสมุดโมเดล</button>
              ${{catBadge(m)}}
              <span class="badge ${{g.pass ? 'b-pass' : 'b-fail'}}">${{g.pass ? 'PASS GATE' : 'FAIL: ' + esc(g.reasons.join(', '))}}</span>
              <span class="mut mono" style="font-size:12px;">Trial #${{m.trial_number}} · ${{esc(winText)}}</span>
            </div>
            <div class="detail-title">${{esc(m.title)}}</div>
            <div class="mut mono" style="font-size:12px;">${{esc(m.model_id)}}</div>
          </div>
          <div class="btn-row">
            ${{prevM ? `<button type="button" class="btn" id="btn-prev-m">← ก่อนหน้า</button>` : ""}}
            ${{nextM ? `<button type="button" class="btn" id="btn-next-m">ถัดไป →</button>` : ""}}
            <a class="btn pri" href="${{esc(m.dashboard_href)}}">เปิด 9-Panel วันทดสอบ</a>
            <a class="btn" href="${{esc(m.top9_href)}}">ดู Top-9</a>
            ${{Compare.pickButton(m)}}
            ${{repBtn}}
          </div>
        </div>

        <section class="kpis-6">${{kpi6}}</section>
        <section class="chart-grid">${{chartsHtml}}</section>

        <section class="matrix-3">
          <div class="card"><h2 style="margin-bottom:8px;">Return &amp; Efficiency Matrix</h2><table class="kv-tbl">${{mReturnRows}}</table></div>
          <div class="card"><h2 style="margin-bottom:8px;">Risk &amp; Stability Matrix</h2><table class="kv-tbl">${{mRiskRows}}</table></div>
          <div class="card"><h2 style="margin-bottom:8px;">Execution &amp; Cost Matrix</h2><table class="kv-tbl">${{mExecRows}}</table></div>
        </section>

        <section class="detail-2">
          <div class="card" style="display:flex;flex-direction:column;gap:12px;">
            <h2>สเปกกลยุทธ์และเงื่อนไขการทำงาน (Strategy Blueprint)</h2>
            <div class="sgrid">
              <div class="sbox"><div class="ml">ระยะเข้า (Entry)</div><div class="sv">${{esc(m.entry_rule || "-")}}</div></div>
              <div class="sbox"><div class="ml">ระยะออก (Exit / TP)</div><div class="sv">${{esc(m.exit_rule || "-")}}</div></div>
              <div class="sbox sbox-full"><div class="ml">ขนาดไม้ (Order Size &amp; Cap)</div><div class="sv">${{esc(m.size_rule || "-")}}</div></div>
              <div class="sbox sbox-full"><div class="ml">วิธีคำนวณ Signal</div><div class="sv">${{esc(m.signal_formula || "-")}}</div></div>
            </div>
            ${{m.hypothesis ? `<div class="mbox"><div class="ml">สมมติฐานกลยุทธ์ (Hypothesis)</div><div class="sv" style="font-weight:500;">${{esc(m.hypothesis)}}</div></div>` : ""}}
            <div>
              <div class="ml">เงื่อนไขและพารามิเตอร์ฉบับเต็ม</div>
              <ul class="cond-list">${{conds}}</ul>
            </div>
          </div>
          <div class="card" style="display:flex;flex-direction:column;gap:10px;">
            <div style="display:flex;justify-content:space-between;align-items:center;">
              <h2>Spec JSON &amp; Reproducible CLI</h2>
              <button type="button" class="btn" id="btn-copy-cli" style="padding:5px 10px;font-size:11.5px;">คัดลอก CLI</button>
            </div>
            <pre class="code" style="max-height:360px;">${{esc(m.reuse_cmd)}}\n\n${{esc(JSON.stringify(m.spec || {{}}, null, 2))}}</pre>
          </div>
        </section>
      `;

      $("btn-back-lib").onclick = closeModelDetail;
      if (prevM && $("btn-prev-m")) $("btn-prev-m").onclick = () => openModelDetail(prevM.model_id);
      if (nextM && $("btn-next-m")) $("btn-next-m").onclick = () => openModelDetail(nextM.model_id);
      if ($("btn-copy-cli")) {{
        $("btn-copy-cli").onclick = () => {{
          try {{ navigator.clipboard.writeText(m.reuse_cmd || ""); $("btn-copy-cli").textContent = "คัดลอกแล้ว"; }} catch (_e) {{}}
        }};
      }}

      requestAnimationFrame(() => {{
        if (isAlpha) {{
          drawMultiLine($("det-c1"), [
            {{ pts: m.bench_spark, color: "#94a3b8", width: 1.5, dashed: true }},
            {{ pts: m.spark, color: col, width: 2.2 }}
          ], {{ unit: "%", windowLabel: winText }});
          drawMultiLine($("det-c2"), [
            {{ pts: m.dd_spark, color: "#ef4444", width: 1.8, fill: "rgba(239,68,68,0.16)", fillToZero: true }}
          ], {{ unit: "%", windowLabel: "Underwater Drawdown" }});
          drawCompareBars($("det-c3"), [
            {{ label: "Sharpe", val: m.sharpe_daily_ann, valText: num(m.sharpe_daily_ann, 2), color: "#22c55e" }},
            {{ label: "Sortino", val: m.sortino_daily_ann, valText: num(m.sortino_daily_ann, 2), color: "#3b82f6" }},
            {{ label: "Calmar", val: m.calmar_ratio, valText: num(m.calmar_ratio, 2), color: "#06b6d4" }},
            {{ label: "PF", val: Math.min(Number(m.profit_factor || 0), 5), valText: num(m.profit_factor, 2), color: "#eab308" }}
          ]);
          drawCompareBars($("det-c4"), [
            {{ label: "Strategy%", val: m.total_return_pct, valText: num(m.total_return_pct, 1) + "%", color: col }},
            {{ label: "Buy&Hold%", val: m.buy_hold_return_pct, valText: num(m.buy_hold_return_pct, 1) + "%", color: "#94a3b8" }},
            {{ label: "Excess%", val: m.excess_vs_buy_hold_pct, valText: num(m.excess_vs_buy_hold_pct, 1) + "%", color: m.excess_vs_buy_hold_pct >= 0 ? "#22c55e" : "#ef4444" }},
            {{ label: "Vol/yr%", val: m.ann_vol_pct, valText: num(m.ann_vol_pct, 1) + "%", color: "#a855f7" }}
          ]);
        }} else {{
          drawMultiLine($("det-c1"), [
            {{ pts: m.bench_spark, color: "#eab308", width: 1.5, dashed: true }},
            {{ pts: m.spark, color: "#3b82f6", width: 2.2 }}
          ], {{ unit: "%", windowLabel: winText }});
          drawMultiLine($("det-c2"), [
            {{ pts: m.cf_spark, color: "#22c55e", width: 2.2, fill: "rgba(34,197,94,0.16)", fillToZero: true }}
          ], {{ unit: "$", windowLabel: "Realized Cashflow (USD)" }});
          drawMultiLine($("det-c3"), [
            {{ pts: m.dd_spark, color: "#ef4444", width: 1.8, fill: "rgba(239,68,68,0.16)", fillToZero: true }}
          ], {{ unit: "%", windowLabel: "MTM Underwater Drawdown" }});
          drawMultiLine($("det-c4"), [
            {{ pts: m.inv_spark, color: "#06b6d4", width: 1.9, fill: "rgba(6,182,212,0.16)", fillToZero: true }}
          ], {{ unit: "ETH", windowLabel: "Open Inventory (ETH)" }});
        }}
      }});
    }}

    function renderDossier(m) {{
      if (!m) {{
        $("dossier").innerHTML = `<div class="mut">ไม่พบโมเดลตามเงื่อนไขที่กรอง</div>`;
        return;
      }}
      const g = evalGate(m);
      const isAlpha = m.track === "alpha";
      const col = accentColor(m);
      const isGsrBox = isAlpha && m.symbol === "GSR" && m.accounting_mode === "inventory_cap_oz" && m.net_pnl_usd != null;
      const metricsHtml = isAlpha ? (isGsrBox ? `
        <div class="mbox"><div class="ml">Net PnL (4Y)</div><div class="mv ${{tone(m.net_pnl_usd)}}">${{usd(m.net_pnl_usd, 0)}} (${{sgnPct(m.total_return_pct, 1)}})</div></div>
        <div class="mbox"><div class="ml">Full Sharpe / PnL÷DD</div><div class="mv">${{num(m.sharpe_daily_ann)}} / ${{num(m.pnl_to_dd_ratio, 2)}}x</div></div>
        <div class="mbox"><div class="ml">Max DD ($ / %)</div><div class="mv neg">-$${{num(m.max_dd_usd, 0)}} (-${{num(m.max_drawdown_pct, 1)}}%)</div></div>
        <div class="mbox"><div class="ml">Peak oz (1/100)</div><div class="mv">${{num(m.peak_oz_xau, 2)}}oz / ${{num(m.peak_oz_xag, 0)}}oz</div></div>
        <div class="mbox"><div class="ml">Full-Cash 1x / Peak Lev</div><div class="mv">$${{num(m.initial_capital || 8000, 0)}} · ${{num(m.peak_entry_leverage || 1, 2)}}x</div></div>
        <div class="mbox"><div class="ml">ความนิ่ง R² / Vol</div><div class="mv">${{num(m.equity_r2, 2)}} / ${{num(m.ann_vol_pct, 1)}}%</div></div>
      ` : `
        <div class="mbox"><div class="ml">กำไรรวม (Full)</div><div class="mv ${{m.total_return_pct >= 0 ? 'pos' : 'neg'}}">${{m.total_return_pct >= 0 ? '+' : ''}}${{num(m.total_return_pct, 1)}}%</div></div>
        <div class="mbox"><div class="ml">Full Sharpe / Sortino</div><div class="mv">${{num(m.sharpe_daily_ann)}} / ${{num(m.sortino_daily_ann)}}</div></div>
        <div class="mbox"><div class="ml">CAGR / Calmar</div><div class="mv">${{num(m.cagr_pct, 1)}}% / ${{num(m.calmar_ratio, 2)}}</div></div>
        <div class="mbox"><div class="ml">Max DD</div><div class="mv neg">-${{num(m.max_drawdown_pct, 1)}}%</div></div>
        <div class="mbox"><div class="ml">ความแกว่ง (Vol/ปี)</div><div class="mv">${{num(m.ann_vol_pct, 1)}}%</div></div>
        <div class="mbox"><div class="ml">ความนิ่ง R² / Ulcer</div><div class="mv">${{num(m.equity_r2, 2)}} / ${{num(m.ulcer_index_pct, 1)}}%</div></div>
      `) : `
        <div class="mbox"><div class="ml">Realized Cashflow</div><div class="mv ${{tone(m.cashflow_net_usd)}}">${{usd(m.cashflow_net_usd, 0)}}</div></div>
        <div class="mbox"><div class="ml">AVG Weekly CF</div><div class="mv ${{tone(m.avg_weekly_cf_usd)}}">${{usd(m.avg_weekly_cf_usd, 1)}}/wk</div></div>
        <div class="mbox"><div class="ml">MTM / CF÷DD</div><div class="mv">${{num(m.total_return_pct, 1)}}% · ${{num(m.cashflow_to_dd_ratio, 2)}}x</div></div>
        <div class="mbox"><div class="ml">Max MTM DD</div><div class="mv neg">-${{num(m.max_drawdown_pct, 1)}}%</div></div>
        <div class="mbox"><div class="ml">ความแกว่ง (Vol/ปี)</div><div class="mv">${{num(m.ann_vol_pct, 1)}}%</div></div>
        <div class="mbox"><div class="ml">ความนิ่ง R² / Ulcer</div><div class="mv">${{num(m.equity_r2, 2)}} / ${{num(m.ulcer_index_pct, 1)}}%</div></div>
      `;

      const specCards = `
        <div class="sgrid">
          <div class="sbox"><div class="ml">ระยะเข้า (Entry)</div><div class="sv">${{esc(m.entry_rule || "-")}}</div></div>
          <div class="sbox"><div class="ml">ระยะออก (Exit / TP)</div><div class="sv">${{esc(m.exit_rule || "-")}}</div></div>
          <div class="sbox sbox-full"><div class="ml">ขนาดไม้ (Order Size &amp; Cap)</div><div class="sv">${{esc(m.size_rule || "-")}}</div></div>
          <div class="sbox sbox-full"><div class="ml">วิธีคำนวณ Signal</div><div class="sv">${{esc(m.signal_formula || "-")}}</div></div>
        </div>
      `;

      $("dossier").innerHTML = `
        <div class="d-head">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
            <div>${{catBadge(m)}} <span class="badge ${{g.pass ? 'b-pass' : 'b-fail'}}">${{g.pass ? 'PASS GATE' : 'FAIL: ' + esc(g.reasons.join(', '))}}</span></div>
            <div style="display:inline-flex;align-items:center;gap:8px;">
              <span class="mut mono" style="font-size:11.5px;">Trial #${{m.trial_number}} · ${{esc(m.batch_date)}}</span>
              <button type="button" class="drawer-close" id="btn-close-dossier">✕ ปิด</button>
            </div>
          </div>
          <div class="d-title">${{esc(m.title)}}</div>
          <div class="mut mono" style="font-size:11.5px;">${{esc(m.model_id)}}</div>
          ${{(m.hedge_mode || m.size_mode || m.split_mode) ? `<div class="gsr-tags">${{m.split_mode ? `<span class="gsr-chip" style="background:var(--gold-soft);color:var(--gold)">split: ${{esc(m.split_mode)}}</span>` : ""}}${{m.hedge_mode ? `<span class="gsr-chip">hedge: ${{esc(m.hedge_mode)}}</span>` : ""}}${{m.size_mode ? `<span class="gsr-chip">size: ${{esc(m.size_mode)}}</span>` : ""}}</div>` : ""}}
        </div>
        <div class="spark-box"><canvas id="lib-spark"></canvas></div>
        <div class="btn-row">
          <button type="button" class="btn pri" id="btn-open-detail" style="flex:1;">เปิด Dashboard ละเอียดรายโมเดล →</button>
          <a class="btn" href="${{esc(m.dashboard_href)}}">9-Panel วันทดสอบ</a>
          ${{Compare.pickButton(m)}}
        </div>
        <div class="mgrid">${{metricsHtml}}</div>
        ${{specCards}}
      `;
      if ($("btn-close-dossier")) $("btn-close-dossier").onclick = closeDossierDrawer;
      $("btn-open-detail").onclick = () => openModelDetail(m.model_id);
      requestAnimationFrame(() => {{
        drawMultiLine($("lib-spark"), [
          {{ pts: m.bench_spark, color: "rgba(148,163,184,0.45)", width: 1.2, dashed: true }},
          {{ pts: m.spark, color: col, width: 2 }}
        ], {{ unit: "%" }});
      }});
    }}

    function render() {{
      const q = ST.q.trim().toLowerCase();
      const list = MODELS.filter((m) => {{
        if (ST.cat !== "ALL" && m.category !== ST.cat) return false;
        if (q) {{
          const hay = `${{m.model_id}} ${{m.title}} ${{m.family}} ${{m.symbol}} ${{m.timeframe}} ${{m.hypothesis}} ${{m.entry_rule || ""}} ${{m.exit_rule || ""}} ${{m.size_rule || ""}} ${{m.signal_formula || ""}} ${{(m.conditions || []).join(" ")}}`.toLowerCase();
          if (!hay.includes(q)) return false;
        }}
        if (ST.onlyPass && !evalGate(m).pass) return false;
        return true;
      }});

      list.sort((a, b) => {{
        if (ST.sort === "stability") {{
          if (Math.abs(b.equity_r2 - a.equity_r2) > 1e-4) return b.equity_r2 - a.equity_r2;
          return a.ann_vol_pct - b.ann_vol_pct;
        }}
        if (ST.sort === "primary") {{
          const va = a.track === "beta" ? a.cashflow_net_usd : a.primary_return_pct * 100;
          const vb = b.track === "beta" ? b.cashflow_net_usd : b.primary_return_pct * 100;
          return vb - va;
        }}
        if (ST.sort === "weekly_cf") {{
          const aBeta = a.track === "beta" ? 1 : 0;
          const bBeta = b.track === "beta" ? 1 : 0;
          if (bBeta !== aBeta) return bBeta - aBeta;
          const safeNum = (v) => (v == null || v === "" || !Number.isFinite(Number(v))) ? -Infinity : Number(v);
          const wa = safeNum(a.avg_weekly_cf_usd);
          const wb = safeNum(b.avg_weekly_cf_usd);
          if (wb !== wa && (!Number.isFinite(wa) || !Number.isFinite(wb) || Math.abs(wb - wa) > 1e-6)) {{
            return wb > wa ? 1 : -1;
          }}
          const ca = Number(a.cashflow_net_usd || 0);
          const cb = Number(b.cashflow_net_usd || 0);
          if (Math.abs(cb - ca) > 1e-6) return cb - ca;
          return Number(a.max_drawdown_pct || 0) - Number(b.max_drawdown_pct || 0);
        }}
        if (ST.sort === "dd") return a.max_drawdown_pct - b.max_drawdown_pct;
        if (ST.sort === "vol") return a.ann_vol_pct - b.ann_vol_pct;
        return String(b.batch_date).localeCompare(String(a.batch_date)) || (b.trial_number - a.trial_number);
      }});
      ST.filteredList = list;

      const passAll = list.filter((m) => evalGate(m).pass);
      const avgVol = list.length ? list.reduce((s, m) => s + Number(m.ann_vol_pct || 0), 0) / list.length : 0;
      const bestStab = list.reduce((a, m) => (!a || m.equity_r2 > a.equity_r2) ? m : a, null);
      $("kpis").innerHTML = `
        <div class="card"><div class="kl">โมเดลในห้องสมุดทั้งหมด</div><div class="kv">${{DATA.total_models.toLocaleString()}}</div><div class="ks">Alpha ${{DATA.alpha_count}} · Beta ${{DATA.beta_count}}</div></div>
        <div class="card"><div class="kl">ผ่าน Gate ปัจจุบัน</div><div class="kv pos">${{passAll.length.toLocaleString()}} / ${{list.length.toLocaleString()}}</div><div class="ks">DD ≤ ${{ST.maxDd}}% · Vol ≤ ${{ST.maxVol}}%</div></div>
        <div class="card"><div class="kl">ความแกว่งพอร์ตเฉลี่ย (Vol/ปี)</div><div class="kv">${{avgVol.toFixed(1)}}%</div><div class="ks">คำนวณจากชุดที่กรองอยู่</div></div>
        <div class="card"><div class="kl">ความนิ่งสูงสุด (Equity R²)</div><div class="kv" style="font-size:16px;">${{bestStab ? num(bestStab.equity_r2, 2) : "–"}}</div><div class="ks" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">${{bestStab ? esc(bestStab.title) : "–"}}</div></div>
      `;

      const totalPages = Math.max(1, Math.ceil(list.length / ST.pageSize));
      if (ST.page > totalPages) ST.page = totalPages;
      if (ST.page < 1) ST.page = 1;
      const startIdx = (ST.page - 1) * ST.pageSize;
      const pageItems = list.slice(startIdx, startIdx + ST.pageSize);
      const shownFrom = list.length ? (startIdx + 1) : 0;
      const shownTo = startIdx + pageItems.length;
      $("f-count").textContent = `แสดง ${{shownFrom.toLocaleString()}}–${{shownTo.toLocaleString()}} จาก ${{list.length.toLocaleString()}} โมเดล (รวม ${{MODELS.length.toLocaleString()}})`;

      document.querySelectorAll("#sort-pills .seg-btn").forEach((btn) => {{
        btn.classList.toggle("active", btn.dataset.sort === ST.sort);
      }});
      if ($("q-sort") && $("q-sort").value !== ST.sort) $("q-sort").value = ST.sort;
      document.querySelectorAll("#page-size-pills .seg-btn").forEach((btn) => {{
        btn.classList.toggle("active", Number(btn.dataset.ps) === ST.pageSize);
      }});

      if (!list.some((m) => m.model_id === ST.selectedId)) {{
        ST.selectedId = (list[0] && list[0].model_id) || "";
      }}
      let maxWcf = 1;
      list.forEach((m) => {{
        if (m.track === "beta" && Number.isFinite(Number(m.avg_weekly_cf_usd))) {{
          maxWcf = Math.max(maxWcf, Math.abs(Number(m.avg_weekly_cf_usd)));
        }}
      }});

      const tbody = $("lib-body");
      tbody.innerHTML = pageItems.map((m) => {{
        const g = evalGate(m);
        const isBeta = m.track === "beta";
        const wcfVal = Number(m.avg_weekly_cf_usd || 0);
        const wcfPct = Math.min(100, Math.max(4, Math.round((Math.abs(wcfVal) / maxWcf) * 100)));
        const isGsrBox = !isBeta && m.symbol === "GSR" && m.accounting_mode === "inventory_cap_oz" && m.net_pnl_usd != null;
        const wcfCell = isBeta
          ? `<div class="${{tone(wcfVal)}}">${{usd(wcfVal, 2)}}/wk</div>
             <div class="pbar"><div class="pbar-fill ${{wcfVal >= 0 ? 'ok' : 'err'}}" style="width:${{wcfPct}}%"></div></div>`
          : `<div style="font-weight:700;">Sh ${{num(m.sharpe_daily_ann, 2)}}</div>
             <span class="sub-line">${{isGsrBox && m.pnl_to_dd_ratio != null ? ("PnL/DD " + num(m.pnl_to_dd_ratio, 2) + "x") : ("PF " + num(m.profit_factor, 2))}}</span>`;
        const perf = isBeta
          ? `<div class="${{tone(m.cashflow_net_usd)}}">${{usd(m.cashflow_net_usd, 0)}}</div>
             <span class="sub-line">MTM ${{sgnPct(m.total_return_pct, 1)}}</span>`
          : (isGsrBox
            ? `<div class="${{tone(m.net_pnl_usd)}}">${{usd(m.net_pnl_usd, 0)}}</div>
               <span class="sub-line">${{sgnPct(m.total_return_pct, 1)}} · 4Y</span>`
            : `<div class="${{m.total_return_pct >= 0 ? 'pos' : 'neg'}}">${{m.total_return_pct >= 0 ? '+' : ''}}${{num(m.total_return_pct, 1)}}%</div>
               <span class="sub-line">CAGR ${{num(m.cagr_pct, 1)}}%</span>`);
        const ddVal = Math.max(0, Number(m.max_drawdown_pct || 0));
        const ddPct = Math.min(100, Math.round((ddVal / Math.max(20, ST.maxDd)) * 100));
        const gsrSub = (m.hedge_mode || m.size_mode || m.split_mode)
          ? `<div class="gsr-tags">${{m.split_mode && m.split_mode !== "single_1x" ? `<span class="gsr-chip" style="background:var(--gold-soft);color:var(--gold)">${{esc(m.split_mode)}}</span>` : ""}}${{m.hedge_mode ? `<span class="gsr-chip">${{esc(m.hedge_mode)}}</span>` : ""}}${{m.size_mode ? `<span class="gsr-chip">${{esc(m.size_mode)}}</span>` : ""}}</div>`
          : `<span class="sub-line" title="${{esc(m.model_id)}}">${{esc(m.model_id)}}</span>`;
        return `<tr data-id="${{esc(m.model_id)}}" class="${{m.model_id === ST.selectedId ? 'sel' : ''}}">
          <td class="cmp-col">${{Compare.checkbox(m)}}</td>
          <td class="l">${{catBadge(m)}}<span class="sub-line">${{esc(m.batch_date || "-")}}</span></td>
          <td class="l"><span class="lib-name" title="${{esc(m.title)}}"><b>${{esc(m.title)}}</b></span>${{gsrSub}}</td>
          <td class="mono">${{wcfCell}}</td>
          <td class="mono">${{perf}}</td>
          <td class="mono"><div class="neg">-${{num(ddVal, 1)}}%</div><div class="pbar"><div class="pbar-fill err" style="width:${{ddPct}}%"></div></div></td>
          <td class="mono"><div><b>${{num(m.equity_r2, 2)}}</b></div><span class="sub-line">Vol ${{num(m.ann_vol_pct, 1)}}%</span></td>
          <td class="c"><span class="badge ${{g.pass ? 'b-pass' : 'b-fail'}}">${{g.pass ? 'PASS' : 'FAIL'}}</span></td>
          <td><span class="act-cell"><button type="button" class="open-mini" data-dossier="${{esc(m.model_id)}}">สเปก</button><button type="button" class="open-mini pri" data-open="${{esc(m.model_id)}}">เต็มจอ</button></span></td>
        </tr>`;
      }}).join("") || `<tr><td colspan="9" class="l mut" style="padding:18px;">ไม่พบโมเดลที่ตรงกับตัวกรอง</td></tr>`;

      const pager = $("lib-pager");
      if (pager) {{
        pager.innerHTML = `
          <span class="mut mono">หน้า ${{ST.page.toLocaleString()}} / ${{totalPages.toLocaleString()}} · แสดงครั้งละ ${{ST.pageSize}} โมเดล (คลิกแถวเพื่อเปิดลิ้นชักดูกราฟย่อ &amp; สเปก)</span>
          <div class="grp">
            <button type="button" class="pg-btn" id="pg-prev" ${{ST.page <= 1 ? "disabled" : ""}}>◀ ก่อนหน้า</button>
            <button type="button" class="pg-btn" id="pg-next" ${{ST.page >= totalPages ? "disabled" : ""}}>ถัดไป ▶</button>
          </div>
        `;
        const prevBtn = $("pg-prev"), nextBtn = $("pg-next");
        if (prevBtn) prevBtn.onclick = () => {{ if (ST.page > 1) {{ ST.page -= 1; render(); }} }};
        if (nextBtn) nextBtn.onclick = () => {{ if (ST.page < totalPages) {{ ST.page += 1; render(); }} }};
      }}

      tbody.querySelectorAll("tr[data-id]").forEach((tr) => {{
        tr.onclick = (ev) => {{
          if (ev.target.closest("button[data-open], button[data-dossier], .cmp-col")) return;
          const mid = tr.dataset.id;
          ST.selectedId = mid;
          tbody.querySelectorAll("tr").forEach((r) => r.classList.toggle("sel", r.dataset.id === ST.selectedId));
          openDossierDrawer(mid);
        }};
        tr.ondblclick = (ev) => {{ if (!ev.target.closest(".cmp-col")) openModelDetail(tr.dataset.id); }};
      }});
      tbody.querySelectorAll("button[data-dossier]").forEach((btn) => {{
        btn.onclick = () => {{
          const mid = btn.getAttribute("data-dossier");
          ST.selectedId = mid;
          tbody.querySelectorAll("tr").forEach((r) => r.classList.toggle("sel", r.dataset.id === ST.selectedId));
          openDossierDrawer(mid);
        }};
      }});
      tbody.querySelectorAll("button[data-open]").forEach((btn) => {{
        btn.onclick = () => openModelDetail(btn.getAttribute("data-open"));
      }});
      const curSel = list.find((x) => x.model_id === ST.selectedId) || list[0] || null;
      if ($("dossier-backdrop") && $("dossier-backdrop").classList.contains("open")) {{
        renderDossier(curSel);
      }}
      Compare.refreshTheme();
    }}

    function syncFromHash() {{
      const h = (window.location.hash || "").replace(/^#/, "");
      const params = new URLSearchParams(h);
      if (params.has("compare")) {{
        ST.detailId = "";
        Compare.enter(params);
        return;
      }}
      Compare.leave();
      const mid = params.get("model");
      const cat = params.get("cat");
      if (cat && ["ALL", "ALPHA_XAUUSD", "ALPHA_ETHUSDT", "ALPHA_NASDAQ", "ALPHA_GSR", "BETA_ETH_GRID"].includes(cat)) {{
        ST.cat = cat;
        document.querySelectorAll("#cat-pills .pill").forEach((x) => x.classList.toggle("on", x.dataset.cat === cat));
      }}
      if (mid && MODELS.some((m) => m.model_id === mid)) {{
        ST.detailId = mid;
        ST.selectedId = mid;
        renderDetailView();
      }} else {{
        ST.detailId = "";
        $("detail-view").classList.add("hidden");
        $("catalog-view").classList.remove("hidden");
        render();
      }}
    }}

    document.querySelectorAll("#cat-pills .pill").forEach((b) => {{
      b.onclick = () => {{
        ST.cat = b.dataset.cat;
        ST.page = 1;
        if (ST.cat === "BETA_ETH_GRID" && ST.sort === "stability") {{
          ST.sort = "weekly_cf";
        }}
        document.querySelectorAll("#cat-pills .pill").forEach((x) => x.classList.toggle("on", x === b));
        render();
      }};
    }});
    document.querySelectorAll("#sort-pills .seg-btn").forEach((b) => {{
      b.onclick = () => {{
        ST.sort = b.dataset.sort;
        ST.page = 1;
        render();
      }};
    }});
    document.querySelectorAll("#page-size-pills .seg-btn").forEach((b) => {{
      b.onclick = () => {{
        ST.pageSize = Number(b.dataset.ps) || 30;
        ST.page = 1;
        render();
      }};
    }});
    if ($("dossier-backdrop")) {{
      $("dossier-backdrop").addEventListener("click", (ev) => {{
        if (ev.target === $("dossier-backdrop")) closeDossierDrawer();
      }});
    }}
    document.addEventListener("keydown", (ev) => {{
      if (ev.key === "Escape") closeDossierDrawer();
    }});
    $("nav-lib").addEventListener("click", (ev) => {{
      ev.preventDefault();
      closeDossierDrawer();
      if (ST.detailId || Compare.active()) window.location.hash = "library";
      else window.scrollTo(0, 0);
    }});
    $("q-search").addEventListener("input", (e) => {{ ST.q = e.target.value; ST.page = 1; render(); }});
    $("q-sort").addEventListener("change", (e) => {{ ST.sort = e.target.value; ST.page = 1; render(); }});
    $("f-dd").addEventListener("input", (e) => {{ ST.maxDd = Number(e.target.value); $("f-dd-v").textContent = ST.maxDd + "%"; ST.page = 1; render(); }});
    $("f-vol").addEventListener("input", (e) => {{ ST.maxVol = Number(e.target.value); $("f-vol-v").textContent = ST.maxVol >= 100 ? "ไม่จำกัด" : (ST.maxVol + "%"); ST.page = 1; render(); }});
    $("f-r2").addEventListener("input", (e) => {{ ST.minR2 = Number(e.target.value); $("f-r2-v").textContent = ST.minR2.toFixed(2); ST.page = 1; render(); }});
    $("f-pass").addEventListener("change", (e) => {{ ST.onlyPass = e.target.checked; ST.page = 1; render(); }});
    $("f-reset").onclick = () => {{
      ST.cat = "ALL"; ST.q = ""; ST.sort = "stability"; ST.maxDd = 50; ST.maxVol = 60; ST.minR2 = 0; ST.onlyPass = false; ST.page = 1;
      $("q-search").value = ""; $("q-sort").value = "stability";
      $("f-dd").value = "50"; $("f-dd-v").textContent = "50%";
      $("f-vol").value = "60"; $("f-vol-v").textContent = "60%";
      $("f-r2").value = "0"; $("f-r2-v").textContent = "0.00";
      $("f-pass").checked = false;
      document.querySelectorAll("#cat-pills .pill").forEach((x) => x.classList.toggle("on", x.dataset.cat === "ALL"));
      render();
    }};
    $("theme-toggle").addEventListener("click", () => {{
      document.body.classList.toggle("light");
      Compare.refreshTheme();
      try {{ localStorage.setItem("wt_lab_theme", document.body.classList.contains("light") ? "light" : "dark"); }} catch (_e) {{}}
    }});
    try {{ if (localStorage.getItem("wt_lab_theme") === "light") document.body.classList.add("light"); }} catch (_e) {{}}
    window.addEventListener("hashchange", syncFromHash);
    window.addEventListener("resize", () => {{
      if (Compare.active()) {{ Compare.resize(); }}
      else if (ST.detailId) {{ renderDetailView(); }}
      else {{
        const cur = MODELS.find((x) => x.model_id === ST.selectedId);
        if (cur) renderDossier(cur);
      }}
    }});
    syncFromHash();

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
      window.addEventListener("hashchange", function () {{ setTimeout(() => postH(true), 120); }});
      if (typeof ResizeObserver !== "undefined") {{
        const ro = new ResizeObserver(() => postH(false));
        ro.observe(document.body);
        const main = document.querySelector(".wrap");
        if (main && main !== document.body) ro.observe(main);
      }}
      if (typeof MutationObserver !== "undefined") {{
        new MutationObserver(() => requestAnimationFrame(() => postH(false))).observe(document.body, {{
          childList: true,
          subtree: true,
          attributes: true,
          attributeFilter: ["class", "style"],
        }});
      }}
      setTimeout(() => postH(true), 120);
      setTimeout(() => postH(true), 500);
    }})();
  </script>
</body>
</html>
"""

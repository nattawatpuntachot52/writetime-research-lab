# Alpha_mining — Alpha Mining Daily Summary (2026-12-24)

- **Generated (UTC):** `2026-12-24T01:39:27Z`
- **Models Tested Today:** `10` (`GSR`: 10) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `9420`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=9420` trials = `0.952244`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (1.0x gross exposure, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-24 — 10 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_9369_gsr_1h_gsr_zscore_reversion_ols_72_2_0_0_25_hw72_ls` | GSR | 1h | long_short | -10.0% | -5.1% | 19.0% | -0.64 | -0.95 | 0.39 | +1.2% | 159 | 50.3% | 0.80 | -2.1% |
| `alpha_9374_gsr_4h_gsr_ou_halflife_vp_60_1_8_0_2_2_0_35_0_hw60_ls` | GSR | 4h | long_short | +9.4% | +2.3% | 12.5% | 0.41 | 0.16 | 0.94 | +7.2% | 105 | 53.3% | 1.25 | +15.1% |
| `alpha_9375_gsr_4h_gsr_ou_halflife_ols_60_1_8_0_2_2_0_35_0_hw60_l` | GSR | 4h | long_short | +14.2% | +3.4% | 13.2% | 0.57 | 0.25 | 1.25 | +10.2% | 105 | 50.5% | 1.39 | +15.1% |
| `alpha_9395_gsr_1h_gsr_zscore_reversion_vp_96_1_8_0_0_hw96_lo` | GSR | 1h | long_only | +1.2% | +0.6% | 12.1% | 0.13 | -0.27 | 1.87 | +4.1% | 66 | 60.6% | 1.07 | -2.1% |
| `alpha_9396_gsr_1h_gsr_zscore_reversion_ols_96_1_8_0_0_hw96_lo` | GSR | 1h | long_only | +7.2% | +3.5% | 8.4% | 0.61 | 0.41 | 1.45 | +3.5% | 66 | 57.6% | 1.34 | -2.1% |
| `alpha_9404_gsr_1h_damped_oscillator_reversion_vp_36_14_1_0_1_5_1` | GSR | 1h | long_short | -20.8% | -11.0% | 28.3% | -1.53 | -2.25 | 1.02 | +3.1% | 469 | 56.5% | 0.71 | -2.1% |
| `alpha_9405_gsr_30m_session_gated_reversal_vp_7_20_10_25_0_75_0_5` | GSR | 30m | long_short | -10.3% | -5.3% | 16.2% | -1.20 | -1.79 | 1.07 | +1.7% | 292 | 48.3% | 0.72 | -2.2% |
| `alpha_9406_gsr_30m_session_gated_reversal_ols_7_20_10_25_0_75_0` | GSR | 30m | long_short | -8.6% | -4.4% | 15.7% | -1.00 | -1.64 | 1.41 | +2.4% | 292 | 47.3% | 0.76 | -2.2% |
| `alpha_9415_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0_5` | GSR | 30m | long_short | -12.5% | -6.5% | 18.3% | -1.51 | -2.17 | 0.64 | +1.2% | 384 | 43.8% | 0.70 | -2.2% |
| `alpha_9420_gsr_30m_daily_anchored_vwap_ols_0_7_21_1_7_0_2_6_18_m` | GSR | 30m | short_only | -6.5% | -3.3% | 12.1% | -0.58 | -0.76 | 0.14 | +0.2% | 409 | 48.2% | 0.86 | -2.2% |

## 2. Cumulative Top-9 Ranking Board (OOS Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | OOS Sharpe | OOS Ret | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_4824_nasdaq_15m_gp_ema20_min2_min2_fundz_9_0_3_ls` | NASDAQ | 15m | 4.26 | +9.6% | 26.1% | 218 | 0.00 | `2026-12-15` |
| **#2** | `alpha_5187_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 30m | 4.02 | +9.1% | 20.8% | 195 | 0.00 | `2026-12-16` |
| **#3** | `alpha_5595_nasdaq_30m_liquidity_sweep_reversal_60_0_28_10_so` | NASDAQ | 30m | 4.01 | +9.2% | 21.2% | 163 | 0.00 | `2026-12-17` |
| **#4** | `alpha_3083_nasdaq_4h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 4h | 3.92 | +11.8% | 13.5% | 40 | 0.00 | `2026-12-12` |
| **#5** | `alpha_8463_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 30m | 3.89 | +9.4% | 9.0% | 73 | 0.00 | `2026-12-22` |
| **#6** | `alpha_9105_nasdaq_1h_gp_ema20_min2_sub_fundz_9_v_0_35_so` | NASDAQ | 1h | 3.81 | +16.8% | 19.3% | 45 | 0.00 | `2026-12-23` |
| **#7** | `alpha_4317_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | 3.55 | +7.7% | 12.9% | 94 | 0.00 | `2026-12-14` |
| **#8** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |
| **#9** | `alpha_4520_nasdaq_1h_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 1h | 3.46 | +12.0% | 18.4% | 107 | 0.00 | `2026-12-14` |

# Alpha_mining — Alpha Mining Daily Summary (2026-12-26)

- **Generated (UTC):** `2026-12-26T00:37:11Z`
- **Models Tested Today:** `26` (`ETHUSDT`: 9, `NASDAQ`: 7, `XAUUSD`: 10) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `10058`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=10058` trials = `0.952174`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (1.0x gross exposure, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-26 — 26 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_9853_xauusd_4h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | XAUUSD | 4h | long_only | +27.2% | +4.9% | 24.8% | 0.46 | 0.40 | 0.59 | +13.0% | 91 | 41.8% | 1.45 | +99.0% |
| `alpha_9860_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | XAUUSD | 5m | long_short | -7.0% | -4.8% | 10.8% | -1.08 | -1.53 | 0.18 | +0.3% | 242 | 51.2% | 0.79 | +8.3% |
| `alpha_9862_xauusd_15m_asia_range_breakout_0_7_20_1_2_so_eod20` | XAUUSD | 15m | short_only | -4.4% | -1.8% | 21.8% | -0.23 | -1.98 | 2.60 | +17.4% | 333 | 40.5% | 0.94 | +54.1% |
| `alpha_9866_xauusd_30m_gp_ema20_min2_ema20_wick_4_0_3_ls_eod22` | XAUUSD | 30m | long_short | -28.2% | -10.4% | 32.9% | -0.66 | -1.63 | 0.25 | +2.8% | 988 | 36.8% | 0.89 | +78.1% |
| `alpha_9871_xauusd_15m_comp_kalman_eff_vwap_volum_dip_in_lo` | XAUUSD | 15m | long_only | +0.6% | +0.2% | 5.4% | 0.09 | 0.04 | 0.38 | +0.5% | 72 | 54.2% | 1.05 | +54.1% |
| `alpha_9874_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_short | +6.0% | +2.4% | 6.1% | 0.47 | 0.20 | 1.06 | +4.3% | 313 | 48.2% | 1.12 | +54.1% |
| `alpha_9886_xauusd_5m_asia_range_breakout_0_7_20_1_8_so_eod20` | XAUUSD | 5m | short_only | +8.2% | +5.5% | 10.5% | 0.56 | 0.24 | 1.33 | +6.0% | 252 | 42.1% | 1.14 | +8.3% |
| `alpha_9891_xauusd_1h_kalman_efficiency_trend_18_5_0_4_3_30_ls` | XAUUSD | 1h | long_short | -17.2% | -4.6% | 35.9% | -0.16 | -0.69 | 0.50 | +12.2% | 458 | 34.5% | 0.94 | +100.6% |
| `alpha_9897_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -2.1% | -0.4% | 16.5% | -0.07 | -0.17 | 0.07 | +0.3% | 93 | 48.4% | 0.96 | +99.0% |
| `alpha_9898_xauusd_15m_asia_range_breakout_0_7_20_1_2_ls_eod20` | XAUUSD | 15m | long_short | -15.9% | -6.8% | 27.1% | -0.67 | -1.63 | 1.19 | +9.7% | 615 | 42.0% | 0.88 | +54.1% |
| `alpha_9902_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | +12.1% | +3.9% | 24.0% | 0.29 | 0.29 | 0.29 | +3.3% | 219 | 45.7% | 1.10 | -30.5% |
| `alpha_9904_ethusdt_15m_kalman_efficiency_trend_28_3_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -29.2% | -13.1% | 49.2% | -0.18 | -0.37 | 0.32 | +4.1% | 523 | 30.2% | 0.96 | -48.3% |
| `alpha_9925_ethusdt_15m_asia_range_breakout_0_7_20_1_8_so_eod20` | ETHUSDT | 15m | short_only | -7.3% | -3.0% | 24.1% | -0.04 | -0.14 | 0.28 | +2.4% | 198 | 39.9% | 0.99 | -48.3% |
| `alpha_9932_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -27.1% | -12.1% | 45.9% | -0.20 | -0.47 | 0.46 | +7.7% | 396 | 29.6% | 0.95 | -48.3% |
| `alpha_9937_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5` | ETHUSDT | 5m | short_only | -15.2% | -10.6% | 19.5% | -1.26 | -1.78 | 0.30 | +0.8% | 321 | 49.5% | 0.77 | -39.8% |
| `alpha_9949_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_s` | ETHUSDT | 5m | short_only | +1.0% | +0.7% | 21.1% | 0.15 | 0.07 | 0.41 | +2.9% | 355 | 35.5% | 1.03 | -39.8% |
| `alpha_9951_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | long_only | -34.3% | -15.7% | 42.8% | -0.99 | -1.40 | 0.24 | +1.7% | 273 | 46.1% | 0.77 | -48.3% |
| `alpha_9961_ethusdt_5m_session_gated_reversal_7_13_14_28_0_72_0_5` | ETHUSDT | 5m | short_only | -6.6% | -4.5% | 13.9% | -0.57 | -1.24 | 2.02 | +4.6% | 315 | 44.8% | 0.88 | -39.8% |
| `alpha_9977_ethusdt_15m_asia_range_breakout_0_7_20_1_8_ls_eod20` | ETHUSDT | 15m | long_short | +41.2% | +15.1% | 21.8% | 0.69 | 0.84 | 0.31 | +3.5% | 337 | 43.3% | 1.20 | -48.3% |
| `alpha_9990_nasdaq_5m_asymmetric_semivariance_60_0_32_momentum_so` | NASDAQ | 5m | short_only | -38.2% | -48.8% | 41.5% | -4.27 | -7.95 | 0.70 | +2.6% | 411 | 23.4% | 0.52 | +15.6% |
| `alpha_9995_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 15m | long_short | -5.9% | -8.1% | 8.9% | -2.52 | -4.08 | 1.20 | +0.8% | 131 | 36.6% | 0.62 | +15.7% |
| `alpha_9997_nasdaq_5m_asia_range_breakout_0_7_20_1_8_lo_eod20` | NASDAQ | 5m | long_only | -3.3% | -4.5% | 16.5% | -0.27 | -0.64 | 0.41 | +1.2% | 173 | 38.7% | 0.95 | +15.6% |
| `alpha_10007_nasdaq_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | NASDAQ | 15m | long_short | -19.1% | -25.5% | 23.6% | -1.66 | -3.25 | 0.61 | +2.4% | 244 | 38.5% | 0.78 | +15.7% |
| `alpha_10017_nasdaq_30m_gp_ema20_min2_mul_volr_12_4_0_45_so_eod21` | NASDAQ | 30m | short_only | -2.3% | -3.2% | 11.0% | -0.17 | -1.24 | 1.16 | +4.5% | 121 | 36.4% | 0.96 | +15.5% |
| `alpha_10019_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_5` | NASDAQ | 15m | long_short | -4.8% | -6.6% | 8.0% | -1.92 | -3.18 | 0.79 | +0.6% | 127 | 45.7% | 0.68 | +15.7% |
| `alpha_10046_nasdaq_1h_gp_ema20_min2_add_ret_8_vsu_0_3_ls` | NASDAQ | 1h | long_short | -3.5% | -4.9% | 11.1% | -0.18 | -0.69 | 0.70 | +2.8% | 85 | 35.3% | 0.93 | +15.5% |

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

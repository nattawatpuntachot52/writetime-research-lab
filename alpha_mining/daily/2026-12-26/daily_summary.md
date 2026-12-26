# Alpha_mining — Alpha Mining Daily Summary (2026-12-26)

- **Generated (UTC):** `2026-12-26T20:06:54Z`
- **Models Tested Today:** `156` (`ETHUSDT`: 22, `GSR`: 48, `NASDAQ`: 36, `XAUUSD`: 50) | **Rounds:** `[1, 2, 3, 4, 5]` | **Cumulative Trials (`N_trials`):** `11169`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=11169` trials = `0.952638`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (1.0x gross exposure, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-26 — 156 โมเดล)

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
| `alpha_10070_gsr_1h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 1h | short_only | -16.3% | -8.5% | 24.2% | -1.29 | -1.83 | 0.53 | +1.5% | 169 | 53.9% | 0.63 | -2.1% |
| `alpha_10073_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | long_short | -9.0% | -4.6% | 16.4% | -1.00 | -1.65 | 1.29 | +2.5% | 306 | 46.4% | 0.76 | -2.2% |
| `alpha_10076_gsr_4h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 4h | long_only | +5.5% | +1.4% | 7.1% | 0.31 | -0.15 | 1.58 | +8.0% | 124 | 57.3% | 1.18 | +15.1% |
| `alpha_10080_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | short_only | -12.2% | -3.2% | 17.2% | -0.63 | -1.05 | 0.39 | +2.1% | 66 | 40.9% | 0.63 | +15.1% |
| `alpha_10081_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0` | GSR | 30m | long_only | -14.1% | -7.3% | 15.8% | -2.53 | -3.53 | 1.09 | +1.3% | 162 | 41.4% | 0.42 | -2.2% |
| `alpha_10088_gsr_1d_donchian_breakout_vp_20_8_hw60_ls` | GSR | 1d | long_short | -2.7% | -0.5% | 23.3% | -0.01 | -0.97 | 0.78 | +19.8% | 53 | 32.1% | 0.98 | +21.0% |
| `alpha_10098_gsr_30m_gp_ema20_min2_neg_volr_8_32_0_5_dn_so` | GSR | 30m | short_only | -1.0% | -0.5% | 6.9% | -0.12 | -0.31 | 0.89 | +1.0% | 34 | 41.2% | 0.88 | -2.2% |
| `alpha_10103_gsr_30m_daily_anchored_vwap_ols_0_7_21_2_1_0_2_6_18` | GSR | 30m | long_only | -15.3% | -7.9% | 16.9% | -1.97 | -2.53 | 0.02 | +0.0% | 303 | 48.2% | 0.58 | -2.2% |
| `alpha_10104_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +18.2% | +4.3% | 5.4% | 0.89 | 0.60 | 1.52 | +9.7% | 71 | 54.9% | 2.03 | +15.1% |
| `alpha_10114_gsr_1d_donchian_breakout_vp_35_14_hw60_ls` | GSR | 1d | long_short | +0.9% | +0.2% | 20.5% | 0.06 | -0.79 | 0.76 | +19.2% | 33 | 39.4% | 1.07 | +21.0% |
| `alpha_10116_xauusd_4h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | XAUUSD | 4h | long_only | +21.1% | +3.9% | 24.3% | 0.34 | 0.32 | 0.41 | +9.3% | 115 | 40.9% | 1.26 | +99.0% |
| `alpha_10117_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_only | +3.3% | +1.3% | 4.2% | 0.38 | 0.21 | 0.78 | +2.0% | 178 | 46.1% | 1.13 | +54.1% |
| `alpha_10124_xauusd_1h_kalman_efficiency_trend_18_5_0_55_3_30_ls` | XAUUSD | 1h | long_short | -19.2% | -5.2% | 35.2% | -0.23 | -0.52 | 0.15 | +1.0% | 386 | 36.0% | 0.91 | +100.7% |
| `alpha_10129_xauusd_30m_gp_ema20_min2_eff_16_sub_re_0_45_so_eod21` | XAUUSD | 30m | short_only | -10.8% | -3.7% | 19.8% | -0.28 | -0.99 | 0.69 | +8.7% | 672 | 40.2% | 0.94 | +78.1% |
| `alpha_10137_xauusd_15m_comp_daily_anch_prev_day_h_agree_so_eod21` | XAUUSD | 15m | short_only | -4.3% | -1.8% | 4.9% | -0.71 | -0.97 | 0.20 | +0.2% | 147 | 40.1% | 0.76 | +54.1% |
| `alpha_10140_xauusd_1d_vwap_volume_dislocation_20_1_6_1_25_absorp` | XAUUSD | 1d | short_only | +6.1% | +1.0% | 7.6% | 0.19 | 0.04 | 0.42 | +5.8% | 39 | 43.6% | 1.24 | +87.0% |
| `alpha_10141_xauusd_30m_gp_ema20_min2_ret_16_tanh_r_0_3_ls_eod22` | XAUUSD | 30m | long_short | -10.3% | -3.5% | 25.8% | -0.13 | -0.81 | 0.78 | +14.9% | 1,219 | 37.7% | 0.98 | +78.1% |
| `alpha_10144_xauusd_30m_kalman_efficiency_trend_12_8_0_4_3_30_so` | XAUUSD | 30m | short_only | -26.8% | -9.8% | 38.6% | -0.73 | -2.29 | 1.14 | +19.0% | 467 | 27.6% | 0.82 | +78.1% |
| `alpha_10145_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 5m | long_only | -3.1% | -2.1% | 6.0% | -0.55 | -1.03 | 0.99 | +1.3% | 59 | 40.7% | 0.77 | +8.4% |
| `alpha_10149_xauusd_5m_asia_range_breakout_0_6_18_0_0_so_eod18` | XAUUSD | 5m | short_only | +16.7% | +11.0% | 10.5% | 0.87 | 0.40 | 2.30 | +11.3% | 273 | 44.7% | 1.23 | +8.4% |
| `alpha_10190_ethusdt_15m_asia_range_breakout_0_6_18_0_8_lo_eod18` | ETHUSDT | 15m | long_only | +7.2% | +2.9% | 5.9% | 0.48 | 0.51 | 0.67 | +5.0% | 53 | 37.7% | 1.57 | -48.3% |
| `alpha_10198_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_retest_1_l` | ETHUSDT | 5m | long_short | +23.4% | +15.3% | 19.9% | 0.64 | 0.70 | 0.48 | +4.2% | 413 | 33.2% | 1.12 | -39.8% |
| `alpha_10201_ethusdt_1h_gp_ema20_min2_mul_volr_8_32_0_35_so` | ETHUSDT | 1h | short_only | +11.1% | +2.7% | 39.7% | 0.26 | 0.04 | 0.70 | +28.0% | 229 | 40.6% | 1.10 | +27.4% |
| `alpha_10240_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | NASDAQ | 5m | long_short | -20.1% | -26.8% | 26.7% | -2.29 | -4.59 | 0.42 | +1.3% | 250 | 27.6% | 0.71 | +15.6% |
| `alpha_10246_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0` | NASDAQ | 15m | long_short | -6.9% | -9.5% | 9.8% | -2.86 | -4.26 | 0.74 | +0.5% | 133 | 33.8% | 0.55 | +15.7% |
| `alpha_10248_nasdaq_5m_asia_range_breakout_0_6_18_0_0_lo_eod18` | NASDAQ | 5m | long_only | -1.8% | -2.6% | 14.0% | -0.14 | -1.20 | 1.97 | +6.1% | 178 | 42.7% | 0.97 | +15.6% |
| `alpha_10249_nasdaq_1h_gp_ema20_min2_sub_ret_16_fu_0_3_ls` | NASDAQ | 1h | long_short | +0.6% | +0.8% | 10.6% | 0.13 | -1.50 | 2.41 | +11.8% | 72 | 40.3% | 1.03 | +15.5% |
| `alpha_10257_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | NASDAQ | 1h | short_only | -6.6% | -9.0% | 7.9% | -1.81 | -2.30 | 0.07 | +0.0% | 39 | 33.3% | 0.47 | +15.5% |
| `alpha_10270_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_5` | NASDAQ | 15m | long_only | -0.4% | -0.6% | 3.9% | -0.20 | -1.08 | 1.75 | +1.0% | 57 | 43.9% | 0.94 | +15.7% |
| `alpha_10277_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | NASDAQ | 1h | short_only | -5.8% | -7.9% | 8.9% | -1.34 | -2.39 | 2.26 | +2.1% | 36 | 38.9% | 0.59 | +15.5% |
| `alpha_10278_nasdaq_5m_intraday_orb_7_0_30_19_0_0_0_0_breakout_1` | NASDAQ | 5m | long_only | -17.7% | -23.7% | 26.6% | -2.38 | -6.28 | 2.13 | +7.1% | 233 | 22.8% | 0.69 | +15.6% |
| `alpha_10285_nasdaq_15m_gp_ema20_add_max2_ret_32_vo_0_3_ls` | NASDAQ | 15m | long_short | -9.3% | -12.7% | 19.3% | -1.32 | -2.74 | 2.09 | +4.3% | 244 | 36.1% | 0.81 | +15.7% |
| `alpha_10286_nasdaq_30m_gp_sub_ema20_wick_4_min2_gt_0_45_so_eod21` | NASDAQ | 30m | short_only | -4.5% | -6.2% | 6.6% | -1.89 | -3.64 | 1.51 | +1.2% | 36 | 25.0% | 0.46 | +15.5% |
| `alpha_10290_gsr_1h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 1h | long_short | -12.1% | -6.2% | 16.9% | -0.93 | -1.25 | 0.06 | +0.1% | 317 | 46.7% | 0.82 | -2.1% |
| `alpha_10301_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0` | GSR | 30m | long_only | -13.8% | -7.1% | 15.3% | -2.58 | -3.45 | 0.06 | +0.1% | 198 | 43.4% | 0.45 | -2.2% |
| `alpha_10314_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | +3.7% | +0.9% | 13.5% | 0.17 | -0.37 | 1.36 | +12.0% | 137 | 48.2% | 1.09 | +15.1% |
| `alpha_10317_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | long_only | -12.9% | -6.7% | 14.6% | -2.42 | -3.43 | 0.93 | +1.1% | 162 | 43.2% | 0.45 | -2.2% |
| `alpha_10320_gsr_4h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 4h | long_short | -4.7% | -1.2% | 15.3% | -0.14 | -0.70 | 1.27 | +10.3% | 252 | 53.2% | 0.94 | +15.1% |
| `alpha_10335_gsr_30m_session_gated_reversal_dn_7_20_8_24_0_76_0_5` | GSR | 30m | long_only | -17.2% | -9.0% | 19.9% | -2.11 | -2.95 | 1.36 | +2.0% | 198 | 48.0% | 0.52 | -2.2% |
| `alpha_10347_gsr_30m_session_gated_reversal_dn_7_20_12_28_0_72_0` | GSR | 30m | long_only | -17.8% | -9.3% | 20.3% | -2.36 | -3.35 | 1.79 | +2.4% | 162 | 40.1% | 0.45 | -2.2% |
| `alpha_10352_gsr_1h_damped_oscillator_reversion_dn_24_14_1_0_1_5` | GSR | 1h | long_only | -32.4% | -17.8% | 34.4% | -2.35 | -3.03 | 0.64 | +1.4% | 267 | 53.6% | 0.45 | -2.1% |
| `alpha_10360_gsr_4h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | short_only | -15.3% | -4.1% | 21.0% | -0.64 | -1.09 | 0.38 | +2.6% | 68 | 42.6% | 0.58 | +15.1% |
| `alpha_10366_gsr_4h_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 4h | long_only | -1.7% | -0.4% | 9.7% | -0.07 | -0.60 | 1.40 | +7.3% | 124 | 58.1% | 0.96 | +15.1% |
| `alpha_10368_xauusd_4h_kalman_efficiency_trend_18_8_0_4_3_30_lo` | XAUUSD | 4h | long_only | +24.4% | +4.5% | 23.3% | 0.39 | 0.39 | 0.44 | +10.1% | 105 | 37.1% | 1.34 | +99.0% |
| `alpha_10373_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_only | +7.5% | +3.0% | 4.4% | 0.87 | 0.98 | 0.67 | +2.0% | 94 | 57.5% | 1.45 | +54.1% |
| `alpha_10374_xauusd_4h_comp_hurst_vari_impulse_ef_agree_so` | XAUUSD | 4h | short_only | -5.9% | -1.2% | 11.7% | -0.26 | -0.76 | 0.35 | +2.9% | 129 | 35.7% | 0.85 | +99.0% |
| `alpha_10377_xauusd_15m_asia_range_breakout_0_7_20_1_8_ls_eod20` | XAUUSD | 15m | long_short | -2.5% | -1.0% | 18.1% | -0.03 | -0.65 | 1.20 | +11.4% | 731 | 43.8% | 0.99 | +54.1% |
| `alpha_10381_xauusd_30m_gp_ema20_min2_ret_32_sub_re_0_35_so_eod20` | XAUUSD | 30m | short_only | -2.5% | -0.8% | 21.2% | -0.00 | -1.30 | 1.25 | +23.0% | 530 | 37.9% | 1.00 | +78.1% |
| `alpha_10389_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 15m | short_only | +2.6% | +1.1% | 10.5% | 0.24 | -0.42 | 1.81 | +6.6% | 344 | 50.3% | 1.06 | +54.1% |
| `alpha_10395_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_short | +20.0% | +7.7% | 5.3% | 1.21 | 1.50 | 0.60 | +2.8% | 168 | 56.0% | 1.53 | +54.1% |
| `alpha_10396_xauusd_30m_kalman_efficiency_trend_18_3_0_4_3_30_ls` | XAUUSD | 30m | long_short | +9.6% | +3.1% | 26.0% | 0.26 | 0.15 | 0.49 | +7.3% | 571 | 36.1% | 1.07 | +78.1% |
| `alpha_10401_xauusd_5m_asia_range_breakout_0_7_20_1_2_ls_eod20` | XAUUSD | 5m | long_short | -3.5% | -2.4% | 13.7% | -0.16 | -0.93 | 1.62 | +8.3% | 357 | 43.1% | 0.97 | +8.4% |
| `alpha_10407_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 5m | short_only | +25.0% | +16.3% | 9.9% | 1.26 | 0.83 | 2.34 | +13.0% | 150 | 52.0% | 1.42 | +8.4% |
| `alpha_10414_ethusdt_15m_prev_day_hl_intraday_0_22_sweep_fade_10` | ETHUSDT | 15m | long_only | -30.4% | -13.7% | 39.9% | -0.83 | -1.28 | 0.52 | +4.6% | 331 | 48.3% | 0.81 | -47.4% |
| `alpha_10426_ethusdt_5m_asia_range_breakout_0_6_18_0_8_ls_eod18` | ETHUSDT | 5m | long_short | +0.3% | +0.2% | 6.8% | 0.07 | -0.04 | 0.15 | +0.5% | 58 | 31.0% | 1.04 | -38.7% |
| `alpha_10436_ethusdt_15m_asia_range_breakout_0_6_18_1_2_lo_eod18` | ETHUSDT | 15m | long_only | -4.4% | -1.8% | 18.6% | -0.15 | -0.40 | 0.12 | +0.5% | 113 | 40.7% | 0.93 | -47.4% |
| `alpha_10472_ethusdt_5m_comp_daily_anch_prev_day_h_agree_lo_eod21` | ETHUSDT | 5m | long_only | -4.0% | -2.7% | 6.5% | -0.67 | -1.01 | 0.54 | +0.6% | 43 | 34.9% | 0.72 | -38.7% |
| `alpha_10484_ethusdt_5m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 5m | long_only | +8.4% | +5.6% | 3.6% | 0.70 | 0.56 | 1.08 | +6.8% | 44 | 47.7% | 1.83 | -38.7% |
| `alpha_10510_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0` | NASDAQ | 15m | long_short | -5.2% | -7.1% | 8.0% | -2.10 | -3.48 | 1.15 | +0.8% | 125 | 41.6% | 0.63 | +15.6% |
| `alpha_10512_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 5m | long_only | +10.0% | +14.1% | 7.9% | 1.12 | 1.64 | 0.29 | +0.7% | 90 | 46.7% | 1.33 | +15.5% |
| `alpha_10525_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | short_only | -3.2% | -4.4% | 7.7% | -0.53 | -1.79 | 1.50 | +3.1% | 102 | 44.1% | 0.88 | +15.4% |
| `alpha_10547_nasdaq_1h_gp_ema20_min2_min2_ret_8_vo_0_3_ls` | NASDAQ | 1h | long_short | -13.2% | -17.8% | 15.4% | -0.88 | -1.82 | 0.39 | +1.5% | 74 | 37.8% | 0.73 | +15.4% |
| `alpha_10577_gsr_1h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48` | GSR | 1h | long_only | -5.8% | -2.9% | 9.1% | -0.64 | -1.19 | 1.25 | +2.4% | 155 | 51.0% | 0.83 | -2.1% |
| `alpha_10583_gsr_1h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 1h | long_short | -18.9% | -9.9% | 27.5% | -1.35 | -1.96 | 0.76 | +2.3% | 564 | 52.0% | 0.76 | -2.1% |
| `alpha_10593_gsr_30m_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 30m | long_only | -28.5% | -15.4% | 29.8% | -2.91 | -3.72 | 0.05 | +0.1% | 589 | 50.8% | 0.53 | -2.2% |
| `alpha_10601_gsr_4h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 4h | short_only | -9.7% | -2.5% | 16.1% | -0.46 | -0.82 | 0.37 | +2.1% | 128 | 49.2% | 0.73 | +15.1% |
| `alpha_10611_gsr_4h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_120_hw` | GSR | 4h | short_only | -11.3% | -3.0% | 17.8% | -0.54 | -0.93 | 0.43 | +2.4% | 46 | 54.4% | 0.61 | +15.1% |
| `alpha_10612_gsr_30m_daily_anchored_vwap_ols_0_7_21_2_1_0_2_6_18` | GSR | 30m | long_short | -19.0% | -10.0% | 24.8% | -1.57 | -2.10 | 0.39 | +0.9% | 596 | 49.8% | 0.72 | -2.2% |
| `alpha_10616_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0` | GSR | 30m | short_only | +1.6% | +0.8% | 5.7% | 0.25 | 0.27 | 0.17 | +0.2% | 144 | 48.6% | 1.11 | -2.2% |
| `alpha_10619_gsr_30m_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 30m | long_only | -23.5% | -12.5% | 25.2% | -2.44 | -3.20 | 0.42 | +0.8% | 517 | 52.4% | 0.59 | -2.2% |
| `alpha_10623_gsr_4h_gsr_ou_halflife_dn_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +0.1% | +0.0% | 20.5% | 0.04 | -0.60 | 1.19 | +11.3% | 71 | 60.6% | 1.02 | +15.1% |
| `alpha_10628_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0` | GSR | 30m | short_only | +1.4% | +0.7% | 6.5% | 0.24 | 0.07 | 0.85 | +1.2% | 186 | 44.1% | 1.09 | -2.2% |
| `alpha_10630_xauusd_4h_kalman_efficiency_trend_18_8_0_55_3_30_lo` | XAUUSD | 4h | long_only | +29.2% | +5.3% | 25.3% | 0.46 | 0.44 | 0.54 | +12.5% | 97 | 36.1% | 1.44 | +99.0% |
| `alpha_10640_xauusd_30m_asymmetric_semivariance_24_0_42_momentum` | XAUUSD | 30m | short_only | -38.6% | -14.9% | 46.0% | -1.07 | -2.55 | 0.61 | +9.9% | 650 | 31.2% | 0.75 | +78.1% |
| `alpha_10645_xauusd_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | XAUUSD | 15m | long_short | +16.1% | +6.2% | 19.5% | 0.51 | -0.26 | 2.40 | +25.5% | 785 | 45.9% | 1.09 | +54.1% |
| `alpha_10648_xauusd_4h_vwap_volume_dislocation_48_2_3_1_7_thrust` | XAUUSD | 4h | short_only | -0.4% | -0.1% | 7.6% | -0.01 | -0.23 | 0.33 | +2.2% | 47 | 44.7% | 0.99 | +99.0% |
| `alpha_10649_xauusd_30m_gp_ema20_min2_sub_ret_32_wi_0_45_so_eod21` | XAUUSD | 30m | short_only | -0.1% | -0.0% | 9.1% | 0.03 | -0.42 | 0.31 | +2.7% | 219 | 42.5% | 1.01 | +78.1% |
| `alpha_10653_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 5m | long_only | -4.9% | -3.3% | 16.3% | -0.23 | -0.42 | 0.35 | +1.3% | 179 | 51.4% | 0.94 | +8.4% |
| `alpha_10655_xauusd_15m_comp_intraday_c_prev_day_h_agree_so_eod21` | XAUUSD | 15m | short_only | -11.4% | -4.8% | 14.2% | -1.74 | -2.53 | 0.88 | +1.3% | 222 | 34.2% | 0.58 | +54.1% |
| `alpha_10659_xauusd_30m_gp_ema20_min2_max2_ret_8_wi_0_35_so_eod20` | XAUUSD | 30m | short_only | -24.6% | -9.0% | 31.5% | -0.73 | -1.60 | 0.12 | +0.5% | 608 | 35.9% | 0.85 | +78.1% |
| `alpha_10664_xauusd_30m_comp_hurst_vari_vwap_volum_filter_lo` | XAUUSD | 30m | long_only | -0.1% | -0.0% | 8.0% | 0.01 | -0.25 | 0.38 | +1.8% | 294 | 38.1% | 1.00 | +78.1% |
| `alpha_10667_xauusd_15m_gp_ema20_min2_sub_ret_8_wic_0_35_so_eod20` | XAUUSD | 15m | short_only | -20.4% | -8.8% | 31.5% | -0.57 | -1.01 | 0.36 | +3.2% | 770 | 29.1% | 0.90 | +54.1% |
| `alpha_10676_ethusdt_30m_comp_daily_anch_intraday_s_filter_so_eod` | ETHUSDT | 30m | short_only | +37.0% | +11.0% | 20.1% | 0.58 | 0.76 | 0.15 | +0.9% | 575 | 35.5% | 1.13 | -29.2% |
| `alpha_10680_ethusdt_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | ETHUSDT | 15m | long_short | +67.5% | +23.3% | 31.9% | 0.72 | 0.89 | 0.20 | +0.8% | 824 | 46.1% | 1.12 | -47.4% |
| `alpha_10740_ethusdt_15m_asia_range_breakout_0_6_18_0_8_ls_eod18` | ETHUSDT | 15m | long_short | +3.8% | +1.5% | 8.9% | 0.26 | 0.21 | 0.38 | +2.8% | 66 | 39.4% | 1.21 | -47.4% |
| `alpha_10751_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | short_only | -11.1% | -15.0% | 13.2% | -1.67 | -2.80 | 0.29 | +0.6% | 90 | 33.3% | 0.67 | +15.4% |
| `alpha_10761_nasdaq_1h_gp_ema20_min2_eff_8_sub_vol_0_3_ls` | NASDAQ | 1h | long_short | -3.8% | -5.2% | 11.3% | -0.26 | -1.00 | 0.80 | +3.2% | 78 | 41.0% | 0.92 | +15.4% |
| `alpha_10764_nasdaq_15m_asia_range_breakout_0_6_18_1_8_ls_eod18` | NASDAQ | 15m | long_short | -19.3% | -25.7% | 23.9% | -1.70 | -3.10 | 0.31 | +0.9% | 238 | 38.2% | 0.77 | +15.6% |
| `alpha_10792_nasdaq_30m_gp_ema20_min2_min2_ret_4_wi_0_3_ls_eod22` | NASDAQ | 30m | long_short | -32.3% | -41.7% | 33.7% | -2.40 | -4.69 | 0.26 | +0.7% | 334 | 26.9% | 0.71 | +15.4% |
| `alpha_10796_nasdaq_5m_intraday_orb_7_0_30_19_0_15_1_5_breakout_1` | NASDAQ | 5m | long_only | -15.7% | -21.0% | 24.5% | -2.06 | -5.45 | 2.00 | +6.7% | 229 | 24.0% | 0.73 | +15.5% |
| `alpha_10801_nasdaq_1h_gp_ema20_min2_add_fundz_42_0_3_ls` | NASDAQ | 1h | long_short | -14.8% | -19.9% | 17.4% | -1.62 | -3.51 | 0.47 | +1.6% | 60 | 40.0% | 0.62 | +15.4% |
| `alpha_10834_gsr_15m_gp_ema20_min2_ret_4_sub_ret_0_3_dn_lo_eod22` | GSR | 15m | long_only | -10.8% | -5.5% | 13.9% | -1.91 | -3.62 | 1.17 | +2.4% | 91 | 23.1% | 0.41 | -2.4% |
| `alpha_10835_gsr_4h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40` | GSR | 4h | long_only | +5.5% | +1.3% | 12.4% | 0.26 | -0.34 | 1.71 | +12.1% | 72 | 66.7% | 1.23 | +15.1% |
| `alpha_10843_gsr_4h_damped_oscillator_reversion_ols_36_14_1_0_1_8` | GSR | 4h | long_only | +8.3% | +2.0% | 8.7% | 0.41 | -0.15 | 1.72 | +11.0% | 117 | 61.5% | 1.28 | +15.1% |
| `alpha_10855_gsr_4h_gsr_ou_halflife_dn_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | -8.6% | -2.2% | 30.1% | -0.19 | -0.62 | 0.47 | +5.6% | 137 | 56.2% | 0.91 | +15.1% |
| `alpha_10862_gsr_15m_gp_ema20_min2_sub_wick_4_re_0_35_ols_ls_eod2` | GSR | 15m | long_short | -11.4% | -5.9% | 25.0% | -0.88 | -1.93 | 2.77 | +8.2% | 495 | 47.7% | 0.84 | -2.4% |
| `alpha_10864_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | short_only | +4.5% | +2.2% | 4.1% | 0.64 | 0.58 | 0.92 | +1.3% | 144 | 50.0% | 1.33 | -2.2% |
| `alpha_10871_gsr_4h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_120_h` | GSR | 4h | short_only | -10.3% | -2.7% | 18.2% | -0.46 | -0.96 | 0.76 | +4.8% | 46 | 45.6% | 0.67 | +15.1% |
| `alpha_10876_gsr_30m_daily_anchored_vwap_dn_0_7_21_2_1_0_2_6_18_m` | GSR | 30m | long_only | -23.2% | -12.4% | 24.6% | -2.52 | -3.45 | 0.46 | +1.0% | 303 | 51.5% | 0.53 | -2.2% |
| `alpha_10885_gsr_4h_gsr_ratio_trend_dn_8_32_16_0_18_0_0_hw32_lo` | GSR | 4h | long_only | -7.5% | -1.9% | 18.6% | -0.17 | -0.62 | 0.62 | +7.5% | 82 | 32.9% | 0.86 | +15.1% |
| `alpha_10887_gsr_4h_gsr_ou_halflife_ols_48_1_9_0_2_2_0_45_0_hw48` | GSR | 4h | long_short | -3.6% | -0.9% | 14.7% | -0.11 | -0.31 | 0.34 | +2.3% | 119 | 47.9% | 0.93 | +15.1% |
| `alpha_10889_xauusd_4h_kalman_efficiency_trend_28_3_0_25_3_30_lo` | XAUUSD | 4h | long_only | +36.4% | +6.4% | 14.8% | 0.58 | 0.23 | 1.13 | +27.9% | 81 | 40.7% | 1.65 | +99.0% |
| `alpha_10894_xauusd_15m_asia_range_breakout_0_6_18_0_0_lo_eod18` | XAUUSD | 15m | long_only | -9.1% | -3.8% | 15.7% | -0.36 | -0.73 | 0.61 | +3.8% | 481 | 46.6% | 0.93 | +54.1% |
| `alpha_10896_xauusd_30m_gp_ema20_min2_sub_ret_32_wi_0_35_so_eod20` | XAUUSD | 30m | short_only | +0.8% | +0.3% | 13.3% | 0.08 | -0.49 | 0.61 | +9.4% | 410 | 38.5% | 1.02 | +78.1% |
| `alpha_10900_xauusd_15m_prev_day_hl_intraday_13_21_sweep_fade_10` | XAUUSD | 15m | short_only | +1.5% | +0.6% | 8.3% | 0.19 | 0.06 | 0.47 | +1.2% | 216 | 50.0% | 1.06 | +54.1% |
| `alpha_10906_xauusd_5m_session_gated_reversal_13_20_8_22_0_78_0_5` | XAUUSD | 5m | long_only | -15.3% | -10.6% | 18.7% | -1.71 | -2.50 | 0.63 | +1.4% | 531 | 43.5% | 0.70 | +8.4% |
| `alpha_10911_xauusd_30m_kalman_efficiency_trend_18_5_0_25_3_30_ls` | XAUUSD | 30m | long_short | -14.4% | -5.0% | 33.2% | -0.14 | -0.55 | 0.59 | +11.2% | 818 | 32.9% | 0.97 | +78.1% |
| `alpha_10926_xauusd_30m_gp_ema20_min2_gt10_wick_4_w_0_35_so_eod20` | XAUUSD | 30m | short_only | -16.6% | -5.8% | 17.9% | -1.98 | -2.39 | 1.00 | +0.1% | 139 | 36.7% | 0.43 | +78.1% |
| `alpha_10927_xauusd_30m_asymmetric_semivariance_36_0_32_momentum` | XAUUSD | 30m | short_only | -36.0% | -13.8% | 45.6% | -0.91 | -2.62 | 0.83 | +15.5% | 526 | 30.2% | 0.77 | +78.1% |
| `alpha_10928_xauusd_15m_asia_range_breakout_0_6_18_0_8_ls_eod18` | XAUUSD | 15m | long_short | -4.4% | -1.8% | 27.2% | -0.18 | -1.26 | 2.34 | +15.0% | 475 | 41.5% | 0.96 | +54.1% |
| `alpha_10929_xauusd_1h_kalman_efficiency_trend_28_3_0_25_3_30_ls` | XAUUSD | 1h | long_short | -5.1% | -1.3% | 30.3% | 0.01 | -0.32 | 0.48 | +10.3% | 362 | 35.9% | 1.00 | +100.7% |
| `alpha_10936_ethusdt_30m_comp_kalman_eff_prev_day_h_agree_ls_eod2` | ETHUSDT | 30m | long_short | -6.7% | -2.3% | 13.3% | -0.41 | -0.78 | 0.54 | +2.4% | 64 | 40.6% | 0.77 | -29.2% |
| `alpha_10994_ethusdt_15m_session_gated_reversal_7_13_14_28_0_72_0` | ETHUSDT | 15m | short_only | +6.8% | +2.7% | 10.4% | 0.45 | 0.34 | 0.71 | +3.2% | 176 | 57.4% | 1.16 | -47.4% |
| `alpha_11012_nasdaq_15m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 15m | short_only | +4.3% | +6.0% | 8.7% | 0.52 | -0.65 | 1.78 | +7.3% | 78 | 41.0% | 1.16 | +15.6% |
| `alpha_11021_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | long_only | -9.9% | -13.5% | 13.4% | -2.54 | -4.56 | 1.36 | +1.8% | 109 | 31.2% | 0.56 | +15.4% |
| `alpha_11026_nasdaq_15m_asia_range_breakout_0_7_17_0_0_ls_eod17` | NASDAQ | 15m | long_short | -24.1% | -31.7% | 29.4% | -2.30 | -3.98 | 0.16 | +0.2% | 232 | 38.4% | 0.69 | +15.6% |
| `alpha_11045_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | long_only | -7.3% | -9.9% | 12.6% | -1.23 | -2.84 | 0.98 | +2.2% | 99 | 30.3% | 0.74 | +15.4% |
| `alpha_11052_nasdaq_5m_asia_range_breakout_0_6_18_0_0_ls_eod18` | NASDAQ | 5m | long_short | -18.9% | -25.1% | 23.0% | -1.59 | -2.88 | 0.13 | +0.1% | 249 | 39.4% | 0.79 | +15.5% |
| `alpha_11058_nasdaq_5m_intraday_orb_7_0_30_19_0_0_1_0_breakout_1` | NASDAQ | 5m | long_only | -18.0% | -24.0% | 26.6% | -2.42 | -6.28 | 2.02 | +6.8% | 234 | 22.6% | 0.68 | +15.5% |
| `alpha_11059_nasdaq_1h_gp_ema20_min2_fundz_21_neg_0_3_ls` | NASDAQ | 1h | long_short | -17.3% | -23.2% | 25.3% | -1.26 | -2.87 | 1.65 | +7.8% | 54 | 29.6% | 0.62 | +15.4% |
| `alpha_11060_nasdaq_15m_prev_day_hl_intraday_7_21_breakout_16_2_s` | NASDAQ | 15m | short_only | -9.4% | -12.8% | 14.0% | -1.46 | -3.16 | 0.90 | +2.2% | 111 | 36.9% | 0.74 | +15.6% |
| `alpha_11069_nasdaq_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -9.2% | -12.5% | 11.7% | -2.99 | -4.70 | 0.81 | +0.8% | 66 | 28.8% | 0.45 | +15.4% |
| `alpha_11091_gsr_4h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +13.6% | +3.2% | 7.2% | 0.71 | 0.30 | 1.53 | +9.8% | 71 | 60.6% | 1.65 | +15.1% |
| `alpha_11103_gsr_1h_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 1h | long_only | -20.8% | -11.0% | 23.3% | -2.24 | -3.05 | 0.83 | +1.6% | 267 | 47.9% | 0.51 | -2.1% |
| `alpha_11111_gsr_4h_damped_oscillator_reversion_ols_36_14_1_0_1_8` | GSR | 4h | short_only | -3.2% | -0.8% | 11.8% | -0.13 | -0.57 | 0.77 | +5.1% | 118 | 50.0% | 0.91 | +15.1% |
| `alpha_11120_gsr_30m_gsr_ou_halflife_vp_60_2_1_0_2_2_0_45_0_24_hw` | GSR | 30m | short_only | -10.1% | -5.2% | 12.1% | -1.47 | -2.04 | 0.02 | +0.0% | 269 | 42.4% | 0.70 | -2.2% |
| `alpha_11139_gsr_1h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 1h | long_short | -23.5% | -12.5% | 28.7% | -1.76 | -2.46 | 0.78 | +2.2% | 473 | 55.0% | 0.67 | -2.1% |
| `alpha_11154_gsr_30m_gsr_ou_halflife_ols_60_2_1_0_2_2_0_45_0_24_h` | GSR | 30m | short_only | -6.8% | -3.5% | 10.7% | -0.99 | -1.53 | 0.47 | +0.9% | 269 | 45.0% | 0.79 | -2.2% |
| `alpha_11168_gsr_15m_gsr_zscore_reversion_dn_36_1_8_0_2_16_12_20` | GSR | 15m | long_only | -26.5% | -14.3% | 28.0% | -3.01 | -4.00 | 0.57 | +1.1% | 325 | 47.1% | 0.47 | -2.4% |
| `alpha_11169_gsr_1h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 1h | long_only | -17.9% | -9.4% | 22.1% | -1.86 | -2.83 | 2.34 | +4.1% | 237 | 49.0% | 0.54 | -2.1% |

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

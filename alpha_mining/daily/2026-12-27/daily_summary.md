# Alpha_mining — Alpha Mining Daily Summary (2026-12-27)

- **Generated (UTC):** `2026-12-27T11:45:48Z`
- **Models Tested Today:** `88` (`ETHUSDT`: 18, `GSR`: 19, `NASDAQ`: 21, `XAUUSD`: 30) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `10599`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=10599` trials = `0.952573`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (1.0x gross exposure, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-27 — 88 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_9853_xauusd_4h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | XAUUSD | 4h | long_only | +29.1% | +5.3% | 24.8% | 0.49 | 0.44 | 0.59 | +13.0% | 90 | 42.2% | 1.49 | +98.9% |
| `alpha_9860_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | XAUUSD | 5m | long_short | -7.0% | -4.8% | 10.8% | -1.08 | -1.53 | 0.17 | +0.3% | 242 | 51.2% | 0.79 | +8.1% |
| `alpha_9862_xauusd_15m_asia_range_breakout_0_7_20_1_2_so_eod20` | XAUUSD | 15m | short_only | -4.2% | -1.7% | 21.7% | -0.22 | -1.96 | 2.60 | +17.4% | 332 | 40.7% | 0.95 | +54.3% |
| `alpha_9866_xauusd_30m_gp_ema20_min2_ema20_wick_4_0_3_ls_eod22` | XAUUSD | 30m | long_short | -28.2% | -10.4% | 32.6% | -0.66 | -1.74 | 0.40 | +6.0% | 987 | 36.8% | 0.88 | +78.1% |
| `alpha_9871_xauusd_15m_comp_kalman_eff_vwap_volum_dip_in_lo` | XAUUSD | 15m | long_only | +0.6% | +0.2% | 5.4% | 0.09 | 0.04 | 0.38 | +0.5% | 72 | 54.2% | 1.05 | +54.3% |
| `alpha_9874_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_short | +6.0% | +2.4% | 6.1% | 0.47 | 0.20 | 1.07 | +4.3% | 313 | 48.2% | 1.12 | +54.3% |
| `alpha_9886_xauusd_5m_asia_range_breakout_0_7_20_1_8_so_eod20` | XAUUSD | 5m | short_only | +8.2% | +5.5% | 10.5% | 0.56 | 0.32 | 1.15 | +5.1% | 252 | 42.1% | 1.14 | +8.1% |
| `alpha_9891_xauusd_1h_kalman_efficiency_trend_18_5_0_4_3_30_ls` | XAUUSD | 1h | long_short | -16.7% | -4.5% | 35.9% | -0.15 | -0.62 | 0.43 | +9.7% | 457 | 34.6% | 0.94 | +99.4% |
| `alpha_9897_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -2.1% | -0.4% | 16.5% | -0.07 | -0.17 | 0.06 | +0.3% | 93 | 48.4% | 0.96 | +98.9% |
| `alpha_9898_xauusd_15m_asia_range_breakout_0_7_20_1_2_ls_eod20` | XAUUSD | 15m | long_short | -15.7% | -6.7% | 27.1% | -0.66 | -1.62 | 1.19 | +9.7% | 615 | 42.1% | 0.88 | +54.3% |
| `alpha_9902_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | +12.1% | +3.9% | 24.0% | 0.29 | 0.36 | 0.12 | +0.5% | 219 | 45.7% | 1.10 | -31.6% |
| `alpha_9904_ethusdt_15m_kalman_efficiency_trend_28_3_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -28.8% | -12.9% | 49.2% | -0.17 | -0.35 | 0.30 | +3.4% | 523 | 30.2% | 0.96 | -48.1% |
| `alpha_9925_ethusdt_15m_asia_range_breakout_0_7_20_1_8_so_eod20` | ETHUSDT | 15m | short_only | -7.3% | -3.0% | 24.1% | -0.04 | -0.14 | 0.28 | +2.4% | 198 | 39.9% | 0.99 | -48.1% |
| `alpha_9932_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -27.5% | -12.3% | 45.9% | -0.21 | -0.48 | 0.46 | +7.5% | 397 | 29.5% | 0.94 | -48.1% |
| `alpha_9949_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_s` | ETHUSDT | 5m | short_only | -0.3% | -0.2% | 21.1% | 0.12 | 0.02 | 0.41 | +2.9% | 354 | 35.3% | 1.02 | -36.7% |
| `alpha_9951_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | long_only | -33.9% | -15.5% | 42.8% | -0.98 | -1.37 | 0.20 | +1.3% | 273 | 46.1% | 0.78 | -48.1% |
| `alpha_9961_ethusdt_5m_session_gated_reversal_7_13_14_28_0_72_0_5` | ETHUSDT | 5m | short_only | -6.7% | -4.6% | 13.9% | -0.58 | -1.24 | 1.96 | +4.4% | 317 | 44.5% | 0.88 | -36.7% |
| `alpha_9977_ethusdt_15m_asia_range_breakout_0_7_20_1_8_ls_eod20` | ETHUSDT | 15m | long_short | +40.1% | +14.7% | 21.8% | 0.67 | 0.84 | 0.27 | +2.7% | 338 | 43.2% | 1.19 | -48.1% |
| `alpha_9990_nasdaq_5m_asymmetric_semivariance_60_0_32_momentum_so` | NASDAQ | 5m | short_only | -38.5% | -48.9% | 41.5% | -4.30 | -7.95 | 0.60 | +2.2% | 413 | 23.2% | 0.52 | +15.5% |
| `alpha_9995_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 15m | long_short | -5.9% | -8.1% | 8.9% | -2.52 | -4.08 | 1.17 | +0.8% | 132 | 36.4% | 0.62 | +15.6% |
| `alpha_9997_nasdaq_5m_asia_range_breakout_0_7_20_1_8_lo_eod20` | NASDAQ | 5m | long_only | -3.6% | -5.0% | 16.5% | -0.30 | -0.64 | 0.30 | +0.8% | 174 | 38.5% | 0.94 | +15.5% |
| `alpha_10007_nasdaq_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | NASDAQ | 15m | long_short | -19.1% | -25.4% | 23.6% | -1.66 | -3.25 | 0.60 | +2.4% | 245 | 38.4% | 0.78 | +15.6% |
| `alpha_10017_nasdaq_30m_gp_ema20_min2_mul_volr_12_4_0_45_so_eod21` | NASDAQ | 30m | short_only | -2.4% | -3.3% | 11.0% | -0.18 | -1.24 | 1.14 | +4.4% | 122 | 36.1% | 0.95 | +15.4% |
| `alpha_10019_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_5` | NASDAQ | 15m | long_short | -4.8% | -6.5% | 8.0% | -1.92 | -3.18 | 0.77 | +0.6% | 128 | 45.3% | 0.68 | +15.6% |
| `alpha_10046_nasdaq_1h_gp_ema20_min2_add_ret_8_vsu_0_3_ls` | NASDAQ | 1h | long_short | -3.7% | -5.0% | 11.3% | -0.19 | -0.69 | 0.67 | +2.7% | 86 | 34.9% | 0.93 | +15.4% |
| `alpha_10068_gsr_1h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40` | GSR | 1h | long_only | -17.2% | -9.0% | 21.5% | -1.61 | -2.40 | 1.72 | +3.4% | 159 | 54.1% | 0.56 | -2.1% |
| `alpha_10070_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | short_only | -12.2% | -3.2% | 17.2% | -0.63 | -1.05 | 0.39 | +2.1% | 66 | 40.9% | 0.63 | +15.1% |
| `alpha_10073_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | long_short | -9.0% | -4.6% | 16.4% | -1.00 | -1.65 | 1.29 | +2.5% | 306 | 46.4% | 0.76 | -2.2% |
| `alpha_10084_gsr_1d_donchian_breakout_vp_20_8_hw60_ls` | GSR | 1d | long_short | -2.7% | -0.5% | 23.3% | -0.01 | -0.97 | 0.78 | +19.8% | 53 | 32.1% | 0.98 | +21.0% |
| `alpha_10085_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0` | GSR | 30m | long_only | -14.1% | -7.3% | 15.8% | -2.53 | -3.53 | 1.09 | +1.3% | 162 | 41.4% | 0.42 | -2.2% |
| `alpha_10090_gsr_4h_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 4h | long_short | -12.7% | -3.3% | 19.7% | -0.47 | -1.04 | 0.98 | +7.5% | 252 | 55.2% | 0.81 | +15.1% |
| `alpha_10104_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +18.2% | +4.3% | 5.4% | 0.89 | 0.60 | 1.52 | +9.7% | 71 | 54.9% | 2.03 | +15.1% |
| `alpha_10114_gsr_1d_donchian_breakout_vp_35_14_hw60_ls` | GSR | 1d | long_short | +0.9% | +0.2% | 20.5% | 0.06 | -0.79 | 0.76 | +19.2% | 33 | 39.4% | 1.07 | +21.0% |
| `alpha_10119_gsr_30m_gsr_ou_halflife_vp_60_2_1_0_2_2_0_45_0_24_hw` | GSR | 30m | short_only | -10.1% | -5.2% | 12.1% | -1.47 | -2.04 | 0.02 | +0.0% | 269 | 42.4% | 0.70 | -2.2% |
| `alpha_10130_xauusd_4h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | XAUUSD | 4h | long_only | +20.9% | +3.9% | 24.3% | 0.34 | 0.31 | 0.41 | +9.3% | 115 | 40.9% | 1.26 | +99.0% |
| `alpha_10131_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_only | +3.3% | +1.3% | 4.2% | 0.38 | 0.21 | 0.79 | +2.0% | 178 | 46.1% | 1.13 | +54.4% |
| `alpha_10138_xauusd_1h_kalman_efficiency_trend_18_5_0_55_3_30_ls` | XAUUSD | 1h | long_short | -18.8% | -5.1% | 35.2% | -0.23 | -0.50 | 0.15 | +1.0% | 385 | 36.1% | 0.92 | +99.5% |
| `alpha_10147_xauusd_15m_comp_daily_anch_prev_day_h_agree_so_eod21` | XAUUSD | 15m | short_only | -4.3% | -1.8% | 4.9% | -0.71 | -0.97 | 0.20 | +0.2% | 147 | 40.1% | 0.76 | +54.4% |
| `alpha_10154_xauusd_1d_vwap_volume_dislocation_20_1_6_1_25_absorp` | XAUUSD | 1d | short_only | +6.1% | +1.0% | 7.6% | 0.19 | 0.04 | 0.42 | +5.8% | 39 | 43.6% | 1.24 | +88.6% |
| `alpha_10156_xauusd_30m_kalman_efficiency_trend_18_3_0_4_3_30_ls` | XAUUSD | 30m | long_short | +9.9% | +3.2% | 26.0% | 0.27 | 0.30 | 0.18 | +1.5% | 572 | 36.0% | 1.07 | +78.2% |
| `alpha_10159_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 5m | long_only | -3.1% | -2.1% | 6.0% | -0.55 | -1.03 | 0.99 | +1.3% | 59 | 40.7% | 0.77 | +8.2% |
| `alpha_10162_xauusd_15m_gp_ema20_min2_add_volr_6_24_0_35_so` | XAUUSD | 15m | short_only | -7.8% | -3.2% | 8.8% | -1.26 | -1.60 | 0.36 | +0.3% | 64 | 37.5% | 0.50 | +54.4% |
| `alpha_10163_xauusd_5m_asia_range_breakout_0_7_20_1_2_ls_eod20` | XAUUSD | 5m | long_short | -3.4% | -2.3% | 13.7% | -0.15 | -1.01 | 1.85 | +9.5% | 357 | 43.1% | 0.97 | +8.2% |
| `alpha_10164_xauusd_30m_asymmetric_semivariance_36_0_32_momentum` | XAUUSD | 30m | long_short | -2.0% | -0.7% | 38.6% | 0.06 | -0.22 | 0.61 | +10.3% | 1,100 | 32.9% | 1.01 | +78.2% |
| `alpha_10167_ethusdt_15m_prev_day_hl_intraday_0_22_sweep_fade_10` | ETHUSDT | 15m | long_only | -30.4% | -13.7% | 39.9% | -0.83 | -1.28 | 0.52 | +4.6% | 331 | 48.3% | 0.81 | -48.1% |
| `alpha_10197_ethusdt_5m_prev_day_hl_intraday_13_21_sweep_fade_10` | ETHUSDT | 5m | short_only | +7.7% | +5.2% | 8.5% | 0.76 | 0.97 | 0.07 | +0.1% | 144 | 51.4% | 1.25 | -36.7% |
| `alpha_10207_ethusdt_5m_asia_range_breakout_0_6_18_0_8_ls_eod18` | ETHUSDT | 5m | long_short | +0.3% | +0.2% | 6.8% | 0.07 | -0.04 | 0.15 | +0.5% | 58 | 31.0% | 1.04 | -36.7% |
| `alpha_10241_ethusdt_15m_asia_range_breakout_0_6_18_0_8_lo_eod18` | ETHUSDT | 15m | long_only | +7.2% | +2.9% | 5.9% | 0.48 | 0.51 | 0.67 | +5.0% | 53 | 37.7% | 1.57 | -48.1% |
| `alpha_10245_nasdaq_30m_gp_ema20_min2_sub_volr_6_24_0_35_so_eod20` | NASDAQ | 30m | short_only | -27.4% | -35.8% | 29.2% | -1.95 | -3.60 | 0.19 | +0.3% | 291 | 38.8% | 0.75 | +15.4% |
| `alpha_10255_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | NASDAQ | 5m | long_short | -20.4% | -27.0% | 26.7% | -2.33 | -4.59 | 0.32 | +0.9% | 251 | 27.5% | 0.71 | +15.5% |
| `alpha_10261_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0` | NASDAQ | 15m | long_short | -6.9% | -9.5% | 9.8% | -2.86 | -4.26 | 0.71 | +0.5% | 134 | 33.6% | 0.55 | +15.6% |
| `alpha_10263_nasdaq_5m_asia_range_breakout_0_6_18_0_0_lo_eod18` | NASDAQ | 5m | long_only | -2.3% | -3.1% | 14.0% | -0.18 | -1.20 | 1.81 | +5.6% | 179 | 42.5% | 0.97 | +15.5% |
| `alpha_10264_nasdaq_1h_gp_ema20_add_mul_volr_6_24_0_3_ls` | NASDAQ | 1h | long_short | +1.7% | +2.3% | 9.6% | 0.23 | 0.31 | 0.12 | +0.1% | 76 | 38.2% | 1.07 | +15.4% |
| `alpha_10272_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | NASDAQ | 1h | short_only | -6.6% | -9.0% | 7.9% | -1.81 | -2.30 | 0.06 | +0.0% | 39 | 33.3% | 0.47 | +15.4% |
| `alpha_10290_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | NASDAQ | 1h | short_only | -5.7% | -7.8% | 8.9% | -1.31 | -2.39 | 2.32 | +2.2% | 36 | 38.9% | 0.59 | +15.4% |
| `alpha_10293_nasdaq_5m_intraday_orb_7_0_30_19_0_0_0_0_breakout_1` | NASDAQ | 5m | long_only | -18.0% | -24.0% | 26.6% | -2.42 | -6.28 | 2.02 | +6.8% | 234 | 22.6% | 0.68 | +15.5% |
| `alpha_10316_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | long_only | -9.9% | -13.5% | 13.4% | -2.54 | -4.56 | 1.36 | +1.8% | 109 | 31.2% | 0.56 | +15.4% |
| `alpha_10319_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 5m | long_only | +10.0% | +14.1% | 7.9% | 1.12 | 1.64 | 0.29 | +0.7% | 90 | 46.7% | 1.33 | +15.5% |
| `alpha_10321_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | +3.7% | +0.9% | 13.5% | 0.17 | -0.37 | 1.36 | +12.0% | 137 | 48.2% | 1.09 | +15.1% |
| `alpha_10328_gsr_30m_daily_anchored_vwap_dn_0_7_21_2_1_0_2_6_18_m` | GSR | 30m | long_only | -23.2% | -12.4% | 24.6% | -2.52 | -3.45 | 0.46 | +1.0% | 303 | 51.5% | 0.53 | -2.2% |
| `alpha_10329_gsr_1h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 1h | long_short | -26.0% | -14.0% | 31.5% | -1.71 | -2.50 | 1.00 | +3.6% | 328 | 53.0% | 0.65 | -2.1% |
| `alpha_10342_gsr_30m_daily_anchored_vwap_ols_0_7_21_2_1_0_2_6_18` | GSR | 30m | long_only | -15.3% | -7.9% | 16.9% | -1.97 | -2.53 | 0.02 | +0.0% | 303 | 48.2% | 0.58 | -2.2% |
| `alpha_10350_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0` | GSR | 30m | long_only | -13.8% | -7.1% | 15.3% | -2.58 | -3.45 | 0.06 | +0.1% | 198 | 43.4% | 0.45 | -2.2% |
| `alpha_10351_gsr_4h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 4h | long_short | -1.1% | -0.3% | 15.5% | -0.00 | -0.73 | 1.50 | +14.4% | 235 | 57.9% | 0.99 | +15.1% |
| `alpha_10368_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | long_only | -12.9% | -6.7% | 14.6% | -2.42 | -3.43 | 0.93 | +1.1% | 162 | 43.2% | 0.45 | -2.2% |
| `alpha_10380_gsr_30m_session_gated_reversal_dn_7_20_8_24_0_76_0_5` | GSR | 30m | long_only | -17.2% | -9.0% | 19.9% | -2.11 | -2.95 | 1.36 | +2.0% | 198 | 48.0% | 0.52 | -2.2% |
| `alpha_10393_gsr_1h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 1h | short_only | -16.3% | -8.5% | 24.2% | -1.29 | -1.83 | 0.53 | +1.5% | 169 | 53.9% | 0.63 | -2.1% |
| `alpha_10399_gsr_4h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | short_only | -9.5% | -2.5% | 14.1% | -0.52 | -0.86 | 0.23 | +1.1% | 66 | 48.5% | 0.68 | +15.1% |
| `alpha_10401_xauusd_4h_kalman_efficiency_trend_18_8_0_4_3_30_lo` | XAUUSD | 4h | long_only | +24.4% | +4.5% | 23.3% | 0.39 | 0.39 | 0.44 | +10.1% | 105 | 37.1% | 1.34 | +99.0% |
| `alpha_10406_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_only | +7.5% | +3.0% | 4.4% | 0.87 | 0.98 | 0.67 | +2.0% | 94 | 57.5% | 1.45 | +54.4% |
| `alpha_10407_xauusd_4h_comp_hurst_vari_impulse_ef_agree_so` | XAUUSD | 4h | short_only | -5.9% | -1.2% | 11.7% | -0.26 | -0.76 | 0.35 | +2.9% | 129 | 35.7% | 0.85 | +99.0% |
| `alpha_10410_xauusd_15m_asia_range_breakout_0_7_20_1_8_ls_eod20` | XAUUSD | 15m | long_short | -2.3% | -0.9% | 18.1% | -0.02 | -0.64 | 1.20 | +11.4% | 731 | 43.8% | 1.00 | +54.4% |
| `alpha_10414_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 15m | short_only | +2.6% | +1.1% | 10.5% | 0.24 | -0.40 | 1.77 | +6.4% | 344 | 50.3% | 1.06 | +54.4% |
| `alpha_10416_xauusd_30m_gp_ema20_min2_sub_vsurge_12_0_35_so_eod20` | XAUUSD | 30m | short_only | -5.8% | -2.0% | 20.2% | -0.23 | -1.10 | 0.81 | +7.4% | 279 | 45.9% | 0.93 | +78.2% |
| `alpha_10424_xauusd_5m_session_gated_reversal_13_20_8_22_0_78_0_5` | XAUUSD | 5m | long_only | -15.3% | -10.6% | 18.7% | -1.71 | -2.41 | 0.38 | +0.8% | 531 | 43.5% | 0.70 | +8.2% |
| `alpha_10428_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_short | +20.0% | +7.7% | 5.3% | 1.21 | 1.50 | 0.60 | +2.8% | 168 | 56.0% | 1.53 | +54.4% |
| `alpha_10434_xauusd_5m_asia_range_breakout_0_7_20_1_8_ls_eod20` | XAUUSD | 5m | long_short | +6.7% | +4.5% | 10.0% | 0.39 | -0.05 | 1.45 | +8.5% | 443 | 46.0% | 1.07 | +8.2% |
| `alpha_10439_xauusd_30m_asymmetric_semivariance_36_0_42_momentum` | XAUUSD | 30m | long_short | -9.4% | -3.2% | 32.0% | -0.09 | -0.26 | 0.24 | +2.6% | 834 | 34.9% | 0.98 | +78.2% |
| `alpha_10453_ethusdt_1h_gp_ema20_add_min2_ret_32_vs_0_3_ls` | ETHUSDT | 1h | long_short | +64.3% | +13.2% | 32.8% | 0.60 | 0.66 | 0.46 | +11.0% | 283 | 42.0% | 1.23 | +30.7% |
| `alpha_10462_ethusdt_15m_asia_range_breakout_0_6_18_1_2_lo_eod18` | ETHUSDT | 15m | long_only | -4.4% | -1.8% | 18.6% | -0.15 | -0.40 | 0.12 | +0.5% | 113 | 40.7% | 0.93 | -48.4% |
| `alpha_10476_ethusdt_5m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 5m | long_only | +8.4% | +5.6% | 3.6% | 0.70 | 0.56 | 1.08 | +6.8% | 44 | 47.7% | 1.83 | -37.1% |
| `alpha_10488_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_retest_1_l` | ETHUSDT | 5m | long_short | +23.7% | +15.5% | 19.9% | 0.64 | 0.68 | 0.55 | +5.1% | 414 | 33.3% | 1.12 | -37.1% |
| `alpha_10504_ethusdt_5m_comp_daily_anch_prev_day_h_agree_lo_eod21` | ETHUSDT | 5m | long_only | -4.0% | -2.7% | 6.5% | -0.67 | -1.01 | 0.54 | +0.6% | 43 | 34.9% | 0.72 | -37.1% |
| `alpha_10518_ethusdt_30m_gp_ema20_min2_add_wick_1_wi_0_3_ls_eod22` | ETHUSDT | 30m | long_short | +18.6% | +5.8% | 32.2% | 0.42 | -0.07 | 2.36 | +26.5% | 219 | 53.9% | 1.16 | -32.0% |
| `alpha_10536_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0` | NASDAQ | 15m | long_short | -5.2% | -7.1% | 8.0% | -2.09 | -3.68 | 1.90 | +1.3% | 125 | 41.6% | 0.63 | +15.5% |
| `alpha_10547_nasdaq_30m_gp_ema20_min2_ret_32_sub_vo_0_45_so` | NASDAQ | 30m | short_only | -2.4% | -3.3% | 9.2% | -0.16 | -1.13 | 1.16 | +4.6% | 98 | 40.8% | 0.94 | +15.3% |
| `alpha_10585_nasdaq_1h_gp_ema20_min2_ret_8_sub_fun_0_3_ls` | NASDAQ | 1h | long_short | -17.1% | -22.7% | 21.7% | -1.10 | -2.72 | 0.96 | +5.3% | 104 | 38.5% | 0.72 | +15.3% |
| `alpha_10591_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | short_only | -3.2% | -4.3% | 7.7% | -0.53 | -1.77 | 1.47 | +3.1% | 102 | 44.1% | 0.88 | +15.3% |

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

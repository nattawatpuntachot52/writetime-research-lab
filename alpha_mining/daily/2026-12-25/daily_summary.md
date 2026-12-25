# Alpha_mining — Alpha Mining Daily Summary (2026-12-25)

- **Generated (UTC):** `2026-12-25T21:18:33Z`
- **Models Tested Today:** `173` (`ETHUSDT`: 35, `GSR`: 49, `NASDAQ`: 39, `XAUUSD`: 50) | **Rounds:** `[1, 2, 3, 4, 5]` | **Cumulative Trials (`N_trials`):** `10908`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=10908` trials = `0.952113`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (1.0x gross exposure, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-25 — 173 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_9625_xauusd_1h_kalman_efficiency_trend_18_3_0_55_3_30_ls` | XAUUSD | 1h | long_short | +3.2% | +0.8% | 25.6% | 0.13 | -0.23 | 0.67 | +14.4% | 301 | 40.2% | 1.05 | +100.1% |
| `alpha_9628_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 15m | long_only | -2.3% | -1.0% | 17.1% | -0.05 | -0.42 | 0.93 | +6.3% | 267 | 51.3% | 0.99 | +52.8% |
| `alpha_9631_xauusd_30m_asymmetric_semivariance_36_0_22_momentum_l` | XAUUSD | 30m | long_only | +38.7% | +11.5% | 29.8% | 0.77 | 1.02 | 0.50 | +7.9% | 693 | 35.4% | 1.22 | +78.4% |
| `alpha_9633_xauusd_30m_kalman_efficiency_trend_12_8_0_25_3_30_so` | XAUUSD | 30m | short_only | -34.1% | -12.9% | 45.0% | -0.90 | -2.47 | 0.82 | +14.1% | 550 | 25.8% | 0.79 | +78.4% |
| `alpha_9636_xauusd_30m_gp_ema20_min2_ema8_wick_4_r_0_3_ls_eod22` | XAUUSD | 30m | long_short | -15.4% | -5.4% | 30.2% | -0.33 | -1.72 | 0.98 | +18.6% | 689 | 38.5% | 0.93 | +78.4% |
| `alpha_9638_xauusd_15m_asia_range_breakout_0_7_20_0_8_so_eod20` | XAUUSD | 15m | short_only | -16.3% | -7.0% | 23.2% | -1.48 | -2.72 | 1.36 | +4.8% | 239 | 35.6% | 0.64 | +52.8% |
| `alpha_9647_xauusd_4h_kalman_efficiency_trend_40_5_0_55_3_30_ls` | XAUUSD | 4h | long_short | +33.7% | +6.0% | 20.9% | 0.47 | 0.63 | 0.32 | +7.2% | 81 | 39.5% | 1.47 | +97.9% |
| `alpha_9649_xauusd_1h_comp_heiken_ma_donchian_b_filter_lo` | XAUUSD | 1h | long_only | +6.4% | +1.6% | 22.6% | 0.18 | 0.15 | 0.24 | +3.2% | 452 | 34.1% | 1.06 | +100.1% |
| `alpha_9654_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 15m | long_short | +23.5% | +9.0% | 16.2% | 0.67 | -0.03 | 2.22 | +26.4% | 465 | 51.6% | 1.15 | +52.8% |
| `alpha_9656_xauusd_5m_asia_range_breakout_0_7_20_1_2_so_eod20` | XAUUSD | 5m | short_only | +6.1% | +4.1% | 13.4% | 0.51 | -0.37 | 2.35 | +9.8% | 214 | 41.1% | 1.13 | +7.4% |
| `alpha_9658_ethusdt_4h_gp_ema20_min2_max2_ret_8_vo_0_5_lo` | ETHUSDT | 4h | long_only | +133.7% | +18.5% | 30.7% | 0.92 | 0.96 | 0.82 | +23.6% | 42 | 52.4% | 2.42 | -62.0% |
| `alpha_9667_ethusdt_15m_intraday_cvd_imbalance_0_13_21_16_1_6_14` | ETHUSDT | 15m | long_only | -5.9% | -2.5% | 29.2% | 0.04 | -0.07 | 0.34 | +4.1% | 878 | 35.4% | 1.01 | -48.0% |
| `alpha_9668_ethusdt_1h_gp_ema20_min2_sub_ret_8_fun_0_3_ls` | ETHUSDT | 1h | long_short | -18.0% | -4.8% | 48.0% | 0.09 | -0.06 | 0.46 | +13.6% | 499 | 45.9% | 1.02 | +25.3% |
| `alpha_9669_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | ETHUSDT | 5m | long_short | +50.5% | +31.9% | 22.5% | 1.00 | 0.88 | 1.34 | +17.2% | 479 | 36.3% | 1.17 | -40.8% |
| `alpha_9679_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_16` | ETHUSDT | 15m | long_only | -36.5% | -16.8% | 47.6% | -0.99 | -1.67 | 1.13 | +11.1% | 268 | 52.6% | 0.75 | -48.0% |
| `alpha_9691_ethusdt_15m_asia_range_breakout_0_7_20_1_2_lo_eod20` | ETHUSDT | 15m | long_only | +0.3% | +0.1% | 15.5% | 0.06 | -0.14 | 0.28 | +2.3% | 106 | 47.2% | 1.03 | -48.0% |
| `alpha_9707_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | ETHUSDT | 5m | long_only | +37.9% | +24.3% | 23.0% | 0.91 | 1.14 | 0.34 | +2.5% | 360 | 38.1% | 1.18 | -40.8% |
| `alpha_9719_ethusdt_30m_gp_ema20_min2_sub_eff_16_wi_0_35_so_eod20` | ETHUSDT | 30m | short_only | +3.9% | +1.3% | 17.9% | 0.18 | -0.32 | 1.15 | +11.2% | 43 | 46.5% | 1.12 | -30.7% |
| `alpha_9728_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -3.4% | -1.2% | 23.2% | -0.01 | -0.19 | 0.36 | +3.9% | 239 | 42.3% | 0.99 | -30.7% |
| `alpha_9729_ethusdt_30m_gp_ema20_min2_eff_8_tanh_vo_0_35_so_eod20` | ETHUSDT | 30m | short_only | +11.6% | +3.7% | 39.8% | 0.29 | 0.26 | 0.36 | +6.3% | 776 | 44.2% | 1.05 | -30.7% |
| `alpha_9733_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 30m | short_only | -13.6% | -18.4% | 15.8% | -1.65 | -3.39 | 0.69 | +2.1% | 195 | 34.4% | 0.74 | +15.3% |
| `alpha_9742_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_lo` | NASDAQ | 5m | long_only | -16.2% | -21.8% | 24.5% | -1.99 | -3.75 | 0.37 | +1.0% | 212 | 28.3% | 0.72 | +15.4% |
| `alpha_9756_nasdaq_30m_gp_ema20_min2_ema20_ret_32_0_3_ls_eod22` | NASDAQ | 30m | long_short | -8.9% | -12.1% | 16.4% | -0.77 | -2.33 | 1.48 | +6.2% | 170 | 35.3% | 0.85 | +15.3% |
| `alpha_9768_nasdaq_30m_gp_ema20_min2_fundz_42_neg_0_35_so_eod20` | NASDAQ | 30m | short_only | -23.7% | -31.4% | 29.7% | -2.20 | -4.55 | 1.40 | +5.9% | 232 | 38.4% | 0.69 | +15.3% |
| `alpha_9776_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | NASDAQ | 15m | long_short | +0.5% | +0.7% | 4.2% | 0.17 | -0.28 | 0.93 | +1.2% | 56 | 51.8% | 1.05 | +15.5% |
| `alpha_9780_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_lo` | NASDAQ | 5m | long_only | -12.8% | -17.3% | 22.3% | -1.56 | -3.24 | 0.83 | +2.5% | 202 | 30.2% | 0.77 | +15.4% |
| `alpha_9813_gsr_1d_gsr_ratio_trend_vp_10_40_20_0_2_0_0_hw60_ls` | GSR | 1d | long_short | +11.4% | +1.8% | 27.8% | 0.20 | -0.83 | 0.89 | +37.3% | 40 | 37.5% | 1.38 | +21.0% |
| `alpha_9814_gsr_1d_gsr_ratio_trend_ols_10_40_20_0_2_0_0_hw60_ls` | GSR | 1d | long_short | -3.8% | -0.6% | 25.9% | -0.00 | -0.64 | 0.52 | +14.4% | 40 | 50.0% | 0.92 | +21.0% |
| `alpha_9816_gsr_4h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48_l` | GSR | 4h | long_short | +2.8% | +0.7% | 12.3% | 0.14 | -0.41 | 1.27 | +11.0% | 137 | 54.7% | 1.07 | +15.1% |
| `alpha_9822_gsr_1h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40` | GSR | 1h | long_short | -30.4% | -16.6% | 34.5% | -2.08 | -2.93 | 0.92 | +3.1% | 328 | 57.0% | 0.58 | -2.1% |
| `alpha_9829_gsr_30m_session_gated_reversal_vp_7_20_8_24_0_76_0_50` | GSR | 30m | long_only | -15.4% | -8.0% | 17.1% | -2.70 | -3.54 | 0.30 | +0.3% | 198 | 43.4% | 0.42 | -2.2% |
| `alpha_9832_gsr_4h_hurst_variance_regime_dn_4_36_0_1_1_6_hw60_lo` | GSR | 4h | long_only | -27.9% | -7.9% | 33.7% | -1.21 | -2.16 | 0.63 | +5.2% | 289 | 37.0% | 0.63 | +15.1% |
| `alpha_9836_gsr_1h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 1h | long_only | +0.0% | +0.0% | 5.7% | 0.02 | -0.28 | 0.98 | +2.0% | 155 | 43.2% | 1.01 | -2.1% |
| `alpha_9842_gsr_30m_session_gated_reversal_vp_7_20_8_24_0_76_0_50` | GSR | 30m | long_short | -16.3% | -8.5% | 20.2% | -1.98 | -2.57 | 0.03 | +0.0% | 384 | 45.6% | 0.62 | -2.2% |
| `alpha_9846_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0_5` | GSR | 30m | long_short | -12.7% | -6.6% | 18.3% | -1.44 | -2.08 | 0.79 | +1.5% | 306 | 44.8% | 0.68 | -2.2% |
| `alpha_9851_gsr_30m_daily_anchored_vwap_vp_0_7_21_2_1_0_2_6_18_me` | GSR | 30m | long_only | -16.6% | -8.7% | 17.9% | -2.36 | -3.09 | 0.20 | +0.3% | 303 | 50.2% | 0.54 | -2.2% |
| `alpha_9853_xauusd_4h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | XAUUSD | 4h | long_only | +27.2% | +4.9% | 24.8% | 0.46 | 0.40 | 0.59 | +13.0% | 91 | 41.8% | 1.45 | +98.8% |
| `alpha_9860_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | XAUUSD | 5m | long_short | -7.0% | -4.8% | 10.8% | -1.08 | -1.53 | 0.18 | +0.3% | 242 | 51.2% | 0.79 | +7.9% |
| `alpha_9862_xauusd_15m_asia_range_breakout_0_7_20_1_2_so_eod20` | XAUUSD | 15m | short_only | -4.3% | -1.8% | 22.2% | -0.23 | -1.97 | 2.60 | +17.4% | 334 | 40.7% | 0.94 | +53.6% |
| `alpha_9866_xauusd_30m_gp_ema20_min2_ema20_wick_4_0_3_ls_eod22` | XAUUSD | 30m | long_short | -28.3% | -10.5% | 32.8% | -0.66 | -1.64 | 0.25 | +2.8% | 988 | 36.8% | 0.88 | +79.2% |
| `alpha_9871_xauusd_15m_comp_kalman_eff_vwap_volum_dip_in_lo` | XAUUSD | 15m | long_only | +0.6% | +0.2% | 5.4% | 0.09 | 0.04 | 0.38 | +0.5% | 72 | 54.2% | 1.05 | +53.6% |
| `alpha_9874_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_short | +6.0% | +2.4% | 6.1% | 0.47 | 0.20 | 1.06 | +4.3% | 313 | 48.2% | 1.12 | +53.6% |
| `alpha_9886_xauusd_5m_asia_range_breakout_0_7_20_1_8_so_eod20` | XAUUSD | 5m | short_only | +8.2% | +5.5% | 10.8% | 0.56 | 0.23 | 1.33 | +6.0% | 253 | 41.9% | 1.13 | +7.9% |
| `alpha_9891_xauusd_1h_kalman_efficiency_trend_18_5_0_4_3_30_ls` | XAUUSD | 1h | long_short | -17.2% | -4.6% | 35.9% | -0.16 | -0.69 | 0.50 | +12.2% | 459 | 34.4% | 0.94 | +101.1% |
| `alpha_9897_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -2.1% | -0.4% | 16.5% | -0.07 | -0.17 | 0.07 | +0.3% | 93 | 48.4% | 0.96 | +98.8% |
| `alpha_9898_xauusd_15m_asia_range_breakout_0_7_20_1_2_ls_eod20` | XAUUSD | 15m | long_short | -15.8% | -6.7% | 27.1% | -0.66 | -1.63 | 1.20 | +9.7% | 616 | 42.0% | 0.88 | +53.6% |
| `alpha_9902_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | +12.1% | +3.9% | 24.0% | 0.29 | 0.29 | 0.29 | +3.3% | 219 | 45.7% | 1.10 | -30.7% |
| `alpha_9904_ethusdt_15m_kalman_efficiency_trend_28_3_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -32.3% | -14.7% | 49.8% | -0.23 | -0.41 | 0.28 | +2.8% | 525 | 29.9% | 0.95 | -48.0% |
| `alpha_9925_ethusdt_15m_asia_range_breakout_0_7_20_1_8_so_eod20` | ETHUSDT | 15m | short_only | -7.3% | -3.0% | 24.1% | -0.04 | -0.13 | 0.24 | +2.0% | 198 | 39.9% | 0.99 | -48.0% |
| `alpha_9932_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -28.0% | -12.5% | 45.9% | -0.22 | -0.49 | 0.47 | +8.0% | 396 | 29.6% | 0.94 | -48.0% |
| `alpha_9949_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_s` | ETHUSDT | 5m | short_only | -0.5% | -0.4% | 21.1% | 0.11 | 0.02 | 0.40 | +2.7% | 355 | 35.2% | 1.02 | -40.8% |
| `alpha_9951_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | long_only | -35.2% | -16.2% | 42.8% | -1.03 | -1.40 | 0.09 | +0.3% | 272 | 46.0% | 0.77 | -48.0% |
| `alpha_9961_ethusdt_5m_session_gated_reversal_7_13_14_28_0_72_0_5` | ETHUSDT | 5m | short_only | -5.4% | -3.7% | 13.9% | -0.46 | -0.99 | 1.32 | +3.3% | 314 | 45.2% | 0.90 | -40.8% |
| `alpha_9977_ethusdt_15m_asia_range_breakout_0_7_20_1_8_ls_eod20` | ETHUSDT | 15m | long_short | +41.2% | +15.1% | 21.8% | 0.69 | 0.85 | 0.29 | +3.1% | 337 | 43.3% | 1.20 | -48.0% |
| `alpha_9990_nasdaq_5m_asymmetric_semivariance_60_0_32_momentum_so` | NASDAQ | 5m | short_only | -38.4% | -49.1% | 41.5% | -4.31 | -7.97 | 0.63 | +2.3% | 410 | 23.4% | 0.52 | +15.4% |
| `alpha_9995_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 15m | long_short | -5.9% | -8.1% | 8.9% | -2.53 | -3.99 | 0.95 | +0.7% | 131 | 36.6% | 0.62 | +15.5% |
| `alpha_9997_nasdaq_5m_asia_range_breakout_0_7_20_1_8_lo_eod20` | NASDAQ | 5m | long_only | -3.2% | -4.4% | 16.5% | -0.26 | -0.67 | 0.48 | +1.4% | 172 | 39.0% | 0.95 | +15.4% |
| `alpha_10007_nasdaq_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | NASDAQ | 15m | long_short | -19.1% | -25.6% | 23.6% | -1.67 | -3.30 | 0.66 | +2.6% | 243 | 38.3% | 0.78 | +15.5% |
| `alpha_10017_nasdaq_30m_gp_ema20_min2_mul_volr_12_4_0_45_so_eod21` | NASDAQ | 30m | short_only | -2.3% | -3.2% | 11.0% | -0.17 | -1.24 | 1.16 | +4.5% | 121 | 36.4% | 0.96 | +15.3% |
| `alpha_10019_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_5` | NASDAQ | 15m | long_short | -4.8% | -6.6% | 8.0% | -1.92 | -3.07 | 0.50 | +0.4% | 127 | 45.7% | 0.68 | +15.5% |
| `alpha_10046_nasdaq_1h_gp_ema20_min2_add_ret_8_vsu_0_3_ls` | NASDAQ | 1h | long_short | -3.5% | -4.9% | 11.1% | -0.18 | -0.65 | 0.62 | +2.5% | 85 | 35.3% | 0.93 | +15.3% |
| `alpha_10068_gsr_1h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40` | GSR | 1h | long_only | -17.2% | -9.0% | 21.5% | -1.61 | -2.40 | 1.72 | +3.4% | 159 | 54.1% | 0.56 | -2.1% |
| `alpha_10084_gsr_1d_donchian_breakout_vp_20_8_hw60_ls` | GSR | 1d | long_short | -2.7% | -0.5% | 23.3% | -0.01 | -0.97 | 0.78 | +19.8% | 53 | 32.1% | 0.98 | +21.0% |
| `alpha_10085_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0` | GSR | 30m | long_only | -14.1% | -7.3% | 15.8% | -2.53 | -3.53 | 1.09 | +1.3% | 162 | 41.4% | 0.42 | -2.2% |
| `alpha_10090_gsr_4h_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 4h | long_short | -12.7% | -3.3% | 19.7% | -0.47 | -1.04 | 0.98 | +7.5% | 252 | 55.2% | 0.81 | +15.1% |
| `alpha_10091_gsr_15m_gp_ema20_min2_mul_volr_6_24_0_35_vp_ls_eod20` | GSR | 15m | long_short | -2.7% | -1.3% | 3.2% | -1.13 | -1.42 | 0.03 | +0.0% | 37 | 54.0% | 0.50 | -2.4% |
| `alpha_10102_gsr_4h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | short_only | -9.5% | -2.5% | 14.1% | -0.52 | -0.86 | 0.23 | +1.1% | 66 | 48.5% | 0.68 | +15.1% |
| `alpha_10103_gsr_30m_daily_anchored_vwap_ols_0_7_21_2_1_0_2_6_18` | GSR | 30m | long_only | -15.3% | -7.9% | 16.9% | -1.97 | -2.53 | 0.02 | +0.0% | 303 | 48.2% | 0.58 | -2.2% |
| `alpha_10104_gsr_1h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 1h | long_only | -11.6% | -6.0% | 15.8% | -1.09 | -1.65 | 0.93 | +2.1% | 159 | 52.2% | 0.68 | -2.1% |
| `alpha_10115_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0` | GSR | 30m | long_only | -13.8% | -7.1% | 15.3% | -2.58 | -3.45 | 0.06 | +0.1% | 198 | 43.4% | 0.45 | -2.2% |
| `alpha_10118_gsr_1d_donchian_breakout_vp_35_14_hw60_ls` | GSR | 1d | long_short | +0.9% | +0.2% | 20.5% | 0.06 | -0.79 | 0.76 | +19.2% | 33 | 39.4% | 1.07 | +21.0% |
| `alpha_10120_xauusd_4h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | XAUUSD | 4h | long_only | +20.9% | +3.9% | 24.3% | 0.34 | 0.31 | 0.41 | +9.3% | 115 | 40.9% | 1.26 | +98.8% |
| `alpha_10121_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_only | +3.3% | +1.3% | 4.2% | 0.38 | 0.21 | 0.78 | +2.0% | 178 | 46.1% | 1.13 | +53.6% |
| `alpha_10128_xauusd_1h_kalman_efficiency_trend_18_5_0_55_3_30_ls` | XAUUSD | 1h | long_short | -19.2% | -5.2% | 35.2% | -0.23 | -0.58 | 0.23 | +3.3% | 387 | 35.9% | 0.91 | +101.1% |
| `alpha_10133_xauusd_30m_gp_ema20_min2_add_ret_32_vo_0_35_so_eod20` | XAUUSD | 30m | short_only | -37.9% | -14.6% | 42.6% | -1.39 | -3.47 | 0.45 | +5.7% | 568 | 40.0% | 0.73 | +79.2% |
| `alpha_10137_xauusd_15m_comp_daily_anch_prev_day_h_agree_so_eod21` | XAUUSD | 15m | short_only | -4.3% | -1.8% | 4.9% | -0.71 | -0.97 | 0.20 | +0.2% | 147 | 40.1% | 0.76 | +53.6% |
| `alpha_10144_xauusd_1d_vwap_volume_dislocation_20_1_6_1_25_absorp` | XAUUSD | 1d | short_only | +6.1% | +1.0% | 7.6% | 0.19 | 0.04 | 0.42 | +5.8% | 39 | 43.6% | 1.24 | +88.7% |
| `alpha_10146_xauusd_30m_kalman_efficiency_trend_18_3_0_4_3_30_ls` | XAUUSD | 30m | long_short | +9.8% | +3.2% | 26.0% | 0.26 | 0.27 | 0.27 | +3.0% | 570 | 36.1% | 1.07 | +79.2% |
| `alpha_10149_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 5m | long_only | -3.1% | -2.1% | 6.0% | -0.55 | -1.08 | 1.14 | +1.5% | 59 | 40.7% | 0.77 | +7.9% |
| `alpha_10153_xauusd_5m_asia_range_breakout_0_6_18_0_0_so_eod18` | XAUUSD | 5m | short_only | +16.6% | +10.9% | 10.9% | 0.87 | 0.33 | 2.46 | +12.3% | 274 | 44.5% | 1.23 | +7.9% |
| `alpha_10160_xauusd_30m_asymmetric_semivariance_24_0_42_momentum` | XAUUSD | 30m | short_only | -38.6% | -14.9% | 46.0% | -1.07 | -2.45 | 0.38 | +5.3% | 650 | 31.2% | 0.75 | +79.2% |
| `alpha_10163_ethusdt_15m_prev_day_hl_intraday_0_22_sweep_fade_10` | ETHUSDT | 15m | long_only | -30.4% | -13.7% | 39.9% | -0.83 | -1.28 | 0.52 | +4.6% | 331 | 48.3% | 0.81 | -46.8% |
| `alpha_10182_ethusdt_1h_gp_ema20_min2_sub_wick_1_wi_0_3_ls` | ETHUSDT | 1h | long_short | +32.9% | +7.4% | 36.7% | 0.38 | 0.31 | 0.52 | +16.7% | 260 | 42.7% | 1.15 | +28.1% |
| `alpha_10209_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_retest_1_l` | ETHUSDT | 5m | long_short | +22.5% | +14.7% | 19.9% | 0.62 | 0.67 | 0.48 | +4.2% | 414 | 33.1% | 1.11 | -39.4% |
| `alpha_10212_ethusdt_1h_gp_ema20_min2_ret_32_sub_vs_0_35_so` | ETHUSDT | 1h | short_only | +17.6% | +4.1% | 42.6% | 0.30 | 0.30 | 0.29 | +4.5% | 205 | 37.1% | 1.12 | +28.1% |
| `alpha_10237_ethusdt_15m_asia_range_breakout_0_6_18_0_8_lo_eod18` | ETHUSDT | 15m | long_only | +7.2% | +2.8% | 5.9% | 0.48 | 0.51 | 0.66 | +5.0% | 53 | 37.7% | 1.57 | -46.8% |
| `alpha_10251_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | NASDAQ | 5m | long_short | -20.1% | -26.8% | 26.7% | -2.29 | -4.59 | 0.42 | +1.3% | 250 | 27.6% | 0.71 | +15.6% |
| `alpha_10257_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0` | NASDAQ | 15m | long_short | -6.9% | -9.5% | 9.8% | -2.86 | -4.26 | 0.74 | +0.5% | 133 | 33.8% | 0.55 | +15.7% |
| `alpha_10259_nasdaq_5m_asia_range_breakout_0_6_18_0_0_lo_eod18` | NASDAQ | 5m | long_only | -1.8% | -2.6% | 14.0% | -0.14 | -1.20 | 1.97 | +6.1% | 178 | 42.7% | 0.97 | +15.6% |
| `alpha_10260_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | NASDAQ | 1h | short_only | -6.6% | -9.0% | 7.9% | -1.81 | -2.30 | 0.07 | +0.0% | 39 | 33.3% | 0.47 | +15.5% |
| `alpha_10267_nasdaq_30m_gp_ema20_min2_gt10_wick_12_0_45_so_eod21` | NASDAQ | 30m | short_only | -7.9% | -10.8% | 15.4% | -0.80 | -2.37 | 1.88 | +6.3% | 151 | 41.1% | 0.83 | +15.5% |
| `alpha_10288_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | NASDAQ | 1h | short_only | -5.8% | -7.9% | 8.9% | -1.34 | -2.39 | 2.26 | +2.1% | 36 | 38.9% | 0.59 | +15.5% |
| `alpha_10289_nasdaq_5m_intraday_orb_7_0_30_19_0_0_0_0_breakout_1` | NASDAQ | 5m | long_only | -17.7% | -23.7% | 26.6% | -2.38 | -6.28 | 2.13 | +7.1% | 233 | 22.8% | 0.69 | +15.6% |
| `alpha_10315_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 5m | long_only | +10.0% | +14.1% | 7.9% | 1.12 | 1.64 | 0.29 | +0.7% | 90 | 46.7% | 1.33 | +15.6% |
| `alpha_10322_gsr_4h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +13.6% | +3.2% | 7.2% | 0.71 | 0.30 | 1.53 | +9.8% | 71 | 60.6% | 1.65 | +15.1% |
| `alpha_10332_gsr_1h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 1h | short_only | -16.3% | -8.5% | 24.2% | -1.29 | -1.83 | 0.53 | +1.5% | 169 | 53.9% | 0.63 | -2.1% |
| `alpha_10333_gsr_15m_gp_ema20_min2_gt05_volr_6_2_0_35_vp_ls_eod20` | GSR | 15m | long_short | -3.2% | -1.6% | 4.5% | -1.28 | -1.80 | 0.69 | +0.3% | 37 | 29.7% | 0.41 | -2.4% |
| `alpha_10335_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | long_only | -12.9% | -6.7% | 14.6% | -2.42 | -3.43 | 0.93 | +1.1% | 162 | 43.2% | 0.45 | -2.2% |
| `alpha_10347_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | long_short | -9.0% | -4.6% | 16.4% | -1.00 | -1.65 | 1.29 | +2.5% | 306 | 46.4% | 0.76 | -2.2% |
| `alpha_10348_gsr_1h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 1h | long_short | -12.1% | -6.2% | 16.9% | -0.93 | -1.25 | 0.06 | +0.1% | 317 | 46.7% | 0.82 | -2.1% |
| `alpha_10354_gsr_4h_gp_ema20_min2_sub_vsurge_12_0_45_dn_ls` | GSR | 4h | long_short | -5.3% | -1.4% | 12.3% | -0.21 | -0.54 | 0.42 | +2.9% | 39 | 48.7% | 0.79 | +15.1% |
| `alpha_10366_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +18.2% | +4.3% | 5.4% | 0.89 | 0.60 | 1.52 | +9.7% | 71 | 54.9% | 2.03 | +15.1% |
| `alpha_10368_gsr_4h_gsr_ratio_trend_dn_8_32_16_0_18_0_0_hw32_lo` | GSR | 4h | long_only | -7.5% | -1.9% | 18.6% | -0.17 | -0.62 | 0.62 | +7.5% | 82 | 32.9% | 0.86 | +15.1% |
| `alpha_10369_gsr_30m_session_gated_reversal_dn_7_20_8_24_0_76_0_5` | GSR | 30m | long_only | -17.2% | -9.0% | 19.9% | -2.11 | -2.95 | 1.36 | +2.0% | 198 | 48.0% | 0.52 | -2.2% |
| `alpha_10371_xauusd_4h_kalman_efficiency_trend_18_8_0_4_3_30_lo` | XAUUSD | 4h | long_only | +24.3% | +4.4% | 23.3% | 0.39 | 0.39 | 0.44 | +10.1% | 105 | 37.1% | 1.34 | +98.8% |
| `alpha_10377_xauusd_4h_comp_hurst_vari_impulse_ef_agree_so` | XAUUSD | 4h | short_only | -5.9% | -1.2% | 11.7% | -0.26 | -0.76 | 0.35 | +2.9% | 129 | 35.7% | 0.85 | +98.8% |
| `alpha_10378_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 5m | short_only | -10.6% | -7.3% | 14.1% | -1.56 | -2.37 | 0.53 | +1.0% | 246 | 43.5% | 0.69 | +7.9% |
| `alpha_10379_xauusd_1h_kalman_efficiency_trend_18_8_0_4_3_30_ls` | XAUUSD | 1h | long_short | -4.1% | -1.1% | 32.6% | 0.04 | -0.07 | 0.20 | +2.1% | 494 | 35.0% | 1.01 | +101.1% |
| `alpha_10384_xauusd_30m_gp_ema20_min2_neg_wick_4_re_0_35_so_eod20` | XAUUSD | 30m | short_only | -24.8% | -9.0% | 39.5% | -0.56 | -2.04 | 1.04 | +20.2% | 800 | 35.4% | 0.90 | +79.2% |
| `alpha_10386_xauusd_15m_asia_range_breakout_0_7_20_1_8_ls_eod20` | XAUUSD | 15m | long_short | -2.5% | -1.0% | 18.1% | -0.03 | -0.65 | 1.21 | +11.5% | 731 | 43.8% | 0.99 | +53.6% |
| `alpha_10394_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_only | +7.5% | +3.0% | 4.4% | 0.87 | 0.98 | 0.67 | +2.0% | 94 | 57.5% | 1.45 | +53.6% |
| `alpha_10400_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 15m | short_only | +2.6% | +1.1% | 10.5% | 0.24 | -0.39 | 1.73 | +6.3% | 344 | 50.3% | 1.06 | +53.6% |
| `alpha_10403_xauusd_15m_gp_ema20_min2_diff4_ret_32_0_3_ls` | XAUUSD | 15m | long_short | -39.8% | -18.6% | 44.3% | -1.79 | -2.86 | 0.11 | +0.4% | 829 | 37.5% | 0.74 | +53.6% |
| `alpha_10408_xauusd_15m_asia_range_breakout_0_7_20_1_8_so_eod20` | XAUUSD | 15m | short_only | +0.9% | +0.4% | 18.2% | 0.08 | -1.10 | 2.21 | +17.1% | 386 | 41.2% | 1.02 | +53.6% |
| `alpha_10409_ethusdt_30m_gp_ema20_min2_add_fundz_9_r_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +35.0% | +10.5% | 13.1% | 0.79 | 0.88 | 0.57 | +6.0% | 123 | 47.1% | 1.53 | -29.1% |
| `alpha_10427_ethusdt_5m_asia_range_breakout_0_6_18_0_8_ls_eod18` | ETHUSDT | 5m | long_short | +0.3% | +0.2% | 6.8% | 0.07 | -0.04 | 0.15 | +0.5% | 58 | 31.0% | 1.04 | -39.4% |
| `alpha_10437_ethusdt_15m_asia_range_breakout_0_6_18_1_2_lo_eod18` | ETHUSDT | 15m | long_only | -4.4% | -1.8% | 18.6% | -0.15 | -0.40 | 0.12 | +0.5% | 113 | 40.7% | 0.93 | -46.8% |
| `alpha_10444_ethusdt_4h_gp_ema20_min2_gt10_ret_16_s_0_45_so` | ETHUSDT | 4h | short_only | +7.0% | +1.4% | 47.7% | 0.17 | -0.09 | 0.83 | +27.4% | 32 | 50.0% | 1.19 | -61.1% |
| `alpha_10463_ethusdt_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | ETHUSDT | 15m | long_short | +70.9% | +24.3% | 31.9% | 0.74 | 0.91 | 0.23 | +1.6% | 824 | 46.2% | 1.12 | -46.8% |
| `alpha_10465_ethusdt_30m_gp_ema20_min2_sub_vsurge_20_0_3_ls_eod22` | ETHUSDT | 30m | long_short | -4.2% | -1.4% | 18.8% | -0.01 | -0.28 | 0.58 | +7.5% | 271 | 40.2% | 1.00 | -29.1% |
| `alpha_10467_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_2` | ETHUSDT | 15m | short_only | -20.0% | -8.7% | 23.2% | -0.67 | -0.94 | 0.09 | +0.3% | 228 | 49.6% | 0.83 | -46.8% |
| `alpha_10473_ethusdt_5m_comp_daily_anch_prev_day_h_agree_lo_eod21` | ETHUSDT | 5m | long_only | -4.0% | -2.7% | 6.5% | -0.67 | -1.01 | 0.54 | +0.6% | 43 | 34.9% | 0.72 | -39.4% |
| `alpha_10485_ethusdt_5m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 5m | long_only | +8.4% | +5.6% | 3.6% | 0.70 | 0.56 | 1.08 | +6.8% | 44 | 47.7% | 1.83 | -39.4% |
| `alpha_10502_nasdaq_1h_gp_ema20_min2_mul_fundz_42_0_3_ls` | NASDAQ | 1h | long_short | -13.1% | -17.7% | 19.8% | -1.06 | -2.50 | 1.46 | +6.1% | 82 | 47.6% | 0.74 | +15.5% |
| `alpha_10505_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0` | NASDAQ | 15m | long_short | -5.2% | -7.1% | 8.0% | -2.10 | -3.48 | 1.18 | +0.9% | 124 | 41.9% | 0.63 | +15.7% |
| `alpha_10515_nasdaq_30m_gp_ema20_min2_ema20_fundz_9_0_35_so_eod20` | NASDAQ | 30m | short_only | -5.0% | -6.8% | 8.5% | -1.06 | -2.43 | 2.76 | +3.4% | 51 | 35.3% | 0.69 | +15.5% |
| `alpha_10524_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | short_only | -3.2% | -4.4% | 7.7% | -0.53 | -1.79 | 1.51 | +3.1% | 102 | 44.1% | 0.88 | +15.5% |
| `alpha_10527_nasdaq_30m_gp_ema20_min2_fundz_42_gt05_0_45_so_eod21` | NASDAQ | 30m | short_only | -18.2% | -24.3% | 26.4% | -1.86 | -4.46 | 2.59 | +9.7% | 204 | 37.2% | 0.71 | +15.5% |
| `alpha_10549_nasdaq_5m_asia_range_breakout_0_6_18_0_8_lo_eod18` | NASDAQ | 5m | long_only | -5.9% | -8.1% | 13.4% | -0.96 | -1.39 | 0.23 | +0.3% | 134 | 38.8% | 0.82 | +15.6% |
| `alpha_10554_nasdaq_1h_gp_ema20_min2_ret_16_wick_1_0_3_ls` | NASDAQ | 1h | long_short | -0.9% | -1.3% | 12.1% | 0.02 | -0.74 | 1.14 | +5.4% | 68 | 39.7% | 1.00 | +15.5% |
| `alpha_10561_nasdaq_15m_asia_range_breakout_0_6_18_0_0_lo_eod18` | NASDAQ | 15m | long_only | -5.2% | -7.2% | 15.5% | -0.51 | -1.48 | 1.34 | +4.1% | 175 | 40.6% | 0.91 | +15.7% |
| `alpha_10564_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | long_only | -9.9% | -13.5% | 13.4% | -2.55 | -4.56 | 1.37 | +1.8% | 109 | 31.2% | 0.56 | +15.5% |
| `alpha_10583_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0` | GSR | 30m | short_only | +1.4% | +0.7% | 6.5% | 0.24 | 0.07 | 0.85 | +1.2% | 186 | 44.1% | 1.09 | -2.2% |
| `alpha_10590_gsr_4h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 4h | long_only | +5.5% | +1.4% | 7.1% | 0.31 | -0.15 | 1.58 | +8.0% | 124 | 57.3% | 1.18 | +15.1% |
| `alpha_10599_gsr_30m_session_gated_reversal_dn_7_20_12_28_0_72_0` | GSR | 30m | long_only | -17.8% | -9.3% | 20.3% | -2.36 | -3.35 | 1.79 | +2.4% | 162 | 40.1% | 0.45 | -2.2% |
| `alpha_10600_gsr_1h_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 1h | long_only | -20.8% | -11.0% | 23.3% | -2.24 | -3.05 | 0.83 | +1.6% | 267 | 47.9% | 0.51 | -2.1% |
| `alpha_10605_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0` | GSR | 30m | short_only | +1.6% | +0.8% | 5.7% | 0.25 | 0.27 | 0.17 | +0.2% | 144 | 48.6% | 1.11 | -2.2% |
| `alpha_10618_gsr_4h_gsr_ou_halflife_dn_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +0.1% | +0.0% | 20.5% | 0.04 | -0.60 | 1.19 | +11.3% | 71 | 60.6% | 1.02 | +15.1% |
| `alpha_10624_gsr_4h_damped_oscillator_reversion_ols_36_14_1_0_1_8` | GSR | 4h | long_only | +8.3% | +2.0% | 8.7% | 0.41 | -0.15 | 1.72 | +11.0% | 117 | 61.5% | 1.28 | +15.1% |
| `alpha_10630_gsr_1h_gsr_ou_halflife_dn_48_1_6_0_15_2_0_30_0_hw48` | GSR | 1h | long_only | -13.9% | -7.2% | 18.3% | -1.02 | -1.76 | 1.65 | +4.9% | 155 | 58.7% | 0.72 | -2.1% |
| `alpha_10633_gsr_30m_daily_anchored_vwap_ols_0_7_21_2_1_0_2_6_18` | GSR | 30m | short_only | -4.5% | -2.3% | 11.8% | -0.42 | -0.65 | 0.53 | +0.9% | 293 | 51.5% | 0.87 | -2.2% |
| `alpha_10650_xauusd_4h_kalman_efficiency_trend_18_8_0_55_3_30_lo` | XAUUSD | 4h | long_only | +29.3% | +5.3% | 25.3% | 0.46 | 0.44 | 0.54 | +12.5% | 97 | 36.1% | 1.44 | +98.8% |
| `alpha_10658_xauusd_1h_kalman_efficiency_trend_18_8_0_55_3_30_ls` | XAUUSD | 1h | long_short | -9.6% | -2.5% | 35.4% | -0.05 | -0.19 | 0.14 | +0.6% | 426 | 35.0% | 0.98 | +101.1% |
| `alpha_10663_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 5m | short_only | +25.0% | +16.3% | 9.9% | 1.26 | 0.75 | 2.52 | +14.2% | 150 | 52.0% | 1.42 | +7.9% |
| `alpha_10665_xauusd_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | XAUUSD | 15m | long_short | +16.3% | +6.3% | 19.5% | 0.52 | -0.25 | 2.41 | +25.6% | 785 | 45.9% | 1.09 | +53.6% |
| `alpha_10667_xauusd_5m_session_gated_reversal_13_20_8_22_0_78_0_5` | XAUUSD | 5m | long_only | -15.3% | -10.6% | 18.7% | -1.71 | -2.55 | 0.75 | +1.7% | 531 | 43.5% | 0.70 | +7.9% |
| `alpha_10670_xauusd_4h_vwap_volume_dislocation_48_2_3_1_7_thrust` | XAUUSD | 4h | short_only | -0.4% | -0.1% | 7.6% | -0.01 | -0.23 | 0.33 | +2.2% | 47 | 44.7% | 0.99 | +98.8% |
| `alpha_10674_xauusd_30m_kalman_efficiency_trend_18_5_0_25_3_30_ls` | XAUUSD | 30m | long_short | -14.3% | -5.0% | 33.2% | -0.14 | -0.44 | 0.38 | +6.1% | 817 | 33.0% | 0.97 | +79.2% |
| `alpha_10686_xauusd_30m_comp_hurst_vari_vwap_volum_filter_lo` | XAUUSD | 30m | long_only | -0.1% | -0.0% | 8.0% | 0.01 | -0.34 | 0.50 | +2.4% | 294 | 38.1% | 1.00 | +79.2% |
| `alpha_10687_xauusd_30m_gp_ema20_min2_ema8_ret_8_su_0_3_ls_eod22` | XAUUSD | 30m | long_short | -3.8% | -1.3% | 19.6% | -0.05 | -1.11 | 1.13 | +18.3% | 641 | 36.4% | 0.99 | +79.2% |
| `alpha_10688_xauusd_1h_gp_ema20_add_gt05_volr_6_24_0_45_so` | XAUUSD | 1h | short_only | +4.8% | +1.2% | 8.2% | 0.24 | -0.85 | 1.07 | +11.7% | 52 | 48.1% | 1.24 | +101.1% |
| `alpha_10697_ethusdt_30m_comp_daily_anch_intraday_s_filter_so_eod` | ETHUSDT | 30m | short_only | +37.0% | +11.0% | 20.1% | 0.58 | 0.68 | 0.36 | +5.0% | 575 | 35.5% | 1.13 | -29.1% |
| `alpha_10701_ethusdt_15m_asia_range_breakout_0_6_18_0_8_ls_eod18` | ETHUSDT | 15m | long_short | +3.8% | +1.5% | 8.9% | 0.26 | 0.21 | 0.38 | +2.8% | 66 | 39.4% | 1.21 | -46.8% |
| `alpha_10743_ethusdt_30m_comp_daily_anch_intraday_s_filter_ls_eod` | ETHUSDT | 30m | long_short | +0.0% | +0.0% | 31.7% | 0.14 | 0.11 | 0.24 | +2.5% | 1,105 | 34.8% | 1.02 | -29.1% |
| `alpha_10769_nasdaq_30m_gp_ema20_mul_add_fundz_21_w_0_35_so_eod20` | NASDAQ | 30m | short_only | -3.8% | -5.3% | 8.1% | -0.65 | -1.41 | 0.82 | +1.5% | 84 | 29.8% | 0.82 | +15.5% |
| `alpha_10772_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | short_only | -11.1% | -15.1% | 13.2% | -1.67 | -2.80 | 0.29 | +0.6% | 90 | 33.3% | 0.67 | +15.5% |
| `alpha_10785_nasdaq_15m_asia_range_breakout_0_6_18_1_8_ls_eod18` | NASDAQ | 15m | long_short | -19.3% | -25.8% | 23.9% | -1.70 | -3.10 | 0.31 | +1.0% | 237 | 38.4% | 0.77 | +15.7% |
| `alpha_10795_nasdaq_30m_gp_ema20_min2_ret_32_sub_ef_0_3_ls_eod22` | NASDAQ | 30m | long_short | -25.9% | -34.1% | 28.6% | -1.99 | -3.65 | 0.19 | +0.3% | 334 | 34.1% | 0.74 | +15.5% |
| `alpha_10804_nasdaq_15m_gp_ema20_min2_tanh_fundz_42_0_3_ls` | NASDAQ | 15m | long_short | -0.6% | -0.8% | 13.4% | 0.01 | -1.95 | 3.34 | +12.5% | 144 | 45.1% | 1.00 | +15.7% |
| `alpha_10813_nasdaq_30m_gp_ema20_min2_neg_eff_16_su_0_3_ls_eod22` | NASDAQ | 30m | long_short | -23.2% | -30.7% | 24.9% | -2.00 | -3.28 | 0.19 | +0.4% | 265 | 39.6% | 0.71 | +15.5% |
| `alpha_10817_nasdaq_5m_intraday_orb_7_0_30_19_0_15_1_5_breakout_1` | NASDAQ | 5m | long_only | -15.4% | -20.7% | 24.5% | -2.02 | -5.45 | 2.13 | +7.1% | 228 | 24.1% | 0.73 | +15.6% |
| `alpha_10830_nasdaq_4h_gp_ema20_min2_volr_6_24_vsu_0_45_so` | NASDAQ | 4h | short_only | -10.3% | -14.0% | 19.4% | -0.96 | -2.12 | 0.42 | +1.4% | 33 | 54.5% | 0.69 | +15.7% |
| `alpha_10833_nasdaq_15m_asia_range_breakout_0_7_17_0_0_ls_eod17` | NASDAQ | 15m | long_short | -24.1% | -31.8% | 29.4% | -2.30 | -3.98 | 0.16 | +0.3% | 231 | 38.5% | 0.69 | +15.7% |
| `alpha_10854_gsr_4h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | long_only | +13.5% | +3.2% | 10.0% | 0.57 | 0.14 | 1.54 | +11.3% | 72 | 66.7% | 1.57 | +15.1% |
| `alpha_10864_gsr_4h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 4h | long_short | -1.1% | -0.3% | 15.5% | -0.00 | -0.73 | 1.50 | +14.4% | 235 | 57.9% | 0.99 | +15.1% |
| `alpha_10871_gsr_30m_gp_ema20_min2_ema8_wick_4_v_0_45_vp_ls_eod21` | GSR | 30m | long_short | -4.8% | -2.4% | 6.0% | -1.37 | -1.86 | 1.18 | +0.5% | 94 | 43.6% | 0.58 | -2.2% |
| `alpha_10877_gsr_30m_gsr_ou_halflife_dn_60_2_3_0_2_2_0_25_0_24_hw` | GSR | 30m | long_only | -19.2% | -10.1% | 20.5% | -2.59 | -3.64 | 0.35 | +0.7% | 169 | 36.1% | 0.46 | -2.2% |
| `alpha_10878_gsr_4h_gsr_ou_halflife_dn_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | -8.6% | -2.2% | 30.1% | -0.19 | -0.62 | 0.47 | +5.6% | 137 | 56.2% | 0.91 | +15.1% |
| `alpha_10881_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | short_only | +4.5% | +2.2% | 4.1% | 0.64 | 0.58 | 0.92 | +1.3% | 144 | 50.0% | 1.33 | -2.2% |
| `alpha_10892_gsr_4h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40` | GSR | 4h | long_only | +5.5% | +1.3% | 12.4% | 0.26 | -0.34 | 1.71 | +12.1% | 72 | 66.7% | 1.23 | +15.1% |
| `alpha_10905_gsr_15m_gp_ema20_min2_sub_eff_16_re_0_35_vp_ls_eod20` | GSR | 15m | long_short | +0.3% | +0.2% | 6.1% | 0.06 | -0.09 | 0.67 | +1.1% | 180 | 42.8% | 1.02 | -2.4% |
| `alpha_10906_gsr_1h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 1h | short_only | -5.1% | -2.6% | 15.7% | -0.43 | -0.58 | 0.10 | +0.2% | 297 | 55.6% | 0.88 | -2.1% |
| `alpha_10908_gsr_4h_gsr_ou_halflife_vp_48_1_9_0_2_2_0_45_0_hw48_l` | GSR | 4h | long_short | -3.3% | -0.8% | 12.1% | -0.11 | -0.28 | 0.25 | +1.6% | 119 | 48.7% | 0.93 | +15.1% |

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

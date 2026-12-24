# Alpha_mining — Alpha Mining Daily Summary (2026-12-24)

- **Generated (UTC):** `2026-12-24T00:37:30Z`
- **Models Tested Today:** `197` (`ETHUSDT`: 80, `NASDAQ`: 77, `XAUUSD`: 40) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `9564`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=9564` trials = `0.969741`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-24 — 197 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_9368_xauusd_30m_gp_ema20_add_max2_volr_12_4_0_5_lo_eod0` | XAUUSD | 30m | long_only | -12.6% | -4.4% | 31.6% | -0.41 | -0.31 | -0.58 | -8.4% | 222 | 48.2% | 0.84 | +77.9% |
| `alpha_9369_xauusd_4h_kalman_efficiency_trend_18_5_0_4_3_30_lo` | XAUUSD | 4h | long_only | +29.9% | +5.4% | 24.5% | 0.48 | 0.51 | 0.47 | +10.5% | 104 | 43.3% | 1.43 | +97.8% |
| `alpha_9370_xauusd_15m_comp_intraday_c_prev_day_h_agree_lo_eod21` | XAUUSD | 15m | long_only | -5.1% | -2.1% | 6.2% | -0.78 | -0.48 | -1.32 | -3.2% | 147 | 29.9% | 0.74 | +52.6% |
| `alpha_9371_xauusd_1d_gp_ema20_min2_add_wick_12_w_0_3_ls` | XAUUSD | 1d | long_short | -23.2% | -4.3% | 28.4% | -0.46 | -0.34 | -0.71 | -18.9% | 8 | 37.5% | 0.18 | +88.6% |
| `alpha_9372_xauusd_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre` | XAUUSD | 5m | long_short | -95.0% | -86.9% | 95.1% | -11.99 | -11.28 | -13.98 | -61.3% | 7,381 | 26.8% | 0.56 | +7.4% |
| `alpha_9373_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 4h | short_only | -1.9% | -0.4% | 11.2% | -0.04 | -0.20 | 0.13 | +1.0% | 68 | 47.1% | 0.97 | +97.8% |
| `alpha_9374_xauusd_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1` | XAUUSD | 15m | long_only | -14.2% | -6.1% | 14.3% | -1.65 | -1.35 | -2.20 | -7.9% | 171 | 40.9% | 0.54 | +52.6% |
| `alpha_9375_xauusd_1h_comp_heiken_ma_vwap_volum_dip_in_lo` | XAUUSD | 1h | long_only | -3.6% | -0.9% | 4.1% | -0.61 | -0.20 | -1.55 | -2.8% | 72 | 33.3% | 0.63 | +99.5% |
| `alpha_9376_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24_f` | XAUUSD | 5m | short_only | -7.1% | -4.9% | 7.6% | -1.70 | -1.77 | -1.68 | -1.4% | 76 | 34.2% | 0.52 | +7.4% |
| `alpha_9377_xauusd_30m_asymmetric_semivariance_24_0_42_momentum_l` | XAUUSD | 30m | long_only | +17.9% | +5.6% | 29.8% | 0.51 | 0.88 | -0.05 | -1.8% | 723 | 35.0% | 1.12 | +77.9% |
| `alpha_9378_xauusd_15m_asia_range_breakout_0_7_20_0_8_ls_eod20` | XAUUSD | 15m | long_short | -19.0% | -8.2% | 25.5% | -1.13 | -1.83 | 0.57 | +2.9% | 444 | 39.0% | 0.77 | +52.6% |
| `alpha_9379_xauusd_1h_kalman_efficiency_trend_18_3_0_25_3_30_ls` | XAUUSD | 1h | long_short | -12.2% | -3.2% | 33.5% | -0.09 | -0.42 | 0.34 | +6.9% | 512 | 33.0% | 0.97 | +99.5% |
| `alpha_9380_xauusd_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l` | XAUUSD | 5m | long_only | -14.5% | -10.1% | 23.7% | -1.03 | -1.50 | -0.03 | -0.4% | 424 | 33.2% | 0.85 | +7.4% |
| `alpha_9381_xauusd_1d_hurst_variance_regime_4_36_0_16_1_8_so` | XAUUSD | 1d | short_only | -41.2% | -8.5% | 41.2% | -1.04 | -0.78 | -1.52 | -23.9% | 102 | 39.2% | 0.45 | +88.6% |
| `alpha_9382_xauusd_30m_gp_ema20_min2_gt05_eff_8_re_0_3_ls_eod22` | XAUUSD | 30m | long_short | -10.1% | -3.5% | 22.3% | -0.16 | -0.79 | 0.53 | +8.8% | 1,075 | 38.9% | 0.97 | +77.9% |
| `alpha_9383_xauusd_5m_gp_ema20_min2_gt05_volr_6_2_0_5_lo` | XAUUSD | 5m | long_only | +0.8% | +0.6% | 0.6% | 1.08 | 1.14 | 1.06 | +0.1% | 7 | 57.1% | 5.00 | +7.4% |
| `alpha_9384_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_tre` | XAUUSD | 5m | short_only | -54.0% | -40.9% | 54.2% | -4.35 | -4.44 | -4.15 | -17.7% | 2,477 | 34.6% | 0.71 | +7.4% |
| `alpha_9385_xauusd_30m_vwap_volume_dislocation_20_1_6_1_25_thrust` | XAUUSD | 30m | long_short | -72.8% | -35.2% | 74.0% | -3.26 | -4.19 | -1.80 | -23.7% | 2,539 | 34.9% | 0.71 | +77.9% |
| `alpha_9386_xauusd_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10_t` | XAUUSD | 15m | long_only | -54.1% | -27.1% | 54.6% | -4.32 | -4.89 | -3.19 | -17.1% | 1,280 | 30.2% | 0.56 | +52.6% |
| `alpha_9387_xauusd_4h_comp_kalman_eff_ibs_revers_dip_in_so` | XAUUSD | 4h | short_only | -19.6% | -4.3% | 23.9% | -0.56 | -0.57 | -0.61 | -9.9% | 336 | 55.4% | 0.80 | +97.8% |
| `alpha_9388_xauusd_5m_session_gated_reversal_7_13_10_25_0_75_0_50` | XAUUSD | 5m | short_only | -23.7% | -16.8% | 23.8% | -4.85 | -5.08 | -4.48 | -8.2% | 431 | 29.5% | 0.33 | +7.4% |
| `alpha_9389_xauusd_30m_liquidity_sweep_reversal_16_0_28_16_lo` | XAUUSD | 30m | long_only | -4.2% | -1.4% | 30.4% | -0.02 | 0.58 | -0.78 | -15.2% | 934 | 54.2% | 0.99 | +77.9% |
| `alpha_9390_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_short | -25.9% | -11.5% | 26.3% | -1.68 | -1.49 | -2.19 | -10.2% | 180 | 40.0% | 0.54 | +52.6% |
| `alpha_9391_xauusd_15m_gp_ema20_min2_gt10_wick_12_0_3_ls` | XAUUSD | 15m | long_short | -42.9% | -20.3% | 44.6% | -2.23 | -2.60 | -1.40 | -10.4% | 545 | 48.6% | 0.61 | +52.6% |
| `alpha_9392_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0` | XAUUSD | 5m | long_only | -47.8% | -35.6% | 48.1% | -5.12 | -5.45 | -4.54 | -17.8% | 1,557 | 27.9% | 0.63 | +7.4% |
| `alpha_9393_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt` | XAUUSD | 1d | long_short | -7.5% | -1.3% | 29.8% | -0.09 | -0.18 | -0.03 | -2.6% | 18 | 44.4% | 0.72 | +88.6% |
| `alpha_9394_xauusd_30m_gp_ema20_min2_gt05_volr_12_0_35_so_eod20` | XAUUSD | 30m | short_only | -11.1% | -3.8% | 22.0% | -0.23 | -1.29 | 0.77 | +13.1% | 564 | 35.8% | 0.95 | +77.9% |
| `alpha_9395_xauusd_30m_kalman_efficiency_trend_12_5_0_55_3_30_so` | XAUUSD | 30m | short_only | -22.5% | -8.1% | 33.7% | -0.68 | -2.03 | 0.80 | +11.4% | 360 | 30.8% | 0.81 | +77.9% |
| `alpha_9396_xauusd_5m_comp_kalman_eff_session_ga_dip_in_ls_eod21` | XAUUSD | 5m | long_short | -2.2% | -1.5% | 3.2% | -1.21 | -1.05 | -1.51 | -1.0% | 62 | 9.7% | 0.44 | +7.4% |
| `alpha_9397_xauusd_4h_hurst_variance_regime_8_72_0_16_1_8_lo` | XAUUSD | 4h | long_only | -8.6% | -1.8% | 17.8% | -0.17 | -0.08 | -0.31 | -6.0% | 361 | 40.7% | 0.93 | +97.8% |
| `alpha_9398_xauusd_15m_gp_ema20_min2_ltm05_volr_6_0_45_so_eod21` | XAUUSD | 15m | short_only | -33.3% | -15.2% | 35.6% | -1.25 | -1.31 | -1.12 | -10.8% | 686 | 32.8% | 0.77 | +52.6% |
| `alpha_9399_xauusd_15m_comp_kalman_eff_liquidity_dip_in_so` | XAUUSD | 15m | short_only | -23.4% | -10.3% | 23.8% | -1.97 | -1.88 | -2.18 | -9.5% | 219 | 38.4% | 0.51 | +52.6% |
| `alpha_9400_xauusd_15m_asia_range_breakout_0_7_20_0_8_lo_eod20` | XAUUSD | 15m | long_only | -7.6% | -3.2% | 12.2% | -0.50 | -0.63 | -0.17 | -0.8% | 283 | 42.8% | 0.86 | +52.6% |
| `alpha_9401_xauusd_1h_gp_ema20_min2_sub_vsurge_12_0_5_lo` | XAUUSD | 1h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +99.5% |
| `alpha_9402_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l` | XAUUSD | 5m | long_short | -24.1% | -17.1% | 24.5% | -3.13 | -3.44 | -2.39 | -6.1% | 471 | 41.8% | 0.59 | +7.4% |
| `alpha_9403_xauusd_30m_asymmetric_semivariance_36_0_22_momentum_l` | XAUUSD | 30m | long_short | -11.0% | -3.8% | 49.2% | -0.08 | -1.50 | 1.84 | +55.2% | 1,467 | 31.5% | 0.98 | +77.9% |
| `alpha_9404_xauusd_30m_gp_min2_ema20_volr_6_24_sub_0_5_lo_eod0` | XAUUSD | 30m | long_only | +4.1% | +1.3% | 3.3% | 0.75 | 0.59 | 1.04 | +2.6% | 57 | 54.4% | 1.77 | +77.9% |
| `alpha_9405_xauusd_4h_gp_sub_ema20_ret_4_min2_add_0_5_lo` | XAUUSD | 4h | long_only | +7.5% | +1.5% | 2.2% | 0.58 | 0.80 | 0.94 | +6.6% | 9 | 55.6% | 4.47 | +97.8% |
| `alpha_9406_xauusd_15m_comp_kalman_eff_session_ga_dip_in_so_eod21` | XAUUSD | 15m | short_only | -0.7% | -0.3% | 1.0% | -1.03 | -1.07 | -1.19 | -0.1% | 6 | 16.7% | 0.04 | +52.6% |
| `alpha_9407_xauusd_1h_kalman_efficiency_trend_18_3_0_4_3_30_ls` | XAUUSD | 1h | long_short | -2.3% | -0.6% | 33.2% | 0.05 | -0.47 | 0.79 | +19.1% | 383 | 38.9% | 1.01 | +99.5% |
| `alpha_9408_ethusdt_30m_gp_ema20_min2_eff_8_sub_vsu_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -29.2% |
| `alpha_9409_ethusdt_4h_gp_ema20_min2_add_wick_12_w_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.7% |
| `alpha_9410_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_so_eod21` | ETHUSDT | 15m | short_only | -53.3% | -26.6% | 55.2% | -1.66 | -1.60 | -2.28 | -16.0% | 327 | 42.5% | 0.64 | -49.4% |
| `alpha_9411_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -25.5% | -9.3% | 47.0% | -0.36 | -0.57 | 0.12 | +0.2% | 272 | 41.2% | 0.90 | -29.2% |
| `alpha_9412_ethusdt_5m_gp_ema20_min2_fundz_42_gt05_0_3_ls_eod22` | ETHUSDT | 5m | long_short | -56.3% | -42.9% | 57.8% | -1.96 | -1.65 | -3.45 | -23.7% | 776 | 42.5% | 0.77 | -35.7% |
| `alpha_9413_ethusdt_15m_kalman_efficiency_trend_18_5_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -27.7% | -12.4% | 49.5% | -0.12 | 0.02 | -0.49 | -16.9% | 784 | 31.2% | 0.97 | -49.4% |
| `alpha_9414_ethusdt_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10` | ETHUSDT | 15m | long_only | -42.4% | -20.1% | 45.6% | -0.64 | -0.55 | -0.90 | -17.6% | 1,228 | 34.2% | 0.91 | -49.4% |
| `alpha_9415_ethusdt_1h_gp_ema20_min2_max2_fundz_42_0_3_ls` | ETHUSDT | 1h | long_short | -4.6% | -1.2% | 5.9% | -0.62 | 0.04 | -1.82 | -4.8% | 14 | 35.7% | 0.42 | +26.6% |
| `alpha_9416_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | ETHUSDT | 5m | short_only | -24.8% | -17.6% | 30.0% | -1.45 | -0.89 | -2.99 | -14.4% | 269 | 43.9% | 0.75 | -35.7% |
| `alpha_9417_ethusdt_5m_asymmetric_semivariance_36_0_32_momentum_s` | ETHUSDT | 5m | short_only | -82.2% | -69.0% | 84.2% | -2.88 | -3.06 | -2.42 | -27.8% | 1,520 | 32.5% | 0.75 | -35.7% |
| `alpha_9418_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 15m | long_only | -4.4% | -1.8% | 43.0% | 0.14 | 0.09 | 0.33 | +3.9% | 393 | 47.3% | 1.03 | -49.4% |
| `alpha_9419_ethusdt_1d_gp_ema20_min2_max2_ret_8_vo_0_3_ls` | ETHUSDT | 1d | long_short | +136.4% | +15.4% | 57.2% | 0.59 | 0.41 | 1.00 | +66.3% | 14 | 71.4% | 2.89 | +146.5% |
| `alpha_9420_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_ls` | ETHUSDT | 5m | long_short | -5.5% | -3.8% | 35.8% | 0.07 | -0.00 | 0.26 | +1.5% | 517 | 33.5% | 1.01 | -35.7% |
| `alpha_9421_ethusdt_15m_vwap_volume_dislocation_32_2_0_1_45_thrus` | ETHUSDT | 15m | long_only | -57.8% | -29.6% | 60.9% | -1.64 | -1.98 | -0.80 | -12.2% | 1,024 | 37.3% | 0.79 | -49.4% |
| `alpha_9422_ethusdt_30m_gp_ema20_min2_diff4_ret_32_0_35_so_eod20` | ETHUSDT | 30m | short_only | -33.9% | -12.8% | 54.4% | -0.37 | 0.31 | -2.07 | -40.2% | 567 | 39.5% | 0.93 | -29.2% |
| `alpha_9423_ethusdt_5m_liquidity_sweep_reversal_60_0_28_6_so` | ETHUSDT | 5m | short_only | -80.0% | -66.4% | 80.4% | -5.47 | -6.19 | -3.75 | -27.6% | 1,734 | 43.9% | 0.59 | -35.7% |
| `alpha_9424_ethusdt_15m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 15m | long_only | +8.9% | +3.5% | 4.6% | 0.56 | 0.49 | 0.85 | +7.0% | 50 | 50.0% | 1.79 | -49.4% |
| `alpha_9425_ethusdt_1h_hurst_variance_regime_4_96_0_2_2_0_so` | ETHUSDT | 1h | short_only | -73.3% | -28.1% | 78.2% | -1.40 | -1.87 | -0.60 | -20.2% | 948 | 37.9% | 0.74 | +26.6% |
| `alpha_9426_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_tr` | ETHUSDT | 5m | long_short | -99.2% | -96.3% | 99.3% | -8.89 | -7.78 | -11.86 | -83.5% | 5,080 | 37.3% | 0.65 | -35.7% |
| `alpha_9427_ethusdt_5m_kalman_efficiency_trend_18_8_0_55_3_30_ls` | ETHUSDT | 5m | long_short | -87.1% | -75.0% | 91.0% | -2.35 | -2.74 | -1.42 | -31.6% | 2,299 | 28.1% | 0.82 | -35.7% |
| `alpha_9428_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5` | ETHUSDT | 5m | short_only | -20.3% | -14.3% | 23.5% | -1.86 | -2.24 | -1.01 | -3.8% | 345 | 42.9% | 0.67 | -35.7% |
| `alpha_9429_ethusdt_30m_gp_ema20_min2_gt05_volr_8_3_0_5_lo` | ETHUSDT | 30m | long_only | +1.7% | +0.6% | 2.1% | 0.58 | 0.69 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | -29.2% |
| `alpha_9430_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_10` | ETHUSDT | 15m | long_short | -47.7% | -23.2% | 50.3% | -1.33 | -1.59 | -0.51 | -5.8% | 433 | 48.0% | 0.74 | -49.4% |
| `alpha_9431_ethusdt_15m_asymmetric_semivariance_36_0_42_contraria` | ETHUSDT | 15m | long_only | -81.6% | -49.7% | 84.7% | -1.71 | -1.72 | -1.75 | -32.4% | 710 | 55.9% | 0.73 | -49.4% |
| `alpha_9432_ethusdt_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5` | ETHUSDT | 5m | long_only | -73.0% | -58.9% | 73.9% | -5.14 | -5.70 | -4.10 | -30.0% | 1,117 | 31.4% | 0.58 | -35.7% |
| `alpha_9433_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | -24.3% | -6.7% | 36.7% | -0.44 | -0.88 | 0.13 | +0.8% | 122 | 52.5% | 0.78 | +26.6% |
| `alpha_9434_ethusdt_30m_gp_ema20_min2_mul_ret_8_vol_0_35_so_eod20` | ETHUSDT | 30m | short_only | -31.2% | -11.7% | 56.0% | -0.07 | -0.06 | -0.12 | -9.7% | 977 | 42.9% | 0.99 | -29.2% |
| `alpha_9435_ethusdt_30m_hurst_variance_regime_4_48_0_16_1_8_ls` | ETHUSDT | 30m | long_short | -99.8% | -86.6% | 99.8% | -4.33 | -4.53 | -3.84 | -79.5% | 4,954 | 39.7% | 0.71 | -29.2% |
| `alpha_9436_ethusdt_5m_comp_kalman_eff_session_ga_dip_in_lo_eod21` | ETHUSDT | 5m | long_only | -0.9% | -0.6% | 3.3% | -0.18 | 0.26 | -0.58 | -1.3% | 10 | 20.0% | 0.80 | -35.7% |
| `alpha_9437_ethusdt_5m_gp_ema20_min2_add_volr_8_32_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -35.7% |
| `alpha_9438_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 15m | long_short | +106.2% | +34.2% | 41.3% | 0.86 | 1.12 | 0.05 | -3.4% | 720 | 49.9% | 1.15 | -49.4% |
| `alpha_9439_ethusdt_15m_hurst_variance_regime_3_48_0_2_2_0_ls` | ETHUSDT | 15m | long_short | -99.9% | -94.1% | 99.9% | -7.28 | -6.73 | -8.96 | -88.9% | 6,036 | 34.5% | 0.59 | -49.4% |
| `alpha_9440_ethusdt_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | ETHUSDT | 5m | short_only | -79.1% | -65.4% | 80.6% | -3.67 | -3.40 | -4.55 | -38.8% | 1,786 | 31.3% | 0.74 | -35.7% |
| `alpha_9441_ethusdt_15m_kalman_efficiency_trend_18_5_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -12.1% | -5.1% | 45.6% | 0.06 | 0.18 | -0.26 | -10.7% | 649 | 32.7% | 1.01 | -49.4% |
| `alpha_9442_ethusdt_15m_asia_range_breakout_0_7_20_0_8_ls_eod20` | ETHUSDT | 15m | long_short | -0.5% | -0.2% | 14.0% | 0.00 | -0.33 | 0.22 | +1.4% | 58 | 37.9% | 1.00 | -49.4% |
| `alpha_9443_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 5m | short_only | -90.3% | -79.4% | 90.3% | -6.81 | -6.77 | -6.92 | -49.5% | 2,037 | 50.1% | 0.54 | -35.7% |
| `alpha_9444_ethusdt_30m_gp_ema20_min2_ret_32_sub_vo_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -29.2% |
| `alpha_9445_ethusdt_4h_gp_ema20_min2_fundz_21_sub_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.7% |
| `alpha_9446_ethusdt_15m_comp_daily_anch_prev_day_h_agree_so_eod21` | ETHUSDT | 15m | short_only | -7.3% | -3.0% | 16.7% | -0.54 | 0.04 | -2.55 | -7.4% | 122 | 44.3% | 0.81 | -49.4% |
| `alpha_9447_ethusdt_5m_liquidity_sweep_reversal_60_0_28_10_so` | ETHUSDT | 5m | short_only | -73.6% | -59.5% | 75.0% | -3.53 | -4.05 | -2.28 | -22.6% | 1,515 | 47.6% | 0.69 | -35.7% |
| `alpha_9448_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | ETHUSDT | 5m | long_short | +65.6% | +40.7% | 46.8% | 0.94 | 1.35 | -0.26 | -8.0% | 465 | 49.5% | 1.16 | -35.7% |
| `alpha_9449_ethusdt_15m_asymmetric_semivariance_60_0_42_contraria` | ETHUSDT | 15m | short_only | -68.0% | -37.1% | 73.0% | -1.03 | -1.13 | -0.76 | -19.6% | 369 | 53.7% | 0.73 | -49.4% |
| `alpha_9450_ethusdt_5m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 5m | long_only | +8.4% | +5.6% | 3.6% | 0.70 | 0.56 | 1.08 | +6.8% | 44 | 47.7% | 1.83 | -35.7% |
| `alpha_9451_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus` | ETHUSDT | 30m | short_only | -49.6% | -20.3% | 54.7% | -0.67 | -0.50 | -1.12 | -25.4% | 728 | 38.3% | 0.87 | -29.2% |
| `alpha_9452_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | ETHUSDT | 15m | short_only | -32.9% | -14.9% | 41.0% | -0.74 | -0.21 | -2.55 | -24.8% | 342 | 51.5% | 0.83 | -49.4% |
| `alpha_9453_ethusdt_1d_gp_ema20_min2_eff_8_gt05_re_0_3_ls` | ETHUSDT | 1d | long_short | -22.4% | -4.1% | 71.0% | 0.12 | -0.08 | 0.65 | +38.5% | 35 | 40.0% | 1.07 | +146.5% |
| `alpha_9454_ethusdt_15m_intraday_cvd_imbalance_0_13_21_16_1_6_14` | ETHUSDT | 15m | long_short | -38.0% | -17.7% | 54.1% | -0.29 | -0.20 | -0.61 | -15.7% | 1,894 | 35.7% | 0.97 | -49.4% |
| `alpha_9455_ethusdt_5m_hurst_variance_regime_3_36_0_16_1_8_ls` | ETHUSDT | 5m | long_short | -100.0% | -100.0% | 100.0% | -23.00 | -22.35 | -24.62 | -99.1% | 15,152 | 31.2% | 0.45 | -35.7% |
| `alpha_9456_ethusdt_30m_gp_ema20_min2_mul_ret_4_wic_0_45_so_eod21` | ETHUSDT | 30m | short_only | -50.6% | -20.9% | 61.0% | -0.55 | 0.03 | -2.42 | -44.9% | 742 | 40.0% | 0.90 | -29.2% |
| `alpha_9457_ethusdt_5m_kalman_efficiency_trend_28_3_0_25_3_30_ls` | ETHUSDT | 5m | long_short | -82.9% | -69.8% | 86.9% | -2.12 | -2.28 | -1.73 | -35.0% | 1,933 | 28.4% | 0.83 | -35.7% |
| `alpha_9458_ethusdt_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mea` | ETHUSDT | 5m | long_only | -52.4% | -39.6% | 59.6% | -1.92 | -2.05 | -1.58 | -14.6% | 489 | 63.0% | 0.67 | -35.7% |
| `alpha_9459_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 1h | short_only | -77.2% | -31.0% | 79.0% | -1.52 | -1.60 | -1.31 | -26.7% | 464 | 48.7% | 0.62 | +26.6% |
| `alpha_9460_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | ETHUSDT | 5m | long_short | +48.8% | +30.9% | 22.5% | 0.98 | 0.72 | 1.64 | +22.5% | 479 | 36.1% | 1.16 | -35.7% |
| `alpha_9461_ethusdt_5m_asymmetric_semivariance_36_0_22_momentum_l` | ETHUSDT | 5m | long_only | -87.9% | -76.1% | 90.1% | -3.00 | -3.18 | -2.56 | -41.2% | 2,017 | 30.6% | 0.75 | -35.7% |
| `alpha_9462_ethusdt_15m_gp_ema20_min2_ret_16_sub_ef_0_5_lo_eod0` | ETHUSDT | 15m | long_only | -1.4% | -0.6% | 16.7% | 0.01 | -0.00 | 0.06 | -0.0% | 113 | 38.9% | 1.01 | -49.4% |
| `alpha_9463_ethusdt_15m_gp_ema20_min2_sub_eff_32_vo_0_3_ls` | ETHUSDT | 15m | long_short | +23.0% | +8.8% | 30.2% | 0.60 | 1.35 | -2.34 | -16.6% | 109 | 50.5% | 1.34 | -49.4% |
| `alpha_9464_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | short_only | -92.8% | -83.1% | 92.8% | -7.36 | -6.30 | -10.35 | -62.6% | 2,396 | 25.2% | 0.62 | -35.7% |
| `alpha_9465_ethusdt_1h_hurst_variance_regime_6_36_0_12_1_6_so` | ETHUSDT | 1h | short_only | -84.9% | -37.7% | 88.9% | -1.27 | -1.71 | -0.29 | -17.1% | 1,769 | 43.5% | 0.82 | +26.6% |
| `alpha_9466_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5` | ETHUSDT | 5m | long_short | -36.0% | -26.1% | 39.1% | -2.46 | -2.27 | -2.90 | -14.5% | 690 | 45.5% | 0.70 | -35.7% |
| `alpha_9467_ethusdt_30m_hurst_variance_regime_4_48_0_2_2_0_ls` | ETHUSDT | 30m | long_short | -99.1% | -78.8% | 99.2% | -3.63 | -3.82 | -3.21 | -72.2% | 4,051 | 38.5% | 0.73 | -29.2% |
| `alpha_9468_ethusdt_15m_comp_intraday_c_prev_day_h_agree_lo_eod21` | ETHUSDT | 15m | long_only | -8.6% | -3.6% | 15.5% | -0.45 | -0.52 | -0.26 | -1.4% | 186 | 39.2% | 0.87 | -49.4% |
| `alpha_9469_ethusdt_15m_vwap_volume_dislocation_32_2_0_1_45_thrus` | ETHUSDT | 15m | long_only | -58.8% | -30.2% | 61.8% | -1.35 | -1.54 | -0.84 | -14.9% | 951 | 38.7% | 0.82 | -49.4% |
| `alpha_9470_ethusdt_30m_gp_ema20_min2_ema20_wick_4_0_3_ls_eod22` | ETHUSDT | 30m | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -29.2% |
| `alpha_9471_ethusdt_30m_gp_ema20_min2_ema20_ret_32_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -29.2% |
| `alpha_9472_ethusdt_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_t` | ETHUSDT | 15m | short_only | -24.0% | -10.5% | 43.4% | -0.19 | 0.17 | -1.47 | -23.8% | 1,147 | 35.9% | 0.98 | -49.4% |
| `alpha_9473_ethusdt_15m_kalman_efficiency_trend_18_5_0_55_3_30_lo` | ETHUSDT | 15m | long_only | +6.6% | +2.6% | 35.7% | 0.25 | 0.21 | 0.37 | +5.3% | 540 | 32.6% | 1.05 | -49.4% |
| `alpha_9474_ethusdt_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 5m | long_only | -24.6% | -17.4% | 24.9% | -2.36 | -2.44 | -2.18 | -6.5% | 194 | 43.8% | 0.56 | -35.7% |
| `alpha_9475_ethusdt_5m_liquidity_sweep_reversal_60_0_28_16_so` | ETHUSDT | 5m | short_only | -73.7% | -59.6% | 74.7% | -3.01 | -3.30 | -2.34 | -27.2% | 1,333 | 49.7% | 0.72 | -35.7% |
| `alpha_9476_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_10` | ETHUSDT | 15m | short_only | -24.3% | -10.7% | 29.1% | -0.85 | -0.74 | -1.40 | -8.1% | 220 | 47.7% | 0.76 | -49.4% |
| `alpha_9477_ethusdt_1h_gp_ema20_min2_diff4_wick_12_0_3_ls` | ETHUSDT | 1h | long_short | -42.4% | -12.9% | 52.5% | -0.43 | -0.47 | -0.33 | -10.7% | 220 | 52.3% | 0.86 | +26.6% |
| `alpha_9478_ethusdt_5m_asia_range_breakout_0_7_20_1_8_ls_eod20` | ETHUSDT | 5m | long_short | +14.1% | +9.3% | 23.9% | 0.47 | 0.66 | 0.06 | -0.8% | 236 | 41.1% | 1.12 | -35.7% |
| `alpha_9479_ethusdt_15m_asymmetric_semivariance_60_0_22_contraria` | ETHUSDT | 15m | long_only | -72.9% | -41.1% | 82.3% | -0.98 | -0.89 | -1.28 | -30.8% | 635 | 58.7% | 0.81 | -49.4% |
| `alpha_9480_ethusdt_30m_gp_ema20_mul_ret_32_wick_4_0_35_so_eod20` | ETHUSDT | 30m | short_only | +1.4% | +0.5% | 0.8% | 0.62 | 0.69 | 1.05 | +0.1% | 2 | 100.0% | 999.00 | -29.2% |
| `alpha_9481_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus` | ETHUSDT | 30m | short_only | -45.9% | -18.5% | 54.0% | -0.47 | -0.43 | -0.61 | -17.8% | 607 | 38.9% | 0.91 | -29.2% |
| `alpha_9482_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 15m | long_short | -65.2% | -34.9% | 65.6% | -2.34 | -2.12 | -3.17 | -27.8% | 628 | 42.2% | 0.66 | -49.4% |
| `alpha_9483_ethusdt_4h_gp_ema20_max2_mul_fundz_42_0_5_lo` | ETHUSDT | 4h | long_only | +3.5% | +0.7% | 6.1% | 0.18 | -0.24 | 0.43 | +4.5% | 2 | 50.0% | 4.53 | -61.7% |
| `alpha_9484_ethusdt_5m_comp_kalman_eff_liquidity_dip_in_lo_eod21` | ETHUSDT | 5m | long_only | -44.9% | -33.3% | 48.7% | -3.35 | -4.03 | -1.62 | -7.8% | 526 | 42.2% | 0.62 | -35.7% |
| `alpha_9485_ethusdt_5m_kalman_efficiency_trend_28_3_0_4_3_30_ls` | ETHUSDT | 5m | long_short | -62.3% | -48.4% | 70.2% | -1.21 | -1.56 | -0.41 | -12.1% | 1,411 | 31.0% | 0.88 | -35.7% |
| `alpha_9486_ethusdt_15m_asia_range_breakout_0_7_20_0_8_so_eod20` | ETHUSDT | 15m | short_only | -11.3% | -4.8% | 13.4% | -1.71 | -1.37 | -2.38 | -5.6% | 24 | 12.5% | 0.21 | -49.4% |
| `alpha_9487_ethusdt_1h_hurst_variance_regime_6_36_0_16_1_8_so` | ETHUSDT | 1h | short_only | -81.1% | -34.1% | 82.2% | -1.24 | -1.57 | -0.53 | -22.8% | 1,555 | 42.4% | 0.83 | +26.6% |
| `alpha_9488_nasdaq_5m_gp_ema20_min2_fundz_42_max2_0_45_so_eod21` | NASDAQ | 5m | short_only | -9.6% | -13.2% | 17.3% | -1.68 | -4.51 | 3.50 | +7.1% | 184 | 34.8% | 0.74 | +14.0% |
| `alpha_9489_nasdaq_4h_gp_ema20_min2_max2_vsurge_1_0_45_so` | NASDAQ | 4h | short_only | +0.4% | +0.6% | 8.4% | 0.12 | -0.59 | 0.80 | +3.9% | 11 | 63.6% | 1.08 | +14.1% |
| `alpha_9490_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1` | NASDAQ | 15m | short_only | -10.0% | -13.7% | 10.8% | -2.57 | -2.00 | -3.90 | -4.7% | 88 | 37.5% | 0.52 | +14.1% |
| `alpha_9491_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 30m | short_only | -10.0% | -13.8% | 14.0% | -1.92 | -3.38 | 1.19 | +2.0% | 65 | 33.9% | 0.57 | +13.9% |
| `alpha_9492_nasdaq_30m_gp_ema20_min2_mul_ret_32_vo_0_3_ls_eod22` | NASDAQ | 30m | long_short | -10.9% | -14.9% | 11.7% | -2.80 | -3.08 | -2.18 | -2.8% | 62 | 29.0% | 0.40 | +13.9% |
| `alpha_9493_nasdaq_1d_gp_ema20_min2_ltm05_fundz_9_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +14.3% |
| `alpha_9494_nasdaq_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10_t` | NASDAQ | 15m | short_only | -38.7% | -49.6% | 38.9% | -5.23 | -6.45 | -3.94 | -14.0% | 401 | 21.9% | 0.49 | +14.1% |
| `alpha_9495_nasdaq_1h_hurst_variance_regime_6_72_0_2_2_0_so` | NASDAQ | 1h | short_only | -24.9% | -33.0% | 25.1% | -4.06 | -3.24 | -5.66 | -13.3% | 205 | 34.1% | 0.46 | +13.9% |
| `alpha_9496_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_dr` | NASDAQ | 5m | short_only | -2.1% | -3.0% | 7.8% | -0.16 | 0.43 | -0.79 | -3.8% | 72 | 48.6% | 0.96 | +14.0% |
| `alpha_9497_nasdaq_5m_asymmetric_semivariance_36_0_22_momentum_so` | NASDAQ | 5m | short_only | -66.0% | -77.9% | 66.3% | -7.75 | -10.70 | -4.73 | -24.4% | 934 | 20.9% | 0.43 | +14.0% |
| `alpha_9498_nasdaq_15m_asia_range_breakout_0_7_20_1_2_ls_eod20` | NASDAQ | 15m | long_short | -18.5% | -24.9% | 20.8% | -1.92 | -2.41 | -0.87 | -3.0% | 214 | 36.5% | 0.73 | +14.1% |
| `alpha_9499_nasdaq_15m_kalman_efficiency_trend_40_3_0_25_3_30_ls` | NASDAQ | 15m | long_short | -25.5% | -33.8% | 31.1% | -2.11 | -3.03 | -0.27 | -1.6% | 258 | 29.8% | 0.72 | +14.1% |
| `alpha_9500_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l` | NASDAQ | 5m | long_only | -19.2% | -25.8% | 27.2% | -2.58 | -4.49 | 0.10 | +0.1% | 221 | 27.1% | 0.68 | +14.0% |
| `alpha_9501_nasdaq_5m_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 5m | short_only | -63.3% | -75.4% | 63.4% | -13.00 | -15.99 | -8.65 | -22.0% | 1,014 | 25.2% | 0.29 | +14.0% |
| `alpha_9502_nasdaq_30m_gp_ema20_min2_ret_4_sub_vol_0_5_lo_eod0` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +13.9% |
| `alpha_9503_nasdaq_30m_gp_ema20_min2_gt10_wick_1_s_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +13.9% |
| `alpha_9504_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_so_eod21` | NASDAQ | 15m | short_only | -4.6% | -6.4% | 7.0% | -1.47 | -1.14 | -2.04 | -2.8% | 74 | 39.2% | 0.65 | +14.1% |
| `alpha_9505_nasdaq_15m_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 15m | long_short | -49.8% | -61.8% | 51.2% | -6.35 | -7.96 | -4.49 | -17.9% | 567 | 28.8% | 0.50 | +14.1% |
| `alpha_9506_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_tre` | NASDAQ | 5m | long_short | -87.1% | -94.3% | 87.1% | -19.14 | -22.57 | -14.24 | -43.3% | 2,144 | 24.5% | 0.35 | +14.0% |
| `alpha_9507_nasdaq_5m_comp_heiken_ma_liquidity_dip_in_lo` | NASDAQ | 5m | long_only | -35.3% | -45.6% | 36.0% | -11.19 | -11.69 | -10.05 | -11.1% | 468 | 20.7% | 0.26 | +14.0% |
| `alpha_9508_nasdaq_5m_session_gated_reversal_7_13_10_25_0_75_0_50` | NASDAQ | 5m | short_only | -12.8% | -17.5% | 13.0% | -6.42 | -7.89 | -3.29 | -2.2% | 187 | 31.0% | 0.29 | +14.0% |
| `alpha_9509_nasdaq_1h_gp_ema20_min2_add_fundz_21_0_3_ls` | NASDAQ | 1h | long_short | -23.1% | -30.7% | 28.2% | -2.25 | -3.82 | 1.04 | +3.5% | 84 | 30.9% | 0.58 | +13.9% |
| `alpha_9510_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | NASDAQ | 15m | long_short | -5.6% | -7.8% | 8.2% | -1.71 | -0.06 | -4.18 | -5.5% | 94 | 46.8% | 0.67 | +14.1% |
| `alpha_9511_nasdaq_15m_asymmetric_semivariance_24_0_42_contrarian` | NASDAQ | 15m | short_only | -38.0% | -48.8% | 39.0% | -4.49 | -5.42 | -3.02 | -11.2% | 394 | 35.0% | 0.51 | +14.1% |
| `alpha_9512_nasdaq_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5_1` | NASDAQ | 5m | long_only | -25.8% | -34.1% | 25.9% | -8.20 | -9.51 | -7.10 | -10.0% | 289 | 23.5% | 0.31 | +14.0% |
| `alpha_9513_nasdaq_30m_hurst_variance_regime_8_72_0_2_2_0_lo` | NASDAQ | 30m | long_only | -38.3% | -49.1% | 40.8% | -5.32 | -4.44 | -7.04 | -21.3% | 390 | 30.0% | 0.45 | +13.9% |
| `alpha_9514_nasdaq_30m_gp_ema20_min2_ema8_wick_4_s_0_5_lo_eod0` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +13.9% |
| `alpha_9515_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | -3.7% | -5.1% | 5.6% | -1.38 | -2.16 | 0.24 | +0.2% | 39 | 35.9% | 0.66 | +13.9% |
| `alpha_9516_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_16_2` | NASDAQ | 15m | short_only | -11.6% | -15.8% | 12.6% | -2.70 | -2.24 | -3.83 | -5.0% | 108 | 36.1% | 0.53 | +14.1% |
| `alpha_9517_nasdaq_5m_kalman_efficiency_trend_28_8_0_4_3_30_so` | NASDAQ | 5m | short_only | -47.6% | -59.6% | 48.4% | -5.36 | -9.31 | -0.88 | -4.8% | 497 | 20.5% | 0.49 | +14.0% |
| `alpha_9518_nasdaq_5m_intraday_cvd_imbalance_0_13_21_12_1_4_10_tr` | NASDAQ | 5m | long_short | -90.0% | -96.0% | 90.1% | -21.17 | -22.28 | -19.57 | -52.6% | 2,134 | 19.4% | 0.31 | +14.0% |
| `alpha_9519_nasdaq_15m_hurst_variance_regime_3_48_0_16_1_8_lo` | NASDAQ | 15m | long_only | -68.1% | -79.8% | 68.4% | -12.04 | -15.68 | -8.12 | -27.2% | 1,217 | 21.3% | 0.33 | +14.1% |
| `alpha_9520_nasdaq_15m_asia_range_breakout_0_7_20_0_8_so_eod20` | NASDAQ | 15m | short_only | -14.6% | -19.8% | 16.2% | -2.57 | -2.90 | -1.78 | -3.2% | 91 | 29.7% | 0.52 | +14.1% |
| `alpha_9521_nasdaq_1d_gp_ema20_min2_ema8_wick_12_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +14.3% |
| `alpha_9522_nasdaq_5m_comp_kalman_eff_session_ga_dip_in_lo_eod21` | NASDAQ | 5m | long_only | -0.6% | -0.9% | 0.8% | -1.02 | -0.96 | -2.16 | -0.1% | 7 | 14.3% | 0.46 | +14.0% |
| `alpha_9523_nasdaq_5m_liquidity_sweep_reversal_40_0_28_16_so` | NASDAQ | 5m | short_only | -59.0% | -71.3% | 59.3% | -10.27 | -12.07 | -7.48 | -21.1% | 858 | 29.5% | 0.35 | +14.0% |
| `alpha_9524_nasdaq_30m_gp_ema20_min2_sub_ret_32_wi_0_3_ls_eod22` | NASDAQ | 30m | long_short | -12.7% | -17.3% | 15.7% | -1.35 | -2.64 | 0.07 | -0.1% | 160 | 34.4% | 0.73 | +13.9% |
| `alpha_9525_nasdaq_4h_gp_ema20_min2_add_fundz_9_r_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +14.1% |
| `alpha_9526_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 15m | short_only | -0.5% | -0.7% | 6.4% | 0.01 | 0.32 | -0.30 | -1.7% | 66 | 50.0% | 1.00 | +14.1% |
| `alpha_9527_nasdaq_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -9.0% | -12.4% | 17.3% | -1.85 | -4.82 | 1.80 | +3.7% | 69 | 33.3% | 0.60 | +13.9% |
| `alpha_9528_nasdaq_5m_prev_day_hl_intraday_13_21_sweep_fade_10_1` | NASDAQ | 5m | long_short | -20.0% | -26.8% | 20.0% | -4.01 | -2.78 | -6.09 | -14.0% | 145 | 33.8% | 0.36 | +14.0% |
| `alpha_9529_nasdaq_15m_kalman_efficiency_trend_40_3_0_4_3_30_ls` | NASDAQ | 15m | long_short | -14.4% | -19.5% | 24.7% | -1.19 | -1.82 | -0.01 | -0.5% | 195 | 31.3% | 0.80 | +14.1% |
| `alpha_9530_nasdaq_5m_asia_range_breakout_0_7_20_0_8_lo_eod20` | NASDAQ | 5m | long_only | -9.6% | -13.2% | 18.5% | -1.51 | -1.85 | -0.67 | -1.3% | 126 | 34.9% | 0.72 | +14.0% |
| `alpha_9531_nasdaq_5m_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 5m | long_only | -99.8% | -100.0% | 99.8% | -62.57 | -68.20 | -55.35 | -82.3% | 6,406 | 8.6% | 0.07 | +14.0% |
| `alpha_9532_nasdaq_15m_intraday_cvd_imbalance_0_13_21_16_1_6_14_t` | NASDAQ | 15m | short_only | -36.4% | -46.9% | 36.7% | -4.89 | -5.42 | -4.14 | -13.2% | 309 | 19.7% | 0.46 | +14.1% |
| `alpha_9533_nasdaq_1h_hurst_variance_regime_6_96_0_12_1_6_so` | NASDAQ | 1h | short_only | -13.8% | -18.8% | 14.5% | -1.47 | -0.80 | -2.59 | -9.5% | 257 | 38.9% | 0.77 | +13.9% |
| `alpha_9534_nasdaq_15m_comp_intraday_c_prev_day_h_agree_lo_eod21` | NASDAQ | 15m | long_only | -7.5% | -10.4% | 7.6% | -3.23 | -3.09 | -3.53 | -2.9% | 61 | 31.1% | 0.42 | +14.1% |
| `alpha_9535_nasdaq_5m_asymmetric_semivariance_36_0_22_momentum_ls` | NASDAQ | 5m | long_short | -88.1% | -94.9% | 88.5% | -12.36 | -15.15 | -9.16 | -47.0% | 2,077 | 20.3% | 0.43 | +14.0% |
| `alpha_9536_nasdaq_30m_gp_ema20_sub_ltm05_eff_8_wi_0_5_lo_eod0` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +13.9% |
| `alpha_9537_nasdaq_15m_gp_ema20_min2_ltm05_wick_4_0_3_ls` | NASDAQ | 15m | long_short | -27.8% | -36.6% | 28.7% | -4.04 | -5.80 | -1.90 | -6.1% | 216 | 34.7% | 0.48 | +14.1% |
| `alpha_9538_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_ls` | NASDAQ | 5m | long_short | -17.1% | -23.1% | 22.8% | -1.87 | -3.84 | 0.63 | +2.2% | 253 | 26.9% | 0.76 | +14.0% |
| `alpha_9539_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | -0.6% | -0.8% | 6.6% | -0.12 | -2.32 | 3.09 | +4.7% | 38 | 42.1% | 0.96 | +13.9% |
| `alpha_9540_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_tre` | NASDAQ | 5m | short_only | -65.4% | -77.4% | 65.6% | -13.72 | -16.16 | -9.42 | -21.9% | 1,061 | 24.3% | 0.37 | +14.0% |
| `alpha_9541_nasdaq_30m_hurst_variance_regime_8_96_0_12_1_6_lo` | NASDAQ | 30m | long_only | -36.9% | -47.5% | 38.7% | -4.55 | -3.48 | -6.67 | -20.8% | 474 | 35.2% | 0.56 | +13.9% |
| `alpha_9542_nasdaq_15m_gp_ema20_min2_ema8_wick_12_0_5_lo_eod0` | NASDAQ | 15m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +14.1% |
| `alpha_9543_nasdaq_15m_asymmetric_semivariance_36_0_22_contrarian` | NASDAQ | 15m | short_only | -39.0% | -49.9% | 40.0% | -3.98 | -6.17 | -1.27 | -6.6% | 354 | 40.1% | 0.54 | +14.1% |
| `alpha_9544_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | NASDAQ | 5m | long_short | -70.1% | -81.6% | 70.3% | -15.95 | -18.68 | -12.48 | -30.6% | 1,048 | 17.8% | 0.28 | +14.0% |
| `alpha_9545_nasdaq_5m_kalman_efficiency_trend_18_5_0_55_3_30_ls` | NASDAQ | 5m | long_short | -74.8% | -85.5% | 75.1% | -9.90 | -12.58 | -6.18 | -28.1% | 1,196 | 20.3% | 0.44 | +14.0% |
| `alpha_9546_nasdaq_5m_session_gated_reversal_7_13_14_28_0_72_0_50` | NASDAQ | 5m | short_only | -12.8% | -17.4% | 12.9% | -6.95 | -8.54 | -4.04 | -2.7% | 160 | 23.1% | 0.23 | +14.0% |
| `alpha_9547_nasdaq_1h_gp_ema20_min2_ema20_ret_16_0_3_ls` | NASDAQ | 1h | long_short | -7.9% | -10.9% | 11.0% | -0.75 | -1.67 | 0.70 | +2.3% | 43 | 34.9% | 0.72 | +13.9% |
| `alpha_9548_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_16_2` | NASDAQ | 15m | long_short | -23.8% | -31.6% | 25.2% | -3.89 | -2.86 | -5.83 | -13.7% | 177 | 37.3% | 0.49 | +14.1% |
| `alpha_9549_nasdaq_5m_vwap_volume_dislocation_20_2_0_1_45_absorpt` | NASDAQ | 5m | long_only | -18.8% | -25.2% | 18.8% | -7.11 | -7.73 | -6.91 | -7.9% | 228 | 28.9% | 0.27 | +14.0% |
| `alpha_9550_nasdaq_30m_gp_min2_gt10_volr_8_32_min2_0_45_so_eod21` | NASDAQ | 30m | short_only | -44.4% | -56.0% | 44.8% | -5.44 | -7.87 | -2.09 | -8.6% | 385 | 23.6% | 0.46 | +13.9% |
| `alpha_9551_nasdaq_5m_hurst_variance_regime_3_48_0_12_1_6_lo` | NASDAQ | 5m | long_only | -98.8% | -99.8% | 98.8% | -39.19 | -46.19 | -32.50 | -76.6% | 4,436 | 13.2% | 0.14 | +14.0% |
| `alpha_9552_nasdaq_15m_intraday_cvd_imbalance_0_13_21_16_1_6_14_t` | NASDAQ | 15m | long_short | -55.4% | -67.7% | 55.9% | -7.01 | -7.36 | -6.42 | -22.3% | 609 | 24.5% | 0.47 | +14.1% |
| `alpha_9553_nasdaq_4h_gp_ema20_min2_ret_32_sub_re_0_45_so` | NASDAQ | 4h | short_only | -5.3% | -7.3% | 8.8% | -0.29 | -0.85 | 0.30 | +1.0% | 17 | 41.2% | 0.76 | +14.1% |
| `alpha_9554_nasdaq_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24_f` | NASDAQ | 5m | long_only | -2.9% | -4.0% | 3.9% | -2.14 | -1.48 | -3.66 | -1.5% | 29 | 37.9% | 0.41 | +14.0% |
| `alpha_9555_nasdaq_15m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 15m | long_short | -24.3% | -32.3% | 24.9% | -4.97 | -5.36 | -4.25 | -7.7% | 310 | 28.7% | 0.52 | +14.1% |
| `alpha_9556_nasdaq_15m_asia_range_breakout_0_7_20_1_2_so_eod20` | NASDAQ | 15m | short_only | -20.1% | -27.0% | 22.1% | -2.61 | -3.60 | -0.80 | -2.5% | 122 | 32.0% | 0.57 | +14.1% |
| `alpha_9557_nasdaq_5m_liquidity_sweep_reversal_40_0_38_6_so` | NASDAQ | 5m | short_only | -62.0% | -74.2% | 62.2% | -14.51 | -18.93 | -8.97 | -20.9% | 1,017 | 19.7% | 0.22 | +14.0% |
| `alpha_9558_nasdaq_5m_comp_kalman_eff_liquidity_dip_in_lo_eod21` | NASDAQ | 5m | long_only | -23.2% | -30.9% | 23.2% | -8.22 | -8.45 | -8.11 | -9.1% | 255 | 27.4% | 0.28 | +14.0% |
| `alpha_9559_nasdaq_15m_kalman_efficiency_trend_40_3_0_55_3_30_ls` | NASDAQ | 15m | long_short | -7.0% | -9.7% | 15.7% | -0.56 | -0.67 | -0.38 | -1.9% | 151 | 33.8% | 0.88 | +14.1% |
| `alpha_9560_nasdaq_30m_gp_min2_mul_eff_16_volr_12_0_3_ls_eod22` | NASDAQ | 30m | long_short | -75.1% | -85.7% | 75.2% | -10.72 | -13.71 | -7.31 | -32.0% | 1,135 | 20.9% | 0.38 | +13.9% |
| `alpha_9561_nasdaq_30m_gp_ema20_min2_max2_ret_32_r_0_5_lo` | NASDAQ | 30m | long_only | -4.3% | -6.0% | 14.8% | -0.57 | 0.73 | -3.42 | -7.4% | 78 | 30.8% | 0.84 | +13.9% |
| `alpha_9562_nasdaq_15m_comp_daily_anch_prev_day_h_agree_so_eod21` | NASDAQ | 15m | short_only | -7.4% | -10.2% | 7.8% | -3.83 | -4.39 | -2.66 | -1.7% | 53 | 20.8% | 0.23 | +14.1% |
| `alpha_9563_nasdaq_5m_comp_heiken_ma_ibs_revers_dip_in_so` | NASDAQ | 5m | short_only | -99.6% | -100.0% | 99.6% | -59.99 | -60.18 | -59.54 | -81.4% | 5,431 | 12.3% | 0.10 | +14.0% |
| `alpha_9564_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_ls` | NASDAQ | 5m | long_short | -20.3% | -27.2% | 26.7% | -2.33 | -4.59 | 0.32 | +0.9% | 248 | 27.0% | 0.71 | +14.0% |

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
| **#8** | `alpha_9488_nasdaq_5m_gp_ema20_min2_fundz_42_max2_0_45_so_eod21` | NASDAQ | 5m | 3.50 | +7.1% | 17.3% | 184 | 0.00 | `2026-12-24` |
| **#9** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_9383_xauusd_5m_gp_ema20_min2_gt05_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_9480_ethusdt_30m_gp_ema20_mul_ret_32_wick_4_0_35_so_eod20`: เหตุผล `TRADES_LT_30`
- `alpha_9419_ethusdt_1d_gp_ema20_min2_max2_ret_8_vo_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_9405_xauusd_4h_gp_sub_ema20_ret_4_min2_add_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_9489_nasdaq_4h_gp_ema20_min2_max2_vsurge_1_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_9453_ethusdt_1d_gp_ema20_min2_eff_8_gt05_re_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_9483_ethusdt_4h_gp_ema20_max2_mul_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_9553_nasdaq_4h_gp_ema20_min2_ret_32_sub_re_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_9524_nasdaq_30m_gp_ema20_min2_sub_ret_32_wi_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_9478_ethusdt_5m_asia_range_breakout_0_7_20_1_8_ls_eod20`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_9462_ethusdt_15m_gp_ema20_min2_ret_16_sub_ef_0_5_lo_eod0`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_9438_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_9401_xauusd_1h_gp_ema20_min2_sub_vsurge_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9408_ethusdt_30m_gp_ema20_min2_eff_8_sub_vsu_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9409_ethusdt_4h_gp_ema20_min2_add_wick_12_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9437_ethusdt_5m_gp_ema20_min2_add_volr_8_32_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9444_ethusdt_30m_gp_ema20_min2_ret_32_sub_vo_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9445_ethusdt_4h_gp_ema20_min2_fundz_21_sub_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9470_ethusdt_30m_gp_ema20_min2_ema20_wick_4_0_3_ls_eod22`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9471_ethusdt_30m_gp_ema20_min2_ema20_ret_32_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9493_nasdaq_1d_gp_ema20_min2_ltm05_fundz_9_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9502_nasdaq_30m_gp_ema20_min2_ret_4_sub_vol_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9503_nasdaq_30m_gp_ema20_min2_gt10_wick_1_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9514_nasdaq_30m_gp_ema20_min2_ema8_wick_4_s_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9521_nasdaq_1d_gp_ema20_min2_ema8_wick_12_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9525_nasdaq_4h_gp_ema20_min2_add_fundz_9_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9536_nasdaq_30m_gp_ema20_sub_ltm05_eff_8_wi_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9542_nasdaq_15m_gp_ema20_min2_ema8_wick_12_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9429_ethusdt_30m_gp_ema20_min2_gt05_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9529_nasdaq_15m_kalman_efficiency_trend_40_3_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9393_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9380_xauusd_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9377_xauusd_30m_asymmetric_semivariance_24_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9434_ethusdt_30m_gp_ema20_min2_mul_ret_8_vol_0_35_so_eod20`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9400_xauusd_15m_asia_range_breakout_0_7_20_0_8_lo_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9448_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9468_ethusdt_15m_comp_intraday_c_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9441_ethusdt_15m_kalman_efficiency_trend_18_5_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9499_nasdaq_15m_kalman_efficiency_trend_40_3_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9465_ethusdt_1h_hurst_variance_regime_6_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9526_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9397_xauusd_4h_hurst_variance_regime_8_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9477_ethusdt_1h_gp_ema20_min2_diff4_wick_12_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9559_nasdaq_15m_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9485_ethusdt_5m_kalman_efficiency_trend_28_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9413_ethusdt_15m_kalman_efficiency_trend_18_5_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9430_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_10`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9487_ethusdt_1h_hurst_variance_regime_6_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9368_xauusd_30m_gp_ema20_add_max2_volr_12_4_0_5_lo_eod0`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9436_ethusdt_5m_comp_kalman_eff_session_ga_dip_in_lo_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9425_ethusdt_1h_hurst_variance_regime_4_96_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9481_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9454_ethusdt_15m_intraday_cvd_imbalance_0_13_21_16_1_6_14`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9387_xauusd_4h_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9530_nasdaq_5m_asia_range_breakout_0_7_20_0_8_lo_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9371_xauusd_1d_gp_ema20_min2_add_wick_12_w_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9449_ethusdt_15m_asymmetric_semivariance_60_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9389_xauusd_30m_liquidity_sweep_reversal_16_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9496_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_dr`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9421_ethusdt_15m_vwap_volume_dislocation_32_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9556_nasdaq_15m_asia_range_breakout_0_7_20_1_2_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9469_ethusdt_15m_vwap_volume_dislocation_32_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9498_nasdaq_15m_asia_range_breakout_0_7_20_1_2_ls_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9517_nasdaq_5m_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9414_ethusdt_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9428_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9451_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9398_xauusd_15m_gp_ema20_min2_ltm05_volr_6_0_45_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9406_xauusd_15m_comp_kalman_eff_session_ga_dip_in_so_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9543_nasdaq_15m_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9479_ethusdt_15m_asymmetric_semivariance_60_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9459_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9370_xauusd_15m_comp_intraday_c_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9476_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_10`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9391_xauusd_15m_gp_ema20_min2_gt10_wick_12_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9427_ethusdt_5m_kalman_efficiency_trend_18_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9472_ethusdt_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_t`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9396_xauusd_5m_comp_kalman_eff_session_ga_dip_in_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9381_xauusd_1d_hurst_variance_regime_4_36_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9375_xauusd_1h_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9458_ethusdt_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9484_ethusdt_5m_comp_kalman_eff_liquidity_dip_in_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9376_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9457_ethusdt_5m_kalman_efficiency_trend_28_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9431_ethusdt_15m_asymmetric_semivariance_36_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9520_nasdaq_15m_asia_range_breakout_0_7_20_0_8_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9385_xauusd_30m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9415_ethusdt_1h_gp_ema20_min2_max2_fundz_42_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9537_nasdaq_15m_gp_ema20_min2_ltm05_wick_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9504_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9422_ethusdt_30m_gp_ema20_min2_diff4_ret_32_0_35_so_eod20`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9550_nasdaq_30m_gp_min2_gt10_volr_8_32_min2_0_45_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9522_nasdaq_5m_comp_kalman_eff_session_ga_dip_in_lo_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9399_xauusd_15m_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9492_nasdaq_30m_gp_ema20_min2_mul_ret_32_vo_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9474_ethusdt_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9390_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9374_xauusd_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9410_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_so_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9447_ethusdt_5m_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9463_ethusdt_15m_gp_ema20_min2_sub_eff_32_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9475_ethusdt_5m_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9486_ethusdt_15m_asia_range_breakout_0_7_20_0_8_so_eod20`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9402_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9417_ethusdt_5m_asymmetric_semivariance_36_0_32_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9456_ethusdt_30m_gp_ema20_min2_mul_ret_4_wic_0_45_so_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9452_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9446_ethusdt_15m_comp_daily_anch_prev_day_h_agree_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9461_ethusdt_5m_asymmetric_semivariance_36_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9533_nasdaq_1h_hurst_variance_regime_6_96_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9562_nasdaq_15m_comp_daily_anch_prev_day_h_agree_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9466_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9416_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9511_nasdaq_15m_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9482_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9386_xauusd_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9467_ethusdt_30m_hurst_variance_regime_4_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9508_nasdaq_5m_session_gated_reversal_7_13_10_25_0_75_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9561_nasdaq_30m_gp_ema20_min2_max2_ret_32_r_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9412_ethusdt_5m_gp_ema20_min2_fundz_42_gt05_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9534_nasdaq_15m_comp_intraday_c_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9554_nasdaq_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24_f`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9423_ethusdt_5m_liquidity_sweep_reversal_60_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9516_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9435_ethusdt_30m_hurst_variance_regime_4_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9490_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9494_nasdaq_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10_t`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9546_nasdaq_5m_session_gated_reversal_7_13_14_28_0_72_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9432_ethusdt_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9532_nasdaq_15m_intraday_cvd_imbalance_0_13_21_16_1_6_14_t`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9384_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9510_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9555_nasdaq_15m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9388_xauusd_5m_session_gated_reversal_7_13_10_25_0_75_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9505_nasdaq_15m_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9392_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9440_ethusdt_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9497_nasdaq_5m_asymmetric_semivariance_36_0_22_momentum_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9495_nasdaq_1h_hurst_variance_regime_6_72_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9548_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9528_nasdaq_5m_prev_day_hl_intraday_13_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9545_nasdaq_5m_kalman_efficiency_trend_18_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9552_nasdaq_15m_intraday_cvd_imbalance_0_13_21_16_1_6_14_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9541_nasdaq_30m_hurst_variance_regime_8_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9549_nasdaq_5m_vwap_volume_dislocation_20_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9443_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9513_nasdaq_30m_hurst_variance_regime_8_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9512_nasdaq_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9560_nasdaq_30m_gp_min2_mul_eff_16_volr_12_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9523_nasdaq_5m_liquidity_sweep_reversal_40_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9558_nasdaq_5m_comp_kalman_eff_liquidity_dip_in_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9519_nasdaq_15m_hurst_variance_regime_3_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9501_nasdaq_5m_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9439_ethusdt_15m_hurst_variance_regime_3_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9557_nasdaq_5m_liquidity_sweep_reversal_40_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9535_nasdaq_5m_asymmetric_semivariance_36_0_22_momentum_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9540_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9507_nasdaq_5m_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9464_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9426_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9544_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9372_xauusd_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9506_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9518_nasdaq_5m_intraday_cvd_imbalance_0_13_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9455_ethusdt_5m_hurst_variance_regime_3_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9551_nasdaq_5m_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9531_nasdaq_5m_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9563_nasdaq_5m_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

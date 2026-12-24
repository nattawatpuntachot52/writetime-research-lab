# Alpha_mining — Alpha Mining Daily Summary (2026-12-24)

- **Generated (UTC):** `2026-12-24T21:16:43Z`
- **Models Tested Today:** `162` (`ETHUSDT`: 38, `GSR`: 39, `NASDAQ`: 35, `XAUUSD`: 50) | **Rounds:** `[1, 2, 3, 4, 5]` | **Cumulative Trials (`N_trials`):** `10572`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=10572` trials = `0.952478`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (1.0x gross exposure, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-24 — 162 โมเดล)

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
| `alpha_9422_xauusd_4h_kalman_efficiency_trend_18_5_0_4_3_30_lo` | XAUUSD | 4h | long_only | +29.9% | +5.4% | 24.5% | 0.48 | 0.51 | 0.47 | +10.5% | 104 | 43.3% | 1.43 | +98.0% |
| `alpha_9430_xauusd_1h_kalman_efficiency_trend_18_3_0_25_3_30_ls` | XAUUSD | 1h | long_short | -12.5% | -3.3% | 33.5% | -0.09 | -0.42 | 0.33 | +6.5% | 512 | 32.8% | 0.96 | +99.7% |
| `alpha_9431_xauusd_15m_asia_range_breakout_0_7_20_0_8_ls_eod20` | XAUUSD | 15m | long_short | -19.0% | -8.2% | 25.5% | -1.12 | -1.83 | 0.57 | +2.9% | 444 | 39.0% | 0.77 | +52.8% |
| `alpha_9446_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 4h | short_only | -1.9% | -0.4% | 11.2% | -0.04 | -0.20 | 0.13 | +1.0% | 68 | 47.1% | 0.97 | +98.0% |
| `alpha_9450_xauusd_30m_kalman_efficiency_trend_12_5_0_55_3_30_so` | XAUUSD | 30m | short_only | -23.6% | -8.6% | 33.7% | -0.71 | -2.05 | 0.73 | +10.3% | 362 | 30.7% | 0.80 | +78.0% |
| `alpha_9451_xauusd_5m_comp_kalman_eff_prev_day_h_agree_so_eod21` | XAUUSD | 5m | short_only | -4.4% | -3.0% | 5.4% | -1.18 | -1.64 | 0.51 | +0.4% | 107 | 33.6% | 0.64 | +7.6% |
| `alpha_9456_xauusd_30m_asymmetric_semivariance_36_0_22_momentum_l` | XAUUSD | 30m | long_short | -11.8% | -4.1% | 49.2% | -0.09 | -1.44 | 1.73 | +50.8% | 1,468 | 31.5% | 0.98 | +78.0% |
| `alpha_9460_xauusd_1h_kalman_efficiency_trend_18_3_0_4_3_30_ls` | XAUUSD | 1h | long_short | -2.7% | -0.7% | 33.2% | 0.04 | -0.47 | 0.77 | +18.7% | 383 | 38.6% | 1.01 | +99.7% |
| `alpha_9461_xauusd_5m_asia_range_breakout_0_7_20_0_8_ls_eod20` | XAUUSD | 5m | long_short | +2.0% | +1.3% | 9.3% | 0.21 | -0.11 | 0.97 | +3.2% | 245 | 40.4% | 1.05 | +7.6% |
| `alpha_9462_xauusd_30m_comp_hurst_vari_vwap_volum_filter_ls` | XAUUSD | 30m | long_short | -2.6% | -0.9% | 11.1% | -0.12 | -1.04 | 1.00 | +7.2% | 520 | 36.0% | 0.97 | +78.0% |
| `alpha_9466_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -25.5% | -9.3% | 47.0% | -0.36 | -0.57 | 0.12 | +0.2% | 272 | 41.2% | 0.90 | -29.2% |
| `alpha_9473_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 15m | long_only | -4.4% | -1.8% | 43.0% | 0.14 | 0.09 | 0.33 | +3.9% | 393 | 47.3% | 1.03 | -49.4% |
| `alpha_9475_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_ls` | ETHUSDT | 5m | long_short | -5.5% | -3.8% | 35.8% | 0.07 | -0.00 | 0.26 | +1.5% | 517 | 33.5% | 1.01 | -35.7% |
| `alpha_9488_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | -24.3% | -6.7% | 36.7% | -0.44 | -0.88 | 0.13 | +0.8% | 122 | 52.5% | 0.78 | +26.6% |
| `alpha_9497_ethusdt_15m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 15m | long_only | +8.9% | +3.5% | 4.6% | 0.56 | 0.49 | 0.85 | +7.0% | 50 | 50.0% | 1.79 | -49.4% |
| `alpha_9500_ethusdt_4h_gp_ema20_add_fundz_21_max2_0_5_lo` | ETHUSDT | 4h | long_only | +11.6% | +2.2% | 35.7% | 0.21 | -0.04 | 0.77 | +25.9% | 67 | 44.8% | 1.18 | -61.7% |
| `alpha_9511_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_lo` | ETHUSDT | 5m | long_only | -10.9% | -7.5% | 33.0% | -0.11 | -0.34 | 0.50 | +4.6% | 404 | 34.4% | 0.98 | -35.7% |
| `alpha_9515_ethusdt_30m_gp_ema20_add_mul_fundz_42_r_0_35_so_eod20` | ETHUSDT | 30m | short_only | +10.3% | +3.3% | 23.1% | 0.30 | -0.39 | 1.75 | +26.5% | 202 | 49.0% | 1.11 | -29.2% |
| `alpha_9528_ethusdt_15m_kalman_efficiency_trend_18_5_0_55_3_30_lo` | ETHUSDT | 15m | long_only | +6.6% | +2.6% | 35.7% | 0.25 | 0.21 | 0.37 | +5.3% | 540 | 32.6% | 1.05 | -49.4% |
| `alpha_9541_ethusdt_15m_asia_range_breakout_0_7_20_0_8_ls_eod20` | ETHUSDT | 15m | long_short | -0.5% | -0.2% | 14.0% | 0.00 | -0.33 | 0.22 | +1.4% | 58 | 37.9% | 1.00 | -49.4% |
| `alpha_9545_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 30m | short_only | -10.0% | -13.8% | 14.0% | -1.92 | -3.38 | 1.19 | +2.0% | 65 | 33.9% | 0.57 | +13.9% |
| `alpha_9554_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l` | NASDAQ | 5m | long_only | -19.2% | -25.8% | 27.2% | -2.58 | -4.49 | 0.10 | +0.1% | 221 | 27.1% | 0.68 | +14.0% |
| `alpha_9556_nasdaq_30m_gp_ema20_min2_mul_volr_6_24_0_3_ls_eod22` | NASDAQ | 30m | long_short | -8.9% | -12.2% | 12.9% | -0.74 | -1.46 | 0.20 | +0.4% | 182 | 35.7% | 0.87 | +13.9% |
| `alpha_9563_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | -3.7% | -5.1% | 5.6% | -1.38 | -2.16 | 0.24 | +0.2% | 39 | 35.9% | 0.66 | +13.9% |
| `alpha_9581_nasdaq_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -9.0% | -12.4% | 17.3% | -1.85 | -4.82 | 1.80 | +3.7% | 69 | 33.3% | 0.60 | +13.9% |
| `alpha_9592_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_ls` | NASDAQ | 5m | long_short | -17.1% | -23.1% | 22.8% | -1.87 | -3.84 | 0.63 | +2.2% | 253 | 26.9% | 0.76 | +14.0% |
| `alpha_9593_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | -0.6% | -0.8% | 6.6% | -0.12 | -2.32 | 3.09 | +4.7% | 38 | 42.1% | 0.96 | +13.9% |
| `alpha_9617_nasdaq_1h_gp_ema20_min2_mul_volr_12_4_0_3_ls` | NASDAQ | 1h | long_short | +5.7% | +8.1% | 6.6% | 0.63 | 0.17 | 1.41 | +5.0% | 50 | 52.0% | 1.26 | +13.9% |
| `alpha_9620_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 15m | long_only | +11.1% | +15.8% | 7.8% | 1.26 | 1.92 | 0.22 | +0.5% | 83 | 47.0% | 1.39 | +14.1% |
| `alpha_9625_xauusd_1h_kalman_efficiency_trend_18_3_0_55_3_30_ls` | XAUUSD | 1h | long_short | +3.9% | +1.0% | 25.6% | 0.14 | -0.21 | 0.67 | +14.4% | 301 | 40.2% | 1.05 | +99.7% |
| `alpha_9628_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 15m | long_only | -2.3% | -1.0% | 17.1% | -0.05 | -0.42 | 0.93 | +6.3% | 267 | 51.3% | 0.99 | +52.8% |
| `alpha_9631_xauusd_30m_asymmetric_semivariance_36_0_22_momentum_l` | XAUUSD | 30m | long_only | +39.2% | +11.6% | 29.8% | 0.78 | 1.03 | 0.50 | +7.9% | 693 | 35.4% | 1.22 | +78.0% |
| `alpha_9633_xauusd_30m_kalman_efficiency_trend_12_8_0_25_3_30_so` | XAUUSD | 30m | short_only | -34.2% | -13.0% | 45.0% | -0.91 | -2.47 | 0.82 | +14.1% | 551 | 25.8% | 0.79 | +78.0% |
| `alpha_9636_xauusd_30m_gp_ema20_min2_ema8_wick_4_r_0_3_ls_eod22` | XAUUSD | 30m | long_short | -15.5% | -5.4% | 30.2% | -0.33 | -1.72 | 0.98 | +18.6% | 690 | 38.4% | 0.93 | +78.0% |
| `alpha_9638_xauusd_15m_asia_range_breakout_0_7_20_0_8_so_eod20` | XAUUSD | 15m | short_only | -16.3% | -7.0% | 23.2% | -1.48 | -2.72 | 1.36 | +4.8% | 239 | 35.6% | 0.64 | +52.8% |
| `alpha_9647_xauusd_4h_kalman_efficiency_trend_40_5_0_55_3_30_ls` | XAUUSD | 4h | long_short | +33.7% | +6.0% | 20.9% | 0.47 | 0.63 | 0.32 | +7.2% | 81 | 39.5% | 1.47 | +98.0% |
| `alpha_9649_xauusd_1h_comp_heiken_ma_donchian_b_filter_lo` | XAUUSD | 1h | long_only | +7.0% | +1.7% | 22.6% | 0.19 | 0.17 | 0.24 | +3.2% | 453 | 34.2% | 1.07 | +99.7% |
| `alpha_9654_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 15m | long_short | +23.5% | +8.9% | 16.2% | 0.67 | -0.03 | 2.22 | +26.4% | 465 | 51.6% | 1.15 | +52.8% |
| `alpha_9656_xauusd_5m_asia_range_breakout_0_7_20_1_2_so_eod20` | XAUUSD | 5m | short_only | +5.3% | +3.6% | 13.7% | 0.46 | -0.45 | 2.35 | +9.8% | 215 | 40.9% | 1.12 | +7.6% |
| `alpha_9658_ethusdt_4h_gp_ema20_min2_max2_ret_8_vo_0_5_lo` | ETHUSDT | 4h | long_only | +133.7% | +18.5% | 30.7% | 0.92 | 0.96 | 0.82 | +23.6% | 42 | 52.4% | 2.42 | -62.2% |
| `alpha_9667_ethusdt_15m_intraday_cvd_imbalance_0_13_21_16_1_6_14` | ETHUSDT | 15m | long_only | -6.5% | -2.7% | 29.2% | 0.03 | -0.10 | 0.39 | +5.1% | 879 | 35.4% | 1.00 | -50.1% |
| `alpha_9668_ethusdt_1h_gp_ema20_min2_sub_ret_8_fun_0_3_ls` | ETHUSDT | 1h | long_short | -16.8% | -4.5% | 48.0% | 0.10 | -0.05 | 0.46 | +13.6% | 499 | 45.9% | 1.02 | +24.9% |
| `alpha_9669_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | ETHUSDT | 5m | long_short | +49.2% | +31.1% | 22.5% | 0.98 | 0.85 | 1.34 | +17.2% | 480 | 36.2% | 1.16 | -36.6% |
| `alpha_9679_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_16` | ETHUSDT | 15m | long_only | -35.6% | -16.4% | 47.6% | -0.96 | -1.62 | 1.13 | +11.1% | 269 | 52.8% | 0.76 | -50.1% |
| `alpha_9691_ethusdt_15m_asia_range_breakout_0_7_20_1_2_lo_eod20` | ETHUSDT | 15m | long_only | +0.3% | +0.1% | 15.5% | 0.06 | -0.14 | 0.28 | +2.3% | 106 | 47.2% | 1.03 | -50.1% |
| `alpha_9707_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | ETHUSDT | 5m | long_only | +36.7% | +23.5% | 23.0% | 0.89 | 1.11 | 0.34 | +2.5% | 361 | 38.0% | 1.18 | -36.6% |
| `alpha_9719_ethusdt_30m_gp_ema20_min2_sub_eff_16_wi_0_35_so_eod20` | ETHUSDT | 30m | short_only | +3.9% | +1.3% | 17.9% | 0.18 | -0.32 | 1.15 | +11.2% | 43 | 46.5% | 1.12 | -30.1% |
| `alpha_9728_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -3.4% | -1.2% | 23.2% | -0.01 | -0.19 | 0.36 | +3.9% | 239 | 42.3% | 0.99 | -30.1% |
| `alpha_9729_ethusdt_30m_gp_ema20_min2_eff_8_tanh_vo_0_35_so_eod20` | ETHUSDT | 30m | short_only | +11.6% | +3.7% | 39.8% | 0.29 | 0.26 | 0.36 | +6.3% | 776 | 44.2% | 1.05 | -30.1% |
| `alpha_9733_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 30m | short_only | -13.6% | -18.4% | 15.8% | -1.65 | -3.39 | 0.69 | +2.1% | 195 | 34.4% | 0.74 | +15.3% |
| `alpha_9742_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_lo` | NASDAQ | 5m | long_only | -16.2% | -21.8% | 24.5% | -1.99 | -3.75 | 0.37 | +1.0% | 212 | 28.3% | 0.72 | +15.4% |
| `alpha_9756_nasdaq_30m_gp_ema20_min2_ema20_ret_32_0_3_ls_eod22` | NASDAQ | 30m | long_short | -8.9% | -12.1% | 16.4% | -0.77 | -2.33 | 1.48 | +6.2% | 170 | 35.3% | 0.85 | +15.3% |
| `alpha_9768_nasdaq_30m_gp_ema20_min2_fundz_42_neg_0_35_so_eod20` | NASDAQ | 30m | short_only | -23.7% | -31.4% | 29.7% | -2.20 | -4.55 | 1.40 | +5.9% | 232 | 38.4% | 0.69 | +15.3% |
| `alpha_9776_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | NASDAQ | 15m | long_short | +0.5% | +0.7% | 4.2% | 0.17 | -0.28 | 0.93 | +1.2% | 56 | 51.8% | 1.05 | +15.5% |
| `alpha_9780_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_lo` | NASDAQ | 5m | long_only | -12.8% | -17.3% | 22.3% | -1.56 | -3.24 | 0.83 | +2.5% | 202 | 30.2% | 0.77 | +15.4% |
| `alpha_9818_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | XAUUSD | 5m | long_short | -7.0% | -4.8% | 10.8% | -1.08 | -1.50 | 0.12 | +0.2% | 241 | 51.5% | 0.79 | +7.6% |
| `alpha_9820_xauusd_15m_asia_range_breakout_0_7_20_1_2_so_eod20` | XAUUSD | 15m | short_only | -4.3% | -1.8% | 22.2% | -0.23 | -1.97 | 2.60 | +17.4% | 334 | 40.7% | 0.94 | +52.8% |
| `alpha_9824_xauusd_30m_gp_ema20_min2_ret_8_sub_ret_0_3_ls_eod22` | XAUUSD | 30m | long_short | -18.5% | -6.6% | 28.8% | -0.46 | -1.45 | 0.63 | +9.4% | 982 | 36.1% | 0.92 | +78.0% |
| `alpha_9825_xauusd_4h_kalman_efficiency_trend_40_8_0_25_3_30_ls` | XAUUSD | 4h | long_short | +27.4% | +5.0% | 24.8% | 0.36 | 0.29 | 0.49 | +14.4% | 126 | 38.1% | 1.27 | +98.0% |
| `alpha_9827_xauusd_15m_comp_kalman_eff_vwap_volum_dip_in_lo` | XAUUSD | 15m | long_only | +0.6% | +0.2% | 5.4% | 0.09 | 0.04 | 0.38 | +0.5% | 72 | 54.2% | 1.05 | +52.8% |
| `alpha_9832_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_short | +6.2% | +2.5% | 6.1% | 0.49 | 0.20 | 1.11 | +4.5% | 312 | 48.4% | 1.13 | +52.8% |
| `alpha_9833_xauusd_5m_gp_ema20_min2_max2_ret_32_w_0_5_lo` | XAUUSD | 5m | long_only | +4.9% | +3.3% | 2.9% | 1.32 | 1.36 | 1.23 | +1.4% | 34 | 47.1% | 2.43 | +7.6% |
| `alpha_9836_xauusd_30m_gp_ema20_min2_eff_8_mul_vsu_0_35_so_eod20` | XAUUSD | 30m | short_only | -4.7% | -1.6% | 26.1% | -0.07 | -1.45 | 1.48 | +24.4% | 599 | 36.4% | 0.98 | +78.0% |
| `alpha_9839_xauusd_30m_kalman_efficiency_trend_12_8_0_4_3_30_so` | XAUUSD | 30m | short_only | -27.0% | -9.9% | 38.8% | -0.74 | -2.19 | 0.87 | +14.1% | 468 | 27.6% | 0.82 | +78.0% |
| `alpha_9844_xauusd_5m_asia_range_breakout_0_7_20_1_8_so_eod20` | XAUUSD | 5m | short_only | +7.4% | +4.9% | 11.2% | 0.51 | 0.25 | 1.13 | +5.1% | 254 | 41.7% | 1.12 | +7.6% |
| `alpha_9848_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | +12.1% | +3.9% | 24.0% | 0.29 | 0.29 | 0.29 | +3.3% | 219 | 45.7% | 1.10 | -30.1% |
| `alpha_9850_ethusdt_15m_kalman_efficiency_trend_28_3_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -32.3% | -14.6% | 49.8% | -0.23 | -0.39 | 0.21 | +1.2% | 525 | 29.9% | 0.95 | -50.1% |
| `alpha_9869_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | long_only | -35.2% | -16.1% | 42.8% | -1.03 | -1.40 | 0.07 | +0.1% | 272 | 46.0% | 0.77 | -50.1% |
| `alpha_9871_ethusdt_15m_asia_range_breakout_0_7_20_1_8_so_eod20` | ETHUSDT | 15m | short_only | -7.3% | -3.0% | 24.1% | -0.04 | -0.13 | 0.24 | +2.0% | 198 | 39.9% | 0.99 | -50.1% |
| `alpha_9878_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -28.0% | -12.5% | 45.9% | -0.22 | -0.48 | 0.43 | +6.8% | 396 | 29.6% | 0.94 | -50.1% |
| `alpha_9895_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_retest_1_ls` | ETHUSDT | 5m | long_short | +23.3% | +15.2% | 19.9% | 0.64 | 0.57 | 0.81 | +8.4% | 414 | 33.1% | 1.11 | -36.6% |
| `alpha_9907_ethusdt_5m_session_gated_reversal_7_13_14_28_0_72_0_5` | ETHUSDT | 5m | short_only | -5.4% | -3.7% | 13.9% | -0.46 | -0.99 | 1.32 | +3.3% | 314 | 45.2% | 0.90 | -36.6% |
| `alpha_9923_ethusdt_15m_asia_range_breakout_0_7_20_1_8_ls_eod20` | ETHUSDT | 15m | long_short | +41.2% | +15.0% | 21.8% | 0.69 | 0.86 | 0.26 | +2.6% | 337 | 43.3% | 1.20 | -50.1% |
| `alpha_9929_nasdaq_5m_gp_ema20_min2_neg_wick_4_su_0_3_ls_eod22` | NASDAQ | 5m | long_short | -17.7% | -23.8% | 19.2% | -4.34 | -5.97 | 0.31 | +0.3% | 224 | 25.4% | 0.51 | +15.4% |
| `alpha_9934_nasdaq_5m_asymmetric_semivariance_60_0_32_momentum_so` | NASDAQ | 5m | short_only | -38.4% | -49.1% | 41.5% | -4.31 | -7.97 | 0.63 | +2.3% | 410 | 23.4% | 0.52 | +15.4% |
| `alpha_9941_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 15m | long_short | -5.9% | -8.1% | 8.9% | -2.53 | -3.99 | 0.95 | +0.7% | 131 | 36.6% | 0.62 | +15.5% |
| `alpha_9943_nasdaq_5m_asia_range_breakout_0_7_20_1_8_lo_eod20` | NASDAQ | 5m | long_only | -3.2% | -4.4% | 16.5% | -0.26 | -0.67 | 0.48 | +1.4% | 172 | 39.0% | 0.95 | +15.4% |
| `alpha_9944_nasdaq_1h_gp_ema20_min2_eff_8_min2_re_0_3_ls` | NASDAQ | 1h | long_short | -2.5% | -3.5% | 9.9% | -0.10 | -1.10 | 1.34 | +6.6% | 68 | 36.8% | 0.95 | +15.3% |
| `alpha_9973_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_ls` | NASDAQ | 5m | long_short | -20.1% | -26.8% | 26.7% | -2.30 | -4.64 | 0.46 | +1.5% | 249 | 27.3% | 0.71 | +15.4% |
| `alpha_9987_nasdaq_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | NASDAQ | 15m | long_short | -19.1% | -25.6% | 23.6% | -1.67 | -3.30 | 0.66 | +2.6% | 243 | 38.3% | 0.78 | +15.5% |
| `alpha_10001_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_5` | NASDAQ | 15m | long_short | -4.8% | -6.6% | 8.0% | -1.92 | -3.07 | 0.50 | +0.4% | 127 | 45.7% | 0.68 | +15.5% |
| `alpha_10008_gsr_1d_gsr_ratio_trend_vp_10_40_20_0_2_0_0_hw60_ls` | GSR | 1d | long_short | +11.4% | +1.8% | 27.8% | 0.20 | -0.83 | 0.89 | +37.3% | 40 | 37.5% | 1.38 | +21.0% |
| `alpha_10009_gsr_1d_gsr_ratio_trend_ols_10_40_20_0_2_0_0_hw60_ls` | GSR | 1d | long_short | -3.8% | -0.6% | 25.9% | -0.00 | -0.64 | 0.52 | +14.4% | 40 | 50.0% | 0.92 | +21.0% |
| `alpha_10011_gsr_4h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | +2.8% | +0.7% | 12.3% | 0.14 | -0.41 | 1.27 | +11.0% | 137 | 54.7% | 1.07 | +15.1% |
| `alpha_10017_gsr_1h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40` | GSR | 1h | long_short | -30.4% | -16.6% | 34.5% | -2.08 | -2.93 | 0.92 | +3.1% | 328 | 57.0% | 0.58 | -2.1% |
| `alpha_10024_gsr_30m_session_gated_reversal_vp_7_20_8_24_0_76_0_5` | GSR | 30m | long_short | -16.3% | -8.5% | 20.2% | -1.98 | -2.57 | 0.03 | +0.0% | 384 | 45.6% | 0.62 | -2.2% |
| `alpha_10031_gsr_1h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 1h | long_only | +0.0% | +0.0% | 5.7% | 0.02 | -0.28 | 0.98 | +2.0% | 155 | 43.2% | 1.01 | -2.1% |
| `alpha_10040_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0` | GSR | 30m | long_short | -12.7% | -6.6% | 18.3% | -1.44 | -2.08 | 0.79 | +1.5% | 306 | 44.8% | 0.68 | -2.2% |
| `alpha_10041_gsr_4h_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 4h | short_only | -11.2% | -2.9% | 14.8% | -0.59 | -0.87 | 0.06 | +0.2% | 128 | 52.3% | 0.66 | +15.1% |
| `alpha_10053_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | long_short | -9.0% | -4.6% | 16.4% | -1.00 | -1.65 | 1.29 | +2.5% | 306 | 46.4% | 0.76 | -2.2% |
| `alpha_10072_xauusd_4h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | XAUUSD | 4h | long_only | +27.1% | +4.9% | 24.8% | 0.46 | 0.40 | 0.59 | +13.0% | 91 | 41.8% | 1.45 | +98.0% |
| `alpha_10073_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_only | +3.5% | +1.4% | 4.2% | 0.41 | 0.21 | 0.86 | +2.2% | 177 | 46.3% | 1.14 | +52.8% |
| `alpha_10080_xauusd_1h_kalman_efficiency_trend_18_5_0_4_3_30_ls` | XAUUSD | 1h | long_short | -16.5% | -4.4% | 35.9% | -0.15 | -0.68 | 0.52 | +12.9% | 458 | 34.5% | 0.94 | +99.7% |
| `alpha_10081_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 15m | short_only | +2.8% | +1.1% | 10.5% | 0.26 | -0.39 | 1.80 | +6.5% | 343 | 50.4% | 1.06 | +52.8% |
| `alpha_10090_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -2.1% | -0.4% | 16.5% | -0.07 | -0.18 | 0.08 | +0.5% | 93 | 48.4% | 0.96 | +98.0% |
| `alpha_10096_xauusd_1d_vwap_volume_dislocation_20_1_6_1_25_absorp` | XAUUSD | 1d | short_only | +6.1% | +1.0% | 7.6% | 0.19 | 0.04 | 0.42 | +5.8% | 39 | 43.6% | 1.24 | +88.8% |
| `alpha_10100_xauusd_30m_kalman_efficiency_trend_12_8_0_55_3_30_so` | XAUUSD | 30m | short_only | -20.2% | -7.2% | 33.4% | -0.55 | -1.94 | 0.92 | +14.6% | 398 | 28.1% | 0.85 | +78.0% |
| `alpha_10101_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 5m | long_only | -3.1% | -2.1% | 6.0% | -0.55 | -1.08 | 1.14 | +1.5% | 59 | 40.7% | 0.77 | +7.6% |
| `alpha_10102_xauusd_15m_gp_ema20_min2_min2_ret_32_w_0_3_ls` | XAUUSD | 15m | long_short | -23.0% | -10.1% | 40.4% | -0.54 | -1.12 | 0.70 | +8.5% | 729 | 32.5% | 0.89 | +52.8% |
| `alpha_10105_xauusd_5m_asia_range_breakout_0_6_18_0_0_so_eod18` | XAUUSD | 5m | short_only | +16.0% | +10.5% | 11.1% | 0.84 | 0.37 | 2.23 | +11.2% | 275 | 44.4% | 1.22 | +7.6% |
| `alpha_10120_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1` | ETHUSDT | 5m | short_only | -1.3% | -0.9% | 21.1% | 0.09 | -0.00 | 0.40 | +2.7% | 356 | 35.1% | 1.02 | -36.6% |
| `alpha_10133_ethusdt_15m_gp_ema20_min2_sub_eff_16_wi_0_3_ls` | ETHUSDT | 15m | long_short | +21.0% | +8.0% | 19.4% | 0.50 | 0.39 | 0.75 | +9.8% | 282 | 45.4% | 1.15 | -50.1% |
| `alpha_10146_ethusdt_15m_asia_range_breakout_0_6_18_0_8_lo_eod18` | ETHUSDT | 15m | long_only | +7.2% | +2.8% | 5.9% | 0.48 | 0.25 | 0.80 | +6.2% | 53 | 37.7% | 1.57 | -50.1% |
| `alpha_10164_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_2` | ETHUSDT | 15m | short_only | -24.2% | -10.6% | 26.7% | -0.81 | -1.12 | 0.09 | +0.3% | 229 | 49.3% | 0.80 | -50.1% |
| `alpha_10182_ethusdt_5m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 5m | long_only | +8.4% | +5.6% | 3.6% | 0.70 | 0.56 | 1.08 | +6.8% | 44 | 47.7% | 1.83 | -36.6% |
| `alpha_10201_nasdaq_1h_gp_ema20_min2_sub_ret_8_wic_0_3_ls` | NASDAQ | 1h | long_short | -17.1% | -23.1% | 20.6% | -1.02 | -2.09 | 0.43 | +1.8% | 77 | 31.2% | 0.70 | +15.3% |
| `alpha_10208_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0` | NASDAQ | 15m | long_short | -6.9% | -9.5% | 9.8% | -2.87 | -4.18 | 0.49 | +0.3% | 133 | 33.8% | 0.55 | +15.5% |
| `alpha_10216_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 5m | long_only | +10.0% | +14.2% | 7.9% | 1.13 | 1.65 | 0.29 | +0.7% | 90 | 46.7% | 1.33 | +15.4% |
| `alpha_10224_nasdaq_5m_asia_range_breakout_0_6_18_0_0_lo_eod18` | NASDAQ | 5m | long_only | -2.0% | -2.7% | 14.0% | -0.15 | -1.25 | 2.02 | +6.2% | 177 | 42.4% | 0.97 | +15.4% |
| `alpha_10233_nasdaq_1h_gp_ema20_min2_fundz_21_sub_0_3_ls` | NASDAQ | 1h | long_short | -15.3% | -20.7% | 22.4% | -1.10 | -2.64 | 1.41 | +6.9% | 69 | 36.2% | 0.72 | +15.3% |
| `alpha_10243_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | NASDAQ | 1h | short_only | -6.1% | -8.4% | 8.9% | -1.43 | -2.38 | 1.84 | +1.7% | 35 | 37.1% | 0.56 | +15.3% |
| `alpha_10274_gsr_30m_daily_anchored_vwap_vp_0_7_21_2_1_0_2_6_18_m` | GSR | 30m | long_only | -16.6% | -8.7% | 17.9% | -2.36 | -3.09 | 0.20 | +0.3% | 303 | 50.2% | 0.54 | -2.2% |
| `alpha_10275_gsr_1h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 1h | long_only | -11.6% | -6.0% | 15.8% | -1.09 | -1.65 | 0.93 | +2.1% | 159 | 52.2% | 0.68 | -2.1% |
| `alpha_10280_gsr_30m_session_gated_reversal_vp_7_20_8_24_0_76_0_5` | GSR | 30m | long_only | -15.4% | -8.0% | 17.1% | -2.70 | -3.54 | 0.30 | +0.3% | 198 | 43.4% | 0.42 | -2.2% |
| `alpha_10281_gsr_1h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 1h | long_only | -14.6% | -7.6% | 18.8% | -1.55 | -2.31 | 0.97 | +2.1% | 267 | 47.9% | 0.65 | -2.1% |
| `alpha_10283_gsr_4h_hurst_variance_regime_dn_4_36_0_1_1_6_hw60_lo` | GSR | 4h | long_only | -27.9% | -7.9% | 33.7% | -1.21 | -2.16 | 0.63 | +5.2% | 289 | 37.0% | 0.63 | +15.1% |
| `alpha_10292_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0` | GSR | 30m | long_only | -14.1% | -7.3% | 15.8% | -2.53 | -3.53 | 1.09 | +1.3% | 162 | 41.4% | 0.42 | -2.2% |
| `alpha_10301_gsr_30m_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 30m | long_only | -28.5% | -15.4% | 29.8% | -2.91 | -3.72 | 0.05 | +0.1% | 589 | 50.8% | 0.53 | -2.2% |
| `alpha_10309_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | +3.7% | +0.9% | 13.5% | 0.17 | -0.37 | 1.36 | +12.0% | 137 | 48.2% | 1.09 | +15.1% |
| `alpha_10310_gsr_30m_daily_anchored_vwap_ols_0_7_21_2_1_0_2_6_18` | GSR | 30m | long_only | -15.3% | -7.9% | 16.9% | -1.97 | -2.53 | 0.02 | +0.0% | 303 | 48.2% | 0.58 | -2.2% |
| `alpha_10311_gsr_1h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40` | GSR | 1h | long_only | -17.2% | -9.0% | 21.5% | -1.61 | -2.40 | 1.72 | +3.4% | 159 | 54.1% | 0.56 | -2.1% |
| `alpha_10313_xauusd_4h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | XAUUSD | 4h | long_only | +20.9% | +3.9% | 24.3% | 0.34 | 0.31 | 0.41 | +9.3% | 115 | 40.9% | 1.26 | +98.0% |
| `alpha_10319_xauusd_4h_comp_hurst_vari_impulse_ef_agree_so` | XAUUSD | 4h | short_only | -5.9% | -1.2% | 11.7% | -0.26 | -0.76 | 0.35 | +2.9% | 129 | 35.7% | 0.85 | +98.0% |
| `alpha_10321_xauusd_1h_kalman_efficiency_trend_18_5_0_55_3_30_ls` | XAUUSD | 1h | long_short | -18.4% | -5.0% | 35.2% | -0.22 | -0.57 | 0.26 | +3.9% | 385 | 36.1% | 0.92 | +99.7% |
| `alpha_10322_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_short | +20.3% | +7.8% | 5.3% | 1.23 | 1.50 | 0.65 | +3.1% | 167 | 56.3% | 1.54 | +52.8% |
| `alpha_10328_xauusd_15m_asia_range_breakout_0_7_20_1_2_ls_eod20` | XAUUSD | 15m | long_short | -15.8% | -6.7% | 27.1% | -0.66 | -1.63 | 1.20 | +9.7% | 616 | 42.0% | 0.88 | +52.8% |
| `alpha_10338_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 5m | short_only | -10.4% | -7.2% | 14.1% | -1.53 | -2.37 | 0.65 | +1.2% | 245 | 43.7% | 0.70 | +7.6% |
| `alpha_10341_xauusd_30m_kalman_efficiency_trend_18_3_0_25_3_30_ls` | XAUUSD | 30m | long_short | -21.7% | -7.8% | 33.7% | -0.31 | -0.56 | 0.14 | +0.5% | 760 | 33.0% | 0.93 | +78.0% |
| `alpha_10345_xauusd_1h_gp_ema20_min2_add_ret_32_re_0_5_lo` | XAUUSD | 1h | long_only | +8.7% | +2.1% | 9.7% | 0.35 | 0.43 | 0.37 | +4.1% | 55 | 43.6% | 1.41 | +99.7% |
| `alpha_10346_xauusd_5m_asia_range_breakout_0_7_20_1_2_ls_eod20` | XAUUSD | 5m | long_short | -4.3% | -2.9% | 14.4% | -0.20 | -1.01 | 1.59 | +8.2% | 358 | 42.7% | 0.96 | +7.6% |
| `alpha_10352_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 5m | long_short | -10.0% | -6.9% | 12.3% | -1.48 | -1.95 | 0.08 | +0.1% | 135 | 37.0% | 0.64 | +7.6% |
| `alpha_10354_ethusdt_4h_gp_ema20_min2_max2_ret_32_w_0_5_lo` | ETHUSDT | 4h | long_only | +162.4% | +21.3% | 32.7% | 0.98 | 1.22 | 0.37 | +8.9% | 39 | 51.3% | 2.39 | -62.2% |
| `alpha_10355_ethusdt_15m_prev_day_hl_intraday_0_22_sweep_fade_10` | ETHUSDT | 15m | long_only | -31.4% | -14.2% | 39.9% | -0.87 | -1.33 | 0.52 | +4.6% | 332 | 48.2% | 0.80 | -50.1% |
| `alpha_10371_ethusdt_5m_asia_range_breakout_0_6_18_0_8_ls_eod18` | ETHUSDT | 5m | long_short | +0.3% | +0.2% | 6.8% | 0.07 | -0.04 | 0.15 | +0.5% | 58 | 31.0% | 1.04 | -36.6% |
| `alpha_10412_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_abso` | ETHUSDT | 30m | short_only | -31.3% | -11.7% | 39.5% | -0.69 | -0.93 | 0.10 | +0.4% | 269 | 57.2% | 0.78 | -30.1% |
| `alpha_10417_ethusdt_5m_comp_daily_anch_prev_day_h_agree_lo_eod21` | ETHUSDT | 5m | long_only | -4.0% | -2.7% | 6.5% | -0.67 | -1.01 | 0.54 | +0.6% | 43 | 34.9% | 0.72 | -36.6% |
| `alpha_10448_nasdaq_1h_gp_ema20_min2_sub_ret_16_vo_0_3_ls` | NASDAQ | 1h | long_short | -11.3% | -15.3% | 15.0% | -1.02 | -2.19 | 0.96 | +3.5% | 69 | 50.7% | 0.71 | +15.3% |
| `alpha_10449_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0` | NASDAQ | 15m | long_short | -5.2% | -7.2% | 8.0% | -2.10 | -3.37 | 0.86 | +0.6% | 124 | 41.9% | 0.63 | +15.5% |
| `alpha_10451_nasdaq_5m_asia_range_breakout_0_6_18_0_8_lo_eod18` | NASDAQ | 5m | long_only | -6.0% | -8.2% | 13.4% | -0.98 | -1.46 | 0.34 | +0.5% | 133 | 38.4% | 0.82 | +15.4% |
| `alpha_10470_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | long_only | -9.9% | -13.6% | 13.4% | -2.55 | -4.52 | 1.26 | +1.7% | 109 | 31.2% | 0.56 | +15.3% |
| `alpha_10504_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | long_only | -7.2% | -10.0% | 12.6% | -1.23 | -2.82 | 0.96 | +2.2% | 99 | 31.3% | 0.74 | +15.3% |
| `alpha_10505_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_5` | NASDAQ | 15m | long_only | -0.4% | -0.6% | 3.9% | -0.20 | -1.08 | 1.75 | +1.0% | 57 | 43.9% | 0.94 | +15.5% |
| `alpha_10514_gsr_4h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +13.6% | +3.2% | 7.2% | 0.71 | 0.30 | 1.53 | +9.8% | 71 | 60.6% | 1.65 | +15.1% |
| `alpha_10522_gsr_1h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 1h | long_short | -26.0% | -14.0% | 31.5% | -1.71 | -2.50 | 1.00 | +3.6% | 328 | 53.0% | 0.65 | -2.1% |
| `alpha_10530_gsr_1h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 1h | short_only | -5.1% | -2.6% | 15.7% | -0.43 | -0.58 | 0.10 | +0.2% | 297 | 55.6% | 0.88 | -2.1% |
| `alpha_10538_gsr_1d_donchian_breakout_vp_20_8_hw60_ls` | GSR | 1d | long_short | -2.7% | -0.5% | 23.3% | -0.01 | -0.97 | 0.78 | +19.8% | 53 | 32.1% | 0.98 | +21.0% |
| `alpha_10543_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0` | GSR | 30m | long_only | -13.8% | -7.1% | 15.3% | -2.58 | -3.45 | 0.06 | +0.1% | 198 | 43.4% | 0.45 | -2.2% |
| `alpha_10544_gsr_4h_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 4h | long_only | -1.7% | -0.4% | 9.7% | -0.07 | -0.60 | 1.40 | +7.3% | 124 | 58.1% | 0.96 | +15.1% |
| `alpha_10558_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +18.2% | +4.3% | 5.4% | 0.89 | 0.60 | 1.52 | +9.7% | 71 | 54.9% | 2.03 | +15.1% |
| `alpha_10560_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | long_only | -12.9% | -6.7% | 14.6% | -2.42 | -3.43 | 0.93 | +1.1% | 162 | 43.2% | 0.45 | -2.2% |
| `alpha_10567_gsr_30m_session_gated_reversal_dn_7_20_8_24_0_76_0_5` | GSR | 30m | long_only | -17.2% | -9.0% | 19.9% | -2.11 | -2.95 | 1.36 | +2.0% | 198 | 48.0% | 0.52 | -2.2% |
| `alpha_10572_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0` | GSR | 30m | short_only | +1.4% | +0.7% | 6.5% | 0.24 | 0.07 | 0.85 | +1.2% | 186 | 44.1% | 1.09 | -2.2% |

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

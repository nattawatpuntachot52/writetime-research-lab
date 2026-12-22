# Alpha_mining — Alpha Mining Daily Summary (2026-12-14)

- **Generated (UTC):** `2026-12-14T12:36:06Z`
- **Models Tested Today:** `472` (`ETHUSDT`: 210, `NASDAQ`: 181, `XAUUSD`: 81) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `4529`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=4529` trials = `0.915168`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-14 — 472 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_4058_xauusd_1d_kalman_efficiency_trend_18_8_0_4_3_30_lo` | XAUUSD | 1d | long_only | +63.1% | +8.5% | 18.3% | 0.68 | 0.38 | 1.12 | +42.2% | 19 | 57.9% | 3.16 | +99.0% |
| `alpha_4059_xauusd_4h_gp_ema20_min2_sub_ret_8_vsu_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +109.0% |
| `alpha_4060_xauusd_1d_vwap_volume_dislocation_20_2_0_1_45_thrust` | XAUUSD | 1d | long_short | +34.2% | +5.0% | 15.4% | 0.50 | 0.72 | 0.30 | +6.7% | 53 | 50.9% | 1.69 | +99.0% |
| `alpha_4061_xauusd_4h_asymmetric_semivariance_24_0_32_momentum_lo` | XAUUSD | 4h | long_only | +78.0% | +12.2% | 15.6% | 0.93 | 0.73 | 1.28 | +36.7% | 179 | 45.8% | 1.67 | +109.0% |
| `alpha_4062_xauusd_1d_comp_kalman_eff_vwap_volum_dip_in_so` | XAUUSD | 1d | short_only | -7.0% | -1.2% | 8.1% | -0.63 | -0.76 | 0.00 | +0.0% | 2 | 0.0% | 0.00 | +99.0% |
| `alpha_4063_xauusd_1h_gp_ema20_mul_gt05_wick_1_vo_0_3_ls` | XAUUSD | 1h | long_short | -0.4% | -0.1% | 0.8% | -0.59 | 0.00 | -1.08 | -0.4% | 1 | 0.0% | 0.00 | +105.3% |
| `alpha_4064_xauusd_4h_kalman_efficiency_trend_18_5_0_55_3_30_so` | XAUUSD | 4h | short_only | +2.2% | +0.4% | 15.8% | 0.09 | -0.09 | 0.33 | +5.0% | 61 | 41.0% | 1.09 | +109.0% |
| `alpha_4065_xauusd_1d_hurst_variance_regime_8_36_0_16_1_8_lo` | XAUUSD | 1d | long_only | -1.7% | -0.3% | 16.5% | 0.01 | -0.14 | 0.18 | +2.8% | 58 | 46.5% | 1.01 | +99.0% |
| `alpha_4066_xauusd_1h_comp_hurst_vari_donchian_b_filter_ls` | XAUUSD | 1h | long_short | -13.1% | -3.4% | 18.8% | -0.35 | 0.22 | -1.06 | -15.9% | 824 | 41.3% | 0.92 | +105.3% |
| `alpha_4067_xauusd_30m_gp_ema20_min2_add_wick_12_w_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +85.6% |
| `alpha_4068_xauusd_4h_liquidity_sweep_reversal_40_0_28_6_so` | XAUUSD | 4h | short_only | -18.1% | -3.9% | 32.2% | -0.46 | -0.23 | -0.91 | -12.2% | 213 | 45.5% | 0.80 | +109.0% |
| `alpha_4069_xauusd_1d_asymmetric_semivariance_24_0_42_contrarian` | XAUUSD | 1d | long_short | -45.3% | -9.6% | 51.9% | -0.47 | -0.51 | -0.49 | -25.5% | 55 | 49.1% | 0.50 | +99.0% |
| `alpha_4070_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | XAUUSD | 4h | long_only | -0.6% | -0.1% | 6.2% | -0.01 | -0.13 | 0.17 | +1.2% | 51 | 45.1% | 0.98 | +109.0% |
| `alpha_4071_xauusd_5m_gp_ema20_min2_gt05_ret_32_v_0_45_so` | XAUUSD | 5m | short_only | -12.5% | -8.6% | 13.6% | -3.98 | -4.44 | -3.10 | -3.4% | 312 | 33.0% | 0.43 | +8.9% |
| `alpha_4072_xauusd_1d_liquidity_sweep_reversal_60_0_38_10_lo` | XAUUSD | 1d | long_only | +9.7% | +1.6% | 12.4% | 0.30 | 0.47 | 0.10 | +0.9% | 18 | 66.7% | 1.70 | +99.0% |
| `alpha_4073_xauusd_4h_comp_rsi_regime_donchian_b_filter_ls` | XAUUSD | 4h | long_short | +28.3% | +5.1% | 17.9% | 0.39 | 0.11 | 0.82 | +25.6% | 280 | 40.7% | 1.19 | +109.0% |
| `alpha_4074_xauusd_4h_hurst_variance_regime_4_36_0_2_2_0_lo` | XAUUSD | 4h | long_only | -29.2% | -6.7% | 32.5% | -0.86 | -0.97 | -0.79 | -12.6% | 413 | 38.0% | 0.72 | +109.0% |
| `alpha_4075_xauusd_15m_gp_ema20_min2_tanh_ret_32_v_0_35_so` | XAUUSD | 15m | short_only | -23.7% | -10.4% | 44.4% | -0.54 | -1.46 | 1.33 | +18.9% | 417 | 28.1% | 0.85 | +61.7% |
| `alpha_4076_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_ls` | XAUUSD | 1d | long_short | +32.8% | +4.9% | 23.9% | 0.41 | -0.22 | 1.15 | +47.6% | 18 | 38.9% | 1.91 | +99.0% |
| `alpha_4077_xauusd_1h_comp_kalman_eff_vwap_volum_dip_in_so` | XAUUSD | 1h | short_only | -5.5% | -1.4% | 7.9% | -0.45 | -0.32 | -0.69 | -3.2% | 47 | 46.8% | 0.67 | +105.3% |
| `alpha_4078_xauusd_1d_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | XAUUSD | 1d | long_short | +16.6% | +2.6% | 9.0% | 0.55 | 0.25 | 1.04 | +12.0% | 22 | 63.6% | 2.25 | +99.0% |
| `alpha_4079_xauusd_4h_asymmetric_semivariance_24_0_32_momentum_so` | XAUUSD | 4h | short_only | -51.5% | -13.5% | 57.1% | -1.04 | -1.21 | -0.90 | -23.5% | 166 | 37.4% | 0.57 | +109.0% |
| `alpha_4080_xauusd_30m_gp_ema20_min2_ret_16_vsurge_0_5_lo` | XAUUSD | 30m | long_only | +4.9% | +1.6% | 2.8% | 0.73 | 1.61 | -0.69 | -1.7% | 26 | 57.7% | 2.04 | +85.6% |
| `alpha_4081_xauusd_1d_hurst_variance_regime_8_36_0_2_2_0_lo` | XAUUSD | 1d | long_only | -2.5% | -0.4% | 12.7% | -0.01 | -0.16 | 0.16 | +2.1% | 49 | 46.9% | 0.98 | +99.0% |
| `alpha_4082_xauusd_4h_kalman_efficiency_trend_18_8_0_4_3_30_ls` | XAUUSD | 4h | long_short | +34.3% | +6.1% | 20.8% | 0.44 | 0.42 | 0.50 | +14.4% | 184 | 37.0% | 1.28 | +109.0% |
| `alpha_4083_xauusd_5m_gp_ema20_min2_mul_ret_32_wi_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.9% |
| `alpha_4084_xauusd_4h_liquidity_sweep_reversal_40_0_28_10_so` | XAUUSD | 4h | short_only | -16.8% | -3.6% | 30.9% | -0.31 | -0.11 | -0.62 | -13.1% | 174 | 47.1% | 0.83 | +109.0% |
| `alpha_4085_xauusd_1d_asymmetric_semivariance_36_0_22_contrarian` | XAUUSD | 1d | long_short | -59.7% | -14.1% | 64.4% | -0.67 | -0.65 | -0.79 | -38.6% | 53 | 52.8% | 0.38 | +99.0% |
| `alpha_4086_xauusd_1h_comp_hurst_vari_vwap_volum_filter_lo` | XAUUSD | 1h | long_only | -10.1% | -2.6% | 12.2% | -0.78 | -0.48 | -1.24 | -6.9% | 196 | 37.2% | 0.71 | +105.3% |
| `alpha_4087_xauusd_15m_gp_ema20_min2_mul_ret_8_wic_0_3_ls` | XAUUSD | 15m | long_short | -20.4% | -8.8% | 26.5% | -1.54 | -3.75 | 0.97 | +5.9% | 386 | 40.2% | 0.69 | +61.7% |
| `alpha_4088_ethusdt_4h_gp_ema20_min2_max2_volr_6_2_0_45_so` | ETHUSDT | 4h | short_only | -39.0% | -9.4% | 78.5% | -0.07 | -0.01 | -0.21 | -19.2% | 99 | 39.4% | 0.94 | -62.1% |
| `alpha_4089_ethusdt_1d_kalman_efficiency_trend_40_8_0_25_3_30_so` | ETHUSDT | 1d | short_only | -22.4% | -4.2% | 74.3% | 0.07 | -0.55 | 1.59 | +143.2% | 13 | 46.1% | 1.08 | +147.5% |
| `alpha_4090_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 4h | long_short | +347.1% | +35.0% | 36.8% | 1.08 | 1.40 | 0.32 | +8.2% | 176 | 49.4% | 1.65 | -62.1% |
| `alpha_4091_ethusdt_1h_asymmetric_semivariance_36_0_22_momentum_l` | ETHUSDT | 1h | long_only | -36.0% | -10.6% | 72.4% | -0.02 | 0.64 | -1.41 | -62.1% | 419 | 38.2% | 1.00 | +11.7% |
| `alpha_4092_ethusdt_30m_comp_hurst_vari_impulse_ef_agree_lo` | ETHUSDT | 30m | long_only | -50.4% | -20.8% | 53.4% | -1.63 | -1.58 | -1.75 | -19.6% | 611 | 31.8% | 0.71 | -37.9% |
| `alpha_4093_ethusdt_5m_gp_ema20_min2_mul_fundz_9_r_0_45_so` | ETHUSDT | 5m | short_only | -40.4% | -29.5% | 43.1% | -2.20 | -2.09 | -2.51 | -14.9% | 270 | 41.1% | 0.60 | -36.7% |
| `alpha_4094_ethusdt_1d_vwap_volume_dislocation_72_1_6_1_25_thrust` | ETHUSDT | 1d | short_only | +15.5% | +2.4% | 35.8% | 0.22 | -0.22 | 0.87 | +51.0% | 28 | 42.9% | 1.32 | +147.5% |
| `alpha_4095_ethusdt_1h_liquidity_sweep_reversal_60_0_38_6_lo` | ETHUSDT | 1h | long_only | +65.9% | +13.5% | 23.4% | 0.75 | 0.60 | 1.03 | +27.5% | 356 | 58.4% | 1.27 | +11.7% |
| `alpha_4096_ethusdt_4h_comp_heiken_ma_vwap_volum_dip_in_ls` | ETHUSDT | 4h | long_short | -1.8% | -0.4% | 23.3% | -0.03 | -0.69 | 1.29 | +13.3% | 51 | 43.1% | 0.97 | -62.1% |
| `alpha_4097_ethusdt_30m_kalman_efficiency_trend_12_5_0_55_3_30_so` | ETHUSDT | 30m | short_only | -20.3% | -7.2% | 46.8% | -0.04 | -0.17 | 0.25 | +2.4% | 453 | 33.1% | 0.99 | -37.9% |
| `alpha_4098_ethusdt_1d_gp_ema20_min2_ema8_ret_32_v_0_3_ls` | ETHUSDT | 1d | long_short | -39.0% | -7.9% | 74.5% | 0.01 | -0.25 | 0.79 | +47.6% | 16 | 50.0% | 0.87 | +147.5% |
| `alpha_4099_ethusdt_4h_hurst_variance_regime_8_96_0_12_1_6_lo` | ETHUSDT | 4h | long_only | -81.5% | -28.7% | 83.8% | -0.85 | -0.92 | -0.67 | -33.9% | 409 | 40.3% | 0.73 | -62.1% |
| `alpha_4100_ethusdt_15m_gp_ema20_min2_mul_fundz_42_0_35_so` | ETHUSDT | 15m | short_only | +13.8% | +5.4% | 50.7% | 0.36 | 0.20 | 0.85 | +22.3% | 576 | 50.9% | 1.06 | -56.7% |
| `alpha_4101_ethusdt_1h_kalman_efficiency_trend_40_3_0_55_3_30_ls` | ETHUSDT | 1h | long_short | +102.8% | +19.4% | 42.5% | 0.67 | 0.93 | 0.15 | -2.1% | 195 | 37.4% | 1.31 | +11.7% |
| `alpha_4102_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 1h | long_only | -33.9% | -9.9% | 56.0% | -0.35 | -0.45 | -0.11 | -6.1% | 493 | 56.2% | 0.91 | +11.7% |
| `alpha_4103_ethusdt_1d_comp_rsi_regime_ibs_revers_dip_in_so` | ETHUSDT | 1d | short_only | +156.1% | +17.0% | 44.5% | 0.63 | 0.44 | 1.16 | +74.6% | 93 | 64.5% | 1.54 | +147.5% |
| `alpha_4104_ethusdt_4h_liquidity_sweep_reversal_60_0_28_16_so` | ETHUSDT | 4h | short_only | -70.7% | -21.8% | 78.7% | -0.61 | -0.66 | -0.49 | -23.6% | 102 | 53.9% | 0.72 | -62.1% |
| `alpha_4105_ethusdt_30m_gp_ema20_min2_ret_8_sub_ret_0_5_lo` | ETHUSDT | 30m | long_only | +30.4% | +9.2% | 11.3% | 0.79 | 0.65 | 1.24 | +11.1% | 43 | 48.8% | 2.42 | -37.9% |
| `alpha_4106_ethusdt_1d_hurst_variance_regime_4_48_0_12_1_6_so` | ETHUSDT | 1d | short_only | -75.9% | -21.1% | 78.0% | -0.59 | -0.59 | -0.58 | -36.5% | 101 | 39.6% | 0.63 | +147.5% |
| `alpha_4107_ethusdt_4h_kalman_efficiency_trend_12_8_0_55_3_30_lo` | ETHUSDT | 4h | long_only | +81.0% | +12.6% | 49.3% | 0.50 | 0.68 | 0.03 | -6.3% | 112 | 30.4% | 1.37 | -62.1% |
| `alpha_4108_ethusdt_1h_comp_hurst_vari_ibs_revers_dip_in_ls` | ETHUSDT | 1h | long_short | -97.7% | -60.9% | 97.7% | -2.43 | -2.05 | -3.30 | -78.5% | 2,677 | 51.0% | 0.72 | +11.7% |
| `alpha_4109_ethusdt_1h_asymmetric_semivariance_36_0_32_momentum_l` | ETHUSDT | 1h | long_only | +8.3% | +2.0% | 51.2% | 0.25 | 0.48 | -0.25 | -20.7% | 373 | 37.5% | 1.10 | +11.7% |
| `alpha_4110_ethusdt_1h_hurst_variance_regime_3_48_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -97.3% | -59.5% | 97.8% | -2.37 | -2.12 | -2.89 | -76.0% | 2,560 | 37.9% | 0.72 | +11.7% |
| `alpha_4111_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 4h | long_short | +80.5% | +12.6% | 25.3% | 0.67 | 0.86 | 0.11 | +0.5% | 123 | 49.6% | 1.43 | -62.1% |
| `alpha_4112_ethusdt_5m_gp_ema20_min2_min2_fundz_42_0_5_lo` | ETHUSDT | 5m | long_only | -0.9% | -0.6% | 1.4% | -1.18 | -1.37 | -1.51 | -0.0% | 3 | 0.0% | 0.00 | -36.7% |
| `alpha_4113_ethusdt_30m_kalman_efficiency_trend_12_8_0_25_3_30_so` | ETHUSDT | 30m | short_only | -12.7% | -4.4% | 48.6% | 0.09 | -0.42 | 1.29 | +49.0% | 644 | 30.9% | 1.02 | -37.9% |
| `alpha_4114_ethusdt_30m_comp_hurst_vari_vwap_volum_filter_ls` | ETHUSDT | 30m | long_short | -49.2% | -20.1% | 56.3% | -0.81 | -0.23 | -2.78 | -38.2% | 903 | 32.7% | 0.86 | -37.9% |
| `alpha_4115_ethusdt_1d_vwap_volume_dislocation_72_1_6_1_25_thrust` | ETHUSDT | 1d | short_only | +83.9% | +10.7% | 34.5% | 0.51 | -0.08 | 1.38 | +120.3% | 23 | 47.8% | 2.14 | +147.5% |
| `alpha_4116_ethusdt_1h_liquidity_sweep_reversal_60_0_38_10_lo` | ETHUSDT | 1h | long_only | +26.8% | +6.1% | 34.4% | 0.37 | 0.53 | 0.06 | -2.4% | 315 | 53.6% | 1.13 | +11.7% |
| `alpha_4117_ethusdt_15m_gp_ema20_min2_sub_ret_16_vs_0_35_so` | ETHUSDT | 15m | short_only | -50.9% | -25.1% | 70.5% | -0.33 | 0.24 | -2.10 | -49.6% | 869 | 40.7% | 0.95 | -56.7% |
| `alpha_4118_ethusdt_1d_hurst_variance_regime_4_48_0_16_1_8_so` | ETHUSDT | 1d | short_only | -70.3% | -18.3% | 72.9% | -0.62 | -0.56 | -0.74 | -39.4% | 80 | 38.8% | 0.56 | +147.5% |
| `alpha_4119_ethusdt_4h_liquidity_sweep_reversal_60_0_38_6_so` | ETHUSDT | 4h | short_only | -41.9% | -10.3% | 52.8% | -0.47 | -0.23 | -1.00 | -27.7% | 137 | 48.2% | 0.78 | -62.1% |
| `alpha_4120_ethusdt_1h_gp_ema20_min2_ret_32_sub_vo_0_3_ls` | ETHUSDT | 1h | long_short | +12.8% | +3.1% | 43.1% | 0.27 | 0.09 | 0.60 | +22.6% | 286 | 39.9% | 1.10 | +11.7% |
| `alpha_4121_ethusdt_1d_kalman_efficiency_trend_40_8_0_4_3_30_lo` | ETHUSDT | 1d | long_only | +40.4% | +5.8% | 58.7% | 0.35 | 0.34 | 0.39 | +14.3% | 14 | 28.6% | 1.93 | +147.5% |
| `alpha_4122_ethusdt_4h_comp_hurst_vari_ibs_revers_dip_in_ls` | ETHUSDT | 4h | long_short | -91.3% | -38.6% | 92.4% | -1.16 | -1.11 | -1.27 | -58.4% | 728 | 51.0% | 0.74 | -62.1% |
| `alpha_4123_ethusdt_1h_asymmetric_semivariance_24_0_32_contrarian` | ETHUSDT | 1h | long_short | -85.9% | -38.7% | 91.5% | -0.62 | -0.36 | -1.21 | -63.9% | 1,221 | 61.5% | 0.89 | +11.7% |
| `alpha_4124_ethusdt_4h_hurst_variance_regime_8_96_0_16_1_8_lo` | ETHUSDT | 4h | long_only | -77.3% | -25.7% | 79.5% | -0.83 | -1.01 | -0.43 | -23.6% | 349 | 36.1% | 0.72 | -62.1% |
| `alpha_4125_ethusdt_30m_gp_sub_ema20_neg_ret_4_min2_0_5_lo` | ETHUSDT | 30m | long_only | -5.7% | -1.9% | 7.2% | -0.79 | -0.70 | -1.08 | -1.9% | 9 | 44.4% | 0.28 | -37.9% |
| `alpha_4126_ethusdt_1d_comp_heiken_ma_liquidity_dip_in_so` | ETHUSDT | 1d | short_only | -40.0% | -8.2% | 40.0% | -0.66 | -0.85 | -0.04 | -1.3% | 11 | 36.4% | 0.16 | +147.5% |
| `alpha_4127_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp` | ETHUSDT | 1h | long_short | -90.8% | -45.0% | 92.0% | -1.87 | -2.11 | -1.29 | -38.5% | 1,092 | 50.5% | 0.71 | +11.7% |
| `alpha_4128_ethusdt_4h_kalman_efficiency_trend_18_3_0_25_3_30_lo` | ETHUSDT | 4h | long_only | -13.1% | -2.8% | 56.7% | 0.08 | 0.26 | -0.41 | -22.0% | 107 | 29.0% | 1.09 | -62.1% |
| `alpha_4129_ethusdt_5m_gp_sub_ema20_neg_ret_4_min2_0_5_lo` | ETHUSDT | 5m | long_only | -10.4% | -7.2% | 15.3% | -0.94 | -1.23 | -0.14 | -0.5% | 66 | 47.0% | 0.68 | -36.7% |
| `alpha_4130_ethusdt_1h_kalman_efficiency_trend_40_5_0_25_3_30_ls` | ETHUSDT | 1h | long_short | -36.2% | -10.6% | 57.4% | 0.00 | 0.05 | -0.11 | -19.3% | 400 | 30.5% | 1.01 | +11.7% |
| `alpha_4131_ethusdt_1d_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 1d | short_only | +43.0% | +6.2% | 24.9% | 0.42 | 0.06 | 1.04 | +45.2% | 16 | 68.8% | 2.36 | +147.5% |
| `alpha_4132_ethusdt_30m_comp_rsi_regime_vwap_volum_filter_ls` | ETHUSDT | 30m | long_short | -65.3% | -29.6% | 67.9% | -0.53 | -0.25 | -1.33 | -42.3% | 2,357 | 38.6% | 0.95 | -37.9% |
| `alpha_4133_ethusdt_4h_liquidity_sweep_reversal_60_0_38_10_so` | ETHUSDT | 4h | short_only | -65.7% | -19.3% | 74.7% | -0.74 | -0.79 | -0.64 | -24.6% | 114 | 53.5% | 0.66 | -62.1% |
| `alpha_4134_ethusdt_1h_hurst_variance_regime_4_36_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -94.5% | -51.5% | 94.8% | -2.01 | -1.80 | -2.48 | -65.6% | 2,157 | 42.3% | 0.74 | +11.7% |
| `alpha_4135_ethusdt_15m_gp_ema20_add_tanh_ret_8_wic_0_3_ls` | ETHUSDT | 15m | long_short | -22.9% | -10.0% | 26.3% | -0.79 | -0.97 | -0.42 | -4.5% | 109 | 34.9% | 0.68 | -56.7% |
| `alpha_4136_ethusdt_30m_kalman_efficiency_trend_12_8_0_4_3_30_so` | ETHUSDT | 30m | short_only | -28.2% | -10.4% | 50.8% | -0.09 | -0.48 | 0.81 | +24.6% | 569 | 32.0% | 0.98 | -37.9% |
| `alpha_4137_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 4h | long_short | +264.7% | +29.6% | 32.2% | 1.09 | 1.43 | 0.20 | +2.9% | 113 | 55.8% | 1.86 | -62.1% |
| `alpha_4138_nasdaq_1d_gp_ema20_min2_fundz_9_sub_r_0_35_so` | NASDAQ | 1d | short_only | +11.5% | +17.1% | 11.8% | 0.83 | -0.17 | 2.38 | +14.1% | 1 | 100.0% | 999.00 | +9.6% |
| `alpha_4139_nasdaq_1h_liquidity_sweep_reversal_24_0_28_16_so` | NASDAQ | 1h | short_only | -16.2% | -22.7% | 24.8% | -1.62 | -3.95 | 2.28 | +8.6% | 96 | 38.5% | 0.68 | +9.3% |
| `alpha_4140_nasdaq_4h_comp_kalman_eff_vwap_volum_filter_so` | NASDAQ | 4h | short_only | +4.5% | +6.6% | 4.9% | 0.74 | 0.41 | 1.21 | +3.3% | 24 | 54.2% | 1.66 | +9.4% |
| `alpha_4141_nasdaq_1h_asymmetric_semivariance_36_0_42_momentum_so` | NASDAQ | 1h | short_only | -16.0% | -22.4% | 17.3% | -1.58 | -2.28 | -0.42 | -2.0% | 65 | 26.1% | 0.54 | +9.3% |
| `alpha_4142_nasdaq_4h_gp_sub_ema20_wick_1_min2_gt_0_45_so` | NASDAQ | 4h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_4143_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 1h | long_short | -20.0% | -27.8% | 24.9% | -2.93 | -3.92 | -0.99 | -2.6% | 174 | 36.8% | 0.61 | +9.3% |
| `alpha_4144_nasdaq_1d_hurst_variance_regime_8_72_0_16_1_8_so` | NASDAQ | 1d | short_only | +0.4% | +0.5% | 0.7% | 0.36 | 0.43 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +9.6% |
| `alpha_4145_nasdaq_30m_kalman_efficiency_trend_12_8_0_4_3_30_lo` | NASDAQ | 30m | long_only | -0.2% | -0.2% | 13.2% | 0.06 | 1.18 | -2.24 | -7.5% | 138 | 34.8% | 1.01 | +9.3% |
| `alpha_4146_nasdaq_4h_liquidity_sweep_reversal_40_0_38_16_so` | NASDAQ | 4h | short_only | -10.0% | -14.3% | 14.6% | -1.48 | -3.05 | 1.59 | +3.6% | 17 | 52.9% | 0.47 | +9.4% |
| `alpha_4147_nasdaq_15m_comp_kalman_eff_ibs_revers_dip_in_ls` | NASDAQ | 15m | long_short | -90.8% | -96.9% | 90.8% | -25.38 | -29.65 | -19.68 | -50.6% | 2,378 | 23.4% | 0.22 | +9.4% |
| `alpha_4148_nasdaq_5m_gp_ema20_min2_fundz_21_sub_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.3% |
| `alpha_4149_nasdaq_4h_hurst_variance_regime_4_36_0_2_2_0_ls` | NASDAQ | 4h | long_short | -25.6% | -35.0% | 33.6% | -2.79 | -5.01 | 1.12 | +3.8% | 156 | 32.0% | 0.54 | +9.4% |
| `alpha_4150_nasdaq_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1d | short_only | -0.0% | -0.1% | 0.8% | -0.03 | -0.69 | 0.83 | +0.4% | 1 | 0.0% | 0.00 | +9.6% |
| `alpha_4151_nasdaq_30m_gp_sub_ema20_ret_4_min2_gt0_0_5_lo` | NASDAQ | 30m | long_only | +1.1% | +1.6% | 0.7% | 1.24 | 1.78 | -2.21 | -0.2% | 3 | 66.7% | 6.68 | +9.3% |
| `alpha_4152_nasdaq_1h_kalman_efficiency_trend_40_8_0_4_3_30_ls` | NASDAQ | 1h | long_short | -15.1% | -21.2% | 23.1% | -1.12 | -0.01 | -3.26 | -14.4% | 68 | 32.4% | 0.70 | +9.3% |
| `alpha_4153_nasdaq_30m_comp_heiken_ma_vwap_volum_dip_in_ls` | NASDAQ | 30m | long_short | -5.8% | -8.3% | 6.3% | -2.87 | -2.68 | -3.54 | -1.8% | 43 | 23.3% | 0.26 | +9.3% |
| `alpha_4154_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | short_only | +1.7% | +2.5% | 4.6% | 0.30 | -0.50 | 1.58 | +4.1% | 20 | 50.0% | 1.22 | +9.4% |
| `alpha_4155_nasdaq_1h_hurst_variance_regime_4_48_0_2_2_0_lo` | NASDAQ | 1h | long_only | -32.2% | -43.2% | 33.3% | -5.29 | -3.99 | -7.87 | -18.3% | 227 | 30.0% | 0.37 | +9.3% |
| `alpha_4156_nasdaq_15m_gp_ema20_min2_mul_fundz_9_v_0_35_so` | NASDAQ | 15m | short_only | -8.2% | -11.7% | 11.1% | -1.87 | -3.99 | 0.53 | +0.9% | 65 | 38.5% | 0.57 | +9.4% |
| `alpha_4157_nasdaq_4h_kalman_efficiency_trend_18_5_0_4_3_30_so` | NASDAQ | 4h | short_only | -10.9% | -15.5% | 15.2% | -1.05 | -2.05 | -0.10 | -1.0% | 15 | 26.7% | 0.31 | +9.4% |
| `alpha_4158_nasdaq_1h_asymmetric_semivariance_60_0_22_momentum_lo` | NASDAQ | 1h | long_only | +7.1% | +10.6% | 10.0% | 0.70 | 1.52 | -1.22 | -4.2% | 46 | 50.0% | 1.36 | +9.3% |
| `alpha_4159_nasdaq_1h_comp_rsi_regime_ibs_revers_dip_in_ls` | NASDAQ | 1h | long_short | -40.2% | -52.7% | 40.2% | -5.59 | -5.62 | -5.58 | -16.0% | 641 | 40.1% | 0.57 | +9.3% |
| `alpha_4160_nasdaq_1d_hurst_variance_regime_8_72_0_2_2_0_so` | NASDAQ | 1d | short_only | +0.2% | +0.3% | 0.7% | 0.19 | 0.23 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +9.6% |
| `alpha_4161_nasdaq_4h_liquidity_sweep_reversal_60_0_28_6_so` | NASDAQ | 4h | short_only | -1.9% | -2.7% | 9.6% | -0.41 | -1.55 | 1.98 | +2.7% | 26 | 34.6% | 0.84 | +9.4% |
| `alpha_4162_nasdaq_5m_gp_sub_ema20_gt10_ret_4_min_0_5_lo` | NASDAQ | 5m | long_only | -0.1% | -0.2% | 0.1% | -1.21 | -1.45 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | +9.3% |
| `alpha_4163_nasdaq_30m_kalman_efficiency_trend_12_8_0_55_3_30_lo` | NASDAQ | 30m | long_only | -0.3% | -0.5% | 13.6% | 0.04 | 1.07 | -2.12 | -6.8% | 125 | 32.8% | 1.01 | +9.3% |
| `alpha_4164_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 1h | long_short | -19.6% | -27.2% | 23.4% | -2.50 | -2.92 | -1.65 | -4.6% | 168 | 37.5% | 0.67 | +9.3% |
| `alpha_4165_nasdaq_1d_gp_ema20_min2_gt05_fundz_21_0_3_ls` | NASDAQ | 1d | long_short | +1.1% | +1.6% | 9.7% | 0.18 | -1.37 | 1.36 | +7.3% | 2 | 50.0% | 1.26 | +9.6% |
| `alpha_4166_nasdaq_15m_comp_kalman_eff_donchian_b_filter_so` | NASDAQ | 15m | short_only | -23.9% | -32.8% | 28.4% | -2.43 | -4.83 | 0.33 | +1.0% | 240 | 24.6% | 0.65 | +9.4% |
| `alpha_4167_nasdaq_1h_liquidity_sweep_reversal_60_0_38_6_lo` | NASDAQ | 1h | long_only | -11.1% | -15.7% | 14.8% | -1.74 | -3.05 | -0.74 | -2.4% | 64 | 37.5% | 0.56 | +9.3% |
| `alpha_4168_nasdaq_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1d | short_only | -2.2% | -3.1% | 2.6% | -1.55 | -0.69 | -2.66 | -1.8% | 1 | 0.0% | 0.00 | +9.6% |
| `alpha_4169_nasdaq_4h_hurst_variance_regime_4_48_0_12_1_6_ls` | NASDAQ | 4h | long_short | -25.7% | -35.1% | 34.7% | -2.32 | -4.78 | 1.28 | +5.6% | 196 | 34.7% | 0.64 | +9.4% |
| `alpha_4170_nasdaq_30m_comp_heiken_ma_impulse_ef_agree_lo` | NASDAQ | 30m | long_only | -19.1% | -26.6% | 25.8% | -2.73 | -2.53 | -3.30 | -6.6% | 224 | 33.0% | 0.66 | +9.3% |
| `alpha_4171_nasdaq_1h_asymmetric_semivariance_60_0_32_momentum_lo` | NASDAQ | 1h | long_only | +5.2% | +7.6% | 9.8% | 0.62 | 0.86 | 0.11 | +0.1% | 44 | 47.7% | 1.34 | +9.3% |
| `alpha_4172_nasdaq_15m_gp_ema20_mul_ret_32_volr_6_0_3_ls` | NASDAQ | 15m | long_short | -3.0% | -4.4% | 8.5% | -0.69 | -1.41 | 0.49 | +0.7% | 91 | 31.9% | 0.83 | +9.4% |
| `alpha_4173_nasdaq_4h_kalman_efficiency_trend_18_5_0_55_3_30_so` | NASDAQ | 4h | short_only | -12.6% | -17.8% | 14.2% | -1.32 | -2.26 | -0.56 | -2.9% | 13 | 23.1% | 0.26 | +9.4% |
| `alpha_4174_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti` | NASDAQ | 4h | long_short | -3.8% | -5.5% | 4.2% | -1.55 | -0.79 | -3.42 | -2.4% | 5 | 20.0% | 0.03 | +9.4% |
| `alpha_4175_nasdaq_30m_gp_ema20_min2_eff_8_ema20_r_0_5_lo` | NASDAQ | 30m | long_only | +0.8% | +1.2% | 1.6% | 0.46 | 1.40 | -2.85 | -1.2% | 9 | 55.6% | 1.52 | +9.3% |
| `alpha_4176_nasdaq_1d_hurst_variance_regime_8_96_0_12_1_6_so` | NASDAQ | 1d | short_only | -1.5% | -2.2% | 5.1% | -0.33 | -0.40 | -0.15 | -0.2% | 2 | 50.0% | 0.51 | +9.6% |
| `alpha_4177_nasdaq_1h_kalman_efficiency_trend_40_8_0_55_3_30_ls` | NASDAQ | 1h | long_short | -17.7% | -24.7% | 26.0% | -1.43 | -0.22 | -3.85 | -15.5% | 61 | 27.9% | 0.63 | +9.3% |
| `alpha_4178_nasdaq_4h_comp_rsi_regime_vwap_volum_dip_in_ls` | NASDAQ | 4h | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_4179_nasdaq_1h_liquidity_sweep_reversal_60_0_38_10_lo` | NASDAQ | 1h | long_only | -10.5% | -15.0% | 16.1% | -1.46 | -2.59 | -0.34 | -1.3% | 56 | 46.4% | 0.61 | +9.3% |
| `alpha_4180_nasdaq_30m_kalman_efficiency_trend_12_8_0_55_3_30_so` | NASDAQ | 30m | short_only | -12.7% | -17.9% | 16.0% | -1.20 | -2.57 | 0.74 | +2.7% | 115 | 25.2% | 0.73 | +9.3% |
| `alpha_4181_nasdaq_5m_gp_ema20_mul_fundz_42_fundz_0_5_lo` | NASDAQ | 5m | long_only | -32.0% | -42.9% | 34.6% | -6.13 | -6.12 | -6.28 | -13.1% | 367 | 35.7% | 0.45 | +9.3% |
| `alpha_4182_nasdaq_15m_comp_kalman_eff_vwap_volum_filter_so` | NASDAQ | 15m | short_only | -33.7% | -45.1% | 34.3% | -5.26 | -6.57 | -3.88 | -11.7% | 339 | 28.0% | 0.49 | +9.4% |
| `alpha_4183_nasdaq_4h_liquidity_sweep_reversal_60_0_28_10_so` | NASDAQ | 4h | short_only | +1.0% | +1.5% | 8.8% | 0.22 | -0.83 | 2.40 | +4.5% | 17 | 52.9% | 1.13 | +9.4% |
| `alpha_4184_nasdaq_1h_hurst_variance_regime_3_96_0_2_2_0_ls` | NASDAQ | 1h | long_short | -27.6% | -37.5% | 30.6% | -4.09 | -4.27 | -3.85 | -10.4% | 292 | 32.9% | 0.52 | +9.3% |
| `alpha_4185_nasdaq_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.6% |
| `alpha_4186_nasdaq_1h_asymmetric_semivariance_36_0_22_contrarian` | NASDAQ | 1h | long_short | -14.6% | -20.6% | 22.0% | -1.01 | -0.98 | -1.08 | -5.4% | 177 | 49.1% | 0.79 | +9.3% |
| `alpha_4187_nasdaq_30m_comp_rsi_regime_vwap_volum_dip_in_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.3% |
| `alpha_4188_nasdaq_1h_gp_ema20_min2_mul_ret_32_wi_0_3_ls` | NASDAQ | 1h | long_short | -17.7% | -24.7% | 17.8% | -3.74 | -3.94 | -3.96 | -8.5% | 36 | 33.3% | 0.18 | +9.3% |
| `alpha_4189_nasdaq_4h_hurst_variance_regime_8_48_0_2_2_0_lo` | NASDAQ | 4h | long_only | -12.3% | -17.4% | 20.2% | -1.45 | -1.43 | -1.53 | -4.8% | 52 | 36.5% | 0.54 | +9.4% |
| `alpha_4190_nasdaq_1d_gp_ema20_min2_mul_ret_8_vol_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.6% |
| `alpha_4191_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 4h | short_only | +2.8% | +4.2% | 5.7% | 0.40 | 0.54 | 0.29 | +0.8% | 28 | 57.1% | 1.22 | +9.4% |
| `alpha_4192_nasdaq_30m_kalman_efficiency_trend_18_3_0_25_3_30_lo` | NASDAQ | 30m | long_only | -8.4% | -12.0% | 17.5% | -0.96 | 0.60 | -4.94 | -11.4% | 117 | 29.1% | 0.81 | +9.3% |
| `alpha_4193_nasdaq_1d_hurst_variance_regime_8_96_0_16_1_8_so` | NASDAQ | 1d | short_only | -0.3% | -0.5% | 3.0% | -0.12 | -0.10 | -0.16 | -0.2% | 1 | 0.0% | 0.00 | +9.6% |
| `alpha_4194_nasdaq_15m_gp_min2_diff4_volr_6_24_ema_0_3_ls` | NASDAQ | 15m | long_short | -23.6% | -32.4% | 27.6% | -5.80 | -10.06 | 0.08 | +0.1% | 237 | 24.9% | 0.39 | +9.4% |
| `alpha_4195_nasdaq_4h_liquidity_sweep_reversal_60_0_28_16_so` | NASDAQ | 4h | short_only | -0.7% | -1.0% | 10.3% | -0.05 | -1.35 | 2.97 | +6.0% | 15 | 60.0% | 0.98 | +9.4% |
| `alpha_4196_nasdaq_1h_comp_rsi_regime_liquidity_dip_in_lo` | NASDAQ | 1h | long_only | -1.1% | -1.6% | 4.2% | -0.22 | -0.10 | -0.49 | -0.7% | 44 | 52.3% | 0.92 | +9.3% |
| `alpha_4197_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | long_short | -5.4% | -7.8% | 13.1% | -0.97 | -3.09 | 3.00 | +5.7% | 94 | 42.5% | 0.80 | +9.3% |
| `alpha_4198_xauusd_4h_gp_ema20_min2_mul_ret_4_wic_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +109.5% |
| `alpha_4199_xauusd_1d_kalman_efficiency_trend_40_8_0_25_3_30_ls` | XAUUSD | 1d | long_short | +58.8% | +8.0% | 24.6% | 0.54 | 0.00 | 1.22 | +63.8% | 23 | 47.8% | 2.61 | +99.5% |
| `alpha_4200_xauusd_1d_comp_rsi_regime_donchian_b_filter_lo` | XAUUSD | 1d | long_only | +46.8% | +6.6% | 21.9% | 0.56 | 0.67 | 0.49 | +14.0% | 29 | 41.4% | 2.24 | +99.5% |
| `alpha_4201_xauusd_4h_asymmetric_semivariance_24_0_42_momentum_lo` | XAUUSD | 4h | long_only | +69.3% | +11.1% | 13.1% | 0.92 | 0.75 | 1.25 | +32.6% | 168 | 47.0% | 1.75 | +109.5% |
| `alpha_4202_xauusd_1d_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | XAUUSD | 1d | long_short | +15.4% | +2.4% | 10.6% | 0.39 | 0.50 | 0.25 | +3.3% | 22 | 50.0% | 1.72 | +99.5% |
| `alpha_4203_xauusd_1h_gp_ema20_min2_ema20_wick_4_0_35_so` | XAUUSD | 1h | short_only | +1.8% | +0.4% | 27.6% | 0.09 | -0.54 | 0.59 | +11.8% | 132 | 42.4% | 1.06 | +105.8% |
| `alpha_4204_xauusd_4h_kalman_efficiency_trend_18_8_0_25_3_30_so` | XAUUSD | 4h | short_only | +18.1% | +3.4% | 22.3% | 0.38 | 0.21 | 0.64 | +12.7% | 89 | 39.3% | 1.34 | +109.5% |
| `alpha_4205_xauusd_1d_hurst_variance_regime_8_48_0_12_1_6_lo` | XAUUSD | 1d | long_only | -6.0% | -1.0% | 24.4% | -0.06 | 0.01 | -0.15 | -5.2% | 59 | 49.1% | 0.95 | +99.5% |
| `alpha_4206_xauusd_30m_gp_ema20_min2_ret_32_sub_re_0_5_lo` | XAUUSD | 30m | long_only | +13.5% | +4.3% | 6.4% | 0.91 | 1.39 | -0.06 | -0.4% | 63 | 50.8% | 1.84 | +86.0% |
| `alpha_4207_xauusd_1h_comp_kalman_eff_ibs_revers_dip_in_ls` | XAUUSD | 1h | long_short | -21.4% | -5.8% | 30.8% | -0.43 | -0.13 | -0.83 | -18.1% | 2,640 | 53.2% | 0.94 | +105.8% |
| `alpha_4208_xauusd_4h_liquidity_sweep_reversal_40_0_28_16_so` | XAUUSD | 4h | short_only | -32.8% | -7.7% | 44.0% | -0.61 | -0.43 | -0.93 | -20.9% | 147 | 49.0% | 0.69 | +109.5% |
| `alpha_4209_xauusd_5m_gp_ema20_min2_ret_32_sub_vo_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_4210_xauusd_1d_asymmetric_semivariance_36_0_32_contrarian` | XAUUSD | 1d | long_short | -55.0% | -12.5% | 57.1% | -0.62 | -0.78 | -0.53 | -27.9% | 43 | 46.5% | 0.40 | +99.5% |
| `alpha_4211_xauusd_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | XAUUSD | 4h | long_only | +1.8% | +0.4% | 2.3% | 0.21 | -0.04 | 0.56 | +2.0% | 19 | 47.4% | 1.49 | +109.5% |
| `alpha_4212_xauusd_1d_liquidity_sweep_reversal_24_0_38_6_so` | XAUUSD | 1d | short_only | -30.6% | -5.9% | 47.8% | -0.55 | -0.69 | -0.43 | -12.2% | 56 | 44.6% | 0.43 | +99.5% |
| `alpha_4213_xauusd_4h_comp_heiken_ma_donchian_b_filter_ls` | XAUUSD | 4h | long_short | +20.0% | +3.7% | 23.0% | 0.30 | 0.26 | 0.39 | +9.8% | 263 | 40.3% | 1.14 | +109.5% |
| `alpha_4214_xauusd_15m_gp_ema20_min2_ret_32_sub_re_0_35_so` | XAUUSD | 15m | short_only | -8.9% | -3.7% | 31.8% | -0.16 | -1.21 | 1.84 | +26.9% | 552 | 27.7% | 0.96 | +62.2% |
| `alpha_4215_xauusd_4h_hurst_variance_regime_4_48_0_12_1_6_lo` | XAUUSD | 4h | long_only | -36.5% | -8.7% | 39.6% | -0.95 | -0.68 | -1.41 | -23.5% | 563 | 42.1% | 0.74 | +109.5% |
| `alpha_4216_xauusd_1d_kalman_efficiency_trend_40_8_0_4_3_30_ls` | XAUUSD | 1d | long_short | +46.3% | +6.6% | 29.6% | 0.47 | -0.10 | 1.16 | +57.7% | 20 | 45.0% | 2.20 | +99.5% |
| `alpha_4217_xauusd_1h_comp_hurst_vari_donchian_b_filter_lo` | XAUUSD | 1h | long_only | -6.9% | -1.8% | 21.9% | -0.22 | 1.25 | -1.73 | -20.3% | 473 | 44.8% | 0.93 | +105.8% |
| `alpha_4218_xauusd_1d_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 1d | long_short | +67.2% | +8.9% | 11.2% | 0.84 | 0.59 | 1.23 | +38.3% | 78 | 55.1% | 2.18 | +99.5% |
| `alpha_4219_xauusd_4h_asymmetric_semivariance_24_0_42_momentum_so` | XAUUSD | 4h | short_only | -39.7% | -9.6% | 47.7% | -0.87 | -0.82 | -1.01 | -20.5% | 149 | 38.9% | 0.59 | +109.5% |
| `alpha_4220_xauusd_30m_gp_ema20_min2_min2_ret_4_wi_0_45_so` | XAUUSD | 30m | short_only | -20.3% | -7.2% | 31.8% | -0.57 | -1.31 | 0.13 | +0.7% | 469 | 38.0% | 0.86 | +86.0% |
| `alpha_4221_xauusd_1d_hurst_variance_regime_8_48_0_16_1_8_lo` | XAUUSD | 1d | long_only | -9.2% | -1.6% | 20.4% | -0.15 | -0.03 | -0.33 | -7.8% | 56 | 44.6% | 0.86 | +99.5% |
| `alpha_4222_xauusd_4h_kalman_efficiency_trend_18_8_0_55_3_30_ls` | XAUUSD | 4h | long_short | +27.8% | +5.0% | 25.5% | 0.39 | 0.41 | 0.40 | +10.0% | 169 | 37.9% | 1.25 | +109.5% |
| `alpha_4223_xauusd_4h_liquidity_sweep_reversal_40_0_38_6_so` | XAUUSD | 4h | short_only | -13.7% | -2.9% | 26.0% | -0.37 | -0.25 | -0.63 | -7.3% | 189 | 44.4% | 0.83 | +109.5% |
| `alpha_4224_xauusd_1h_gp_ema20_min2_mul_volr_12_4_0_3_ls` | XAUUSD | 1h | long_short | +5.5% | +1.3% | 26.6% | 0.17 | -0.64 | 0.90 | +22.8% | 313 | 44.1% | 1.06 | +105.8% |
| `alpha_4225_xauusd_1d_comp_heiken_ma_donchian_b_filter_lo` | XAUUSD | 1d | long_only | +52.2% | +7.3% | 17.2% | 0.60 | 0.61 | 0.66 | +21.0% | 28 | 42.9% | 2.40 | +99.5% |
| `alpha_4226_xauusd_5m_gp_ema20_mul_mul_ret_8_wick_0_45_so` | XAUUSD | 5m | short_only | -0.2% | -0.1% | 0.6% | -0.67 | 0.15 | -1.81 | -0.2% | 4 | 25.0% | 0.26 | +9.2% |
| `alpha_4227_xauusd_1d_asymmetric_semivariance_36_0_42_contrarian` | XAUUSD | 1d | long_short | -20.0% | -3.6% | 41.6% | -0.15 | -0.55 | 0.34 | +9.8% | 37 | 54.0% | 0.78 | +99.5% |
| `alpha_4228_ethusdt_4h_gp_ema20_min2_mul_ret_8_vsu_0_45_so` | ETHUSDT | 4h | short_only | +35.1% | +6.2% | 48.5% | 0.35 | 0.44 | 0.14 | -0.8% | 68 | 52.9% | 1.29 | -62.1% |
| `alpha_4229_ethusdt_1d_kalman_efficiency_trend_40_8_0_4_3_30_so` | ETHUSDT | 1d | short_only | -42.2% | -8.8% | 78.2% | -0.07 | -0.77 | 1.65 | +151.7% | 12 | 50.0% | 0.91 | +147.5% |
| `alpha_4230_ethusdt_4h_comp_heiken_ma_vwap_volum_dip_in_lo` | ETHUSDT | 4h | long_only | -4.4% | -0.9% | 8.9% | -0.29 | -0.35 | 0.07 | +0.1% | 28 | 50.0% | 0.70 | -62.1% |
| `alpha_4231_ethusdt_1h_asymmetric_semivariance_36_0_42_momentum_l` | ETHUSDT | 1h | long_only | -32.5% | -9.4% | 66.5% | -0.07 | 0.21 | -0.77 | -33.8% | 320 | 34.7% | 0.98 | +11.7% |
| `alpha_4232_ethusdt_1d_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 1d | short_only | +112.2% | +13.4% | 19.9% | 0.71 | 0.24 | 1.59 | +89.4% | 14 | 71.4% | 8.56 | +147.5% |
| `alpha_4233_ethusdt_5m_gp_ema20_min2_mul_fundz_42_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -36.7% |
| `alpha_4234_ethusdt_30m_kalman_efficiency_trend_18_3_0_4_3_30_ls` | ETHUSDT | 30m | long_short | -41.2% | -16.2% | 60.6% | -0.13 | -0.13 | -0.11 | -13.2% | 714 | 30.4% | 0.98 | -37.9% |
| `alpha_4235_ethusdt_1h_liquidity_sweep_reversal_24_0_28_10_ls` | ETHUSDT | 1h | long_short | -89.8% | -43.5% | 91.7% | -1.13 | -1.28 | -0.78 | -40.4% | 1,278 | 54.4% | 0.83 | +11.7% |
| `alpha_4236_ethusdt_4h_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 4h | short_only | +37.5% | +6.6% | 28.4% | 0.39 | 0.45 | 0.24 | +4.4% | 99 | 38.4% | 1.26 | -62.1% |
| `alpha_4237_ethusdt_15m_gp_ema20_min2_gt05_volr_8_3_0_3_ls` | ETHUSDT | 15m | long_short | -37.7% | -17.5% | 41.1% | -1.41 | -1.61 | -0.82 | -6.0% | 81 | 42.0% | 0.45 | -56.7% |
| `alpha_4238_ethusdt_30m_comp_heiken_ma_donchian_b_filter_lo` | ETHUSDT | 30m | long_only | -29.6% | -11.0% | 55.9% | -0.10 | 0.09 | -0.58 | -22.1% | 720 | 31.4% | 0.98 | -37.9% |
| `alpha_4239_ethusdt_1d_hurst_variance_regime_4_48_0_2_2_0_so` | ETHUSDT | 1d | short_only | -66.3% | -16.6% | 68.4% | -0.74 | -0.81 | -0.67 | -33.4% | 56 | 33.9% | 0.46 | +147.5% |
| `alpha_4240_ethusdt_4h_kalman_efficiency_trend_28_3_0_25_3_30_so` | ETHUSDT | 4h | short_only | +12.7% | +2.4% | 57.1% | 0.25 | 0.10 | 0.59 | +24.6% | 74 | 41.9% | 1.20 | -62.1% |
| `alpha_4241_ethusdt_30m_gp_ema20_min2_fundz_9_sub_r_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -37.9% |
| `alpha_4242_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp` | ETHUSDT | 1h | long_short | -91.9% | -46.7% | 93.8% | -1.54 | -1.86 | -0.79 | -34.7% | 975 | 55.4% | 0.74 | +11.7% |
| `alpha_4243_ethusdt_1d_comp_heiken_ma_ibs_revers_dip_in_so` | ETHUSDT | 1d | short_only | -23.4% | -4.4% | 70.2% | 0.08 | -0.27 | 1.09 | +71.0% | 104 | 60.6% | 1.06 | +147.5% |
| `alpha_4244_ethusdt_4h_liquidity_sweep_reversal_60_0_38_16_so` | ETHUSDT | 4h | short_only | -66.3% | -19.6% | 76.9% | -0.59 | -0.61 | -0.53 | -25.0% | 97 | 54.6% | 0.70 | -62.1% |
| `alpha_4245_ethusdt_1h_hurst_variance_regime_4_36_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -93.9% | -50.3% | 94.2% | -2.23 | -2.08 | -2.56 | -63.9% | 1,802 | 40.2% | 0.70 | +11.7% |
| `alpha_4246_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_3_ls` | ETHUSDT | 1d | long_short | +33.9% | +5.0% | 9.7% | 0.51 | -0.13 | 1.11 | +38.5% | 2 | 100.0% | 999.00 | +147.5% |
| `alpha_4247_ethusdt_1h_kalman_efficiency_trend_40_5_0_4_3_30_ls` | ETHUSDT | 1h | long_short | +28.2% | +6.4% | 40.8% | 0.36 | 0.61 | -0.19 | -20.5% | 307 | 33.2% | 1.13 | +11.7% |
| `alpha_4248_ethusdt_4h_hurst_variance_regime_8_96_0_2_2_0_lo` | ETHUSDT | 4h | long_only | -77.6% | -25.9% | 78.2% | -0.95 | -1.17 | -0.48 | -24.3% | 286 | 35.7% | 0.66 | -62.1% |
| `alpha_4249_ethusdt_1h_comp_heiken_ma_vwap_volum_dip_in_lo` | ETHUSDT | 1h | long_only | -8.1% | -2.1% | 9.3% | -0.47 | -0.52 | -0.35 | -1.9% | 87 | 40.2% | 0.71 | +11.7% |
| `alpha_4250_ethusdt_1h_asymmetric_semivariance_36_0_22_momentum_s` | ETHUSDT | 1h | short_only | -79.3% | -32.6% | 84.5% | -0.60 | -1.08 | 0.50 | +16.4% | 446 | 36.3% | 0.83 | +11.7% |
| `alpha_4251_ethusdt_5m_gp_ema20_min2_eff_8_sub_ret_0_5_lo` | ETHUSDT | 5m | long_only | -0.1% | -0.1% | 2.7% | -0.07 | -0.18 | 1.51 | +0.1% | 6 | 50.0% | 0.92 | -36.7% |
| `alpha_4252_ethusdt_30m_kalman_efficiency_trend_18_3_0_55_3_30_ls` | ETHUSDT | 30m | long_short | -35.0% | -13.3% | 54.4% | -0.10 | 0.17 | -0.75 | -32.0% | 553 | 32.0% | 0.99 | -37.9% |
| `alpha_4253_ethusdt_1d_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 1d | short_only | +32.1% | +4.7% | 17.6% | 0.39 | 0.24 | 0.64 | +20.2% | 10 | 60.0% | 2.54 | +147.5% |
| `alpha_4254_ethusdt_15m_gp_ema20_min2_mul_ret_8_wic_0_3_ls` | ETHUSDT | 15m | long_short | -33.2% | -15.1% | 56.8% | -0.13 | -0.20 | 0.06 | -3.1% | 1,001 | 39.0% | 0.98 | -56.7% |
| `alpha_4255_ethusdt_1h_liquidity_sweep_reversal_60_0_38_16_lo` | ETHUSDT | 1h | long_only | +15.3% | +3.6% | 51.4% | 0.27 | 0.55 | -0.27 | -15.5% | 271 | 53.1% | 1.10 | +11.7% |
| `alpha_4256_ethusdt_30m_comp_heiken_ma_donchian_b_filter_ls` | ETHUSDT | 30m | long_short | -64.8% | -29.3% | 71.0% | -0.37 | -0.34 | -0.43 | -27.4% | 1,431 | 32.2% | 0.95 | -37.9% |
| `alpha_4257_ethusdt_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | ETHUSDT | 4h | short_only | +133.2% | +18.5% | 31.2% | 0.75 | 0.83 | 0.53 | +15.6% | 219 | 47.0% | 1.38 | -62.1% |
| `alpha_4258_ethusdt_1d_hurst_variance_regime_4_72_0_12_1_6_so` | ETHUSDT | 1d | short_only | -82.4% | -25.2% | 86.4% | -0.83 | -0.85 | -0.79 | -39.9% | 91 | 37.4% | 0.55 | +147.5% |
| `alpha_4259_ethusdt_1d_kalman_efficiency_trend_40_8_0_55_3_30_lo` | ETHUSDT | 1d | long_only | +20.0% | +3.1% | 60.5% | 0.28 | 0.33 | 0.13 | -0.9% | 12 | 41.7% | 1.68 | +147.5% |
| `alpha_4260_ethusdt_4h_comp_rsi_regime_liquidity_dip_in_ls` | ETHUSDT | 4h | long_short | -6.4% | -1.3% | 44.0% | 0.04 | 0.03 | 0.07 | -0.5% | 150 | 51.3% | 1.02 | -62.1% |
| `alpha_4261_ethusdt_1h_asymmetric_semivariance_36_0_32_momentum_s` | ETHUSDT | 1h | short_only | -70.6% | -26.4% | 80.1% | -0.52 | -1.07 | 0.79 | +33.9% | 388 | 34.5% | 0.85 | +11.7% |
| `alpha_4262_ethusdt_30m_gp_ema20_min2_ret_32_sub_re_0_5_lo` | ETHUSDT | 30m | long_only | +11.5% | +3.7% | 13.0% | 0.40 | 0.64 | -0.19 | -2.1% | 62 | 45.2% | 1.27 | -37.9% |
| `alpha_4263_ethusdt_4h_hurst_variance_regime_4_72_0_12_1_6_ls` | ETHUSDT | 4h | long_short | -96.7% | -49.5% | 97.2% | -1.47 | -1.59 | -1.18 | -54.7% | 1,154 | 38.6% | 0.74 | -62.1% |
| `alpha_4264_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 1h | long_only | -3.6% | -0.9% | 42.6% | 0.10 | -0.02 | 0.39 | +8.4% | 435 | 59.1% | 1.03 | +11.7% |
| `alpha_4265_ethusdt_4h_kalman_efficiency_trend_28_3_0_4_3_30_so` | ETHUSDT | 4h | short_only | -37.1% | -8.9% | 71.4% | -0.08 | -0.11 | -0.02 | -9.3% | 65 | 38.5% | 0.91 | -62.1% |
| `alpha_4266_ethusdt_1h_gp_ema20_min2_fundz_9_sub_r_0_3_ls` | ETHUSDT | 1h | long_short | -72.7% | -27.8% | 85.8% | -0.35 | -0.99 | 1.03 | +64.5% | 281 | 40.9% | 0.87 | +11.7% |
| `alpha_4267_ethusdt_1h_liquidity_sweep_reversal_24_0_28_16_ls` | ETHUSDT | 1h | long_short | -93.5% | -49.6% | 94.9% | -1.14 | -0.83 | -1.82 | -73.4% | 1,091 | 54.7% | 0.80 | +11.7% |
| `alpha_4268_ethusdt_30m_comp_heiken_ma_impulse_ef_agree_lo` | ETHUSDT | 30m | long_only | -45.6% | -18.3% | 51.2% | -0.53 | -0.34 | -0.99 | -26.4% | 936 | 39.5% | 0.91 | -37.9% |
| `alpha_4269_ethusdt_5m_gp_ema20_min2_mul_fundz_42_0_45_so` | ETHUSDT | 5m | short_only | -55.4% | -42.2% | 57.0% | -2.62 | -2.89 | -1.87 | -11.9% | 1,007 | 41.6% | 0.75 | -36.7% |
| `alpha_4270_ethusdt_1d_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 1d | short_only | +62.3% | +8.4% | 15.2% | 0.56 | 0.17 | 1.26 | +53.1% | 9 | 77.8% | 5.17 | +147.5% |
| `alpha_4271_ethusdt_30m_kalman_efficiency_trend_12_3_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -4.6% | -1.6% | 42.5% | 0.14 | 0.15 | 0.12 | -1.4% | 495 | 28.5% | 1.04 | -37.9% |
| `alpha_4272_ethusdt_15m_gp_ema20_min2_mul_fundz_9_r_0_3_ls` | ETHUSDT | 15m | long_short | -57.7% | -29.5% | 62.6% | -1.19 | -1.65 | 0.33 | +3.4% | 623 | 46.2% | 0.80 | -56.7% |
| `alpha_4273_ethusdt_1h_hurst_variance_regime_4_36_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -90.6% | -44.7% | 91.0% | -2.14 | -1.88 | -2.69 | -61.0% | 1,519 | 39.6% | 0.69 | +11.7% |
| `alpha_4274_ethusdt_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | ETHUSDT | 4h | short_only | +149.3% | +20.1% | 38.6% | 0.72 | 0.85 | 0.40 | +12.5% | 182 | 42.9% | 1.37 | -62.1% |
| `alpha_4275_ethusdt_1d_hurst_variance_regime_4_72_0_16_1_8_so` | ETHUSDT | 1d | short_only | -66.6% | -16.7% | 72.4% | -0.64 | -0.79 | -0.28 | -15.9% | 60 | 36.7% | 0.62 | +147.5% |
| `alpha_4276_ethusdt_1h_comp_rsi_regime_liquidity_dip_in_ls` | ETHUSDT | 1h | long_short | -48.8% | -15.4% | 58.1% | -0.86 | -0.94 | -0.67 | -13.5% | 473 | 42.5% | 0.79 | +11.7% |
| `alpha_4277_ethusdt_1d_kalman_efficiency_trend_40_8_0_55_3_30_so` | ETHUSDT | 1d | short_only | -31.5% | -6.1% | 70.8% | -0.01 | -0.65 | 1.41 | +123.5% | 11 | 45.5% | 0.99 | +147.5% |
| `alpha_4278_ethusdt_1h_asymmetric_semivariance_24_0_42_contrarian` | ETHUSDT | 1h | long_short | -79.9% | -33.1% | 88.0% | -0.51 | -0.23 | -1.11 | -59.8% | 1,043 | 60.3% | 0.90 | +11.7% |
| `alpha_4279_ethusdt_4h_comp_hurst_vari_ibs_revers_dip_in_lo` | ETHUSDT | 4h | long_only | -61.2% | -17.3% | 64.1% | -0.67 | -0.47 | -1.03 | -40.7% | 335 | 54.0% | 0.77 | -62.1% |
| `alpha_4280_ethusdt_1d_gp_ema20_min2_min2_fundz_42_0_3_ls` | ETHUSDT | 1d | long_short | -100.0% | -100.0% | 100.0% | 0.49 | 0.58 | 0.00 | +0.0% | 13 | 61.5% | 0.87 | +147.5% |
| `alpha_4281_ethusdt_1h_liquidity_sweep_reversal_24_0_38_6_ls` | ETHUSDT | 1h | long_short | -90.5% | -44.5% | 90.8% | -1.55 | -1.49 | -1.69 | -53.8% | 1,346 | 51.2% | 0.77 | +11.7% |
| `alpha_4282_ethusdt_4h_kalman_efficiency_trend_18_3_0_4_3_30_lo` | ETHUSDT | 4h | long_only | +70.9% | +11.3% | 43.3% | 0.50 | 0.69 | -0.06 | -7.5% | 78 | 35.9% | 1.42 | -62.1% |
| `alpha_4283_ethusdt_5m_gp_ema20_min2_min2_fundz_21_0_5_lo` | ETHUSDT | 5m | long_only | -0.4% | -0.2% | 1.2% | -0.82 | -0.99 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | -36.7% |
| `alpha_4284_ethusdt_4h_hurst_variance_regime_4_72_0_16_1_8_ls` | ETHUSDT | 4h | long_short | -90.5% | -37.6% | 92.0% | -1.13 | -1.14 | -1.11 | -46.5% | 824 | 37.6% | 0.75 | -62.1% |
| `alpha_4285_ethusdt_30m_comp_asymmetric_vwap_volum_dip_in_so` | ETHUSDT | 30m | short_only | -33.5% | -12.7% | 34.9% | -0.99 | -1.16 | -0.45 | -4.1% | 164 | 39.0% | 0.69 | -37.9% |
| `alpha_4286_ethusdt_1h_kalman_efficiency_trend_18_8_0_55_3_30_so` | ETHUSDT | 1h | short_only | -12.9% | -3.4% | 43.2% | 0.06 | -0.07 | 0.32 | +6.1% | 255 | 33.3% | 1.02 | +11.7% |
| `alpha_4287_ethusdt_15m_gp_ema20_min2_sub_ret_8_vol_0_35_so` | ETHUSDT | 15m | short_only | -22.3% | -9.7% | 53.0% | -0.18 | 0.66 | -2.65 | -41.2% | 379 | 39.6% | 0.96 | -56.7% |
| `alpha_4288_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 1h | long_only | -23.2% | -6.4% | 43.1% | -0.41 | -0.97 | 1.08 | +16.5% | 233 | 55.4% | 0.86 | +11.7% |
| `alpha_4289_ethusdt_30m_kalman_efficiency_trend_12_3_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -24.2% | -8.8% | 51.9% | -0.09 | 0.00 | -0.34 | -13.0% | 398 | 28.9% | 0.99 | -37.9% |
| `alpha_4290_ethusdt_1d_hurst_variance_regime_4_72_0_2_2_0_so` | ETHUSDT | 1d | short_only | -55.4% | -12.6% | 66.3% | -0.66 | -0.88 | -0.25 | -12.0% | 44 | 34.1% | 0.58 | +147.5% |
| `alpha_4291_ethusdt_1h_asymmetric_semivariance_36_0_22_contrarian` | ETHUSDT | 1h | long_short | -88.8% | -42.2% | 95.0% | -0.69 | -0.74 | -0.58 | -46.2% | 974 | 59.9% | 0.87 | +11.7% |
| `alpha_4292_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | ETHUSDT | 4h | short_only | +30.6% | +5.5% | 27.7% | 0.35 | 0.19 | 0.73 | +22.5% | 148 | 46.6% | 1.19 | -62.1% |
| `alpha_4293_ethusdt_4h_gp_ema20_mul_eff_8_volr_8_3_0_5_lo` | ETHUSDT | 4h | long_only | +6.6% | +1.3% | 5.1% | 0.33 | 0.00 | 0.60 | +6.6% | 1 | 100.0% | 999.00 | -62.1% |
| `alpha_4294_ethusdt_1h_liquidity_sweep_reversal_24_0_38_10_ls` | ETHUSDT | 1h | long_short | -89.5% | -43.1% | 91.1% | -1.20 | -1.08 | -1.45 | -55.4% | 1,184 | 54.6% | 0.81 | +11.7% |
| `alpha_4295_ethusdt_30m_comp_rsi_regime_vwap_volum_filter_lo` | ETHUSDT | 30m | long_only | -47.4% | -19.2% | 53.2% | -0.54 | -0.21 | -1.51 | -32.5% | 1,175 | 39.3% | 0.92 | -37.9% |
| `alpha_4296_ethusdt_1d_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 1d | short_only | -58.2% | -13.6% | 65.7% | -0.55 | -0.66 | -0.23 | -8.9% | 25 | 40.0% | 0.42 | +147.5% |
| `alpha_4297_ethusdt_30m_gp_ema20_min2_vsurge_36_wic_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -37.9% |
| `alpha_4298_ethusdt_4h_hurst_variance_regime_4_72_0_2_2_0_ls` | ETHUSDT | 4h | long_short | -86.7% | -33.2% | 87.5% | -1.27 | -1.30 | -1.20 | -41.3% | 572 | 37.4% | 0.69 | -62.1% |
| `alpha_4299_ethusdt_4h_comp_rsi_regime_ibs_revers_dip_in_ls` | ETHUSDT | 4h | long_short | -78.5% | -26.5% | 85.2% | -0.57 | -0.66 | -0.36 | -27.9% | 925 | 49.8% | 0.89 | -62.1% |
| `alpha_4300_ethusdt_1h_asymmetric_semivariance_36_0_42_momentum_s` | ETHUSDT | 1h | short_only | -67.0% | -24.2% | 73.2% | -0.55 | -0.92 | 0.38 | +9.0% | 319 | 34.2% | 0.84 | +11.7% |
| `alpha_4301_ethusdt_5m_gp_add_ema20_ret_4_mul_volr_0_5_lo` | ETHUSDT | 5m | long_only | -1.4% | -0.9% | 7.6% | -0.13 | 0.00 | -0.43 | -1.2% | 38 | 39.5% | 0.93 | -36.7% |
| `alpha_4302_ethusdt_30m_kalman_efficiency_trend_12_8_0_55_3_30_so` | ETHUSDT | 30m | short_only | -38.8% | -15.1% | 50.5% | -0.26 | -0.58 | 0.49 | +11.0% | 497 | 32.6% | 0.94 | -37.9% |
| `alpha_4303_ethusdt_1h_hurst_variance_regime_4_48_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -93.5% | -49.5% | 93.6% | -2.01 | -1.80 | -2.46 | -65.3% | 1,991 | 41.4% | 0.74 | +11.7% |
| `alpha_4304_ethusdt_15m_gp_ema20_mul_gt05_vsurge_36_0_3_ls` | ETHUSDT | 15m | long_short | -29.4% | -13.2% | 49.4% | -0.31 | 0.43 | -2.65 | -39.3% | 498 | 41.6% | 0.93 | -56.7% |
| `alpha_4305_ethusdt_1d_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 1d | short_only | -77.0% | -21.7% | 79.3% | -0.66 | -0.70 | -0.59 | -21.2% | 21 | 38.1% | 0.28 | +147.5% |
| `alpha_4306_ethusdt_1h_comp_rsi_regime_ibs_revers_dip_in_ls` | ETHUSDT | 1h | long_short | -94.4% | -51.3% | 94.9% | -1.85 | -1.58 | -2.48 | -68.2% | 3,284 | 49.2% | 0.83 | +11.7% |
| `alpha_4307_ethusdt_4h_kalman_efficiency_trend_18_3_0_55_3_30_lo` | ETHUSDT | 4h | long_only | +120.8% | +17.2% | 44.6% | 0.70 | 0.94 | 0.08 | -1.7% | 59 | 35.6% | 1.70 | -62.1% |
| `alpha_4308_nasdaq_1d_gp_ema20_max2_mul_fundz_42_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.6% |
| `alpha_4309_nasdaq_1h_liquidity_sweep_reversal_24_0_38_6_so` | NASDAQ | 1h | short_only | -17.6% | -24.6% | 20.3% | -2.38 | -4.50 | 0.85 | +2.4% | 135 | 35.6% | 0.56 | +9.3% |
| `alpha_4310_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 4h | short_only | +2.5% | +3.7% | 6.9% | 0.34 | 0.34 | 0.36 | +1.0% | 24 | 50.0% | 1.18 | +9.4% |
| `alpha_4311_nasdaq_1h_asymmetric_semivariance_60_0_22_momentum_so` | NASDAQ | 1h | short_only | -14.4% | -20.3% | 17.9% | -1.24 | -2.17 | 0.52 | +1.7% | 50 | 28.0% | 0.58 | +9.3% |
| `alpha_4312_nasdaq_4h_comp_heiken_ma_vwap_volum_dip_in_ls` | NASDAQ | 4h | long_short | +0.7% | +1.0% | 0.7% | 0.63 | 1.61 | -4.14 | -0.7% | 6 | 33.3% | 1.59 | +9.4% |
| `alpha_4313_nasdaq_30m_gp_ema20_min2_min2_wick_1_w_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.3% |
| `alpha_4314_nasdaq_1d_hurst_variance_regime_8_96_0_2_2_0_so` | NASDAQ | 1d | short_only | +0.7% | +1.0% | 0.8% | 0.50 | -0.10 | 2.08 | +0.8% | 1 | 100.0% | 999.00 | +9.6% |
| `alpha_4315_nasdaq_30m_kalman_efficiency_trend_18_8_0_55_3_30_ls` | NASDAQ | 30m | long_short | -6.4% | -9.1% | 15.5% | -0.44 | 0.15 | -1.70 | -6.9% | 180 | 34.4% | 0.92 | +9.3% |
| `alpha_4316_nasdaq_4h_liquidity_sweep_reversal_60_0_38_6_so` | NASDAQ | 4h | short_only | -1.1% | -1.5% | 6.3% | -0.27 | -0.80 | 0.90 | +1.0% | 21 | 38.1% | 0.89 | +9.4% |
| `alpha_4317_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | long_short | -2.0% | -2.9% | 12.9% | -0.29 | -2.36 | 3.55 | +7.7% | 94 | 48.9% | 0.94 | +9.3% |
| `alpha_4318_nasdaq_5m_gp_ema20_min2_ema20_volr_6_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.3% |
| `alpha_4319_nasdaq_15m_comp_kalman_eff_impulse_ef_agree_so` | NASDAQ | 15m | short_only | -26.3% | -35.8% | 27.1% | -3.76 | -5.63 | -1.41 | -4.7% | 273 | 32.2% | 0.55 | +9.4% |
| `alpha_4320_nasdaq_4h_hurst_variance_regime_8_72_0_12_1_6_lo` | NASDAQ | 4h | long_only | -14.7% | -20.6% | 19.6% | -1.69 | -1.98 | -1.14 | -3.7% | 61 | 42.6% | 0.53 | +9.4% |
| `alpha_4321_nasdaq_30m_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 30m | short_only | -31.9% | -42.8% | 33.8% | -4.25 | -4.98 | -2.69 | -7.4% | 340 | 32.4% | 0.51 | +9.3% |
| `alpha_4322_nasdaq_15m_gp_ema20_min2_mul_ret_32_wi_0_3_ls` | NASDAQ | 15m | long_short | -15.1% | -21.2% | 15.8% | -3.36 | -5.10 | -0.55 | -1.0% | 154 | 36.4% | 0.51 | +9.4% |
| `alpha_4323_nasdaq_4h_kalman_efficiency_trend_18_8_0_25_3_30_so` | NASDAQ | 4h | short_only | +2.0% | +2.9% | 9.9% | 0.25 | -0.76 | 1.30 | +6.8% | 15 | 53.3% | 1.23 | +9.4% |
| `alpha_4324_nasdaq_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.6% |
| `alpha_4325_nasdaq_1h_hurst_variance_regime_4_72_0_12_1_6_lo` | NASDAQ | 1h | long_only | -29.2% | -39.5% | 30.7% | -3.65 | -3.22 | -4.52 | -14.7% | 325 | 36.0% | 0.56 | +9.3% |
| `alpha_4326_nasdaq_30m_comp_hurst_vari_liquidity_dip_in_ls` | NASDAQ | 30m | long_short | -24.4% | -33.4% | 30.5% | -2.68 | -2.43 | -3.19 | -10.4% | 390 | 44.4% | 0.68 | +9.3% |
| `alpha_4327_nasdaq_1h_asymmetric_semivariance_60_0_42_momentum_lo` | NASDAQ | 1h | long_only | +6.3% | +9.3% | 7.1% | 0.92 | 0.87 | 1.09 | +2.0% | 34 | 52.9% | 1.68 | +9.3% |
| `alpha_4328_nasdaq_4h_gp_ema20_min2_eff_8_sub_ret_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_4329_nasdaq_1h_kalman_efficiency_trend_18_5_0_25_3_30_so` | NASDAQ | 1h | short_only | -6.0% | -8.6% | 9.6% | -0.49 | -1.04 | 0.39 | +1.2% | 55 | 38.2% | 0.79 | +9.3% |
| `alpha_4330_nasdaq_1h_comp_heiken_ma_liquidity_dip_in_ls` | NASDAQ | 1h | long_short | -4.1% | -5.9% | 10.5% | -0.65 | 0.27 | -2.79 | -5.0% | 95 | 30.5% | 0.82 | +9.3% |
| `alpha_4331_nasdaq_1d_gp_ema20_min2_gt05_ret_32_l_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.6% |
| `alpha_4332_nasdaq_30m_liquidity_sweep_reversal_16_0_28_10_so` | NASDAQ | 30m | short_only | -24.7% | -33.8% | 27.7% | -2.85 | -4.25 | 0.28 | +0.6% | 279 | 40.9% | 0.63 | +9.3% |
| `alpha_4333_nasdaq_15m_comp_hurst_vari_vwap_volum_dip_in_ls` | NASDAQ | 15m | long_short | -32.9% | -44.0% | 35.8% | -4.57 | -5.26 | -3.11 | -8.3% | 414 | 37.9% | 0.55 | +9.4% |
| `alpha_4334_nasdaq_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 1d | short_only | +0.1% | +0.1% | 1.9% | 0.06 | -0.69 | 0.57 | +0.5% | 2 | 50.0% | 2.83 | +9.6% |
| `alpha_4335_nasdaq_4h_hurst_variance_regime_8_72_0_16_1_8_lo` | NASDAQ | 4h | long_only | -13.6% | -19.1% | 19.1% | -1.64 | -2.04 | -0.95 | -3.1% | 55 | 40.0% | 0.52 | +9.4% |
| `alpha_4336_nasdaq_30m_kalman_efficiency_trend_28_3_0_25_3_30_ls` | NASDAQ | 30m | long_short | -17.6% | -24.5% | 27.3% | -1.46 | -1.27 | -1.83 | -7.7% | 168 | 33.3% | 0.75 | +9.3% |
| `alpha_4337_nasdaq_5m_gp_ema20_sub_volr_8_32_wick_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.3% |
| `alpha_4338_nasdaq_1h_liquidity_sweep_reversal_24_0_38_10_so` | NASDAQ | 1h | short_only | -15.9% | -22.2% | 23.2% | -1.74 | -4.18 | 2.55 | +8.6% | 116 | 38.8% | 0.66 | +9.3% |
| `alpha_4339_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 1h | long_short | -21.1% | -29.2% | 25.9% | -2.23 | -3.53 | 0.54 | +1.5% | 244 | 37.3% | 0.70 | +9.3% |
| `alpha_4340_nasdaq_4h_kalman_efficiency_trend_18_8_0_4_3_30_so` | NASDAQ | 4h | short_only | -5.5% | -7.9% | 12.0% | -0.42 | -1.22 | 0.37 | +1.3% | 15 | 40.0% | 0.54 | +9.4% |
| `alpha_4341_nasdaq_15m_gp_ema20_max2_ret_32_sub_fu_0_3_ls` | NASDAQ | 15m | long_short | -16.1% | -22.6% | 27.8% | -1.20 | -0.70 | -2.20 | -10.0% | 288 | 31.2% | 0.83 | +9.4% |
| `alpha_4342_nasdaq_30m_comp_heiken_ma_vwap_volum_dip_in_lo` | NASDAQ | 30m | long_only | -2.5% | -3.5% | 3.0% | -1.35 | -1.52 | -0.87 | -0.3% | 20 | 35.0% | 0.38 | +9.3% |
| `alpha_4343_nasdaq_1h_asymmetric_semivariance_60_0_32_momentum_so` | NASDAQ | 1h | short_only | -14.2% | -19.9% | 15.3% | -1.35 | -2.11 | -0.02 | -0.4% | 44 | 22.7% | 0.54 | +9.3% |
| `alpha_4344_nasdaq_4h_liquidity_sweep_reversal_60_0_38_10_so` | NASDAQ | 4h | short_only | -1.1% | -1.6% | 7.8% | -0.17 | -0.64 | 0.87 | +1.3% | 17 | 52.9% | 0.92 | +9.4% |
| `alpha_4345_nasdaq_1h_hurst_variance_regime_4_72_0_16_1_8_lo` | NASDAQ | 1h | long_only | -24.0% | -33.0% | 25.0% | -3.29 | -2.54 | -4.64 | -13.7% | 246 | 37.0% | 0.56 | +9.3% |
| `alpha_4346_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 4h | long_short | -13.0% | -18.3% | 14.7% | -2.18 | -2.77 | -1.67 | -4.5% | 37 | 32.4% | 0.37 | +9.4% |
| `alpha_4347_nasdaq_5m_gp_ema20_min2_ema20_wick_12_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.3% |
| `alpha_4348_nasdaq_30m_kalman_efficiency_trend_28_3_0_4_3_30_ls` | NASDAQ | 30m | long_short | -17.7% | -24.6% | 24.2% | -1.55 | -1.05 | -2.54 | -10.0% | 137 | 30.7% | 0.72 | +9.3% |
| `alpha_4349_nasdaq_4h_comp_kalman_eff_ibs_revers_dip_in_lo` | NASDAQ | 4h | long_only | +5.7% | +8.4% | 5.4% | 1.11 | 0.92 | 1.46 | +2.8% | 66 | 56.1% | 1.43 | +9.4% |
| `alpha_4350_nasdaq_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 1d | short_only | -2.2% | -3.1% | 2.6% | -1.55 | -0.69 | -2.66 | -1.8% | 1 | 0.0% | 0.00 | +9.6% |
| `alpha_4351_nasdaq_1h_gp_ema20_sub_ret_32_wick_4_0_3_ls` | NASDAQ | 1h | long_short | -13.4% | -18.9% | 20.4% | -1.32 | -0.38 | -3.40 | -10.6% | 76 | 39.5% | 0.67 | +9.3% |
| `alpha_4352_nasdaq_15m_comp_hurst_vari_vwap_volum_dip_in_lo` | NASDAQ | 15m | long_only | -21.0% | -29.0% | 25.0% | -3.51 | -3.26 | -4.04 | -9.4% | 205 | 41.0% | 0.52 | +9.4% |
| `alpha_4353_nasdaq_30m_liquidity_sweep_reversal_16_0_28_16_so` | NASDAQ | 30m | short_only | -26.4% | -36.0% | 29.8% | -2.74 | -3.68 | -1.09 | -4.4% | 232 | 41.0% | 0.62 | +9.3% |
| `alpha_4354_nasdaq_4h_hurst_variance_regime_8_72_0_2_2_0_lo` | NASDAQ | 4h | long_only | -11.6% | -16.4% | 17.0% | -1.45 | -1.57 | -1.25 | -3.7% | 48 | 39.6% | 0.52 | +9.4% |
| `alpha_4355_nasdaq_1h_asymmetric_semivariance_60_0_42_momentum_so` | NASDAQ | 1h | short_only | -18.1% | -25.2% | 19.8% | -1.97 | -3.18 | 0.20 | +0.4% | 39 | 25.6% | 0.39 | +9.3% |
| `alpha_4356_xauusd_4h_gp_ema20_min2_max2_volr_8_3_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +109.5% |
| `alpha_4357_xauusd_1d_kalman_efficiency_trend_40_8_0_55_3_30_ls` | XAUUSD | 1d | long_short | +36.2% | +5.3% | 29.2% | 0.40 | -0.18 | 1.06 | +52.0% | 19 | 42.1% | 2.00 | +99.5% |
| `alpha_4358_xauusd_1d_comp_heiken_ma_impulse_ef_agree_lo` | XAUUSD | 1d | long_only | +6.1% | +1.0% | 21.1% | 0.15 | 0.18 | 0.11 | +1.0% | 47 | 46.8% | 1.15 | +99.5% |
| `alpha_4359_xauusd_4h_vwap_volume_dislocation_20_1_6_1_25_thrust` | XAUUSD | 4h | long_short | +21.1% | +3.9% | 18.7% | 0.37 | -0.05 | 0.94 | +25.2% | 571 | 45.9% | 1.11 | +109.5% |
| `alpha_4360_xauusd_1h_kalman_efficiency_trend_12_3_0_25_3_30_so` | XAUUSD | 1h | short_only | -26.5% | -7.4% | 36.8% | -0.56 | -1.49 | 0.17 | +1.7% | 322 | 29.8% | 0.78 | +105.8% |
| `alpha_4361_xauusd_1d_hurst_variance_regime_8_48_0_2_2_0_lo` | XAUUSD | 1d | long_only | -2.4% | -0.4% | 14.2% | -0.01 | 0.02 | -0.06 | -2.2% | 46 | 52.2% | 0.98 | +99.5% |
| `alpha_4362_xauusd_4h_asymmetric_semivariance_36_0_22_momentum_ls` | XAUUSD | 4h | long_short | +1.4% | +0.3% | 32.0% | 0.10 | -0.17 | 0.52 | +15.2% | 276 | 38.8% | 1.05 | +109.5% |
| `alpha_4363_xauusd_30m_gp_ema20_min2_ema20_wick_12_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +86.0% |
| `alpha_4364_xauusd_1d_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 1d | long_short | +55.6% | +7.7% | 13.1% | 0.66 | 0.49 | 0.96 | +31.5% | 67 | 52.2% | 1.78 | +99.5% |
| `alpha_4365_xauusd_4h_liquidity_sweep_reversal_40_0_38_10_so` | XAUUSD | 4h | short_only | -17.2% | -3.7% | 28.6% | -0.36 | -0.18 | -0.66 | -11.8% | 160 | 46.2% | 0.81 | +109.5% |
| `alpha_4366_xauusd_1h_comp_kalman_eff_liquidity_dip_in_lo` | XAUUSD | 1h | long_only | +6.3% | +1.5% | 10.6% | 0.36 | 0.90 | -0.49 | -3.5% | 132 | 56.8% | 1.17 | +105.8% |
| `alpha_4367_xauusd_5m_gp_sub_ema20_wick_1_min2_gt_0_5_lo` | XAUUSD | 5m | long_only | -33.8% | -24.4% | 33.9% | -3.78 | -2.95 | -7.61 | -14.7% | 1,585 | 30.1% | 0.55 | +9.2% |
| `alpha_4368_xauusd_4h_kalman_efficiency_trend_18_8_0_4_3_30_so` | XAUUSD | 4h | short_only | +8.3% | +1.6% | 24.6% | 0.21 | 0.20 | 0.25 | +3.9% | 78 | 37.2% | 1.20 | +109.5% |
| `alpha_4369_xauusd_1d_asymmetric_semivariance_60_0_22_contrarian` | XAUUSD | 1d | long_short | -39.2% | -8.0% | 52.5% | -0.34 | -0.29 | -0.46 | -26.1% | 34 | 52.9% | 0.53 | +99.5% |
| `alpha_4370_xauusd_15m_gp_ema20_min2_ret_32_sub_re_0_35_so` | XAUUSD | 15m | short_only | -10.3% | -4.3% | 37.0% | -0.18 | -1.19 | 1.82 | +26.6% | 532 | 26.5% | 0.95 | +62.2% |
| `alpha_4371_xauusd_4h_comp_rsi_regime_donchian_b_filter_lo` | XAUUSD | 4h | long_only | +45.4% | +7.8% | 23.6% | 0.66 | 0.71 | 0.62 | +14.3% | 141 | 47.5% | 1.53 | +109.5% |
| `alpha_4372_xauusd_1d_liquidity_sweep_reversal_24_0_38_10_so` | XAUUSD | 1d | short_only | -42.9% | -8.9% | 55.3% | -0.69 | -0.68 | -0.80 | -25.3% | 43 | 39.5% | 0.33 | +99.5% |
| `alpha_4373_xauusd_1h_gp_ema20_min2_sub_ret_8_vol_0_3_ls` | XAUUSD | 1h | long_short | -55.9% | -18.5% | 64.8% | -1.04 | -2.20 | 0.20 | +2.3% | 718 | 35.4% | 0.78 | +105.8% |
| `alpha_4374_xauusd_4h_hurst_variance_regime_4_48_0_16_1_8_lo` | XAUUSD | 4h | long_only | -31.9% | -7.4% | 34.4% | -0.93 | -0.71 | -1.32 | -19.2% | 446 | 41.5% | 0.73 | +109.5% |
| `alpha_4375_xauusd_1d_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 1d | long_short | +36.6% | +5.3% | 11.4% | 0.64 | 0.37 | 1.04 | +25.4% | 46 | 60.9% | 1.96 | +99.5% |
| `alpha_4376_xauusd_1h_kalman_efficiency_trend_12_3_0_25_3_30_lo` | XAUUSD | 1h | long_only | +4.5% | +1.1% | 28.0% | 0.15 | -0.15 | 0.70 | +12.6% | 373 | 35.9% | 1.06 | +105.8% |
| `alpha_4377_ethusdt_4h_gp_ema20_min2_eff_8_sub_vol_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.8% |
| `alpha_4378_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_thrust` | ETHUSDT | 1h | long_only | -36.4% | -10.7% | 53.9% | -0.22 | 0.13 | -1.05 | -35.6% | 819 | 35.8% | 0.96 | +12.6% |
| `alpha_4379_ethusdt_1d_gp_ema20_min2_ema20_wick_4_0_35_so` | ETHUSDT | 1d | short_only | +12.4% | +2.0% | 31.6% | 0.21 | 0.08 | 0.62 | +22.7% | 9 | 66.7% | 1.50 | +149.5% |
| `alpha_4380_ethusdt_4h_kalman_efficiency_trend_28_3_0_55_3_30_so` | ETHUSDT | 4h | short_only | -50.1% | -13.0% | 81.5% | -0.26 | -0.33 | -0.10 | -10.5% | 56 | 30.4% | 0.80 | -61.8% |
| `alpha_4381_ethusdt_15m_comp_kalman_eff_donchian_b_filter_ls` | ETHUSDT | 15m | long_short | -70.6% | -39.2% | 80.7% | -0.68 | -0.57 | -1.01 | -34.1% | 1,709 | 33.7% | 0.92 | -56.4% |
| `alpha_4382_ethusdt_1h_asymmetric_semivariance_60_0_22_momentum_l` | ETHUSDT | 1h | long_short | -46.3% | -14.4% | 68.7% | -0.03 | 0.38 | -0.94 | -55.2% | 550 | 32.5% | 1.00 | +12.6% |
| `alpha_4383_ethusdt_30m_kalman_efficiency_trend_18_3_0_25_3_30_so` | ETHUSDT | 30m | short_only | -23.4% | -8.5% | 42.7% | -0.06 | -0.44 | 0.82 | +23.5% | 450 | 30.7% | 0.99 | -37.4% |
| `alpha_4384_ethusdt_5m_gp_ema20_min2_fundz_21_sub_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -36.2% |
| `alpha_4385_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | ETHUSDT | 4h | short_only | +36.3% | +6.4% | 34.1% | 0.36 | 0.43 | 0.20 | +2.5% | 131 | 43.5% | 1.20 | -61.8% |
| `alpha_4386_ethusdt_30m_comp_heiken_ma_vwap_volum_filter_lo` | ETHUSDT | 30m | long_only | -54.6% | -23.1% | 60.2% | -0.71 | -0.48 | -1.42 | -30.1% | 1,157 | 38.9% | 0.90 | -37.4% |
| `alpha_4387_ethusdt_1d_hurst_variance_regime_4_96_0_12_1_6_so` | ETHUSDT | 1d | short_only | -75.1% | -20.7% | 83.8% | -0.52 | -0.85 | 0.62 | +24.5% | 90 | 42.2% | 0.67 | +149.5% |
| `alpha_4388_ethusdt_1h_liquidity_sweep_reversal_24_0_38_16_ls` | ETHUSDT | 1h | long_short | -92.2% | -47.2% | 93.8% | -1.10 | -0.66 | -2.04 | -75.0% | 1,020 | 54.6% | 0.80 | +12.6% |
| `alpha_4389_ethusdt_30m_gp_ema20_min2_add_ret_8_wic_0_5_lo` | ETHUSDT | 30m | long_only | -5.5% | -1.9% | 7.3% | -0.92 | -0.83 | -1.19 | -1.9% | 10 | 20.0% | 0.26 | -37.4% |
| `alpha_4390_ethusdt_4h_comp_kalman_eff_vwap_volum_dip_in_so` | ETHUSDT | 4h | short_only | +17.3% | +3.2% | 15.7% | 0.45 | 0.59 | -0.15 | -1.1% | 11 | 63.6% | 2.05 | -61.8% |
| `alpha_4391_ethusdt_1h_kalman_efficiency_trend_40_5_0_55_3_30_ls` | ETHUSDT | 1h | long_short | +22.1% | +5.1% | 47.4% | 0.32 | 0.78 | -0.68 | -35.9% | 263 | 34.2% | 1.12 | +12.6% |
| `alpha_4392_ethusdt_1d_vwap_volume_dislocation_20_2_0_1_45_absorp` | ETHUSDT | 1d | short_only | -29.3% | -5.6% | 39.7% | -0.37 | -0.54 | 0.08 | +0.5% | 13 | 46.1% | 0.49 | +149.5% |
| `alpha_4393_ethusdt_15m_gp_ema20_min2_min2_ret_4_wi_0_3_ls` | ETHUSDT | 15m | long_short | -69.5% | -38.3% | 84.7% | -0.61 | -0.58 | -0.72 | -27.4% | 1,351 | 38.9% | 0.92 | -56.4% |
| `alpha_4394_ethusdt_1h_hurst_variance_regime_4_48_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -94.7% | -52.1% | 94.7% | -2.40 | -2.16 | -2.91 | -68.5% | 1,672 | 38.8% | 0.67 | +12.6% |
| `alpha_4395_ethusdt_4h_hurst_variance_regime_4_96_0_12_1_6_ls` | ETHUSDT | 4h | long_short | -96.2% | -48.1% | 97.0% | -1.47 | -1.53 | -1.34 | -57.6% | 978 | 38.5% | 0.70 | -61.8% |
| `alpha_4396_ethusdt_1h_asymmetric_semivariance_60_0_22_momentum_l` | ETHUSDT | 1h | long_only | -20.1% | -5.5% | 68.5% | 0.10 | 0.85 | -1.69 | -63.9% | 246 | 35.4% | 1.05 | +12.6% |
| `alpha_4397_ethusdt_15m_comp_kalman_eff_donchian_b_filter_lo` | ETHUSDT | 15m | long_only | -58.7% | -30.1% | 63.2% | -0.83 | -0.89 | -0.68 | -18.6% | 862 | 32.0% | 0.86 | -56.4% |
| `alpha_4398_ethusdt_30m_kalman_efficiency_trend_18_3_0_4_3_30_so` | ETHUSDT | 30m | short_only | -26.6% | -9.8% | 44.6% | -0.14 | -0.50 | 0.73 | +18.7% | 354 | 32.2% | 0.97 | -37.4% |
| `alpha_4399_ethusdt_1h_liquidity_sweep_reversal_40_0_28_6_ls` | ETHUSDT | 1h | long_short | -74.0% | -28.6% | 77.1% | -0.84 | -1.17 | 0.01 | -5.2% | 1,067 | 54.0% | 0.85 | +12.6% |
| `alpha_4400_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 4h | short_only | -19.0% | -4.1% | 30.2% | -0.17 | -0.07 | -0.37 | -11.7% | 90 | 45.6% | 0.89 | -61.8% |
| `alpha_4401_ethusdt_5m_gp_ema20_min2_sub_ret_8_vol_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -36.2% |
| `alpha_4402_ethusdt_1d_hurst_variance_regime_4_96_0_16_1_8_so` | ETHUSDT | 1d | short_only | -59.3% | -13.9% | 68.5% | -0.68 | -1.06 | 0.22 | +4.5% | 50 | 38.0% | 0.55 | +149.5% |
| `alpha_4403_ethusdt_1h_comp_heiken_ma_liquidity_dip_in_ls` | ETHUSDT | 1h | long_short | -46.9% | -14.6% | 53.1% | -0.88 | -0.93 | -0.76 | -15.2% | 512 | 37.5% | 0.79 | +12.6% |
| `alpha_4404_ethusdt_4h_kalman_efficiency_trend_28_5_0_25_3_30_so` | ETHUSDT | 4h | short_only | -13.3% | -2.8% | 70.1% | 0.13 | 0.02 | 0.40 | +12.8% | 82 | 35.4% | 1.07 | -61.8% |
| `alpha_4405_ethusdt_1d_gp_ema20_min2_mul_fundz_9_v_0_3_ls` | ETHUSDT | 1d | long_short | +2.1% | +0.3% | 28.2% | 0.11 | 0.13 | 0.00 | +0.0% | 2 | 50.0% | 1.33 | +149.5% |
| `alpha_4406_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust` | ETHUSDT | 1h | long_only | -23.9% | -6.6% | 41.9% | -0.27 | -0.04 | -0.79 | -18.1% | 555 | 40.7% | 0.94 | +12.6% |
| `alpha_4407_ethusdt_30m_comp_rsi_regime_vwap_volum_dip_in_lo` | ETHUSDT | 30m | long_only | -3.3% | -1.1% | 3.3% | -1.12 | -1.19 | -1.05 | -0.5% | 4 | 0.0% | 0.00 | -37.4% |
| `alpha_4408_ethusdt_1d_vwap_volume_dislocation_20_2_0_1_45_absorp` | ETHUSDT | 1d | short_only | -52.6% | -11.7% | 57.1% | -0.52 | -0.63 | -0.16 | -5.3% | 12 | 33.3% | 0.29 | +149.5% |
| `alpha_4409_ethusdt_15m_gp_ema20_min2_ret_16_wick_1_0_3_ls` | ETHUSDT | 15m | long_short | -20.4% | -8.9% | 52.1% | 0.02 | 0.02 | 0.01 | -4.4% | 988 | 40.4% | 1.00 | -56.4% |
| `alpha_4410_ethusdt_1h_asymmetric_semivariance_60_0_32_momentum_l` | ETHUSDT | 1h | long_short | -41.6% | -12.6% | 67.8% | -0.04 | 0.48 | -1.29 | -58.0% | 451 | 32.4% | 0.99 | +12.6% |
| `alpha_4411_ethusdt_4h_hurst_variance_regime_4_96_0_16_1_8_ls` | ETHUSDT | 4h | long_short | -85.8% | -32.4% | 87.3% | -1.02 | -1.05 | -0.94 | -41.2% | 694 | 37.0% | 0.74 | -61.8% |
| `alpha_4412_ethusdt_30m_kalman_efficiency_trend_18_3_0_55_3_30_so` | ETHUSDT | 30m | short_only | -17.4% | -6.2% | 36.1% | -0.05 | -0.14 | 0.14 | -0.2% | 267 | 33.0% | 0.99 | -37.4% |
| `alpha_4413_ethusdt_4h_comp_rsi_regime_liquidity_dip_in_lo` | ETHUSDT | 4h | long_only | +6.2% | +1.2% | 20.6% | 0.16 | 0.24 | -0.03 | -2.5% | 68 | 54.4% | 1.12 | -61.8% |
| `alpha_4414_ethusdt_1h_liquidity_sweep_reversal_40_0_28_6_so` | ETHUSDT | 1h | short_only | -78.1% | -31.6% | 79.3% | -1.35 | -1.67 | -0.37 | -10.8% | 567 | 51.9% | 0.69 | +12.6% |
| `alpha_4415_ethusdt_30m_gp_ema20_min2_ret_32_sub_re_0_5_lo` | ETHUSDT | 30m | long_only | +21.3% | +6.6% | 20.7% | 0.55 | 0.54 | 0.60 | +5.6% | 73 | 49.3% | 1.46 | -37.4% |
| `alpha_4416_ethusdt_15m_comp_kalman_eff_vwap_volum_filter_lo` | ETHUSDT | 15m | long_only | -72.7% | -41.0% | 74.8% | -1.95 | -2.08 | -1.64 | -25.7% | 1,361 | 37.1% | 0.78 | -56.4% |
| `alpha_4417_ethusdt_1d_hurst_variance_regime_4_96_0_2_2_0_so` | ETHUSDT | 1d | short_only | -47.5% | -10.2% | 55.5% | -0.70 | -0.61 | -0.94 | -21.9% | 28 | 35.7% | 0.36 | +149.5% |
| `alpha_4418_ethusdt_1h_kalman_efficiency_trend_40_8_0_25_3_30_ls` | ETHUSDT | 1h | long_short | -31.4% | -9.0% | 61.3% | 0.06 | 0.27 | -0.35 | -33.8% | 410 | 31.0% | 1.02 | +12.6% |
| `alpha_4419_ethusdt_5m_gp_ema20_min2_mul_eff_16_wi_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -36.2% |
| `alpha_4420_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 4h | short_only | +22.5% | +4.1% | 30.9% | 0.29 | 0.53 | -0.14 | -9.8% | 86 | 45.4% | 1.20 | -61.8% |
| `alpha_4421_ethusdt_1h_asymmetric_semivariance_60_0_42_momentum_l` | ETHUSDT | 1h | long_short | -33.6% | -9.7% | 61.9% | -0.02 | 0.46 | -1.17 | -50.9% | 345 | 36.5% | 1.00 | +12.6% |
| `alpha_4422_ethusdt_1d_vwap_volume_dislocation_20_2_3_1_7_absorpt` | ETHUSDT | 1d | short_only | -27.6% | -5.2% | 32.0% | -0.54 | -0.61 | -0.42 | -8.8% | 5 | 20.0% | 0.21 | +149.5% |
| `alpha_4423_ethusdt_4h_kalman_efficiency_trend_18_5_0_25_3_30_lo` | ETHUSDT | 4h | long_only | -19.6% | -4.3% | 57.9% | 0.06 | 0.12 | -0.07 | -12.0% | 123 | 28.5% | 1.08 | -61.8% |
| `alpha_4424_ethusdt_30m_comp_heiken_ma_impulse_ef_agree_ls` | ETHUSDT | 30m | long_short | -73.0% | -35.3% | 73.1% | -0.76 | -0.50 | -1.40 | -46.3% | 1,945 | 38.7% | 0.92 | -37.4% |
| `alpha_4425_ethusdt_1h_hurst_variance_regime_4_48_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -91.3% | -45.7% | 91.6% | -2.24 | -1.82 | -3.11 | -66.4% | 1,381 | 38.5% | 0.66 | +12.6% |
| `alpha_4426_ethusdt_15m_gp_ema20_min2_tanh_volr_12_0_3_ls` | ETHUSDT | 15m | long_short | -15.3% | -6.5% | 36.9% | -0.27 | -0.69 | 0.96 | +10.9% | 213 | 43.7% | 0.91 | -56.4% |
| `alpha_4427_ethusdt_1h_liquidity_sweep_reversal_40_0_28_10_so` | ETHUSDT | 1h | short_only | -70.0% | -26.0% | 74.3% | -0.86 | -1.24 | 0.32 | +5.8% | 506 | 54.5% | 0.79 | +12.6% |
| `alpha_4428_ethusdt_4h_gp_ema20_add_mul_vsurge_20_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.8% |
| `alpha_4429_ethusdt_30m_kalman_efficiency_trend_18_5_0_25_3_30_ls` | ETHUSDT | 30m | long_short | -55.9% | -23.8% | 69.4% | -0.20 | -0.34 | 0.18 | -3.2% | 1,017 | 29.8% | 0.97 | -37.4% |
| `alpha_4430_ethusdt_1d_hurst_variance_regime_6_36_0_12_1_6_so` | ETHUSDT | 1d | short_only | -67.0% | -16.9% | 70.2% | -0.14 | 0.15 | -1.05 | -59.3% | 88 | 46.6% | 0.73 | +149.5% |
| `alpha_4431_ethusdt_15m_comp_kalman_eff_vwap_volum_filter_ls` | ETHUSDT | 15m | long_short | -92.8% | -65.7% | 93.5% | -2.67 | -3.00 | -1.84 | -39.6% | 2,714 | 36.5% | 0.79 | -56.4% |
| `alpha_4432_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust` | ETHUSDT | 1h | long_only | -15.0% | -4.0% | 38.6% | -0.04 | 0.10 | -0.37 | -13.9% | 530 | 39.4% | 0.99 | +12.6% |
| `alpha_4433_ethusdt_5m_gp_ema20_min2_mul_wick_12_w_0_45_so` | ETHUSDT | 5m | short_only | -32.2% | -23.1% | 35.3% | -2.57 | -2.59 | -2.86 | -7.6% | 224 | 35.3% | 0.54 | -36.2% |
| `alpha_4434_ethusdt_4h_hurst_variance_regime_4_96_0_2_2_0_ls` | ETHUSDT | 4h | long_short | -70.9% | -21.9% | 72.7% | -0.79 | -1.02 | -0.25 | -14.2% | 449 | 37.4% | 0.75 | -61.8% |
| `alpha_4435_ethusdt_1d_vwap_volume_dislocation_20_2_3_1_7_absorpt` | ETHUSDT | 1d | short_only | -30.3% | -5.8% | 34.5% | -0.47 | -0.49 | -0.41 | -8.9% | 5 | 40.0% | 0.20 | +149.5% |
| `alpha_4436_ethusdt_1h_asymmetric_semivariance_60_0_32_momentum_l` | ETHUSDT | 1h | long_only | -24.6% | -6.8% | 65.4% | 0.01 | 0.79 | -1.79 | -60.7% | 220 | 31.8% | 1.01 | +12.6% |
| `alpha_4437_ethusdt_4h_comp_rsi_regime_ibs_revers_dip_in_lo` | ETHUSDT | 4h | long_only | -50.9% | -13.3% | 50.9% | -0.57 | -0.54 | -0.64 | -20.5% | 413 | 52.1% | 0.84 | -61.8% |
| `alpha_4438_ethusdt_1d_gp_ema20_min2_sub_ret_8_fun_0_3_ls` | ETHUSDT | 1d | long_short | -89.0% | -30.8% | 95.8% | -0.50 | -0.94 | 0.69 | +44.1% | 25 | 44.0% | 0.65 | +149.5% |
| `alpha_4439_ethusdt_1h_kalman_efficiency_trend_28_3_0_25_3_30_so` | ETHUSDT | 1h | short_only | -25.1% | -7.0% | 58.8% | -0.06 | -0.11 | 0.03 | -7.5% | 216 | 32.9% | 0.97 | +12.6% |
| `alpha_4440_ethusdt_30m_comp_heiken_ma_vwap_volum_dip_in_lo` | ETHUSDT | 30m | long_only | -19.2% | -6.8% | 20.2% | -1.52 | -2.06 | -0.41 | -1.9% | 133 | 33.1% | 0.46 | -37.4% |
| `alpha_4441_ethusdt_1h_liquidity_sweep_reversal_40_0_28_10_ls` | ETHUSDT | 1h | long_short | -69.7% | -25.8% | 75.2% | -0.58 | -0.81 | -0.03 | -9.2% | 952 | 54.7% | 0.90 | +12.6% |
| `alpha_4442_ethusdt_30m_gp_ema20_min2_ema20_ret_4_m_0_45_so` | ETHUSDT | 30m | short_only | +12.2% | +3.9% | 23.2% | 0.33 | 0.67 | -0.92 | -8.2% | 55 | 50.9% | 1.27 | -37.4% |
| `alpha_4443_ethusdt_4h_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 4h | short_only | +71.0% | +11.3% | 31.7% | 0.50 | 0.40 | 0.73 | +30.1% | 170 | 47.6% | 1.29 | -61.8% |
| `alpha_4444_ethusdt_4h_kalman_efficiency_trend_18_5_0_4_3_30_lo` | ETHUSDT | 4h | long_only | +40.0% | +7.0% | 45.0% | 0.36 | 0.45 | 0.12 | -1.3% | 91 | 33.0% | 1.29 | -61.8% |
| `alpha_4445_ethusdt_1h_comp_heiken_ma_ibs_revers_dip_in_ls` | ETHUSDT | 1h | long_short | -96.2% | -55.9% | 96.3% | -1.90 | -1.47 | -2.87 | -77.3% | 3,912 | 50.0% | 0.83 | +12.6% |
| `alpha_4446_ethusdt_1d_hurst_variance_regime_6_36_0_16_1_8_so` | ETHUSDT | 1d | short_only | -77.5% | -22.0% | 79.7% | -0.37 | -0.06 | -1.21 | -62.8% | 81 | 43.2% | 0.58 | +149.5% |
| `alpha_4447_ethusdt_30m_kalman_efficiency_trend_18_5_0_4_3_30_ls` | ETHUSDT | 30m | long_short | -49.9% | -20.5% | 63.4% | -0.18 | -0.23 | -0.03 | -10.7% | 831 | 29.5% | 0.97 | -37.4% |
| `alpha_4448_ethusdt_5m_gp_ema20_min2_eff_16_sub_re_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -36.2% |
| `alpha_4449_ethusdt_15m_comp_kalman_eff_donchian_b_filter_so` | ETHUSDT | 15m | short_only | -28.9% | -13.0% | 58.2% | -0.18 | 0.01 | -0.77 | -19.0% | 847 | 35.4% | 0.97 | -56.4% |
| `alpha_4450_ethusdt_4h_hurst_variance_regime_6_36_0_12_1_6_ls` | ETHUSDT | 4h | long_short | -98.3% | -55.9% | 98.8% | -1.33 | -1.61 | -0.65 | -50.6% | 1,150 | 42.5% | 0.75 | -61.8% |
| `alpha_4451_ethusdt_1h_asymmetric_semivariance_60_0_22_momentum_s` | ETHUSDT | 1h | short_only | -21.7% | -5.9% | 56.8% | 0.06 | -0.31 | 0.87 | +39.9% | 266 | 39.5% | 1.01 | +12.6% |
| `alpha_4452_ethusdt_1d_vwap_volume_dislocation_32_1_6_1_25_absorp` | ETHUSDT | 1d | short_only | -48.7% | -10.5% | 63.4% | -0.34 | -0.30 | -0.52 | -16.7% | 26 | 46.1% | 0.53 | +149.5% |
| `alpha_4453_ethusdt_15m_gp_ema20_min2_eff_8_sub_ret_0_3_ls` | ETHUSDT | 15m | long_short | -39.2% | -18.3% | 57.2% | -0.33 | 0.08 | -1.53 | -33.5% | 983 | 42.1% | 0.95 | -56.4% |
| `alpha_4454_ethusdt_1h_liquidity_sweep_reversal_40_0_28_16_ls` | ETHUSDT | 1h | long_short | -70.6% | -26.4% | 77.9% | -0.45 | -0.14 | -1.13 | -53.7% | 810 | 55.4% | 0.90 | +12.6% |
| `alpha_4455_ethusdt_1h_hurst_variance_regime_4_72_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -95.4% | -53.8% | 95.7% | -2.24 | -2.02 | -2.69 | -70.4% | 1,810 | 39.7% | 0.69 | +12.6% |
| `alpha_4456_ethusdt_4h_comp_heiken_ma_liquidity_dip_in_lo` | ETHUSDT | 4h | long_only | +17.5% | +3.3% | 23.1% | 0.32 | 0.68 | -0.72 | -11.9% | 82 | 39.0% | 1.29 | -61.8% |
| `alpha_4457_nasdaq_4h_gp_ema20_sub_gt05_wick_1_vo_0_45_so` | NASDAQ | 4h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_4458_nasdaq_1h_liquidity_sweep_reversal_24_0_38_16_so` | NASDAQ | 1h | short_only | -18.9% | -26.2% | 24.7% | -2.10 | -4.29 | 1.79 | +5.9% | 91 | 37.4% | 0.60 | +9.0% |
| `alpha_4459_nasdaq_1d_gp_ema20_min2_mul_ret_16_wi_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_4460_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 4h | short_only | +0.5% | +0.7% | 8.1% | 0.12 | 0.62 | -0.36 | -1.3% | 18 | 61.1% | 1.07 | +9.2% |
| `alpha_4461_nasdaq_30m_comp_rsi_regime_donchian_b_filter_so` | NASDAQ | 30m | short_only | -21.6% | -29.8% | 23.3% | -2.17 | -3.47 | -0.48 | -2.5% | 168 | 27.4% | 0.63 | +9.0% |
| `alpha_4462_nasdaq_1h_asymmetric_semivariance_36_0_32_contrarian` | NASDAQ | 1h | long_short | -2.2% | -3.1% | 14.7% | -0.05 | -0.17 | 0.18 | +0.3% | 161 | 54.0% | 0.98 | +9.0% |
| `alpha_4463_nasdaq_4h_kalman_efficiency_trend_18_8_0_55_3_30_so` | NASDAQ | 4h | short_only | -10.8% | -15.2% | 12.6% | -1.05 | -1.84 | -0.28 | -1.7% | 14 | 28.6% | 0.35 | +9.2% |
| `alpha_4464_nasdaq_30m_liquidity_sweep_reversal_16_0_38_6_so` | NASDAQ | 30m | short_only | -28.7% | -38.7% | 28.9% | -4.34 | -4.67 | -3.54 | -7.5% | 298 | 31.5% | 0.49 | +9.0% |
| `alpha_4465_nasdaq_1h_hurst_variance_regime_4_72_0_2_2_0_lo` | NASDAQ | 1h | long_only | -21.6% | -29.7% | 22.3% | -3.63 | -3.44 | -4.05 | -8.9% | 193 | 32.6% | 0.48 | +9.0% |
| `alpha_4466_nasdaq_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_4467_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 1h | long_short | -21.2% | -29.1% | 25.7% | -2.03 | -2.70 | -0.63 | -2.6% | 213 | 38.5% | 0.72 | +9.0% |
| `alpha_4468_nasdaq_15m_comp_kalman_eff_vwap_volum_dip_in_so` | NASDAQ | 15m | short_only | -3.2% | -4.5% | 4.0% | -1.99 | -2.02 | -2.10 | -1.3% | 15 | 20.0% | 0.27 | +9.2% |
| `alpha_4469_nasdaq_4h_hurst_variance_regime_8_96_0_12_1_6_lo` | NASDAQ | 4h | long_only | -15.2% | -21.2% | 20.6% | -1.70 | -1.83 | -1.46 | -4.7% | 57 | 36.8% | 0.51 | +9.2% |
| `alpha_4470_nasdaq_30m_kalman_efficiency_trend_28_3_0_55_3_30_ls` | NASDAQ | 30m | long_short | -10.9% | -15.4% | 17.4% | -1.04 | -0.59 | -1.96 | -6.6% | 102 | 36.3% | 0.77 | +9.0% |
| `alpha_4471_nasdaq_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_4472_nasdaq_4h_liquidity_sweep_reversal_60_0_38_16_so` | NASDAQ | 4h | short_only | -4.4% | -6.4% | 9.9% | -0.74 | -1.72 | 1.55 | +2.6% | 14 | 57.1% | 0.61 | +9.2% |
| `alpha_4473_nasdaq_15m_gp_ema20_add_max2_wick_12_w_0_3_ls` | NASDAQ | 15m | long_short | +2.6% | +3.9% | 3.9% | 0.64 | -0.24 | 2.17 | +3.4% | 46 | 45.6% | 1.25 | +9.2% |
| `alpha_4474_nasdaq_4h_comp_rsi_regime_vwap_volum_dip_in_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_4475_nasdaq_1h_kalman_efficiency_trend_18_5_0_4_3_30_so` | NASDAQ | 1h | short_only | -5.3% | -7.6% | 9.3% | -0.48 | -0.68 | -0.14 | -0.8% | 47 | 36.2% | 0.76 | +9.0% |
| `alpha_4476_nasdaq_30m_gp_ema20_min2_ltm05_eff_8_w_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.0% |
| `alpha_4477_nasdaq_1h_asymmetric_semivariance_36_0_42_contrarian` | NASDAQ | 1h | long_short | -4.2% | -6.1% | 15.2% | -0.21 | -1.01 | 1.05 | +5.0% | 133 | 51.1% | 0.93 | +9.0% |
| `alpha_4478_nasdaq_1h_comp_heiken_ma_ibs_revers_dip_in_ls` | NASDAQ | 1h | long_short | -44.2% | -57.0% | 44.8% | -6.24 | -6.70 | -5.74 | -18.2% | 785 | 38.6% | 0.60 | +9.0% |
| `alpha_4479_nasdaq_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_4480_nasdaq_30m_liquidity_sweep_reversal_16_0_38_10_so` | NASDAQ | 30m | short_only | -23.3% | -32.0% | 25.7% | -2.94 | -3.93 | -0.44 | -1.2% | 254 | 36.6% | 0.60 | +9.0% |
| `alpha_4481_nasdaq_4h_hurst_variance_regime_8_96_0_16_1_8_lo` | NASDAQ | 4h | long_only | -11.2% | -15.9% | 15.8% | -1.32 | -1.50 | -1.04 | -3.3% | 52 | 42.3% | 0.58 | +9.2% |
| `alpha_4482_nasdaq_1d_gp_sub_ema20_neg_ret_4_min2_0_3_ls` | NASDAQ | 1d | long_short | +3.4% | +4.9% | 2.7% | 0.82 | 0.00 | 1.50 | +3.4% | 2 | 100.0% | 999.00 | +9.4% |
| `alpha_4483_nasdaq_15m_comp_kalman_eff_ibs_revers_dip_in_lo` | NASDAQ | 15m | long_only | -75.0% | -86.6% | 75.0% | -21.15 | -23.49 | -17.66 | -34.3% | 1,366 | 20.3% | 0.16 | +9.2% |
| `alpha_4484_nasdaq_30m_kalman_efficiency_trend_28_5_0_25_3_30_ls` | NASDAQ | 30m | long_short | -15.0% | -21.0% | 21.7% | -1.12 | -0.39 | -2.75 | -11.1% | 175 | 32.6% | 0.80 | +9.0% |
| `alpha_4485_nasdaq_5m_gp_ema20_min2_ret_4_sub_ret_0_45_so` | NASDAQ | 5m | short_only | -65.1% | -78.2% | 65.3% | -9.29 | -11.69 | -6.14 | -23.8% | 892 | 21.8% | 0.44 | +9.1% |
| `alpha_4486_nasdaq_1h_hurst_variance_regime_4_96_0_12_1_6_lo` | NASDAQ | 1h | long_only | -21.9% | -30.1% | 26.8% | -2.63 | -2.51 | -2.92 | -9.6% | 288 | 39.6% | 0.64 | +9.0% |
| `alpha_4487_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 4h | short_only | +3.1% | +4.5% | 6.1% | 0.44 | 0.86 | -0.01 | -0.3% | 16 | 43.8% | 1.28 | +9.2% |
| `alpha_4488_nasdaq_1h_liquidity_sweep_reversal_60_0_38_16_lo` | NASDAQ | 1h | long_only | -5.6% | -8.1% | 13.3% | -0.59 | -2.00 | 0.99 | +3.5% | 49 | 42.9% | 0.80 | +9.0% |
| `alpha_4489_nasdaq_4h_kalman_efficiency_trend_28_3_0_25_3_30_so` | NASDAQ | 4h | short_only | -15.9% | -22.2% | 17.0% | -1.71 | -2.53 | -1.04 | -4.8% | 16 | 18.8% | 0.18 | +9.2% |
| `alpha_4490_nasdaq_1h_asymmetric_semivariance_60_0_22_contrarian` | NASDAQ | 1h | long_short | -9.3% | -13.1% | 16.8% | -0.55 | -0.33 | -1.01 | -5.3% | 102 | 60.8% | 0.83 | +9.0% |
| `alpha_4491_nasdaq_15m_gp_ema20_min2_ret_32_tanh_e_0_3_ls` | NASDAQ | 15m | long_short | -28.8% | -38.8% | 29.4% | -2.43 | -3.58 | -0.95 | -5.6% | 330 | 29.7% | 0.67 | +9.2% |
| `alpha_4492_nasdaq_30m_comp_rsi_regime_liquidity_dip_in_lo` | NASDAQ | 30m | long_only | -13.9% | -19.4% | 14.1% | -2.88 | -3.10 | -2.54 | -4.6% | 94 | 37.2% | 0.47 | +9.0% |
| `alpha_4493_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 1h | long_short | -13.7% | -19.2% | 16.4% | -1.88 | -2.14 | -1.36 | -3.5% | 151 | 36.4% | 0.70 | +9.0% |
| `alpha_4494_nasdaq_30m_liquidity_sweep_reversal_16_0_38_16_so` | NASDAQ | 30m | short_only | -20.6% | -28.4% | 22.0% | -2.33 | -3.23 | -0.13 | -0.6% | 213 | 40.4% | 0.65 | +9.0% |
| `alpha_4495_nasdaq_4h_comp_heiken_ma_vwap_volum_dip_in_lo` | NASDAQ | 4h | long_only | +1.7% | +2.5% | 0.2% | 1.81 | 2.29 | -3.14 | -0.1% | 3 | 66.7% | 19.77 | +9.2% |
| `alpha_4496_nasdaq_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_4497_nasdaq_1h_gp_ema20_min2_sub_ret_8_vsu_0_3_ls` | NASDAQ | 1h | long_short | -16.3% | -22.8% | 24.4% | -0.99 | -2.35 | 0.82 | +4.4% | 115 | 37.4% | 0.79 | +9.0% |
| `alpha_4498_nasdaq_4h_hurst_variance_regime_8_96_0_2_2_0_lo` | NASDAQ | 4h | long_only | -13.9% | -19.5% | 17.7% | -1.77 | -2.05 | -1.33 | -4.0% | 43 | 32.6% | 0.44 | +9.2% |
| `alpha_4499_nasdaq_1h_kalman_efficiency_trend_18_5_0_55_3_30_so` | NASDAQ | 1h | short_only | -7.9% | -11.3% | 10.9% | -0.83 | -0.77 | -0.94 | -3.3% | 42 | 30.9% | 0.64 | +9.0% |
| `alpha_4500_nasdaq_5m_gp_sub_ema20_ret_4_max2_min_0_5_lo` | NASDAQ | 5m | long_only | -5.7% | -8.2% | 5.7% | -5.31 | -4.95 | -6.09 | -2.4% | 57 | 8.8% | 0.14 | +9.1% |
| `alpha_4501_nasdaq_15m_comp_hurst_vari_donchian_b_filter_ls` | NASDAQ | 15m | long_short | -49.7% | -63.0% | 50.5% | -7.81 | -8.54 | -6.58 | -18.3% | 664 | 23.0% | 0.41 | +9.2% |
| `alpha_4502_nasdaq_30m_kalman_efficiency_trend_28_5_0_4_3_30_ls` | NASDAQ | 30m | long_short | -15.0% | -21.0% | 24.5% | -1.17 | -0.72 | -2.10 | -8.8% | 152 | 31.6% | 0.77 | +9.0% |
| `alpha_4503_nasdaq_1d_gp_ema20_min2_ret_32_ret_4_0_35_so` | NASDAQ | 1d | short_only | +4.0% | +5.8% | 10.9% | 0.41 | -1.08 | 1.68 | +9.4% | 2 | 50.0% | 1.90 | +9.4% |
| `alpha_4504_nasdaq_1h_asymmetric_semivariance_60_0_32_contrarian` | NASDAQ | 1h | long_short | -6.1% | -8.7% | 16.9% | -0.38 | -0.11 | -0.90 | -4.4% | 91 | 58.2% | 0.87 | +9.0% |
| `alpha_4505_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | NASDAQ | 4h | short_only | +0.2% | +0.3% | 3.5% | 0.09 | 1.75 | -2.08 | -3.3% | 9 | 55.6% | 1.08 | +9.2% |
| `alpha_4506_nasdaq_1h_hurst_variance_regime_4_96_0_16_1_8_lo` | NASDAQ | 1h | long_only | -19.3% | -26.7% | 23.5% | -2.62 | -2.15 | -3.49 | -10.6% | 222 | 37.8% | 0.60 | +9.0% |
| `alpha_4507_nasdaq_30m_gp_ema20_min2_sub_ret_8_vsu_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.0% |
| `alpha_4508_nasdaq_1h_liquidity_sweep_reversal_40_0_28_6_so` | NASDAQ | 1h | short_only | -12.7% | -17.9% | 17.2% | -1.70 | -3.74 | 1.27 | +3.7% | 131 | 41.2% | 0.67 | +9.0% |
| `alpha_4509_nasdaq_4h_kalman_efficiency_trend_28_3_0_4_3_30_so` | NASDAQ | 4h | short_only | -12.3% | -17.3% | 16.8% | -1.40 | -2.52 | -0.37 | -1.8% | 11 | 27.3% | 0.12 | +9.2% |
| `alpha_4510_nasdaq_15m_comp_hurst_vari_vwap_volum_filter_ls` | NASDAQ | 15m | long_short | -35.0% | -46.4% | 36.3% | -7.60 | -7.33 | -8.48 | -11.7% | 389 | 20.6% | 0.33 | +9.2% |
| `alpha_4511_nasdaq_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_4512_nasdaq_30m_comp_rsi_regime_ibs_revers_dip_in_lo` | NASDAQ | 30m | long_only | -48.8% | -62.1% | 49.0% | -11.69 | -11.93 | -11.22 | -18.5% | 744 | 31.9% | 0.33 | +9.0% |
| `alpha_4513_nasdaq_4h_hurst_variance_regime_4_48_0_16_1_8_ls` | NASDAQ | 4h | long_short | -15.5% | -21.6% | 30.2% | -1.39 | -3.56 | 2.22 | +9.1% | 165 | 37.6% | 0.75 | +9.2% |
| `alpha_4514_nasdaq_15m_gp_sub_ema20_ret_4_max2_min_0_3_ls` | NASDAQ | 15m | long_short | -72.3% | -84.4% | 72.3% | -12.11 | -14.78 | -8.76 | -30.5% | 1,488 | 29.6% | 0.42 | +9.2% |
| `alpha_4515_nasdaq_1h_asymmetric_semivariance_24_0_32_contrarian` | NASDAQ | 1h | long_only | +3.7% | +5.4% | 14.6% | 0.37 | 1.83 | -2.32 | -10.6% | 92 | 55.4% | 1.11 | +9.0% |
| `alpha_4516_nasdaq_5m_gp_sub_ema20_ret_4_min2_gt0_0_5_lo` | NASDAQ | 5m | long_only | -1.8% | -2.6% | 2.5% | -0.95 | -0.95 | -0.94 | -0.6% | 44 | 29.6% | 0.71 | +9.1% |
| `alpha_4517_nasdaq_30m_kalman_efficiency_trend_18_3_0_25_3_30_so` | NASDAQ | 30m | short_only | -13.7% | -19.2% | 16.3% | -1.44 | -2.59 | -0.02 | -0.4% | 102 | 30.4% | 0.68 | +9.0% |
| `alpha_4518_nasdaq_4h_comp_rsi_regime_liquidity_dip_in_ls` | NASDAQ | 4h | long_short | +3.5% | +5.1% | 6.8% | 0.53 | 0.44 | 0.78 | +2.6% | 18 | 50.0% | 1.53 | +9.2% |
| `alpha_4519_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 1h | long_only | -14.7% | -20.6% | 17.2% | -2.22 | -2.51 | -1.78 | -4.6% | 139 | 35.2% | 0.60 | +9.0% |
| `alpha_4520_nasdaq_1h_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 1h | short_only | -7.0% | -10.0% | 18.4% | -0.71 | -3.15 | 3.46 | +12.0% | 107 | 50.5% | 0.85 | +9.0% |
| `alpha_4521_nasdaq_4h_gp_ema20_min2_ret_32_sub_re_0_5_lo` | NASDAQ | 4h | long_only | +5.0% | +7.3% | 3.1% | 1.15 | 1.37 | 0.00 | +0.0% | 4 | 50.0% | 44.14 | +9.2% |
| `alpha_4522_nasdaq_1h_hurst_variance_regime_4_36_0_12_1_6_ls` | NASDAQ | 1h | long_short | -60.1% | -73.5% | 60.5% | -7.58 | -6.03 | -11.04 | -35.1% | 760 | 33.4% | 0.50 | +9.0% |
| `alpha_4523_nasdaq_4h_kalman_efficiency_trend_28_3_0_55_3_30_so` | NASDAQ | 4h | short_only | -12.5% | -17.7% | 14.3% | -2.11 | -1.66 | -3.07 | -9.2% | 7 | 28.6% | 0.12 | +9.2% |
| `alpha_4524_nasdaq_1d_gp_sub_ema20_ret_32_max2_mi_0_3_ls` | NASDAQ | 1d | long_short | +5.8% | +8.5% | 7.5% | 0.56 | -0.19 | 1.33 | +7.1% | 2 | 50.0% | 5.95 | +9.4% |
| `alpha_4525_nasdaq_1h_comp_rsi_regime_ibs_revers_dip_in_lo` | NASDAQ | 1h | long_only | -21.3% | -29.3% | 22.1% | -3.65 | -2.82 | -5.29 | -11.3% | 337 | 39.5% | 0.58 | +9.0% |
| `alpha_4526_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | NASDAQ | 4h | short_only | +3.1% | +4.6% | 3.3% | 0.70 | 1.06 | 0.29 | +0.5% | 8 | 62.5% | 2.16 | +9.2% |
| `alpha_4527_nasdaq_30m_comp_rsi_regime_liquidity_dip_in_ls` | NASDAQ | 30m | long_short | -23.4% | -32.0% | 23.6% | -3.85 | -3.93 | -3.65 | -7.1% | 185 | 33.5% | 0.47 | +9.0% |
| `alpha_4528_nasdaq_1h_kalman_efficiency_trend_18_8_0_25_3_30_so` | NASDAQ | 1h | short_only | -6.9% | -9.8% | 8.8% | -0.57 | -0.83 | -0.14 | -0.9% | 56 | 32.1% | 0.76 | +9.0% |
| `alpha_4529_nasdaq_4h_hurst_variance_regime_4_48_0_2_2_0_ls` | NASDAQ | 4h | long_short | -20.7% | -28.5% | 27.4% | -2.28 | -4.02 | 0.18 | +0.3% | 149 | 36.2% | 0.59 | +9.2% |

## 2. Cumulative Top-9 Ranking Board (OOS Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | OOS Sharpe | OOS Ret | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_3083_nasdaq_4h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 4h | 3.92 | +11.8% | 13.5% | 40 | 0.00 | `2026-12-12` |
| **#2** | `alpha_4317_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | 3.55 | +7.7% | 12.9% | 94 | 0.00 | `2026-12-14` |
| **#3** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |
| **#4** | `alpha_4520_nasdaq_1h_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 1h | 3.46 | +12.0% | 18.4% | 107 | 0.00 | `2026-12-14` |
| **#5** | `alpha_3694_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 1h | 3.41 | +18.8% | 14.7% | 103 | 0.00 | `2026-12-13` |
| **#6** | `alpha_1699_nasdaq_1h_damped_oscillator_reversion_24_14_1_0_1_5_1` | NASDAQ | 1h | 3.34 | +6.9% | 16.8% | 141 | 0.00 | `2026-12-10` |
| **#7** | `alpha_2179_nasdaq_4h_damped_oscillator_reversion_36_14_1_0_1_8_1` | NASDAQ | 4h | 3.19 | +5.6% | 10.7% | 34 | 0.00 | `2026-12-10` |
| **#8** | `alpha_4197_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | 3.00 | +5.7% | 13.1% | 94 | 0.00 | `2026-12-14` |
| **#9** | `alpha_1771_nasdaq_1h_damped_oscillator_reversion_36_14_1_0_1_8_1` | NASDAQ | 1h | 2.96 | +6.2% | 16.8% | 128 | 0.00 | `2026-12-10` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_4195_nasdaq_4h_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `TRADES_LT_30`
- `alpha_4183_nasdaq_4h_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `TRADES_LT_30`
- `alpha_4138_nasdaq_1d_gp_ema20_min2_fundz_9_sub_r_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_4314_nasdaq_1d_hurst_variance_regime_8_96_0_2_2_0_so`: เหตุผล `TRADES_LT_30`
- `alpha_4161_nasdaq_4h_liquidity_sweep_reversal_60_0_28_6_so`: เหตุผล `TRADES_LT_30`
- `alpha_4503_nasdaq_1d_gp_ema20_min2_ret_32_ret_4_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_4229_ethusdt_1d_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_4232_ethusdt_1d_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4089_ethusdt_1d_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_4146_nasdaq_4h_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `TRADES_LT_30`
- `alpha_4154_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_4472_nasdaq_4h_liquidity_sweep_reversal_60_0_38_16_so`: เหตุผล `TRADES_LT_30`
- `alpha_4251_ethusdt_5m_gp_ema20_min2_eff_8_sub_ret_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4482_nasdaq_1d_gp_sub_ema20_neg_ret_4_min2_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4277_ethusdt_1d_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_4115_ethusdt_1d_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4165_nasdaq_1d_gp_ema20_min2_gt05_fundz_21_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4524_nasdaq_1d_gp_sub_ema20_ret_32_max2_mi_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4323_nasdaq_4h_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_4270_ethusdt_1d_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4199_xauusd_1d_kalman_efficiency_trend_40_8_0_25_3_30_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4140_nasdaq_4h_comp_kalman_eff_vwap_volum_filter_so`: เหตุผล `TRADES_LT_30`
- `alpha_4216_xauusd_1d_kalman_efficiency_trend_40_8_0_4_3_30_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4076_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4058_xauusd_1d_kalman_efficiency_trend_18_8_0_4_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4246_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4243_ethusdt_1d_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4357_xauusd_1d_kalman_efficiency_trend_40_8_0_55_3_30_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4078_xauusd_1d_vwap_volume_dislocation_20_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_4131_ethusdt_1d_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4266_ethusdt_1h_gp_ema20_min2_fundz_9_sub_r_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4316_nasdaq_4h_liquidity_sweep_reversal_60_0_38_6_so`: เหตุผล `TRADES_LT_30`
- `alpha_4094_ethusdt_1d_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4451_ethusdt_1h_asymmetric_semivariance_60_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4344_nasdaq_4h_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `TRADES_LT_30`
- `alpha_4100_ethusdt_15m_gp_ema20_min2_mul_fundz_42_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4150_nasdaq_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_4136_ethusdt_30m_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4098_ethusdt_1d_gp_ema20_min2_ema8_ret_32_v_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_4261_ethusdt_1h_asymmetric_semivariance_36_0_32_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4518_nasdaq_4h_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4438_ethusdt_1d_gp_ema20_min2_sub_ret_8_fun_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_4225_xauusd_1d_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4253_ethusdt_1d_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4387_ethusdt_1d_hurst_variance_regime_4_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4379_ethusdt_1d_gp_ema20_min2_ema20_wick_4_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_4293_ethusdt_4h_gp_ema20_mul_eff_8_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4240_ethusdt_4h_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4334_nasdaq_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_4211_xauusd_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_4250_ethusdt_1h_asymmetric_semivariance_36_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4302_ethusdt_30m_kalman_efficiency_trend_12_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4200_xauusd_1d_comp_rsi_regime_donchian_b_filter_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4404_ethusdt_4h_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4121_ethusdt_1d_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_4300_ethusdt_1h_asymmetric_semivariance_36_0_42_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4340_nasdaq_4h_kalman_efficiency_trend_18_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_4310_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4272_ethusdt_15m_gp_ema20_min2_mul_fundz_9_r_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4427_ethusdt_1h_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4191_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4526_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_4202_xauusd_1d_vwap_volume_dislocation_20_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_4402_ethusdt_1d_hurst_variance_regime_4_96_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4373_xauusd_1h_gp_ema20_min2_sub_ret_8_vol_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4429_ethusdt_30m_kalman_efficiency_trend_18_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4101_ethusdt_1h_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4412_ethusdt_30m_kalman_efficiency_trend_18_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4228_ethusdt_4h_gp_ema20_min2_mul_ret_8_vsu_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4259_ethusdt_1d_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4444_ethusdt_4h_kalman_efficiency_trend_18_5_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4271_ethusdt_30m_kalman_efficiency_trend_12_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4072_xauusd_1d_liquidity_sweep_reversal_60_0_38_10_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4392_ethusdt_1d_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `TRADES_LT_30`
- `alpha_4307_ethusdt_4h_kalman_efficiency_trend_18_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4260_ethusdt_4h_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4230_ethusdt_4h_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4116_ethusdt_1h_liquidity_sweep_reversal_60_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4254_ethusdt_15m_gp_ema20_min2_mul_ret_8_wic_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4107_ethusdt_4h_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4439_ethusdt_1h_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4399_ethusdt_1h_liquidity_sweep_reversal_40_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4409_ethusdt_15m_gp_ema20_min2_ret_16_wick_1_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4059_xauusd_4h_gp_ema20_min2_sub_ret_8_vsu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4067_xauusd_30m_gp_ema20_min2_add_wick_12_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4083_xauusd_5m_gp_ema20_min2_mul_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4142_nasdaq_4h_gp_sub_ema20_wick_1_min2_gt_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4148_nasdaq_5m_gp_ema20_min2_fundz_21_sub_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4178_nasdaq_4h_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4185_nasdaq_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4187_nasdaq_30m_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4190_nasdaq_1d_gp_ema20_min2_mul_ret_8_vol_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4198_xauusd_4h_gp_ema20_min2_mul_ret_4_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4209_xauusd_5m_gp_ema20_min2_ret_32_sub_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4233_ethusdt_5m_gp_ema20_min2_mul_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4241_ethusdt_30m_gp_ema20_min2_fundz_9_sub_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4297_ethusdt_30m_gp_ema20_min2_vsurge_36_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4308_nasdaq_1d_gp_ema20_max2_mul_fundz_42_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4313_nasdaq_30m_gp_ema20_min2_min2_wick_1_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4318_nasdaq_5m_gp_ema20_min2_ema20_volr_6_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4324_nasdaq_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4328_nasdaq_4h_gp_ema20_min2_eff_8_sub_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4331_nasdaq_1d_gp_ema20_min2_gt05_ret_32_l_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4337_nasdaq_5m_gp_ema20_sub_volr_8_32_wick_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4347_nasdaq_5m_gp_ema20_min2_ema20_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4356_xauusd_4h_gp_ema20_min2_max2_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4363_xauusd_30m_gp_ema20_min2_ema20_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4377_ethusdt_4h_gp_ema20_min2_eff_8_sub_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4384_ethusdt_5m_gp_ema20_min2_fundz_21_sub_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4401_ethusdt_5m_gp_ema20_min2_sub_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4419_ethusdt_5m_gp_ema20_min2_mul_eff_16_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4428_ethusdt_4h_gp_ema20_add_mul_vsurge_20_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4448_ethusdt_5m_gp_ema20_min2_eff_16_sub_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4457_nasdaq_4h_gp_ema20_sub_gt05_wick_1_vo_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4459_nasdaq_1d_gp_ema20_min2_mul_ret_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4466_nasdaq_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4471_nasdaq_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4474_nasdaq_4h_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4476_nasdaq_30m_gp_ema20_min2_ltm05_eff_8_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4479_nasdaq_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4496_nasdaq_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4507_nasdaq_30m_gp_ema20_min2_sub_ret_8_vsu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4511_nasdaq_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4162_nasdaq_5m_gp_sub_ema20_gt10_ret_4_min_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4144_nasdaq_1d_hurst_variance_regime_8_72_0_16_1_8_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4160_nasdaq_1d_hurst_variance_regime_8_72_0_2_2_0_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4283_ethusdt_5m_gp_ema20_min2_min2_fundz_21_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4521_nasdaq_4h_gp_ema20_min2_ret_32_sub_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4062_xauusd_1d_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4405_ethusdt_1d_gp_ema20_min2_mul_fundz_9_v_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4280_ethusdt_1d_gp_ema20_min2_min2_fundz_42_0_3_ls`: เหตุผล `LIQUIDATED, TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4487_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4517_nasdaq_30m_kalman_efficiency_trend_18_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4265_ethusdt_4h_kalman_efficiency_trend_28_3_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4343_nasdaq_1h_asymmetric_semivariance_60_0_32_momentum_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4447_ethusdt_30m_kalman_efficiency_trend_18_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4441_ethusdt_1h_liquidity_sweep_reversal_40_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4413_ethusdt_4h_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4126_ethusdt_1d_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4206_xauusd_30m_gp_ema20_min2_ret_32_sub_re_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4282_ethusdt_4h_kalman_efficiency_trend_18_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4361_xauusd_1d_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4423_ethusdt_4h_kalman_efficiency_trend_18_5_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4380_ethusdt_4h_kalman_efficiency_trend_28_3_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4157_nasdaq_4h_kalman_efficiency_trend_18_5_0_4_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4130_ethusdt_1h_kalman_efficiency_trend_40_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4102_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4234_ethusdt_30m_kalman_efficiency_trend_18_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4494_nasdaq_30m_liquidity_sweep_reversal_16_0_38_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4129_ethusdt_5m_gp_sub_ema20_neg_ret_4_min2_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4475_nasdaq_1h_kalman_efficiency_trend_18_5_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4528_nasdaq_1h_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4420_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4390_ethusdt_4h_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4205_xauusd_1d_hurst_variance_regime_8_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4176_nasdaq_1d_hurst_variance_regime_8_96_0_12_1_6_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4193_nasdaq_1d_hurst_variance_regime_8_96_0_16_1_8_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4408_ethusdt_1d_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4247_ethusdt_1h_kalman_efficiency_trend_40_5_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4262_ethusdt_30m_gp_ema20_min2_ret_32_sub_re_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4088_ethusdt_4h_gp_ema20_min2_max2_volr_6_2_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4296_ethusdt_1d_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4290_ethusdt_1d_hurst_variance_regime_4_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4434_ethusdt_4h_hurst_variance_regime_4_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4109_ethusdt_1h_asymmetric_semivariance_36_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4255_ethusdt_1h_liquidity_sweep_reversal_60_0_38_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4275_ethusdt_1d_hurst_variance_regime_4_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4463_nasdaq_4h_kalman_efficiency_trend_18_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4221_xauusd_1d_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4289_ethusdt_30m_kalman_efficiency_trend_12_3_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4179_nasdaq_1h_liquidity_sweep_reversal_60_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4418_ethusdt_1h_kalman_efficiency_trend_40_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4249_ethusdt_1h_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4460_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4299_ethusdt_4h_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4414_ethusdt_1h_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4400_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4509_nasdaq_4h_kalman_efficiency_trend_28_3_0_4_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4432_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4128_ethusdt_4h_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4435_ethusdt_1d_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4440_ethusdt_30m_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4135_ethusdt_15m_gp_ema20_add_tanh_ret_8_wic_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4422_ethusdt_1d_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4141_nasdaq_1h_asymmetric_semivariance_36_0_42_momentum_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4124_ethusdt_4h_hurst_variance_regime_8_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4256_ethusdt_30m_comp_heiken_ma_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4212_xauusd_1d_liquidity_sweep_reversal_24_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4301_ethusdt_5m_gp_add_ema20_ret_4_mul_volr_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4480_nasdaq_30m_liquidity_sweep_reversal_16_0_38_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4285_ethusdt_30m_comp_asymmetric_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4369_xauusd_1d_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4461_nasdaq_30m_comp_rsi_regime_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4248_ethusdt_4h_hurst_variance_regime_8_96_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4104_ethusdt_4h_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4366_xauusd_1h_comp_kalman_eff_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4196_nasdaq_1h_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4069_xauusd_1d_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4452_ethusdt_1d_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4210_xauusd_1d_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4244_ethusdt_4h_liquidity_sweep_reversal_60_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4322_nasdaq_15m_gp_ema20_min2_mul_ret_32_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4173_nasdaq_4h_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4238_ethusdt_30m_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4106_ethusdt_1d_hurst_variance_regime_4_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4291_ethusdt_1h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4305_ethusdt_1d_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4084_xauusd_4h_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4223_xauusd_4h_liquidity_sweep_reversal_40_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4467_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4437_ethusdt_4h_comp_rsi_regime_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4133_ethusdt_4h_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4450_ethusdt_4h_hurst_variance_regime_6_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4365_xauusd_4h_liquidity_sweep_reversal_40_0_38_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4099_ethusdt_4h_hurst_variance_regime_8_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4276_ethusdt_1h_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4239_ethusdt_1d_hurst_variance_regime_4_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4397_ethusdt_15m_comp_kalman_eff_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4391_ethusdt_1h_kalman_efficiency_trend_40_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4077_xauusd_1h_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4080_xauusd_30m_gp_ema20_min2_ret_16_vsurge_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4393_ethusdt_15m_gp_ema20_min2_min2_ret_4_wi_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4456_ethusdt_4h_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4118_ethusdt_1d_hurst_variance_regime_4_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4167_nasdaq_1h_liquidity_sweep_reversal_60_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4252_ethusdt_30m_kalman_efficiency_trend_18_3_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4403_ethusdt_1h_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4449_ethusdt_15m_comp_kalman_eff_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4231_ethusdt_1h_asymmetric_semivariance_36_0_42_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4235_ethusdt_1h_liquidity_sweep_reversal_24_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4406_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4074_xauusd_4h_hurst_variance_regime_4_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4258_ethusdt_1d_hurst_variance_regime_4_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4085_xauusd_1d_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4242_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4372_xauusd_1d_liquidity_sweep_reversal_24_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4237_ethusdt_15m_gp_ema20_min2_gt05_volr_8_3_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4207_xauusd_1h_comp_kalman_eff_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4342_nasdaq_30m_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4079_xauusd_4h_asymmetric_semivariance_24_0_32_momentum_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4504_nasdaq_1h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4068_xauusd_4h_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4442_ethusdt_30m_gp_ema20_min2_ema20_ret_4_m_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4208_xauusd_4h_liquidity_sweep_reversal_40_0_28_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4417_ethusdt_1d_hurst_variance_regime_4_96_0_2_2_0_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4382_ethusdt_1h_asymmetric_semivariance_60_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4516_nasdaq_5m_gp_sub_ema20_ret_4_min2_gt0_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4411_ethusdt_4h_hurst_variance_regime_4_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4499_nasdaq_1h_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4491_nasdaq_15m_gp_ema20_min2_ret_32_tanh_e_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4335_nasdaq_4h_hurst_variance_regime_8_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4268_ethusdt_30m_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4143_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4119_ethusdt_4h_liquidity_sweep_reversal_60_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4490_nasdaq_1h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4219_xauusd_4h_asymmetric_semivariance_24_0_42_momentum_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4381_ethusdt_15m_comp_kalman_eff_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4279_ethusdt_4h_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4489_nasdaq_4h_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4481_nasdaq_4h_hurst_variance_regime_8_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4430_ethusdt_1d_hurst_variance_regime_6_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4378_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4407_ethusdt_30m_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4066_xauusd_1h_comp_hurst_vari_donchian_b_filter_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4063_xauusd_1h_gp_ema20_mul_gt05_wick_1_vo_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4186_nasdaq_1h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4125_ethusdt_30m_gp_sub_ema20_neg_ret_4_min2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4353_nasdaq_30m_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4284_ethusdt_4h_hurst_variance_regime_4_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4278_ethusdt_1h_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4454_ethusdt_1h_liquidity_sweep_reversal_40_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4320_nasdaq_4h_hurst_variance_regime_8_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4421_ethusdt_1h_asymmetric_semivariance_60_0_42_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4263_ethusdt_4h_hurst_variance_regime_4_72_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4389_ethusdt_30m_gp_ema20_min2_add_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4298_ethusdt_4h_hurst_variance_regime_4_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4446_ethusdt_1d_hurst_variance_regime_6_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4123_ethusdt_1h_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4158_nasdaq_1h_asymmetric_semivariance_60_0_22_momentum_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4086_xauusd_1h_comp_hurst_vari_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4354_nasdaq_4h_hurst_variance_regime_8_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4122_ethusdt_4h_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4410_ethusdt_1h_asymmetric_semivariance_60_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4127_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4374_xauusd_4h_hurst_variance_regime_4_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4132_ethusdt_30m_comp_rsi_regime_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4498_nasdaq_4h_hurst_variance_regime_8_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4395_ethusdt_4h_hurst_variance_regime_4_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4493_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4424_ethusdt_30m_comp_heiken_ma_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4319_nasdaq_15m_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4091_ethusdt_1h_asymmetric_semivariance_36_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4215_xauusd_4h_hurst_variance_regime_4_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4386_ethusdt_30m_comp_heiken_ma_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4294_ethusdt_1h_liquidity_sweep_reversal_24_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4469_nasdaq_4h_hurst_variance_regime_8_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4112_ethusdt_5m_gp_ema20_min2_min2_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4295_ethusdt_30m_comp_rsi_regime_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4189_nasdaq_4h_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4453_ethusdt_15m_gp_ema20_min2_eff_8_sub_ret_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4416_ethusdt_15m_comp_kalman_eff_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4164_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4346_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4281_ethusdt_1h_liquidity_sweep_reversal_24_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4396_ethusdt_1h_asymmetric_semivariance_60_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4315_nasdaq_30m_kalman_efficiency_trend_18_8_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4217_xauusd_1h_comp_hurst_vari_donchian_b_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4092_ethusdt_30m_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4519_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4436_ethusdt_1h_asymmetric_semivariance_60_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4226_xauusd_5m_gp_ema20_mul_mul_ret_8_wick_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4267_ethusdt_1h_liquidity_sweep_reversal_24_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4336_nasdaq_30m_kalman_efficiency_trend_28_3_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4431_ethusdt_15m_comp_kalman_eff_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4269_ethusdt_5m_gp_ema20_min2_mul_fundz_42_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4470_nasdaq_30m_kalman_efficiency_trend_28_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4388_ethusdt_1h_liquidity_sweep_reversal_24_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4505_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4468_nasdaq_15m_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4502_nasdaq_30m_kalman_efficiency_trend_28_5_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4117_ethusdt_15m_gp_ema20_min2_sub_ret_16_vs_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4163_nasdaq_30m_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4341_nasdaq_15m_gp_ema20_max2_ret_32_sub_fu_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4151_nasdaq_30m_gp_sub_ema20_ret_4_min2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4145_nasdaq_30m_kalman_efficiency_trend_12_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4515_nasdaq_1h_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4303_ethusdt_1h_hurst_variance_regime_4_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4306_ethusdt_1h_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4134_ethusdt_1h_hurst_variance_regime_4_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4093_ethusdt_5m_gp_ema20_min2_mul_fundz_9_r_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4492_nasdaq_30m_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4348_nasdaq_30m_kalman_efficiency_trend_28_3_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4245_ethusdt_1h_hurst_variance_regime_4_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4304_ethusdt_15m_gp_ema20_mul_gt05_vsurge_36_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4287_ethusdt_15m_gp_ema20_min2_sub_ret_8_vol_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4168_nasdaq_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4350_nasdaq_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4321_nasdaq_30m_liquidity_sweep_reversal_16_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4455_ethusdt_1h_hurst_variance_regime_4_72_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4273_ethusdt_1h_hurst_variance_regime_4_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4484_nasdaq_30m_kalman_efficiency_trend_28_5_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4114_ethusdt_30m_comp_hurst_vari_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4330_nasdaq_1h_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4175_nasdaq_30m_gp_ema20_min2_eff_8_ema20_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4433_ethusdt_5m_gp_ema20_min2_mul_wick_12_w_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4445_ethusdt_1h_comp_heiken_ma_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4110_ethusdt_1h_hurst_variance_regime_3_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4394_ethusdt_1h_hurst_variance_regime_4_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4486_nasdaq_1h_hurst_variance_regime_4_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4523_nasdaq_4h_kalman_efficiency_trend_28_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4071_xauusd_5m_gp_ema20_min2_gt05_ret_32_v_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4333_nasdaq_15m_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4425_ethusdt_1h_hurst_variance_regime_4_48_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4495_nasdaq_4h_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4326_nasdaq_30m_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4152_nasdaq_1h_kalman_efficiency_trend_40_8_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4108_ethusdt_1h_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4170_nasdaq_30m_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4351_nasdaq_1h_gp_ema20_sub_ret_32_wick_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4174_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4506_nasdaq_1h_hurst_variance_regime_4_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4464_nasdaq_30m_liquidity_sweep_reversal_16_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4153_nasdaq_30m_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4527_nasdaq_30m_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4177_nasdaq_1h_kalman_efficiency_trend_40_8_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4184_nasdaq_1h_hurst_variance_regime_3_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4182_nasdaq_15m_comp_kalman_eff_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4188_nasdaq_1h_gp_ema20_min2_mul_ret_32_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4352_nasdaq_15m_comp_hurst_vari_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4465_nasdaq_1h_hurst_variance_regime_4_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4312_nasdaq_4h_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4325_nasdaq_1h_hurst_variance_regime_4_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4345_nasdaq_1h_hurst_variance_regime_4_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4192_nasdaq_30m_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4525_nasdaq_1h_comp_rsi_regime_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4159_nasdaq_1h_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4478_nasdaq_1h_comp_heiken_ma_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4500_nasdaq_5m_gp_sub_ema20_ret_4_max2_min_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4485_nasdaq_5m_gp_ema20_min2_ret_4_sub_ret_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4181_nasdaq_5m_gp_ema20_mul_fundz_42_fundz_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4501_nasdaq_15m_comp_hurst_vari_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4367_xauusd_5m_gp_sub_ema20_wick_1_min2_gt_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4155_nasdaq_1h_hurst_variance_regime_4_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4510_nasdaq_15m_comp_hurst_vari_vwap_volum_filter_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4514_nasdaq_15m_gp_sub_ema20_ret_4_max2_min_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4522_nasdaq_1h_hurst_variance_regime_4_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4512_nasdaq_30m_comp_rsi_regime_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4483_nasdaq_15m_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4147_nasdaq_15m_comp_kalman_eff_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

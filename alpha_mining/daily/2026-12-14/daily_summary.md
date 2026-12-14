# Alpha_mining — Alpha Mining Daily Summary (2026-12-14)

- **Generated (UTC):** `2026-12-14T00:35:51Z`
- **Models Tested Today:** `140` (`ETHUSDT`: 50, `NASDAQ`: 60, `XAUUSD`: 30) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `4197`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=4197` trials = `0.939176`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-14 — 140 โมเดล)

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

## 2. Cumulative Top-9 Ranking Board (OOS Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | OOS Sharpe | OOS Ret | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_3083_nasdaq_4h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 4h | 3.92 | +11.8% | 13.5% | 40 | 0.00 | `2026-12-12` |
| **#2** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |
| **#3** | `alpha_3694_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 1h | 3.41 | +18.8% | 14.7% | 103 | 0.00 | `2026-12-13` |
| **#4** | `alpha_1699_nasdaq_1h_damped_oscillator_reversion_24_14_1_0_1_5_1` | NASDAQ | 1h | 3.34 | +6.9% | 16.8% | 141 | 0.00 | `2026-12-10` |
| **#5** | `alpha_2179_nasdaq_4h_damped_oscillator_reversion_36_14_1_0_1_8_1` | NASDAQ | 4h | 3.19 | +5.6% | 10.7% | 34 | 0.00 | `2026-12-10` |
| **#6** | `alpha_4197_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | 3.00 | +5.7% | 13.1% | 94 | 0.00 | `2026-12-14` |
| **#7** | `alpha_1771_nasdaq_1h_damped_oscillator_reversion_36_14_1_0_1_8_1` | NASDAQ | 1h | 2.96 | +6.2% | 16.8% | 128 | 0.00 | `2026-12-10` |
| **#8** | `alpha_3659_nasdaq_4h_liquidity_sweep_reversal_24_0_38_6_so` | NASDAQ | 4h | 2.91 | +8.0% | 9.3% | 34 | 0.00 | `2026-12-13` |
| **#9** | `alpha_3853_nasdaq_1h_liquidity_sweep_reversal_24_0_28_10_so` | NASDAQ | 1h | 2.73 | +9.9% | 24.1% | 128 | 0.00 | `2026-12-13` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_4195_nasdaq_4h_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `TRADES_LT_30`
- `alpha_4183_nasdaq_4h_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `TRADES_LT_30`
- `alpha_4138_nasdaq_1d_gp_ema20_min2_fundz_9_sub_r_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_4161_nasdaq_4h_liquidity_sweep_reversal_60_0_28_6_so`: เหตุผล `TRADES_LT_30`
- `alpha_4089_ethusdt_1d_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_4146_nasdaq_4h_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `TRADES_LT_30`
- `alpha_4154_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_4115_ethusdt_1d_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4165_nasdaq_1d_gp_ema20_min2_gt05_fundz_21_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4140_nasdaq_4h_comp_kalman_eff_vwap_volum_filter_so`: เหตุผล `TRADES_LT_30`
- `alpha_4076_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4058_xauusd_1d_kalman_efficiency_trend_18_8_0_4_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4078_xauusd_1d_vwap_volume_dislocation_20_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_4131_ethusdt_1d_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4094_ethusdt_1d_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4100_ethusdt_15m_gp_ema20_min2_mul_fundz_42_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4150_nasdaq_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_4136_ethusdt_30m_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4098_ethusdt_1d_gp_ema20_min2_ema8_ret_32_v_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_4121_ethusdt_1d_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_4191_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4101_ethusdt_1h_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4072_xauusd_1d_liquidity_sweep_reversal_60_0_38_10_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4116_ethusdt_1h_liquidity_sweep_reversal_60_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4107_ethusdt_4h_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4059_xauusd_4h_gp_ema20_min2_sub_ret_8_vsu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4067_xauusd_30m_gp_ema20_min2_add_wick_12_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4083_xauusd_5m_gp_ema20_min2_mul_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4142_nasdaq_4h_gp_sub_ema20_wick_1_min2_gt_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4148_nasdaq_5m_gp_ema20_min2_fundz_21_sub_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4178_nasdaq_4h_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4185_nasdaq_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4187_nasdaq_30m_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4190_nasdaq_1d_gp_ema20_min2_mul_ret_8_vol_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4162_nasdaq_5m_gp_sub_ema20_gt10_ret_4_min_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4144_nasdaq_1d_hurst_variance_regime_8_72_0_16_1_8_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4160_nasdaq_1d_hurst_variance_regime_8_72_0_2_2_0_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4062_xauusd_1d_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4126_ethusdt_1d_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4157_nasdaq_4h_kalman_efficiency_trend_18_5_0_4_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4130_ethusdt_1h_kalman_efficiency_trend_40_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4102_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4129_ethusdt_5m_gp_sub_ema20_neg_ret_4_min2_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4176_nasdaq_1d_hurst_variance_regime_8_96_0_12_1_6_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4193_nasdaq_1d_hurst_variance_regime_8_96_0_16_1_8_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4088_ethusdt_4h_gp_ema20_min2_max2_volr_6_2_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4109_ethusdt_1h_asymmetric_semivariance_36_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4179_nasdaq_1h_liquidity_sweep_reversal_60_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4128_ethusdt_4h_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4135_ethusdt_15m_gp_ema20_add_tanh_ret_8_wic_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4141_nasdaq_1h_asymmetric_semivariance_36_0_42_momentum_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4124_ethusdt_4h_hurst_variance_regime_8_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4104_ethusdt_4h_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4196_nasdaq_1h_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4069_xauusd_1d_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4173_nasdaq_4h_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4106_ethusdt_1d_hurst_variance_regime_4_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4084_xauusd_4h_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4133_ethusdt_4h_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4099_ethusdt_4h_hurst_variance_regime_8_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4077_xauusd_1h_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4080_xauusd_30m_gp_ema20_min2_ret_16_vsurge_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4118_ethusdt_1d_hurst_variance_regime_4_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4167_nasdaq_1h_liquidity_sweep_reversal_60_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4074_xauusd_4h_hurst_variance_regime_4_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4085_xauusd_1d_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4079_xauusd_4h_asymmetric_semivariance_24_0_32_momentum_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4068_xauusd_4h_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4143_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4119_ethusdt_4h_liquidity_sweep_reversal_60_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4066_xauusd_1h_comp_hurst_vari_donchian_b_filter_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4063_xauusd_1h_gp_ema20_mul_gt05_wick_1_vo_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4186_nasdaq_1h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4125_ethusdt_30m_gp_sub_ema20_neg_ret_4_min2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4123_ethusdt_1h_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4158_nasdaq_1h_asymmetric_semivariance_60_0_22_momentum_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4086_xauusd_1h_comp_hurst_vari_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4122_ethusdt_4h_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4127_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4132_ethusdt_30m_comp_rsi_regime_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4091_ethusdt_1h_asymmetric_semivariance_36_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4112_ethusdt_5m_gp_ema20_min2_min2_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4189_nasdaq_4h_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4164_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4092_ethusdt_30m_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4117_ethusdt_15m_gp_ema20_min2_sub_ret_16_vs_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4163_nasdaq_30m_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4151_nasdaq_30m_gp_sub_ema20_ret_4_min2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4145_nasdaq_30m_kalman_efficiency_trend_12_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4134_ethusdt_1h_hurst_variance_regime_4_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4093_ethusdt_5m_gp_ema20_min2_mul_fundz_9_r_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4168_nasdaq_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4114_ethusdt_30m_comp_hurst_vari_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4175_nasdaq_30m_gp_ema20_min2_eff_8_ema20_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4110_ethusdt_1h_hurst_variance_regime_3_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4071_xauusd_5m_gp_ema20_min2_gt05_ret_32_v_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4152_nasdaq_1h_kalman_efficiency_trend_40_8_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4108_ethusdt_1h_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4170_nasdaq_30m_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4174_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4153_nasdaq_30m_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4177_nasdaq_1h_kalman_efficiency_trend_40_8_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4184_nasdaq_1h_hurst_variance_regime_3_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4182_nasdaq_15m_comp_kalman_eff_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4188_nasdaq_1h_gp_ema20_min2_mul_ret_32_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4192_nasdaq_30m_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4159_nasdaq_1h_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4181_nasdaq_5m_gp_ema20_mul_fundz_42_fundz_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4155_nasdaq_1h_hurst_variance_regime_4_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4147_nasdaq_15m_comp_kalman_eff_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

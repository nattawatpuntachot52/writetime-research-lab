# Alpha_mining — Alpha Mining Daily Summary (2026-12-20)

- **Generated (UTC):** `2026-12-20T12:14:15Z`
- **Models Tested Today:** `570` (`ETHUSDT`: 240, `NASDAQ`: 174, `XAUUSD`: 156) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `7551`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=7551` trials = `0.858104`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-20 — 570 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_6982_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_lo` | XAUUSD | 1d | long_only | +42.7% | +6.1% | 15.7% | 0.55 | 0.04 | 1.21 | +42.8% | 12 | 50.0% | 2.93 | +91.4% |
| `alpha_6983_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | XAUUSD | 4h | long_only | -14.0% | -3.0% | 20.4% | -0.47 | -0.76 | -0.05 | -1.1% | 56 | 53.6% | 0.66 | +101.8% |
| `alpha_6984_xauusd_1d_gp_ema20_min2_gt05_wick_12_0_3_ls` | XAUUSD | 1d | long_short | +9.2% | +1.5% | 22.5% | 0.21 | -0.32 | 0.92 | +21.6% | 15 | 46.7% | 1.49 | +91.4% |
| `alpha_6985_xauusd_4h_comp_hurst_vari_vwap_volum_dip_in_lo` | XAUUSD | 4h | long_only | -2.4% | -0.5% | 11.5% | -0.03 | -0.22 | 0.18 | +1.9% | 88 | 53.4% | 0.97 | +101.8% |
| `alpha_6986_xauusd_1h_kalman_efficiency_trend_28_5_0_55_3_30_so` | XAUUSD | 1h | short_only | -1.6% | -0.4% | 15.1% | 0.00 | -0.43 | 0.41 | +6.1% | 124 | 33.9% | 1.00 | +100.7% |
| `alpha_6987_xauusd_1h_liquidity_sweep_reversal_24_0_28_16_lo` | XAUUSD | 1h | long_only | -35.5% | -10.4% | 45.8% | -0.86 | -0.14 | -1.77 | -32.9% | 498 | 51.2% | 0.77 | +100.7% |
| `alpha_6988_xauusd_1d_hurst_variance_regime_8_36_0_16_1_8_ls` | XAUUSD | 1d | long_short | -29.5% | -5.7% | 39.7% | -0.34 | -0.62 | -0.01 | -3.5% | 129 | 44.2% | 0.75 | +91.4% |
| `alpha_6989_xauusd_30m_gp_ema20_min2_ltm05_volr_12_0_5_lo` | XAUUSD | 30m | long_only | -0.2% | -0.1% | 0.9% | -0.12 | -0.78 | 0.13 | +0.1% | 23 | 43.5% | 0.90 | +81.4% |
| `alpha_6990_xauusd_4h_asymmetric_semivariance_36_0_42_contrarian` | XAUUSD | 4h | long_short | -35.2% | -8.3% | 41.6% | -0.48 | -0.54 | -0.46 | -16.3% | 189 | 55.0% | 0.78 | +101.8% |
| `alpha_6991_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 1d | short_only | -7.3% | -1.3% | 16.3% | -0.22 | -0.50 | 0.06 | +0.3% | 16 | 50.0% | 0.68 | +91.4% |
| `alpha_6992_xauusd_30m_comp_kalman_eff_impulse_ef_agree_ls` | XAUUSD | 30m | long_short | -47.2% | -19.1% | 51.5% | -1.30 | -1.34 | -1.26 | -19.3% | 1,100 | 38.0% | 0.77 | +81.4% |
| `alpha_6993_xauusd_4h_kalman_efficiency_trend_40_5_0_55_3_30_so` | XAUUSD | 4h | short_only | -13.5% | -2.9% | 22.9% | -0.30 | -0.03 | -0.64 | -12.3% | 37 | 32.4% | 0.70 | +101.8% |
| `alpha_6994_xauusd_5m_gp_ema20_min2_mul_ret_8_vol_0_5_lo` | XAUUSD | 5m | long_only | +0.8% | +0.6% | 1.0% | 0.48 | 0.34 | 0.80 | +0.4% | 37 | 24.3% | 1.39 | +10.2% |
| `alpha_6995_xauusd_1d_comp_kalman_eff_liquidity_dip_in_so` | XAUUSD | 1d | short_only | -7.8% | -1.3% | 10.2% | -0.60 | -0.72 | 0.00 | +0.0% | 4 | 25.0% | 0.19 | +91.4% |
| `alpha_6996_xauusd_1h_hurst_variance_regime_3_36_0_12_1_6_lo` | XAUUSD | 1h | long_only | -43.2% | -13.2% | 49.6% | -1.32 | -0.32 | -2.68 | -38.9% | 2,126 | 47.8% | 0.81 | +100.7% |
| `alpha_6997_xauusd_15m_gp_ema20_min2_max2_ret_8_vo_0_3_ls` | XAUUSD | 15m | long_short | -16.0% | -6.8% | 18.5% | -0.90 | -1.06 | -0.69 | -5.1% | 479 | 42.6% | 0.82 | +56.4% |
| `alpha_6998_xauusd_4h_liquidity_sweep_reversal_60_0_38_10_lo` | XAUUSD | 4h | long_only | -0.9% | -0.2% | 11.8% | -0.01 | -0.46 | 0.81 | +7.4% | 87 | 47.1% | 0.99 | +101.8% |
| `alpha_6999_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt` | XAUUSD | 1h | long_short | -31.4% | -9.0% | 34.4% | -1.12 | -0.28 | -2.35 | -27.4% | 967 | 55.2% | 0.81 | +100.7% |
| `alpha_7000_xauusd_1h_comp_rsi_regime_vwap_volum_dip_in_so` | XAUUSD | 1h | short_only | -2.9% | -0.7% | 3.9% | -1.09 | -0.96 | -1.50 | -1.0% | 5 | 0.0% | 0.00 | +100.7% |
| `alpha_7001_xauusd_1d_liquidity_sweep_reversal_40_0_38_16_ls` | XAUUSD | 1d | long_short | -60.8% | -14.5% | 66.0% | -0.94 | -0.66 | -1.40 | -46.2% | 43 | 27.9% | 0.27 | +91.4% |
| `alpha_7002_xauusd_4h_hurst_variance_regime_6_48_0_12_1_6_lo` | XAUUSD | 4h | long_only | -37.0% | -8.8% | 40.8% | -0.93 | -0.61 | -1.44 | -25.6% | 493 | 42.2% | 0.73 | +101.8% |
| `alpha_7003_xauusd_4h_asymmetric_semivariance_24_0_22_contrarian` | XAUUSD | 4h | short_only | -58.6% | -16.2% | 63.0% | -1.08 | -0.95 | -1.34 | -35.0% | 187 | 50.3% | 0.52 | +101.8% |
| `alpha_7004_xauusd_1d_kalman_efficiency_trend_18_5_0_55_3_30_so` | XAUUSD | 1d | short_only | -10.9% | -1.9% | 25.0% | -0.20 | -1.03 | 0.64 | +13.1% | 14 | 14.3% | 0.56 | +91.4% |
| `alpha_7005_xauusd_1h_gp_ema20_min2_min2_ret_32_v_0_3_ls` | XAUUSD | 1h | long_short | -19.2% | -5.2% | 37.8% | -0.28 | -0.99 | 0.41 | +8.6% | 274 | 40.9% | 0.88 | +100.7% |
| `alpha_7006_xauusd_30m_comp_kalman_eff_impulse_ef_agree_lo` | XAUUSD | 30m | long_only | -23.8% | -8.6% | 29.0% | -0.66 | -0.60 | -0.81 | -8.9% | 596 | 40.3% | 0.82 | +81.4% |
| `alpha_7007_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | XAUUSD | 1d | short_only | -4.9% | -0.8% | 11.7% | -0.19 | -0.68 | 0.23 | +2.3% | 13 | 38.5% | 0.69 | +91.4% |
| `alpha_7008_xauusd_4h_gp_ema20_min2_mul_vsurge_20_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +101.8% |
| `alpha_7009_xauusd_1h_kalman_efficiency_trend_28_8_0_25_3_30_so` | XAUUSD | 1h | short_only | +1.4% | +0.3% | 18.4% | 0.09 | -0.27 | 0.46 | +8.4% | 199 | 33.2% | 1.04 | +100.7% |
| `alpha_7010_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 4h | long_short | +10.1% | +1.9% | 9.2% | 0.31 | 0.34 | 0.30 | +3.8% | 165 | 59.4% | 1.17 | +101.8% |
| `alpha_7011_xauusd_1h_liquidity_sweep_reversal_24_0_38_6_lo` | XAUUSD | 1h | long_only | -28.9% | -8.2% | 33.3% | -0.99 | -0.92 | -1.22 | -17.2% | 614 | 49.0% | 0.75 | +100.7% |
| `alpha_7012_xauusd_15m_gp_ema20_min2_mul_ret_8_wic_0_3_ls` | XAUUSD | 15m | long_short | -18.5% | -8.0% | 21.4% | -2.06 | -3.00 | -0.23 | -0.8% | 174 | 32.2% | 0.46 | +56.4% |
| `alpha_7013_xauusd_1d_hurst_variance_regime_8_36_0_2_2_0_ls` | XAUUSD | 1d | long_short | -30.8% | -6.0% | 35.3% | -0.40 | -0.66 | -0.08 | -5.3% | 111 | 44.1% | 0.71 | +91.4% |
| `alpha_7014_xauusd_5m_gp_ema20_min2_sub_vsurge_36_0_5_lo` | XAUUSD | 5m | long_only | +10.1% | +6.7% | 4.4% | 1.31 | 1.09 | 2.22 | +3.5% | 142 | 50.7% | 1.55 | +10.2% |
| `alpha_7015_xauusd_4h_kalman_efficiency_trend_40_8_0_25_3_30_so` | XAUUSD | 4h | short_only | -25.6% | -5.7% | 38.6% | -0.50 | -0.56 | -0.49 | -12.4% | 62 | 32.3% | 0.62 | +101.8% |
| `alpha_7016_xauusd_1d_comp_kalman_eff_ibs_revers_dip_in_so` | XAUUSD | 1d | short_only | -11.4% | -2.0% | 25.2% | -0.26 | -0.31 | -0.21 | -4.4% | 60 | 53.3% | 0.75 | +91.4% |
| `alpha_7017_xauusd_4h_asymmetric_semivariance_60_0_22_contrarian` | XAUUSD | 4h | long_short | -25.3% | -5.7% | 39.5% | -0.24 | 0.12 | -0.77 | -27.1% | 177 | 57.6% | 0.87 | +101.8% |
| `alpha_7018_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt` | XAUUSD | 1h | long_only | -11.3% | -3.0% | 21.4% | -0.46 | 0.64 | -1.68 | -17.3% | 451 | 56.5% | 0.87 | +100.7% |
| `alpha_7019_xauusd_30m_gp_ema20_min2_ema8_ret_32_n_0_5_lo` | XAUUSD | 30m | long_only | +0.1% | +0.0% | 0.6% | 0.09 | 0.12 | -0.03 | -0.0% | 6 | 33.3% | 1.16 | +81.4% |
| `alpha_7020_xauusd_1d_liquidity_sweep_reversal_60_0_28_6_ls` | XAUUSD | 1d | long_short | -24.5% | -4.6% | 37.8% | -0.39 | -0.43 | -0.40 | -12.7% | 61 | 49.2% | 0.58 | +91.4% |
| `alpha_7021_xauusd_1h_hurst_variance_regime_3_36_0_12_1_6_so` | XAUUSD | 1h | short_only | -60.9% | -20.9% | 63.4% | -2.29 | -2.56 | -2.07 | -29.0% | 2,126 | 45.5% | 0.71 | +100.7% |
| `alpha_7022_xauusd_30m_comp_kalman_eff_impulse_ef_agree_so` | XAUUSD | 30m | short_only | -30.8% | -11.5% | 36.8% | -1.32 | -1.72 | -0.98 | -11.5% | 504 | 35.3% | 0.73 | +81.4% |
| `alpha_7023_xauusd_4h_liquidity_sweep_reversal_60_0_38_16_lo` | XAUUSD | 4h | long_only | +5.2% | +1.0% | 13.9% | 0.19 | -0.53 | 1.35 | +16.9% | 77 | 57.1% | 1.15 | +101.8% |
| `alpha_7024_xauusd_4h_hurst_variance_regime_4_48_0_2_2_0_ls` | XAUUSD | 4h | long_short | -55.0% | -14.8% | 57.1% | -1.55 | -1.70 | -1.40 | -24.3% | 742 | 37.3% | 0.68 | +101.8% |
| `alpha_7025_xauusd_1d_kalman_efficiency_trend_18_8_0_25_3_30_so` | XAUUSD | 1d | short_only | +0.7% | +0.1% | 20.9% | 0.06 | -0.26 | 0.48 | +10.2% | 20 | 35.0% | 1.09 | +91.4% |
| `alpha_7026_xauusd_1h_comp_heiken_ma_vwap_volum_dip_in_ls` | XAUUSD | 1h | long_short | -11.5% | -3.0% | 12.9% | -1.45 | -1.11 | -2.14 | -5.8% | 131 | 29.8% | 0.43 | +100.7% |
| `alpha_7027_xauusd_5m_gp_ema20_min2_eff_8_mul_ret_0_5_lo` | XAUUSD | 5m | long_only | -1.1% | -0.7% | 1.7% | -1.10 | -1.21 | -1.51 | -0.1% | 11 | 18.2% | 0.33 | +10.2% |
| `alpha_7028_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | XAUUSD | 1d | short_only | -18.0% | -3.3% | 22.5% | -0.65 | -1.11 | -0.19 | -2.8% | 13 | 30.8% | 0.26 | +91.4% |
| `alpha_7029_xauusd_4h_asymmetric_semivariance_60_0_32_contrarian` | XAUUSD | 4h | long_short | -0.2% | -0.0% | 30.3% | 0.08 | 0.44 | -0.36 | -15.0% | 134 | 58.2% | 1.04 | +101.8% |
| `alpha_7030_xauusd_15m_gp_ema20_min2_gt05_volr_6_2_0_35_so` | XAUUSD | 15m | short_only | -8.9% | -3.7% | 31.3% | -0.15 | -0.41 | 0.39 | +4.0% | 532 | 30.4% | 0.96 | +56.4% |
| `alpha_7031_ethusdt_4h_gp_ema20_min2_neg_volr_12_4_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -62.2% |
| `alpha_7032_ethusdt_30m_kalman_efficiency_trend_40_8_0_4_3_30_so` | ETHUSDT | 30m | short_only | -48.6% | -19.8% | 57.4% | -0.41 | -0.84 | 0.60 | +14.8% | 264 | 33.0% | 0.88 | -31.9% |
| `alpha_7033_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 1h | short_only | -78.8% | -32.2% | 79.6% | -1.18 | -1.10 | -1.38 | -42.7% | 523 | 34.4% | 0.75 | +25.4% |
| `alpha_7034_ethusdt_1d_gp_ema20_min2_gt05_volr_8_3_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +149.1% |
| `alpha_7035_ethusdt_15m_kalman_efficiency_trend_40_3_0_55_3_30_so` | ETHUSDT | 15m | short_only | +16.1% | +6.2% | 32.1% | 0.35 | 0.52 | -0.26 | -5.4% | 226 | 38.0% | 1.12 | -55.7% |
| `alpha_7036_ethusdt_5m_comp_kalman_eff_liquidity_dip_in_lo` | ETHUSDT | 5m | long_only | -43.9% | -32.4% | 48.5% | -2.92 | -3.54 | -1.54 | -9.2% | 477 | 41.1% | 0.64 | -37.4% |
| `alpha_7037_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus` | ETHUSDT | 30m | long_only | -37.6% | -14.5% | 44.0% | -0.38 | -0.16 | -1.03 | -23.1% | 956 | 39.3% | 0.94 | -31.9% |
| `alpha_7038_ethusdt_1h_gp_ema20_min2_sub_ret_32_vo_0_3_ls` | ETHUSDT | 1h | long_short | +102.9% | +19.4% | 27.8% | 0.75 | 0.65 | 0.95 | +39.8% | 162 | 44.4% | 1.43 | +25.4% |
| `alpha_7039_ethusdt_15m_liquidity_sweep_reversal_24_0_28_10_so` | ETHUSDT | 15m | short_only | -93.5% | -67.1% | 93.9% | -2.96 | -3.09 | -2.68 | -42.8% | 1,563 | 47.2% | 0.67 | -55.7% |
| `alpha_7040_ethusdt_4h_hurst_variance_regime_6_96_0_2_2_0_so` | ETHUSDT | 4h | short_only | -72.7% | -22.9% | 79.5% | -0.99 | -0.79 | -1.42 | -44.5% | 295 | 37.3% | 0.63 | -62.2% |
| `alpha_7041_ethusdt_30m_asymmetric_semivariance_36_0_42_contraria` | ETHUSDT | 30m | short_only | -64.0% | -28.8% | 68.8% | -0.65 | -0.83 | -0.15 | -10.0% | 453 | 57.0% | 0.84 | -31.9% |
| `alpha_7042_ethusdt_5m_kalman_efficiency_trend_12_5_0_25_3_30_ls` | ETHUSDT | 5m | long_short | -97.8% | -92.4% | 98.4% | -4.31 | -4.51 | -3.86 | -63.4% | 4,076 | 25.4% | 0.76 | -37.4% |
| `alpha_7043_ethusdt_15m_comp_hurst_vari_liquidity_dip_in_lo` | ETHUSDT | 15m | long_only | -75.3% | -43.3% | 76.3% | -1.56 | -1.41 | -1.93 | -37.9% | 1,336 | 51.3% | 0.80 | -55.7% |
| `alpha_7044_ethusdt_5m_gp_ema20_min2_add_fundz_42_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -37.4% |
| `alpha_7045_ethusdt_1h_hurst_variance_regime_4_96_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -94.7% | -52.0% | 95.4% | -2.25 | -2.48 | -1.87 | -58.3% | 1,918 | 37.2% | 0.72 | +25.4% |
| `alpha_7046_ethusdt_30m_liquidity_sweep_reversal_60_0_38_10_so` | ETHUSDT | 30m | short_only | -78.1% | -39.6% | 78.5% | -1.72 | -1.75 | -1.66 | -29.5% | 502 | 49.6% | 0.62 | -31.9% |
| `alpha_7047_ethusdt_1h_kalman_efficiency_trend_40_8_0_4_3_30_lo` | ETHUSDT | 1h | long_only | +29.1% | +6.6% | 46.9% | 0.35 | 0.89 | -0.97 | -35.5% | 179 | 30.7% | 1.18 | +25.4% |
| `alpha_7048_ethusdt_30m_comp_hurst_vari_ibs_revers_dip_in_so` | ETHUSDT | 30m | short_only | -89.1% | -52.1% | 90.3% | -2.61 | -2.76 | -2.22 | -38.7% | 2,222 | 50.9% | 0.72 | -31.9% |
| `alpha_7049_ethusdt_15m_gp_ema20_min2_sub_ret_16_vo_0_3_ls` | ETHUSDT | 15m | long_short | -22.1% | -9.6% | 56.5% | -0.08 | 0.09 | -0.63 | -16.0% | 779 | 39.8% | 0.99 | -55.7% |
| `alpha_7050_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 1h | short_only | -33.7% | -9.8% | 34.9% | -0.40 | -0.26 | -0.74 | -18.8% | 364 | 41.8% | 0.88 | +25.4% |
| `alpha_7051_ethusdt_30m_hurst_variance_regime_4_72_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -94.3% | -61.4% | 94.9% | -2.93 | -2.95 | -2.89 | -58.3% | 2,224 | 38.4% | 0.70 | -31.9% |
| `alpha_7052_ethusdt_1d_gp_ema20_min2_add_ret_8_vol_0_3_ls` | ETHUSDT | 1d | long_short | -14.6% | -2.6% | 55.5% | 0.06 | -0.20 | 0.58 | +27.4% | 11 | 54.5% | 1.01 | +149.1% |
| `alpha_7053_ethusdt_15m_liquidity_sweep_reversal_24_0_28_16_lo` | ETHUSDT | 15m | long_only | -88.1% | -57.9% | 89.9% | -1.88 | -1.90 | -1.86 | -42.3% | 1,331 | 51.5% | 0.78 | -55.7% |
| `alpha_7054_ethusdt_30m_asymmetric_semivariance_60_0_22_contraria` | ETHUSDT | 30m | short_only | -64.5% | -29.1% | 75.2% | -0.53 | -0.65 | -0.20 | -14.2% | 376 | 59.0% | 0.85 | -31.9% |
| `alpha_7055_ethusdt_5m_comp_heiken_ma_donchian_b_filter_ls` | ETHUSDT | 5m | long_short | -99.1% | -96.0% | 99.4% | -5.60 | -6.15 | -4.30 | -66.6% | 4,400 | 25.9% | 0.71 | -37.4% |
| `alpha_7056_ethusdt_4h_hurst_variance_regime_8_36_0_12_1_6_so` | ETHUSDT | 4h | short_only | -71.3% | -22.1% | 82.2% | -0.51 | -0.53 | -0.47 | -28.3% | 466 | 47.2% | 0.84 | -62.2% |
| `alpha_7057_ethusdt_5m_kalman_efficiency_trend_12_5_0_4_3_30_ls` | ETHUSDT | 5m | long_short | -96.0% | -88.7% | 97.0% | -3.89 | -4.00 | -3.61 | -56.7% | 3,400 | 26.0% | 0.76 | -37.4% |
| `alpha_7058_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus` | ETHUSDT | 30m | long_only | -47.2% | -19.1% | 54.5% | -1.04 | -1.55 | 0.28 | +3.1% | 663 | 40.6% | 0.82 | -31.9% |
| `alpha_7059_ethusdt_4h_gp_ema20_min2_gt05_volr_8_3_0_5_lo` | ETHUSDT | 4h | long_only | +7.6% | +1.5% | 5.1% | 0.37 | 0.42 | 0.60 | +6.6% | 2 | 100.0% | 999.00 | -62.2% |
| `alpha_7060_ethusdt_15m_kalman_efficiency_trend_18_8_0_25_3_30_ls` | ETHUSDT | 15m | long_short | -38.8% | -18.1% | 68.6% | -0.03 | -0.01 | -0.08 | -12.0% | 1,615 | 31.4% | 1.00 | -55.7% |
| `alpha_7061_ethusdt_15m_comp_rsi_regime_impulse_ef_agree_so` | ETHUSDT | 15m | short_only | -80.1% | -48.1% | 83.7% | -1.79 | -1.65 | -2.44 | -36.3% | 1,789 | 33.5% | 0.82 | -55.7% |
| `alpha_7062_ethusdt_1h_hurst_variance_regime_6_36_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -99.2% | -69.9% | 99.3% | -2.31 | -2.44 | -2.05 | -75.3% | 3,526 | 43.4% | 0.77 | +25.4% |
| `alpha_7063_ethusdt_30m_gp_ema20_min2_min2_fundz_21_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -31.9% |
| `alpha_7064_ethusdt_30m_liquidity_sweep_reversal_60_0_38_16_so` | ETHUSDT | 30m | short_only | -71.8% | -34.3% | 73.9% | -1.17 | -1.29 | -0.82 | -19.8% | 442 | 52.5% | 0.72 | -31.9% |
| `alpha_7065_ethusdt_1h_kalman_efficiency_trend_40_8_0_55_3_30_lo` | ETHUSDT | 1h | long_only | +0.7% | +0.2% | 49.3% | 0.17 | 0.74 | -1.38 | -41.7% | 163 | 28.8% | 1.09 | +25.4% |
| `alpha_7066_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 1h | short_only | -44.9% | -13.9% | 49.4% | -0.52 | -0.16 | -1.33 | -34.2% | 331 | 39.0% | 0.85 | +25.4% |
| `alpha_7067_ethusdt_5m_gp_ema20_min2_sub_ret_32_re_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -37.4% |
| `alpha_7068_ethusdt_30m_asymmetric_semivariance_60_0_32_contraria` | ETHUSDT | 30m | short_only | -33.9% | -12.9% | 66.4% | -0.14 | -0.14 | -0.12 | -10.9% | 308 | 54.5% | 0.96 | -31.9% |
| `alpha_7069_ethusdt_15m_liquidity_sweep_reversal_16_0_38_16_ls` | ETHUSDT | 15m | long_short | -99.0% | -84.7% | 99.1% | -3.23 | -3.67 | -2.07 | -54.6% | 3,136 | 53.4% | 0.76 | -55.7% |
| `alpha_7070_ethusdt_4h_hurst_variance_regime_8_36_0_16_1_8_so` | ETHUSDT | 4h | short_only | -69.2% | -21.0% | 79.6% | -0.53 | -0.56 | -0.47 | -26.6% | 413 | 45.3% | 0.83 | -62.2% |
| `alpha_7071_ethusdt_5m_comp_hurst_vari_impulse_ef_agree_ls` | ETHUSDT | 5m | long_short | -95.7% | -88.2% | 95.9% | -11.23 | -10.55 | -12.99 | -64.4% | 3,065 | 24.3% | 0.47 | -37.4% |
| `alpha_7072_ethusdt_1d_gp_ema20_min2_gt05_ret_32_r_0_3_ls` | ETHUSDT | 1d | long_short | +46.3% | +6.6% | 81.2% | 0.39 | 0.06 | 1.32 | +144.9% | 40 | 50.0% | 1.44 | +149.1% |
| `alpha_7073_ethusdt_30m_kalman_efficiency_trend_12_5_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -8.4% | -2.9% | 49.2% | 0.11 | -0.06 | 0.56 | +13.2% | 483 | 28.8% | 1.04 | -31.9% |
| `alpha_7074_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus` | ETHUSDT | 30m | long_only | -42.0% | -16.6% | 44.7% | -0.66 | -0.61 | -0.82 | -15.7% | 614 | 39.4% | 0.88 | -31.9% |
| `alpha_7075_ethusdt_15m_comp_hurst_vari_ibs_revers_dip_in_lo` | ETHUSDT | 15m | long_only | -97.7% | -78.4% | 97.7% | -5.28 | -4.67 | -6.91 | -74.0% | 3,687 | 47.5% | 0.61 | -55.7% |
| `alpha_7076_ethusdt_1h_gp_ema20_min2_ret_32_zs24_w_0_3_ls` | ETHUSDT | 1h | long_short | -90.4% | -44.4% | 94.1% | -0.79 | -1.29 | 0.34 | +3.7% | 510 | 40.0% | 0.80 | +25.4% |
| `alpha_7077_ethusdt_5m_kalman_efficiency_trend_12_3_0_4_3_30_so` | ETHUSDT | 5m | short_only | -71.9% | -57.7% | 74.8% | -2.41 | -2.57 | -1.98 | -24.1% | 1,451 | 27.6% | 0.79 | -37.4% |
| `alpha_7078_ethusdt_1h_hurst_variance_regime_6_36_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -98.3% | -64.2% | 98.5% | -2.15 | -2.15 | -2.15 | -74.1% | 3,135 | 42.6% | 0.78 | +25.4% |
| `alpha_7079_ethusdt_4h_gp_ema20_min2_sub_fundz_9_v_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -62.2% |
| `alpha_7080_ethusdt_30m_comp_heiken_ma_liquidity_dip_in_so` | ETHUSDT | 30m | short_only | -42.1% | -16.6% | 50.5% | -1.18 | -1.53 | -0.35 | -5.2% | 351 | 31.1% | 0.69 | -31.9% |
| `alpha_7081_ethusdt_15m_liquidity_sweep_reversal_24_0_28_6_ls` | ETHUSDT | 15m | long_short | -99.6% | -88.9% | 99.6% | -5.06 | -5.18 | -4.81 | -74.2% | 3,687 | 46.5% | 0.66 | -55.7% |
| `alpha_7082_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 1h | short_only | -20.8% | -5.7% | 26.7% | -0.33 | -0.41 | -0.16 | -4.6% | 192 | 41.1% | 0.88 | +25.4% |
| `alpha_7083_ethusdt_30m_asymmetric_semivariance_60_0_42_contraria` | ETHUSDT | 30m | short_only | -49.9% | -20.5% | 74.0% | -0.45 | -0.56 | -0.19 | -12.1% | 232 | 55.6% | 0.84 | -31.9% |
| `alpha_7084_ethusdt_15m_kalman_efficiency_trend_18_8_0_4_3_30_ls` | ETHUSDT | 15m | long_short | +5.1% | +2.1% | 51.8% | 0.32 | 0.33 | 0.29 | +1.7% | 1,367 | 32.3% | 1.04 | -55.7% |
| `alpha_7085_ethusdt_4h_hurst_variance_regime_8_36_0_2_2_0_so` | ETHUSDT | 4h | short_only | -55.1% | -14.8% | 74.5% | -0.35 | -0.34 | -0.38 | -21.3% | 376 | 47.1% | 0.88 | -62.2% |
| `alpha_7086_ethusdt_5m_comp_kalman_eff_ibs_revers_dip_in_lo` | ETHUSDT | 5m | long_only | -99.9% | -99.0% | 99.9% | -21.46 | -21.93 | -20.59 | -87.9% | 6,969 | 32.3% | 0.38 | -37.4% |
| `alpha_7087_ethusdt_1d_gp_ema20_min2_mul_ret_4_vsu_0_3_ls` | ETHUSDT | 1d | long_short | +155.6% | +17.0% | 39.3% | 0.61 | 0.43 | 1.06 | +74.3% | 19 | 68.4% | 2.93 | +149.1% |
| `alpha_7088_ethusdt_30m_hurst_variance_regime_4_72_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -85.7% | -47.6% | 87.2% | -2.30 | -2.38 | -2.12 | -43.0% | 1,750 | 37.0% | 0.73 | -31.9% |
| `alpha_7089_ethusdt_15m_gp_ema20_min2_gt05_ret_32_m_0_3_ls` | ETHUSDT | 15m | long_short | +28.5% | +10.7% | 17.0% | 0.63 | 1.05 | -0.51 | -7.0% | 195 | 46.1% | 1.23 | -55.7% |
| `alpha_7090_ethusdt_5m_kalman_efficiency_trend_12_3_0_25_3_30_lo` | ETHUSDT | 5m | long_only | -82.0% | -68.7% | 87.9% | -2.82 | -2.93 | -2.59 | -39.2% | 1,915 | 25.5% | 0.76 | -37.4% |
| `alpha_7091_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 1h | short_only | -34.8% | -10.2% | 38.5% | -0.55 | -0.53 | -0.60 | -13.4% | 185 | 38.9% | 0.81 | +25.4% |
| `alpha_7092_ethusdt_15m_liquidity_sweep_reversal_24_0_38_6_lo` | ETHUSDT | 15m | long_only | -91.0% | -62.4% | 91.9% | -3.21 | -3.29 | -3.01 | -48.1% | 1,636 | 45.7% | 0.67 | -55.7% |
| `alpha_7093_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus` | ETHUSDT | 30m | long_short | -79.7% | -41.1% | 81.7% | -1.13 | -0.98 | -1.56 | -42.0% | 2,205 | 38.0% | 0.88 | -31.9% |
| `alpha_7094_ethusdt_4h_hurst_variance_regime_8_48_0_12_1_6_so` | ETHUSDT | 4h | short_only | -66.3% | -19.6% | 78.4% | -0.45 | -0.36 | -0.66 | -34.1% | 455 | 45.0% | 0.86 | -62.2% |
| `alpha_7095_ethusdt_15m_comp_heiken_ma_liquidity_dip_in_lo` | ETHUSDT | 15m | long_only | -29.4% | -13.2% | 31.3% | -0.81 | -0.22 | -2.46 | -22.9% | 589 | 34.3% | 0.83 | -55.7% |
| `alpha_7096_ethusdt_5m_gp_ema20_min2_fundz_9_sub_r_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -37.4% |
| `alpha_7097_ethusdt_30m_kalman_efficiency_trend_40_8_0_55_3_30_so` | ETHUSDT | 30m | short_only | -33.1% | -12.5% | 55.9% | -0.20 | -0.68 | 0.93 | +26.9% | 229 | 31.4% | 0.93 | -31.9% |
| `alpha_7098_ethusdt_1h_hurst_variance_regime_6_36_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -97.1% | -58.9% | 97.5% | -1.96 | -1.91 | -2.09 | -70.6% | 2,690 | 41.6% | 0.78 | +25.4% |
| `alpha_7099_ethusdt_30m_comp_heiken_ma_ibs_revers_dip_in_so` | ETHUSDT | 30m | short_only | -94.0% | -60.7% | 94.5% | -2.67 | -3.12 | -1.70 | -44.2% | 3,085 | 48.4% | 0.76 | -31.9% |
| `alpha_7100_ethusdt_4h_gp_ema20_min2_sub_ret_8_vsu_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -62.2% |
| `alpha_7101_ethusdt_15m_kalman_efficiency_trend_18_8_0_55_3_30_ls` | ETHUSDT | 15m | long_short | +36.5% | +13.5% | 53.4% | 0.50 | 0.60 | 0.22 | -0.3% | 1,178 | 32.1% | 1.08 | -55.7% |
| `alpha_7102_ethusdt_1d_gp_ema20_min2_ret_32_wick_4_0_3_ls` | ETHUSDT | 1d | long_short | +172.1% | +18.2% | 43.4% | 0.65 | 0.50 | 1.00 | +68.3% | 15 | 60.0% | 4.16 | +149.1% |
| `alpha_7103_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_thrust` | ETHUSDT | 1h | short_only | -34.4% | -10.0% | 39.0% | -0.30 | -0.16 | -0.62 | -20.1% | 490 | 38.0% | 0.92 | +25.4% |
| `alpha_7104_ethusdt_5m_comp_hurst_vari_donchian_b_filter_lo` | ETHUSDT | 5m | long_only | -83.0% | -69.9% | 83.5% | -6.89 | -6.30 | -8.33 | -46.8% | 1,879 | 26.6% | 0.57 | -37.4% |
| `alpha_7105_ethusdt_15m_liquidity_sweep_reversal_24_0_28_10_ls` | ETHUSDT | 15m | long_short | -99.2% | -86.0% | 99.3% | -3.96 | -4.21 | -3.33 | -65.9% | 3,120 | 50.1% | 0.71 | -55.7% |
| `alpha_7106_ethusdt_30m_hurst_variance_regime_4_96_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -94.9% | -62.7% | 95.7% | -2.74 | -3.26 | -1.54 | -40.6% | 2,544 | 40.1% | 0.72 | -31.9% |
| `alpha_7107_ethusdt_5m_kalman_efficiency_trend_12_3_0_55_3_30_so` | ETHUSDT | 5m | short_only | -56.5% | -43.1% | 61.9% | -1.64 | -1.90 | -0.90 | -11.5% | 1,151 | 30.1% | 0.84 | -37.4% |
| `alpha_7108_ethusdt_1h_gp_ema20_min2_fundz_21_sub_0_3_ls` | ETHUSDT | 1h | long_short | -89.5% | -43.1% | 93.8% | -0.66 | -1.34 | 0.98 | +60.1% | 343 | 53.4% | 0.82 | +25.4% |
| `alpha_7109_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 30m | long_only | -43.2% | -17.1% | 48.0% | -1.23 | -1.28 | -1.12 | -10.6% | 367 | 40.9% | 0.74 | -31.9% |
| `alpha_7110_ethusdt_4h_hurst_variance_regime_8_48_0_16_1_8_so` | ETHUSDT | 4h | short_only | -72.2% | -22.6% | 77.1% | -0.63 | -0.61 | -0.70 | -32.2% | 392 | 44.6% | 0.79 | -62.2% |
| `alpha_7111_nasdaq_4h_gp_ema20_min2_gt05_eff_16_r_0_45_so` | NASDAQ | 4h | short_only | -3.7% | -5.2% | 15.3% | -0.25 | -1.87 | 1.78 | +8.3% | 18 | 50.0% | 0.80 | +15.5% |
| `alpha_7112_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 1h | short_only | -5.1% | -7.2% | 7.2% | -0.64 | -1.19 | 0.01 | -0.2% | 47 | 44.7% | 0.80 | +15.3% |
| `alpha_7113_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_35_so` | NASDAQ | 1d | short_only | -9.0% | -12.5% | 9.0% | -0.99 | 0.00 | -1.81 | -9.0% | 1 | 0.0% | 0.00 | +15.7% |
| `alpha_7114_nasdaq_30m_kalman_efficiency_trend_40_8_0_25_3_30_so` | NASDAQ | 30m | short_only | -6.8% | -9.5% | 10.1% | -0.57 | -1.22 | 0.49 | +1.6% | 73 | 32.9% | 0.79 | +15.3% |
| `alpha_7115_nasdaq_15m_liquidity_sweep_reversal_24_0_38_16_so` | NASDAQ | 15m | short_only | -37.7% | -48.9% | 38.3% | -4.60 | -6.19 | -2.24 | -8.4% | 336 | 36.6% | 0.49 | +15.5% |
| `alpha_7116_nasdaq_4h_comp_heiken_ma_liquidity_dip_in_lo` | NASDAQ | 4h | long_only | -0.1% | -0.2% | 1.5% | -0.06 | -0.01 | -3.11 | -0.1% | 8 | 50.0% | 0.95 | +15.5% |
| `alpha_7117_nasdaq_1h_hurst_variance_regime_6_96_0_2_2_0_ls` | NASDAQ | 1h | long_short | -25.3% | -34.0% | 25.3% | -2.74 | -2.05 | -4.04 | -14.4% | 364 | 34.6% | 0.68 | +15.3% |
| `alpha_7118_nasdaq_30m_asymmetric_semivariance_24_0_42_contrarian` | NASDAQ | 30m | short_only | -27.1% | -36.2% | 29.8% | -3.04 | -4.57 | -0.55 | -2.4% | 204 | 41.2% | 0.51 | +15.3% |
| `alpha_7119_nasdaq_5m_gp_ema20_min2_gt05_wick_4_r_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.4% |
| `alpha_7120_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 30m | long_short | -20.0% | -27.1% | 21.8% | -3.94 | -4.91 | -1.70 | -2.8% | 141 | 35.5% | 0.48 | +15.3% |
| `alpha_7121_nasdaq_15m_kalman_efficiency_trend_28_8_0_25_3_30_so` | NASDAQ | 15m | short_only | -27.2% | -36.3% | 27.5% | -2.63 | -3.90 | -0.82 | -4.1% | 181 | 24.3% | 0.58 | +15.5% |
| `alpha_7122_nasdaq_4h_hurst_variance_regime_6_36_0_12_1_6_so` | NASDAQ | 4h | short_only | -18.1% | -24.7% | 22.0% | -2.50 | -4.24 | 0.83 | +2.0% | 74 | 33.8% | 0.50 | +15.5% |
| `alpha_7123_nasdaq_5m_comp_hurst_vari_donchian_b_filter_ls` | NASDAQ | 5m | long_short | -85.2% | -93.4% | 85.4% | -21.38 | -24.21 | -17.30 | -43.4% | 1,959 | 18.1% | 0.27 | +15.4% |
| `alpha_7124_nasdaq_1h_gp_ema20_min2_mul_fundz_9_r_0_3_ls` | NASDAQ | 1h | long_short | -0.6% | -0.8% | 14.2% | 0.01 | -1.58 | 3.30 | +11.0% | 52 | 46.1% | 1.01 | +15.3% |
| `alpha_7125_nasdaq_4h_kalman_efficiency_trend_28_8_0_55_3_30_lo` | NASDAQ | 4h | long_only | +3.8% | +5.4% | 11.0% | 0.50 | 1.87 | -2.55 | -6.6% | 12 | 50.0% | 1.35 | +15.5% |
| `alpha_7126_nasdaq_15m_comp_rsi_regime_ibs_revers_dip_in_lo` | NASDAQ | 15m | long_only | -79.2% | -89.3% | 79.2% | -24.77 | -27.32 | -20.70 | -37.2% | 1,680 | 21.3% | 0.20 | +15.5% |
| `alpha_7127_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti` | NASDAQ | 4h | short_only | -1.4% | -2.0% | 1.8% | -1.32 | 0.00 | -2.69 | -1.4% | 2 | 0.0% | 0.00 | +15.5% |
| `alpha_7128_nasdaq_30m_hurst_variance_regime_3_72_0_2_2_0_ls` | NASDAQ | 30m | long_short | -51.5% | -64.2% | 51.9% | -7.94 | -9.72 | -7.07 | -24.7% | 739 | 24.9% | 0.40 | +15.3% |
| `alpha_7129_nasdaq_5m_kalman_efficiency_trend_12_3_0_25_3_30_so` | NASDAQ | 5m | short_only | -70.1% | -82.1% | 70.1% | -11.18 | -14.21 | -7.05 | -25.3% | 1,010 | 17.7% | 0.38 | +15.4% |
| `alpha_7130_nasdaq_15m_liquidity_sweep_reversal_24_0_28_16_ls` | NASDAQ | 15m | long_short | -52.7% | -65.5% | 53.3% | -5.05 | -6.93 | -2.87 | -16.2% | 706 | 41.5% | 0.60 | +15.5% |
| `alpha_7131_nasdaq_30m_gp_ema20_min2_wick_12_zs24_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.3% |
| `alpha_7132_nasdaq_30m_asymmetric_semivariance_60_0_22_contrarian` | NASDAQ | 30m | long_only | +1.2% | +1.7% | 19.0% | 0.18 | 0.94 | -1.07 | -4.9% | 98 | 51.0% | 1.05 | +15.3% |
| `alpha_7133_nasdaq_1d_gp_ema20_min2_sub_ret_32_ef_0_3_ls` | NASDAQ | 1d | long_short | +3.4% | +4.8% | 7.5% | 0.50 | 0.00 | 0.90 | +3.4% | 1 | 100.0% | 999.00 | +15.7% |
| `alpha_7134_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | NASDAQ | 1h | short_only | +1.7% | +2.4% | 4.9% | 0.37 | -0.45 | 2.15 | +3.3% | 38 | 47.4% | 1.16 | +15.3% |
| `alpha_7135_nasdaq_1h_kalman_efficiency_trend_28_8_0_25_3_30_lo` | NASDAQ | 1h | long_only | +4.8% | +6.9% | 13.3% | 0.53 | 1.28 | -0.58 | -2.6% | 50 | 36.0% | 1.20 | +15.3% |
| `alpha_7136_nasdaq_30m_comp_hurst_vari_ibs_revers_dip_in_so` | NASDAQ | 30m | short_only | -43.5% | -55.6% | 44.1% | -7.41 | -7.69 | -7.42 | -19.7% | 580 | 30.9% | 0.40 | +15.3% |
| `alpha_7137_nasdaq_15m_gp_ema20_min2_tanh_eff_32_v_0_3_ls` | NASDAQ | 15m | long_short | -16.5% | -22.6% | 16.7% | -2.99 | -4.22 | -1.12 | -2.6% | 104 | 28.9% | 0.53 | +15.5% |
| `alpha_7138_nasdaq_4h_hurst_variance_regime_6_36_0_16_1_8_so` | NASDAQ | 4h | short_only | -14.9% | -20.5% | 18.4% | -2.39 | -3.59 | 0.80 | +1.4% | 68 | 36.8% | 0.49 | +15.5% |
| `alpha_7139_nasdaq_5m_comp_rsi_regime_vwap_volum_dip_in_lo` | NASDAQ | 5m | long_only | -0.1% | -0.2% | 0.4% | -0.65 | -0.78 | 0.00 | +0.0% | 4 | 50.0% | 0.56 | +15.4% |
| `alpha_7140_nasdaq_15m_liquidity_sweep_reversal_24_0_38_6_ls` | NASDAQ | 15m | long_short | -58.4% | -71.2% | 58.5% | -9.24 | -10.11 | -7.99 | -24.0% | 877 | 30.6% | 0.42 | +15.5% |
| `alpha_7141_nasdaq_1h_hurst_variance_regime_8_36_0_12_1_6_ls` | NASDAQ | 1h | long_short | -43.2% | -55.3% | 44.5% | -4.57 | -4.09 | -5.57 | -21.7% | 561 | 36.4% | 0.61 | +15.3% |
| `alpha_7142_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti` | NASDAQ | 4h | short_only | -1.7% | -2.4% | 2.2% | -1.65 | -0.73 | -2.83 | -1.4% | 2 | 0.0% | 0.00 | +15.5% |
| `alpha_7143_nasdaq_5m_kalman_efficiency_trend_12_3_0_4_3_30_so` | NASDAQ | 5m | short_only | -61.8% | -74.5% | 61.9% | -9.39 | -13.30 | -5.04 | -19.2% | 816 | 18.0% | 0.40 | +15.4% |
| `alpha_7144_nasdaq_30m_asymmetric_semivariance_60_0_32_contrarian` | NASDAQ | 30m | long_only | +4.4% | +6.3% | 12.7% | 0.49 | 1.53 | -1.06 | -4.5% | 79 | 53.2% | 1.15 | +15.3% |
| `alpha_7145_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 4h | long_only | +9.5% | +13.8% | 3.3% | 1.64 | 2.87 | 0.13 | +0.2% | 84 | 56.0% | 1.60 | +15.5% |
| `alpha_7146_nasdaq_1d_gp_ema20_min2_ltm05_fundz_4_0_3_ls` | NASDAQ | 1d | long_short | -3.0% | -4.2% | 8.8% | -0.33 | 0.00 | -0.59 | -3.0% | 1 | 0.0% | 0.00 | +15.7% |
| `alpha_7147_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 30m | long_short | -19.8% | -26.9% | 25.9% | -2.88 | -4.50 | 0.34 | +0.7% | 139 | 30.2% | 0.58 | +15.3% |
| `alpha_7148_nasdaq_15m_kalman_efficiency_trend_28_8_0_4_3_30_so` | NASDAQ | 15m | short_only | -24.8% | -33.3% | 24.9% | -2.42 | -3.53 | -0.86 | -4.2% | 153 | 26.8% | 0.59 | +15.5% |
| `alpha_7149_nasdaq_5m_gp_ema20_min2_mul_wick_12_w_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.4% |
| `alpha_7150_nasdaq_30m_hurst_variance_regime_4_96_0_16_1_8_lo` | NASDAQ | 30m | long_only | -38.4% | -49.8% | 39.1% | -5.84 | -5.61 | -6.43 | -17.5% | 461 | 31.0% | 0.46 | +15.3% |
| `alpha_7151_nasdaq_15m_comp_heiken_ma_liquidity_dip_in_ls` | NASDAQ | 15m | long_short | -20.0% | -27.1% | 20.0% | -3.64 | -4.95 | -2.00 | -4.8% | 302 | 25.8% | 0.54 | +15.5% |
| `alpha_7152_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | NASDAQ | 1h | short_only | -1.3% | -1.9% | 5.3% | -0.19 | -0.37 | 0.08 | +0.1% | 35 | 45.7% | 0.92 | +15.3% |
| `alpha_7153_nasdaq_4h_kalman_efficiency_trend_40_3_0_25_3_30_lo` | NASDAQ | 4h | long_only | +10.1% | +14.7% | 8.6% | 1.30 | 2.60 | -1.36 | -3.5% | 9 | 55.6% | 2.18 | +15.5% |
| `alpha_7154_nasdaq_15m_liquidity_sweep_reversal_40_0_28_6_so` | NASDAQ | 15m | short_only | -39.5% | -51.1% | 39.7% | -6.95 | -8.07 | -4.13 | -7.7% | 427 | 25.3% | 0.35 | +15.5% |
| `alpha_7155_nasdaq_1h_hurst_variance_regime_8_36_0_16_1_8_ls` | NASDAQ | 1h | long_short | -39.3% | -50.8% | 41.9% | -4.25 | -3.63 | -5.51 | -20.3% | 508 | 34.2% | 0.62 | +15.3% |
| `alpha_7156_nasdaq_4h_gp_ema20_min2_add_fundz_42_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_7157_nasdaq_30m_asymmetric_semivariance_36_0_22_contrarian` | NASDAQ | 30m | short_only | -30.9% | -40.9% | 30.9% | -2.86 | -4.96 | -0.68 | -4.2% | 170 | 40.0% | 0.50 | +15.3% |
| `alpha_7158_nasdaq_5m_comp_heiken_ma_donchian_b_filter_ls` | NASDAQ | 5m | long_short | -90.7% | -96.6% | 90.9% | -15.60 | -18.00 | -11.65 | -46.6% | 2,224 | 20.4% | 0.40 | +15.4% |
| `alpha_7159_nasdaq_1h_kalman_efficiency_trend_28_8_0_4_3_30_lo` | NASDAQ | 1h | long_only | +2.5% | +3.6% | 14.5% | 0.32 | 0.54 | -0.00 | -0.4% | 46 | 39.1% | 1.12 | +15.3% |
| `alpha_7160_nasdaq_1h_gp_ema20_min2_gt05_eff_8_re_0_35_so` | NASDAQ | 1h | short_only | -16.5% | -22.6% | 16.5% | -1.70 | -2.16 | -0.90 | -3.5% | 43 | 25.6% | 0.49 | +15.3% |
| `alpha_7161_nasdaq_4h_hurst_variance_regime_6_36_0_2_2_0_so` | NASDAQ | 4h | short_only | -14.8% | -20.3% | 16.1% | -2.58 | -3.23 | -0.67 | -1.0% | 59 | 30.5% | 0.43 | +15.5% |
| `alpha_7162_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 30m | long_short | -34.2% | -44.8% | 36.5% | -3.87 | -5.66 | -1.15 | -4.8% | 412 | 32.3% | 0.62 | +15.3% |
| `alpha_7163_nasdaq_15m_liquidity_sweep_reversal_24_0_38_10_ls` | NASDAQ | 15m | long_short | -53.5% | -66.4% | 53.8% | -6.41 | -7.24 | -5.30 | -21.2% | 743 | 35.4% | 0.52 | +15.5% |
| `alpha_7164_nasdaq_30m_comp_heiken_ma_liquidity_dip_in_so` | NASDAQ | 30m | short_only | -4.9% | -6.9% | 7.1% | -1.44 | -2.27 | 0.30 | +0.3% | 74 | 27.0% | 0.64 | +15.3% |
| `alpha_7165_nasdaq_5m_kalman_efficiency_trend_12_3_0_4_3_30_ls` | NASDAQ | 5m | long_short | -84.2% | -92.7% | 84.7% | -13.48 | -17.00 | -8.63 | -36.1% | 1,699 | 19.1% | 0.42 | +15.4% |
| `alpha_7166_nasdaq_1d_gp_ema20_min2_sub_ret_8_vsu_0_3_ls` | NASDAQ | 1d | long_short | -2.5% | -3.5% | 10.5% | -0.11 | -1.02 | 1.07 | +5.1% | 3 | 33.3% | 0.70 | +15.7% |
| `alpha_7167_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 4h | short_only | -8.1% | -11.3% | 8.6% | -2.08 | -2.79 | -0.84 | -1.2% | 18 | 27.8% | 0.28 | +15.5% |
| `alpha_7168_nasdaq_30m_kalman_efficiency_trend_18_3_0_4_3_30_lo` | NASDAQ | 30m | long_only | -7.6% | -10.6% | 17.4% | -0.89 | 0.11 | -3.22 | -7.8% | 99 | 28.3% | 0.81 | +15.3% |
| `alpha_7169_nasdaq_15m_gp_ema20_min2_diff4_wick_4_0_3_ls` | NASDAQ | 15m | long_short | -26.2% | -35.1% | 27.3% | -2.52 | -4.07 | -0.17 | -1.2% | 207 | 23.7% | 0.61 | +15.5% |
| `alpha_7170_nasdaq_30m_asymmetric_semivariance_60_0_42_contrarian` | NASDAQ | 30m | long_only | +3.1% | +4.5% | 9.5% | 0.43 | 0.87 | -0.16 | -0.8% | 61 | 50.8% | 1.17 | +15.3% |
| `alpha_7171_nasdaq_15m_comp_hurst_vari_vwap_volum_filter_lo` | NASDAQ | 15m | long_only | -18.6% | -25.3% | 20.4% | -5.58 | -6.34 | -4.20 | -5.2% | 205 | 21.5% | 0.34 | +15.5% |
| `alpha_7172_nasdaq_1h_hurst_variance_regime_8_36_0_2_2_0_ls` | NASDAQ | 1h | long_short | -32.9% | -43.3% | 34.7% | -3.68 | -2.74 | -5.63 | -18.4% | 456 | 34.9% | 0.65 | +15.3% |
| `alpha_7173_nasdaq_5m_gp_ema20_min2_add_fundz_21_0_5_lo` | NASDAQ | 5m | long_only | -1.8% | -2.6% | 2.0% | -1.86 | -1.98 | -2.13 | -1.0% | 13 | 30.8% | 0.21 | +15.4% |
| `alpha_7174_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | long_only | -2.8% | -3.9% | 5.2% | -0.57 | -0.08 | -1.70 | -2.4% | 39 | 51.3% | 0.81 | +15.3% |
| `alpha_7175_nasdaq_4h_hurst_variance_regime_6_48_0_12_1_6_so` | NASDAQ | 4h | short_only | -14.3% | -19.6% | 20.7% | -1.73 | -3.55 | 1.74 | +5.0% | 77 | 31.2% | 0.61 | +15.5% |
| `alpha_7176_xauusd_1d_kalman_efficiency_trend_40_8_0_25_3_30_lo` | XAUUSD | 1d | long_only | +70.4% | +9.3% | 17.8% | 0.70 | 0.36 | 1.17 | +49.4% | 12 | 66.7% | 6.08 | +91.6% |
| `alpha_7177_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 4h | long_short | +15.2% | +2.9% | 12.8% | 0.38 | 0.18 | 0.68 | +11.3% | 159 | 50.3% | 1.21 | +101.9% |
| `alpha_7178_xauusd_4h_gp_ema20_min2_max2_ret_32_w_0_5_lo` | XAUUSD | 4h | long_only | -0.2% | -0.0% | 12.2% | 0.03 | -0.27 | 0.35 | +4.9% | 26 | 46.1% | 1.01 | +101.9% |
| `alpha_7179_xauusd_1d_comp_heiken_ma_liquidity_dip_in_lo` | XAUUSD | 1d | long_only | +14.5% | +2.3% | 11.7% | 0.34 | 0.22 | 0.54 | +11.7% | 16 | 56.2% | 2.71 | +91.6% |
| `alpha_7180_xauusd_1h_kalman_efficiency_trend_28_8_0_4_3_30_so` | XAUUSD | 1h | short_only | +9.3% | +2.3% | 14.7% | 0.26 | 0.07 | 0.49 | +8.5% | 163 | 35.0% | 1.15 | +100.8% |
| `alpha_7181_xauusd_1h_liquidity_sweep_reversal_24_0_38_10_lo` | XAUUSD | 1h | long_only | -29.9% | -8.5% | 38.3% | -0.82 | -0.83 | -1.00 | -18.6% | 545 | 51.4% | 0.79 | +100.8% |
| `alpha_7182_xauusd_1d_hurst_variance_regime_8_48_0_12_1_6_ls` | XAUUSD | 1d | long_short | -33.0% | -6.5% | 36.3% | -0.39 | -0.46 | -0.32 | -13.8% | 133 | 48.1% | 0.75 | +91.6% |
| `alpha_7183_xauusd_4h_asymmetric_semivariance_60_0_42_contrarian` | XAUUSD | 4h | long_short | -28.0% | -6.4% | 39.2% | -0.42 | -0.00 | -1.02 | -26.6% | 92 | 55.4% | 0.72 | +101.9% |
| `alpha_7184_xauusd_30m_gp_ema20_min2_sub_ret_16_ef_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +81.6% |
| `alpha_7185_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_thrust` | XAUUSD | 1d | short_only | -0.6% | -0.1% | 11.9% | 0.01 | -0.14 | 0.11 | +1.1% | 16 | 43.8% | 1.01 | +91.6% |
| `alpha_7186_xauusd_4h_comp_heiken_ma_vwap_volum_dip_in_ls` | XAUUSD | 4h | long_short | -4.2% | -0.9% | 6.1% | -0.33 | -0.17 | -0.55 | -3.7% | 34 | 38.2% | 0.66 | +101.9% |
| `alpha_7187_xauusd_5m_gp_ema20_min2_ret_8_tanh_vo_0_5_lo` | XAUUSD | 5m | long_only | -0.4% | -0.3% | 2.2% | -0.32 | 0.29 | -2.60 | -0.7% | 9 | 33.3% | 0.74 | +10.3% |
| `alpha_7188_xauusd_4h_kalman_efficiency_trend_40_8_0_4_3_30_so` | XAUUSD | 4h | short_only | -17.7% | -3.8% | 34.0% | -0.33 | -0.55 | -0.16 | -5.2% | 53 | 30.2% | 0.69 | +101.9% |
| `alpha_7189_xauusd_30m_comp_kalman_eff_donchian_b_filter_so` | XAUUSD | 30m | short_only | -22.4% | -8.1% | 30.5% | -0.67 | -1.52 | 0.46 | +5.6% | 402 | 31.6% | 0.83 | +81.6% |
| `alpha_7190_xauusd_15m_gp_ema20_min2_max2_ret_16_v_0_3_ls` | XAUUSD | 15m | long_short | -31.0% | -14.0% | 40.5% | -0.82 | -1.24 | 0.06 | -0.4% | 707 | 32.0% | 0.83 | +56.6% |
| `alpha_7191_xauusd_1h_hurst_variance_regime_3_36_0_16_1_8_lo` | XAUUSD | 1h | long_only | -32.8% | -9.5% | 38.4% | -1.08 | -0.46 | -1.92 | -26.7% | 1,679 | 46.2% | 0.83 | +100.8% |
| `alpha_7192_xauusd_1d_liquidity_sweep_reversal_60_0_28_10_ls` | XAUUSD | 1d | long_short | -37.8% | -7.6% | 48.9% | -0.53 | -0.47 | -0.66 | -23.6% | 48 | 43.8% | 0.50 | +91.6% |
| `alpha_7193_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt` | XAUUSD | 1h | long_only | -1.7% | -0.4% | 21.5% | -0.02 | 1.26 | -1.31 | -16.6% | 424 | 65.1% | 0.99 | +100.8% |
| `alpha_7194_xauusd_4h_liquidity_sweep_reversal_24_0_38_10_ls` | XAUUSD | 4h | long_short | -33.8% | -7.9% | 48.9% | -0.64 | -0.32 | -1.23 | -23.8% | 362 | 49.7% | 0.80 | +101.9% |
| `alpha_7195_xauusd_1h_comp_rsi_regime_impulse_ef_agree_so` | XAUUSD | 1h | short_only | -47.2% | -14.8% | 48.4% | -1.54 | -2.19 | -1.24 | -21.9% | 616 | 31.7% | 0.66 | +100.8% |
| `alpha_7196_xauusd_4h_hurst_variance_regime_6_48_0_16_1_8_lo` | XAUUSD | 4h | long_only | -30.8% | -7.1% | 35.3% | -0.80 | -0.46 | -1.32 | -22.1% | 429 | 42.4% | 0.75 | +101.9% |
| `alpha_7197_xauusd_1d_kalman_efficiency_trend_18_8_0_4_3_30_so` | XAUUSD | 1d | short_only | -3.4% | -0.6% | 21.8% | -0.02 | -0.50 | 0.59 | +12.6% | 17 | 35.3% | 0.94 | +91.6% |
| `alpha_7198_xauusd_1h_gp_ema20_min2_ltm05_ret_32_0_3_ls` | XAUUSD | 1h | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +100.8% |
| `alpha_7199_xauusd_4h_asymmetric_semivariance_60_0_32_contrarian` | XAUUSD | 4h | long_only | +16.1% | +3.0% | 19.2% | 0.34 | 0.85 | -0.29 | -7.7% | 64 | 59.4% | 1.39 | +101.9% |
| `alpha_7200_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_thrust` | XAUUSD | 1d | short_only | -7.5% | -1.3% | 12.8% | -0.20 | -0.45 | -0.07 | -2.0% | 15 | 46.7% | 0.69 | +91.6% |
| `alpha_7201_xauusd_30m_comp_kalman_eff_vwap_volum_filter_so` | XAUUSD | 30m | short_only | -20.2% | -7.2% | 22.6% | -0.89 | -1.38 | -0.02 | -0.6% | 617 | 36.3% | 0.82 | +81.6% |
| `alpha_7202_xauusd_15m_gp_ema20_min2_max2_volr_12_0_3_ls` | XAUUSD | 15m | long_short | -46.5% | -22.4% | 47.8% | -1.53 | -1.46 | -1.69 | -22.0% | 1,193 | 31.3% | 0.79 | +56.6% |
| `alpha_7203_xauusd_1h_kalman_efficiency_trend_28_8_0_55_3_30_so` | XAUUSD | 1h | short_only | -5.7% | -1.5% | 17.9% | -0.09 | -0.45 | 0.24 | +3.1% | 144 | 33.3% | 0.94 | +100.8% |
| `alpha_7204_xauusd_1d_hurst_variance_regime_8_48_0_16_1_8_ls` | XAUUSD | 1d | long_short | -21.0% | -3.8% | 30.5% | -0.22 | -0.24 | -0.22 | -9.6% | 127 | 46.5% | 0.84 | +91.6% |
| `alpha_7205_xauusd_5m_gp_sub_ema20_neg_ret_4_min2_0_5_lo` | XAUUSD | 5m | long_only | +0.7% | +0.5% | 5.3% | 0.14 | 0.43 | -0.52 | -0.9% | 403 | 38.2% | 1.04 | +10.3% |
| `alpha_7206_xauusd_1h_liquidity_sweep_reversal_24_0_38_16_lo` | XAUUSD | 1h | long_only | -27.1% | -7.6% | 38.7% | -0.65 | -0.07 | -1.36 | -25.4% | 471 | 51.6% | 0.82 | +100.8% |
| `alpha_7207_xauusd_4h_vwap_volume_dislocation_48_1_6_1_25_thrust` | XAUUSD | 4h | long_short | +4.6% | +0.9% | 16.9% | 0.14 | -0.48 | 1.02 | +22.3% | 389 | 47.6% | 1.05 | +101.9% |
| `alpha_7208_xauusd_4h_kalman_efficiency_trend_40_8_0_55_3_30_so` | XAUUSD | 4h | short_only | -22.5% | -5.0% | 33.7% | -0.47 | -0.48 | -0.55 | -13.1% | 45 | 26.7% | 0.56 | +101.9% |
| `alpha_7209_xauusd_1d_comp_heiken_ma_ibs_revers_dip_in_lo` | XAUUSD | 1d | long_only | +39.8% | +5.7% | 15.2% | 0.70 | 0.81 | 0.60 | +11.7% | 122 | 64.8% | 1.55 | +91.6% |
| `alpha_7210_xauusd_30m_gp_ema20_min2_ret_16_sub_wi_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +81.6% |
| `alpha_7211_xauusd_1d_liquidity_sweep_reversal_60_0_28_16_ls` | XAUUSD | 1d | long_short | -54.0% | -12.1% | 61.3% | -0.76 | -0.46 | -1.21 | -41.7% | 38 | 39.5% | 0.38 | +91.6% |
| `alpha_7212_xauusd_4h_asymmetric_semivariance_24_0_32_contrarian` | XAUUSD | 4h | short_only | -56.6% | -15.4% | 61.7% | -1.13 | -0.97 | -1.43 | -33.8% | 178 | 50.0% | 0.53 | +101.9% |
| `alpha_7213_xauusd_1h_hurst_variance_regime_3_36_0_2_2_0_lo` | XAUUSD | 1h | long_only | -32.8% | -9.5% | 36.4% | -1.27 | -1.20 | -1.52 | -18.8% | 1,239 | 43.0% | 0.78 | +100.8% |
| `alpha_7214_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt` | XAUUSD | 1h | long_short | -23.5% | -6.5% | 32.7% | -0.63 | 0.26 | -1.86 | -27.1% | 911 | 62.8% | 0.88 | +100.8% |
| `alpha_7215_xauusd_1d_gp_ema20_min2_mul_ret_32_vs_0_35_so` | XAUUSD | 1d | short_only | -37.7% | -7.6% | 42.8% | -0.63 | -0.65 | -0.80 | -26.0% | 8 | 0.0% | 0.00 | +91.6% |
| `alpha_7216_xauusd_30m_comp_kalman_eff_liquidity_dip_in_ls` | XAUUSD | 30m | long_short | -17.9% | -6.3% | 20.6% | -0.80 | -0.38 | -1.52 | -12.9% | 329 | 49.5% | 0.80 | +81.6% |
| `alpha_7217_xauusd_4h_hurst_variance_regime_6_48_0_2_2_0_lo` | XAUUSD | 4h | long_only | -33.5% | -7.8% | 37.3% | -0.94 | -0.44 | -1.69 | -26.1% | 365 | 40.0% | 0.68 | +101.9% |
| `alpha_7218_xauusd_4h_liquidity_sweep_reversal_24_0_38_16_ls` | XAUUSD | 4h | long_short | -45.5% | -11.4% | 57.7% | -0.80 | -0.39 | -1.54 | -33.4% | 308 | 52.0% | 0.74 | +101.9% |
| `alpha_7219_xauusd_1d_kalman_efficiency_trend_18_8_0_55_3_30_so` | XAUUSD | 1d | short_only | -6.7% | -1.1% | 19.5% | -0.09 | -0.41 | 0.29 | +5.4% | 15 | 26.7% | 0.81 | +91.6% |
| `alpha_7220_xauusd_1h_comp_asymmetric_liquidity_dip_in_so` | XAUUSD | 1h | short_only | -26.0% | -7.3% | 29.1% | -0.60 | -0.73 | -0.15 | -1.5% | 204 | 43.6% | 0.65 | +100.8% |
| `alpha_7221_xauusd_5m_gp_ema20_add_max2_wick_12_w_0_5_lo` | XAUUSD | 5m | long_only | -2.8% | -1.9% | 2.8% | -1.90 | -1.14 | -4.40 | -1.5% | 64 | 17.2% | 0.36 | +10.3% |
| `alpha_7222_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_thrust` | XAUUSD | 1d | short_only | -9.9% | -1.7% | 16.9% | -0.48 | -0.44 | -0.64 | -6.7% | 12 | 41.7% | 0.45 | +91.6% |
| `alpha_7223_xauusd_15m_gp_ema20_min2_max2_volr_12_0_3_ls` | XAUUSD | 15m | long_short | -24.0% | -10.5% | 25.2% | -2.61 | -3.31 | 0.37 | +0.5% | 346 | 38.1% | 0.55 | +56.6% |
| `alpha_7224_xauusd_4h_asymmetric_semivariance_60_0_42_contrarian` | XAUUSD | 4h | long_only | -8.5% | -1.8% | 21.9% | -0.18 | 0.40 | -1.01 | -15.9% | 41 | 53.7% | 0.82 | +101.9% |
| `alpha_7225_xauusd_1h_kalman_efficiency_trend_40_3_0_25_3_30_so` | XAUUSD | 1h | short_only | -17.3% | -4.6% | 26.2% | -0.44 | -1.09 | 0.10 | +0.5% | 134 | 34.3% | 0.77 | +100.8% |
| `alpha_7226_xauusd_4h_comp_heiken_ma_vwap_volum_dip_in_lo` | XAUUSD | 4h | long_only | -4.9% | -1.0% | 6.5% | -0.44 | -1.10 | -0.51 | -3.1% | 22 | 27.3% | 0.50 | +101.9% |
| `alpha_7227_xauusd_1d_hurst_variance_regime_8_48_0_2_2_0_ls` | XAUUSD | 1d | long_short | -14.9% | -2.6% | 28.7% | -0.16 | -0.14 | -0.19 | -7.6% | 110 | 49.1% | 0.88 | +91.6% |
| `alpha_7228_xauusd_1h_liquidity_sweep_reversal_24_0_28_16_so` | XAUUSD | 1h | short_only | -45.9% | -14.2% | 55.1% | -1.27 | -1.98 | -0.27 | -6.0% | 543 | 47.5% | 0.70 | +100.8% |
| `alpha_7229_xauusd_4h_vwap_volume_dislocation_48_1_6_1_25_thrust` | XAUUSD | 4h | long_short | -8.4% | -1.7% | 24.3% | -0.08 | -0.58 | 0.59 | +13.8% | 335 | 45.7% | 0.97 | +101.9% |
| `alpha_7230_xauusd_30m_gp_sub_ema20_ret_8_min2_gt0_0_5_lo` | XAUUSD | 30m | long_only | +14.6% | +4.6% | 3.4% | 1.17 | 1.72 | -0.15 | -0.6% | 46 | 50.0% | 2.52 | +81.6% |
| `alpha_7231_xauusd_30m_comp_kalman_eff_ibs_revers_dip_in_ls` | XAUUSD | 30m | long_short | -66.3% | -30.3% | 67.2% | -2.85 | -1.92 | -4.41 | -49.2% | 4,119 | 46.7% | 0.75 | +81.6% |
| `alpha_7232_xauusd_1h_hurst_variance_regime_3_48_0_12_1_6_lo` | XAUUSD | 1h | long_only | -33.8% | -9.8% | 45.6% | -0.97 | 0.10 | -2.42 | -34.6% | 2,033 | 48.8% | 0.86 | +100.8% |
| `alpha_7233_xauusd_1d_liquidity_sweep_reversal_60_0_38_6_ls` | XAUUSD | 1d | long_short | -17.3% | -3.1% | 36.8% | -0.26 | -0.25 | -0.31 | -10.2% | 55 | 47.3% | 0.67 | +91.6% |
| `alpha_7234_xauusd_4h_kalman_efficiency_trend_12_8_0_25_3_30_lo` | XAUUSD | 4h | long_only | +24.0% | +4.4% | 25.5% | 0.37 | 0.36 | 0.42 | +9.8% | 143 | 41.3% | 1.25 | +101.9% |
| `alpha_7235_ethusdt_4h_gp_ema20_min2_ema20_fundz_4_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -62.2% |
| `alpha_7236_ethusdt_15m_kalman_efficiency_trend_40_5_0_25_3_30_so` | ETHUSDT | 15m | short_only | +46.5% | +16.8% | 41.3% | 0.59 | 0.45 | 1.04 | +22.7% | 459 | 33.5% | 1.14 | -55.7% |
| `alpha_7237_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 30m | long_only | -45.1% | -18.1% | 51.1% | -1.08 | -0.86 | -1.97 | -19.8% | 357 | 38.7% | 0.77 | -31.9% |
| `alpha_7238_ethusdt_1d_gp_ema20_add_gt05_volr_8_32_0_3_ls` | ETHUSDT | 1d | long_short | +45.7% | +6.5% | 46.9% | 0.35 | 0.14 | 0.78 | +48.3% | 13 | 61.5% | 1.91 | +149.1% |
| `alpha_7239_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_thrust` | ETHUSDT | 1h | short_only | -47.9% | -15.1% | 50.0% | -0.46 | -0.40 | -0.60 | -21.4% | 402 | 38.6% | 0.87 | +25.4% |
| `alpha_7240_ethusdt_5m_comp_asymmetric_impulse_ef_agree_so` | ETHUSDT | 5m | short_only | -88.4% | -76.8% | 88.7% | -4.97 | -5.65 | -3.23 | -31.6% | 1,923 | 29.9% | 0.65 | -37.4% |
| `alpha_7241_ethusdt_30m_kalman_efficiency_trend_12_8_0_25_3_30_lo` | ETHUSDT | 30m | long_only | -3.7% | -1.2% | 48.0% | 0.19 | 0.04 | 0.60 | +15.7% | 647 | 31.4% | 1.05 | -31.9% |
| `alpha_7242_ethusdt_15m_asymmetric_semivariance_24_0_22_momentum` | ETHUSDT | 15m | long_short | -89.5% | -60.0% | 93.0% | -1.25 | -0.59 | -3.04 | -72.8% | 3,460 | 30.7% | 0.90 | -55.7% |
| `alpha_7243_ethusdt_4h_hurst_variance_regime_8_48_0_2_2_0_so` | ETHUSDT | 4h | short_only | -66.2% | -19.5% | 75.3% | -0.56 | -0.65 | -0.33 | -18.2% | 343 | 44.6% | 0.81 | -62.2% |
| `alpha_7244_ethusdt_1h_gp_ema20_min2_diff4_ret_8_l_0_3_ls` | ETHUSDT | 1h | long_short | -76.5% | -30.4% | 84.4% | -0.52 | -1.12 | 0.89 | +44.7% | 681 | 47.1% | 0.89 | +25.4% |
| `alpha_7245_ethusdt_15m_liquidity_sweep_reversal_24_0_38_10_lo` | ETHUSDT | 15m | long_only | -88.6% | -58.6% | 89.9% | -2.48 | -2.57 | -2.26 | -42.0% | 1,414 | 48.9% | 0.72 | -55.7% |
| `alpha_7246_ethusdt_5m_kalman_efficiency_trend_12_5_0_25_3_30_so` | ETHUSDT | 5m | short_only | -83.7% | -70.7% | 86.7% | -3.08 | -3.20 | -2.76 | -35.8% | 2,031 | 25.6% | 0.77 | -37.4% |
| `alpha_7247_ethusdt_30m_gp_ema20_min2_add_wick_12_w_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -31.9% |
| `alpha_7248_ethusdt_15m_comp_hurst_vari_vwap_volum_dip_in_so` | ETHUSDT | 15m | short_only | -79.1% | -47.1% | 79.8% | -2.17 | -2.51 | -1.20 | -19.4% | 837 | 52.5% | 0.67 | -55.7% |
| `alpha_7249_ethusdt_1h_hurst_variance_regime_6_48_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -99.3% | -71.3% | 99.4% | -2.41 | -2.23 | -2.79 | -84.5% | 3,335 | 42.9% | 0.76 | +25.4% |
| `alpha_7250_ethusdt_5m_gp_ema20_min2_add_eff_32_re_0_5_lo` | ETHUSDT | 5m | long_only | +1.2% | +0.8% | 3.4% | 0.44 | -0.73 | 1.68 | +2.1% | 10 | 30.0% | 1.33 | -37.4% |
| `alpha_7251_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_absor` | ETHUSDT | 15m | long_short | -96.9% | -75.8% | 97.1% | -4.46 | -4.24 | -5.38 | -62.3% | 2,792 | 48.5% | 0.66 | -55.7% |
| `alpha_7252_ethusdt_30m_hurst_variance_regime_4_96_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -86.5% | -48.5% | 89.4% | -2.12 | -2.37 | -1.55 | -36.1% | 1,990 | 38.8% | 0.76 | -31.9% |
| `alpha_7253_ethusdt_15m_asymmetric_semivariance_24_0_22_momentum` | ETHUSDT | 15m | short_only | -70.6% | -39.2% | 80.1% | -0.79 | -0.49 | -1.77 | -42.5% | 1,544 | 35.4% | 0.90 | -55.7% |
| `alpha_7254_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 1h | short_only | -33.6% | -9.7% | 36.9% | -0.40 | -0.06 | -1.27 | -27.0% | 303 | 40.9% | 0.87 | +25.4% |
| `alpha_7255_ethusdt_5m_comp_heiken_ma_impulse_ef_agree_ls` | ETHUSDT | 5m | long_short | -99.6% | -97.5% | 99.6% | -8.00 | -8.23 | -7.49 | -79.0% | 5,376 | 30.9% | 0.65 | -37.4% |
| `alpha_7256_ethusdt_30m_kalman_efficiency_trend_12_8_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -12.1% | -4.2% | 49.0% | 0.11 | 0.08 | 0.19 | +0.1% | 571 | 29.9% | 1.03 | -31.9% |
| `alpha_7257_ethusdt_1d_gp_ema20_min2_add_volr_8_32_0_3_ls` | ETHUSDT | 1d | long_short | -70.2% | -18.3% | 83.8% | -0.30 | -0.29 | -0.34 | -36.0% | 18 | 55.6% | 0.71 | +149.1% |
| `alpha_7258_ethusdt_4h_hurst_variance_regime_8_72_0_12_1_6_so` | ETHUSDT | 4h | short_only | -71.9% | -22.4% | 81.8% | -0.57 | -0.69 | -0.27 | -19.5% | 457 | 42.0% | 0.82 | -62.2% |
| `alpha_7259_ethusdt_15m_liquidity_sweep_reversal_24_0_38_16_lo` | ETHUSDT | 15m | long_only | -89.2% | -59.5% | 90.8% | -2.11 | -2.08 | -2.22 | -46.3% | 1,234 | 50.1% | 0.75 | -55.7% |
| `alpha_7260_ethusdt_5m_kalman_efficiency_trend_12_5_0_4_3_30_so` | ETHUSDT | 5m | short_only | -79.6% | -66.0% | 82.5% | -2.81 | -2.85 | -2.74 | -32.0% | 1,675 | 26.2% | 0.77 | -37.4% |
| `alpha_7261_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus` | ETHUSDT | 30m | long_short | -68.7% | -32.0% | 71.4% | -0.64 | -0.62 | -0.71 | -27.1% | 1,896 | 38.2% | 0.93 | -31.9% |
| `alpha_7262_ethusdt_4h_gp_ema20_add_max2_wick_12_w_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -62.2% |
| `alpha_7263_ethusdt_15m_comp_heiken_ma_vwap_volum_dip_in_so` | ETHUSDT | 15m | short_only | -14.1% | -6.0% | 14.5% | -1.29 | -1.11 | -2.17 | -4.8% | 152 | 33.5% | 0.56 | -55.7% |
| `alpha_7264_ethusdt_1h_hurst_variance_regime_6_48_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -98.6% | -65.4% | 98.7% | -2.19 | -1.78 | -3.07 | -84.4% | 2,895 | 42.0% | 0.77 | +25.4% |
| `alpha_7265_ethusdt_15m_asymmetric_semivariance_24_0_22_momentum` | ETHUSDT | 15m | long_only | -70.6% | -39.2% | 79.7% | -0.78 | -0.32 | -2.07 | -51.2% | 1,555 | 33.8% | 0.89 | -55.7% |
| `alpha_7266_ethusdt_1h_gp_ema20_min2_min2_eff_32_w_0_3_ls` | ETHUSDT | 1h | long_short | -51.6% | -16.6% | 76.2% | -0.30 | -0.70 | 0.43 | +11.6% | 343 | 46.1% | 0.91 | +25.4% |
| `alpha_7267_ethusdt_15m_kalman_efficiency_trend_40_5_0_4_3_30_so` | ETHUSDT | 15m | short_only | +50.3% | +18.0% | 35.8% | 0.64 | 0.53 | 0.99 | +19.8% | 362 | 34.0% | 1.17 | -55.7% |
| `alpha_7268_ethusdt_5m_comp_hurst_vari_impulse_ef_agree_lo` | ETHUSDT | 5m | long_only | -79.1% | -65.3% | 79.7% | -8.31 | -7.89 | -9.30 | -41.4% | 1,558 | 24.3% | 0.46 | -37.4% |
| `alpha_7269_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus` | ETHUSDT | 30m | long_short | -73.4% | -35.6% | 80.8% | -1.41 | -2.11 | 0.36 | +5.7% | 1,312 | 39.6% | 0.83 | -31.9% |
| `alpha_7270_ethusdt_15m_hurst_variance_regime_3_36_0_12_1_6_lo` | ETHUSDT | 15m | long_only | -99.7% | -91.2% | 99.8% | -6.98 | -6.99 | -7.05 | -79.6% | 5,525 | 38.6% | 0.62 | -55.7% |
| `alpha_7271_ethusdt_1d_gp_ema20_min2_ema8_wick_4_l_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +149.1% |
| `alpha_7272_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 1h | short_only | -45.5% | -14.1% | 51.6% | -0.54 | -0.05 | -1.76 | -38.9% | 271 | 41.7% | 0.83 | +25.4% |
| `alpha_7273_ethusdt_15m_liquidity_sweep_reversal_24_0_28_16_so` | ETHUSDT | 15m | short_only | -90.6% | -61.7% | 91.1% | -2.11 | -2.26 | -1.71 | -35.7% | 1,311 | 50.1% | 0.73 | -55.7% |
| `alpha_7274_ethusdt_30m_kalman_efficiency_trend_12_8_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -6.1% | -2.1% | 52.0% | 0.15 | 0.07 | 0.37 | +6.7% | 513 | 30.6% | 1.05 | -31.9% |
| `alpha_7275_ethusdt_4h_hurst_variance_regime_8_72_0_16_1_8_so` | ETHUSDT | 4h | short_only | -75.9% | -24.8% | 80.2% | -0.73 | -0.89 | -0.35 | -20.9% | 398 | 40.0% | 0.75 | -62.2% |
| `alpha_7276_ethusdt_5m_gp_ema20_min2_add_wick_1_wi_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -37.4% |
| `alpha_7277_ethusdt_5m_kalman_efficiency_trend_12_5_0_55_3_30_ls` | ETHUSDT | 5m | long_short | -90.7% | -79.9% | 92.7% | -3.01 | -3.01 | -3.00 | -49.6% | 2,825 | 27.5% | 0.80 | -37.4% |
| `alpha_7278_ethusdt_30m_hurst_variance_regime_3_72_0_16_1_8_ls` | ETHUSDT | 30m | long_short | -99.4% | -82.0% | 99.5% | -4.08 | -3.92 | -4.48 | -80.4% | 4,395 | 37.2% | 0.70 | -31.9% |
| `alpha_7279_ethusdt_4h_gp_ema20_mul_add_fundz_21_w_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -62.2% |
| `alpha_7280_ethusdt_15m_comp_rsi_regime_vwap_volum_filter_so` | ETHUSDT | 15m | short_only | -76.0% | -44.0% | 78.6% | -1.69 | -1.72 | -1.63 | -30.0% | 1,936 | 37.0% | 0.85 | -55.7% |
| `alpha_7281_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 1h | short_only | +0.3% | +0.1% | 28.9% | 0.07 | 0.58 | -0.94 | -16.0% | 173 | 41.6% | 1.03 | +25.4% |
| `alpha_7282_ethusdt_15m_asymmetric_semivariance_24_0_22_contraria` | ETHUSDT | 15m | long_short | -99.6% | -89.7% | 99.6% | -3.63 | -4.08 | -2.44 | -64.3% | 3,460 | 56.9% | 0.72 | -55.7% |
| `alpha_7283_ethusdt_30m_gp_ema20_min2_max2_vsurge_1_0_5_lo` | ETHUSDT | 30m | long_only | +9.6% | +3.1% | 1.6% | 0.68 | 0.69 | 1.17 | +8.9% | 3 | 100.0% | 999.00 | -31.9% |
| `alpha_7284_ethusdt_5m_comp_rsi_regime_liquidity_dip_in_ls` | ETHUSDT | 5m | long_short | -88.8% | -77.3% | 89.4% | -7.61 | -7.57 | -7.78 | -52.7% | 1,921 | 30.3% | 0.52 | -37.4% |
| `alpha_7285_ethusdt_15m_liquidity_sweep_reversal_24_0_38_6_so` | ETHUSDT | 15m | short_only | -93.8% | -67.7% | 94.2% | -3.82 | -4.02 | -3.38 | -42.1% | 1,698 | 44.2% | 0.60 | -55.7% |
| `alpha_7286_ethusdt_1h_hurst_variance_regime_6_48_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -97.4% | -60.0% | 97.7% | -2.14 | -1.96 | -2.53 | -74.2% | 2,422 | 41.5% | 0.75 | +25.4% |
| `alpha_7287_ethusdt_30m_kalman_efficiency_trend_18_3_0_25_3_30_lo` | ETHUSDT | 30m | long_only | -29.1% | -10.8% | 57.1% | -0.11 | -0.04 | -0.30 | -13.1% | 476 | 27.1% | 0.98 | -31.9% |
| `alpha_7288_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_absor` | ETHUSDT | 15m | long_only | -82.1% | -50.3% | 83.2% | -2.83 | -2.53 | -4.02 | -41.6% | 1,413 | 50.1% | 0.70 | -55.7% |
| `alpha_7289_ethusdt_1d_gp_ema20_min2_add_wick_12_w_0_35_so` | ETHUSDT | 1d | short_only | -20.7% | -3.8% | 81.8% | 0.16 | -0.27 | 1.62 | +155.9% | 18 | 50.0% | 1.24 | +149.1% |
| `alpha_7290_ethusdt_4h_hurst_variance_regime_8_72_0_2_2_0_so` | ETHUSDT | 4h | short_only | -81.7% | -28.9% | 83.6% | -1.03 | -1.13 | -0.76 | -30.4% | 337 | 38.3% | 0.66 | -62.2% |
| `alpha_7291_ethusdt_5m_kalman_efficiency_trend_12_8_0_25_3_30_ls` | ETHUSDT | 5m | long_short | -98.3% | -93.8% | 98.8% | -4.37 | -4.61 | -3.82 | -65.2% | 4,048 | 25.3% | 0.75 | -37.4% |
| `alpha_7292_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus` | ETHUSDT | 30m | long_only | -34.1% | -13.0% | 41.1% | -0.40 | -0.44 | -0.27 | -7.5% | 928 | 39.2% | 0.93 | -31.9% |
| `alpha_7293_ethusdt_15m_gp_ema20_min2_mul_ret_4_wic_0_3_ls` | ETHUSDT | 15m | long_short | -30.5% | -13.8% | 61.8% | -0.28 | 0.25 | -2.22 | -33.3% | 536 | 42.7% | 0.94 | -55.7% |
| `alpha_7294_ethusdt_5m_comp_asymmetric_vwap_volum_filter_so` | ETHUSDT | 5m | short_only | -90.7% | -80.0% | 91.2% | -6.01 | -5.95 | -6.37 | -46.2% | 2,235 | 31.5% | 0.64 | -37.4% |
| `alpha_7295_ethusdt_30m_hurst_variance_regime_4_96_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -75.8% | -37.6% | 79.7% | -1.81 | -2.26 | -0.81 | -18.9% | 1,513 | 36.8% | 0.77 | -31.9% |
| `alpha_7296_ethusdt_15m_asymmetric_semivariance_24_0_22_contraria` | ETHUSDT | 15m | short_only | -91.8% | -63.8% | 94.1% | -1.85 | -2.18 | -0.98 | -31.1% | 1,555 | 53.6% | 0.76 | -55.7% |
| `alpha_7297_ethusdt_1h_gp_ema20_min2_eff_8_wick_12_0_3_ls` | ETHUSDT | 1h | long_short | -47.4% | -14.8% | 63.7% | -0.25 | -0.67 | 0.56 | +19.4% | 418 | 42.3% | 0.93 | +25.4% |
| `alpha_7298_ethusdt_15m_liquidity_sweep_reversal_40_0_28_6_lo` | ETHUSDT | 15m | long_only | -84.7% | -53.3% | 86.8% | -2.58 | -2.76 | -2.13 | -34.1% | 1,296 | 48.3% | 0.69 | -55.7% |
| `alpha_7299_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 1h | short_only | -7.0% | -1.8% | 36.2% | -0.04 | 0.60 | -1.34 | -25.7% | 163 | 44.8% | 0.99 | +25.4% |
| `alpha_7300_ethusdt_15m_kalman_efficiency_trend_28_3_0_25_3_30_ls` | ETHUSDT | 15m | long_short | +12.1% | +4.8% | 47.7% | 0.35 | 0.21 | 0.75 | +19.6% | 1,022 | 31.9% | 1.05 | -55.7% |
| `alpha_7301_ethusdt_4h_gp_ema20_ret_16_0_5_lo` | ETHUSDT | 4h | long_only | +79.3% | +12.4% | 46.3% | 0.56 | 0.71 | 0.14 | +0.8% | 64 | 34.4% | 1.49 | -62.2% |
| `alpha_7302_ethusdt_1h_hurst_variance_regime_6_72_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -99.5% | -73.2% | 99.6% | -2.64 | -2.49 | -2.97 | -84.5% | 3,093 | 40.9% | 0.74 | +25.4% |
| `alpha_7303_ethusdt_5m_kalman_efficiency_trend_12_5_0_55_3_30_so` | ETHUSDT | 5m | short_only | -64.6% | -50.5% | 69.3% | -1.86 | -1.85 | -1.94 | -23.3% | 1,371 | 28.4% | 0.83 | -37.4% |
| `alpha_7304_ethusdt_15m_comp_heiken_ma_ibs_revers_dip_in_lo` | ETHUSDT | 15m | long_only | -99.4% | -87.5% | 99.4% | -7.19 | -6.02 | -10.97 | -85.1% | 5,491 | 43.7% | 0.61 | -55.7% |
| `alpha_7305_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus` | ETHUSDT | 30m | long_short | -68.6% | -32.0% | 72.2% | -0.91 | -1.10 | -0.40 | -15.0% | 1,217 | 39.0% | 0.88 | -31.9% |
| `alpha_7306_ethusdt_4h_hurst_variance_regime_8_96_0_12_1_6_so` | ETHUSDT | 4h | short_only | -66.3% | -19.6% | 76.0% | -0.46 | -0.42 | -0.58 | -30.9% | 421 | 39.0% | 0.84 | -62.2% |
| `alpha_7307_ethusdt_1d_gp_ema20_min2_fundz_42_volr_0_3_ls` | ETHUSDT | 1d | long_short | -100.0% | -13.6% | 100.0% | -0.02 | 0.02 | -0.31 | -37.4% | 17 | 52.9% | 1.04 | +149.1% |
| `alpha_7308_ethusdt_5m_comp_heiken_ma_impulse_ef_agree_lo` | ETHUSDT | 5m | long_only | -90.6% | -79.9% | 91.9% | -5.18 | -5.37 | -4.86 | -53.4% | 2,654 | 31.5% | 0.67 | -37.4% |
| `alpha_7309_ethusdt_30m_kalman_efficiency_trend_18_3_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -14.9% | -5.2% | 56.2% | 0.01 | 0.27 | -0.62 | -20.8% | 361 | 28.8% | 1.01 | -31.9% |
| `alpha_7310_ethusdt_15m_liquidity_sweep_reversal_24_0_38_10_so` | ETHUSDT | 15m | short_only | -93.3% | -66.7% | 93.7% | -3.11 | -3.31 | -2.61 | -39.7% | 1,436 | 46.3% | 0.64 | -55.7% |
| `alpha_7311_ethusdt_5m_gp_ema20_min2_ema20_ret_4_v_0_5_lo` | ETHUSDT | 5m | long_only | -2.2% | -1.5% | 5.6% | -0.57 | -0.70 | -0.66 | -1.3% | 9 | 22.2% | 0.66 | -37.4% |
| `alpha_7312_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_absor` | ETHUSDT | 15m | long_short | -97.2% | -76.6% | 97.3% | -3.65 | -3.60 | -3.79 | -63.7% | 2,604 | 57.6% | 0.70 | -55.7% |
| `alpha_7313_ethusdt_30m_hurst_variance_regime_3_72_0_2_2_0_ls` | ETHUSDT | 30m | long_short | -96.5% | -67.1% | 97.0% | -3.09 | -2.74 | -4.11 | -68.0% | 3,173 | 35.6% | 0.72 | -31.9% |
| `alpha_7314_ethusdt_1h_gp_ema20_min2_max2_volr_6_2_0_35_so` | ETHUSDT | 1h | short_only | -8.0% | -2.1% | 17.4% | -0.27 | -0.26 | -0.31 | -4.0% | 29 | 41.4% | 0.78 | +25.4% |
| `alpha_7315_nasdaq_4h_gp_ema20_min2_sub_ret_8_ret_0_45_so` | NASDAQ | 4h | short_only | -4.9% | -6.9% | 5.6% | -1.35 | -1.61 | 0.00 | +0.0% | 6 | 33.3% | 0.20 | +15.5% |
| `alpha_7316_nasdaq_1d_gp_ema20_min2_max2_ret_32_v_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_7317_nasdaq_30m_kalman_efficiency_trend_40_8_0_4_3_30_so` | NASDAQ | 30m | short_only | -7.7% | -10.7% | 8.5% | -0.68 | -0.76 | -0.57 | -2.6% | 60 | 33.3% | 0.75 | +15.3% |
| `alpha_7318_nasdaq_15m_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 15m | short_only | -34.1% | -44.8% | 34.6% | -4.69 | -6.52 | -1.20 | -3.6% | 343 | 30.3% | 0.47 | +15.5% |
| `alpha_7319_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 1h | long_short | +5.1% | +7.3% | 2.4% | 1.50 | 0.62 | 3.82 | +3.6% | 23 | 69.6% | 2.21 | +15.3% |
| `alpha_7320_nasdaq_4h_hurst_variance_regime_6_48_0_16_1_8_so` | NASDAQ | 4h | short_only | -14.2% | -19.6% | 19.6% | -2.03 | -3.57 | 1.58 | +3.4% | 73 | 28.8% | 0.56 | +15.5% |
| `alpha_7321_nasdaq_5m_comp_rsi_regime_impulse_ef_agree_lo` | NASDAQ | 5m | long_only | -83.8% | -92.5% | 84.2% | -23.91 | -25.56 | -20.87 | -41.2% | 1,644 | 17.1% | 0.24 | +15.4% |
| `alpha_7322_nasdaq_30m_asymmetric_semivariance_36_0_32_contrarian` | NASDAQ | 30m | short_only | -26.3% | -35.1% | 27.2% | -3.34 | -4.52 | -1.30 | -4.3% | 147 | 36.7% | 0.47 | +15.3% |
| `alpha_7323_nasdaq_1h_gp_ema20_min2_mul_wick_12_w_0_3_ls` | NASDAQ | 1h | long_short | -0.6% | -0.8% | 7.8% | 0.00 | -0.33 | 0.53 | +1.5% | 49 | 53.1% | 0.99 | +15.3% |
| `alpha_7324_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 30m | long_short | -36.1% | -47.0% | 39.4% | -3.53 | -5.29 | -0.96 | -4.9% | 362 | 32.9% | 0.63 | +15.3% |
| `alpha_7325_nasdaq_15m_kalman_efficiency_trend_28_8_0_55_3_30_so` | NASDAQ | 15m | short_only | -18.0% | -24.6% | 20.6% | -1.73 | -3.21 | 0.36 | +1.1% | 132 | 28.0% | 0.66 | +15.5% |
| `alpha_7326_nasdaq_1h_hurst_variance_regime_8_48_0_12_1_6_ls` | NASDAQ | 1h | long_short | -43.8% | -55.9% | 44.3% | -4.57 | -3.55 | -6.47 | -26.7% | 541 | 34.2% | 0.60 | +15.3% |
| `alpha_7327_nasdaq_5m_gp_ema20_min2_eff_32_gt05_w_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.4% |
| `alpha_7328_nasdaq_15m_comp_heiken_ma_vwap_volum_filter_lo` | NASDAQ | 15m | long_only | -41.0% | -52.7% | 43.2% | -6.83 | -8.43 | -4.59 | -12.6% | 543 | 29.5% | 0.46 | +15.5% |
| `alpha_7329_nasdaq_4h_kalman_efficiency_trend_40_3_0_4_3_30_lo` | NASDAQ | 4h | long_only | +7.3% | +10.6% | 8.2% | 1.04 | 2.22 | -2.08 | -4.0% | 7 | 42.9% | 2.03 | +15.5% |
| `alpha_7330_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 4h | short_only | -4.1% | -5.8% | 7.3% | -0.78 | -2.27 | 1.30 | +2.6% | 17 | 29.4% | 0.65 | +15.5% |
| `alpha_7331_nasdaq_30m_comp_heiken_ma_ibs_revers_dip_in_so` | NASDAQ | 30m | short_only | -59.6% | -72.5% | 59.9% | -12.39 | -15.06 | -10.07 | -26.3% | 738 | 32.0% | 0.33 | +15.3% |
| `alpha_7332_nasdaq_5m_kalman_efficiency_trend_12_3_0_55_3_30_ls` | NASDAQ | 5m | long_short | -80.0% | -89.8% | 80.5% | -13.11 | -16.63 | -8.32 | -32.3% | 1,442 | 18.1% | 0.41 | +15.4% |
| `alpha_7333_nasdaq_15m_liquidity_sweep_reversal_40_0_28_16_so` | NASDAQ | 15m | short_only | -33.9% | -44.5% | 34.9% | -4.58 | -6.50 | -0.75 | -2.3% | 286 | 34.3% | 0.48 | +15.5% |
| `alpha_7334_nasdaq_30m_hurst_variance_regime_4_96_0_2_2_0_lo` | NASDAQ | 30m | long_only | -31.0% | -41.0% | 31.8% | -5.15 | -5.57 | -4.61 | -11.5% | 356 | 29.2% | 0.44 | +15.3% |
| `alpha_7335_nasdaq_1d_gp_ema20_min2_wick_4_zs24_f_0_3_ls` | NASDAQ | 1d | long_short | +11.2% | +16.3% | 7.5% | 0.79 | 0.17 | 1.69 | +10.4% | 3 | 100.0% | 999.00 | +15.7% |
| `alpha_7336_nasdaq_30m_asymmetric_semivariance_36_0_42_contrarian` | NASDAQ | 30m | short_only | -23.9% | -32.2% | 24.2% | -3.55 | -3.73 | -3.11 | -7.0% | 135 | 40.0% | 0.44 | +15.3% |
| `alpha_7337_nasdaq_1h_kalman_efficiency_trend_28_8_0_55_3_30_lo` | NASDAQ | 1h | long_only | +0.2% | +0.3% | 15.5% | 0.09 | 0.05 | 0.17 | +0.3% | 41 | 34.1% | 1.03 | +15.3% |
| `alpha_7338_nasdaq_15m_gp_ema20_min2_ema8_ret_32_s_0_3_ls` | NASDAQ | 15m | long_short | -24.0% | -32.3% | 24.5% | -2.34 | -3.41 | -0.71 | -3.4% | 184 | 32.6% | 0.63 | +15.5% |
| `alpha_7339_nasdaq_4h_hurst_variance_regime_6_48_0_2_2_0_so` | NASDAQ | 4h | short_only | -12.1% | -16.8% | 13.9% | -2.08 | -3.02 | -0.47 | -1.1% | 61 | 29.5% | 0.52 | +15.5% |
| `alpha_7340_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 1h | long_short | +3.6% | +5.2% | 3.6% | 0.97 | -0.00 | 3.91 | +3.7% | 23 | 69.6% | 1.64 | +15.3% |
| `alpha_7341_nasdaq_5m_comp_rsi_regime_donchian_b_filter_lo` | NASDAQ | 5m | long_only | -70.3% | -82.1% | 71.7% | -11.05 | -12.62 | -8.47 | -28.2% | 1,219 | 20.8% | 0.40 | +15.4% |
| `alpha_7342_nasdaq_30m_gp_ema20_min2_gt05_volr_6_2_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.3% |
| `alpha_7343_nasdaq_15m_liquidity_sweep_reversal_40_0_38_6_so` | NASDAQ | 15m | short_only | -30.9% | -40.9% | 31.1% | -5.59 | -7.17 | -1.99 | -3.9% | 377 | 24.4% | 0.41 | +15.5% |
| `alpha_7344_nasdaq_1h_hurst_variance_regime_8_48_0_16_1_8_ls` | NASDAQ | 1h | long_short | -39.1% | -50.6% | 40.0% | -4.26 | -3.18 | -6.39 | -22.7% | 491 | 33.4% | 0.60 | +15.3% |
| `alpha_7345_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 4h | short_only | -0.1% | -0.1% | 1.7% | -0.05 | -0.49 | 2.56 | +0.5% | 8 | 37.5% | 0.97 | +15.5% |
| `alpha_7346_nasdaq_5m_kalman_efficiency_trend_12_5_0_25_3_30_ls` | NASDAQ | 5m | long_short | -90.7% | -96.6% | 91.1% | -14.43 | -17.42 | -10.27 | -47.3% | 2,099 | 19.1% | 0.40 | +15.4% |
| `alpha_7347_nasdaq_15m_comp_hurst_vari_liquidity_dip_in_lo` | NASDAQ | 15m | long_only | -28.3% | -37.7% | 30.7% | -4.28 | -3.66 | -5.52 | -14.6% | 345 | 38.3% | 0.52 | +15.5% |
| `alpha_7348_nasdaq_30m_asymmetric_semivariance_60_0_22_contrarian` | NASDAQ | 30m | short_only | -13.5% | -18.6% | 15.9% | -1.19 | -2.57 | 0.31 | +0.9% | 106 | 46.2% | 0.70 | +15.3% |
| `alpha_7349_nasdaq_4h_gp_ema20_min2_add_ret_32_vo_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_7350_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 30m | long_short | -18.1% | -24.7% | 20.6% | -2.99 | -4.28 | -0.46 | -1.1% | 244 | 36.1% | 0.67 | +15.3% |
| `alpha_7351_nasdaq_1d_gp_ema20_min2_neg_ret_32_su_0_3_ls` | NASDAQ | 1d | long_short | -4.5% | -6.3% | 13.3% | -0.28 | -0.44 | -0.06 | -0.8% | 4 | 50.0% | 0.64 | +15.7% |
| `alpha_7352_nasdaq_4h_kalman_efficiency_trend_40_3_0_55_3_30_lo` | NASDAQ | 4h | long_only | +10.1% | +14.7% | 3.6% | 1.97 | 2.95 | -2.26 | -1.9% | 4 | 50.0% | 5.84 | +15.5% |
| `alpha_7353_nasdaq_30m_hurst_variance_regime_6_36_0_12_1_6_lo` | NASDAQ | 30m | long_only | -48.8% | -61.4% | 49.9% | -6.70 | -5.25 | -9.64 | -29.4% | 582 | 34.7% | 0.46 | +15.3% |
| `alpha_7354_nasdaq_5m_comp_asymmetric_vwap_volum_filter_so` | NASDAQ | 5m | short_only | -64.9% | -77.4% | 65.0% | -14.84 | -16.15 | -12.53 | -26.1% | 1,023 | 21.4% | 0.31 | +15.4% |
| `alpha_7355_nasdaq_15m_liquidity_sweep_reversal_40_0_38_10_so` | NASDAQ | 15m | short_only | -27.0% | -36.0% | 28.4% | -3.60 | -5.47 | -0.42 | -1.5% | 313 | 30.0% | 0.52 | +15.5% |
| `alpha_7356_nasdaq_1h_gp_ema20_min2_fundz_21_sub_0_3_ls` | NASDAQ | 1h | long_short | -11.9% | -16.4% | 21.1% | -0.77 | -2.22 | 1.70 | +8.6% | 51 | 37.2% | 0.73 | +15.3% |
| `alpha_7357_nasdaq_1h_kalman_efficiency_trend_40_3_0_25_3_30_lo` | NASDAQ | 1h | long_only | +1.7% | +2.4% | 11.9% | 0.26 | 0.33 | 0.09 | +0.1% | 36 | 33.3% | 1.10 | +15.3% |
| `alpha_7358_nasdaq_4h_hurst_variance_regime_6_72_0_12_1_6_so` | NASDAQ | 4h | short_only | -16.1% | -22.1% | 18.7% | -2.22 | -4.36 | 0.41 | +1.1% | 81 | 35.8% | 0.52 | +15.5% |
| `alpha_7359_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 1h | long_short | -13.1% | -18.0% | 16.9% | -1.74 | -1.38 | -2.53 | -6.1% | 161 | 47.8% | 0.72 | +15.3% |
| `alpha_7360_nasdaq_5m_gp_ema20_min2_diff4_wick_1_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.4% |
| `alpha_7361_nasdaq_30m_asymmetric_semivariance_60_0_32_contrarian` | NASDAQ | 30m | short_only | -6.5% | -9.2% | 13.0% | -0.57 | -2.11 | 1.16 | +4.9% | 90 | 47.8% | 0.82 | +15.3% |
| `alpha_7362_nasdaq_15m_kalman_efficiency_trend_18_3_0_55_3_30_ls` | NASDAQ | 15m | long_short | -22.1% | -29.9% | 28.2% | -1.90 | -3.10 | 0.20 | +0.4% | 303 | 28.1% | 0.76 | +15.5% |
| `alpha_7363_xauusd_1d_kalman_efficiency_trend_40_8_0_4_3_30_lo` | XAUUSD | 1d | long_only | +56.5% | +7.8% | 21.2% | 0.61 | 0.31 | 1.03 | +40.9% | 11 | 54.5% | 4.11 | +91.6% |
| `alpha_7364_xauusd_4h_gp_ema20_min2_sub_ret_32_wi_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +101.9% |
| `alpha_7365_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 4h | long_short | -3.1% | -0.6% | 19.1% | -0.05 | -0.67 | 1.09 | +14.3% | 225 | 50.2% | 0.98 | +101.9% |
| `alpha_7366_xauusd_1d_comp_rsi_regime_vwap_volum_filter_so` | XAUUSD | 1d | short_only | +1.8% | +0.3% | 15.0% | 0.08 | -0.30 | 0.54 | +9.1% | 35 | 42.9% | 1.08 | +91.6% |
| `alpha_7367_xauusd_1h_liquidity_sweep_reversal_40_0_28_6_lo` | XAUUSD | 1h | long_only | -23.7% | -6.6% | 30.3% | -0.83 | -0.47 | -1.34 | -17.7% | 506 | 47.0% | 0.79 | +100.8% |
| `alpha_7368_xauusd_4h_kalman_efficiency_trend_28_5_0_55_3_30_ls` | XAUUSD | 4h | long_short | +38.6% | +6.8% | 21.9% | 0.52 | 0.58 | 0.50 | +13.3% | 104 | 41.4% | 1.50 | +101.9% |
| `alpha_7369_xauusd_30m_gp_ema20_min2_gt05_ret_32_m_0_5_lo` | XAUUSD | 30m | long_only | +0.7% | +0.2% | 0.2% | 0.58 | 0.69 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +81.6% |
| `alpha_7370_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_thrust` | XAUUSD | 1d | short_only | -10.4% | -1.8% | 14.6% | -0.38 | -0.49 | -0.37 | -5.1% | 10 | 30.0% | 0.37 | +91.6% |
| `alpha_7371_xauusd_1d_hurst_variance_regime_8_72_0_12_1_6_ls` | XAUUSD | 1d | long_short | -20.0% | -3.6% | 31.6% | -0.21 | -0.52 | 0.23 | +4.7% | 124 | 46.8% | 0.85 | +91.6% |
| `alpha_7372_xauusd_1h_comp_hurst_vari_impulse_ef_agree_lo` | XAUUSD | 1h | long_only | -14.7% | -3.9% | 16.5% | -1.13 | -0.94 | -1.50 | -9.0% | 310 | 39.0% | 0.68 | +100.8% |
| `alpha_7373_xauusd_4h_asymmetric_semivariance_24_0_42_contrarian` | XAUUSD | 4h | short_only | -51.7% | -13.6% | 56.6% | -1.10 | -0.93 | -1.43 | -31.0% | 167 | 46.1% | 0.49 | +101.9% |
| `alpha_7374_xauusd_15m_gp_ema20_min2_sub_wick_4_wi_0_3_ls` | XAUUSD | 15m | long_short | -18.9% | -8.2% | 35.6% | -0.47 | -0.93 | 0.55 | +5.8% | 628 | 31.4% | 0.89 | +56.6% |
| `alpha_7375_xauusd_1h_kalman_efficiency_trend_40_3_0_4_3_30_so` | XAUUSD | 1h | short_only | -16.5% | -4.4% | 22.5% | -0.45 | -0.75 | -0.26 | -5.4% | 99 | 37.4% | 0.74 | +100.8% |
| `alpha_7376_xauusd_30m_comp_asymmetric_liquidity_dip_in_lo` | XAUUSD | 30m | long_only | -1.1% | -0.4% | 9.6% | -0.03 | -0.06 | 0.02 | -0.1% | 277 | 49.5% | 0.99 | +81.6% |
| `alpha_7377_xauusd_5m_gp_ema20_min2_add_ret_8_wic_0_5_lo` | XAUUSD | 5m | long_only | -4.9% | -3.3% | 5.0% | -1.66 | -0.90 | -4.88 | -2.8% | 171 | 23.4% | 0.61 | +10.3% |
| `alpha_7378_xauusd_4h_liquidity_sweep_reversal_40_0_28_6_ls` | XAUUSD | 4h | long_short | -21.2% | -4.7% | 31.4% | -0.46 | -0.49 | -0.39 | -7.0% | 351 | 48.1% | 0.84 | +101.9% |
| `alpha_7379_xauusd_1h_hurst_variance_regime_3_48_0_16_1_8_lo` | XAUUSD | 1h | long_only | -26.7% | -7.5% | 34.6% | -0.86 | -0.22 | -1.72 | -23.4% | 1,559 | 48.1% | 0.86 | +100.8% |
| `alpha_7380_xauusd_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt` | XAUUSD | 1h | long_short | -6.9% | -1.8% | 9.8% | -0.39 | 0.04 | -1.18 | -7.1% | 300 | 57.3% | 0.88 | +100.8% |
| `alpha_7381_xauusd_1d_liquidity_sweep_reversal_60_0_38_10_ls` | XAUUSD | 1d | long_short | -28.8% | -5.5% | 45.4% | -0.38 | -0.22 | -0.61 | -21.8% | 45 | 46.7% | 0.57 | +91.6% |
| `alpha_7382_xauusd_4h_comp_kalman_eff_liquidity_dip_in_so` | XAUUSD | 4h | short_only | -8.7% | -1.8% | 12.2% | -0.61 | -0.64 | -0.55 | -2.6% | 21 | 38.1% | 0.40 | +101.9% |
| `alpha_7383_xauusd_4h_hurst_variance_regime_6_72_0_12_1_6_lo` | XAUUSD | 4h | long_only | -27.0% | -6.1% | 28.8% | -0.70 | -0.52 | -1.01 | -15.9% | 480 | 40.4% | 0.78 | +101.9% |
| `alpha_7384_xauusd_1d_kalman_efficiency_trend_28_3_0_25_3_30_so` | XAUUSD | 1d | short_only | -22.4% | -4.1% | 35.0% | -0.47 | -1.37 | 0.42 | +8.2% | 16 | 12.5% | 0.37 | +91.6% |
| `alpha_7385_xauusd_1d_gp_ema20_min2_diff4_volr_6_0_3_ls` | XAUUSD | 1d | long_short | +2.4% | +0.4% | 3.9% | 0.17 | 0.20 | 0.00 | +0.0% | 3 | 66.7% | 3.90 | +91.6% |
| `alpha_7386_xauusd_4h_asymmetric_semivariance_36_0_22_contrarian` | XAUUSD | 4h | short_only | -52.9% | -14.0% | 61.2% | -0.95 | -1.26 | -0.60 | -18.5% | 128 | 53.9% | 0.52 | +101.9% |
| `alpha_7387_xauusd_1h_gp_ema20_min2_eff_8_gt05_wi_0_3_ls` | XAUUSD | 1h | long_short | -8.4% | -2.2% | 24.8% | -0.14 | -1.16 | 0.91 | +18.4% | 325 | 43.1% | 0.96 | +100.8% |
| `alpha_7388_xauusd_30m_comp_kalman_eff_liquidity_dip_in_lo` | XAUUSD | 30m | long_only | +1.7% | +0.6% | 9.1% | 0.13 | 0.34 | -0.18 | -1.5% | 191 | 52.4% | 1.05 | +81.6% |
| `alpha_7389_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | XAUUSD | 1d | short_only | -3.0% | -0.5% | 5.6% | -0.26 | -0.73 | 0.19 | +0.9% | 6 | 50.0% | 0.24 | +91.6% |
| `alpha_7390_xauusd_1h_kalman_efficiency_trend_40_3_0_55_3_30_so` | XAUUSD | 1h | short_only | -9.7% | -2.5% | 17.0% | -0.29 | -0.66 | -0.01 | -1.0% | 70 | 37.1% | 0.78 | +100.8% |
| `alpha_7391_xauusd_5m_gp_ema20_min2_sub_volr_6_24_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +10.3% |
| `alpha_7392_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 4h | long_short | -11.8% | -2.5% | 27.5% | -0.22 | -0.59 | 0.31 | +4.8% | 202 | 46.5% | 0.91 | +101.9% |
| `alpha_7393_xauusd_1h_liquidity_sweep_reversal_40_0_28_10_lo` | XAUUSD | 1h | long_only | -30.6% | -8.7% | 40.0% | -0.94 | -0.73 | -1.32 | -21.2% | 440 | 52.3% | 0.76 | +100.8% |
| `alpha_7394_xauusd_1d_hurst_variance_regime_8_72_0_16_1_8_ls` | XAUUSD | 1d | long_short | -29.6% | -5.7% | 34.2% | -0.42 | -0.62 | -0.14 | -6.1% | 103 | 43.7% | 0.75 | +91.6% |
| `alpha_7395_xauusd_15m_gp_ema20_min2_gt05_volr_8_3_0_35_so` | XAUUSD | 15m | short_only | -2.9% | -1.2% | 3.1% | -1.03 | -1.24 | 0.00 | +0.0% | 25 | 40.0% | 0.42 | +56.6% |
| `alpha_7396_xauusd_4h_kalman_efficiency_trend_12_8_0_4_3_30_lo` | XAUUSD | 4h | long_only | +13.4% | +2.6% | 26.8% | 0.25 | 0.24 | 0.29 | +5.7% | 131 | 39.7% | 1.17 | +101.9% |
| `alpha_7397_xauusd_1d_comp_hurst_vari_impulse_ef_agree_so` | XAUUSD | 1d | short_only | -5.0% | -0.9% | 10.2% | -0.19 | 0.40 | -0.63 | -7.8% | 19 | 26.3% | 0.66 | +91.6% |
| `alpha_7398_xauusd_1h_hurst_variance_regime_3_48_0_2_2_0_lo` | XAUUSD | 1h | long_only | -25.8% | -7.2% | 33.0% | -0.99 | -0.27 | -1.98 | -22.4% | 1,141 | 45.8% | 0.82 | +100.8% |
| `alpha_7399_xauusd_4h_liquidity_sweep_reversal_40_0_28_10_ls` | XAUUSD | 4h | long_short | -12.0% | -2.5% | 32.7% | -0.16 | -0.31 | 0.07 | -0.0% | 305 | 49.5% | 0.93 | +101.9% |
| `alpha_7400_xauusd_30m_gp_ema20_min2_add_ret_32_vo_0_5_lo` | XAUUSD | 30m | long_only | +17.7% | +5.6% | 2.7% | 1.49 | 1.64 | 1.15 | +4.1% | 38 | 60.5% | 3.71 | +81.6% |
| `alpha_7401_xauusd_4h_asymmetric_semivariance_36_0_32_contrarian` | XAUUSD | 4h | short_only | -46.4% | -11.7% | 56.4% | -0.88 | -1.17 | -0.49 | -14.1% | 120 | 50.0% | 0.54 | +101.9% |
| `alpha_7402_xauusd_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt` | XAUUSD | 1h | long_short | -2.8% | -0.7% | 14.0% | -0.10 | 0.26 | -0.70 | -6.0% | 296 | 64.5% | 0.97 | +100.8% |
| `alpha_7403_xauusd_30m_comp_asymmetric_liquidity_dip_in_ls` | XAUUSD | 30m | long_short | -21.2% | -7.6% | 27.3% | -0.87 | -1.36 | -0.16 | -2.1% | 567 | 46.6% | 0.83 | +81.6% |
| `alpha_7404_xauusd_1d_liquidity_sweep_reversal_60_0_38_16_ls` | XAUUSD | 1d | long_short | -47.4% | -10.2% | 57.6% | -0.65 | -0.26 | -1.17 | -40.0% | 38 | 36.8% | 0.40 | +91.6% |
| `alpha_7405_xauusd_4h_hurst_variance_regime_6_72_0_16_1_8_lo` | XAUUSD | 4h | long_only | -23.7% | -5.3% | 25.5% | -0.69 | -0.58 | -0.89 | -12.4% | 390 | 39.0% | 0.76 | +101.9% |
| `alpha_7406_xauusd_1d_kalman_efficiency_trend_28_3_0_4_3_30_so` | XAUUSD | 1d | short_only | -14.2% | -2.5% | 26.7% | -0.30 | -1.18 | 0.35 | +6.6% | 10 | 20.0% | 0.49 | +91.6% |
| `alpha_7407_xauusd_1h_comp_asymmetric_ibs_revers_dip_in_so` | XAUUSD | 1h | short_only | -21.5% | -5.9% | 24.9% | -0.65 | -1.01 | -0.35 | -6.2% | 1,395 | 50.2% | 0.88 | +100.8% |
| `alpha_7408_xauusd_5m_gp_ema20_min2_sub_volr_12_4_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +10.3% |
| `alpha_7409_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | XAUUSD | 1d | short_only | -6.0% | -1.0% | 10.4% | -0.34 | -0.33 | -0.40 | -3.3% | 5 | 40.0% | 0.26 | +91.6% |
| `alpha_7410_xauusd_15m_gp_ema20_min2_ema8_eff_8_su_0_3_ls` | XAUUSD | 15m | long_short | -32.9% | -15.0% | 38.8% | -1.27 | -2.06 | 0.55 | +4.5% | 669 | 35.9% | 0.75 | +56.6% |
| `alpha_7411_ethusdt_4h_gp_ema20_min2_max2_ret_16_v_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.0% |
| `alpha_7412_ethusdt_15m_kalman_efficiency_trend_40_5_0_55_3_30_so` | ETHUSDT | 15m | short_only | +8.7% | +3.4% | 43.6% | 0.27 | 0.24 | 0.37 | +4.9% | 309 | 33.3% | 1.08 | -54.3% |
| `alpha_7413_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus` | ETHUSDT | 30m | long_only | +6.0% | +1.9% | 35.8% | 0.21 | 0.35 | -0.22 | -7.2% | 775 | 42.2% | 1.04 | -29.7% |
| `alpha_7414_ethusdt_1d_gp_ema20_min2_gt05_volr_6_2_0_3_ls` | ETHUSDT | 1d | long_short | -62.4% | -15.1% | 70.3% | -0.35 | -0.25 | -0.72 | -30.2% | 14 | 64.3% | 0.58 | +157.0% |
| `alpha_7415_ethusdt_5m_kalman_efficiency_trend_12_8_0_25_3_30_so` | ETHUSDT | 5m | short_only | -88.5% | -76.9% | 89.8% | -3.44 | -3.44 | -3.44 | -44.7% | 2,028 | 25.2% | 0.74 | -35.4% |
| `alpha_7416_ethusdt_15m_asymmetric_semivariance_24_0_32_momentum` | ETHUSDT | 15m | long_only | -65.2% | -34.8% | 75.0% | -0.75 | -0.37 | -1.74 | -44.6% | 1,409 | 33.5% | 0.90 | -54.3% |
| `alpha_7417_ethusdt_1h_gp_ema20_min2_gt05_volr_6_2_0_3_ls` | ETHUSDT | 1h | long_short | -32.4% | -9.3% | 34.7% | -0.80 | -0.85 | -0.67 | -9.2% | 125 | 36.8% | 0.63 | +29.4% |
| `alpha_7418_ethusdt_5m_comp_rsi_regime_vwap_volum_dip_in_so` | ETHUSDT | 5m | short_only | -1.6% | -1.1% | 2.2% | -1.35 | -1.51 | -0.88 | -0.2% | 6 | 16.7% | 0.08 | -35.4% |
| `alpha_7419_ethusdt_4h_hurst_variance_regime_8_96_0_16_1_8_so` | ETHUSDT | 4h | short_only | -62.9% | -18.0% | 76.0% | -0.49 | 0.01 | -1.82 | -56.3% | 342 | 38.0% | 0.82 | -61.0% |
| `alpha_7420_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1h | long_only | -34.6% | -10.1% | 41.1% | -0.88 | -1.12 | -0.21 | -3.1% | 87 | 52.9% | 0.59 | +29.4% |
| `alpha_7421_ethusdt_30m_kalman_efficiency_trend_18_3_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -17.8% | -6.3% | 55.4% | -0.04 | 0.31 | -0.94 | -26.1% | 288 | 31.2% | 1.00 | -29.7% |
| `alpha_7422_ethusdt_15m_liquidity_sweep_reversal_24_0_28_16_ls` | ETHUSDT | 15m | long_short | -99.1% | -85.2% | 99.2% | -3.32 | -3.66 | -2.42 | -59.6% | 2,689 | 53.6% | 0.74 | -54.3% |
| `alpha_7423_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_so` | ETHUSDT | 15m | short_only | -26.9% | -11.9% | 33.1% | -0.63 | -0.59 | -0.87 | -7.3% | 280 | 43.9% | 0.84 | -54.3% |
| `alpha_7424_ethusdt_1h_hurst_variance_regime_6_72_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -98.5% | -65.0% | 98.8% | -2.28 | -1.86 | -3.18 | -83.7% | 2,603 | 40.4% | 0.74 | +29.4% |
| `alpha_7425_ethusdt_30m_gp_ema20_min2_ltm05_eff_8_w_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -29.7% |
| `alpha_7426_ethusdt_5m_gp_ema20_min2_max2_volr_12_0_5_lo` | ETHUSDT | 5m | long_only | +0.5% | +0.3% | 8.5% | 0.08 | 0.21 | -0.30 | -0.8% | 24 | 45.8% | 1.06 | -35.4% |
| `alpha_7427_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_absor` | ETHUSDT | 15m | long_short | -59.6% | -30.8% | 60.3% | -1.95 | -1.43 | -3.58 | -33.2% | 791 | 50.8% | 0.71 | -54.3% |
| `alpha_7428_ethusdt_30m_hurst_variance_regime_3_36_0_2_2_0_so` | ETHUSDT | 30m | short_only | -93.0% | -58.7% | 93.3% | -3.45 | -3.32 | -3.79 | -55.9% | 2,185 | 37.4% | 0.67 | -29.7% |
| `alpha_7429_ethusdt_15m_asymmetric_semivariance_24_0_32_momentum` | ETHUSDT | 15m | long_short | -88.5% | -58.4% | 92.3% | -1.26 | -0.69 | -2.89 | -68.4% | 2,953 | 31.9% | 0.89 | -54.3% |
| `alpha_7430_ethusdt_5m_kalman_efficiency_trend_12_8_0_4_3_30_so` | ETHUSDT | 5m | short_only | -83.6% | -70.5% | 84.9% | -2.97 | -2.77 | -3.58 | -42.5% | 1,738 | 25.7% | 0.76 | -35.4% |
| `alpha_7431_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus` | ETHUSDT | 30m | long_only | -16.2% | -5.7% | 33.9% | -0.19 | -0.53 | 0.72 | +11.1% | 590 | 44.2% | 0.96 | -29.7% |
| `alpha_7432_ethusdt_1d_gp_ema20_min2_sub_ret_8_vol_0_3_ls` | ETHUSDT | 1d | long_short | -10.4% | -1.8% | 59.0% | 0.13 | -0.21 | 1.22 | +73.3% | 15 | 53.3% | 1.08 | +157.0% |
| `alpha_7433_ethusdt_5m_comp_rsi_regime_impulse_ef_agree_so` | ETHUSDT | 5m | short_only | -97.3% | -91.3% | 97.4% | -7.44 | -7.42 | -7.54 | -63.5% | 3,161 | 27.4% | 0.60 | -35.4% |
| `alpha_7434_ethusdt_4h_hurst_variance_regime_8_96_0_2_2_0_so` | ETHUSDT | 4h | short_only | -58.3% | -16.0% | 76.0% | -0.46 | 0.06 | -1.84 | -54.3% | 284 | 37.3% | 0.82 | -61.0% |
| `alpha_7435_ethusdt_15m_liquidity_sweep_reversal_40_0_28_10_lo` | ETHUSDT | 15m | long_only | -76.3% | -44.3% | 80.0% | -1.70 | -1.93 | -1.10 | -23.6% | 1,121 | 51.2% | 0.78 | -54.3% |
| `alpha_7436_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 1h | long_short | -72.9% | -27.9% | 76.2% | -1.49 | -1.59 | -1.26 | -28.6% | 499 | 49.5% | 0.67 | +29.4% |
| `alpha_7437_ethusdt_30m_kalman_efficiency_trend_18_5_0_25_3_30_lo` | ETHUSDT | 30m | long_only | -14.7% | -5.1% | 52.5% | 0.07 | 0.03 | 0.17 | -0.0% | 509 | 29.1% | 1.02 | -29.7% |
| `alpha_7438_ethusdt_4h_gp_ema20_min2_sub_fundz_9_v_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.0% |
| `alpha_7439_ethusdt_15m_comp_kalman_eff_ibs_revers_dip_in_so` | ETHUSDT | 15m | short_only | -93.7% | -67.5% | 94.4% | -4.29 | -3.55 | -7.00 | -63.6% | 3,459 | 47.4% | 0.71 | -54.3% |
| `alpha_7440_ethusdt_1h_hurst_variance_regime_6_72_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -98.4% | -64.5% | 98.6% | -2.46 | -2.14 | -3.18 | -80.6% | 2,121 | 39.3% | 0.70 | +29.4% |
| `alpha_7441_ethusdt_15m_kalman_efficiency_trend_40_8_0_25_3_30_so` | ETHUSDT | 15m | short_only | +28.0% | +10.6% | 43.5% | 0.45 | 0.28 | 0.97 | +21.9% | 496 | 31.2% | 1.10 | -54.3% |
| `alpha_7442_ethusdt_1h_gp_ema20_min2_fundz_9_sub_r_0_3_ls` | ETHUSDT | 1h | long_short | -83.6% | -36.3% | 88.7% | -0.60 | -1.12 | 0.51 | +16.7% | 386 | 39.9% | 0.83 | +29.4% |
| `alpha_7443_ethusdt_15m_asymmetric_semivariance_24_0_42_momentum` | ETHUSDT | 15m | long_only | -52.8% | -26.2% | 67.2% | -0.56 | -0.21 | -1.42 | -37.3% | 1,170 | 34.6% | 0.92 | -54.3% |
| `alpha_7444_ethusdt_5m_comp_rsi_regime_donchian_b_filter_so` | ETHUSDT | 5m | short_only | -94.1% | -85.2% | 94.8% | -4.98 | -5.20 | -4.43 | -50.3% | 2,312 | 25.0% | 0.68 | -35.4% |
| `alpha_7445_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 30m | long_short | -53.8% | -22.6% | 65.9% | -1.10 | -1.53 | 0.11 | +0.3% | 672 | 39.6% | 0.82 | -29.7% |
| `alpha_7446_ethusdt_15m_hurst_variance_regime_3_36_0_16_1_8_lo` | ETHUSDT | 15m | long_only | -99.5% | -88.2% | 99.5% | -6.64 | -6.71 | -6.51 | -75.4% | 4,409 | 37.0% | 0.59 | -54.3% |
| `alpha_7447_ethusdt_1d_gp_ema20_min2_wick_4_zs24_v_0_3_ls` | ETHUSDT | 1d | long_short | -82.9% | -25.5% | 93.7% | -0.09 | -0.29 | 0.31 | -7.5% | 27 | 59.3% | 0.75 | +157.0% |
| `alpha_7448_ethusdt_15m_liquidity_sweep_reversal_24_0_38_16_so` | ETHUSDT | 15m | short_only | -90.5% | -61.5% | 91.2% | -2.21 | -2.41 | -1.66 | -32.4% | 1,216 | 49.8% | 0.71 | -54.3% |
| `alpha_7449_ethusdt_5m_kalman_efficiency_trend_12_8_0_55_3_30_so` | ETHUSDT | 5m | short_only | -78.8% | -64.9% | 80.7% | -2.60 | -2.52 | -2.90 | -34.6% | 1,504 | 26.7% | 0.77 | -35.4% |
| `alpha_7450_ethusdt_30m_hurst_variance_regime_6_36_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -97.5% | -70.5% | 97.8% | -2.87 | -2.75 | -3.15 | -69.5% | 2,670 | 41.6% | 0.72 | -29.7% |
| `alpha_7451_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 1h | long_short | -68.0% | -24.8% | 75.8% | -0.96 | -1.03 | -0.85 | -30.3% | 487 | 56.1% | 0.77 | +29.4% |
| `alpha_7452_ethusdt_4h_gp_ema20_min2_ema8_ret_16_l_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.0% |
| `alpha_7453_ethusdt_30m_kalman_efficiency_trend_18_5_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -16.1% | -5.7% | 58.6% | 0.03 | 0.18 | -0.37 | -15.2% | 428 | 26.9% | 1.02 | -29.7% |
| `alpha_7454_ethusdt_5m_gp_ema20_add_gt05_volr_8_32_0_45_so` | ETHUSDT | 5m | short_only | -28.4% | -20.2% | 30.0% | -1.59 | -1.13 | -2.68 | -15.3% | 249 | 36.5% | 0.68 | -35.4% |
| `alpha_7455_ethusdt_15m_asymmetric_semivariance_24_0_42_momentum` | ETHUSDT | 15m | long_short | -79.7% | -47.6% | 86.4% | -0.89 | -0.27 | -2.63 | -64.3% | 2,415 | 33.8% | 0.91 | -54.3% |
| `alpha_7456_ethusdt_5m_comp_kalman_eff_vwap_volum_filter_so` | ETHUSDT | 5m | short_only | -93.2% | -83.8% | 93.5% | -6.61 | -6.53 | -6.95 | -51.6% | 2,436 | 31.8% | 0.62 | -35.4% |
| `alpha_7457_ethusdt_1h_hurst_variance_regime_6_96_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -98.8% | -67.1% | 99.0% | -2.14 | -2.24 | -1.90 | -70.7% | 2,921 | 41.3% | 0.77 | +29.4% |
| `alpha_7458_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_absor` | ETHUSDT | 15m | long_only | -81.9% | -50.0% | 83.6% | -2.26 | -2.13 | -2.63 | -41.6% | 1,324 | 59.6% | 0.73 | -54.3% |
| `alpha_7459_ethusdt_30m_gp_ema20_min2_mul_ret_4_vsu_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -29.7% |
| `alpha_7460_ethusdt_15m_liquidity_sweep_reversal_40_0_28_6_so` | ETHUSDT | 15m | short_only | -89.9% | -60.6% | 90.4% | -3.27 | -3.50 | -2.69 | -35.5% | 1,419 | 47.2% | 0.62 | -54.3% |
| `alpha_7461_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 1h | long_short | -31.1% | -8.9% | 36.5% | -0.91 | -0.70 | -1.50 | -14.7% | 169 | 50.3% | 0.67 | +29.4% |
| `alpha_7462_ethusdt_15m_comp_hurst_vari_impulse_ef_agree_so` | ETHUSDT | 15m | short_only | -59.1% | -30.5% | 60.8% | -1.91 | -1.39 | -4.46 | -30.7% | 905 | 31.5% | 0.72 | -54.3% |
| `alpha_7463_ethusdt_5m_kalman_efficiency_trend_18_3_0_25_3_30_so` | ETHUSDT | 5m | short_only | -69.2% | -54.9% | 71.9% | -2.14 | -2.20 | -2.02 | -23.5% | 1,371 | 27.7% | 0.81 | -35.4% |
| `alpha_7464_ethusdt_1d_gp_ema20_min2_wick_1_zs24_f_0_3_ls` | ETHUSDT | 1d | long_short | -98.8% | -51.9% | 99.9% | 0.27 | -0.09 | 0.91 | -9.3% | 28 | 39.3% | 0.42 | +157.0% |
| `alpha_7465_ethusdt_30m_hurst_variance_regime_6_36_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -95.3% | -63.7% | 95.9% | -2.42 | -2.19 | -2.95 | -67.2% | 2,366 | 40.6% | 0.73 | -29.7% |
| `alpha_7466_ethusdt_30m_kalman_efficiency_trend_18_5_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -17.3% | -6.1% | 60.9% | -0.01 | 0.22 | -0.62 | -20.2% | 354 | 30.5% | 1.01 | -29.7% |
| `alpha_7467_ethusdt_15m_asymmetric_semivariance_36_0_22_momentum` | ETHUSDT | 15m | long_short | -76.5% | -44.4% | 82.8% | -0.66 | -0.31 | -1.74 | -51.7% | 2,299 | 32.3% | 0.93 | -54.3% |
| `alpha_7468_ethusdt_4h_gp_ema20_min2_neg_vsurge_20_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.0% |
| `alpha_7469_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 30m | long_short | -62.1% | -27.6% | 68.0% | -1.12 | -1.42 | -0.31 | -8.3% | 659 | 38.7% | 0.82 | -29.7% |
| `alpha_7470_ethusdt_5m_comp_asymmetric_liquidity_dip_in_so` | ETHUSDT | 5m | short_only | -50.2% | -37.6% | 53.1% | -2.46 | -2.47 | -2.47 | -16.3% | 858 | 42.2% | 0.72 | -35.4% |
| `alpha_7471_ethusdt_1h_hurst_variance_regime_6_96_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -98.3% | -63.8% | 98.5% | -2.22 | -2.11 | -2.46 | -75.2% | 2,389 | 39.2% | 0.74 | +29.4% |
| `alpha_7472_ethusdt_15m_liquidity_sweep_reversal_40_0_28_10_so` | ETHUSDT | 15m | short_only | -88.4% | -58.3% | 88.9% | -2.64 | -2.73 | -2.47 | -35.9% | 1,195 | 47.0% | 0.66 | -54.3% |
| `alpha_7473_ethusdt_1h_gp_ema20_min2_mul_volr_12_4_0_3_ls` | ETHUSDT | 1h | long_short | -4.6% | -1.2% | 18.2% | -0.14 | 0.36 | -0.79 | -9.2% | 72 | 43.1% | 0.92 | +29.4% |
| `alpha_7474_ethusdt_15m_kalman_efficiency_trend_40_8_0_4_3_30_so` | ETHUSDT | 15m | short_only | +63.9% | +22.2% | 37.6% | 0.71 | 0.64 | 0.98 | +20.2% | 404 | 33.9% | 1.18 | -54.3% |
| `alpha_7475_ethusdt_15m_hurst_variance_regime_3_36_0_2_2_0_lo` | ETHUSDT | 15m | long_only | -98.4% | -81.1% | 98.4% | -5.78 | -5.87 | -5.64 | -64.4% | 3,405 | 35.8% | 0.58 | -54.3% |
| `alpha_7476_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 1h | long_only | -40.4% | -12.1% | 57.3% | -0.47 | -0.62 | -0.12 | -5.8% | 422 | 54.3% | 0.86 | +29.4% |
| `alpha_7477_ethusdt_5m_gp_ema20_min2_sub_eff_8_vol_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -35.4% |
| `alpha_7478_ethusdt_15m_comp_heiken_ma_impulse_ef_agree_so` | ETHUSDT | 15m | short_only | -67.3% | -36.5% | 72.1% | -1.24 | -1.05 | -1.90 | -31.1% | 1,544 | 36.6% | 0.86 | -54.3% |
| `alpha_7479_ethusdt_5m_kalman_efficiency_trend_18_3_0_4_3_30_so` | ETHUSDT | 5m | short_only | -66.2% | -52.0% | 68.5% | -2.13 | -2.32 | -1.59 | -18.2% | 1,053 | 29.1% | 0.79 | -35.4% |
| `alpha_7480_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus` | ETHUSDT | 30m | long_short | -70.4% | -33.2% | 74.4% | -0.85 | -0.72 | -1.20 | -36.5% | 1,813 | 39.0% | 0.90 | -29.7% |
| `alpha_7481_ethusdt_1d_gp_ema20_min2_max2_eff_32_r_0_3_ls` | ETHUSDT | 1d | long_short | +149.1% | +16.4% | 52.8% | 0.55 | 0.50 | 0.70 | +48.3% | 29 | 55.2% | 1.94 | +157.0% |
| `alpha_7482_ethusdt_30m_hurst_variance_regime_6_36_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -93.6% | -59.8% | 94.5% | -2.35 | -2.11 | -2.88 | -65.0% | 2,097 | 39.2% | 0.73 | -29.7% |
| `alpha_7483_ethusdt_15m_asymmetric_semivariance_24_0_32_momentum` | ETHUSDT | 15m | short_only | -60.2% | -31.2% | 72.8% | -0.66 | 0.11 | -3.00 | -56.2% | 1,379 | 35.5% | 0.92 | -54.3% |
| `alpha_7484_ethusdt_5m_comp_rsi_regime_ibs_revers_dip_in_ls` | ETHUSDT | 5m | long_short | -100.0% | -100.0% | 100.0% | -29.05 | -30.16 | -26.82 | -99.3% | 17,797 | 32.4% | 0.41 | -35.4% |
| `alpha_7485_ethusdt_4h_gp_ema20_min2_tanh_volr_8_3_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.0% |
| `alpha_7486_ethusdt_15m_liquidity_sweep_reversal_40_0_28_16_so` | ETHUSDT | 15m | short_only | -85.9% | -54.8% | 88.0% | -2.03 | -2.27 | -1.36 | -26.1% | 1,014 | 50.3% | 0.71 | -54.3% |
| `alpha_7487_ethusdt_30m_kalman_efficiency_trend_18_8_0_25_3_30_lo` | ETHUSDT | 30m | long_only | +7.8% | +2.5% | 56.3% | 0.27 | 0.33 | 0.10 | -2.5% | 508 | 31.5% | 1.08 | -29.7% |
| `alpha_7488_ethusdt_1h_hurst_variance_regime_6_96_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -97.2% | -59.0% | 97.4% | -2.46 | -2.37 | -2.65 | -69.9% | 1,882 | 38.0% | 0.69 | +29.4% |
| `alpha_7489_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_absor` | ETHUSDT | 15m | long_short | -65.8% | -35.3% | 66.4% | -1.90 | -1.77 | -2.31 | -27.8% | 788 | 58.5% | 0.72 | -54.3% |
| `alpha_7490_ethusdt_30m_gp_ema20_min2_ema20_eff_8_s_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -29.7% |
| `alpha_7491_nasdaq_4h_gp_ema20_min2_ret_32_sub_vo_0_45_so` | NASDAQ | 4h | short_only | -4.7% | -6.6% | 11.4% | -0.29 | -1.59 | 1.07 | +5.5% | 16 | 37.5% | 0.64 | +15.7% |
| `alpha_7492_nasdaq_1d_gp_ema20_min2_ret_32_sub_re_0_35_so` | NASDAQ | 1d | short_only | -3.3% | -4.7% | 9.5% | -0.18 | -1.12 | 0.46 | +2.0% | 2 | 50.0% | 0.38 | +15.9% |
| `alpha_7493_nasdaq_30m_kalman_efficiency_trend_40_8_0_55_3_30_so` | NASDAQ | 30m | short_only | -6.7% | -9.4% | 7.6% | -0.62 | -0.60 | -0.68 | -2.7% | 53 | 35.9% | 0.75 | +15.5% |
| `alpha_7494_nasdaq_15m_liquidity_sweep_reversal_40_0_38_16_so` | NASDAQ | 15m | short_only | -29.6% | -39.2% | 30.6% | -3.96 | -5.83 | -0.83 | -2.8% | 269 | 34.6% | 0.50 | +15.7% |
| `alpha_7495_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 1h | long_short | -13.7% | -18.8% | 21.2% | -1.48 | -1.47 | -1.51 | -4.9% | 136 | 49.3% | 0.75 | +15.5% |
| `alpha_7496_nasdaq_4h_hurst_variance_regime_6_72_0_16_1_8_so` | NASDAQ | 4h | short_only | -9.3% | -13.0% | 13.8% | -1.64 | -3.59 | 0.79 | +1.8% | 64 | 35.9% | 0.59 | +15.7% |
| `alpha_7497_nasdaq_30m_asymmetric_semivariance_60_0_42_contrarian` | NASDAQ | 30m | short_only | -10.4% | -14.3% | 10.4% | -1.42 | -1.59 | -1.11 | -2.9% | 70 | 44.3% | 0.61 | +15.5% |
| `alpha_7498_nasdaq_5m_comp_asymmetric_liquidity_dip_in_lo` | NASDAQ | 5m | long_only | -28.3% | -37.6% | 30.2% | -6.43 | -7.13 | -5.44 | -9.8% | 398 | 33.9% | 0.44 | +15.6% |
| `alpha_7499_nasdaq_1h_gp_ema20_min2_ret_32_sub_vo_0_3_ls` | NASDAQ | 1h | long_short | -20.7% | -28.0% | 20.8% | -1.95 | -1.95 | -2.01 | -8.6% | 55 | 29.1% | 0.48 | +15.5% |
| `alpha_7500_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 30m | long_short | -23.4% | -31.4% | 27.6% | -3.01 | -4.39 | -0.77 | -2.6% | 222 | 36.5% | 0.64 | +15.5% |
| `alpha_7501_nasdaq_15m_kalman_efficiency_trend_40_3_0_25_3_30_so` | NASDAQ | 15m | short_only | -17.2% | -23.4% | 23.0% | -1.70 | -3.73 | 1.39 | +5.4% | 117 | 29.1% | 0.67 | +15.7% |
| `alpha_7502_nasdaq_1h_hurst_variance_regime_8_48_0_2_2_0_ls` | NASDAQ | 1h | long_short | -33.7% | -44.1% | 34.6% | -3.69 | -2.51 | -5.97 | -20.6% | 447 | 32.9% | 0.63 | +15.5% |
| `alpha_7503_nasdaq_5m_gp_ema20_min2_gt05_ret_8_su_0_5_lo` | NASDAQ | 5m | long_only | -1.0% | -1.4% | 1.0% | -3.25 | -3.34 | -3.05 | -0.2% | 9 | 0.0% | 0.00 | +15.6% |
| `alpha_7504_nasdaq_15m_comp_hurst_vari_ibs_revers_dip_in_lo` | NASDAQ | 15m | long_only | -66.6% | -78.9% | 66.7% | -15.90 | -18.89 | -11.72 | -26.3% | 1,224 | 25.2% | 0.27 | +15.7% |
| `alpha_7505_nasdaq_4h_kalman_efficiency_trend_40_5_0_25_3_30_lo` | NASDAQ | 4h | long_only | +10.4% | +15.0% | 7.3% | 1.24 | 2.26 | -1.00 | -2.7% | 10 | 50.0% | 2.10 | +15.7% |
| `alpha_7506_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 4h | short_only | +0.3% | +0.4% | 2.3% | 0.19 | -0.23 | 2.27 | +0.7% | 8 | 37.5% | 1.13 | +15.7% |
| `alpha_7507_nasdaq_30m_hurst_variance_regime_3_96_0_12_1_6_ls` | NASDAQ | 30m | long_short | -74.6% | -85.7% | 74.8% | -11.15 | -11.58 | -11.05 | -40.2% | 1,231 | 27.1% | 0.37 | +15.5% |
| `alpha_7508_nasdaq_5m_kalman_efficiency_trend_12_3_0_55_3_30_so` | NASDAQ | 5m | short_only | -56.6% | -69.3% | 56.6% | -8.84 | -12.78 | -4.31 | -15.4% | 688 | 17.3% | 0.40 | +15.6% |
| `alpha_7509_nasdaq_15m_liquidity_sweep_reversal_60_0_28_6_so` | NASDAQ | 15m | short_only | -33.1% | -43.4% | 33.4% | -5.70 | -6.70 | -3.12 | -5.6% | 359 | 26.5% | 0.37 | +15.7% |
| `alpha_7510_nasdaq_1d_gp_ema20_min2_diff4_wick_4_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.9% |
| `alpha_7511_nasdaq_30m_gp_ema20_min2_min2_ret_32_w_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_7512_nasdaq_1h_kalman_efficiency_trend_40_3_0_4_3_30_lo` | NASDAQ | 1h | long_only | +5.5% | +7.8% | 9.3% | 0.79 | 1.62 | -0.72 | -1.9% | 28 | 32.1% | 1.40 | +15.5% |
| `alpha_7513_nasdaq_5m_comp_hurst_vari_impulse_ef_agree_ls` | NASDAQ | 5m | long_short | -83.3% | -92.1% | 83.3% | -24.01 | -26.46 | -21.25 | -44.9% | 1,771 | 13.3% | 0.19 | +15.6% |
| `alpha_7514_nasdaq_4h_hurst_variance_regime_6_72_0_2_2_0_so` | NASDAQ | 4h | short_only | -7.1% | -9.9% | 11.3% | -1.50 | -2.68 | 0.59 | +0.9% | 56 | 37.5% | 0.62 | +15.7% |
| `alpha_7515_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | long_short | -6.4% | -8.9% | 8.6% | -1.16 | -1.13 | -1.25 | -2.2% | 78 | 43.6% | 0.75 | +15.5% |
| `alpha_7516_nasdaq_15m_gp_ema20_min2_sub_ret_8_fun_0_3_ls` | NASDAQ | 15m | long_short | -43.8% | -55.8% | 44.6% | -4.77 | -6.41 | -2.25 | -9.8% | 255 | 29.8% | 0.45 | +15.7% |
| `alpha_7517_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 30m | long_only | -23.5% | -31.6% | 28.3% | -3.00 | -3.12 | -3.00 | -10.1% | 285 | 34.0% | 0.65 | +15.5% |
| `alpha_7518_nasdaq_15m_comp_hurst_vari_impulse_ef_agree_so` | NASDAQ | 15m | short_only | -29.6% | -39.2% | 30.0% | -8.32 | -8.40 | -8.17 | -9.2% | 288 | 16.0% | 0.23 | +15.7% |
| `alpha_7519_nasdaq_1h_hurst_variance_regime_8_72_0_12_1_6_ls` | NASDAQ | 1h | long_short | -37.7% | -48.9% | 38.5% | -3.80 | -3.56 | -4.32 | -17.1% | 507 | 34.1% | 0.65 | +15.5% |
| `alpha_7520_nasdaq_15m_liquidity_sweep_reversal_60_0_28_10_so` | NASDAQ | 15m | short_only | -27.9% | -37.0% | 28.6% | -3.75 | -5.34 | -0.53 | -1.6% | 294 | 33.7% | 0.52 | +15.7% |
| `alpha_7521_nasdaq_4h_kalman_efficiency_trend_40_5_0_4_3_30_lo` | NASDAQ | 4h | long_only | +6.1% | +8.8% | 10.1% | 0.84 | 2.34 | -2.83 | -6.0% | 9 | 44.4% | 1.72 | +15.7% |
| `alpha_7522_nasdaq_5m_gp_ema20_min2_max2_ret_8_wi_0_5_lo` | NASDAQ | 5m | long_only | -0.6% | -0.8% | 0.6% | -1.54 | -1.82 | -0.67 | -0.0% | 3 | 0.0% | 0.00 | +15.6% |
| `alpha_7523_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 4h | short_only | -1.6% | -2.3% | 1.6% | -1.92 | -2.30 | 0.00 | +0.0% | 3 | 0.0% | 0.00 | +15.7% |
| `alpha_7524_nasdaq_30m_hurst_variance_regime_6_36_0_16_1_8_lo` | NASDAQ | 30m | long_only | -44.1% | -56.1% | 45.1% | -6.53 | -5.03 | -9.70 | -25.4% | 532 | 33.6% | 0.47 | +15.5% |
| `alpha_7525_nasdaq_5m_kalman_efficiency_trend_12_5_0_25_3_30_so` | NASDAQ | 5m | short_only | -73.3% | -84.6% | 73.3% | -11.58 | -14.86 | -7.53 | -29.0% | 1,029 | 17.4% | 0.37 | +15.6% |
| `alpha_7526_nasdaq_1d_gp_ema20_add_ret_32_sub_ret_0_3_ls` | NASDAQ | 1d | long_short | -8.7% | -12.1% | 13.2% | -0.55 | -0.86 | -0.39 | -3.5% | 4 | 50.0% | 0.13 | +15.9% |
| `alpha_7527_nasdaq_5m_comp_asymmetric_ibs_revers_dip_in_lo` | NASDAQ | 5m | long_only | -98.6% | -99.8% | 98.6% | -46.70 | -51.29 | -39.43 | -72.4% | 4,327 | 9.5% | 0.07 | +15.6% |
| `alpha_7528_nasdaq_30m_kalman_efficiency_trend_40_8_0_55_3_30_ls` | NASDAQ | 30m | long_short | -14.6% | -20.0% | 19.3% | -1.09 | -1.01 | -1.26 | -6.2% | 121 | 35.5% | 0.75 | +15.5% |
| `alpha_7529_nasdaq_15m_liquidity_sweep_reversal_60_0_28_16_so` | NASDAQ | 15m | short_only | -28.4% | -37.7% | 29.6% | -3.85 | -5.50 | -0.18 | -0.6% | 247 | 37.6% | 0.52 | +15.7% |
| `alpha_7530_nasdaq_4h_gp_ema20_min2_add_ret_32_wi_0_5_lo` | NASDAQ | 4h | long_only | +1.6% | +2.3% | 2.2% | 0.63 | 0.75 | 0.00 | +0.0% | 3 | 66.7% | 4.21 | +15.7% |
| `alpha_7531_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | long_short | -7.2% | -10.0% | 13.0% | -1.17 | -2.10 | 0.74 | +1.4% | 74 | 41.9% | 0.75 | +15.5% |
| `alpha_7532_nasdaq_4h_hurst_variance_regime_6_96_0_12_1_6_so` | NASDAQ | 4h | short_only | -11.9% | -16.4% | 15.8% | -1.51 | -2.74 | 0.46 | +1.2% | 70 | 32.9% | 0.64 | +15.7% |
| `alpha_7533_nasdaq_15m_comp_heiken_ma_ibs_revers_dip_in_ls` | NASDAQ | 15m | long_short | -97.1% | -99.3% | 97.1% | -29.38 | -32.95 | -23.57 | -62.9% | 3,599 | 22.4% | 0.23 | +15.7% |
| `alpha_7534_nasdaq_1h_kalman_efficiency_trend_40_3_0_55_3_30_lo` | NASDAQ | 1h | long_only | +9.8% | +14.1% | 7.1% | 1.60 | 2.29 | 0.27 | +0.4% | 21 | 38.1% | 2.16 | +15.5% |
| `alpha_7535_nasdaq_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | NASDAQ | 30m | long_short | -13.4% | -18.4% | 16.0% | -2.63 | -4.51 | 0.62 | +1.1% | 136 | 35.3% | 0.60 | +15.5% |
| `alpha_7536_nasdaq_1h_gp_ema20_min2_fundz_42_max2_0_35_so` | NASDAQ | 1h | short_only | -23.2% | -31.2% | 27.5% | -1.93 | -3.28 | -0.11 | -1.2% | 58 | 29.3% | 0.57 | +15.5% |
| `alpha_7537_nasdaq_15m_kalman_efficiency_trend_40_3_0_4_3_30_so` | NASDAQ | 15m | short_only | -7.3% | -10.2% | 14.1% | -0.72 | -1.87 | 0.78 | +2.8% | 85 | 32.9% | 0.81 | +15.7% |
| `alpha_7538_nasdaq_1h_hurst_variance_regime_8_72_0_16_1_8_ls` | NASDAQ | 1h | long_short | -36.1% | -46.9% | 36.3% | -3.63 | -3.06 | -4.75 | -19.0% | 441 | 34.5% | 0.62 | +15.5% |
| `alpha_7539_nasdaq_5m_comp_rsi_regime_vwap_volum_filter_lo` | NASDAQ | 5m | long_only | -80.7% | -90.2% | 80.9% | -21.41 | -22.42 | -20.43 | -43.0% | 1,595 | 19.9% | 0.26 | +15.6% |
| `alpha_7540_nasdaq_30m_gp_ema20_min2_mul_volr_6_24_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_7541_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 4h | short_only | -1.7% | -2.4% | 2.5% | -1.29 | -1.54 | 0.00 | +0.0% | 3 | 0.0% | 0.00 | +15.7% |
| `alpha_7542_nasdaq_15m_liquidity_sweep_reversal_60_0_38_6_so` | NASDAQ | 15m | short_only | -26.3% | -35.0% | 26.5% | -4.90 | -5.77 | -2.67 | -4.4% | 318 | 25.8% | 0.42 | +15.7% |
| `alpha_7543_nasdaq_30m_hurst_variance_regime_6_36_0_2_2_0_lo` | NASDAQ | 30m | long_only | -41.9% | -53.6% | 42.9% | -6.28 | -5.15 | -8.71 | -22.0% | 483 | 31.5% | 0.46 | +15.5% |
| `alpha_7544_nasdaq_1d_gp_ema20_diff4_eff_16_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.9% |
| `alpha_7545_nasdaq_5m_kalman_efficiency_trend_12_5_0_4_3_30_so` | NASDAQ | 5m | short_only | -68.2% | -80.3% | 68.2% | -10.80 | -14.18 | -6.68 | -24.7% | 895 | 17.4% | 0.38 | +15.6% |
| `alpha_7546_nasdaq_15m_comp_heiken_ma_liquidity_dip_in_lo` | NASDAQ | 15m | long_only | -13.0% | -17.9% | 15.0% | -2.75 | -4.40 | -1.22 | -2.8% | 165 | 26.7% | 0.50 | +15.7% |
| `alpha_7547_nasdaq_1h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 1h | long_short | +0.3% | +0.4% | 4.4% | 0.10 | -0.46 | 1.26 | +1.6% | 33 | 48.5% | 1.04 | +15.5% |
| `alpha_7548_nasdaq_4h_hurst_variance_regime_6_96_0_16_1_8_so` | NASDAQ | 4h | short_only | -15.2% | -20.8% | 17.9% | -2.12 | -3.53 | 0.13 | +0.2% | 63 | 30.2% | 0.53 | +15.7% |
| `alpha_7549_nasdaq_15m_gp_ema20_min2_sub_ret_32_vo_0_3_ls` | NASDAQ | 15m | long_short | -25.8% | -34.4% | 26.0% | -2.79 | -3.84 | -1.46 | -6.3% | 175 | 30.3% | 0.56 | +15.7% |
| `alpha_7550_nasdaq_4h_kalman_efficiency_trend_40_5_0_55_3_30_lo` | NASDAQ | 4h | long_only | +6.8% | +9.7% | 9.1% | 0.96 | 2.12 | -2.11 | -4.1% | 8 | 50.0% | 1.90 | +15.7% |
| `alpha_7551_nasdaq_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | NASDAQ | 30m | long_short | -18.0% | -24.4% | 22.4% | -2.60 | -4.74 | 0.76 | +1.9% | 130 | 35.4% | 0.59 | +15.5% |

## 2. Cumulative Top-9 Ranking Board (OOS Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | OOS Sharpe | OOS Ret | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_4824_nasdaq_15m_gp_ema20_min2_min2_fundz_9_0_3_ls` | NASDAQ | 15m | 4.26 | +9.6% | 26.1% | 218 | 0.00 | `2026-12-15` |
| **#2** | `alpha_5187_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 30m | 4.02 | +9.1% | 20.8% | 195 | 0.00 | `2026-12-16` |
| **#3** | `alpha_5595_nasdaq_30m_liquidity_sweep_reversal_60_0_28_10_so` | NASDAQ | 30m | 4.01 | +9.2% | 21.2% | 163 | 0.00 | `2026-12-17` |
| **#4** | `alpha_3083_nasdaq_4h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 4h | 3.92 | +11.8% | 13.5% | 40 | 0.00 | `2026-12-12` |
| **#5** | `alpha_4317_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | 3.55 | +7.7% | 12.9% | 94 | 0.00 | `2026-12-14` |
| **#6** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |
| **#7** | `alpha_4520_nasdaq_1h_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 1h | 3.46 | +12.0% | 18.4% | 107 | 0.00 | `2026-12-14` |
| **#8** | `alpha_3694_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 1h | 3.41 | +18.8% | 14.7% | 103 | 0.00 | `2026-12-13` |
| **#9** | `alpha_1699_nasdaq_1h_damped_oscillator_reversion_24_14_1_0_1_5_1` | NASDAQ | 1h | 3.34 | +6.9% | 16.8% | 141 | 0.00 | `2026-12-10` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_7340_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_7319_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_7345_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7506_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7111_nasdaq_4h_gp_ema20_min2_gt05_eff_16_r_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_7335_nasdaq_1d_gp_ema20_min2_wick_4_zs24_f_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7250_ethusdt_5m_gp_ema20_min2_add_eff_32_re_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7289_ethusdt_1d_gp_ema20_min2_add_wick_12_w_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_7072_ethusdt_1d_gp_ema20_min2_gt05_ret_32_r_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7330_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7432_ethusdt_1d_gp_ema20_min2_sub_ret_8_vol_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_6982_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7176_xauusd_1d_kalman_efficiency_trend_40_8_0_25_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7283_ethusdt_30m_gp_ema20_min2_max2_vsurge_1_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7491_nasdaq_4h_gp_ema20_min2_ret_32_sub_vo_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_7166_nasdaq_1d_gp_ema20_min2_sub_ret_8_vsu_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7087_ethusdt_1d_gp_ema20_min2_mul_ret_4_vsu_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7363_xauusd_1d_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7102_ethusdt_1d_gp_ema20_min2_ret_32_wick_4_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7108_ethusdt_1h_gp_ema20_min2_fundz_21_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7097_ethusdt_30m_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6984_xauusd_1d_gp_ema20_min2_gt05_wick_12_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7464_ethusdt_1d_gp_ema20_min2_wick_1_zs24_f_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_7133_nasdaq_1d_gp_ema20_min2_sub_ret_32_ef_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7244_ethusdt_1h_gp_ema20_min2_diff4_ret_8_l_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7238_ethusdt_1d_gp_ema20_add_gt05_volr_8_32_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7481_ethusdt_1d_gp_ema20_min2_max2_eff_32_r_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_7004_xauusd_1d_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7059_ethusdt_4h_gp_ema20_min2_gt05_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7032_ethusdt_30m_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7197_xauusd_1d_kalman_efficiency_trend_18_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7052_ethusdt_1d_gp_ema20_min2_add_ret_8_vol_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_7297_ethusdt_1h_gp_ema20_min2_eff_8_wick_12_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7179_xauusd_1d_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7442_ethusdt_1h_gp_ema20_min2_fundz_9_sub_r_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7025_xauusd_1d_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7492_nasdaq_1d_gp_ema20_min2_ret_32_sub_re_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_7266_ethusdt_1h_gp_ema20_min2_min2_eff_32_w_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7384_xauusd_1d_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7274_ethusdt_30m_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7269_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7178_xauusd_4h_gp_ema20_min2_max2_ret_32_w_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7406_xauusd_1d_kalman_efficiency_trend_28_3_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7076_ethusdt_1h_gp_ema20_min2_ret_32_zs24_w_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7447_ethusdt_1d_gp_ema20_min2_wick_4_zs24_v_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_7219_xauusd_1d_kalman_efficiency_trend_18_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7084_ethusdt_15m_kalman_efficiency_trend_18_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7058_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7534_nasdaq_1h_kalman_efficiency_trend_40_3_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7007_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_7101_ethusdt_15m_kalman_efficiency_trend_18_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_7389_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_7437_ethusdt_30m_kalman_efficiency_trend_18_5_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_6989_xauusd_30m_gp_ema20_min2_ltm05_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7185_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_7445_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7487_ethusdt_30m_kalman_efficiency_trend_18_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_7399_xauusd_4h_liquidity_sweep_reversal_40_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_6991_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_7190_xauusd_15m_gp_ema20_min2_max2_ret_16_v_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_7376_xauusd_30m_comp_asymmetric_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_7112_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_7008_xauusd_4h_gp_ema20_min2_mul_vsurge_20_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7031_ethusdt_4h_gp_ema20_min2_neg_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7034_ethusdt_1d_gp_ema20_min2_gt05_volr_8_3_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7044_ethusdt_5m_gp_ema20_min2_add_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7063_ethusdt_30m_gp_ema20_min2_min2_fundz_21_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7067_ethusdt_5m_gp_ema20_min2_sub_ret_32_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7079_ethusdt_4h_gp_ema20_min2_sub_fundz_9_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7096_ethusdt_5m_gp_ema20_min2_fundz_9_sub_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7100_ethusdt_4h_gp_ema20_min2_sub_ret_8_vsu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7119_nasdaq_5m_gp_ema20_min2_gt05_wick_4_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7131_nasdaq_30m_gp_ema20_min2_wick_12_zs24_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7149_nasdaq_5m_gp_ema20_min2_mul_wick_12_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7156_nasdaq_4h_gp_ema20_min2_add_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7184_xauusd_30m_gp_ema20_min2_sub_ret_16_ef_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7198_xauusd_1h_gp_ema20_min2_ltm05_ret_32_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7210_xauusd_30m_gp_ema20_min2_ret_16_sub_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7235_ethusdt_4h_gp_ema20_min2_ema20_fundz_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7247_ethusdt_30m_gp_ema20_min2_add_wick_12_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7262_ethusdt_4h_gp_ema20_add_max2_wick_12_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7271_ethusdt_1d_gp_ema20_min2_ema8_wick_4_l_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7276_ethusdt_5m_gp_ema20_min2_add_wick_1_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7279_ethusdt_4h_gp_ema20_mul_add_fundz_21_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7316_nasdaq_1d_gp_ema20_min2_max2_ret_32_v_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7327_nasdaq_5m_gp_ema20_min2_eff_32_gt05_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7342_nasdaq_30m_gp_ema20_min2_gt05_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7349_nasdaq_4h_gp_ema20_min2_add_ret_32_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7360_nasdaq_5m_gp_ema20_min2_diff4_wick_1_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7364_xauusd_4h_gp_ema20_min2_sub_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7391_xauusd_5m_gp_ema20_min2_sub_volr_6_24_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7408_xauusd_5m_gp_ema20_min2_sub_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7411_ethusdt_4h_gp_ema20_min2_max2_ret_16_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7425_ethusdt_30m_gp_ema20_min2_ltm05_eff_8_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7438_ethusdt_4h_gp_ema20_min2_sub_fundz_9_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7452_ethusdt_4h_gp_ema20_min2_ema8_ret_16_l_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7459_ethusdt_30m_gp_ema20_min2_mul_ret_4_vsu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7468_ethusdt_4h_gp_ema20_min2_neg_vsurge_20_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7477_ethusdt_5m_gp_ema20_min2_sub_eff_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7485_ethusdt_4h_gp_ema20_min2_tanh_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7490_ethusdt_30m_gp_ema20_min2_ema20_eff_8_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7510_nasdaq_1d_gp_ema20_min2_diff4_wick_4_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7511_nasdaq_30m_gp_ema20_min2_min2_ret_32_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7540_nasdaq_30m_gp_ema20_min2_mul_volr_6_24_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7544_nasdaq_1d_gp_ema20_diff4_eff_16_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7369_xauusd_30m_gp_ema20_min2_gt05_ret_32_m_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7139_nasdaq_5m_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7523_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7530_nasdaq_4h_gp_ema20_min2_add_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7541_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7395_xauusd_15m_gp_ema20_min2_gt05_volr_8_3_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7385_xauusd_1d_gp_ema20_min2_diff4_volr_6_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7315_nasdaq_4h_gp_ema20_min2_sub_ret_8_ret_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6995_xauusd_1d_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7159_nasdaq_1h_kalman_efficiency_trend_28_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6988_xauusd_1d_hurst_variance_regime_8_36_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7390_xauusd_1h_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7201_xauusd_30m_comp_kalman_eff_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7019_xauusd_30m_gp_ema20_min2_ema8_ret_32_n_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6983_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7351_nasdaq_1d_gp_ema20_min2_neg_ret_32_su_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7200_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7060_ethusdt_15m_kalman_efficiency_trend_18_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7013_xauusd_1d_hurst_variance_regime_8_36_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7536_nasdaq_1h_gp_ema20_min2_fundz_42_max2_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7476_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7068_ethusdt_30m_asymmetric_semivariance_60_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7394_xauusd_1d_hurst_variance_regime_8_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7220_xauusd_1h_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7230_xauusd_30m_gp_sub_ema20_ret_8_min2_gt0_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7041_ethusdt_30m_asymmetric_semivariance_36_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7403_xauusd_30m_comp_asymmetric_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7188_xauusd_4h_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7170_nasdaq_30m_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7082_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7169_nasdaq_15m_gp_ema20_min2_diff4_wick_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7388_xauusd_30m_comp_kalman_eff_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7529_nasdaq_15m_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7028_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7227_xauusd_1d_hurst_variance_regime_8_48_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7083_ethusdt_30m_asymmetric_semivariance_60_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7054_ethusdt_30m_asymmetric_semivariance_60_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7016_xauusd_1d_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7420_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7413_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7204_xauusd_1d_hurst_variance_regime_8_48_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7012_xauusd_15m_gp_ema20_min2_mul_ret_8_wic_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7375_xauusd_1h_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7035_ethusdt_15m_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7228_xauusd_1h_liquidity_sweep_reversal_24_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7258_ethusdt_4h_hurst_variance_regime_8_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7292_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7199_xauusd_4h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7287_ethusdt_30m_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7426_ethusdt_5m_gp_ema20_min2_max2_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7233_xauusd_1d_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7307_ethusdt_1d_gp_ema20_min2_fundz_42_volr_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7314_ethusdt_1h_gp_ema20_min2_max2_volr_6_2_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7469_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7182_xauusd_1d_hurst_variance_regime_8_48_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7243_ethusdt_4h_hurst_variance_regime_8_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7257_ethusdt_1d_gp_ema20_min2_add_volr_8_32_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7080_ethusdt_30m_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7407_xauusd_1h_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7275_ethusdt_4h_hurst_variance_regime_8_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7029_xauusd_4h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7370_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7453_ethusdt_30m_kalman_efficiency_trend_18_5_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7085_ethusdt_4h_hurst_variance_regime_8_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7526_nasdaq_1d_gp_ema20_add_ret_32_sub_ret_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7378_xauusd_4h_liquidity_sweep_reversal_40_0_28_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7020_xauusd_1d_liquidity_sweep_reversal_60_0_28_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7409_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7305_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7355_nasdaq_15m_liquidity_sweep_reversal_40_0_38_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6990_xauusd_4h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7350_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7339_nasdaq_4h_hurst_variance_regime_6_48_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7070_ethusdt_4h_hurst_variance_regime_8_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7056_ethusdt_4h_hurst_variance_regime_8_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7015_xauusd_4h_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7401_xauusd_4h_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7226_xauusd_4h_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7089_ethusdt_15m_gp_ema20_min2_gt05_ret_32_m_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7205_xauusd_5m_gp_sub_ema20_neg_ret_4_min2_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7520_nasdaq_15m_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7186_xauusd_4h_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7382_xauusd_4h_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7208_xauusd_4h_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7118_nasdaq_30m_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7317_nasdaq_30m_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7135_nasdaq_1h_kalman_efficiency_trend_28_8_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7306_ethusdt_4h_hurst_variance_regime_8_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7146_nasdaq_1d_gp_ema20_min2_ltm05_fundz_4_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7386_xauusd_4h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7239_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7091_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7381_xauusd_1d_liquidity_sweep_reversal_60_0_38_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7466_ethusdt_30m_kalman_efficiency_trend_18_5_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7103_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7309_ethusdt_30m_kalman_efficiency_trend_18_3_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7397_xauusd_1d_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7049_ethusdt_15m_gp_ema20_min2_sub_ret_16_vo_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7222_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6993_xauusd_4h_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7311_ethusdt_5m_gp_ema20_min2_ema20_ret_4_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7192_xauusd_1d_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7094_ethusdt_4h_hurst_variance_regime_8_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7522_nasdaq_5m_gp_ema20_min2_max2_ret_8_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7417_ethusdt_1h_gp_ema20_min2_gt05_volr_6_2_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7161_nasdaq_4h_hurst_variance_regime_6_36_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7493_nasdaq_30m_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7157_nasdaq_30m_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6997_xauusd_15m_gp_ema20_min2_max2_ret_8_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7110_ethusdt_4h_hurst_variance_regime_8_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7402_xauusd_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7261_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7338_nasdaq_15m_gp_ema20_min2_ema8_ret_32_s_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7414_ethusdt_1d_gp_ema20_min2_gt05_volr_6_2_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7512_nasdaq_1h_kalman_efficiency_trend_40_3_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7050_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7333_nasdaq_15m_liquidity_sweep_reversal_40_0_28_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7290_ethusdt_4h_hurst_variance_regime_8_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7500_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7017_xauusd_4h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7473_ethusdt_1h_gp_ema20_min2_mul_volr_12_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7215_xauusd_1d_gp_ema20_min2_mul_ret_32_vs_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7295_ethusdt_30m_hurst_variance_regime_4_96_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7006_xauusd_30m_comp_kalman_eff_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7121_nasdaq_15m_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7064_ethusdt_30m_liquidity_sweep_reversal_60_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7074_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7494_nasdaq_15m_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7167_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7451_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7148_nasdaq_15m_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7423_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7418_ethusdt_5m_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7405_xauusd_4h_hurst_variance_regime_6_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7160_nasdaq_1h_gp_ema20_min2_gt05_eff_8_re_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7107_ethusdt_5m_kalman_efficiency_trend_12_3_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7421_ethusdt_30m_kalman_efficiency_trend_18_3_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7281_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7324_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7047_ethusdt_1h_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7296_ethusdt_15m_asymmetric_semivariance_24_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7022_xauusd_30m_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7181_xauusd_1h_liquidity_sweep_reversal_24_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7505_nasdaq_4h_kalman_efficiency_trend_40_5_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7224_xauusd_4h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7383_xauusd_4h_hurst_variance_regime_6_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7183_xauusd_4h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7037_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7144_nasdaq_30m_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7132_nasdaq_30m_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7435_ethusdt_15m_liquidity_sweep_reversal_40_0_28_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7497_nasdaq_30m_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7109_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7137_nasdaq_15m_gp_ema20_min2_tanh_eff_32_v_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7162_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7404_xauusd_1d_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7380_xauusd_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7248_ethusdt_15m_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7480_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7318_nasdaq_15m_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7211_xauusd_1d_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7011_xauusd_1h_liquidity_sweep_reversal_24_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7546_nasdaq_15m_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7194_xauusd_4h_liquidity_sweep_reversal_24_0_38_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7195_xauusd_1h_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7515_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6992_xauusd_30m_comp_kalman_eff_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7436_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7528_nasdaq_30m_kalman_efficiency_trend_40_8_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7254_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7322_nasdaq_30m_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7193_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7393_xauusd_1h_liquidity_sweep_reversal_40_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7196_xauusd_4h_hurst_variance_regime_6_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7066_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7003_xauusd_4h_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7367_xauusd_1h_liquidity_sweep_reversal_40_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7299_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7153_nasdaq_4h_kalman_efficiency_trend_40_3_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7486_ethusdt_15m_liquidity_sweep_reversal_40_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7206_xauusd_1h_liquidity_sweep_reversal_24_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7033_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7065_ethusdt_1h_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7001_xauusd_1d_liquidity_sweep_reversal_40_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7024_xauusd_4h_hurst_variance_regime_4_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7040_ethusdt_4h_hurst_variance_regime_6_96_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7443_ethusdt_15m_asymmetric_semivariance_24_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7212_xauusd_4h_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7373_xauusd_4h_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7002_xauusd_4h_hurst_variance_regime_6_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7549_nasdaq_15m_gp_ema20_min2_sub_ret_32_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7000_xauusd_1h_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7372_xauusd_1h_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7461_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7027_xauusd_5m_gp_ema20_min2_eff_8_mul_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7495_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7216_xauusd_30m_comp_kalman_eff_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7213_xauusd_1h_hurst_variance_regime_3_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7106_ethusdt_30m_hurst_variance_regime_4_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7036_ethusdt_5m_comp_kalman_eff_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7218_xauusd_4h_liquidity_sweep_reversal_24_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7252_ethusdt_30m_hurst_variance_regime_4_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7093_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7479_ethusdt_5m_kalman_efficiency_trend_18_3_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7280_ethusdt_15m_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7448_ethusdt_15m_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7046_ethusdt_30m_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7018_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7217_xauusd_4h_hurst_variance_regime_6_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7202_xauusd_15m_gp_ema20_min2_max2_volr_12_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7174_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7120_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7099_ethusdt_30m_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7273_ethusdt_15m_liquidity_sweep_reversal_24_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7379_xauusd_1h_hurst_variance_regime_3_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7416_ethusdt_15m_asymmetric_semivariance_24_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7467_ethusdt_15m_asymmetric_semivariance_36_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7272_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6987_xauusd_1h_liquidity_sweep_reversal_24_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7253_ethusdt_15m_asymmetric_semivariance_24_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7113_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7419_ethusdt_4h_hurst_variance_regime_8_96_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7434_ethusdt_4h_hurst_variance_regime_8_96_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7053_ethusdt_15m_liquidity_sweep_reversal_24_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7214_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7045_ethusdt_1h_hurst_variance_regime_4_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7457_ethusdt_1h_hurst_variance_regime_6_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7478_ethusdt_15m_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7191_xauusd_1h_hurst_variance_regime_3_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7043_ethusdt_15m_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7303_ethusdt_5m_kalman_efficiency_trend_12_5_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7237_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7398_xauusd_1h_hurst_variance_regime_3_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7077_ethusdt_5m_kalman_efficiency_trend_12_3_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7343_nasdaq_15m_liquidity_sweep_reversal_40_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7151_nasdaq_15m_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7499_nasdaq_1h_gp_ema20_min2_ret_32_sub_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7463_ethusdt_5m_kalman_efficiency_trend_18_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7062_ethusdt_1h_hurst_variance_regime_6_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7021_xauusd_1h_hurst_variance_regime_3_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7265_ethusdt_15m_asymmetric_semivariance_24_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7069_ethusdt_15m_liquidity_sweep_reversal_16_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7329_nasdaq_4h_kalman_efficiency_trend_40_3_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7098_ethusdt_1h_hurst_variance_regime_6_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7550_nasdaq_4h_kalman_efficiency_trend_40_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7088_ethusdt_30m_hurst_variance_regime_4_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7298_ethusdt_15m_liquidity_sweep_reversal_40_0_28_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7173_nasdaq_5m_gp_ema20_min2_add_fundz_21_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7026_xauusd_1h_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7078_ethusdt_1h_hurst_variance_regime_6_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7263_ethusdt_15m_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7293_ethusdt_15m_gp_ema20_min2_mul_ret_4_wic_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7259_ethusdt_15m_liquidity_sweep_reversal_24_0_38_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7048_ethusdt_30m_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7115_nasdaq_15m_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7516_nasdaq_15m_gp_ema20_min2_sub_ret_8_fun_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7245_ethusdt_15m_liquidity_sweep_reversal_24_0_38_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7352_nasdaq_4h_kalman_efficiency_trend_40_3_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7489_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6999_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7232_xauusd_1h_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7422_ethusdt_15m_liquidity_sweep_reversal_24_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7282_ethusdt_15m_asymmetric_semivariance_24_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7061_ethusdt_15m_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7471_ethusdt_1h_hurst_variance_regime_6_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7095_ethusdt_15m_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7470_ethusdt_5m_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7472_ethusdt_15m_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7359_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7286_ethusdt_1h_hurst_variance_regime_6_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7125_nasdaq_4h_kalman_efficiency_trend_28_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7090_ethusdt_5m_kalman_efficiency_trend_12_3_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7187_xauusd_5m_gp_ema20_min2_ret_8_tanh_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7310_ethusdt_15m_liquidity_sweep_reversal_24_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7455_ethusdt_15m_asymmetric_semivariance_24_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7458_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7488_ethusdt_1h_hurst_variance_regime_6_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7542_nasdaq_15m_liquidity_sweep_reversal_60_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6996_xauusd_1h_hurst_variance_regime_3_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7039_ethusdt_15m_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7454_ethusdt_5m_gp_ema20_add_gt05_volr_8_32_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7460_ethusdt_15m_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7127_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7260_ethusdt_5m_kalman_efficiency_trend_12_5_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7246_ethusdt_5m_kalman_efficiency_trend_12_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7249_ethusdt_1h_hurst_variance_regime_6_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7521_nasdaq_4h_kalman_efficiency_trend_40_5_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7142_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7130_nasdaq_15m_liquidity_sweep_reversal_24_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7482_ethusdt_30m_hurst_variance_regime_6_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7051_ethusdt_30m_hurst_variance_regime_4_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7429_ethusdt_15m_asymmetric_semivariance_24_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7449_ethusdt_5m_kalman_efficiency_trend_12_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7465_ethusdt_30m_hurst_variance_regime_6_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7302_ethusdt_1h_hurst_variance_regime_6_72_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7277_ethusdt_5m_kalman_efficiency_trend_12_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7483_ethusdt_15m_asymmetric_semivariance_24_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7517_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7092_ethusdt_15m_liquidity_sweep_reversal_24_0_38_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7242_ethusdt_15m_asymmetric_semivariance_24_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7503_nasdaq_5m_gp_ema20_min2_gt05_ret_8_su_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7264_ethusdt_1h_hurst_variance_regime_6_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7336_nasdaq_30m_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7116_nasdaq_4h_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7509_nasdaq_15m_liquidity_sweep_reversal_60_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7450_ethusdt_30m_hurst_variance_regime_6_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7440_ethusdt_1h_hurst_variance_regime_6_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7424_ethusdt_1h_hurst_variance_regime_6_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7168_nasdaq_30m_kalman_efficiency_trend_18_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7240_ethusdt_5m_comp_asymmetric_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7105_ethusdt_15m_liquidity_sweep_reversal_24_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7285_ethusdt_15m_liquidity_sweep_reversal_24_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7415_ethusdt_5m_kalman_efficiency_trend_12_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7430_ethusdt_5m_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7427_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7057_ethusdt_5m_kalman_efficiency_trend_12_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7312_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7428_ethusdt_30m_hurst_variance_regime_3_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7291_ethusdt_5m_kalman_efficiency_trend_12_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7042_ethusdt_5m_kalman_efficiency_trend_12_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7288_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7117_nasdaq_1h_hurst_variance_regime_6_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7313_ethusdt_30m_hurst_variance_regime_3_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7154_nasdaq_15m_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7171_nasdaq_15m_comp_hurst_vari_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7055_ethusdt_5m_comp_heiken_ma_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7508_nasdaq_5m_kalman_efficiency_trend_12_3_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7519_nasdaq_1h_hurst_variance_regime_8_72_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7221_xauusd_5m_gp_ema20_add_max2_wick_12_w_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7231_xauusd_30m_comp_kalman_eff_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7444_ethusdt_5m_comp_rsi_regime_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7462_ethusdt_15m_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7278_ethusdt_30m_hurst_variance_regime_3_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7328_nasdaq_15m_comp_heiken_ma_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7334_nasdaq_30m_hurst_variance_regime_4_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7538_nasdaq_1h_hurst_variance_regime_8_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7081_ethusdt_15m_liquidity_sweep_reversal_24_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7308_ethusdt_5m_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7377_xauusd_5m_gp_ema20_min2_add_ret_8_wic_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7143_nasdaq_5m_kalman_efficiency_trend_12_3_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7163_nasdaq_15m_liquidity_sweep_reversal_24_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7251_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7498_nasdaq_5m_comp_asymmetric_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7155_nasdaq_1h_hurst_variance_regime_8_36_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7347_nasdaq_15m_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7141_nasdaq_1h_hurst_variance_regime_8_36_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7172_nasdaq_1h_hurst_variance_regime_8_36_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7475_ethusdt_15m_hurst_variance_regime_3_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7502_nasdaq_1h_hurst_variance_regime_8_48_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7294_ethusdt_5m_comp_asymmetric_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7344_nasdaq_1h_hurst_variance_regime_8_48_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7150_nasdaq_30m_hurst_variance_regime_4_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7326_nasdaq_1h_hurst_variance_regime_8_48_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7446_ethusdt_15m_hurst_variance_regime_3_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7545_nasdaq_5m_kalman_efficiency_trend_12_5_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7075_ethusdt_15m_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7456_ethusdt_5m_comp_kalman_eff_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7439_ethusdt_15m_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7129_nasdaq_5m_kalman_efficiency_trend_12_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7270_ethusdt_15m_hurst_variance_regime_3_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7128_nasdaq_30m_hurst_variance_regime_3_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7136_nasdaq_30m_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7255_ethusdt_5m_comp_heiken_ma_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7525_nasdaq_5m_kalman_efficiency_trend_12_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7433_ethusdt_5m_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7284_ethusdt_5m_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7140_nasdaq_15m_liquidity_sweep_reversal_24_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7518_nasdaq_15m_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7332_nasdaq_5m_kalman_efficiency_trend_12_3_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7104_ethusdt_5m_comp_hurst_vari_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7341_nasdaq_5m_comp_rsi_regime_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7165_nasdaq_5m_kalman_efficiency_trend_12_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7543_nasdaq_30m_hurst_variance_regime_6_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7268_ethusdt_5m_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7353_nasdaq_30m_hurst_variance_regime_6_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7524_nasdaq_30m_hurst_variance_regime_6_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7331_nasdaq_30m_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7346_nasdaq_5m_kalman_efficiency_trend_12_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7304_ethusdt_15m_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7507_nasdaq_30m_hurst_variance_regime_3_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7158_nasdaq_5m_comp_heiken_ma_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7504_nasdaq_15m_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7354_nasdaq_5m_comp_asymmetric_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7071_ethusdt_5m_comp_hurst_vari_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7123_nasdaq_5m_comp_hurst_vari_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7539_nasdaq_5m_comp_rsi_regime_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7086_ethusdt_5m_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7126_nasdaq_15m_comp_rsi_regime_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7321_nasdaq_5m_comp_rsi_regime_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7513_nasdaq_5m_comp_hurst_vari_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7533_nasdaq_15m_comp_heiken_ma_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7484_ethusdt_5m_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7527_nasdaq_5m_comp_asymmetric_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

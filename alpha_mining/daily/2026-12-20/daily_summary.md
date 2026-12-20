# Alpha_mining — Alpha Mining Daily Summary (2026-12-20)

- **Generated (UTC):** `2026-12-20T00:36:51Z`
- **Models Tested Today:** `194` (`ETHUSDT`: 80, `NASDAQ`: 65, `XAUUSD`: 49) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `7175`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=7175` trials = `0.853711`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-20 — 194 โมเดล)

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

- `alpha_7111_nasdaq_4h_gp_ema20_min2_gt05_eff_16_r_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_7072_ethusdt_1d_gp_ema20_min2_gt05_ret_32_r_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6982_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7166_nasdaq_1d_gp_ema20_min2_sub_ret_8_vsu_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7087_ethusdt_1d_gp_ema20_min2_mul_ret_4_vsu_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7102_ethusdt_1d_gp_ema20_min2_ret_32_wick_4_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7108_ethusdt_1h_gp_ema20_min2_fundz_21_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7097_ethusdt_30m_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6984_xauusd_1d_gp_ema20_min2_gt05_wick_12_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7133_nasdaq_1d_gp_ema20_min2_sub_ret_32_ef_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7004_xauusd_1d_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7059_ethusdt_4h_gp_ema20_min2_gt05_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7032_ethusdt_30m_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7052_ethusdt_1d_gp_ema20_min2_add_ret_8_vol_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_7025_xauusd_1d_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7076_ethusdt_1h_gp_ema20_min2_ret_32_zs24_w_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7084_ethusdt_15m_kalman_efficiency_trend_18_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7058_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7007_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_7101_ethusdt_15m_kalman_efficiency_trend_18_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_6989_xauusd_30m_gp_ema20_min2_ltm05_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6991_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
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
- `alpha_7139_nasdaq_5m_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6995_xauusd_1d_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7159_nasdaq_1h_kalman_efficiency_trend_28_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6988_xauusd_1d_hurst_variance_regime_8_36_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7019_xauusd_30m_gp_ema20_min2_ema8_ret_32_n_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6983_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7060_ethusdt_15m_kalman_efficiency_trend_18_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7013_xauusd_1d_hurst_variance_regime_8_36_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7068_ethusdt_30m_asymmetric_semivariance_60_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7041_ethusdt_30m_asymmetric_semivariance_36_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7170_nasdaq_30m_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7082_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7169_nasdaq_15m_gp_ema20_min2_diff4_wick_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7028_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7083_ethusdt_30m_asymmetric_semivariance_60_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7054_ethusdt_30m_asymmetric_semivariance_60_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7016_xauusd_1d_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7012_xauusd_15m_gp_ema20_min2_mul_ret_8_wic_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7035_ethusdt_15m_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7080_ethusdt_30m_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7029_xauusd_4h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7085_ethusdt_4h_hurst_variance_regime_8_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7020_xauusd_1d_liquidity_sweep_reversal_60_0_28_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6990_xauusd_4h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7070_ethusdt_4h_hurst_variance_regime_8_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7056_ethusdt_4h_hurst_variance_regime_8_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7015_xauusd_4h_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7089_ethusdt_15m_gp_ema20_min2_gt05_ret_32_m_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7118_nasdaq_30m_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7135_nasdaq_1h_kalman_efficiency_trend_28_8_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7146_nasdaq_1d_gp_ema20_min2_ltm05_fundz_4_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7091_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7103_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7049_ethusdt_15m_gp_ema20_min2_sub_ret_16_vo_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6993_xauusd_4h_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7094_ethusdt_4h_hurst_variance_regime_8_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7161_nasdaq_4h_hurst_variance_regime_6_36_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7157_nasdaq_30m_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6997_xauusd_15m_gp_ema20_min2_max2_ret_8_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7110_ethusdt_4h_hurst_variance_regime_8_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7050_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7017_xauusd_4h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7006_xauusd_30m_comp_kalman_eff_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7121_nasdaq_15m_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7064_ethusdt_30m_liquidity_sweep_reversal_60_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7074_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7167_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7148_nasdaq_15m_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7160_nasdaq_1h_gp_ema20_min2_gt05_eff_8_re_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7107_ethusdt_5m_kalman_efficiency_trend_12_3_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7047_ethusdt_1h_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7022_xauusd_30m_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7037_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7144_nasdaq_30m_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7132_nasdaq_30m_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7109_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7137_nasdaq_15m_gp_ema20_min2_tanh_eff_32_v_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7162_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7011_xauusd_1h_liquidity_sweep_reversal_24_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6992_xauusd_30m_comp_kalman_eff_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7066_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7003_xauusd_4h_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7153_nasdaq_4h_kalman_efficiency_trend_40_3_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7033_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7065_ethusdt_1h_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7001_xauusd_1d_liquidity_sweep_reversal_40_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7024_xauusd_4h_hurst_variance_regime_4_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7040_ethusdt_4h_hurst_variance_regime_6_96_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7002_xauusd_4h_hurst_variance_regime_6_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7000_xauusd_1h_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7027_xauusd_5m_gp_ema20_min2_eff_8_mul_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7106_ethusdt_30m_hurst_variance_regime_4_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7036_ethusdt_5m_comp_kalman_eff_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7093_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7046_ethusdt_30m_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7018_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7174_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7120_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7099_ethusdt_30m_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6987_xauusd_1h_liquidity_sweep_reversal_24_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7113_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7053_ethusdt_15m_liquidity_sweep_reversal_24_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7045_ethusdt_1h_hurst_variance_regime_4_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7043_ethusdt_15m_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7077_ethusdt_5m_kalman_efficiency_trend_12_3_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7151_nasdaq_15m_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7062_ethusdt_1h_hurst_variance_regime_6_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7021_xauusd_1h_hurst_variance_regime_3_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7069_ethusdt_15m_liquidity_sweep_reversal_16_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7098_ethusdt_1h_hurst_variance_regime_6_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7088_ethusdt_30m_hurst_variance_regime_4_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7173_nasdaq_5m_gp_ema20_min2_add_fundz_21_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7026_xauusd_1h_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7078_ethusdt_1h_hurst_variance_regime_6_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7048_ethusdt_30m_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7115_nasdaq_15m_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6999_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7061_ethusdt_15m_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7095_ethusdt_15m_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7125_nasdaq_4h_kalman_efficiency_trend_28_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7090_ethusdt_5m_kalman_efficiency_trend_12_3_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6996_xauusd_1h_hurst_variance_regime_3_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7039_ethusdt_15m_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7127_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7142_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7130_nasdaq_15m_liquidity_sweep_reversal_24_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7051_ethusdt_30m_hurst_variance_regime_4_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7092_ethusdt_15m_liquidity_sweep_reversal_24_0_38_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7116_nasdaq_4h_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7168_nasdaq_30m_kalman_efficiency_trend_18_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7105_ethusdt_15m_liquidity_sweep_reversal_24_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7057_ethusdt_5m_kalman_efficiency_trend_12_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7042_ethusdt_5m_kalman_efficiency_trend_12_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7117_nasdaq_1h_hurst_variance_regime_6_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7154_nasdaq_15m_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7171_nasdaq_15m_comp_hurst_vari_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7055_ethusdt_5m_comp_heiken_ma_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7081_ethusdt_15m_liquidity_sweep_reversal_24_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7143_nasdaq_5m_kalman_efficiency_trend_12_3_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7163_nasdaq_15m_liquidity_sweep_reversal_24_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7155_nasdaq_1h_hurst_variance_regime_8_36_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7141_nasdaq_1h_hurst_variance_regime_8_36_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7172_nasdaq_1h_hurst_variance_regime_8_36_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7150_nasdaq_30m_hurst_variance_regime_4_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7075_ethusdt_15m_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7129_nasdaq_5m_kalman_efficiency_trend_12_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7128_nasdaq_30m_hurst_variance_regime_3_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7136_nasdaq_30m_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7140_nasdaq_15m_liquidity_sweep_reversal_24_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7104_ethusdt_5m_comp_hurst_vari_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7165_nasdaq_5m_kalman_efficiency_trend_12_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7158_nasdaq_5m_comp_heiken_ma_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7071_ethusdt_5m_comp_hurst_vari_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7123_nasdaq_5m_comp_hurst_vari_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7086_ethusdt_5m_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7126_nasdaq_15m_comp_rsi_regime_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

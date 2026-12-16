# Alpha_mining — Alpha Mining Daily Summary (2026-12-16)

- **Generated (UTC):** `2026-12-16T02:19:07Z`
- **Models Tested Today:** `357` (`ETHUSDT`: 160, `NASDAQ`: 143, `XAUUSD`: 54) | **Rounds:** `[1, 2]` | **Cumulative Trials (`N_trials`):** `5380`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=5380` trials = `0.863493`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-16 — 357 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_5024_xauusd_1d_kalman_efficiency_trend_28_3_0_55_3_30_lo` | XAUUSD | 1d | long_only | -5.4% | -0.9% | 20.3% | -0.03 | -0.01 | -0.06 | -3.9% | 15 | 33.3% | 0.92 | +91.7% |
| `alpha_5025_xauusd_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | XAUUSD | 4h | long_only | +35.4% | +6.3% | 10.6% | 0.90 | 1.14 | 0.64 | +9.0% | 99 | 53.5% | 1.91 | +101.9% |
| `alpha_5026_xauusd_4h_asymmetric_semivariance_60_0_22_momentum_ls` | XAUUSD | 4h | long_short | +3.0% | +0.6% | 33.6% | 0.12 | -0.26 | 0.70 | +21.4% | 177 | 39.0% | 1.06 | +101.9% |
| `alpha_5027_xauusd_1d_comp_rsi_regime_vwap_volum_dip_in_lo` | XAUUSD | 1d | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +91.7% |
| `alpha_5028_xauusd_1h_gp_ema20_min2_ret_16_sub_vo_0_35_so` | XAUUSD | 1h | short_only | -10.0% | -2.6% | 28.2% | -0.13 | -1.02 | 0.65 | +14.6% | 226 | 35.8% | 0.93 | +102.3% |
| `alpha_5029_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 1d | long_short | +4.9% | +0.8% | 14.4% | 0.13 | 0.15 | 0.15 | +2.0% | 43 | 55.8% | 1.14 | +91.7% |
| `alpha_5030_xauusd_30m_gp_ema20_min2_neg_wick_4_su_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +85.1% |
| `alpha_5031_xauusd_4h_kalman_efficiency_trend_28_5_0_25_3_30_so` | XAUUSD | 4h | short_only | +3.2% | +0.6% | 24.2% | 0.11 | 0.04 | 0.21 | +3.0% | 68 | 35.3% | 1.10 | +101.9% |
| `alpha_5032_xauusd_1d_hurst_variance_regime_8_96_0_2_2_0_lo` | XAUUSD | 1d | long_only | -6.6% | -1.1% | 18.8% | -0.11 | -0.08 | -0.17 | -4.4% | 31 | 51.6% | 0.90 | +91.7% |
| `alpha_5033_xauusd_1h_comp_asymmetric_impulse_ef_agree_lo` | XAUUSD | 1h | long_only | -20.2% | -5.5% | 36.7% | -0.47 | -1.07 | 0.87 | +11.4% | 470 | 39.8% | 0.85 | +102.3% |
| `alpha_5034_xauusd_4h_liquidity_sweep_reversal_24_0_28_16_ls` | XAUUSD | 4h | long_short | -50.9% | -13.3% | 61.0% | -0.88 | -0.48 | -1.55 | -37.4% | 342 | 52.3% | 0.72 | +101.9% |
| `alpha_5035_xauusd_1h_kalman_efficiency_trend_12_8_0_25_3_30_so` | XAUUSD | 1h | short_only | -22.4% | -6.1% | 38.3% | -0.39 | -1.29 | 0.35 | +6.6% | 361 | 32.4% | 0.84 | +102.3% |
| `alpha_5036_xauusd_15m_gp_ema20_min2_gt10_wick_12_0_3_ls` | XAUUSD | 15m | long_short | -35.3% | -16.2% | 37.6% | -1.84 | -2.69 | -0.19 | -1.8% | 595 | 40.7% | 0.69 | +58.1% |
| `alpha_5037_xauusd_1d_asymmetric_semivariance_24_0_42_contrarian` | XAUUSD | 1d | long_only | +4.1% | +0.7% | 15.4% | 0.12 | 0.24 | -0.07 | -2.9% | 26 | 53.9% | 1.20 | +91.7% |
| `alpha_5038_xauusd_4h_comp_asymmetric_liquidity_dip_in_so` | XAUUSD | 4h | short_only | -25.7% | -5.8% | 29.7% | -0.97 | -1.28 | -0.57 | -6.9% | 59 | 33.9% | 0.34 | +101.9% |
| `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo` | XAUUSD | 5m | long_only | +7.3% | +4.9% | 2.1% | 2.31 | 2.97 | -0.56 | -0.2% | 33 | 66.7% | 3.84 | +8.6% |
| `alpha_5040_xauusd_1d_liquidity_sweep_reversal_40_0_38_6_ls` | XAUUSD | 1d | long_short | -28.9% | -5.5% | 45.5% | -0.48 | -0.54 | -0.49 | -14.8% | 64 | 40.6% | 0.50 | +91.7% |
| `alpha_5041_xauusd_4h_hurst_variance_regime_4_72_0_2_2_0_lo` | XAUUSD | 4h | long_only | -27.2% | -6.2% | 28.6% | -1.03 | -0.95 | -1.20 | -13.6% | 276 | 36.6% | 0.63 | +101.9% |
| `alpha_5042_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 1d | long_short | -7.8% | -1.3% | 17.7% | -0.08 | -0.10 | -0.08 | -4.5% | 38 | 57.9% | 0.88 | +91.7% |
| `alpha_5043_xauusd_1h_kalman_efficiency_trend_12_3_0_55_3_30_ls` | XAUUSD | 1h | long_short | -13.3% | -3.5% | 31.6% | -0.14 | -0.49 | 0.32 | +5.7% | 432 | 36.8% | 0.95 | +102.3% |
| `alpha_5044_xauusd_4h_asymmetric_semivariance_36_0_32_momentum_so` | XAUUSD | 4h | short_only | -11.4% | -2.4% | 39.9% | -0.15 | -0.87 | 0.92 | +21.4% | 101 | 46.5% | 0.90 | +101.9% |
| `alpha_5045_xauusd_1d_gp_ema20_add_max2_wick_12_w_0_35_so` | XAUUSD | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +91.7% |
| `alpha_5046_xauusd_1h_comp_asymmetric_donchian_b_filter_so` | XAUUSD | 1h | short_only | -12.4% | -3.2% | 29.3% | -0.25 | -1.21 | 0.61 | +11.1% | 287 | 31.7% | 0.90 | +102.3% |
| `alpha_5047_ethusdt_4h_gp_ema20_min2_max2_wick_12_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -65.1% |
| `alpha_5048_ethusdt_30m_kalman_efficiency_trend_18_8_0_25_3_30_so` | ETHUSDT | 30m | short_only | -20.8% | -7.4% | 43.9% | 0.01 | -0.42 | 1.02 | +34.6% | 514 | 30.7% | 1.00 | -38.2% |
| `alpha_5049_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 1h | long_only | -18.8% | -5.1% | 32.9% | -0.09 | 0.32 | -1.13 | -29.6% | 641 | 42.1% | 0.98 | +18.1% |
| `alpha_5050_ethusdt_1d_gp_ema20_min2_ret_32_sub_wi_0_35_so` | ETHUSDT | 1d | short_only | +25.3% | +3.8% | 64.0% | 0.29 | 0.04 | 0.86 | +56.1% | 14 | 57.1% | 1.55 | +115.2% |
| `alpha_5051_ethusdt_4h_comp_hurst_vari_impulse_ef_agree_so` | ETHUSDT | 4h | short_only | -49.9% | -12.9% | 53.7% | -0.97 | -0.68 | -1.91 | -27.5% | 151 | 33.1% | 0.57 | -65.1% |
| `alpha_5052_ethusdt_15m_comp_asymmetric_impulse_ef_agree_ls` | ETHUSDT | 15m | long_short | -78.8% | -46.7% | 80.7% | -1.34 | -1.42 | -1.16 | -26.6% | 2,224 | 36.1% | 0.87 | -59.1% |
| `alpha_5053_ethusdt_1h_liquidity_sweep_reversal_40_0_38_16_so` | ETHUSDT | 1h | short_only | -69.9% | -26.0% | 75.4% | -0.74 | -0.95 | -0.19 | -11.8% | 389 | 53.2% | 0.78 | +18.1% |
| `alpha_5054_ethusdt_5m_gp_ema20_min2_fundz_21_sub_0_5_lo` | ETHUSDT | 5m | long_only | -0.2% | -0.1% | 0.6% | -0.82 | -0.99 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | -42.7% |
| `alpha_5055_ethusdt_4h_kalman_efficiency_trend_40_5_0_25_3_30_so` | ETHUSDT | 4h | short_only | -12.7% | -2.7% | 76.0% | 0.12 | 0.09 | 0.22 | +1.5% | 66 | 40.9% | 1.09 | -65.1% |
| `alpha_5056_ethusdt_1d_hurst_variance_regime_8_48_0_2_2_0_so` | ETHUSDT | 1d | short_only | -74.2% | -20.2% | 76.8% | -0.83 | -0.58 | -1.40 | -48.9% | 49 | 34.7% | 0.48 | +115.2% |
| `alpha_5057_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 4h | long_short | -82.1% | -29.2% | 84.5% | -1.41 | -1.35 | -1.66 | -37.5% | 173 | 40.5% | 0.51 | -65.1% |
| `alpha_5058_ethusdt_1h_asymmetric_semivariance_24_0_32_contrarian` | ETHUSDT | 1h | short_only | -64.9% | -23.1% | 75.9% | -0.37 | -0.73 | 0.45 | +12.6% | 557 | 59.8% | 0.89 | +18.1% |
| `alpha_5059_ethusdt_30m_gp_ema20_min2_sub_ret_8_wic_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -38.2% |
| `alpha_5060_ethusdt_30m_liquidity_sweep_reversal_24_0_38_6_ls` | ETHUSDT | 30m | long_short | -95.8% | -65.1% | 95.9% | -2.57 | -2.46 | -2.89 | -62.0% | 2,031 | 50.1% | 0.73 | -38.2% |
| `alpha_5061_ethusdt_1h_kalman_efficiency_trend_18_3_0_4_3_30_lo` | ETHUSDT | 1h | long_only | -10.7% | -2.8% | 46.7% | 0.06 | 0.50 | -1.05 | -33.9% | 258 | 36.4% | 1.02 | +18.1% |
| `alpha_5062_ethusdt_1d_vwap_volume_dislocation_72_2_3_1_7_absorpt` | ETHUSDT | 1d | short_only | -8.5% | -1.5% | 28.8% | -0.03 | -0.03 | 0.00 | +0.0% | 6 | 50.0% | 0.57 | +115.2% |
| `alpha_5063_ethusdt_15m_gp_ema20_min2_ret_8_sub_fun_0_3_ls` | ETHUSDT | 15m | long_short | -78.3% | -46.3% | 86.0% | -0.92 | -1.00 | -0.70 | -25.6% | 1,295 | 36.7% | 0.88 | -59.1% |
| `alpha_5064_ethusdt_30m_comp_heiken_ma_ibs_revers_dip_in_lo` | ETHUSDT | 30m | long_only | -94.3% | -61.5% | 94.5% | -3.29 | -2.74 | -4.72 | -67.9% | 3,119 | 47.6% | 0.72 | -38.2% |
| `alpha_5065_ethusdt_4h_hurst_variance_regime_8_36_0_16_1_8_ls` | ETHUSDT | 4h | long_short | -85.3% | -31.9% | 90.1% | -0.52 | -0.61 | -0.31 | -35.4% | 805 | 44.2% | 0.87 | -65.1% |
| `alpha_5066_ethusdt_1h_comp_rsi_regime_liquidity_dip_in_lo` | ETHUSDT | 1h | long_only | -39.1% | -11.7% | 45.7% | -0.99 | -1.18 | -0.57 | -8.9% | 244 | 39.8% | 0.70 | +18.1% |
| `alpha_5067_ethusdt_1h_hurst_variance_regime_6_36_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -91.8% | -46.6% | 92.0% | -1.82 | -1.45 | -2.63 | -67.9% | 1,581 | 42.8% | 0.73 | +18.1% |
| `alpha_5068_ethusdt_30m_kalman_efficiency_trend_28_8_0_55_3_30_ls` | ETHUSDT | 30m | long_short | -69.3% | -32.5% | 76.1% | -0.51 | -0.61 | -0.27 | -20.6% | 591 | 31.6% | 0.90 | -38.2% |
| `alpha_5069_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 4h | short_only | +69.7% | +11.2% | 25.4% | 0.59 | 0.81 | 0.05 | -1.4% | 56 | 51.8% | 1.66 | -65.1% |
| `alpha_5070_ethusdt_1h_asymmetric_semivariance_24_0_42_contrarian` | ETHUSDT | 1h | short_only | -65.7% | -23.5% | 72.7% | -0.44 | -0.69 | 0.14 | -4.0% | 484 | 58.1% | 0.86 | +18.1% |
| `alpha_5071_ethusdt_5m_gp_ema20_add_tanh_wick_1_wi_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -42.7% |
| `alpha_5072_ethusdt_15m_comp_asymmetric_ibs_revers_dip_in_ls` | ETHUSDT | 15m | long_short | -99.9% | -94.6% | 99.9% | -7.92 | -6.46 | -12.86 | -93.8% | 7,642 | 45.7% | 0.64 | -59.1% |
| `alpha_5073_ethusdt_1d_hurst_variance_regime_8_72_0_12_1_6_so` | ETHUSDT | 1d | short_only | -74.5% | -20.4% | 75.8% | -0.65 | -0.48 | -1.10 | -43.5% | 61 | 34.4% | 0.60 | +115.2% |
| `alpha_5074_ethusdt_30m_liquidity_sweep_reversal_24_0_38_10_ls` | ETHUSDT | 30m | long_short | -97.5% | -70.8% | 97.6% | -2.55 | -2.46 | -2.79 | -66.3% | 1,752 | 49.8% | 0.72 | -38.2% |
| `alpha_5075_ethusdt_4h_kalman_efficiency_trend_28_3_0_25_3_30_lo` | ETHUSDT | 4h | long_only | +114.4% | +16.5% | 38.2% | 0.63 | 0.67 | 0.53 | +18.0% | 67 | 43.3% | 1.60 | -65.1% |
| `alpha_5076_ethusdt_1d_vwap_volume_dislocation_72_2_3_1_7_absorpt` | ETHUSDT | 1d | short_only | -25.4% | -4.8% | 28.8% | -0.21 | -0.25 | 0.00 | +0.0% | 6 | 33.3% | 0.37 | +115.2% |
| `alpha_5077_ethusdt_1h_gp_ema20_min2_gt05_eff_8_wi_0_3_ls` | ETHUSDT | 1h | long_short | +2.1% | +0.5% | 4.2% | 0.28 | -0.32 | 0.79 | +2.9% | 7 | 57.1% | 1.60 | +18.1% |
| `alpha_5078_ethusdt_1h_liquidity_sweep_reversal_60_0_28_6_so` | ETHUSDT | 1h | short_only | -67.4% | -24.5% | 73.6% | -1.05 | -1.55 | 0.67 | +12.7% | 429 | 52.7% | 0.71 | +18.1% |
| `alpha_5079_ethusdt_15m_gp_ema20_min2_min2_ret_4_wi_0_3_ls` | ETHUSDT | 15m | long_short | -53.4% | -26.7% | 77.5% | -0.25 | -0.27 | -0.20 | -14.1% | 1,080 | 41.3% | 0.96 | -59.1% |
| `alpha_5080_ethusdt_4h_comp_kalman_eff_liquidity_dip_in_so` | ETHUSDT | 4h | short_only | +26.8% | +4.9% | 24.4% | 0.38 | 0.47 | 0.09 | +0.6% | 37 | 59.5% | 1.40 | -65.1% |
| `alpha_5081_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 1h | long_only | -29.0% | -8.2% | 38.8% | -0.16 | 0.13 | -0.91 | -28.1% | 546 | 41.2% | 0.96 | +18.1% |
| `alpha_5082_ethusdt_4h_hurst_variance_regime_8_36_0_2_2_0_ls` | ETHUSDT | 4h | long_short | -80.5% | -27.9% | 85.4% | -0.47 | -0.65 | -0.09 | -21.1% | 725 | 45.2% | 0.88 | -65.1% |
| `alpha_5083_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_3_ls` | ETHUSDT | 1d | long_short | -80.0% | -23.6% | 88.8% | -0.04 | 0.18 | -0.54 | -67.7% | 54 | 64.8% | 1.03 | +115.2% |
| `alpha_5084_ethusdt_30m_kalman_efficiency_trend_12_5_0_25_3_30_lo` | ETHUSDT | 30m | long_only | -0.0% | -0.0% | 44.5% | 0.20 | 0.08 | 0.53 | +12.6% | 650 | 30.8% | 1.05 | -38.2% |
| `alpha_5085_ethusdt_15m_comp_asymmetric_impulse_ef_agree_lo` | ETHUSDT | 15m | long_only | -56.8% | -28.9% | 59.4% | -1.16 | -1.38 | -0.60 | -12.2% | 1,076 | 36.2% | 0.84 | -59.1% |
| `alpha_5086_ethusdt_1h_asymmetric_semivariance_36_0_22_contrarian` | ETHUSDT | 1h | short_only | -74.0% | -28.7% | 85.9% | -0.49 | -1.22 | 1.11 | +65.0% | 420 | 56.9% | 0.86 | +18.1% |
| `alpha_5087_ethusdt_30m_liquidity_sweep_reversal_24_0_28_6_lo` | ETHUSDT | 30m | long_only | -73.3% | -35.5% | 75.6% | -1.40 | -1.50 | -1.14 | -27.9% | 1,101 | 51.5% | 0.80 | -38.2% |
| `alpha_5088_ethusdt_1d_hurst_variance_regime_8_72_0_16_1_8_so` | ETHUSDT | 1d | short_only | -53.6% | -12.0% | 56.2% | -0.37 | -0.21 | -0.78 | -32.6% | 53 | 35.9% | 0.72 | +115.2% |
| `alpha_5089_ethusdt_30m_comp_hurst_vari_liquidity_dip_in_ls` | ETHUSDT | 30m | long_short | -96.5% | -67.0% | 96.8% | -2.34 | -2.23 | -2.64 | -65.2% | 1,693 | 48.4% | 0.73 | -38.2% |
| `alpha_5090_ethusdt_5m_gp_ema20_neg_sub_vsurge_12_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -42.7% |
| `alpha_5091_ethusdt_1h_kalman_efficiency_trend_28_5_0_25_3_30_so` | ETHUSDT | 1h | short_only | -14.4% | -3.8% | 51.9% | 0.05 | -0.03 | 0.20 | +0.2% | 238 | 32.4% | 1.02 | +18.1% |
| `alpha_5092_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 4h | long_short | -86.6% | -33.1% | 90.2% | -1.19 | -1.35 | -0.76 | -28.7% | 162 | 46.9% | 0.55 | -65.1% |
| `alpha_5093_ethusdt_1h_hurst_variance_regime_6_36_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -90.2% | -44.1% | 90.4% | -1.83 | -1.48 | -2.55 | -64.3% | 1,336 | 41.3% | 0.71 | +18.1% |
| `alpha_5094_ethusdt_4h_kalman_efficiency_trend_40_5_0_4_3_30_so` | ETHUSDT | 4h | short_only | -16.6% | -3.6% | 71.5% | 0.08 | 0.05 | 0.16 | -1.1% | 60 | 38.3% | 1.05 | -65.1% |
| `alpha_5095_ethusdt_30m_gp_ema20_min2_max2_ret_8_vo_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -38.2% |
| `alpha_5096_ethusdt_1h_liquidity_sweep_reversal_60_0_28_10_so` | ETHUSDT | 1h | short_only | -56.3% | -18.7% | 70.1% | -0.60 | -1.21 | 1.38 | +38.3% | 384 | 55.5% | 0.83 | +18.1% |
| `alpha_5097_ethusdt_15m_comp_rsi_regime_donchian_b_filter_ls` | ETHUSDT | 15m | long_short | -90.7% | -61.8% | 92.8% | -1.40 | -1.00 | -2.58 | -64.1% | 2,458 | 31.2% | 0.86 | -59.1% |
| `alpha_5098_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust` | ETHUSDT | 1h | long_short | -69.7% | -25.8% | 74.6% | -0.88 | -1.07 | -0.43 | -18.2% | 1,084 | 39.1% | 0.86 | +18.1% |
| `alpha_5099_ethusdt_4h_gp_ema20_min2_mul_eff_16_re_0_5_lo` | ETHUSDT | 4h | long_only | +35.0% | +6.2% | 9.2% | 0.63 | 0.34 | 1.13 | +22.7% | 13 | 61.5% | 5.30 | -65.1% |
| `alpha_5100_ethusdt_1h_asymmetric_semivariance_36_0_32_contrarian` | ETHUSDT | 1h | short_only | -79.7% | -33.0% | 84.6% | -0.73 | -1.02 | -0.07 | -13.8% | 374 | 55.6% | 0.77 | +18.1% |
| `alpha_5101_ethusdt_1d_hurst_variance_regime_8_72_0_2_2_0_so` | ETHUSDT | 1d | short_only | -56.7% | -13.0% | 60.6% | -0.53 | -0.29 | -1.08 | -37.2% | 50 | 36.0% | 0.66 | +115.2% |
| `alpha_5102_ethusdt_30m_liquidity_sweep_reversal_24_0_38_16_ls` | ETHUSDT | 30m | long_short | -97.9% | -72.4% | 98.1% | -2.18 | -2.22 | -2.10 | -61.8% | 1,511 | 53.5% | 0.73 | -38.2% |
| `alpha_5103_ethusdt_15m_gp_ema20_min2_mul_fundz_9_r_0_3_ls` | ETHUSDT | 15m | long_short | -27.4% | -12.2% | 46.1% | -0.33 | -0.71 | 0.96 | +13.8% | 583 | 48.7% | 0.94 | -59.1% |
| `alpha_5104_ethusdt_4h_comp_kalman_eff_ibs_revers_dip_in_so` | ETHUSDT | 4h | short_only | -18.1% | -3.9% | 63.1% | 0.05 | -0.10 | 0.39 | +11.8% | 385 | 50.1% | 1.01 | -65.1% |
| `alpha_5105_ethusdt_30m_kalman_efficiency_trend_40_3_0_25_3_30_ls` | ETHUSDT | 30m | long_short | -53.6% | -22.5% | 63.9% | -0.29 | -0.47 | 0.14 | -3.6% | 520 | 31.0% | 0.94 | -38.2% |
| `alpha_5106_ethusdt_5m_gp_ema20_min2_min2_ret_4_wi_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -42.7% |
| `alpha_5107_ethusdt_4h_hurst_variance_regime_8_48_0_12_1_6_ls` | ETHUSDT | 4h | long_short | -78.0% | -26.2% | 88.5% | -0.31 | -0.29 | -0.36 | -39.5% | 895 | 46.1% | 0.92 | -65.1% |
| `alpha_5108_ethusdt_1h_comp_rsi_regime_ibs_revers_dip_in_lo` | ETHUSDT | 1h | long_only | -65.0% | -23.1% | 72.2% | -1.04 | -0.12 | -3.50 | -59.0% | 1,577 | 51.0% | 0.86 | +18.1% |
| `alpha_5109_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 4h | long_only | -62.2% | -17.7% | 69.4% | -0.86 | -1.26 | 0.17 | +2.3% | 52 | 44.2% | 0.41 | -65.1% |
| `alpha_5110_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_35_so` | ETHUSDT | 1d | short_only | -100.0% | -26.3% | 100.0% | 0.44 | 0.58 | -0.49 | -72.7% | 6 | 50.0% | 0.75 | +115.2% |
| `alpha_5111_ethusdt_30m_comp_hurst_vari_ibs_revers_dip_in_ls` | ETHUSDT | 30m | long_short | -99.0% | -78.1% | 99.0% | -3.96 | -3.57 | -5.13 | -77.7% | 4,272 | 49.7% | 0.70 | -38.2% |
| `alpha_5112_ethusdt_1h_asymmetric_semivariance_36_0_42_contrarian` | ETHUSDT | 1h | short_only | -61.3% | -21.2% | 70.2% | -0.41 | -0.74 | 0.39 | +9.5% | 321 | 55.8% | 0.87 | +18.1% |
| `alpha_5113_ethusdt_4h_kalman_efficiency_trend_28_3_0_4_3_30_lo` | ETHUSDT | 4h | long_only | +132.7% | +18.4% | 36.7% | 0.73 | 0.77 | 0.63 | +22.0% | 55 | 40.0% | 1.79 | -65.1% |
| `alpha_5114_ethusdt_1h_liquidity_sweep_reversal_60_0_28_16_so` | ETHUSDT | 1h | short_only | -43.5% | -13.3% | 55.9% | -0.28 | -0.63 | 0.72 | +20.8% | 326 | 55.2% | 0.90 | +18.1% |
| `alpha_5115_ethusdt_1d_hurst_variance_regime_8_96_0_12_1_6_so` | ETHUSDT | 1d | short_only | -73.5% | -19.9% | 80.2% | -0.67 | -0.72 | -0.51 | -23.4% | 60 | 38.3% | 0.56 | +115.2% |
| `alpha_5116_ethusdt_15m_comp_asymmetric_vwap_volum_dip_in_lo` | ETHUSDT | 15m | long_only | -19.1% | -8.3% | 34.5% | -0.49 | 0.09 | -2.41 | -19.3% | 260 | 40.4% | 0.86 | -59.1% |
| `alpha_5117_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust` | ETHUSDT | 1h | long_short | -53.6% | -17.5% | 65.5% | -0.34 | -0.40 | -0.21 | -15.8% | 1,041 | 37.3% | 0.94 | +18.1% |
| `alpha_5118_ethusdt_30m_liquidity_sweep_reversal_24_0_28_10_lo` | ETHUSDT | 30m | long_only | -78.3% | -39.8% | 79.3% | -1.37 | -1.18 | -1.86 | -43.6% | 942 | 51.3% | 0.79 | -38.2% |
| `alpha_5119_ethusdt_30m_kalman_efficiency_trend_40_3_0_4_3_30_ls` | ETHUSDT | 30m | long_short | -6.5% | -2.2% | 49.6% | 0.16 | 0.40 | -0.40 | -21.6% | 380 | 36.0% | 1.05 | -38.2% |
| `alpha_5120_ethusdt_5m_gp_min2_add_fundz_21_sub_re_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -42.7% |
| `alpha_5121_ethusdt_4h_hurst_variance_regime_8_48_0_16_1_8_ls` | ETHUSDT | 4h | long_short | -78.8% | -26.7% | 87.2% | -0.41 | -0.42 | -0.39 | -37.8% | 782 | 44.9% | 0.89 | -65.1% |
| `alpha_5122_ethusdt_1h_kalman_efficiency_trend_28_5_0_4_3_30_so` | ETHUSDT | 1h | short_only | -2.9% | -0.7% | 49.4% | 0.13 | 0.07 | 0.25 | +3.1% | 194 | 32.5% | 1.06 | +18.1% |
| `alpha_5123_ethusdt_15m_gp_ema20_max2_fundz_21_wick_0_3_ls` | ETHUSDT | 15m | long_short | -84.0% | -52.5% | 86.7% | -1.26 | -0.96 | -2.35 | -50.0% | 755 | 45.8% | 0.81 | -59.1% |
| `alpha_5124_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 4h | long_only | -73.5% | -23.4% | 76.5% | -0.85 | -0.98 | -0.54 | -24.0% | 138 | 49.3% | 0.60 | -65.1% |
| `alpha_5125_ethusdt_1h_asymmetric_semivariance_60_0_22_contrarian` | ETHUSDT | 1h | short_only | -70.6% | -26.4% | 86.6% | -0.41 | -1.20 | 1.49 | +98.6% | 247 | 61.1% | 0.84 | +18.1% |
| `alpha_5126_ethusdt_30m_comp_rsi_regime_ibs_revers_dip_in_ls` | ETHUSDT | 30m | long_short | -98.8% | -76.8% | 98.9% | -3.55 | -3.38 | -3.94 | -77.3% | 5,219 | 49.0% | 0.77 | -38.2% |
| `alpha_5127_nasdaq_1d_gp_ema20_min2_sub_ret_8_vol_0_35_so` | NASDAQ | 1d | short_only | +1.5% | +2.1% | 8.0% | 0.21 | 0.00 | 0.39 | +1.5% | 1 | 100.0% | 999.00 | +8.4% |
| `alpha_5128_nasdaq_4h_comp_hurst_vari_donchian_b_filter_so` | NASDAQ | 4h | short_only | -6.4% | -9.0% | 8.6% | -0.87 | -1.55 | -0.65 | -2.6% | 30 | 30.0% | 0.67 | +8.2% |
| `alpha_5129_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 1h | long_short | -15.2% | -21.2% | 15.9% | -1.55 | -2.25 | -0.53 | -2.4% | 215 | 40.9% | 0.78 | +8.0% |
| `alpha_5130_nasdaq_30m_liquidity_sweep_reversal_24_0_38_10_so` | NASDAQ | 30m | short_only | -21.3% | -29.2% | 25.4% | -2.94 | -4.26 | 0.16 | +0.3% | 218 | 37.6% | 0.60 | +8.0% |
| `alpha_5131_nasdaq_4h_gp_ema20_min2_max2_volr_6_2_0_45_so` | NASDAQ | 4h | short_only | -3.2% | -4.6% | 9.1% | -0.18 | -1.13 | 0.69 | +3.2% | 11 | 54.5% | 0.69 | +8.2% |
| `alpha_5132_nasdaq_1h_asymmetric_semivariance_36_0_42_contrarian` | NASDAQ | 1h | short_only | -11.7% | -16.4% | 14.9% | -1.36 | -2.01 | 0.04 | -0.1% | 63 | 36.5% | 0.60 | +8.0% |
| `alpha_5133_nasdaq_30m_kalman_efficiency_trend_40_3_0_55_3_30_ls` | NASDAQ | 30m | long_short | -9.8% | -13.8% | 13.6% | -1.03 | -0.35 | -2.29 | -7.5% | 78 | 41.0% | 0.75 | +8.0% |
| `alpha_5134_nasdaq_4h_hurst_variance_regime_6_72_0_12_1_6_ls` | NASDAQ | 4h | long_short | -31.5% | -42.1% | 35.6% | -3.05 | -3.71 | -2.05 | -9.2% | 162 | 38.9% | 0.51 | +8.2% |
| `alpha_5135_nasdaq_5m_gp_ema20_min2_min2_fundz_42_0_5_lo` | NASDAQ | 5m | long_only | -0.1% | -0.1% | 0.2% | -1.20 | -1.44 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | +8.1% |
| `alpha_5136_nasdaq_15m_comp_asymmetric_donchian_b_filter_so` | NASDAQ | 15m | short_only | -32.0% | -42.6% | 33.2% | -3.75 | -6.35 | -0.03 | -0.5% | 256 | 24.2% | 0.54 | +8.2% |
| `alpha_5137_nasdaq_1h_hurst_variance_regime_6_72_0_12_1_6_lo` | NASDAQ | 1h | long_only | -22.0% | -30.1% | 23.8% | -2.69 | -2.01 | -3.94 | -12.7% | 272 | 33.5% | 0.65 | +8.0% |
| `alpha_5138_nasdaq_4h_kalman_efficiency_trend_40_5_0_25_3_30_so` | NASDAQ | 4h | short_only | -17.8% | -24.6% | 20.3% | -1.59 | -3.03 | -0.51 | -3.4% | 15 | 20.0% | 0.27 | +8.2% |
| `alpha_5139_nasdaq_15m_gp_ema20_min2_add_volr_8_32_0_3_ls` | NASDAQ | 15m | long_short | -30.4% | -40.7% | 31.3% | -3.35 | -4.76 | -1.79 | -8.0% | 237 | 32.5% | 0.56 | +8.2% |
| `alpha_5140_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 4h | long_only | -7.8% | -11.1% | 9.7% | -1.48 | -0.92 | -2.33 | -5.9% | 20 | 35.0% | 0.38 | +8.2% |
| `alpha_5141_nasdaq_30m_comp_hurst_vari_impulse_ef_agree_so` | NASDAQ | 30m | short_only | -19.4% | -26.8% | 20.4% | -5.94 | -7.00 | -4.07 | -5.0% | 132 | 22.7% | 0.24 | +8.0% |
| `alpha_5142_nasdaq_1h_kalman_efficiency_trend_28_5_0_4_3_30_so` | NASDAQ | 1h | short_only | -9.9% | -14.0% | 12.4% | -1.11 | -0.88 | -1.60 | -4.7% | 40 | 27.5% | 0.57 | +8.0% |
| `alpha_5143_nasdaq_30m_gp_ema20_min2_fundz_21_neg_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.0% |
| `alpha_5144_nasdaq_30m_liquidity_sweep_reversal_40_0_28_6_ls` | NASDAQ | 30m | long_short | -25.8% | -34.9% | 27.3% | -2.79 | -2.82 | -2.73 | -8.7% | 412 | 39.8% | 0.69 | +8.0% |
| `alpha_5145_nasdaq_1h_asymmetric_semivariance_60_0_22_contrarian` | NASDAQ | 1h | short_only | -15.7% | -21.9% | 19.6% | -1.45 | -2.32 | 0.53 | +1.5% | 47 | 44.7% | 0.50 | +8.0% |
| `alpha_5146_nasdaq_1d_gp_ema20_min2_max2_volr_12_0_3_ls` | NASDAQ | 1d | long_short | +3.9% | +5.7% | 9.3% | 0.43 | -1.55 | 2.12 | +11.1% | 2 | 50.0% | 1.72 | +8.4% |
| `alpha_5147_nasdaq_1h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 1h | long_only | -24.0% | -32.7% | 24.4% | -3.93 | -3.55 | -4.72 | -11.2% | 418 | 38.3% | 0.60 | +8.0% |
| `alpha_5148_nasdaq_4h_hurst_variance_regime_6_72_0_16_1_8_ls` | NASDAQ | 4h | long_short | -22.5% | -30.8% | 25.7% | -2.47 | -2.85 | -1.94 | -7.4% | 135 | 37.0% | 0.55 | +8.2% |
| `alpha_5149_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 1h | long_only | -14.5% | -20.2% | 15.6% | -1.94 | -0.37 | -4.35 | -12.9% | 99 | 38.4% | 0.64 | +8.0% |
| `alpha_5150_nasdaq_15m_comp_asymmetric_impulse_ef_agree_so` | NASDAQ | 15m | short_only | -32.3% | -43.1% | 32.7% | -5.09 | -6.73 | -2.48 | -6.8% | 308 | 26.6% | 0.48 | +8.2% |
| `alpha_5151_nasdaq_30m_kalman_efficiency_trend_40_5_0_25_3_30_ls` | NASDAQ | 30m | long_short | -17.0% | -23.6% | 19.9% | -1.34 | -0.64 | -2.77 | -11.7% | 151 | 32.5% | 0.75 | +8.0% |
| `alpha_5152_nasdaq_5m_gp_ema20_min2_mul_ret_8_ret_0_5_lo` | NASDAQ | 5m | long_only | -0.2% | -0.2% | 0.2% | -1.20 | 0.00 | -2.21 | -0.2% | 2 | 0.0% | 0.00 | +8.1% |
| `alpha_5153_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 4h | long_short | -15.2% | -21.1% | 16.9% | -1.85 | -2.39 | -1.02 | -3.4% | 35 | 34.3% | 0.47 | +8.2% |
| `alpha_5154_nasdaq_1h_hurst_variance_regime_6_72_0_16_1_8_lo` | NASDAQ | 1h | long_only | -19.6% | -27.1% | 22.2% | -2.69 | -2.04 | -3.91 | -10.8% | 222 | 32.0% | 0.62 | +8.0% |
| `alpha_5155_nasdaq_30m_liquidity_sweep_reversal_24_0_38_16_so` | NASDAQ | 30m | short_only | -20.3% | -27.9% | 23.5% | -2.56 | -3.79 | 0.35 | +0.7% | 180 | 40.6% | 0.60 | +8.0% |
| `alpha_5156_nasdaq_4h_kalman_efficiency_trend_40_5_0_4_3_30_so` | NASDAQ | 4h | short_only | -13.9% | -19.4% | 17.6% | -1.40 | -3.46 | 0.60 | +2.2% | 10 | 20.0% | 0.22 | +8.2% |
| `alpha_5157_nasdaq_15m_gp_ema20_min2_tanh_ret_32_v_0_3_ls` | NASDAQ | 15m | long_short | -30.3% | -40.7% | 30.5% | -3.03 | -4.95 | -0.52 | -2.9% | 236 | 28.4% | 0.59 | +8.2% |
| `alpha_5158_nasdaq_1h_asymmetric_semivariance_60_0_32_contrarian` | NASDAQ | 1h | short_only | -13.5% | -18.9% | 16.5% | -1.52 | -1.84 | -0.84 | -2.6% | 45 | 42.2% | 0.45 | +8.0% |
| `alpha_5159_nasdaq_4h_comp_hurst_vari_liquidity_dip_in_lo` | NASDAQ | 4h | long_only | -5.0% | -7.2% | 9.7% | -0.61 | 0.02 | -1.77 | -4.9% | 28 | 57.1% | 0.70 | +8.2% |
| `alpha_5160_nasdaq_1h_gp_ema20_min2_mul_ret_8_wic_0_3_ls` | NASDAQ | 1h | long_short | -13.4% | -18.8% | 15.7% | -2.31 | -1.78 | -3.28 | -7.4% | 35 | 34.3% | 0.35 | +8.0% |
| `alpha_5161_nasdaq_30m_comp_heiken_ma_liquidity_dip_in_lo` | NASDAQ | 30m | long_only | -10.1% | -14.2% | 10.5% | -2.60 | -1.62 | -5.36 | -5.6% | 107 | 28.0% | 0.52 | +8.0% |
| `alpha_5162_nasdaq_1d_gp_ema20_min2_gt05_wick_4_l_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.4% |
| `alpha_5163_nasdaq_4h_hurst_variance_regime_6_72_0_2_2_0_ls` | NASDAQ | 4h | long_short | -17.0% | -23.6% | 21.2% | -2.00 | -1.66 | -2.66 | -8.3% | 121 | 36.4% | 0.60 | +8.2% |
| `alpha_5164_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 1h | long_only | -11.0% | -15.4% | 12.0% | -2.04 | -0.83 | -3.88 | -8.6% | 80 | 38.8% | 0.56 | +8.0% |
| `alpha_5165_nasdaq_30m_liquidity_sweep_reversal_40_0_28_6_so` | NASDAQ | 30m | short_only | -17.9% | -24.8% | 21.3% | -2.51 | -3.58 | 0.36 | +0.6% | 233 | 36.0% | 0.62 | +8.0% |
| `alpha_5166_nasdaq_1h_kalman_efficiency_trend_28_5_0_55_3_30_so` | NASDAQ | 1h | short_only | -11.2% | -15.7% | 12.3% | -1.60 | -0.98 | -2.64 | -7.2% | 33 | 27.3% | 0.43 | +8.0% |
| `alpha_5167_nasdaq_15m_comp_asymmetric_ibs_revers_dip_in_ls` | NASDAQ | 15m | long_short | -92.2% | -97.5% | 92.3% | -24.10 | -31.23 | -16.38 | -50.7% | 2,535 | 22.7% | 0.22 | +8.2% |
| `alpha_5168_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 4h | long_only | -13.9% | -19.4% | 15.7% | -2.01 | -1.34 | -3.20 | -8.4% | 19 | 36.8% | 0.30 | +8.2% |
| `alpha_5169_nasdaq_5m_gp_ema20_min2_mul_vsurge_20_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.1% |
| `alpha_5170_nasdaq_30m_kalman_efficiency_trend_40_5_0_4_3_30_ls` | NASDAQ | 30m | long_short | -12.2% | -17.1% | 15.5% | -0.97 | -0.43 | -1.97 | -8.5% | 125 | 36.0% | 0.79 | +8.0% |
| `alpha_5171_nasdaq_1h_asymmetric_semivariance_60_0_42_contrarian` | NASDAQ | 1h | short_only | -12.5% | -17.5% | 14.9% | -1.82 | -1.84 | -1.78 | -3.6% | 35 | 40.0% | 0.33 | +8.0% |
| `alpha_5172_nasdaq_1h_hurst_variance_regime_6_72_0_2_2_0_lo` | NASDAQ | 1h | long_only | -14.5% | -20.3% | 16.9% | -2.18 | -1.48 | -3.42 | -8.7% | 192 | 31.8% | 0.67 | +8.0% |
| `alpha_5173_nasdaq_4h_kalman_efficiency_trend_40_5_0_55_3_30_so` | NASDAQ | 4h | short_only | -8.8% | -12.4% | 9.5% | -0.96 | -2.40 | -0.01 | -0.5% | 7 | 28.6% | 0.19 | +8.2% |
| `alpha_5174_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_3_ls` | NASDAQ | 1d | long_short | +4.1% | +6.0% | 9.3% | 0.43 | -0.89 | 1.52 | +8.3% | 2 | 50.0% | 2.14 | +8.4% |
| `alpha_5175_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_ls` | NASDAQ | 30m | long_short | -22.1% | -30.3% | 28.4% | -2.15 | -2.95 | -0.59 | -2.5% | 339 | 44.2% | 0.74 | +8.0% |
| `alpha_5176_nasdaq_15m_comp_asymmetric_ibs_revers_dip_in_lo` | NASDAQ | 15m | long_only | -73.5% | -85.3% | 73.6% | -20.02 | -23.52 | -15.29 | -31.8% | 1,383 | 21.0% | 0.19 | +8.2% |
| `alpha_5177_nasdaq_4h_hurst_variance_regime_6_96_0_12_1_6_ls` | NASDAQ | 4h | long_short | -25.4% | -34.5% | 30.2% | -2.39 | -3.09 | -1.26 | -5.7% | 142 | 36.6% | 0.57 | +8.2% |
| `alpha_5178_nasdaq_1h_comp_asymmetric_ibs_revers_dip_in_so` | NASDAQ | 1h | short_only | -26.5% | -35.9% | 29.2% | -4.41 | -6.59 | -0.30 | -0.8% | 314 | 39.8% | 0.56 | +8.0% |
| `alpha_5179_nasdaq_30m_gp_ema20_min2_max2_ret_8_wi_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.0% |
| `alpha_5180_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 4h | long_short | -5.2% | -7.4% | 5.6% | -1.16 | -1.52 | -1.17 | -2.6% | 18 | 38.9% | 0.47 | +8.2% |
| `alpha_5181_nasdaq_15m_gp_ema20_min2_max2_ret_16_w_0_35_so` | NASDAQ | 15m | short_only | -32.0% | -42.8% | 33.4% | -3.62 | -5.51 | -1.26 | -5.6% | 230 | 22.2% | 0.51 | +8.2% |
| `alpha_5182_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 1h | long_only | -15.4% | -21.4% | 16.1% | -2.53 | -0.13 | -6.23 | -14.9% | 75 | 37.3% | 0.51 | +8.0% |
| `alpha_5183_nasdaq_30m_kalman_efficiency_trend_18_5_0_4_3_30_so` | NASDAQ | 30m | short_only | -7.3% | -10.4% | 11.8% | -0.69 | -1.60 | 0.60 | +2.0% | 92 | 32.6% | 0.83 | +8.0% |
| `alpha_5184_nasdaq_4h_comp_hurst_vari_liquidity_dip_in_ls` | NASDAQ | 4h | long_short | -3.1% | -4.5% | 17.0% | -0.20 | -1.32 | 1.59 | +6.5% | 56 | 53.6% | 0.93 | +8.2% |
| `alpha_5185_nasdaq_5m_gp_ema20_min2_sub_ret_16_ef_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.1% |
| `alpha_5186_nasdaq_1h_hurst_variance_regime_6_96_0_12_1_6_lo` | NASDAQ | 1h | long_only | -6.7% | -9.6% | 11.4% | -0.73 | -0.49 | -1.18 | -3.8% | 239 | 39.3% | 0.88 | +8.0% |
| `alpha_5187_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 30m | short_only | -12.0% | -16.8% | 20.8% | -1.52 | -3.67 | 4.02 | +9.1% | 195 | 43.6% | 0.76 | +8.0% |
| `alpha_5188_nasdaq_1h_kalman_efficiency_trend_28_8_0_25_3_30_so` | NASDAQ | 1h | short_only | -9.2% | -13.0% | 9.4% | -0.91 | -1.09 | -0.53 | -1.9% | 47 | 29.8% | 0.64 | +8.0% |
| `alpha_5189_nasdaq_30m_comp_hurst_vari_ibs_revers_dip_in_ls` | NASDAQ | 30m | long_short | -68.0% | -80.7% | 69.6% | -11.30 | -11.60 | -11.50 | -35.5% | 1,099 | 31.1% | 0.37 | +8.0% |
| `alpha_5190_nasdaq_4h_gp_ema20_min2_fundz_21_sub_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.2% |
| `alpha_5191_nasdaq_4h_hurst_variance_regime_6_96_0_16_1_8_ls` | NASDAQ | 4h | long_short | -24.7% | -33.7% | 30.0% | -2.56 | -3.70 | -0.54 | -2.4% | 124 | 34.7% | 0.53 | +8.2% |
| `alpha_5192_nasdaq_15m_comp_asymmetric_vwap_volum_dip_in_so` | NASDAQ | 15m | short_only | -3.3% | -4.8% | 4.1% | -1.77 | -2.11 | -0.99 | -0.6% | 43 | 25.6% | 0.56 | +8.2% |
| `alpha_5193_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 1h | long_short | -16.3% | -22.6% | 16.9% | -1.41 | -1.60 | -1.17 | -5.5% | 182 | 40.7% | 0.79 | +8.0% |
| `alpha_5194_nasdaq_4h_kalman_efficiency_trend_40_8_0_25_3_30_so` | NASDAQ | 4h | short_only | -8.1% | -11.5% | 12.8% | -0.62 | -1.69 | 0.43 | +1.6% | 13 | 23.1% | 0.40 | +8.2% |
| `alpha_5195_nasdaq_1d_gp_ema20_min2_fundz_9_sub_w_0_3_ls` | NASDAQ | 1d | long_short | +12.3% | +18.2% | 12.4% | 0.86 | -0.18 | 2.46 | +15.1% | 2 | 100.0% | 999.00 | +8.4% |
| `alpha_5196_nasdaq_30m_liquidity_sweep_reversal_24_0_28_10_lo` | NASDAQ | 30m | long_only | -7.3% | -10.4% | 20.1% | -0.82 | -0.29 | -1.79 | -5.6% | 196 | 48.0% | 0.86 | +8.0% |
| `alpha_5197_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 4h | long_only | -5.1% | -7.3% | 6.0% | -1.20 | -1.54 | -1.42 | -3.1% | 10 | 40.0% | 0.32 | +8.2% |
| `alpha_5198_nasdaq_15m_gp_ema20_min2_max2_fundz_9_0_3_ls` | NASDAQ | 15m | long_short | -56.3% | -69.8% | 57.8% | -5.60 | -6.25 | -4.59 | -21.9% | 656 | 27.1% | 0.54 | +8.2% |
| `alpha_5199_nasdaq_1h_comp_hurst_vari_donchian_b_filter_so` | NASDAQ | 1h | short_only | -6.7% | -9.6% | 10.2% | -1.25 | -0.22 | -3.16 | -5.9% | 73 | 31.5% | 0.69 | +8.0% |
| `alpha_5200_nasdaq_30m_kalman_efficiency_trend_18_5_0_55_3_30_so` | NASDAQ | 30m | short_only | -4.0% | -5.7% | 9.1% | -0.37 | -0.90 | 0.38 | +1.1% | 75 | 37.3% | 0.88 | +8.0% |
| `alpha_5201_nasdaq_1h_hurst_variance_regime_6_96_0_16_1_8_lo` | NASDAQ | 1h | long_only | -6.7% | -9.5% | 13.2% | -0.80 | -0.54 | -1.29 | -3.8% | 193 | 37.8% | 0.86 | +8.0% |
| `alpha_5202_nasdaq_5m_gp_sub_ema20_volr_8_32_max2_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.1% |
| `alpha_5203_nasdaq_30m_comp_heiken_ma_liquidity_dip_in_ls` | NASDAQ | 30m | long_short | -15.3% | -21.3% | 16.0% | -3.12 | -2.64 | -4.41 | -6.2% | 179 | 27.4% | 0.54 | +8.0% |
| `alpha_5204_nasdaq_1h_kalman_efficiency_trend_28_8_0_4_3_30_so` | NASDAQ | 1h | short_only | -11.8% | -16.5% | 12.7% | -1.29 | -0.99 | -1.92 | -5.8% | 40 | 30.0% | 0.52 | +8.0% |
| `alpha_5205_nasdaq_4h_hurst_variance_regime_6_96_0_2_2_0_ls` | NASDAQ | 4h | long_short | -21.4% | -29.4% | 25.1% | -2.63 | -3.20 | -1.62 | -5.2% | 106 | 34.0% | 0.51 | +8.2% |
| `alpha_5206_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 4h | long_only | -10.0% | -14.1% | 11.8% | -1.64 | -1.63 | -1.76 | -4.3% | 8 | 37.5% | 0.28 | +8.2% |
| `alpha_5207_xauusd_1d_kalman_efficiency_trend_28_5_0_25_3_30_lo` | XAUUSD | 1d | long_only | +63.4% | +8.5% | 18.8% | 0.69 | 0.46 | 1.05 | +37.5% | 17 | 58.8% | 3.29 | +91.7% |
| `alpha_5208_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 4h | long_only | +18.6% | +3.5% | 16.3% | 0.42 | -0.01 | 1.09 | +20.1% | 249 | 50.2% | 1.23 | +101.9% |
| `alpha_5209_xauusd_1d_gp_ema20_min2_min2_volr_6_2_0_3_ls` | XAUUSD | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +91.7% |
| `alpha_5210_xauusd_4h_asymmetric_semivariance_36_0_42_momentum_lo` | XAUUSD | 4h | long_only | +38.5% | +6.7% | 20.8% | 0.60 | 0.90 | 0.26 | +4.6% | 104 | 47.1% | 1.51 | +101.9% |
| `alpha_5211_xauusd_1h_comp_asymmetric_impulse_ef_agree_so` | XAUUSD | 1h | short_only | -22.0% | -6.0% | 27.1% | -0.61 | -0.93 | -0.52 | -10.2% | 375 | 38.1% | 0.79 | +102.3% |
| `alpha_5212_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | XAUUSD | 1d | long_short | -8.4% | -1.5% | 16.6% | -0.17 | -0.31 | -0.06 | -2.4% | 28 | 46.4% | 0.81 | +91.7% |
| `alpha_5213_xauusd_30m_gp_ema20_min2_ema20_wick_1_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +85.1% |
| `alpha_5214_xauusd_4h_kalman_efficiency_trend_28_5_0_4_3_30_so` | XAUUSD | 4h | short_only | +5.1% | +1.0% | 16.9% | 0.15 | 0.23 | 0.08 | +0.3% | 55 | 36.4% | 1.16 | +101.9% |
| `alpha_5215_xauusd_1d_hurst_variance_regime_4_48_0_2_2_0_ls` | XAUUSD | 1d | long_short | -17.2% | -3.1% | 26.5% | -0.30 | -0.13 | -0.58 | -12.5% | 140 | 43.6% | 0.84 | +91.7% |
| `alpha_5216_xauusd_4h_comp_rsi_regime_impulse_ef_agree_lo` | XAUUSD | 4h | long_only | +15.9% | +3.0% | 23.5% | 0.34 | -0.28 | 1.23 | +27.2% | 250 | 47.6% | 1.16 | +101.9% |
| `alpha_5217_xauusd_1h_kalman_efficiency_trend_12_8_0_4_3_30_so` | XAUUSD | 1h | short_only | -24.0% | -6.6% | 38.4% | -0.45 | -1.55 | 0.41 | +8.1% | 309 | 30.4% | 0.81 | +102.3% |
| `alpha_5218_xauusd_5m_gp_ema20_min2_sub_ret_16_re_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.6% |
| `alpha_5219_xauusd_4h_liquidity_sweep_reversal_60_0_28_10_so` | XAUUSD | 4h | short_only | -13.4% | -2.8% | 30.2% | -0.24 | -0.05 | -0.53 | -11.1% | 145 | 46.2% | 0.85 | +101.9% |
| `alpha_5220_xauusd_1d_comp_rsi_regime_vwap_volum_dip_in_ls` | XAUUSD | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +91.7% |
| `alpha_5221_xauusd_15m_gp_ema20_min2_mul_ret_32_wi_0_3_ls` | XAUUSD | 15m | long_short | -16.8% | -7.2% | 18.0% | -1.69 | -2.80 | -0.05 | -0.3% | 241 | 41.9% | 0.58 | +58.1% |
| `alpha_5222_xauusd_1d_asymmetric_semivariance_36_0_22_contrarian` | XAUUSD | 1d | long_only | -8.7% | -1.5% | 29.7% | -0.06 | 0.19 | -0.36 | -13.5% | 25 | 60.0% | 0.83 | +91.7% |
| `alpha_5223_xauusd_4h_hurst_variance_regime_4_96_0_12_1_6_lo` | XAUUSD | 4h | long_only | -2.4% | -0.5% | 14.2% | -0.02 | -0.57 | 0.76 | +12.1% | 434 | 44.5% | 0.99 | +101.9% |
| `alpha_5224_xauusd_1d_liquidity_sweep_reversal_40_0_28_16_so` | XAUUSD | 1d | short_only | -62.0% | -14.9% | 64.5% | -1.07 | -0.97 | -1.34 | -42.1% | 26 | 19.2% | 0.15 | +91.7% |
| `alpha_5225_xauusd_1h_gp_ema20_min2_max2_ret_8_wi_0_35_so` | XAUUSD | 1h | short_only | -10.7% | -2.8% | 20.7% | -0.53 | -0.06 | -1.02 | -10.2% | 74 | 44.6% | 0.73 | +102.3% |
| `alpha_5226_xauusd_1h_kalman_efficiency_trend_12_5_0_25_3_30_ls` | XAUUSD | 1h | long_short | -21.0% | -5.7% | 42.0% | -0.20 | -0.81 | 0.65 | +17.9% | 736 | 31.4% | 0.94 | +102.3% |
| `alpha_5227_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 4h | long_only | +55.7% | +9.3% | 16.2% | 0.94 | 0.29 | 1.99 | +44.6% | 205 | 51.7% | 1.56 | +101.9% |
| `alpha_5228_xauusd_4h_asymmetric_semivariance_60_0_22_momentum_lo` | XAUUSD | 4h | long_only | +45.8% | +7.8% | 26.6% | 0.62 | 1.05 | 0.03 | -1.6% | 85 | 48.2% | 1.58 | +101.9% |
| `alpha_5229_xauusd_1h_comp_asymmetric_liquidity_dip_in_ls` | XAUUSD | 1h | long_short | -33.5% | -9.7% | 36.5% | -0.72 | -0.64 | -0.94 | -12.9% | 401 | 42.9% | 0.72 | +102.3% |
| `alpha_5230_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | XAUUSD | 1d | long_short | -15.6% | -2.8% | 21.6% | -0.28 | -0.85 | 0.21 | +3.4% | 27 | 44.4% | 0.60 | +91.7% |
| `alpha_5231_xauusd_30m_gp_ema20_min2_sub_ret_8_vol_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +85.1% |
| `alpha_5232_xauusd_4h_liquidity_sweep_reversal_60_0_28_16_so` | XAUUSD | 4h | short_only | -24.9% | -5.6% | 40.5% | -0.45 | -0.13 | -0.94 | -20.3% | 124 | 49.2% | 0.74 | +101.9% |
| `alpha_5233_xauusd_1d_hurst_variance_regime_4_72_0_12_1_6_ls` | XAUUSD | 1d | long_short | -38.0% | -7.7% | 41.3% | -0.61 | -0.64 | -0.61 | -17.4% | 161 | 42.2% | 0.69 | +91.7% |
| `alpha_5234_xauusd_1d_kalman_efficiency_trend_18_3_0_4_3_30_so` | XAUUSD | 1d | short_only | -3.7% | -0.6% | 24.2% | -0.04 | -0.71 | 0.69 | +14.2% | 14 | 21.4% | 0.87 | +91.7% |
| `alpha_5235_xauusd_5m_gp_ema20_min2_min2_ret_32_w_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.6% |
| `alpha_5236_xauusd_4h_comp_heiken_ma_impulse_ef_agree_ls` | XAUUSD | 4h | long_short | -15.2% | -3.2% | 36.5% | -0.19 | -0.93 | 0.82 | +21.4% | 427 | 44.5% | 0.93 | +101.9% |
| `alpha_5237_xauusd_15m_gp_ema20_min2_sub_ret_8_wic_0_35_so` | XAUUSD | 15m | short_only | -34.7% | -15.9% | 43.8% | -1.35 | -2.45 | 0.67 | +6.5% | 399 | 30.3% | 0.72 | +58.1% |
| `alpha_5238_ethusdt_4h_gp_ema20_min2_min2_ret_8_wi_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -65.1% |
| `alpha_5239_ethusdt_30m_kalman_efficiency_trend_18_8_0_4_3_30_so` | ETHUSDT | 30m | short_only | -44.3% | -17.7% | 58.8% | -0.32 | -0.85 | 0.93 | +28.8% | 444 | 30.6% | 0.93 | -38.2% |
| `alpha_5240_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 1h | long_only | +24.7% | +5.7% | 27.1% | 0.38 | 0.99 | -1.27 | -24.5% | 419 | 43.9% | 1.12 | +18.1% |
| `alpha_5241_ethusdt_1d_gp_ema20_min2_ret_32_sub_wi_0_35_so` | ETHUSDT | 1d | short_only | +64.5% | +8.7% | 47.2% | 0.41 | 0.24 | 0.83 | +52.7% | 13 | 69.2% | 2.15 | +115.2% |
| `alpha_5242_ethusdt_4h_comp_rsi_regime_vwap_volum_filter_so` | ETHUSDT | 4h | short_only | +18.7% | +3.5% | 60.0% | 0.27 | 0.13 | 0.61 | +25.7% | 246 | 42.7% | 1.12 | -65.1% |
| `alpha_5243_ethusdt_15m_kalman_efficiency_trend_12_3_0_25_3_30_ls` | ETHUSDT | 15m | long_short | -43.4% | -20.6% | 66.8% | -0.15 | -0.16 | -0.11 | -11.1% | 1,959 | 31.4% | 0.98 | -59.1% |
| `alpha_5244_ethusdt_1h_liquidity_sweep_reversal_60_0_38_6_so` | ETHUSDT | 1h | short_only | -62.5% | -21.8% | 67.6% | -1.05 | -1.55 | 0.53 | +9.2% | 395 | 52.1% | 0.72 | +18.1% |
| `alpha_5245_ethusdt_5m_gp_sub_ema20_ret_4_min2_add_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 3.4% | 0.02 | -0.81 | 1.80 | +1.9% | 11 | 36.4% | 1.02 | -42.7% |
| `alpha_5246_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 4h | long_short | -41.0% | -10.0% | 49.9% | -0.64 | -0.53 | -1.17 | -16.1% | 71 | 47.9% | 0.63 | -65.1% |
| `alpha_5247_ethusdt_1d_hurst_variance_regime_8_96_0_16_1_8_so` | ETHUSDT | 1d | short_only | -60.4% | -14.3% | 68.2% | -0.54 | -0.50 | -0.64 | -25.4% | 49 | 32.6% | 0.57 | +115.2% |
| `alpha_5248_ethusdt_15m_comp_rsi_regime_donchian_b_filter_lo` | ETHUSDT | 15m | long_only | -80.1% | -48.1% | 82.0% | -1.53 | -1.20 | -2.37 | -48.8% | 1,239 | 29.8% | 0.80 | -59.1% |
| `alpha_5249_ethusdt_1h_asymmetric_semivariance_60_0_32_contrarian` | ETHUSDT | 1h | short_only | -58.1% | -19.6% | 80.5% | -0.32 | -1.10 | 1.51 | +89.6% | 221 | 62.9% | 0.87 | +18.1% |
| `alpha_5250_ethusdt_30m_liquidity_sweep_reversal_40_0_28_6_ls` | ETHUSDT | 30m | long_short | -91.7% | -56.4% | 92.1% | -2.11 | -2.01 | -2.39 | -53.9% | 1,644 | 52.1% | 0.75 | -38.2% |
| `alpha_5251_ethusdt_4h_kalman_efficiency_trend_28_3_0_55_3_30_lo` | ETHUSDT | 4h | long_only | +142.7% | +19.4% | 41.9% | 0.79 | 0.92 | 0.47 | +14.0% | 45 | 46.7% | 2.05 | -65.1% |
| `alpha_5252_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -38.2% |
| `alpha_5253_ethusdt_30m_comp_heiken_ma_liquidity_dip_in_ls` | ETHUSDT | 30m | long_short | -60.9% | -26.8% | 65.1% | -1.51 | -1.70 | -1.03 | -17.5% | 737 | 32.8% | 0.73 | -38.2% |
| `alpha_5254_ethusdt_4h_hurst_variance_regime_8_48_0_2_2_0_ls` | ETHUSDT | 4h | long_short | -68.2% | -20.5% | 85.8% | -0.30 | -0.53 | 0.19 | -3.2% | 691 | 45.4% | 0.92 | -65.1% |
| `alpha_5255_ethusdt_1h_kalman_efficiency_trend_28_5_0_55_3_30_so` | ETHUSDT | 1h | short_only | +7.6% | +1.9% | 42.6% | 0.21 | 0.11 | 0.40 | +10.2% | 160 | 33.8% | 1.10 | +18.1% |
| `alpha_5256_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_absor` | ETHUSDT | 30m | long_only | -77.3% | -38.9% | 77.5% | -1.85 | -2.23 | -0.96 | -21.7% | 908 | 54.6% | 0.71 | -38.2% |
| `alpha_5257_ethusdt_15m_gp_ema20_min2_fundz_42_sub_0_3_ls` | ETHUSDT | 15m | long_short | -63.1% | -33.3% | 80.7% | -0.43 | -0.31 | -0.86 | -28.6% | 1,020 | 45.8% | 0.93 | -59.1% |
| `alpha_5258_ethusdt_1h_comp_rsi_regime_vwap_volum_dip_in_so` | ETHUSDT | 1h | short_only | +1.2% | +0.3% | 2.7% | 0.23 | -0.52 | 0.71 | +2.0% | 3 | 33.3% | 2.67 | +18.1% |
| `alpha_5259_ethusdt_1h_hurst_variance_regime_6_48_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -91.1% | -45.4% | 91.3% | -1.66 | -0.96 | -3.16 | -75.7% | 1,675 | 44.1% | 0.76 | +18.1% |
| `alpha_5260_ethusdt_1h_asymmetric_semivariance_60_0_42_contrarian` | ETHUSDT | 1h | short_only | -35.3% | -10.3% | 69.4% | -0.11 | -0.85 | 1.56 | +86.0% | 175 | 60.6% | 0.95 | +18.1% |
| `alpha_5261_ethusdt_1d_gp_ema20_min2_sub_ret_8_wic_0_3_ls` | ETHUSDT | 1d | long_short | -99.5% | -58.8% | 99.9% | 0.01 | -0.98 | 0.73 | -63.2% | 18 | 44.4% | 0.51 | +115.2% |
| `alpha_5262_ethusdt_30m_hurst_variance_regime_3_36_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -96.9% | -68.5% | 97.2% | -3.73 | -3.38 | -4.48 | -74.0% | 2,868 | 37.9% | 0.67 | -38.2% |
| `alpha_5263_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 4h | long_short | -59.6% | -16.6% | 68.8% | -0.80 | -1.07 | -0.04 | -3.1% | 71 | 56.3% | 0.59 | -65.1% |
| `alpha_5264_ethusdt_15m_kalman_efficiency_trend_12_3_0_25_3_30_so` | ETHUSDT | 15m | short_only | +20.5% | +7.9% | 43.8% | 0.39 | 0.24 | 0.86 | +17.1% | 967 | 33.1% | 1.07 | -59.1% |
| `alpha_5265_ethusdt_1h_liquidity_sweep_reversal_60_0_38_10_so` | ETHUSDT | 1h | short_only | -50.0% | -15.9% | 64.7% | -0.55 | -1.19 | 1.36 | +36.6% | 356 | 55.6% | 0.85 | +18.1% |
| `alpha_5266_ethusdt_5m_gp_sub_ema20_wick_4_min2_gt_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -42.7% |
| `alpha_5267_ethusdt_15m_comp_rsi_regime_vwap_volum_dip_in_ls` | ETHUSDT | 15m | long_short | +2.9% | +1.2% | 1.2% | 0.64 | 0.80 | -0.03 | -0.0% | 8 | 50.0% | 2.59 | -59.1% |
| `alpha_5268_ethusdt_1d_hurst_variance_regime_8_96_0_2_2_0_so` | ETHUSDT | 1d | short_only | -61.6% | -14.8% | 69.3% | -0.63 | -0.61 | -0.73 | -22.9% | 39 | 25.6% | 0.50 | +115.2% |
| `alpha_5269_ethusdt_30m_liquidity_sweep_reversal_24_0_28_16_lo` | ETHUSDT | 30m | long_only | -81.3% | -42.7% | 83.4% | -1.23 | -0.93 | -2.01 | -51.6% | 789 | 53.0% | 0.79 | -38.2% |
| `alpha_5270_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 1h | long_short | -32.4% | -9.4% | 46.2% | -0.38 | -0.45 | -0.21 | -7.9% | 528 | 41.5% | 0.91 | +18.1% |
| `alpha_5271_ethusdt_4h_kalman_efficiency_trend_40_5_0_55_3_30_so` | ETHUSDT | 4h | short_only | +2.4% | +0.5% | 64.2% | 0.18 | -0.03 | 0.72 | +31.3% | 47 | 40.4% | 1.15 | -65.1% |
| `alpha_5272_ethusdt_4h_comp_heiken_ma_vwap_volum_filter_so` | ETHUSDT | 4h | short_only | +24.7% | +4.5% | 55.5% | 0.30 | 0.12 | 0.73 | +33.9% | 242 | 42.6% | 1.13 | -65.1% |
| `alpha_5273_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_absor` | ETHUSDT | 30m | long_only | -84.1% | -45.7% | 85.5% | -1.98 | -2.11 | -1.65 | -33.9% | 845 | 59.5% | 0.70 | -38.2% |
| `alpha_5274_ethusdt_1h_gp_ema20_sub_volr_6_24_wick_0_3_ls` | ETHUSDT | 1h | long_short | +1.6% | +0.4% | 3.6% | 0.17 | 0.07 | 0.37 | +1.3% | 6 | 33.3% | 1.58 | +18.1% |
| `alpha_5275_ethusdt_30m_kalman_efficiency_trend_40_3_0_55_3_30_ls` | ETHUSDT | 30m | long_short | +40.4% | +11.9% | 42.3% | 0.48 | 0.89 | -0.39 | -20.9% | 282 | 39.0% | 1.16 | -38.2% |
| `alpha_5276_ethusdt_4h_hurst_variance_regime_8_72_0_12_1_6_ls` | ETHUSDT | 4h | long_short | -95.1% | -45.3% | 96.1% | -0.98 | -1.23 | -0.38 | -36.0% | 894 | 41.5% | 0.78 | -65.1% |
| `alpha_5277_ethusdt_15m_gp_ema20_min2_fundz_42_ltm0_0_35_so` | ETHUSDT | 15m | short_only | -66.8% | -36.1% | 76.5% | -0.65 | -0.37 | -1.48 | -41.2% | 756 | 43.2% | 0.89 | -59.1% |
| `alpha_5278_ethusdt_1h_comp_heiken_ma_liquidity_dip_in_lo` | ETHUSDT | 1h | long_only | -27.1% | -7.6% | 33.6% | -0.59 | -0.90 | 0.20 | +1.9% | 265 | 38.5% | 0.79 | +18.1% |
| `alpha_5279_ethusdt_5m_gp_ema20_min2_ret_4_ret_8_0_5_lo` | ETHUSDT | 5m | long_only | -7.0% | -4.8% | 16.2% | -0.24 | 0.09 | -0.86 | -7.2% | 279 | 31.9% | 0.94 | -42.7% |
| `alpha_5280_ethusdt_30m_liquidity_sweep_reversal_24_0_38_6_lo` | ETHUSDT | 30m | long_only | -69.7% | -32.8% | 71.3% | -1.35 | -1.33 | -1.41 | -31.1% | 1,005 | 51.0% | 0.79 | -38.2% |
| `alpha_5281_ethusdt_15m_kalman_efficiency_trend_12_3_0_4_3_30_ls` | ETHUSDT | 15m | long_short | -27.8% | -12.4% | 58.7% | 0.00 | -0.12 | 0.38 | +5.5% | 1,516 | 31.2% | 1.00 | -59.1% |
| `alpha_5282_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 4h | long_only | -79.1% | -26.9% | 81.5% | -0.88 | -0.99 | -0.62 | -29.8% | 116 | 45.7% | 0.58 | -65.1% |
| `alpha_5283_ethusdt_30m_comp_rsi_regime_donchian_b_filter_so` | ETHUSDT | 30m | short_only | -59.1% | -25.7% | 67.8% | -0.62 | -0.88 | 0.04 | -4.0% | 744 | 32.4% | 0.89 | -38.2% |
| `alpha_5284_ethusdt_1h_liquidity_sweep_reversal_60_0_38_16_so` | ETHUSDT | 1h | short_only | -41.5% | -12.6% | 54.7% | -0.31 | -0.67 | 0.64 | +17.4% | 303 | 54.1% | 0.89 | +18.1% |
| `alpha_5285_ethusdt_1d_gp_ema20_min2_ret_8_sub_eff_0_3_ls` | ETHUSDT | 1d | long_short | -37.1% | -7.4% | 78.7% | 0.02 | -0.44 | 1.29 | +109.0% | 35 | 40.0% | 1.03 | +115.2% |
| `alpha_5286_ethusdt_1h_hurst_variance_regime_6_48_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -89.8% | -43.5% | 90.0% | -1.64 | -0.86 | -3.31 | -75.6% | 1,447 | 42.7% | 0.75 | +18.1% |
| `alpha_5287_ethusdt_15m_comp_asymmetric_donchian_b_filter_so` | ETHUSDT | 15m | short_only | -29.0% | -13.0% | 58.4% | -0.19 | -0.02 | -0.80 | -17.1% | 889 | 34.9% | 0.97 | -59.1% |
| `alpha_5288_ethusdt_4h_kalman_efficiency_trend_40_8_0_25_3_30_so` | ETHUSDT | 4h | short_only | +37.4% | +6.6% | 66.6% | 0.36 | 0.20 | 0.76 | +37.9% | 67 | 40.3% | 1.31 | -65.1% |
| `alpha_5289_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 1h | long_short | -23.4% | -6.5% | 46.9% | -0.13 | -0.04 | -0.34 | -12.9% | 518 | 38.0% | 0.97 | +18.1% |
| `alpha_5290_ethusdt_30m_hurst_variance_regime_3_36_0_12_1_6_so` | ETHUSDT | 30m | short_only | -97.9% | -72.5% | 98.3% | -3.72 | -3.79 | -3.59 | -61.2% | 3,474 | 39.8% | 0.70 | -38.2% |
| `alpha_5291_ethusdt_4h_gp_ema20_min2_mul_ret_4_vsu_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -65.1% |
| `alpha_5292_ethusdt_30m_kalman_efficiency_trend_40_5_0_25_3_30_ls` | ETHUSDT | 30m | long_short | -53.1% | -22.2% | 65.4% | -0.23 | -0.38 | 0.15 | -4.1% | 604 | 31.9% | 0.96 | -38.2% |
| `alpha_5293_ethusdt_4h_comp_rsi_regime_vwap_volum_dip_in_so` | ETHUSDT | 4h | short_only | +8.1% | +1.6% | 7.1% | 0.45 | -0.35 | 1.49 | +11.9% | 3 | 66.7% | 3.38 | -65.1% |
| `alpha_5294_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_absor` | ETHUSDT | 30m | long_short | -93.7% | -60.1% | 93.8% | -2.64 | -2.64 | -2.64 | -54.7% | 1,797 | 53.2% | 0.71 | -38.2% |
| `alpha_5295_ethusdt_5m_gp_sub_ema20_volr_6_24_max2_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -42.7% |
| `alpha_5296_ethusdt_1h_kalman_efficiency_trend_18_3_0_55_3_30_lo` | ETHUSDT | 1h | long_only | +5.8% | +1.4% | 39.7% | 0.18 | 0.59 | -0.76 | -25.2% | 197 | 34.0% | 1.09 | +18.1% |
| `alpha_5297_ethusdt_4h_hurst_variance_regime_8_72_0_16_1_8_ls` | ETHUSDT | 4h | long_short | -91.8% | -39.4% | 93.7% | -0.86 | -1.11 | -0.25 | -27.1% | 767 | 39.6% | 0.79 | -65.1% |
| `alpha_5298_ethusdt_30m_liquidity_sweep_reversal_24_0_38_10_lo` | ETHUSDT | 30m | long_only | -71.5% | -34.1% | 73.0% | -1.19 | -0.82 | -2.10 | -45.3% | 869 | 50.5% | 0.81 | -38.2% |
| `alpha_5299_ethusdt_15m_comp_heiken_ma_vwap_volum_dip_in_ls` | ETHUSDT | 15m | long_short | -24.3% | -10.7% | 25.2% | -1.63 | -1.13 | -3.86 | -11.9% | 348 | 33.9% | 0.65 | -59.1% |
| `alpha_5300_ethusdt_1d_gp_ema20_min2_ret_16_sub_re_0_35_so` | ETHUSDT | 1d | short_only | +219.1% | +21.4% | 56.4% | 0.78 | 0.36 | 1.76 | +143.2% | 16 | 50.0% | 3.64 | +115.2% |
| `alpha_5301_ethusdt_15m_kalman_efficiency_trend_12_3_0_4_3_30_so` | ETHUSDT | 15m | short_only | +37.9% | +13.9% | 40.3% | 0.54 | 0.47 | 0.80 | +14.0% | 735 | 32.6% | 1.10 | -59.1% |
| `alpha_5302_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp` | ETHUSDT | 4h | long_only | -72.6% | -22.8% | 73.4% | -1.29 | -1.29 | -1.44 | -25.1% | 78 | 48.7% | 0.40 | -65.1% |
| `alpha_5303_ethusdt_1h_hurst_variance_regime_6_48_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -87.1% | -40.2% | 87.4% | -1.71 | -1.27 | -2.65 | -63.2% | 1,204 | 42.2% | 0.72 | +18.1% |
| `alpha_5304_ethusdt_15m_gp_ema20_min2_min2_ret_32_v_0_3_ls` | ETHUSDT | 15m | long_short | +61.5% | +21.5% | 43.7% | 0.66 | 0.81 | 0.24 | +1.7% | 755 | 39.9% | 1.12 | -59.1% |
| `alpha_5305_ethusdt_30m_comp_heiken_ma_ibs_revers_dip_in_ls` | ETHUSDT | 30m | long_short | -99.6% | -84.7% | 99.7% | -4.10 | -4.17 | -3.95 | -81.3% | 6,204 | 48.0% | 0.75 | -38.2% |
| `alpha_5306_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 1h | long_only | +22.2% | +5.1% | 28.5% | 0.32 | 0.81 | -0.89 | -23.7% | 371 | 45.0% | 1.11 | +18.1% |
| `alpha_5307_ethusdt_30m_liquidity_sweep_reversal_16_0_38_10_so` | ETHUSDT | 30m | short_only | -93.8% | -60.4% | 94.2% | -2.23 | -2.41 | -1.73 | -41.4% | 1,083 | 47.7% | 0.67 | -38.2% |
| `alpha_5308_ethusdt_1h_kalman_efficiency_trend_28_8_0_25_3_30_so` | ETHUSDT | 1h | short_only | -8.5% | -2.2% | 50.3% | 0.11 | -0.26 | 0.79 | +34.4% | 247 | 33.6% | 1.04 | +18.1% |
| `alpha_5309_ethusdt_4h_hurst_variance_regime_8_72_0_2_2_0_ls` | ETHUSDT | 4h | long_short | -94.2% | -43.5% | 95.0% | -1.18 | -1.47 | -0.52 | -35.9% | 645 | 38.5% | 0.70 | -65.1% |
| `alpha_5310_ethusdt_30m_gp_ema20_mul_add_wick_1_wic_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -38.2% |
| `alpha_5311_ethusdt_1h_comp_heiken_ma_vwap_volum_dip_in_so` | ETHUSDT | 1h | short_only | -2.1% | -0.5% | 7.5% | -0.13 | -0.66 | 0.47 | +2.8% | 66 | 42.4% | 0.88 | +18.1% |
| `alpha_5312_ethusdt_1d_gp_ema20_min2_ret_32_sub_fu_0_3_ls` | ETHUSDT | 1d | long_short | -44.8% | -9.4% | 87.7% | 0.25 | 0.14 | 0.70 | +50.1% | 30 | 40.0% | 1.05 | +115.2% |
| `alpha_5313_ethusdt_4h_kalman_efficiency_trend_40_8_0_4_3_30_so` | ETHUSDT | 4h | short_only | +20.4% | +3.8% | 71.2% | 0.29 | 0.19 | 0.54 | +21.5% | 58 | 37.9% | 1.25 | -65.1% |
| `alpha_5314_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_absor` | ETHUSDT | 30m | long_short | -96.1% | -66.0% | 96.4% | -2.60 | -2.70 | -2.35 | -52.7% | 1,668 | 58.3% | 0.71 | -38.2% |
| `alpha_5315_ethusdt_5m_gp_sub_ema20_eff_8_add_gt05_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -42.7% |
| `alpha_5316_ethusdt_30m_hurst_variance_regime_3_36_0_16_1_8_so` | ETHUSDT | 30m | short_only | -96.6% | -67.5% | 97.1% | -3.75 | -3.75 | -3.80 | -59.0% | 2,837 | 38.8% | 0.68 | -38.2% |
| `alpha_5317_ethusdt_15m_comp_asymmetric_ibs_revers_dip_in_lo` | ETHUSDT | 15m | long_only | -97.8% | -78.8% | 97.9% | -6.25 | -5.16 | -10.10 | -75.9% | 3,761 | 45.2% | 0.59 | -59.1% |
| `alpha_5318_nasdaq_1d_gp_ema20_min2_ret_32_sub_vo_0_35_so` | NASDAQ | 1d | short_only | +3.9% | +5.7% | 9.5% | 0.41 | -0.94 | 1.52 | +8.3% | 2 | 50.0% | 2.03 | +8.4% |
| `alpha_5319_nasdaq_4h_comp_heiken_ma_donchian_b_filter_so` | NASDAQ | 4h | short_only | -7.6% | -10.8% | 11.7% | -0.62 | -0.61 | -0.72 | -4.1% | 22 | 45.5% | 0.68 | +8.2% |
| `alpha_5320_nasdaq_30m_liquidity_sweep_reversal_40_0_28_16_so` | NASDAQ | 30m | short_only | -15.3% | -21.3% | 18.8% | -1.73 | -2.96 | 0.64 | +1.8% | 165 | 43.6% | 0.69 | +8.0% |
| `alpha_5321_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 1h | long_short | -12.9% | -18.1% | 15.0% | -1.55 | -1.31 | -2.00 | -6.6% | 148 | 41.2% | 0.74 | +8.0% |
| `alpha_5322_nasdaq_4h_gp_ema20_min2_fundz_9_neg_v_0_45_so` | NASDAQ | 4h | short_only | -8.4% | -11.9% | 16.1% | -0.57 | -1.85 | 1.18 | +5.8% | 29 | 55.2% | 0.68 | +8.2% |
| `alpha_5323_nasdaq_15m_kalman_efficiency_trend_12_3_0_25_3_30_so` | NASDAQ | 15m | short_only | -35.7% | -47.1% | 38.8% | -3.94 | -7.00 | -0.21 | -1.4% | 308 | 20.8% | 0.53 | +8.2% |
| `alpha_5324_nasdaq_1h_hurst_variance_regime_6_96_0_2_2_0_lo` | NASDAQ | 1h | long_only | -9.6% | -13.6% | 13.9% | -1.35 | -1.02 | -1.95 | -5.3% | 182 | 34.1% | 0.78 | +8.0% |
| `alpha_5325_nasdaq_30m_kalman_efficiency_trend_40_5_0_55_3_30_ls` | NASDAQ | 30m | long_short | -11.7% | -16.4% | 15.9% | -1.05 | -0.85 | -1.46 | -5.4% | 102 | 37.2% | 0.75 | +8.0% |
| `alpha_5326_nasdaq_5m_gp_ema20_min2_min2_vsurge_3_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.1% |
| `alpha_5327_nasdaq_4h_hurst_variance_regime_8_36_0_12_1_6_ls` | NASDAQ | 4h | long_short | -23.9% | -32.6% | 32.4% | -2.04 | -2.81 | -0.60 | -3.1% | 129 | 41.1% | 0.62 | +8.2% |
| `alpha_5328_nasdaq_1h_comp_rsi_regime_donchian_b_filter_so` | NASDAQ | 1h | short_only | -5.5% | -7.9% | 8.8% | -0.47 | -1.00 | 0.24 | +0.6% | 84 | 34.5% | 0.85 | +8.0% |
| `alpha_5329_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 4h | long_short | -9.7% | -13.7% | 11.0% | -1.53 | -1.61 | -1.46 | -3.6% | 16 | 37.5% | 0.41 | +8.2% |
| `alpha_5330_nasdaq_15m_gp_ema20_min2_max2_volr_12_0_35_so` | NASDAQ | 15m | short_only | -19.6% | -27.1% | 20.3% | -1.90 | -2.99 | -0.34 | -1.9% | 158 | 29.1% | 0.66 | +8.2% |
| `alpha_5331_nasdaq_30m_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 30m | long_only | -55.7% | -69.1% | 55.8% | -11.17 | -11.67 | -10.86 | -25.5% | 897 | 32.4% | 0.36 | +8.0% |
| `alpha_5332_nasdaq_4h_kalman_efficiency_trend_40_8_0_4_3_30_so` | NASDAQ | 4h | short_only | -9.4% | -13.3% | 14.3% | -0.82 | -2.35 | 0.66 | +2.7% | 11 | 18.2% | 0.34 | +8.2% |
| `alpha_5333_nasdaq_30m_hurst_variance_regime_3_48_0_12_1_6_lo` | NASDAQ | 30m | long_only | -49.2% | -62.3% | 50.6% | -7.13 | -9.46 | -5.21 | -19.4% | 723 | 31.4% | 0.46 | +8.0% |
| `alpha_5334_nasdaq_1h_gp_ema20_min2_gt10_volr_6_2_0_3_ls` | NASDAQ | 1h | long_short | -0.9% | -1.3% | 1.7% | -0.97 | -1.59 | 0.24 | +0.1% | 6 | 66.7% | 0.28 | +8.0% |
| `alpha_5335_nasdaq_15m_comp_rsi_regime_donchian_b_filter_ls` | NASDAQ | 15m | long_short | -57.5% | -70.9% | 58.2% | -5.30 | -6.41 | -3.40 | -17.9% | 749 | 24.7% | 0.58 | +8.2% |
| `alpha_5336_nasdaq_30m_liquidity_sweep_reversal_40_0_38_6_so` | NASDAQ | 30m | short_only | -17.1% | -23.7% | 19.0% | -2.64 | -3.22 | -1.04 | -1.9% | 203 | 36.5% | 0.59 | +8.0% |
| `alpha_5337_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_absorp` | NASDAQ | 30m | long_only | -7.3% | -10.4% | 9.2% | -2.05 | -1.64 | -2.79 | -4.2% | 50 | 50.0% | 0.48 | +8.0% |
| `alpha_5338_nasdaq_1h_kalman_efficiency_trend_28_8_0_55_3_30_so` | NASDAQ | 1h | short_only | -16.8% | -23.3% | 17.8% | -2.00 | -1.86 | -2.30 | -7.0% | 39 | 23.1% | 0.40 | +8.0% |
| `alpha_5339_nasdaq_1d_gp_ema20_add_ret_32_sub_ret_0_3_ls` | NASDAQ | 1d | long_short | +4.2% | +6.1% | 7.5% | 0.41 | 0.04 | 0.83 | +4.3% | 3 | 66.7% | 2.33 | +8.4% |
| `alpha_5340_nasdaq_1h_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | NASDAQ | 1h | long_only | -7.4% | -10.5% | 7.7% | -2.14 | -1.57 | -3.40 | -3.7% | 51 | 35.3% | 0.53 | +8.0% |
| `alpha_5341_nasdaq_4h_hurst_variance_regime_8_36_0_16_1_8_ls` | NASDAQ | 4h | long_short | -26.2% | -35.5% | 33.5% | -2.41 | -3.21 | -0.97 | -4.4% | 114 | 37.7% | 0.54 | +8.2% |
| `alpha_5342_nasdaq_15m_kalman_efficiency_trend_12_3_0_4_3_30_so` | NASDAQ | 15m | short_only | -29.7% | -39.8% | 32.7% | -3.56 | -6.09 | 0.14 | +0.2% | 246 | 21.5% | 0.55 | +8.2% |
| `alpha_5343_nasdaq_30m_gp_ema20_min2_eff_8_max2_vo_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.0% |
| `alpha_5344_nasdaq_4h_comp_rsi_regime_impulse_ef_agree_so` | NASDAQ | 4h | short_only | +2.2% | +3.2% | 7.7% | 0.31 | -0.08 | 0.97 | +2.9% | 31 | 32.3% | 1.14 | +8.2% |
| `alpha_5345_nasdaq_5m_gp_ema20_min2_ret_32_vsurge_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.1% | 0.8% | 0.12 | -0.74 | 1.11 | +0.2% | 10 | 60.0% | 1.08 | +8.1% |
| `alpha_5346_nasdaq_30m_liquidity_sweep_reversal_40_0_28_16_ls` | NASDAQ | 30m | long_short | -30.9% | -41.4% | 37.0% | -2.85 | -3.30 | -2.21 | -10.3% | 295 | 45.1% | 0.64 | +8.0% |
| `alpha_5347_nasdaq_1h_hurst_variance_regime_8_36_0_12_1_6_lo` | NASDAQ | 1h | long_only | -26.1% | -35.4% | 30.8% | -3.29 | -1.32 | -7.04 | -20.1% | 278 | 38.1% | 0.58 | +8.0% |
| `alpha_5348_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 4h | long_short | -1.9% | -2.8% | 2.5% | -1.68 | -2.70 | 2.99 | +0.5% | 5 | 20.0% | 0.22 | +8.2% |
| `alpha_5349_nasdaq_15m_comp_rsi_regime_donchian_b_filter_so` | NASDAQ | 15m | short_only | -35.6% | -47.0% | 39.0% | -3.52 | -7.16 | 0.59 | +2.4% | 354 | 22.9% | 0.58 | +8.2% |
| `alpha_5350_nasdaq_4h_kalman_efficiency_trend_40_8_0_55_3_30_so` | NASDAQ | 4h | short_only | -13.8% | -19.2% | 15.9% | -1.34 | -2.77 | 0.17 | +0.3% | 10 | 20.0% | 0.13 | +8.2% |
| `alpha_5351_nasdaq_1d_gp_ema20_min2_sub_ret_8_vsu_0_3_ls` | NASDAQ | 1d | long_short | -2.5% | -3.5% | 10.5% | -0.11 | -1.02 | 1.08 | +5.1% | 3 | 33.3% | 0.70 | +8.4% |
| `alpha_5352_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_absorp` | NASDAQ | 30m | long_short | -11.1% | -15.7% | 12.5% | -2.70 | -1.73 | -4.39 | -7.0% | 102 | 48.0% | 0.52 | +8.0% |
| `alpha_5353_nasdaq_1h_comp_heiken_ma_donchian_b_filter_so` | NASDAQ | 1h | short_only | -6.7% | -9.6% | 8.4% | -0.59 | -1.04 | 0.03 | -0.3% | 77 | 36.4% | 0.82 | +8.0% |
| `alpha_5354_nasdaq_30m_hurst_variance_regime_3_48_0_12_1_6_ls` | NASDAQ | 30m | long_short | -75.0% | -86.5% | 76.0% | -11.22 | -13.70 | -8.44 | -34.2% | 1,455 | 29.8% | 0.43 | +8.0% |
| `alpha_5355_nasdaq_1h_kalman_efficiency_trend_40_3_0_25_3_30_so` | NASDAQ | 1h | short_only | -16.3% | -22.7% | 17.3% | -2.09 | -1.62 | -2.94 | -9.0% | 37 | 24.3% | 0.33 | +8.0% |
| `alpha_5356_nasdaq_15m_gp_ema20_min2_mul_fundz_21_0_3_ls` | NASDAQ | 15m | long_short | -7.1% | -10.0% | 11.1% | -1.66 | -4.75 | 1.77 | +3.2% | 79 | 30.4% | 0.62 | +8.2% |
| `alpha_5357_nasdaq_30m_liquidity_sweep_reversal_24_0_28_16_lo` | NASDAQ | 30m | long_only | -10.5% | -14.7% | 20.7% | -1.03 | -0.44 | -2.15 | -7.5% | 170 | 50.0% | 0.81 | +8.0% |
| `alpha_5358_nasdaq_1h_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | NASDAQ | 1h | long_only | -7.5% | -10.6% | 7.5% | -1.76 | -0.81 | -3.89 | -5.1% | 48 | 35.4% | 0.60 | +8.0% |
| `alpha_5359_nasdaq_15m_comp_rsi_regime_donchian_b_filter_lo` | NASDAQ | 15m | long_only | -34.1% | -45.2% | 37.3% | -3.90 | -2.63 | -6.90 | -19.8% | 395 | 26.3% | 0.59 | +8.2% |
| `alpha_5360_nasdaq_30m_kalman_efficiency_trend_18_8_0_25_3_30_so` | NASDAQ | 30m | short_only | -12.8% | -18.0% | 14.1% | -1.15 | -1.91 | -0.07 | -0.8% | 111 | 30.6% | 0.74 | +8.0% |
| `alpha_5361_nasdaq_4h_hurst_variance_regime_8_36_0_2_2_0_ls` | NASDAQ | 4h | long_short | -22.0% | -30.1% | 30.9% | -1.99 | -2.87 | -0.53 | -2.7% | 111 | 37.8% | 0.60 | +8.2% |
| `alpha_5362_nasdaq_5m_gp_ema20_max2_ret_16_vsurge_0_5_lo` | NASDAQ | 5m | long_only | -56.0% | -69.4% | 57.9% | -5.20 | -5.36 | -5.22 | -27.2% | 931 | 27.7% | 0.61 | +8.1% |
| `alpha_5363_nasdaq_15m_kalman_efficiency_trend_12_3_0_55_3_30_so` | NASDAQ | 15m | short_only | -24.1% | -32.8% | 26.2% | -2.89 | -4.93 | 0.12 | +0.1% | 198 | 23.7% | 0.57 | +8.2% |
| `alpha_5364_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 4h | long_only | -0.3% | -0.4% | 0.9% | -0.38 | -1.41 | 2.99 | +0.5% | 2 | 50.0% | 0.64 | +8.2% |
| `alpha_5365_nasdaq_1h_hurst_variance_regime_8_36_0_16_1_8_lo` | NASDAQ | 1h | long_only | -24.6% | -33.4% | 29.4% | -3.32 | -1.30 | -6.97 | -19.2% | 249 | 36.1% | 0.57 | +8.0% |
| `alpha_5366_nasdaq_30m_comp_rsi_regime_impulse_ef_agree_so` | NASDAQ | 30m | short_only | -25.8% | -35.0% | 28.0% | -3.43 | -5.70 | 0.57 | +1.5% | 269 | 27.5% | 0.60 | +8.0% |
| `alpha_5367_nasdaq_1d_gp_ema20_min2_eff_8_mul_ret_0_3_ls` | NASDAQ | 1d | long_short | +8.9% | +13.0% | 6.6% | 0.94 | 0.00 | 1.73 | +8.9% | 1 | 100.0% | 999.00 | +8.4% |
| `alpha_5368_nasdaq_4h_comp_heiken_ma_impulse_ef_agree_so` | NASDAQ | 4h | short_only | +2.2% | +3.2% | 10.0% | 0.31 | 0.71 | -0.31 | -1.3% | 26 | 38.5% | 1.14 | +8.2% |
| `alpha_5369_nasdaq_30m_liquidity_sweep_reversal_40_0_38_6_ls` | NASDAQ | 30m | long_short | -25.8% | -35.0% | 26.4% | -2.91 | -2.54 | -3.72 | -11.3% | 364 | 39.3% | 0.65 | +8.0% |
| `alpha_5370_nasdaq_4h_gp_ema20_min2_mul_volr_12_4_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.2% |
| `alpha_5371_nasdaq_1h_kalman_efficiency_trend_40_3_0_4_3_30_so` | NASDAQ | 1h | short_only | -19.5% | -26.9% | 21.5% | -2.61 | -2.21 | -3.38 | -10.2% | 30 | 23.3% | 0.26 | +8.0% |
| `alpha_5372_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 1h | long_short | -19.7% | -27.1% | 21.1% | -2.23 | -0.98 | -4.40 | -14.7% | 136 | 41.2% | 0.65 | +8.0% |
| `alpha_5373_nasdaq_30m_hurst_variance_regime_3_48_0_16_1_8_ls` | NASDAQ | 30m | long_short | -65.0% | -78.1% | 66.2% | -10.13 | -12.53 | -7.49 | -27.0% | 1,127 | 29.0% | 0.44 | +8.0% |
| `alpha_5374_nasdaq_5m_gp_ema20_min2_mul_eff_16_wi_0_45_so` | NASDAQ | 5m | short_only | -0.8% | -1.1% | 0.8% | -2.77 | -3.32 | 0.00 | +0.0% | 7 | 0.0% | 0.00 | +8.1% |
| `alpha_5375_nasdaq_15m_comp_heiken_ma_donchian_b_filter_lo` | NASDAQ | 15m | long_only | -30.6% | -41.0% | 33.9% | -3.41 | -1.83 | -6.87 | -20.7% | 366 | 27.3% | 0.62 | +8.2% |
| `alpha_5376_nasdaq_4h_kalman_efficiency_trend_12_3_0_4_3_30_lo` | NASDAQ | 4h | long_only | +8.2% | +12.1% | 6.0% | 1.10 | 2.27 | -1.82 | -3.9% | 16 | 43.8% | 1.82 | +8.2% |
| `alpha_5377_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt` | NASDAQ | 30m | long_short | -5.6% | -8.0% | 6.0% | -3.19 | -2.77 | -4.01 | -2.7% | 22 | 18.2% | 0.14 | +8.0% |
| `alpha_5378_nasdaq_1h_gp_ema20_mul_ema20_wick_4_s_0_35_so` | NASDAQ | 1h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.0% |
| `alpha_5379_nasdaq_15m_kalman_efficiency_trend_12_5_0_25_3_30_so` | NASDAQ | 15m | short_only | -32.0% | -42.7% | 36.0% | -3.26 | -6.05 | 0.27 | +0.8% | 312 | 20.5% | 0.59 | +8.2% |
| `alpha_5380_nasdaq_4h_hurst_variance_regime_8_48_0_12_1_6_ls` | NASDAQ | 4h | long_short | -25.6% | -34.8% | 32.0% | -2.20 | -3.68 | 0.67 | +2.5% | 133 | 38.4% | 0.60 | +8.2% |

## 2. Cumulative Top-9 Ranking Board (OOS Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | OOS Sharpe | OOS Ret | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_4824_nasdaq_15m_gp_ema20_min2_min2_fundz_9_0_3_ls` | NASDAQ | 15m | 4.26 | +9.6% | 26.1% | 218 | 0.00 | `2026-12-15` |
| **#2** | `alpha_5187_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 30m | 4.02 | +9.1% | 20.8% | 195 | 0.00 | `2026-12-16` |
| **#3** | `alpha_3083_nasdaq_4h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 4h | 3.92 | +11.8% | 13.5% | 40 | 0.00 | `2026-12-12` |
| **#4** | `alpha_4317_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | 3.55 | +7.7% | 12.9% | 94 | 0.00 | `2026-12-14` |
| **#5** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |
| **#6** | `alpha_4520_nasdaq_1h_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 1h | 3.46 | +12.0% | 18.4% | 107 | 0.00 | `2026-12-14` |
| **#7** | `alpha_3694_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 1h | 3.41 | +18.8% | 14.7% | 103 | 0.00 | `2026-12-13` |
| **#8** | `alpha_1699_nasdaq_1h_damped_oscillator_reversion_24_14_1_0_1_5_1` | NASDAQ | 1h | 3.34 | +6.9% | 16.8% | 141 | 0.00 | `2026-12-10` |
| **#9** | `alpha_4700_nasdaq_15m_gp_ema20_min2_fundz_42_ltm0_0_3_ls` | NASDAQ | 15m | 3.20 | +12.5% | 16.4% | 142 | 0.00 | `2026-12-15` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_5364_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_5348_nasdaq_4h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_5195_nasdaq_1d_gp_ema20_min2_fundz_9_sub_w_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5146_nasdaq_1d_gp_ema20_min2_max2_volr_12_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5245_ethusdt_5m_gp_sub_ema20_ret_4_min2_add_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5300_ethusdt_1d_gp_ema20_min2_ret_16_sub_re_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_5367_nasdaq_1d_gp_ema20_min2_eff_8_mul_ret_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5260_ethusdt_1h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5174_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5318_nasdaq_1d_gp_ema20_min2_ret_32_sub_vo_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_5249_ethusdt_1h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5125_ethusdt_1h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5293_ethusdt_4h_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_5096_ethusdt_1h_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5265_ethusdt_1h_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5285_ethusdt_1d_gp_ema20_min2_ret_8_sub_eff_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5322_nasdaq_4h_gp_ema20_min2_fundz_9_neg_v_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_5099_ethusdt_4h_gp_ema20_min2_mul_eff_16_re_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5345_nasdaq_5m_gp_ema20_min2_ret_32_vsurge_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5086_ethusdt_1h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5351_nasdaq_1d_gp_ema20_min2_sub_ret_8_vsu_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5207_xauusd_1d_kalman_efficiency_trend_28_5_0_25_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5239_ethusdt_30m_kalman_efficiency_trend_18_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5050_ethusdt_1d_gp_ema20_min2_ret_32_sub_wi_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_5241_ethusdt_1d_gp_ema20_min2_ret_32_sub_wi_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_5339_nasdaq_1d_gp_ema20_add_ret_32_sub_ret_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5308_ethusdt_1h_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5077_ethusdt_1h_gp_ema20_min2_gt05_eff_8_wi_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5288_ethusdt_4h_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5261_ethusdt_1d_gp_ema20_min2_sub_ret_8_wic_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5272_ethusdt_4h_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5271_ethusdt_4h_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5114_ethusdt_1h_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5258_ethusdt_1h_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_5312_ethusdt_1d_gp_ema20_min2_ret_32_sub_fu_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5131_nasdaq_4h_gp_ema20_min2_max2_volr_6_2_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_5234_xauusd_1d_kalman_efficiency_trend_18_3_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_5078_ethusdt_1h_liquidity_sweep_reversal_60_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5332_nasdaq_4h_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_5284_ethusdt_1h_liquidity_sweep_reversal_60_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5242_ethusdt_4h_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5156_nasdaq_4h_kalman_efficiency_trend_40_5_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_5313_ethusdt_4h_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5244_ethusdt_1h_liquidity_sweep_reversal_60_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5058_ethusdt_1h_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5194_nasdaq_4h_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_5112_ethusdt_1h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5127_nasdaq_1d_gp_ema20_min2_sub_ret_8_vol_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_5104_ethusdt_4h_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5281_ethusdt_15m_kalman_efficiency_trend_12_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5274_ethusdt_1h_gp_ema20_sub_volr_6_24_wick_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5334_nasdaq_1h_gp_ema20_min2_gt10_volr_6_2_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5055_ethusdt_4h_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5230_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_5091_ethusdt_1h_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5254_ethusdt_4h_hurst_variance_regime_8_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5109_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5350_nasdaq_4h_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_5094_ethusdt_4h_kalman_efficiency_trend_40_5_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5292_ethusdt_30m_kalman_efficiency_trend_40_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5105_ethusdt_30m_kalman_efficiency_trend_40_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5070_ethusdt_1h_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5069_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5132_nasdaq_1h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5283_ethusdt_30m_comp_rsi_regime_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5228_xauusd_4h_asymmetric_semivariance_60_0_22_momentum_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5353_nasdaq_1h_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5027_xauusd_1d_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5030_xauusd_30m_gp_ema20_min2_neg_wick_4_su_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5045_xauusd_1d_gp_ema20_add_max2_wick_12_w_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5047_ethusdt_4h_gp_ema20_min2_max2_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5059_ethusdt_30m_gp_ema20_min2_sub_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5071_ethusdt_5m_gp_ema20_add_tanh_wick_1_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5090_ethusdt_5m_gp_ema20_neg_sub_vsurge_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5095_ethusdt_30m_gp_ema20_min2_max2_ret_8_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5106_ethusdt_5m_gp_ema20_min2_min2_ret_4_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5120_ethusdt_5m_gp_min2_add_fundz_21_sub_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5143_nasdaq_30m_gp_ema20_min2_fundz_21_neg_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5162_nasdaq_1d_gp_ema20_min2_gt05_wick_4_l_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5169_nasdaq_5m_gp_ema20_min2_mul_vsurge_20_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5179_nasdaq_30m_gp_ema20_min2_max2_ret_8_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5185_nasdaq_5m_gp_ema20_min2_sub_ret_16_ef_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5190_nasdaq_4h_gp_ema20_min2_fundz_21_sub_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5202_nasdaq_5m_gp_sub_ema20_volr_8_32_max2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5209_xauusd_1d_gp_ema20_min2_min2_volr_6_2_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5213_xauusd_30m_gp_ema20_min2_ema20_wick_1_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5218_xauusd_5m_gp_ema20_min2_sub_ret_16_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5220_xauusd_1d_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5231_xauusd_30m_gp_ema20_min2_sub_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5235_xauusd_5m_gp_ema20_min2_min2_ret_32_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5238_ethusdt_4h_gp_ema20_min2_min2_ret_8_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5252_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5266_ethusdt_5m_gp_sub_ema20_wick_4_min2_gt_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5291_ethusdt_4h_gp_ema20_min2_mul_ret_4_vsu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5295_ethusdt_5m_gp_sub_ema20_volr_6_24_max2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5310_ethusdt_30m_gp_ema20_mul_add_wick_1_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5315_ethusdt_5m_gp_sub_ema20_eff_8_add_gt05_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5326_nasdaq_5m_gp_ema20_min2_min2_vsurge_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5343_nasdaq_30m_gp_ema20_min2_eff_8_max2_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5370_nasdaq_4h_gp_ema20_min2_mul_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5378_nasdaq_1h_gp_ema20_mul_ema20_wick_4_s_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5135_nasdaq_5m_gp_ema20_min2_min2_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5054_ethusdt_5m_gp_ema20_min2_fundz_21_sub_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5374_nasdaq_5m_gp_ema20_min2_mul_eff_16_wi_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5062_ethusdt_1d_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5076_ethusdt_1d_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5173_nasdaq_4h_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5267_ethusdt_15m_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5136_nasdaq_15m_comp_asymmetric_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5263_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5221_xauusd_15m_gp_ema20_min2_mul_ret_32_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5024_xauusd_1d_kalman_efficiency_trend_28_3_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5212_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5037_xauusd_1d_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5100_ethusdt_1h_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5360_nasdaq_30m_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5042_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5082_ethusdt_4h_hurst_variance_regime_8_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5243_ethusdt_15m_kalman_efficiency_trend_12_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5032_xauusd_1d_hurst_variance_regime_8_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5053_ethusdt_1h_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5036_xauusd_15m_gp_ema20_min2_gt10_wick_12_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5079_ethusdt_15m_gp_ema20_min2_min2_ret_4_wi_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5117_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5323_nasdaq_15m_kalman_efficiency_trend_12_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5270_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5297_ethusdt_4h_hurst_variance_regime_8_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5068_ethusdt_30m_kalman_efficiency_trend_28_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5178_nasdaq_1h_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5065_ethusdt_4h_hurst_variance_regime_8_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5368_nasdaq_4h_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5289_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5330_nasdaq_15m_gp_ema20_min2_max2_volr_12_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5107_ethusdt_4h_hurst_variance_regime_8_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5222_xauusd_1d_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5276_ethusdt_4h_hurst_variance_regime_8_72_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5275_ethusdt_30m_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5121_ethusdt_4h_hurst_variance_regime_8_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5119_ethusdt_30m_kalman_efficiency_trend_40_3_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5098_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5110_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5040_xauusd_1d_liquidity_sweep_reversal_40_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5115_ethusdt_1d_hurst_variance_regime_8_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5138_nasdaq_4h_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5309_ethusdt_4h_hurst_variance_regime_8_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5211_xauusd_1h_comp_asymmetric_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5157_nasdaq_15m_gp_ema20_min2_tanh_ret_32_v_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5129_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5188_nasdaq_1h_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5361_nasdaq_4h_hurst_variance_regime_8_36_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5219_xauusd_4h_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5083_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5124_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5191_nasdaq_4h_hurst_variance_regime_6_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5066_ethusdt_1h_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5038_xauusd_4h_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5215_xauusd_1d_hurst_variance_regime_4_48_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5175_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5327_nasdaq_4h_hurst_variance_regime_8_36_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5085_ethusdt_15m_comp_asymmetric_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5233_xauusd_1d_hurst_variance_regime_4_72_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5282_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5247_ethusdt_1d_hurst_variance_regime_8_96_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5128_nasdaq_4h_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5063_ethusdt_15m_gp_ema20_min2_ret_8_sub_fun_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5319_nasdaq_4h_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5268_ethusdt_1d_hurst_variance_regime_8_96_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5296_ethusdt_1h_kalman_efficiency_trend_18_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5092_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5088_ethusdt_1d_hurst_variance_regime_8_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5287_ethusdt_15m_comp_asymmetric_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5158_nasdaq_1h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5257_ethusdt_15m_gp_ema20_min2_fundz_42_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5279_ethusdt_5m_gp_ema20_min2_ret_4_ret_8_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5306_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5081_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5229_xauusd_1h_comp_asymmetric_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5232_xauusd_4h_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5256_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5341_nasdaq_4h_hurst_variance_regime_8_36_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5192_nasdaq_15m_comp_asymmetric_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5153_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5225_xauusd_1h_gp_ema20_min2_max2_ret_8_wi_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5253_ethusdt_30m_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5336_nasdaq_30m_liquidity_sweep_reversal_40_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5061_ethusdt_1h_kalman_efficiency_trend_18_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5101_ethusdt_1d_hurst_variance_regime_8_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5073_ethusdt_1d_hurst_variance_regime_8_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5049_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5087_ethusdt_30m_liquidity_sweep_reversal_24_0_28_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5052_ethusdt_15m_comp_asymmetric_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5246_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5193_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5180_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5186_nasdaq_1h_hurst_variance_regime_6_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5041_xauusd_4h_hurst_variance_regime_4_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5181_nasdaq_15m_gp_ema20_min2_max2_ret_16_w_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5177_nasdaq_4h_hurst_variance_regime_6_96_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5240_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5201_nasdaq_1h_hurst_variance_regime_6_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5224_xauusd_1d_liquidity_sweep_reversal_40_0_28_16_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5056_ethusdt_1d_hurst_variance_regime_8_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5280_ethusdt_30m_liquidity_sweep_reversal_24_0_38_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5197_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5302_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5329_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5325_nasdaq_30m_kalman_efficiency_trend_40_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5277_ethusdt_15m_gp_ema20_min2_fundz_42_ltm0_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5034_xauusd_4h_liquidity_sweep_reversal_24_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5142_nasdaq_1h_kalman_efficiency_trend_28_5_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5205_nasdaq_4h_hurst_variance_regime_6_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5273_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5057_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5307_ethusdt_30m_liquidity_sweep_reversal_16_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5206_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5159_nasdaq_4h_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5171_nasdaq_1h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5196_nasdaq_30m_liquidity_sweep_reversal_24_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5139_nasdaq_15m_gp_ema20_min2_add_volr_8_32_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5376_nasdaq_4h_kalman_efficiency_trend_12_3_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5118_ethusdt_30m_liquidity_sweep_reversal_24_0_28_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5051_ethusdt_4h_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5204_nasdaq_1h_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5148_nasdaq_4h_hurst_variance_regime_6_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5324_nasdaq_1h_hurst_variance_regime_6_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5170_nasdaq_30m_kalman_efficiency_trend_40_5_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5321_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5269_ethusdt_30m_liquidity_sweep_reversal_24_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5134_nasdaq_4h_hurst_variance_regime_6_72_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5298_ethusdt_30m_liquidity_sweep_reversal_24_0_38_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5102_ethusdt_30m_liquidity_sweep_reversal_24_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5357_nasdaq_30m_liquidity_sweep_reversal_24_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5152_nasdaq_5m_gp_ema20_min2_mul_ret_8_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5346_nasdaq_30m_liquidity_sweep_reversal_40_0_28_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5133_nasdaq_30m_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5338_nasdaq_1h_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5140_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5123_ethusdt_15m_gp_ema20_max2_fundz_21_wick_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5314_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5248_ethusdt_15m_comp_rsi_regime_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5250_ethusdt_30m_liquidity_sweep_reversal_40_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5116_ethusdt_15m_comp_asymmetric_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5150_nasdaq_15m_comp_asymmetric_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5093_ethusdt_1h_hurst_variance_regime_6_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5097_ethusdt_15m_comp_rsi_regime_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5067_ethusdt_1h_hurst_variance_regime_6_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5166_nasdaq_1h_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5294_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5089_ethusdt_30m_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5303_ethusdt_1h_hurst_variance_regime_6_48_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5163_nasdaq_4h_hurst_variance_regime_6_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5144_nasdaq_30m_liquidity_sweep_reversal_40_0_28_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5151_nasdaq_30m_kalman_efficiency_trend_40_5_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5074_ethusdt_30m_liquidity_sweep_reversal_24_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5337_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5060_ethusdt_30m_liquidity_sweep_reversal_24_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5355_nasdaq_1h_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5259_ethusdt_1h_hurst_variance_regime_6_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5199_nasdaq_1h_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5168_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5160_nasdaq_1h_gp_ema20_min2_mul_ret_8_wic_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5286_ethusdt_1h_hurst_variance_regime_6_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5371_nasdaq_1h_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5335_nasdaq_15m_comp_rsi_regime_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5340_nasdaq_1h_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5172_nasdaq_1h_hurst_variance_regime_6_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5108_ethusdt_1h_comp_rsi_regime_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5290_ethusdt_30m_hurst_variance_regime_3_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5369_nasdaq_30m_liquidity_sweep_reversal_40_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5316_ethusdt_30m_hurst_variance_regime_3_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5299_ethusdt_15m_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5164_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5358_nasdaq_1h_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5154_nasdaq_1h_hurst_variance_regime_6_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5126_ethusdt_30m_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5137_nasdaq_1h_hurst_variance_regime_6_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5305_ethusdt_30m_comp_heiken_ma_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5377_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5141_nasdaq_30m_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5149_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5352_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5372_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5203_nasdaq_30m_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5262_ethusdt_30m_hurst_variance_regime_3_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5198_nasdaq_15m_gp_ema20_min2_max2_fundz_9_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5147_nasdaq_1h_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5064_ethusdt_30m_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5111_ethusdt_30m_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5333_nasdaq_30m_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5362_nasdaq_5m_gp_ema20_max2_ret_16_vsurge_0_5_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5161_nasdaq_30m_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5182_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5375_nasdaq_15m_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5359_nasdaq_15m_comp_rsi_regime_donchian_b_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5365_nasdaq_1h_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5347_nasdaq_1h_hurst_variance_regime_8_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5373_nasdaq_30m_hurst_variance_regime_3_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5354_nasdaq_30m_hurst_variance_regime_3_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5317_ethusdt_15m_comp_asymmetric_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5331_nasdaq_30m_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5189_nasdaq_30m_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5072_ethusdt_15m_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5176_nasdaq_15m_comp_asymmetric_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5167_nasdaq_15m_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

# Alpha_mining — Alpha Mining Daily Summary (2026-12-16)

- **Generated (UTC):** `2026-12-16T00:36:26Z`
- **Models Tested Today:** `183` (`ETHUSDT`: 80, `NASDAQ`: 80, `XAUUSD`: 23) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `5206`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=5206` trials = `0.87314`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-16 — 183 โมเดล)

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

- `alpha_5195_nasdaq_1d_gp_ema20_min2_fundz_9_sub_w_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5146_nasdaq_1d_gp_ema20_min2_max2_volr_12_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5174_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5125_ethusdt_1h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5096_ethusdt_1h_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5099_ethusdt_4h_gp_ema20_min2_mul_eff_16_re_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5086_ethusdt_1h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5050_ethusdt_1d_gp_ema20_min2_ret_32_sub_wi_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_5077_ethusdt_1h_gp_ema20_min2_gt05_eff_8_wi_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5114_ethusdt_1h_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5131_nasdaq_4h_gp_ema20_min2_max2_volr_6_2_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_5078_ethusdt_1h_liquidity_sweep_reversal_60_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5156_nasdaq_4h_kalman_efficiency_trend_40_5_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_5058_ethusdt_1h_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5194_nasdaq_4h_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_5112_ethusdt_1h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5127_nasdaq_1d_gp_ema20_min2_sub_ret_8_vol_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_5104_ethusdt_4h_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5055_ethusdt_4h_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5091_ethusdt_1h_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5109_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5094_ethusdt_4h_kalman_efficiency_trend_40_5_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5105_ethusdt_30m_kalman_efficiency_trend_40_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5070_ethusdt_1h_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5069_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5132_nasdaq_1h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE`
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
- `alpha_5135_nasdaq_5m_gp_ema20_min2_min2_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5054_ethusdt_5m_gp_ema20_min2_fundz_21_sub_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5062_ethusdt_1d_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5076_ethusdt_1d_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5173_nasdaq_4h_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5136_nasdaq_15m_comp_asymmetric_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5024_xauusd_1d_kalman_efficiency_trend_28_3_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5037_xauusd_1d_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5100_ethusdt_1h_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5042_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5082_ethusdt_4h_hurst_variance_regime_8_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5032_xauusd_1d_hurst_variance_regime_8_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5053_ethusdt_1h_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5036_xauusd_15m_gp_ema20_min2_gt10_wick_12_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5079_ethusdt_15m_gp_ema20_min2_min2_ret_4_wi_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5117_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5068_ethusdt_30m_kalman_efficiency_trend_28_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5178_nasdaq_1h_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5065_ethusdt_4h_hurst_variance_regime_8_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5107_ethusdt_4h_hurst_variance_regime_8_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5121_ethusdt_4h_hurst_variance_regime_8_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5119_ethusdt_30m_kalman_efficiency_trend_40_3_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5098_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5110_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5040_xauusd_1d_liquidity_sweep_reversal_40_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5115_ethusdt_1d_hurst_variance_regime_8_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5138_nasdaq_4h_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5157_nasdaq_15m_gp_ema20_min2_tanh_ret_32_v_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5129_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5188_nasdaq_1h_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5083_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5124_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5191_nasdaq_4h_hurst_variance_regime_6_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5066_ethusdt_1h_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5038_xauusd_4h_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5175_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5085_ethusdt_15m_comp_asymmetric_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5128_nasdaq_4h_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5063_ethusdt_15m_gp_ema20_min2_ret_8_sub_fun_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5092_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5088_ethusdt_1d_hurst_variance_regime_8_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5158_nasdaq_1h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5081_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5192_nasdaq_15m_comp_asymmetric_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5153_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5061_ethusdt_1h_kalman_efficiency_trend_18_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5101_ethusdt_1d_hurst_variance_regime_8_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5073_ethusdt_1d_hurst_variance_regime_8_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5049_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5087_ethusdt_30m_liquidity_sweep_reversal_24_0_28_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5052_ethusdt_15m_comp_asymmetric_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5193_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5180_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5186_nasdaq_1h_hurst_variance_regime_6_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5041_xauusd_4h_hurst_variance_regime_4_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5181_nasdaq_15m_gp_ema20_min2_max2_ret_16_w_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5177_nasdaq_4h_hurst_variance_regime_6_96_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5201_nasdaq_1h_hurst_variance_regime_6_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5056_ethusdt_1d_hurst_variance_regime_8_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5197_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5034_xauusd_4h_liquidity_sweep_reversal_24_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5142_nasdaq_1h_kalman_efficiency_trend_28_5_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5205_nasdaq_4h_hurst_variance_regime_6_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5057_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5206_nasdaq_4h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5159_nasdaq_4h_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5171_nasdaq_1h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5196_nasdaq_30m_liquidity_sweep_reversal_24_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5139_nasdaq_15m_gp_ema20_min2_add_volr_8_32_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5118_ethusdt_30m_liquidity_sweep_reversal_24_0_28_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5051_ethusdt_4h_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5204_nasdaq_1h_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5148_nasdaq_4h_hurst_variance_regime_6_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5170_nasdaq_30m_kalman_efficiency_trend_40_5_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5134_nasdaq_4h_hurst_variance_regime_6_72_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5102_ethusdt_30m_liquidity_sweep_reversal_24_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5152_nasdaq_5m_gp_ema20_min2_mul_ret_8_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5133_nasdaq_30m_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5140_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5123_ethusdt_15m_gp_ema20_max2_fundz_21_wick_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5116_ethusdt_15m_comp_asymmetric_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5150_nasdaq_15m_comp_asymmetric_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5093_ethusdt_1h_hurst_variance_regime_6_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5097_ethusdt_15m_comp_rsi_regime_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5067_ethusdt_1h_hurst_variance_regime_6_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5166_nasdaq_1h_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5089_ethusdt_30m_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5163_nasdaq_4h_hurst_variance_regime_6_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5144_nasdaq_30m_liquidity_sweep_reversal_40_0_28_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5151_nasdaq_30m_kalman_efficiency_trend_40_5_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5074_ethusdt_30m_liquidity_sweep_reversal_24_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5060_ethusdt_30m_liquidity_sweep_reversal_24_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5199_nasdaq_1h_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5168_nasdaq_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5160_nasdaq_1h_gp_ema20_min2_mul_ret_8_wic_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5172_nasdaq_1h_hurst_variance_regime_6_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5108_ethusdt_1h_comp_rsi_regime_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5164_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5154_nasdaq_1h_hurst_variance_regime_6_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5126_ethusdt_30m_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5137_nasdaq_1h_hurst_variance_regime_6_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5141_nasdaq_30m_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5149_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5203_nasdaq_30m_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5198_nasdaq_15m_gp_ema20_min2_max2_fundz_9_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5147_nasdaq_1h_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5064_ethusdt_30m_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5111_ethusdt_30m_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5161_nasdaq_30m_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5182_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5189_nasdaq_30m_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5072_ethusdt_15m_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5176_nasdaq_15m_comp_asymmetric_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5167_nasdaq_15m_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

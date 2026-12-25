# Alpha_mining — Alpha Mining Daily Summary (2026-12-18)

- **Generated (UTC):** `2026-12-18T12:36:24Z`
- **Models Tested Today:** `551` (`ETHUSDT`: 240, `NASDAQ`: 199, `XAUUSD`: 112) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `6461`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=6461` trials = `0.826508`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-18 — 551 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_5911_xauusd_1d_kalman_efficiency_trend_28_8_0_55_3_30_lo` | XAUUSD | 1d | long_only | +58.8% | +8.0% | 15.2% | 0.65 | 0.19 | 1.27 | +50.2% | 13 | 53.9% | 4.64 | +92.7% |
| `alpha_5912_xauusd_4h_vwap_volume_dislocation_48_1_6_1_25_thrust` | XAUUSD | 4h | long_only | +12.4% | +2.4% | 18.8% | 0.29 | -0.38 | 1.41 | +27.7% | 195 | 47.2% | 1.14 | +102.3% |
| `alpha_5913_xauusd_1d_gp_ema20_min2_add_volr_12_4_0_3_ls` | XAUUSD | 1d | long_short | +1.7% | +0.3% | 24.3% | 0.08 | -0.50 | 0.84 | +21.5% | 20 | 30.0% | 1.14 | +92.7% |
| `alpha_5914_xauusd_4h_comp_kalman_eff_ibs_revers_dip_in_lo` | XAUUSD | 4h | long_only | -2.6% | -0.5% | 16.1% | -0.02 | 0.02 | -0.10 | -1.9% | 413 | 61.7% | 0.99 | +102.3% |
| `alpha_5915_xauusd_1h_liquidity_sweep_reversal_16_0_28_10_so` | XAUUSD | 1h | short_only | -51.1% | -16.4% | 53.2% | -1.49 | -2.01 | -0.94 | -17.6% | 794 | 46.0% | 0.71 | +102.9% |
| `alpha_5916_xauusd_4h_asymmetric_semivariance_60_0_42_momentum_so` | XAUUSD | 4h | short_only | +2.3% | +0.5% | 20.0% | 0.10 | -0.47 | 0.99 | +15.3% | 41 | 41.5% | 1.11 | +102.3% |
| `alpha_5917_xauusd_1d_hurst_variance_regime_6_36_0_12_1_6_ls` | XAUUSD | 1d | long_short | -43.8% | -9.2% | 44.9% | -0.60 | -0.68 | -0.55 | -20.3% | 161 | 44.1% | 0.67 | +92.7% |
| `alpha_5918_xauusd_30m_gp_ema20_min2_sub_ret_32_wi_0_5_lo` | XAUUSD | 30m | long_only | +1.2% | +0.4% | 1.0% | 0.55 | 0.69 | -0.09 | -0.0% | 3 | 66.7% | 7.18 | +81.1% |
| `alpha_5919_xauusd_1h_kalman_efficiency_trend_12_8_0_25_3_30_ls` | XAUUSD | 1h | long_short | -17.2% | -4.6% | 35.5% | -0.12 | -0.46 | 0.32 | +6.3% | 742 | 33.8% | 0.96 | +102.9% |
| `alpha_5920_xauusd_1d_vwap_volume_dislocation_20_1_6_1_25_thrust` | XAUUSD | 1d | short_only | +8.3% | +1.3% | 11.6% | 0.22 | -0.12 | 0.64 | +11.8% | 38 | 47.4% | 1.26 | +92.7% |
| `alpha_5921_xauusd_1h_comp_rsi_regime_impulse_ef_agree_lo` | XAUUSD | 1h | long_only | -43.8% | -13.4% | 44.4% | -1.11 | -1.42 | -0.40 | -6.7% | 704 | 35.9% | 0.71 | +102.9% |
| `alpha_5922_xauusd_15m_gp_ema20_min2_add_volr_12_4_0_3_ls` | XAUUSD | 15m | long_short | -36.9% | -17.0% | 38.5% | -1.61 | -1.90 | -1.15 | -11.3% | 690 | 38.8% | 0.75 | +57.9% |
| `alpha_5923_xauusd_4h_kalman_efficiency_trend_28_8_0_55_3_30_so` | XAUUSD | 4h | short_only | -8.4% | -1.7% | 25.7% | -0.12 | -0.08 | -0.18 | -5.6% | 54 | 29.6% | 0.87 | +102.3% |
| `alpha_5924_xauusd_1d_asymmetric_semivariance_60_0_42_contrarian` | XAUUSD | 1d | long_only | +0.9% | +0.2% | 15.2% | 0.06 | 0.14 | -0.02 | -1.8% | 10 | 70.0% | 1.12 | +92.7% |
| `alpha_5925_xauusd_4h_liquidity_sweep_reversal_40_0_38_10_lo` | XAUUSD | 4h | long_only | +0.8% | +0.2% | 11.4% | 0.06 | -0.45 | 1.00 | +10.2% | 116 | 51.7% | 1.03 | +102.3% |
| `alpha_5926_xauusd_5m_gp_ema20_min2_min2_volr_6_2_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.9% |
| `alpha_5927_xauusd_1d_comp_rsi_regime_liquidity_dip_in_ls` | XAUUSD | 1d | long_short | -4.7% | -0.8% | 17.0% | -0.07 | 0.14 | -0.25 | -6.7% | 25 | 64.0% | 0.84 | +92.7% |
| `alpha_5928_xauusd_4h_hurst_variance_regime_3_96_0_2_2_0_ls` | XAUUSD | 4h | long_short | -33.2% | -7.8% | 36.8% | -1.02 | -0.66 | -1.57 | -24.2% | 398 | 35.7% | 0.66 | +102.3% |
| `alpha_5929_xauusd_1h_gp_ema20_add_max2_ret_8_vol_0_35_so` | XAUUSD | 1h | short_only | -2.6% | -0.7% | 14.2% | -0.08 | -1.44 | 0.74 | +8.8% | 72 | 27.8% | 0.94 | +102.9% |
| `alpha_5930_xauusd_1d_liquidity_sweep_reversal_60_0_28_10_so` | XAUUSD | 1d | short_only | -40.0% | -8.2% | 51.7% | -0.66 | -0.70 | -0.72 | -23.1% | 28 | 35.7% | 0.30 | +92.7% |
| `alpha_5931_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 4h | long_short | +35.8% | +6.3% | 21.2% | 0.54 | 0.05 | 1.25 | +36.0% | 386 | 47.7% | 1.20 | +102.3% |
| `alpha_5932_xauusd_1h_kalman_efficiency_trend_18_5_0_4_3_30_so` | XAUUSD | 1h | short_only | -15.9% | -4.2% | 30.0% | -0.30 | -1.27 | 0.42 | +7.9% | 216 | 31.5% | 0.85 | +102.9% |
| `alpha_5933_xauusd_4h_asymmetric_semivariance_24_0_22_contrarian` | XAUUSD | 4h | long_only | +56.7% | +9.4% | 26.1% | 0.69 | 0.96 | 0.41 | +9.8% | 191 | 59.2% | 1.47 | +102.3% |
| `alpha_5934_xauusd_1d_hurst_variance_regime_6_36_0_16_1_8_ls` | XAUUSD | 1d | long_short | -35.5% | -7.1% | 41.5% | -0.49 | -0.56 | -0.43 | -14.8% | 141 | 48.2% | 0.69 | +92.7% |
| `alpha_5935_xauusd_30m_gp_ema20_min2_sub_ret_8_vol_0_5_lo` | XAUUSD | 30m | long_only | +1.0% | +0.3% | 2.3% | 0.19 | -0.30 | 0.72 | +1.9% | 14 | 35.7% | 1.32 | +81.1% |
| `alpha_5936_xauusd_1h_liquidity_sweep_reversal_16_0_28_16_so` | XAUUSD | 1h | short_only | -57.2% | -19.2% | 61.9% | -1.62 | -2.04 | -1.07 | -20.0% | 677 | 48.1% | 0.67 | +102.9% |
| `alpha_5937_xauusd_1h_comp_rsi_regime_donchian_b_filter_ls` | XAUUSD | 1h | long_short | -34.0% | -9.9% | 51.4% | -0.47 | -1.41 | 0.91 | +25.2% | 946 | 29.7% | 0.89 | +102.9% |
| `alpha_5938_xauusd_1d_vwap_volume_dislocation_20_2_0_1_45_thrust` | XAUUSD | 1d | short_only | -2.1% | -0.4% | 9.8% | -0.05 | -0.30 | 0.27 | +3.1% | 26 | 46.1% | 0.92 | +92.7% |
| `alpha_5939_xauusd_15m_gp_ema20_min2_ret_32_sub_wi_0_3_ls` | XAUUSD | 15m | long_short | -49.6% | -24.3% | 58.8% | -1.36 | -2.16 | 0.33 | +3.5% | 991 | 39.5% | 0.77 | +57.9% |
| `alpha_5940_xauusd_4h_kalman_efficiency_trend_12_5_0_55_3_30_lo` | XAUUSD | 4h | long_only | +26.9% | +4.9% | 18.9% | 0.45 | 0.34 | 0.63 | +14.2% | 118 | 39.8% | 1.36 | +102.3% |
| `alpha_5941_ethusdt_4h_gp_ema20_min2_sub_ret_8_ret_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -65.9% |
| `alpha_5942_ethusdt_30m_kalman_efficiency_trend_28_5_0_4_3_30_so` | ETHUSDT | 30m | short_only | -37.3% | -14.4% | 47.6% | -0.27 | -0.53 | 0.33 | +5.3% | 302 | 33.1% | 0.93 | -39.8% |
| `alpha_5943_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 1h | long_short | -72.7% | -27.8% | 76.4% | -0.72 | -0.34 | -1.64 | -53.4% | 1,242 | 39.4% | 0.89 | +14.4% |
| `alpha_5944_ethusdt_1d_gp_ema20_min2_sub_wick_12_v_0_35_so` | ETHUSDT | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +106.4% |
| `alpha_5945_ethusdt_5m_comp_kalman_eff_vwap_volum_filter_lo` | ETHUSDT | 5m | long_only | -92.3% | -82.4% | 92.4% | -6.44 | -6.41 | -6.67 | -61.4% | 2,431 | 29.4% | 0.59 | -43.7% |
| `alpha_5946_ethusdt_15m_kalman_efficiency_trend_12_8_0_55_3_30_so` | ETHUSDT | 15m | short_only | +36.4% | +13.4% | 39.8% | 0.51 | 0.57 | 0.34 | +4.4% | 764 | 34.5% | 1.10 | -60.4% |
| `alpha_5947_ethusdt_30m_asymmetric_semivariance_36_0_42_momentum` | ETHUSDT | 30m | long_short | -67.2% | -30.9% | 70.4% | -0.50 | -0.38 | -0.82 | -34.7% | 925 | 34.4% | 0.92 | -39.8% |
| `alpha_5948_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp` | ETHUSDT | 4h | long_short | -90.3% | -37.3% | 90.6% | -1.83 | -1.93 | -1.62 | -36.4% | 149 | 40.9% | 0.38 | -65.9% |
| `alpha_5949_ethusdt_5m_gp_ema20_min2_sub_ret_8_eff_0_5_lo` | ETHUSDT | 5m | long_only | -0.2% | -0.1% | 1.6% | -0.82 | 0.00 | -1.51 | -0.2% | 1 | 0.0% | 0.00 | -43.7% |
| `alpha_5950_ethusdt_30m_liquidity_sweep_reversal_24_0_38_16_so` | ETHUSDT | 30m | short_only | -87.6% | -50.1% | 88.8% | -1.46 | -1.71 | -0.71 | -22.9% | 755 | 51.5% | 0.73 | -39.8% |
| `alpha_5951_ethusdt_1h_hurst_variance_regime_8_36_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -87.4% | -40.5% | 88.5% | -1.37 | -0.83 | -2.55 | -68.3% | 1,293 | 44.4% | 0.77 | +14.4% |
| `alpha_5952_ethusdt_15m_comp_kalman_eff_impulse_ef_agree_so` | ETHUSDT | 15m | short_only | -65.7% | -35.3% | 70.9% | -1.38 | -1.45 | -1.24 | -19.5% | 1,097 | 36.1% | 0.83 | -60.4% |
| `alpha_5953_ethusdt_4h_kalman_efficiency_trend_40_5_0_25_3_30_lo` | ETHUSDT | 4h | long_only | +100.7% | +15.0% | 32.1% | 0.58 | 0.50 | 0.81 | +33.3% | 62 | 41.9% | 1.56 | -65.9% |
| `alpha_5954_ethusdt_1h_gp_ema20_min2_volr_12_48_wi_0_3_ls` | ETHUSDT | 1h | long_short | -10.6% | -2.8% | 26.4% | -0.21 | 0.39 | -1.08 | -18.0% | 75 | 46.7% | 0.88 | +14.4% |
| `alpha_5955_ethusdt_1h_comp_rsi_regime_vwap_volum_filter_so` | ETHUSDT | 1h | short_only | -68.0% | -24.8% | 70.1% | -0.77 | -0.65 | -1.03 | -37.2% | 792 | 37.2% | 0.86 | +14.4% |
| `alpha_5956_ethusdt_4h_hurst_variance_regime_3_72_0_16_1_8_so` | ETHUSDT | 4h | short_only | -76.4% | -25.1% | 78.3% | -1.40 | -1.29 | -1.63 | -42.3% | 372 | 36.8% | 0.63 | -65.9% |
| `alpha_5957_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_absor` | ETHUSDT | 30m | long_only | -37.2% | -14.3% | 39.2% | -1.07 | -1.23 | -0.72 | -9.2% | 313 | 52.7% | 0.75 | -39.8% |
| `alpha_5958_ethusdt_15m_gp_ema20_min2_ema20_volr_8_0_3_ls` | ETHUSDT | 15m | long_short | +78.5% | +26.6% | 40.1% | 0.76 | 0.99 | 0.10 | -2.1% | 715 | 39.2% | 1.15 | -60.4% |
| `alpha_5959_ethusdt_1h_kalman_efficiency_trend_40_8_0_4_3_30_so` | ETHUSDT | 1h | short_only | -21.5% | -5.9% | 44.8% | -0.01 | -0.37 | 0.65 | +24.6% | 171 | 29.8% | 0.99 | +14.4% |
| `alpha_5960_ethusdt_30m_asymmetric_semivariance_36_0_32_momentum` | ETHUSDT | 30m | long_only | -7.3% | -2.5% | 52.1% | 0.15 | 0.22 | -0.06 | -7.6% | 552 | 34.6% | 1.04 | -39.8% |
| `alpha_5961_ethusdt_30m_comp_rsi_regime_vwap_volum_filter_so` | ETHUSDT | 30m | short_only | -37.6% | -14.5% | 48.6% | -0.28 | -0.10 | -0.77 | -22.2% | 1,184 | 37.8% | 0.96 | -39.8% |
| `alpha_5962_ethusdt_1d_gp_ema20_min2_sub_volr_8_32_0_3_ls` | ETHUSDT | 1d | long_short | -99.9% | -70.1% | 100.0% | -0.62 | -0.66 | -0.52 | -83.6% | 31 | 51.6% | 0.61 | +106.4% |
| `alpha_5963_ethusdt_30m_hurst_variance_regime_3_72_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -93.5% | -59.8% | 94.1% | -3.13 | -3.32 | -2.79 | -55.9% | 2,190 | 37.4% | 0.67 | -39.8% |
| `alpha_5964_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 1h | long_short | -85.2% | -38.0% | 86.8% | -0.97 | -0.71 | -1.58 | -58.0% | 1,068 | 37.8% | 0.85 | +14.4% |
| `alpha_5965_ethusdt_15m_kalman_efficiency_trend_18_3_0_25_3_30_so` | ETHUSDT | 15m | short_only | +57.2% | +20.2% | 39.2% | 0.67 | 1.03 | -0.41 | -12.5% | 699 | 31.6% | 1.13 | -60.4% |
| `alpha_5966_ethusdt_30m_liquidity_sweep_reversal_40_0_38_10_lo` | ETHUSDT | 30m | long_only | -30.3% | -11.3% | 38.1% | -0.27 | -0.17 | -0.50 | -15.7% | 665 | 53.2% | 0.94 | -39.8% |
| `alpha_5967_ethusdt_5m_comp_kalman_eff_vwap_volum_filter_ls` | ETHUSDT | 5m | long_short | -99.5% | -97.2% | 99.5% | -9.16 | -8.92 | -9.72 | -81.9% | 4,872 | 30.6% | 0.61 | -43.7% |
| `alpha_5968_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp` | ETHUSDT | 4h | long_short | -89.9% | -36.8% | 90.9% | -1.34 | -1.60 | -0.62 | -25.4% | 133 | 45.1% | 0.44 | -65.9% |
| `alpha_5969_ethusdt_5m_gp_ema20_min2_ret_32_sub_ef_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -43.7% |
| `alpha_5970_ethusdt_4h_hurst_variance_regime_3_72_0_2_2_0_so` | ETHUSDT | 4h | short_only | -59.7% | -16.6% | 62.0% | -1.18 | -1.01 | -1.54 | -33.1% | 241 | 40.2% | 0.60 | -65.9% |
| `alpha_5971_ethusdt_4h_kalman_efficiency_trend_40_5_0_4_3_30_lo` | ETHUSDT | 4h | long_only | +104.6% | +15.4% | 28.1% | 0.63 | 0.57 | 0.84 | +30.9% | 49 | 42.9% | 1.75 | -65.9% |
| `alpha_5972_ethusdt_15m_comp_kalman_eff_vwap_volum_dip_in_so` | ETHUSDT | 15m | short_only | -11.0% | -4.6% | 18.1% | -0.31 | -0.32 | -0.37 | -2.1% | 109 | 34.9% | 0.86 | -60.4% |
| `alpha_5973_ethusdt_30m_gp_ema20_min2_gt05_wick_1_s_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -39.8% |
| `alpha_5974_ethusdt_1h_hurst_variance_regime_3_96_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -98.6% | -65.7% | 98.8% | -2.94 | -2.88 | -3.07 | -75.5% | 2,427 | 36.6% | 0.65 | +14.4% |
| `alpha_5975_ethusdt_30m_asymmetric_semivariance_36_0_42_momentum` | ETHUSDT | 30m | long_only | -33.4% | -12.7% | 57.6% | -0.16 | 0.16 | -1.03 | -31.0% | 452 | 36.7% | 0.96 | -39.8% |
| `alpha_5976_ethusdt_1h_kalman_efficiency_trend_40_8_0_55_3_30_so` | ETHUSDT | 1h | short_only | +51.9% | +11.0% | 29.1% | 0.49 | 0.30 | 0.83 | +34.2% | 137 | 35.0% | 1.27 | +14.4% |
| `alpha_5977_ethusdt_30m_liquidity_sweep_reversal_40_0_38_16_ls` | ETHUSDT | 30m | long_short | -91.4% | -55.7% | 91.9% | -1.47 | -1.59 | -1.17 | -42.1% | 1,149 | 54.7% | 0.79 | -39.8% |
| `alpha_5978_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 1h | long_short | -19.0% | -5.1% | 44.2% | -0.05 | 0.49 | -1.36 | -38.7% | 783 | 42.9% | 0.99 | +14.4% |
| `alpha_5979_ethusdt_15m_gp_ema20_min2_tanh_volr_12_0_35_so` | ETHUSDT | 15m | short_only | -19.1% | -8.2% | 26.8% | -0.75 | 0.46 | -3.04 | -24.5% | 80 | 36.2% | 0.67 | -60.4% |
| `alpha_5980_ethusdt_5m_comp_hurst_vari_vwap_volum_dip_in_lo` | ETHUSDT | 5m | long_only | -78.1% | -64.3% | 80.0% | -3.71 | -3.38 | -4.47 | -42.4% | 1,418 | 51.0% | 0.68 | -43.7% |
| `alpha_5981_ethusdt_1d_gp_sub_ema20_wick_1_min2_gt_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +106.4% |
| `alpha_5982_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt` | ETHUSDT | 4h | long_short | -60.1% | -16.8% | 62.4% | -1.01 | -0.87 | -1.61 | -25.8% | 79 | 40.5% | 0.46 | -65.9% |
| `alpha_5983_ethusdt_15m_kalman_efficiency_trend_18_3_0_4_3_30_so` | ETHUSDT | 15m | short_only | +93.8% | +30.8% | 28.8% | 0.94 | 1.29 | -0.19 | -6.1% | 529 | 35.0% | 1.22 | -60.4% |
| `alpha_5984_ethusdt_1h_comp_hurst_vari_vwap_volum_filter_so` | ETHUSDT | 1h | short_only | -16.0% | -4.3% | 21.3% | -0.28 | -0.14 | -0.54 | -10.2% | 297 | 36.4% | 0.91 | +14.4% |
| `alpha_5985_ethusdt_30m_hurst_variance_regime_3_72_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -83.6% | -45.2% | 85.3% | -2.59 | -2.60 | -2.56 | -42.2% | 1,576 | 34.8% | 0.69 | -39.8% |
| `alpha_5986_ethusdt_4h_gp_ema20_min2_fundz_9_sub_w_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -65.9% |
| `alpha_5987_ethusdt_30m_kalman_efficiency_trend_28_5_0_55_3_30_so` | ETHUSDT | 30m | short_only | -33.8% | -12.8% | 45.1% | -0.26 | -0.39 | 0.04 | -3.6% | 251 | 33.5% | 0.92 | -39.8% |
| `alpha_5988_ethusdt_30m_vwap_volume_dislocation_20_2_3_1_7_absorp` | ETHUSDT | 30m | long_short | -4.5% | -1.5% | 16.4% | -0.19 | -0.24 | -0.03 | -0.3% | 102 | 57.8% | 0.92 | -39.8% |
| `alpha_5989_ethusdt_4h_hurst_variance_regime_3_96_0_12_1_6_so` | ETHUSDT | 4h | short_only | -79.5% | -27.2% | 82.7% | -1.17 | -0.98 | -1.57 | -49.5% | 483 | 38.5% | 0.67 | -65.9% |
| `alpha_5990_ethusdt_15m_comp_rsi_regime_vwap_volum_filter_lo` | ETHUSDT | 15m | long_only | -79.1% | -47.0% | 81.5% | -1.94 | -1.86 | -2.16 | -37.5% | 1,874 | 36.5% | 0.81 | -60.4% |
| `alpha_5991_ethusdt_30m_asymmetric_semivariance_36_0_42_momentum` | ETHUSDT | 30m | short_only | -50.2% | -20.7% | 58.4% | -0.45 | -0.62 | 0.05 | -2.7% | 455 | 34.3% | 0.89 | -39.8% |
| `alpha_5992_ethusdt_5m_gp_ema20_min2_ltm05_fundz_4_0_5_lo` | ETHUSDT | 5m | long_only | -5.7% | -3.9% | 22.9% | -0.44 | -0.26 | -1.19 | -2.9% | 153 | 43.8% | 0.88 | -43.7% |
| `alpha_5993_ethusdt_30m_liquidity_sweep_reversal_60_0_28_6_ls` | ETHUSDT | 30m | long_short | -85.2% | -47.0% | 86.6% | -1.76 | -1.94 | -1.27 | -31.1% | 1,238 | 51.5% | 0.76 | -39.8% |
| `alpha_5994_ethusdt_1h_hurst_variance_regime_3_96_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -94.8% | -52.3% | 95.6% | -2.58 | -2.52 | -2.74 | -66.7% | 1,590 | 35.2% | 0.63 | +14.4% |
| `alpha_5995_ethusdt_4h_kalman_efficiency_trend_40_5_0_55_3_30_lo` | ETHUSDT | 4h | long_only | +192.3% | +24.0% | 23.4% | 0.91 | 0.90 | 0.94 | +34.6% | 40 | 47.5% | 2.54 | -65.9% |
| `alpha_5996_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 1h | long_short | -33.7% | -9.8% | 55.8% | -0.15 | 0.45 | -1.55 | -49.4% | 702 | 42.0% | 0.97 | +14.4% |
| `alpha_5997_ethusdt_5m_comp_kalman_eff_impulse_ef_agree_so` | ETHUSDT | 5m | short_only | -85.0% | -72.4% | 85.5% | -4.27 | -4.28 | -4.29 | -39.2% | 1,879 | 31.6% | 0.69 | -43.7% |
| `alpha_5998_ethusdt_1d_gp_sub_ema20_ret_4_max2_gt0_0_3_ls` | ETHUSDT | 1d | long_short | -83.4% | -25.9% | 89.9% | -0.46 | -0.55 | -0.17 | -18.1% | 111 | 61.3% | 0.65 | +106.4% |
| `alpha_5999_ethusdt_15m_kalman_efficiency_trend_18_3_0_55_3_30_so` | ETHUSDT | 15m | short_only | -10.6% | -4.5% | 46.4% | 0.02 | 0.45 | -1.41 | -24.4% | 436 | 36.2% | 1.01 | -60.4% |
| `alpha_6000_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt` | ETHUSDT | 4h | long_short | -73.9% | -23.6% | 77.1% | -1.00 | -0.91 | -1.40 | -31.5% | 75 | 38.7% | 0.43 | -65.9% |
| `alpha_6001_ethusdt_1h_gp_ema20_min2_sub_ret_8_vol_0_35_so` | ETHUSDT | 1h | short_only | +19.9% | +4.7% | 24.4% | 0.30 | 0.31 | 0.29 | +5.3% | 140 | 44.3% | 1.17 | +14.4% |
| `alpha_6002_ethusdt_30m_asymmetric_semivariance_24_0_22_contraria` | ETHUSDT | 30m | long_only | -93.8% | -60.4% | 95.4% | -1.69 | -1.65 | -1.82 | -56.0% | 918 | 55.3% | 0.71 | -39.8% |
| `alpha_6003_ethusdt_15m_comp_kalman_eff_ibs_revers_dip_in_lo` | ETHUSDT | 15m | long_only | -96.8% | -75.4% | 96.9% | -5.83 | -5.09 | -8.36 | -69.1% | 3,478 | 44.9% | 0.61 | -60.4% |
| `alpha_6004_ethusdt_30m_liquidity_sweep_reversal_40_0_38_16_lo` | ETHUSDT | 30m | long_only | -32.5% | -12.3% | 57.6% | -0.22 | -0.11 | -0.47 | -17.8% | 576 | 56.6% | 0.95 | -39.8% |
| `alpha_6005_ethusdt_4h_hurst_variance_regime_3_96_0_16_1_8_so` | ETHUSDT | 4h | short_only | -72.8% | -22.9% | 74.2% | -1.49 | -1.18 | -2.08 | -47.4% | 304 | 36.2% | 0.55 | -65.9% |
| `alpha_6006_ethusdt_1h_kalman_efficiency_trend_18_5_0_25_3_30_lo` | ETHUSDT | 1h | long_only | -41.3% | -12.5% | 52.9% | -0.18 | 0.21 | -1.12 | -42.7% | 354 | 31.4% | 0.95 | +14.4% |
| `alpha_6007_ethusdt_1h_comp_heiken_ma_vwap_volum_filter_so` | ETHUSDT | 1h | short_only | -64.7% | -23.0% | 66.9% | -0.72 | -0.53 | -1.13 | -38.4% | 775 | 37.7% | 0.86 | +14.4% |
| `alpha_6008_ethusdt_15m_gp_ema20_add_tanh_ret_32_wi_0_3_ls` | ETHUSDT | 15m | long_short | -30.7% | -13.9% | 65.4% | -0.32 | 0.11 | -1.83 | -28.3% | 511 | 38.0% | 0.94 | -60.4% |
| `alpha_6009_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_absor` | ETHUSDT | 30m | long_short | -94.8% | -62.7% | 95.3% | -2.88 | -2.96 | -2.71 | -54.6% | 1,639 | 50.3% | 0.68 | -39.8% |
| `alpha_6010_ethusdt_1h_hurst_variance_regime_8_36_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -83.6% | -36.4% | 85.2% | -1.31 | -1.00 | -1.97 | -57.1% | 1,137 | 43.6% | 0.77 | +14.4% |
| `alpha_6011_ethusdt_30m_comp_hurst_vari_vwap_volum_dip_in_so` | ETHUSDT | 30m | short_only | -72.3% | -34.7% | 79.8% | -1.44 | -2.13 | 0.45 | +7.3% | 566 | 54.2% | 0.72 | -39.8% |
| `alpha_6012_ethusdt_4h_kalman_efficiency_trend_40_8_0_25_3_30_lo` | ETHUSDT | 4h | long_only | +146.4% | +19.8% | 32.7% | 0.68 | 0.55 | 1.06 | +50.8% | 62 | 38.7% | 1.67 | -65.9% |
| `alpha_6013_ethusdt_1d_gp_ema20_max2_mul_fundz_42_0_3_ls` | ETHUSDT | 1d | long_short | +0.1% | +0.0% | 73.9% | 0.35 | 0.49 | -0.01 | -33.0% | 23 | 47.8% | 1.53 | +106.4% |
| `alpha_6014_ethusdt_5m_gp_ema20_min2_add_volr_8_32_0_45_so` | ETHUSDT | 5m | short_only | -25.1% | -17.8% | 38.5% | -0.76 | -0.60 | -1.23 | -10.6% | 385 | 35.8% | 0.86 | -43.7% |
| `alpha_6015_ethusdt_5m_comp_hurst_vari_vwap_volum_dip_in_ls` | ETHUSDT | 5m | long_short | -93.9% | -85.0% | 94.1% | -5.13 | -4.94 | -5.60 | -59.3% | 2,821 | 50.0% | 0.68 | -43.7% |
| `alpha_6016_ethusdt_30m_hurst_variance_regime_3_96_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -94.7% | -62.3% | 95.0% | -3.13 | -3.47 | -2.33 | -48.0% | 2,635 | 38.4% | 0.70 | -39.8% |
| `alpha_6017_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 1h | long_short | -22.3% | -6.1% | 36.7% | -0.21 | 0.02 | -0.66 | -18.8% | 457 | 41.1% | 0.95 | +14.4% |
| `alpha_6018_ethusdt_15m_kalman_efficiency_trend_18_5_0_25_3_30_so` | ETHUSDT | 15m | short_only | +26.0% | +9.8% | 46.2% | 0.43 | 0.65 | -0.19 | -8.8% | 774 | 31.0% | 1.08 | -60.4% |
| `alpha_6019_ethusdt_30m_asymmetric_semivariance_24_0_22_contraria` | ETHUSDT | 30m | long_short | -99.4% | -81.4% | 99.4% | -2.45 | -2.53 | -2.25 | -70.8% | 2,119 | 58.9% | 0.73 | -39.8% |
| `alpha_6020_ethusdt_4h_gp_ema20_min2_ret_16_sub_re_0_5_lo` | ETHUSDT | 4h | long_only | +6.3% | +1.2% | 18.7% | 0.18 | 0.00 | 0.49 | +7.3% | 7 | 57.1% | 1.70 | -65.9% |
| `alpha_6021_nasdaq_4h_gp_ema20_min2_ret_32_sub_re_0_45_so` | NASDAQ | 4h | short_only | -2.1% | -2.9% | 9.2% | -0.09 | -1.09 | 0.83 | +4.0% | 11 | 63.6% | 0.80 | +9.2% |
| `alpha_6022_nasdaq_30m_asymmetric_semivariance_60_0_22_momentum_s` | NASDAQ | 30m | short_only | -20.3% | -27.7% | 22.1% | -1.83 | -2.64 | -0.58 | -3.0% | 98 | 31.6% | 0.61 | +9.0% |
| `alpha_6023_nasdaq_1d_gp_ema20_min2_sub_volr_12_4_0_35_so` | NASDAQ | 1d | short_only | +6.1% | +8.9% | 13.6% | 0.51 | -0.38 | 1.98 | +10.7% | 2 | 50.0% | 9.32 | +9.4% |
| `alpha_6024_nasdaq_1h_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 1h | short_only | -19.6% | -26.8% | 20.8% | -2.41 | -3.86 | -0.70 | -2.8% | 131 | 32.1% | 0.60 | +9.0% |
| `alpha_6025_nasdaq_30m_liquidity_sweep_reversal_60_0_38_16_ls` | NASDAQ | 30m | long_short | -27.8% | -37.3% | 32.6% | -3.16 | -4.04 | -1.57 | -5.7% | 219 | 44.8% | 0.59 | +9.0% |
| `alpha_6026_nasdaq_4h_comp_heiken_ma_vwap_volum_dip_in_so` | NASDAQ | 4h | short_only | -1.0% | -1.5% | 1.0% | -2.19 | -1.44 | -3.61 | -0.6% | 3 | 0.0% | 0.00 | +9.2% |
| `alpha_6027_nasdaq_15m_kalman_efficiency_trend_12_5_0_4_3_30_ls` | NASDAQ | 15m | long_short | -46.3% | -59.0% | 47.7% | -3.89 | -4.90 | -2.16 | -11.8% | 551 | 25.2% | 0.62 | +9.2% |
| `alpha_6028_nasdaq_1h_hurst_variance_regime_4_48_0_16_1_8_ls` | NASDAQ | 1h | long_short | -57.8% | -71.0% | 58.9% | -6.99 | -6.43 | -8.23 | -30.3% | 590 | 29.0% | 0.43 | +9.0% |
| `alpha_6029_nasdaq_5m_gp_ema20_min2_wick_4_zs24_v_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_6030_nasdaq_30m_kalman_efficiency_trend_28_5_0_55_3_30_so` | NASDAQ | 30m | short_only | -7.7% | -10.9% | 10.8% | -0.76 | -0.69 | -0.91 | -3.5% | 60 | 36.7% | 0.72 | +9.0% |
| `alpha_6031_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 4h | long_only | +0.5% | +0.8% | 5.4% | 0.17 | 0.14 | 0.22 | +0.3% | 6 | 50.0% | 1.13 | +9.2% |
| `alpha_6032_nasdaq_5m_comp_asymmetric_vwap_volum_dip_in_so` | NASDAQ | 5m | short_only | -8.2% | -11.5% | 11.2% | -2.99 | -6.18 | 1.12 | +1.2% | 103 | 23.3% | 0.47 | +9.1% |
| `alpha_6033_nasdaq_4h_hurst_variance_regime_3_48_0_16_1_8_so` | NASDAQ | 4h | short_only | -16.0% | -22.1% | 19.8% | -2.47 | -4.23 | 0.77 | +1.7% | 104 | 28.9% | 0.55 | +9.2% |
| `alpha_6034_nasdaq_1h_gp_ema20_min2_mul_fundz_21_0_3_ls` | NASDAQ | 1h | long_short | -13.5% | -18.8% | 13.7% | -1.22 | -1.19 | -1.30 | -5.3% | 54 | 24.1% | 0.60 | +9.0% |
| `alpha_6035_nasdaq_15m_comp_heiken_ma_vwap_volum_dip_in_lo` | NASDAQ | 15m | long_only | -3.0% | -4.2% | 3.0% | -2.38 | -1.52 | -6.19 | -1.5% | 40 | 17.5% | 0.36 | +9.2% |
| `alpha_6036_nasdaq_30m_asymmetric_semivariance_36_0_42_momentum_l` | NASDAQ | 30m | long_short | -34.2% | -45.1% | 34.6% | -3.31 | -3.73 | -2.56 | -10.8% | 255 | 30.2% | 0.59 | +9.0% |
| `alpha_6037_nasdaq_4h_kalman_efficiency_trend_18_3_0_55_3_30_lo` | NASDAQ | 4h | long_only | +3.1% | +4.4% | 6.6% | 0.54 | 1.18 | -1.58 | -2.2% | 12 | 50.0% | 1.38 | +9.2% |
| `alpha_6038_nasdaq_15m_gp_ema20_min2_add_fundz_42_0_35_so` | NASDAQ | 15m | short_only | -12.5% | -17.4% | 20.6% | -0.99 | -2.77 | 1.31 | +6.2% | 144 | 34.0% | 0.80 | +9.2% |
| `alpha_6039_nasdaq_30m_liquidity_sweep_reversal_24_0_38_16_lo` | NASDAQ | 30m | long_only | -7.5% | -10.6% | 18.3% | -0.72 | -0.18 | -1.76 | -6.1% | 157 | 51.6% | 0.86 | +9.0% |
| `alpha_6040_nasdaq_1h_comp_hurst_vari_vwap_volum_dip_in_so` | NASDAQ | 1h | short_only | -5.4% | -7.6% | 11.1% | -0.72 | -2.20 | 0.85 | +2.5% | 53 | 45.3% | 0.75 | +9.0% |
| `alpha_6041_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_absorpt` | NASDAQ | 30m | long_short | -0.5% | -0.8% | 3.5% | -0.21 | 1.75 | -2.85 | -2.7% | 31 | 54.8% | 0.92 | +9.0% |
| `alpha_6042_nasdaq_30m_hurst_variance_regime_3_96_0_2_2_0_lo` | NASDAQ | 30m | long_only | -25.5% | -34.4% | 26.9% | -5.08 | -5.92 | -4.23 | -9.4% | 309 | 24.9% | 0.44 | +9.0% |
| `alpha_6043_nasdaq_1d_gp_ema20_min2_gt10_ret_16_s_0_3_ls` | NASDAQ | 1d | long_short | +8.4% | +12.3% | 6.6% | 0.91 | 0.00 | 1.66 | +8.4% | 1 | 100.0% | 999.00 | +9.4% |
| `alpha_6044_nasdaq_1h_kalman_efficiency_trend_18_3_0_25_3_30_lo` | NASDAQ | 1h | long_only | -0.5% | -0.7% | 11.0% | 0.01 | 0.97 | -1.78 | -5.6% | 61 | 37.7% | 1.00 | +9.0% |
| `alpha_6045_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 1h | short_only | -7.1% | -10.0% | 11.3% | -1.20 | -2.78 | 1.48 | +3.1% | 85 | 43.5% | 0.76 | +9.0% |
| `alpha_6046_nasdaq_4h_hurst_variance_regime_3_48_0_2_2_0_so` | NASDAQ | 4h | short_only | -18.0% | -24.7% | 19.0% | -3.23 | -3.53 | -2.93 | -6.7% | 74 | 23.0% | 0.35 | +9.2% |
| `alpha_6047_nasdaq_5m_comp_asymmetric_liquidity_dip_in_ls` | NASDAQ | 5m | long_short | -50.3% | -63.3% | 51.3% | -10.25 | -11.55 | -8.10 | -17.7% | 700 | 30.1% | 0.36 | +9.1% |
| `alpha_6048_nasdaq_15m_kalman_efficiency_trend_12_5_0_55_3_30_ls` | NASDAQ | 15m | long_short | -46.0% | -58.6% | 48.4% | -4.12 | -4.94 | -2.60 | -12.5% | 485 | 24.5% | 0.60 | +9.2% |
| `alpha_6049_nasdaq_30m_gp_ema20_min2_sub_fundz_9_v_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.0% |
| `alpha_6050_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 4h | long_short | +0.0% | +0.0% | 5.2% | 0.05 | 0.26 | -0.31 | -0.8% | 31 | 51.6% | 1.02 | +9.2% |
| `alpha_6051_nasdaq_30m_comp_heiken_ma_vwap_volum_dip_in_so` | NASDAQ | 30m | short_only | -3.9% | -5.5% | 3.9% | -3.59 | -3.04 | -4.68 | -1.8% | 24 | 12.5% | 0.12 | +9.0% |
| `alpha_6052_nasdaq_1h_hurst_variance_regime_4_48_0_2_2_0_ls` | NASDAQ | 1h | long_short | -55.8% | -68.9% | 56.7% | -7.87 | -7.03 | -9.70 | -29.8% | 485 | 27.6% | 0.37 | +9.0% |
| `alpha_6053_nasdaq_5m_gp_ema20_min2_ret_16_sub_vo_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_6054_nasdaq_30m_liquidity_sweep_reversal_40_0_28_6_lo` | NASDAQ | 30m | long_only | -8.4% | -11.7% | 13.4% | -1.12 | -0.36 | -2.25 | -6.8% | 180 | 43.9% | 0.81 | +9.0% |
| `alpha_6055_nasdaq_15m_comp_rsi_regime_vwap_volum_dip_in_so` | NASDAQ | 15m | short_only | +0.1% | +0.1% | 0.5% | 0.23 | 1.91 | -2.19 | -0.2% | 2 | 50.0% | 1.27 | +9.2% |
| `alpha_6056_nasdaq_30m_asymmetric_semivariance_60_0_22_momentum_l` | NASDAQ | 30m | long_short | -28.1% | -37.6% | 30.7% | -2.34 | -2.04 | -2.92 | -13.5% | 218 | 29.8% | 0.64 | +9.0% |
| `alpha_6057_nasdaq_4h_kalman_efficiency_trend_18_5_0_25_3_30_lo` | NASDAQ | 4h | long_only | +4.7% | +6.7% | 10.3% | 0.57 | 1.71 | -2.19 | -5.6% | 20 | 40.0% | 1.30 | +9.2% |
| `alpha_6058_nasdaq_1d_gp_ema20_min2_mul_ret_4_wic_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_6059_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | NASDAQ | 1h | long_only | -1.8% | -2.6% | 4.8% | -0.40 | 0.03 | -1.85 | -1.8% | 31 | 41.9% | 0.85 | +9.0% |
| `alpha_6060_nasdaq_4h_comp_hurst_vari_vwap_volum_filter_so` | NASDAQ | 4h | short_only | -4.6% | -6.5% | 6.4% | -0.96 | 0.29 | -2.28 | -5.1% | 19 | 36.8% | 0.60 | +9.2% |
| `alpha_6061_nasdaq_15m_kalman_efficiency_trend_12_8_0_25_3_30_ls` | NASDAQ | 15m | long_short | -51.6% | -64.6% | 53.0% | -4.05 | -5.16 | -2.15 | -13.2% | 635 | 25.7% | 0.63 | +9.2% |
| `alpha_6062_nasdaq_30m_hurst_variance_regime_4_36_0_12_1_6_lo` | NASDAQ | 30m | long_only | -53.5% | -66.6% | 53.6% | -7.88 | -7.52 | -8.88 | -27.7% | 715 | 32.7% | 0.42 | +9.0% |
| `alpha_6063_nasdaq_15m_gp_ema20_min2_sub_ret_16_vo_0_35_so` | NASDAQ | 15m | short_only | -23.8% | -32.2% | 29.3% | -1.61 | -3.27 | 0.72 | +3.6% | 153 | 29.4% | 0.68 | +9.2% |
| `alpha_6064_nasdaq_1h_kalman_efficiency_trend_18_3_0_4_3_30_lo` | NASDAQ | 1h | long_only | -7.6% | -10.7% | 17.6% | -0.94 | 0.24 | -3.82 | -8.5% | 54 | 31.5% | 0.74 | +9.0% |
| `alpha_6065_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 4h | long_short | -5.2% | -7.3% | 11.1% | -0.68 | -0.16 | -1.53 | -4.3% | 28 | 46.4% | 0.76 | +9.2% |
| `alpha_6066_nasdaq_1h_comp_heiken_ma_vwap_volum_dip_in_so` | NASDAQ | 1h | short_only | -0.7% | -1.0% | 1.2% | -0.80 | -1.44 | -1.42 | -0.7% | 6 | 33.3% | 0.24 | +9.0% |
| `alpha_6067_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_lo` | NASDAQ | 30m | long_only | -10.5% | -14.7% | 18.8% | -1.26 | -0.50 | -2.46 | -8.0% | 143 | 44.1% | 0.77 | +9.0% |
| `alpha_6068_nasdaq_4h_hurst_variance_regime_3_72_0_12_1_6_so` | NASDAQ | 4h | short_only | -16.1% | -22.2% | 18.5% | -2.51 | -4.50 | 0.19 | +0.3% | 88 | 31.8% | 0.50 | +9.2% |
| `alpha_6069_nasdaq_5m_gp_ema20_min2_max2_ret_16_w_0_45_so` | NASDAQ | 5m | short_only | -25.9% | -34.9% | 26.3% | -7.12 | -8.19 | -4.48 | -5.0% | 241 | 24.9% | 0.28 | +9.1% |
| `alpha_6070_nasdaq_30m_asymmetric_semivariance_24_0_32_contrarian` | NASDAQ | 30m | long_short | -41.0% | -53.1% | 48.4% | -3.76 | -4.63 | -2.42 | -12.0% | 455 | 47.9% | 0.60 | +9.0% |
| `alpha_6071_nasdaq_1h_hurst_variance_regime_4_72_0_12_1_6_ls` | NASDAQ | 1h | long_short | -55.4% | -68.5% | 55.7% | -6.43 | -6.34 | -6.68 | -24.5% | 660 | 33.6% | 0.52 | +9.0% |
| `alpha_6072_nasdaq_5m_comp_hurst_vari_vwap_volum_dip_in_ls` | NASDAQ | 5m | long_short | -60.6% | -73.7% | 60.8% | -11.42 | -13.78 | -7.81 | -20.8% | 1,063 | 30.5% | 0.38 | +9.1% |
| `alpha_6073_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_absorp` | NASDAQ | 30m | long_only | -9.9% | -13.8% | 14.1% | -1.94 | -1.71 | -2.39 | -4.3% | 146 | 47.3% | 0.69 | +9.0% |
| `alpha_6074_nasdaq_4h_gp_ema20_min2_ret_8_sub_vol_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_6075_nasdaq_30m_kalman_efficiency_trend_28_8_0_25_3_30_so` | NASDAQ | 30m | short_only | -4.5% | -6.4% | 9.4% | -0.35 | -1.13 | 0.98 | +3.6% | 82 | 34.1% | 0.88 | +9.0% |
| `alpha_6076_nasdaq_1d_gp_ema20_min2_min2_vsurge_3_0_3_ls` | NASDAQ | 1d | long_short | +10.5% | +15.4% | 9.8% | 0.84 | 0.10 | 2.30 | +10.4% | 2 | 100.0% | 999.00 | +9.4% |
| `alpha_6077_nasdaq_15m_comp_rsi_regime_vwap_volum_filter_so` | NASDAQ | 15m | short_only | -51.9% | -65.0% | 52.0% | -7.84 | -9.79 | -4.92 | -15.8% | 526 | 23.4% | 0.42 | +9.2% |
| `alpha_6078_nasdaq_4h_kalman_efficiency_trend_18_5_0_4_3_30_lo` | NASDAQ | 4h | long_only | +5.2% | +7.5% | 8.6% | 0.67 | 2.21 | -2.90 | -7.1% | 15 | 46.7% | 1.47 | +9.2% |
| `alpha_6079_nasdaq_1h_gp_ema20_min2_neg_vsurge_20_0_3_ls` | NASDAQ | 1h | long_short | -9.2% | -13.0% | 23.7% | -0.42 | -1.93 | 2.35 | +14.5% | 6 | 33.3% | 0.62 | +9.0% |
| `alpha_6080_nasdaq_30m_liquidity_sweep_reversal_40_0_28_16_lo` | NASDAQ | 30m | long_only | -13.7% | -19.0% | 22.3% | -1.48 | -1.03 | -2.25 | -8.2% | 128 | 46.9% | 0.71 | +9.0% |
| `alpha_6081_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 1h | short_only | -8.2% | -11.6% | 11.3% | -1.17 | -2.36 | 0.64 | +1.6% | 83 | 39.8% | 0.75 | +9.0% |
| `alpha_6082_nasdaq_15m_kalman_efficiency_trend_12_8_0_4_3_30_ls` | NASDAQ | 15m | long_short | -52.8% | -65.9% | 53.9% | -4.27 | -5.23 | -2.66 | -15.6% | 569 | 25.3% | 0.60 | +9.2% |
| `alpha_6083_nasdaq_30m_asymmetric_semivariance_36_0_32_momentum_l` | NASDAQ | 30m | long_only | -4.4% | -6.2% | 11.9% | -0.46 | 0.72 | -2.91 | -7.9% | 146 | 41.8% | 0.90 | +9.0% |
| `alpha_6084_nasdaq_4h_hurst_variance_regime_3_72_0_16_1_8_so` | NASDAQ | 4h | short_only | -11.4% | -16.0% | 16.5% | -2.27 | -5.18 | 1.63 | +3.4% | 76 | 30.3% | 0.53 | +9.2% |
| `alpha_6085_xauusd_1d_kalman_efficiency_trend_40_3_0_25_3_30_lo` | XAUUSD | 1d | long_only | +44.2% | +6.3% | 19.5% | 0.56 | 0.26 | 0.99 | +32.5% | 14 | 57.1% | 3.00 | +94.2% |
| `alpha_6086_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 4h | long_only | -1.4% | -0.3% | 15.1% | -0.02 | -0.67 | 1.50 | +13.3% | 133 | 51.1% | 0.99 | +103.7% |
| `alpha_6087_xauusd_4h_gp_ema20_min2_gt10_ret_32_s_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +103.7% |
| `alpha_6088_xauusd_1d_comp_rsi_regime_ibs_revers_dip_in_ls` | XAUUSD | 1d | long_short | +10.4% | +1.7% | 21.8% | 0.22 | 0.31 | 0.10 | +0.7% | 173 | 62.4% | 1.11 | +94.2% |
| `alpha_6089_xauusd_1h_liquidity_sweep_reversal_16_0_38_6_so` | XAUUSD | 1h | short_only | -43.4% | -13.3% | 44.9% | -1.55 | -1.81 | -1.30 | -18.0% | 840 | 47.4% | 0.70 | +104.4% |
| `alpha_6090_xauusd_4h_kalman_efficiency_trend_28_3_0_4_3_30_ls` | XAUUSD | 4h | long_short | +34.1% | +6.0% | 18.5% | 0.49 | 0.40 | 0.66 | +18.0% | 107 | 38.3% | 1.45 | +103.7% |
| `alpha_6091_xauusd_30m_gp_ema20_min2_ema20_wick_4_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +82.4% |
| `alpha_6092_xauusd_1d_asymmetric_semivariance_24_0_22_contrarian` | XAUUSD | 1d | short_only | -47.1% | -10.1% | 65.1% | -0.52 | -0.68 | -0.40 | -21.1% | 39 | 53.9% | 0.46 | +94.2% |
| `alpha_6093_xauusd_1d_hurst_variance_regime_6_36_0_2_2_0_ls` | XAUUSD | 1d | long_short | -36.4% | -7.3% | 40.7% | -0.56 | -0.63 | -0.50 | -15.4% | 117 | 46.1% | 0.65 | +94.2% |
| `alpha_6094_xauusd_1h_comp_rsi_regime_vwap_volum_dip_in_lo` | XAUUSD | 1h | long_only | +1.3% | +0.3% | 0.8% | 0.36 | -0.85 | 1.13 | +2.1% | 4 | 50.0% | 2.61 | +104.4% |
| `alpha_6095_xauusd_1d_vwap_volume_dislocation_20_2_0_1_45_thrust` | XAUUSD | 1d | short_only | +1.4% | +0.2% | 8.1% | 0.07 | -0.01 | 0.17 | +2.0% | 24 | 50.0% | 1.10 | +94.2% |
| `alpha_6096_xauusd_15m_gp_ema20_min2_add_ret_8_wic_0_3_ls` | XAUUSD | 15m | long_short | -26.2% | -11.6% | 34.2% | -0.65 | -0.91 | -0.08 | -2.1% | 943 | 31.7% | 0.88 | +59.0% |
| `alpha_6097_xauusd_4h_asymmetric_semivariance_24_0_32_contrarian` | XAUUSD | 4h | long_only | +62.7% | +10.2% | 20.7% | 0.82 | 0.92 | 0.77 | +19.8% | 166 | 59.6% | 1.59 | +103.7% |
| `alpha_6098_xauusd_1h_kalman_efficiency_trend_18_5_0_55_3_30_so` | XAUUSD | 1h | short_only | -23.4% | -6.5% | 26.1% | -0.61 | -1.16 | -0.19 | -4.9% | 184 | 29.9% | 0.73 | +104.4% |
| `alpha_6099_xauusd_4h_liquidity_sweep_reversal_40_0_38_16_lo` | XAUUSD | 4h | long_only | +7.3% | +1.4% | 14.0% | 0.23 | -0.40 | 1.35 | +18.2% | 103 | 55.3% | 1.16 | +103.7% |
| `alpha_6100_xauusd_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.6% |
| `alpha_6101_xauusd_4h_comp_rsi_regime_vwap_volum_dip_in_ls` | XAUUSD | 4h | long_short | -2.0% | -0.4% | 2.0% | -0.78 | -0.53 | -1.20 | -1.5% | 3 | 0.0% | 0.00 | +103.7% |
| `alpha_6102_xauusd_1d_liquidity_sweep_reversal_60_0_28_16_so` | XAUUSD | 1d | short_only | -53.4% | -12.0% | 60.5% | -0.86 | -0.71 | -1.17 | -37.2% | 21 | 23.8% | 0.22 | +94.2% |
| `alpha_6103_xauusd_4h_hurst_variance_regime_4_36_0_12_1_6_ls` | XAUUSD | 4h | long_short | -56.2% | -15.2% | 61.2% | -1.11 | -1.46 | -0.68 | -19.4% | 1,305 | 41.9% | 0.80 | +103.7% |
| `alpha_6104_xauusd_1h_gp_ema20_min2_gt10_ret_16_s_0_3_ls` | XAUUSD | 1h | long_short | -9.4% | -2.4% | 22.1% | -0.18 | -0.71 | 0.19 | +2.2% | 180 | 43.9% | 0.91 | +104.4% |
| `alpha_6105_xauusd_1d_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | XAUUSD | 1d | short_only | +5.6% | +0.9% | 5.4% | 0.26 | 0.06 | 0.53 | +5.1% | 11 | 54.5% | 2.05 | +94.2% |
| `alpha_6106_xauusd_1h_kalman_efficiency_trend_18_8_0_25_3_30_so` | XAUUSD | 1h | short_only | -23.5% | -6.5% | 32.1% | -0.45 | -0.99 | -0.05 | -3.6% | 278 | 30.2% | 0.81 | +104.4% |
| `alpha_6107_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 4h | long_only | +1.3% | +0.3% | 13.9% | 0.07 | -0.43 | 1.01 | +12.9% | 113 | 49.6% | 1.04 | +103.7% |
| `alpha_6108_xauusd_1d_hurst_variance_regime_6_48_0_12_1_6_ls` | XAUUSD | 1d | long_short | -31.3% | -6.1% | 35.6% | -0.39 | -0.45 | -0.33 | -13.4% | 156 | 46.1% | 0.77 | +94.2% |
| `alpha_6109_xauusd_30m_gp_ema20_sub_ret_32_volr_12_0_5_lo` | XAUUSD | 30m | long_only | +12.3% | +3.9% | 8.7% | 0.63 | 0.98 | 0.23 | +1.5% | 104 | 38.5% | 1.47 | +82.4% |
| `alpha_6110_xauusd_1h_comp_asymmetric_ibs_revers_dip_in_ls` | XAUUSD | 1h | long_short | -17.6% | -4.7% | 26.2% | -0.34 | -0.04 | -0.75 | -15.8% | 2,908 | 52.5% | 0.95 | +104.4% |
| `alpha_6111_xauusd_1d_asymmetric_semivariance_24_0_32_contrarian` | XAUUSD | 1d | short_only | -41.2% | -8.5% | 57.8% | -0.45 | -0.44 | -0.52 | -24.5% | 35 | 62.9% | 0.48 | +94.2% |
| `alpha_6112_xauusd_1h_liquidity_sweep_reversal_16_0_28_10_lo` | XAUUSD | 1h | long_only | -39.6% | -11.8% | 48.7% | -1.05 | -0.45 | -1.83 | -33.2% | 728 | 50.8% | 0.77 | +104.4% |
| `alpha_6113_xauusd_4h_kalman_efficiency_trend_40_3_0_25_3_30_so` | XAUUSD | 4h | short_only | -12.9% | -2.7% | 25.4% | -0.24 | -0.10 | -0.43 | -10.4% | 47 | 38.3% | 0.76 | +103.7% |
| `alpha_6114_xauusd_15m_gp_ema20_min2_ema20_wick_1_0_3_ls` | XAUUSD | 15m | long_short | -28.8% | -12.9% | 30.1% | -2.22 | -3.35 | -0.34 | -2.0% | 243 | 37.9% | 0.45 | +59.0% |
| `alpha_6115_xauusd_4h_asymmetric_semivariance_24_0_42_contrarian` | XAUUSD | 4h | long_only | +41.0% | +7.1% | 15.1% | 0.68 | 0.54 | 0.93 | +20.4% | 149 | 59.1% | 1.50 | +103.7% |
| `alpha_6116_xauusd_1d_comp_rsi_regime_donchian_b_filter_so` | XAUUSD | 1d | short_only | +6.2% | +1.0% | 15.7% | 0.16 | -0.09 | 0.51 | +9.7% | 23 | 43.5% | 1.31 | +94.2% |
| `alpha_6117_xauusd_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo` | XAUUSD | 5m | long_only | -0.3% | -0.2% | 0.3% | -1.76 | -1.68 | -2.01 | -0.1% | 6 | 0.0% | 0.00 | +9.6% |
| `alpha_6118_xauusd_1d_kalman_efficiency_trend_18_3_0_55_3_30_so` | XAUUSD | 1d | short_only | -16.0% | -2.9% | 27.6% | -0.35 | -1.18 | 0.29 | +5.0% | 12 | 8.3% | 0.40 | +94.2% |
| `alpha_6119_xauusd_4h_hurst_variance_regime_4_36_0_16_1_8_ls` | XAUUSD | 4h | long_short | -45.0% | -11.3% | 52.8% | -0.91 | -1.11 | -0.67 | -16.5% | 1,069 | 41.5% | 0.82 | +103.7% |
| `alpha_6120_xauusd_1h_liquidity_sweep_reversal_16_0_28_16_lo` | XAUUSD | 1h | long_only | -33.1% | -9.6% | 45.2% | -0.72 | 0.24 | -1.89 | -36.2% | 613 | 51.7% | 0.83 | +104.4% |
| `alpha_6121_xauusd_4h_comp_rsi_regime_vwap_volum_filter_ls` | XAUUSD | 4h | long_short | +15.7% | +3.0% | 23.5% | 0.29 | 0.15 | 0.49 | +11.6% | 492 | 47.6% | 1.09 | +103.7% |
| `alpha_6122_ethusdt_4h_gp_ema20_min2_fundz_9_sub_v_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -65.9% |
| `alpha_6123_ethusdt_30m_kalman_efficiency_trend_28_8_0_25_3_30_so` | ETHUSDT | 30m | short_only | -33.8% | -12.8% | 55.3% | -0.16 | -0.65 | 1.00 | +32.7% | 399 | 31.6% | 0.96 | -39.8% |
| `alpha_6124_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 1h | long_short | -28.0% | -7.9% | 43.9% | -0.19 | 0.06 | -0.70 | -24.5% | 435 | 42.8% | 0.95 | +14.4% |
| `alpha_6125_ethusdt_1d_gp_ema20_min2_add_ret_32_wi_0_35_so` | ETHUSDT | 1d | short_only | -30.6% | -5.9% | 63.8% | -0.04 | -0.20 | 0.23 | +2.3% | 9 | 44.4% | 0.82 | +106.4% |
| `alpha_6126_ethusdt_5m_comp_asymmetric_vwap_volum_dip_in_lo` | ETHUSDT | 5m | long_only | -43.4% | -32.0% | 43.9% | -2.95 | -3.37 | -1.80 | -8.4% | 473 | 36.4% | 0.63 | -43.7% |
| `alpha_6127_ethusdt_15m_kalman_efficiency_trend_18_5_0_4_3_30_so` | ETHUSDT | 15m | short_only | +69.8% | +24.0% | 34.0% | 0.76 | 0.90 | 0.35 | +4.5% | 617 | 32.7% | 1.16 | -60.4% |
| `alpha_6128_ethusdt_30m_asymmetric_semivariance_60_0_22_momentum` | ETHUSDT | 30m | long_short | -47.0% | -19.0% | 74.9% | -0.10 | -0.06 | -0.21 | -19.4% | 794 | 34.9% | 0.98 | -39.8% |
| `alpha_6129_ethusdt_30m_liquidity_sweep_reversal_60_0_28_6_lo` | ETHUSDT | 30m | long_only | -31.5% | -11.8% | 46.9% | -0.42 | -0.85 | 0.58 | +10.2% | 606 | 53.5% | 0.91 | -39.8% |
| `alpha_6130_ethusdt_4h_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 4h | short_only | -71.8% | -22.4% | 76.0% | -1.08 | -1.15 | -0.90 | -22.1% | 183 | 48.6% | 0.61 | -65.9% |
| `alpha_6131_ethusdt_1h_gp_ema20_min2_gt10_wick_12_0_3_ls` | ETHUSDT | 1h | long_short | -35.1% | -10.3% | 56.9% | -0.29 | -0.84 | 1.15 | +33.7% | 241 | 51.5% | 0.90 | +14.4% |
| `alpha_6132_ethusdt_15m_comp_heiken_ma_donchian_b_filter_lo` | ETHUSDT | 15m | long_only | -82.7% | -51.0% | 84.0% | -1.67 | -1.43 | -2.30 | -47.5% | 1,188 | 29.7% | 0.78 | -60.4% |
| `alpha_6133_ethusdt_4h_hurst_variance_regime_3_96_0_2_2_0_so` | ETHUSDT | 4h | short_only | -67.4% | -20.1% | 67.8% | -1.65 | -1.21 | -2.42 | -46.6% | 189 | 33.9% | 0.43 | -65.9% |
| `alpha_6134_ethusdt_5m_gp_ema20_min2_min2_ret_32_w_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -43.7% |
| `alpha_6135_ethusdt_4h_kalman_efficiency_trend_40_8_0_4_3_30_lo` | ETHUSDT | 4h | long_only | +102.0% | +15.1% | 35.8% | 0.57 | 0.48 | 0.87 | +36.5% | 54 | 37.0% | 1.57 | -65.9% |
| `alpha_6136_ethusdt_1h_hurst_variance_regime_4_36_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -99.6% | -74.9% | 99.6% | -2.79 | -2.87 | -2.63 | -80.5% | 4,258 | 41.7% | 0.75 | +14.4% |
| `alpha_6137_ethusdt_1h_comp_rsi_regime_liquidity_dip_in_so` | ETHUSDT | 1h | short_only | -15.1% | -4.0% | 31.6% | -0.25 | -0.23 | -0.35 | -4.6% | 229 | 45.9% | 0.91 | +14.4% |
| `alpha_6138_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_absor` | ETHUSDT | 30m | long_short | -93.0% | -58.6% | 94.5% | -2.06 | -2.17 | -1.78 | -46.1% | 1,455 | 55.0% | 0.75 | -39.8% |
| `alpha_6139_ethusdt_15m_gp_ema20_min2_ret_32_sub_fu_0_3_ls` | ETHUSDT | 15m | long_short | -15.1% | -6.4% | 56.8% | 0.07 | -0.21 | 0.88 | +21.9% | 996 | 38.1% | 1.01 | -60.4% |
| `alpha_6140_ethusdt_1h_kalman_efficiency_trend_18_5_0_4_3_30_lo` | ETHUSDT | 1h | long_only | -20.1% | -5.4% | 45.3% | 0.00 | 0.36 | -0.91 | -33.5% | 293 | 32.8% | 1.00 | +14.4% |
| `alpha_6141_ethusdt_30m_asymmetric_semivariance_60_0_22_momentum` | ETHUSDT | 30m | short_only | -44.1% | -17.6% | 56.8% | -0.21 | -0.13 | -0.40 | -22.7% | 392 | 38.5% | 0.95 | -39.8% |
| `alpha_6142_ethusdt_30m_comp_hurst_vari_donchian_b_filter_so` | ETHUSDT | 30m | short_only | -58.7% | -25.5% | 67.2% | -1.14 | -0.71 | -2.48 | -35.8% | 746 | 31.0% | 0.80 | -39.8% |
| `alpha_6143_ethusdt_1d_gp_ema20_min2_sub_fundz_9_w_0_3_ls` | ETHUSDT | 1d | long_short | -93.0% | -35.8% | 96.4% | -0.26 | -0.39 | 0.22 | -1.8% | 43 | 44.2% | 0.64 | +106.4% |
| `alpha_6144_ethusdt_30m_hurst_variance_regime_3_96_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -85.7% | -47.6% | 88.0% | -2.44 | -2.69 | -1.83 | -34.8% | 1,914 | 37.1% | 0.73 | -39.8% |
| `alpha_6145_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_thrust` | ETHUSDT | 1h | long_short | -16.2% | -4.3% | 43.5% | 0.05 | 0.35 | -0.69 | -29.6% | 1,033 | 40.0% | 1.01 | +14.4% |
| `alpha_6146_ethusdt_15m_kalman_efficiency_trend_18_5_0_55_3_30_so` | ETHUSDT | 15m | short_only | +55.1% | +19.5% | 32.8% | 0.68 | 1.00 | -0.36 | -9.3% | 523 | 34.2% | 1.15 | -60.4% |
| `alpha_6147_ethusdt_30m_liquidity_sweep_reversal_60_0_28_10_lo` | ETHUSDT | 30m | long_only | -29.0% | -10.8% | 42.1% | -0.29 | -0.55 | 0.33 | +4.8% | 530 | 54.3% | 0.94 | -39.8% |
| `alpha_6148_ethusdt_5m_comp_asymmetric_donchian_b_filter_ls` | ETHUSDT | 5m | long_short | -96.8% | -90.3% | 97.0% | -4.58 | -4.60 | -4.61 | -58.8% | 3,171 | 28.0% | 0.73 | -43.7% |
| `alpha_6149_ethusdt_4h_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 4h | short_only | -74.5% | -24.0% | 80.3% | -0.97 | -1.19 | -0.35 | -13.6% | 166 | 59.6% | 0.65 | -65.9% |
| `alpha_6150_ethusdt_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -43.7% |
| `alpha_6151_ethusdt_4h_hurst_variance_regime_4_36_0_12_1_6_so` | ETHUSDT | 4h | short_only | -91.2% | -38.5% | 93.2% | -1.50 | -1.37 | -1.86 | -55.6% | 700 | 39.9% | 0.68 | -65.9% |
| `alpha_6152_ethusdt_4h_kalman_efficiency_trend_40_8_0_55_3_30_lo` | ETHUSDT | 4h | long_only | +175.7% | +22.5% | 27.7% | 0.80 | 0.75 | 0.98 | +39.2% | 45 | 42.2% | 2.01 | -65.9% |
| `alpha_6153_ethusdt_15m_comp_kalman_eff_vwap_volum_filter_so` | ETHUSDT | 15m | short_only | -73.7% | -41.9% | 75.4% | -1.91 | -2.18 | -1.20 | -20.7% | 1,355 | 35.8% | 0.80 | -60.4% |
| `alpha_6154_ethusdt_30m_asymmetric_semivariance_60_0_32_momentum` | ETHUSDT | 30m | long_short | -48.4% | -19.7% | 62.7% | -0.16 | 0.14 | -0.89 | -40.8% | 630 | 37.8% | 0.97 | -39.8% |
| `alpha_6155_ethusdt_1h_hurst_variance_regime_8_48_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -88.0% | -41.2% | 88.8% | -1.30 | -0.66 | -2.75 | -72.6% | 1,390 | 44.5% | 0.79 | +14.4% |
| `alpha_6156_ethusdt_30m_gp_ema20_min2_mul_fundz_9_r_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -39.8% |
| `alpha_6157_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_thrust` | ETHUSDT | 1h | long_short | -58.0% | -19.5% | 63.5% | -0.35 | -0.16 | -0.83 | -36.9% | 853 | 38.8% | 0.93 | +14.4% |
| `alpha_6158_ethusdt_30m_liquidity_sweep_reversal_40_0_28_6_so` | ETHUSDT | 30m | short_only | -82.7% | -44.2% | 83.3% | -2.00 | -1.60 | -3.45 | -48.0% | 833 | 50.7% | 0.65 | -39.8% |
| `alpha_6159_ethusdt_1d_gp_ema20_add_max2_wick_12_w_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +106.4% |
| `alpha_6160_ethusdt_1h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | ETHUSDT | 1h | long_only | -13.1% | -3.5% | 51.1% | 0.04 | 0.54 | -1.23 | -38.8% | 244 | 34.4% | 1.02 | +14.4% |
| `alpha_6161_ethusdt_5m_comp_asymmetric_vwap_volum_dip_in_ls` | ETHUSDT | 5m | long_short | -62.8% | -48.8% | 63.2% | -3.98 | -4.92 | -1.67 | -11.3% | 850 | 35.5% | 0.64 | -43.7% |
| `alpha_6162_ethusdt_15m_kalman_efficiency_trend_18_8_0_25_3_30_so` | ETHUSDT | 15m | short_only | -0.9% | -0.4% | 54.4% | 0.21 | 0.18 | 0.27 | +2.5% | 803 | 31.6% | 1.04 | -60.4% |
| `alpha_6163_ethusdt_4h_gp_ema20_min2_fundz_9_sub_w_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -65.9% |
| `alpha_6164_ethusdt_1h_comp_rsi_regime_ibs_revers_dip_in_so` | ETHUSDT | 1h | short_only | -84.0% | -36.8% | 85.5% | -1.53 | -1.96 | -0.59 | -22.3% | 1,703 | 47.7% | 0.80 | +14.4% |
| `alpha_6165_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_absor` | ETHUSDT | 30m | long_short | -63.3% | -28.4% | 64.5% | -1.69 | -1.17 | -2.88 | -40.0% | 643 | 49.9% | 0.72 | -39.8% |
| `alpha_6166_ethusdt_4h_hurst_variance_regime_4_36_0_16_1_8_so` | ETHUSDT | 4h | short_only | -87.4% | -33.9% | 90.7% | -1.46 | -1.29 | -1.90 | -52.6% | 595 | 41.5% | 0.67 | -65.9% |
| `alpha_6167_ethusdt_15m_gp_ema20_min2_gt05_volr_6_2_0_3_ls` | ETHUSDT | 15m | long_short | +1.0% | +0.4% | 0.8% | 0.57 | 0.68 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | -60.4% |
| `alpha_6168_ethusdt_30m_asymmetric_semivariance_60_0_22_momentum` | ETHUSDT | 30m | long_only | -30.0% | -11.2% | 58.5% | -0.06 | 0.09 | -0.47 | -20.0% | 375 | 35.2% | 0.98 | -39.8% |
| `alpha_6169_ethusdt_30m_kalman_efficiency_trend_28_8_0_4_3_30_so` | ETHUSDT | 30m | short_only | -45.1% | -18.1% | 56.0% | -0.35 | -0.72 | 0.49 | +11.0% | 332 | 33.4% | 0.91 | -39.8% |
| `alpha_6170_ethusdt_4h_vwap_volume_dislocation_20_2_0_1_45_absorp` | ETHUSDT | 4h | short_only | -39.0% | -9.4% | 46.9% | -0.64 | -0.55 | -0.95 | -15.0% | 75 | 54.7% | 0.61 | -65.9% |
| `alpha_6171_ethusdt_15m_comp_hurst_vari_vwap_volum_dip_in_lo` | ETHUSDT | 15m | long_only | -49.5% | -24.3% | 52.0% | -0.79 | -0.61 | -1.28 | -24.3% | 872 | 55.5% | 0.88 | -60.4% |
| `alpha_6172_ethusdt_1h_hurst_variance_regime_4_36_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -99.4% | -72.8% | 99.5% | -2.95 | -2.97 | -2.93 | -81.4% | 3,573 | 40.4% | 0.73 | +14.4% |
| `alpha_6173_ethusdt_30m_liquidity_sweep_reversal_60_0_28_16_lo` | ETHUSDT | 30m | long_only | -45.9% | -18.5% | 59.4% | -0.50 | -0.80 | 0.23 | +1.9% | 452 | 55.1% | 0.89 | -39.8% |
| `alpha_6174_ethusdt_5m_gp_ema20_min2_volr_6_24_zs2_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -43.7% |
| `alpha_6175_ethusdt_30m_hurst_variance_regime_3_48_0_2_2_0_ls` | ETHUSDT | 30m | long_short | -99.3% | -80.6% | 99.4% | -4.34 | -4.39 | -4.21 | -75.7% | 3,865 | 36.0% | 0.67 | -39.8% |
| `alpha_6176_ethusdt_5m_comp_asymmetric_donchian_b_filter_so` | ETHUSDT | 5m | short_only | -82.5% | -69.3% | 84.2% | -3.42 | -3.64 | -2.87 | -29.0% | 1,554 | 28.0% | 0.74 | -43.7% |
| `alpha_6177_ethusdt_1d_gp_ema20_min2_neg_ret_32_su_0_35_so` | ETHUSDT | 1d | short_only | -100.0% | -22.5% | 100.0% | 0.26 | 0.24 | 0.86 | +84.2% | 19 | 52.6% | 0.85 | +106.4% |
| `alpha_6178_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 1h | long_short | +6.1% | +1.5% | 35.1% | 0.19 | 0.66 | -1.06 | -30.3% | 647 | 43.6% | 1.05 | +14.4% |
| `alpha_6179_ethusdt_15m_kalman_efficiency_trend_18_8_0_4_3_30_so` | ETHUSDT | 15m | short_only | +54.2% | +19.2% | 37.4% | 0.63 | 0.64 | 0.64 | +12.5% | 672 | 33.2% | 1.13 | -60.4% |
| `alpha_6180_ethusdt_1h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | ETHUSDT | 1h | long_only | -40.8% | -12.3% | 59.5% | -0.15 | 0.28 | -1.22 | -46.5% | 360 | 31.4% | 0.96 | +14.4% |
| `alpha_6181_ethusdt_30m_asymmetric_semivariance_60_0_32_momentum` | ETHUSDT | 30m | long_only | -52.2% | -21.7% | 61.8% | -0.44 | -0.44 | -0.43 | -17.9% | 307 | 37.8% | 0.88 | -39.8% |
| `alpha_6182_ethusdt_4h_vwap_volume_dislocation_20_2_0_1_45_absorp` | ETHUSDT | 4h | short_only | -51.7% | -13.6% | 56.4% | -0.80 | -0.86 | -0.64 | -13.8% | 74 | 58.1% | 0.59 | -65.9% |
| `alpha_6183_ethusdt_1h_gp_ema20_min2_mul_ret_8_wic_0_3_ls` | ETHUSDT | 1h | long_short | -88.8% | -42.1% | 92.8% | -0.78 | -1.46 | 0.71 | +33.1% | 485 | 46.2% | 0.81 | +14.4% |
| `alpha_6184_ethusdt_4h_hurst_variance_regime_4_36_0_2_2_0_so` | ETHUSDT | 4h | short_only | -83.4% | -30.2% | 87.4% | -1.45 | -1.37 | -1.66 | -44.3% | 475 | 40.2% | 0.64 | -65.9% |
| `alpha_6185_ethusdt_15m_comp_rsi_regime_ibs_revers_dip_in_ls` | ETHUSDT | 15m | long_short | -100.0% | -96.6% | 100.0% | -8.62 | -7.50 | -11.80 | -95.2% | 9,061 | 44.6% | 0.65 | -60.4% |
| `alpha_6186_ethusdt_30m_liquidity_sweep_reversal_60_0_38_6_lo` | ETHUSDT | 30m | long_only | -31.3% | -11.7% | 44.5% | -0.44 | -0.84 | 0.46 | +7.4% | 572 | 53.1% | 0.91 | -39.8% |
| `alpha_6187_ethusdt_15m_gp_ema20_min2_sub_vsurge_20_0_3_ls` | ETHUSDT | 15m | long_short | -89.3% | -59.7% | 91.8% | -1.61 | -1.97 | -0.56 | -20.0% | 2,111 | 46.0% | 0.85 | -60.4% |
| `alpha_6188_ethusdt_30m_comp_heiken_ma_donchian_b_filter_so` | ETHUSDT | 30m | short_only | -51.6% | -21.4% | 58.2% | -0.47 | -0.54 | -0.30 | -13.5% | 713 | 33.0% | 0.91 | -39.8% |
| `alpha_6189_ethusdt_1h_hurst_variance_regime_8_48_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -88.9% | -42.3% | 89.6% | -1.45 | -0.90 | -2.69 | -69.8% | 1,210 | 44.4% | 0.76 | +14.4% |
| `alpha_6190_ethusdt_30m_kalman_efficiency_trend_40_8_0_25_3_30_ls` | ETHUSDT | 30m | long_short | -71.5% | -34.1% | 77.4% | -0.48 | -0.54 | -0.33 | -23.8% | 641 | 29.9% | 0.91 | -39.8% |
| `alpha_6191_ethusdt_4h_gp_ema20_min2_mul_fundz_42_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -65.9% |
| `alpha_6192_ethusdt_5m_comp_asymmetric_vwap_volum_filter_ls` | ETHUSDT | 5m | long_short | -99.0% | -95.6% | 99.0% | -8.15 | -7.96 | -8.62 | -76.6% | 4,479 | 30.9% | 0.63 | -43.7% |
| `alpha_6193_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_absor` | ETHUSDT | 30m | long_only | -34.9% | -13.3% | 40.8% | -0.72 | -0.87 | -0.34 | -6.2% | 307 | 55.4% | 0.82 | -39.8% |
| `alpha_6194_ethusdt_1h_comp_hurst_vari_liquidity_dip_in_so` | ETHUSDT | 1h | short_only | -72.8% | -27.8% | 76.0% | -0.93 | -1.23 | -0.08 | -6.4% | 563 | 53.8% | 0.78 | +14.4% |
| `alpha_6195_ethusdt_1d_gp_ema20_max2_mul_fundz_42_0_3_ls` | ETHUSDT | 1d | long_short | -69.2% | -17.8% | 84.2% | 0.06 | 0.11 | -0.08 | -37.4% | 37 | 37.8% | 1.09 | +106.4% |
| `alpha_6196_ethusdt_15m_kalman_efficiency_trend_18_8_0_55_3_30_so` | ETHUSDT | 15m | short_only | +69.3% | +23.9% | 33.3% | 0.74 | 0.80 | 0.57 | +10.1% | 579 | 33.2% | 1.16 | -60.4% |
| `alpha_6197_ethusdt_4h_vwap_volume_dislocation_20_2_3_1_7_absorpt` | ETHUSDT | 4h | short_only | -3.3% | -0.7% | 14.8% | -0.06 | -0.07 | -0.02 | -0.1% | 24 | 58.3% | 0.93 | -65.9% |
| `alpha_6198_ethusdt_30m_hurst_variance_regime_3_96_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -73.1% | -35.4% | 77.1% | -1.94 | -2.26 | -1.27 | -24.6% | 1,297 | 34.2% | 0.74 | -39.8% |
| `alpha_6199_ethusdt_30m_asymmetric_semivariance_60_0_32_momentum` | ETHUSDT | 30m | short_only | -20.0% | -7.1% | 42.5% | -0.01 | 0.22 | -0.59 | -22.0% | 313 | 39.0% | 1.00 | -39.8% |
| `alpha_6200_ethusdt_5m_gp_ema20_min2_ema8_ret_32_r_0_5_lo` | ETHUSDT | 5m | long_only | -46.1% | -34.2% | 51.8% | -1.38 | -1.46 | -1.24 | -17.5% | 676 | 29.7% | 0.80 | -43.7% |
| `alpha_6201_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 1h | long_short | +11.5% | +2.8% | 41.1% | 0.24 | 0.74 | -1.00 | -35.3% | 563 | 45.3% | 1.06 | +14.4% |
| `alpha_6202_nasdaq_4h_gp_ema20_add_min2_ret_32_wi_0_45_so` | NASDAQ | 4h | short_only | -0.8% | -1.2% | 6.4% | -0.07 | -0.19 | 0.03 | -0.1% | 6 | 66.7% | 0.89 | +9.2% |
| `alpha_6203_nasdaq_1d_gp_sub_ema20_ret_8_min2_add_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_6204_nasdaq_30m_asymmetric_semivariance_60_0_32_momentum_s` | NASDAQ | 30m | short_only | -19.3% | -26.5% | 21.6% | -1.97 | -3.30 | -0.09 | -0.8% | 79 | 30.4% | 0.56 | +9.0% |
| `alpha_6205_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | short_only | -2.4% | -3.5% | 8.3% | -0.51 | -2.80 | 2.69 | +4.9% | 46 | 45.6% | 0.84 | +9.0% |
| `alpha_6206_nasdaq_4h_comp_hurst_vari_ibs_revers_dip_in_ls` | NASDAQ | 4h | long_short | -1.9% | -2.7% | 13.6% | -0.11 | -1.66 | 2.72 | +9.8% | 144 | 54.9% | 0.97 | +9.2% |
| `alpha_6207_nasdaq_30m_liquidity_sweep_reversal_40_0_38_6_lo` | NASDAQ | 30m | long_only | -8.5% | -12.0% | 13.6% | -1.17 | -0.47 | -2.20 | -6.7% | 162 | 43.2% | 0.79 | +9.0% |
| `alpha_6208_nasdaq_15m_kalman_efficiency_trend_18_5_0_25_3_30_so` | NASDAQ | 15m | short_only | -21.8% | -29.6% | 26.5% | -2.03 | -4.56 | 0.81 | +3.5% | 226 | 23.0% | 0.69 | +9.2% |
| `alpha_6209_nasdaq_1h_hurst_variance_regime_4_72_0_16_1_8_ls` | NASDAQ | 1h | long_short | -48.7% | -61.5% | 49.2% | -6.08 | -5.49 | -7.34 | -24.4% | 510 | 33.7% | 0.49 | +9.0% |
| `alpha_6210_nasdaq_5m_gp_ema20_min2_max2_volr_12_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_6211_nasdaq_30m_kalman_efficiency_trend_28_8_0_4_3_30_so` | NASDAQ | 30m | short_only | -7.1% | -10.0% | 11.2% | -0.61 | -0.95 | -0.07 | -0.7% | 75 | 36.0% | 0.79 | +9.0% |
| `alpha_6212_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 4h | long_short | -4.6% | -6.5% | 7.3% | -1.00 | -0.93 | -1.22 | -2.5% | 13 | 53.9% | 0.41 | +9.2% |
| `alpha_6213_nasdaq_5m_comp_asymmetric_donchian_b_filter_ls` | NASDAQ | 5m | long_short | -83.2% | -92.2% | 83.6% | -13.14 | -15.64 | -9.47 | -38.0% | 1,635 | 20.6% | 0.40 | +9.1% |
| `alpha_6214_nasdaq_4h_hurst_variance_regime_3_72_0_2_2_0_so` | NASDAQ | 4h | short_only | -15.1% | -20.9% | 15.3% | -3.96 | -5.41 | -1.92 | -3.0% | 52 | 15.4% | 0.22 | +9.2% |
| `alpha_6215_nasdaq_15m_gp_ema20_min2_max2_ret_8_vo_0_35_so` | NASDAQ | 15m | short_only | -1.4% | -1.9% | 1.5% | -2.88 | -3.51 | -2.02 | -0.4% | 11 | 18.2% | 0.15 | +9.2% |
| `alpha_6216_nasdaq_1h_comp_hurst_vari_vwap_volum_filter_so` | NASDAQ | 1h | short_only | -5.7% | -8.1% | 8.9% | -1.48 | -0.52 | -3.22 | -4.4% | 47 | 34.0% | 0.60 | +9.0% |
| `alpha_6217_nasdaq_30m_liquidity_sweep_reversal_40_0_38_10_lo` | NASDAQ | 30m | long_only | -11.5% | -16.0% | 19.1% | -1.41 | -0.58 | -2.73 | -8.7% | 129 | 42.6% | 0.73 | +9.0% |
| `alpha_6218_nasdaq_4h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | NASDAQ | 4h | long_only | +3.1% | +4.5% | 8.7% | 0.45 | 2.05 | -2.92 | -7.1% | 14 | 35.7% | 1.30 | +9.2% |
| `alpha_6219_nasdaq_1h_gp_ema20_min2_add_ret_32_vo_0_3_ls` | NASDAQ | 1h | long_short | -14.2% | -19.7% | 15.2% | -1.48 | -2.05 | -0.80 | -3.5% | 74 | 37.8% | 0.63 | +9.0% |
| `alpha_6220_nasdaq_30m_asymmetric_semivariance_60_0_32_momentum_l` | NASDAQ | 30m | long_short | -29.4% | -39.2% | 32.1% | -2.74 | -2.40 | -3.40 | -14.4% | 173 | 30.6% | 0.57 | +9.0% |
| `alpha_6221_nasdaq_15m_comp_hurst_vari_impulse_ef_agree_lo` | NASDAQ | 15m | long_only | -24.5% | -33.1% | 26.5% | -6.05 | -7.20 | -2.90 | -3.2% | 307 | 19.5% | 0.35 | +9.2% |
| `alpha_6222_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_absorpt` | NASDAQ | 30m | long_short | -6.1% | -8.6% | 9.2% | -1.32 | 1.61 | -3.83 | -8.4% | 31 | 58.1% | 0.53 | +9.0% |
| `alpha_6223_nasdaq_30m_hurst_variance_regime_4_36_0_16_1_8_lo` | NASDAQ | 30m | long_only | -48.3% | -61.1% | 48.6% | -7.52 | -7.49 | -8.05 | -24.0% | 616 | 30.8% | 0.42 | +9.0% |
| `alpha_6224_nasdaq_1d_gp_ema20_min2_mul_fundz_9_r_0_35_so` | NASDAQ | 1d | short_only | +8.4% | +12.2% | 9.2% | 0.69 | -0.84 | 2.39 | +14.7% | 2 | 50.0% | 5.69 | +9.4% |
| `alpha_6225_nasdaq_1h_kalman_efficiency_trend_18_3_0_55_3_30_lo` | NASDAQ | 1h | long_only | -0.4% | -0.5% | 10.4% | -0.01 | 0.84 | -2.44 | -4.0% | 42 | 30.9% | 1.00 | +9.0% |
| `alpha_6226_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | short_only | -0.4% | -0.6% | 9.1% | -0.04 | -2.34 | 3.17 | +6.5% | 46 | 47.8% | 0.99 | +9.0% |
| `alpha_6227_nasdaq_5m_comp_asymmetric_vwap_volum_dip_in_ls` | NASDAQ | 5m | long_short | -16.6% | -22.9% | 19.0% | -4.33 | -7.44 | 0.41 | +0.6% | 242 | 26.0% | 0.52 | +9.1% |
| `alpha_6228_nasdaq_4h_hurst_variance_regime_3_96_0_12_1_6_so` | NASDAQ | 4h | short_only | -15.0% | -20.7% | 19.3% | -2.23 | -3.87 | 0.98 | +2.2% | 79 | 32.9% | 0.55 | +9.2% |
| `alpha_6229_nasdaq_15m_kalman_efficiency_trend_12_8_0_55_3_30_ls` | NASDAQ | 15m | long_short | -49.5% | -62.4% | 51.3% | -4.10 | -4.99 | -2.59 | -14.5% | 511 | 25.6% | 0.60 | +9.2% |
| `alpha_6230_nasdaq_30m_gp_ema20_min2_sub_volr_12_4_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.0% |
| `alpha_6231_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 4h | long_short | -7.2% | -10.2% | 9.5% | -1.38 | -1.31 | -1.62 | -3.7% | 12 | 41.7% | 0.39 | +9.2% |
| `alpha_6232_nasdaq_30m_comp_hurst_vari_vwap_volum_filter_so` | NASDAQ | 30m | short_only | -11.7% | -16.4% | 12.1% | -3.39 | -3.91 | -2.47 | -3.1% | 83 | 22.9% | 0.37 | +9.0% |
| `alpha_6233_nasdaq_1h_hurst_variance_regime_4_72_0_2_2_0_ls` | NASDAQ | 1h | long_short | -46.6% | -59.3% | 47.0% | -6.79 | -6.57 | -7.32 | -20.5% | 403 | 29.5% | 0.40 | +9.0% |
| `alpha_6234_nasdaq_5m_gp_ema20_min2_sub_volr_12_4_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_6235_nasdaq_30m_asymmetric_semivariance_60_0_42_momentum_s` | NASDAQ | 30m | short_only | -15.0% | -20.7% | 15.3% | -1.82 | -2.48 | -1.04 | -3.9% | 61 | 27.9% | 0.51 | +9.0% |
| `alpha_6236_nasdaq_30m_liquidity_sweep_reversal_40_0_38_16_lo` | NASDAQ | 30m | long_only | -12.9% | -17.9% | 21.3% | -1.41 | -0.90 | -2.29 | -8.0% | 115 | 47.0% | 0.72 | +9.0% |
| `alpha_6237_nasdaq_4h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | NASDAQ | 4h | long_only | -7.4% | -10.4% | 18.8% | -0.69 | 0.85 | -3.55 | -12.0% | 20 | 40.0% | 0.73 | +9.2% |
| `alpha_6238_nasdaq_15m_comp_heiken_ma_vwap_volum_dip_in_ls` | NASDAQ | 15m | long_short | -5.1% | -7.3% | 5.2% | -2.97 | -1.67 | -6.88 | -3.0% | 64 | 18.8% | 0.36 | +9.2% |
| `alpha_6239_nasdaq_1d_gp_ema20_min2_sub_ret_8_vol_0_35_so` | NASDAQ | 1d | short_only | +7.9% | +11.5% | 6.6% | 0.85 | 0.00 | 1.54 | +7.9% | 1 | 100.0% | 999.00 | +9.4% |
| `alpha_6240_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 1h | short_only | -9.4% | -13.2% | 14.6% | -1.25 | -2.97 | 1.60 | +4.4% | 111 | 38.7% | 0.76 | +9.0% |
| `alpha_6241_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_ls` | NASDAQ | 4h | long_short | +8.5% | +12.3% | 7.2% | 0.80 | 0.54 | 1.20 | +5.4% | 167 | 55.1% | 1.19 | +9.2% |
| `alpha_6242_nasdaq_1h_kalman_efficiency_trend_18_5_0_25_3_30_lo` | NASDAQ | 1h | long_only | -4.7% | -6.6% | 13.4% | -0.45 | 0.80 | -2.77 | -8.8% | 68 | 33.8% | 0.87 | +9.0% |
| `alpha_6243_nasdaq_15m_gp_ema20_min2_ema8_ret_16_s_0_35_so` | NASDAQ | 15m | short_only | -26.3% | -35.5% | 26.4% | -2.26 | -3.15 | -1.10 | -6.1% | 176 | 23.9% | 0.60 | +9.2% |
| `alpha_6244_nasdaq_30m_hurst_variance_regime_4_36_0_2_2_0_lo` | NASDAQ | 30m | long_only | -44.9% | -57.4% | 45.4% | -7.30 | -8.09 | -6.65 | -19.5% | 515 | 28.7% | 0.38 | +9.0% |
| `alpha_6245_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_absorpti` | NASDAQ | 4h | long_short | -1.0% | -1.4% | 2.9% | -0.65 | -0.81 | -0.40 | -0.2% | 5 | 20.0% | 0.50 | +9.2% |
| `alpha_6246_nasdaq_15m_kalman_efficiency_trend_18_5_0_4_3_30_so` | NASDAQ | 15m | short_only | -27.3% | -36.7% | 29.0% | -2.88 | -4.99 | -0.16 | -1.1% | 197 | 23.9% | 0.59 | +9.2% |
| `alpha_6247_nasdaq_30m_asymmetric_semivariance_60_0_42_momentum_l` | NASDAQ | 30m | long_short | -20.7% | -28.3% | 22.2% | -2.14 | -1.62 | -3.06 | -11.7% | 130 | 31.5% | 0.57 | +9.0% |
| `alpha_6248_nasdaq_5m_comp_asymmetric_donchian_b_filter_lo` | NASDAQ | 5m | long_only | -58.0% | -71.2% | 59.3% | -8.96 | -9.79 | -7.52 | -22.3% | 861 | 20.9% | 0.41 | +9.1% |
| `alpha_6249_nasdaq_1h_hurst_variance_regime_4_96_0_12_1_6_ls` | NASDAQ | 1h | long_short | -44.9% | -57.4% | 46.6% | -4.46 | -3.98 | -5.45 | -23.7% | 590 | 36.8% | 0.60 | +9.0% |
| `alpha_6250_nasdaq_30m_liquidity_sweep_reversal_60_0_28_6_lo` | NASDAQ | 30m | long_only | -10.2% | -14.3% | 14.4% | -1.56 | -0.84 | -2.64 | -7.3% | 146 | 46.6% | 0.73 | +9.0% |
| `alpha_6251_nasdaq_4h_gp_ema20_min2_add_ret_8_wic_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_6252_nasdaq_1h_comp_heiken_ma_vwap_volum_filter_so` | NASDAQ | 1h | short_only | -16.2% | -22.4% | 20.0% | -2.00 | -3.95 | 1.10 | +3.3% | 118 | 34.8% | 0.64 | +9.0% |
| `alpha_6253_nasdaq_4h_hurst_variance_regime_3_96_0_16_1_8_so` | NASDAQ | 4h | short_only | -12.7% | -17.6% | 13.7% | -2.14 | -3.29 | -0.71 | -1.9% | 55 | 29.1% | 0.48 | +9.2% |
| `alpha_6254_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_absorp` | NASDAQ | 30m | long_short | -22.6% | -30.7% | 25.0% | -3.25 | -3.26 | -3.29 | -8.8% | 292 | 43.8% | 0.61 | +9.0% |
| `alpha_6255_nasdaq_5m_gp_ema20_min2_sub_ret_32_wi_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_6256_nasdaq_30m_kalman_efficiency_trend_28_8_0_55_3_30_so` | NASDAQ | 30m | short_only | -3.0% | -4.2% | 7.7% | -0.23 | -0.71 | 0.62 | +2.0% | 63 | 38.1% | 0.89 | +9.0% |
| `alpha_6257_xauusd_1d_kalman_efficiency_trend_40_3_0_4_3_30_lo` | XAUUSD | 1d | long_only | +32.7% | +4.8% | 19.3% | 0.46 | 0.16 | 0.87 | +27.4% | 12 | 50.0% | 3.17 | +94.2% |
| `alpha_6258_xauusd_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | XAUUSD | 4h | long_only | +4.0% | +0.8% | 8.3% | 0.22 | -0.42 | 1.18 | +9.4% | 78 | 55.1% | 1.16 | +103.7% |
| `alpha_6259_xauusd_1h_gp_ema20_min2_add_ret_32_vo_0_3_ls` | XAUUSD | 1h | long_short | -19.1% | -5.2% | 25.7% | -0.44 | -1.00 | -0.03 | -2.3% | 248 | 40.7% | 0.83 | +104.4% |
| `alpha_6260_xauusd_1d_comp_rsi_regime_ibs_revers_dip_in_lo` | XAUUSD | 1d | long_only | +19.8% | +3.1% | 15.8% | 0.44 | 0.59 | 0.20 | +2.7% | 96 | 67.7% | 1.33 | +94.2% |
| `alpha_6261_xauusd_4h_kalman_efficiency_trend_40_3_0_4_3_30_so` | XAUUSD | 4h | short_only | -28.2% | -6.4% | 32.6% | -0.65 | -0.37 | -1.05 | -22.8% | 39 | 30.8% | 0.47 | +103.7% |
| `alpha_6262_xauusd_1h_liquidity_sweep_reversal_16_0_38_6_lo` | XAUUSD | 1h | long_only | -31.5% | -9.0% | 35.5% | -1.07 | -1.14 | -1.13 | -16.3% | 749 | 46.6% | 0.76 | +104.4% |
| `alpha_6263_xauusd_4h_asymmetric_semivariance_24_0_32_contrarian` | XAUUSD | 4h | long_short | -25.7% | -5.8% | 41.2% | -0.27 | -0.07 | -0.56 | -21.0% | 377 | 58.4% | 0.90 | +103.7% |
| `alpha_6264_xauusd_30m_gp_ema20_min2_gt05_ret_32_s_0_5_lo` | XAUUSD | 30m | long_only | -0.2% | -0.1% | 0.3% | -0.46 | -0.69 | 0.57 | +0.0% | 2 | 50.0% | 0.17 | +82.4% |
| `alpha_6265_xauusd_1d_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | XAUUSD | 1d | short_only | -3.9% | -0.7% | 7.5% | -0.11 | -0.10 | -0.14 | -2.4% | 11 | 36.4% | 0.63 | +94.2% |
| `alpha_6266_xauusd_1d_hurst_variance_regime_6_48_0_16_1_8_ls` | XAUUSD | 1d | long_short | -27.8% | -5.3% | 30.4% | -0.38 | -0.61 | -0.06 | -3.9% | 135 | 46.7% | 0.75 | +94.2% |
| `alpha_6267_xauusd_4h_comp_kalman_eff_ibs_revers_dip_in_ls` | XAUUSD | 4h | long_short | -21.7% | -4.8% | 23.2% | -0.38 | -0.27 | -0.58 | -12.7% | 747 | 58.9% | 0.90 | +103.7% |
| `alpha_6268_xauusd_1h_kalman_efficiency_trend_18_8_0_4_3_30_so` | XAUUSD | 1h | short_only | -18.5% | -5.0% | 30.1% | -0.35 | -0.98 | 0.14 | +1.1% | 240 | 32.1% | 0.84 | +104.4% |
| `alpha_6269_xauusd_5m_gp_ema20_min2_ema20_wick_4_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.6% |
| `alpha_6270_xauusd_1d_asymmetric_semivariance_24_0_42_contrarian` | XAUUSD | 1d | short_only | -48.8% | -10.6% | 59.8% | -0.62 | -0.64 | -0.69 | -28.8% | 29 | 44.8% | 0.31 | +94.2% |
| `alpha_6271_xauusd_15m_gp_ema20_min2_ltm05_wick_12_0_3_ls` | XAUUSD | 15m | long_short | -23.5% | -10.3% | 35.5% | -0.90 | -1.81 | 0.59 | +5.5% | 538 | 38.7% | 0.83 | +59.0% |
| `alpha_6272_xauusd_4h_liquidity_sweep_reversal_60_0_28_6_lo` | XAUUSD | 4h | long_only | -4.4% | -0.9% | 12.4% | -0.17 | -0.50 | 0.42 | +3.2% | 107 | 50.5% | 0.89 | +103.7% |
| `alpha_6273_xauusd_1h_comp_rsi_regime_vwap_volum_dip_in_ls` | XAUUSD | 1h | long_short | -1.7% | -0.4% | 4.5% | -0.37 | -1.23 | 0.55 | +1.1% | 9 | 22.2% | 0.56 | +104.4% |
| `alpha_6274_xauusd_4h_hurst_variance_regime_4_96_0_2_2_0_lo` | XAUUSD | 4h | long_only | -2.9% | -0.6% | 12.2% | -0.07 | -0.41 | 0.39 | +4.3% | 228 | 39.9% | 0.96 | +103.7% |
| `alpha_6275_xauusd_1d_liquidity_sweep_reversal_60_0_38_6_so` | XAUUSD | 1d | short_only | -25.1% | -4.7% | 40.3% | -0.48 | -0.61 | -0.42 | -11.6% | 36 | 41.7% | 0.38 | +94.2% |
| `alpha_6276_xauusd_1d_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 1d | short_only | +6.3% | +1.0% | 10.8% | 0.21 | -0.04 | 0.50 | +7.3% | 32 | 46.9% | 1.34 | +94.2% |
| `alpha_6277_xauusd_4h_gp_ema20_min2_max2_ret_8_vo_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +103.7% |
| `alpha_6278_xauusd_1h_kalman_efficiency_trend_12_8_0_4_3_30_ls` | XAUUSD | 1h | long_short | -16.4% | -4.4% | 37.3% | -0.12 | -0.61 | 0.49 | +12.8% | 630 | 33.6% | 0.96 | +104.4% |
| `alpha_6279_xauusd_1d_asymmetric_semivariance_36_0_22_contrarian` | XAUUSD | 1d | short_only | -60.8% | -14.4% | 68.1% | -0.76 | -0.89 | -0.72 | -34.4% | 24 | 41.7% | 0.19 | +94.2% |
| `alpha_6280_xauusd_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 4h | long_short | +17.6% | +3.3% | 13.3% | 0.41 | -0.05 | 1.03 | +20.0% | 275 | 53.8% | 1.18 | +103.7% |
| `alpha_6281_xauusd_30m_gp_ema20_min2_ret_32_zs24_w_0_5_lo` | XAUUSD | 30m | long_only | +4.7% | +1.6% | 1.0% | 0.95 | 0.82 | 1.34 | +3.3% | 21 | 52.4% | 3.29 | +82.4% |
| `alpha_6282_xauusd_1h_liquidity_sweep_reversal_16_0_38_10_so` | XAUUSD | 1h | short_only | -43.2% | -13.2% | 47.2% | -1.28 | -1.64 | -0.89 | -15.4% | 726 | 45.0% | 0.74 | +104.4% |
| `alpha_6283_xauusd_1d_hurst_variance_regime_6_48_0_2_2_0_ls` | XAUUSD | 1d | long_short | -30.8% | -6.0% | 33.7% | -0.47 | -0.59 | -0.33 | -10.7% | 109 | 49.5% | 0.68 | +94.2% |
| `alpha_6284_xauusd_1h_comp_rsi_regime_vwap_volum_filter_lo` | XAUUSD | 1h | long_only | -33.3% | -9.6% | 35.5% | -1.07 | -1.67 | -0.16 | -2.9% | 847 | 35.9% | 0.81 | +104.4% |
| `alpha_6285_xauusd_15m_gp_ema20_min2_neg_ret_32_su_0_3_ls` | XAUUSD | 15m | long_short | -63.4% | -33.5% | 67.5% | -2.08 | -2.91 | -0.30 | -5.7% | 965 | 45.2% | 0.69 | +59.0% |
| `alpha_6286_xauusd_4h_kalman_efficiency_trend_40_3_0_55_3_30_so` | XAUUSD | 4h | short_only | -2.7% | -0.6% | 14.7% | -0.05 | 0.09 | -0.19 | -3.7% | 24 | 29.2% | 0.92 | +103.7% |
| `alpha_6287_xauusd_4h_asymmetric_semivariance_36_0_22_contrarian` | XAUUSD | 4h | long_only | +1.0% | +0.2% | 28.3% | 0.08 | 0.78 | -0.88 | -23.7% | 117 | 57.3% | 1.06 | +103.7% |
| `alpha_6288_xauusd_1d_comp_rsi_regime_vwap_volum_dip_in_so` | XAUUSD | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +94.2% |
| `alpha_6289_xauusd_5m_gp_ema20_min2_max2_ret_32_w_0_5_lo` | XAUUSD | 5m | long_only | +0.1% | +0.1% | 0.1% | 0.82 | 0.98 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +9.6% |
| `alpha_6290_xauusd_1d_kalman_efficiency_trend_18_5_0_25_3_30_so` | XAUUSD | 1d | short_only | -0.0% | -0.0% | 24.7% | 0.04 | -0.46 | 0.69 | +14.9% | 18 | 44.4% | 1.07 | +94.2% |
| `alpha_6291_xauusd_4h_hurst_variance_regime_4_36_0_2_2_0_ls` | XAUUSD | 4h | long_short | -56.4% | -15.3% | 60.5% | -1.46 | -1.55 | -1.43 | -28.0% | 861 | 38.1% | 0.70 | +103.7% |
| `alpha_6292_xauusd_1h_liquidity_sweep_reversal_16_0_38_10_lo` | XAUUSD | 1h | long_only | -33.4% | -9.7% | 40.1% | -0.90 | -0.81 | -1.17 | -21.9% | 656 | 50.0% | 0.79 | +104.4% |
| `alpha_6293_xauusd_4h_comp_hurst_vari_vwap_volum_dip_in_ls` | XAUUSD | 4h | long_short | -37.1% | -8.9% | 41.2% | -0.84 | -1.08 | -0.52 | -11.1% | 190 | 45.3% | 0.64 | +103.7% |
| `alpha_6294_xauusd_1d_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 1d | short_only | +8.9% | +1.4% | 11.3% | 0.25 | -0.17 | 0.77 | +13.0% | 25 | 48.0% | 1.40 | +94.2% |
| `alpha_6295_xauusd_30m_gp_ema20_min2_diff4_wick_1_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +82.4% |
| `alpha_6296_xauusd_4h_liquidity_sweep_reversal_24_0_38_6_ls` | XAUUSD | 4h | long_short | -35.1% | -8.3% | 41.5% | -0.82 | -0.68 | -1.12 | -17.4% | 407 | 46.4% | 0.76 | +103.7% |
| `alpha_6297_xauusd_1h_kalman_efficiency_trend_18_8_0_55_3_30_so` | XAUUSD | 1h | short_only | -20.6% | -5.6% | 27.2% | -0.47 | -1.01 | 0.02 | -1.4% | 200 | 31.0% | 0.79 | +104.4% |
| `alpha_6298_xauusd_1d_hurst_variance_regime_6_72_0_12_1_6_ls` | XAUUSD | 1d | long_short | -33.7% | -6.6% | 35.1% | -0.51 | -0.72 | -0.25 | -9.3% | 123 | 43.1% | 0.67 | +94.2% |
| `alpha_6299_xauusd_5m_gp_ema20_min2_max2_ret_32_w_0_5_lo` | XAUUSD | 5m | long_only | -19.1% | -13.4% | 25.9% | -0.95 | -0.75 | -1.54 | -8.2% | 1,071 | 30.0% | 0.88 | +9.6% |
| `alpha_6300_xauusd_1d_asymmetric_semivariance_36_0_32_contrarian` | XAUUSD | 1d | short_only | -52.8% | -11.8% | 59.0% | -0.67 | -1.07 | -0.31 | -17.3% | 22 | 36.4% | 0.25 | +94.2% |
| `alpha_6301_xauusd_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 4h | long_short | +18.1% | +3.4% | 15.7% | 0.36 | 0.18 | 0.64 | +13.3% | 251 | 50.6% | 1.16 | +103.7% |
| `alpha_6302_ethusdt_4h_gp_ema20_min2_ema8_ret_16_s_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -64.0% |
| `alpha_6303_ethusdt_30m_kalman_efficiency_trend_28_8_0_55_3_30_so` | ETHUSDT | 30m | short_only | -50.4% | -20.8% | 57.9% | -0.47 | -0.75 | 0.18 | -0.0% | 291 | 30.9% | 0.87 | -36.4% |
| `alpha_6304_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 1h | long_short | +86.1% | +16.8% | 27.8% | 0.92 | 1.54 | -0.37 | -10.6% | 396 | 46.2% | 1.30 | +20.9% |
| `alpha_6305_ethusdt_1d_gp_ema20_min2_min2_volr_6_2_0_35_so` | ETHUSDT | 1d | short_only | -100.0% | -100.0% | 100.0% | 0.37 | 0.44 | 0.00 | +0.0% | 10 | 40.0% | 0.36 | +118.1% |
| `alpha_6306_ethusdt_5m_comp_asymmetric_donchian_b_filter_lo` | ETHUSDT | 5m | long_only | -80.4% | -66.7% | 83.3% | -3.04 | -3.07 | -2.96 | -37.5% | 1,620 | 28.0% | 0.74 | -40.6% |
| `alpha_6307_ethusdt_15m_kalman_efficiency_trend_28_3_0_25_3_30_so` | ETHUSDT | 15m | short_only | +67.4% | +23.3% | 36.8% | 0.75 | 0.78 | 0.68 | +12.9% | 499 | 33.9% | 1.18 | -58.2% |
| `alpha_6308_ethusdt_30m_asymmetric_semivariance_60_0_42_momentum` | ETHUSDT | 30m | long_only | -20.7% | -7.4% | 50.1% | -0.05 | 0.12 | -0.45 | -17.3% | 232 | 38.4% | 0.99 | -36.4% |
| `alpha_6309_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_thrus` | ETHUSDT | 30m | long_short | -63.0% | -28.1% | 73.4% | -0.46 | -0.28 | -0.96 | -35.7% | 2,434 | 36.0% | 0.95 | -36.4% |
| `alpha_6310_ethusdt_15m_liquidity_sweep_reversal_16_0_28_6_so` | ETHUSDT | 15m | short_only | -93.9% | -67.9% | 94.5% | -3.36 | -3.67 | -2.50 | -37.1% | 2,330 | 46.7% | 0.69 | -58.2% |
| `alpha_6311_ethusdt_1h_hurst_variance_regime_8_48_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -82.2% | -35.1% | 83.8% | -1.22 | -0.85 | -2.00 | -58.0% | 1,071 | 43.4% | 0.78 | +20.9% |
| `alpha_6312_ethusdt_5m_gp_ema20_min2_ema20_volr_6_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -40.6% |
| `alpha_6313_ethusdt_1h_comp_hurst_vari_ibs_revers_dip_in_so` | ETHUSDT | 1h | short_only | -90.9% | -45.1% | 91.0% | -2.21 | -2.10 | -2.52 | -53.0% | 1,391 | 48.7% | 0.67 | +20.9% |
| `alpha_6314_ethusdt_4h_vwap_volume_dislocation_20_2_3_1_7_absorpt` | ETHUSDT | 4h | short_only | -15.5% | -3.3% | 22.9% | -0.36 | -0.43 | -0.04 | -0.2% | 24 | 54.2% | 0.67 | -64.0% |
| `alpha_6315_ethusdt_30m_liquidity_sweep_reversal_60_0_28_10_ls` | ETHUSDT | 30m | long_short | -88.9% | -51.8% | 89.5% | -1.73 | -1.96 | -1.13 | -32.8% | 1,079 | 52.2% | 0.75 | -36.4% |
| `alpha_6316_ethusdt_15m_gp_ema20_min2_ret_32_sub_fu_0_3_ls` | ETHUSDT | 15m | long_short | -42.9% | -20.3% | 69.2% | -0.21 | -0.33 | 0.10 | -3.8% | 1,219 | 38.2% | 0.97 | -58.2% |
| `alpha_6317_ethusdt_4h_hurst_variance_regime_4_48_0_12_1_6_so` | ETHUSDT | 4h | short_only | -85.3% | -31.9% | 87.9% | -1.14 | -1.03 | -1.45 | -48.4% | 639 | 41.9% | 0.73 | -64.0% |
| `alpha_6318_ethusdt_1h_kalman_efficiency_trend_18_8_0_4_3_30_lo` | ETHUSDT | 1h | long_only | -33.7% | -9.8% | 55.4% | -0.11 | 0.28 | -1.01 | -40.3% | 316 | 31.0% | 0.97 | +20.9% |
| `alpha_6319_ethusdt_15m_comp_heiken_ma_vwap_volum_dip_in_lo` | ETHUSDT | 15m | long_only | -12.7% | -5.4% | 12.7% | -0.98 | -0.51 | -3.33 | -7.5% | 195 | 33.3% | 0.70 | -58.2% |
| `alpha_6320_ethusdt_30m_asymmetric_semivariance_60_0_42_momentum` | ETHUSDT | 30m | long_short | -29.9% | -11.1% | 54.1% | 0.00 | 0.24 | -0.54 | -29.4% | 473 | 37.4% | 1.00 | -36.4% |
| `alpha_6321_ethusdt_1h_gp_ema20_min2_ret_32_sub_re_0_3_ls` | ETHUSDT | 1h | long_short | +23.4% | +5.4% | 45.3% | 0.33 | 0.25 | 0.50 | +16.2% | 354 | 41.8% | 1.11 | +20.9% |
| `alpha_6322_ethusdt_30m_comp_heiken_ma_vwap_volum_dip_in_so` | ETHUSDT | 30m | short_only | -25.3% | -9.2% | 25.3% | -2.02 | -2.09 | -1.89 | -6.5% | 115 | 30.4% | 0.29 | -36.4% |
| `alpha_6323_ethusdt_1d_gp_ema20_min2_ema8_ret_8_su_0_3_ls` | ETHUSDT | 1d | long_short | -58.6% | -13.7% | 88.8% | -0.08 | -0.67 | 1.73 | +182.4% | 20 | 55.0% | 1.12 | +118.1% |
| `alpha_6324_ethusdt_30m_hurst_variance_regime_4_36_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -98.2% | -73.6% | 98.4% | -3.37 | -3.47 | -3.16 | -68.7% | 3,190 | 40.6% | 0.70 | -36.4% |
| `alpha_6325_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_so` | ETHUSDT | 15m | short_only | -7.5% | -3.1% | 51.0% | 0.08 | 0.15 | -0.14 | -5.4% | 392 | 33.2% | 1.02 | -58.2% |
| `alpha_6326_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 1h | long_short | +81.9% | +16.1% | 34.0% | 0.72 | 1.41 | -0.72 | -24.1% | 358 | 46.4% | 1.25 | +20.9% |
| `alpha_6327_ethusdt_5m_comp_asymmetric_impulse_ef_agree_lo` | ETHUSDT | 5m | long_only | -83.6% | -70.6% | 83.8% | -4.24 | -4.04 | -4.69 | -48.6% | 1,955 | 31.5% | 0.66 | -40.6% |
| `alpha_6328_ethusdt_15m_liquidity_sweep_reversal_16_0_28_10_so` | ETHUSDT | 15m | short_only | -93.1% | -66.1% | 93.6% | -2.68 | -2.92 | -2.03 | -36.1% | 1,950 | 47.5% | 0.73 | -58.2% |
| `alpha_6329_ethusdt_4h_vwap_volume_dislocation_32_1_6_1_25_absorp` | ETHUSDT | 4h | short_only | -72.3% | -22.6% | 74.1% | -1.06 | -0.97 | -1.26 | -37.0% | 163 | 47.2% | 0.60 | -64.0% |
| `alpha_6330_ethusdt_30m_gp_ema20_min2_mul_fundz_9_r_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -36.4% |
| `alpha_6331_ethusdt_4h_hurst_variance_regime_4_48_0_16_1_8_so` | ETHUSDT | 4h | short_only | -87.4% | -34.0% | 89.4% | -1.51 | -1.34 | -1.96 | -51.6% | 521 | 40.9% | 0.64 | -64.0% |
| `alpha_6332_ethusdt_1h_kalman_efficiency_trend_18_8_0_55_3_30_lo` | ETHUSDT | 1h | long_only | -10.9% | -2.9% | 55.5% | 0.09 | 0.56 | -1.02 | -39.2% | 269 | 34.6% | 1.04 | +20.9% |
| `alpha_6333_ethusdt_30m_liquidity_sweep_reversal_60_0_28_16_ls` | ETHUSDT | 30m | long_short | -88.8% | -51.7% | 90.0% | -1.39 | -1.66 | -0.66 | -26.6% | 919 | 54.2% | 0.78 | -36.4% |
| `alpha_6334_ethusdt_5m_gp_ema20_min2_sub_ret_32_ef_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -40.6% |
| `alpha_6335_ethusdt_30m_kalman_efficiency_trend_40_8_0_4_3_30_ls` | ETHUSDT | 30m | long_short | -70.0% | -33.0% | 76.9% | -0.49 | -0.67 | -0.03 | -11.3% | 540 | 31.7% | 0.90 | -36.4% |
| `alpha_6336_ethusdt_15m_comp_rsi_regime_vwap_volum_dip_in_so` | ETHUSDT | 15m | short_only | +1.5% | +0.6% | 0.9% | 0.53 | 0.42 | 1.16 | +0.5% | 3 | 66.7% | 3.31 | -58.2% |
| `alpha_6337_ethusdt_1h_hurst_variance_regime_4_36_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -98.9% | -67.8% | 99.1% | -2.77 | -2.86 | -2.63 | -77.4% | 3,018 | 39.3% | 0.71 | +20.9% |
| `alpha_6338_ethusdt_4h_gp_ema20_min2_mul_ret_32_wi_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -64.0% |
| `alpha_6339_ethusdt_30m_asymmetric_semivariance_60_0_42_momentum` | ETHUSDT | 30m | short_only | -7.9% | -2.7% | 49.6% | 0.09 | 0.12 | 0.01 | -4.5% | 238 | 37.4% | 1.03 | -36.4% |
| `alpha_6340_ethusdt_5m_comp_asymmetric_impulse_ef_agree_ls` | ETHUSDT | 5m | long_short | -98.1% | -93.2% | 98.2% | -6.45 | -6.86 | -5.50 | -64.2% | 3,885 | 30.8% | 0.65 | -40.6% |
| `alpha_6341_ethusdt_4h_vwap_volume_dislocation_32_1_6_1_25_absorp` | ETHUSDT | 4h | short_only | -72.9% | -23.0% | 78.0% | -0.94 | -1.09 | -0.61 | -25.0% | 139 | 56.1% | 0.65 | -64.0% |
| `alpha_6342_ethusdt_15m_liquidity_sweep_reversal_16_0_28_6_lo` | ETHUSDT | 15m | long_only | -96.2% | -73.4% | 96.3% | -3.68 | -3.77 | -3.48 | -56.7% | 2,259 | 47.2% | 0.67 | -58.2% |
| `alpha_6343_ethusdt_1d_gp_ema20_min2_sub_volr_8_32_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +118.1% |
| `alpha_6344_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_thrus` | ETHUSDT | 30m | short_only | -56.8% | -24.3% | 63.1% | -0.76 | -0.60 | -1.20 | -27.4% | 1,371 | 39.2% | 0.90 | -36.4% |
| `alpha_6345_ethusdt_15m_kalman_efficiency_trend_12_8_0_4_3_30_ls` | ETHUSDT | 15m | long_short | -6.3% | -2.6% | 49.0% | 0.24 | 0.39 | -0.18 | -14.7% | 1,791 | 31.8% | 1.03 | -58.2% |
| `alpha_6346_ethusdt_1h_comp_heiken_ma_liquidity_dip_in_so` | ETHUSDT | 1h | short_only | -27.2% | -7.6% | 34.5% | -0.65 | -0.36 | -1.26 | -17.5% | 246 | 36.2% | 0.77 | +20.9% |
| `alpha_6347_ethusdt_4h_hurst_variance_regime_4_48_0_2_2_0_so` | ETHUSDT | 4h | short_only | -76.6% | -25.2% | 79.9% | -1.29 | -1.02 | -1.91 | -47.0% | 402 | 42.3% | 0.64 | -64.0% |
| `alpha_6348_ethusdt_1h_kalman_efficiency_trend_28_3_0_25_3_30_lo` | ETHUSDT | 1h | long_only | -22.8% | -6.3% | 60.3% | -0.05 | 0.37 | -1.07 | -36.3% | 228 | 30.7% | 0.98 | +20.9% |
| `alpha_6349_ethusdt_30m_hurst_variance_regime_4_36_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -96.8% | -68.2% | 97.2% | -3.28 | -3.15 | -3.59 | -66.6% | 2,716 | 38.8% | 0.70 | -36.4% |
| `alpha_6350_ethusdt_5m_gp_ema20_min2_eff_8_sub_fun_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -40.6% |
| `alpha_6351_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_thrust` | ETHUSDT | 1h | short_only | -66.8% | -24.1% | 71.4% | -0.85 | -1.32 | 0.12 | -1.0% | 908 | 36.8% | 0.85 | +20.9% |
| `alpha_6352_ethusdt_30m_asymmetric_semivariance_24_0_32_contraria` | ETHUSDT | 30m | long_short | -98.8% | -77.2% | 99.1% | -2.28 | -2.32 | -2.18 | -68.1% | 1,782 | 56.9% | 0.73 | -36.4% |
| `alpha_6353_ethusdt_15m_liquidity_sweep_reversal_16_0_28_6_ls` | ETHUSDT | 15m | long_short | -99.8% | -91.7% | 99.8% | -5.55 | -5.84 | -4.84 | -74.4% | 4,600 | 47.8% | 0.67 | -58.2% |
| `alpha_6354_ethusdt_5m_comp_asymmetric_vwap_volum_filter_lo` | ETHUSDT | 5m | long_only | -88.9% | -77.4% | 88.9% | -5.50 | -5.23 | -6.09 | -56.1% | 2,248 | 30.4% | 0.63 | -40.6% |
| `alpha_6355_ethusdt_1d_gp_ema20_min2_eff_8_max2_vo_0_3_ls` | ETHUSDT | 1d | long_short | -66.6% | -16.7% | 88.6% | -0.30 | -0.92 | 0.95 | +74.1% | 26 | 46.1% | 0.65 | +118.1% |
| `alpha_6356_ethusdt_30m_liquidity_sweep_reversal_60_0_38_10_lo` | ETHUSDT | 30m | long_only | -15.3% | -5.4% | 32.0% | -0.08 | -0.19 | 0.17 | +1.0% | 502 | 54.0% | 0.98 | -36.4% |
| `alpha_6357_ethusdt_1h_hurst_variance_regime_4_48_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -99.3% | -71.4% | 99.4% | -2.52 | -2.78 | -1.99 | -73.8% | 4,001 | 41.7% | 0.77 | +20.9% |
| `alpha_6358_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 4h | short_only | -62.0% | -17.6% | 62.5% | -1.18 | -1.04 | -1.71 | -27.3% | 84 | 38.1% | 0.44 | -64.0% |
| `alpha_6359_ethusdt_15m_kalman_efficiency_trend_28_3_0_55_3_30_so` | ETHUSDT | 15m | short_only | +26.9% | +10.1% | 33.7% | 0.47 | 0.72 | -0.31 | -7.5% | 291 | 38.5% | 1.14 | -58.2% |
| `alpha_6360_ethusdt_15m_comp_hurst_vari_impulse_ef_agree_lo` | ETHUSDT | 15m | long_only | -60.1% | -31.1% | 61.2% | -3.01 | -2.88 | -3.37 | -25.1% | 834 | 31.9% | 0.63 | -58.2% |
| `alpha_6361_ethusdt_1h_gp_ema20_min2_sub_ret_8_ret_0_3_ls` | ETHUSDT | 1h | long_short | -30.2% | -8.6% | 32.9% | -0.41 | -0.54 | -0.20 | -8.4% | 77 | 46.8% | 0.74 | +20.9% |
| `alpha_6362_ethusdt_30m_kalman_efficiency_trend_40_3_0_25_3_30_so` | ETHUSDT | 30m | short_only | -40.1% | -15.7% | 52.1% | -0.32 | -0.72 | 0.66 | +16.3% | 253 | 30.8% | 0.91 | -36.4% |
| `alpha_6363_ethusdt_4h_hurst_variance_regime_4_72_0_12_1_6_so` | ETHUSDT | 4h | short_only | -84.5% | -31.1% | 86.8% | -1.20 | -1.24 | -1.12 | -38.4% | 590 | 40.9% | 0.72 | -64.0% |
| `alpha_6364_ethusdt_30m_asymmetric_semivariance_24_0_32_contraria` | ETHUSDT | 30m | long_only | -85.9% | -47.8% | 91.8% | -1.28 | -1.04 | -1.94 | -53.3% | 848 | 54.2% | 0.77 | -36.4% |
| `alpha_6365_ethusdt_15m_gp_ema20_max2_sub_fundz_21_0_3_ls` | ETHUSDT | 15m | long_short | -47.2% | -22.8% | 76.8% | -0.27 | 0.04 | -1.32 | -34.7% | 1,179 | 41.2% | 0.96 | -58.2% |
| `alpha_6366_ethusdt_30m_comp_kalman_eff_ibs_revers_dip_in_so` | ETHUSDT | 30m | short_only | -76.9% | -38.5% | 80.0% | -1.51 | -1.75 | -1.01 | -28.6% | 1,987 | 52.1% | 0.83 | -36.4% |
| `alpha_6367_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 1h | long_only | -36.6% | -10.8% | 45.2% | -0.52 | -0.86 | 0.26 | +3.7% | 224 | 57.6% | 0.81 | +20.9% |
| `alpha_6368_ethusdt_4h_gp_ema20_min2_fundz_9_tanh_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -64.0% |
| `alpha_6369_ethusdt_15m_liquidity_sweep_reversal_16_0_28_10_ls` | ETHUSDT | 15m | long_short | -99.7% | -90.7% | 99.7% | -4.46 | -4.79 | -3.63 | -70.3% | 3,907 | 50.4% | 0.71 | -58.2% |
| `alpha_6370_ethusdt_1h_comp_heiken_ma_ibs_revers_dip_in_so` | ETHUSDT | 1h | short_only | -88.6% | -41.9% | 89.6% | -1.72 | -2.06 | -1.01 | -36.0% | 2,005 | 48.0% | 0.79 | +20.9% |
| `alpha_6371_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_absor` | ETHUSDT | 30m | long_short | -61.5% | -27.2% | 65.1% | -1.20 | -0.94 | -1.88 | -33.2% | 625 | 53.8% | 0.79 | -36.4% |
| `alpha_6372_ethusdt_1h_kalman_efficiency_trend_28_3_0_4_3_30_lo` | ETHUSDT | 1h | long_only | +5.3% | +1.3% | 48.5% | 0.19 | 0.47 | -0.50 | -19.5% | 172 | 34.3% | 1.09 | +20.9% |
| `alpha_6373_ethusdt_5m_comp_rsi_regime_vwap_volum_dip_in_ls` | ETHUSDT | 5m | long_short | -5.3% | -3.6% | 5.3% | -2.76 | -3.12 | -1.74 | -0.8% | 17 | 11.8% | 0.04 | -40.6% |
| `alpha_6374_ethusdt_4h_hurst_variance_regime_4_72_0_16_1_8_so` | ETHUSDT | 4h | short_only | -71.4% | -22.2% | 76.5% | -0.85 | -0.67 | -1.37 | -38.9% | 434 | 40.5% | 0.76 | -64.0% |
| `alpha_6375_ethusdt_1d_gp_ema20_min2_ema20_wick_4_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +118.1% |
| `alpha_6376_ethusdt_30m_liquidity_sweep_reversal_60_0_38_16_lo` | ETHUSDT | 30m | long_only | -23.6% | -8.5% | 50.8% | -0.15 | -0.27 | 0.13 | -0.5% | 439 | 56.3% | 0.97 | -36.4% |
| `alpha_6377_ethusdt_1h_hurst_variance_regime_8_72_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -92.9% | -48.4% | 93.6% | -1.70 | -1.10 | -2.97 | -76.5% | 1,307 | 41.2% | 0.72 | +20.9% |
| `alpha_6378_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 4h | short_only | -67.2% | -20.0% | 69.9% | -1.14 | -1.13 | -1.17 | -26.8% | 78 | 48.7% | 0.50 | -64.0% |
| `alpha_6379_ethusdt_5m_gp_ema20_min2_min2_vsurge_3_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -40.6% |
| `alpha_6380_ethusdt_30m_asymmetric_semivariance_24_0_42_contraria` | ETHUSDT | 30m | long_short | -98.2% | -73.8% | 98.7% | -2.19 | -2.23 | -2.12 | -63.7% | 1,526 | 56.2% | 0.72 | -36.4% |
| `alpha_6381_ethusdt_15m_kalman_efficiency_trend_28_5_0_25_3_30_so` | ETHUSDT | 15m | short_only | +110.1% | +35.2% | 35.1% | 0.95 | 1.09 | 0.56 | +10.3% | 558 | 32.4% | 1.22 | -58.2% |
| `alpha_6382_nasdaq_1d_gp_ema20_min2_sub_ret_8_ret_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +12.8% |
| `alpha_6383_nasdaq_4h_comp_heiken_ma_vwap_volum_filter_so` | NASDAQ | 4h | short_only | +5.8% | +8.4% | 7.7% | 0.69 | 1.40 | -0.36 | -1.5% | 33 | 51.5% | 1.42 | +12.6% |
| `alpha_6384_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 1h | short_only | -10.5% | -14.7% | 15.3% | -1.21 | -2.77 | 1.19 | +3.8% | 98 | 40.8% | 0.75 | +12.4% |
| `alpha_6385_nasdaq_15m_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 15m | short_only | -51.9% | -64.8% | 52.3% | -8.74 | -10.09 | -6.04 | -15.1% | 647 | 27.4% | 0.35 | +12.6% |
| `alpha_6386_nasdaq_30m_asymmetric_semivariance_36_0_42_momentum_l` | NASDAQ | 30m | long_only | -1.0% | -1.5% | 9.1% | -0.08 | 0.13 | -0.59 | -1.5% | 134 | 35.8% | 0.98 | +12.4% |
| `alpha_6387_nasdaq_4h_gp_ema20_min2_ema20_wick_4_0_45_so` | NASDAQ | 4h | short_only | +11.1% | +16.2% | 3.9% | 1.49 | 1.43 | 1.71 | +5.2% | 4 | 100.0% | 999.00 | +12.6% |
| `alpha_6388_nasdaq_30m_kalman_efficiency_trend_40_8_0_25_3_30_ls` | NASDAQ | 30m | long_short | -14.7% | -20.2% | 21.8% | -1.03 | -0.68 | -1.71 | -8.4% | 157 | 31.9% | 0.80 | +12.4% |
| `alpha_6389_nasdaq_1h_hurst_variance_regime_4_96_0_16_1_8_ls` | NASDAQ | 1h | long_short | -42.8% | -55.0% | 43.4% | -4.70 | -3.51 | -6.90 | -26.8% | 462 | 34.9% | 0.54 | +12.4% |
| `alpha_6390_nasdaq_5m_gp_ema20_min2_ret_32_sub_vo_0_45_so` | NASDAQ | 5m | short_only | -53.6% | -66.5% | 54.1% | -7.19 | -11.96 | -1.63 | -7.1% | 566 | 20.3% | 0.42 | +12.5% |
| `alpha_6391_nasdaq_30m_liquidity_sweep_reversal_60_0_28_10_lo` | NASDAQ | 30m | long_only | -12.4% | -17.2% | 19.1% | -1.67 | -1.38 | -2.19 | -6.8% | 118 | 44.9% | 0.68 | +12.4% |
| `alpha_6392_nasdaq_15m_kalman_efficiency_trend_18_5_0_55_3_30_so` | NASDAQ | 15m | short_only | -21.4% | -29.1% | 25.2% | -2.17 | -4.23 | 0.61 | +2.2% | 167 | 25.1% | 0.64 | +12.6% |
| `alpha_6393_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_absorpti` | NASDAQ | 4h | long_short | -2.6% | -3.7% | 3.6% | -1.06 | 0.07 | -2.64 | -2.7% | 5 | 20.0% | 0.40 | +12.6% |
| `alpha_6394_nasdaq_5m_comp_asymmetric_impulse_ef_agree_ls` | NASDAQ | 5m | long_short | -88.2% | -95.3% | 88.5% | -21.68 | -23.84 | -18.54 | -48.4% | 1,988 | 19.0% | 0.29 | +12.5% |
| `alpha_6395_nasdaq_4h_hurst_variance_regime_3_96_0_2_2_0_so` | NASDAQ | 4h | short_only | -7.9% | -11.1% | 7.9% | -1.66 | -1.62 | -2.06 | -4.7% | 41 | 31.7% | 0.51 | +12.6% |
| `alpha_6396_nasdaq_1h_gp_ema20_min2_fundz_21_wick_0_3_ls` | NASDAQ | 1h | long_short | -15.0% | -20.7% | 24.6% | -1.08 | -2.89 | 2.08 | +10.1% | 67 | 41.8% | 0.74 | +12.4% |
| `alpha_6397_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 30m | long_only | -28.1% | -37.6% | 30.5% | -4.63 | -4.60 | -4.93 | -12.7% | 312 | 32.7% | 0.54 | +12.4% |
| `alpha_6398_nasdaq_15m_comp_heiken_ma_impulse_ef_agree_lo` | NASDAQ | 15m | long_only | -39.0% | -50.6% | 42.1% | -6.04 | -7.10 | -3.94 | -10.1% | 463 | 28.9% | 0.48 | +12.6% |
| `alpha_6399_nasdaq_4h_kalman_efficiency_trend_18_8_0_4_3_30_lo` | NASDAQ | 4h | long_only | -2.9% | -4.2% | 15.3% | -0.24 | 1.51 | -3.45 | -11.1% | 17 | 41.2% | 0.88 | +12.6% |
| `alpha_6400_nasdaq_15m_gp_ema20_min2_sub_volr_12_4_0_3_ls` | NASDAQ | 15m | long_short | -7.1% | -9.9% | 7.3% | -2.74 | -2.44 | -3.85 | -5.0% | 32 | 21.9% | 0.13 | +12.6% |
| `alpha_6401_nasdaq_1h_comp_rsi_regime_liquidity_dip_in_so` | NASDAQ | 1h | short_only | -0.6% | -0.9% | 4.0% | -0.10 | -0.19 | 0.07 | +0.0% | 49 | 36.7% | 0.96 | +12.4% |
| `alpha_6402_nasdaq_30m_hurst_variance_regime_4_48_0_12_1_6_lo` | NASDAQ | 30m | long_only | -47.4% | -60.0% | 48.4% | -7.07 | -7.18 | -7.55 | -24.1% | 633 | 33.3% | 0.45 | +12.4% |
| `alpha_6403_nasdaq_30m_asymmetric_semivariance_60_0_22_momentum_l` | NASDAQ | 30m | long_only | -10.2% | -14.2% | 17.8% | -0.89 | -0.09 | -1.97 | -9.4% | 106 | 34.0% | 0.77 | +12.4% |
| `alpha_6404_nasdaq_15m_liquidity_sweep_reversal_16_0_28_10_so` | NASDAQ | 15m | short_only | -46.9% | -59.5% | 47.6% | -6.52 | -7.91 | -3.79 | -11.5% | 528 | 32.0% | 0.45 | +12.6% |
| `alpha_6405_nasdaq_1d_gp_ema20_min2_mul_ret_16_wi_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +12.8% |
| `alpha_6406_nasdaq_1h_kalman_efficiency_trend_18_5_0_4_3_30_lo` | NASDAQ | 1h | long_only | +0.5% | +0.7% | 14.4% | 0.12 | 0.15 | 0.05 | -0.1% | 58 | 39.7% | 1.04 | +12.4% |
| `alpha_6407_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 1h | short_only | -5.4% | -7.6% | 7.8% | -0.82 | -1.33 | -0.06 | -0.3% | 68 | 38.2% | 0.79 | +12.4% |
| `alpha_6408_nasdaq_5m_comp_asymmetric_vwap_volum_filter_ls` | NASDAQ | 5m | long_short | -89.3% | -95.9% | 89.4% | -24.82 | -25.78 | -23.20 | -50.4% | 2,169 | 20.4% | 0.28 | +12.5% |
| `alpha_6409_nasdaq_4h_hurst_variance_regime_4_36_0_12_1_6_so` | NASDAQ | 4h | short_only | -15.1% | -20.8% | 21.3% | -2.07 | -4.48 | 2.10 | +5.7% | 108 | 34.3% | 0.63 | +12.6% |
| `alpha_6410_nasdaq_30m_liquidity_sweep_reversal_60_0_28_16_lo` | NASDAQ | 30m | long_only | -17.6% | -24.1% | 23.3% | -2.27 | -2.36 | -2.36 | -8.1% | 105 | 45.7% | 0.56 | +12.4% |
| `alpha_6411_nasdaq_30m_gp_ema20_min2_max2_fundz_21_0_45_so` | NASDAQ | 30m | short_only | -6.1% | -8.5% | 8.2% | -1.37 | -1.88 | -1.01 | -2.1% | 22 | 36.4% | 0.52 | +12.4% |
| `alpha_6412_nasdaq_15m_kalman_efficiency_trend_18_3_0_25_3_30_ls` | NASDAQ | 15m | long_short | -43.6% | -55.9% | 46.9% | -3.65 | -4.97 | -1.48 | -8.5% | 468 | 25.4% | 0.63 | +12.6% |
| `alpha_6413_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 4h | long_only | +0.7% | +1.0% | 1.5% | 0.36 | -1.80 | 1.00 | +1.1% | 5 | 40.0% | 2.16 | +12.6% |
| `alpha_6414_nasdaq_1h_hurst_variance_regime_4_96_0_2_2_0_ls` | NASDAQ | 1h | long_short | -41.0% | -52.9% | 41.2% | -5.93 | -5.28 | -7.32 | -21.5% | 339 | 30.1% | 0.42 | +12.4% |
| `alpha_6415_nasdaq_30m_comp_heiken_ma_vwap_volum_filter_so` | NASDAQ | 30m | short_only | -25.1% | -33.8% | 25.9% | -3.24 | -5.53 | -0.24 | -1.1% | 234 | 31.2% | 0.59 | +12.4% |
| `alpha_6416_nasdaq_5m_gp_ema20_min2_ema8_ret_16_s_0_45_so` | NASDAQ | 5m | short_only | -52.5% | -65.5% | 53.0% | -6.51 | -10.12 | -2.70 | -12.5% | 581 | 24.3% | 0.45 | +12.5% |
| `alpha_6417_nasdaq_30m_asymmetric_semivariance_60_0_32_momentum_l` | NASDAQ | 30m | long_only | -13.9% | -19.2% | 22.2% | -1.38 | -0.09 | -3.15 | -13.2% | 90 | 34.4% | 0.63 | +12.4% |
| `alpha_6418_nasdaq_15m_liquidity_sweep_reversal_16_0_28_6_ls` | NASDAQ | 15m | long_short | -70.7% | -82.6% | 71.6% | -10.60 | -13.65 | -7.01 | -27.9% | 1,256 | 31.0% | 0.44 | +12.6% |
| `alpha_6419_nasdaq_4h_kalman_efficiency_trend_18_8_0_55_3_30_lo` | NASDAQ | 4h | long_only | -2.5% | -3.5% | 14.8% | -0.20 | 2.04 | -4.06 | -12.9% | 14 | 50.0% | 0.90 | +12.6% |
| `alpha_6420_nasdaq_1d_gp_ema20_min2_ema20_volr_8_0_3_ls` | NASDAQ | 1d | long_short | +4.3% | +6.3% | 7.0% | 0.62 | -0.05 | 2.20 | +4.9% | 2 | 50.0% | 8.74 | +12.8% |
| `alpha_6421_nasdaq_4h_comp_rsi_regime_liquidity_dip_in_so` | NASDAQ | 4h | short_only | +6.3% | +9.1% | 5.2% | 0.93 | 0.19 | 1.70 | +5.9% | 11 | 63.6% | 3.66 | +12.6% |
| `alpha_6422_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 30m | long_short | -50.3% | -63.1% | 51.7% | -6.35 | -7.37 | -4.72 | -17.2% | 594 | 31.1% | 0.54 | +12.4% |
| `alpha_6423_nasdaq_1h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | NASDAQ | 1h | long_only | -4.5% | -6.3% | 15.4% | -0.49 | 0.19 | -2.08 | -5.2% | 54 | 37.0% | 0.85 | +12.4% |
| `alpha_6424_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_so` | NASDAQ | 15m | short_only | -3.2% | -4.5% | 6.7% | -1.05 | 0.38 | -3.09 | -3.7% | 60 | 46.7% | 0.73 | +12.6% |
| `alpha_6425_nasdaq_1h_hurst_variance_regime_6_36_0_12_1_6_ls` | NASDAQ | 1h | long_short | -48.5% | -61.2% | 49.1% | -5.14 | -3.64 | -8.29 | -29.9% | 629 | 35.8% | 0.58 | +12.4% |
| `alpha_6426_nasdaq_4h_gp_ema20_min2_ret_32_sub_re_0_5_lo` | NASDAQ | 4h | long_only | -2.1% | -3.0% | 3.9% | -0.94 | -1.12 | 0.00 | +0.0% | 4 | 25.0% | 0.37 | +12.6% |
| `alpha_6427_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 1h | short_only | -8.6% | -12.0% | 9.4% | -1.16 | -1.17 | -1.22 | -3.8% | 65 | 40.0% | 0.69 | +12.4% |
| `alpha_6428_nasdaq_30m_hurst_variance_regime_3_48_0_2_2_0_ls` | NASDAQ | 30m | long_short | -53.1% | -66.0% | 55.2% | -7.55 | -10.67 | -5.13 | -20.5% | 846 | 28.5% | 0.45 | +12.4% |
| `alpha_6429_nasdaq_5m_comp_asymmetric_donchian_b_filter_so` | NASDAQ | 5m | short_only | -60.3% | -73.2% | 60.4% | -9.19 | -11.88 | -5.91 | -21.2% | 776 | 20.2% | 0.39 | +12.5% |
| `alpha_6430_nasdaq_30m_liquidity_sweep_reversal_60_0_38_6_lo` | NASDAQ | 30m | long_only | -11.5% | -16.1% | 15.3% | -1.79 | -1.25 | -2.68 | -7.5% | 127 | 44.1% | 0.67 | +12.4% |
| `alpha_6431_nasdaq_15m_gp_ema20_min2_fundz_21_sub_0_3_ls` | NASDAQ | 15m | long_short | -32.4% | -42.8% | 34.8% | -2.66 | -4.58 | -0.16 | -1.6% | 323 | 36.5% | 0.68 | +12.6% |
| `alpha_6432_nasdaq_30m_asymmetric_semivariance_60_0_42_momentum_l` | NASDAQ | 30m | long_only | -6.3% | -8.9% | 12.8% | -0.87 | -0.16 | -2.47 | -5.4% | 70 | 35.7% | 0.74 | +12.4% |
| `alpha_6433_nasdaq_15m_kalman_efficiency_trend_18_8_0_25_3_30_so` | NASDAQ | 15m | short_only | -25.3% | -34.0% | 28.2% | -2.34 | -4.55 | 0.26 | +0.7% | 231 | 22.5% | 0.64 | +12.6% |
| `alpha_6434_nasdaq_4h_hurst_variance_regime_4_36_0_16_1_8_so` | NASDAQ | 4h | short_only | -12.4% | -17.2% | 17.3% | -1.80 | -3.92 | 1.55 | +4.0% | 94 | 36.2% | 0.65 | +12.6% |
| `alpha_6435_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 4h | long_only | -0.5% | -0.7% | 4.8% | -0.11 | -0.57 | 0.22 | +0.3% | 4 | 25.0% | 0.89 | +12.6% |
| `alpha_6436_nasdaq_1h_comp_rsi_regime_ibs_revers_dip_in_so` | NASDAQ | 1h | short_only | -25.7% | -34.6% | 25.8% | -4.29 | -5.07 | -3.13 | -7.7% | 311 | 40.5% | 0.54 | +12.4% |
| `alpha_6437_nasdaq_15m_liquidity_sweep_reversal_16_0_28_10_ls` | NASDAQ | 15m | long_short | -63.2% | -76.0% | 65.1% | -7.48 | -9.65 | -4.81 | -22.7% | 1,051 | 36.5% | 0.53 | +12.6% |
| `alpha_6438_nasdaq_5m_gp_ema20_min2_fundz_42_sub_0_5_lo` | NASDAQ | 5m | long_only | -0.3% | -0.4% | 0.3% | -1.56 | -1.43 | -2.19 | -0.1% | 2 | 0.0% | 0.00 | +12.5% |
| `alpha_6439_nasdaq_30m_kalman_efficiency_trend_40_8_0_4_3_30_ls` | NASDAQ | 30m | long_short | -15.7% | -21.6% | 21.4% | -1.11 | -0.90 | -1.54 | -7.8% | 138 | 31.2% | 0.76 | +12.4% |
| `alpha_6440_nasdaq_1d_gp_ema20_min2_mul_ret_16_re_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +12.8% |
| `alpha_6441_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | NASDAQ | 1h | short_only | -2.6% | -3.6% | 7.2% | -0.47 | -1.40 | 0.98 | +1.9% | 39 | 43.6% | 0.83 | +12.4% |
| `alpha_6442_nasdaq_4h_kalman_efficiency_trend_28_3_0_25_3_30_lo` | NASDAQ | 4h | long_only | +1.9% | +2.7% | 8.6% | 0.30 | 1.39 | -2.25 | -5.0% | 14 | 42.9% | 1.19 | +12.6% |
| `alpha_6443_nasdaq_5m_comp_rsi_regime_vwap_volum_dip_in_ls` | NASDAQ | 5m | long_short | -1.0% | -1.4% | 1.2% | -2.25 | -2.70 | 0.00 | +0.0% | 9 | 22.2% | 0.14 | +12.5% |
| `alpha_6444_nasdaq_30m_asymmetric_semivariance_24_0_42_contrarian` | NASDAQ | 30m | long_short | -29.8% | -39.6% | 39.6% | -2.53 | -3.62 | -0.91 | -5.1% | 389 | 50.1% | 0.69 | +12.4% |
| `alpha_6445_nasdaq_1h_gp_ema20_min2_max2_volr_8_3_0_35_so` | NASDAQ | 1h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +12.4% |
| `alpha_6446_nasdaq_4h_hurst_variance_regime_4_36_0_2_2_0_so` | NASDAQ | 4h | short_only | -10.5% | -14.6% | 15.7% | -1.63 | -3.79 | 1.76 | +4.3% | 79 | 35.4% | 0.64 | +12.6% |
| `alpha_6447_nasdaq_30m_liquidity_sweep_reversal_60_0_38_10_lo` | NASDAQ | 30m | long_only | -15.1% | -20.8% | 20.4% | -2.08 | -1.84 | -2.57 | -7.8% | 102 | 43.1% | 0.59 | +12.4% |
| `alpha_6448_nasdaq_15m_comp_heiken_ma_vwap_volum_filter_ls` | NASDAQ | 15m | long_short | -69.0% | -81.2% | 69.7% | -9.65 | -11.37 | -7.05 | -27.1% | 1,031 | 27.6% | 0.45 | +12.6% |
| `alpha_6449_nasdaq_1h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | NASDAQ | 1h | long_only | -4.1% | -5.8% | 16.3% | -0.35 | 0.85 | -2.36 | -8.7% | 69 | 40.6% | 0.90 | +12.4% |
| `alpha_6450_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 30m | long_short | -48.9% | -61.7% | 51.1% | -5.09 | -6.73 | -2.54 | -11.9% | 546 | 30.2% | 0.59 | +12.4% |
| `alpha_6451_nasdaq_4h_comp_rsi_regime_ibs_revers_dip_in_so` | NASDAQ | 4h | short_only | -12.0% | -16.6% | 12.5% | -1.33 | -2.16 | -0.58 | -2.7% | 80 | 51.2% | 0.70 | +12.6% |
| `alpha_6452_nasdaq_1h_hurst_variance_regime_6_36_0_16_1_8_ls` | NASDAQ | 1h | long_short | -45.2% | -57.6% | 46.3% | -5.03 | -4.26 | -6.56 | -24.6% | 555 | 33.0% | 0.55 | +12.4% |
| `alpha_6453_nasdaq_5m_gp_ema20_min2_ret_8_sub_ret_0_5_lo` | NASDAQ | 5m | long_only | -6.8% | -9.6% | 8.6% | -2.85 | -1.91 | -8.59 | -3.2% | 97 | 20.6% | 0.46 | +12.5% |
| `alpha_6454_nasdaq_15m_kalman_efficiency_trend_18_8_0_4_3_30_so` | NASDAQ | 15m | short_only | -30.3% | -40.3% | 31.3% | -3.01 | -4.52 | -1.05 | -5.2% | 207 | 22.7% | 0.56 | +12.6% |
| `alpha_6455_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 4h | long_only | +1.0% | +1.5% | 5.3% | 0.24 | 1.04 | -0.55 | -1.3% | 16 | 56.2% | 1.15 | +12.6% |
| `alpha_6456_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_35_so` | NASDAQ | 1d | short_only | +5.7% | +8.3% | 7.1% | 0.63 | 0.00 | 1.14 | +5.7% | 1 | 100.0% | 999.00 | +12.8% |
| `alpha_6457_nasdaq_30m_hurst_variance_regime_4_48_0_16_1_8_lo` | NASDAQ | 30m | long_only | -45.7% | -58.1% | 46.8% | -7.50 | -8.05 | -7.63 | -22.8% | 540 | 32.0% | 0.40 | +12.4% |
| `alpha_6458_nasdaq_30m_asymmetric_semivariance_36_0_22_contrarian` | NASDAQ | 30m | long_short | -41.1% | -53.0% | 44.3% | -3.46 | -4.56 | -2.07 | -12.1% | 362 | 48.1% | 0.60 | +12.4% |
| `alpha_6459_nasdaq_1h_comp_hurst_vari_liquidity_dip_in_so` | NASDAQ | 1h | short_only | -19.3% | -26.4% | 19.7% | -2.26 | -2.60 | -1.77 | -6.0% | 113 | 41.6% | 0.54 | +12.4% |
| `alpha_6460_nasdaq_30m_liquidity_sweep_reversal_60_0_38_16_lo` | NASDAQ | 30m | long_only | -18.6% | -25.4% | 23.7% | -2.45 | -2.56 | -2.50 | -8.3% | 92 | 44.6% | 0.52 | +12.4% |
| `alpha_6461_nasdaq_15m_gp_ema20_min2_ema20_wick_4_0_3_ls` | NASDAQ | 15m | long_short | -16.4% | -22.5% | 18.0% | -1.64 | -2.82 | -0.49 | -2.7% | 197 | 37.1% | 0.71 | +12.6% |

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

- `alpha_6224_nasdaq_1d_gp_ema20_min2_mul_fundz_9_r_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_6079_nasdaq_1h_gp_ema20_min2_neg_vsurge_20_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6076_nasdaq_1d_gp_ema20_min2_min2_vsurge_3_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6420_nasdaq_1d_gp_ema20_min2_ema20_volr_8_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6023_nasdaq_1d_gp_ema20_min2_sub_volr_12_4_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_6323_ethusdt_1d_gp_ema20_min2_ema8_ret_8_su_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_6387_nasdaq_4h_gp_ema20_min2_ema20_wick_4_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_6421_nasdaq_4h_comp_rsi_regime_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_6043_nasdaq_1d_gp_ema20_min2_gt10_ret_16_s_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6239_nasdaq_1d_gp_ema20_min2_sub_ret_8_vol_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_6281_xauusd_30m_gp_ema20_min2_ret_32_zs24_w_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5911_xauusd_1d_kalman_efficiency_trend_28_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6336_ethusdt_15m_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_6131_ethusdt_1h_gp_ema20_min2_gt10_wick_12_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6456_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_6094_xauusd_1h_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6413_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_6123_ethusdt_30m_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6085_xauusd_1d_kalman_efficiency_trend_40_3_0_25_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6355_ethusdt_1d_gp_ema20_min2_eff_8_max2_vo_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_5937_xauusd_1h_comp_rsi_regime_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6139_ethusdt_15m_gp_ema20_min2_ret_32_sub_fu_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6257_xauusd_1d_kalman_efficiency_trend_40_3_0_4_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6177_ethusdt_1d_gp_ema20_min2_neg_ret_32_su_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_5913_xauusd_1d_gp_ema20_min2_add_volr_12_4_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6021_nasdaq_4h_gp_ema20_min2_ret_32_sub_re_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_6294_xauusd_1d_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_5935_xauusd_30m_gp_ema20_min2_sub_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6183_ethusdt_1h_gp_ema20_min2_mul_ret_8_wic_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6290_xauusd_1d_kalman_efficiency_trend_18_5_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_6362_ethusdt_30m_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6264_xauusd_30m_gp_ema20_min2_gt05_ret_32_s_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6273_xauusd_1h_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6105_xauusd_1d_vwap_volume_dislocation_20_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_6116_xauusd_1d_comp_rsi_regime_donchian_b_filter_so`: เหตุผล `TRADES_LT_30`
- `alpha_6169_ethusdt_30m_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6020_ethusdt_4h_gp_ema20_min2_ret_16_sub_re_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6011_ethusdt_30m_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5939_xauusd_15m_gp_ema20_min2_ret_32_sub_wi_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6118_xauusd_1d_kalman_efficiency_trend_18_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_5938_xauusd_1d_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_6162_ethusdt_15m_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6125_ethusdt_1d_gp_ema20_min2_add_ret_32_wi_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_6173_ethusdt_30m_liquidity_sweep_reversal_60_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6435_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_6031_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_6143_ethusdt_1d_gp_ema20_min2_sub_fundz_9_w_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_6303_ethusdt_30m_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_6095_xauusd_1d_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_6376_ethusdt_30m_liquidity_sweep_reversal_60_0_38_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_6351_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5958_ethusdt_15m_gp_ema20_min2_ema20_volr_8_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_6316_ethusdt_15m_gp_ema20_min2_ret_32_sub_fu_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5991_ethusdt_30m_asymmetric_semivariance_36_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_6406_nasdaq_1h_kalman_efficiency_trend_18_5_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5987_ethusdt_30m_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_6202_nasdaq_4h_gp_ema20_add_min2_ret_32_wi_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE`
- `alpha_6297_xauusd_1h_kalman_efficiency_trend_18_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_6339_ethusdt_30m_asymmetric_semivariance_60_0_42_momentum`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5926_xauusd_5m_gp_ema20_min2_min2_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5941_ethusdt_4h_gp_ema20_min2_sub_ret_8_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5944_ethusdt_1d_gp_ema20_min2_sub_wick_12_v_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5969_ethusdt_5m_gp_ema20_min2_ret_32_sub_ef_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5973_ethusdt_30m_gp_ema20_min2_gt05_wick_1_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5981_ethusdt_1d_gp_sub_ema20_wick_1_min2_gt_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5986_ethusdt_4h_gp_ema20_min2_fundz_9_sub_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6029_nasdaq_5m_gp_ema20_min2_wick_4_zs24_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6049_nasdaq_30m_gp_ema20_min2_sub_fundz_9_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6053_nasdaq_5m_gp_ema20_min2_ret_16_sub_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6058_nasdaq_1d_gp_ema20_min2_mul_ret_4_wic_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6074_nasdaq_4h_gp_ema20_min2_ret_8_sub_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6087_xauusd_4h_gp_ema20_min2_gt10_ret_32_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6091_xauusd_30m_gp_ema20_min2_ema20_wick_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6100_xauusd_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6122_ethusdt_4h_gp_ema20_min2_fundz_9_sub_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6134_ethusdt_5m_gp_ema20_min2_min2_ret_32_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6150_ethusdt_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6156_ethusdt_30m_gp_ema20_min2_mul_fundz_9_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6159_ethusdt_1d_gp_ema20_add_max2_wick_12_w_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6163_ethusdt_4h_gp_ema20_min2_fundz_9_sub_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6174_ethusdt_5m_gp_ema20_min2_volr_6_24_zs2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6191_ethusdt_4h_gp_ema20_min2_mul_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6203_nasdaq_1d_gp_sub_ema20_ret_8_min2_add_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6210_nasdaq_5m_gp_ema20_min2_max2_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6230_nasdaq_30m_gp_ema20_min2_sub_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6234_nasdaq_5m_gp_ema20_min2_sub_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6251_nasdaq_4h_gp_ema20_min2_add_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6255_nasdaq_5m_gp_ema20_min2_sub_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6269_xauusd_5m_gp_ema20_min2_ema20_wick_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6277_xauusd_4h_gp_ema20_min2_max2_ret_8_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6288_xauusd_1d_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6295_xauusd_30m_gp_ema20_min2_diff4_wick_1_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6302_ethusdt_4h_gp_ema20_min2_ema8_ret_16_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6312_ethusdt_5m_gp_ema20_min2_ema20_volr_6_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6330_ethusdt_30m_gp_ema20_min2_mul_fundz_9_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6334_ethusdt_5m_gp_ema20_min2_sub_ret_32_ef_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6338_ethusdt_4h_gp_ema20_min2_mul_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6343_ethusdt_1d_gp_ema20_min2_sub_volr_8_32_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6350_ethusdt_5m_gp_ema20_min2_eff_8_sub_fun_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6368_ethusdt_4h_gp_ema20_min2_fundz_9_tanh_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6375_ethusdt_1d_gp_ema20_min2_ema20_wick_4_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6379_ethusdt_5m_gp_ema20_min2_min2_vsurge_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6382_nasdaq_1d_gp_ema20_min2_sub_ret_8_ret_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6405_nasdaq_1d_gp_ema20_min2_mul_ret_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6440_nasdaq_1d_gp_ema20_min2_mul_ret_16_re_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6445_nasdaq_1h_gp_ema20_min2_max2_volr_8_3_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6289_xauusd_5m_gp_ema20_min2_max2_ret_32_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6167_ethusdt_15m_gp_ema20_min2_gt05_volr_6_2_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6443_nasdaq_5m_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6426_nasdaq_4h_gp_ema20_min2_ret_32_sub_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6305_ethusdt_1d_gp_ema20_min2_min2_volr_6_2_0_35_so`: เหตุผล `LIQUIDATED, TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6013_ethusdt_1d_gp_ema20_max2_mul_fundz_42_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6197_ethusdt_4h_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5924_xauusd_1d_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6335_ethusdt_30m_kalman_efficiency_trend_40_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5988_ethusdt_30m_vwap_volume_dislocation_20_2_3_1_7_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6259_xauusd_1h_gp_ema20_min2_add_ret_32_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6314_ethusdt_4h_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6106_xauusd_1h_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6266_xauusd_1d_hurst_variance_regime_6_48_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5960_ethusdt_30m_asymmetric_semivariance_36_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6407_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6211_nasdaq_30m_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6195_ethusdt_1d_gp_ema20_max2_mul_fundz_42_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6194_ethusdt_1h_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6096_xauusd_15m_gp_ema20_min2_add_ret_8_wic_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5918_xauusd_30m_gp_ema20_min2_sub_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6204_nasdaq_30m_asymmetric_semivariance_60_0_32_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5914_xauusd_4h_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6325_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6265_xauusd_1d_vwap_volume_dislocation_20_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6246_nasdaq_15m_kalman_efficiency_trend_18_5_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6284_xauusd_1h_comp_rsi_regime_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6431_nasdaq_15m_gp_ema20_min2_fundz_21_sub_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5998_ethusdt_1d_gp_sub_ema20_ret_4_max2_gt0_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5923_xauusd_4h_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6345_ethusdt_15m_kalman_efficiency_trend_12_8_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6098_xauusd_1h_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5983_ethusdt_15m_kalman_efficiency_trend_18_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6286_xauusd_4h_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6018_ethusdt_15m_kalman_efficiency_trend_18_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6361_ethusdt_1h_gp_ema20_min2_sub_ret_8_ret_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6128_ethusdt_30m_asymmetric_semivariance_60_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6415_nasdaq_30m_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6298_xauusd_1d_hurst_variance_regime_6_72_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5927_xauusd_1d_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6188_ethusdt_30m_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6285_xauusd_15m_gp_ema20_min2_neg_ret_32_su_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6359_ethusdt_15m_kalman_efficiency_trend_28_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6050_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6300_xauusd_1d_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6190_ethusdt_30m_kalman_efficiency_trend_40_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6283_xauusd_1d_hurst_variance_regime_6_48_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6108_xauusd_1d_hurst_variance_regime_6_48_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6193_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_absor`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6114_xauusd_15m_gp_ema20_min2_ema20_wick_1_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6137_ethusdt_1h_comp_rsi_regime_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6149_ethusdt_4h_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6383_nasdaq_4h_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6146_ethusdt_15m_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6304_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5972_ethusdt_15m_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5921_xauusd_1h_comp_rsi_regime_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6245_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6141_ethusdt_30m_asymmetric_semivariance_60_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6092_xauusd_1d_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5965_ethusdt_15m_kalman_efficiency_trend_18_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6275_xauusd_1d_liquidity_sweep_reversal_60_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6113_xauusd_4h_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5934_xauusd_1d_hurst_variance_regime_6_36_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6181_ethusdt_30m_asymmetric_semivariance_60_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6308_ethusdt_30m_asymmetric_semivariance_60_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6168_ethusdt_30m_asymmetric_semivariance_60_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6004_ethusdt_30m_liquidity_sweep_reversal_40_0_38_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6461_nasdaq_15m_gp_ema20_min2_ema20_wick_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6093_xauusd_1d_hurst_variance_regime_6_36_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6372_ethusdt_1h_kalman_efficiency_trend_28_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5966_ethusdt_30m_liquidity_sweep_reversal_40_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5962_ethusdt_1d_gp_ema20_min2_sub_volr_8_32_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6111_xauusd_1d_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6293_xauusd_4h_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5984_ethusdt_1h_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6320_ethusdt_30m_asymmetric_semivariance_60_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6455_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5917_xauusd_1d_hurst_variance_regime_6_36_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6187_ethusdt_15m_gp_ema20_min2_sub_vsurge_20_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6263_xauusd_4h_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6451_nasdaq_4h_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6267_xauusd_4h_comp_kalman_eff_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6022_nasdaq_30m_asymmetric_semivariance_60_0_22_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6199_ethusdt_30m_asymmetric_semivariance_60_0_32_momentum`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6386_nasdaq_30m_asymmetric_semivariance_36_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6164_ethusdt_1h_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6341_ethusdt_4h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5968_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6182_ethusdt_4h_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6333_ethusdt_30m_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6017_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6119_xauusd_4h_hurst_variance_regime_4_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6103_xauusd_4h_hurst_variance_regime_4_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6270_xauusd_1d_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6145_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6124_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6024_nasdaq_1h_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6253_nasdaq_4h_hurst_variance_regime_3_96_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5950_ethusdt_30m_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5957_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_absor`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5930_xauusd_1d_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6279_xauusd_1d_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6326_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6110_xauusd_1h_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5961_ethusdt_30m_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6219_nasdaq_1h_gp_ema20_min2_add_ret_32_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5947_ethusdt_30m_asymmetric_semivariance_36_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6157_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6287_xauusd_4h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6282_xauusd_1h_liquidity_sweep_reversal_16_0_38_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6154_ethusdt_30m_asymmetric_semivariance_60_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6130_ethusdt_4h_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6140_ethusdt_1h_kalman_efficiency_trend_18_5_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6444_nasdaq_30m_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6030_nasdaq_30m_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5915_xauusd_1h_liquidity_sweep_reversal_16_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6170_ethusdt_4h_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6309_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6201_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6318_ethusdt_1h_kalman_efficiency_trend_18_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6411_nasdaq_30m_gp_ema20_min2_max2_fundz_21_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6366_ethusdt_30m_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6370_ethusdt_1h_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6332_ethusdt_1h_kalman_efficiency_trend_18_8_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5975_ethusdt_30m_asymmetric_semivariance_36_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5955_ethusdt_1h_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6235_nasdaq_30m_asymmetric_semivariance_60_0_42_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6454_nasdaq_15m_kalman_efficiency_trend_18_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6261_xauusd_4h_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6178_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5936_xauusd_1h_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6348_ethusdt_1h_kalman_efficiency_trend_28_3_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5954_ethusdt_1h_gp_ema20_min2_volr_12_48_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6243_nasdaq_15m_gp_ema20_min2_ema8_ret_16_s_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6363_ethusdt_4h_hurst_variance_regime_4_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6296_xauusd_4h_liquidity_sweep_reversal_24_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6006_ethusdt_1h_kalman_efficiency_trend_18_5_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6007_ethusdt_1h_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6315_ethusdt_30m_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6262_xauusd_1h_liquidity_sweep_reversal_16_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5922_xauusd_15m_gp_ema20_min2_add_volr_12_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6102_xauusd_1d_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5977_ethusdt_30m_liquidity_sweep_reversal_40_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6378_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6292_xauusd_1h_liquidity_sweep_reversal_16_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5992_ethusdt_5m_gp_ema20_min2_ltm05_fundz_4_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6344_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6101_xauusd_4h_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6153_ethusdt_15m_comp_kalman_eff_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6180_ethusdt_1h_kalman_efficiency_trend_18_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6427_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6212_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6014_ethusdt_5m_gp_ema20_min2_add_volr_8_32_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6160_ethusdt_1h_kalman_efficiency_trend_18_5_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6200_ethusdt_5m_gp_ema20_min2_ema8_ret_32_r_0_5_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5952_ethusdt_15m_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6329_ethusdt_4h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6346_ethusdt_1h_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6198_ethusdt_30m_hurst_variance_regime_3_96_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5993_ethusdt_30m_liquidity_sweep_reversal_60_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6171_ethusdt_15m_comp_hurst_vari_vwap_volum_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6034_nasdaq_1h_gp_ema20_min2_mul_fundz_21_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6089_xauusd_1h_liquidity_sweep_reversal_16_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6365_ethusdt_15m_gp_ema20_max2_sub_fundz_21_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5978_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6374_ethusdt_4h_hurst_variance_regime_4_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6000_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5999_ethusdt_15m_kalman_efficiency_trend_18_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6066_nasdaq_1h_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6291_xauusd_4h_hurst_variance_regime_4_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6317_ethusdt_4h_hurst_variance_regime_4_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6412_nasdaq_15m_kalman_efficiency_trend_18_3_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5949_ethusdt_5m_gp_ema20_min2_sub_ret_8_eff_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6065_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6439_nasdaq_30m_kalman_efficiency_trend_40_8_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6299_xauusd_5m_gp_ema20_min2_max2_ret_32_w_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5970_ethusdt_4h_hurst_variance_regime_3_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5996_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5928_xauusd_4h_hurst_variance_regime_3_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5989_ethusdt_4h_hurst_variance_regime_3_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6025_nasdaq_30m_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5964_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6037_nasdaq_4h_kalman_efficiency_trend_18_3_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5982_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6231_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5948_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6390_nasdaq_5m_gp_ema20_min2_ret_32_sub_vo_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5956_ethusdt_4h_hurst_variance_regime_3_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5943_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6184_ethusdt_4h_hurst_variance_regime_4_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6161_ethusdt_5m_comp_asymmetric_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6358_ethusdt_4h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6388_nasdaq_30m_kalman_efficiency_trend_40_8_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6373_ethusdt_5m_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6039_nasdaq_30m_liquidity_sweep_reversal_24_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6459_nasdaq_1h_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6138_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6044_nasdaq_1h_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6126_ethusdt_5m_comp_asymmetric_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6002_ethusdt_30m_asymmetric_semivariance_24_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6144_ethusdt_30m_hurst_variance_regime_3_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6008_ethusdt_15m_gp_ema20_add_tanh_ret_32_wi_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6112_xauusd_1h_liquidity_sweep_reversal_16_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6059_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6151_ethusdt_4h_hurst_variance_regime_4_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6371_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6120_xauusd_1h_liquidity_sweep_reversal_16_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6322_ethusdt_30m_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6166_ethusdt_4h_hurst_variance_regime_4_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6347_ethusdt_4h_hurst_variance_regime_4_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6214_nasdaq_4h_hurst_variance_regime_3_72_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6364_ethusdt_30m_asymmetric_semivariance_24_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6331_ethusdt_4h_hurst_variance_regime_4_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6403_nasdaq_30m_asymmetric_semivariance_60_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6010_ethusdt_1h_hurst_variance_regime_8_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6357_ethusdt_1h_hurst_variance_regime_4_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6311_ethusdt_1h_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6117_xauusd_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6215_nasdaq_15m_gp_ema20_min2_max2_ret_8_vo_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6328_ethusdt_15m_liquidity_sweep_reversal_16_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6395_nasdaq_4h_hurst_variance_regime_3_96_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6458_nasdaq_30m_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6423_nasdaq_1h_kalman_efficiency_trend_18_5_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6005_ethusdt_4h_hurst_variance_regime_3_96_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6380_ethusdt_30m_asymmetric_semivariance_24_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6061_nasdaq_15m_kalman_efficiency_trend_12_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6027_nasdaq_15m_kalman_efficiency_trend_12_5_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5990_ethusdt_15m_comp_rsi_regime_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6352_ethusdt_30m_asymmetric_semivariance_24_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6057_nasdaq_4h_kalman_efficiency_trend_18_5_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6438_nasdaq_5m_gp_ema20_min2_fundz_42_sub_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6055_nasdaq_15m_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6391_nasdaq_30m_liquidity_sweep_reversal_60_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6207_nasdaq_30m_liquidity_sweep_reversal_40_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6019_ethusdt_30m_asymmetric_semivariance_24_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6054_nasdaq_30m_liquidity_sweep_reversal_40_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6080_nasdaq_30m_liquidity_sweep_reversal_40_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6442_nasdaq_4h_kalman_efficiency_trend_28_3_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6060_nasdaq_4h_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6236_nasdaq_30m_liquidity_sweep_reversal_40_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6132_ethusdt_15m_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6016_ethusdt_30m_hurst_variance_regime_3_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6449_nasdaq_1h_kalman_efficiency_trend_18_8_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6410_nasdaq_30m_liquidity_sweep_reversal_60_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6073_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6133_ethusdt_4h_hurst_variance_regime_3_96_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6070_nasdaq_30m_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6225_nasdaq_1h_kalman_efficiency_trend_18_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6067_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6232_nasdaq_30m_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6432_nasdaq_30m_asymmetric_semivariance_60_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6142_ethusdt_30m_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6310_ethusdt_15m_liquidity_sweep_reversal_16_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6460_nasdaq_30m_liquidity_sweep_reversal_60_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6313_ethusdt_1h_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6450_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5951_ethusdt_1h_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5985_ethusdt_30m_hurst_variance_regime_3_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6036_nasdaq_30m_asymmetric_semivariance_36_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6447_nasdaq_30m_liquidity_sweep_reversal_60_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6229_nasdaq_15m_kalman_efficiency_trend_12_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6048_nasdaq_15m_kalman_efficiency_trend_12_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6136_ethusdt_1h_hurst_variance_regime_4_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6337_ethusdt_1h_hurst_variance_regime_4_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6250_nasdaq_30m_liquidity_sweep_reversal_60_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6393_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6082_nasdaq_15m_kalman_efficiency_trend_12_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6430_nasdaq_30m_liquidity_sweep_reversal_60_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6189_ethusdt_1h_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6416_nasdaq_5m_gp_ema20_min2_ema8_ret_16_s_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6009_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6217_nasdaq_30m_liquidity_sweep_reversal_40_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5994_ethusdt_1h_hurst_variance_regime_3_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6155_ethusdt_1h_hurst_variance_regime_8_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6242_nasdaq_1h_kalman_efficiency_trend_18_5_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5963_ethusdt_30m_hurst_variance_regime_3_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6041_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6176_ethusdt_5m_comp_asymmetric_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6165_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6078_nasdaq_4h_kalman_efficiency_trend_18_5_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6221_nasdaq_15m_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6083_nasdaq_30m_asymmetric_semivariance_36_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6218_nasdaq_4h_kalman_efficiency_trend_18_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6056_nasdaq_30m_asymmetric_semivariance_60_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6172_ethusdt_1h_hurst_variance_regime_4_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6046_nasdaq_4h_hurst_variance_regime_3_48_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6306_ethusdt_5m_comp_asymmetric_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6377_ethusdt_1h_hurst_variance_regime_8_72_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5979_ethusdt_15m_gp_ema20_min2_tanh_volr_12_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6247_nasdaq_30m_asymmetric_semivariance_60_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5974_ethusdt_1h_hurst_variance_regime_3_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6424_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6436_nasdaq_1h_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6417_nasdaq_30m_asymmetric_semivariance_60_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6324_ethusdt_30m_hurst_variance_regime_4_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6216_nasdaq_1h_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6254_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6319_ethusdt_15m_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6360_ethusdt_15m_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6220_nasdaq_30m_asymmetric_semivariance_60_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6158_ethusdt_30m_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6399_nasdaq_4h_kalman_efficiency_trend_18_8_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6342_ethusdt_15m_liquidity_sweep_reversal_16_0_28_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6237_nasdaq_4h_kalman_efficiency_trend_18_8_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6349_ethusdt_30m_hurst_variance_regime_4_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6026_nasdaq_4h_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6369_ethusdt_15m_liquidity_sweep_reversal_16_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6404_nasdaq_15m_liquidity_sweep_reversal_16_0_28_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6064_nasdaq_1h_kalman_efficiency_trend_18_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6222_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6400_nasdaq_15m_gp_ema20_min2_sub_volr_12_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6398_nasdaq_15m_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6419_nasdaq_4h_kalman_efficiency_trend_18_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6175_ethusdt_30m_hurst_variance_regime_3_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6042_nasdaq_30m_hurst_variance_regime_3_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5997_ethusdt_5m_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5980_ethusdt_5m_comp_hurst_vari_vwap_volum_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6069_nasdaq_5m_gp_ema20_min2_max2_ret_16_w_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6148_ethusdt_5m_comp_asymmetric_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6051_nasdaq_30m_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6327_ethusdt_5m_comp_asymmetric_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6422_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6437_nasdaq_15m_liquidity_sweep_reversal_16_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6353_ethusdt_15m_liquidity_sweep_reversal_16_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6077_nasdaq_15m_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6397_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6428_nasdaq_30m_hurst_variance_regime_3_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6249_nasdaq_1h_hurst_variance_regime_4_96_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6340_ethusdt_5m_comp_asymmetric_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6015_ethusdt_5m_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6429_nasdaq_5m_comp_asymmetric_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6385_nasdaq_15m_liquidity_sweep_reversal_16_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6354_ethusdt_5m_comp_asymmetric_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6035_nasdaq_15m_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6452_nasdaq_1h_hurst_variance_regime_6_36_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6244_nasdaq_30m_hurst_variance_regime_4_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5945_ethusdt_5m_comp_kalman_eff_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6071_nasdaq_1h_hurst_variance_regime_4_72_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6238_nasdaq_15m_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6389_nasdaq_1h_hurst_variance_regime_4_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6418_nasdaq_15m_liquidity_sweep_reversal_16_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6448_nasdaq_15m_comp_heiken_ma_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6233_nasdaq_1h_hurst_variance_regime_4_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6414_nasdaq_1h_hurst_variance_regime_4_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6209_nasdaq_1h_hurst_variance_regime_4_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6248_nasdaq_5m_comp_asymmetric_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6402_nasdaq_30m_hurst_variance_regime_4_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6457_nasdaq_30m_hurst_variance_regime_4_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6072_nasdaq_5m_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6223_nasdaq_30m_hurst_variance_regime_4_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6047_nasdaq_5m_comp_asymmetric_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6028_nasdaq_1h_hurst_variance_regime_4_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6425_nasdaq_1h_hurst_variance_regime_6_36_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6003_ethusdt_15m_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6453_nasdaq_5m_gp_ema20_min2_ret_8_sub_ret_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6192_ethusdt_5m_comp_asymmetric_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6062_nasdaq_30m_hurst_variance_regime_4_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6213_nasdaq_5m_comp_asymmetric_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6052_nasdaq_1h_hurst_variance_regime_4_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5967_ethusdt_5m_comp_kalman_eff_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6185_ethusdt_15m_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6394_nasdaq_5m_comp_asymmetric_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6408_nasdaq_5m_comp_asymmetric_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

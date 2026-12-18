# Alpha_mining — Alpha Mining Daily Summary (2026-12-18)

- **Generated (UTC):** `2026-12-18T00:36:40Z`
- **Models Tested Today:** `174` (`ETHUSDT`: 80, `NASDAQ`: 64, `XAUUSD`: 30) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `6084`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=6084` trials = `0.838301`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-18 — 174 โมเดล)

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

- `alpha_6079_nasdaq_1h_gp_ema20_min2_neg_vsurge_20_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6076_nasdaq_1d_gp_ema20_min2_min2_vsurge_3_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6023_nasdaq_1d_gp_ema20_min2_sub_volr_12_4_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_6043_nasdaq_1d_gp_ema20_min2_gt10_ret_16_s_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5911_xauusd_1d_kalman_efficiency_trend_28_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5937_xauusd_1h_comp_rsi_regime_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5913_xauusd_1d_gp_ema20_min2_add_volr_12_4_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6021_nasdaq_4h_gp_ema20_min2_ret_32_sub_re_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_5935_xauusd_30m_gp_ema20_min2_sub_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6020_ethusdt_4h_gp_ema20_min2_ret_16_sub_re_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6011_ethusdt_30m_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5939_xauusd_15m_gp_ema20_min2_ret_32_sub_wi_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5938_xauusd_1d_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_6031_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_5958_ethusdt_15m_gp_ema20_min2_ema20_volr_8_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5991_ethusdt_30m_asymmetric_semivariance_36_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5987_ethusdt_30m_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE`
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
- `alpha_6013_ethusdt_1d_gp_ema20_max2_mul_fundz_42_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5924_xauusd_1d_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5988_ethusdt_30m_vwap_volume_dislocation_20_2_3_1_7_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5960_ethusdt_30m_asymmetric_semivariance_36_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5918_xauusd_30m_gp_ema20_min2_sub_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5914_xauusd_4h_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5998_ethusdt_1d_gp_sub_ema20_ret_4_max2_gt0_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5923_xauusd_4h_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5983_ethusdt_15m_kalman_efficiency_trend_18_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6018_ethusdt_15m_kalman_efficiency_trend_18_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5927_xauusd_1d_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6050_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5972_ethusdt_15m_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5921_xauusd_1h_comp_rsi_regime_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5965_ethusdt_15m_kalman_efficiency_trend_18_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5934_xauusd_1d_hurst_variance_regime_6_36_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6004_ethusdt_30m_liquidity_sweep_reversal_40_0_38_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5966_ethusdt_30m_liquidity_sweep_reversal_40_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5962_ethusdt_1d_gp_ema20_min2_sub_volr_8_32_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5984_ethusdt_1h_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5917_xauusd_1d_hurst_variance_regime_6_36_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6022_nasdaq_30m_asymmetric_semivariance_60_0_22_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5968_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6017_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6024_nasdaq_1h_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5950_ethusdt_30m_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5957_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_absor`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5930_xauusd_1d_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5961_ethusdt_30m_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5947_ethusdt_30m_asymmetric_semivariance_36_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6030_nasdaq_30m_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5915_xauusd_1h_liquidity_sweep_reversal_16_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5975_ethusdt_30m_asymmetric_semivariance_36_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5955_ethusdt_1h_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5936_xauusd_1h_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5954_ethusdt_1h_gp_ema20_min2_volr_12_48_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6006_ethusdt_1h_kalman_efficiency_trend_18_5_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6007_ethusdt_1h_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5922_xauusd_15m_gp_ema20_min2_add_volr_12_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5977_ethusdt_30m_liquidity_sweep_reversal_40_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5992_ethusdt_5m_gp_ema20_min2_ltm05_fundz_4_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6014_ethusdt_5m_gp_ema20_min2_add_volr_8_32_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5952_ethusdt_15m_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5993_ethusdt_30m_liquidity_sweep_reversal_60_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6034_nasdaq_1h_gp_ema20_min2_mul_fundz_21_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5978_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6000_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5999_ethusdt_15m_kalman_efficiency_trend_18_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6066_nasdaq_1h_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5949_ethusdt_5m_gp_ema20_min2_sub_ret_8_eff_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6065_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5970_ethusdt_4h_hurst_variance_regime_3_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5996_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5928_xauusd_4h_hurst_variance_regime_3_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5989_ethusdt_4h_hurst_variance_regime_3_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6025_nasdaq_30m_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5964_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6037_nasdaq_4h_kalman_efficiency_trend_18_3_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5982_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5948_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5956_ethusdt_4h_hurst_variance_regime_3_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5943_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6039_nasdaq_30m_liquidity_sweep_reversal_24_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6044_nasdaq_1h_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6002_ethusdt_30m_asymmetric_semivariance_24_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6008_ethusdt_15m_gp_ema20_add_tanh_ret_32_wi_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6059_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6010_ethusdt_1h_hurst_variance_regime_8_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6005_ethusdt_4h_hurst_variance_regime_3_96_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6061_nasdaq_15m_kalman_efficiency_trend_12_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6027_nasdaq_15m_kalman_efficiency_trend_12_5_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5990_ethusdt_15m_comp_rsi_regime_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6057_nasdaq_4h_kalman_efficiency_trend_18_5_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6055_nasdaq_15m_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6019_ethusdt_30m_asymmetric_semivariance_24_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6054_nasdaq_30m_liquidity_sweep_reversal_40_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6080_nasdaq_30m_liquidity_sweep_reversal_40_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6060_nasdaq_4h_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6016_ethusdt_30m_hurst_variance_regime_3_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6073_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6070_nasdaq_30m_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6067_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5951_ethusdt_1h_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5985_ethusdt_30m_hurst_variance_regime_3_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6036_nasdaq_30m_asymmetric_semivariance_36_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6048_nasdaq_15m_kalman_efficiency_trend_12_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6082_nasdaq_15m_kalman_efficiency_trend_12_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6009_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5994_ethusdt_1h_hurst_variance_regime_3_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5963_ethusdt_30m_hurst_variance_regime_3_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6041_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6078_nasdaq_4h_kalman_efficiency_trend_18_5_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6083_nasdaq_30m_asymmetric_semivariance_36_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6056_nasdaq_30m_asymmetric_semivariance_60_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6046_nasdaq_4h_hurst_variance_regime_3_48_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5979_ethusdt_15m_gp_ema20_min2_tanh_volr_12_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5974_ethusdt_1h_hurst_variance_regime_3_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6026_nasdaq_4h_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6064_nasdaq_1h_kalman_efficiency_trend_18_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6042_nasdaq_30m_hurst_variance_regime_3_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5997_ethusdt_5m_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5980_ethusdt_5m_comp_hurst_vari_vwap_volum_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6069_nasdaq_5m_gp_ema20_min2_max2_ret_16_w_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6051_nasdaq_30m_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6077_nasdaq_15m_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6015_ethusdt_5m_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6035_nasdaq_15m_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5945_ethusdt_5m_comp_kalman_eff_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6071_nasdaq_1h_hurst_variance_regime_4_72_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6072_nasdaq_5m_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6047_nasdaq_5m_comp_asymmetric_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6028_nasdaq_1h_hurst_variance_regime_4_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6003_ethusdt_15m_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6062_nasdaq_30m_hurst_variance_regime_4_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6052_nasdaq_1h_hurst_variance_regime_4_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5967_ethusdt_5m_comp_kalman_eff_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

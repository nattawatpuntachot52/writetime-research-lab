# Alpha_mining — Alpha Mining Daily Summary (2026-12-19)

- **Generated (UTC):** `2026-12-19T00:36:43Z`
- **Models Tested Today:** `171` (`ETHUSDT`: 80, `NASDAQ`: 57, `XAUUSD`: 34) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `6632`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=6632` trials = `0.825576`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-19 — 171 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_6462_xauusd_1d_kalman_efficiency_trend_40_3_0_55_3_30_lo` | XAUUSD | 1d | long_only | +5.6% | +0.9% | 19.7% | 0.14 | -0.16 | 0.48 | +12.2% | 11 | 27.3% | 1.34 | +93.3% |
| `alpha_6463_xauusd_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | XAUUSD | 4h | long_only | +5.8% | +1.1% | 8.9% | 0.24 | -0.27 | 0.99 | +10.5% | 73 | 56.2% | 1.18 | +103.5% |
| `alpha_6464_xauusd_1h_gp_ema20_min2_sub_volr_12_4_0_3_ls` | XAUUSD | 1h | long_short | -62.3% | -21.7% | 73.7% | -1.18 | -2.42 | 0.19 | +1.9% | 429 | 40.1% | 0.71 | +104.6% |
| `alpha_6465_xauusd_1d_comp_rsi_regime_impulse_ef_agree_so` | XAUUSD | 1d | short_only | -10.4% | -1.8% | 25.0% | -0.20 | -0.33 | -0.07 | -2.3% | 41 | 43.9% | 0.73 | +93.3% |
| `alpha_6466_xauusd_4h_asymmetric_semivariance_36_0_32_contrarian` | XAUUSD | 4h | long_only | -3.3% | -0.7% | 27.0% | 0.00 | 0.65 | -0.92 | -21.2% | 101 | 53.5% | 1.00 | +103.5% |
| `alpha_6467_xauusd_1h_liquidity_sweep_reversal_16_0_38_16_lo` | XAUUSD | 1h | long_only | -29.0% | -8.2% | 37.5% | -0.66 | -0.07 | -1.42 | -27.1% | 565 | 50.8% | 0.84 | +104.6% |
| `alpha_6468_xauusd_4h_kalman_efficiency_trend_28_3_0_55_3_30_ls` | XAUUSD | 4h | long_short | +5.0% | +1.0% | 20.5% | 0.14 | -0.03 | 0.37 | +8.1% | 89 | 36.0% | 1.11 | +103.5% |
| `alpha_6469_xauusd_1d_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 1d | short_only | +8.9% | +1.4% | 8.7% | 0.31 | -0.16 | 0.81 | +11.5% | 19 | 47.4% | 1.69 | +93.3% |
| `alpha_6470_xauusd_30m_gp_ema20_min2_max2_volr_12_0_5_lo` | XAUUSD | 30m | long_only | -0.1% | -0.0% | 0.1% | -0.58 | -0.69 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | +82.3% |
| `alpha_6471_xauusd_1d_hurst_variance_regime_6_72_0_16_1_8_ls` | XAUUSD | 1d | long_short | -21.9% | -4.0% | 24.3% | -0.32 | -0.55 | -0.03 | -2.7% | 110 | 44.5% | 0.80 | +93.3% |
| `alpha_6472_xauusd_30m_comp_kalman_eff_vwap_volum_dip_in_ls` | XAUUSD | 30m | long_short | -3.3% | -1.1% | 9.6% | -0.16 | -1.05 | 0.92 | +6.7% | 102 | 44.1% | 0.91 | +82.3% |
| `alpha_6473_xauusd_1h_kalman_efficiency_trend_28_3_0_25_3_30_so` | XAUUSD | 1h | short_only | -11.8% | -3.1% | 21.1% | -0.27 | -0.92 | 0.29 | +4.0% | 167 | 30.5% | 0.87 | +104.6% |
| `alpha_6474_xauusd_5m_gp_ema20_min2_max2_volr_12_0_5_lo` | XAUUSD | 5m | long_only | -1.3% | -0.9% | 6.0% | -0.30 | -0.14 | -0.75 | -0.8% | 62 | 35.5% | 0.86 | +10.2% |
| `alpha_6475_xauusd_4h_liquidity_sweep_reversal_60_0_28_10_lo` | XAUUSD | 4h | long_only | +4.9% | +1.0% | 10.6% | 0.20 | -0.35 | 1.23 | +12.0% | 98 | 49.0% | 1.14 | +103.5% |
| `alpha_6476_xauusd_1d_asymmetric_semivariance_36_0_42_contrarian` | XAUUSD | 1d | short_only | -41.0% | -8.4% | 50.6% | -0.55 | -0.95 | -0.11 | -7.1% | 17 | 35.3% | 0.29 | +93.3% |
| `alpha_6477_xauusd_15m_gp_ema20_min2_gt05_volr_8_3_0_3_ls` | XAUUSD | 15m | long_short | -42.9% | -20.3% | 43.3% | -2.06 | -2.16 | -1.88 | -15.8% | 599 | 33.2% | 0.65 | +58.6% |
| `alpha_6478_xauusd_4h_comp_rsi_regime_donchian_b_filter_so` | XAUUSD | 4h | short_only | -13.7% | -2.9% | 23.6% | -0.25 | -0.73 | 0.31 | +5.1% | 139 | 33.8% | 0.85 | +103.5% |
| `alpha_6479_xauusd_4h_hurst_variance_regime_6_36_0_12_1_6_lo` | XAUUSD | 4h | long_only | -33.4% | -7.8% | 37.0% | -0.82 | -0.70 | -1.05 | -18.4% | 514 | 42.2% | 0.77 | +103.5% |
| `alpha_6480_xauusd_1h_comp_rsi_regime_vwap_volum_filter_ls` | XAUUSD | 1h | long_short | -62.8% | -21.9% | 63.3% | -1.86 | -3.25 | -0.16 | -5.0% | 1,588 | 34.8% | 0.76 | +104.6% |
| `alpha_6481_xauusd_1d_liquidity_sweep_reversal_60_0_38_10_so` | XAUUSD | 1d | short_only | -35.1% | -7.0% | 48.0% | -0.57 | -0.55 | -0.70 | -22.3% | 27 | 33.3% | 0.30 | +93.3% |
| `alpha_6482_xauusd_4h_vwap_volume_dislocation_72_1_6_1_25_thrust` | XAUUSD | 4h | long_only | +10.2% | +2.0% | 11.3% | 0.27 | -0.28 | 1.14 | +19.2% | 206 | 47.1% | 1.15 | +103.5% |
| `alpha_6483_xauusd_1d_gp_ema20_min2_max2_volr_6_2_0_3_ls` | XAUUSD | 1d | long_short | +11.1% | +1.8% | 27.6% | 0.21 | -0.37 | 0.79 | +26.0% | 20 | 40.0% | 1.45 | +93.3% |
| `alpha_6484_xauusd_1h_kalman_efficiency_trend_28_3_0_4_3_30_so` | XAUUSD | 1h | short_only | -3.2% | -0.8% | 17.6% | -0.05 | -0.91 | 0.78 | +12.4% | 126 | 34.9% | 0.97 | +104.6% |
| `alpha_6485_xauusd_30m_comp_kalman_eff_vwap_volum_dip_in_lo` | XAUUSD | 30m | long_only | -2.8% | -1.0% | 5.7% | -0.23 | -0.73 | 0.45 | +2.0% | 58 | 41.4% | 0.87 | +82.3% |
| `alpha_6486_xauusd_4h_asymmetric_semivariance_24_0_42_contrarian` | XAUUSD | 4h | long_short | -15.3% | -3.3% | 31.3% | -0.14 | -0.00 | -0.34 | -12.8% | 331 | 55.9% | 0.94 | +103.5% |
| `alpha_6487_xauusd_1d_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 1d | short_only | +9.5% | +1.5% | 9.0% | 0.29 | -0.22 | 0.88 | +13.8% | 16 | 43.8% | 1.72 | +93.3% |
| `alpha_6488_xauusd_15m_gp_ema20_min2_max2_ret_4_vo_0_3_ls` | XAUUSD | 15m | long_short | -15.2% | -6.5% | 15.8% | -2.30 | -2.47 | -1.89 | -3.7% | 191 | 34.0% | 0.42 | +58.6% |
| `alpha_6489_xauusd_1h_liquidity_sweep_reversal_24_0_28_6_lo` | XAUUSD | 1h | long_only | -30.8% | -8.8% | 37.2% | -1.03 | -0.77 | -1.47 | -20.8% | 681 | 48.2% | 0.77 | +104.6% |
| `alpha_6490_xauusd_1d_hurst_variance_regime_6_72_0_2_2_0_ls` | XAUUSD | 1d | long_short | -30.7% | -5.9% | 34.5% | -0.62 | -0.59 | -0.70 | -15.1% | 91 | 41.8% | 0.65 | +93.3% |
| `alpha_6491_xauusd_4h_kalman_efficiency_trend_40_5_0_25_3_30_so` | XAUUSD | 4h | short_only | -20.6% | -4.5% | 33.8% | -0.40 | -0.27 | -0.59 | -14.2% | 60 | 30.0% | 0.69 | +103.5% |
| `alpha_6492_xauusd_5m_gp_ema20_min2_ret_16_sub_vo_0_5_lo` | XAUUSD | 5m | long_only | +0.4% | +0.2% | 0.1% | 1.16 | 0.00 | 2.13 | +0.4% | 1 | 100.0% | 999.00 | +10.2% |
| `alpha_6493_xauusd_1d_asymmetric_semivariance_60_0_22_contrarian` | XAUUSD | 1d | short_only | -31.9% | -6.2% | 53.7% | -0.31 | -0.27 | -0.41 | -21.7% | 19 | 57.9% | 0.46 | +93.3% |
| `alpha_6494_xauusd_4h_hurst_variance_regime_6_36_0_16_1_8_lo` | XAUUSD | 4h | long_only | -34.1% | -8.0% | 37.1% | -0.91 | -0.71 | -1.26 | -19.9% | 449 | 38.5% | 0.74 | +103.5% |
| `alpha_6495_xauusd_1h_comp_heiken_ma_donchian_b_filter_ls` | XAUUSD | 1h | long_short | -19.4% | -5.3% | 37.7% | -0.19 | -0.76 | 0.60 | +15.2% | 840 | 32.1% | 0.95 | +104.6% |
| `alpha_6496_ethusdt_4h_gp_ema20_min2_sub_ret_8_vol_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -63.2% |
| `alpha_6497_ethusdt_30m_kalman_efficiency_trend_40_3_0_4_3_30_so` | ETHUSDT | 30m | short_only | +9.6% | +3.1% | 40.6% | 0.25 | 0.44 | -0.17 | -9.1% | 183 | 36.6% | 1.10 | -37.9% |
| `alpha_6498_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_thrust` | ETHUSDT | 1h | short_only | -54.0% | -17.7% | 62.1% | -0.47 | -0.75 | 0.10 | -2.8% | 824 | 35.9% | 0.91 | +22.7% |
| `alpha_6499_ethusdt_1d_gp_ema20_min2_min2_vsurge_3_0_3_ls` | ETHUSDT | 1d | long_short | -70.7% | -18.5% | 77.4% | -0.41 | -0.44 | -0.35 | -22.1% | 16 | 56.2% | 0.44 | +125.1% |
| `alpha_6500_ethusdt_5m_comp_rsi_regime_vwap_volum_dip_in_lo` | ETHUSDT | 5m | long_only | -3.7% | -2.5% | 3.8% | -2.43 | -2.75 | -1.51 | -0.6% | 11 | 9.1% | 0.02 | -40.5% |
| `alpha_6501_ethusdt_15m_kalman_efficiency_trend_28_5_0_4_3_30_so` | ETHUSDT | 15m | short_only | +118.0% | +37.2% | 33.1% | 1.03 | 1.16 | 0.68 | +12.7% | 451 | 34.6% | 1.26 | -58.2% |
| `alpha_6502_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_thrus` | ETHUSDT | 30m | long_only | -55.8% | -23.8% | 57.8% | -1.27 | -1.31 | -1.16 | -19.2% | 788 | 39.5% | 0.81 | -37.9% |
| `alpha_6503_ethusdt_30m_asymmetric_semivariance_36_0_22_contraria` | ETHUSDT | 30m | long_short | -96.3% | -66.4% | 97.6% | -1.63 | -1.47 | -2.04 | -68.3% | 1,386 | 61.0% | 0.78 | -37.9% |
| `alpha_6504_ethusdt_15m_liquidity_sweep_reversal_16_0_28_16_so` | ETHUSDT | 15m | short_only | -86.0% | -55.0% | 88.0% | -1.61 | -1.84 | -0.94 | -23.0% | 1,646 | 49.9% | 0.82 | -58.2% |
| `alpha_6505_ethusdt_1h_gp_ema20_min2_gt05_ret_32_s_0_3_ls` | ETHUSDT | 1h | long_short | -30.9% | -8.9% | 42.8% | -0.14 | -0.01 | -0.40 | -21.5% | 293 | 45.0% | 0.95 | +22.7% |
| `alpha_6506_ethusdt_4h_hurst_variance_regime_4_72_0_2_2_0_so` | ETHUSDT | 4h | short_only | -75.4% | -24.5% | 77.2% | -1.30 | -1.15 | -1.69 | -39.7% | 302 | 40.1% | 0.60 | -63.2% |
| `alpha_6507_ethusdt_15m_comp_heiken_ma_impulse_ef_agree_lo` | ETHUSDT | 15m | long_only | -63.3% | -33.5% | 66.5% | -1.24 | -1.53 | -0.45 | -10.8% | 1,434 | 38.3% | 0.86 | -58.2% |
| `alpha_6508_ethusdt_5m_gp_ema20_min2_sub_ret_4_wic_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -40.5% |
| `alpha_6509_ethusdt_1h_kalman_efficiency_trend_28_3_0_55_3_30_lo` | ETHUSDT | 1h | long_only | +9.3% | +2.3% | 30.7% | 0.21 | 0.59 | -0.70 | -22.2% | 138 | 35.5% | 1.12 | +22.7% |
| `alpha_6510_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 4h | short_only | -20.5% | -4.5% | 37.5% | -0.38 | -0.21 | -1.23 | -11.0% | 28 | 57.1% | 0.64 | -63.2% |
| `alpha_6511_ethusdt_30m_liquidity_sweep_reversal_60_0_38_6_ls` | ETHUSDT | 30m | long_short | -79.1% | -40.6% | 80.4% | -1.51 | -1.58 | -1.32 | -31.1% | 1,144 | 51.9% | 0.78 | -37.9% |
| `alpha_6512_ethusdt_1h_hurst_variance_regime_8_72_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -91.7% | -46.3% | 92.4% | -1.72 | -1.02 | -3.16 | -76.5% | 1,142 | 40.6% | 0.71 | +22.7% |
| `alpha_6513_ethusdt_30m_comp_hurst_vari_impulse_ef_agree_so` | ETHUSDT | 30m | short_only | -40.9% | -16.0% | 45.9% | -1.09 | -0.83 | -1.75 | -20.8% | 679 | 33.7% | 0.80 | -37.9% |
| `alpha_6514_ethusdt_15m_gp_ema20_min2_ltm05_ret_8_s_0_3_ls` | ETHUSDT | 15m | long_short | -43.7% | -20.8% | 59.2% | -0.56 | -0.06 | -2.43 | -34.8% | 541 | 40.3% | 0.90 | -58.2% |
| `alpha_6515_ethusdt_30m_asymmetric_semivariance_36_0_32_contraria` | ETHUSDT | 30m | long_short | -90.8% | -54.7% | 94.3% | -1.19 | -1.09 | -1.49 | -53.7% | 1,165 | 59.9% | 0.82 | -37.9% |
| `alpha_6516_ethusdt_15m_kalman_efficiency_trend_28_5_0_55_3_30_so` | ETHUSDT | 15m | short_only | +67.8% | +23.4% | 39.5% | 0.77 | 0.98 | 0.15 | +0.1% | 382 | 34.8% | 1.20 | -58.2% |
| `alpha_6517_ethusdt_30m_hurst_variance_regime_4_36_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -94.1% | -61.0% | 94.9% | -3.01 | -2.76 | -3.58 | -64.9% | 2,239 | 38.2% | 0.70 | -37.9% |
| `alpha_6518_ethusdt_5m_comp_rsi_regime_donchian_b_filter_ls` | ETHUSDT | 5m | long_short | -99.5% | -97.1% | 99.6% | -6.21 | -6.54 | -5.45 | -74.6% | 4,579 | 25.7% | 0.69 | -40.5% |
| `alpha_6519_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust` | ETHUSDT | 1h | short_only | -60.5% | -20.8% | 62.7% | -0.98 | -1.45 | 0.09 | -0.5% | 530 | 37.4% | 0.79 | +22.7% |
| `alpha_6520_ethusdt_1d_gp_ema20_min2_ret_16_sub_fu_0_3_ls` | ETHUSDT | 1d | long_short | +41.0% | +5.9% | 73.0% | 0.34 | -0.09 | 1.59 | +138.1% | 26 | 53.9% | 1.56 | +125.1% |
| `alpha_6521_ethusdt_15m_liquidity_sweep_reversal_16_0_28_10_lo` | ETHUSDT | 15m | long_only | -93.2% | -66.5% | 93.5% | -2.61 | -2.71 | -2.35 | -47.0% | 1,913 | 50.4% | 0.75 | -58.2% |
| `alpha_6522_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 4h | short_only | -24.1% | -5.4% | 39.1% | -0.42 | -0.33 | -0.81 | -9.0% | 28 | 60.7% | 0.68 | -63.2% |
| `alpha_6523_ethusdt_4h_hurst_variance_regime_4_96_0_12_1_6_so` | ETHUSDT | 4h | short_only | -87.1% | -33.7% | 88.1% | -1.43 | -1.32 | -1.72 | -48.4% | 495 | 38.2% | 0.62 | -63.2% |
| `alpha_6524_ethusdt_30m_gp_ema20_min2_sub_fundz_9_r_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -37.9% |
| `alpha_6525_ethusdt_1h_kalman_efficiency_trend_28_5_0_25_3_30_lo` | ETHUSDT | 1h | long_only | +36.7% | +8.1% | 50.1% | 0.39 | 0.97 | -1.00 | -37.9% | 244 | 32.0% | 1.17 | +22.7% |
| `alpha_6526_ethusdt_30m_liquidity_sweep_reversal_60_0_38_10_ls` | ETHUSDT | 30m | long_short | -80.8% | -42.2% | 82.3% | -1.32 | -1.52 | -0.83 | -25.9% | 1,002 | 52.2% | 0.80 | -37.9% |
| `alpha_6527_ethusdt_15m_comp_rsi_regime_donchian_b_filter_so` | ETHUSDT | 15m | short_only | -50.1% | -24.6% | 71.3% | -0.49 | -0.28 | -1.16 | -27.2% | 1,217 | 33.0% | 0.93 | -58.2% |
| `alpha_6528_ethusdt_5m_gp_ema20_min2_wick_4_zs24_r_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -40.5% |
| `alpha_6529_ethusdt_1h_hurst_variance_regime_4_48_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -99.4% | -71.7% | 99.5% | -2.82 | -3.14 | -2.20 | -73.7% | 3,324 | 39.2% | 0.72 | +22.7% |
| `alpha_6530_ethusdt_30m_kalman_efficiency_trend_40_3_0_55_3_30_so` | ETHUSDT | 30m | short_only | +16.8% | +5.3% | 37.2% | 0.32 | 0.69 | -0.42 | -15.8% | 135 | 39.3% | 1.15 | -37.9% |
| `alpha_6531_ethusdt_4h_gp_ema20_min2_sub_volr_8_32_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -63.2% |
| `alpha_6532_ethusdt_5m_comp_rsi_regime_impulse_ef_agree_ls` | ETHUSDT | 5m | long_short | -99.8% | -98.7% | 99.8% | -9.62 | -9.63 | -9.59 | -85.6% | 6,245 | 28.1% | 0.62 | -40.5% |
| `alpha_6533_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_thrus` | ETHUSDT | 30m | long_short | -78.6% | -40.1% | 80.1% | -1.50 | -1.77 | -0.79 | -21.1% | 1,565 | 38.8% | 0.83 | -37.9% |
| `alpha_6534_ethusdt_30m_asymmetric_semivariance_24_0_42_contraria` | ETHUSDT | 30m | long_only | -76.9% | -38.6% | 85.1% | -1.03 | -0.81 | -1.65 | -43.7% | 739 | 55.8% | 0.80 | -37.9% |
| `alpha_6535_ethusdt_15m_liquidity_sweep_reversal_16_0_38_6_so` | ETHUSDT | 15m | short_only | -93.4% | -66.9% | 94.0% | -3.48 | -3.73 | -2.84 | -38.6% | 2,116 | 45.6% | 0.67 | -58.2% |
| `alpha_6536_ethusdt_1d_gp_ema20_min2_ltm05_volr_6_0_3_ls` | ETHUSDT | 1d | long_short | -14.7% | -2.6% | 73.1% | 0.19 | -0.09 | 1.00 | +79.3% | 30 | 53.3% | 1.30 | +125.1% |
| `alpha_6537_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust` | ETHUSDT | 1h | short_only | -46.2% | -14.4% | 55.1% | -0.45 | -0.66 | 0.05 | -2.7% | 512 | 35.0% | 0.90 | +22.7% |
| `alpha_6538_ethusdt_4h_hurst_variance_regime_4_96_0_16_1_8_so` | ETHUSDT | 4h | short_only | -71.6% | -22.3% | 71.7% | -1.09 | -0.84 | -1.68 | -43.1% | 351 | 37.9% | 0.67 | -63.2% |
| `alpha_6539_ethusdt_15m_kalman_efficiency_trend_12_8_0_55_3_30_ls` | ETHUSDT | 15m | long_short | -10.8% | -4.5% | 52.6% | 0.20 | 0.28 | -0.04 | -9.7% | 1,567 | 32.9% | 1.02 | -58.2% |
| `alpha_6540_ethusdt_30m_comp_heiken_ma_impulse_ef_agree_so` | ETHUSDT | 30m | short_only | -47.7% | -19.4% | 51.9% | -0.47 | -0.34 | -0.88 | -23.4% | 1,006 | 37.9% | 0.93 | -37.9% |
| `alpha_6541_ethusdt_1h_kalman_efficiency_trend_28_5_0_4_3_30_lo` | ETHUSDT | 1h | long_only | +38.2% | +8.4% | 55.6% | 0.41 | 0.79 | -0.55 | -23.1% | 201 | 33.3% | 1.20 | +22.7% |
| `alpha_6542_ethusdt_4h_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 4h | short_only | -58.2% | -16.0% | 65.1% | -0.77 | -0.90 | -0.43 | -13.5% | 154 | 49.4% | 0.70 | -63.2% |
| `alpha_6543_ethusdt_1h_hurst_variance_regime_8_72_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -84.9% | -37.7% | 86.2% | -1.44 | -0.87 | -2.59 | -66.4% | 981 | 41.0% | 0.73 | +22.7% |
| `alpha_6544_ethusdt_5m_gp_ema20_min2_ret_4_zs24_wi_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -40.5% |
| `alpha_6545_ethusdt_30m_asymmetric_semivariance_36_0_42_contraria` | ETHUSDT | 30m | long_short | -78.3% | -39.8% | 84.6% | -0.76 | -0.82 | -0.59 | -28.7% | 925 | 58.9% | 0.87 | -37.9% |
| `alpha_6546_ethusdt_15m_comp_hurst_vari_liquidity_dip_in_ls` | ETHUSDT | 15m | long_short | -96.5% | -74.4% | 96.6% | -2.81 | -3.03 | -2.25 | -53.0% | 2,697 | 50.2% | 0.75 | -58.2% |
| `alpha_6547_ethusdt_30m_liquidity_sweep_reversal_40_0_28_10_so` | ETHUSDT | 30m | short_only | -88.3% | -51.0% | 88.6% | -2.04 | -1.87 | -2.61 | -47.9% | 724 | 50.0% | 0.63 | -37.9% |
| `alpha_6548_ethusdt_1h_gp_ema20_min2_fundz_9_sub_w_0_3_ls` | ETHUSDT | 1h | long_short | -86.6% | -39.5% | 92.4% | -0.58 | -1.29 | 0.97 | +61.1% | 350 | 46.9% | 0.79 | +22.7% |
| `alpha_6549_ethusdt_5m_comp_rsi_regime_donchian_b_filter_lo` | ETHUSDT | 5m | long_only | -90.9% | -80.4% | 92.6% | -4.12 | -4.28 | -3.74 | -48.4% | 2,269 | 26.4% | 0.70 | -40.5% |
| `alpha_6550_ethusdt_15m_liquidity_sweep_reversal_16_0_28_16_lo` | ETHUSDT | 15m | long_only | -94.2% | -68.5% | 94.6% | -2.34 | -2.54 | -1.83 | -44.4% | 1,634 | 51.3% | 0.76 | -58.2% |
| `alpha_6551_ethusdt_4h_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 4h | short_only | -60.3% | -16.9% | 70.8% | -0.65 | -0.94 | 0.14 | +1.2% | 129 | 54.3% | 0.73 | -63.2% |
| `alpha_6552_ethusdt_30m_hurst_variance_regime_4_48_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -97.7% | -71.5% | 97.9% | -3.25 | -3.35 | -3.01 | -66.7% | 2,952 | 40.8% | 0.70 | -37.9% |
| `alpha_6553_ethusdt_1d_gp_ema20_min2_ema20_ret_32_0_3_ls` | ETHUSDT | 1d | long_short | +105.2% | +12.7% | 69.7% | 0.49 | 0.30 | 1.05 | +103.0% | 30 | 56.7% | 1.76 | +125.1% |
| `alpha_6554_ethusdt_15m_kalman_efficiency_trend_28_8_0_25_3_30_so` | ETHUSDT | 15m | short_only | +98.9% | +32.2% | 35.4% | 0.87 | 0.87 | 0.90 | +20.6% | 601 | 31.1% | 1.19 | -58.2% |
| `alpha_6555_ethusdt_4h_hurst_variance_regime_4_96_0_2_2_0_so` | ETHUSDT | 4h | short_only | -49.2% | -12.7% | 55.6% | -0.69 | -0.42 | -1.36 | -30.6% | 226 | 38.9% | 0.72 | -63.2% |
| `alpha_6556_ethusdt_30m_kalman_efficiency_trend_40_8_0_55_3_30_ls` | ETHUSDT | 30m | long_short | -69.7% | -32.8% | 74.0% | -0.54 | -0.77 | 0.05 | -7.4% | 477 | 31.2% | 0.89 | -37.9% |
| `alpha_6557_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 1h | short_only | -16.3% | -4.4% | 23.2% | -0.22 | -0.45 | 0.22 | +2.8% | 245 | 42.9% | 0.92 | +22.7% |
| `alpha_6558_ethusdt_4h_gp_ema20_min2_mul_fundz_21_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -63.2% |
| `alpha_6559_ethusdt_5m_comp_asymmetric_liquidity_dip_in_ls` | ETHUSDT | 5m | long_short | -78.4% | -64.6% | 80.5% | -4.10 | -4.00 | -4.37 | -37.2% | 1,788 | 43.0% | 0.71 | -40.5% |
| `alpha_6560_ethusdt_30m_asymmetric_semivariance_36_0_22_contraria` | ETHUSDT | 30m | long_only | -76.2% | -37.9% | 87.3% | -0.86 | -0.52 | -1.78 | -51.2% | 649 | 57.0% | 0.81 | -37.9% |
| `alpha_6561_ethusdt_15m_gp_ema20_min2_fundz_9_volr_0_3_ls` | ETHUSDT | 15m | long_short | -65.0% | -34.7% | 70.9% | -0.89 | -0.91 | -0.86 | -20.4% | 1,155 | 44.9% | 0.88 | -58.2% |
| `alpha_6562_ethusdt_1h_kalman_efficiency_trend_28_5_0_55_3_30_lo` | ETHUSDT | 1h | long_only | +21.1% | +4.9% | 43.0% | 0.31 | 0.90 | -1.18 | -36.3% | 169 | 33.7% | 1.16 | +22.7% |
| `alpha_6563_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_thrus` | ETHUSDT | 30m | long_short | -72.4% | -34.8% | 73.4% | -0.95 | -1.11 | -0.52 | -18.9% | 1,499 | 35.8% | 0.89 | -37.9% |
| `alpha_6564_ethusdt_15m_liquidity_sweep_reversal_16_0_38_10_so` | ETHUSDT | 15m | short_only | -92.8% | -65.6% | 93.3% | -2.81 | -3.06 | -2.11 | -35.6% | 1,796 | 46.5% | 0.71 | -58.2% |
| `alpha_6565_ethusdt_1h_hurst_variance_regime_8_96_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -88.5% | -41.8% | 89.5% | -1.37 | -0.87 | -2.41 | -69.5% | 1,248 | 42.0% | 0.77 | +22.7% |
| `alpha_6566_ethusdt_15m_comp_asymmetric_liquidity_dip_in_so` | ETHUSDT | 15m | short_only | -51.3% | -25.3% | 55.1% | -1.42 | -1.57 | -0.97 | -10.5% | 537 | 41.5% | 0.76 | -58.2% |
| `alpha_6567_ethusdt_30m_liquidity_sweep_reversal_60_0_38_16_ls` | ETHUSDT | 30m | long_short | -79.7% | -41.1% | 81.9% | -1.03 | -1.27 | -0.41 | -19.2% | 879 | 54.7% | 0.83 | -37.9% |
| `alpha_6568_ethusdt_1d_gp_ema20_volr_12_48_0_3_ls` | ETHUSDT | 1d | long_short | -74.9% | -20.6% | 77.5% | -0.57 | -0.68 | 0.00 | +0.0% | 4 | 0.0% | 0.00 | +125.1% |
| `alpha_6569_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 4h | short_only | -50.7% | -13.2% | 54.6% | -0.84 | -0.85 | -0.83 | -15.1% | 74 | 40.5% | 0.56 | -63.2% |
| `alpha_6570_ethusdt_5m_gp_ema20_min2_diff4_ret_4_r_0_5_lo` | ETHUSDT | 5m | long_only | -2.4% | -1.6% | 2.7% | -1.19 | -1.32 | -1.51 | -1.5% | 3 | 0.0% | 0.00 | -40.5% |
| `alpha_6571_ethusdt_4h_hurst_variance_regime_6_36_0_12_1_6_so` | ETHUSDT | 4h | short_only | -84.8% | -31.5% | 89.6% | -0.92 | -1.15 | -0.33 | -21.7% | 597 | 42.9% | 0.77 | -63.2% |
| `alpha_6572_ethusdt_30m_asymmetric_semivariance_36_0_32_contraria` | ETHUSDT | 30m | long_only | -51.9% | -21.6% | 75.7% | -0.40 | -0.17 | -1.08 | -32.2% | 573 | 58.3% | 0.91 | -37.9% |
| `alpha_6573_ethusdt_5m_comp_asymmetric_ibs_revers_dip_in_ls` | ETHUSDT | 5m | long_short | -100.0% | -100.0% | 100.0% | -24.00 | -22.83 | -27.60 | -98.1% | 14,271 | 34.5% | 0.42 | -40.5% |
| `alpha_6574_ethusdt_1h_kalman_efficiency_trend_28_8_0_25_3_30_lo` | ETHUSDT | 1h | long_only | +49.2% | +10.5% | 50.8% | 0.45 | 0.89 | -0.60 | -28.3% | 258 | 33.7% | 1.20 | +22.7% |
| `alpha_6575_ethusdt_15m_kalman_efficiency_trend_28_8_0_4_3_30_so` | ETHUSDT | 15m | short_only | +168.7% | +49.4% | 32.0% | 1.20 | 1.30 | 0.94 | +20.4% | 494 | 32.8% | 1.30 | -58.2% |
| `alpha_6576_nasdaq_4h_gp_ema20_min2_ret_16_sub_re_0_45_so` | NASDAQ | 4h | short_only | -6.2% | -8.8% | 13.3% | -0.49 | -1.94 | 1.19 | +5.4% | 16 | 37.5% | 0.61 | +12.6% |
| `alpha_6577_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | NASDAQ | 1h | short_only | -0.7% | -1.1% | 5.8% | -0.07 | -0.61 | 0.71 | +1.6% | 38 | 42.1% | 0.97 | +12.4% |
| `alpha_6578_nasdaq_1d_gp_ema20_min2_fundz_42_neg_0_35_so` | NASDAQ | 1d | short_only | +10.4% | +15.2% | 11.5% | 0.82 | -0.02 | 1.91 | +11.1% | 1 | 100.0% | 999.00 | +12.8% |
| `alpha_6579_nasdaq_15m_liquidity_sweep_reversal_16_0_28_16_so` | NASDAQ | 15m | short_only | -40.0% | -51.8% | 44.0% | -4.54 | -7.31 | -0.25 | -1.4% | 438 | 39.3% | 0.56 | +12.6% |
| `alpha_6580_nasdaq_30m_kalman_efficiency_trend_40_3_0_25_3_30_so` | NASDAQ | 30m | short_only | -10.5% | -14.7% | 12.4% | -1.10 | -1.79 | -0.10 | -0.7% | 65 | 32.3% | 0.68 | +12.4% |
| `alpha_6581_nasdaq_4h_comp_rsi_regime_liquidity_dip_in_lo` | NASDAQ | 4h | long_only | -2.4% | -3.4% | 3.0% | -1.16 | 0.54 | -3.43 | -2.9% | 8 | 37.5% | 0.45 | +12.6% |
| `alpha_6582_nasdaq_30m_asymmetric_semivariance_36_0_32_contrarian` | NASDAQ | 30m | long_short | -26.2% | -35.1% | 31.5% | -2.30 | -2.33 | -2.32 | -10.8% | 294 | 48.3% | 0.71 | +12.4% |
| `alpha_6583_nasdaq_1h_hurst_variance_regime_6_36_0_2_2_0_ls` | NASDAQ | 1h | long_short | -45.6% | -58.1% | 46.7% | -5.47 | -4.96 | -6.57 | -23.4% | 487 | 30.4% | 0.49 | +12.4% |
| `alpha_6584_nasdaq_5m_gp_ema20_min2_ema20_wick_4_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +12.5% |
| `alpha_6585_nasdaq_15m_kalman_efficiency_trend_18_8_0_55_3_30_so` | NASDAQ | 15m | short_only | -27.4% | -36.7% | 27.5% | -2.76 | -4.27 | -0.73 | -3.7% | 189 | 25.4% | 0.58 | +12.6% |
| `alpha_6586_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 30m | long_short | -33.2% | -43.8% | 34.6% | -4.64 | -5.65 | -2.69 | -7.5% | 343 | 34.7% | 0.56 | +12.4% |
| `alpha_6587_nasdaq_4h_hurst_variance_regime_4_48_0_12_1_6_so` | NASDAQ | 4h | short_only | -9.4% | -13.2% | 16.5% | -1.14 | -3.17 | 2.32 | +6.9% | 104 | 36.5% | 0.76 | +12.6% |
| `alpha_6588_nasdaq_5m_comp_asymmetric_vwap_volum_dip_in_lo` | NASDAQ | 5m | long_only | -8.4% | -11.8% | 10.5% | -2.60 | -4.38 | 0.22 | +0.2% | 140 | 28.6% | 0.59 | +12.5% |
| `alpha_6589_nasdaq_1h_gp_ema20_min2_sub_vsurge_36_0_3_ls` | NASDAQ | 1h | long_short | -22.8% | -30.9% | 26.0% | -1.94 | -3.17 | 0.05 | -0.3% | 193 | 40.4% | 0.73 | +12.4% |
| `alpha_6590_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 4h | long_only | -4.1% | -5.9% | 11.4% | -0.63 | 0.36 | -1.85 | -5.1% | 15 | 46.7% | 0.72 | +12.6% |
| `alpha_6591_nasdaq_15m_liquidity_sweep_reversal_16_0_38_6_so` | NASDAQ | 15m | short_only | -44.0% | -56.2% | 44.7% | -7.95 | -9.78 | -4.40 | -10.0% | 566 | 26.3% | 0.37 | +12.6% |
| `alpha_6592_nasdaq_30m_comp_heiken_ma_ibs_revers_dip_in_ls` | NASDAQ | 30m | long_short | -82.0% | -91.3% | 82.3% | -15.91 | -18.42 | -13.48 | -44.0% | 1,648 | 32.4% | 0.35 | +12.4% |
| `alpha_6593_nasdaq_4h_kalman_efficiency_trend_28_3_0_4_3_30_lo` | NASDAQ | 4h | long_only | +4.1% | +5.8% | 6.0% | 0.61 | 1.55 | -1.74 | -3.5% | 11 | 54.5% | 1.52 | +12.6% |
| `alpha_6594_nasdaq_15m_gp_ema20_min2_diff4_wick_1_0_3_ls` | NASDAQ | 15m | long_short | -9.4% | -13.1% | 10.8% | -1.92 | -2.83 | -0.42 | -0.9% | 139 | 26.6% | 0.65 | +12.6% |
| `alpha_6595_nasdaq_1h_comp_hurst_vari_ibs_revers_dip_in_so` | NASDAQ | 1h | short_only | -19.6% | -26.8% | 23.5% | -2.91 | -3.66 | -1.75 | -4.8% | 305 | 35.4% | 0.62 | +12.4% |
| `alpha_6596_nasdaq_30m_hurst_variance_regime_4_48_0_2_2_0_lo` | NASDAQ | 30m | long_only | -42.0% | -54.0% | 43.1% | -7.25 | -7.57 | -7.44 | -20.2% | 451 | 30.4% | 0.37 | +12.4% |
| `alpha_6597_nasdaq_30m_asymmetric_semivariance_36_0_42_contrarian` | NASDAQ | 30m | long_short | -13.4% | -18.6% | 20.4% | -1.11 | -0.75 | -1.75 | -7.9% | 255 | 52.9% | 0.84 | +12.4% |
| `alpha_6598_nasdaq_1h_kalman_efficiency_trend_18_8_0_4_3_30_lo` | NASDAQ | 1h | long_only | +1.5% | +2.2% | 13.4% | 0.23 | 1.01 | -1.17 | -4.2% | 59 | 44.1% | 1.08 | +12.4% |
| `alpha_6599_nasdaq_1d_gp_ema20_min2_sub_eff_8_wic_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +12.8% |
| `alpha_6600_nasdaq_15m_comp_kalman_eff_ibs_revers_dip_in_so` | NASDAQ | 15m | short_only | -64.1% | -76.8% | 64.1% | -13.83 | -17.63 | -9.52 | -24.8% | 1,036 | 27.4% | 0.30 | +12.6% |
| `alpha_6601_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 1h | short_only | -2.8% | -3.9% | 9.1% | -0.30 | -1.35 | 1.45 | +4.1% | 101 | 42.6% | 0.93 | +12.4% |
| `alpha_6602_nasdaq_4h_hurst_variance_regime_4_48_0_16_1_8_so` | NASDAQ | 4h | short_only | -5.5% | -7.7% | 12.8% | -0.71 | -2.26 | 1.92 | +5.1% | 86 | 37.2% | 0.83 | +12.6% |
| `alpha_6603_nasdaq_30m_gp_ema20_min2_ltm05_volr_12_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +12.4% |
| `alpha_6604_nasdaq_15m_liquidity_sweep_reversal_16_0_28_16_ls` | NASDAQ | 15m | long_short | -60.0% | -72.9% | 62.3% | -6.38 | -8.78 | -3.31 | -17.5% | 908 | 40.0% | 0.58 | +12.6% |
| `alpha_6605_nasdaq_5m_comp_rsi_regime_donchian_b_filter_ls` | NASDAQ | 5m | long_short | -91.4% | -97.0% | 91.6% | -15.94 | -18.04 | -12.45 | -49.1% | 2,333 | 19.9% | 0.39 | +12.5% |
| `alpha_6606_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 4h | long_only | -1.7% | -2.3% | 5.1% | -0.40 | 1.51 | -1.51 | -3.1% | 8 | 62.5% | 0.57 | +12.6% |
| `alpha_6607_nasdaq_1h_hurst_variance_regime_6_48_0_12_1_6_ls` | NASDAQ | 1h | long_short | -51.4% | -64.3% | 51.6% | -5.26 | -4.02 | -7.69 | -31.4% | 599 | 34.4% | 0.54 | +12.4% |
| `alpha_6608_nasdaq_15m_kalman_efficiency_trend_28_3_0_25_3_30_so` | NASDAQ | 15m | short_only | -30.6% | -40.6% | 32.4% | -3.28 | -5.39 | -0.44 | -2.3% | 168 | 22.6% | 0.50 | +12.6% |
| `alpha_6609_nasdaq_5m_gp_ema20_min2_ema8_wick_12_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +12.5% |
| `alpha_6610_nasdaq_30m_asymmetric_semivariance_60_0_22_contrarian` | NASDAQ | 30m | long_short | -14.8% | -20.4% | 22.0% | -1.11 | -1.23 | -0.91 | -4.8% | 218 | 51.8% | 0.81 | +12.4% |
| `alpha_6611_nasdaq_4h_kalman_efficiency_trend_28_3_0_55_3_30_lo` | NASDAQ | 4h | long_only | +5.0% | +7.1% | 5.1% | 0.88 | 1.82 | -2.07 | -2.8% | 9 | 55.6% | 2.09 | +12.6% |
| `alpha_6612_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 30m | long_short | -29.9% | -39.7% | 31.8% | -3.55 | -4.95 | -0.96 | -3.4% | 330 | 33.6% | 0.64 | +12.4% |
| `alpha_6613_nasdaq_4h_comp_hurst_vari_liquidity_dip_in_so` | NASDAQ | 4h | short_only | +2.0% | +2.9% | 13.5% | 0.30 | -1.94 | 3.65 | +12.0% | 28 | 50.0% | 1.15 | +12.6% |
| `alpha_6614_nasdaq_1d_gp_ema20_min2_mul_ret_16_vs_0_3_ls` | NASDAQ | 1d | long_short | -4.7% | -6.7% | 10.1% | -0.38 | -1.63 | 0.60 | +2.5% | 3 | 33.3% | 0.49 | +12.8% |
| `alpha_6615_nasdaq_15m_liquidity_sweep_reversal_16_0_38_10_so` | NASDAQ | 15m | short_only | -40.2% | -52.0% | 41.8% | -5.55 | -6.90 | -3.09 | -9.4% | 480 | 32.1% | 0.48 | +12.6% |
| `alpha_6616_nasdaq_30m_hurst_variance_regime_4_72_0_12_1_6_lo` | NASDAQ | 30m | long_only | -47.6% | -60.2% | 48.3% | -7.04 | -6.41 | -8.40 | -23.3% | 608 | 32.4% | 0.43 | +12.4% |
| `alpha_6617_nasdaq_1h_kalman_efficiency_trend_18_8_0_55_3_30_lo` | NASDAQ | 1h | long_only | -3.5% | -5.0% | 15.4% | -0.33 | 0.34 | -1.72 | -5.1% | 57 | 40.4% | 0.90 | +12.4% |
| `alpha_6618_nasdaq_1h_comp_heiken_ma_liquidity_dip_in_so` | NASDAQ | 1h | short_only | -1.2% | -1.7% | 4.1% | -0.23 | -0.10 | -0.53 | -0.7% | 40 | 30.0% | 0.88 | +12.4% |
| `alpha_6619_nasdaq_30m_kalman_efficiency_trend_40_3_0_4_3_30_so` | NASDAQ | 30m | short_only | -13.0% | -18.0% | 13.0% | -1.54 | -1.95 | -1.15 | -4.3% | 53 | 32.1% | 0.56 | +12.4% |
| `alpha_6620_nasdaq_4h_gp_ema20_min2_sub_volr_12_4_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +12.6% |
| `alpha_6621_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 1h | short_only | -2.5% | -3.6% | 10.7% | -0.19 | -1.73 | 2.12 | +8.0% | 84 | 42.9% | 0.95 | +12.4% |
| `alpha_6622_nasdaq_5m_comp_rsi_regime_impulse_ef_agree_ls` | NASDAQ | 5m | long_short | -96.8% | -99.3% | 96.8% | -27.76 | -30.59 | -23.37 | -64.5% | 3,196 | 18.5% | 0.27 | +12.5% |
| `alpha_6623_nasdaq_30m_asymmetric_semivariance_60_0_32_contrarian` | NASDAQ | 30m | long_short | -4.1% | -5.8% | 8.9% | -0.26 | -0.61 | 0.33 | +1.0% | 174 | 54.0% | 0.95 | +12.4% |
| `alpha_6624_nasdaq_4h_hurst_variance_regime_4_48_0_2_2_0_so` | NASDAQ | 4h | short_only | -11.7% | -16.2% | 13.5% | -1.77 | -2.95 | -0.18 | -0.7% | 77 | 35.1% | 0.60 | +12.6% |
| `alpha_6625_nasdaq_15m_gp_ema20_tanh_min2_volr_12_0_3_ls` | NASDAQ | 15m | long_short | -42.3% | -54.4% | 42.9% | -4.73 | -6.23 | -2.00 | -7.9% | 314 | 36.3% | 0.51 | +12.6% |
| `alpha_6626_nasdaq_15m_comp_rsi_regime_liquidity_dip_in_lo` | NASDAQ | 15m | long_only | -14.1% | -19.4% | 18.6% | -3.15 | -6.81 | 0.41 | +0.8% | 177 | 30.5% | 0.50 | +12.6% |
| `alpha_6627_nasdaq_1h_hurst_variance_regime_6_48_0_16_1_8_ls` | NASDAQ | 1h | long_short | -48.4% | -61.1% | 48.9% | -5.30 | -4.73 | -6.52 | -26.5% | 513 | 31.4% | 0.51 | +12.4% |
| `alpha_6628_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 4h | long_only | -3.4% | -4.9% | 7.1% | -0.72 | 0.69 | -2.11 | -4.7% | 8 | 50.0% | 0.52 | +12.6% |
| `alpha_6629_nasdaq_15m_liquidity_sweep_reversal_16_0_38_16_so` | NASDAQ | 15m | short_only | -38.8% | -50.4% | 41.7% | -4.61 | -6.98 | -1.08 | -4.5% | 408 | 39.0% | 0.53 | +12.6% |
| `alpha_6630_nasdaq_5m_gp_ema20_min2_fundz_9_sub_w_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +12.5% |
| `alpha_6631_nasdaq_15m_kalman_efficiency_trend_28_3_0_4_3_30_so` | NASDAQ | 15m | short_only | -16.2% | -22.3% | 23.2% | -1.82 | -4.39 | 1.55 | +5.7% | 123 | 26.0% | 0.66 | +12.6% |
| `alpha_6632_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 30m | long_short | -8.6% | -12.0% | 14.1% | -1.73 | -3.95 | 1.58 | +3.0% | 152 | 37.5% | 0.73 | +12.4% |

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

- `alpha_6613_nasdaq_4h_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_6492_xauusd_5m_gp_ema20_min2_ret_16_sub_vo_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6578_nasdaq_1d_gp_ema20_min2_fundz_42_neg_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_6520_ethusdt_1d_gp_ema20_min2_ret_16_sub_fu_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_6576_nasdaq_4h_gp_ema20_min2_ret_16_sub_re_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_6553_ethusdt_1d_gp_ema20_min2_ema20_ret_32_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6536_ethusdt_1d_gp_ema20_min2_ltm05_volr_6_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6548_ethusdt_1h_gp_ema20_min2_fundz_9_sub_w_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6487_xauusd_1d_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_6469_xauusd_1d_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_6483_xauusd_1d_gp_ema20_min2_max2_volr_6_2_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6614_nasdaq_1d_gp_ema20_min2_mul_ret_16_vs_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_6462_xauusd_1d_kalman_efficiency_trend_40_3_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_6464_xauusd_1h_gp_ema20_min2_sub_volr_12_4_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6551_ethusdt_4h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_6498_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_6519_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_6556_ethusdt_30m_kalman_efficiency_trend_40_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_6589_nasdaq_1h_gp_ema20_min2_sub_vsurge_36_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_6537_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_6496_ethusdt_4h_gp_ema20_min2_sub_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6508_ethusdt_5m_gp_ema20_min2_sub_ret_4_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6524_ethusdt_30m_gp_ema20_min2_sub_fundz_9_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6528_ethusdt_5m_gp_ema20_min2_wick_4_zs24_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6531_ethusdt_4h_gp_ema20_min2_sub_volr_8_32_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6544_ethusdt_5m_gp_ema20_min2_ret_4_zs24_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6558_ethusdt_4h_gp_ema20_min2_mul_fundz_21_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6584_nasdaq_5m_gp_ema20_min2_ema20_wick_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6599_nasdaq_1d_gp_ema20_min2_sub_eff_8_wic_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6603_nasdaq_30m_gp_ema20_min2_ltm05_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6609_nasdaq_5m_gp_ema20_min2_ema8_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6620_nasdaq_4h_gp_ema20_min2_sub_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6630_nasdaq_5m_gp_ema20_min2_fundz_9_sub_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6470_xauusd_30m_gp_ema20_min2_max2_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6568_ethusdt_1d_gp_ema20_volr_12_48_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6471_xauusd_1d_hurst_variance_regime_6_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6539_ethusdt_15m_kalman_efficiency_trend_12_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6465_xauusd_1d_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6580_nasdaq_30m_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6476_xauusd_1d_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6480_xauusd_1h_comp_rsi_regime_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6497_ethusdt_30m_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6624_nasdaq_4h_hurst_variance_regime_4_48_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6579_nasdaq_15m_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6571_ethusdt_4h_hurst_variance_regime_6_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6486_xauusd_4h_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6499_ethusdt_1d_gp_ema20_min2_min2_vsurge_3_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6505_ethusdt_1h_gp_ema20_min2_gt05_ret_32_s_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6493_xauusd_1d_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6567_ethusdt_30m_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6530_ethusdt_30m_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6594_nasdaq_15m_gp_ema20_min2_diff4_wick_1_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6542_ethusdt_4h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6608_nasdaq_15m_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6507_ethusdt_15m_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6563_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6618_nasdaq_1h_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6541_ethusdt_1h_kalman_efficiency_trend_28_5_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6545_ethusdt_30m_asymmetric_semivariance_36_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6491_xauusd_4h_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6574_ethusdt_1h_kalman_efficiency_trend_28_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6509_ethusdt_1h_kalman_efficiency_trend_28_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6490_xauusd_1d_hurst_variance_regime_6_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6481_xauusd_1d_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6585_nasdaq_15m_kalman_efficiency_trend_18_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6474_xauusd_5m_gp_ema20_min2_max2_volr_12_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6533_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6522_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6526_ethusdt_30m_liquidity_sweep_reversal_60_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6569_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6561_ethusdt_15m_gp_ema20_min2_fundz_9_volr_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6540_ethusdt_30m_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6610_nasdaq_30m_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6466_xauusd_4h_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6504_ethusdt_15m_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6612_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6566_ethusdt_15m_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6525_ethusdt_1h_kalman_efficiency_trend_28_5_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6479_xauusd_4h_hurst_variance_regime_6_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6572_ethusdt_30m_asymmetric_semivariance_36_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6629_nasdaq_15m_liquidity_sweep_reversal_16_0_38_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6619_nasdaq_30m_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6502_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6527_ethusdt_15m_comp_rsi_regime_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6598_nasdaq_1h_kalman_efficiency_trend_18_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6562_ethusdt_1h_kalman_efficiency_trend_28_5_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6510_ethusdt_4h_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6494_xauusd_4h_hurst_variance_regime_6_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6511_ethusdt_30m_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6555_ethusdt_4h_hurst_variance_regime_4_96_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6467_xauusd_1h_liquidity_sweep_reversal_16_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6489_xauusd_1h_liquidity_sweep_reversal_24_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6515_ethusdt_30m_asymmetric_semivariance_36_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6570_ethusdt_5m_gp_ema20_min2_diff4_ret_4_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6500_ethusdt_5m_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6606_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6534_ethusdt_30m_asymmetric_semivariance_24_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6538_ethusdt_4h_hurst_variance_regime_4_96_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6506_ethusdt_4h_hurst_variance_regime_4_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6617_nasdaq_1h_kalman_efficiency_trend_18_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6523_ethusdt_4h_hurst_variance_regime_4_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6593_nasdaq_4h_kalman_efficiency_trend_28_3_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6513_ethusdt_30m_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6595_nasdaq_1h_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6597_nasdaq_30m_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6560_ethusdt_30m_asymmetric_semivariance_36_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6550_ethusdt_15m_liquidity_sweep_reversal_16_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6590_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6477_xauusd_15m_gp_ema20_min2_gt05_volr_8_3_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6488_xauusd_15m_gp_ema20_min2_max2_ret_4_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6625_nasdaq_15m_gp_ema20_tanh_min2_volr_12_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6503_ethusdt_30m_asymmetric_semivariance_36_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6611_nasdaq_4h_kalman_efficiency_trend_28_3_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6628_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6564_ethusdt_15m_liquidity_sweep_reversal_16_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6529_ethusdt_1h_hurst_variance_regime_4_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6546_ethusdt_15m_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6582_nasdaq_30m_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6521_ethusdt_15m_liquidity_sweep_reversal_16_0_28_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6565_ethusdt_1h_hurst_variance_regime_8_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6514_ethusdt_15m_gp_ema20_min2_ltm05_ret_8_s_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6543_ethusdt_1h_hurst_variance_regime_8_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6547_ethusdt_30m_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6586_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6535_ethusdt_15m_liquidity_sweep_reversal_16_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6552_ethusdt_30m_hurst_variance_regime_4_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6615_nasdaq_15m_liquidity_sweep_reversal_16_0_38_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6512_ethusdt_1h_hurst_variance_regime_8_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6604_nasdaq_15m_liquidity_sweep_reversal_16_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6581_nasdaq_4h_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6517_ethusdt_30m_hurst_variance_regime_4_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6549_ethusdt_5m_comp_rsi_regime_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6559_ethusdt_5m_comp_asymmetric_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6591_nasdaq_15m_liquidity_sweep_reversal_16_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6518_ethusdt_5m_comp_rsi_regime_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6627_nasdaq_1h_hurst_variance_regime_6_48_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6583_nasdaq_1h_hurst_variance_regime_6_36_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6596_nasdaq_30m_hurst_variance_regime_4_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6607_nasdaq_1h_hurst_variance_regime_6_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6616_nasdaq_30m_hurst_variance_regime_4_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6600_nasdaq_15m_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6532_ethusdt_5m_comp_rsi_regime_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6605_nasdaq_5m_comp_rsi_regime_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6592_nasdaq_30m_comp_heiken_ma_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6622_nasdaq_5m_comp_rsi_regime_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_6573_ethusdt_5m_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

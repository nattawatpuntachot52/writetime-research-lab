# Alpha_mining — Alpha Mining Daily Summary (2026-12-15)

- **Generated (UTC):** `2026-12-15T10:03:34Z`
- **Models Tested Today:** `494` (`ETHUSDT`: 240, `NASDAQ`: 168, `XAUUSD`: 86) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `5023`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=5023` trials = `0.881202`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-15 — 494 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_4530_xauusd_1d_kalman_efficiency_trend_18_8_0_55_3_30_lo` | XAUUSD | 1d | long_only | +59.7% | +8.1% | 17.0% | 0.66 | 0.42 | 1.02 | +37.3% | 18 | 61.1% | 3.48 | +98.7% |
| `alpha_4531_xauusd_4h_gp_ema20_min2_min2_eff_32_r_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +108.7% |
| `alpha_4532_xauusd_1d_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 1d | long_short | +49.3% | +6.9% | 11.2% | 0.73 | 0.35 | 1.25 | +36.5% | 39 | 61.5% | 2.54 | +98.7% |
| `alpha_4533_xauusd_4h_asymmetric_semivariance_36_0_22_momentum_lo` | XAUUSD | 4h | long_only | +73.6% | +11.7% | 17.3% | 0.86 | 1.20 | 0.45 | +10.4% | 129 | 42.6% | 1.80 | +108.7% |
| `alpha_4534_xauusd_1h_comp_asymmetric_vwap_volum_dip_in_ls` | XAUUSD | 1h | long_short | -9.6% | -2.5% | 13.7% | -0.51 | -0.59 | -0.41 | -3.3% | 154 | 39.0% | 0.78 | +107.9% |
| `alpha_4535_xauusd_30m_gp_ema20_sub_gt05_wick_1_mi_0_5_lo` | XAUUSD | 30m | long_only | -13.9% | -4.8% | 22.3% | -0.64 | 0.18 | -1.50 | -15.1% | 76 | 54.0% | 0.66 | +86.9% |
| `alpha_4536_xauusd_4h_kalman_efficiency_trend_18_8_0_55_3_30_so` | XAUUSD | 4h | short_only | -0.8% | -0.2% | 27.0% | 0.03 | 0.03 | 0.03 | -0.8% | 71 | 40.9% | 1.01 | +108.7% |
| `alpha_4537_xauusd_1d_hurst_variance_regime_8_72_0_12_1_6_lo` | XAUUSD | 1d | long_only | +13.4% | +2.1% | 14.6% | 0.28 | -0.07 | 0.70 | +16.4% | 57 | 50.9% | 1.32 | +98.7% |
| `alpha_4538_xauusd_1d_comp_asymmetric_liquidity_dip_in_so` | XAUUSD | 1d | short_only | -1.6% | -0.3% | 11.7% | -0.04 | -0.13 | 0.16 | +1.1% | 15 | 46.7% | 0.92 | +98.7% |
| `alpha_4539_xauusd_4h_vwap_volume_dislocation_20_1_6_1_25_thrust` | XAUUSD | 4h | long_short | +28.1% | +5.1% | 20.5% | 0.43 | 0.35 | 0.58 | +14.8% | 512 | 42.6% | 1.13 | +108.7% |
| `alpha_4540_xauusd_1h_kalman_efficiency_trend_12_3_0_4_3_30_so` | XAUUSD | 1h | short_only | -23.4% | -6.5% | 30.4% | -0.53 | -1.11 | -0.19 | -5.8% | 248 | 28.2% | 0.78 | +107.9% |
| `alpha_4541_xauusd_15m_gp_ema20_min2_add_volr_8_32_0_3_ls` | XAUUSD | 15m | long_short | -40.0% | -18.8% | 40.4% | -1.74 | -2.57 | -0.56 | -6.8% | 696 | 37.2% | 0.73 | +60.9% |
| `alpha_4542_xauusd_4h_liquidity_sweep_reversal_40_0_28_10_lo` | XAUUSD | 4h | long_only | +6.5% | +1.3% | 10.7% | 0.24 | -0.35 | 1.36 | +14.8% | 130 | 52.3% | 1.15 | +108.7% |
| `alpha_4543_xauusd_1d_asymmetric_semivariance_60_0_32_contrarian` | XAUUSD | 1d | long_short | -23.2% | -4.3% | 47.0% | -0.16 | -0.34 | -0.01 | -6.8% | 27 | 48.1% | 0.73 | +98.7% |
| `alpha_4544_xauusd_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_4545_xauusd_1d_liquidity_sweep_reversal_24_0_38_16_so` | XAUUSD | 1d | short_only | -58.4% | -13.6% | 64.8% | -0.95 | -0.96 | -1.06 | -35.4% | 35 | 25.7% | 0.24 | +98.7% |
| `alpha_4546_xauusd_4h_comp_kalman_eff_vwap_volum_dip_in_so` | XAUUSD | 4h | short_only | -6.7% | -1.4% | 6.9% | -0.66 | -0.65 | -0.69 | -2.6% | 9 | 11.1% | 0.12 | +108.7% |
| `alpha_4547_xauusd_4h_hurst_variance_regime_4_48_0_2_2_0_lo` | XAUUSD | 4h | long_only | -35.7% | -8.5% | 38.5% | -1.21 | -1.36 | -1.11 | -15.2% | 364 | 38.2% | 0.63 | +108.7% |
| `alpha_4548_xauusd_1h_gp_ema20_min2_eff_32_sub_re_0_3_ls` | XAUUSD | 1h | long_short | -27.8% | -7.8% | 33.0% | -0.73 | -1.24 | -0.52 | -11.5% | 204 | 39.2% | 0.73 | +107.9% |
| `alpha_4549_xauusd_1d_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 1d | long_short | +11.6% | +1.9% | 9.3% | 0.34 | -0.16 | 0.96 | +15.3% | 27 | 59.3% | 1.59 | +98.7% |
| `alpha_4550_xauusd_1h_kalman_efficiency_trend_12_3_0_4_3_30_lo` | XAUUSD | 1h | long_only | +1.5% | +0.4% | 26.8% | 0.09 | -0.09 | 0.44 | +6.7% | 296 | 38.2% | 1.04 | +107.9% |
| `alpha_4551_xauusd_1h_comp_asymmetric_vwap_volum_dip_in_so` | XAUUSD | 1h | short_only | -5.8% | -1.5% | 7.1% | -0.41 | -0.13 | -0.99 | -4.5% | 76 | 43.4% | 0.75 | +107.9% |
| `alpha_4552_xauusd_4h_asymmetric_semivariance_36_0_22_momentum_so` | XAUUSD | 4h | short_only | -21.6% | -4.8% | 44.3% | -0.29 | -1.00 | 0.76 | +19.6% | 117 | 41.0% | 0.84 | +108.7% |
| `alpha_4553_xauusd_1d_hurst_variance_regime_8_72_0_16_1_8_lo` | XAUUSD | 1d | long_only | +0.8% | +0.1% | 22.1% | 0.06 | 0.10 | 0.01 | -0.9% | 47 | 46.8% | 1.05 | +98.7% |
| `alpha_4554_xauusd_30m_gp_ema20_min2_max2_ret_8_vo_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +86.9% |
| `alpha_4555_xauusd_4h_liquidity_sweep_reversal_24_0_28_10_ls` | XAUUSD | 4h | long_short | -30.8% | -7.1% | 49.4% | -0.50 | -0.23 | -0.97 | -22.6% | 404 | 50.5% | 0.84 | +108.7% |
| `alpha_4556_xauusd_1d_kalman_efficiency_trend_12_8_0_55_3_30_so` | XAUUSD | 1d | short_only | -3.1% | -0.5% | 21.2% | -0.02 | -0.34 | 0.41 | +7.9% | 19 | 47.4% | 0.92 | +98.7% |
| `alpha_4557_xauusd_15m_gp_ema20_min2_sub_ret_8_wic_0_3_ls` | XAUUSD | 15m | long_short | -73.9% | -42.0% | 75.8% | -2.48 | -3.53 | -0.39 | -8.3% | 1,857 | 32.8% | 0.73 | +60.9% |
| `alpha_4558_xauusd_4h_vwap_volume_dislocation_20_1_6_1_25_thrust` | XAUUSD | 4h | short_only | +7.0% | +1.4% | 15.9% | 0.21 | -0.19 | 0.68 | +11.6% | 259 | 44.8% | 1.09 | +108.7% |
| `alpha_4559_xauusd_1d_asymmetric_semivariance_60_0_42_contrarian` | XAUUSD | 1d | long_short | -3.5% | -0.6% | 35.0% | 0.04 | -0.21 | 0.28 | +7.3% | 22 | 54.5% | 1.02 | +98.7% |
| `alpha_4560_xauusd_5m_gp_ema20_min2_mul_vsurge_12_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_4561_xauusd_1d_comp_asymmetric_ibs_revers_dip_in_so` | XAUUSD | 1d | short_only | +5.6% | +0.9% | 16.6% | 0.16 | 0.02 | 0.35 | +5.7% | 76 | 60.5% | 1.17 | +98.7% |
| `alpha_4562_xauusd_4h_hurst_variance_regime_4_72_0_12_1_6_lo` | XAUUSD | 4h | long_only | -28.9% | -6.6% | 31.1% | -0.82 | -0.84 | -0.86 | -13.2% | 471 | 41.4% | 0.74 | +108.7% |
| `alpha_4563_xauusd_1d_liquidity_sweep_reversal_40_0_28_16_ls` | XAUUSD | 1d | long_short | -65.2% | -16.1% | 68.9% | -1.02 | -0.80 | -1.40 | -47.1% | 45 | 33.3% | 0.30 | +98.7% |
| `alpha_4564_xauusd_4h_kalman_efficiency_trend_28_3_0_25_3_30_so` | XAUUSD | 4h | short_only | -4.0% | -0.8% | 19.9% | -0.04 | -0.03 | -0.06 | -2.5% | 63 | 41.3% | 0.95 | +108.7% |
| `alpha_4565_xauusd_1h_comp_asymmetric_vwap_volum_dip_in_lo` | XAUUSD | 1h | long_only | -4.1% | -1.0% | 8.5% | -0.30 | -0.86 | 0.24 | +1.3% | 78 | 34.6% | 0.81 | +107.9% |
| `alpha_4566_ethusdt_4h_gp_ema20_min2_ret_32_sub_fu_0_5_lo` | ETHUSDT | 4h | long_only | +14.0% | +2.7% | 10.0% | 0.31 | 0.23 | 0.45 | +7.4% | 10 | 70.0% | 2.36 | -63.4% |
| `alpha_4567_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 1h | long_only | -19.0% | -5.1% | 35.0% | -0.32 | -0.20 | -0.61 | -10.1% | 283 | 40.3% | 0.90 | +15.4% |
| `alpha_4568_ethusdt_30m_kalman_efficiency_trend_18_5_0_25_3_30_so` | ETHUSDT | 30m | short_only | -45.7% | -18.3% | 56.8% | -0.33 | -0.65 | 0.43 | +8.8% | 509 | 30.6% | 0.93 | -37.5% |
| `alpha_4569_ethusdt_4h_comp_asymmetric_ibs_revers_dip_in_so` | ETHUSDT | 4h | short_only | -38.7% | -9.3% | 73.0% | -0.10 | -0.29 | 0.36 | +10.3% | 440 | 50.2% | 0.96 | -63.4% |
| `alpha_4570_ethusdt_1d_gp_ema20_mul_sub_ret_8_volr_0_3_ls` | ETHUSDT | 1d | long_short | +1.4% | +0.2% | 19.2% | 0.07 | 0.09 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +130.4% |
| `alpha_4571_ethusdt_1h_asymmetric_semivariance_60_0_42_momentum_l` | ETHUSDT | 1h | long_only | -35.3% | -10.3% | 62.4% | -0.13 | 0.57 | -1.76 | -55.9% | 175 | 33.7% | 0.93 | +15.4% |
| `alpha_4572_ethusdt_4h_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 4h | short_only | +10.8% | +2.1% | 50.7% | 0.23 | 0.12 | 0.50 | +17.8% | 151 | 43.0% | 1.13 | -63.4% |
| `alpha_4573_ethusdt_15m_comp_kalman_eff_impulse_ef_agree_ls` | ETHUSDT | 15m | long_short | -87.6% | -57.2% | 89.4% | -2.01 | -2.23 | -1.41 | -29.8% | 2,139 | 36.1% | 0.81 | -57.4% |
| `alpha_4574_ethusdt_5m_gp_ema20_min2_gt05_vsurge_2_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -33.9% |
| `alpha_4575_ethusdt_30m_liquidity_sweep_reversal_16_0_28_6_so` | ETHUSDT | 30m | short_only | -92.7% | -58.0% | 93.0% | -2.36 | -2.26 | -2.75 | -50.7% | 1,405 | 48.4% | 0.69 | -37.5% |
| `alpha_4576_ethusdt_1d_hurst_variance_regime_6_36_0_2_2_0_so` | ETHUSDT | 1d | short_only | -74.3% | -20.3% | 75.0% | -0.37 | -0.09 | -1.09 | -57.6% | 68 | 42.6% | 0.52 | +130.4% |
| `alpha_4577_ethusdt_1h_kalman_efficiency_trend_40_8_0_4_3_30_ls` | ETHUSDT | 1h | long_short | -3.0% | -0.7% | 56.2% | 0.22 | 0.33 | -0.02 | -15.2% | 349 | 29.8% | 1.08 | +15.4% |
| `alpha_4578_ethusdt_4h_kalman_efficiency_trend_28_5_0_4_3_30_so` | ETHUSDT | 4h | short_only | -19.6% | -4.3% | 70.7% | 0.07 | -0.00 | 0.26 | +4.0% | 72 | 33.3% | 1.03 | -63.4% |
| `alpha_4579_ethusdt_15m_gp_ema20_min2_add_wick_12_w_0_3_ls` | ETHUSDT | 15m | long_short | -62.5% | -32.9% | 68.0% | -0.98 | -0.61 | -2.20 | -37.4% | 896 | 43.0% | 0.86 | -57.4% |
| `alpha_4580_ethusdt_1h_liquidity_sweep_reversal_40_0_28_16_so` | ETHUSDT | 1h | short_only | -69.9% | -26.0% | 74.1% | -0.68 | -0.69 | -0.65 | -26.8% | 422 | 54.0% | 0.80 | +15.4% |
| `alpha_4581_ethusdt_30m_comp_hurst_vari_ibs_revers_dip_in_lo` | ETHUSDT | 30m | long_only | -90.0% | -53.5% | 90.8% | -2.73 | -2.20 | -4.12 | -61.3% | 2,037 | 48.5% | 0.70 | -37.5% |
| `alpha_4582_ethusdt_1d_vwap_volume_dislocation_32_1_6_1_25_absorp` | ETHUSDT | 1d | short_only | -71.9% | -19.1% | 79.2% | -0.57 | -0.57 | -0.60 | -24.8% | 22 | 36.4% | 0.34 | +130.4% |
| `alpha_4583_ethusdt_4h_hurst_variance_regime_6_36_0_16_1_8_ls` | ETHUSDT | 4h | long_short | -97.5% | -52.2% | 98.2% | -1.31 | -1.48 | -0.93 | -57.7% | 1,006 | 40.6% | 0.73 | -63.4% |
| `alpha_4584_ethusdt_30m_gp_ema20_min2_ltm05_vsurge_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -37.5% |
| `alpha_4585_ethusdt_1h_comp_hurst_vari_liquidity_dip_in_lo` | ETHUSDT | 1h | long_only | -61.4% | -21.2% | 68.4% | -0.66 | -0.27 | -1.47 | -47.0% | 558 | 51.8% | 0.82 | +15.4% |
| `alpha_4586_ethusdt_1h_asymmetric_semivariance_60_0_32_momentum_s` | ETHUSDT | 1h | short_only | +3.9% | +1.0% | 54.2% | 0.20 | 0.17 | 0.29 | +5.1% | 215 | 35.8% | 1.08 | +15.4% |
| `alpha_4587_ethusdt_30m_kalman_efficiency_trend_18_5_0_55_3_30_ls` | ETHUSDT | 30m | long_short | -62.0% | -27.5% | 69.2% | -0.40 | -0.36 | -0.51 | -26.6% | 701 | 31.2% | 0.93 | -37.5% |
| `alpha_4588_ethusdt_1h_hurst_variance_regime_4_72_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -93.7% | -50.0% | 94.0% | -2.22 | -2.24 | -2.20 | -61.8% | 1,453 | 38.4% | 0.66 | +15.4% |
| `alpha_4589_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 4h | short_only | +65.4% | +10.6% | 28.7% | 0.60 | 0.81 | 0.04 | -1.2% | 113 | 49.6% | 1.41 | -63.4% |
| `alpha_4590_ethusdt_5m_gp_ema20_min2_sub_ret_32_vs_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -33.9% |
| `alpha_4591_ethusdt_15m_comp_kalman_eff_ibs_revers_dip_in_ls` | ETHUSDT | 15m | long_short | -99.8% | -91.9% | 99.8% | -6.99 | -5.98 | -10.26 | -89.2% | 6,951 | 46.1% | 0.66 | -57.4% |
| `alpha_4592_ethusdt_30m_liquidity_sweep_reversal_16_0_28_6_lo` | ETHUSDT | 30m | long_only | -76.8% | -38.5% | 79.0% | -1.33 | -1.43 | -1.08 | -31.3% | 1,396 | 50.6% | 0.83 | -37.5% |
| `alpha_4593_ethusdt_1d_hurst_variance_regime_6_48_0_12_1_6_so` | ETHUSDT | 1d | short_only | -81.1% | -24.3% | 83.2% | -0.61 | -0.32 | -1.15 | -63.5% | 79 | 44.3% | 0.57 | +130.4% |
| `alpha_4594_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_thrust` | ETHUSDT | 1h | long_short | -72.7% | -27.7% | 76.8% | -0.52 | -0.44 | -0.70 | -40.8% | 1,642 | 35.8% | 0.93 | +15.4% |
| `alpha_4595_ethusdt_4h_kalman_efficiency_trend_28_5_0_55_3_30_so` | ETHUSDT | 4h | short_only | -29.9% | -6.9% | 68.4% | -0.01 | -0.16 | 0.36 | +10.2% | 64 | 37.5% | 0.95 | -63.4% |
| `alpha_4596_ethusdt_15m_gp_ema20_min2_volr_6_24_zs2_0_3_ls` | ETHUSDT | 15m | long_short | -65.9% | -35.4% | 84.7% | -0.34 | -0.56 | 0.31 | +1.8% | 1,001 | 44.3% | 0.95 | -57.4% |
| `alpha_4597_ethusdt_1d_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 1d | short_only | -31.8% | -6.2% | 32.9% | -0.28 | -0.21 | -0.60 | -13.0% | 11 | 27.3% | 0.25 | +130.4% |
| `alpha_4598_ethusdt_1h_liquidity_sweep_reversal_40_0_38_6_ls` | ETHUSDT | 1h | long_short | -71.4% | -26.9% | 74.4% | -0.88 | -1.14 | -0.25 | -13.0% | 977 | 53.6% | 0.85 | +15.4% |
| `alpha_4599_ethusdt_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | ETHUSDT | 4h | long_only | -69.8% | -21.3% | 70.0% | -0.90 | -0.87 | -0.99 | -31.2% | 528 | 53.0% | 0.78 | -63.4% |
| `alpha_4600_ethusdt_1d_gp_ema20_min2_volr_6_24_wic_0_35_so` | ETHUSDT | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +130.4% |
| `alpha_4601_ethusdt_4h_hurst_variance_regime_6_36_0_2_2_0_ls` | ETHUSDT | 4h | long_short | -95.6% | -46.5% | 96.5% | -1.23 | -1.19 | -1.32 | -65.7% | 858 | 41.1% | 0.74 | -63.4% |
| `alpha_4602_ethusdt_1h_asymmetric_semivariance_24_0_22_contrarian` | ETHUSDT | 1h | long_only | -25.7% | -7.2% | 81.4% | 0.08 | 0.68 | -1.20 | -58.2% | 612 | 57.8% | 1.02 | +15.4% |
| `alpha_4603_ethusdt_30m_comp_hurst_vari_vwap_volum_dip_in_ls` | ETHUSDT | 30m | long_short | -90.8% | -54.7% | 92.1% | -1.83 | -2.08 | -1.23 | -38.8% | 1,116 | 52.1% | 0.74 | -37.5% |
| `alpha_4604_ethusdt_1h_kalman_efficiency_trend_40_8_0_55_3_30_ls` | ETHUSDT | 1h | long_short | +48.5% | +10.4% | 44.9% | 0.44 | 0.70 | -0.09 | -17.3% | 298 | 31.2% | 1.16 | +15.4% |
| `alpha_4605_ethusdt_30m_liquidity_sweep_reversal_16_0_28_10_lo` | ETHUSDT | 30m | long_only | -78.9% | -40.4% | 81.3% | -1.14 | -1.02 | -1.44 | -40.7% | 1,197 | 52.2% | 0.83 | -37.5% |
| `alpha_4606_ethusdt_5m_gp_ema20_min2_ema20_wick_4_0_45_so` | ETHUSDT | 5m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -33.9% |
| `alpha_4607_ethusdt_15m_comp_kalman_eff_impulse_ef_agree_lo` | ETHUSDT | 15m | long_only | -62.9% | -33.2% | 66.3% | -1.50 | -1.83 | -0.61 | -11.0% | 1,043 | 36.2% | 0.80 | -57.4% |
| `alpha_4608_ethusdt_1d_hurst_variance_regime_6_48_0_16_1_8_so` | ETHUSDT | 1d | short_only | -80.2% | -23.7% | 83.1% | -0.65 | -0.15 | -1.52 | -71.5% | 67 | 44.8% | 0.54 | +130.4% |
| `alpha_4609_ethusdt_30m_kalman_efficiency_trend_18_8_0_25_3_30_ls` | ETHUSDT | 30m | long_short | -23.9% | -8.7% | 62.0% | 0.14 | 0.03 | 0.43 | +8.7% | 1,021 | 30.9% | 1.03 | -37.5% |
| `alpha_4610_ethusdt_4h_gp_ema20_min2_ret_32_sub_fu_0_5_lo` | ETHUSDT | 4h | long_only | -1.2% | -0.2% | 4.7% | -0.17 | -0.20 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | -63.4% |
| `alpha_4611_ethusdt_1d_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 1d | short_only | -40.4% | -8.3% | 41.5% | -0.34 | -0.27 | -0.69 | -15.7% | 11 | 27.3% | 0.34 | +130.4% |
| `alpha_4612_ethusdt_1h_hurst_variance_regime_4_72_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -89.8% | -43.5% | 89.8% | -2.13 | -1.81 | -2.77 | -62.8% | 1,121 | 38.3% | 0.64 | +15.4% |
| `alpha_4613_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 4h | short_only | +177.0% | +22.6% | 24.6% | 0.92 | 1.22 | 0.22 | +3.7% | 102 | 49.0% | 1.75 | -63.4% |
| `alpha_4614_ethusdt_1h_gp_ema20_min2_eff_8_mul_ret_0_3_ls` | ETHUSDT | 1h | long_short | -46.3% | -14.4% | 69.4% | -0.22 | -0.67 | 0.69 | +27.3% | 426 | 43.7% | 0.93 | +15.4% |
| `alpha_4615_ethusdt_4h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | ETHUSDT | 4h | long_only | +106.9% | +15.7% | 39.1% | 0.61 | 0.74 | 0.25 | +4.6% | 76 | 36.8% | 1.54 | -63.4% |
| `alpha_4616_ethusdt_1h_asymmetric_semivariance_60_0_42_momentum_s` | ETHUSDT | 1h | short_only | +31.8% | +7.2% | 48.0% | 0.37 | 0.31 | 0.52 | +14.8% | 165 | 40.6% | 1.19 | +15.4% |
| `alpha_4617_ethusdt_30m_liquidity_sweep_reversal_16_0_28_16_lo` | ETHUSDT | 30m | long_only | -82.3% | -43.7% | 85.6% | -1.05 | -0.89 | -1.48 | -46.0% | 1,006 | 53.1% | 0.84 | -37.5% |
| `alpha_4618_ethusdt_15m_comp_hurst_vari_vwap_volum_dip_in_ls` | ETHUSDT | 15m | long_short | -89.7% | -60.2% | 90.0% | -2.08 | -2.21 | -1.72 | -37.8% | 1,704 | 53.9% | 0.78 | -57.4% |
| `alpha_4619_ethusdt_30m_gp_min2_diff4_sub_wick_12_e_0_5_lo` | ETHUSDT | 30m | long_only | -23.2% | -8.4% | 25.7% | -1.03 | -0.73 | -1.83 | -11.8% | 207 | 50.2% | 0.65 | -37.5% |
| `alpha_4620_ethusdt_1h_liquidity_sweep_reversal_40_0_38_10_ls` | ETHUSDT | 1h | long_short | -71.4% | -26.9% | 77.7% | -0.70 | -0.84 | -0.38 | -20.3% | 874 | 54.6% | 0.87 | +15.4% |
| `alpha_4621_ethusdt_1d_hurst_variance_regime_6_48_0_2_2_0_so` | ETHUSDT | 1d | short_only | -63.2% | -15.4% | 65.5% | -0.57 | -0.26 | -1.12 | -48.3% | 57 | 36.8% | 0.57 | +130.4% |
| `alpha_4622_ethusdt_4h_comp_heiken_ma_liquidity_dip_in_ls` | ETHUSDT | 4h | long_short | +14.5% | +2.7% | 35.0% | 0.24 | 0.31 | -0.01 | -1.8% | 157 | 41.4% | 1.13 | -63.4% |
| `alpha_4623_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 1h | long_only | -30.4% | -8.7% | 44.9% | -0.47 | -0.40 | -0.67 | -12.5% | 275 | 38.2% | 0.86 | +15.4% |
| `alpha_4624_ethusdt_15m_gp_ema20_min2_mul_ret_8_vol_0_35_so` | ETHUSDT | 15m | short_only | +21.8% | +8.4% | 23.9% | 0.53 | 0.95 | -0.87 | -8.8% | 140 | 50.0% | 1.24 | -57.4% |
| `alpha_4625_ethusdt_30m_kalman_efficiency_trend_18_8_0_4_3_30_ls` | ETHUSDT | 30m | long_short | -57.4% | -24.7% | 69.9% | -0.21 | -0.28 | -0.04 | -12.4% | 886 | 31.0% | 0.96 | -37.5% |
| `alpha_4626_ethusdt_4h_hurst_variance_regime_6_48_0_12_1_6_ls` | ETHUSDT | 4h | long_short | -97.0% | -50.3% | 97.4% | -1.15 | -1.21 | -1.00 | -61.1% | 1,100 | 39.9% | 0.77 | -63.4% |
| `alpha_4627_ethusdt_1d_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 1d | short_only | -22.8% | -4.2% | 27.5% | -0.43 | -0.45 | -0.42 | -8.8% | 5 | 20.0% | 0.06 | +130.4% |
| `alpha_4628_ethusdt_5m_gp_ema20_wick_4_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -33.9% |
| `alpha_4629_ethusdt_30m_comp_rsi_regime_vwap_volum_dip_in_ls` | ETHUSDT | 30m | long_short | -4.4% | -1.5% | 5.4% | -1.26 | -1.48 | -0.69 | -0.7% | 8 | 12.5% | 0.13 | -37.5% |
| `alpha_4630_ethusdt_1h_asymmetric_semivariance_24_0_32_contrarian` | ETHUSDT | 1h | long_only | -60.3% | -20.6% | 84.4% | -0.34 | 0.23 | -1.56 | -61.4% | 565 | 59.3% | 0.90 | +15.4% |
| `alpha_4631_ethusdt_4h_kalman_efficiency_trend_28_8_0_25_3_30_so` | ETHUSDT | 4h | short_only | +9.9% | +1.9% | 65.3% | 0.25 | 0.12 | 0.55 | +22.9% | 82 | 45.1% | 1.19 | -63.4% |
| `alpha_4632_ethusdt_1h_comp_kalman_eff_vwap_volum_dip_in_so` | ETHUSDT | 1h | short_only | +14.5% | +3.5% | 18.3% | 0.39 | 0.70 | 0.10 | +0.6% | 46 | 45.6% | 1.38 | +15.4% |
| `alpha_4633_ethusdt_1d_gp_ema20_neg_ret_4_0_3_ls` | ETHUSDT | 1d | long_short | -90.5% | -32.5% | 92.3% | -0.27 | -0.12 | -0.79 | -62.3% | 48 | 47.9% | 0.58 | +130.4% |
| `alpha_4634_ethusdt_30m_liquidity_sweep_reversal_16_0_28_10_so` | ETHUSDT | 30m | short_only | -95.4% | -64.1% | 95.8% | -2.26 | -2.42 | -1.83 | -45.2% | 1,185 | 47.7% | 0.68 | -37.5% |
| `alpha_4635_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 4h | long_only | -78.0% | -26.1% | 82.3% | -1.19 | -1.56 | -0.17 | -7.9% | 76 | 46.0% | 0.39 | -63.4% |
| `alpha_4636_ethusdt_1h_kalman_efficiency_trend_12_5_0_55_3_30_lo` | ETHUSDT | 1h | long_only | -35.3% | -10.3% | 57.1% | -0.15 | 0.36 | -1.38 | -46.0% | 333 | 34.5% | 0.96 | +15.4% |
| `alpha_4637_ethusdt_1d_hurst_variance_regime_6_72_0_12_1_6_so` | ETHUSDT | 1d | short_only | -81.1% | -24.3% | 85.3% | -0.69 | -0.53 | -0.98 | -57.2% | 71 | 42.2% | 0.57 | +130.4% |
| `alpha_4638_ethusdt_15m_comp_hurst_vari_vwap_volum_filter_ls` | ETHUSDT | 15m | long_short | -69.0% | -37.9% | 72.1% | -2.32 | -2.36 | -2.29 | -23.5% | 1,241 | 32.5% | 0.74 | -57.4% |
| `alpha_4639_ethusdt_1h_liquidity_sweep_reversal_40_0_38_16_ls` | ETHUSDT | 1h | long_short | -74.2% | -28.7% | 81.3% | -0.58 | -0.42 | -0.93 | -45.5% | 747 | 54.6% | 0.88 | +15.4% |
| `alpha_4640_ethusdt_5m_gp_sub_ema20_ret_4_min2_ltm_0_5_lo` | ETHUSDT | 5m | long_only | -31.0% | -22.2% | 33.5% | -1.96 | -2.39 | -0.79 | -4.0% | 334 | 42.5% | 0.68 | -33.9% |
| `alpha_4641_ethusdt_4h_hurst_variance_regime_6_48_0_16_1_8_ls` | ETHUSDT | 4h | long_short | -96.3% | -48.4% | 97.1% | -1.24 | -1.20 | -1.34 | -67.0% | 915 | 40.0% | 0.74 | -63.4% |
| `alpha_4642_ethusdt_1d_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 1d | short_only | -27.6% | -5.3% | 31.9% | -0.39 | -0.39 | -0.41 | -8.9% | 5 | 20.0% | 0.00 | +130.4% |
| `alpha_4643_ethusdt_1h_asymmetric_semivariance_24_0_42_contrarian` | ETHUSDT | 1h | long_only | -45.1% | -14.0% | 79.8% | -0.18 | 0.42 | -1.48 | -57.0% | 499 | 59.3% | 0.95 | +15.4% |
| `alpha_4644_ethusdt_30m_kalman_efficiency_trend_18_8_0_55_3_30_ls` | ETHUSDT | 30m | long_short | -41.0% | -16.1% | 64.6% | -0.06 | 0.01 | -0.25 | -20.1% | 771 | 32.4% | 0.99 | -37.5% |
| `alpha_4645_ethusdt_15m_gp_ema20_min2_ema20_fundz_2_0_35_so` | ETHUSDT | 15m | short_only | -39.3% | -18.4% | 66.8% | -0.11 | 0.12 | -0.79 | -28.4% | 773 | 40.9% | 0.98 | -57.4% |
| `alpha_4646_nasdaq_1d_gp_ema20_min2_gt05_ret_32_l_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_4647_nasdaq_1h_liquidity_sweep_reversal_40_0_28_16_so` | NASDAQ | 1h | short_only | -9.8% | -13.9% | 19.5% | -1.02 | -3.05 | 2.54 | +8.5% | 83 | 42.2% | 0.78 | +9.0% |
| `alpha_4648_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 4h | short_only | -8.5% | -12.0% | 10.0% | -1.06 | -1.20 | -1.14 | -4.5% | 27 | 40.7% | 0.55 | +9.2% |
| `alpha_4649_nasdaq_4h_comp_kalman_eff_vwap_volum_dip_in_so` | NASDAQ | 4h | short_only | -1.1% | -1.6% | 2.0% | -1.07 | 0.00 | -1.95 | -1.1% | 2 | 50.0% | 0.20 | +9.2% |
| `alpha_4650_nasdaq_30m_kalman_efficiency_trend_28_5_0_55_3_30_ls` | NASDAQ | 30m | long_short | -14.7% | -20.5% | 21.6% | -1.19 | -0.56 | -2.53 | -9.8% | 135 | 34.1% | 0.76 | +9.0% |
| `alpha_4651_nasdaq_1h_asymmetric_semivariance_60_0_42_contrarian` | NASDAQ | 1h | long_short | -1.9% | -2.7% | 16.3% | -0.07 | 0.60 | -1.48 | -6.0% | 75 | 56.0% | 0.96 | +9.0% |
| `alpha_4652_nasdaq_5m_gp_ema20_min2_min2_ret_32_w_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_4653_nasdaq_30m_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 30m | short_only | -24.6% | -33.6% | 27.4% | -3.45 | -4.68 | -0.54 | -1.4% | 295 | 34.6% | 0.56 | +9.0% |
| `alpha_4654_nasdaq_4h_hurst_variance_regime_4_72_0_12_1_6_ls` | NASDAQ | 4h | long_short | -27.2% | -36.8% | 31.3% | -2.75 | -3.63 | -1.53 | -6.8% | 179 | 33.0% | 0.55 | +9.2% |
| `alpha_4655_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 1h | long_only | -14.3% | -20.0% | 18.4% | -2.02 | -1.25 | -3.43 | -8.9% | 120 | 35.8% | 0.64 | +9.0% |
| `alpha_4656_nasdaq_15m_comp_asymmetric_vwap_volum_filter_so` | NASDAQ | 15m | short_only | -37.7% | -49.6% | 37.8% | -6.11 | -7.40 | -3.89 | -10.1% | 343 | 24.2% | 0.44 | +9.2% |
| `alpha_4657_nasdaq_4h_gp_ema20_min2_neg_vsurge_36_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_4658_nasdaq_4h_kalman_efficiency_trend_28_5_0_25_3_30_so` | NASDAQ | 4h | short_only | -6.5% | -9.3% | 12.7% | -0.51 | -2.60 | 1.25 | +6.3% | 15 | 33.3% | 0.51 | +9.2% |
| `alpha_4659_nasdaq_1h_hurst_variance_regime_4_36_0_16_1_8_ls` | NASDAQ | 1h | long_short | -58.5% | -72.1% | 59.0% | -7.83 | -6.04 | -11.98 | -34.5% | 651 | 32.1% | 0.44 | +9.0% |
| `alpha_4660_nasdaq_15m_gp_ema20_min2_mul_ret_4_vsu_0_3_ls` | NASDAQ | 15m | long_short | -30.5% | -40.9% | 31.9% | -2.39 | -3.88 | -0.62 | -4.5% | 280 | 27.1% | 0.66 | +9.2% |
| `alpha_4661_nasdaq_30m_comp_asymmetric_liquidity_dip_in_so` | NASDAQ | 30m | short_only | -8.2% | -11.7% | 8.6% | -1.76 | -1.90 | -1.39 | -1.4% | 81 | 35.8% | 0.58 | +9.0% |
| `alpha_4662_nasdaq_1h_kalman_efficiency_trend_18_8_0_4_3_30_so` | NASDAQ | 1h | short_only | -6.6% | -9.4% | 10.2% | -0.62 | -0.37 | -1.09 | -3.9% | 52 | 28.9% | 0.74 | +9.0% |
| `alpha_4663_nasdaq_30m_gp_ema20_min2_ret_32_sub_wi_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.0% |
| `alpha_4664_nasdaq_1h_asymmetric_semivariance_24_0_42_contrarian` | NASDAQ | 1h | long_only | +7.3% | +10.7% | 12.3% | 0.67 | 2.15 | -1.88 | -8.3% | 81 | 59.3% | 1.23 | +9.0% |
| `alpha_4665_nasdaq_30m_liquidity_sweep_reversal_16_0_38_16_ls` | NASDAQ | 30m | long_short | -37.4% | -49.3% | 38.9% | -3.63 | -3.77 | -3.38 | -13.4% | 420 | 45.7% | 0.63 | +9.0% |
| `alpha_4666_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 4h | short_only | -7.4% | -10.6% | 9.6% | -0.89 | -1.13 | -0.78 | -3.1% | 21 | 33.3% | 0.65 | +9.2% |
| `alpha_4667_nasdaq_1d_gp_ema20_sub_gt05_ret_32_vo_0_3_ls` | NASDAQ | 1d | long_short | -4.2% | -6.0% | 8.1% | -0.55 | -0.31 | -1.13 | -2.4% | 2 | 0.0% | 0.00 | +9.4% |
| `alpha_4668_nasdaq_1h_comp_kalman_eff_vwap_volum_dip_in_so` | NASDAQ | 1h | short_only | -2.1% | -3.1% | 4.9% | -0.58 | 0.99 | -2.49 | -3.8% | 5 | 20.0% | 0.58 | +9.0% |
| `alpha_4669_nasdaq_4h_hurst_variance_regime_4_72_0_16_1_8_ls` | NASDAQ | 4h | long_short | -23.5% | -32.2% | 29.2% | -2.70 | -3.83 | -1.40 | -5.8% | 153 | 31.4% | 0.54 | +9.2% |
| `alpha_4670_nasdaq_15m_comp_asymmetric_vwap_volum_filter_lo` | NASDAQ | 15m | long_only | -34.9% | -46.3% | 37.1% | -6.65 | -6.98 | -6.33 | -14.0% | 407 | 28.0% | 0.41 | +9.2% |
| `alpha_4671_nasdaq_1h_liquidity_sweep_reversal_40_0_38_6_so` | NASDAQ | 1h | short_only | -9.7% | -13.7% | 13.6% | -1.33 | -3.05 | 1.07 | +3.0% | 114 | 40.4% | 0.71 | +9.0% |
| `alpha_4672_nasdaq_30m_kalman_efficiency_trend_28_8_0_25_3_30_ls` | NASDAQ | 30m | long_short | -10.4% | -14.7% | 19.4% | -0.69 | -0.23 | -1.73 | -7.5% | 174 | 33.3% | 0.86 | +9.0% |
| `alpha_4673_nasdaq_5m_gp_min2_diff4_sub_ret_8_eff_0_5_lo` | NASDAQ | 5m | long_only | -6.1% | -8.8% | 6.4% | -3.57 | -3.41 | -4.14 | -3.0% | 40 | 22.5% | 0.17 | +9.1% |
| `alpha_4674_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 1h | long_only | -10.0% | -14.1% | 12.5% | -2.29 | -1.90 | -3.11 | -4.4% | 87 | 34.5% | 0.60 | +9.0% |
| `alpha_4675_nasdaq_4h_kalman_efficiency_trend_28_5_0_4_3_30_so` | NASDAQ | 4h | short_only | -11.0% | -15.5% | 14.7% | -0.97 | -2.73 | 0.51 | +2.0% | 14 | 28.6% | 0.32 | +9.2% |
| `alpha_4676_nasdaq_1h_hurst_variance_regime_4_96_0_2_2_0_lo` | NASDAQ | 1h | long_only | -16.9% | -23.5% | 17.9% | -3.23 | -3.27 | -3.27 | -6.7% | 160 | 34.4% | 0.51 | +9.0% |
| `alpha_4677_nasdaq_15m_gp_ema20_min2_mul_fundz_42_0_3_ls` | NASDAQ | 15m | long_short | -14.3% | -20.0% | 21.8% | -1.44 | -2.88 | 1.87 | +5.6% | 177 | 41.8% | 0.74 | +9.2% |
| `alpha_4678_nasdaq_30m_comp_asymmetric_ibs_revers_dip_in_so` | NASDAQ | 30m | short_only | -49.4% | -62.7% | 49.7% | -9.58 | -9.85 | -9.64 | -22.8% | 562 | 31.1% | 0.34 | +9.0% |
| `alpha_4679_nasdaq_1h_asymmetric_semivariance_36_0_22_contrarian` | NASDAQ | 1h | long_only | -7.4% | -10.6% | 20.1% | -0.53 | 0.23 | -1.83 | -8.5% | 75 | 53.3% | 0.81 | +9.0% |
| `alpha_4680_nasdaq_30m_liquidity_sweep_reversal_24_0_28_6_ls` | NASDAQ | 30m | long_short | -28.6% | -38.6% | 31.2% | -2.96 | -3.40 | -2.03 | -7.1% | 535 | 38.1% | 0.70 | +9.0% |
| `alpha_4681_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 4h | short_only | +2.1% | +3.1% | 4.2% | 0.48 | 1.90 | -0.92 | -2.0% | 14 | 50.0% | 1.46 | +9.2% |
| `alpha_4682_nasdaq_1d_gp_ema20_min2_ema8_wick_1_r_0_3_ls` | NASDAQ | 1d | long_short | +1.3% | +1.8% | 9.7% | 0.19 | -1.37 | 1.39 | +7.5% | 2 | 50.0% | 1.30 | +9.4% |
| `alpha_4683_nasdaq_4h_comp_asymmetric_liquidity_dip_in_so` | NASDAQ | 4h | short_only | -3.7% | -5.3% | 6.3% | -0.40 | -0.90 | 0.11 | +0.1% | 8 | 50.0% | 0.63 | +9.2% |
| `alpha_4684_nasdaq_4h_hurst_variance_regime_4_72_0_2_2_0_ls` | NASDAQ | 4h | long_short | -19.7% | -27.3% | 25.8% | -2.55 | -3.58 | -1.05 | -3.6% | 126 | 31.8% | 0.53 | +9.2% |
| `alpha_4685_nasdaq_1h_kalman_efficiency_trend_18_8_0_55_3_30_so` | NASDAQ | 1h | short_only | -9.9% | -14.1% | 13.8% | -1.06 | -0.57 | -2.04 | -6.4% | 44 | 29.6% | 0.56 | +9.0% |
| `alpha_4686_nasdaq_15m_comp_asymmetric_vwap_volum_dip_in_lo` | NASDAQ | 15m | long_only | -1.1% | -1.6% | 5.8% | -0.19 | -3.74 | 1.66 | +4.1% | 60 | 28.3% | 0.91 | +9.2% |
| `alpha_4687_nasdaq_5m_gp_sub_ema20_ret_4_min2_ltm_0_5_lo` | NASDAQ | 5m | long_only | -0.9% | -1.3% | 2.4% | -0.52 | -0.89 | 0.69 | +0.3% | 44 | 29.6% | 0.83 | +9.1% |
| `alpha_4688_nasdaq_30m_kalman_efficiency_trend_28_8_0_4_3_30_ls` | NASDAQ | 30m | long_short | -17.3% | -24.1% | 25.0% | -1.30 | -0.48 | -3.09 | -12.8% | 160 | 33.8% | 0.75 | +9.0% |
| `alpha_4689_nasdaq_1h_liquidity_sweep_reversal_40_0_38_10_so` | NASDAQ | 1h | short_only | -7.7% | -11.0% | 17.5% | -0.82 | -3.12 | 2.95 | +10.0% | 99 | 46.5% | 0.82 | +9.0% |
| `alpha_4690_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 1h | long_only | -11.6% | -16.4% | 13.2% | -2.22 | -0.81 | -5.06 | -8.9% | 80 | 37.5% | 0.60 | +9.0% |
| `alpha_4691_nasdaq_30m_gp_ema20_mul_ret_8_wick_1_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.0% |
| `alpha_4692_nasdaq_1h_asymmetric_semivariance_24_0_32_contrarian` | NASDAQ | 1h | short_only | -1.4% | -2.0% | 13.1% | -0.02 | -1.26 | 2.28 | +9.8% | 103 | 42.7% | 0.99 | +9.0% |
| `alpha_4693_nasdaq_4h_hurst_variance_regime_4_96_0_12_1_6_ls` | NASDAQ | 4h | long_short | -23.1% | -31.7% | 28.7% | -2.50 | -4.01 | 0.20 | +0.4% | 157 | 33.8% | 0.59 | +9.2% |
| `alpha_4694_nasdaq_30m_liquidity_sweep_reversal_24_0_28_10_ls` | NASDAQ | 30m | long_short | -24.4% | -33.3% | 31.7% | -2.19 | -3.43 | 0.24 | +0.6% | 444 | 45.0% | 0.76 | +9.0% |
| `alpha_4695_nasdaq_15m_comp_asymmetric_vwap_volum_filter_ls` | NASDAQ | 15m | long_short | -59.4% | -73.0% | 60.5% | -8.79 | -9.84 | -7.08 | -22.7% | 750 | 26.3% | 0.42 | +9.2% |
| `alpha_4696_nasdaq_4h_kalman_efficiency_trend_28_5_0_55_3_30_so` | NASDAQ | 4h | short_only | -11.8% | -16.6% | 13.2% | -1.27 | -2.69 | 0.04 | -0.3% | 10 | 20.0% | 0.22 | +9.2% |
| `alpha_4697_nasdaq_1d_gp_ema20_min2_ret_4_sub_ret_0_35_so` | NASDAQ | 1d | short_only | -7.2% | -10.3% | 15.4% | -0.51 | -2.00 | 1.43 | +7.0% | 4 | 25.0% | 0.50 | +9.4% |
| `alpha_4698_nasdaq_1h_hurst_variance_regime_6_36_0_12_1_6_lo` | NASDAQ | 1h | long_only | -28.2% | -38.1% | 31.5% | -3.52 | -1.60 | -7.03 | -21.1% | 309 | 35.6% | 0.58 | +9.0% |
| `alpha_4699_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 4h | short_only | -0.7% | -1.0% | 7.5% | -0.07 | 0.79 | -1.01 | -2.8% | 13 | 38.5% | 0.96 | +9.2% |
| `alpha_4700_nasdaq_15m_gp_ema20_min2_fundz_42_ltm0_0_3_ls` | NASDAQ | 15m | long_short | -2.2% | -3.2% | 16.4% | -0.15 | -2.27 | 3.20 | +12.5% | 142 | 38.7% | 0.97 | +9.2% |
| `alpha_4701_xauusd_1d_kalman_efficiency_trend_28_3_0_25_3_30_lo` | XAUUSD | 1d | long_only | +32.7% | +4.8% | 21.5% | 0.44 | 0.57 | 0.31 | +7.1% | 18 | 55.6% | 2.36 | +98.7% |
| `alpha_4702_xauusd_4h_gp_ema20_min2_add_wick_12_w_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +108.7% |
| `alpha_4703_xauusd_1d_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 1d | long_short | -7.9% | -1.4% | 16.3% | -0.11 | -0.51 | 0.22 | +3.9% | 27 | 48.1% | 0.80 | +98.7% |
| `alpha_4704_xauusd_1h_comp_asymmetric_donchian_b_filter_lo` | XAUUSD | 1h | long_only | +14.7% | +3.5% | 26.9% | 0.32 | 0.08 | 0.76 | +14.3% | 321 | 41.7% | 1.13 | +107.9% |
| `alpha_4705_xauusd_4h_asymmetric_semivariance_36_0_32_momentum_ls` | XAUUSD | 4h | long_short | +19.2% | +3.6% | 28.3% | 0.30 | 0.06 | 0.66 | +19.3% | 228 | 44.3% | 1.15 | +108.7% |
| `alpha_4706_xauusd_1d_hurst_variance_regime_8_72_0_2_2_0_lo` | XAUUSD | 1d | long_only | -11.2% | -2.0% | 20.1% | -0.27 | 0.15 | -0.87 | -13.5% | 35 | 48.6% | 0.71 | +98.7% |
| `alpha_4707_xauusd_4h_kalman_efficiency_trend_28_3_0_4_3_30_so` | XAUUSD | 4h | short_only | -8.4% | -1.7% | 18.3% | -0.17 | -0.04 | -0.34 | -7.1% | 47 | 38.3% | 0.82 | +108.7% |
| `alpha_4708_xauusd_30m_gp_ema20_min2_neg_vsurge_20_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +86.9% |
| `alpha_4709_xauusd_4h_vwap_volume_dislocation_20_2_0_1_45_thrust` | XAUUSD | 4h | long_short | +28.8% | +5.2% | 8.3% | 0.59 | 0.18 | 1.17 | +24.3% | 342 | 49.4% | 1.24 | +108.7% |
| `alpha_4710_xauusd_1d_comp_hurst_vari_donchian_b_filter_so` | XAUUSD | 1d | short_only | -7.3% | -1.3% | 12.4% | -0.34 | 0.06 | -1.11 | -7.8% | 24 | 33.3% | 0.67 | +98.7% |
| `alpha_4711_xauusd_1h_kalman_efficiency_trend_12_3_0_55_3_30_so` | XAUUSD | 1h | short_only | -17.9% | -4.8% | 25.3% | -0.41 | -0.91 | -0.11 | -4.0% | 192 | 31.8% | 0.80 | +107.9% |
| `alpha_4712_xauusd_4h_liquidity_sweep_reversal_40_0_28_16_lo` | XAUUSD | 4h | long_only | +5.9% | +1.1% | 15.7% | 0.19 | -0.47 | 1.35 | +19.0% | 110 | 54.5% | 1.13 | +108.7% |
| `alpha_4713_xauusd_15m_gp_ema20_min2_sub_ret_8_wic_0_3_ls` | XAUUSD | 15m | long_short | -50.9% | -25.1% | 53.0% | -2.37 | -3.33 | -0.82 | -9.2% | 841 | 35.2% | 0.67 | +60.9% |
| `alpha_4714_xauusd_1d_asymmetric_semivariance_24_0_22_contrarian` | XAUUSD | 1d | long_only | +44.5% | +6.3% | 24.9% | 0.52 | 0.93 | -0.01 | -3.3% | 38 | 60.5% | 1.87 | +98.7% |
| `alpha_4715_xauusd_5m_gp_ema20_min2_sub_ret_8_vsu_0_45_so` | XAUUSD | 5m | short_only | -51.4% | -38.7% | 54.8% | -1.81 | -2.08 | -1.12 | -11.7% | 1,656 | 34.5% | 0.82 | +9.2% |
| `alpha_4716_xauusd_4h_comp_hurst_vari_impulse_ef_agree_ls` | XAUUSD | 4h | long_short | -19.2% | -4.2% | 23.4% | -0.61 | -1.12 | -0.02 | -1.0% | 293 | 36.9% | 0.77 | +108.7% |
| `alpha_4717_xauusd_1d_liquidity_sweep_reversal_40_0_28_6_so` | XAUUSD | 1d | short_only | -36.4% | -7.3% | 45.6% | -0.72 | -0.82 | -0.72 | -18.9% | 44 | 43.2% | 0.27 | +98.7% |
| `alpha_4718_xauusd_4h_hurst_variance_regime_4_72_0_16_1_8_lo` | XAUUSD | 4h | long_only | -20.1% | -4.4% | 21.6% | -0.65 | -0.45 | -0.98 | -12.3% | 359 | 41.2% | 0.77 | +108.7% |
| `alpha_4719_xauusd_1h_gp_ema20_min2_max2_wick_12_0_3_ls` | XAUUSD | 1h | long_short | -7.0% | -1.8% | 14.4% | -0.26 | -0.10 | -0.44 | -6.2% | 61 | 49.2% | 0.82 | +107.9% |
| `alpha_4720_xauusd_1d_vwap_volume_dislocation_48_1_6_1_25_thrust` | XAUUSD | 1d | long_short | +47.6% | +6.7% | 16.1% | 0.64 | 0.58 | 0.80 | +22.9% | 73 | 54.8% | 1.88 | +98.7% |
| `alpha_4721_xauusd_1h_kalman_efficiency_trend_12_5_0_25_3_30_so` | XAUUSD | 1h | short_only | -28.5% | -8.1% | 43.4% | -0.57 | -1.56 | 0.22 | +3.1% | 355 | 29.0% | 0.78 | +107.9% |
| `alpha_4722_xauusd_4h_asymmetric_semivariance_36_0_32_momentum_lo` | XAUUSD | 4h | long_only | +54.6% | +9.1% | 18.6% | 0.74 | 1.10 | 0.27 | +4.9% | 120 | 48.3% | 1.67 | +108.7% |
| `alpha_4723_xauusd_1h_comp_asymmetric_donchian_b_filter_ls` | XAUUSD | 1h | long_short | -0.6% | -0.1% | 41.4% | 0.08 | -0.50 | 0.90 | +25.0% | 607 | 36.9% | 1.02 | +107.9% |
| `alpha_4724_xauusd_1d_hurst_variance_regime_8_96_0_12_1_6_lo` | XAUUSD | 1d | long_only | -10.2% | -1.8% | 23.9% | -0.16 | -0.27 | -0.05 | -2.4% | 47 | 48.9% | 0.84 | +98.7% |
| `alpha_4725_xauusd_30m_gp_ema20_min2_mul_wick_1_wi_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +86.9% |
| `alpha_4726_xauusd_4h_liquidity_sweep_reversal_40_0_38_16_so` | XAUUSD | 4h | short_only | -30.2% | -6.9% | 41.0% | -0.60 | -0.32 | -1.09 | -21.2% | 132 | 49.2% | 0.69 | +108.7% |
| `alpha_4727_xauusd_1d_kalman_efficiency_trend_18_3_0_25_3_30_so` | XAUUSD | 1d | short_only | -7.7% | -1.3% | 25.6% | -0.12 | -0.44 | 0.24 | +4.0% | 17 | 35.3% | 0.71 | +98.7% |
| `alpha_4728_xauusd_4h_vwap_volume_dislocation_20_2_0_1_45_thrust` | XAUUSD | 4h | long_short | +42.0% | +7.3% | 10.5% | 0.69 | 0.34 | 1.22 | +29.3% | 319 | 46.1% | 1.29 | +108.7% |
| `alpha_4729_xauusd_15m_gp_ema20_min2_sub_ret_8_vol_0_35_so` | XAUUSD | 15m | short_only | -26.8% | -11.9% | 41.4% | -0.77 | -1.85 | 1.32 | +16.5% | 512 | 32.4% | 0.84 | +60.9% |
| `alpha_4730_ethusdt_4h_gp_ema20_min2_mul_fundz_42_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -63.4% |
| `alpha_4731_ethusdt_30m_kalman_efficiency_trend_18_5_0_4_3_30_so` | ETHUSDT | 30m | short_only | -36.7% | -14.1% | 47.5% | -0.24 | -0.63 | 0.73 | +19.2% | 403 | 32.5% | 0.94 | -37.5% |
| `alpha_4732_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_thrust` | ETHUSDT | 1h | long_only | +4.7% | +1.2% | 35.2% | 0.17 | 0.66 | -1.10 | -28.2% | 742 | 40.8% | 1.04 | +15.4% |
| `alpha_4733_ethusdt_1d_gp_ema20_min2_mul_fundz_21_0_3_ls` | ETHUSDT | 1d | long_short | -89.4% | -31.2% | 93.9% | -0.21 | -0.07 | -0.58 | -61.5% | 74 | 51.4% | 0.78 | +130.4% |
| `alpha_4734_ethusdt_4h_comp_hurst_vari_donchian_b_filter_so` | ETHUSDT | 4h | short_only | -60.5% | -17.0% | 68.0% | -0.66 | -0.78 | -0.28 | -8.0% | 152 | 32.9% | 0.66 | -63.4% |
| `alpha_4735_ethusdt_1h_liquidity_sweep_reversal_40_0_38_6_so` | ETHUSDT | 1h | short_only | -74.3% | -28.8% | 75.7% | -1.37 | -1.76 | -0.27 | -7.9% | 518 | 51.7% | 0.68 | +15.4% |
| `alpha_4736_ethusdt_15m_comp_asymmetric_liquidity_dip_in_lo` | ETHUSDT | 15m | long_only | -43.9% | -20.9% | 46.1% | -1.04 | -0.64 | -2.19 | -25.8% | 522 | 46.0% | 0.81 | -57.4% |
| `alpha_4737_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 4h | short_only | +69.9% | +11.2% | 21.2% | 0.74 | 0.94 | 0.19 | +2.7% | 79 | 53.2% | 1.67 | -63.4% |
| `alpha_4738_ethusdt_5m_gp_ema20_min2_ltm05_fundz_9_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -33.9% |
| `alpha_4739_ethusdt_1h_asymmetric_semivariance_36_0_32_contrarian` | ETHUSDT | 1h | long_short | -89.3% | -42.9% | 93.4% | -0.78 | -0.69 | -0.98 | -57.4% | 797 | 57.7% | 0.83 | +15.4% |
| `alpha_4740_ethusdt_1d_hurst_variance_regime_6_72_0_16_1_8_so` | ETHUSDT | 1d | short_only | -77.1% | -21.8% | 79.1% | -0.73 | -0.46 | -1.17 | -59.7% | 52 | 42.3% | 0.53 | +130.4% |
| `alpha_4741_ethusdt_4h_kalman_efficiency_trend_28_8_0_4_3_30_so` | ETHUSDT | 4h | short_only | +20.6% | +3.8% | 63.2% | 0.29 | 0.12 | 0.71 | +34.1% | 73 | 39.7% | 1.24 | -63.4% |
| `alpha_4742_ethusdt_30m_liquidity_sweep_reversal_16_0_38_10_ls` | ETHUSDT | 30m | long_short | -97.7% | -71.6% | 98.0% | -2.27 | -2.29 | -2.23 | -64.1% | 2,214 | 51.5% | 0.76 | -37.5% |
| `alpha_4743_ethusdt_15m_gp_ema20_min2_ret_32_sub_re_0_3_ls` | ETHUSDT | 15m | long_short | +5.2% | +2.1% | 51.2% | 0.27 | 0.27 | 0.30 | +3.2% | 851 | 37.1% | 1.05 | -57.4% |
| `alpha_4744_ethusdt_30m_comp_rsi_regime_liquidity_dip_in_lo` | ETHUSDT | 30m | long_only | -16.0% | -5.6% | 19.8% | -0.41 | -0.60 | 0.07 | +0.2% | 308 | 42.5% | 0.90 | -37.5% |
| `alpha_4745_ethusdt_1d_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 1d | short_only | -66.0% | -16.5% | 74.3% | -0.68 | -0.65 | -0.81 | -25.1% | 26 | 34.6% | 0.34 | +130.4% |
| `alpha_4746_ethusdt_1h_kalman_efficiency_trend_12_8_0_25_3_30_lo` | ETHUSDT | 1h | long_only | -32.6% | -9.4% | 68.2% | -0.04 | 0.56 | -1.59 | -55.4% | 445 | 31.0% | 0.99 | +15.4% |
| `alpha_4747_ethusdt_4h_hurst_variance_regime_6_48_0_2_2_0_ls` | ETHUSDT | 4h | long_short | -95.0% | -45.1% | 95.7% | -1.31 | -1.43 | -1.06 | -55.5% | 774 | 39.4% | 0.72 | -63.4% |
| `alpha_4748_ethusdt_30m_gp_ema20_min2_ret_32_tanh_f_0_5_lo` | ETHUSDT | 30m | long_only | -21.1% | -7.6% | 28.9% | -0.38 | -0.47 | -0.14 | -3.1% | 132 | 35.6% | 0.85 | -37.5% |
| `alpha_4749_ethusdt_1h_comp_asymmetric_ibs_revers_dip_in_so` | ETHUSDT | 1h | short_only | -73.7% | -28.4% | 74.1% | -1.02 | -1.25 | -0.56 | -23.9% | 1,476 | 52.5% | 0.84 | +15.4% |
| `alpha_4750_ethusdt_1h_asymmetric_semivariance_36_0_42_contrarian` | ETHUSDT | 1h | long_short | -80.3% | -33.4% | 87.8% | -0.56 | -0.75 | -0.14 | -21.9% | 658 | 59.1% | 0.87 | +15.4% |
| `alpha_4751_ethusdt_1h_hurst_variance_regime_4_96_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -92.7% | -48.1% | 93.5% | -2.00 | -1.73 | -2.56 | -67.2% | 1,678 | 39.1% | 0.71 | +15.4% |
| `alpha_4752_ethusdt_30m_kalman_efficiency_trend_28_3_0_25_3_30_ls` | ETHUSDT | 30m | long_short | -62.1% | -27.5% | 71.7% | -0.40 | -0.40 | -0.42 | -24.9% | 683 | 30.3% | 0.93 | -37.5% |
| `alpha_4753_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 4h | short_only | +242.6% | +28.0% | 23.9% | 1.26 | 1.66 | 0.31 | +6.7% | 69 | 53.6% | 2.91 | -63.4% |
| `alpha_4754_ethusdt_5m_gp_ema20_min2_ltm05_volr_6_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -33.9% |
| `alpha_4755_ethusdt_15m_comp_asymmetric_liquidity_dip_in_ls` | ETHUSDT | 15m | long_short | -72.7% | -41.0% | 75.1% | -1.74 | -1.56 | -2.43 | -33.5% | 1,057 | 43.7% | 0.79 | -57.4% |
| `alpha_4756_ethusdt_30m_liquidity_sweep_reversal_16_0_28_16_so` | ETHUSDT | 30m | short_only | -93.9% | -60.5% | 94.7% | -1.65 | -1.80 | -1.22 | -38.9% | 974 | 48.8% | 0.73 | -37.5% |
| `alpha_4757_ethusdt_1d_hurst_variance_regime_6_72_0_2_2_0_so` | ETHUSDT | 1d | short_only | -67.8% | -17.2% | 70.3% | -0.61 | -0.26 | -1.13 | -56.6% | 40 | 45.0% | 0.56 | +130.4% |
| `alpha_4758_ethusdt_4h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | ETHUSDT | 4h | long_only | +0.9% | +0.2% | 64.3% | 0.20 | 0.37 | -0.25 | -21.3% | 120 | 28.3% | 1.16 | -63.4% |
| `alpha_4759_ethusdt_1d_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 1d | short_only | -75.1% | -20.7% | 79.5% | -0.70 | -0.65 | -0.87 | -34.0% | 20 | 35.0% | 0.33 | +130.4% |
| `alpha_4760_ethusdt_1h_gp_ema20_min2_ema20_wick_4_0_3_ls` | ETHUSDT | 1h | long_short | +20.5% | +4.8% | 12.8% | 0.44 | 0.03 | 1.41 | +21.7% | 60 | 46.7% | 1.43 | +15.4% |
| `alpha_4761_ethusdt_1h_liquidity_sweep_reversal_60_0_28_6_ls` | ETHUSDT | 1h | long_short | -51.7% | -16.6% | 71.0% | -0.42 | -1.07 | 1.36 | +49.3% | 813 | 55.8% | 0.91 | +15.4% |
| `alpha_4762_ethusdt_4h_comp_rsi_regime_donchian_b_filter_so` | ETHUSDT | 4h | short_only | +20.3% | +3.8% | 48.7% | 0.28 | 0.09 | 0.75 | +37.1% | 143 | 37.8% | 1.16 | -63.4% |
| `alpha_4763_ethusdt_15m_gp_ema20_min2_fundz_42_sub_0_3_ls` | ETHUSDT | 15m | long_short | -69.4% | -38.2% | 81.3% | -0.55 | -0.21 | -1.69 | -46.2% | 1,105 | 40.7% | 0.92 | -57.4% |
| `alpha_4764_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_thrust` | ETHUSDT | 1h | long_only | -15.2% | -4.0% | 32.7% | -0.01 | 0.32 | -0.81 | -26.8% | 648 | 39.0% | 1.00 | +15.4% |
| `alpha_4765_ethusdt_4h_hurst_variance_regime_6_72_0_12_1_6_ls` | ETHUSDT | 4h | long_short | -98.2% | -55.3% | 98.7% | -1.48 | -1.83 | -0.64 | -44.7% | 1,048 | 37.2% | 0.71 | -63.4% |
| `alpha_4766_ethusdt_30m_comp_rsi_regime_ibs_revers_dip_in_lo` | ETHUSDT | 30m | long_only | -87.8% | -50.3% | 89.0% | -2.63 | -1.93 | -4.47 | -62.2% | 2,612 | 48.9% | 0.76 | -37.5% |
| `alpha_4767_ethusdt_1d_gp_ema20_min2_max2_ret_8_wi_0_35_so` | ETHUSDT | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +130.4% |
| `alpha_4768_ethusdt_1h_asymmetric_semivariance_36_0_22_contrarian` | ETHUSDT | 1h | long_only | -19.3% | -5.2% | 73.9% | 0.12 | 0.53 | -0.77 | -45.6% | 446 | 57.0% | 1.04 | +15.4% |
| `alpha_4769_ethusdt_30m_kalman_efficiency_trend_28_3_0_4_3_30_ls` | ETHUSDT | 30m | long_short | -40.6% | -15.9% | 54.2% | -0.16 | -0.04 | -0.44 | -23.8% | 497 | 33.2% | 0.97 | -37.5% |
| `alpha_4770_ethusdt_30m_liquidity_sweep_reversal_16_0_38_6_lo` | ETHUSDT | 30m | long_only | -64.9% | -29.4% | 67.9% | -1.00 | -1.08 | -0.82 | -24.1% | 1,275 | 50.8% | 0.86 | -37.5% |
| `alpha_4771_ethusdt_1d_hurst_variance_regime_6_96_0_12_1_6_so` | ETHUSDT | 1d | short_only | -85.9% | -27.9% | 88.7% | -0.82 | -0.70 | -1.07 | -56.0% | 68 | 36.8% | 0.47 | +130.4% |
| `alpha_4772_ethusdt_15m_comp_hurst_vari_donchian_b_filter_lo` | ETHUSDT | 15m | long_only | -81.4% | -49.5% | 83.2% | -3.27 | -3.78 | -2.28 | -33.0% | 1,093 | 28.6% | 0.58 | -57.4% |
| `alpha_4773_ethusdt_1h_kalman_efficiency_trend_28_3_0_4_3_30_so` | ETHUSDT | 1h | short_only | -17.2% | -4.6% | 46.3% | -0.01 | -0.09 | 0.15 | -1.0% | 166 | 34.9% | 0.99 | +15.4% |
| `alpha_4774_ethusdt_5m_gp_ema20_mul_wick_1_wick_12_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -33.9% |
| `alpha_4775_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_thrust` | ETHUSDT | 4h | short_only | +81.4% | +12.7% | 33.0% | 0.55 | 0.61 | 0.42 | +13.1% | 158 | 44.9% | 1.34 | -63.4% |
| `alpha_4776_ethusdt_1d_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 1d | short_only | -26.5% | -5.0% | 36.4% | -0.20 | -0.14 | -0.46 | -10.8% | 14 | 42.9% | 0.43 | +130.4% |
| `alpha_4777_ethusdt_1h_asymmetric_semivariance_60_0_22_contrarian` | ETHUSDT | 1h | long_short | -83.4% | -36.2% | 92.6% | -0.49 | -0.93 | 0.50 | +15.5% | 550 | 63.3% | 0.87 | +15.4% |
| `alpha_4778_ethusdt_4h_kalman_efficiency_trend_18_8_0_4_3_30_lo` | ETHUSDT | 4h | long_only | +47.9% | +8.1% | 51.3% | 0.39 | 0.54 | 0.01 | -7.3% | 95 | 32.6% | 1.30 | -63.4% |
| `alpha_4779_ethusdt_1h_liquidity_sweep_reversal_60_0_28_10_ls` | ETHUSDT | 1h | long_short | -52.4% | -16.9% | 70.1% | -0.33 | -0.80 | 0.87 | +32.7% | 725 | 55.0% | 0.93 | +15.4% |
| `alpha_4780_ethusdt_30m_gp_sub_ema20_zs24_ret_8_min_0_5_lo` | ETHUSDT | 30m | long_only | -61.4% | -27.1% | 65.2% | -0.73 | -0.48 | -1.39 | -36.3% | 941 | 37.9% | 0.87 | -37.5% |
| `alpha_4781_ethusdt_4h_hurst_variance_regime_6_72_0_16_1_8_ls` | ETHUSDT | 4h | long_short | -96.9% | -50.3% | 97.2% | -1.51 | -1.76 | -0.92 | -49.8% | 845 | 37.4% | 0.69 | -63.4% |
| `alpha_4782_ethusdt_15m_comp_hurst_vari_donchian_b_filter_ls` | ETHUSDT | 15m | long_short | -87.3% | -56.7% | 89.8% | -2.59 | -2.21 | -3.59 | -54.1% | 2,180 | 31.1% | 0.75 | -57.4% |
| `alpha_4783_ethusdt_15m_gp_ema20_min2_max2_wick_12_0_35_so` | ETHUSDT | 15m | short_only | -15.6% | -6.7% | 47.8% | -0.07 | 0.75 | -2.83 | -40.1% | 360 | 41.1% | 0.99 | -57.4% |
| `alpha_4784_ethusdt_1h_hurst_variance_regime_4_96_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -86.9% | -39.9% | 87.5% | -1.75 | -1.66 | -1.95 | -54.3% | 1,279 | 37.0% | 0.71 | +15.4% |
| `alpha_4785_ethusdt_30m_liquidity_sweep_reversal_16_0_38_16_ls` | ETHUSDT | 30m | long_short | -98.0% | -72.6% | 98.4% | -1.96 | -2.09 | -1.62 | -59.4% | 1,929 | 54.8% | 0.77 | -37.5% |
| `alpha_4786_ethusdt_1d_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 1d | short_only | -49.0% | -10.6% | 54.9% | -0.44 | -0.41 | -0.62 | -15.8% | 13 | 30.8% | 0.28 | +130.4% |
| `alpha_4787_ethusdt_4h_comp_heiken_ma_donchian_b_filter_so` | ETHUSDT | 4h | short_only | +21.9% | +4.0% | 47.2% | 0.29 | 0.09 | 0.76 | +38.7% | 133 | 38.4% | 1.17 | -63.4% |
| `alpha_4788_ethusdt_30m_kalman_efficiency_trend_28_3_0_55_3_30_ls` | ETHUSDT | 30m | long_short | -4.0% | -1.3% | 47.0% | 0.17 | 0.53 | -0.62 | -27.5% | 382 | 34.5% | 1.05 | -37.5% |
| `alpha_4789_ethusdt_4h_gp_ema20_min2_ret_32_wick_1_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -63.4% |
| `alpha_4790_ethusdt_1d_hurst_variance_regime_6_96_0_16_1_8_so` | ETHUSDT | 1d | short_only | -68.8% | -17.7% | 77.6% | -0.59 | -0.49 | -0.78 | -41.9% | 53 | 37.7% | 0.53 | +130.4% |
| `alpha_4791_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_thrust` | ETHUSDT | 1h | long_only | +46.3% | +10.0% | 26.5% | 0.58 | 0.97 | -0.37 | -10.4% | 487 | 43.1% | 1.17 | +15.4% |
| `alpha_4792_ethusdt_30m_comp_heiken_ma_vwap_volum_dip_in_ls` | ETHUSDT | 30m | long_short | -38.5% | -14.9% | 38.9% | -2.46 | -2.94 | -1.22 | -6.6% | 246 | 32.1% | 0.38 | -37.5% |
| `alpha_4793_ethusdt_5m_gp_min2_diff4_max2_ret_4_wi_0_5_lo` | ETHUSDT | 5m | long_only | -0.7% | -0.5% | 5.1% | -0.05 | 0.10 | -1.00 | -1.2% | 57 | 26.3% | 0.96 | -33.9% |
| `alpha_4794_ethusdt_1h_asymmetric_semivariance_60_0_32_contrarian` | ETHUSDT | 1h | long_short | -75.4% | -29.6% | 88.8% | -0.42 | -0.92 | 0.74 | +34.2% | 451 | 63.9% | 0.88 | +15.4% |
| `alpha_4795_ethusdt_4h_kalman_efficiency_trend_28_8_0_55_3_30_so` | ETHUSDT | 4h | short_only | +12.7% | +2.4% | 65.1% | 0.25 | 0.10 | 0.63 | +27.8% | 69 | 37.7% | 1.21 | -63.4% |
| `alpha_4796_ethusdt_1h_comp_hurst_vari_ibs_revers_dip_in_lo` | ETHUSDT | 1h | long_only | -74.4% | -28.9% | 75.7% | -1.21 | -0.72 | -2.24 | -54.3% | 1,286 | 53.3% | 0.78 | +15.4% |
| `alpha_4797_ethusdt_1d_gp_ema20_min2_fundz_9_volr_0_3_ls` | ETHUSDT | 1d | long_short | -99.8% | -65.9% | 99.9% | -0.27 | -0.35 | 0.06 | -17.0% | 26 | 38.5% | 0.61 | +130.4% |
| `alpha_4798_ethusdt_30m_liquidity_sweep_reversal_16_0_38_6_so` | ETHUSDT | 30m | short_only | -90.4% | -54.1% | 90.6% | -2.32 | -2.26 | -2.60 | -45.9% | 1,275 | 48.5% | 0.68 | -37.5% |
| `alpha_4799_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_thrust` | ETHUSDT | 4h | short_only | +164.3% | +21.5% | 40.9% | 0.77 | 0.81 | 0.70 | +29.4% | 130 | 44.6% | 1.56 | -63.4% |
| `alpha_4800_ethusdt_1h_kalman_efficiency_trend_12_8_0_4_3_30_lo` | ETHUSDT | 1h | long_only | -44.5% | -13.7% | 64.8% | -0.20 | 0.34 | -1.53 | -52.9% | 394 | 32.7% | 0.95 | +15.4% |
| `alpha_4801_ethusdt_1d_hurst_variance_regime_6_96_0_2_2_0_so` | ETHUSDT | 1d | short_only | -71.2% | -18.8% | 78.2% | -0.76 | -0.61 | -1.03 | -45.9% | 39 | 38.5% | 0.49 | +130.4% |
| `alpha_4802_ethusdt_15m_comp_hurst_vari_impulse_ef_agree_ls` | ETHUSDT | 15m | long_short | -83.5% | -51.9% | 84.2% | -3.16 | -2.63 | -5.19 | -47.5% | 1,733 | 31.6% | 0.68 | -57.4% |
| `alpha_4803_ethusdt_1h_liquidity_sweep_reversal_60_0_28_16_ls` | ETHUSDT | 1h | long_short | -43.0% | -13.1% | 64.5% | -0.11 | -0.18 | 0.06 | -7.8% | 618 | 55.5% | 0.97 | +15.4% |
| `alpha_4804_ethusdt_5m_gp_ema20_diff4_eff_8_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -33.9% |
| `alpha_4805_ethusdt_4h_hurst_variance_regime_6_72_0_2_2_0_ls` | ETHUSDT | 4h | long_short | -95.6% | -46.5% | 95.7% | -1.56 | -1.79 | -1.04 | -50.2% | 680 | 36.0% | 0.64 | -63.4% |
| `alpha_4806_ethusdt_1d_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1d | short_only | -14.8% | -2.6% | 20.0% | -0.27 | -0.19 | -0.42 | -8.8% | 6 | 33.3% | 0.24 | +130.4% |
| `alpha_4807_ethusdt_1h_asymmetric_semivariance_36_0_32_contrarian` | ETHUSDT | 1h | long_only | -25.0% | -7.0% | 70.2% | 0.04 | 0.54 | -1.08 | -49.3% | 388 | 58.5% | 1.02 | +15.4% |
| `alpha_4808_ethusdt_30m_kalman_efficiency_trend_28_5_0_25_3_30_ls` | ETHUSDT | 30m | long_short | -64.3% | -29.0% | 70.2% | -0.39 | -0.40 | -0.35 | -24.2% | 758 | 30.1% | 0.93 | -37.5% |
| `alpha_4809_ethusdt_15m_gp_ema20_min2_mul_volr_6_24_0_35_so` | ETHUSDT | 15m | short_only | -10.1% | -4.2% | 14.6% | -0.88 | -0.94 | -0.72 | -1.8% | 43 | 32.6% | 0.52 | -57.4% |
| `alpha_4810_nasdaq_1d_gp_ema20_min2_fundz_21_sub_0_35_so` | NASDAQ | 1d | short_only | +11.6% | +17.3% | 11.8% | 0.83 | -0.07 | 2.25 | +13.3% | 1 | 100.0% | 999.00 | +9.4% |
| `alpha_4811_nasdaq_1h_liquidity_sweep_reversal_40_0_38_16_so` | NASDAQ | 1h | short_only | -12.6% | -17.8% | 20.2% | -1.44 | -3.54 | 2.06 | +6.6% | 78 | 38.5% | 0.69 | +9.0% |
| `alpha_4812_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | NASDAQ | 4h | short_only | +0.7% | +1.0% | 3.6% | 0.23 | 1.44 | -1.80 | -2.2% | 8 | 50.0% | 1.23 | +9.2% |
| `alpha_4813_nasdaq_4h_comp_asymmetric_ibs_revers_dip_in_so` | NASDAQ | 4h | short_only | +2.0% | +2.9% | 5.4% | 0.27 | -0.67 | 1.41 | +5.7% | 67 | 56.7% | 1.09 | +9.2% |
| `alpha_4814_nasdaq_30m_kalman_efficiency_trend_28_8_0_55_3_30_ls` | NASDAQ | 30m | long_short | -14.7% | -20.5% | 23.3% | -1.09 | -0.63 | -2.06 | -8.9% | 143 | 34.3% | 0.77 | +9.0% |
| `alpha_4815_nasdaq_5m_gp_ema20_min2_gt05_wick_12_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_4816_nasdaq_1h_asymmetric_semivariance_24_0_42_contrarian` | NASDAQ | 1h | short_only | -9.1% | -12.9% | 17.2% | -0.83 | -2.48 | 1.79 | +6.9% | 93 | 48.4% | 0.78 | +9.0% |
| `alpha_4817_nasdaq_4h_hurst_variance_regime_4_96_0_16_1_8_ls` | NASDAQ | 4h | long_short | -21.7% | -29.8% | 25.7% | -2.49 | -3.55 | -1.01 | -4.0% | 114 | 30.7% | 0.52 | +9.2% |
| `alpha_4818_nasdaq_30m_liquidity_sweep_reversal_24_0_28_10_so` | NASDAQ | 30m | short_only | -18.4% | -25.5% | 25.4% | -2.26 | -4.37 | 2.40 | +6.4% | 243 | 42.4% | 0.69 | +9.0% |
| `alpha_4819_nasdaq_15m_comp_asymmetric_donchian_b_filter_ls` | NASDAQ | 15m | long_short | -50.5% | -63.9% | 51.0% | -4.97 | -4.96 | -5.12 | -23.0% | 537 | 27.6% | 0.57 | +9.2% |
| `alpha_4820_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | NASDAQ | 1h | long_only | -10.3% | -14.6% | 11.0% | -3.08 | -2.58 | -4.09 | -4.9% | 49 | 28.6% | 0.37 | +9.0% |
| `alpha_4821_nasdaq_4h_gp_ema20_min2_gt05_volr_6_2_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_4822_nasdaq_4h_kalman_efficiency_trend_28_8_0_25_3_30_so` | NASDAQ | 4h | short_only | -7.5% | -10.7% | 15.3% | -0.55 | -2.73 | 1.57 | +8.3% | 16 | 25.0% | 0.59 | +9.2% |
| `alpha_4823_nasdaq_1h_hurst_variance_regime_4_36_0_2_2_0_ls` | NASDAQ | 1h | long_short | -55.6% | -69.2% | 56.0% | -7.67 | -6.17 | -11.08 | -31.2% | 540 | 30.0% | 0.41 | +9.0% |
| `alpha_4824_nasdaq_15m_gp_ema20_min2_min2_fundz_9_0_3_ls` | NASDAQ | 15m | long_short | -16.4% | -22.9% | 26.1% | -2.33 | -5.20 | 4.26 | +9.6% | 218 | 41.3% | 0.68 | +9.2% |
| `alpha_4825_nasdaq_30m_comp_hurst_vari_donchian_b_filter_so` | NASDAQ | 30m | short_only | -16.3% | -22.7% | 17.3% | -3.50 | -2.92 | -4.82 | -7.3% | 132 | 22.7% | 0.47 | +9.0% |
| `alpha_4826_nasdaq_30m_gp_ema20_min2_volr_12_48_wi_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.0% |
| `alpha_4827_nasdaq_1h_kalman_efficiency_trend_28_3_0_25_3_30_so` | NASDAQ | 1h | short_only | -14.2% | -19.8% | 14.3% | -1.63 | -1.62 | -1.69 | -5.5% | 45 | 28.9% | 0.47 | +9.0% |
| `alpha_4828_nasdaq_1h_asymmetric_semivariance_36_0_32_contrarian` | NASDAQ | 1h | long_only | -2.7% | -3.9% | 13.8% | -0.16 | 0.67 | -1.51 | -6.7% | 74 | 58.1% | 0.93 | +9.0% |
| `alpha_4829_nasdaq_30m_liquidity_sweep_reversal_24_0_28_16_ls` | NASDAQ | 30m | long_short | -29.7% | -40.0% | 37.4% | -2.49 | -3.15 | -1.44 | -7.5% | 382 | 46.9% | 0.71 | +9.0% |
| `alpha_4830_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | NASDAQ | 4h | short_only | -2.9% | -4.2% | 6.6% | -0.66 | 0.64 | -2.29 | -4.2% | 7 | 42.9% | 0.64 | +9.2% |
| `alpha_4831_nasdaq_1d_gp_ema20_min2_ret_8_sub_ret_0_3_ls` | NASDAQ | 1d | long_short | +0.1% | +0.2% | 12.5% | 0.10 | -1.43 | 1.68 | +9.4% | 4 | 25.0% | 1.08 | +9.4% |
| `alpha_4832_nasdaq_15m_comp_asymmetric_donchian_b_filter_lo` | NASDAQ | 15m | long_only | -28.2% | -38.1% | 32.3% | -3.17 | -1.04 | -6.98 | -23.1% | 282 | 30.1% | 0.59 | +9.2% |
| `alpha_4833_nasdaq_4h_hurst_variance_regime_4_96_0_2_2_0_ls` | NASDAQ | 4h | long_short | -19.7% | -27.3% | 23.0% | -2.68 | -3.02 | -2.40 | -7.7% | 86 | 29.1% | 0.44 | +9.2% |
| `alpha_4834_nasdaq_1h_liquidity_sweep_reversal_60_0_28_6_so` | NASDAQ | 1h | short_only | -12.0% | -16.9% | 15.0% | -1.72 | -3.64 | 1.14 | +3.0% | 103 | 45.6% | 0.63 | +9.0% |
| `alpha_4835_nasdaq_30m_kalman_efficiency_trend_18_3_0_4_3_30_so` | NASDAQ | 30m | short_only | -10.8% | -15.2% | 13.1% | -1.15 | -1.95 | -0.24 | -1.3% | 85 | 29.4% | 0.70 | +9.0% |
| `alpha_4836_nasdaq_5m_gp_ema20_min2_ltm05_ret_16_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_4837_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 1h | long_short | -17.3% | -24.1% | 19.9% | -2.14 | -1.43 | -3.55 | -10.0% | 141 | 39.0% | 0.67 | +9.0% |
| `alpha_4838_nasdaq_1h_comp_asymmetric_liquidity_dip_in_so` | NASDAQ | 1h | short_only | -7.2% | -10.2% | 8.6% | -1.35 | -2.11 | 0.42 | +0.6% | 51 | 39.2% | 0.63 | +9.0% |
| `alpha_4839_nasdaq_1h_hurst_variance_regime_6_36_0_16_1_8_lo` | NASDAQ | 1h | long_only | -26.3% | -35.8% | 29.5% | -3.66 | -2.28 | -6.27 | -16.9% | 273 | 32.2% | 0.54 | +9.0% |
| `alpha_4840_nasdaq_4h_kalman_efficiency_trend_28_8_0_4_3_30_so` | NASDAQ | 4h | short_only | -6.0% | -8.6% | 12.5% | -0.44 | -2.55 | 1.26 | +6.6% | 15 | 26.7% | 0.62 | +9.2% |
| `alpha_4841_nasdaq_15m_gp_ema20_min2_sub_ret_8_wic_0_3_ls` | NASDAQ | 15m | long_short | -34.7% | -46.1% | 35.3% | -3.90 | -5.50 | -1.78 | -7.6% | 334 | 26.6% | 0.57 | +9.2% |
| `alpha_4842_nasdaq_4h_comp_hurst_vari_vwap_volum_dip_in_lo` | NASDAQ | 4h | long_only | -3.4% | -4.9% | 8.5% | -0.40 | 0.28 | -1.69 | -4.5% | 20 | 60.0% | 0.79 | +9.2% |
| `alpha_4843_nasdaq_30m_liquidity_sweep_reversal_24_0_38_6_ls` | NASDAQ | 30m | long_short | -30.8% | -41.4% | 31.4% | -3.51 | -3.11 | -4.43 | -13.1% | 471 | 37.4% | 0.64 | +9.0% |
| `alpha_4844_nasdaq_1h_asymmetric_semivariance_36_0_42_contrarian` | NASDAQ | 1h | long_only | +3.5% | +5.2% | 9.1% | 0.41 | 0.82 | -0.26 | -1.3% | 65 | 60.0% | 1.16 | +9.0% |
| `alpha_4845_nasdaq_1d_gp_ema20_min2_mul_ret_8_wic_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_4846_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_thrust` | NASDAQ | 4h | short_only | -2.9% | -4.1% | 6.0% | -0.31 | -0.54 | -0.14 | -0.8% | 19 | 42.1% | 0.82 | +9.2% |
| `alpha_4847_nasdaq_30m_comp_hurst_vari_liquidity_dip_in_lo` | NASDAQ | 30m | long_only | -7.8% | -11.1% | 21.0% | -0.98 | -0.31 | -2.16 | -6.2% | 188 | 48.4% | 0.83 | +9.0% |
| `alpha_4848_nasdaq_4h_hurst_variance_regime_6_36_0_12_1_6_ls` | NASDAQ | 4h | long_short | -28.5% | -38.6% | 34.8% | -2.60 | -3.89 | -0.21 | -1.3% | 156 | 37.2% | 0.57 | +9.2% |
| `alpha_4849_nasdaq_1h_kalman_efficiency_trend_28_3_0_4_3_30_so` | NASDAQ | 1h | short_only | -11.6% | -16.4% | 13.3% | -1.45 | -0.78 | -2.68 | -7.7% | 34 | 29.4% | 0.45 | +9.0% |
| `alpha_4850_nasdaq_15m_comp_asymmetric_impulse_ef_agree_lo` | NASDAQ | 15m | long_only | -33.2% | -44.3% | 35.4% | -6.13 | -6.47 | -5.48 | -11.2% | 354 | 26.8% | 0.45 | +9.2% |
| `alpha_4851_nasdaq_5m_gp_ema20_max2_mul_fundz_9_v_0_45_so` | NASDAQ | 5m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_4852_nasdaq_1h_liquidity_sweep_reversal_60_0_28_10_so` | NASDAQ | 1h | short_only | -5.1% | -7.3% | 13.8% | -0.54 | -2.49 | 2.88 | +8.9% | 84 | 53.6% | 0.87 | +9.0% |
| `alpha_4853_nasdaq_30m_kalman_efficiency_trend_40_3_0_25_3_30_ls` | NASDAQ | 30m | long_short | -14.0% | -19.6% | 20.3% | -1.15 | -1.31 | -0.85 | -3.9% | 138 | 33.3% | 0.78 | +9.0% |
| `alpha_4854_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | NASDAQ | 1h | long_only | -13.4% | -18.9% | 14.3% | -3.35 | -2.12 | -5.68 | -8.3% | 47 | 29.8% | 0.32 | +9.0% |
| `alpha_4855_nasdaq_30m_gp_ema20_max2_mul_ret_32_wi_0_5_lo` | NASDAQ | 30m | long_only | +1.9% | +2.7% | 3.3% | 0.58 | -1.03 | 1.48 | +2.6% | 9 | 22.2% | 2.13 | +9.0% |
| `alpha_4856_nasdaq_1h_asymmetric_semivariance_36_0_22_contrarian` | NASDAQ | 1h | short_only | -8.9% | -12.6% | 19.2% | -0.70 | -2.49 | 2.24 | +9.7% | 76 | 39.5% | 0.80 | +9.0% |
| `alpha_4857_nasdaq_4h_hurst_variance_regime_6_36_0_16_1_8_ls` | NASDAQ | 4h | long_short | -28.2% | -38.1% | 33.1% | -2.84 | -3.49 | -1.47 | -5.4% | 143 | 39.2% | 0.51 | +9.2% |
| `alpha_4858_nasdaq_30m_liquidity_sweep_reversal_24_0_38_10_ls` | NASDAQ | 30m | long_short | -29.5% | -39.7% | 33.2% | -3.07 | -3.04 | -3.15 | -9.9% | 397 | 41.1% | 0.67 | +9.0% |
| `alpha_4859_nasdaq_15m_comp_asymmetric_impulse_ef_agree_ls` | NASDAQ | 15m | long_short | -54.3% | -67.8% | 55.7% | -7.48 | -9.14 | -4.70 | -16.1% | 660 | 27.0% | 0.47 | +9.2% |
| `alpha_4860_nasdaq_4h_kalman_efficiency_trend_28_8_0_55_3_30_so` | NASDAQ | 4h | short_only | -4.4% | -6.3% | 12.1% | -0.33 | -2.25 | 1.38 | +6.7% | 12 | 33.3% | 0.69 | +9.2% |
| `alpha_4861_nasdaq_1d_gp_ema20_min2_tanh_ret_4_vo_0_3_ls` | NASDAQ | 1d | long_short | -5.1% | -7.3% | 15.7% | -0.36 | -1.61 | 1.11 | +5.2% | 4 | 25.0% | 0.66 | +9.4% |
| `alpha_4862_nasdaq_1h_hurst_variance_regime_6_36_0_2_2_0_lo` | NASDAQ | 1h | long_only | -28.7% | -38.7% | 30.3% | -4.27 | -2.80 | -7.32 | -17.4% | 234 | 25.2% | 0.44 | +9.0% |
| `alpha_4863_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_thrust` | NASDAQ | 4h | short_only | -3.5% | -5.0% | 8.3% | -0.36 | -0.76 | 0.03 | -0.2% | 17 | 47.1% | 0.81 | +9.2% |
| `alpha_4864_nasdaq_5m_gp_ema20_min2_mul_ret_8_vol_0_5_lo` | NASDAQ | 5m | long_only | +1.4% | +2.0% | 1.4% | 1.42 | 2.40 | -0.68 | -0.2% | 21 | 52.4% | 2.05 | +9.1% |
| `alpha_4865_nasdaq_30m_comp_hurst_vari_ibs_revers_dip_in_lo` | NASDAQ | 30m | long_only | -45.6% | -58.7% | 46.5% | -8.42 | -8.76 | -8.76 | -22.7% | 526 | 31.0% | 0.32 | +9.0% |
| `alpha_4866_nasdaq_15m_gp_ema20_add_mul_ret_8_wick_0_3_ls` | NASDAQ | 15m | long_short | -0.1% | -0.2% | 1.9% | -0.08 | -1.69 | 1.65 | +0.9% | 19 | 21.1% | 0.96 | +9.2% |
| `alpha_4867_nasdaq_1h_liquidity_sweep_reversal_60_0_28_16_so` | NASDAQ | 1h | short_only | -10.3% | -14.6% | 17.1% | -1.21 | -3.04 | 2.07 | +6.2% | 64 | 40.6% | 0.71 | +9.0% |
| `alpha_4868_xauusd_1d_kalman_efficiency_trend_28_3_0_4_3_30_lo` | XAUUSD | 1d | long_only | +16.1% | +2.5% | 19.1% | 0.27 | 0.28 | 0.29 | +6.1% | 16 | 50.0% | 1.69 | +95.1% |
| `alpha_4869_xauusd_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | XAUUSD | 4h | long_only | +35.9% | +6.3% | 7.5% | 1.07 | 1.33 | 0.91 | +11.8% | 102 | 61.8% | 2.28 | +104.8% |
| `alpha_4870_xauusd_1d_gp_ema20_min2_mul_ret_8_wic_0_3_ls` | XAUUSD | 1d | long_short | -0.5% | -0.1% | 28.0% | 0.04 | -0.58 | 0.91 | +21.1% | 15 | 46.7% | 1.08 | +95.1% |
| `alpha_4871_xauusd_1h_comp_asymmetric_vwap_volum_filter_lo` | XAUUSD | 1h | long_only | -17.1% | -4.6% | 27.8% | -0.57 | -1.25 | 0.38 | +4.1% | 553 | 39.1% | 0.87 | +104.0% |
| `alpha_4872_xauusd_4h_asymmetric_semivariance_36_0_42_momentum_ls` | XAUUSD | 4h | long_short | +17.6% | +3.3% | 25.4% | 0.29 | 0.39 | 0.17 | +2.2% | 189 | 44.4% | 1.16 | +104.8% |
| `alpha_4873_xauusd_1d_hurst_variance_regime_8_96_0_16_1_8_lo` | XAUUSD | 1d | long_only | +1.4% | +0.2% | 18.2% | 0.07 | -0.03 | 0.20 | +2.9% | 35 | 51.4% | 1.08 | +95.1% |
| `alpha_4874_xauusd_4h_kalman_efficiency_trend_28_3_0_55_3_30_so` | XAUUSD | 4h | short_only | -18.4% | -4.0% | 27.0% | -0.47 | -0.07 | -0.94 | -17.0% | 36 | 27.8% | 0.58 | +104.8% |
| `alpha_4875_xauusd_30m_gp_ema20_min2_tanh_volr_12_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +83.4% |
| `alpha_4876_xauusd_1d_vwap_volume_dislocation_48_1_6_1_25_thrust` | XAUUSD | 1d | long_short | +53.6% | +7.4% | 15.6% | 0.65 | 0.46 | 0.95 | +30.8% | 58 | 55.2% | 1.86 | +95.1% |
| `alpha_4877_xauusd_4h_liquidity_sweep_reversal_60_0_28_6_so` | XAUUSD | 4h | short_only | -11.9% | -2.5% | 29.1% | -0.29 | -0.12 | -0.64 | -8.3% | 175 | 45.1% | 0.86 | +104.8% |
| `alpha_4878_xauusd_1h_kalman_efficiency_trend_12_5_0_4_3_30_so` | XAUUSD | 1h | short_only | -24.2% | -6.7% | 38.2% | -0.49 | -1.56 | 0.34 | +5.8% | 283 | 30.7% | 0.79 | +104.0% |
| `alpha_4879_xauusd_1d_comp_rsi_regime_vwap_volum_filter_lo` | XAUUSD | 1d | long_only | +34.4% | +5.0% | 12.1% | 0.52 | 0.72 | 0.35 | +7.9% | 49 | 55.1% | 1.74 | +95.1% |
| `alpha_4880_xauusd_15m_gp_ema20_min2_mul_volr_12_4_0_3_ls` | XAUUSD | 15m | long_short | -43.2% | -20.5% | 43.8% | -1.50 | -2.14 | -0.61 | -9.3% | 954 | 31.0% | 0.77 | +57.9% |
| `alpha_4881_xauusd_4h_comp_heiken_ma_donchian_b_filter_lo` | XAUUSD | 4h | long_only | +40.9% | +7.1% | 28.7% | 0.58 | 0.81 | 0.32 | +6.5% | 135 | 47.4% | 1.47 | +104.8% |
| `alpha_4882_xauusd_5m_gp_ema20_min2_ema8_ret_32_w_0_45_so` | XAUUSD | 5m | short_only | -41.9% | -30.7% | 44.6% | -2.57 | -2.60 | -2.51 | -14.3% | 1,162 | 29.9% | 0.72 | +7.2% |
| `alpha_4883_xauusd_1d_asymmetric_semivariance_24_0_32_contrarian` | XAUUSD | 1d | long_only | +13.6% | +2.1% | 22.1% | 0.25 | 0.44 | -0.02 | -2.6% | 31 | 54.8% | 1.40 | +95.1% |
| `alpha_4884_xauusd_4h_hurst_variance_regime_3_72_0_16_1_8_ls` | XAUUSD | 4h | long_short | -50.4% | -13.1% | 52.1% | -1.39 | -1.10 | -1.91 | -33.0% | 779 | 39.8% | 0.70 | +104.8% |
| `alpha_4885_xauusd_1d_liquidity_sweep_reversal_40_0_28_10_so` | XAUUSD | 1d | short_only | -47.6% | -10.2% | 56.2% | -0.82 | -0.80 | -1.00 | -30.2% | 34 | 35.3% | 0.22 | +95.1% |
| `alpha_4886_xauusd_1h_gp_ema20_min2_max2_wick_12_0_3_ls` | XAUUSD | 1h | long_short | +1.5% | +0.4% | 21.6% | 0.11 | 0.28 | -0.15 | -1.1% | 21 | 42.9% | 1.26 | +104.0% |
| `alpha_4887_xauusd_1h_kalman_efficiency_trend_12_5_0_55_3_30_so` | XAUUSD | 1h | short_only | -19.5% | -5.3% | 31.9% | -0.41 | -1.28 | 0.23 | +3.1% | 241 | 29.9% | 0.82 | +104.0% |
| `alpha_4888_xauusd_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | XAUUSD | 4h | long_short | +37.8% | +6.6% | 11.3% | 0.92 | 1.02 | 0.92 | +14.8% | 188 | 54.3% | 1.58 | +104.8% |
| `alpha_4889_ethusdt_4h_gp_ema20_min2_add_ret_32_wi_0_5_lo` | ETHUSDT | 4h | long_only | +2.8% | +0.6% | 5.1% | 0.20 | 0.00 | 0.36 | +2.8% | 1 | 100.0% | 999.00 | -65.6% |
| `alpha_4890_ethusdt_30m_kalman_efficiency_trend_18_5_0_55_3_30_so` | ETHUSDT | 30m | short_only | -48.9% | -20.0% | 57.6% | -0.47 | -0.81 | 0.33 | +5.4% | 349 | 32.4% | 0.88 | -41.2% |
| `alpha_4891_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_thrust` | ETHUSDT | 1h | long_only | +37.6% | +8.3% | 26.7% | 0.44 | 0.74 | -0.26 | -10.8% | 450 | 41.6% | 1.13 | +8.7% |
| `alpha_4892_ethusdt_1d_gp_ema20_min2_ret_8_sub_ret_0_35_so` | ETHUSDT | 1d | short_only | +29.5% | +4.4% | 74.8% | 0.32 | -0.13 | 1.65 | +164.1% | 18 | 44.4% | 1.51 | +117.0% |
| `alpha_4893_ethusdt_15m_comp_asymmetric_donchian_b_filter_ls` | ETHUSDT | 15m | long_short | -87.0% | -56.4% | 89.6% | -1.31 | -1.12 | -1.93 | -49.2% | 1,792 | 33.3% | 0.85 | -59.9% |
| `alpha_4894_ethusdt_4h_kalman_efficiency_trend_40_3_0_25_3_30_so` | ETHUSDT | 4h | short_only | -42.1% | -10.4% | 78.3% | -0.12 | -0.23 | 0.15 | -1.2% | 63 | 31.8% | 0.89 | -65.6% |
| `alpha_4895_ethusdt_1h_liquidity_sweep_reversal_40_0_38_10_so` | ETHUSDT | 1h | short_only | -66.5% | -23.9% | 70.7% | -0.87 | -1.30 | 0.38 | +7.6% | 465 | 54.8% | 0.79 | +8.7% |
| `alpha_4896_ethusdt_5m_gp_ema20_min2_tanh_fundz_42_0_5_lo` | ETHUSDT | 5m | long_only | -1.1% | -0.7% | 1.5% | -1.05 | -1.17 | -1.51 | -0.1% | 3 | 0.0% | 0.00 | -37.7% |
| `alpha_4897_ethusdt_4h_comp_heiken_ma_ibs_revers_dip_in_ls` | ETHUSDT | 4h | long_short | -90.4% | -37.4% | 92.1% | -0.86 | -0.95 | -0.65 | -42.2% | 1,113 | 50.2% | 0.84 | -65.6% |
| `alpha_4898_ethusdt_1d_hurst_variance_regime_8_36_0_12_1_6_so` | ETHUSDT | 1d | short_only | -81.3% | -24.4% | 83.3% | -0.35 | -0.15 | -1.18 | -53.6% | 84 | 41.7% | 0.55 | +117.0% |
| `alpha_4899_ethusdt_1h_asymmetric_semivariance_60_0_42_contrarian` | ETHUSDT | 1h | long_short | -67.0% | -24.2% | 85.1% | -0.35 | -0.83 | 0.78 | +35.1% | 346 | 59.8% | 0.88 | +8.7% |
| `alpha_4900_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 4h | long_only | -44.3% | -11.0% | 50.8% | -0.93 | -1.18 | -0.26 | -4.8% | 53 | 39.6% | 0.46 | -65.6% |
| `alpha_4901_ethusdt_30m_comp_heiken_ma_vwap_volum_filter_ls` | ETHUSDT | 30m | long_short | -71.2% | -33.9% | 73.2% | -0.69 | -0.46 | -1.35 | -42.3% | 2,308 | 38.4% | 0.93 | -41.2% |
| `alpha_4902_ethusdt_15m_gp_ema20_min2_mul_fundz_21_0_35_so` | ETHUSDT | 15m | short_only | -24.2% | -10.7% | 28.1% | -1.27 | -1.08 | -2.01 | -8.9% | 92 | 35.9% | 0.55 | -59.9% |
| `alpha_4903_ethusdt_30m_liquidity_sweep_reversal_16_0_38_10_lo` | ETHUSDT | 30m | long_only | -64.8% | -29.3% | 69.7% | -0.76 | -0.49 | -1.44 | -39.7% | 1,109 | 52.1% | 0.88 | -41.2% |
| `alpha_4904_ethusdt_1d_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1d | short_only | -18.1% | -3.3% | 23.0% | -0.24 | -0.17 | -0.41 | -8.9% | 6 | 33.3% | 0.39 | +117.0% |
| `alpha_4905_ethusdt_1h_kalman_efficiency_trend_12_8_0_55_3_30_lo` | ETHUSDT | 1h | long_only | -42.7% | -13.0% | 61.1% | -0.21 | 0.37 | -1.60 | -53.1% | 356 | 32.6% | 0.94 | +8.7% |
| `alpha_4906_ethusdt_4h_hurst_variance_regime_6_96_0_12_1_6_ls` | ETHUSDT | 4h | long_short | -97.2% | -51.0% | 97.4% | -1.33 | -1.39 | -1.17 | -59.7% | 957 | 38.7% | 0.72 | -65.6% |
| `alpha_4907_ethusdt_30m_gp_ema20_add_mul_vsurge_20_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -41.2% |
| `alpha_4908_ethusdt_1h_comp_rsi_regime_donchian_b_filter_so` | ETHUSDT | 1h | short_only | -64.9% | -23.0% | 72.7% | -0.62 | -1.24 | 0.52 | +16.5% | 464 | 33.0% | 0.85 | +8.7% |
| `alpha_4909_ethusdt_1h_hurst_variance_regime_4_96_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -81.0% | -34.0% | 81.3% | -1.77 | -1.60 | -2.11 | -51.4% | 965 | 36.3% | 0.68 | +8.7% |
| `alpha_4910_ethusdt_30m_kalman_efficiency_trend_28_5_0_4_3_30_ls` | ETHUSDT | 30m | long_short | -53.4% | -22.4% | 66.9% | -0.27 | -0.33 | -0.12 | -14.8% | 617 | 32.2% | 0.95 | -41.2% |
| `alpha_4911_ethusdt_1h_asymmetric_semivariance_36_0_42_contrarian` | ETHUSDT | 1h | long_only | -15.9% | -4.2% | 68.2% | 0.07 | 0.41 | -0.73 | -33.3% | 320 | 59.4% | 1.04 | +8.7% |
| `alpha_4912_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 4h | short_only | +36.9% | +6.5% | 28.2% | 0.40 | 0.39 | 0.45 | +9.3% | 102 | 47.1% | 1.27 | -65.6% |
| `alpha_4913_ethusdt_15m_comp_asymmetric_vwap_volum_filter_ls` | ETHUSDT | 15m | long_short | -88.9% | -59.0% | 88.9% | -2.09 | -2.18 | -1.87 | -39.0% | 2,610 | 36.1% | 0.82 | -59.9% |
| `alpha_4914_ethusdt_5m_gp_ema20_min2_eff_8_sub_ret_0_5_lo` | ETHUSDT | 5m | long_only | -3.8% | -2.6% | 6.9% | -0.34 | -0.17 | -1.11 | -2.2% | 58 | 34.5% | 0.86 | -37.7% |
| `alpha_4915_ethusdt_1d_hurst_variance_regime_8_36_0_16_1_8_so` | ETHUSDT | 1d | short_only | -74.3% | -20.3% | 75.7% | -0.26 | -0.13 | -0.85 | -41.6% | 75 | 44.0% | 0.57 | +117.0% |
| `alpha_4916_ethusdt_30m_liquidity_sweep_reversal_24_0_28_6_ls` | ETHUSDT | 30m | long_short | -97.5% | -70.5% | 97.6% | -2.83 | -2.87 | -2.73 | -61.7% | 2,233 | 50.3% | 0.72 | -41.2% |
| `alpha_4917_ethusdt_4h_kalman_efficiency_trend_40_3_0_4_3_30_so` | ETHUSDT | 4h | short_only | -12.8% | -2.7% | 71.6% | 0.08 | -0.32 | 1.14 | +54.6% | 46 | 34.8% | 1.05 | -65.6% |
| `alpha_4918_ethusdt_1d_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 1d | short_only | -65.4% | -16.2% | 71.3% | -0.69 | -0.63 | -0.91 | -27.3% | 23 | 34.8% | 0.29 | +117.0% |
| `alpha_4919_ethusdt_1h_gp_ema20_min2_ema20_ret_16_0_3_ls` | ETHUSDT | 1h | long_short | -17.8% | -4.8% | 38.1% | 0.02 | -0.29 | 0.61 | +21.2% | 231 | 39.8% | 1.00 | +8.7% |
| `alpha_4920_ethusdt_1h_liquidity_sweep_reversal_60_0_38_6_ls` | ETHUSDT | 1h | long_short | -42.7% | -13.0% | 59.6% | -0.35 | -0.85 | 0.91 | +28.4% | 752 | 55.0% | 0.93 | +8.7% |
| `alpha_4921_ethusdt_4h_comp_rsi_regime_impulse_ef_agree_so` | ETHUSDT | 4h | short_only | +45.5% | +7.8% | 41.8% | 0.39 | 0.30 | 0.59 | +24.3% | 244 | 41.0% | 1.17 | -65.6% |
| `alpha_4922_ethusdt_15m_gp_ema20_min2_ltm05_volr_6_0_3_ls` | ETHUSDT | 15m | long_short | +0.8% | +0.3% | 0.8% | 0.49 | 0.59 | 0.00 | +0.0% | 2 | 100.0% | 999.00 | -59.9% |
| `alpha_4923_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 1h | long_only | +9.2% | +2.2% | 19.2% | 0.23 | 0.27 | 0.14 | +1.3% | 283 | 42.4% | 1.08 | +8.7% |
| `alpha_4924_ethusdt_30m_comp_heiken_ma_liquidity_dip_in_lo` | ETHUSDT | 30m | long_only | -32.5% | -12.2% | 34.5% | -0.96 | -0.82 | -1.30 | -14.0% | 386 | 34.5% | 0.77 | -41.2% |
| `alpha_4925_ethusdt_4h_hurst_variance_regime_6_96_0_16_1_8_ls` | ETHUSDT | 4h | long_short | -97.1% | -50.7% | 97.4% | -1.56 | -1.51 | -1.68 | -66.5% | 754 | 36.7% | 0.64 | -65.6% |
| `alpha_4926_ethusdt_1d_gp_ema20_max2_add_fundz_21_0_35_so` | ETHUSDT | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +117.0% |
| `alpha_4927_ethusdt_1h_asymmetric_semivariance_60_0_22_contrarian` | ETHUSDT | 1h | long_only | -57.3% | -19.2% | 78.0% | -0.27 | 0.05 | -0.98 | -48.1% | 267 | 57.7% | 0.87 | +8.7% |
| `alpha_4928_ethusdt_30m_kalman_efficiency_trend_28_5_0_55_3_30_ls` | ETHUSDT | 30m | long_short | -50.5% | -20.8% | 64.5% | -0.27 | -0.25 | -0.33 | -20.0% | 508 | 33.5% | 0.95 | -41.2% |
| `alpha_4929_ethusdt_15m_comp_asymmetric_donchian_b_filter_lo` | ETHUSDT | 15m | long_only | -81.7% | -49.8% | 83.3% | -1.72 | -1.71 | -1.74 | -38.4% | 902 | 31.7% | 0.75 | -59.9% |
| `alpha_4930_ethusdt_1d_hurst_variance_regime_8_36_0_2_2_0_so` | ETHUSDT | 1d | short_only | -72.6% | -19.4% | 72.6% | -0.36 | -0.20 | -1.11 | -41.1% | 51 | 35.3% | 0.46 | +117.0% |
| `alpha_4931_ethusdt_30m_liquidity_sweep_reversal_16_0_38_16_lo` | ETHUSDT | 30m | long_only | -70.2% | -33.1% | 77.4% | -0.71 | -0.57 | -1.08 | -37.3% | 950 | 54.2% | 0.88 | -41.2% |
| `alpha_4932_ethusdt_1h_kalman_efficiency_trend_28_3_0_55_3_30_so` | ETHUSDT | 1h | short_only | +30.7% | +6.9% | 42.2% | 0.38 | 0.39 | 0.36 | +8.2% | 128 | 39.1% | 1.21 | +8.7% |
| `alpha_4933_ethusdt_5m_gp_ema20_min2_eff_8_sub_vsu_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -37.7% |
| `alpha_4934_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 4h | short_only | +75.7% | +11.9% | 28.5% | 0.58 | 0.64 | 0.44 | +13.0% | 91 | 45.0% | 1.45 | -65.6% |
| `alpha_4935_ethusdt_1d_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 1d | short_only | -68.6% | -17.6% | 73.1% | -0.58 | -0.50 | -0.82 | -32.4% | 19 | 31.6% | 0.31 | +117.0% |
| `alpha_4936_ethusdt_1h_liquidity_sweep_reversal_60_0_38_10_ls` | ETHUSDT | 1h | long_short | -43.4% | -13.3% | 62.8% | -0.25 | -0.63 | 0.67 | +22.0% | 672 | 54.6% | 0.95 | +8.7% |
| `alpha_4937_ethusdt_4h_kalman_efficiency_trend_18_8_0_55_3_30_lo` | ETHUSDT | 4h | long_only | +79.6% | +12.4% | 48.2% | 0.51 | 0.65 | 0.12 | -1.6% | 83 | 32.5% | 1.40 | -65.6% |
| `alpha_4938_ethusdt_15m_gp_ema20_min2_ret_32_sub_vo_0_3_ls` | ETHUSDT | 15m | long_short | -25.6% | -11.3% | 60.5% | -0.02 | 0.06 | -0.26 | -12.5% | 978 | 36.2% | 1.00 | -59.9% |
| `alpha_4939_ethusdt_1h_hurst_variance_regime_6_36_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -94.9% | -52.5% | 95.0% | -2.05 | -1.73 | -2.72 | -71.6% | 1,761 | 43.2% | 0.72 | +8.7% |
| `alpha_4940_ethusdt_30m_comp_rsi_regime_liquidity_dip_in_ls` | ETHUSDT | 30m | long_short | -39.9% | -15.6% | 50.4% | -0.75 | -0.77 | -0.73 | -12.4% | 638 | 42.6% | 0.86 | -41.2% |
| `alpha_4941_ethusdt_1h_asymmetric_semivariance_60_0_32_contrarian` | ETHUSDT | 1h | long_only | -57.8% | -19.4% | 80.0% | -0.38 | -0.34 | -0.50 | -26.3% | 216 | 62.5% | 0.80 | +8.7% |
| `alpha_4942_ethusdt_30m_gp_ema20_min2_fundz_42_volr_0_45_so` | ETHUSDT | 30m | short_only | -76.3% | -38.0% | 83.7% | -0.79 | -1.51 | 1.01 | +37.2% | 598 | 44.1% | 0.85 | -41.2% |
| `alpha_4943_ethusdt_4h_hurst_variance_regime_6_96_0_2_2_0_ls` | ETHUSDT | 4h | long_short | -92.0% | -39.7% | 92.6% | -1.26 | -1.34 | -1.09 | -49.7% | 603 | 37.0% | 0.66 | -65.6% |
| `alpha_4944_ethusdt_15m_comp_asymmetric_vwap_volum_dip_in_ls` | ETHUSDT | 15m | long_short | -54.1% | -27.1% | 57.8% | -1.45 | -1.16 | -2.31 | -26.6% | 498 | 37.8% | 0.72 | -59.9% |
| `alpha_4945_ethusdt_1d_vwap_volume_dislocation_72_2_0_1_45_absorp` | ETHUSDT | 1d | short_only | -35.8% | -7.1% | 41.0% | -0.30 | -0.33 | -0.21 | -6.7% | 14 | 50.0% | 0.38 | +117.0% |
| `alpha_4946_ethusdt_4h_gp_ema20_min2_mul_fundz_42_0_5_lo` | ETHUSDT | 4h | long_only | +12.6% | +2.4% | 5.5% | 0.61 | 0.73 | 0.37 | +2.3% | 5 | 60.0% | 3.86 | -65.6% |
| `alpha_4947_ethusdt_30m_liquidity_sweep_reversal_24_0_28_10_ls` | ETHUSDT | 30m | long_short | -98.7% | -76.2% | 98.7% | -2.87 | -2.92 | -2.75 | -67.3% | 1,906 | 50.7% | 0.70 | -41.2% |
| `alpha_4948_ethusdt_1d_hurst_variance_regime_8_48_0_12_1_6_so` | ETHUSDT | 1d | short_only | -86.4% | -28.3% | 89.8% | -0.82 | -0.36 | -2.01 | -70.5% | 89 | 34.8% | 0.54 | +117.0% |
| `alpha_4949_ethusdt_30m_kalman_efficiency_trend_28_8_0_25_3_30_ls` | ETHUSDT | 30m | long_short | -50.1% | -20.6% | 66.1% | -0.12 | -0.21 | 0.11 | -6.3% | 791 | 31.4% | 0.98 | -41.2% |
| `alpha_4950_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 1h | long_only | +26.8% | +6.1% | 21.9% | 0.42 | 0.37 | 0.53 | +11.1% | 271 | 45.8% | 1.15 | +8.7% |
| `alpha_4951_ethusdt_4h_comp_heiken_ma_impulse_ef_agree_so` | ETHUSDT | 4h | short_only | +111.6% | +16.2% | 35.6% | 0.61 | 0.44 | 1.03 | +53.8% | 214 | 44.9% | 1.31 | -65.6% |
| `alpha_4952_ethusdt_5m_gp_sub_ema20_volr_6_24_max2_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -37.7% |
| `alpha_4953_ethusdt_1h_asymmetric_semivariance_60_0_42_contrarian` | ETHUSDT | 1h | long_only | -62.0% | -21.5% | 79.6% | -0.52 | -0.47 | -0.66 | -28.5% | 166 | 57.8% | 0.74 | +8.7% |
| `alpha_4954_ethusdt_4h_kalman_efficiency_trend_40_3_0_55_3_30_so` | ETHUSDT | 4h | short_only | -37.4% | -9.0% | 76.4% | -0.14 | -0.52 | 0.89 | +37.1% | 37 | 35.1% | 0.86 | -65.6% |
| `alpha_4955_ethusdt_1h_liquidity_sweep_reversal_60_0_38_16_ls` | ETHUSDT | 1h | long_short | -43.2% | -13.2% | 64.3% | -0.15 | -0.24 | 0.05 | -8.0% | 575 | 53.9% | 0.96 | +8.7% |
| `alpha_4956_ethusdt_1d_gp_ema20_min2_eff_8_sub_ret_0_3_ls` | ETHUSDT | 1d | long_short | -87.4% | -29.2% | 92.7% | -0.64 | -0.83 | -0.19 | -25.2% | 34 | 35.3% | 0.52 | +117.0% |
| `alpha_4957_ethusdt_1h_comp_heiken_ma_donchian_b_filter_so` | ETHUSDT | 1h | short_only | -65.0% | -23.1% | 72.5% | -0.61 | -1.20 | 0.46 | +13.3% | 445 | 31.5% | 0.85 | +8.7% |
| `alpha_4958_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 4h | short_only | +15.7% | +3.0% | 32.3% | 0.27 | 0.48 | -0.36 | -7.1% | 61 | 41.0% | 1.22 | -65.6% |
| `alpha_4959_ethusdt_15m_comp_asymmetric_vwap_volum_filter_lo` | ETHUSDT | 15m | long_only | -75.4% | -43.4% | 75.7% | -2.11 | -2.26 | -1.71 | -27.1% | 1,293 | 35.5% | 0.76 | -59.9% |
| `alpha_4960_ethusdt_1d_hurst_variance_regime_8_48_0_16_1_8_so` | ETHUSDT | 1d | short_only | -80.2% | -23.7% | 83.0% | -0.81 | -0.36 | -1.77 | -64.7% | 71 | 38.0% | 0.54 | +117.0% |
| `alpha_4961_ethusdt_30m_liquidity_sweep_reversal_24_0_28_16_ls` | ETHUSDT | 30m | long_short | -98.7% | -76.4% | 98.8% | -2.39 | -2.39 | -2.41 | -68.6% | 1,612 | 54.2% | 0.72 | -41.2% |
| `alpha_4962_ethusdt_1h_kalman_efficiency_trend_18_3_0_25_3_30_lo` | ETHUSDT | 1h | long_only | -27.2% | -7.6% | 48.4% | -0.06 | 0.41 | -1.23 | -42.7% | 332 | 32.5% | 0.98 | +8.7% |
| `alpha_4963_ethusdt_15m_gp_ema20_min2_ret_16_wick_4_0_3_ls` | ETHUSDT | 15m | long_short | -30.4% | -13.7% | 58.4% | -0.08 | 0.01 | -0.36 | -14.0% | 1,002 | 40.4% | 0.99 | -59.9% |
| `alpha_4964_ethusdt_4h_hurst_variance_regime_8_36_0_12_1_6_ls` | ETHUSDT | 4h | long_short | -89.0% | -35.7% | 93.2% | -0.53 | -0.54 | -0.49 | -46.0% | 904 | 46.1% | 0.87 | -65.6% |
| `alpha_4965_ethusdt_1d_vwap_volume_dislocation_72_2_0_1_45_absorp` | ETHUSDT | 1d | short_only | -46.9% | -10.0% | 49.6% | -0.36 | -0.33 | -0.43 | -16.8% | 12 | 16.7% | 0.31 | +117.0% |
| `alpha_4966_ethusdt_5m_gp_sub_ema20_ret_4_max2_fun_0_5_lo` | ETHUSDT | 5m | long_only | -0.7% | -0.5% | 7.0% | -0.03 | 0.14 | -0.33 | -1.4% | 42 | 35.7% | 0.98 | -37.7% |
| `alpha_4967_ethusdt_30m_kalman_efficiency_trend_28_8_0_4_3_30_ls` | ETHUSDT | 30m | long_short | -72.6% | -34.9% | 78.8% | -0.53 | -0.57 | -0.41 | -26.7% | 684 | 31.6% | 0.90 | -41.2% |
| `alpha_4968_ethusdt_1h_asymmetric_semivariance_24_0_22_contrarian` | ETHUSDT | 1h | short_only | -72.1% | -27.3% | 82.2% | -0.42 | -0.94 | 0.75 | +34.2% | 602 | 58.8% | 0.87 | +8.7% |
| `alpha_4969_nasdaq_4h_gp_ema20_min2_ret_32_sub_fu_0_45_so` | NASDAQ | 4h | short_only | -9.9% | -14.0% | 16.5% | -0.70 | -2.44 | 1.19 | +6.2% | 15 | 40.0% | 0.46 | +8.2% |
| `alpha_4970_nasdaq_1h_liquidity_sweep_reversal_60_0_38_6_so` | NASDAQ | 1h | short_only | -8.4% | -11.9% | 11.7% | -1.24 | -3.00 | 1.11 | +2.9% | 90 | 42.2% | 0.69 | +8.0% |
| `alpha_4971_nasdaq_1d_gp_ema20_min2_ret_8_sub_eff_0_35_so` | NASDAQ | 1d | short_only | +6.2% | +9.0% | 9.7% | 0.59 | -0.81 | 1.81 | +10.2% | 2 | 50.0% | 2.77 | +8.4% |
| `alpha_4972_nasdaq_4h_comp_rsi_regime_donchian_b_filter_so` | NASDAQ | 4h | short_only | -12.0% | -16.9% | 13.7% | -1.02 | -1.05 | -1.14 | -6.2% | 23 | 43.5% | 0.56 | +8.2% |
| `alpha_4973_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | NASDAQ | 1h | long_short | -13.0% | -18.2% | 14.1% | -2.21 | -2.62 | -1.56 | -3.6% | 89 | 33.7% | 0.57 | +8.0% |
| `alpha_4974_nasdaq_30m_kalman_efficiency_trend_18_3_0_55_3_30_so` | NASDAQ | 30m | short_only | -1.2% | -1.7% | 7.1% | -0.09 | -0.69 | 0.77 | +2.3% | 58 | 34.5% | 0.96 | +8.0% |
| `alpha_4975_nasdaq_4h_hurst_variance_regime_6_36_0_2_2_0_ls` | NASDAQ | 4h | long_short | -32.5% | -43.3% | 34.9% | -3.69 | -4.52 | -1.88 | -6.1% | 129 | 34.1% | 0.41 | +8.2% |
| `alpha_4976_nasdaq_1h_asymmetric_semivariance_60_0_22_contrarian` | NASDAQ | 1h | long_only | +3.3% | +4.8% | 11.3% | 0.36 | 1.29 | -1.40 | -6.0% | 52 | 65.4% | 1.15 | +8.0% |
| `alpha_4977_nasdaq_5m_gp_ema20_min2_sub_ret_8_vol_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.1% |
| `alpha_4978_nasdaq_15m_comp_asymmetric_vwap_volum_dip_in_ls` | NASDAQ | 15m | long_short | -5.2% | -7.4% | 8.9% | -0.95 | -3.88 | 1.09 | +2.7% | 104 | 26.9% | 0.74 | +8.2% |
| `alpha_4979_nasdaq_30m_liquidity_sweep_reversal_24_0_28_16_so` | NASDAQ | 30m | short_only | -20.4% | -28.0% | 25.6% | -2.19 | -3.72 | 0.51 | +1.5% | 205 | 42.4% | 0.66 | +8.0% |
| `alpha_4980_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 4h | short_only | +0.3% | +0.4% | 5.0% | 0.09 | -0.16 | 0.33 | +0.8% | 13 | 53.9% | 1.06 | +8.2% |
| `alpha_4981_nasdaq_1h_hurst_variance_regime_6_48_0_12_1_6_lo` | NASDAQ | 1h | long_only | -29.0% | -39.0% | 31.5% | -3.57 | -1.77 | -6.74 | -21.3% | 292 | 32.9% | 0.57 | +8.0% |
| `alpha_4982_nasdaq_15m_gp_ema20_min2_mul_fundz_42_0_3_ls` | NASDAQ | 15m | long_short | -22.7% | -31.0% | 23.6% | -4.25 | -6.08 | -1.73 | -4.1% | 137 | 32.9% | 0.40 | +8.2% |
| `alpha_4983_nasdaq_4h_kalman_efficiency_trend_40_3_0_25_3_30_so` | NASDAQ | 4h | short_only | -18.8% | -26.0% | 21.3% | -1.78 | -3.18 | -0.81 | -4.7% | 13 | 15.4% | 0.18 | +8.2% |
| `alpha_4984_nasdaq_30m_comp_rsi_regime_ibs_revers_dip_in_ls` | NASDAQ | 30m | long_short | -78.3% | -89.0% | 78.5% | -16.60 | -18.65 | -13.89 | -38.0% | 1,354 | 31.4% | 0.31 | +8.0% |
| `alpha_4985_nasdaq_1h_kalman_efficiency_trend_28_3_0_55_3_30_so` | NASDAQ | 1h | short_only | -14.9% | -20.8% | 16.6% | -2.21 | -1.36 | -3.57 | -10.0% | 30 | 30.0% | 0.32 | +8.0% |
| `alpha_4986_nasdaq_30m_gp_ema20_min2_mul_ret_4_ret_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.0% |
| `alpha_4987_nasdaq_1h_asymmetric_semivariance_60_0_32_contrarian` | NASDAQ | 1h | long_only | +6.2% | +9.0% | 10.3% | 0.63 | 1.24 | -0.44 | -2.0% | 45 | 73.3% | 1.33 | +8.0% |
| `alpha_4988_nasdaq_1d_gp_ema20_max2_mul_fundz_9_v_0_3_ls` | NASDAQ | 1d | long_short | -5.3% | -7.6% | 19.9% | -0.27 | 0.82 | -1.72 | -10.7% | 4 | 50.0% | 0.61 | +8.4% |
| `alpha_4989_nasdaq_1h_liquidity_sweep_reversal_60_0_38_10_so` | NASDAQ | 1h | short_only | -4.3% | -6.2% | 12.4% | -0.47 | -2.29 | 2.62 | +8.0% | 78 | 50.0% | 0.88 | +8.0% |
| `alpha_4990_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 4h | short_only | +3.3% | +4.9% | 4.6% | 0.56 | 0.06 | 1.26 | +3.3% | 10 | 40.0% | 1.61 | +8.2% |
| `alpha_4991_nasdaq_15m_comp_asymmetric_liquidity_dip_in_ls` | NASDAQ | 15m | long_short | -26.7% | -36.1% | 27.5% | -4.24 | -5.38 | -3.13 | -9.2% | 278 | 32.7% | 0.51 | +8.2% |
| `alpha_4992_nasdaq_4h_hurst_variance_regime_6_48_0_12_1_6_ls` | NASDAQ | 4h | long_short | -28.5% | -38.4% | 33.1% | -2.66 | -3.98 | -0.30 | -1.7% | 149 | 33.6% | 0.53 | +8.2% |
| `alpha_4993_nasdaq_30m_liquidity_sweep_reversal_24_0_28_6_lo` | NASDAQ | 30m | long_only | -7.1% | -10.1% | 15.1% | -0.92 | -0.12 | -2.27 | -6.4% | 239 | 42.7% | 0.86 | +8.0% |
| `alpha_4994_nasdaq_30m_kalman_efficiency_trend_18_5_0_25_3_30_so` | NASDAQ | 30m | short_only | -12.1% | -17.0% | 16.5% | -1.13 | -2.47 | 0.85 | +3.2% | 110 | 30.9% | 0.75 | +8.0% |
| `alpha_4995_nasdaq_1h_comp_heiken_ma_liquidity_dip_in_lo` | NASDAQ | 1h | long_only | -3.8% | -5.4% | 7.8% | -0.94 | 0.40 | -3.72 | -4.7% | 56 | 30.4% | 0.72 | +8.0% |
| `alpha_4996_nasdaq_5m_gp_ema20_min2_fundz_21_mul_0_5_lo` | NASDAQ | 5m | long_only | -0.5% | -0.7% | 0.5% | -2.50 | -2.74 | -2.21 | -0.1% | 5 | 0.0% | 0.00 | +8.1% |
| `alpha_4997_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | NASDAQ | 1h | long_short | -14.2% | -19.8% | 15.5% | -2.01 | -1.73 | -2.54 | -6.9% | 86 | 34.9% | 0.59 | +8.0% |
| `alpha_4998_nasdaq_4h_kalman_efficiency_trend_40_3_0_4_3_30_so` | NASDAQ | 4h | short_only | -9.6% | -13.5% | 11.3% | -1.08 | -2.13 | -0.46 | -2.3% | 7 | 28.6% | 0.10 | +8.2% |
| `alpha_4999_nasdaq_1h_hurst_variance_regime_6_48_0_16_1_8_lo` | NASDAQ | 1h | long_only | -24.4% | -33.3% | 27.8% | -3.21 | -2.13 | -5.08 | -15.7% | 256 | 32.4% | 0.58 | +8.0% |
| `alpha_5000_nasdaq_15m_gp_ema20_min2_wick_4_zs24_r_0_3_ls` | NASDAQ | 15m | long_short | -37.5% | -49.3% | 43.0% | -2.67 | -5.06 | 0.76 | +4.0% | 320 | 37.2% | 0.67 | +8.2% |
| `alpha_5001_nasdaq_30m_comp_heiken_ma_donchian_b_filter_so` | NASDAQ | 30m | short_only | -14.5% | -20.2% | 14.9% | -1.42 | -2.37 | -0.29 | -1.7% | 156 | 28.2% | 0.73 | +8.0% |
| `alpha_5002_nasdaq_1h_asymmetric_semivariance_60_0_42_contrarian` | NASDAQ | 1h | long_only | +12.0% | +17.7% | 9.3% | 1.23 | 2.32 | -0.76 | -2.8% | 39 | 69.2% | 1.80 | +8.0% |
| `alpha_5003_nasdaq_1d_gp_ema20_min2_max2_ret_8_wi_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.4% |
| `alpha_5004_nasdaq_30m_liquidity_sweep_reversal_24_0_38_6_so` | NASDAQ | 30m | short_only | -25.0% | -33.9% | 26.0% | -4.04 | -4.47 | -2.91 | -5.5% | 256 | 33.2% | 0.50 | +8.0% |
| `alpha_5005_nasdaq_4h_comp_rsi_regime_ibs_revers_dip_in_ls` | NASDAQ | 4h | long_short | -7.3% | -10.4% | 11.1% | -0.68 | -0.94 | -0.39 | -2.1% | 152 | 54.6% | 0.88 | +8.2% |
| `alpha_5006_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | NASDAQ | 4h | short_only | +1.5% | +2.2% | 2.5% | 0.56 | 0.82 | 0.64 | +0.9% | 6 | 83.3% | 2.31 | +8.2% |
| `alpha_5007_nasdaq_4h_hurst_variance_regime_6_48_0_16_1_8_ls` | NASDAQ | 4h | long_short | -30.3% | -40.6% | 33.9% | -3.03 | -3.97 | -1.34 | -5.6% | 147 | 32.6% | 0.49 | +8.2% |
| `alpha_5008_nasdaq_1h_kalman_efficiency_trend_28_5_0_25_3_30_so` | NASDAQ | 1h | short_only | -6.9% | -9.9% | 8.7% | -0.71 | -0.79 | -0.56 | -1.9% | 45 | 26.7% | 0.68 | +8.0% |
| `alpha_5009_nasdaq_5m_gp_ema20_min2_ret_8_volr_8_0_5_lo` | NASDAQ | 5m | long_only | -0.8% | -1.1% | 0.9% | -2.14 | -2.56 | 0.00 | +0.0% | 4 | 0.0% | 0.00 | +8.1% |
| `alpha_5010_nasdaq_15m_comp_rsi_regime_vwap_volum_dip_in_lo` | NASDAQ | 15m | long_only | -0.9% | -1.3% | 0.9% | -1.92 | -1.36 | -3.01 | -0.7% | 4 | 0.0% | 0.00 | +8.2% |
| `alpha_5011_nasdaq_1h_liquidity_sweep_reversal_60_0_38_16_so` | NASDAQ | 1h | short_only | -9.8% | -13.9% | 16.1% | -1.20 | -3.09 | 2.03 | +5.9% | 60 | 38.3% | 0.70 | +8.0% |
| `alpha_5012_nasdaq_30m_kalman_efficiency_trend_40_3_0_4_3_30_ls` | NASDAQ | 30m | long_short | -13.9% | -19.4% | 16.0% | -1.27 | -1.46 | -0.99 | -4.3% | 107 | 37.4% | 0.73 | +8.0% |
| `alpha_5013_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 1h | long_only | -14.3% | -20.0% | 14.7% | -2.22 | -1.97 | -2.78 | -7.9% | 117 | 39.3% | 0.59 | +8.0% |
| `alpha_5014_nasdaq_30m_gp_sub_ema20_ret_4_min2_gt0_0_5_lo` | NASDAQ | 30m | long_only | +1.3% | +1.8% | 1.4% | 0.59 | 1.24 | -1.86 | -0.8% | 15 | 60.0% | 1.48 | +8.0% |
| `alpha_5015_nasdaq_1h_asymmetric_semivariance_36_0_32_contrarian` | NASDAQ | 1h | short_only | -5.3% | -7.6% | 13.8% | -0.44 | -1.70 | 1.71 | +6.5% | 72 | 41.7% | 0.87 | +8.0% |
| `alpha_5016_nasdaq_4h_hurst_variance_regime_6_48_0_2_2_0_ls` | NASDAQ | 4h | long_short | -26.0% | -35.3% | 30.0% | -2.95 | -3.56 | -2.19 | -8.5% | 129 | 31.8% | 0.47 | +8.2% |
| `alpha_5017_nasdaq_1d_gp_ema20_min2_fundz_21_volr_0_3_ls` | NASDAQ | 1d | long_short | +10.0% | +14.7% | 13.4% | 0.72 | -0.47 | 2.47 | +15.5% | 2 | 50.0% | 217.40 | +8.4% |
| `alpha_5018_nasdaq_4h_kalman_efficiency_trend_40_3_0_55_3_30_so` | NASDAQ | 4h | short_only | -13.1% | -18.3% | 14.2% | -1.55 | -2.33 | -1.27 | -5.6% | 7 | 14.3% | 0.02 | +8.2% |
| `alpha_5019_nasdaq_15m_comp_asymmetric_liquidity_dip_in_lo` | NASDAQ | 15m | long_only | -17.6% | -24.3% | 18.6% | -3.22 | -5.34 | -1.64 | -4.5% | 146 | 34.2% | 0.47 | +8.2% |
| `alpha_5020_nasdaq_30m_liquidity_sweep_reversal_24_0_38_16_ls` | NASDAQ | 30m | long_short | -30.0% | -40.3% | 34.3% | -2.82 | -2.89 | -2.65 | -9.9% | 342 | 45.9% | 0.67 | +8.0% |
| `alpha_5021_nasdaq_1h_hurst_variance_regime_6_48_0_2_2_0_lo` | NASDAQ | 1h | long_only | -20.8% | -28.6% | 24.7% | -2.99 | -1.81 | -5.07 | -13.6% | 215 | 29.8% | 0.57 | +8.0% |
| `alpha_5022_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | NASDAQ | 4h | short_only | +1.3% | +1.9% | 3.4% | 0.44 | 0.90 | 0.38 | +0.5% | 6 | 66.7% | 1.69 | +8.2% |
| `alpha_5023_nasdaq_15m_gp_ema20_min2_eff_16_sub_vo_0_35_so` | NASDAQ | 15m | short_only | -6.8% | -9.6% | 12.3% | -0.63 | -2.03 | 1.13 | +4.4% | 100 | 27.0% | 0.82 | +8.2% |

## 2. Cumulative Top-9 Ranking Board (OOS Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | OOS Sharpe | OOS Ret | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_4824_nasdaq_15m_gp_ema20_min2_min2_fundz_9_0_3_ls` | NASDAQ | 15m | 4.26 | +9.6% | 26.1% | 218 | 0.00 | `2026-12-15` |
| **#2** | `alpha_3083_nasdaq_4h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 4h | 3.92 | +11.8% | 13.5% | 40 | 0.00 | `2026-12-12` |
| **#3** | `alpha_4317_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | 3.55 | +7.7% | 12.9% | 94 | 0.00 | `2026-12-14` |
| **#4** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |
| **#5** | `alpha_4520_nasdaq_1h_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 1h | 3.46 | +12.0% | 18.4% | 107 | 0.00 | `2026-12-14` |
| **#6** | `alpha_3694_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 1h | 3.41 | +18.8% | 14.7% | 103 | 0.00 | `2026-12-13` |
| **#7** | `alpha_1699_nasdaq_1h_damped_oscillator_reversion_24_14_1_0_1_5_1` | NASDAQ | 1h | 3.34 | +6.9% | 16.8% | 141 | 0.00 | `2026-12-10` |
| **#8** | `alpha_4700_nasdaq_15m_gp_ema20_min2_fundz_42_ltm0_0_3_ls` | NASDAQ | 15m | 3.20 | +12.5% | 16.4% | 142 | 0.00 | `2026-12-15` |
| **#9** | `alpha_2179_nasdaq_4h_damped_oscillator_reversion_36_14_1_0_1_8_1` | NASDAQ | 4h | 3.19 | +5.6% | 10.7% | 34 | 0.00 | `2026-12-10` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_5017_nasdaq_1d_gp_ema20_min2_fundz_21_volr_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4810_nasdaq_1d_gp_ema20_min2_fundz_21_sub_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_4971_nasdaq_1d_gp_ema20_min2_ret_8_sub_eff_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_4831_nasdaq_1d_gp_ema20_min2_ret_8_sub_ret_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4866_nasdaq_15m_gp_ema20_add_mul_ret_8_wick_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4892_ethusdt_1d_gp_ema20_min2_ret_8_sub_ret_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_4822_nasdaq_4h_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_4855_nasdaq_30m_gp_ema20_max2_mul_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4697_nasdaq_1d_gp_ema20_min2_ret_4_sub_ret_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_4682_nasdaq_1d_gp_ema20_min2_ema8_wick_1_r_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4860_nasdaq_4h_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_4761_ethusdt_1h_liquidity_sweep_reversal_60_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4990_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4840_nasdaq_4h_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_4658_nasdaq_4h_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_4969_nasdaq_4h_gp_ema20_min2_ret_32_sub_fu_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_4917_ethusdt_4h_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4861_nasdaq_1d_gp_ema20_min2_tanh_ret_4_vo_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4530_xauusd_1d_kalman_efficiency_trend_18_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4942_ethusdt_30m_gp_ema20_min2_fundz_42_volr_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4549_xauusd_1d_vwap_volume_dislocation_32_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_4920_ethusdt_1h_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4870_xauusd_1d_gp_ema20_min2_mul_ret_8_wic_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_4954_ethusdt_4h_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4779_ethusdt_1h_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4899_ethusdt_1h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4968_ethusdt_1h_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4794_ethusdt_1h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4741_ethusdt_4h_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4614_ethusdt_1h_gp_ema20_min2_eff_8_mul_ret_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4936_ethusdt_1h_liquidity_sweep_reversal_60_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5006_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_4795_ethusdt_4h_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4631_ethusdt_4h_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4908_ethusdt_1h_comp_rsi_regime_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4675_nasdaq_4h_kalman_efficiency_trend_28_5_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_4777_ethusdt_1h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4572_ethusdt_4h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4957_ethusdt_1h_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4566_ethusdt_4h_gp_ema20_min2_ret_32_sub_fu_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4609_ethusdt_30m_kalman_efficiency_trend_18_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4568_ethusdt_30m_kalman_efficiency_trend_18_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4556_xauusd_1d_kalman_efficiency_trend_12_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_4895_ethusdt_1h_liquidity_sweep_reversal_40_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5022_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_4946_ethusdt_4h_gp_ema20_min2_mul_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4889_ethusdt_4h_gp_ema20_min2_add_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4569_ethusdt_4h_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4595_ethusdt_4h_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4890_ethusdt_30m_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4980_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_4596_ethusdt_15m_gp_ema20_min2_volr_6_24_zs2_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4701_xauusd_1d_kalman_efficiency_trend_28_3_0_25_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4743_ethusdt_15m_gp_ema20_min2_ret_32_sub_re_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4586_ethusdt_1h_asymmetric_semivariance_60_0_32_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4868_xauusd_1d_kalman_efficiency_trend_28_3_0_4_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_4559_xauusd_1d_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `TRADES_LT_30`
- `alpha_4578_ethusdt_4h_kalman_efficiency_trend_28_5_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_4727_xauusd_1d_kalman_efficiency_trend_18_3_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_4703_xauusd_1d_vwap_volume_dislocation_32_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_4538_xauusd_1d_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_4773_ethusdt_1h_kalman_efficiency_trend_28_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4894_ethusdt_4h_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4937_ethusdt_4h_kalman_efficiency_trend_18_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4949_ethusdt_30m_kalman_efficiency_trend_28_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4683_nasdaq_4h_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_4797_ethusdt_1d_gp_ema20_min2_fundz_9_volr_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4803_ethusdt_1h_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4955_ethusdt_1h_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4589_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4696_nasdaq_4h_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE`
- `alpha_4536_xauusd_4h_kalman_efficiency_trend_18_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4863_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE`
- `alpha_4553_xauusd_1d_hurst_variance_regime_8_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_4778_ethusdt_4h_kalman_efficiency_trend_18_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_4531_xauusd_4h_gp_ema20_min2_min2_eff_32_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4544_xauusd_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4554_xauusd_30m_gp_ema20_min2_max2_ret_8_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4560_xauusd_5m_gp_ema20_min2_mul_vsurge_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4574_ethusdt_5m_gp_ema20_min2_gt05_vsurge_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4584_ethusdt_30m_gp_ema20_min2_ltm05_vsurge_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4590_ethusdt_5m_gp_ema20_min2_sub_ret_32_vs_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4600_ethusdt_1d_gp_ema20_min2_volr_6_24_wic_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4606_ethusdt_5m_gp_ema20_min2_ema20_wick_4_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4628_ethusdt_5m_gp_ema20_wick_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4646_nasdaq_1d_gp_ema20_min2_gt05_ret_32_l_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4652_nasdaq_5m_gp_ema20_min2_min2_ret_32_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4657_nasdaq_4h_gp_ema20_min2_neg_vsurge_36_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4663_nasdaq_30m_gp_ema20_min2_ret_32_sub_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4691_nasdaq_30m_gp_ema20_mul_ret_8_wick_1_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4702_xauusd_4h_gp_ema20_min2_add_wick_12_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4708_xauusd_30m_gp_ema20_min2_neg_vsurge_20_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4725_xauusd_30m_gp_ema20_min2_mul_wick_1_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4730_ethusdt_4h_gp_ema20_min2_mul_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4738_ethusdt_5m_gp_ema20_min2_ltm05_fundz_9_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4754_ethusdt_5m_gp_ema20_min2_ltm05_volr_6_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4767_ethusdt_1d_gp_ema20_min2_max2_ret_8_wi_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4774_ethusdt_5m_gp_ema20_mul_wick_1_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4789_ethusdt_4h_gp_ema20_min2_ret_32_wick_1_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4804_ethusdt_5m_gp_ema20_diff4_eff_8_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4815_nasdaq_5m_gp_ema20_min2_gt05_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4821_nasdaq_4h_gp_ema20_min2_gt05_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4826_nasdaq_30m_gp_ema20_min2_volr_12_48_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4836_nasdaq_5m_gp_ema20_min2_ltm05_ret_16_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4845_nasdaq_1d_gp_ema20_min2_mul_ret_8_wic_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4851_nasdaq_5m_gp_ema20_max2_mul_fundz_9_v_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4875_xauusd_30m_gp_ema20_min2_tanh_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4907_ethusdt_30m_gp_ema20_add_mul_vsurge_20_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4926_ethusdt_1d_gp_ema20_max2_add_fundz_21_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4933_ethusdt_5m_gp_ema20_min2_eff_8_sub_vsu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4952_ethusdt_5m_gp_sub_ema20_volr_6_24_max2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4977_nasdaq_5m_gp_ema20_min2_sub_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4986_nasdaq_30m_gp_ema20_min2_mul_ret_4_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5003_nasdaq_1d_gp_ema20_min2_max2_ret_8_wi_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4922_ethusdt_15m_gp_ema20_min2_ltm05_volr_6_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5009_nasdaq_5m_gp_ema20_min2_ret_8_volr_8_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4610_ethusdt_4h_gp_ema20_min2_ret_32_sub_fu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4570_ethusdt_1d_gp_ema20_mul_sub_ret_8_volr_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4543_xauusd_1d_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4714_xauusd_1d_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4622_ethusdt_4h_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4577_ethusdt_1h_kalman_efficiency_trend_40_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4883_xauusd_1d_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4716_xauusd_4h_comp_hurst_vari_impulse_ef_agree_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4625_ethusdt_30m_kalman_efficiency_trend_18_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4724_xauusd_1d_hurst_variance_regime_8_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4564_xauusd_4h_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4604_ethusdt_1h_kalman_efficiency_trend_40_8_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4711_xauusd_1h_kalman_efficiency_trend_12_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4910_ethusdt_30m_kalman_efficiency_trend_28_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4748_ethusdt_30m_gp_ema20_min2_ret_32_tanh_f_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4846_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4750_ethusdt_1h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4886_xauusd_1h_gp_ema20_min2_max2_wick_12_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4635_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4540_xauusd_1h_kalman_efficiency_trend_12_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4956_ethusdt_1d_gp_ema20_min2_eff_8_sub_ret_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4945_ethusdt_1d_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4848_nasdaq_4h_hurst_variance_regime_6_36_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4835_nasdaq_30m_kalman_efficiency_trend_18_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4644_ethusdt_30m_kalman_efficiency_trend_18_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4598_ethusdt_1h_liquidity_sweep_reversal_40_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4758_ethusdt_4h_kalman_efficiency_trend_18_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4844_nasdaq_1h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4938_ethusdt_15m_gp_ema20_min2_ret_32_sub_vo_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4891_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4900_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4735_ethusdt_1h_liquidity_sweep_reversal_40_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4734_ethusdt_4h_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5001_nasdaq_30m_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4992_nasdaq_4h_hurst_variance_regime_6_48_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4928_ethusdt_30m_kalman_efficiency_trend_28_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4966_ethusdt_5m_gp_sub_ema20_ret_4_max2_fun_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4707_xauusd_4h_kalman_efficiency_trend_28_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4808_ethusdt_30m_kalman_efficiency_trend_28_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4958_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4963_ethusdt_15m_gp_ema20_min2_ret_16_wick_4_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4791_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4620_ethusdt_1h_liquidity_sweep_reversal_40_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4557_xauusd_15m_gp_ema20_min2_sub_ret_8_wic_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5005_nasdaq_4h_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4904_ethusdt_1d_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4642_ethusdt_1d_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4534_xauusd_1h_comp_asymmetric_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4967_ethusdt_30m_kalman_efficiency_trend_28_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4752_ethusdt_30m_kalman_efficiency_trend_28_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4806_ethusdt_1d_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4627_ethusdt_1d_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4965_ethusdt_1d_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4987_nasdaq_1h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4719_xauusd_1h_gp_ema20_min2_max2_wick_12_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4769_ethusdt_30m_kalman_efficiency_trend_28_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4776_ethusdt_1d_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4998_nasdaq_4h_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4964_ethusdt_4h_hurst_variance_regime_8_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4941_ethusdt_1h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4587_ethusdt_30m_kalman_efficiency_trend_18_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4548_xauusd_1h_gp_ema20_min2_eff_32_sub_re_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4653_nasdaq_30m_liquidity_sweep_reversal_24_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4749_ethusdt_1h_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5008_nasdaq_1h_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4541_xauusd_15m_gp_ema20_min2_add_volr_8_32_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4733_ethusdt_1d_gp_ema20_min2_mul_fundz_21_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4597_ethusdt_1d_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4582_ethusdt_1d_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4607_ethusdt_15m_comp_kalman_eff_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4567_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4880_xauusd_15m_gp_ema20_min2_mul_volr_12_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4788_ethusdt_30m_kalman_efficiency_trend_28_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4660_nasdaq_15m_gp_ema20_min2_mul_ret_4_vsu_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4786_ethusdt_1d_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4765_ethusdt_4h_hurst_variance_regime_6_72_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4877_xauusd_4h_liquidity_sweep_reversal_60_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4897_ethusdt_4h_comp_heiken_ma_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4580_ethusdt_1h_liquidity_sweep_reversal_40_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4953_ethusdt_1h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4623_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4864_nasdaq_5m_gp_ema20_min2_mul_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4629_ethusdt_30m_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4611_ethusdt_1d_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4546_xauusd_4h_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4594_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4809_ethusdt_15m_gp_ema20_min2_mul_volr_6_24_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4717_xauusd_1d_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4940_ethusdt_30m_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4911_ethusdt_1h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5002_nasdaq_1h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4768_ethusdt_1h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4666_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4790_ethusdt_1d_hurst_variance_regime_6_96_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4640_ethusdt_5m_gp_sub_ema20_ret_4_min2_ltm_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4633_ethusdt_1d_gp_ema20_neg_ret_4_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4645_ethusdt_15m_gp_ema20_min2_ema20_fundz_2_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4764_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4983_nasdaq_4h_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4745_ethusdt_1d_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4713_xauusd_15m_gp_ema20_min2_sub_ret_8_wic_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4770_ethusdt_30m_liquidity_sweep_reversal_16_0_38_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4935_ethusdt_1d_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4915_ethusdt_1d_hurst_variance_regime_8_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4853_nasdaq_30m_kalman_efficiency_trend_40_3_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4562_xauusd_4h_hurst_variance_regime_4_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4706_xauusd_1d_hurst_variance_regime_8_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4624_ethusdt_15m_gp_ema20_min2_mul_ret_8_vol_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4759_ethusdt_1d_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4918_ethusdt_1d_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4781_ethusdt_4h_hurst_variance_regime_6_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4681_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4639_ethusdt_1h_liquidity_sweep_reversal_40_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4583_ethusdt_4h_hurst_variance_regime_6_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4874_xauusd_4h_kalman_efficiency_trend_28_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4555_xauusd_4h_liquidity_sweep_reversal_24_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4739_ethusdt_1h_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4718_xauusd_4h_hurst_variance_regime_4_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4637_ethusdt_1d_hurst_variance_regime_6_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4927_ethusdt_1h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4599_ethusdt_4h_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5012_nasdaq_30m_kalman_efficiency_trend_40_3_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4551_xauusd_1h_comp_asymmetric_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4885_xauusd_1d_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4626_ethusdt_4h_hurst_variance_regime_6_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4793_ethusdt_5m_gp_min2_diff4_max2_ret_4_wi_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4699_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4817_nasdaq_4h_hurst_variance_regime_4_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4801_ethusdt_1d_hurst_variance_regime_6_96_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4805_ethusdt_4h_hurst_variance_regime_6_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4684_nasdaq_4h_hurst_variance_regime_4_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4747_ethusdt_4h_hurst_variance_regime_6_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4545_xauusd_1d_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4771_ethusdt_1d_hurst_variance_regime_6_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4807_ethusdt_1h_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4592_ethusdt_30m_liquidity_sweep_reversal_16_0_28_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4931_ethusdt_30m_liquidity_sweep_reversal_16_0_38_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4662_nasdaq_1h_kalman_efficiency_trend_18_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4576_ethusdt_1d_hurst_variance_regime_6_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4726_xauusd_4h_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4943_ethusdt_4h_hurst_variance_regime_6_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4732_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4930_ethusdt_1d_hurst_variance_regime_8_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4547_xauusd_4h_hurst_variance_regime_4_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4914_ethusdt_5m_gp_ema20_min2_eff_8_sub_ret_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4710_xauusd_1d_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4715_xauusd_5m_gp_ema20_min2_sub_ret_8_vsu_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4621_ethusdt_1d_hurst_variance_regime_6_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4757_ethusdt_1d_hurst_variance_regime_6_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4667_nasdaq_1d_gp_ema20_sub_gt05_ret_32_vo_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4972_nasdaq_4h_comp_rsi_regime_donchian_b_filter_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4648_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4593_ethusdt_1d_hurst_variance_regime_6_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4740_ethusdt_1d_hurst_variance_regime_6_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4906_ethusdt_4h_hurst_variance_regime_6_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4898_ethusdt_1d_hurst_variance_regime_8_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4602_ethusdt_1h_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4756_ethusdt_30m_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4792_ethusdt_30m_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4962_ethusdt_1h_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4603_ethusdt_30m_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5018_nasdaq_4h_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4924_ethusdt_30m_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4601_ethusdt_4h_hurst_variance_regime_6_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4641_ethusdt_4h_hurst_variance_regime_6_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5007_nasdaq_4h_hurst_variance_regime_6_48_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4901_ethusdt_30m_comp_heiken_ma_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4636_ethusdt_1h_kalman_efficiency_trend_12_5_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4661_nasdaq_30m_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4780_ethusdt_30m_gp_sub_ema20_zs24_ret_8_min_0_5_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4976_nasdaq_1h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4563_xauusd_1d_liquidity_sweep_reversal_40_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4669_nasdaq_4h_hurst_variance_regime_4_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4573_ethusdt_15m_comp_kalman_eff_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4903_ethusdt_30m_liquidity_sweep_reversal_16_0_38_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4829_nasdaq_30m_liquidity_sweep_reversal_24_0_28_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4605_ethusdt_30m_liquidity_sweep_reversal_16_0_28_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4585_ethusdt_1h_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4857_nasdaq_4h_hurst_variance_regime_6_36_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4643_ethusdt_1h_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4651_nasdaq_1h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4617_ethusdt_30m_liquidity_sweep_reversal_16_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4535_xauusd_30m_gp_ema20_sub_gt05_wick_1_mi_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4896_ethusdt_5m_gp_ema20_min2_tanh_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4828_nasdaq_1h_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4608_ethusdt_1d_hurst_variance_regime_6_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4654_nasdaq_4h_hurst_variance_regime_4_72_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4800_ethusdt_1h_kalman_efficiency_trend_12_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4630_ethusdt_1h_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4973_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4746_ethusdt_1h_kalman_efficiency_trend_12_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4905_ethusdt_1h_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4785_ethusdt_30m_liquidity_sweep_reversal_16_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5019_nasdaq_15m_comp_asymmetric_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4925_ethusdt_4h_hurst_variance_regime_6_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4827_nasdaq_1h_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4763_ethusdt_15m_gp_ema20_min2_fundz_42_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4842_nasdaq_4h_comp_hurst_vari_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4959_ethusdt_15m_comp_asymmetric_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4618_ethusdt_15m_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4988_nasdaq_1d_gp_ema20_max2_mul_fundz_9_v_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4982_nasdaq_15m_gp_ema20_min2_mul_fundz_42_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4672_nasdaq_30m_kalman_efficiency_trend_28_8_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4929_ethusdt_15m_comp_asymmetric_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4571_ethusdt_1h_asymmetric_semivariance_60_0_42_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4960_ethusdt_1d_hurst_variance_regime_8_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4841_nasdaq_15m_gp_ema20_min2_sub_ret_8_wic_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4812_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4634_ethusdt_30m_liquidity_sweep_reversal_16_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4679_nasdaq_1h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4619_ethusdt_30m_gp_min2_diff4_sub_wick_12_e_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5014_nasdaq_30m_gp_sub_ema20_ret_4_min2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4913_ethusdt_15m_comp_asymmetric_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4664_nasdaq_1h_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4975_nasdaq_4h_hurst_variance_regime_6_36_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4884_xauusd_4h_hurst_variance_regime_3_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4893_ethusdt_15m_comp_asymmetric_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4649_nasdaq_4h_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4784_ethusdt_1h_hurst_variance_regime_4_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4948_ethusdt_1d_hurst_variance_regime_8_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4902_ethusdt_15m_gp_ema20_min2_mul_fundz_21_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4680_nasdaq_30m_liquidity_sweep_reversal_24_0_28_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4685_nasdaq_1h_kalman_efficiency_trend_18_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4814_nasdaq_30m_kalman_efficiency_trend_28_8_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4909_ethusdt_1h_hurst_variance_regime_4_96_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4847_nasdaq_30m_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5016_nasdaq_4h_hurst_variance_regime_6_48_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4736_ethusdt_15m_comp_asymmetric_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4579_ethusdt_15m_gp_ema20_min2_add_wick_12_w_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4588_ethusdt_1h_hurst_variance_regime_4_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4996_nasdaq_5m_gp_ema20_min2_fundz_21_mul_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4742_ethusdt_30m_liquidity_sweep_reversal_16_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4796_ethusdt_1h_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4993_nasdaq_30m_liquidity_sweep_reversal_24_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4772_ethusdt_15m_comp_hurst_vari_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4830_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4638_ethusdt_15m_comp_hurst_vari_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4944_ethusdt_15m_comp_asymmetric_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4833_nasdaq_4h_hurst_variance_regime_4_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4961_ethusdt_30m_liquidity_sweep_reversal_24_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4755_ethusdt_15m_comp_asymmetric_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4668_nasdaq_1h_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4882_xauusd_5m_gp_ema20_min2_ema8_ret_32_w_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4650_nasdaq_30m_kalman_efficiency_trend_28_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4997_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4751_ethusdt_1h_hurst_variance_regime_4_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4798_ethusdt_30m_liquidity_sweep_reversal_16_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5020_nasdaq_30m_liquidity_sweep_reversal_24_0_38_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4849_nasdaq_1h_kalman_efficiency_trend_28_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4939_ethusdt_1h_hurst_variance_regime_6_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4916_ethusdt_30m_liquidity_sweep_reversal_24_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4947_ethusdt_30m_liquidity_sweep_reversal_24_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4575_ethusdt_30m_liquidity_sweep_reversal_16_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4612_ethusdt_1h_hurst_variance_regime_4_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5013_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4783_ethusdt_15m_gp_ema20_min2_max2_wick_12_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5004_nasdaq_30m_liquidity_sweep_reversal_24_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5010_nasdaq_15m_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4688_nasdaq_30m_kalman_efficiency_trend_28_8_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4674_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4991_nasdaq_15m_comp_asymmetric_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4858_nasdaq_30m_liquidity_sweep_reversal_24_0_38_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4676_nasdaq_1h_hurst_variance_regime_4_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4665_nasdaq_30m_liquidity_sweep_reversal_16_0_38_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4655_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4837_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4985_nasdaq_1h_kalman_efficiency_trend_28_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4782_ethusdt_15m_comp_hurst_vari_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4995_nasdaq_1h_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4656_nasdaq_15m_comp_asymmetric_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4820_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4581_ethusdt_30m_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4673_nasdaq_5m_gp_min2_diff4_sub_ret_8_eff_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4843_nasdaq_30m_liquidity_sweep_reversal_24_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4766_ethusdt_30m_comp_rsi_regime_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4859_nasdaq_15m_comp_asymmetric_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4825_nasdaq_30m_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4690_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5021_nasdaq_1h_hurst_variance_regime_6_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4999_nasdaq_1h_hurst_variance_regime_6_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4819_nasdaq_15m_comp_asymmetric_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4802_ethusdt_15m_comp_hurst_vari_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4850_nasdaq_15m_comp_asymmetric_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4854_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4839_nasdaq_1h_hurst_variance_regime_6_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4670_nasdaq_15m_comp_asymmetric_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4981_nasdaq_1h_hurst_variance_regime_6_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4832_nasdaq_15m_comp_asymmetric_donchian_b_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4698_nasdaq_1h_hurst_variance_regime_6_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4695_nasdaq_15m_comp_asymmetric_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4862_nasdaq_1h_hurst_variance_regime_6_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4865_nasdaq_30m_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4678_nasdaq_30m_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4591_ethusdt_15m_comp_kalman_eff_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4823_nasdaq_1h_hurst_variance_regime_4_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4659_nasdaq_1h_hurst_variance_regime_4_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_4984_nasdaq_30m_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

# Alpha_mining — Alpha Mining Daily Summary (2026-12-13)

- **Generated (UTC):** `2026-12-13T00:36:08Z`
- **Models Tested Today:** `188` (`ETHUSDT`: 80, `NASDAQ`: 80, `XAUUSD`: 28) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `3737`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=3737` trials = `0.979493`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-13 — 188 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_3550_xauusd_4h_gp_ema20_min2_mul_eff_16_wi_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +107.1% |
| `alpha_3551_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_thrust` | XAUUSD | 1d | long_only | +44.9% | +6.4% | 21.5% | 0.65 | 0.71 | 0.67 | +17.7% | 29 | 62.1% | 2.57 | +101.1% |
| `alpha_3552_xauusd_1d_kalman_efficiency_trend_28_8_0_55_3_30_ls` | XAUUSD | 1d | long_short | +22.8% | +3.5% | 28.7% | 0.30 | -0.35 | 1.07 | +48.6% | 27 | 33.3% | 1.58 | +101.1% |
| `alpha_3553_xauusd_4h_comp_kalman_eff_impulse_ef_agree_so` | XAUUSD | 4h | short_only | -22.6% | -5.0% | 31.8% | -0.65 | -0.95 | -0.43 | -7.6% | 148 | 41.2% | 0.68 | +107.1% |
| `alpha_3554_xauusd_1d_asymmetric_semivariance_60_0_42_momentum_lo` | XAUUSD | 1d | long_only | +6.2% | +1.0% | 25.7% | 0.14 | 0.35 | 0.03 | -2.7% | 12 | 50.0% | 1.33 | +101.1% |
| `alpha_3555_xauusd_1h_gp_ema20_min2_max2_wick_12_0_3_ls` | XAUUSD | 1h | long_short | -58.9% | -19.9% | 67.0% | -1.09 | -1.59 | -0.33 | -11.8% | 402 | 37.3% | 0.66 | +104.5% |
| `alpha_3556_xauusd_4h_kalman_efficiency_trend_18_3_0_4_3_30_so` | XAUUSD | 4h | short_only | -5.3% | -1.1% | 19.8% | -0.09 | -0.38 | 0.26 | +3.6% | 64 | 34.4% | 0.90 | +107.1% |
| `alpha_3557_xauusd_1d_hurst_variance_regime_6_72_0_12_1_6_lo` | XAUUSD | 1d | long_only | -3.1% | -0.5% | 18.0% | -0.02 | 0.07 | -0.13 | -4.0% | 56 | 48.2% | 0.97 | +101.1% |
| `alpha_3558_xauusd_1h_comp_kalman_eff_donchian_b_filter_lo` | XAUUSD | 1h | long_only | +28.5% | +6.5% | 19.3% | 0.52 | 0.51 | 0.54 | +9.6% | 279 | 42.3% | 1.25 | +104.5% |
| `alpha_3559_xauusd_4h_liquidity_sweep_reversal_24_0_28_10_so` | XAUUSD | 4h | short_only | -26.7% | -6.0% | 40.4% | -0.50 | -0.35 | -0.75 | -17.3% | 207 | 46.9% | 0.76 | +107.1% |
| `alpha_3560_xauusd_30m_gp_sub_ema20_ret_4_max2_gt0_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +84.7% |
| `alpha_3561_xauusd_1d_comp_heiken_ma_donchian_b_filter_ls` | XAUUSD | 1d | long_short | +72.2% | +9.5% | 22.8% | 0.66 | 0.47 | 0.97 | +40.7% | 48 | 43.8% | 2.16 | +101.1% |
| `alpha_3562_xauusd_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | XAUUSD | 4h | long_only | -5.1% | -1.0% | 12.6% | -0.16 | -0.59 | 0.30 | +3.3% | 119 | 51.3% | 0.91 | +107.1% |
| `alpha_3563_xauusd_15m_gp_ema20_min2_mul_ret_8_vol_0_3_ls` | XAUUSD | 15m | long_short | -42.1% | -19.9% | 44.2% | -1.39 | -2.06 | -0.41 | -6.9% | 1,018 | 32.1% | 0.79 | +60.9% |
| `alpha_3564_xauusd_1d_liquidity_sweep_reversal_16_0_38_10_so` | XAUUSD | 1d | short_only | -39.2% | -8.0% | 54.8% | -0.56 | -0.43 | -0.78 | -25.5% | 52 | 42.3% | 0.46 | +101.1% |
| `alpha_3565_xauusd_4h_hurst_variance_regime_3_96_0_12_1_6_lo` | XAUUSD | 4h | long_only | -10.7% | -2.3% | 21.1% | -0.25 | -0.77 | 0.40 | +5.9% | 445 | 43.6% | 0.91 | +107.1% |
| `alpha_3566_xauusd_5m_gp_ema20_min2_max2_volr_8_3_0_5_lo` | XAUUSD | 5m | long_only | +1.8% | +1.2% | 4.3% | 0.47 | 0.72 | -0.12 | -0.2% | 51 | 39.2% | 1.31 | +9.2% |
| `alpha_3567_xauusd_1d_asymmetric_semivariance_36_0_42_momentum_so` | XAUUSD | 1d | short_only | -28.0% | -5.3% | 37.5% | -0.56 | -0.61 | -0.51 | -11.2% | 20 | 30.0% | 0.27 | +101.1% |
| `alpha_3568_xauusd_4h_kalman_efficiency_trend_18_5_0_4_3_30_ls` | XAUUSD | 4h | long_short | +32.8% | +5.8% | 22.7% | 0.44 | 0.43 | 0.50 | +13.4% | 180 | 41.7% | 1.28 | +107.1% |
| `alpha_3569_xauusd_1h_comp_kalman_eff_donchian_b_filter_ls` | XAUUSD | 1h | long_short | +20.7% | +4.8% | 22.3% | 0.35 | 0.02 | 0.86 | +23.4% | 530 | 38.7% | 1.11 | +104.5% |
| `alpha_3570_xauusd_1d_vwap_volume_dislocation_20_1_6_1_25_thrust` | XAUUSD | 1d | long_short | +36.9% | +5.4% | 19.0% | 0.47 | 0.34 | 0.69 | +21.6% | 94 | 46.8% | 1.38 | +101.1% |
| `alpha_3571_xauusd_1d_kalman_efficiency_trend_12_8_0_4_3_30_so` | XAUUSD | 1d | short_only | -2.7% | -0.5% | 22.9% | -0.01 | -0.28 | 0.35 | +6.6% | 22 | 40.9% | 0.96 | +101.1% |
| `alpha_3572_xauusd_30m_gp_ema20_min2_eff_16_wick_4_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +84.7% |
| `alpha_3573_xauusd_4h_liquidity_sweep_reversal_24_0_28_16_so` | XAUUSD | 4h | short_only | -43.7% | -10.9% | 51.4% | -0.83 | -0.63 | -1.18 | -27.7% | 174 | 46.5% | 0.63 | +107.1% |
| `alpha_3574_xauusd_1d_hurst_variance_regime_6_72_0_16_1_8_lo` | XAUUSD | 1d | long_only | -3.4% | -0.6% | 15.5% | -0.04 | -0.06 | -0.02 | -1.5% | 48 | 50.0% | 0.95 | +101.1% |
| `alpha_3575_xauusd_15m_gp_ema20_min2_min2_wick_12_0_3_ls` | XAUUSD | 15m | long_short | -47.3% | -22.9% | 52.1% | -2.02 | -3.68 | 0.61 | +6.3% | 808 | 34.8% | 0.70 | +60.9% |
| `alpha_3576_xauusd_4h_comp_kalman_eff_vwap_volum_filter_so` | XAUUSD | 4h | short_only | -2.1% | -0.4% | 17.8% | -0.03 | -0.13 | 0.07 | +0.3% | 158 | 44.3% | 0.99 | +107.1% |
| `alpha_3577_xauusd_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | XAUUSD | 4h | long_only | +0.8% | +0.2% | 12.1% | 0.06 | -0.24 | 0.37 | +4.9% | 106 | 49.1% | 1.05 | +107.1% |
| `alpha_3578_ethusdt_4h_gp_sub_ema20_ret_4_min2_gt0_0_5_lo` | ETHUSDT | 4h | long_only | +11.4% | +2.2% | 11.8% | 0.31 | 0.43 | 0.10 | +0.7% | 9 | 33.3% | 1.91 | -61.6% |
| `alpha_3579_ethusdt_1d_kalman_efficiency_trend_28_8_0_55_3_30_so` | ETHUSDT | 1d | short_only | -45.6% | -9.7% | 71.5% | -0.09 | -0.62 | 1.07 | +82.5% | 13 | 46.1% | 0.82 | +147.1% |
| `alpha_3580_ethusdt_30m_comp_asymmetric_donchian_b_filter_so` | ETHUSDT | 30m | short_only | -47.4% | -19.2% | 54.5% | -0.45 | -0.85 | 0.56 | +12.5% | 536 | 36.0% | 0.91 | -38.8% |
| `alpha_3581_ethusdt_4h_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 4h | long_short | +141.0% | +19.3% | 41.2% | 0.64 | 0.52 | 0.92 | +53.9% | 364 | 44.8% | 1.24 | -61.6% |
| `alpha_3582_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_3_ls` | ETHUSDT | 1d | long_short | -57.0% | -13.1% | 82.7% | -0.16 | -0.01 | -0.53 | -40.0% | 16 | 37.5% | 0.69 | +147.1% |
| `alpha_3583_ethusdt_1h_liquidity_sweep_reversal_40_0_38_6_lo` | ETHUSDT | 1h | long_only | +18.3% | +4.3% | 26.0% | 0.31 | 0.45 | 0.03 | -2.6% | 461 | 56.0% | 1.09 | +9.3% |
| `alpha_3584_ethusdt_4h_kalman_efficiency_trend_18_8_0_4_3_30_so` | ETHUSDT | 4h | short_only | +35.2% | +6.2% | 55.2% | 0.35 | 0.34 | 0.37 | +11.1% | 98 | 39.8% | 1.26 | -61.6% |
| `alpha_3585_ethusdt_1d_vwap_volume_dislocation_32_2_0_1_45_thrust` | ETHUSDT | 1d | short_only | -32.7% | -6.4% | 64.8% | -0.09 | -0.30 | 0.37 | +12.8% | 24 | 41.7% | 0.82 | +147.1% |
| `alpha_3586_ethusdt_4h_asymmetric_semivariance_60_0_42_contrarian` | ETHUSDT | 4h | long_only | -68.0% | -20.4% | 71.9% | -0.36 | -0.13 | -0.88 | -48.4% | 50 | 54.0% | 0.66 | -61.6% |
| `alpha_3587_ethusdt_1h_gp_sub_ema20_fundz_42_min2_0_3_ls` | ETHUSDT | 1h | long_short | -66.9% | -24.2% | 68.7% | -0.40 | -0.31 | -0.60 | -38.0% | 858 | 45.2% | 0.92 | +9.3% |
| `alpha_3588_ethusdt_1d_comp_kalman_eff_ibs_revers_dip_in_so` | ETHUSDT | 1d | short_only | -71.5% | -18.9% | 87.3% | -0.38 | -0.74 | 0.50 | +22.7% | 72 | 59.7% | 0.77 | +147.1% |
| `alpha_3589_ethusdt_1h_hurst_variance_regime_3_72_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -95.8% | -54.7% | 95.8% | -2.94 | -2.61 | -3.63 | -71.6% | 1,402 | 35.7% | 0.56 | +9.3% |
| `alpha_3590_ethusdt_30m_gp_ema20_min2_mul_ret_8_vsu_0_5_lo` | ETHUSDT | 30m | long_only | +16.9% | +5.3% | 9.3% | 0.64 | 0.33 | 1.19 | +11.5% | 35 | 57.1% | 1.75 | -38.8% |
| `alpha_3591_ethusdt_4h_comp_asymmetric_liquidity_dip_in_so` | ETHUSDT | 4h | short_only | +13.2% | +2.5% | 34.3% | 0.22 | 0.40 | -0.43 | -10.7% | 76 | 54.0% | 1.17 | -61.6% |
| `alpha_3592_ethusdt_1h_kalman_efficiency_trend_28_5_0_25_3_30_ls` | ETHUSDT | 1h | long_short | +21.1% | +4.9% | 59.0% | 0.34 | 0.72 | -0.43 | -35.9% | 481 | 32.2% | 1.10 | +9.3% |
| `alpha_3593_ethusdt_1d_hurst_variance_regime_8_96_0_2_2_0_ls` | ETHUSDT | 1d | long_short | -88.6% | -30.4% | 91.7% | -0.88 | -0.86 | -0.94 | -57.3% | 74 | 29.7% | 0.44 | +147.1% |
| `alpha_3594_ethusdt_5m_gp_ema20_max2_ret_32_wick_4_0_5_lo` | ETHUSDT | 5m | long_only | -71.8% | -57.6% | 77.7% | -2.33 | -2.32 | -2.37 | -34.2% | 869 | 31.1% | 0.73 | -39.6% |
| `alpha_3595_ethusdt_4h_liquidity_sweep_reversal_24_0_38_16_so` | ETHUSDT | 4h | short_only | -79.2% | -27.0% | 87.5% | -0.55 | -0.61 | -0.39 | -27.9% | 162 | 59.9% | 0.79 | -61.6% |
| `alpha_3596_ethusdt_1d_asymmetric_semivariance_60_0_32_contrarian` | ETHUSDT | 1d | short_only | -100.0% | -12.7% | 100.0% | 0.44 | 0.49 | 0.80 | -100.0% | 16 | 50.0% | 0.85 | +147.1% |
| `alpha_3597_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp` | ETHUSDT | 1h | long_only | -64.6% | -22.9% | 69.8% | -1.21 | -1.16 | -1.30 | -29.4% | 527 | 50.3% | 0.74 | +9.3% |
| `alpha_3598_ethusdt_15m_gp_min2_diff4_mul_eff_8_ret_0_3_ls` | ETHUSDT | 15m | long_short | -94.7% | -69.6% | 95.1% | -3.35 | -3.02 | -4.42 | -61.2% | 3,376 | 42.6% | 0.76 | -57.2% |
| `alpha_3599_ethusdt_30m_comp_asymmetric_vwap_volum_dip_in_lo` | ETHUSDT | 30m | long_only | -25.9% | -9.5% | 33.6% | -0.64 | -0.96 | 0.08 | +0.2% | 169 | 42.0% | 0.76 | -38.8% |
| `alpha_3600_ethusdt_4h_hurst_variance_regime_8_36_0_16_1_8_lo` | ETHUSDT | 4h | long_only | -53.3% | -14.1% | 65.4% | -0.23 | -0.31 | -0.04 | -13.1% | 395 | 42.8% | 0.91 | -61.6% |
| `alpha_3601_ethusdt_1h_comp_hurst_vari_vwap_volum_dip_in_ls` | ETHUSDT | 1h | long_short | -77.1% | -30.8% | 79.4% | -0.77 | -0.97 | -0.33 | -21.6% | 806 | 53.6% | 0.84 | +9.3% |
| `alpha_3602_ethusdt_1d_kalman_efficiency_trend_40_3_0_25_3_30_so` | ETHUSDT | 1d | short_only | -23.1% | -4.3% | 56.1% | 0.03 | -0.43 | 0.92 | +62.7% | 12 | 33.3% | 0.96 | +147.1% |
| `alpha_3603_ethusdt_4h_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 4h | long_short | +97.3% | +14.6% | 43.1% | 0.53 | 0.47 | 0.65 | +32.7% | 312 | 43.0% | 1.21 | -61.6% |
| `alpha_3604_ethusdt_1h_liquidity_sweep_reversal_24_0_38_16_so` | ETHUSDT | 1h | short_only | -84.8% | -37.7% | 87.7% | -1.12 | -1.20 | -0.92 | -36.7% | 517 | 52.6% | 0.72 | +9.3% |
| `alpha_3605_ethusdt_1d_asymmetric_semivariance_60_0_42_contrarian` | ETHUSDT | 1d | short_only | +1.3% | +0.2% | 83.1% | 0.38 | 0.55 | 0.27 | -47.7% | 10 | 60.0% | 1.35 | +147.1% |
| `alpha_3606_ethusdt_15m_gp_min2_diff4_sub_ret_32_ef_0_3_ls` | ETHUSDT | 15m | long_short | -95.5% | -71.7% | 95.8% | -5.36 | -5.05 | -6.19 | -63.1% | 3,001 | 41.9% | 0.62 | -57.2% |
| `alpha_3607_ethusdt_4h_kalman_efficiency_trend_12_8_0_4_3_30_lo` | ETHUSDT | 4h | long_only | +33.1% | +5.9% | 55.1% | 0.34 | 0.54 | -0.18 | -17.9% | 129 | 28.7% | 1.24 | -61.6% |
| `alpha_3608_ethusdt_1d_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 1d | short_only | +1.2% | +0.2% | 35.2% | 0.10 | 0.28 | -0.22 | -12.4% | 16 | 37.5% | 1.16 | +147.1% |
| `alpha_3609_ethusdt_5m_gp_sub_min2_neg_vsurge_36_v_0_5_lo` | ETHUSDT | 5m | long_only | +0.1% | +0.1% | 0.3% | 0.82 | 0.99 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | -39.6% |
| `alpha_3610_ethusdt_1h_hurst_variance_regime_3_72_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -92.8% | -48.3% | 92.8% | -2.86 | -2.55 | -3.57 | -63.0% | 1,010 | 33.5% | 0.51 | +9.3% |
| `alpha_3611_ethusdt_30m_comp_asymmetric_vwap_volum_dip_in_ls` | ETHUSDT | 30m | long_short | -50.7% | -20.9% | 53.4% | -1.14 | -1.51 | -0.18 | -4.0% | 333 | 40.5% | 0.72 | -38.8% |
| `alpha_3612_ethusdt_4h_asymmetric_semivariance_36_0_22_contrarian` | ETHUSDT | 4h | short_only | -84.3% | -30.9% | 92.5% | -0.43 | -0.58 | -0.01 | -15.6% | 131 | 62.6% | 0.81 | -61.6% |
| `alpha_3613_ethusdt_4h_liquidity_sweep_reversal_40_0_28_6_so` | ETHUSDT | 4h | short_only | -52.9% | -14.0% | 63.8% | -0.51 | -0.29 | -0.96 | -35.3% | 172 | 54.1% | 0.79 | -61.6% |
| `alpha_3614_ethusdt_1h_kalman_efficiency_trend_28_5_0_4_3_30_ls` | ETHUSDT | 1h | long_short | +45.9% | +9.9% | 50.4% | 0.43 | 0.64 | -0.00 | -13.2% | 395 | 33.2% | 1.14 | +9.3% |
| `alpha_3615_ethusdt_30m_gp_sub_ema20_ret_4_max2_gt0_0_5_lo` | ETHUSDT | 30m | long_only | -3.2% | -1.1% | 5.7% | -0.47 | -1.02 | 1.29 | +2.0% | 7 | 42.9% | 0.43 | -38.8% |
| `alpha_3616_ethusdt_1d_hurst_variance_regime_3_72_0_16_1_8_so` | ETHUSDT | 1d | short_only | -61.2% | -14.6% | 65.9% | -0.61 | -0.37 | -1.08 | -40.9% | 52 | 34.6% | 0.56 | +147.1% |
| `alpha_3617_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_absorpt` | ETHUSDT | 1h | long_short | +13.0% | +3.1% | 12.4% | 0.42 | 0.04 | 1.57 | +13.0% | 108 | 58.3% | 1.26 | +9.3% |
| `alpha_3618_ethusdt_4h_comp_heiken_ma_donchian_b_filter_lo` | ETHUSDT | 4h | long_only | +6.4% | +1.3% | 50.8% | 0.21 | 0.15 | 0.39 | +12.0% | 150 | 27.3% | 1.14 | -61.6% |
| `alpha_3619_ethusdt_1h_liquidity_sweep_reversal_16_0_38_10_ls` | ETHUSDT | 1h | long_short | -95.9% | -55.0% | 96.1% | -1.57 | -1.73 | -1.19 | -52.7% | 1,554 | 53.9% | 0.79 | +9.3% |
| `alpha_3620_ethusdt_1d_comp_hurst_vari_vwap_volum_dip_in_so` | ETHUSDT | 1d | short_only | +95.9% | +11.9% | 26.7% | 0.63 | 0.80 | 0.36 | +11.2% | 20 | 60.0% | 2.79 | +147.1% |
| `alpha_3621_ethusdt_15m_gp_min2_diff4_mul_eff_8_ret_0_3_ls` | ETHUSDT | 15m | long_short | -96.4% | -74.0% | 97.0% | -3.19 | -2.88 | -4.10 | -66.5% | 3,291 | 34.0% | 0.73 | -57.2% |
| `alpha_3622_ethusdt_4h_hurst_variance_regime_8_36_0_2_2_0_lo` | ETHUSDT | 4h | long_only | -57.5% | -15.8% | 66.8% | -0.34 | -0.58 | 0.17 | -0.9% | 352 | 42.9% | 0.87 | -61.6% |
| `alpha_3623_ethusdt_1d_kalman_efficiency_trend_40_3_0_4_3_30_so` | ETHUSDT | 1d | short_only | +17.2% | +2.7% | 45.8% | 0.23 | -0.01 | 0.59 | +31.6% | 10 | 50.0% | 1.64 | +147.1% |
| `alpha_3624_ethusdt_5m_gp_min2_min2_neg_fundz_21_v_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -39.6% |
| `alpha_3625_ethusdt_4h_asymmetric_semivariance_36_0_32_contrarian` | ETHUSDT | 4h | short_only | -85.9% | -32.5% | 92.3% | -0.68 | -0.88 | -0.16 | -19.6% | 111 | 56.8% | 0.67 | -61.6% |
| `alpha_3626_ethusdt_1h_comp_rsi_regime_vwap_volum_dip_in_ls` | ETHUSDT | 1h | long_short | +0.3% | +0.1% | 2.7% | 0.06 | -0.79 | 0.71 | +2.0% | 4 | 25.0% | 1.21 | +9.3% |
| `alpha_3627_ethusdt_1d_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 1d | short_only | -22.8% | -4.2% | 52.8% | -0.07 | -0.21 | 0.24 | +5.2% | 16 | 43.8% | 0.88 | +147.1% |
| `alpha_3628_ethusdt_30m_gp_sub_ema20_ret_4_max2_gt0_0_5_lo` | ETHUSDT | 30m | long_only | +5.7% | +1.9% | 3.4% | 0.47 | 0.42 | 1.15 | +1.6% | 8 | 50.0% | 2.61 | -38.8% |
| `alpha_3629_ethusdt_1h_kalman_efficiency_trend_28_5_0_55_3_30_ls` | ETHUSDT | 1h | long_short | +41.8% | +9.1% | 49.5% | 0.41 | 0.77 | -0.33 | -26.0% | 328 | 34.1% | 1.15 | +9.3% |
| `alpha_3630_ethusdt_4h_liquidity_sweep_reversal_40_0_28_10_so` | ETHUSDT | 4h | short_only | -65.3% | -19.1% | 80.0% | -0.58 | -0.53 | -0.69 | -33.5% | 143 | 55.9% | 0.76 | -61.6% |
| `alpha_3631_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 4h | long_short | +121.0% | +17.2% | 34.9% | 0.70 | 0.95 | 0.11 | -1.0% | 232 | 47.4% | 1.33 | -61.6% |
| `alpha_3632_ethusdt_30m_comp_asymmetric_liquidity_dip_in_lo` | ETHUSDT | 30m | long_only | -48.1% | -19.6% | 49.6% | -1.06 | -1.03 | -1.13 | -20.1% | 321 | 45.2% | 0.75 | -38.8% |
| `alpha_3633_ethusdt_1d_hurst_variance_regime_3_72_0_2_2_0_so` | ETHUSDT | 1d | short_only | -16.4% | -2.9% | 45.8% | -0.13 | -0.13 | -0.14 | -7.4% | 25 | 40.0% | 0.85 | +147.1% |
| `alpha_3634_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp` | ETHUSDT | 1h | long_only | -73.0% | -28.0% | 76.3% | -1.15 | -1.33 | -0.74 | -23.0% | 467 | 54.4% | 0.73 | +9.3% |
| `alpha_3635_ethusdt_4h_kalman_efficiency_trend_40_5_0_4_3_30_ls` | ETHUSDT | 4h | long_short | +46.1% | +7.9% | 62.1% | 0.39 | 0.37 | 0.45 | +16.3% | 110 | 40.0% | 1.27 | -61.6% |
| `alpha_3636_ethusdt_15m_gp_ema20_max2_add_fundz_21_0_3_ls` | ETHUSDT | 15m | long_short | -86.5% | -55.7% | 88.2% | -1.39 | -1.16 | -2.23 | -48.9% | 1,276 | 49.2% | 0.82 | -57.2% |
| `alpha_3637_ethusdt_1h_hurst_variance_regime_3_96_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -93.3% | -49.2% | 93.5% | -2.33 | -1.73 | -3.58 | -73.9% | 1,676 | 39.6% | 0.68 | +9.3% |
| `alpha_3638_ethusdt_4h_asymmetric_semivariance_36_0_42_contrarian` | ETHUSDT | 4h | short_only | -81.8% | -28.9% | 90.8% | -0.64 | -1.01 | 0.31 | +7.1% | 94 | 58.5% | 0.68 | -61.6% |
| `alpha_3639_ethusdt_1h_liquidity_sweep_reversal_40_0_38_10_lo` | ETHUSDT | 1h | long_only | -9.6% | -2.5% | 35.0% | 0.02 | 0.31 | -0.56 | -20.3% | 411 | 54.0% | 1.00 | +9.3% |
| `alpha_3640_ethusdt_1d_gp_ema20_min2_eff_8_ltm05_f_0_3_ls` | ETHUSDT | 1d | long_short | -60.1% | -14.2% | 80.8% | -0.27 | -0.72 | 0.60 | +32.4% | 24 | 41.7% | 0.67 | +147.1% |
| `alpha_3641_ethusdt_1d_comp_rsi_regime_vwap_volum_dip_in_so` | ETHUSDT | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +147.1% |
| `alpha_3642_ethusdt_5m_gp_ema20_sub_ret_8_vsurge_3_0_5_lo` | ETHUSDT | 5m | long_only | +0.3% | +0.2% | 4.7% | 0.07 | -0.70 | 2.25 | +2.8% | 12 | 66.7% | 1.08 | -39.6% |
| `alpha_3643_ethusdt_4h_hurst_variance_regime_8_48_0_12_1_6_lo` | ETHUSDT | 4h | long_only | -39.4% | -9.5% | 60.3% | -0.05 | -0.09 | 0.02 | -11.1% | 440 | 46.8% | 0.98 | -61.6% |
| `alpha_3644_ethusdt_30m_comp_asymmetric_liquidity_dip_in_ls` | ETHUSDT | 30m | long_short | -72.6% | -35.0% | 76.4% | -1.39 | -1.51 | -1.07 | -24.5% | 656 | 46.3% | 0.76 | -38.8% |
| `alpha_3645_ethusdt_1d_kalman_efficiency_trend_40_3_0_55_3_30_so` | ETHUSDT | 1d | short_only | -58.2% | -13.5% | 67.9% | -0.34 | -0.30 | -0.42 | -37.6% | 8 | 25.0% | 0.45 | +147.1% |
| `alpha_3646_ethusdt_1d_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 1d | short_only | +85.2% | +10.8% | 46.5% | 0.51 | 0.26 | 0.95 | +60.4% | 33 | 45.5% | 1.89 | +147.1% |
| `alpha_3647_ethusdt_4h_liquidity_sweep_reversal_40_0_28_16_so` | ETHUSDT | 4h | short_only | -70.6% | -21.7% | 80.3% | -0.53 | -0.55 | -0.48 | -29.4% | 124 | 57.3% | 0.77 | -61.6% |
| `alpha_3648_ethusdt_1h_kalman_efficiency_trend_28_8_0_25_3_30_ls` | ETHUSDT | 1h | long_short | +39.7% | +8.7% | 61.6% | 0.41 | 0.49 | 0.26 | -0.9% | 504 | 33.7% | 1.12 | +9.3% |
| `alpha_3649_ethusdt_30m_gp_min2_diff4_sub_volr_8_32_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -38.8% |
| `alpha_3650_ethusdt_1h_comp_heiken_ma_vwap_volum_dip_in_ls` | ETHUSDT | 1h | long_short | -10.1% | -2.6% | 14.6% | -0.44 | -0.78 | 0.14 | +0.8% | 153 | 41.2% | 0.77 | +9.3% |
| `alpha_3651_ethusdt_4h_asymmetric_semivariance_60_0_22_contrarian` | ETHUSDT | 4h | short_only | -92.7% | -40.8% | 96.6% | -0.61 | -0.61 | -0.66 | -41.9% | 65 | 63.1% | 0.60 | -61.6% |
| `alpha_3652_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 1h | long_only | -43.0% | -13.1% | 50.8% | -0.94 | -0.79 | -1.31 | -20.4% | 233 | 50.2% | 0.70 | +9.3% |
| `alpha_3653_ethusdt_1d_hurst_variance_regime_3_96_0_12_1_6_so` | ETHUSDT | 1d | short_only | -72.3% | -19.3% | 79.4% | -0.54 | -0.75 | 0.16 | +1.9% | 69 | 44.9% | 0.64 | +147.1% |
| `alpha_3654_ethusdt_15m_gp_diff4_mul_ltm05_ret_16_m_0_3_ls` | ETHUSDT | 15m | long_short | -99.9% | -94.6% | 99.9% | -8.27 | -7.08 | -12.52 | -91.9% | 7,422 | 39.0% | 0.60 | -57.2% |
| `alpha_3655_ethusdt_1h_liquidity_sweep_reversal_40_0_38_16_lo` | ETHUSDT | 1h | long_only | -14.3% | -3.8% | 45.4% | 0.02 | 0.45 | -0.81 | -32.8% | 358 | 54.5% | 1.00 | +9.3% |
| `alpha_3656_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 4h | long_short | +335.0% | +34.2% | 38.5% | 1.04 | 1.48 | 0.06 | -5.4% | 209 | 46.9% | 1.53 | -61.6% |
| `alpha_3657_ethusdt_4h_kalman_efficiency_trend_40_5_0_55_3_30_ls` | ETHUSDT | 4h | long_short | +161.1% | +21.2% | 58.1% | 0.66 | 0.49 | 1.11 | +72.7% | 87 | 42.5% | 1.56 | -61.6% |
| `alpha_3658_nasdaq_1d_gp_sub_ema20_ret_4_min2_gt0_0_35_so` | NASDAQ | 1d | short_only | -6.7% | -9.6% | 11.3% | -0.81 | 0.00 | -1.48 | -6.7% | 3 | 33.3% | 0.02 | +9.4% |
| `alpha_3659_nasdaq_4h_liquidity_sweep_reversal_24_0_38_6_so` | NASDAQ | 4h | short_only | +1.6% | +2.3% | 9.3% | 0.28 | -1.64 | 2.91 | +8.0% | 34 | 35.3% | 1.13 | +9.2% |
| `alpha_3660_nasdaq_1h_asymmetric_semivariance_24_0_22_momentum_so` | NASDAQ | 1h | short_only | -15.3% | -21.6% | 22.2% | -1.14 | -2.66 | 1.64 | +7.4% | 101 | 32.7% | 0.72 | +9.0% |
| `alpha_3661_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | NASDAQ | 4h | long_short | -4.8% | -6.9% | 8.7% | -0.97 | -0.17 | -2.30 | -4.2% | 14 | 42.9% | 0.58 | +9.2% |
| `alpha_3662_nasdaq_30m_comp_asymmetric_impulse_ef_agree_so` | NASDAQ | 30m | short_only | -18.8% | -26.3% | 21.3% | -2.52 | -3.84 | -0.43 | -1.5% | 174 | 28.7% | 0.63 | +9.0% |
| `alpha_3663_nasdaq_1d_hurst_variance_regime_6_72_0_12_1_6_so` | NASDAQ | 1d | short_only | -3.1% | -4.5% | 3.9% | -0.88 | -0.68 | -2.32 | -1.2% | 3 | 33.3% | 0.20 | +9.4% |
| `alpha_3664_nasdaq_1h_gp_ema20_min2_mul_ret_4_ret_0_3_ls` | NASDAQ | 1h | long_short | -10.5% | -15.0% | 10.7% | -2.86 | -2.72 | -3.25 | -4.9% | 33 | 39.4% | 0.30 | +9.0% |
| `alpha_3665_nasdaq_1d_kalman_efficiency_trend_40_3_0_25_3_30_so` | NASDAQ | 1d | short_only | -2.1% | -3.1% | 9.0% | -0.10 | -2.23 | 1.15 | +6.1% | 2 | 50.0% | 0.79 | +9.4% |
| `alpha_3666_nasdaq_4h_gp_mul_ema20_ema20_volr_6_2_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_3667_nasdaq_1h_liquidity_sweep_reversal_40_0_38_10_ls` | NASDAQ | 1h | long_short | -21.8% | -30.2% | 28.7% | -2.06 | -3.92 | 0.74 | +2.8% | 169 | 46.1% | 0.68 | +9.0% |
| `alpha_3668_nasdaq_30m_kalman_efficiency_trend_12_3_0_25_3_30_so` | NASDAQ | 30m | short_only | -25.6% | -35.1% | 26.3% | -2.68 | -3.88 | -0.98 | -4.4% | 148 | 24.3% | 0.54 | +9.0% |
| `alpha_3669_nasdaq_4h_comp_hurst_vari_impulse_ef_agree_lo` | NASDAQ | 4h | long_only | -5.6% | -8.1% | 9.4% | -1.74 | -2.26 | -0.76 | -0.9% | 22 | 13.6% | 0.41 | +9.2% |
| `alpha_3670_nasdaq_1h_hurst_variance_regime_4_36_0_12_1_6_lo` | NASDAQ | 1h | long_only | -36.8% | -48.9% | 38.4% | -4.83 | -3.54 | -7.46 | -21.3% | 364 | 33.0% | 0.49 | +9.0% |
| `alpha_3671_nasdaq_15m_gp_ema20_min2_sub_ret_8_vsu_0_3_ls` | NASDAQ | 15m | long_short | -42.6% | -55.6% | 43.8% | -3.57 | -6.76 | 0.02 | -0.8% | 394 | 31.2% | 0.61 | +9.2% |
| `alpha_3672_nasdaq_1d_vwap_volume_dislocation_20_2_0_1_45_absorpt` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_3673_nasdaq_5m_gp_ema20_min2_fundz_21_ret_0_5_lo` | NASDAQ | 5m | long_only | -1.9% | -2.8% | 3.2% | -1.66 | -4.41 | 1.26 | +0.6% | 28 | 25.0% | 0.48 | +9.1% |
| `alpha_3674_nasdaq_1d_comp_heiken_ma_vwap_volum_dip_in_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_3675_nasdaq_4h_hurst_variance_regime_3_96_0_16_1_8_ls` | NASDAQ | 4h | long_short | -20.9% | -29.0% | 20.9% | -2.69 | -2.98 | -2.19 | -6.5% | 111 | 32.4% | 0.53 | +9.2% |
| `alpha_3676_nasdaq_1h_kalman_efficiency_trend_40_3_0_25_3_30_ls` | NASDAQ | 1h | long_short | -17.9% | -25.0% | 23.2% | -1.63 | -0.53 | -3.97 | -13.9% | 71 | 28.2% | 0.61 | +9.0% |
| `alpha_3677_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 1h | long_only | -2.5% | -3.6% | 5.8% | -0.47 | -0.51 | -0.40 | -0.7% | 28 | 46.4% | 0.83 | +9.0% |
| `alpha_3678_nasdaq_30m_gp_ema20_min2_ret_32_volr_1_0_5_lo` | NASDAQ | 30m | long_only | +0.3% | +0.5% | 0.8% | 1.35 | 0.00 | 2.49 | +0.3% | 1 | 100.0% | 999.00 | +9.0% |
| `alpha_3679_nasdaq_4h_kalman_efficiency_trend_12_5_0_4_3_30_so` | NASDAQ | 4h | short_only | -19.3% | -26.9% | 21.1% | -1.88 | -1.74 | -2.34 | -11.2% | 23 | 26.1% | 0.22 | +9.2% |
| `alpha_3680_nasdaq_4h_liquidity_sweep_reversal_60_0_28_10_ls` | NASDAQ | 4h | long_short | -4.0% | -5.8% | 10.3% | -0.38 | -0.24 | -0.62 | -2.5% | 33 | 48.5% | 0.84 | +9.2% |
| `alpha_3681_nasdaq_1h_comp_kalman_eff_impulse_ef_agree_so` | NASDAQ | 1h | short_only | -16.3% | -22.9% | 17.1% | -2.05 | -2.84 | -0.75 | -2.5% | 77 | 37.7% | 0.55 | +9.0% |
| `alpha_3682_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 1h | long_only | -5.6% | -8.0% | 17.6% | -0.33 | 1.10 | -2.92 | -13.3% | 101 | 52.5% | 0.90 | +9.0% |
| `alpha_3683_nasdaq_1d_hurst_variance_regime_6_72_0_16_1_8_so` | NASDAQ | 1d | short_only | -0.0% | -0.1% | 2.2% | 0.00 | 0.00 | 0.00 | +0.0% | 2 | 50.0% | 0.96 | +9.4% |
| `alpha_3684_nasdaq_30m_comp_asymmetric_ibs_revers_dip_in_ls` | NASDAQ | 30m | long_short | -67.5% | -80.6% | 67.8% | -11.95 | -13.03 | -11.49 | -35.1% | 1,140 | 32.9% | 0.37 | +9.0% |
| `alpha_3685_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_thrust` | NASDAQ | 4h | long_short | -4.3% | -6.2% | 9.1% | -0.41 | 0.19 | -1.22 | -4.9% | 40 | 37.5% | 0.84 | +9.2% |
| `alpha_3686_nasdaq_30m_kalman_efficiency_trend_12_3_0_4_3_30_so` | NASDAQ | 30m | short_only | -17.6% | -24.7% | 20.3% | -1.85 | -3.38 | 0.31 | +0.9% | 114 | 24.6% | 0.62 | +9.0% |
| `alpha_3687_nasdaq_5m_gp_sub_ema20_eff_8_max2_gt0_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_3688_nasdaq_1h_liquidity_sweep_reversal_40_0_38_16_ls` | NASDAQ | 1h | long_short | -23.1% | -31.8% | 32.8% | -2.06 | -4.25 | 1.29 | +5.6% | 142 | 41.5% | 0.68 | +9.0% |
| `alpha_3689_nasdaq_1d_vwap_volume_dislocation_20_2_0_1_45_absorpt` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_3690_nasdaq_15m_gp_ema20_min2_ret_32_sub_vs_0_3_ls` | NASDAQ | 15m | long_short | -41.3% | -54.1% | 43.1% | -3.91 | -6.37 | -0.01 | -0.6% | 318 | 25.8% | 0.53 | +9.2% |
| `alpha_3691_nasdaq_4h_hurst_variance_regime_6_96_0_2_2_0_lo` | NASDAQ | 4h | long_only | -10.5% | -14.9% | 14.7% | -1.61 | -1.92 | -1.05 | -2.6% | 53 | 39.6% | 0.54 | +9.2% |
| `alpha_3692_nasdaq_1d_kalman_efficiency_trend_40_3_0_4_3_30_so` | NASDAQ | 1d | short_only | +0.6% | +0.8% | 8.0% | 0.13 | 0.00 | 0.23 | +0.6% | 1 | 100.0% | 999.00 | +9.4% |
| `alpha_3693_nasdaq_4h_comp_heiken_ma_impulse_ef_agree_lo` | NASDAQ | 4h | long_only | +2.4% | +3.6% | 9.0% | 0.45 | 0.56 | 0.21 | +0.3% | 25 | 48.0% | 1.20 | +9.2% |
| `alpha_3694_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 1h | short_only | +3.5% | +5.1% | 14.7% | 0.35 | -1.63 | 3.41 | +18.8% | 103 | 44.7% | 1.10 | +9.0% |
| `alpha_3695_nasdaq_30m_gp_ema20_min2_eff_8_sub_ret_0_5_lo` | NASDAQ | 30m | long_only | +0.3% | +0.5% | 0.3% | 0.77 | 0.92 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +9.0% |
| `alpha_3696_nasdaq_1d_comp_hurst_vari_liquidity_dip_in_so` | NASDAQ | 1d | short_only | +1.5% | +2.2% | 2.3% | 0.51 | 0.39 | 0.75 | +0.7% | 2 | 100.0% | 999.00 | +9.4% |
| `alpha_3697_nasdaq_4h_liquidity_sweep_reversal_60_0_28_16_ls` | NASDAQ | 4h | long_short | -8.0% | -11.4% | 16.4% | -0.60 | -0.08 | -1.29 | -7.2% | 29 | 55.2% | 0.71 | +9.2% |
| `alpha_3698_nasdaq_1h_hurst_variance_regime_4_36_0_16_1_8_lo` | NASDAQ | 1h | long_only | -35.7% | -47.5% | 36.4% | -5.11 | -3.50 | -8.31 | -22.1% | 309 | 34.3% | 0.44 | +9.0% |
| `alpha_3699_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti` | NASDAQ | 1h | long_short | -2.7% | -4.0% | 3.6% | -2.09 | -0.31 | -3.98 | -2.6% | 6 | 33.3% | 0.16 | +9.0% |
| `alpha_3700_nasdaq_4h_kalman_efficiency_trend_12_5_0_55_3_30_so` | NASDAQ | 4h | short_only | -16.4% | -23.0% | 18.7% | -1.84 | -1.55 | -2.40 | -9.4% | 19 | 31.6% | 0.24 | +9.2% |
| `alpha_3701_nasdaq_1d_gp_ema20_min2_ret_32_sub_re_0_3_ls` | NASDAQ | 1d | long_short | +5.5% | +8.1% | 10.9% | 0.54 | -0.75 | 1.65 | +9.0% | 2 | 50.0% | 2.76 | +9.4% |
| `alpha_3702_nasdaq_30m_comp_asymmetric_ibs_revers_dip_in_lo` | NASDAQ | 30m | long_only | -35.9% | -47.8% | 36.2% | -7.17 | -6.69 | -8.27 | -16.6% | 579 | 34.5% | 0.41 | +9.0% |
| `alpha_3703_nasdaq_1h_liquidity_sweep_reversal_60_0_28_6_ls` | NASDAQ | 1h | long_short | -23.3% | -32.2% | 27.2% | -2.60 | -4.94 | 0.12 | +0.1% | 170 | 41.8% | 0.58 | +9.0% |
| `alpha_3704_nasdaq_1d_hurst_variance_regime_6_72_0_2_2_0_so` | NASDAQ | 1d | short_only | -2.3% | -3.3% | 3.0% | -1.36 | -1.63 | 0.00 | +0.0% | 2 | 0.0% | 0.00 | +9.4% |
| `alpha_3705_nasdaq_5m_gp_ema20_diff4_volr_12_48_0_5_lo` | NASDAQ | 5m | long_only | -0.0% | -0.0% | 0.1% | -1.21 | 0.00 | -2.22 | -0.0% | 1 | 0.0% | 0.00 | +9.1% |
| `alpha_3706_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_thrust` | NASDAQ | 4h | long_short | -3.7% | -5.4% | 10.7% | -0.30 | 0.35 | -1.21 | -5.3% | 34 | 44.1% | 0.88 | +9.2% |
| `alpha_3707_nasdaq_1h_kalman_efficiency_trend_40_3_0_4_3_30_ls` | NASDAQ | 1h | long_short | -18.5% | -25.8% | 23.6% | -1.87 | -0.44 | -4.56 | -15.6% | 57 | 26.3% | 0.54 | +9.0% |
| `alpha_3708_nasdaq_15m_gp_ema20_min2_ret_32_volr_6_0_35_so` | NASDAQ | 15m | short_only | -16.9% | -23.8% | 23.4% | -1.34 | -3.26 | 1.20 | +5.8% | 146 | 30.8% | 0.72 | +9.2% |
| `alpha_3709_nasdaq_1d_vwap_volume_dislocation_20_2_3_1_7_absorpti` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_3710_nasdaq_4h_hurst_variance_regime_8_36_0_12_1_6_lo` | NASDAQ | 4h | long_only | -9.5% | -13.5% | 20.1% | -0.89 | -1.16 | -0.46 | -2.1% | 68 | 44.1% | 0.74 | +9.2% |
| `alpha_3711_nasdaq_1h_comp_heiken_ma_vwap_volum_dip_in_lo` | NASDAQ | 1h | long_only | -4.6% | -6.7% | 5.5% | -2.03 | -1.93 | -4.01 | -1.0% | 19 | 15.8% | 0.11 | +9.0% |
| `alpha_3712_nasdaq_1d_kalman_efficiency_trend_40_3_0_55_3_30_so` | NASDAQ | 1d | short_only | +2.4% | +3.5% | 7.7% | 0.31 | 0.00 | 0.57 | +2.4% | 1 | 100.0% | 999.00 | +9.4% |
| `alpha_3713_nasdaq_4h_liquidity_sweep_reversal_60_0_38_6_ls` | NASDAQ | 4h | long_short | -6.4% | -9.2% | 9.9% | -0.87 | -0.12 | -2.04 | -5.7% | 37 | 37.8% | 0.68 | +9.2% |
| `alpha_3714_nasdaq_30m_gp_ema20_min2_eff_8_mul_ret_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.0% |
| `alpha_3715_nasdaq_30m_comp_asymmetric_donchian_b_filter_so` | NASDAQ | 30m | short_only | -8.1% | -11.5% | 10.3% | -0.76 | -1.30 | -0.07 | -0.7% | 127 | 32.3% | 0.83 | +9.0% |
| `alpha_3716_nasdaq_1h_hurst_variance_regime_3_72_0_2_2_0_ls` | NASDAQ | 1h | long_short | -42.8% | -55.8% | 44.1% | -6.16 | -6.32 | -5.85 | -16.0% | 386 | 28.8% | 0.41 | +9.0% |
| `alpha_3717_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 1h | long_only | +1.0% | +1.5% | 2.3% | 0.38 | 0.20 | 1.27 | +0.6% | 11 | 63.6% | 1.31 | +9.0% |
| `alpha_3718_nasdaq_15m_gp_min2_diff4_ema20_ret_4_e_0_3_ls` | NASDAQ | 15m | long_short | -44.1% | -57.3% | 44.5% | -7.10 | -9.10 | -3.55 | -9.6% | 541 | 30.3% | 0.46 | +9.2% |
| `alpha_3719_nasdaq_4h_kalman_efficiency_trend_12_8_0_25_3_30_so` | NASDAQ | 4h | short_only | -15.3% | -21.6% | 19.3% | -1.20 | -2.16 | -0.15 | -1.5% | 24 | 33.3% | 0.43 | +9.2% |
| `alpha_3720_nasdaq_1d_comp_hurst_vari_ibs_revers_dip_in_so` | NASDAQ | 1d | short_only | +2.8% | +4.1% | 3.2% | 0.70 | 0.22 | 1.53 | +2.3% | 8 | 75.0% | 2.15 | +9.4% |
| `alpha_3721_nasdaq_1h_liquidity_sweep_reversal_60_0_28_6_lo` | NASDAQ | 1h | long_only | -13.3% | -18.9% | 17.2% | -2.06 | -3.26 | -1.03 | -3.3% | 68 | 36.8% | 0.51 | +9.0% |
| `alpha_3722_nasdaq_5m_gp_min2_ema20_ret_4_ret_32_0_5_lo` | NASDAQ | 5m | long_only | -37.0% | -49.1% | 40.9% | -7.93 | -8.97 | -5.66 | -9.6% | 472 | 18.9% | 0.39 | +9.1% |
| `alpha_3723_nasdaq_1d_hurst_variance_regime_6_96_0_12_1_6_so` | NASDAQ | 1d | short_only | +3.2% | +4.7% | 5.3% | 0.50 | -0.78 | 1.74 | +5.6% | 3 | 66.7% | 2.04 | +9.4% |
| `alpha_3724_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 4h | long_short | +3.6% | +5.4% | 5.9% | 0.57 | 0.83 | 0.33 | +0.8% | 22 | 54.5% | 1.38 | +9.2% |
| `alpha_3725_nasdaq_4h_comp_kalman_eff_ibs_revers_dip_in_ls` | NASDAQ | 4h | long_short | +1.0% | +1.5% | 8.7% | 0.18 | -0.44 | 0.99 | +3.4% | 124 | 54.0% | 1.04 | +9.2% |
| `alpha_3726_nasdaq_1d_kalman_efficiency_trend_40_5_0_25_3_30_so` | NASDAQ | 1d | short_only | +1.0% | +1.4% | 8.3% | 0.17 | -1.76 | 1.49 | +7.9% | 2 | 50.0% | 1.23 | +9.4% |
| `alpha_3727_nasdaq_4h_gp_add_ema20_ret_4_max2_gt0_0_5_lo` | NASDAQ | 4h | long_only | +4.7% | +7.0% | 2.7% | 1.21 | 0.65 | 2.26 | +3.1% | 19 | 52.6% | 2.15 | +9.2% |
| `alpha_3728_nasdaq_1h_kalman_efficiency_trend_40_3_0_55_3_30_ls` | NASDAQ | 1h | long_short | -12.8% | -18.1% | 20.8% | -1.59 | 0.62 | -6.39 | -15.5% | 44 | 27.3% | 0.58 | +9.0% |
| `alpha_3729_nasdaq_1d_vwap_volume_dislocation_20_2_3_1_7_absorpti` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_3730_nasdaq_30m_comp_kalman_eff_ibs_revers_dip_in_ls` | NASDAQ | 30m | long_short | -68.8% | -81.8% | 69.0% | -14.26 | -15.86 | -12.27 | -31.4% | 1,120 | 32.6% | 0.35 | +9.0% |
| `alpha_3731_nasdaq_1h_liquidity_sweep_reversal_60_0_28_10_lo` | NASDAQ | 1h | long_only | -10.3% | -14.7% | 16.2% | -1.43 | -2.31 | -0.63 | -2.3% | 61 | 44.3% | 0.63 | +9.0% |
| `alpha_3732_nasdaq_4h_hurst_variance_regime_8_36_0_16_1_8_lo` | NASDAQ | 4h | long_only | -12.3% | -17.4% | 22.0% | -1.25 | -2.00 | -0.10 | -0.7% | 59 | 40.7% | 0.64 | +9.2% |
| `alpha_3733_nasdaq_15m_gp_mul_ema20_vsurge_20_sub_0_3_ls` | NASDAQ | 15m | long_short | -56.8% | -70.7% | 57.6% | -8.19 | -10.66 | -4.59 | -16.3% | 904 | 21.2% | 0.46 | +9.2% |
| `alpha_3734_nasdaq_4h_liquidity_sweep_reversal_24_0_38_10_so` | NASDAQ | 4h | short_only | +2.0% | +2.9% | 12.3% | 0.29 | -1.44 | 2.68 | +9.8% | 27 | 44.4% | 1.14 | +9.2% |
| `alpha_3735_nasdaq_5m_gp_add_mul_eff_8_min2_eff_3_0_5_lo` | NASDAQ | 5m | long_only | -58.4% | -72.2% | 59.1% | -13.40 | -14.95 | -11.41 | -24.4% | 875 | 22.2% | 0.19 | +9.1% |
| `alpha_3736_nasdaq_1d_hurst_variance_regime_6_96_0_16_1_8_so` | NASDAQ | 1d | short_only | +0.6% | +0.9% | 2.2% | 0.25 | 0.32 | -2.22 | -0.1% | 2 | 50.0% | 4.52 | +9.4% |
| `alpha_3737_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 1h | long_only | -1.7% | -2.5% | 3.6% | -0.52 | -0.75 | 0.57 | +0.3% | 11 | 45.5% | 0.71 | +9.0% |

## 2. Cumulative Top-9 Ranking Board (OOS Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | OOS Sharpe | OOS Ret | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_3083_nasdaq_4h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 4h | 3.92 | +11.8% | 13.5% | 40 | 0.00 | `2026-12-12` |
| **#2** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |
| **#3** | `alpha_3694_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 1h | 3.41 | +18.8% | 14.7% | 103 | 0.00 | `2026-12-13` |
| **#4** | `alpha_1699_nasdaq_1h_damped_oscillator_reversion_24_14_1_0_1_5_1` | NASDAQ | 1h | 3.34 | +6.9% | 16.8% | 141 | 0.00 | `2026-12-10` |
| **#5** | `alpha_2179_nasdaq_4h_damped_oscillator_reversion_36_14_1_0_1_8_1` | NASDAQ | 4h | 3.19 | +5.6% | 10.7% | 34 | 0.00 | `2026-12-10` |
| **#6** | `alpha_1771_nasdaq_1h_damped_oscillator_reversion_36_14_1_0_1_8_1` | NASDAQ | 1h | 2.96 | +6.2% | 16.8% | 128 | 0.00 | `2026-12-10` |
| **#7** | `alpha_3659_nasdaq_4h_liquidity_sweep_reversal_24_0_38_6_so` | NASDAQ | 4h | 2.91 | +8.0% | 9.3% | 34 | 0.00 | `2026-12-13` |
| **#8** | `alpha_2571_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 2.62 | +6.9% | 4.6% | 35 | 0.00 | `2026-12-11` |
| **#9** | `alpha_3128_nasdaq_15m_gp_ema20_min2_mul_fundz_42_0_3_ls` | NASDAQ | 15m | 2.59 | +7.8% | 22.9% | 210 | 0.00 | `2026-12-12` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_3734_nasdaq_4h_liquidity_sweep_reversal_24_0_38_10_so`: เหตุผล `TRADES_LT_30`
- `alpha_3678_nasdaq_30m_gp_ema20_min2_ret_32_volr_1_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3727_nasdaq_4h_gp_add_ema20_ret_4_max2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3642_ethusdt_5m_gp_ema20_sub_ret_8_vsurge_3_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3723_nasdaq_1d_hurst_variance_regime_6_96_0_12_1_6_so`: เหตุผล `TRADES_LT_30`
- `alpha_3701_nasdaq_1d_gp_ema20_min2_ret_32_sub_re_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_3720_nasdaq_1d_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_3726_nasdaq_1d_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3615_ethusdt_30m_gp_sub_ema20_ret_4_max2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3717_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_3673_nasdaq_5m_gp_ema20_min2_fundz_21_ret_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3665_nasdaq_1d_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3628_ethusdt_30m_gp_sub_ema20_ret_4_max2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3657_ethusdt_4h_kalman_efficiency_trend_40_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3579_ethusdt_1d_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3552_xauusd_1d_kalman_efficiency_trend_28_8_0_55_3_30_ls`: เหตุผล `TRADES_LT_30`
- `alpha_3602_ethusdt_1d_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3596_ethusdt_1d_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_3696_nasdaq_1d_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_3626_ethusdt_1h_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30`
- `alpha_3551_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_3575_xauusd_15m_gp_ema20_min2_min2_wick_12_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3640_ethusdt_1d_gp_ema20_min2_eff_8_ltm05_f_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3623_ethusdt_1d_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3737_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_3712_nasdaq_1d_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3580_ethusdt_30m_comp_asymmetric_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3588_ethusdt_1d_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3635_ethusdt_4h_kalman_efficiency_trend_40_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3618_ethusdt_4h_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3585_ethusdt_1d_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3584_ethusdt_4h_kalman_efficiency_trend_18_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3620_ethusdt_1d_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_3571_xauusd_1d_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3724_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_3638_ethusdt_4h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3605_ethusdt_1d_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_3648_ethusdt_1h_kalman_efficiency_trend_28_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_3627_ethusdt_1d_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3692_nasdaq_1d_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3693_nasdaq_4h_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3622_ethusdt_4h_hurst_variance_regime_8_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_3653_ethusdt_1d_hurst_variance_regime_3_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3631_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_3578_ethusdt_4h_gp_sub_ema20_ret_4_min2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3656_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_3583_ethusdt_1h_liquidity_sweep_reversal_40_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_3554_xauusd_1d_asymmetric_semivariance_60_0_42_momentum_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE`
- `alpha_3671_nasdaq_15m_gp_ema20_min2_sub_ret_8_vsu_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_3643_ethusdt_4h_hurst_variance_regime_8_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_3550_xauusd_4h_gp_ema20_min2_mul_eff_16_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3560_xauusd_30m_gp_sub_ema20_ret_4_max2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3572_xauusd_30m_gp_ema20_min2_eff_16_wick_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3624_ethusdt_5m_gp_min2_min2_neg_fundz_21_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3641_ethusdt_1d_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3649_ethusdt_30m_gp_min2_diff4_sub_volr_8_32_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3666_nasdaq_4h_gp_mul_ema20_ema20_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3672_nasdaq_1d_vwap_volume_dislocation_20_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3674_nasdaq_1d_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3687_nasdaq_5m_gp_sub_ema20_eff_8_max2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3689_nasdaq_1d_vwap_volume_dislocation_20_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3709_nasdaq_1d_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3714_nasdaq_30m_gp_ema20_min2_eff_8_mul_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3729_nasdaq_1d_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3609_ethusdt_5m_gp_sub_min2_neg_vsurge_36_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3695_nasdaq_30m_gp_ema20_min2_eff_8_sub_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3683_nasdaq_1d_hurst_variance_regime_6_72_0_16_1_8_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3704_nasdaq_1d_hurst_variance_regime_6_72_0_2_2_0_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3614_ethusdt_1h_kalman_efficiency_trend_28_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3612_ethusdt_4h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3690_nasdaq_15m_gp_ema20_min2_ret_32_sub_vs_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3574_xauusd_1d_hurst_variance_regime_6_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3600_ethusdt_4h_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3715_nasdaq_30m_comp_asymmetric_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3732_nasdaq_4h_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3566_xauusd_5m_gp_ema20_min2_max2_volr_8_3_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3557_xauusd_1d_hurst_variance_regime_6_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3633_ethusdt_1d_hurst_variance_regime_3_72_0_2_2_0_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3719_nasdaq_4h_kalman_efficiency_trend_12_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3625_ethusdt_4h_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3611_ethusdt_30m_comp_asymmetric_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3607_ethusdt_4h_kalman_efficiency_trend_12_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3608_ethusdt_1d_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3629_ethusdt_1h_kalman_efficiency_trend_28_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3555_xauusd_1h_gp_ema20_min2_max2_wick_12_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3601_ethusdt_1h_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3595_ethusdt_4h_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3677_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3563_xauusd_15m_gp_ema20_min2_mul_ret_8_vol_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3645_ethusdt_1d_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3591_ethusdt_4h_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3553_xauusd_4h_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3592_ethusdt_1h_kalman_efficiency_trend_28_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3662_nasdaq_30m_comp_asymmetric_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3710_nasdaq_4h_hurst_variance_regime_8_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3647_ethusdt_4h_liquidity_sweep_reversal_40_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3567_xauusd_1d_asymmetric_semivariance_36_0_42_momentum_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3582_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3639_ethusdt_1h_liquidity_sweep_reversal_40_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3587_ethusdt_1h_gp_sub_ema20_fundz_42_min2_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3680_nasdaq_4h_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3731_nasdaq_1h_liquidity_sweep_reversal_60_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3651_ethusdt_4h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3630_ethusdt_4h_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3634_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3681_nasdaq_1h_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3559_xauusd_4h_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3669_nasdaq_4h_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3564_xauusd_1d_liquidity_sweep_reversal_16_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3655_ethusdt_1h_liquidity_sweep_reversal_40_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3586_ethusdt_4h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3604_ethusdt_1h_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3593_ethusdt_1d_hurst_variance_regime_8_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3613_ethusdt_4h_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3668_nasdaq_30m_kalman_efficiency_trend_12_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3721_nasdaq_1h_liquidity_sweep_reversal_60_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3691_nasdaq_4h_hurst_variance_regime_6_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3644_ethusdt_30m_comp_asymmetric_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3616_ethusdt_1d_hurst_variance_regime_3_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3632_ethusdt_30m_comp_asymmetric_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3573_xauusd_4h_liquidity_sweep_reversal_24_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3619_ethusdt_1h_liquidity_sweep_reversal_16_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3706_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3685_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3697_nasdaq_4h_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3597_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3652_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3658_nasdaq_1d_gp_sub_ema20_ret_4_min2_gt0_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3713_nasdaq_4h_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3675_nasdaq_4h_hurst_variance_regime_3_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3705_nasdaq_5m_gp_ema20_diff4_volr_12_48_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3736_nasdaq_1d_hurst_variance_regime_6_96_0_16_1_8_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3636_ethusdt_15m_gp_ema20_max2_add_fundz_21_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3661_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3663_nasdaq_1d_hurst_variance_regime_6_72_0_12_1_6_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3679_nasdaq_4h_kalman_efficiency_trend_12_5_0_4_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3594_ethusdt_5m_gp_ema20_max2_ret_32_wick_4_0_5_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3700_nasdaq_4h_kalman_efficiency_trend_12_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3682_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3664_nasdaq_1h_gp_ema20_min2_mul_ret_4_ret_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3718_nasdaq_15m_gp_min2_diff4_ema20_ret_4_e_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3610_ethusdt_1h_hurst_variance_regime_3_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3637_ethusdt_1h_hurst_variance_regime_3_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3589_ethusdt_1h_hurst_variance_regime_3_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3676_nasdaq_1h_kalman_efficiency_trend_40_3_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3699_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3711_nasdaq_1h_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3621_ethusdt_15m_gp_min2_diff4_mul_eff_8_ret_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3598_ethusdt_15m_gp_min2_diff4_mul_eff_8_ret_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3707_nasdaq_1h_kalman_efficiency_trend_40_3_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3733_nasdaq_15m_gp_mul_ema20_vsurge_20_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3722_nasdaq_5m_gp_min2_ema20_ret_4_ret_32_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3716_nasdaq_1h_hurst_variance_regime_3_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3606_ethusdt_15m_gp_min2_diff4_sub_ret_32_ef_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3728_nasdaq_1h_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3670_nasdaq_1h_hurst_variance_regime_4_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3702_nasdaq_30m_comp_asymmetric_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3698_nasdaq_1h_hurst_variance_regime_4_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3735_nasdaq_5m_gp_add_mul_eff_8_min2_eff_3_0_5_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3684_nasdaq_30m_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3730_nasdaq_30m_comp_kalman_eff_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3654_ethusdt_15m_gp_diff4_mul_ltm05_ret_16_m_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

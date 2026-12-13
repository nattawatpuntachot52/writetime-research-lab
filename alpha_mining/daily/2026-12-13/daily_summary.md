# Alpha_mining — Alpha Mining Daily Summary (2026-12-13)

- **Generated (UTC):** `2026-12-13T04:22:05Z`
- **Models Tested Today:** `347` (`ETHUSDT`: 125, `NASDAQ`: 152, `XAUUSD`: 70) | **Rounds:** `[1, 2]` | **Cumulative Trials (`N_trials`):** `3896`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=3896` trials = `0.963698`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-13 — 347 โมเดล)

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
| `alpha_3738_xauusd_4h_gp_sub_ema20_ret_4_max2_gt0_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +107.2% |
| `alpha_3739_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_thrust` | XAUUSD | 1d | long_only | +7.0% | +1.1% | 14.2% | 0.18 | -0.03 | 0.45 | +8.6% | 26 | 50.0% | 1.28 | +101.2% |
| `alpha_3740_xauusd_1d_kalman_efficiency_trend_40_3_0_25_3_30_ls` | XAUUSD | 1d | long_short | +26.8% | +4.0% | 33.3% | 0.34 | -0.27 | 1.06 | +46.1% | 23 | 43.5% | 1.67 | +101.2% |
| `alpha_3741_xauusd_4h_comp_hurst_vari_impulse_ef_agree_lo` | XAUUSD | 4h | long_only | -14.1% | -3.0% | 16.9% | -0.53 | -0.77 | -0.30 | -3.8% | 165 | 38.2% | 0.71 | +107.2% |
| `alpha_3742_xauusd_1d_asymmetric_semivariance_60_0_22_momentum_so` | XAUUSD | 1d | short_only | +5.4% | +0.9% | 33.6% | 0.13 | -0.17 | 0.47 | +13.6% | 15 | 53.3% | 1.32 | +101.2% |
| `alpha_3743_xauusd_1h_gp_ema20_min2_mul_eff_16_wi_0_3_ls` | XAUUSD | 1h | long_short | -21.0% | -5.7% | 24.4% | -1.03 | -0.82 | -1.42 | -13.5% | 114 | 41.2% | 0.57 | +104.6% |
| `alpha_3744_xauusd_4h_kalman_efficiency_trend_18_3_0_55_3_30_so` | XAUUSD | 4h | short_only | -11.5% | -2.4% | 20.2% | -0.29 | -0.70 | 0.14 | +1.4% | 52 | 28.9% | 0.74 | +107.2% |
| `alpha_3745_xauusd_1d_hurst_variance_regime_6_72_0_2_2_0_lo` | XAUUSD | 1d | long_only | -12.8% | -2.3% | 18.2% | -0.30 | -0.17 | -0.49 | -9.2% | 38 | 47.4% | 0.71 | +101.2% |
| `alpha_3746_xauusd_1h_comp_kalman_eff_impulse_ef_agree_ls` | XAUUSD | 1h | long_short | -42.8% | -13.0% | 43.9% | -0.87 | -1.04 | -0.67 | -16.5% | 744 | 39.4% | 0.78 | +104.6% |
| `alpha_3747_xauusd_4h_liquidity_sweep_reversal_40_0_28_6_lo` | XAUUSD | 4h | long_only | -4.8% | -1.0% | 12.5% | -0.17 | -0.58 | 0.57 | +5.0% | 137 | 50.4% | 0.91 | +107.2% |
| `alpha_3748_xauusd_30m_gp_ema20_min2_gt05_eff_16_r_0_5_lo` | XAUUSD | 30m | long_only | +17.3% | +5.4% | 3.9% | 1.19 | 1.19 | 1.19 | +5.4% | 78 | 60.3% | 2.13 | +84.8% |
| `alpha_3749_xauusd_1d_comp_kalman_eff_impulse_ef_agree_so` | XAUUSD | 1d | short_only | -0.4% | -0.1% | 9.3% | 0.02 | -0.35 | 0.46 | +7.0% | 23 | 47.8% | 1.01 | +101.2% |
| `alpha_3750_xauusd_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti` | XAUUSD | 4h | long_short | -7.6% | -1.6% | 13.4% | -0.26 | -0.30 | -0.34 | -5.3% | 39 | 56.4% | 0.62 | +107.2% |
| `alpha_3751_xauusd_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_3752_xauusd_1d_liquidity_sweep_reversal_16_0_38_16_so` | XAUUSD | 1d | short_only | -58.3% | -13.6% | 66.1% | -0.89 | -0.76 | -1.14 | -38.1% | 44 | 31.8% | 0.29 | +101.2% |
| `alpha_3753_xauusd_4h_hurst_variance_regime_3_96_0_16_1_8_lo` | XAUUSD | 4h | long_only | -9.7% | -2.0% | 19.4% | -0.25 | -0.75 | 0.30 | +3.9% | 303 | 39.9% | 0.89 | +107.2% |
| `alpha_3754_xauusd_15m_gp_ema20_min2_mul_ret_8_vol_0_3_ls` | XAUUSD | 15m | long_short | -28.8% | -12.9% | 30.8% | -1.84 | -3.13 | -0.07 | -0.8% | 332 | 38.2% | 0.57 | +61.0% |
| `alpha_3755_xauusd_1d_asymmetric_semivariance_60_0_32_momentum_so` | XAUUSD | 1d | short_only | -8.1% | -1.4% | 26.1% | -0.11 | -0.21 | 0.02 | -0.9% | 13 | 38.5% | 0.77 | +101.2% |
| `alpha_3756_xauusd_4h_kalman_efficiency_trend_18_5_0_55_3_30_ls` | XAUUSD | 4h | long_short | +30.0% | +5.4% | 22.8% | 0.43 | 0.31 | 0.63 | +17.4% | 152 | 41.5% | 1.30 | +107.2% |
| `alpha_3757_xauusd_1h_comp_kalman_eff_impulse_ef_agree_so` | XAUUSD | 1h | short_only | -29.1% | -8.2% | 33.6% | -0.85 | -1.11 | -0.89 | -16.6% | 332 | 37.0% | 0.71 | +104.6% |
| `alpha_3758_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_thrust` | XAUUSD | 1d | long_only | +19.3% | +3.0% | 15.1% | 0.38 | 0.26 | 0.57 | +12.1% | 20 | 55.0% | 2.23 | +101.2% |
| `alpha_3759_xauusd_1d_kalman_efficiency_trend_40_3_0_4_3_30_ls` | XAUUSD | 1d | long_short | +15.3% | +2.4% | 25.9% | 0.24 | -0.19 | 0.73 | +26.2% | 18 | 38.9% | 1.52 | +101.2% |
| `alpha_3760_xauusd_4h_liquidity_sweep_reversal_24_0_38_6_so` | XAUUSD | 4h | short_only | -21.6% | -4.7% | 30.4% | -0.56 | -0.38 | -0.93 | -12.4% | 225 | 44.9% | 0.76 | +107.2% |
| `alpha_3761_xauusd_30m_gp_min2_diff4_sub_ret_32_ef_0_5_lo` | XAUUSD | 30m | long_only | -1.1% | -0.4% | 1.2% | -1.19 | -0.08 | -2.25 | -1.1% | 20 | 30.0% | 0.19 | +84.8% |
| `alpha_3762_xauusd_1d_hurst_variance_regime_6_96_0_12_1_6_lo` | XAUUSD | 1d | long_only | +4.2% | +0.7% | 15.3% | 0.13 | -0.19 | 0.60 | +10.4% | 51 | 47.1% | 1.13 | +101.2% |
| `alpha_3763_xauusd_15m_gp_sub_ema20_wick_1_min2_gt_0_35_so` | XAUUSD | 15m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +61.0% |
| `alpha_3764_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | XAUUSD | 4h | long_short | -12.4% | -2.6% | 25.8% | -0.25 | -0.27 | -0.26 | -6.0% | 304 | 49.0% | 0.90 | +107.2% |
| `alpha_3765_xauusd_1h_comp_kalman_eff_vwap_volum_dip_in_ls` | XAUUSD | 1h | long_short | +0.8% | +0.2% | 7.4% | 0.07 | 0.31 | -0.37 | -2.6% | 105 | 48.6% | 1.03 | +104.6% |
| `alpha_3766_xauusd_5m_gp_ema20_min2_sub_ret_8_wic_0_5_lo` | XAUUSD | 5m | long_only | +0.1% | +0.1% | 1.3% | 0.08 | -1.36 | 1.50 | +1.3% | 11 | 27.3% | 1.08 | +9.2% |
| `alpha_3767_xauusd_1d_liquidity_sweep_reversal_24_0_28_6_so` | XAUUSD | 1d | short_only | -36.6% | -7.3% | 48.8% | -0.66 | -0.74 | -0.63 | -17.2% | 61 | 49.2% | 0.40 | +101.2% |
| `alpha_3768_xauusd_4h_hurst_variance_regime_3_96_0_2_2_0_lo` | XAUUSD | 4h | long_only | -18.4% | -4.0% | 23.2% | -0.67 | -0.30 | -1.17 | -14.7% | 188 | 33.0% | 0.67 | +107.2% |
| `alpha_3769_xauusd_1d_asymmetric_semivariance_60_0_42_momentum_so` | XAUUSD | 1d | short_only | -4.5% | -0.8% | 24.5% | -0.05 | -0.09 | -0.01 | -1.6% | 10 | 40.0% | 0.88 | +101.2% |
| `alpha_3770_xauusd_4h_comp_asymmetric_ibs_revers_dip_in_ls` | XAUUSD | 4h | long_short | -37.9% | -9.1% | 40.0% | -0.78 | -0.93 | -0.63 | -15.1% | 831 | 59.8% | 0.82 | +107.2% |
| `alpha_3771_xauusd_1h_gp_sub_ema20_wick_12_max2_g_0_3_ls` | XAUUSD | 1h | long_short | -32.2% | -9.3% | 40.7% | -0.71 | -0.40 | -1.35 | -21.0% | 1,712 | 55.6% | 0.85 | +104.6% |
| `alpha_3772_xauusd_4h_kalman_efficiency_trend_18_5_0_25_3_30_so` | XAUUSD | 4h | short_only | +6.6% | +1.3% | 19.4% | 0.18 | -0.13 | 0.60 | +11.3% | 92 | 33.7% | 1.14 | +107.2% |
| `alpha_3773_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | XAUUSD | 1d | long_only | -4.3% | -0.7% | 14.4% | -0.09 | -0.21 | 0.00 | -0.8% | 16 | 43.8% | 0.84 | +101.2% |
| `alpha_3774_xauusd_1d_comp_rsi_regime_vwap_volum_filter_ls` | XAUUSD | 1d | long_short | +36.8% | +5.4% | 18.7% | 0.48 | 0.45 | 0.57 | +17.1% | 84 | 50.0% | 1.43 | +101.2% |
| `alpha_3775_xauusd_4h_liquidity_sweep_reversal_24_0_38_10_so` | XAUUSD | 4h | short_only | -25.0% | -5.6% | 37.2% | -0.52 | -0.26 | -0.94 | -18.0% | 191 | 46.6% | 0.76 | +107.2% |
| `alpha_3776_xauusd_30m_gp_mul_min2_gt10_ret_16_ret_0_5_lo` | XAUUSD | 30m | long_only | -3.2% | -1.1% | 16.3% | -0.14 | 0.17 | -0.57 | -4.7% | 283 | 47.4% | 0.95 | +84.8% |
| `alpha_3777_xauusd_1d_kalman_efficiency_trend_40_3_0_55_3_30_ls` | XAUUSD | 1d | long_short | -5.0% | -0.9% | 28.2% | -0.01 | -0.37 | 0.32 | +7.9% | 15 | 26.7% | 0.99 | +101.2% |
| `alpha_3778_xauusd_1d_hurst_variance_regime_6_96_0_16_1_8_lo` | XAUUSD | 1d | long_only | -0.3% | -0.0% | 13.1% | 0.02 | -0.22 | 0.42 | +5.5% | 37 | 51.4% | 1.03 | +101.2% |
| `alpha_3779_xauusd_1h_comp_kalman_eff_donchian_b_filter_so` | XAUUSD | 1h | short_only | -6.1% | -1.6% | 22.8% | -0.09 | -0.93 | 0.67 | +12.7% | 251 | 34.7% | 0.96 | +104.6% |
| `alpha_3780_ethusdt_4h_gp_ema20_min2_max2_ret_4_re_0_5_lo` | ETHUSDT | 4h | long_only | +122.3% | +17.3% | 20.5% | 0.99 | 0.95 | 1.09 | +32.4% | 31 | 48.4% | 2.76 | -61.6% |
| `alpha_3781_ethusdt_1d_kalman_efficiency_trend_40_5_0_25_3_30_so` | ETHUSDT | 1d | short_only | -43.9% | -9.2% | 75.9% | -0.08 | -0.57 | 1.02 | +74.6% | 14 | 35.7% | 0.77 | +147.1% |
| `alpha_3782_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 4h | long_short | +124.7% | +17.6% | 20.5% | 0.85 | 1.00 | 0.42 | +9.5% | 153 | 51.0% | 1.54 | -61.6% |
| `alpha_3783_ethusdt_30m_comp_asymmetric_impulse_ef_agree_so` | ETHUSDT | 30m | short_only | -60.4% | -26.5% | 63.1% | -0.90 | -0.95 | -0.76 | -18.6% | 778 | 36.2% | 0.85 | -38.8% |
| `alpha_3784_ethusdt_1h_asymmetric_semivariance_24_0_22_momentum_l` | ETHUSDT | 1h | long_only | -51.3% | -16.5% | 68.8% | -0.15 | 0.34 | -1.23 | -58.0% | 600 | 34.7% | 0.95 | +9.3% |
| `alpha_3785_ethusdt_1d_gp_ema20_min2_ret_4_volr_6_0_3_ls` | ETHUSDT | 1d | long_short | -92.2% | -34.6% | 97.5% | -0.53 | -1.00 | 0.99 | +78.8% | 32 | 37.5% | 0.63 | +147.1% |
| `alpha_3786_ethusdt_4h_kalman_efficiency_trend_18_8_0_55_3_30_so` | ETHUSDT | 4h | short_only | +90.2% | +13.7% | 49.0% | 0.53 | 0.52 | 0.56 | +23.1% | 83 | 43.4% | 1.50 | -61.6% |
| `alpha_3787_ethusdt_1h_liquidity_sweep_reversal_60_0_28_6_lo` | ETHUSDT | 1h | long_only | +46.6% | +10.1% | 30.9% | 0.56 | 0.20 | 1.32 | +38.4% | 385 | 59.2% | 1.19 | +9.3% |
| `alpha_3788_ethusdt_1d_vwap_volume_dislocation_48_1_6_1_25_thrust` | ETHUSDT | 1d | short_only | +21.5% | +3.3% | 57.4% | 0.26 | -0.26 | 1.21 | +94.8% | 28 | 46.4% | 1.34 | +147.1% |
| `alpha_3789_ethusdt_30m_gp_ema20_min2_mul_volr_6_24_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -38.8% |
| `alpha_3790_ethusdt_4h_comp_rsi_regime_vwap_volum_dip_in_ls` | ETHUSDT | 4h | long_short | +8.1% | +1.6% | 7.1% | 0.45 | -0.35 | 1.49 | +11.9% | 3 | 66.7% | 3.38 | -61.6% |
| `alpha_3791_ethusdt_1d_hurst_variance_regime_3_96_0_16_1_8_so` | ETHUSDT | 1d | short_only | -40.7% | -8.4% | 49.2% | -0.55 | -0.44 | -0.82 | -20.0% | 28 | 42.9% | 0.44 | +147.1% |
| `alpha_3792_ethusdt_5m_gp_sub_ema20_ret_4_max2_ema_0_5_lo` | ETHUSDT | 5m | long_only | +0.2% | +0.1% | 2.9% | 0.07 | -0.49 | 1.51 | +1.3% | 7 | 42.9% | 1.08 | -39.6% |
| `alpha_3793_ethusdt_1h_kalman_efficiency_trend_28_8_0_4_3_30_ls` | ETHUSDT | 1h | long_short | +69.1% | +14.0% | 48.9% | 0.51 | 0.61 | 0.31 | +3.2% | 427 | 33.3% | 1.16 | +9.3% |
| `alpha_3794_ethusdt_4h_asymmetric_semivariance_60_0_32_contrarian` | ETHUSDT | 4h | short_only | -92.4% | -40.3% | 95.6% | -0.95 | -1.03 | -0.73 | -39.3% | 56 | 55.4% | 0.47 | -61.6% |
| `alpha_3795_ethusdt_15m_gp_ema20_min2_ret_32_zs24_r_0_3_ls` | ETHUSDT | 15m | long_short | -72.4% | -40.7% | 86.9% | -0.60 | -0.68 | -0.35 | -19.4% | 1,591 | 33.6% | 0.93 | -57.2% |
| `alpha_3796_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 1h | long_only | -39.1% | -11.7% | 51.7% | -0.62 | -0.45 | -0.94 | -22.6% | 231 | 57.6% | 0.79 | +9.3% |
| `alpha_3797_ethusdt_1d_comp_heiken_ma_vwap_volum_dip_in_so` | ETHUSDT | 1d | short_only | -18.8% | -3.4% | 19.8% | -0.40 | -0.46 | -0.23 | -2.5% | 2 | 0.0% | 0.00 | +147.1% |
| `alpha_3798_ethusdt_30m_kalman_efficiency_trend_12_3_0_25_3_30_so` | ETHUSDT | 30m | short_only | +45.0% | +13.1% | 37.7% | 0.51 | 0.17 | 1.30 | +46.5% | 615 | 31.2% | 1.12 | -38.8% |
| `alpha_3799_ethusdt_4h_liquidity_sweep_reversal_40_0_38_6_so` | ETHUSDT | 4h | short_only | -59.6% | -16.6% | 68.2% | -0.71 | -0.59 | -0.94 | -33.1% | 163 | 49.1% | 0.71 | -61.6% |
| `alpha_3800_ethusdt_1h_hurst_variance_regime_3_96_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -92.1% | -47.1% | 92.1% | -2.52 | -2.00 | -3.63 | -68.9% | 1,231 | 36.6% | 0.59 | +9.3% |
| `alpha_3801_ethusdt_1h_comp_hurst_vari_liquidity_dip_in_ls` | ETHUSDT | 1h | long_short | -90.0% | -43.8% | 90.6% | -1.17 | -1.16 | -1.20 | -50.4% | 1,121 | 52.6% | 0.80 | +9.3% |
| `alpha_3802_ethusdt_4h_hurst_variance_regime_8_48_0_16_1_8_lo` | ETHUSDT | 4h | long_only | -26.6% | -6.0% | 57.0% | -0.00 | -0.00 | -0.01 | -10.7% | 389 | 44.7% | 0.99 | -61.6% |
| `alpha_3803_ethusdt_1h_asymmetric_semivariance_24_0_32_momentum_l` | ETHUSDT | 1h | long_only | -52.9% | -17.2% | 69.2% | -0.22 | 0.11 | -0.95 | -46.6% | 555 | 35.5% | 0.93 | +9.3% |
| `alpha_3804_ethusdt_15m_gp_max2_ema20_ret_4_min2_gt_0_3_ls` | ETHUSDT | 15m | long_short | -51.8% | -25.6% | 57.0% | -0.83 | -0.97 | -0.46 | -11.5% | 919 | 32.4% | 0.87 | -57.2% |
| `alpha_3805_ethusdt_1d_vwap_volume_dislocation_48_2_0_1_45_thrust` | ETHUSDT | 1d | short_only | +0.8% | +0.1% | 47.6% | 0.11 | -0.22 | 0.70 | +27.3% | 20 | 50.0% | 1.15 | +147.1% |
| `alpha_3806_ethusdt_30m_comp_asymmetric_ibs_revers_dip_in_ls` | ETHUSDT | 30m | long_short | -97.9% | -72.5% | 98.0% | -3.32 | -3.61 | -2.60 | -59.0% | 4,407 | 50.6% | 0.76 | -38.8% |
| `alpha_3807_ethusdt_30m_kalman_efficiency_trend_12_3_0_4_3_30_so` | ETHUSDT | 30m | short_only | -17.3% | -6.1% | 42.0% | -0.01 | -0.11 | 0.21 | +1.4% | 478 | 32.9% | 1.00 | -38.8% |
| `alpha_3808_ethusdt_5m_gp_min2_ema20_volr_8_32_min_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -39.6% |
| `alpha_3809_ethusdt_1h_liquidity_sweep_reversal_16_0_38_16_ls` | ETHUSDT | 1h | long_short | -96.8% | -57.6% | 97.2% | -1.40 | -1.31 | -1.61 | -70.2% | 1,366 | 55.4% | 0.79 | +9.3% |
| `alpha_3810_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 4h | long_short | +423.1% | +39.3% | 27.0% | 1.35 | 1.70 | 0.50 | +15.5% | 137 | 51.1% | 2.06 | -61.6% |
| `alpha_3811_ethusdt_1d_hurst_variance_regime_3_96_0_2_2_0_so` | ETHUSDT | 1d | short_only | -44.8% | -9.4% | 45.4% | -0.76 | -0.80 | -0.69 | -17.4% | 18 | 33.3% | 0.26 | +147.1% |
| `alpha_3812_ethusdt_4h_asymmetric_semivariance_60_0_42_contrarian` | ETHUSDT | 4h | short_only | -90.7% | -37.9% | 92.9% | -1.08 | -1.01 | -1.30 | -51.3% | 43 | 55.8% | 0.41 | -61.6% |
| `alpha_3813_ethusdt_1d_kalman_efficiency_trend_40_5_0_55_3_30_lo` | ETHUSDT | 1d | long_only | -40.2% | -8.2% | 78.3% | -0.04 | -0.12 | 0.21 | +3.2% | 12 | 41.7% | 0.82 | +147.1% |
| `alpha_3814_ethusdt_1h_gp_ema20_min2_mul_fundz_21_0_3_ls` | ETHUSDT | 1h | long_short | -21.8% | -6.0% | 32.7% | -0.43 | -0.08 | -1.08 | -18.3% | 136 | 42.6% | 0.81 | +9.3% |
| `alpha_3815_ethusdt_4h_liquidity_sweep_reversal_40_0_38_10_so` | ETHUSDT | 4h | short_only | -75.3% | -24.4% | 83.9% | -0.86 | -0.88 | -0.82 | -36.5% | 136 | 52.2% | 0.66 | -61.6% |
| `alpha_3816_ethusdt_30m_comp_asymmetric_ibs_revers_dip_in_lo` | ETHUSDT | 30m | long_only | -86.8% | -49.0% | 87.5% | -2.59 | -2.55 | -2.72 | -43.6% | 2,106 | 49.7% | 0.72 | -38.8% |
| `alpha_3817_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 1h | long_only | -24.4% | -6.8% | 31.6% | -0.90 | -0.56 | -1.94 | -13.6% | 80 | 48.8% | 0.55 | +9.3% |
| `alpha_3818_ethusdt_1d_comp_hurst_vari_liquidity_dip_in_so` | ETHUSDT | 1d | short_only | -85.2% | -27.3% | 88.0% | -0.18 | -0.04 | -0.73 | -53.5% | 34 | 41.2% | 0.43 | +147.1% |
| `alpha_3819_ethusdt_4h_hurst_variance_regime_8_48_0_2_2_0_lo` | ETHUSDT | 4h | long_only | -9.6% | -2.0% | 50.7% | 0.10 | -0.07 | 0.41 | +13.2% | 347 | 45.8% | 1.03 | -61.6% |
| `alpha_3820_ethusdt_30m_gp_ema20_min2_max2_wick_12_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -38.8% |
| `alpha_3821_ethusdt_1h_kalman_efficiency_trend_28_8_0_55_3_30_ls` | ETHUSDT | 1h | long_short | +183.0% | +29.8% | 46.1% | 0.79 | 0.90 | 0.55 | +20.2% | 370 | 33.8% | 1.28 | +9.3% |
| `alpha_3822_ethusdt_4h_kalman_efficiency_trend_40_8_0_25_3_30_ls` | ETHUSDT | 4h | long_short | +173.4% | +22.3% | 58.0% | 0.64 | 0.47 | 1.10 | +86.8% | 131 | 38.9% | 1.42 | -61.6% |
| `alpha_3823_ethusdt_1h_asymmetric_semivariance_24_0_22_momentum_s` | ETHUSDT | 1h | short_only | -80.5% | -33.6% | 88.7% | -0.65 | -1.31 | 0.79 | +37.7% | 612 | 37.8% | 0.84 | +9.3% |
| `alpha_3824_ethusdt_5m_gp_min2_ema20_ret_16_volr_1_0_5_lo` | ETHUSDT | 5m | long_only | +12.1% | +8.0% | 14.7% | 0.59 | 0.60 | 0.57 | +3.9% | 131 | 43.5% | 1.22 | -39.6% |
| `alpha_3825_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_35_so` | NASDAQ | 1d | short_only | +9.7% | +14.4% | 7.6% | 0.86 | -1.34 | 2.43 | +15.0% | 1 | 100.0% | 999.00 | +9.4% |
| `alpha_3826_nasdaq_4h_liquidity_sweep_reversal_24_0_38_16_so` | NASDAQ | 4h | short_only | +0.1% | +0.1% | 15.7% | 0.08 | -2.10 | 3.29 | +13.1% | 23 | 65.2% | 1.04 | +9.2% |
| `alpha_3827_nasdaq_1h_asymmetric_semivariance_24_0_32_momentum_so` | NASDAQ | 1h | short_only | -21.1% | -29.3% | 27.3% | -1.68 | -3.37 | 1.50 | +6.5% | 92 | 28.3% | 0.60 | +9.0% |
| `alpha_3828_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 4h | long_short | +8.2% | +12.1% | 5.3% | 1.15 | 0.86 | 1.65 | +4.5% | 18 | 50.0% | 2.05 | +9.2% |
| `alpha_3829_nasdaq_1d_hurst_variance_regime_6_96_0_2_2_0_so` | NASDAQ | 1d | short_only | -0.4% | -0.6% | 1.7% | -0.26 | -0.27 | -2.22 | -0.1% | 2 | 0.0% | 0.00 | +9.4% |
| `alpha_3830_nasdaq_30m_comp_asymmetric_vwap_volum_dip_in_so` | NASDAQ | 30m | short_only | -4.0% | -5.8% | 5.1% | -1.68 | -1.17 | -2.92 | -2.0% | 27 | 29.6% | 0.49 | +9.0% |
| `alpha_3831_nasdaq_4h_gp_sub_ema20_ret_4_min2_gt0_0_5_lo` | NASDAQ | 4h | long_only | -0.5% | -0.8% | 1.2% | -0.53 | -0.64 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | +9.2% |
| `alpha_3832_nasdaq_1h_kalman_efficiency_trend_40_5_0_25_3_30_ls` | NASDAQ | 1h | long_short | -10.6% | -15.0% | 19.6% | -0.73 | 0.05 | -2.27 | -10.2% | 73 | 31.5% | 0.80 | +9.0% |
| `alpha_3833_nasdaq_1h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 1h | short_only | -21.3% | -29.5% | 23.8% | -2.85 | -5.18 | 0.79 | +2.2% | 158 | 35.4% | 0.53 | +9.0% |
| `alpha_3834_nasdaq_15m_gp_sub_ema20_ret_32_min2_gt_0_3_ls` | NASDAQ | 15m | long_short | -19.1% | -26.6% | 26.1% | -2.15 | -1.71 | -3.14 | -8.9% | 258 | 36.8% | 0.72 | +9.2% |
| `alpha_3835_nasdaq_1d_kalman_efficiency_trend_40_5_0_4_3_30_so` | NASDAQ | 1d | short_only | +6.5% | +9.6% | 7.1% | 0.67 | 0.00 | 1.23 | +6.5% | 1 | 100.0% | 999.00 | +9.4% |
| `alpha_3836_nasdaq_4h_comp_heiken_ma_donchian_b_filter_lo` | NASDAQ | 4h | long_only | -0.7% | -1.0% | 9.2% | -0.03 | 1.41 | -3.57 | -7.7% | 18 | 33.3% | 0.98 | +9.2% |
| `alpha_3837_nasdaq_30m_gp_ema20_min2_ret_32_sub_vs_0_5_lo` | NASDAQ | 30m | long_only | -0.7% | -1.0% | 0.9% | -1.04 | -1.25 | 0.00 | +0.0% | 2 | 50.0% | 0.13 | +9.0% |
| `alpha_3838_nasdaq_1d_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 1d | short_only | -0.0% | -0.1% | 0.8% | -0.03 | -0.69 | 0.84 | +0.4% | 1 | 0.0% | 0.00 | +9.4% |
| `alpha_3839_nasdaq_1h_hurst_variance_regime_3_96_0_12_1_6_ls` | NASDAQ | 1h | long_short | -46.1% | -59.4% | 48.4% | -5.16 | -5.39 | -4.87 | -18.9% | 630 | 36.2% | 0.58 | +9.0% |
| `alpha_3840_nasdaq_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo` | NASDAQ | 5m | long_only | -0.1% | -0.2% | 0.1% | -1.21 | 0.00 | -2.22 | -0.1% | 1 | 0.0% | 0.00 | +9.1% |
| `alpha_3841_nasdaq_30m_kalman_efficiency_trend_12_3_0_55_3_30_so` | NASDAQ | 30m | short_only | -17.0% | -23.9% | 19.2% | -1.87 | -3.20 | 0.03 | -0.2% | 97 | 23.7% | 0.58 | +9.0% |
| `alpha_3842_nasdaq_4h_hurst_variance_regime_3_96_0_2_2_0_ls` | NASDAQ | 4h | long_short | -15.5% | -21.8% | 15.5% | -2.39 | -1.76 | -3.49 | -9.0% | 78 | 33.3% | 0.49 | +9.2% |
| `alpha_3843_nasdaq_1d_comp_rsi_regime_liquidity_dip_in_so` | NASDAQ | 1d | short_only | -2.8% | -4.1% | 2.8% | -1.30 | -1.56 | 0.00 | +0.0% | 2 | 0.0% | 0.00 | +9.4% |
| `alpha_3844_nasdaq_1h_asymmetric_semivariance_24_0_32_momentum_lo` | NASDAQ | 1h | long_only | -19.3% | -26.9% | 26.6% | -1.63 | -0.52 | -3.68 | -15.3% | 102 | 37.2% | 0.63 | +9.0% |
| `alpha_3845_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 1h | long_short | -16.6% | -23.3% | 16.8% | -2.36 | -1.19 | -4.84 | -11.2% | 155 | 43.2% | 0.62 | +9.0% |
| `alpha_3846_nasdaq_4h_kalman_efficiency_trend_12_8_0_4_3_30_so` | NASDAQ | 4h | short_only | -14.9% | -20.9% | 19.2% | -1.28 | -2.11 | -0.63 | -3.9% | 21 | 38.1% | 0.40 | +9.2% |
| `alpha_3847_nasdaq_4h_liquidity_sweep_reversal_60_0_38_10_ls` | NASDAQ | 4h | long_short | -6.3% | -9.1% | 11.4% | -0.73 | -0.27 | -1.49 | -4.8% | 31 | 45.2% | 0.69 | +9.2% |
| `alpha_3848_nasdaq_1h_comp_hurst_vari_liquidity_dip_in_lo` | NASDAQ | 1h | long_only | -2.4% | -3.5% | 13.0% | -0.29 | 1.40 | -2.33 | -7.1% | 93 | 55.9% | 0.92 | +9.0% |
| `alpha_3849_nasdaq_15m_gp_ema20_min2_max2_volr_6_2_0_3_ls` | NASDAQ | 15m | long_short | -40.8% | -53.5% | 40.9% | -4.00 | -6.93 | -1.02 | -6.1% | 379 | 27.2% | 0.58 | +9.2% |
| `alpha_3850_nasdaq_1d_hurst_variance_regime_8_36_0_12_1_6_so` | NASDAQ | 1d | short_only | +1.0% | +1.5% | 5.7% | 0.21 | 0.15 | 0.39 | +0.5% | 6 | 50.0% | 1.22 | +9.4% |
| `alpha_3851_nasdaq_30m_comp_rsi_regime_donchian_b_filter_lo` | NASDAQ | 30m | long_only | -19.5% | -27.1% | 24.8% | -2.15 | -1.49 | -4.03 | -9.9% | 203 | 29.1% | 0.69 | +9.0% |
| `alpha_3852_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | NASDAQ | 4h | long_short | +2.6% | +3.8% | 2.5% | 0.82 | 0.92 | 0.90 | +1.3% | 11 | 81.8% | 2.67 | +9.2% |
| `alpha_3853_nasdaq_1h_liquidity_sweep_reversal_24_0_28_10_so` | NASDAQ | 1h | short_only | -16.0% | -22.5% | 24.1% | -1.66 | -4.21 | 2.73 | +9.9% | 128 | 43.0% | 0.68 | +9.0% |
| `alpha_3854_nasdaq_5m_gp_ema20_min2_fundz_21_ret_0_5_lo` | NASDAQ | 5m | long_only | -2.8% | -4.0% | 3.3% | -1.80 | -2.53 | -0.98 | -0.6% | 37 | 32.4% | 0.50 | +9.1% |
| `alpha_3855_nasdaq_30m_kalman_efficiency_trend_12_5_0_25_3_30_so` | NASDAQ | 30m | short_only | -22.2% | -30.7% | 23.5% | -2.28 | -3.56 | -0.52 | -2.5% | 150 | 24.7% | 0.58 | +9.0% |
| `alpha_3856_nasdaq_1h_asymmetric_semivariance_24_0_42_momentum_lo` | NASDAQ | 1h | long_only | -10.1% | -14.5% | 20.4% | -0.93 | 0.29 | -2.87 | -11.4% | 92 | 37.0% | 0.76 | +9.0% |
| `alpha_3857_nasdaq_1d_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 1d | short_only | -2.2% | -3.1% | 2.6% | -1.55 | -0.69 | -2.68 | -1.8% | 1 | 0.0% | 0.00 | +9.4% |
| `alpha_3858_nasdaq_4h_hurst_variance_regime_4_36_0_12_1_6_ls` | NASDAQ | 4h | long_short | -28.5% | -38.7% | 38.9% | -2.82 | -6.07 | 2.65 | +10.9% | 209 | 34.0% | 0.61 | +9.2% |
| `alpha_3859_nasdaq_1d_gp_ema20_min2_gt05_ret_32_v_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_3860_nasdaq_1d_kalman_efficiency_trend_40_5_0_55_3_30_so` | NASDAQ | 1d | short_only | +0.6% | +0.8% | 8.0% | 0.13 | 0.00 | 0.23 | +0.6% | 1 | 100.0% | 999.00 | +9.4% |
| `alpha_3861_nasdaq_4h_comp_hurst_vari_vwap_volum_filter_lo` | NASDAQ | 4h | long_only | -1.4% | -2.1% | 3.7% | -0.67 | -0.13 | -1.59 | -1.3% | 11 | 27.3% | 0.65 | +9.2% |
| `alpha_3862_nasdaq_1h_gp_ema20_min2_ret_32_sub_re_0_3_ls` | NASDAQ | 1h | long_short | -5.8% | -8.3% | 11.7% | -0.37 | -0.52 | -0.07 | -0.7% | 89 | 37.1% | 0.88 | +9.0% |
| `alpha_3863_nasdaq_1h_hurst_variance_regime_4_36_0_2_2_0_lo` | NASDAQ | 1h | long_only | -33.9% | -45.4% | 34.5% | -4.99 | -3.99 | -6.93 | -19.1% | 259 | 30.9% | 0.40 | +9.0% |
| `alpha_3864_nasdaq_4h_liquidity_sweep_reversal_60_0_38_16_ls` | NASDAQ | 4h | long_short | -9.8% | -14.0% | 17.4% | -0.87 | -0.63 | -1.27 | -6.3% | 27 | 51.9% | 0.58 | +9.2% |
| `alpha_3865_nasdaq_1d_comp_rsi_regime_ibs_revers_dip_in_so` | NASDAQ | 1d | short_only | -0.1% | -0.2% | 10.8% | 0.06 | -0.84 | 1.24 | +4.7% | 16 | 50.0% | 1.02 | +9.4% |
| `alpha_3866_nasdaq_30m_gp_ema20_max2_add_fundz_21_0_5_lo` | NASDAQ | 30m | long_only | -6.4% | -9.2% | 19.5% | -0.46 | 1.10 | -4.77 | -14.2% | 125 | 37.6% | 0.90 | +9.0% |
| `alpha_3867_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 1h | long_only | -8.7% | -12.4% | 9.1% | -1.34 | -0.22 | -3.70 | -7.6% | 78 | 55.1% | 0.68 | +9.0% |
| `alpha_3868_nasdaq_4h_kalman_efficiency_trend_12_8_0_55_3_30_so` | NASDAQ | 4h | short_only | -11.9% | -16.9% | 14.2% | -1.14 | -1.67 | -0.69 | -3.6% | 19 | 36.8% | 0.40 | +9.2% |
| `alpha_3869_nasdaq_30m_comp_hurst_vari_vwap_volum_dip_in_ls` | NASDAQ | 30m | long_short | -16.0% | -22.5% | 20.3% | -1.90 | -2.47 | -1.02 | -3.5% | 205 | 46.8% | 0.71 | +9.0% |
| `alpha_3870_nasdaq_1h_asymmetric_semivariance_36_0_22_momentum_lo` | NASDAQ | 1h | long_only | -7.4% | -10.6% | 17.1% | -0.55 | 1.08 | -3.23 | -13.9% | 75 | 38.7% | 0.83 | +9.0% |
| `alpha_3871_nasdaq_15m_gp_ema20_min2_mul_eff_16_fu_0_3_ls` | NASDAQ | 15m | long_short | -12.2% | -17.3% | 14.9% | -3.17 | -4.90 | 0.81 | +0.9% | 141 | 36.9% | 0.58 | +9.2% |
| `alpha_3872_nasdaq_1d_hurst_variance_regime_8_36_0_16_1_8_so` | NASDAQ | 1d | short_only | +4.0% | +5.9% | 2.6% | 0.79 | 0.79 | 0.79 | +1.1% | 5 | 40.0% | 2.84 | +9.4% |
| `alpha_3873_nasdaq_1h_liquidity_sweep_reversal_60_0_28_10_ls` | NASDAQ | 1h | long_short | -15.6% | -21.9% | 24.2% | -1.43 | -3.50 | 1.49 | +6.2% | 144 | 49.3% | 0.75 | +9.0% |
| `alpha_3874_nasdaq_30m_kalman_efficiency_trend_12_5_0_4_3_30_so` | NASDAQ | 30m | short_only | -20.3% | -28.3% | 21.4% | -2.14 | -3.46 | -0.38 | -1.9% | 132 | 22.7% | 0.58 | +9.0% |
| `alpha_3875_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | NASDAQ | 4h | long_short | +2.4% | +3.5% | 3.1% | 0.71 | 0.85 | 0.71 | +1.1% | 11 | 63.6% | 1.99 | +9.2% |
| `alpha_3876_nasdaq_5m_gp_min2_diff4_mul_ret_32_wi_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_3877_nasdaq_1d_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 1d | short_only | -0.0% | -0.1% | 0.8% | -0.03 | -0.69 | 0.84 | +0.4% | 1 | 0.0% | 0.00 | +9.4% |
| `alpha_3878_nasdaq_4h_hurst_variance_regime_8_36_0_2_2_0_lo` | NASDAQ | 4h | long_only | -12.5% | -17.7% | 21.6% | -1.25 | -2.20 | 0.10 | +0.0% | 60 | 38.3% | 0.64 | +9.2% |
| `alpha_3879_nasdaq_1h_kalman_efficiency_trend_40_5_0_4_3_30_ls` | NASDAQ | 1h | long_short | -16.4% | -23.1% | 22.4% | -1.35 | -0.55 | -2.96 | -11.9% | 63 | 30.2% | 0.64 | +9.0% |
| `alpha_3880_nasdaq_1d_comp_heiken_ma_liquidity_dip_in_so` | NASDAQ | 1d | short_only | -0.2% | -0.3% | 0.2% | -1.55 | -1.86 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | +9.4% |
| `alpha_3881_nasdaq_4h_liquidity_sweep_reversal_40_0_28_6_so` | NASDAQ | 4h | short_only | -8.0% | -11.5% | 12.4% | -1.59 | -3.05 | 1.85 | +2.7% | 34 | 29.4% | 0.56 | +9.2% |
| `alpha_3882_nasdaq_1h_comp_hurst_vari_ibs_revers_dip_in_lo` | NASDAQ | 1h | long_only | -22.0% | -30.4% | 23.0% | -3.94 | -3.29 | -5.20 | -11.2% | 242 | 36.8% | 0.51 | +9.0% |
| `alpha_3883_nasdaq_30m_gp_sub_ema20_ret_4_max2_fun_0_5_lo` | NASDAQ | 30m | long_only | +0.7% | +1.0% | 0.7% | 1.41 | 1.48 | 2.22 | +0.1% | 2 | 100.0% | 999.00 | +9.0% |
| `alpha_3884_nasdaq_1d_kalman_efficiency_trend_40_8_0_25_3_30_so` | NASDAQ | 1d | short_only | +1.7% | +2.4% | 8.2% | 0.23 | -1.57 | 1.49 | +7.9% | 2 | 50.0% | 1.36 | +9.4% |
| `alpha_3885_nasdaq_1h_asymmetric_semivariance_24_0_42_contrarian` | NASDAQ | 1h | long_short | -15.0% | -21.1% | 21.0% | -1.17 | -0.50 | -2.31 | -11.1% | 194 | 56.7% | 0.80 | +9.0% |
| `alpha_3886_nasdaq_5m_gp_ema20_min2_eff_8_wick_1_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_3887_nasdaq_30m_comp_rsi_regime_vwap_volum_dip_in_ls` | NASDAQ | 30m | long_short | -1.1% | -1.7% | 1.2% | -1.29 | -0.52 | -2.22 | -1.0% | 3 | 33.3% | 0.14 | +9.0% |
| `alpha_3888_nasdaq_1h_hurst_variance_regime_4_48_0_12_1_6_lo` | NASDAQ | 1h | long_only | -33.7% | -45.2% | 35.7% | -4.34 | -3.10 | -6.85 | -19.8% | 347 | 33.7% | 0.51 | +9.0% |
| `alpha_3889_nasdaq_1d_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 1d | short_only | -2.2% | -3.1% | 2.6% | -1.55 | -0.69 | -2.68 | -1.8% | 1 | 0.0% | 0.00 | +9.4% |
| `alpha_3890_nasdaq_1h_liquidity_sweep_reversal_60_0_28_16_ls` | NASDAQ | 1h | long_short | -16.7% | -23.5% | 28.6% | -1.44 | -3.88 | 2.14 | +9.8% | 114 | 41.2% | 0.72 | +9.0% |
| `alpha_3891_nasdaq_15m_gp_ema20_min2_ema20_ret_4_m_0_3_ls` | NASDAQ | 15m | long_short | -31.2% | -42.1% | 33.2% | -2.68 | -3.49 | -1.73 | -9.6% | 291 | 32.3% | 0.63 | +9.2% |
| `alpha_3892_nasdaq_4h_kalman_efficiency_trend_18_3_0_25_3_30_so` | NASDAQ | 4h | short_only | -15.8% | -22.2% | 19.4% | -1.69 | -2.42 | -1.10 | -5.1% | 18 | 22.2% | 0.23 | +9.2% |
| `alpha_3893_nasdaq_1d_hurst_variance_regime_8_36_0_2_2_0_so` | NASDAQ | 1d | short_only | -0.2% | -0.3% | 1.9% | -0.06 | -0.71 | 0.55 | +0.6% | 4 | 50.0% | 0.94 | +9.4% |
| `alpha_3894_nasdaq_4h_comp_rsi_regime_vwap_volum_filter_lo` | NASDAQ | 4h | long_only | +3.8% | +5.6% | 5.3% | 0.64 | 1.86 | -2.67 | -4.4% | 40 | 50.0% | 1.22 | +9.2% |
| `alpha_3895_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 1h | long_only | -11.1% | -15.8% | 12.5% | -1.41 | 0.04 | -3.91 | -11.1% | 62 | 51.6% | 0.65 | +9.0% |
| `alpha_3896_nasdaq_30m_kalman_efficiency_trend_12_5_0_55_3_30_so` | NASDAQ | 30m | short_only | -14.0% | -19.7% | 16.7% | -1.49 | -2.77 | 0.24 | +0.6% | 111 | 25.2% | 0.67 | +9.0% |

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
| **#8** | `alpha_3853_nasdaq_1h_liquidity_sweep_reversal_24_0_28_10_so` | NASDAQ | 1h | 2.73 | +9.9% | 24.1% | 128 | 0.00 | `2026-12-13` |
| **#9** | `alpha_3858_nasdaq_4h_hurst_variance_regime_4_36_0_12_1_6_ls` | NASDAQ | 4h | 2.65 | +10.9% | 38.9% | 209 | 0.00 | `2026-12-13` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_3826_nasdaq_4h_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `TRADES_LT_30`
- `alpha_3734_nasdaq_4h_liquidity_sweep_reversal_24_0_38_10_so`: เหตุผล `TRADES_LT_30`
- `alpha_3678_nasdaq_30m_gp_ema20_min2_ret_32_volr_1_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3825_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_3727_nasdaq_4h_gp_add_ema20_ret_4_max2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3642_ethusdt_5m_gp_ema20_sub_ret_8_vsurge_3_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3883_nasdaq_30m_gp_sub_ema20_ret_4_max2_fun_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3723_nasdaq_1d_hurst_variance_regime_6_96_0_12_1_6_so`: เหตุผล `TRADES_LT_30`
- `alpha_3701_nasdaq_1d_gp_ema20_min2_ret_32_sub_re_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_3828_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_3720_nasdaq_1d_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_3792_ethusdt_5m_gp_sub_ema20_ret_4_max2_ema_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3766_xauusd_5m_gp_ema20_min2_sub_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3790_ethusdt_4h_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30`
- `alpha_3884_nasdaq_1d_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3726_nasdaq_1d_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3615_ethusdt_30m_gp_sub_ema20_ret_4_max2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3717_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_3673_nasdaq_5m_gp_ema20_min2_fundz_21_ret_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3865_nasdaq_1d_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_3835_nasdaq_1d_kalman_efficiency_trend_40_5_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3788_ethusdt_1d_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3665_nasdaq_1d_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3628_ethusdt_30m_gp_sub_ema20_ret_4_max2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3657_ethusdt_4h_kalman_efficiency_trend_40_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3822_ethusdt_4h_kalman_efficiency_trend_40_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3579_ethusdt_1d_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3552_xauusd_1d_kalman_efficiency_trend_28_8_0_55_3_30_ls`: เหตุผล `TRADES_LT_30`
- `alpha_3740_xauusd_1d_kalman_efficiency_trend_40_3_0_25_3_30_ls`: เหตุผล `TRADES_LT_30`
- `alpha_3781_ethusdt_1d_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3785_ethusdt_1d_gp_ema20_min2_ret_4_volr_6_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3602_ethusdt_1d_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3852_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_3838_nasdaq_1d_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_3877_nasdaq_1d_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_3596_ethusdt_1d_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_3823_ethusdt_1h_asymmetric_semivariance_24_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3872_nasdaq_1d_hurst_variance_regime_8_36_0_16_1_8_so`: เหตุผล `TRADES_LT_30`
- `alpha_3696_nasdaq_1d_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_3759_xauusd_1d_kalman_efficiency_trend_40_3_0_4_3_30_ls`: เหตุผล `TRADES_LT_30`
- `alpha_3626_ethusdt_1h_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30`
- `alpha_3875_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_3805_ethusdt_1d_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_3551_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_3575_xauusd_15m_gp_ema20_min2_min2_wick_12_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3640_ethusdt_1d_gp_ema20_min2_eff_8_ltm05_f_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3623_ethusdt_1d_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3737_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_3758_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_3712_nasdaq_1d_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3580_ethusdt_30m_comp_asymmetric_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3893_nasdaq_1d_hurst_variance_regime_8_36_0_2_2_0_so`: เหตุผล `TRADES_LT_30`
- `alpha_3588_ethusdt_1d_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3742_xauusd_1d_asymmetric_semivariance_60_0_22_momentum_so`: เหตุผล `TRADES_LT_30`
- `alpha_3749_xauusd_1d_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `TRADES_LT_30`
- `alpha_3739_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_3635_ethusdt_4h_kalman_efficiency_trend_40_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3819_ethusdt_4h_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3618_ethusdt_4h_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3850_nasdaq_1d_hurst_variance_regime_8_36_0_12_1_6_so`: เหตุผล `TRADES_LT_30`
- `alpha_3585_ethusdt_1d_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3584_ethusdt_4h_kalman_efficiency_trend_18_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3620_ethusdt_1d_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_3571_xauusd_1d_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3724_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `TRADES_LT_30`
- `alpha_3777_xauusd_1d_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `TRADES_LT_30`
- `alpha_3638_ethusdt_4h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3605_ethusdt_1d_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_3648_ethusdt_1h_kalman_efficiency_trend_28_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_3627_ethusdt_1d_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3692_nasdaq_1d_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3860_nasdaq_1d_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_3693_nasdaq_4h_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3813_ethusdt_1d_kalman_efficiency_trend_40_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_3622_ethusdt_4h_hurst_variance_regime_8_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_3653_ethusdt_1d_hurst_variance_regime_3_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_3631_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_3578_ethusdt_4h_gp_sub_ema20_ret_4_min2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_3656_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_3841_nasdaq_30m_kalman_efficiency_trend_12_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_3583_ethusdt_1h_liquidity_sweep_reversal_40_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_3554_xauusd_1d_asymmetric_semivariance_60_0_42_momentum_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE`
- `alpha_3755_xauusd_1d_asymmetric_semivariance_60_0_32_momentum_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE`
- `alpha_3671_nasdaq_15m_gp_ema20_min2_sub_ret_8_vsu_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_3643_ethusdt_4h_hurst_variance_regime_8_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_3773_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE`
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
- `alpha_3738_xauusd_4h_gp_sub_ema20_ret_4_max2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3751_xauusd_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3763_xauusd_15m_gp_sub_ema20_wick_1_min2_gt_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3789_ethusdt_30m_gp_ema20_min2_mul_volr_6_24_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3808_ethusdt_5m_gp_min2_ema20_volr_8_32_min_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3820_ethusdt_30m_gp_ema20_min2_max2_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3859_nasdaq_1d_gp_ema20_min2_gt05_ret_32_v_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3876_nasdaq_5m_gp_min2_diff4_mul_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3886_nasdaq_5m_gp_ema20_min2_eff_8_wick_1_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3880_nasdaq_1d_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3609_ethusdt_5m_gp_sub_min2_neg_vsurge_36_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3695_nasdaq_30m_gp_ema20_min2_eff_8_sub_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3837_nasdaq_30m_gp_ema20_min2_ret_32_sub_vs_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3831_nasdaq_4h_gp_sub_ema20_ret_4_min2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3683_nasdaq_1d_hurst_variance_regime_6_72_0_16_1_8_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3843_nasdaq_1d_comp_rsi_regime_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3704_nasdaq_1d_hurst_variance_regime_6_72_0_2_2_0_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3614_ethusdt_1h_kalman_efficiency_trend_28_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3612_ethusdt_4h_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3690_nasdaq_15m_gp_ema20_min2_ret_32_sub_vs_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3802_ethusdt_4h_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3769_xauusd_1d_asymmetric_semivariance_60_0_42_momentum_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3574_xauusd_1d_hurst_variance_regime_6_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3600_ethusdt_4h_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3715_nasdaq_30m_comp_asymmetric_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3754_xauusd_15m_gp_ema20_min2_mul_ret_8_vol_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3862_nasdaq_1h_gp_ema20_min2_ret_32_sub_re_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3732_nasdaq_4h_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3566_xauusd_5m_gp_ema20_min2_max2_volr_8_3_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3557_xauusd_1d_hurst_variance_regime_6_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3633_ethusdt_1d_hurst_variance_regime_3_72_0_2_2_0_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3719_nasdaq_4h_kalman_efficiency_trend_12_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3625_ethusdt_4h_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3611_ethusdt_30m_comp_asymmetric_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3607_ethusdt_4h_kalman_efficiency_trend_12_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3608_ethusdt_1d_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3797_ethusdt_1d_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3764_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3741_xauusd_4h_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3629_ethusdt_1h_kalman_efficiency_trend_28_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3555_xauusd_1h_gp_ema20_min2_max2_wick_12_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3601_ethusdt_1h_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3750_xauusd_4h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3795_ethusdt_15m_gp_ema20_min2_ret_32_zs24_r_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3765_xauusd_1h_comp_kalman_eff_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3874_nasdaq_30m_kalman_efficiency_trend_12_5_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3595_ethusdt_4h_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3677_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3563_xauusd_15m_gp_ema20_min2_mul_ret_8_vol_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3645_ethusdt_1d_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3591_ethusdt_4h_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3553_xauusd_4h_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3592_ethusdt_1h_kalman_efficiency_trend_28_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3662_nasdaq_30m_comp_asymmetric_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3804_ethusdt_15m_gp_max2_ema20_ret_4_min2_gt_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3710_nasdaq_4h_hurst_variance_regime_8_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3647_ethusdt_4h_liquidity_sweep_reversal_40_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3745_xauusd_1d_hurst_variance_regime_6_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3567_xauusd_1d_asymmetric_semivariance_36_0_42_momentum_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3855_nasdaq_30m_kalman_efficiency_trend_12_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3582_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3639_ethusdt_1h_liquidity_sweep_reversal_40_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3776_xauusd_30m_gp_mul_min2_gt10_ret_16_ret_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3587_ethusdt_1h_gp_sub_ema20_fundz_42_min2_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3680_nasdaq_4h_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3846_nasdaq_4h_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3767_xauusd_1d_liquidity_sweep_reversal_24_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3770_xauusd_4h_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3731_nasdaq_1h_liquidity_sweep_reversal_60_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3651_ethusdt_4h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3746_xauusd_1h_comp_kalman_eff_impulse_ef_agree_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3630_ethusdt_4h_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3868_nasdaq_4h_kalman_efficiency_trend_12_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3811_ethusdt_1d_hurst_variance_regime_3_96_0_2_2_0_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3818_ethusdt_1d_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3794_ethusdt_4h_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3634_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3681_nasdaq_1h_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3559_xauusd_4h_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3669_nasdaq_4h_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3783_ethusdt_30m_comp_asymmetric_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3564_xauusd_1d_liquidity_sweep_reversal_16_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3655_ethusdt_1h_liquidity_sweep_reversal_40_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3815_ethusdt_4h_liquidity_sweep_reversal_40_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3791_ethusdt_1d_hurst_variance_regime_3_96_0_16_1_8_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3586_ethusdt_4h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3757_xauusd_1h_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3604_ethusdt_1h_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3760_xauusd_4h_liquidity_sweep_reversal_24_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3796_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3799_ethusdt_4h_liquidity_sweep_reversal_40_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3775_xauusd_4h_liquidity_sweep_reversal_24_0_38_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3593_ethusdt_1d_hurst_variance_regime_8_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3803_ethusdt_1h_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3613_ethusdt_4h_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3854_nasdaq_5m_gp_ema20_min2_fundz_21_ret_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3668_nasdaq_30m_kalman_efficiency_trend_12_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3869_nasdaq_30m_comp_hurst_vari_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3849_nasdaq_15m_gp_ema20_min2_max2_volr_6_2_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3721_nasdaq_1h_liquidity_sweep_reversal_60_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3691_nasdaq_4h_hurst_variance_regime_6_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3644_ethusdt_30m_comp_asymmetric_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3814_ethusdt_1h_gp_ema20_min2_mul_fundz_21_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3616_ethusdt_1d_hurst_variance_regime_3_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3892_nasdaq_4h_kalman_efficiency_trend_18_3_0_25_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3632_ethusdt_30m_comp_asymmetric_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3752_xauusd_1d_liquidity_sweep_reversal_16_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3768_xauusd_4h_hurst_variance_regime_3_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3573_xauusd_4h_liquidity_sweep_reversal_24_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3619_ethusdt_1h_liquidity_sweep_reversal_16_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3801_ethusdt_1h_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3706_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3685_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3784_ethusdt_1h_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3864_nasdaq_4h_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3697_nasdaq_4h_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3597_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3812_ethusdt_4h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3652_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3771_xauusd_1h_gp_sub_ema20_wick_12_max2_g_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3743_xauusd_1h_gp_ema20_min2_mul_eff_16_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3658_nasdaq_1d_gp_sub_ema20_ret_4_min2_gt0_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3847_nasdaq_4h_liquidity_sweep_reversal_60_0_38_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3861_nasdaq_4h_comp_hurst_vari_vwap_volum_filter_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3809_ethusdt_1h_liquidity_sweep_reversal_16_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3891_nasdaq_15m_gp_ema20_min2_ema20_ret_4_m_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3817_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3713_nasdaq_4h_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3675_nasdaq_4h_hurst_variance_regime_3_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3705_nasdaq_5m_gp_ema20_diff4_volr_12_48_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3840_nasdaq_5m_gp_ema20_min2_mul_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3887_nasdaq_30m_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3829_nasdaq_1d_hurst_variance_regime_6_96_0_2_2_0_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3736_nasdaq_1d_hurst_variance_regime_6_96_0_16_1_8_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3636_ethusdt_15m_gp_ema20_max2_add_fundz_21_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3761_xauusd_30m_gp_min2_diff4_sub_ret_32_ef_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3832_nasdaq_1h_kalman_efficiency_trend_40_5_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3661_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3885_nasdaq_1h_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3663_nasdaq_1d_hurst_variance_regime_6_72_0_12_1_6_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3848_nasdaq_1h_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3679_nasdaq_4h_kalman_efficiency_trend_12_5_0_4_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3594_ethusdt_5m_gp_ema20_max2_ret_32_wick_4_0_5_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3700_nasdaq_4h_kalman_efficiency_trend_12_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3806_ethusdt_30m_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3894_nasdaq_4h_comp_rsi_regime_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3857_nasdaq_1d_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3889_nasdaq_1d_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3816_ethusdt_30m_comp_asymmetric_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3856_nasdaq_1h_asymmetric_semivariance_24_0_42_momentum_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3830_nasdaq_30m_comp_asymmetric_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3682_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3879_nasdaq_1h_kalman_efficiency_trend_40_5_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3834_nasdaq_15m_gp_sub_ema20_ret_32_min2_gt_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3870_nasdaq_1h_asymmetric_semivariance_36_0_22_momentum_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3664_nasdaq_1h_gp_ema20_min2_mul_ret_4_ret_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3842_nasdaq_4h_hurst_variance_regime_3_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3718_nasdaq_15m_gp_min2_diff4_ema20_ret_4_e_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3610_ethusdt_1h_hurst_variance_regime_3_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3836_nasdaq_4h_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3637_ethusdt_1h_hurst_variance_regime_3_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3800_ethusdt_1h_hurst_variance_regime_3_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3589_ethusdt_1h_hurst_variance_regime_3_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3844_nasdaq_1h_asymmetric_semivariance_24_0_32_momentum_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3867_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3895_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3676_nasdaq_1h_kalman_efficiency_trend_40_3_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3699_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3711_nasdaq_1h_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3851_nasdaq_30m_comp_rsi_regime_donchian_b_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3621_ethusdt_15m_gp_min2_diff4_mul_eff_8_ret_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3598_ethusdt_15m_gp_min2_diff4_mul_eff_8_ret_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3707_nasdaq_1h_kalman_efficiency_trend_40_3_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3733_nasdaq_15m_gp_mul_ema20_vsurge_20_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3866_nasdaq_30m_gp_ema20_max2_add_fundz_21_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3845_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3839_nasdaq_1h_hurst_variance_regime_3_96_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3882_nasdaq_1h_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3722_nasdaq_5m_gp_min2_ema20_ret_4_ret_32_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3716_nasdaq_1h_hurst_variance_regime_3_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3606_ethusdt_15m_gp_min2_diff4_sub_ret_32_ef_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3728_nasdaq_1h_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3888_nasdaq_1h_hurst_variance_regime_4_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3863_nasdaq_1h_hurst_variance_regime_4_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3670_nasdaq_1h_hurst_variance_regime_4_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3702_nasdaq_30m_comp_asymmetric_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3698_nasdaq_1h_hurst_variance_regime_4_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3735_nasdaq_5m_gp_add_mul_eff_8_min2_eff_3_0_5_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3684_nasdaq_30m_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3730_nasdaq_30m_comp_kalman_eff_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_3654_ethusdt_15m_gp_diff4_mul_ltm05_ret_16_m_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

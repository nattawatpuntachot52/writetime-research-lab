# Alpha_mining — Alpha Mining Daily Summary (2026-12-21)

- **Generated (UTC):** `2026-12-21T12:36:24Z`
- **Models Tested Today:** `585` (`ETHUSDT`: 240, `NASDAQ`: 240, `XAUUSD`: 105) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `8136`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=8136` trials = `0.907521`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-21 — 585 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_7552_xauusd_1d_kalman_efficiency_trend_40_8_0_55_3_30_lo` | XAUUSD | 1d | long_only | +51.1% | +7.1% | 21.0% | 0.57 | 0.22 | 1.03 | +41.0% | 11 | 45.5% | 3.83 | +93.2% |
| `alpha_7553_xauusd_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | XAUUSD | 4h | long_short | +2.2% | +0.4% | 11.0% | 0.12 | -0.44 | 0.92 | +9.0% | 125 | 52.8% | 1.07 | +102.6% |
| `alpha_7554_xauusd_4h_gp_ema20_min2_ema8_ret_16_s_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +102.6% |
| `alpha_7555_xauusd_1d_comp_hurst_vari_vwap_volum_filter_so` | XAUUSD | 1d | short_only | -2.5% | -0.4% | 7.3% | -0.19 | 0.50 | -1.14 | -5.9% | 8 | 25.0% | 0.67 | +93.2% |
| `alpha_7556_xauusd_1h_liquidity_sweep_reversal_40_0_28_16_lo` | XAUUSD | 1h | long_only | -32.8% | -9.5% | 42.0% | -0.89 | -0.52 | -1.41 | -25.3% | 371 | 50.4% | 0.74 | +100.4% |
| `alpha_7557_xauusd_4h_kalman_efficiency_trend_28_8_0_25_3_30_ls` | XAUUSD | 4h | long_short | +66.9% | +10.8% | 19.9% | 0.67 | 0.51 | 0.95 | +34.8% | 150 | 40.7% | 1.50 | +102.6% |
| `alpha_7558_xauusd_30m_gp_ema20_min2_ret_32_sub_vo_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +82.3% |
| `alpha_7559_xauusd_1d_hurst_variance_regime_8_72_0_2_2_0_ls` | XAUUSD | 1d | long_short | -35.0% | -6.9% | 39.4% | -0.66 | -0.59 | -0.82 | -18.8% | 85 | 36.5% | 0.60 | +93.2% |
| `alpha_7560_xauusd_30m_comp_asymmetric_vwap_volum_filter_lo` | XAUUSD | 30m | long_only | -17.7% | -6.3% | 27.8% | -0.69 | -1.12 | 0.06 | +0.1% | 776 | 39.0% | 0.87 | +82.3% |
| `alpha_7561_xauusd_4h_asymmetric_semivariance_36_0_42_contrarian` | XAUUSD | 4h | short_only | -38.7% | -9.3% | 47.7% | -0.72 | -0.93 | -0.51 | -14.2% | 104 | 51.9% | 0.60 | +102.6% |
| `alpha_7562_xauusd_1h_kalman_efficiency_trend_40_5_0_25_3_30_so` | XAUUSD | 1h | short_only | -11.5% | -3.0% | 21.5% | -0.24 | -0.49 | -0.04 | -2.3% | 156 | 32.7% | 0.87 | +100.4% |
| `alpha_7563_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt` | XAUUSD | 1d | long_short | +15.2% | +2.4% | 9.5% | 0.34 | -0.05 | 0.72 | +16.7% | 23 | 52.2% | 1.86 | +93.2% |
| `alpha_7564_xauusd_5m_gp_ema20_min2_sub_eff_8_wic_0_5_lo` | XAUUSD | 5m | long_only | -0.1% | -0.1% | 0.1% | -1.39 | -1.39 | -1.51 | -0.0% | 4 | 25.0% | 0.10 | +10.6% |
| `alpha_7565_xauusd_15m_gp_ema20_min2_add_ret_16_wi_0_3_ls` | XAUUSD | 15m | long_short | -30.5% | -13.7% | 32.5% | -1.09 | -1.34 | -0.67 | -8.1% | 924 | 35.5% | 0.83 | +55.2% |
| `alpha_7566_xauusd_1h_comp_rsi_regime_vwap_volum_filter_so` | XAUUSD | 1h | short_only | -44.4% | -13.6% | 48.9% | -1.56 | -3.12 | -0.05 | -1.9% | 742 | 33.6% | 0.70 | +100.4% |
| `alpha_7567_xauusd_4h_liquidity_sweep_reversal_40_0_28_16_ls` | XAUUSD | 4h | long_short | -31.3% | -7.2% | 45.5% | -0.47 | -0.64 | -0.24 | -8.4% | 257 | 51.8% | 0.80 | +102.6% |
| `alpha_7568_xauusd_1h_hurst_variance_regime_3_72_0_12_1_6_lo` | XAUUSD | 1h | long_only | -32.1% | -9.2% | 48.6% | -0.94 | 0.66 | -3.08 | -40.3% | 1,770 | 50.8% | 0.85 | +100.4% |
| `alpha_7569_xauusd_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt` | XAUUSD | 1h | long_only | -0.9% | -0.2% | 10.4% | -0.07 | 0.94 | -1.33 | -6.3% | 136 | 60.3% | 0.97 | +100.4% |
| `alpha_7570_xauusd_4h_comp_rsi_regime_vwap_volum_filter_so` | XAUUSD | 4h | short_only | -11.7% | -2.5% | 21.2% | -0.25 | -0.15 | -0.40 | -8.2% | 234 | 43.2% | 0.90 | +102.6% |
| `alpha_7571_xauusd_1d_gp_ema20_min2_max2_ret_32_w_0_3_ls` | XAUUSD | 1d | long_short | +40.1% | +5.8% | 21.2% | 0.47 | -0.06 | 1.07 | +45.7% | 30 | 46.7% | 1.73 | +93.2% |
| `alpha_7572_xauusd_4h_hurst_variance_regime_6_72_0_2_2_0_lo` | XAUUSD | 4h | long_only | -16.3% | -3.5% | 22.0% | -0.46 | -0.14 | -0.95 | -13.3% | 309 | 36.2% | 0.81 | +102.6% |
| `alpha_7573_xauusd_1d_kalman_efficiency_trend_28_3_0_55_3_30_so` | XAUUSD | 1d | short_only | -11.9% | -2.1% | 22.1% | -0.26 | -1.23 | 0.23 | +3.9% | 7 | 28.6% | 0.49 | +93.2% |
| `alpha_7574_xauusd_4h_asymmetric_semivariance_60_0_22_contrarian` | XAUUSD | 4h | short_only | -42.1% | -10.4% | 58.6% | -0.70 | -1.05 | -0.23 | -8.8% | 85 | 48.2% | 0.59 | +102.6% |
| `alpha_7575_xauusd_30m_comp_asymmetric_vwap_volum_filter_ls` | XAUUSD | 30m | long_short | -44.5% | -17.8% | 48.9% | -1.56 | -2.65 | 0.29 | +2.9% | 1,484 | 35.5% | 0.81 | +82.3% |
| `alpha_7576_xauusd_1h_liquidity_sweep_reversal_40_0_38_6_lo` | XAUUSD | 1h | long_only | -25.9% | -7.2% | 30.3% | -0.95 | -0.76 | -1.31 | -17.1% | 446 | 48.0% | 0.74 | +100.4% |
| `alpha_7577_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt` | XAUUSD | 1d | long_short | +20.9% | +3.2% | 9.5% | 0.40 | 0.42 | 0.48 | +11.3% | 23 | 47.8% | 1.82 | +93.2% |
| `alpha_7578_xauusd_15m_gp_ema20_min2_gt05_volr_6_2_0_35_so` | XAUUSD | 15m | short_only | -34.9% | -16.0% | 37.8% | -1.04 | -1.43 | -0.30 | -4.9% | 610 | 28.2% | 0.79 | +55.2% |
| `alpha_7579_xauusd_1h_kalman_efficiency_trend_40_5_0_4_3_30_so` | XAUUSD | 1h | short_only | -6.4% | -1.6% | 17.3% | -0.12 | -0.64 | 0.33 | +4.8% | 121 | 36.4% | 0.91 | +100.4% |
| `alpha_7580_xauusd_1d_hurst_variance_regime_8_96_0_12_1_6_ls` | XAUUSD | 1d | long_short | -24.6% | -4.6% | 30.2% | -0.29 | -0.46 | -0.09 | -5.6% | 98 | 50.0% | 0.80 | +93.2% |
| `alpha_7581_xauusd_5m_gp_ema20_min2_tanh_wick_4_w_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +10.6% |
| `alpha_7582_xauusd_4h_vwap_volume_dislocation_48_2_3_1_7_thrust_b` | XAUUSD | 4h | long_short | +5.4% | +1.1% | 11.8% | 0.20 | -0.35 | 1.00 | +12.9% | 120 | 51.7% | 1.12 | +102.6% |
| `alpha_7583_xauusd_4h_liquidity_sweep_reversal_40_0_38_6_ls` | XAUUSD | 4h | long_short | -21.2% | -4.7% | 27.3% | -0.50 | -0.62 | -0.25 | -4.2% | 311 | 46.3% | 0.82 | +102.6% |
| `alpha_7584_xauusd_1d_comp_heiken_ma_vwap_volum_filter_so` | XAUUSD | 1d | short_only | +5.9% | +1.0% | 12.6% | 0.18 | -0.32 | 0.78 | +13.1% | 32 | 43.8% | 1.22 | +93.2% |
| `alpha_7585_xauusd_30m_gp_ema20_min2_ema8_wick_1_v_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +82.3% |
| `alpha_7586_xauusd_1h_hurst_variance_regime_3_72_0_16_1_8_lo` | XAUUSD | 1h | long_only | -29.7% | -8.4% | 41.8% | -1.10 | 0.06 | -2.68 | -30.1% | 1,290 | 50.1% | 0.82 | +100.4% |
| `alpha_7587_xauusd_4h_kalman_efficiency_trend_12_8_0_55_3_30_lo` | XAUUSD | 4h | long_only | +26.2% | +4.8% | 24.3% | 0.42 | 0.41 | 0.46 | +10.6% | 117 | 39.3% | 1.33 | +102.6% |
| `alpha_7588_xauusd_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti` | XAUUSD | 1h | long_short | -1.6% | -0.4% | 4.8% | -0.17 | 0.32 | -0.85 | -3.0% | 82 | 58.5% | 0.89 | +100.4% |
| `alpha_7589_xauusd_4h_asymmetric_semivariance_60_0_32_contrarian` | XAUUSD | 4h | short_only | -18.4% | -4.0% | 44.4% | -0.24 | -0.54 | 0.14 | +1.4% | 69 | 55.1% | 0.82 | +102.6% |
| `alpha_7590_ethusdt_4h_gp_ema20_min2_gt05_wick_12_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.4% |
| `alpha_7591_ethusdt_15m_kalman_efficiency_trend_40_8_0_55_3_30_so` | ETHUSDT | 15m | short_only | +1.0% | +0.4% | 39.0% | 0.19 | 0.06 | 0.62 | +10.7% | 353 | 30.6% | 1.05 | -52.7% |
| `alpha_7592_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus` | ETHUSDT | 30m | long_only | +6.3% | +2.1% | 27.9% | 0.20 | 0.55 | -0.73 | -14.4% | 520 | 44.0% | 1.04 | -30.0% |
| `alpha_7593_ethusdt_1d_gp_ema20_min2_gt05_volr_8_3_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +145.3% |
| `alpha_7594_ethusdt_5m_kalman_efficiency_trend_18_3_0_55_3_30_so` | ETHUSDT | 5m | short_only | -47.9% | -35.7% | 55.0% | -1.33 | -1.70 | -0.25 | -4.1% | 796 | 31.8% | 0.84 | -35.8% |
| `alpha_7595_ethusdt_15m_asymmetric_semivariance_36_0_22_momentum` | ETHUSDT | 15m | long_only | -61.6% | -32.2% | 75.5% | -0.57 | -0.28 | -1.36 | -39.8% | 1,084 | 35.0% | 0.90 | -52.7% |
| `alpha_7596_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 1h | long_short | -25.3% | -7.1% | 37.5% | -0.47 | -0.28 | -0.83 | -15.7% | 168 | 54.8% | 0.82 | +28.4% |
| `alpha_7597_ethusdt_5m_comp_asymmetric_ibs_revers_dip_in_so` | ETHUSDT | 5m | short_only | -99.8% | -98.5% | 99.8% | -15.21 | -14.40 | -18.46 | -82.8% | 6,918 | 35.9% | 0.45 | -35.8% |
| `alpha_7598_ethusdt_30m_gp_ema20_min2_max2_ret_32_w_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -30.0% |
| `alpha_7599_ethusdt_1h_hurst_variance_regime_8_36_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -98.3% | -64.2% | 98.8% | -1.76 | -1.83 | -1.61 | -69.0% | 2,879 | 45.4% | 0.80 | +28.4% |
| `alpha_7600_ethusdt_15m_liquidity_sweep_reversal_40_0_38_6_so` | ETHUSDT | 15m | short_only | -89.3% | -59.7% | 89.8% | -3.40 | -3.63 | -2.87 | -32.3% | 1,293 | 46.1% | 0.60 | -52.7% |
| `alpha_7601_ethusdt_30m_kalman_efficiency_trend_18_8_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -15.0% | -5.3% | 61.8% | 0.07 | 0.26 | -0.44 | -18.2% | 444 | 31.8% | 1.03 | -30.0% |
| `alpha_7602_ethusdt_15m_comp_rsi_regime_liquidity_dip_in_so` | ETHUSDT | 15m | short_only | -54.6% | -27.4% | 56.5% | -2.06 | -1.49 | -4.35 | -29.0% | 577 | 38.3% | 0.66 | -52.7% |
| `alpha_7603_ethusdt_1h_gp_ema20_min2_mul_fundz_9_v_0_3_ls` | ETHUSDT | 1h | long_short | +3.0% | +0.8% | 31.2% | 0.14 | 0.31 | -0.33 | -9.0% | 152 | 41.5% | 1.07 | +28.4% |
| `alpha_7604_ethusdt_30m_hurst_variance_regime_6_48_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -97.7% | -71.5% | 98.1% | -2.91 | -3.08 | -2.50 | -60.6% | 2,538 | 41.0% | 0.70 | -30.0% |
| `alpha_7605_ethusdt_5m_gp_ema20_min2_fundz_42_neg_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -35.8% |
| `alpha_7606_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_absorp` | ETHUSDT | 15m | long_short | -11.6% | -4.9% | 16.5% | -0.49 | -0.20 | -1.14 | -8.2% | 179 | 52.0% | 0.84 | -52.7% |
| `alpha_7607_ethusdt_15m_asymmetric_semivariance_24_0_42_momentum` | ETHUSDT | 15m | short_only | -50.8% | -25.0% | 68.6% | -0.50 | 0.30 | -3.10 | -53.8% | 1,165 | 35.9% | 0.93 | -52.7% |
| `alpha_7608_ethusdt_5m_kalman_efficiency_trend_18_5_0_25_3_30_so` | ETHUSDT | 5m | short_only | -74.5% | -60.4% | 79.0% | -2.23 | -2.38 | -1.81 | -24.2% | 1,508 | 25.9% | 0.80 | -35.8% |
| `alpha_7609_ethusdt_4h_gp_ema20_min2_gt05_volr_6_2_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.4% |
| `alpha_7610_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus` | ETHUSDT | 30m | long_short | -38.2% | -14.8% | 54.4% | -0.15 | 0.04 | -0.63 | -26.6% | 1,506 | 41.0% | 0.98 | -30.0% |
| `alpha_7611_ethusdt_5m_comp_rsi_regime_vwap_volum_filter_so` | ETHUSDT | 5m | short_only | -98.0% | -92.9% | 98.1% | -8.63 | -8.26 | -9.66 | -69.8% | 3,467 | 30.9% | 0.61 | -35.8% |
| `alpha_7612_ethusdt_1h_hurst_variance_regime_8_36_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -96.8% | -57.7% | 97.6% | -1.58 | -1.64 | -1.47 | -64.3% | 2,600 | 44.7% | 0.81 | +28.4% |
| `alpha_7613_ethusdt_15m_liquidity_sweep_reversal_40_0_38_10_so` | ETHUSDT | 15m | short_only | -89.9% | -60.7% | 90.4% | -2.97 | -3.14 | -2.60 | -34.8% | 1,102 | 46.1% | 0.62 | -52.7% |
| `alpha_7614_ethusdt_1d_gp_ema20_min2_neg_vsurge_20_0_3_ls` | ETHUSDT | 1d | long_short | -100.0% | -44.4% | 100.0% | 0.60 | 0.70 | 0.36 | -4.3% | 33 | 48.5% | 0.75 | +145.3% |
| `alpha_7615_ethusdt_30m_kalman_efficiency_trend_18_8_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -1.5% | -0.5% | 66.1% | 0.18 | 0.50 | -0.70 | -23.8% | 390 | 32.8% | 1.06 | -30.0% |
| `alpha_7616_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 1h | long_only | -43.9% | -13.5% | 58.5% | -0.42 | -0.63 | 0.06 | -2.2% | 340 | 55.6% | 0.86 | +28.4% |
| `alpha_7617_ethusdt_15m_hurst_variance_regime_3_36_0_12_1_6_ls` | ETHUSDT | 15m | long_short | -100.0% | -99.1% | 100.0% | -9.18 | -8.74 | -10.81 | -96.4% | 11,020 | 38.8% | 0.62 | -52.7% |
| `alpha_7618_ethusdt_15m_comp_rsi_regime_ibs_revers_dip_in_so` | ETHUSDT | 15m | short_only | -98.2% | -80.3% | 98.2% | -5.76 | -5.33 | -7.22 | -70.2% | 4,478 | 45.3% | 0.67 | -52.7% |
| `alpha_7619_ethusdt_30m_hurst_variance_regime_6_48_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -93.4% | -59.6% | 94.7% | -2.19 | -2.21 | -2.15 | -55.1% | 2,188 | 40.0% | 0.75 | -30.0% |
| `alpha_7620_ethusdt_1h_gp_ema20_min2_add_ret_32_vo_0_35_so` | ETHUSDT | 1h | short_only | -63.5% | -22.3% | 72.6% | -0.34 | -0.70 | 0.46 | +13.8% | 311 | 39.2% | 0.88 | +28.4% |
| `alpha_7621_ethusdt_15m_asymmetric_semivariance_36_0_32_momentum` | ETHUSDT | 15m | long_short | -57.3% | -29.3% | 71.1% | -0.34 | -0.03 | -1.28 | -40.6% | 1,799 | 34.7% | 0.96 | -52.7% |
| `alpha_7622_ethusdt_5m_kalman_efficiency_trend_18_5_0_4_3_30_so` | ETHUSDT | 5m | short_only | -65.9% | -51.8% | 68.6% | -1.85 | -1.77 | -2.17 | -24.9% | 1,221 | 28.7% | 0.82 | -35.8% |
| `alpha_7623_ethusdt_4h_gp_ema20_min2_ret_8_zs24_wi_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.4% |
| `alpha_7624_ethusdt_5m_comp_hurst_vari_vwap_volum_filter_ls` | ETHUSDT | 5m | long_short | -87.0% | -75.0% | 88.0% | -7.48 | -6.67 | -9.67 | -51.6% | 2,085 | 25.1% | 0.55 | -35.8% |
| `alpha_7625_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 30m | long_only | -21.8% | -7.8% | 32.7% | -0.48 | -0.72 | 0.14 | +0.9% | 344 | 42.7% | 0.88 | -30.0% |
| `alpha_7626_ethusdt_15m_liquidity_sweep_reversal_40_0_38_16_so` | ETHUSDT | 15m | short_only | -87.3% | -56.8% | 88.5% | -2.26 | -2.55 | -1.40 | -24.2% | 941 | 49.3% | 0.67 | -52.7% |
| `alpha_7627_ethusdt_1d_gp_ema20_min2_ema20_volr_6_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +145.3% |
| `alpha_7628_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | ETHUSDT | 1h | long_only | -45.6% | -14.1% | 53.9% | -0.93 | -1.45 | 0.30 | +4.2% | 227 | 49.8% | 0.70 | +28.4% |
| `alpha_7629_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_ls` | ETHUSDT | 15m | long_short | -38.5% | -17.9% | 65.6% | -0.15 | -0.39 | 0.52 | +10.5% | 789 | 31.4% | 0.97 | -52.7% |
| `alpha_7630_ethusdt_1h_hurst_variance_regime_3_36_0_2_2_0_so` | ETHUSDT | 1h | short_only | -90.4% | -44.4% | 91.2% | -2.12 | -2.18 | -2.04 | -53.9% | 1,481 | 37.5% | 0.69 | +28.4% |
| `alpha_7631_ethusdt_30m_kalman_efficiency_trend_28_3_0_25_3_30_lo` | ETHUSDT | 30m | long_only | -32.1% | -12.1% | 56.2% | -0.19 | 0.05 | -0.80 | -25.0% | 350 | 28.9% | 0.95 | -30.0% |
| `alpha_7632_ethusdt_5m_gp_ema20_min2_eff_8_zs24_re_0_5_lo` | ETHUSDT | 5m | long_only | -1.9% | -1.3% | 2.8% | -1.51 | -1.77 | -1.51 | -0.9% | 5 | 0.0% | 0.00 | -35.8% |
| `alpha_7633_ethusdt_15m_asymmetric_semivariance_36_0_42_momentum` | ETHUSDT | 15m | long_short | -50.0% | -24.5% | 68.8% | -0.27 | -0.16 | -0.59 | -23.3% | 1,456 | 35.0% | 0.96 | -52.7% |
| `alpha_7634_ethusdt_5m_comp_kalman_eff_liquidity_dip_in_so` | ETHUSDT | 5m | short_only | -31.7% | -22.8% | 32.2% | -1.89 | -1.35 | -4.24 | -15.3% | 446 | 43.0% | 0.76 | -35.8% |
| `alpha_7635_ethusdt_30m_hurst_variance_regime_3_96_0_12_1_6_ls` | ETHUSDT | 30m | long_short | -99.9% | -88.6% | 99.9% | -4.92 | -5.09 | -4.50 | -78.6% | 5,249 | 38.2% | 0.68 | -30.0% |
| `alpha_7636_ethusdt_15m_liquidity_sweep_reversal_60_0_28_6_so` | ETHUSDT | 15m | short_only | -85.3% | -54.1% | 85.6% | -2.92 | -2.78 | -3.55 | -40.7% | 1,108 | 48.4% | 0.62 | -52.7% |
| `alpha_7637_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_absor` | ETHUSDT | 15m | long_only | -36.9% | -17.1% | 38.3% | -1.28 | -0.64 | -3.03 | -24.7% | 412 | 52.7% | 0.74 | -52.7% |
| `alpha_7638_ethusdt_4h_gp_ema20_min2_eff_16_sub_re_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.4% |
| `alpha_7639_ethusdt_15m_comp_hurst_vari_vwap_volum_filter_so` | ETHUSDT | 15m | short_only | -45.8% | -22.0% | 46.8% | -1.42 | -0.86 | -3.91 | -26.6% | 660 | 33.6% | 0.77 | -52.7% |
| `alpha_7640_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 1h | long_short | -79.3% | -32.6% | 82.6% | -1.12 | -1.39 | -0.48 | -20.8% | 1,008 | 53.0% | 0.81 | +28.4% |
| `alpha_7641_ethusdt_5m_kalman_efficiency_trend_18_5_0_55_3_30_so` | ETHUSDT | 5m | short_only | -61.4% | -47.5% | 63.3% | -1.74 | -1.70 | -1.94 | -22.0% | 1,027 | 28.4% | 0.81 | -35.8% |
| `alpha_7642_ethusdt_30m_gp_ema20_min2_gt10_ret_16_s_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -30.0% |
| `alpha_7643_ethusdt_1h_hurst_variance_regime_8_36_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -93.2% | -48.9% | 95.2% | -1.29 | -1.43 | -1.00 | -50.6% | 2,304 | 44.8% | 0.83 | +28.4% |
| `alpha_7644_ethusdt_1d_gp_ema20_min2_ret_32_sub_fu_0_35_so` | ETHUSDT | 1d | short_only | +120.3% | +14.1% | 67.6% | 0.51 | 0.47 | 0.64 | +36.4% | 18 | 50.0% | 2.14 | +145.3% |
| `alpha_7645_ethusdt_30m_kalman_efficiency_trend_28_3_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -18.7% | -6.6% | 41.9% | -0.05 | 0.20 | -0.71 | -21.0% | 255 | 32.2% | 0.99 | -30.0% |
| `alpha_7646_ethusdt_15m_hurst_variance_regime_3_36_0_16_1_8_ls` | ETHUSDT | 15m | long_short | -100.0% | -97.9% | 100.0% | -8.44 | -8.02 | -9.89 | -93.7% | 8,764 | 37.2% | 0.61 | -52.7% |
| `alpha_7647_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus` | ETHUSDT | 30m | long_short | -41.7% | -16.4% | 62.0% | -0.48 | -1.03 | 0.98 | +22.0% | 1,106 | 42.1% | 0.93 | -30.0% |
| `alpha_7648_ethusdt_15m_asymmetric_semivariance_36_0_22_momentum` | ETHUSDT | 15m | short_only | -52.9% | -26.3% | 62.0% | -0.41 | -0.24 | -0.97 | -27.5% | 1,059 | 35.2% | 0.94 | -52.7% |
| `alpha_7649_ethusdt_5m_comp_rsi_regime_liquidity_dip_in_lo` | ETHUSDT | 5m | long_only | -68.8% | -54.6% | 70.5% | -5.29 | -5.75 | -4.43 | -27.7% | 990 | 29.6% | 0.51 | -35.8% |
| `alpha_7650_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_so` | ETHUSDT | 15m | short_only | -80.7% | -48.8% | 82.4% | -2.12 | -1.91 | -3.09 | -38.3% | 933 | 48.9% | 0.69 | -52.7% |
| `alpha_7651_ethusdt_1h_gp_ema20_min2_ltm05_wick_12_0_3_ls` | ETHUSDT | 1h | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +28.4% |
| `alpha_7652_ethusdt_30m_hurst_variance_regime_6_48_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -92.2% | -57.1% | 93.9% | -2.31 | -2.33 | -2.27 | -55.2% | 1,902 | 39.4% | 0.73 | -30.0% |
| `alpha_7653_ethusdt_15m_kalman_efficiency_trend_28_3_0_55_3_30_ls` | ETHUSDT | 15m | long_short | -10.7% | -4.5% | 44.1% | 0.11 | 0.18 | -0.09 | -7.4% | 590 | 34.4% | 1.02 | -52.7% |
| `alpha_7654_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | ETHUSDT | 1h | long_only | -50.8% | -16.3% | 59.9% | -0.80 | -1.34 | 0.52 | +10.0% | 204 | 50.0% | 0.71 | +28.4% |
| `alpha_7655_ethusdt_4h_gp_ema20_min2_ema8_ret_32_s_0_45_so` | ETHUSDT | 4h | short_only | -50.8% | -13.2% | 83.3% | -0.21 | -0.51 | 0.53 | +20.9% | 73 | 41.1% | 0.82 | -61.4% |
| `alpha_7656_ethusdt_5m_kalman_efficiency_trend_18_8_0_25_3_30_so` | ETHUSDT | 5m | short_only | -79.4% | -65.7% | 84.2% | -2.42 | -2.72 | -1.57 | -22.9% | 1,534 | 25.4% | 0.78 | -35.8% |
| `alpha_7657_ethusdt_15m_comp_heiken_ma_vwap_volum_filter_so` | ETHUSDT | 15m | short_only | -74.6% | -42.7% | 77.1% | -1.66 | -1.60 | -1.84 | -32.5% | 1,885 | 36.6% | 0.85 | -52.7% |
| `alpha_7658_ethusdt_1d_gp_ema20_min2_gt05_ret_8_re_0_3_ls` | ETHUSDT | 1d | long_short | -16.8% | -3.0% | 64.0% | 0.16 | -0.20 | 1.14 | +98.8% | 46 | 43.5% | 1.13 | +145.3% |
| `alpha_7659_ethusdt_1h_hurst_variance_regime_8_48_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -98.7% | -66.5% | 98.9% | -1.93 | -1.77 | -2.34 | -77.5% | 2,774 | 44.6% | 0.78 | +28.4% |
| `alpha_7660_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 30m | long_only | -1.0% | -0.3% | 20.6% | 0.07 | 0.15 | -0.15 | -3.2% | 327 | 42.2% | 1.02 | -30.0% |
| `alpha_7661_ethusdt_15m_asymmetric_semivariance_36_0_32_momentum` | ETHUSDT | 15m | long_only | -41.0% | -19.3% | 63.0% | -0.32 | -0.04 | -0.99 | -29.6% | 872 | 35.1% | 0.94 | -52.7% |
| `alpha_7662_ethusdt_5m_comp_kalman_eff_ibs_revers_dip_in_so` | ETHUSDT | 5m | short_only | -99.7% | -98.1% | 99.7% | -14.41 | -15.33 | -12.71 | -82.3% | 6,466 | 36.7% | 0.48 | -35.8% |
| `alpha_7663_ethusdt_30m_kalman_efficiency_trend_28_3_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -18.5% | -6.6% | 38.6% | -0.09 | 0.28 | -0.99 | -25.0% | 200 | 32.5% | 0.98 | -30.0% |
| `alpha_7664_ethusdt_15m_liquidity_sweep_reversal_24_0_38_6_ls` | ETHUSDT | 15m | long_short | -99.4% | -87.7% | 99.5% | -5.21 | -5.50 | -4.46 | -69.6% | 3,337 | 45.2% | 0.63 | -52.7% |
| `alpha_7665_ethusdt_5m_gp_ema20_mul_max2_ret_8_vol_0_45_so` | ETHUSDT | 5m | short_only | -20.1% | -14.1% | 20.8% | -1.09 | -0.81 | -2.20 | -8.8% | 69 | 49.3% | 0.56 | -35.8% |
| `alpha_7666_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_absorp` | ETHUSDT | 15m | long_short | -2.2% | -0.9% | 15.9% | -0.04 | 0.18 | -0.65 | -4.3% | 179 | 63.7% | 0.99 | -52.7% |
| `alpha_7667_ethusdt_30m_hurst_variance_regime_6_72_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -96.6% | -67.6% | 97.3% | -2.72 | -2.87 | -2.37 | -56.7% | 2,458 | 40.0% | 0.72 | -30.0% |
| `alpha_7668_ethusdt_4h_gp_ema20_min2_sub_ret_8_vol_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.4% |
| `alpha_7669_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 1h | long_short | -72.1% | -27.3% | 79.8% | -0.67 | -0.89 | -0.16 | -14.3% | 874 | 55.4% | 0.88 | +28.4% |
| `alpha_7670_nasdaq_4h_gp_ema20_min2_tanh_wick_12_0_45_so` | NASDAQ | 4h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_7671_nasdaq_1d_gp_ema20_min2_gt05_vsurge_2_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.9% |
| `alpha_7672_nasdaq_15m_asymmetric_semivariance_24_0_22_momentum_s` | NASDAQ | 15m | short_only | -37.7% | -48.9% | 39.1% | -3.45 | -5.99 | -0.23 | -1.9% | 442 | 27.4% | 0.61 | +15.7% |
| `alpha_7673_nasdaq_30m_vwap_volume_dislocation_72_1_6_1_25_thrust` | NASDAQ | 30m | long_short | -37.3% | -48.3% | 37.8% | -4.98 | -5.56 | -4.08 | -13.0% | 365 | 31.8% | 0.54 | +15.5% |
| `alpha_7674_nasdaq_4h_hurst_variance_regime_6_96_0_2_2_0_so` | NASDAQ | 4h | short_only | -13.9% | -19.0% | 14.3% | -2.31 | -2.80 | -1.76 | -4.5% | 53 | 28.3% | 0.45 | +15.7% |
| `alpha_7675_nasdaq_5m_kalman_efficiency_trend_12_5_0_55_3_30_so` | NASDAQ | 5m | short_only | -60.4% | -73.1% | 60.6% | -8.87 | -12.74 | -4.88 | -19.5% | 761 | 19.1% | 0.40 | +15.6% |
| `alpha_7676_nasdaq_15m_liquidity_sweep_reversal_60_0_38_10_so` | NASDAQ | 15m | short_only | -22.4% | -30.2% | 23.2% | -3.10 | -4.35 | -0.60 | -1.7% | 271 | 32.5% | 0.56 | +15.7% |
| `alpha_7677_nasdaq_1h_gp_ema20_min2_gt05_volr_6_2_0_3_ls` | NASDAQ | 1h | long_short | -2.3% | -3.2% | 4.3% | -1.03 | -1.51 | -0.70 | -0.7% | 6 | 33.3% | 0.24 | +15.5% |
| `alpha_7678_nasdaq_5m_comp_kalman_eff_ibs_revers_dip_in_lo` | NASDAQ | 5m | long_only | -98.9% | -99.8% | 98.9% | -42.72 | -49.31 | -33.14 | -69.5% | 4,519 | 8.9% | 0.07 | +15.6% |
| `alpha_7679_nasdaq_1h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 1h | long_short | -2.4% | -3.4% | 6.2% | -0.51 | -1.24 | 1.16 | +1.6% | 33 | 42.4% | 0.82 | +15.5% |
| `alpha_7680_nasdaq_30m_kalman_efficiency_trend_18_3_0_55_3_30_lo` | NASDAQ | 30m | long_only | -6.0% | -8.3% | 15.0% | -0.74 | -0.10 | -2.18 | -5.2% | 86 | 30.2% | 0.83 | +15.5% |
| `alpha_7681_nasdaq_1h_hurst_variance_regime_8_72_0_2_2_0_ls` | NASDAQ | 1h | long_short | -35.3% | -46.0% | 35.4% | -3.86 | -2.36 | -6.66 | -23.5% | 387 | 33.6% | 0.59 | +15.5% |
| `alpha_7682_nasdaq_15m_comp_hurst_vari_vwap_volum_filter_so` | NASDAQ | 15m | short_only | -21.7% | -29.2% | 21.8% | -5.97 | -5.53 | -7.84 | -6.9% | 194 | 19.6% | 0.31 | +15.7% |
| `alpha_7683_nasdaq_30m_gp_ema20_min2_ret_32_sub_fu_0_5_lo` | NASDAQ | 30m | long_only | +0.6% | +0.8% | 2.3% | 0.73 | 2.01 | -3.63 | -0.6% | 7 | 57.1% | 1.74 | +15.5% |
| `alpha_7684_nasdaq_4h_kalman_efficiency_trend_40_8_0_25_3_30_lo` | NASDAQ | 4h | long_only | +4.0% | +5.7% | 12.4% | 0.51 | 1.28 | -1.30 | -3.5% | 12 | 33.3% | 1.34 | +15.7% |
| `alpha_7685_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 4h | short_only | -9.5% | -13.2% | 10.1% | -2.44 | -2.72 | -1.78 | -2.2% | 17 | 23.5% | 0.17 | +15.7% |
| `alpha_7686_nasdaq_30m_hurst_variance_regime_3_96_0_16_1_8_ls` | NASDAQ | 30m | long_short | -60.9% | -73.5% | 61.0% | -8.62 | -9.04 | -8.52 | -30.3% | 900 | 26.0% | 0.40 | +15.5% |
| `alpha_7687_nasdaq_5m_gp_ema20_min2_neg_wick_4_re_0_5_lo` | NASDAQ | 5m | long_only | +0.1% | +0.1% | 0.1% | 1.19 | 1.43 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +15.6% |
| `alpha_7688_nasdaq_15m_asymmetric_semivariance_24_0_22_momentum_l` | NASDAQ | 15m | long_short | -69.3% | -81.2% | 72.1% | -6.84 | -9.54 | -3.26 | -20.2% | 1,073 | 23.5% | 0.55 | +15.7% |
| `alpha_7689_nasdaq_15m_liquidity_sweep_reversal_60_0_38_16_so` | NASDAQ | 15m | short_only | -25.9% | -34.6% | 26.6% | -3.76 | -4.93 | -1.16 | -2.9% | 233 | 36.9% | 0.52 | +15.7% |
| `alpha_7690_nasdaq_1h_kalman_efficiency_trend_40_5_0_25_3_30_lo` | NASDAQ | 1h | long_only | +8.3% | +12.0% | 11.1% | 0.87 | 1.05 | 0.60 | +1.8% | 37 | 43.2% | 1.37 | +15.5% |
| `alpha_7691_nasdaq_1d_gp_ema20_min2_max2_wick_12_0_3_ls` | NASDAQ | 1d | long_short | -3.9% | -5.5% | 9.7% | -0.23 | -1.35 | 0.46 | +2.0% | 2 | 50.0% | 0.35 | +15.9% |
| `alpha_7692_nasdaq_5m_comp_asymmetric_liquidity_dip_in_so` | NASDAQ | 5m | short_only | -29.9% | -39.5% | 31.2% | -8.14 | -10.49 | -4.46 | -6.8% | 308 | 26.0% | 0.30 | +15.6% |
| `alpha_7693_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_absorp` | NASDAQ | 15m | long_short | -36.8% | -47.7% | 36.9% | -7.33 | -8.31 | -6.08 | -13.5% | 610 | 33.1% | 0.48 | +15.7% |
| `alpha_7694_nasdaq_4h_hurst_variance_regime_8_36_0_12_1_6_so` | NASDAQ | 4h | short_only | -16.1% | -22.1% | 18.7% | -2.44 | -3.04 | -0.88 | -1.8% | 61 | 37.7% | 0.47 | +15.7% |
| `alpha_7695_nasdaq_15m_kalman_efficiency_trend_40_3_0_55_3_30_so` | NASDAQ | 15m | short_only | -1.8% | -2.5% | 8.0% | -0.14 | -0.40 | 0.16 | +0.3% | 62 | 40.3% | 0.95 | +15.7% |
| `alpha_7696_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 30m | long_only | -20.8% | -28.1% | 22.9% | -3.97 | -4.69 | -2.77 | -5.7% | 179 | 33.0% | 0.48 | +15.5% |
| `alpha_7697_nasdaq_1h_hurst_variance_regime_8_96_0_12_1_6_ls` | NASDAQ | 1h | long_short | -27.3% | -36.3% | 29.0% | -2.45 | -2.25 | -2.86 | -12.3% | 448 | 38.2% | 0.74 | +15.5% |
| `alpha_7698_nasdaq_4h_gp_ema20_min2_gt05_wick_4_s_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_7699_nasdaq_15m_comp_heiken_ma_vwap_volum_filter_so` | NASDAQ | 15m | short_only | -47.3% | -59.6% | 47.4% | -7.10 | -8.67 | -4.94 | -15.8% | 494 | 25.5% | 0.44 | +15.7% |
| `alpha_7700_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 1h | long_short | -17.6% | -24.0% | 20.6% | -2.09 | -2.01 | -2.27 | -7.3% | 148 | 46.0% | 0.62 | +15.5% |
| `alpha_7701_nasdaq_5m_kalman_efficiency_trend_12_8_0_25_3_30_so` | NASDAQ | 5m | short_only | -69.9% | -81.8% | 69.9% | -10.50 | -13.18 | -6.58 | -24.6% | 1,001 | 19.1% | 0.40 | +15.6% |
| `alpha_7702_nasdaq_15m_asymmetric_semivariance_24_0_22_momentum_l` | NASDAQ | 15m | long_only | -25.6% | -34.2% | 35.7% | -2.22 | -1.95 | -2.74 | -13.1% | 469 | 30.5% | 0.75 | +15.7% |
| `alpha_7703_nasdaq_30m_hurst_variance_regime_6_48_0_12_1_6_lo` | NASDAQ | 30m | long_only | -42.2% | -54.0% | 44.1% | -5.58 | -3.95 | -8.60 | -27.6% | 549 | 35.0% | 0.50 | +15.5% |
| `alpha_7704_nasdaq_1d_gp_ema20_min2_gt05_fundz_21_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.9% |
| `alpha_7705_nasdaq_15m_liquidity_sweep_reversal_16_0_28_16_lo` | NASDAQ | 15m | long_only | -32.2% | -42.4% | 37.1% | -3.02 | -3.23 | -3.02 | -15.1% | 427 | 41.5% | 0.66 | +15.7% |
| `alpha_7706_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 4h | short_only | -9.5% | -13.2% | 10.5% | -2.39 | -2.73 | -1.63 | -2.1% | 14 | 14.3% | 0.13 | +15.7% |
| `alpha_7707_nasdaq_5m_comp_rsi_regime_liquidity_dip_in_ls` | NASDAQ | 5m | long_short | -57.9% | -70.6% | 58.7% | -13.53 | -16.33 | -9.63 | -20.8% | 937 | 21.2% | 0.31 | +15.6% |
| `alpha_7708_nasdaq_30m_kalman_efficiency_trend_18_5_0_25_3_30_lo` | NASDAQ | 30m | long_only | +0.4% | +0.6% | 15.1% | 0.11 | 1.05 | -1.65 | -5.7% | 125 | 33.6% | 1.02 | +15.5% |
| `alpha_7709_nasdaq_1h_gp_ema20_min2_gt05_eff_8_ma_0_35_so` | NASDAQ | 1h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_7710_nasdaq_15m_hurst_variance_regime_3_36_0_12_1_6_ls` | NASDAQ | 15m | long_short | -95.5% | -98.8% | 95.5% | -21.55 | -25.05 | -16.51 | -58.5% | 3,209 | 22.2% | 0.30 | +15.7% |
| `alpha_7711_nasdaq_4h_kalman_efficiency_trend_40_8_0_4_3_30_lo` | NASDAQ | 4h | long_only | +1.6% | +2.3% | 13.3% | 0.25 | 1.26 | -2.03 | -5.1% | 10 | 30.0% | 1.19 | +15.7% |
| `alpha_7712_nasdaq_5m_gp_ema20_min2_max2_ret_8_vo_0_5_lo` | NASDAQ | 5m | long_only | -24.7% | -33.1% | 28.6% | -4.74 | -4.68 | -4.96 | -7.5% | 277 | 27.4% | 0.47 | +15.6% |
| `alpha_7713_nasdaq_30m_vwap_volume_dislocation_72_1_6_1_25_thrust` | NASDAQ | 30m | long_short | -29.7% | -39.3% | 32.6% | -3.11 | -4.16 | -1.17 | -4.6% | 300 | 33.3% | 0.66 | +15.5% |
| `alpha_7714_nasdaq_15m_asymmetric_semivariance_24_0_32_momentum_s` | NASDAQ | 15m | short_only | -47.3% | -59.6% | 47.9% | -5.05 | -7.66 | -1.76 | -8.9% | 404 | 25.2% | 0.47 | +15.7% |
| `alpha_7715_nasdaq_1h_kalman_efficiency_trend_40_5_0_4_3_30_lo` | NASDAQ | 1h | long_only | +4.6% | +6.6% | 10.5% | 0.57 | 0.58 | 0.57 | +1.4% | 31 | 41.9% | 1.27 | +15.5% |
| `alpha_7716_nasdaq_4h_hurst_variance_regime_8_36_0_16_1_8_so` | NASDAQ | 4h | short_only | -16.0% | -21.9% | 17.2% | -2.59 | -2.78 | -2.12 | -3.7% | 55 | 34.5% | 0.40 | +15.7% |
| `alpha_7717_nasdaq_15m_liquidity_sweep_reversal_24_0_38_16_ls` | NASDAQ | 15m | long_short | -56.7% | -69.4% | 56.9% | -6.33 | -7.85 | -4.63 | -22.1% | 643 | 39.5% | 0.50 | +15.7% |
| `alpha_7718_nasdaq_30m_gp_ema20_min2_add_ret_32_wi_0_5_lo` | NASDAQ | 30m | long_only | +0.2% | +0.3% | 0.4% | 0.48 | 0.57 | 0.00 | +0.0% | 2 | 50.0% | 2.09 | +15.5% |
| `alpha_7719_nasdaq_5m_comp_asymmetric_ibs_revers_dip_in_so` | NASDAQ | 5m | short_only | -97.4% | -99.4% | 97.4% | -38.68 | -39.94 | -36.27 | -64.3% | 3,642 | 13.0% | 0.11 | +15.6% |
| `alpha_7720_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 1h | long_short | -12.0% | -16.5% | 18.4% | -1.18 | -1.45 | -0.79 | -3.3% | 129 | 45.7% | 0.78 | +15.5% |
| `alpha_7721_nasdaq_1h_hurst_variance_regime_8_96_0_16_1_8_ls` | NASDAQ | 1h | long_short | -25.3% | -33.9% | 25.3% | -2.40 | -1.55 | -3.99 | -15.6% | 396 | 37.6% | 0.73 | +15.5% |
| `alpha_7722_nasdaq_15m_gp_ema20_min2_max2_volr_6_2_0_35_so` | NASDAQ | 15m | short_only | -23.0% | -30.9% | 24.0% | -2.86 | -4.46 | -0.85 | -3.3% | 151 | 29.1% | 0.55 | +15.7% |
| `alpha_7723_nasdaq_5m_kalman_efficiency_trend_12_8_0_4_3_30_so` | NASDAQ | 5m | short_only | -67.0% | -79.2% | 67.0% | -10.23 | -13.55 | -6.22 | -23.7% | 897 | 19.4% | 0.40 | +15.6% |
| `alpha_7724_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 4h | short_only | -4.5% | -6.3% | 5.0% | -1.87 | -2.52 | 2.54 | +0.5% | 7 | 14.3% | 0.11 | +15.7% |
| `alpha_7725_nasdaq_15m_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 15m | long_only | -84.4% | -92.8% | 84.4% | -25.86 | -29.77 | -20.46 | -42.3% | 1,981 | 20.6% | 0.20 | +15.7% |
| `alpha_7726_nasdaq_1d_gp_ema20_min2_sub_eff_16_wi_0_3_ls` | NASDAQ | 1d | long_short | +4.7% | +6.8% | 7.4% | 0.68 | 0.00 | 1.24 | +4.7% | 1 | 100.0% | 999.00 | +15.9% |
| `alpha_7727_nasdaq_30m_hurst_variance_regime_6_48_0_16_1_8_lo` | NASDAQ | 30m | long_only | -35.8% | -46.7% | 39.0% | -5.42 | -4.88 | -6.56 | -18.5% | 482 | 34.6% | 0.52 | +15.5% |
| `alpha_7728_nasdaq_4h_kalman_efficiency_trend_40_8_0_55_3_30_lo` | NASDAQ | 4h | long_only | +3.3% | +4.7% | 13.1% | 0.46 | 1.72 | -2.56 | -5.8% | 9 | 33.3% | 1.36 | +15.7% |
| `alpha_7729_nasdaq_15m_asymmetric_semivariance_24_0_32_momentum_l` | NASDAQ | 15m | long_short | -70.6% | -82.3% | 72.7% | -7.42 | -9.19 | -4.58 | -24.2% | 910 | 23.4% | 0.49 | +15.7% |
| `alpha_7730_nasdaq_15m_liquidity_sweep_reversal_40_0_28_6_ls` | NASDAQ | 15m | long_short | -54.6% | -67.3% | 54.8% | -7.84 | -9.03 | -5.93 | -19.4% | 790 | 31.6% | 0.45 | +15.7% |
| `alpha_7731_nasdaq_5m_comp_rsi_regime_vwap_volum_filter_so` | NASDAQ | 5m | short_only | -78.2% | -88.4% | 78.2% | -17.69 | -20.16 | -14.21 | -36.6% | 1,495 | 22.1% | 0.32 | +15.6% |
| `alpha_7732_nasdaq_30m_kalman_efficiency_trend_18_5_0_4_3_30_lo` | NASDAQ | 30m | long_only | -4.5% | -6.3% | 16.3% | -0.43 | 0.38 | -1.93 | -6.3% | 109 | 31.2% | 0.90 | +15.5% |
| `alpha_7733_nasdaq_1h_gp_ema20_min2_eff_8_sub_ret_0_3_ls` | NASDAQ | 1h | long_short | +12.7% | +18.5% | 7.8% | 1.13 | 0.73 | 1.83 | +7.7% | 85 | 40.0% | 1.39 | +15.5% |
| `alpha_7734_nasdaq_4h_hurst_variance_regime_8_36_0_2_2_0_so` | NASDAQ | 4h | short_only | -11.0% | -15.3% | 12.6% | -1.90 | -1.91 | -1.89 | -3.1% | 51 | 37.2% | 0.52 | +15.7% |
| `alpha_7735_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 30m | long_short | -12.0% | -16.5% | 17.1% | -1.90 | -4.10 | 2.59 | +5.5% | 206 | 37.9% | 0.74 | +15.5% |
| `alpha_7736_nasdaq_1h_kalman_efficiency_trend_40_5_0_55_3_30_lo` | NASDAQ | 1h | long_only | +9.9% | +14.3% | 7.7% | 1.26 | 1.70 | 0.46 | +1.1% | 26 | 46.1% | 1.87 | +15.5% |
| `alpha_7737_nasdaq_5m_gp_ema20_min2_mul_fundz_42_0_5_lo` | NASDAQ | 5m | long_only | -0.1% | -0.1% | 0.1% | -1.19 | 0.00 | -2.18 | -0.1% | 1 | 0.0% | 0.00 | +15.6% |
| `alpha_7738_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_absorp` | NASDAQ | 15m | long_short | -35.0% | -45.7% | 35.6% | -5.51 | -6.19 | -4.76 | -13.6% | 581 | 40.6% | 0.53 | +15.7% |
| `alpha_7739_nasdaq_1h_hurst_variance_regime_3_48_0_12_1_6_so` | NASDAQ | 1h | short_only | -43.3% | -55.2% | 44.8% | -6.79 | -8.32 | -4.72 | -14.1% | 425 | 29.6% | 0.42 | +15.5% |
| `alpha_7740_nasdaq_4h_gp_ema20_min2_add_fundz_9_r_0_5_lo` | NASDAQ | 4h | long_only | +0.1% | +0.2% | 0.5% | 0.26 | 0.31 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +15.7% |
| `alpha_7741_nasdaq_15m_comp_heiken_ma_impulse_ef_agree_so` | NASDAQ | 15m | short_only | -38.9% | -50.3% | 39.3% | -5.21 | -7.33 | -2.42 | -8.8% | 418 | 27.0% | 0.49 | +15.7% |
| `alpha_7742_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 4h | short_only | -4.6% | -6.5% | 5.6% | -1.52 | -2.18 | 2.30 | +0.8% | 7 | 14.3% | 0.18 | +15.7% |
| `alpha_7743_nasdaq_1d_gp_ema20_min2_ret_8_sub_ret_0_3_ls` | NASDAQ | 1d | long_short | +5.5% | +7.9% | 9.8% | 0.55 | 0.12 | 1.07 | +5.1% | 3 | 66.7% | 2.41 | +15.9% |
| `alpha_7744_nasdaq_15m_asymmetric_semivariance_24_0_32_momentum_l` | NASDAQ | 15m | long_only | -31.1% | -41.0% | 38.2% | -3.11 | -2.87 | -3.60 | -14.4% | 438 | 28.8% | 0.66 | +15.7% |
| `alpha_7745_nasdaq_30m_hurst_variance_regime_3_96_0_2_2_0_ls` | NASDAQ | 30m | long_short | -49.8% | -62.3% | 50.6% | -7.37 | -7.87 | -7.17 | -23.5% | 658 | 23.9% | 0.38 | +15.5% |
| `alpha_7746_nasdaq_5m_kalman_efficiency_trend_12_8_0_55_3_30_so` | NASDAQ | 5m | short_only | -61.6% | -74.2% | 61.7% | -9.34 | -12.09 | -5.89 | -21.4% | 801 | 19.1% | 0.42 | +15.6% |
| `alpha_7747_nasdaq_15m_liquidity_sweep_reversal_16_0_38_6_lo` | NASDAQ | 15m | long_only | -42.4% | -54.2% | 42.5% | -6.59 | -7.37 | -6.25 | -19.7% | 514 | 31.7% | 0.42 | +15.7% |
| `alpha_7748_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 1h | long_short | -12.4% | -17.2% | 14.1% | -2.27 | -1.39 | -4.41 | -7.2% | 76 | 43.4% | 0.52 | +15.5% |
| `alpha_7749_nasdaq_5m_comp_rsi_regime_impulse_ef_agree_so` | NASDAQ | 5m | short_only | -80.4% | -90.1% | 80.6% | -16.31 | -17.78 | -14.18 | -40.2% | 1,569 | 20.1% | 0.31 | +15.6% |
| `alpha_7750_xauusd_1d_kalman_efficiency_trend_28_5_0_25_3_30_so` | XAUUSD | 1d | short_only | -24.1% | -4.5% | 38.6% | -0.48 | -1.38 | 0.48 | +10.0% | 17 | 11.8% | 0.41 | +94.0% |
| `alpha_7751_xauusd_4h_gp_ema20_min2_gt05_eff_8_wi_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +103.5% |
| `alpha_7752_xauusd_4h_vwap_volume_dislocation_72_1_6_1_25_thrust` | XAUUSD | 4h | long_short | +7.6% | +1.5% | 15.7% | 0.19 | -0.30 | 0.88 | +18.8% | 339 | 47.2% | 1.08 | +103.5% |
| `alpha_7753_xauusd_30m_comp_asymmetric_donchian_b_filter_lo` | XAUUSD | 30m | long_only | -3.3% | -1.1% | 25.0% | 0.00 | 0.24 | -0.52 | -8.1% | 493 | 37.3% | 1.00 | +83.1% |
| `alpha_7754_xauusd_1h_kalman_efficiency_trend_12_5_0_4_3_30_lo` | XAUUSD | 1h | long_only | +14.9% | +3.5% | 26.9% | 0.32 | 0.12 | 0.72 | +12.8% | 306 | 37.2% | 1.14 | +101.3% |
| `alpha_7755_xauusd_1d_hurst_variance_regime_8_96_0_16_1_8_ls` | XAUUSD | 1d | long_short | -14.5% | -2.6% | 26.7% | -0.16 | -0.28 | -0.02 | -2.9% | 82 | 48.8% | 0.88 | +94.0% |
| `alpha_7756_xauusd_1h_liquidity_sweep_reversal_40_0_38_10_lo` | XAUUSD | 1h | long_only | -23.8% | -6.6% | 31.9% | -0.70 | -0.80 | -0.77 | -13.3% | 395 | 51.9% | 0.80 | +101.3% |
| `alpha_7757_xauusd_4h_asymmetric_semivariance_60_0_42_contrarian` | XAUUSD | 4h | short_only | -28.0% | -6.4% | 41.3% | -0.53 | -0.52 | -0.60 | -14.3% | 51 | 54.9% | 0.58 | +103.5% |
| `alpha_7758_xauusd_15m_gp_ema20_sub_ema20_volr_8_3_0_3_ls` | XAUUSD | 15m | long_short | -18.6% | -8.0% | 22.6% | -0.62 | -0.35 | -1.15 | -11.8% | 410 | 51.0% | 0.85 | +55.8% |
| `alpha_7759_xauusd_1d_comp_heiken_ma_impulse_ef_agree_so` | XAUUSD | 1d | short_only | +3.0% | +0.5% | 12.1% | 0.11 | -0.27 | 0.58 | +9.7% | 31 | 48.4% | 1.17 | +94.0% |
| `alpha_7760_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt` | XAUUSD | 1d | long_only | +22.4% | +3.4% | 5.2% | 0.89 | 1.30 | 0.32 | +2.8% | 10 | 70.0% | 5.16 | +94.0% |
| `alpha_7761_xauusd_4h_kalman_efficiency_trend_28_8_0_4_3_30_ls` | XAUUSD | 4h | long_short | +53.8% | +9.0% | 19.5% | 0.59 | 0.56 | 0.69 | +22.7% | 134 | 38.8% | 1.47 | +103.5% |
| `alpha_7762_xauusd_5m_gp_ema20_min2_diff4_ret_32_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.1% | 0.82 | 0.00 | 1.51 | +0.0% | 1 | 100.0% | 999.00 | +11.0% |
| `alpha_7763_xauusd_4h_comp_hurst_vari_vwap_volum_filter_ls` | XAUUSD | 4h | long_short | -9.6% | -2.0% | 15.8% | -0.25 | -0.16 | -0.39 | -6.4% | 179 | 37.4% | 0.85 | +103.5% |
| `alpha_7764_xauusd_1h_hurst_variance_regime_3_72_0_2_2_0_lo` | XAUUSD | 1h | long_only | -15.8% | -4.2% | 27.6% | -0.67 | 0.13 | -1.74 | -17.0% | 880 | 49.0% | 0.87 | +101.3% |
| `alpha_7765_xauusd_30m_gp_ema20_sub_max2_ret_8_vol_0_5_lo` | XAUUSD | 30m | long_only | -2.0% | -0.7% | 26.9% | -0.01 | 0.70 | -0.77 | -11.7% | 182 | 47.2% | 1.00 | +83.1% |
| `alpha_7766_xauusd_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti` | XAUUSD | 1h | long_short | +1.3% | +0.3% | 4.0% | 0.15 | -0.04 | 0.56 | +1.7% | 83 | 62.6% | 1.09 | +101.3% |
| `alpha_7767_xauusd_4h_liquidity_sweep_reversal_40_0_38_10_ls` | XAUUSD | 4h | long_short | -18.7% | -4.1% | 30.4% | -0.32 | -0.41 | -0.20 | -5.3% | 275 | 48.4% | 0.86 | +103.5% |
| `alpha_7768_xauusd_1d_kalman_efficiency_trend_28_5_0_4_3_30_so` | XAUUSD | 1d | short_only | -17.1% | -3.1% | 28.3% | -0.34 | -0.97 | 0.25 | +4.2% | 14 | 21.4% | 0.46 | +94.0% |
| `alpha_7769_xauusd_1h_comp_kalman_eff_ibs_revers_dip_in_so` | XAUUSD | 1h | short_only | -18.5% | -5.0% | 21.3% | -0.52 | -0.73 | -0.44 | -8.2% | 1,218 | 50.1% | 0.88 | +101.3% |
| `alpha_7770_xauusd_4h_hurst_variance_regime_6_96_0_12_1_6_lo` | XAUUSD | 4h | long_only | -25.1% | -5.6% | 28.0% | -0.65 | -0.34 | -1.17 | -17.7% | 440 | 41.1% | 0.79 | +103.5% |
| `alpha_7771_xauusd_1d_gp_ema20_min2_eff_8_sub_ret_0_35_so` | XAUUSD | 1d | short_only | -6.7% | -1.2% | 30.6% | -0.07 | -0.70 | 0.77 | +18.6% | 14 | 28.6% | 0.83 | +94.0% |
| `alpha_7772_xauusd_30m_comp_asymmetric_donchian_b_filter_ls` | XAUUSD | 30m | long_short | -32.7% | -12.3% | 44.1% | -0.56 | -0.97 | 0.21 | +1.9% | 952 | 34.6% | 0.89 | +83.1% |
| `alpha_7773_xauusd_1h_liquidity_sweep_reversal_24_0_38_6_so` | XAUUSD | 1h | short_only | -38.8% | -11.6% | 41.2% | -1.51 | -1.83 | -1.10 | -13.1% | 673 | 45.8% | 0.68 | +101.3% |
| `alpha_7774_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti` | XAUUSD | 1d | long_only | +1.7% | +0.3% | 2.6% | 0.16 | 0.16 | 0.16 | +0.6% | 4 | 75.0% | 1.67 | +94.0% |
| `alpha_7775_xauusd_15m_gp_ema20_min2_sub_volr_12_4_0_3_ls` | XAUUSD | 15m | long_short | -70.5% | -39.1% | 74.2% | -2.36 | -3.51 | -0.13 | -3.8% | 1,077 | 35.9% | 0.71 | +55.8% |
| `alpha_7776_xauusd_1h_kalman_efficiency_trend_40_5_0_55_3_30_so` | XAUUSD | 1h | short_only | -5.0% | -1.3% | 15.8% | -0.09 | -0.26 | 0.03 | -0.7% | 99 | 35.4% | 0.93 | +101.3% |
| `alpha_7777_xauusd_4h_vwap_volume_dislocation_72_1_6_1_25_thrust` | XAUUSD | 4h | long_short | +15.7% | +3.0% | 16.4% | 0.30 | -0.15 | 0.95 | +23.5% | 281 | 52.0% | 1.13 | +103.5% |
| `alpha_7778_xauusd_1d_hurst_variance_regime_3_36_0_2_2_0_so` | XAUUSD | 1d | short_only | -39.9% | -8.1% | 40.1% | -1.43 | -0.93 | -2.26 | -27.3% | 83 | 32.5% | 0.32 | +94.0% |
| `alpha_7779_xauusd_5m_gp_ema20_min2_gt05_ret_32_r_0_5_lo` | XAUUSD | 5m | long_only | -2.3% | -1.5% | 7.3% | -0.31 | 0.27 | -2.15 | -3.5% | 309 | 28.5% | 0.93 | +11.0% |
| `alpha_7780_xauusd_4h_liquidity_sweep_reversal_40_0_38_16_ls` | XAUUSD | 4h | long_short | -28.1% | -6.4% | 40.8% | -0.45 | -0.53 | -0.33 | -9.3% | 234 | 51.7% | 0.81 | +103.5% |
| `alpha_7781_xauusd_30m_gp_ema20_min2_neg_wick_4_su_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +83.1% |
| `alpha_7782_xauusd_1d_comp_rsi_regime_liquidity_dip_in_so` | XAUUSD | 1d | short_only | +0.8% | +0.1% | 6.4% | 0.06 | 0.36 | -0.75 | -3.3% | 10 | 70.0% | 1.12 | +94.0% |
| `alpha_7783_xauusd_4h_kalman_efficiency_trend_18_3_0_25_3_30_lo` | XAUUSD | 4h | long_only | +38.6% | +6.7% | 17.9% | 0.60 | 0.55 | 0.70 | +16.1% | 111 | 42.3% | 1.53 | +103.5% |
| `alpha_7784_xauusd_1h_hurst_variance_regime_3_96_0_12_1_6_lo` | XAUUSD | 1h | long_only | -21.1% | -5.7% | 42.7% | -0.63 | 1.29 | -3.47 | -38.6% | 1,585 | 53.7% | 0.90 | +101.3% |
| `alpha_7785_xauusd_1h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | XAUUSD | 1h | long_short | -42.1% | -12.8% | 43.5% | -1.64 | -1.60 | -1.87 | -23.0% | 905 | 50.6% | 0.73 | +101.3% |
| `alpha_7786_xauusd_30m_comp_asymmetric_vwap_volum_filter_so` | XAUUSD | 30m | short_only | -32.6% | -12.3% | 41.2% | -1.51 | -2.80 | 0.33 | +2.8% | 709 | 31.6% | 0.74 | +83.1% |
| `alpha_7787_xauusd_1h_gp_ema20_min2_tanh_ret_16_v_0_3_ls` | XAUUSD | 1h | long_short | -41.4% | -12.5% | 47.8% | -0.93 | -1.62 | -0.49 | -13.9% | 333 | 39.0% | 0.71 | +101.3% |
| `alpha_7788_xauusd_4h_hurst_variance_regime_6_96_0_16_1_8_lo` | XAUUSD | 4h | long_only | -12.5% | -2.6% | 20.1% | -0.32 | -0.01 | -0.84 | -11.7% | 349 | 40.4% | 0.87 | +103.5% |
| `alpha_7789_xauusd_1d_kalman_efficiency_trend_28_5_0_55_3_30_so` | XAUUSD | 1d | short_only | -22.7% | -4.2% | 32.6% | -0.49 | -1.32 | 0.15 | +2.1% | 11 | 18.2% | 0.33 | +94.0% |
| `alpha_7790_xauusd_1h_liquidity_sweep_reversal_24_0_38_10_so` | XAUUSD | 1h | short_only | -35.9% | -10.5% | 43.6% | -1.07 | -1.83 | -0.12 | -2.9% | 585 | 44.3% | 0.75 | +101.3% |
| `alpha_7791_xauusd_4h_comp_heiken_ma_vwap_volum_filter_ls` | XAUUSD | 4h | long_short | +18.0% | +3.4% | 22.0% | 0.32 | 0.32 | 0.37 | +7.7% | 474 | 46.6% | 1.10 | +103.5% |
| `alpha_7792_ethusdt_4h_gp_ema20_min2_ret_16_sub_re_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.4% |
| `alpha_7793_ethusdt_30m_kalman_efficiency_trend_28_5_0_25_3_30_lo` | ETHUSDT | 30m | long_only | -36.2% | -13.9% | 65.7% | -0.20 | 0.02 | -0.78 | -26.1% | 391 | 29.4% | 0.95 | -30.0% |
| `alpha_7794_ethusdt_1h_gp_ema20_min2_sub_fundz_9_v_0_35_so` | ETHUSDT | 1h | short_only | -80.5% | -33.5% | 88.0% | -0.59 | -1.32 | 0.99 | +57.0% | 373 | 48.3% | 0.82 | +28.4% |
| `alpha_7795_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus` | ETHUSDT | 30m | long_short | -24.9% | -9.1% | 47.8% | -0.11 | -0.12 | -0.07 | -6.4% | 989 | 42.7% | 0.98 | -30.0% |
| `alpha_7796_ethusdt_15m_asymmetric_semivariance_36_0_32_momentum` | ETHUSDT | 15m | short_only | -35.1% | -16.1% | 49.7% | -0.23 | 0.03 | -1.03 | -25.7% | 872 | 37.3% | 0.97 | -52.7% |
| `alpha_7797_ethusdt_5m_kalman_efficiency_trend_18_8_0_4_3_30_so` | ETHUSDT | 5m | short_only | -69.7% | -55.5% | 73.8% | -1.91 | -1.85 | -2.16 | -27.3% | 1,302 | 27.0% | 0.81 | -35.8% |
| `alpha_7798_ethusdt_1d_gp_ema20_min2_ret_32_sub_vo_0_3_ls` | ETHUSDT | 1d | long_short | +130.5% | +14.9% | 47.4% | 0.57 | 0.34 | 1.12 | +80.2% | 15 | 66.7% | 3.33 | +145.3% |
| `alpha_7799_ethusdt_5m_comp_rsi_regime_ibs_revers_dip_in_lo` | ETHUSDT | 5m | long_only | -100.0% | -99.7% | 100.0% | -28.05 | -28.83 | -26.41 | -92.6% | 9,048 | 31.0% | 0.37 | -35.8% |
| `alpha_7800_ethusdt_15m_liquidity_sweep_reversal_60_0_28_16_so` | ETHUSDT | 15m | short_only | -76.5% | -44.5% | 81.4% | -1.59 | -1.41 | -2.38 | -35.7% | 809 | 53.4% | 0.74 | -52.7% |
| `alpha_7801_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_absorpt` | ETHUSDT | 1h | long_only | -34.0% | -9.9% | 40.4% | -1.02 | -1.57 | 0.39 | +3.8% | 111 | 49.5% | 0.56 | +28.4% |
| `alpha_7802_ethusdt_1h_hurst_variance_regime_8_48_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -97.8% | -61.5% | 98.1% | -1.87 | -1.71 | -2.25 | -74.1% | 2,418 | 44.2% | 0.78 | +28.4% |
| `alpha_7803_ethusdt_15m_kalman_efficiency_trend_28_5_0_25_3_30_ls` | ETHUSDT | 15m | long_short | +34.4% | +12.8% | 50.4% | 0.49 | 0.42 | 0.71 | +18.2% | 1,141 | 30.5% | 1.08 | -52.7% |
| `alpha_7804_ethusdt_30m_gp_ema20_add_gt05_volr_8_32_0_5_lo` | ETHUSDT | 30m | long_only | +8.0% | +2.6% | 2.7% | 0.53 | 1.05 | 0.86 | +7.1% | 4 | 75.0% | 4.27 | -30.0% |
| `alpha_7805_ethusdt_15m_comp_hurst_vari_donchian_b_filter_so` | ETHUSDT | 15m | short_only | -33.4% | -15.2% | 54.9% | -0.63 | 0.04 | -3.28 | -30.9% | 1,085 | 33.4% | 0.92 | -52.7% |
| `alpha_7806_ethusdt_30m_hurst_variance_regime_6_72_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -92.1% | -57.0% | 93.6% | -2.18 | -2.23 | -2.06 | -50.0% | 2,118 | 39.6% | 0.75 | -30.0% |
| `alpha_7807_ethusdt_5m_gp_ema20_min2_sub_ret_32_vs_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -35.8% |
| `alpha_7808_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_absor` | ETHUSDT | 15m | long_short | -92.6% | -65.3% | 93.2% | -3.03 | -3.06 | -3.13 | -44.1% | 2,639 | 49.6% | 0.74 | -52.7% |
| `alpha_7809_ethusdt_15m_asymmetric_semivariance_36_0_42_momentum` | ETHUSDT | 15m | short_only | -4.3% | -1.8% | 43.6% | 0.13 | 0.21 | -0.11 | -5.2% | 708 | 35.9% | 1.03 | -52.7% |
| `alpha_7810_ethusdt_5m_kalman_efficiency_trend_18_8_0_55_3_30_so` | ETHUSDT | 5m | short_only | -63.5% | -49.5% | 68.7% | -1.66 | -1.68 | -1.64 | -21.4% | 1,128 | 27.8% | 0.82 | -35.8% |
| `alpha_7811_ethusdt_4h_gp_ema20_min2_max2_ret_8_vs_0_5_lo` | ETHUSDT | 4h | long_only | +122.0% | +17.3% | 29.7% | 0.88 | 0.88 | 0.87 | +25.6% | 43 | 51.2% | 2.34 | -61.4% |
| `alpha_7812_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 30m | long_short | -48.9% | -20.0% | 59.0% | -0.95 | -1.45 | 0.28 | +3.4% | 623 | 41.6% | 0.83 | -30.0% |
| `alpha_7813_ethusdt_1h_hurst_variance_regime_8_48_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -94.9% | -52.5% | 95.7% | -1.53 | -1.45 | -1.71 | -63.2% | 2,141 | 43.3% | 0.80 | +28.4% |
| `alpha_7814_ethusdt_15m_liquidity_sweep_reversal_60_0_38_6_so` | ETHUSDT | 15m | short_only | -83.9% | -52.4% | 84.2% | -2.95 | -2.92 | -3.36 | -34.3% | 996 | 47.0% | 0.59 | -52.7% |
| `alpha_7815_ethusdt_5m_comp_hurst_vari_vwap_volum_filter_lo` | ETHUSDT | 5m | long_only | -59.0% | -45.3% | 61.7% | -5.07 | -4.98 | -5.28 | -25.0% | 1,070 | 25.7% | 0.58 | -35.8% |
| `alpha_7816_ethusdt_1d_gp_ema20_min2_mul_volr_12_4_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +145.3% |
| `alpha_7817_ethusdt_30m_kalman_efficiency_trend_28_5_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -25.9% | -9.5% | 59.8% | -0.11 | 0.11 | -0.68 | -21.8% | 318 | 31.4% | 0.97 | -30.0% |
| `alpha_7818_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 1h | long_short | -64.9% | -23.1% | 72.4% | -1.10 | -1.89 | 0.96 | +22.5% | 505 | 51.5% | 0.74 | +28.4% |
| `alpha_7819_ethusdt_15m_hurst_variance_regime_3_36_0_12_1_6_so` | ETHUSDT | 15m | short_only | -99.7% | -90.3% | 99.7% | -6.44 | -5.99 | -8.00 | -82.4% | 5,496 | 39.0% | 0.62 | -52.7% |
| `alpha_7820_ethusdt_15m_comp_heiken_ma_donchian_b_filter_so` | ETHUSDT | 15m | short_only | -43.2% | -20.6% | 67.9% | -0.36 | -0.23 | -0.81 | -20.2% | 1,166 | 33.1% | 0.95 | -52.7% |
| `alpha_7821_ethusdt_30m_hurst_variance_regime_6_72_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -89.8% | -53.1% | 91.2% | -2.12 | -1.92 | -2.58 | -57.5% | 1,774 | 37.5% | 0.73 | -30.0% |
| `alpha_7822_ethusdt_1h_gp_ema20_min2_ret_8_sub_eff_0_3_ls` | ETHUSDT | 1h | long_short | -52.8% | -17.1% | 61.1% | -0.35 | -0.63 | 0.12 | -4.2% | 494 | 35.8% | 0.91 | +28.4% |
| `alpha_7823_ethusdt_15m_asymmetric_semivariance_60_0_22_momentum` | ETHUSDT | 15m | short_only | -28.9% | -12.9% | 58.2% | -0.10 | -0.14 | 0.04 | -3.1% | 634 | 34.9% | 0.98 | -52.7% |
| `alpha_7824_ethusdt_5m_kalman_efficiency_trend_28_3_0_25_3_30_so` | ETHUSDT | 5m | short_only | -55.7% | -42.4% | 59.7% | -1.43 | -1.40 | -1.52 | -19.4% | 956 | 29.0% | 0.84 | -35.8% |
| `alpha_7825_ethusdt_4h_gp_ema20_min2_sub_ret_4_wic_0_5_lo` | ETHUSDT | 4h | long_only | +4.0% | +0.8% | 4.7% | 0.18 | 0.22 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | -61.4% |
| `alpha_7826_ethusdt_5m_comp_heiken_ma_vwap_volum_filter_ls` | ETHUSDT | 5m | long_short | -99.9% | -99.1% | 99.9% | -10.43 | -10.22 | -10.94 | -89.5% | 6,618 | 31.0% | 0.62 | -35.8% |
| `alpha_7827_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus` | ETHUSDT | 30m | long_only | -23.0% | -8.3% | 35.6% | -0.23 | -0.15 | -0.49 | -9.7% | 802 | 39.1% | 0.96 | -30.0% |
| `alpha_7828_ethusdt_15m_liquidity_sweep_reversal_60_0_38_10_so` | ETHUSDT | 15m | short_only | -82.1% | -50.3% | 83.0% | -2.39 | -2.38 | -2.63 | -32.2% | 849 | 47.6% | 0.64 | -52.7% |
| `alpha_7829_ethusdt_15m_kalman_efficiency_trend_28_5_0_4_3_30_ls` | ETHUSDT | 15m | long_short | +53.2% | +18.9% | 45.3% | 0.59 | 0.52 | 0.80 | +21.4% | 931 | 32.3% | 1.10 | -52.7% |
| `alpha_7830_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_absorpt` | ETHUSDT | 1h | long_only | -38.2% | -11.3% | 42.4% | -0.96 | -1.39 | 0.26 | +2.6% | 107 | 44.9% | 0.58 | +28.4% |
| `alpha_7831_ethusdt_1d_gp_ema20_min2_min2_eff_16_w_0_3_ls` | ETHUSDT | 1d | long_short | +75.9% | +9.9% | 40.2% | 0.48 | 0.08 | 1.28 | +85.8% | 13 | 69.2% | 3.06 | +145.3% |
| `alpha_7832_ethusdt_1h_hurst_variance_regime_3_48_0_12_1_6_so` | ETHUSDT | 1h | short_only | -95.3% | -53.5% | 96.1% | -2.24 | -2.72 | -1.23 | -43.0% | 2,172 | 39.6% | 0.73 | +28.4% |
| `alpha_7833_ethusdt_30m_kalman_efficiency_trend_28_5_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -23.8% | -8.6% | 52.1% | -0.10 | 0.11 | -0.65 | -20.0% | 259 | 33.6% | 0.97 | -30.0% |
| `alpha_7834_ethusdt_5m_gp_ema20_min2_sub_ret_8_eff_0_5_lo` | ETHUSDT | 5m | long_only | +0.6% | +0.4% | 0.7% | 0.82 | 0.00 | 1.51 | +0.6% | 1 | 100.0% | 999.00 | -35.8% |
| `alpha_7835_ethusdt_15m_asymmetric_semivariance_60_0_22_momentum` | ETHUSDT | 15m | long_short | -62.5% | -32.8% | 71.3% | -0.40 | -0.14 | -1.20 | -39.3% | 1,325 | 33.0% | 0.94 | -52.7% |
| `alpha_7836_ethusdt_5m_comp_rsi_regime_liquidity_dip_in_so` | ETHUSDT | 5m | short_only | -64.3% | -50.2% | 64.6% | -5.25 | -4.42 | -7.12 | -35.4% | 928 | 30.8% | 0.53 | -35.8% |
| `alpha_7837_ethusdt_30m_hurst_variance_regime_3_96_0_16_1_8_ls` | ETHUSDT | 30m | long_short | -98.6% | -75.7% | 98.8% | -3.60 | -3.65 | -3.50 | -68.1% | 3,808 | 37.3% | 0.71 | -30.0% |
| `alpha_7838_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_absor` | ETHUSDT | 15m | long_only | -30.6% | -13.8% | 35.3% | -0.85 | -0.64 | -1.45 | -14.3% | 410 | 62.0% | 0.82 | -52.7% |
| `alpha_7839_ethusdt_15m_liquidity_sweep_reversal_60_0_38_16_so` | ETHUSDT | 15m | short_only | -78.4% | -46.3% | 81.7% | -1.79 | -1.82 | -1.80 | -27.1% | 737 | 52.4% | 0.70 | -52.7% |
| `alpha_7840_ethusdt_30m_gp_ema20_min2_max2_vsurge_2_0_5_lo` | ETHUSDT | 30m | long_only | +13.5% | +4.3% | 11.6% | 0.58 | 0.31 | 1.06 | +9.1% | 18 | 61.1% | 1.90 | -30.0% |
| `alpha_7841_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 1h | long_short | -76.5% | -30.4% | 81.5% | -1.19 | -1.81 | 0.19 | +1.5% | 473 | 53.1% | 0.71 | +28.4% |
| `alpha_7842_ethusdt_15m_comp_hurst_vari_liquidity_dip_in_so` | ETHUSDT | 15m | short_only | -85.8% | -54.8% | 86.7% | -2.46 | -2.76 | -1.66 | -29.0% | 1,364 | 49.0% | 0.69 | -52.7% |
| `alpha_7843_ethusdt_5m_kalman_efficiency_trend_28_3_0_4_3_30_so` | ETHUSDT | 5m | short_only | -34.4% | -24.9% | 44.4% | -0.74 | -0.96 | -0.15 | -3.4% | 706 | 32.0% | 0.90 | -35.8% |
| `alpha_7844_ethusdt_4h_gp_sub_ema20_ret_4_min2_add_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.4% |
| `alpha_7845_ethusdt_1h_hurst_variance_regime_8_72_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -99.2% | -70.5% | 99.3% | -2.20 | -2.04 | -2.57 | -81.8% | 2,655 | 42.1% | 0.75 | +28.4% |
| `alpha_7846_ethusdt_1d_gp_ema20_min2_ema20_fundz_9_0_35_so` | ETHUSDT | 1d | short_only | +122.1% | +14.2% | 14.9% | 0.92 | 0.99 | 0.83 | +11.9% | 4 | 100.0% | 999.00 | +145.3% |
| `alpha_7847_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 30m | long_short | -27.9% | -10.3% | 51.4% | -0.26 | -0.37 | -0.00 | -3.2% | 600 | 41.5% | 0.95 | -30.0% |
| `alpha_7848_ethusdt_15m_hurst_variance_regime_3_48_0_12_1_6_lo` | ETHUSDT | 15m | long_only | -99.8% | -91.3% | 99.8% | -6.76 | -6.96 | -6.28 | -78.6% | 5,134 | 37.8% | 0.60 | -52.7% |
| `alpha_7849_ethusdt_30m_kalman_efficiency_trend_28_8_0_25_3_30_lo` | ETHUSDT | 30m | long_only | -20.9% | -7.5% | 58.9% | 0.02 | 0.34 | -0.92 | -29.6% | 394 | 31.5% | 1.01 | -30.0% |
| `alpha_7850_ethusdt_15m_asymmetric_semivariance_60_0_32_momentum` | ETHUSDT | 15m | long_short | -1.4% | -0.6% | 42.8% | 0.24 | 0.62 | -0.85 | -29.3% | 980 | 35.9% | 1.04 | -52.7% |
| `alpha_7851_ethusdt_5m_comp_rsi_regime_ibs_revers_dip_in_so` | ETHUSDT | 5m | short_only | -100.0% | -99.6% | 100.0% | -18.41 | -18.85 | -17.51 | -91.0% | 8,721 | 33.9% | 0.45 | -35.8% |
| `alpha_7852_ethusdt_1h_gp_ema20_min2_mul_ret_32_wi_0_3_ls` | ETHUSDT | 1h | long_short | -70.0% | -26.0% | 74.3% | -0.50 | -0.85 | 0.24 | +0.3% | 472 | 40.9% | 0.86 | +28.4% |
| `alpha_7853_ethusdt_15m_liquidity_sweep_reversal_40_0_28_16_lo` | ETHUSDT | 15m | long_only | -76.8% | -44.7% | 80.9% | -1.41 | -1.59 | -0.90 | -22.0% | 972 | 52.5% | 0.80 | -52.7% |
| `alpha_7854_ethusdt_30m_hurst_variance_regime_3_48_0_12_1_6_so` | ETHUSDT | 30m | short_only | -98.0% | -72.7% | 98.1% | -3.86 | -4.27 | -2.79 | -52.5% | 3,228 | 39.6% | 0.68 | -30.0% |
| `alpha_7855_ethusdt_15m_kalman_efficiency_trend_28_5_0_55_3_30_ls` | ETHUSDT | 15m | long_short | +22.6% | +8.6% | 52.0% | 0.41 | 0.41 | 0.41 | +6.5% | 783 | 32.1% | 1.07 | -52.7% |
| `alpha_7856_ethusdt_4h_gp_ema20_min2_gt05_eff_16_s_0_45_so` | ETHUSDT | 4h | short_only | +18.6% | +3.5% | 15.3% | 0.33 | 0.37 | 0.27 | +4.5% | 16 | 56.2% | 2.40 | -61.4% |
| `alpha_7857_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1h | long_short | -40.3% | -12.1% | 44.4% | -0.88 | -1.26 | -0.10 | -3.1% | 212 | 50.5% | 0.70 | +28.4% |
| `alpha_7858_ethusdt_5m_kalman_efficiency_trend_28_3_0_55_3_30_so` | ETHUSDT | 5m | short_only | -35.0% | -25.3% | 39.9% | -0.90 | -0.83 | -1.14 | -11.7% | 541 | 33.8% | 0.87 | -35.8% |
| `alpha_7859_ethusdt_5m_comp_heiken_ma_vwap_volum_filter_lo` | ETHUSDT | 5m | long_only | -95.9% | -88.5% | 96.1% | -6.91 | -6.77 | -7.31 | -68.7% | 3,229 | 30.9% | 0.62 | -35.8% |
| `alpha_7860_ethusdt_1d_gp_ema20_min2_mul_ret_8_vsu_0_3_ls` | ETHUSDT | 1d | long_short | +51.5% | +7.2% | 33.0% | 0.39 | 0.24 | 0.73 | +35.0% | 13 | 61.5% | 2.19 | +145.3% |
| `alpha_7861_ethusdt_15m_asymmetric_semivariance_36_0_42_momentum` | ETHUSDT | 15m | long_only | -36.3% | -16.7% | 52.2% | -0.30 | -0.01 | -0.99 | -27.5% | 728 | 35.7% | 0.94 | -52.7% |
| `alpha_7862_ethusdt_1h_hurst_variance_regime_3_48_0_16_1_8_so` | ETHUSDT | 1h | short_only | -88.1% | -41.4% | 90.2% | -1.77 | -1.86 | -1.62 | -49.0% | 1,648 | 38.2% | 0.75 | +28.4% |
| `alpha_7863_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus` | ETHUSDT | 30m | long_only | +14.2% | +4.5% | 38.0% | 0.29 | 0.66 | -0.84 | -17.3% | 647 | 41.6% | 1.06 | -30.0% |
| `alpha_7864_ethusdt_15m_comp_hurst_vari_ibs_revers_dip_in_so` | ETHUSDT | 15m | short_only | -96.5% | -74.3% | 96.7% | -5.06 | -4.60 | -6.47 | -66.4% | 3,723 | 46.0% | 0.63 | -52.7% |
| `alpha_7865_ethusdt_30m_kalman_efficiency_trend_28_8_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -46.6% | -18.8% | 67.5% | -0.35 | -0.05 | -1.17 | -33.7% | 353 | 30.3% | 0.91 | -30.0% |
| `alpha_7866_ethusdt_15m_liquidity_sweep_reversal_24_0_38_10_ls` | ETHUSDT | 15m | long_short | -99.3% | -86.9% | 99.4% | -4.33 | -4.74 | -3.29 | -64.2% | 2,861 | 48.3% | 0.67 | -52.7% |
| `alpha_7867_ethusdt_5m_gp_ema20_min2_gt05_eff_16_m_0_5_lo` | ETHUSDT | 5m | long_only | -0.8% | -0.6% | 3.8% | -0.13 | 0.30 | -1.40 | -2.0% | 31 | 32.3% | 0.91 | -35.8% |
| `alpha_7868_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_absor` | ETHUSDT | 15m | long_short | -93.6% | -67.2% | 94.1% | -2.63 | -2.73 | -2.39 | -45.6% | 2,350 | 54.9% | 0.77 | -52.7% |
| `alpha_7869_ethusdt_30m_hurst_variance_regime_3_48_0_16_1_8_so` | ETHUSDT | 30m | short_only | -95.0% | -63.2% | 95.2% | -3.37 | -3.55 | -2.93 | -52.4% | 2,573 | 38.4% | 0.69 | -30.0% |
| `alpha_7870_ethusdt_15m_gp_ema20_min2_sub_ret_32_wi_0_3_ls` | ETHUSDT | 15m | long_short | -12.6% | -5.3% | 38.5% | -0.00 | 0.20 | -0.67 | -13.9% | 550 | 42.7% | 1.00 | -52.7% |
| `alpha_7871_ethusdt_5m_kalman_efficiency_trend_28_5_0_25_3_30_so` | ETHUSDT | 5m | short_only | -67.2% | -53.1% | 73.2% | -1.81 | -2.14 | -0.90 | -14.1% | 1,095 | 26.8% | 0.81 | -35.8% |
| `alpha_7872_nasdaq_4h_gp_ema20_min2_fundz_42_max2_0_45_so` | NASDAQ | 4h | short_only | -5.7% | -7.9% | 10.8% | -0.49 | -1.61 | 0.88 | +3.4% | 18 | 38.9% | 0.67 | +15.7% |
| `alpha_7873_nasdaq_1d_gp_ema20_min2_max2_wick_1_w_0_35_so` | NASDAQ | 1d | short_only | -2.5% | -3.5% | 9.5% | -0.12 | -1.05 | 0.54 | +2.5% | 2 | 50.0% | 0.51 | +15.9% |
| `alpha_7874_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 30m | long_short | -16.7% | -22.8% | 20.9% | -1.98 | -3.76 | 1.18 | +3.5% | 184 | 32.6% | 0.71 | +15.5% |
| `alpha_7875_nasdaq_15m_asymmetric_semivariance_24_0_42_momentum_s` | NASDAQ | 15m | short_only | -41.4% | -53.1% | 41.8% | -4.81 | -7.42 | -1.70 | -7.7% | 342 | 26.6% | 0.47 | +15.7% |
| `alpha_7876_nasdaq_4h_hurst_variance_regime_8_48_0_12_1_6_so` | NASDAQ | 4h | short_only | -14.0% | -19.2% | 18.7% | -1.83 | -3.35 | 1.62 | +3.8% | 66 | 34.9% | 0.60 | +15.7% |
| `alpha_7877_nasdaq_1h_kalman_efficiency_trend_40_8_0_25_3_30_lo` | NASDAQ | 1h | long_only | +11.5% | +16.7% | 9.0% | 1.14 | 1.82 | 0.06 | -0.1% | 38 | 42.1% | 1.57 | +15.5% |
| `alpha_7878_nasdaq_15m_liquidity_sweep_reversal_40_0_28_10_ls` | NASDAQ | 15m | long_short | -47.4% | -59.7% | 48.7% | -5.26 | -6.62 | -3.32 | -14.4% | 647 | 35.7% | 0.56 | +15.7% |
| `alpha_7879_nasdaq_5m_comp_kalman_eff_liquidity_dip_in_so` | NASDAQ | 5m | short_only | -15.6% | -21.3% | 18.8% | -4.45 | -8.03 | -0.96 | -1.6% | 164 | 28.1% | 0.41 | +15.6% |
| `alpha_7880_nasdaq_1h_gp_ema20_min2_ret_32_sub_vo_0_3_ls` | NASDAQ | 1h | long_short | -20.8% | -28.1% | 21.7% | -1.55 | -2.25 | -0.46 | -3.1% | 72 | 38.9% | 0.62 | +15.5% |
| `alpha_7881_nasdaq_30m_kalman_efficiency_trend_18_5_0_55_3_30_lo` | NASDAQ | 30m | long_only | -3.5% | -4.9% | 15.4% | -0.34 | 0.55 | -2.03 | -6.1% | 96 | 31.2% | 0.92 | +15.5% |
| `alpha_7882_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 4h | short_only | -1.6% | -2.3% | 1.6% | -1.92 | -2.30 | 0.00 | +0.0% | 3 | 0.0% | 0.00 | +15.7% |
| `alpha_7883_nasdaq_1h_hurst_variance_regime_8_96_0_2_2_0_ls` | NASDAQ | 1h | long_short | -21.9% | -29.6% | 23.1% | -2.23 | -0.98 | -4.56 | -16.2% | 344 | 35.8% | 0.72 | +15.5% |
| `alpha_7884_nasdaq_5m_gp_ema20_min2_sub_wick_1_vo_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.6% |
| `alpha_7885_nasdaq_15m_comp_rsi_regime_liquidity_dip_in_so` | NASDAQ | 15m | short_only | -10.2% | -14.2% | 12.8% | -1.68 | -4.18 | -0.12 | -0.6% | 148 | 24.3% | 0.62 | +15.7% |
| `alpha_7886_nasdaq_5m_kalman_efficiency_trend_18_3_0_25_3_30_so` | NASDAQ | 5m | short_only | -57.9% | -70.6% | 58.0% | -8.02 | -10.97 | -4.34 | -17.1% | 727 | 18.2% | 0.43 | +15.6% |
| `alpha_7887_nasdaq_30m_hurst_variance_regime_6_48_0_2_2_0_lo` | NASDAQ | 30m | long_only | -31.2% | -41.1% | 34.4% | -4.73 | -4.68 | -4.94 | -12.9% | 424 | 34.7% | 0.54 | +15.5% |
| `alpha_7888_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 1h | long_short | -14.2% | -19.5% | 16.5% | -2.15 | -2.23 | -1.98 | -4.4% | 67 | 40.3% | 0.53 | +15.5% |
| `alpha_7889_nasdaq_15m_asymmetric_semivariance_24_0_42_momentum_l` | NASDAQ | 15m | long_short | -60.2% | -72.9% | 62.9% | -6.21 | -8.09 | -3.18 | -16.0% | 762 | 24.8% | 0.53 | +15.7% |
| `alpha_7890_nasdaq_30m_gp_ema20_min2_sub_ret_32_vo_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_7891_nasdaq_15m_kalman_efficiency_trend_40_5_0_25_3_30_so` | NASDAQ | 15m | short_only | -18.0% | -24.5% | 21.6% | -1.66 | -3.31 | 0.84 | +3.3% | 130 | 27.7% | 0.68 | +15.7% |
| `alpha_7892_nasdaq_15m_liquidity_sweep_reversal_16_0_38_10_lo` | NASDAQ | 15m | long_only | -38.1% | -49.3% | 39.4% | -4.98 | -4.38 | -6.26 | -21.2% | 435 | 35.6% | 0.51 | +15.7% |
| `alpha_7893_nasdaq_1d_gp_ema20_min2_gt05_volr_8_3_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.9% |
| `alpha_7894_nasdaq_4h_hurst_variance_regime_8_48_0_16_1_8_so` | NASDAQ | 4h | short_only | -12.1% | -16.7% | 15.7% | -1.75 | -2.91 | 0.91 | +1.9% | 64 | 34.4% | 0.59 | +15.7% |
| `alpha_7895_nasdaq_5m_comp_rsi_regime_ibs_revers_dip_in_ls` | NASDAQ | 5m | long_short | -100.0% | -100.0% | 100.0% | -83.07 | -88.85 | -73.23 | -94.4% | 9,809 | 10.4% | 0.08 | +15.6% |
| `alpha_7896_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 30m | long_only | -17.4% | -23.8% | 21.1% | -2.83 | -3.16 | -2.24 | -5.1% | 172 | 34.3% | 0.61 | +15.5% |
| `alpha_7897_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 4h | short_only | -1.7% | -2.4% | 2.5% | -1.29 | -1.54 | 0.00 | +0.0% | 3 | 0.0% | 0.00 | +15.7% |
| `alpha_7898_nasdaq_15m_hurst_variance_regime_3_36_0_16_1_8_lo` | NASDAQ | 15m | long_only | -69.2% | -81.1% | 69.2% | -12.66 | -15.76 | -8.73 | -27.3% | 1,304 | 21.6% | 0.34 | +15.7% |
| `alpha_7899_nasdaq_5m_kalman_efficiency_trend_18_3_0_4_3_30_so` | NASDAQ | 5m | short_only | -51.6% | -64.2% | 51.6% | -7.34 | -10.18 | -3.69 | -13.6% | 588 | 18.2% | 0.42 | +15.6% |
| `alpha_7900_nasdaq_1h_gp_ema20_min2_mul_eff_8_ret_0_3_ls` | NASDAQ | 1h | long_short | -3.8% | -5.3% | 13.0% | -0.23 | -0.07 | -0.53 | -2.7% | 74 | 28.4% | 0.92 | +15.5% |
| `alpha_7901_nasdaq_15m_comp_rsi_regime_ibs_revers_dip_in_so` | NASDAQ | 15m | short_only | -74.5% | -85.6% | 74.7% | -17.39 | -20.39 | -12.62 | -29.8% | 1,319 | 25.6% | 0.28 | +15.7% |
| `alpha_7902_nasdaq_30m_kalman_efficiency_trend_18_8_0_25_3_30_lo` | NASDAQ | 30m | long_only | +3.3% | +4.7% | 13.4% | 0.38 | 1.52 | -1.99 | -6.7% | 121 | 33.9% | 1.09 | +15.5% |
| `alpha_7903_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_absorpti` | NASDAQ | 1h | long_short | -7.0% | -9.8% | 7.5% | -2.35 | -2.35 | -3.83 | -1.3% | 30 | 36.7% | 0.34 | +15.5% |
| `alpha_7904_nasdaq_4h_gp_ema20_min2_tanh_fundz_42_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_7905_nasdaq_15m_asymmetric_semivariance_36_0_22_momentum_l` | NASDAQ | 15m | long_short | -59.6% | -72.3% | 62.9% | -5.23 | -7.30 | -2.21 | -14.1% | 734 | 24.4% | 0.56 | +15.7% |
| `alpha_7906_nasdaq_1h_hurst_variance_regime_3_48_0_16_1_8_so` | NASDAQ | 1h | short_only | -35.5% | -46.2% | 37.3% | -5.61 | -7.33 | -3.50 | -10.4% | 341 | 28.4% | 0.44 | +15.5% |
| `alpha_7907_nasdaq_15m_liquidity_sweep_reversal_16_0_38_16_lo` | NASDAQ | 15m | long_only | -38.5% | -49.7% | 38.6% | -4.14 | -3.93 | -4.77 | -20.3% | 374 | 38.2% | 0.53 | +15.7% |
| `alpha_7908_nasdaq_5m_comp_heiken_ma_impulse_ef_agree_ls` | NASDAQ | 5m | long_short | -94.8% | -98.5% | 94.8% | -23.92 | -27.66 | -19.22 | -59.8% | 2,692 | 20.1% | 0.29 | +15.6% |
| `alpha_7909_nasdaq_1d_gp_ema20_min2_mul_volr_12_4_0_35_so` | NASDAQ | 1d | short_only | +5.5% | +7.8% | 7.6% | 0.56 | 0.00 | 1.02 | +5.5% | 1 | 100.0% | 999.00 | +15.9% |
| `alpha_7910_nasdaq_30m_hurst_variance_regime_6_72_0_12_1_6_lo` | NASDAQ | 30m | long_only | -40.1% | -51.6% | 42.4% | -5.36 | -3.97 | -8.01 | -24.6% | 531 | 35.4% | 0.52 | +15.5% |
| `alpha_7911_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_absorp` | NASDAQ | 15m | long_short | -7.8% | -10.8% | 9.5% | -2.83 | -3.99 | -1.03 | -1.1% | 160 | 32.5% | 0.59 | +15.7% |
| `alpha_7912_nasdaq_1h_kalman_efficiency_trend_40_8_0_4_3_30_lo` | NASDAQ | 1h | long_only | +7.5% | +10.7% | 11.6% | 0.82 | 1.52 | -0.45 | -1.8% | 32 | 40.6% | 1.39 | +15.5% |
| `alpha_7913_nasdaq_5m_gp_ema20_min2_mul_fundz_9_r_0_45_so` | NASDAQ | 5m | short_only | -64.4% | -76.9% | 64.8% | -8.98 | -11.29 | -6.62 | -27.1% | 822 | 23.7% | 0.41 | +15.6% |
| `alpha_7914_nasdaq_4h_hurst_variance_regime_8_48_0_2_2_0_so` | NASDAQ | 4h | short_only | -3.8% | -5.4% | 8.7% | -0.58 | -1.70 | 1.41 | +3.1% | 57 | 36.8% | 0.83 | +15.7% |
| `alpha_7915_nasdaq_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | NASDAQ | 30m | long_short | -11.0% | -15.2% | 11.3% | -2.17 | -2.52 | -1.44 | -2.5% | 118 | 33.0% | 0.62 | +15.5% |
| `alpha_7916_nasdaq_15m_asymmetric_semivariance_36_0_32_momentum_l` | NASDAQ | 15m | long_short | -51.2% | -63.8% | 55.0% | -4.64 | -5.61 | -3.07 | -16.0% | 589 | 27.0% | 0.59 | +15.7% |
| `alpha_7917_nasdaq_5m_kalman_efficiency_trend_18_3_0_55_3_30_so` | NASDAQ | 5m | short_only | -50.9% | -63.4% | 50.9% | -7.41 | -10.53 | -3.76 | -13.8% | 497 | 17.3% | 0.38 | +15.6% |
| `alpha_7918_nasdaq_30m_gp_ema20_min2_ema8_ret_16_s_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_7919_nasdaq_15m_liquidity_sweep_reversal_24_0_28_6_lo` | NASDAQ | 15m | long_only | -33.5% | -43.9% | 34.9% | -4.43 | -5.38 | -3.79 | -14.0% | 475 | 38.1% | 0.52 | +15.7% |
| `alpha_7920_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 4h | short_only | -3.6% | -5.1% | 4.0% | -0.85 | -0.47 | -1.78 | -2.2% | 16 | 43.8% | 0.63 | +15.7% |
| `alpha_7921_nasdaq_5m_comp_hurst_vari_vwap_volum_filter_ls` | NASDAQ | 5m | long_short | -66.7% | -78.9% | 66.9% | -16.46 | -15.96 | -18.00 | -33.5% | 1,122 | 17.2% | 0.24 | +15.6% |
| `alpha_7922_nasdaq_1h_hurst_variance_regime_3_48_0_2_2_0_so` | NASDAQ | 1h | short_only | -32.0% | -42.0% | 32.8% | -5.92 | -7.25 | -4.31 | -10.5% | 278 | 24.8% | 0.40 | +15.5% |
| `alpha_7923_nasdaq_30m_kalman_efficiency_trend_18_8_0_4_3_30_lo` | NASDAQ | 30m | long_only | -3.3% | -4.6% | 16.8% | -0.27 | 0.75 | -2.38 | -7.5% | 111 | 33.3% | 0.94 | +15.5% |
| `alpha_7924_nasdaq_15m_gp_ema20_min2_add_ret_32_vs_0_3_ls` | NASDAQ | 15m | long_short | -24.9% | -33.3% | 24.9% | -2.82 | -3.21 | -2.22 | -7.9% | 261 | 31.4% | 0.65 | +15.7% |
| `alpha_7925_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_absorpti` | NASDAQ | 1h | long_short | -7.3% | -10.2% | 9.1% | -1.82 | -2.57 | 0.66 | +0.6% | 29 | 37.9% | 0.47 | +15.5% |
| `alpha_7926_nasdaq_15m_comp_hurst_vari_donchian_b_filter_so` | NASDAQ | 15m | short_only | -28.1% | -37.3% | 29.0% | -6.41 | -8.04 | -2.47 | -3.5% | 285 | 21.8% | 0.36 | +15.7% |
| `alpha_7927_nasdaq_1d_gp_ema20_add_gt05_wick_4_lt_0_3_ls` | NASDAQ | 1d | long_short | -14.5% | -19.9% | 18.6% | -1.15 | -0.32 | -2.44 | -12.0% | 4 | 0.0% | 0.00 | +15.9% |
| `alpha_7928_nasdaq_1h_kalman_efficiency_trend_40_8_0_55_3_30_lo` | NASDAQ | 1h | long_only | +9.8% | +14.2% | 9.5% | 1.12 | 1.52 | 0.24 | +0.5% | 28 | 39.3% | 1.66 | +15.5% |
| `alpha_7929_nasdaq_30m_hurst_variance_regime_6_72_0_16_1_8_lo` | NASDAQ | 30m | long_only | -39.9% | -51.3% | 42.2% | -5.66 | -4.06 | -8.67 | -25.1% | 459 | 33.8% | 0.48 | +15.5% |
| `alpha_7930_nasdaq_15m_asymmetric_semivariance_36_0_22_momentum_s` | NASDAQ | 15m | short_only | -36.8% | -47.7% | 38.9% | -3.86 | -6.17 | -0.27 | -1.6% | 324 | 25.3% | 0.54 | +15.7% |
| `alpha_7931_nasdaq_4h_gp_ema20_min2_eff_16_zs24_w_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_7932_nasdaq_15m_kalman_efficiency_trend_40_5_0_4_3_30_so` | NASDAQ | 15m | short_only | -12.7% | -17.5% | 16.8% | -1.24 | -2.57 | 0.79 | +2.8% | 105 | 29.5% | 0.73 | +15.7% |
| `alpha_7933_nasdaq_4h_hurst_variance_regime_8_72_0_12_1_6_so` | NASDAQ | 4h | short_only | -16.6% | -22.6% | 17.4% | -2.48 | -3.61 | -0.92 | -2.7% | 60 | 30.0% | 0.45 | +15.7% |
| `alpha_7934_nasdaq_5m_comp_heiken_ma_vwap_volum_filter_ls` | NASDAQ | 5m | long_short | -95.5% | -98.8% | 95.5% | -28.80 | -31.17 | -25.73 | -63.4% | 2,988 | 20.7% | 0.28 | +15.6% |
| `alpha_7935_nasdaq_15m_liquidity_sweep_reversal_24_0_28_10_lo` | NASDAQ | 15m | long_only | -26.2% | -34.9% | 29.5% | -2.84 | -2.82 | -3.11 | -12.9% | 391 | 39.9% | 0.66 | +15.7% |
| `alpha_7936_nasdaq_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | NASDAQ | 30m | long_short | -18.9% | -25.7% | 19.6% | -3.39 | -3.72 | -2.67 | -5.0% | 112 | 31.2% | 0.49 | +15.5% |
| `alpha_7937_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 4h | short_only | -3.9% | -5.5% | 5.1% | -0.88 | -0.58 | -1.63 | -2.1% | 14 | 42.9% | 0.60 | +15.7% |
| `alpha_7938_nasdaq_5m_gp_ema20_min2_ema8_ret_16_s_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.6% |
| `alpha_7939_nasdaq_1h_hurst_variance_regime_3_72_0_12_1_6_so` | NASDAQ | 1h | short_only | -42.3% | -54.1% | 42.9% | -5.39 | -7.29 | -3.45 | -13.9% | 368 | 30.2% | 0.41 | +15.5% |
| `alpha_7940_nasdaq_5m_kalman_efficiency_trend_12_5_0_4_3_30_ls` | NASDAQ | 5m | long_short | -87.6% | -94.8% | 88.1% | -13.90 | -17.19 | -9.05 | -39.6% | 1,827 | 18.7% | 0.41 | +15.6% |
| `alpha_7941_nasdaq_1d_gp_ema20_min2_mul_fundz_9_r_0_3_ls` | NASDAQ | 1d | long_short | -2.3% | -3.3% | 10.5% | -0.16 | -1.89 | 1.76 | +7.7% | 4 | 50.0% | 0.77 | +15.9% |
| `alpha_7942_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_absorp` | NASDAQ | 15m | long_only | -10.6% | -14.6% | 15.1% | -1.87 | -2.27 | -1.60 | -4.1% | 286 | 46.5% | 0.74 | +15.7% |
| `alpha_7943_nasdaq_30m_kalman_efficiency_trend_18_8_0_55_3_30_lo` | NASDAQ | 30m | long_only | -1.0% | -1.4% | 14.4% | -0.04 | 0.77 | -1.72 | -5.4% | 101 | 35.6% | 0.99 | +15.5% |
| `alpha_7944_nasdaq_15m_comp_heiken_ma_donchian_b_filter_so` | NASDAQ | 15m | short_only | -34.8% | -45.4% | 36.5% | -3.46 | -6.46 | 0.09 | -0.1% | 343 | 23.3% | 0.58 | +15.7% |
| `alpha_7945_nasdaq_1h_gp_ema20_max2_ema8_wick_4_r_0_3_ls` | NASDAQ | 1h | long_short | -0.6% | -0.8% | 16.4% | 0.04 | 1.54 | -1.88 | -9.9% | 54 | 37.0% | 1.01 | +15.5% |
| `alpha_7946_nasdaq_15m_asymmetric_semivariance_36_0_32_momentum_s` | NASDAQ | 15m | short_only | -39.8% | -51.2% | 41.1% | -4.51 | -6.44 | -1.50 | -6.3% | 263 | 25.1% | 0.47 | +15.7% |
| `alpha_7947_nasdaq_30m_hurst_variance_regime_6_72_0_2_2_0_lo` | NASDAQ | 30m | long_only | -37.7% | -48.9% | 39.3% | -5.86 | -4.64 | -8.32 | -21.2% | 399 | 31.1% | 0.44 | +15.5% |
| `alpha_7948_nasdaq_15m_liquidity_sweep_reversal_40_0_28_16_ls` | NASDAQ | 15m | long_short | -46.2% | -58.4% | 47.4% | -4.70 | -5.80 | -3.07 | -14.2% | 538 | 39.8% | 0.58 | +15.7% |
| `alpha_7949_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | long_only | -6.7% | -9.3% | 7.8% | -1.30 | -1.00 | -1.92 | -3.2% | 36 | 41.7% | 0.60 | +15.5% |
| `alpha_7950_nasdaq_5m_comp_kalman_eff_ibs_revers_dip_in_so` | NASDAQ | 5m | short_only | -97.2% | -99.4% | 97.2% | -38.34 | -37.10 | -41.86 | -68.8% | 3,502 | 14.0% | 0.11 | +15.6% |
| `alpha_7951_nasdaq_4h_hurst_variance_regime_8_72_0_16_1_8_so` | NASDAQ | 4h | short_only | -15.4% | -21.1% | 16.3% | -2.53 | -3.63 | -1.25 | -3.4% | 54 | 33.3% | 0.41 | +15.7% |
| `alpha_7952_xauusd_1d_kalman_efficiency_trend_28_8_0_25_3_30_so` | XAUUSD | 1d | short_only | -23.9% | -4.5% | 38.1% | -0.45 | -1.19 | 0.46 | +9.5% | 17 | 23.5% | 0.44 | +94.0% |
| `alpha_7953_xauusd_4h_gp_ema20_min2_eff_8_mul_ret_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +103.5% |
| `alpha_7954_xauusd_4h_vwap_volume_dislocation_72_2_0_1_45_thrust` | XAUUSD | 4h | long_short | -8.6% | -1.8% | 21.9% | -0.18 | -0.90 | 0.77 | +12.8% | 185 | 46.0% | 0.90 | +103.5% |
| `alpha_7955_xauusd_1h_asymmetric_semivariance_24_0_22_momentum_lo` | XAUUSD | 1h | long_only | -12.2% | -3.2% | 30.7% | -0.10 | 0.13 | -0.42 | -14.0% | 663 | 40.0% | 0.96 | +101.3% |
| `alpha_7956_xauusd_30m_comp_asymmetric_impulse_ef_agree_lo` | XAUUSD | 30m | long_only | +2.2% | +0.7% | 30.0% | 0.13 | -0.11 | 0.47 | +4.3% | 634 | 40.1% | 1.03 | +83.1% |
| `alpha_7957_xauusd_1d_hurst_variance_regime_8_96_0_2_2_0_ls` | XAUUSD | 1d | long_short | -28.3% | -5.4% | 29.6% | -0.48 | -0.66 | -0.31 | -9.6% | 62 | 43.5% | 0.67 | +94.0% |
| `alpha_7958_xauusd_30m_kalman_efficiency_trend_12_3_0_25_3_30_so` | XAUUSD | 30m | short_only | -21.2% | -7.6% | 38.8% | -0.58 | -2.06 | 1.28 | +20.3% | 506 | 27.7% | 0.85 | +83.1% |
| `alpha_7959_xauusd_1h_liquidity_sweep_reversal_40_0_38_16_lo` | XAUUSD | 1h | long_only | -27.0% | -7.6% | 35.9% | -0.73 | -0.44 | -1.15 | -20.5% | 344 | 50.9% | 0.78 | +101.3% |
| `alpha_7960_xauusd_15m_gp_ema20_min2_mul_wick_12_w_0_3_ls` | XAUUSD | 15m | long_short | -10.5% | -4.4% | 23.6% | -0.37 | -0.94 | 0.60 | +5.2% | 490 | 38.0% | 0.92 | +55.8% |
| `alpha_7961_xauusd_4h_comp_hurst_vari_vwap_volum_filter_lo` | XAUUSD | 4h | long_only | -3.3% | -0.7% | 9.7% | -0.08 | -0.48 | 0.43 | +4.8% | 94 | 40.4% | 0.92 | +103.5% |
| `alpha_7962_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti` | XAUUSD | 1d | long_short | +4.0% | +0.7% | 4.1% | 0.24 | 0.16 | 0.51 | +2.1% | 10 | 60.0% | 1.66 | +94.0% |
| `alpha_7963_xauusd_1h_kalman_efficiency_trend_40_8_0_25_3_30_so` | XAUUSD | 1h | short_only | -3.3% | -0.8% | 14.4% | -0.02 | -0.13 | 0.09 | +0.1% | 168 | 35.7% | 0.98 | +101.3% |
| `alpha_7964_xauusd_5m_gp_ema20_min2_gt05_ret_32_s_0_5_lo` | XAUUSD | 5m | long_only | -1.9% | -1.3% | 7.6% | -0.29 | 0.26 | -1.91 | -3.0% | 276 | 28.6% | 0.93 | +11.0% |
| `alpha_7965_xauusd_1d_comp_rsi_regime_ibs_revers_dip_in_so` | XAUUSD | 1d | short_only | -9.1% | -1.6% | 18.1% | -0.22 | -0.36 | -0.08 | -1.9% | 76 | 55.3% | 0.84 | +94.0% |
| `alpha_7966_xauusd_4h_liquidity_sweep_reversal_60_0_28_6_ls` | XAUUSD | 4h | long_short | -14.1% | -3.0% | 31.4% | -0.29 | -0.28 | -0.32 | -5.3% | 281 | 47.3% | 0.88 | +103.5% |
| `alpha_7967_xauusd_4h_hurst_variance_regime_6_96_0_2_2_0_lo` | XAUUSD | 4h | long_only | -2.1% | -0.4% | 14.2% | -0.03 | 0.22 | -0.42 | -5.8% | 268 | 42.2% | 0.98 | +103.5% |
| `alpha_7968_xauusd_1h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | XAUUSD | 1h | long_short | -45.9% | -14.2% | 50.1% | -1.43 | -1.36 | -1.67 | -26.2% | 819 | 54.2% | 0.74 | +101.3% |
| `alpha_7969_xauusd_30m_gp_ema20_min2_mul_wick_1_wi_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +83.1% |
| `alpha_7970_xauusd_4h_kalman_efficiency_trend_28_8_0_55_3_30_ls` | XAUUSD | 4h | long_short | +48.0% | +8.2% | 17.3% | 0.55 | 0.51 | 0.67 | +21.2% | 119 | 37.8% | 1.47 | +103.5% |
| `alpha_7971_xauusd_1h_asymmetric_semivariance_24_0_22_momentum_so` | XAUUSD | 1h | short_only | -27.6% | -7.8% | 42.9% | -0.46 | -1.43 | 0.34 | +6.6% | 636 | 37.9% | 0.86 | +101.3% |
| `alpha_7972_xauusd_1d_gp_ema20_min2_gt05_ret_32_s_0_35_so` | XAUUSD | 1d | short_only | -6.7% | -1.1% | 12.2% | -0.18 | -0.32 | -0.15 | -3.2% | 3 | 33.3% | 0.37 | +94.0% |
| `alpha_7973_xauusd_1h_comp_heiken_ma_impulse_ef_agree_lo` | XAUUSD | 1h | long_only | -30.1% | -8.6% | 34.7% | -0.73 | -0.96 | -0.23 | -4.1% | 601 | 41.4% | 0.80 | +101.3% |
| `alpha_7974_xauusd_30m_kalman_efficiency_trend_12_3_0_4_3_30_so` | XAUUSD | 30m | short_only | -16.9% | -6.0% | 36.4% | -0.50 | -2.15 | 1.46 | +21.6% | 387 | 30.8% | 0.86 | +83.1% |
| `alpha_7975_xauusd_1h_hurst_variance_regime_3_96_0_16_1_8_lo` | XAUUSD | 1h | long_only | -14.3% | -3.8% | 34.5% | -0.48 | 1.07 | -2.56 | -27.5% | 1,128 | 53.7% | 0.91 | +101.3% |
| `alpha_7976_xauusd_4h_vwap_volume_dislocation_72_2_0_1_45_thrust` | XAUUSD | 4h | long_short | -19.2% | -4.2% | 32.2% | -0.39 | -1.12 | 0.67 | +12.2% | 163 | 45.4% | 0.80 | +103.5% |
| `alpha_7977_ethusdt_4h_gp_ema20_min2_mul_vsurge_12_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.9% |
| `alpha_7978_ethusdt_30m_kalman_efficiency_trend_28_8_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -38.8% | -15.0% | 57.9% | -0.26 | -0.10 | -0.70 | -22.4% | 302 | 32.5% | 0.93 | -31.0% |
| `alpha_7979_ethusdt_1d_gp_ema20_min2_gt05_volr_6_2_0_35_so` | ETHUSDT | 1d | short_only | +26.6% | +4.0% | 33.4% | 0.28 | 0.09 | 0.70 | +29.4% | 7 | 57.1% | 2.12 | +141.8% |
| `alpha_7980_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus` | ETHUSDT | 30m | long_short | -60.7% | -26.7% | 67.6% | -0.66 | -0.53 | -1.02 | -29.3% | 1,525 | 38.7% | 0.91 | -31.0% |
| `alpha_7981_ethusdt_15m_asymmetric_semivariance_60_0_32_momentum` | ETHUSDT | 15m | short_only | -1.2% | -0.5% | 55.6% | 0.18 | 0.06 | 0.63 | +10.4% | 480 | 37.9% | 1.04 | -53.4% |
| `alpha_7982_ethusdt_5m_kalman_efficiency_trend_28_5_0_4_3_30_so` | ETHUSDT | 5m | short_only | -53.3% | -40.2% | 57.5% | -1.33 | -1.32 | -1.40 | -17.8% | 854 | 28.9% | 0.85 | -36.7% |
| `alpha_7983_ethusdt_1h_gp_ema20_min2_gt05_ret_32_s_0_3_ls` | ETHUSDT | 1h | long_short | +125.3% | +22.5% | 44.0% | 0.75 | 0.98 | 0.33 | +6.7% | 312 | 42.0% | 1.28 | +26.6% |
| `alpha_7984_ethusdt_15m_comp_heiken_ma_liquidity_dip_in_so` | ETHUSDT | 15m | short_only | -53.0% | -26.4% | 53.6% | -1.96 | -1.40 | -4.50 | -27.6% | 539 | 30.2% | 0.64 | -53.4% |
| `alpha_7985_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1h | long_short | -51.0% | -16.4% | 62.1% | -0.91 | -1.42 | -0.02 | -3.4% | 208 | 52.4% | 0.69 | +26.6% |
| `alpha_7986_ethusdt_5m_liquidity_sweep_reversal_16_0_28_6_lo` | ETHUSDT | 5m | long_only | -99.1% | -95.9% | 99.1% | -10.52 | -10.48 | -10.64 | -75.3% | 3,997 | 41.6% | 0.51 | -36.7% |
| `alpha_7987_ethusdt_30m_hurst_variance_regime_6_96_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -95.0% | -63.1% | 96.0% | -2.45 | -2.64 | -2.02 | -52.1% | 2,336 | 39.0% | 0.73 | -31.0% |
| `alpha_7988_ethusdt_15m_kalman_efficiency_trend_28_8_0_25_3_30_ls` | ETHUSDT | 15m | long_short | +12.7% | +5.0% | 51.0% | 0.37 | 0.24 | 0.78 | +21.8% | 1,225 | 30.0% | 1.05 | -53.4% |
| `alpha_7989_ethusdt_5m_comp_heiken_ma_donchian_b_filter_lo` | ETHUSDT | 5m | long_only | -87.6% | -75.6% | 90.4% | -3.50 | -3.91 | -2.57 | -37.6% | 2,175 | 26.5% | 0.73 | -36.7% |
| `alpha_7990_ethusdt_1h_hurst_variance_regime_3_48_0_2_2_0_so` | ETHUSDT | 1h | short_only | -73.8% | -28.5% | 79.1% | -1.26 | -1.61 | -0.65 | -23.8% | 1,278 | 37.5% | 0.79 | +26.6% |
| `alpha_7991_ethusdt_30m_gp_ema20_min2_gt05_ret_32_m_0_5_lo` | ETHUSDT | 30m | long_only | +6.5% | +2.1% | 24.9% | 0.20 | 0.63 | -1.04 | -17.0% | 161 | 44.7% | 1.09 | -31.0% |
| `alpha_7992_ethusdt_15m_liquidity_sweep_reversal_24_0_38_16_ls` | ETHUSDT | 15m | long_short | -99.3% | -86.4% | 99.3% | -3.71 | -4.11 | -2.67 | -61.3% | 2,484 | 51.5% | 0.70 | -53.4% |
| `alpha_7993_ethusdt_15m_vwap_volume_dislocation_32_2_0_1_45_absor` | ETHUSDT | 15m | long_short | -53.7% | -26.8% | 55.5% | -1.57 | -1.83 | -0.84 | -10.2% | 919 | 50.2% | 0.78 | -53.4% |
| `alpha_7994_ethusdt_5m_gp_ema20_min2_ret_16_sub_fu_0_5_lo` | ETHUSDT | 5m | long_only | -5.5% | -3.8% | 7.3% | -1.08 | -0.75 | -2.61 | -2.5% | 17 | 17.6% | 0.35 | -36.7% |
| `alpha_7995_ethusdt_15m_asymmetric_semivariance_60_0_42_momentum` | ETHUSDT | 15m | short_only | -20.7% | -9.0% | 51.2% | -0.13 | -0.32 | 0.58 | +8.0% | 376 | 37.8% | 0.97 | -53.4% |
| `alpha_7996_ethusdt_4h_gp_ema20_min2_ema20_volr_8_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.9% |
| `alpha_7997_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus` | ETHUSDT | 30m | long_short | -39.9% | -15.5% | 52.4% | -0.20 | 0.07 | -0.94 | -31.6% | 1,252 | 40.2% | 0.97 | -31.0% |
| `alpha_7998_ethusdt_1h_hurst_variance_regime_3_72_0_12_1_6_so` | ETHUSDT | 1h | short_only | -96.3% | -56.0% | 96.9% | -2.48 | -2.89 | -1.60 | -50.3% | 1,889 | 39.1% | 0.68 | +26.6% |
| `alpha_7999_ethusdt_5m_kalman_efficiency_trend_28_5_0_55_3_30_so` | ETHUSDT | 5m | short_only | -49.0% | -36.6% | 55.4% | -1.20 | -1.35 | -0.82 | -12.0% | 715 | 31.1% | 0.84 | -36.7% |
| `alpha_8000_ethusdt_1d_gp_ema20_min2_gt05_volr_12_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +141.8% |
| `alpha_8001_ethusdt_5m_comp_hurst_vari_impulse_ef_agree_so` | ETHUSDT | 5m | short_only | -79.7% | -65.9% | 80.1% | -8.31 | -7.87 | -9.59 | -38.6% | 1,509 | 24.3% | 0.49 | -36.7% |
| `alpha_8002_ethusdt_15m_hurst_variance_regime_3_48_0_16_1_8_lo` | ETHUSDT | 15m | long_only | -99.2% | -85.7% | 99.2% | -6.30 | -6.63 | -5.49 | -69.6% | 4,009 | 36.1% | 0.58 | -53.4% |
| `alpha_8003_ethusdt_30m_kalman_efficiency_trend_40_3_0_25_3_30_lo` | ETHUSDT | 30m | long_only | -22.1% | -8.0% | 46.3% | -0.08 | 0.12 | -0.57 | -18.8% | 269 | 31.2% | 0.98 | -31.0% |
| `alpha_8004_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 1h | long_short | -86.5% | -39.4% | 89.4% | -1.42 | -1.59 | -0.98 | -32.1% | 886 | 51.4% | 0.73 | +26.6% |
| `alpha_8005_ethusdt_5m_liquidity_sweep_reversal_16_0_28_6_so` | ETHUSDT | 5m | short_only | -97.9% | -92.6% | 97.9% | -9.06 | -8.79 | -10.09 | -65.4% | 4,012 | 40.2% | 0.55 | -36.7% |
| `alpha_8006_ethusdt_15m_comp_heiken_ma_ibs_revers_dip_in_so` | ETHUSDT | 15m | short_only | -99.2% | -86.1% | 99.2% | -6.45 | -5.55 | -9.27 | -82.4% | 5,343 | 44.8% | 0.66 | -53.4% |
| `alpha_8007_ethusdt_15m_liquidity_sweep_reversal_40_0_38_6_lo` | ETHUSDT | 15m | long_only | -79.8% | -47.8% | 82.3% | -2.45 | -2.77 | -1.67 | -27.0% | 1,176 | 47.5% | 0.70 | -53.4% |
| `alpha_8008_ethusdt_30m_hurst_variance_regime_3_96_0_2_2_0_ls` | ETHUSDT | 30m | long_short | -93.8% | -60.3% | 95.2% | -2.69 | -2.72 | -2.61 | -53.1% | 2,665 | 34.9% | 0.73 | -31.0% |
| `alpha_8009_ethusdt_1h_gp_ema20_min2_add_ret_4_wic_0_3_ls` | ETHUSDT | 1h | long_short | -47.8% | -15.0% | 53.5% | -0.46 | -0.39 | -0.58 | -23.3% | 279 | 41.6% | 0.85 | +26.6% |
| `alpha_8010_ethusdt_15m_asymmetric_semivariance_60_0_22_momentum` | ETHUSDT | 15m | long_only | -15.5% | -6.6% | 66.3% | 0.08 | 0.42 | -0.90 | -27.5% | 640 | 36.4% | 1.01 | -53.4% |
| `alpha_8011_ethusdt_15m_kalman_efficiency_trend_28_8_0_4_3_30_ls` | ETHUSDT | 15m | long_short | +86.6% | +28.8% | 47.8% | 0.72 | 0.77 | 0.59 | +13.7% | 1,021 | 32.4% | 1.12 | -53.4% |
| `alpha_8012_ethusdt_4h_gp_sub_ema20_ret_8_min2_add_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.9% |
| `alpha_8013_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_thrus` | ETHUSDT | 30m | short_only | -37.1% | -14.2% | 53.8% | -0.25 | -0.17 | -0.49 | -16.8% | 1,238 | 35.7% | 0.96 | -31.0% |
| `alpha_8014_ethusdt_5m_comp_heiken_ma_impulse_ef_agree_so` | ETHUSDT | 5m | short_only | -95.2% | -87.1% | 95.4% | -6.23 | -6.44 | -5.74 | -53.6% | 2,723 | 30.3% | 0.63 | -36.7% |
| `alpha_8015_ethusdt_1d_gp_ema20_add_max2_ret_8_vol_0_3_ls` | ETHUSDT | 1d | long_short | +170.5% | +18.1% | 49.8% | 0.59 | 0.49 | 0.88 | +64.8% | 26 | 61.5% | 2.32 | +141.8% |
| `alpha_8016_ethusdt_30m_kalman_efficiency_trend_40_3_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -13.5% | -4.7% | 41.1% | -0.01 | 0.24 | -0.70 | -18.5% | 198 | 35.9% | 1.00 | -31.0% |
| `alpha_8017_ethusdt_1h_hurst_variance_regime_3_72_0_16_1_8_so` | ETHUSDT | 1h | short_only | -90.6% | -44.6% | 92.5% | -2.03 | -2.46 | -1.17 | -38.2% | 1,382 | 37.3% | 0.68 | +26.6% |
| `alpha_8018_ethusdt_5m_liquidity_sweep_reversal_16_0_28_10_so` | ETHUSDT | 5m | short_only | -96.2% | -89.0% | 96.3% | -5.86 | -5.65 | -6.85 | -58.0% | 3,429 | 44.3% | 0.64 | -36.7% |
| `alpha_8019_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 1h | long_short | -82.4% | -35.2% | 87.9% | -0.99 | -1.26 | -0.30 | -18.2% | 721 | 54.1% | 0.79 | +26.6% |
| `alpha_8020_ethusdt_15m_asymmetric_semivariance_60_0_32_momentum` | ETHUSDT | 15m | long_only | -0.3% | -0.1% | 46.1% | 0.20 | 0.53 | -0.75 | -21.1% | 488 | 36.7% | 1.04 | -53.4% |
| `alpha_8021_ethusdt_5m_kalman_efficiency_trend_28_8_0_25_3_30_so` | ETHUSDT | 5m | short_only | -69.7% | -55.4% | 72.8% | -1.87 | -1.91 | -1.78 | -25.8% | 1,148 | 27.3% | 0.81 | -36.7% |
| `alpha_8022_ethusdt_15m_gp_ema20_min2_max2_fundz_9_0_3_ls` | ETHUSDT | 15m | long_short | -55.7% | -28.1% | 63.7% | -0.50 | -0.30 | -1.10 | -31.0% | 1,262 | 37.7% | 0.93 | -53.4% |
| `alpha_8023_ethusdt_30m_hurst_variance_regime_6_96_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -88.1% | -50.7% | 91.3% | -1.89 | -2.09 | -1.43 | -39.8% | 1,991 | 37.7% | 0.78 | -31.0% |
| `alpha_8024_ethusdt_15m_vwap_volume_dislocation_32_2_0_1_45_absor` | ETHUSDT | 15m | long_short | -58.3% | -29.9% | 59.9% | -1.41 | -1.87 | -0.06 | -2.2% | 892 | 55.8% | 0.81 | -53.4% |
| `alpha_8025_ethusdt_15m_liquidity_sweep_reversal_40_0_38_10_lo` | ETHUSDT | 15m | long_only | -75.3% | -43.3% | 79.3% | -1.76 | -2.14 | -0.80 | -17.6% | 1,024 | 50.1% | 0.77 | -53.4% |
| `alpha_8026_ethusdt_5m_comp_hurst_vari_vwap_volum_filter_so` | ETHUSDT | 5m | short_only | -68.4% | -54.1% | 69.7% | -5.75 | -4.75 | -9.20 | -35.1% | 1,017 | 24.6% | 0.53 | -36.7% |
| `alpha_8027_ethusdt_30m_gp_ema20_min2_max2_volr_6_2_0_5_lo` | ETHUSDT | 30m | long_only | +17.2% | +5.4% | 11.1% | 0.80 | 0.80 | 0.83 | +6.1% | 10 | 60.0% | 3.47 | -31.0% |
| `alpha_8028_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | ETHUSDT | 1h | long_short | -81.0% | -34.0% | 84.6% | -1.70 | -2.22 | -0.32 | -10.0% | 481 | 48.0% | 0.61 | +26.6% |
| `alpha_8029_ethusdt_4h_gp_ema20_min2_ema20_ret_32_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.9% |
| `alpha_8030_ethusdt_15m_hurst_variance_regime_3_36_0_16_1_8_so` | ETHUSDT | 15m | short_only | -98.6% | -82.4% | 98.8% | -5.49 | -5.00 | -7.14 | -74.1% | 4,363 | 37.4% | 0.64 | -53.4% |
| `alpha_8031_ethusdt_5m_liquidity_sweep_reversal_16_0_28_16_so` | ETHUSDT | 5m | short_only | -96.1% | -88.8% | 96.2% | -4.83 | -4.42 | -6.19 | -63.5% | 2,928 | 46.5% | 0.68 | -36.7% |
| `alpha_8032_ethusdt_30m_kalman_efficiency_trend_40_3_0_55_3_30_lo` | ETHUSDT | 30m | long_only | +18.8% | +5.9% | 41.7% | 0.34 | 0.67 | -0.48 | -13.8% | 149 | 39.6% | 1.16 | -31.0% |
| `alpha_8033_ethusdt_1d_gp_ema20_min2_sub_ret_8_eff_0_3_ls` | ETHUSDT | 1d | long_short | -84.7% | -26.9% | 92.7% | -0.29 | -0.51 | 0.36 | +10.6% | 28 | 46.4% | 0.88 | +141.8% |
| `alpha_8034_ethusdt_1h_hurst_variance_regime_8_72_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -98.9% | -67.9% | 99.0% | -2.28 | -2.08 | -2.73 | -81.6% | 2,332 | 41.7% | 0.73 | +26.6% |
| `alpha_8035_ethusdt_15m_asymmetric_semivariance_60_0_42_momentum` | ETHUSDT | 15m | long_only | +8.7% | +3.5% | 32.5% | 0.27 | 0.49 | -0.34 | -10.8% | 370 | 39.5% | 1.07 | -53.4% |
| `alpha_8036_ethusdt_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | ETHUSDT | 30m | long_short | -44.7% | -17.8% | 51.0% | -0.57 | -0.44 | -0.88 | -21.2% | 930 | 42.4% | 0.91 | -31.0% |
| `alpha_8037_ethusdt_5m_kalman_efficiency_trend_28_8_0_4_3_30_so` | ETHUSDT | 5m | short_only | -61.9% | -47.9% | 63.7% | -1.59 | -1.59 | -1.62 | -21.6% | 954 | 28.2% | 0.83 | -36.7% |
| `alpha_8038_ethusdt_5m_comp_heiken_ma_vwap_volum_filter_so` | ETHUSDT | 5m | short_only | -97.6% | -91.9% | 97.7% | -8.32 | -8.02 | -9.19 | -67.0% | 3,395 | 31.2% | 0.61 | -36.7% |
| `alpha_8039_ethusdt_15m_kalman_efficiency_trend_28_8_0_55_3_30_ls` | ETHUSDT | 15m | long_short | +66.7% | +23.1% | 45.1% | 0.65 | 0.70 | 0.51 | +10.4% | 891 | 32.7% | 1.11 | -53.4% |
| `alpha_8040_ethusdt_1h_gp_ema20_min2_mul_eff_16_ef_0_35_so` | ETHUSDT | 1h | short_only | -9.7% | -2.5% | 16.9% | -0.41 | 0.14 | -0.96 | -10.7% | 31 | 38.7% | 0.65 | +26.6% |
| `alpha_8041_ethusdt_30m_hurst_variance_regime_6_96_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -87.3% | -49.7% | 89.8% | -1.99 | -2.43 | -1.05 | -30.8% | 1,617 | 36.0% | 0.74 | -31.0% |
| `alpha_8042_ethusdt_15m_liquidity_sweep_reversal_40_0_38_16_lo` | ETHUSDT | 15m | long_only | -75.1% | -43.1% | 79.7% | -1.41 | -1.60 | -0.91 | -21.7% | 903 | 51.2% | 0.80 | -53.4% |
| `alpha_8043_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | ETHUSDT | 1h | long_short | -85.8% | -38.6% | 89.3% | -1.53 | -2.06 | -0.25 | -12.7% | 429 | 47.5% | 0.63 | +26.6% |
| `alpha_8044_ethusdt_5m_gp_ema20_min2_mul_ret_8_vsu_0_5_lo` | ETHUSDT | 5m | long_only | -17.9% | -12.5% | 23.6% | -0.69 | -0.20 | -1.70 | -13.8% | 421 | 32.3% | 0.88 | -36.7% |
| `alpha_8045_ethusdt_5m_liquidity_sweep_reversal_16_0_38_6_so` | ETHUSDT | 5m | short_only | -96.7% | -90.0% | 96.7% | -8.90 | -8.90 | -8.94 | -61.0% | 3,581 | 38.9% | 0.55 | -36.7% |
| `alpha_8046_ethusdt_15m_asymmetric_semivariance_60_0_42_momentum` | ETHUSDT | 15m | long_short | -8.0% | -3.3% | 41.7% | 0.15 | 0.31 | -0.30 | -13.3% | 749 | 37.9% | 1.03 | -53.4% |
| `alpha_8047_ethusdt_4h_gp_ema20_sub_ema8_ret_16_su_0_5_lo` | ETHUSDT | 4h | long_only | +66.6% | +10.8% | 21.3% | 0.69 | 0.72 | 0.62 | +15.0% | 24 | 50.0% | 2.55 | -61.9% |
| `alpha_8048_ethusdt_1h_hurst_variance_regime_3_72_0_2_2_0_so` | ETHUSDT | 1h | short_only | -78.5% | -31.9% | 81.6% | -1.68 | -2.15 | -0.87 | -26.0% | 1,002 | 35.4% | 0.70 | +26.6% |
| `alpha_8049_ethusdt_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | ETHUSDT | 30m | long_short | -23.4% | -8.5% | 48.2% | -0.09 | 0.39 | -1.35 | -34.6% | 811 | 44.1% | 0.98 | -31.0% |
| `alpha_8050_ethusdt_30m_kalman_efficiency_trend_40_5_0_25_3_30_lo` | ETHUSDT | 30m | long_only | -18.2% | -6.4% | 53.1% | -0.00 | 0.18 | -0.48 | -17.6% | 308 | 31.5% | 1.01 | -31.0% |
| `alpha_8051_ethusdt_5m_comp_hurst_vari_vwap_volum_dip_in_so` | ETHUSDT | 5m | short_only | -75.5% | -61.3% | 76.4% | -3.58 | -3.64 | -3.44 | -34.1% | 1,411 | 49.0% | 0.66 | -36.7% |
| `alpha_8052_ethusdt_1d_gp_ema20_min2_ret_16_sub_re_0_35_so` | ETHUSDT | 1d | short_only | +87.9% | +11.1% | 70.4% | 0.47 | 0.04 | 1.70 | +143.9% | 18 | 44.4% | 1.92 | +141.8% |
| `alpha_8053_ethusdt_15m_vwap_volume_dislocation_32_2_3_1_7_absorp` | ETHUSDT | 15m | long_short | -27.2% | -12.1% | 32.2% | -1.34 | -1.35 | -1.33 | -9.1% | 223 | 48.0% | 0.64 | -53.4% |
| `alpha_8054_ethusdt_15m_hurst_variance_regime_3_48_0_2_2_0_lo` | ETHUSDT | 15m | long_only | -97.8% | -78.7% | 97.9% | -5.50 | -5.64 | -5.19 | -61.5% | 3,014 | 34.1% | 0.56 | -53.4% |
| `alpha_8055_ethusdt_5m_kalman_efficiency_trend_28_8_0_55_3_30_so` | ETHUSDT | 5m | short_only | -44.8% | -33.1% | 50.3% | -1.00 | -0.75 | -1.74 | -21.7% | 815 | 30.2% | 0.88 | -36.7% |
| `alpha_8056_ethusdt_15m_liquidity_sweep_reversal_40_0_28_6_ls` | ETHUSDT | 15m | long_short | -98.4% | -81.6% | 98.5% | -4.28 | -4.56 | -3.56 | -58.5% | 2,710 | 47.8% | 0.66 | -53.4% |
| `alpha_8057_nasdaq_4h_gp_ema20_min2_ret_32_sub_fu_0_45_so` | NASDAQ | 4h | short_only | -1.8% | -2.5% | 8.8% | -0.04 | -0.94 | 0.98 | +5.0% | 14 | 50.0% | 0.87 | +15.5% |
| `alpha_8058_nasdaq_1d_gp_ema20_min2_ltm05_volr_12_0_35_so` | NASDAQ | 1d | short_only | +11.0% | +15.8% | 6.5% | 1.10 | 0.00 | 2.02 | +11.0% | 1 | 100.0% | 999.00 | +15.7% |
| `alpha_8059_nasdaq_15m_asymmetric_semivariance_36_0_42_momentum_s` | NASDAQ | 15m | short_only | -30.5% | -40.2% | 31.6% | -3.68 | -5.12 | -1.94 | -7.6% | 216 | 22.7% | 0.50 | +15.5% |
| `alpha_8060_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 30m | short_only | -31.4% | -41.2% | 31.4% | -4.29 | -5.68 | -1.91 | -5.9% | 286 | 29.0% | 0.53 | +15.3% |
| `alpha_8061_nasdaq_4h_hurst_variance_regime_8_72_0_2_2_0_so` | NASDAQ | 4h | short_only | -12.7% | -17.5% | 13.1% | -2.10 | -3.24 | -1.01 | -2.9% | 43 | 30.2% | 0.42 | +15.5% |
| `alpha_8062_nasdaq_1h_gp_ema20_add_gt05_volr_12_4_0_3_ls` | NASDAQ | 1h | long_short | -12.7% | -17.4% | 16.9% | -1.77 | -1.40 | -2.44 | -6.8% | 35 | 28.6% | 0.42 | +15.3% |
| `alpha_8063_nasdaq_30m_kalman_efficiency_trend_28_3_0_25_3_30_lo` | NASDAQ | 30m | long_only | -8.8% | -12.2% | 19.1% | -0.99 | -0.19 | -2.66 | -7.5% | 95 | 32.6% | 0.79 | +15.3% |
| `alpha_8064_nasdaq_15m_liquidity_sweep_reversal_40_0_38_6_ls` | NASDAQ | 15m | long_short | -49.5% | -61.8% | 49.6% | -7.66 | -8.43 | -6.33 | -17.7% | 688 | 29.4% | 0.43 | +15.5% |
| `alpha_8065_nasdaq_5m_comp_rsi_regime_liquidity_dip_in_lo` | NASDAQ | 5m | long_only | -35.1% | -45.7% | 36.5% | -9.37 | -10.56 | -7.53 | -11.8% | 514 | 22.8% | 0.36 | +15.4% |
| `alpha_8066_nasdaq_1h_hurst_variance_regime_3_72_0_16_1_8_so` | NASDAQ | 1h | short_only | -39.5% | -50.8% | 39.8% | -6.06 | -6.82 | -4.87 | -13.6% | 273 | 26.7% | 0.33 | +15.3% |
| `alpha_8067_nasdaq_5m_kalman_efficiency_trend_12_5_0_55_3_30_ls` | NASDAQ | 5m | long_short | -83.6% | -92.2% | 84.0% | -12.94 | -16.34 | -8.26 | -35.6% | 1,606 | 19.6% | 0.42 | +15.4% |
| `alpha_8068_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 4h | short_only | -3.0% | -4.2% | 3.8% | -1.22 | -1.76 | 2.96 | +0.6% | 5 | 40.0% | 0.27 | +15.5% |
| `alpha_8069_nasdaq_30m_gp_ema20_min2_ema20_wick_4_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.3% |
| `alpha_8070_nasdaq_15m_comp_hurst_vari_vwap_volum_dip_in_so` | NASDAQ | 15m | short_only | -18.2% | -24.7% | 18.8% | -3.39 | -4.32 | -1.54 | -3.0% | 219 | 34.7% | 0.55 | +15.5% |
| `alpha_8071_nasdaq_1h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 1h | long_only | +0.6% | +0.8% | 3.2% | 0.18 | 0.13 | 0.28 | +0.3% | 18 | 55.6% | 1.10 | +15.3% |
| `alpha_8072_nasdaq_15m_kalman_efficiency_trend_18_5_0_25_3_30_ls` | NASDAQ | 15m | long_short | -39.4% | -50.7% | 43.5% | -2.91 | -4.47 | -0.55 | -4.2% | 490 | 25.7% | 0.69 | +15.5% |
| `alpha_8073_nasdaq_30m_hurst_variance_regime_4_36_0_12_1_6_ls` | NASDAQ | 30m | long_short | -79.5% | -89.3% | 79.5% | -12.41 | -12.26 | -13.04 | -44.0% | 1,431 | 30.3% | 0.40 | +15.3% |
| `alpha_8074_nasdaq_5m_gp_ema20_min2_add_ret_32_wi_0_5_lo` | NASDAQ | 5m | long_only | -9.8% | -13.6% | 13.5% | -2.29 | -1.37 | -4.99 | -5.6% | 174 | 27.0% | 0.62 | +15.4% |
| `alpha_8075_nasdaq_15m_asymmetric_semivariance_36_0_42_momentum_l` | NASDAQ | 15m | long_short | -42.0% | -53.6% | 45.9% | -4.02 | -4.91 | -2.87 | -14.2% | 478 | 26.6% | 0.59 | +15.5% |
| `alpha_8076_nasdaq_15m_liquidity_sweep_reversal_24_0_28_16_lo` | NASDAQ | 15m | long_only | -24.8% | -33.1% | 28.5% | -2.37 | -2.17 | -2.85 | -13.0% | 334 | 43.4% | 0.68 | +15.5% |
| `alpha_8077_nasdaq_1d_gp_ema20_min2_add_fundz_42_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.1% | 9.2% | 0.09 | -0.43 | 0.56 | +2.6% | 2 | 50.0% | 1.04 | +15.7% |
| `alpha_8078_nasdaq_4h_hurst_variance_regime_8_96_0_12_1_6_so` | NASDAQ | 4h | short_only | -18.5% | -25.0% | 18.5% | -2.40 | -2.59 | -2.01 | -5.4% | 55 | 34.5% | 0.46 | +15.5% |
| `alpha_8079_nasdaq_5m_comp_hurst_vari_liquidity_dip_in_ls` | NASDAQ | 5m | long_short | -83.9% | -92.4% | 84.0% | -17.50 | -18.54 | -16.44 | -46.7% | 1,994 | 27.0% | 0.31 | +15.4% |
| `alpha_8080_nasdaq_1h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 1h | long_only | -1.9% | -2.7% | 4.8% | -0.44 | -0.53 | -0.23 | -0.3% | 18 | 50.0% | 0.80 | +15.3% |
| `alpha_8081_nasdaq_30m_kalman_efficiency_trend_28_3_0_4_3_30_lo` | NASDAQ | 30m | long_only | -7.8% | -10.8% | 17.3% | -0.88 | -0.08 | -2.54 | -7.0% | 77 | 29.9% | 0.80 | +15.3% |
| `alpha_8082_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_absorp` | NASDAQ | 15m | long_short | -3.6% | -5.1% | 6.5% | -1.15 | -2.00 | 0.23 | +0.2% | 161 | 43.5% | 0.81 | +15.5% |
| `alpha_8083_nasdaq_1h_hurst_variance_regime_3_72_0_2_2_0_so` | NASDAQ | 1h | short_only | -31.0% | -40.7% | 31.2% | -5.50 | -5.97 | -4.80 | -10.9% | 209 | 23.0% | 0.34 | +15.3% |
| `alpha_8084_nasdaq_4h_gp_ema20_min2_sub_volr_8_32_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8085_nasdaq_5m_kalman_efficiency_trend_18_5_0_25_3_30_so` | NASDAQ | 5m | short_only | -62.1% | -74.5% | 62.4% | -8.84 | -11.34 | -5.90 | -23.0% | 771 | 18.4% | 0.42 | +15.4% |
| `alpha_8086_nasdaq_15m_asymmetric_semivariance_60_0_22_momentum_l` | NASDAQ | 15m | long_short | -30.5% | -40.2% | 36.1% | -2.17 | -2.82 | -1.53 | -10.7% | 444 | 27.7% | 0.75 | +15.5% |
| `alpha_8087_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 30m | short_only | -33.1% | -43.2% | 33.2% | -3.94 | -6.39 | -0.32 | -1.5% | 268 | 26.1% | 0.55 | +15.3% |
| `alpha_8088_nasdaq_1h_gp_ema20_min2_gt05_volr_6_2_0_3_ls` | NASDAQ | 1h | long_short | -2.8% | -4.0% | 10.6% | -0.15 | -0.94 | 1.08 | +4.7% | 67 | 40.3% | 0.94 | +15.3% |
| `alpha_8089_nasdaq_15m_comp_heiken_ma_vwap_volum_dip_in_so` | NASDAQ | 15m | short_only | -2.2% | -3.2% | 2.8% | -1.88 | -0.80 | -4.55 | -1.6% | 24 | 20.8% | 0.35 | +15.5% |
| `alpha_8090_nasdaq_15m_hurst_variance_regime_3_36_0_2_2_0_lo` | NASDAQ | 15m | long_only | -60.6% | -73.1% | 60.6% | -10.74 | -12.97 | -7.67 | -22.4% | 1,023 | 21.4% | 0.34 | +15.5% |
| `alpha_8091_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 4h | short_only | -3.9% | -5.5% | 5.0% | -1.55 | -2.41 | 3.08 | +1.0% | 4 | 25.0% | 0.21 | +15.5% |
| `alpha_8092_nasdaq_15m_liquidity_sweep_reversal_40_0_38_10_ls` | NASDAQ | 15m | long_short | -43.3% | -55.0% | 44.5% | -4.99 | -5.86 | -3.55 | -13.5% | 580 | 34.0% | 0.55 | +15.5% |
| `alpha_8093_nasdaq_1d_gp_ema20_min2_gt05_volr_8_3_0_3_ls` | NASDAQ | 1d | long_short | +10.4% | +15.0% | 11.8% | 0.74 | -0.29 | 2.29 | +14.4% | 2 | 100.0% | 999.00 | +15.7% |
| `alpha_8094_nasdaq_5m_comp_rsi_regime_ibs_revers_dip_in_lo` | NASDAQ | 5m | long_only | -99.5% | -99.9% | 99.5% | -57.50 | -61.87 | -50.99 | -76.7% | 5,310 | 8.5% | 0.07 | +15.4% |
| `alpha_8095_nasdaq_30m_hurst_variance_regime_6_96_0_12_1_6_lo` | NASDAQ | 30m | long_only | -41.5% | -53.1% | 42.5% | -5.84 | -4.44 | -8.78 | -23.7% | 502 | 34.3% | 0.49 | +15.3% |
| `alpha_8096_nasdaq_5m_kalman_efficiency_trend_18_5_0_4_3_30_so` | NASDAQ | 5m | short_only | -56.1% | -68.7% | 56.4% | -7.70 | -10.38 | -4.54 | -18.0% | 658 | 18.1% | 0.43 | +15.4% |
| `alpha_8097_nasdaq_30m_gp_ema20_min2_min2_ret_32_w_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.3% |
| `alpha_8098_nasdaq_15m_kalman_efficiency_trend_18_5_0_4_3_30_ls` | NASDAQ | 15m | long_short | -37.7% | -48.7% | 42.2% | -3.08 | -4.55 | -0.58 | -3.7% | 425 | 26.4% | 0.68 | +15.5% |
| `alpha_8099_nasdaq_4h_hurst_variance_regime_8_96_0_16_1_8_so` | NASDAQ | 4h | short_only | -17.6% | -23.8% | 17.6% | -2.47 | -2.52 | -2.45 | -6.6% | 53 | 34.0% | 0.41 | +15.5% |
| `alpha_8100_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 1h | long_only | -3.4% | -4.8% | 8.0% | -0.42 | 0.13 | -1.25 | -3.8% | 72 | 61.1% | 0.87 | +15.3% |
| `alpha_8101_nasdaq_15m_asymmetric_semivariance_60_0_22_momentum_s` | NASDAQ | 15m | short_only | -34.0% | -44.3% | 38.3% | -3.04 | -5.53 | 0.35 | +1.2% | 204 | 29.4% | 0.55 | +15.5% |
| `alpha_8102_nasdaq_5m_gp_ema20_min2_mul_volr_12_4_0_45_so` | NASDAQ | 5m | short_only | -26.1% | -34.7% | 26.1% | -4.20 | -5.37 | -2.26 | -5.8% | 308 | 29.6% | 0.52 | +15.4% |
| `alpha_8103_nasdaq_30m_kalman_efficiency_trend_28_3_0_55_3_30_lo` | NASDAQ | 30m | long_only | -3.8% | -5.3% | 13.5% | -0.48 | 0.41 | -3.00 | -5.6% | 58 | 36.2% | 0.87 | +15.3% |
| `alpha_8104_nasdaq_15m_liquidity_sweep_reversal_40_0_38_16_ls` | NASDAQ | 15m | long_short | -46.3% | -58.4% | 47.5% | -5.11 | -6.21 | -3.54 | -15.1% | 491 | 38.3% | 0.53 | +15.5% |
| `alpha_8105_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_absorpti` | NASDAQ | 4h | short_only | -1.6% | -2.3% | 1.6% | -2.28 | -2.73 | 0.00 | +0.0% | 2 | 0.0% | 0.00 | +15.5% |
| `alpha_8106_nasdaq_5m_comp_hurst_vari_ibs_revers_dip_in_ls` | NASDAQ | 5m | long_short | -99.9% | -100.0% | 99.9% | -59.96 | -66.06 | -50.15 | -88.9% | 7,560 | 10.4% | 0.09 | +15.4% |
| `alpha_8107_nasdaq_1h_hurst_variance_regime_3_96_0_12_1_6_so` | NASDAQ | 1h | short_only | -32.2% | -42.2% | 32.7% | -3.81 | -4.27 | -3.39 | -13.0% | 335 | 34.0% | 0.52 | +15.3% |
| `alpha_8108_nasdaq_1d_gp_ema20_min2_max2_wick_1_w_0_3_ls` | NASDAQ | 1d | long_short | -3.7% | -5.2% | 9.7% | -0.22 | -1.35 | 0.49 | +2.1% | 2 | 50.0% | 0.37 | +15.7% |
| `alpha_8109_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -6.9% | -9.6% | 9.3% | -2.26 | -2.08 | -2.63 | -2.7% | 80 | 33.8% | 0.58 | +15.3% |
| `alpha_8110_nasdaq_15m_gp_ema20_min2_diff4_ret_8_l_0_3_ls` | NASDAQ | 15m | long_short | -47.6% | -59.8% | 48.0% | -4.67 | -6.00 | -2.66 | -13.1% | 501 | 34.7% | 0.58 | +15.5% |
| `alpha_8111_nasdaq_30m_hurst_variance_regime_6_96_0_16_1_8_lo` | NASDAQ | 30m | long_only | -37.7% | -48.6% | 38.2% | -5.55 | -4.61 | -7.42 | -20.4% | 437 | 33.0% | 0.48 | +15.3% |
| `alpha_8112_nasdaq_15m_comp_hurst_vari_liquidity_dip_in_so` | NASDAQ | 15m | short_only | -37.4% | -48.4% | 37.7% | -5.93 | -6.88 | -4.24 | -11.0% | 397 | 31.0% | 0.40 | +15.5% |
| `alpha_8113_nasdaq_5m_kalman_efficiency_trend_12_8_0_25_3_30_ls` | NASDAQ | 5m | long_short | -89.1% | -95.6% | 89.5% | -13.14 | -15.47 | -9.47 | -44.0% | 2,053 | 20.6% | 0.44 | +15.4% |
| `alpha_8114_nasdaq_4h_gp_ema20_min2_sub_ret_8_vol_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8115_nasdaq_15m_asymmetric_semivariance_24_0_42_momentum_l` | NASDAQ | 15m | long_only | -26.6% | -35.3% | 33.0% | -2.85 | -3.15 | -2.38 | -9.0% | 391 | 27.6% | 0.67 | +15.5% |
| `alpha_8116_nasdaq_4h_hurst_variance_regime_8_96_0_2_2_0_so` | NASDAQ | 4h | short_only | -11.8% | -16.2% | 12.2% | -1.91 | -2.06 | -1.72 | -4.0% | 44 | 29.6% | 0.48 | +15.5% |
| `alpha_8117_nasdaq_1h_gp_ema20_min2_add_ret_32_wi_0_3_ls` | NASDAQ | 1h | long_short | -13.3% | -18.3% | 17.5% | -1.63 | -1.43 | -2.03 | -6.6% | 41 | 26.8% | 0.47 | +15.3% |
| `alpha_8118_nasdaq_15m_liquidity_sweep_reversal_60_0_28_6_ls` | NASDAQ | 15m | long_short | -48.3% | -60.6% | 48.5% | -6.86 | -7.83 | -5.36 | -17.1% | 646 | 32.4% | 0.45 | +15.5% |
| `alpha_8119_nasdaq_30m_kalman_efficiency_trend_28_5_0_25_3_30_lo` | NASDAQ | 30m | long_only | -2.2% | -3.1% | 15.2% | -0.17 | 0.99 | -2.47 | -7.7% | 96 | 34.4% | 0.96 | +15.3% |
| `alpha_8120_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_absorpt` | NASDAQ | 1h | long_only | +0.7% | +1.0% | 8.3% | 0.14 | 0.46 | -0.30 | -1.3% | 63 | 55.6% | 1.05 | +15.3% |
| `alpha_8121_nasdaq_5m_comp_rsi_regime_donchian_b_filter_so` | NASDAQ | 5m | short_only | -71.1% | -82.6% | 71.1% | -11.56 | -13.11 | -8.90 | -28.4% | 1,127 | 19.1% | 0.38 | +15.4% |
| `alpha_8122_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_absorpti` | NASDAQ | 4h | short_only | -1.4% | -2.0% | 2.3% | -1.15 | -1.38 | 0.00 | +0.0% | 2 | 0.0% | 0.00 | +15.5% |
| `alpha_8123_nasdaq_1h_hurst_variance_regime_3_96_0_16_1_8_so` | NASDAQ | 1h | short_only | -29.5% | -39.0% | 29.6% | -4.24 | -4.26 | -4.57 | -14.3% | 238 | 32.8% | 0.43 | +15.3% |
| `alpha_8124_nasdaq_15m_kalman_efficiency_trend_18_5_0_55_3_30_ls` | NASDAQ | 15m | long_short | -30.0% | -39.5% | 36.7% | -2.37 | -3.94 | 0.34 | +1.1% | 369 | 27.9% | 0.72 | +15.5% |
| `alpha_8125_nasdaq_1d_gp_ema20_min2_ret_8_sub_fun_0_3_ls` | NASDAQ | 1d | long_short | -0.3% | -0.5% | 13.1% | 0.09 | -0.75 | 1.26 | +7.1% | 4 | 25.0% | 0.98 | +15.7% |
| `alpha_8126_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -7.0% | -9.8% | 9.4% | -1.78 | -0.93 | -4.21 | -4.3% | 79 | 35.4% | 0.64 | +15.3% |
| `alpha_8127_nasdaq_5m_comp_heiken_ma_liquidity_dip_in_ls` | NASDAQ | 5m | long_short | -54.9% | -67.5% | 55.5% | -15.37 | -17.08 | -12.07 | -18.4% | 828 | 19.7% | 0.26 | +15.4% |
| `alpha_8128_nasdaq_15m_asymmetric_semivariance_36_0_22_momentum_l` | NASDAQ | 15m | long_only | -19.6% | -26.5% | 31.1% | -1.72 | -1.20 | -2.60 | -12.3% | 350 | 31.1% | 0.77 | +15.5% |
| `alpha_8129_nasdaq_15m_hurst_variance_regime_3_36_0_16_1_8_ls` | NASDAQ | 15m | long_short | -92.5% | -97.4% | 92.5% | -19.82 | -22.19 | -15.84 | -51.6% | 2,617 | 21.1% | 0.30 | +15.5% |
| `alpha_8130_nasdaq_5m_gp_ema20_min2_max2_ret_8_wi_0_45_so` | NASDAQ | 5m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.4% |
| `alpha_8131_nasdaq_30m_kalman_efficiency_trend_28_5_0_4_3_30_lo` | NASDAQ | 30m | long_only | -8.7% | -12.1% | 18.5% | -0.98 | -0.01 | -2.98 | -8.4% | 88 | 31.8% | 0.78 | +15.3% |
| `alpha_8132_nasdaq_15m_liquidity_sweep_reversal_60_0_28_10_ls` | NASDAQ | 15m | long_short | -42.1% | -53.7% | 43.2% | -4.73 | -6.16 | -2.66 | -11.2% | 534 | 36.7% | 0.56 | +15.5% |
| `alpha_8133_nasdaq_1h_hurst_variance_regime_3_96_0_2_2_0_so` | NASDAQ | 1h | short_only | -21.3% | -28.7% | 22.0% | -3.86 | -4.01 | -3.97 | -9.5% | 155 | 27.7% | 0.42 | +15.3% |
| `alpha_8134_nasdaq_4h_gp_ema20_min2_sub_volr_8_32_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8135_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_absorpt` | NASDAQ | 15m | long_short | -3.1% | -4.4% | 3.5% | -2.41 | -2.42 | -2.69 | -0.7% | 34 | 35.3% | 0.38 | +15.5% |
| `alpha_8136_nasdaq_5m_kalman_efficiency_trend_18_5_0_55_3_30_so` | NASDAQ | 5m | short_only | -52.3% | -64.8% | 52.6% | -7.41 | -9.99 | -4.55 | -17.2% | 562 | 18.3% | 0.41 | +15.4% |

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

- `alpha_8091_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_8068_nasdaq_4h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7724_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7742_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_8093_nasdaq_1d_gp_ema20_min2_gt05_volr_8_3_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8058_nasdaq_1d_gp_ema20_min2_ltm05_volr_12_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_7941_nasdaq_1d_gp_ema20_min2_mul_fundz_9_r_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8052_ethusdt_1d_gp_ema20_min2_ret_16_sub_re_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_7762_xauusd_5m_gp_ema20_min2_diff4_ret_32_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7834_ethusdt_5m_gp_ema20_min2_sub_ret_8_eff_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7831_ethusdt_1d_gp_ema20_min2_min2_eff_16_w_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8125_nasdaq_1d_gp_ema20_min2_ret_8_sub_fun_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7726_nasdaq_1d_gp_ema20_min2_sub_eff_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7658_ethusdt_1d_gp_ema20_min2_gt05_ret_8_re_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7798_ethusdt_1d_gp_ema20_min2_ret_32_sub_vo_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7743_nasdaq_1d_gp_ema20_min2_ret_8_sub_ret_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7840_ethusdt_30m_gp_ema20_min2_max2_vsurge_2_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7552_xauusd_1d_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7909_nasdaq_1d_gp_ema20_min2_mul_volr_12_4_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_7794_ethusdt_1h_gp_ema20_min2_sub_fundz_9_v_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8057_nasdaq_4h_gp_ema20_min2_ret_32_sub_fu_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_7647_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7818_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8015_ethusdt_1d_gp_ema20_add_max2_ret_8_vol_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7872_nasdaq_4h_gp_ema20_min2_fundz_42_max2_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_7804_ethusdt_30m_gp_ema20_add_gt05_volr_8_32_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7846_ethusdt_1d_gp_ema20_min2_ema20_fundz_9_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_8027_ethusdt_30m_gp_ema20_min2_max2_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7988_ethusdt_15m_kalman_efficiency_trend_28_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7771_xauusd_1d_gp_ema20_min2_eff_8_sub_ret_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_7860_ethusdt_1d_gp_ema20_min2_mul_ret_8_vsu_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7563_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7803_ethusdt_15m_kalman_efficiency_trend_28_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7979_ethusdt_1d_gp_ema20_min2_gt05_volr_6_2_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_7925_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_7644_ethusdt_1d_gp_ema20_min2_ret_32_sub_fu_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_7981_ethusdt_15m_asymmetric_semivariance_60_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8047_ethusdt_4h_gp_ema20_sub_ema8_ret_16_su_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7995_ethusdt_15m_asymmetric_semivariance_60_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8077_nasdaq_1d_gp_ema20_min2_add_fundz_42_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_7873_nasdaq_1d_gp_ema20_min2_max2_wick_1_w_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_7655_ethusdt_4h_gp_ema20_min2_ema8_ret_32_s_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7629_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7654_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7962_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_8108_nasdaq_1d_gp_ema20_min2_max2_wick_1_w_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7577_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7750_xauusd_1d_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7620_ethusdt_1h_gp_ema20_min2_add_ret_32_vo_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7691_nasdaq_1d_gp_ema20_min2_max2_wick_12_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7736_nasdaq_1h_kalman_efficiency_trend_40_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7952_xauusd_1d_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7855_ethusdt_15m_kalman_efficiency_trend_28_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7614_ethusdt_1d_gp_ema20_min2_neg_vsurge_20_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8033_ethusdt_1d_gp_ema20_min2_sub_ret_8_eff_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_7760_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7628_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8071_nasdaq_1h_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_7812_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7856_ethusdt_4h_gp_ema20_min2_gt05_eff_16_s_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_7768_xauusd_1d_kalman_efficiency_trend_28_5_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7928_nasdaq_1h_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7852_ethusdt_1h_gp_ema20_min2_mul_ret_32_wi_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7573_xauusd_1d_kalman_efficiency_trend_28_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7841_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7774_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_7789_xauusd_1d_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7822_ethusdt_1h_gp_ema20_min2_ret_8_sub_eff_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_7944_nasdaq_15m_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_7877_nasdaq_1h_kalman_efficiency_trend_40_8_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_7616_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_7823_ethusdt_15m_asymmetric_semivariance_60_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_7776_xauusd_1h_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_7554_xauusd_4h_gp_ema20_min2_ema8_ret_16_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7558_xauusd_30m_gp_ema20_min2_ret_32_sub_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7581_xauusd_5m_gp_ema20_min2_tanh_wick_4_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7585_xauusd_30m_gp_ema20_min2_ema8_wick_1_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7590_ethusdt_4h_gp_ema20_min2_gt05_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7593_ethusdt_1d_gp_ema20_min2_gt05_volr_8_3_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7598_ethusdt_30m_gp_ema20_min2_max2_ret_32_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7605_ethusdt_5m_gp_ema20_min2_fundz_42_neg_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7609_ethusdt_4h_gp_ema20_min2_gt05_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7623_ethusdt_4h_gp_ema20_min2_ret_8_zs24_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7627_ethusdt_1d_gp_ema20_min2_ema20_volr_6_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7638_ethusdt_4h_gp_ema20_min2_eff_16_sub_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7642_ethusdt_30m_gp_ema20_min2_gt10_ret_16_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7651_ethusdt_1h_gp_ema20_min2_ltm05_wick_12_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7668_ethusdt_4h_gp_ema20_min2_sub_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7670_nasdaq_4h_gp_ema20_min2_tanh_wick_12_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7671_nasdaq_1d_gp_ema20_min2_gt05_vsurge_2_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7698_nasdaq_4h_gp_ema20_min2_gt05_wick_4_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7704_nasdaq_1d_gp_ema20_min2_gt05_fundz_21_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7709_nasdaq_1h_gp_ema20_min2_gt05_eff_8_ma_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7751_xauusd_4h_gp_ema20_min2_gt05_eff_8_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7781_xauusd_30m_gp_ema20_min2_neg_wick_4_su_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7792_ethusdt_4h_gp_ema20_min2_ret_16_sub_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7807_ethusdt_5m_gp_ema20_min2_sub_ret_32_vs_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7816_ethusdt_1d_gp_ema20_min2_mul_volr_12_4_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7844_ethusdt_4h_gp_sub_ema20_ret_4_min2_add_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7884_nasdaq_5m_gp_ema20_min2_sub_wick_1_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7890_nasdaq_30m_gp_ema20_min2_sub_ret_32_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7893_nasdaq_1d_gp_ema20_min2_gt05_volr_8_3_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7904_nasdaq_4h_gp_ema20_min2_tanh_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7918_nasdaq_30m_gp_ema20_min2_ema8_ret_16_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7931_nasdaq_4h_gp_ema20_min2_eff_16_zs24_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7938_nasdaq_5m_gp_ema20_min2_ema8_ret_16_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7953_xauusd_4h_gp_ema20_min2_eff_8_mul_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7969_xauusd_30m_gp_ema20_min2_mul_wick_1_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7977_ethusdt_4h_gp_ema20_min2_mul_vsurge_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7996_ethusdt_4h_gp_ema20_min2_ema20_volr_8_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8000_ethusdt_1d_gp_ema20_min2_gt05_volr_12_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8012_ethusdt_4h_gp_sub_ema20_ret_8_min2_add_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8029_ethusdt_4h_gp_ema20_min2_ema20_ret_32_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8069_nasdaq_30m_gp_ema20_min2_ema20_wick_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8084_nasdaq_4h_gp_ema20_min2_sub_volr_8_32_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8097_nasdaq_30m_gp_ema20_min2_min2_ret_32_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8114_nasdaq_4h_gp_ema20_min2_sub_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8130_nasdaq_5m_gp_ema20_min2_max2_ret_8_wi_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8134_nasdaq_4h_gp_ema20_min2_sub_volr_8_32_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7687_nasdaq_5m_gp_ema20_min2_neg_wick_4_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7718_nasdaq_30m_gp_ema20_min2_add_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7740_nasdaq_4h_gp_ema20_min2_add_fundz_9_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7882_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8105_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8122_nasdaq_4h_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7897_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7825_ethusdt_4h_gp_ema20_min2_sub_ret_4_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7847_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7755_xauusd_1d_hurst_variance_regime_8_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7985_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7562_xauusd_1h_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7566_xauusd_1h_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8024_ethusdt_15m_vwap_volume_dislocation_32_2_0_1_45_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7795_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7965_xauusd_1d_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7580_xauusd_1d_hurst_variance_regime_8_96_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7653_ethusdt_15m_kalman_efficiency_trend_28_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7857_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7809_ethusdt_15m_asymmetric_semivariance_36_0_42_momentum`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7790_xauusd_1h_liquidity_sweep_reversal_24_0_38_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7885_nasdaq_15m_comp_rsi_regime_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7775_xauusd_15m_gp_ema20_min2_sub_volr_12_4_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7843_ethusdt_5m_kalman_efficiency_trend_28_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7660_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7972_xauusd_1d_gp_ema20_min2_gt05_ret_32_s_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7669_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7767_xauusd_4h_liquidity_sweep_reversal_40_0_38_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7672_nasdaq_15m_asymmetric_semivariance_24_0_22_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8080_nasdaq_1h_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7574_xauusd_4h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7973_xauusd_1h_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7567_xauusd_4h_liquidity_sweep_reversal_40_0_28_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7594_ethusdt_5m_kalman_efficiency_trend_18_3_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8043_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7583_xauusd_4h_liquidity_sweep_reversal_40_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7930_nasdaq_15m_asymmetric_semivariance_36_0_22_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8046_ethusdt_15m_asymmetric_semivariance_60_0_42_momentum`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7578_xauusd_15m_gp_ema20_min2_gt05_volr_6_2_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8019_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8120_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7957_xauusd_1d_hurst_variance_regime_8_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8087_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7966_xauusd_4h_liquidity_sweep_reversal_60_0_28_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8028_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7780_xauusd_4h_liquidity_sweep_reversal_40_0_38_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7603_ethusdt_1h_gp_ema20_min2_mul_fundz_9_v_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8035_ethusdt_15m_asymmetric_semivariance_60_0_42_momentum`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7763_xauusd_4h_comp_hurst_vari_vwap_volum_filter_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7570_xauusd_4h_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7955_xauusd_1h_asymmetric_semivariance_24_0_22_momentum_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7967_xauusd_4h_hurst_variance_regime_6_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7769_xauusd_1h_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7601_ethusdt_30m_kalman_efficiency_trend_18_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7912_nasdaq_1h_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7880_nasdaq_1h_gp_ema20_min2_ret_32_sub_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8050_ethusdt_30m_kalman_efficiency_trend_40_5_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7640_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8032_ethusdt_30m_kalman_efficiency_trend_40_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7827_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8013_ethusdt_30m_vwap_volume_dislocation_20_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7787_xauusd_1h_gp_ema20_min2_tanh_ret_16_v_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7561_xauusd_4h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7753_xauusd_30m_comp_asymmetric_donchian_b_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7900_nasdaq_1h_gp_ema20_min2_mul_eff_8_ret_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8072_nasdaq_15m_kalman_efficiency_trend_18_5_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8003_ethusdt_30m_kalman_efficiency_trend_40_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8098_nasdaq_15m_kalman_efficiency_trend_18_5_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8009_ethusdt_1h_gp_ema20_min2_add_ret_4_wic_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7633_ethusdt_15m_asymmetric_semivariance_36_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7676_nasdaq_15m_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7757_xauusd_4h_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7610_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7666_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7833_ethusdt_30m_kalman_efficiency_trend_28_5_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7990_ethusdt_1h_hurst_variance_regime_3_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7565_xauusd_15m_gp_ema20_min2_add_ret_16_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7870_ethusdt_15m_gp_ema20_min2_sub_ret_32_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7817_ethusdt_30m_kalman_efficiency_trend_28_5_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8016_ethusdt_30m_kalman_efficiency_trend_40_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7677_nasdaq_1h_gp_ema20_min2_gt05_volr_6_2_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7978_ethusdt_30m_kalman_efficiency_trend_28_8_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7615_ethusdt_30m_kalman_efficiency_trend_18_8_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7645_ethusdt_30m_kalman_efficiency_trend_28_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7592_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7782_xauusd_1d_comp_rsi_regime_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8020_ethusdt_15m_asymmetric_semivariance_60_0_32_momentum`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7765_xauusd_30m_gp_ema20_sub_max2_ret_8_vol_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7756_xauusd_1h_liquidity_sweep_reversal_40_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7793_ethusdt_30m_kalman_efficiency_trend_28_5_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7720_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7631_ethusdt_30m_kalman_efficiency_trend_28_3_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8025_ethusdt_15m_liquidity_sweep_reversal_40_0_38_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7820_ethusdt_15m_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7559_xauusd_1d_hurst_variance_regime_8_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7999_ethusdt_5m_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7596_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7788_xauusd_4h_hurst_variance_regime_6_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7993_ethusdt_15m_vwap_volume_dislocation_32_2_0_1_45_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7863_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7722_nasdaq_15m_gp_ema20_min2_max2_volr_6_2_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7850_ethusdt_15m_asymmetric_semivariance_60_0_32_momentum`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7588_xauusd_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8048_ethusdt_1h_hurst_variance_regime_3_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8036_ethusdt_30m_vwap_volume_dislocation_72_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7694_nasdaq_4h_hurst_variance_regime_8_36_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7871_ethusdt_5m_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8010_ethusdt_15m_asymmetric_semivariance_60_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7853_ethusdt_15m_liquidity_sweep_reversal_40_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8042_ethusdt_15m_liquidity_sweep_reversal_40_0_38_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7849_ethusdt_30m_kalman_efficiency_trend_28_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7933_nasdaq_4h_hurst_variance_regime_8_72_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7997_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7572_xauusd_4h_hurst_variance_regime_6_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7879_nasdaq_5m_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8040_ethusdt_1h_gp_ema20_min2_mul_eff_16_ef_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7648_ethusdt_15m_asymmetric_semivariance_36_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8004_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7663_ethusdt_30m_kalman_efficiency_trend_28_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7661_ethusdt_15m_asymmetric_semivariance_36_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7861_ethusdt_15m_asymmetric_semivariance_36_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7643_ethusdt_1h_hurst_variance_regime_8_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8061_nasdaq_4h_hurst_variance_regime_8_72_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7980_ethusdt_30m_vwap_volume_dislocation_72_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7796_ethusdt_15m_asymmetric_semivariance_36_0_32_momentum`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7911_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7991_ethusdt_30m_gp_ema20_min2_gt05_ret_32_m_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8041_ethusdt_30m_hurst_variance_regime_6_96_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8022_ethusdt_15m_gp_ema20_min2_max2_fundz_9_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7773_xauusd_1h_liquidity_sweep_reversal_24_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7858_ethusdt_5m_kalman_efficiency_trend_28_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7555_xauusd_1d_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7606_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7758_xauusd_15m_gp_ema20_sub_ema20_volr_8_3_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7959_xauusd_1h_liquidity_sweep_reversal_40_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7689_nasdaq_15m_liquidity_sweep_reversal_60_0_38_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7713_nasdaq_30m_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7865_ethusdt_30m_kalman_efficiency_trend_28_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8017_ethusdt_1h_hurst_variance_regime_3_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7770_xauusd_4h_hurst_variance_regime_6_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7835_ethusdt_15m_asymmetric_semivariance_60_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7832_ethusdt_1h_hurst_variance_regime_3_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7951_nasdaq_4h_hurst_variance_regime_8_72_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8100_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7621_ethusdt_15m_asymmetric_semivariance_36_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7684_nasdaq_4h_kalman_efficiency_trend_40_8_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7576_xauusd_1h_liquidity_sweep_reversal_40_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8053_ethusdt_15m_vwap_volume_dislocation_32_2_3_1_7_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7569_xauusd_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8049_ethusdt_30m_vwap_volume_dislocation_72_2_0_1_45_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7595_ethusdt_15m_asymmetric_semivariance_36_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7626_ethusdt_15m_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7867_ethusdt_5m_gp_ema20_min2_gt05_eff_16_m_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7982_ethusdt_5m_kalman_efficiency_trend_28_5_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7556_xauusd_1h_liquidity_sweep_reversal_40_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8023_ethusdt_30m_hurst_variance_regime_6_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7915_nasdaq_30m_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7838_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_absor`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7612_ethusdt_1h_hurst_variance_regime_8_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7946_nasdaq_15m_asymmetric_semivariance_36_0_32_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7564_xauusd_5m_gp_ema20_min2_sub_eff_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7632_ethusdt_5m_gp_ema20_min2_eff_8_zs24_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7824_ethusdt_5m_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8086_nasdaq_15m_asymmetric_semivariance_60_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8070_nasdaq_15m_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7656_ethusdt_5m_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7998_ethusdt_1h_hurst_variance_regime_3_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7942_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7599_ethusdt_1h_hurst_variance_regime_8_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8037_ethusdt_5m_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7862_ethusdt_1h_hurst_variance_regime_3_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7937_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7706_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7810_ethusdt_5m_kalman_efficiency_trend_18_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7708_nasdaq_30m_kalman_efficiency_trend_18_5_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7842_ethusdt_15m_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8007_ethusdt_15m_liquidity_sweep_reversal_40_0_38_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7968_xauusd_1h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7875_nasdaq_15m_asymmetric_semivariance_24_0_42_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8044_ethusdt_5m_gp_ema20_min2_mul_ret_8_vsu_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7813_ethusdt_1h_hurst_variance_regime_8_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7943_nasdaq_30m_kalman_efficiency_trend_18_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8116_nasdaq_4h_hurst_variance_regime_8_96_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8055_ethusdt_5m_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7764_xauusd_1h_hurst_variance_regime_3_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7714_nasdaq_15m_asymmetric_semivariance_24_0_32_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7674_nasdaq_4h_hurst_variance_regime_6_96_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8021_ethusdt_5m_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7920_nasdaq_4h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7685_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7839_ethusdt_15m_liquidity_sweep_reversal_60_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7608_ethusdt_5m_kalman_efficiency_trend_18_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7657_ethusdt_15m_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7785_xauusd_1h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7945_nasdaq_1h_gp_ema20_max2_ema8_wick_4_r_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7734_nasdaq_4h_hurst_variance_regime_8_36_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7964_xauusd_5m_gp_ema20_min2_gt05_ret_32_s_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8060_nasdaq_30m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7949_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7732_nasdaq_30m_kalman_efficiency_trend_18_5_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7641_ethusdt_5m_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8059_nasdaq_15m_asymmetric_semivariance_36_0_42_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7888_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7902_nasdaq_30m_kalman_efficiency_trend_18_8_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8078_nasdaq_4h_hurst_variance_regime_8_96_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7987_ethusdt_30m_hurst_variance_regime_6_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7881_nasdaq_30m_kalman_efficiency_trend_18_5_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8117_nasdaq_1h_gp_ema20_min2_add_ret_32_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7711_nasdaq_4h_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7630_ethusdt_1h_hurst_variance_regime_3_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7806_ethusdt_30m_hurst_variance_regime_6_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7716_nasdaq_4h_hurst_variance_regime_8_36_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7779_xauusd_5m_gp_ema20_min2_gt05_ret_32_r_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7619_ethusdt_30m_hurst_variance_regime_6_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7797_ethusdt_5m_kalman_efficiency_trend_18_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7622_ethusdt_5m_kalman_efficiency_trend_18_5_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7737_nasdaq_5m_gp_ema20_min2_mul_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7680_nasdaq_30m_kalman_efficiency_trend_18_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7665_ethusdt_5m_gp_ema20_mul_max2_ret_8_vol_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7905_nasdaq_15m_asymmetric_semivariance_36_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7924_nasdaq_15m_gp_ema20_min2_add_ret_32_vs_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7896_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7802_ethusdt_1h_hurst_variance_regime_8_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8102_nasdaq_5m_gp_ema20_min2_mul_volr_12_4_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7778_xauusd_1d_hurst_variance_regime_3_36_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7652_ethusdt_30m_hurst_variance_regime_6_48_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7700_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7659_ethusdt_1h_hurst_variance_regime_8_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7667_ethusdt_30m_hurst_variance_regime_6_72_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7800_ethusdt_15m_liquidity_sweep_reversal_60_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8115_nasdaq_15m_asymmetric_semivariance_24_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7923_nasdaq_30m_kalman_efficiency_trend_18_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7868_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7741_nasdaq_15m_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8062_nasdaq_1h_gp_ema20_add_gt05_volr_12_4_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7927_nasdaq_1d_gp_ema20_add_gt05_wick_4_lt_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8099_nasdaq_4h_hurst_variance_regime_8_96_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8119_nasdaq_30m_kalman_efficiency_trend_28_5_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7926_nasdaq_15m_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7604_ethusdt_30m_hurst_variance_regime_6_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8081_nasdaq_30m_kalman_efficiency_trend_28_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7975_xauusd_1h_hurst_variance_regime_3_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7728_nasdaq_4h_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7989_ethusdt_5m_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7845_ethusdt_1h_hurst_variance_regime_8_72_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7821_ethusdt_30m_hurst_variance_regime_6_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7613_ethusdt_15m_liquidity_sweep_reversal_40_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8128_nasdaq_15m_asymmetric_semivariance_36_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7994_ethusdt_5m_gp_ema20_min2_ret_16_sub_fu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8008_ethusdt_30m_hurst_variance_regime_3_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7828_ethusdt_15m_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8109_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8132_nasdaq_15m_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8063_nasdaq_30m_kalman_efficiency_trend_28_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8110_nasdaq_15m_gp_ema20_min2_diff4_ret_8_l_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7992_ethusdt_15m_liquidity_sweep_reversal_24_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7936_nasdaq_30m_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7586_xauusd_1h_hurst_variance_regime_3_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8135_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8034_ethusdt_1h_hurst_variance_regime_8_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7702_nasdaq_15m_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7696_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7854_ethusdt_30m_hurst_variance_regime_3_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8076_nasdaq_15m_liquidity_sweep_reversal_24_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7697_nasdaq_1h_hurst_variance_regime_8_96_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7600_ethusdt_15m_liquidity_sweep_reversal_40_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8075_nasdaq_15m_asymmetric_semivariance_36_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7869_ethusdt_30m_hurst_variance_regime_3_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8131_nasdaq_30m_kalman_efficiency_trend_28_5_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8103_nasdaq_30m_kalman_efficiency_trend_28_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7705_nasdaq_15m_liquidity_sweep_reversal_16_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7637_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_absor`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7948_nasdaq_15m_liquidity_sweep_reversal_40_0_28_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7916_nasdaq_15m_asymmetric_semivariance_36_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7568_xauusd_1h_hurst_variance_regime_3_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7650_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7607_ethusdt_15m_asymmetric_semivariance_24_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7935_nasdaq_15m_liquidity_sweep_reversal_24_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7808_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7889_nasdaq_15m_asymmetric_semivariance_24_0_42_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7688_nasdaq_15m_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7805_ethusdt_15m_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7866_ethusdt_15m_liquidity_sweep_reversal_24_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7878_nasdaq_15m_liquidity_sweep_reversal_40_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7814_ethusdt_15m_liquidity_sweep_reversal_60_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8107_nasdaq_1h_hurst_variance_regime_3_96_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8051_ethusdt_5m_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7939_nasdaq_1h_hurst_variance_regime_3_72_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7784_xauusd_1h_hurst_variance_regime_3_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7906_nasdaq_1h_hurst_variance_regime_3_48_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7837_ethusdt_30m_hurst_variance_regime_3_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8104_nasdaq_15m_liquidity_sweep_reversal_40_0_38_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8092_nasdaq_15m_liquidity_sweep_reversal_40_0_38_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7636_ethusdt_15m_liquidity_sweep_reversal_60_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8056_ethusdt_15m_liquidity_sweep_reversal_40_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7744_nasdaq_15m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7683_nasdaq_30m_gp_ema20_min2_ret_32_sub_fu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7899_nasdaq_5m_kalman_efficiency_trend_18_3_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7917_nasdaq_5m_kalman_efficiency_trend_18_3_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7919_nasdaq_15m_liquidity_sweep_reversal_24_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7903_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7639_ethusdt_15m_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8133_nasdaq_1h_hurst_variance_regime_3_96_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7721_nasdaq_1h_hurst_variance_regime_8_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7673_nasdaq_30m_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8126_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7634_ethusdt_5m_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8112_nasdaq_15m_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7922_nasdaq_1h_hurst_variance_regime_3_48_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7886_nasdaq_5m_kalman_efficiency_trend_18_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7602_ethusdt_15m_comp_rsi_regime_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7748_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7649_ethusdt_5m_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7692_nasdaq_5m_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7664_ethusdt_15m_liquidity_sweep_reversal_24_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7635_ethusdt_30m_hurst_variance_regime_3_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7984_ethusdt_15m_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8096_nasdaq_5m_kalman_efficiency_trend_18_5_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8089_nasdaq_15m_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8136_nasdaq_5m_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7883_nasdaq_1h_hurst_variance_regime_8_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8123_nasdaq_1h_hurst_variance_regime_3_96_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7729_nasdaq_15m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7717_nasdaq_15m_liquidity_sweep_reversal_24_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7739_nasdaq_1h_hurst_variance_regime_3_48_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7738_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7907_nasdaq_15m_liquidity_sweep_reversal_16_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8083_nasdaq_1h_hurst_variance_regime_3_72_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8066_nasdaq_1h_hurst_variance_regime_3_72_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7675_nasdaq_5m_kalman_efficiency_trend_12_5_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7887_nasdaq_30m_hurst_variance_regime_6_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7699_nasdaq_15m_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7712_nasdaq_5m_gp_ema20_min2_max2_ret_8_vo_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8074_nasdaq_5m_gp_ema20_min2_add_ret_32_wi_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8054_ethusdt_15m_hurst_variance_regime_3_48_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7815_ethusdt_5m_comp_hurst_vari_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8118_nasdaq_15m_liquidity_sweep_reversal_60_0_28_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8002_ethusdt_15m_hurst_variance_regime_3_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8014_ethusdt_5m_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7746_nasdaq_5m_kalman_efficiency_trend_12_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8085_nasdaq_5m_kalman_efficiency_trend_18_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7730_nasdaq_15m_liquidity_sweep_reversal_40_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7693_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8031_ethusdt_5m_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7723_nasdaq_5m_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7747_nasdaq_15m_liquidity_sweep_reversal_16_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7892_nasdaq_15m_liquidity_sweep_reversal_16_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7848_ethusdt_15m_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8064_nasdaq_15m_liquidity_sweep_reversal_40_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7864_ethusdt_15m_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7727_nasdaq_30m_hurst_variance_regime_6_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7701_nasdaq_5m_kalman_efficiency_trend_12_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7913_nasdaq_5m_gp_ema20_min2_mul_fundz_9_r_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7681_nasdaq_1h_hurst_variance_regime_8_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8018_ethusdt_5m_liquidity_sweep_reversal_16_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7836_ethusdt_5m_comp_rsi_regime_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8030_ethusdt_15m_hurst_variance_regime_3_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7745_nasdaq_30m_hurst_variance_regime_3_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7618_ethusdt_15m_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7859_ethusdt_5m_comp_heiken_ma_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8111_nasdaq_30m_hurst_variance_regime_6_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8065_nasdaq_5m_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8090_nasdaq_15m_hurst_variance_regime_3_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7682_nasdaq_15m_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7819_ethusdt_15m_hurst_variance_regime_3_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7910_nasdaq_30m_hurst_variance_regime_6_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8067_nasdaq_5m_kalman_efficiency_trend_12_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7947_nasdaq_30m_hurst_variance_regime_6_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7686_nasdaq_30m_hurst_variance_regime_3_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7703_nasdaq_30m_hurst_variance_regime_6_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7929_nasdaq_30m_hurst_variance_regime_6_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7898_nasdaq_15m_hurst_variance_regime_3_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8095_nasdaq_30m_hurst_variance_regime_6_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8121_nasdaq_5m_comp_rsi_regime_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8045_ethusdt_5m_liquidity_sweep_reversal_16_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7940_nasdaq_5m_kalman_efficiency_trend_12_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8038_ethusdt_5m_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8026_ethusdt_5m_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8006_ethusdt_15m_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8113_nasdaq_5m_kalman_efficiency_trend_12_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8001_ethusdt_5m_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7707_nasdaq_5m_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7611_ethusdt_5m_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7624_ethusdt_5m_comp_hurst_vari_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7646_ethusdt_15m_hurst_variance_regime_3_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8005_ethusdt_5m_liquidity_sweep_reversal_16_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7986_ethusdt_5m_liquidity_sweep_reversal_16_0_28_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7617_ethusdt_15m_hurst_variance_regime_3_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7826_ethusdt_5m_comp_heiken_ma_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8127_nasdaq_5m_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7901_nasdaq_15m_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7662_ethusdt_5m_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8073_nasdaq_30m_hurst_variance_regime_4_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7749_nasdaq_5m_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7731_nasdaq_5m_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8129_nasdaq_15m_hurst_variance_regime_3_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8079_nasdaq_5m_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7710_nasdaq_15m_hurst_variance_regime_3_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7851_ethusdt_5m_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7921_nasdaq_5m_comp_hurst_vari_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7597_ethusdt_5m_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7908_nasdaq_5m_comp_heiken_ma_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7725_nasdaq_15m_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7934_nasdaq_5m_comp_heiken_ma_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7799_ethusdt_5m_comp_rsi_regime_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7678_nasdaq_5m_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7719_nasdaq_5m_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7950_nasdaq_5m_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8106_nasdaq_5m_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8094_nasdaq_5m_comp_rsi_regime_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7895_nasdaq_5m_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

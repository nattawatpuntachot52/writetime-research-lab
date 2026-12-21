# Alpha_mining — Alpha Mining Daily Summary (2026-12-21)

- **Generated (UTC):** `2026-12-21T00:36:49Z`
- **Models Tested Today:** `198` (`ETHUSDT`: 80, `NASDAQ`: 80, `XAUUSD`: 38) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `7749`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=7749` trials = `0.867471`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-21 — 198 โมเดล)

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

- `alpha_7724_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7742_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7726_nasdaq_1d_gp_ema20_min2_sub_eff_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7658_ethusdt_1d_gp_ema20_min2_gt05_ret_8_re_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7743_nasdaq_1d_gp_ema20_min2_ret_8_sub_ret_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7552_xauusd_1d_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7647_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7563_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7644_ethusdt_1d_gp_ema20_min2_ret_32_sub_fu_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_7655_ethusdt_4h_gp_ema20_min2_ema8_ret_32_s_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7629_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7654_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7577_xauusd_1d_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_7620_ethusdt_1h_gp_ema20_min2_add_ret_32_vo_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7691_nasdaq_1d_gp_ema20_min2_max2_wick_12_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_7736_nasdaq_1h_kalman_efficiency_trend_40_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_7614_ethusdt_1d_gp_ema20_min2_neg_vsurge_20_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_7628_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_7573_xauusd_1d_kalman_efficiency_trend_28_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_7616_ethusdt_1h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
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
- `alpha_7687_nasdaq_5m_gp_ema20_min2_neg_wick_4_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7718_nasdaq_30m_gp_ema20_min2_add_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7740_nasdaq_4h_gp_ema20_min2_add_fundz_9_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7562_xauusd_1h_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7566_xauusd_1h_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7580_xauusd_1d_hurst_variance_regime_8_96_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7653_ethusdt_15m_kalman_efficiency_trend_28_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7660_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7669_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7672_nasdaq_15m_asymmetric_semivariance_24_0_22_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7574_xauusd_4h_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7567_xauusd_4h_liquidity_sweep_reversal_40_0_28_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7594_ethusdt_5m_kalman_efficiency_trend_18_3_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7583_xauusd_4h_liquidity_sweep_reversal_40_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7578_xauusd_15m_gp_ema20_min2_gt05_volr_6_2_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7603_ethusdt_1h_gp_ema20_min2_mul_fundz_9_v_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7570_xauusd_4h_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7601_ethusdt_30m_kalman_efficiency_trend_18_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7640_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7561_xauusd_4h_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7633_ethusdt_15m_asymmetric_semivariance_36_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7676_nasdaq_15m_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7610_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7666_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7565_xauusd_15m_gp_ema20_min2_add_ret_16_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7677_nasdaq_1h_gp_ema20_min2_gt05_volr_6_2_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7615_ethusdt_30m_kalman_efficiency_trend_18_8_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7645_ethusdt_30m_kalman_efficiency_trend_28_3_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7592_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7720_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7631_ethusdt_30m_kalman_efficiency_trend_28_3_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7559_xauusd_1d_hurst_variance_regime_8_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7596_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7722_nasdaq_15m_gp_ema20_min2_max2_volr_6_2_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7588_xauusd_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7694_nasdaq_4h_hurst_variance_regime_8_36_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7572_xauusd_4h_hurst_variance_regime_6_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7648_ethusdt_15m_asymmetric_semivariance_36_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7663_ethusdt_30m_kalman_efficiency_trend_28_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7661_ethusdt_15m_asymmetric_semivariance_36_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7643_ethusdt_1h_hurst_variance_regime_8_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7555_xauusd_1d_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7606_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7689_nasdaq_15m_liquidity_sweep_reversal_60_0_38_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7713_nasdaq_30m_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7621_ethusdt_15m_asymmetric_semivariance_36_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7684_nasdaq_4h_kalman_efficiency_trend_40_8_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7576_xauusd_1h_liquidity_sweep_reversal_40_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7569_xauusd_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7595_ethusdt_15m_asymmetric_semivariance_36_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7626_ethusdt_15m_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7556_xauusd_1h_liquidity_sweep_reversal_40_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7612_ethusdt_1h_hurst_variance_regime_8_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7564_xauusd_5m_gp_ema20_min2_sub_eff_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7632_ethusdt_5m_gp_ema20_min2_eff_8_zs24_re_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7656_ethusdt_5m_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7599_ethusdt_1h_hurst_variance_regime_8_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7706_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7708_nasdaq_30m_kalman_efficiency_trend_18_5_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7714_nasdaq_15m_asymmetric_semivariance_24_0_32_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7674_nasdaq_4h_hurst_variance_regime_6_96_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7685_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7608_ethusdt_5m_kalman_efficiency_trend_18_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7657_ethusdt_15m_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7734_nasdaq_4h_hurst_variance_regime_8_36_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7732_nasdaq_30m_kalman_efficiency_trend_18_5_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7641_ethusdt_5m_kalman_efficiency_trend_18_5_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7711_nasdaq_4h_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7630_ethusdt_1h_hurst_variance_regime_3_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7716_nasdaq_4h_hurst_variance_regime_8_36_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7619_ethusdt_30m_hurst_variance_regime_6_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7622_ethusdt_5m_kalman_efficiency_trend_18_5_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7737_nasdaq_5m_gp_ema20_min2_mul_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7680_nasdaq_30m_kalman_efficiency_trend_18_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7665_ethusdt_5m_gp_ema20_mul_max2_ret_8_vol_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7652_ethusdt_30m_hurst_variance_regime_6_48_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7700_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7659_ethusdt_1h_hurst_variance_regime_8_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7667_ethusdt_30m_hurst_variance_regime_6_72_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7741_nasdaq_15m_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7604_ethusdt_30m_hurst_variance_regime_6_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7728_nasdaq_4h_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7613_ethusdt_15m_liquidity_sweep_reversal_40_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7586_xauusd_1h_hurst_variance_regime_3_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7702_nasdaq_15m_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7696_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7697_nasdaq_1h_hurst_variance_regime_8_96_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7600_ethusdt_15m_liquidity_sweep_reversal_40_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7705_nasdaq_15m_liquidity_sweep_reversal_16_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7637_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_absor`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7568_xauusd_1h_hurst_variance_regime_3_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7650_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7607_ethusdt_15m_asymmetric_semivariance_24_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7688_nasdaq_15m_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7636_ethusdt_15m_liquidity_sweep_reversal_60_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7744_nasdaq_15m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7683_nasdaq_30m_gp_ema20_min2_ret_32_sub_fu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7639_ethusdt_15m_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7721_nasdaq_1h_hurst_variance_regime_8_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7673_nasdaq_30m_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7634_ethusdt_5m_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7602_ethusdt_15m_comp_rsi_regime_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7748_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7649_ethusdt_5m_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7692_nasdaq_5m_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7664_ethusdt_15m_liquidity_sweep_reversal_24_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7635_ethusdt_30m_hurst_variance_regime_3_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7729_nasdaq_15m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7717_nasdaq_15m_liquidity_sweep_reversal_24_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7739_nasdaq_1h_hurst_variance_regime_3_48_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7738_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7675_nasdaq_5m_kalman_efficiency_trend_12_5_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7699_nasdaq_15m_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7712_nasdaq_5m_gp_ema20_min2_max2_ret_8_vo_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7746_nasdaq_5m_kalman_efficiency_trend_12_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7730_nasdaq_15m_liquidity_sweep_reversal_40_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7693_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7723_nasdaq_5m_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7747_nasdaq_15m_liquidity_sweep_reversal_16_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7727_nasdaq_30m_hurst_variance_regime_6_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7701_nasdaq_5m_kalman_efficiency_trend_12_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7681_nasdaq_1h_hurst_variance_regime_8_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7745_nasdaq_30m_hurst_variance_regime_3_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7618_ethusdt_15m_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7682_nasdaq_15m_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7686_nasdaq_30m_hurst_variance_regime_3_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7703_nasdaq_30m_hurst_variance_regime_6_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7707_nasdaq_5m_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7611_ethusdt_5m_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7624_ethusdt_5m_comp_hurst_vari_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7646_ethusdt_15m_hurst_variance_regime_3_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7617_ethusdt_15m_hurst_variance_regime_3_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7662_ethusdt_5m_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7749_nasdaq_5m_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7731_nasdaq_5m_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7710_nasdaq_15m_hurst_variance_regime_3_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7597_ethusdt_5m_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7725_nasdaq_15m_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7678_nasdaq_5m_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_7719_nasdaq_5m_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

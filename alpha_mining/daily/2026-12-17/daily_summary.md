# Alpha_mining — Alpha Mining Daily Summary (2026-12-17)

- **Generated (UTC):** `2026-12-17T12:36:16Z`
- **Models Tested Today:** `405` (`ETHUSDT`: 156, `NASDAQ`: 181, `XAUUSD`: 68) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `5910`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=5910` trials = `0.845772`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-17 — 405 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_5506_xauusd_1d_kalman_efficiency_trend_28_5_0_55_3_30_lo` | XAUUSD | 1d | long_only | +38.3% | +5.6% | 17.7% | 0.50 | 0.21 | 0.92 | +29.7% | 14 | 57.1% | 2.67 | +94.1% |
| `alpha_5507_xauusd_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 4h | long_only | +32.9% | +5.9% | 10.9% | 0.75 | 0.30 | 1.53 | +24.4% | 138 | 55.8% | 1.53 | +104.0% |
| `alpha_5508_xauusd_4h_gp_ema20_min2_tanh_wick_12_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +104.0% |
| `alpha_5509_xauusd_1d_comp_heiken_ma_vwap_volum_dip_in_ls` | XAUUSD | 1d | long_short | +5.7% | +0.9% | 2.0% | 0.54 | 0.30 | 0.96 | +5.5% | 3 | 66.7% | 4.71 | +94.1% |
| `alpha_5510_xauusd_4h_asymmetric_semivariance_60_0_42_momentum_ls` | XAUUSD | 4h | long_short | +18.6% | +3.5% | 21.6% | 0.34 | -0.11 | 0.99 | +25.6% | 92 | 41.3% | 1.27 | +104.0% |
| `alpha_5511_xauusd_1h_kalman_efficiency_trend_18_3_0_4_3_30_so` | XAUUSD | 1h | short_only | -13.1% | -3.4% | 22.6% | -0.31 | -1.01 | 0.28 | +3.7% | 180 | 32.8% | 0.85 | +104.1% |
| `alpha_5512_xauusd_30m_gp_ema20_min2_gt05_ret_32_s_0_5_lo` | XAUUSD | 30m | long_only | +1.3% | +0.4% | 2.6% | 0.20 | 0.11 | 0.32 | +1.0% | 13 | 46.1% | 1.32 | +87.7% |
| `alpha_5513_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_thrust` | XAUUSD | 1d | long_short | -3.1% | -0.5% | 20.7% | -0.01 | -0.13 | 0.12 | +1.3% | 39 | 48.7% | 0.98 | +94.1% |
| `alpha_5514_xauusd_1h_comp_rsi_regime_donchian_b_filter_lo` | XAUUSD | 1h | long_only | -4.8% | -1.2% | 32.4% | -0.01 | -0.38 | 0.67 | +12.5% | 508 | 32.7% | 0.99 | +104.1% |
| `alpha_5515_xauusd_4h_liquidity_sweep_reversal_60_0_38_6_so` | XAUUSD | 4h | short_only | -11.9% | -2.5% | 25.5% | -0.32 | -0.23 | -0.53 | -6.0% | 157 | 42.0% | 0.83 | +104.0% |
| `alpha_5516_xauusd_1d_hurst_variance_regime_4_72_0_2_2_0_ls` | XAUUSD | 1d | long_short | +0.6% | +0.1% | 15.5% | 0.05 | 0.27 | -0.27 | -5.7% | 85 | 47.1% | 1.04 | +94.1% |
| `alpha_5517_xauusd_5m_gp_ema20_min2_mul_ret_8_vol_0_5_lo` | XAUUSD | 5m | long_only | -1.1% | -0.7% | 6.1% | -0.19 | -0.14 | -0.35 | -0.5% | 85 | 32.9% | 0.92 | +10.0% |
| `alpha_5518_xauusd_4h_kalman_efficiency_trend_28_8_0_25_3_30_so` | XAUUSD | 4h | short_only | +0.7% | +0.1% | 27.8% | 0.07 | -0.06 | 0.22 | +3.4% | 67 | 35.8% | 1.05 | +104.0% |
| `alpha_5519_xauusd_1d_asymmetric_semivariance_36_0_42_contrarian` | XAUUSD | 1d | long_only | +31.6% | +4.7% | 13.2% | 0.56 | 0.60 | 0.54 | +10.6% | 20 | 70.0% | 3.33 | +94.1% |
| `alpha_5520_xauusd_15m_gp_ema20_min2_max2_volr_12_0_3_ls` | XAUUSD | 15m | long_short | -7.1% | -2.9% | 8.0% | -1.58 | -1.91 | 0.60 | +0.0% | 85 | 45.9% | 0.46 | +59.5% |
| `alpha_5521_xauusd_1d_liquidity_sweep_reversal_40_0_38_10_so` | XAUUSD | 1d | short_only | -41.6% | -8.6% | 52.8% | -0.71 | -0.68 | -0.87 | -26.6% | 33 | 33.3% | 0.21 | +94.1% |
| `alpha_5522_xauusd_4h_comp_heiken_ma_impulse_ef_agree_lo` | XAUUSD | 4h | long_only | +29.7% | +5.4% | 19.4% | 0.57 | -0.03 | 1.48 | +32.5% | 216 | 51.4% | 1.33 | +104.0% |
| `alpha_5523_xauusd_1h_gp_ema20_min2_mul_ret_32_wi_0_3_ls` | XAUUSD | 1h | long_short | -23.5% | -6.5% | 26.0% | -1.15 | -1.28 | -1.27 | -12.9% | 103 | 42.7% | 0.56 | +104.1% |
| `alpha_5524_xauusd_4h_hurst_variance_regime_4_96_0_16_1_8_lo` | XAUUSD | 4h | long_only | -9.0% | -1.9% | 18.2% | -0.25 | -0.45 | 0.01 | -0.4% | 328 | 43.3% | 0.90 | +104.0% |
| `alpha_5525_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_thrust` | XAUUSD | 1d | long_short | +5.7% | +0.9% | 22.1% | 0.14 | 0.02 | 0.31 | +6.4% | 31 | 45.2% | 1.22 | +94.1% |
| `alpha_5526_xauusd_1h_kalman_efficiency_trend_12_5_0_4_3_30_ls` | XAUUSD | 1h | long_short | -13.8% | -3.6% | 41.8% | -0.10 | -0.74 | 0.78 | +22.4% | 588 | 34.0% | 0.96 | +104.1% |
| `alpha_5527_ethusdt_4h_gp_ema20_min2_ret_16_sub_vo_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -64.4% |
| `alpha_5528_ethusdt_30m_kalman_efficiency_trend_28_3_0_25_3_30_so` | ETHUSDT | 30m | short_only | -38.6% | -15.0% | 50.8% | -0.28 | -0.62 | 0.48 | +10.6% | 334 | 32.3% | 0.93 | -37.4% |
| `alpha_5529_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 1h | long_only | +59.7% | +12.4% | 18.1% | 0.70 | 1.00 | -0.15 | -4.6% | 344 | 45.9% | 1.26 | +16.6% |
| `alpha_5530_ethusdt_1d_gp_ema20_min2_ret_32_sub_re_0_35_so` | ETHUSDT | 1d | short_only | +233.2% | +22.2% | 50.6% | 0.75 | 0.57 | 1.17 | +86.4% | 14 | 71.4% | 3.76 | +110.9% |
| `alpha_5531_ethusdt_4h_comp_rsi_regime_liquidity_dip_in_so` | ETHUSDT | 4h | short_only | -11.9% | -2.5% | 33.2% | -0.11 | -0.19 | 0.20 | +2.1% | 82 | 48.8% | 0.94 | -64.4% |
| `alpha_5532_ethusdt_15m_kalman_efficiency_trend_12_5_0_25_3_30_ls` | ETHUSDT | 15m | long_short | -71.1% | -39.6% | 81.0% | -0.59 | -0.41 | -1.08 | -40.4% | 2,094 | 30.4% | 0.94 | -59.1% |
| `alpha_5533_ethusdt_30m_asymmetric_semivariance_24_0_22_momentum` | ETHUSDT | 30m | long_only | -12.0% | -4.2% | 60.3% | 0.17 | 0.31 | -0.22 | -17.0% | 906 | 37.8% | 1.03 | -37.4% |
| `alpha_5534_ethusdt_5m_gp_ema20_max2_min2_fundz_9_0_5_lo` | ETHUSDT | 5m | long_only | +0.9% | +0.6% | 1.4% | 0.65 | 0.77 | 0.00 | +0.0% | 2 | 50.0% | 5.03 | -43.5% |
| `alpha_5535_ethusdt_1h_comp_rsi_regime_impulse_ef_agree_so` | ETHUSDT | 1h | short_only | -66.8% | -24.1% | 67.8% | -0.80 | -1.09 | -0.17 | -10.8% | 745 | 34.0% | 0.84 | +16.6% |
| `alpha_5536_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 4h | long_short | -91.1% | -38.4% | 92.8% | -1.51 | -1.86 | -0.56 | -23.1% | 145 | 47.6% | 0.47 | -64.4% |
| `alpha_5537_ethusdt_30m_liquidity_sweep_reversal_24_0_28_6_so` | ETHUSDT | 30m | short_only | -90.4% | -54.1% | 90.5% | -2.40 | -2.24 | -3.10 | -47.7% | 1,132 | 48.6% | 0.65 | -37.4% |
| `alpha_5538_ethusdt_1h_hurst_variance_regime_3_72_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -99.6% | -74.8% | 99.7% | -3.48 | -3.46 | -3.54 | -82.8% | 2,772 | 36.5% | 0.62 | +16.6% |
| `alpha_5539_ethusdt_5m_comp_kalman_eff_vwap_volum_dip_in_lo` | ETHUSDT | 5m | long_only | -15.4% | -10.7% | 17.7% | -1.22 | -1.18 | -1.36 | -4.7% | 221 | 36.6% | 0.77 | -43.5% |
| `alpha_5540_ethusdt_15m_gp_ema20_min2_fundz_42_sub_0_3_ls` | ETHUSDT | 15m | long_short | -54.3% | -27.3% | 68.1% | -0.40 | -0.17 | -1.08 | -32.1% | 865 | 41.9% | 0.94 | -59.1% |
| `alpha_5541_ethusdt_4h_kalman_efficiency_trend_28_5_0_55_3_30_lo` | ETHUSDT | 4h | long_only | +109.7% | +16.0% | 37.0% | 0.64 | 0.67 | 0.56 | +18.6% | 53 | 41.5% | 1.69 | -64.4% |
| `alpha_5542_ethusdt_1h_kalman_efficiency_trend_40_3_0_4_3_30_so` | ETHUSDT | 1h | short_only | +45.9% | +9.9% | 31.0% | 0.47 | 0.37 | 0.67 | +22.5% | 119 | 37.8% | 1.28 | +16.6% |
| `alpha_5543_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_absor` | ETHUSDT | 30m | long_short | -53.9% | -22.7% | 61.2% | -1.08 | -1.44 | 0.05 | -0.5% | 506 | 59.3% | 0.77 | -37.4% |
| `alpha_5544_ethusdt_4h_hurst_variance_regime_3_36_0_12_1_6_so` | ETHUSDT | 4h | short_only | -89.2% | -36.0% | 91.2% | -1.42 | -1.27 | -1.73 | -58.0% | 749 | 40.3% | 0.69 | -64.4% |
| `alpha_5545_ethusdt_15m_comp_rsi_regime_impulse_ef_agree_lo` | ETHUSDT | 15m | long_only | -72.8% | -41.1% | 73.0% | -1.62 | -1.78 | -1.20 | -23.6% | 1,653 | 34.1% | 0.83 | -59.1% |
| `alpha_5546_ethusdt_30m_gp_ema20_min2_max2_volr_12_0_5_lo` | ETHUSDT | 30m | long_only | +16.9% | +5.3% | 7.8% | 0.83 | 0.75 | 1.01 | +8.0% | 6 | 66.7% | 7.02 | -37.4% |
| `alpha_5547_ethusdt_30m_asymmetric_semivariance_24_0_22_momentum` | ETHUSDT | 30m | short_only | +30.0% | +9.1% | 42.7% | 0.42 | 0.38 | 0.52 | +13.0% | 917 | 37.2% | 1.08 | -37.4% |
| `alpha_5548_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_thrust` | ETHUSDT | 1h | long_short | -53.9% | -17.6% | 58.5% | -0.36 | -0.17 | -0.78 | -34.8% | 1,443 | 40.0% | 0.95 | +16.6% |
| `alpha_5549_ethusdt_1d_gp_ema20_min2_gt10_ret_16_v_0_3_ls` | ETHUSDT | 1d | long_short | -41.2% | -8.5% | 54.2% | -0.34 | -0.41 | 0.00 | +0.0% | 3 | 33.3% | 0.10 | +110.9% |
| `alpha_5550_ethusdt_30m_liquidity_sweep_reversal_24_0_28_10_so` | ETHUSDT | 30m | short_only | -94.1% | -60.9% | 94.4% | -2.41 | -2.54 | -2.10 | -43.0% | 959 | 48.2% | 0.63 | -37.4% |
| `alpha_5551_ethusdt_15m_kalman_efficiency_trend_12_5_0_4_3_30_ls` | ETHUSDT | 15m | long_short | -18.3% | -7.9% | 53.6% | 0.12 | 0.17 | -0.04 | -8.8% | 1,703 | 31.2% | 1.01 | -59.1% |
| `alpha_5552_ethusdt_30m_hurst_variance_regime_3_48_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -98.6% | -76.0% | 98.7% | -4.02 | -4.10 | -3.88 | -74.5% | 3,203 | 39.0% | 0.66 | -37.4% |
| `alpha_5553_ethusdt_5m_comp_kalman_eff_donchian_b_filter_so` | ETHUSDT | 5m | short_only | -84.7% | -72.0% | 87.0% | -3.41 | -3.60 | -2.92 | -33.6% | 1,583 | 28.9% | 0.73 | -43.5% |
| `alpha_5554_ethusdt_1h_gp_ema20_min2_ema20_wick_4_0_3_ls` | ETHUSDT | 1h | long_short | -0.6% | -0.1% | 45.0% | 0.14 | -0.33 | 1.06 | +40.9% | 272 | 44.9% | 1.05 | +16.6% |
| `alpha_5555_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp` | ETHUSDT | 4h | long_only | -62.2% | -17.7% | 65.9% | -0.67 | -0.86 | -0.15 | -7.7% | 71 | 50.7% | 0.53 | -64.4% |
| `alpha_5556_ethusdt_30m_comp_rsi_regime_impulse_ef_agree_so` | ETHUSDT | 30m | short_only | -47.5% | -19.3% | 51.5% | -0.44 | -0.21 | -1.09 | -29.3% | 1,137 | 34.2% | 0.93 | -37.4% |
| `alpha_5557_ethusdt_1h_hurst_variance_regime_6_72_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -89.6% | -43.2% | 89.9% | -1.94 | -1.38 | -3.07 | -69.0% | 1,030 | 38.9% | 0.66 | +16.6% |
| `alpha_5558_ethusdt_4h_kalman_efficiency_trend_28_8_0_25_3_30_lo` | ETHUSDT | 4h | long_only | +84.4% | +13.0% | 38.0% | 0.51 | 0.46 | 0.64 | +26.9% | 79 | 31.6% | 1.43 | -64.4% |
| `alpha_5559_ethusdt_5m_gp_ema20_min2_mul_ret_8_wic_0_45_so` | ETHUSDT | 5m | short_only | +1.0% | +0.6% | 1.7% | 0.55 | 1.09 | -1.56 | -0.5% | 6 | 50.0% | 2.32 | -43.5% |
| `alpha_5560_ethusdt_15m_comp_rsi_regime_impulse_ef_agree_ls` | ETHUSDT | 15m | long_short | -94.8% | -69.9% | 95.0% | -2.43 | -2.39 | -2.68 | -52.9% | 3,441 | 33.8% | 0.82 | -59.1% |
| `alpha_5561_ethusdt_4h_hurst_variance_regime_3_36_0_16_1_8_so` | ETHUSDT | 4h | short_only | -81.3% | -28.5% | 85.5% | -1.26 | -1.12 | -1.58 | -46.1% | 573 | 40.7% | 0.69 | -64.4% |
| `alpha_5562_ethusdt_30m_asymmetric_semivariance_24_0_32_momentum` | ETHUSDT | 30m | long_only | +15.8% | +5.0% | 57.0% | 0.33 | 0.64 | -0.47 | -23.3% | 817 | 38.1% | 1.07 | -37.4% |
| `alpha_5563_ethusdt_1h_kalman_efficiency_trend_40_3_0_55_3_30_so` | ETHUSDT | 1h | short_only | +39.0% | +8.6% | 32.5% | 0.45 | 0.41 | 0.53 | +15.4% | 93 | 38.7% | 1.30 | +16.6% |
| `alpha_5564_ethusdt_30m_liquidity_sweep_reversal_40_0_28_16_ls` | ETHUSDT | 30m | long_short | -94.0% | -60.8% | 94.3% | -1.66 | -1.63 | -1.76 | -54.9% | 1,223 | 54.5% | 0.77 | -37.4% |
| `alpha_5565_ethusdt_1d_gp_ema20_min2_mul_eff_16_wi_0_3_ls` | ETHUSDT | 1d | long_short | -31.5% | -6.1% | 44.5% | -0.25 | -0.30 | 0.00 | +0.0% | 2 | 50.0% | 0.13 | +110.9% |
| `alpha_5566_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | ETHUSDT | 1h | long_only | +99.2% | +18.8% | 22.0% | 0.84 | 1.09 | 0.22 | +3.1% | 292 | 48.6% | 1.35 | +16.6% |
| `alpha_5567_ethusdt_4h_comp_rsi_regime_ibs_revers_dip_in_so` | ETHUSDT | 4h | short_only | -56.5% | -15.4% | 73.8% | -0.33 | -0.43 | -0.07 | -11.0% | 513 | 48.1% | 0.91 | -64.4% |
| `alpha_5568_ethusdt_15m_kalman_efficiency_trend_12_5_0_55_3_30_ls` | ETHUSDT | 15m | long_short | -25.6% | -11.3% | 52.4% | 0.03 | 0.08 | -0.13 | -10.6% | 1,456 | 31.5% | 1.00 | -59.1% |
| `alpha_5569_ethusdt_15m_gp_ema20_min2_fundz_9_neg_w_0_3_ls` | ETHUSDT | 15m | long_short | -55.5% | -28.1% | 61.2% | -0.68 | -0.57 | -1.11 | -22.8% | 1,186 | 45.5% | 0.91 | -59.1% |
| `alpha_5570_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt` | ETHUSDT | 4h | long_only | -24.4% | -5.4% | 33.7% | -0.41 | -0.32 | -0.76 | -9.9% | 42 | 50.0% | 0.66 | -64.4% |
| `alpha_5571_ethusdt_30m_hurst_variance_regime_3_48_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -96.8% | -68.3% | 97.0% | -3.64 | -3.75 | -3.46 | -67.9% | 2,515 | 37.6% | 0.66 | -37.4% |
| `alpha_5572_ethusdt_5m_comp_kalman_eff_vwap_volum_dip_in_so` | ETHUSDT | 5m | short_only | -31.4% | -22.5% | 32.1% | -3.40 | -3.00 | -4.34 | -13.5% | 164 | 30.5% | 0.45 | -43.5% |
| `alpha_5573_ethusdt_30m_kalman_efficiency_trend_40_5_0_55_3_30_ls` | ETHUSDT | 30m | long_short | -26.7% | -9.8% | 48.8% | -0.01 | 0.20 | -0.50 | -25.4% | 395 | 33.9% | 1.00 | -37.4% |
| `alpha_5574_ethusdt_1h_comp_heiken_ma_impulse_ef_agree_so` | ETHUSDT | 1h | short_only | -68.9% | -25.4% | 69.7% | -0.85 | -1.07 | -0.36 | -17.0% | 640 | 38.4% | 0.82 | +16.6% |
| `alpha_5575_ethusdt_4h_gp_ema20_min2_ema20_wick_4_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -64.4% |
| `alpha_5576_ethusdt_30m_asymmetric_semivariance_24_0_32_momentum` | ETHUSDT | 30m | short_only | -20.4% | -7.3% | 50.6% | 0.03 | -0.27 | 0.79 | +23.7% | 847 | 37.8% | 1.00 | -37.4% |
| `alpha_5577_ethusdt_1h_hurst_variance_regime_3_72_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -98.4% | -64.5% | 98.5% | -3.12 | -3.10 | -3.17 | -73.3% | 1,998 | 34.5% | 0.60 | +16.6% |
| `alpha_5578_ethusdt_30m_vwap_volume_dislocation_20_2_3_1_7_absorp` | ETHUSDT | 30m | long_only | +1.4% | +0.5% | 7.9% | 0.14 | -0.18 | 0.97 | +3.1% | 55 | 63.6% | 1.09 | -37.4% |
| `alpha_5579_ethusdt_5m_gp_ema20_min2_mul_ret_32_re_0_5_lo` | ETHUSDT | 5m | long_only | +1.1% | +0.7% | 4.1% | 0.18 | -0.40 | 0.90 | +2.6% | 40 | 45.0% | 1.10 | -43.5% |
| `alpha_5580_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.7% |
| `alpha_5581_nasdaq_4h_comp_rsi_regime_vwap_volum_dip_in_so` | NASDAQ | 4h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.5% |
| `alpha_5582_nasdaq_30m_liquidity_sweep_reversal_60_0_28_6_so` | NASDAQ | 30m | short_only | -16.4% | -22.7% | 20.8% | -2.35 | -3.75 | 1.32 | +2.6% | 194 | 38.1% | 0.60 | +6.3% |
| `alpha_5583_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust` | NASDAQ | 1h | long_short | -15.8% | -21.9% | 18.6% | -1.57 | -1.90 | -0.94 | -3.6% | 194 | 39.2% | 0.76 | +6.3% |
| `alpha_5584_nasdaq_4h_gp_ema20_min2_mul_volr_6_24_0_45_so` | NASDAQ | 4h | short_only | -10.4% | -14.6% | 14.0% | -0.86 | -1.88 | 0.27 | +0.8% | 17 | 29.4% | 0.49 | +6.5% |
| `alpha_5585_nasdaq_30m_asymmetric_semivariance_24_0_32_momentum_l` | NASDAQ | 30m | long_short | -32.7% | -43.4% | 34.2% | -2.61 | -2.63 | -2.64 | -13.7% | 451 | 27.5% | 0.71 | +6.3% |
| `alpha_5586_nasdaq_15m_kalman_efficiency_trend_12_8_0_25_3_30_so` | NASDAQ | 15m | short_only | -30.3% | -40.5% | 34.2% | -2.82 | -5.36 | 0.14 | +0.1% | 303 | 22.1% | 0.62 | +6.5% |
| `alpha_5587_nasdaq_1h_hurst_variance_regime_8_48_0_16_1_8_lo` | NASDAQ | 1h | long_only | -21.1% | -28.9% | 25.6% | -2.67 | -1.28 | -5.39 | -15.0% | 245 | 34.3% | 0.63 | +6.3% |
| `alpha_5588_nasdaq_5m_gp_ema20_min2_neg_wick_4_vo_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.4% |
| `alpha_5589_nasdaq_4h_hurst_variance_regime_8_72_0_12_1_6_ls` | NASDAQ | 4h | long_short | -28.9% | -38.7% | 32.4% | -2.84 | -3.52 | -1.64 | -6.8% | 121 | 36.4% | 0.49 | +6.5% |
| `alpha_5590_nasdaq_30m_kalman_efficiency_trend_18_8_0_55_3_30_so` | NASDAQ | 30m | short_only | -0.1% | -0.1% | 7.0% | 0.06 | -0.56 | 0.98 | +3.4% | 82 | 35.4% | 1.01 | +6.3% |
| `alpha_5591_nasdaq_15m_comp_rsi_regime_impulse_ef_agree_ls` | NASDAQ | 15m | long_short | -69.9% | -82.2% | 70.7% | -9.85 | -11.65 | -6.94 | -26.2% | 1,025 | 25.8% | 0.45 | +6.5% |
| `alpha_5592_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 4h | long_only | -1.8% | -2.5% | 6.9% | -0.31 | -0.23 | -0.45 | -1.2% | 18 | 55.6% | 0.80 | +6.5% |
| `alpha_5593_nasdaq_1h_gp_ema20_min2_sub_ret_16_vo_0_35_so` | NASDAQ | 1h | short_only | -5.6% | -8.0% | 10.4% | -0.50 | -1.14 | 0.68 | +2.1% | 38 | 47.4% | 0.80 | +6.3% |
| `alpha_5594_nasdaq_5m_comp_kalman_eff_donchian_b_filter_ls` | NASDAQ | 5m | long_short | -85.3% | -93.6% | 85.6% | -13.18 | -15.11 | -10.36 | -42.8% | 1,729 | 20.6% | 0.40 | +6.4% |
| `alpha_5595_nasdaq_30m_liquidity_sweep_reversal_60_0_28_10_so` | NASDAQ | 30m | short_only | -12.8% | -17.9% | 21.2% | -1.77 | -4.31 | 4.01 | +9.2% | 163 | 44.2% | 0.70 | +6.3% |
| `alpha_5596_nasdaq_1h_kalman_efficiency_trend_40_5_0_25_3_30_so` | NASDAQ | 1h | short_only | -12.4% | -17.3% | 15.4% | -1.29 | -1.22 | -1.44 | -5.1% | 38 | 23.7% | 0.53 | +6.3% |
| `alpha_5597_nasdaq_15m_gp_ema20_min2_ret_8_sub_ret_0_3_ls` | NASDAQ | 15m | long_short | -36.3% | -47.7% | 37.5% | -3.02 | -4.24 | -1.32 | -7.8% | 373 | 26.0% | 0.63 | +6.5% |
| `alpha_5598_nasdaq_30m_asymmetric_semivariance_24_0_32_momentum_l` | NASDAQ | 30m | long_only | -10.8% | -15.2% | 18.6% | -0.93 | 0.02 | -2.60 | -10.5% | 217 | 33.6% | 0.82 | +6.3% |
| `alpha_5599_nasdaq_1h_comp_rsi_regime_impulse_ef_agree_so` | NASDAQ | 1h | short_only | -21.2% | -29.0% | 22.3% | -2.41 | -3.90 | -0.50 | -2.3% | 137 | 32.9% | 0.59 | +6.3% |
| `alpha_5600_nasdaq_30m_hurst_variance_regime_3_48_0_2_2_0_lo` | NASDAQ | 30m | long_only | -31.0% | -41.4% | 32.9% | -4.90 | -8.03 | -2.35 | -7.9% | 409 | 29.8% | 0.46 | +6.3% |
| `alpha_5601_nasdaq_4h_kalman_efficiency_trend_12_5_0_4_3_30_lo` | NASDAQ | 4h | long_only | +9.0% | +13.2% | 6.0% | 1.06 | 2.01 | -1.31 | -3.3% | 18 | 44.4% | 1.67 | +6.5% |
| `alpha_5602_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt` | NASDAQ | 30m | long_short | -8.4% | -11.9% | 9.2% | -2.85 | -2.77 | -3.05 | -3.4% | 22 | 22.7% | 0.12 | +6.3% |
| `alpha_5603_nasdaq_1d_gp_ema20_min2_ret_16_sub_vo_0_35_so` | NASDAQ | 1d | short_only | +1.1% | +1.5% | 13.7% | 0.17 | -1.29 | 1.71 | +9.5% | 2 | 50.0% | 1.23 | +6.7% |
| `alpha_5604_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust` | NASDAQ | 1h | long_short | -21.4% | -29.3% | 24.8% | -1.97 | -1.95 | -2.04 | -8.6% | 165 | 41.2% | 0.69 | +6.3% |
| `alpha_5605_nasdaq_4h_hurst_variance_regime_8_72_0_16_1_8_ls` | NASDAQ | 4h | long_short | -26.9% | -36.3% | 30.4% | -2.79 | -3.50 | -1.68 | -6.9% | 109 | 36.7% | 0.47 | +6.5% |
| `alpha_5606_nasdaq_5m_comp_kalman_eff_donchian_b_filter_lo` | NASDAQ | 5m | long_only | -61.8% | -74.9% | 62.9% | -9.24 | -10.15 | -7.71 | -24.5% | 906 | 20.8% | 0.40 | +6.4% |
| `alpha_5607_nasdaq_15m_kalman_efficiency_trend_12_8_0_4_3_30_so` | NASDAQ | 15m | short_only | -32.1% | -42.7% | 34.1% | -3.11 | -5.20 | -0.62 | -3.6% | 268 | 21.3% | 0.59 | +6.5% |
| `alpha_5608_nasdaq_30m_gp_ema20_min2_gt05_volr_8_3_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.3% |
| `alpha_5609_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 4h | long_short | -8.7% | -12.3% | 10.6% | -1.44 | -2.31 | -0.23 | -0.7% | 34 | 41.2% | 0.50 | +6.5% |
| `alpha_5610_nasdaq_1h_hurst_variance_regime_8_48_0_2_2_0_lo` | NASDAQ | 1h | long_only | -22.3% | -30.4% | 26.4% | -3.05 | -1.50 | -6.06 | -15.7% | 223 | 32.3% | 0.57 | +6.3% |
| `alpha_5611_nasdaq_30m_comp_rsi_regime_vwap_volum_dip_in_so` | NASDAQ | 30m | short_only | -1.1% | -1.6% | 1.2% | -1.28 | -0.52 | -2.19 | -1.0% | 3 | 33.3% | 0.14 | +6.3% |
| `alpha_5612_nasdaq_30m_liquidity_sweep_reversal_60_0_28_16_so` | NASDAQ | 30m | short_only | -13.3% | -18.6% | 18.6% | -1.55 | -3.46 | 1.69 | +5.3% | 139 | 47.5% | 0.70 | +6.3% |
| `alpha_5613_nasdaq_5m_gp_ema20_min2_fundz_9_tanh_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.4% |
| `alpha_5614_nasdaq_15m_comp_heiken_ma_impulse_ef_agree_ls` | NASDAQ | 15m | long_short | -63.4% | -76.4% | 64.3% | -7.70 | -9.12 | -5.11 | -20.5% | 872 | 27.8% | 0.47 | +6.5% |
| `alpha_5615_nasdaq_30m_asymmetric_semivariance_24_0_32_momentum_s` | NASDAQ | 30m | short_only | -25.6% | -34.7% | 27.1% | -2.42 | -4.05 | -0.43 | -2.6% | 200 | 28.5% | 0.61 | +6.3% |
| `alpha_5616_nasdaq_4h_kalman_efficiency_trend_12_5_0_55_3_30_lo` | NASDAQ | 4h | long_only | +4.3% | +6.3% | 7.6% | 0.59 | 1.73 | -1.99 | -4.8% | 16 | 43.8% | 1.39 | +6.5% |
| `alpha_5617_nasdaq_1d_gp_ema20_min2_mul_eff_16_ef_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.7% |
| `alpha_5618_nasdaq_1h_kalman_efficiency_trend_40_5_0_4_3_30_so` | NASDAQ | 1h | short_only | -16.8% | -23.3% | 17.1% | -1.94 | -1.80 | -2.24 | -7.8% | 34 | 23.5% | 0.36 | +6.3% |
| `alpha_5619_nasdaq_4h_comp_heiken_ma_liquidity_dip_in_ls` | NASDAQ | 4h | long_short | +8.3% | +12.2% | 5.3% | 1.12 | 1.37 | 1.28 | +4.6% | 18 | 61.1% | 3.24 | +6.5% |
| `alpha_5620_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust` | NASDAQ | 1h | long_only | -14.9% | -20.7% | 16.3% | -2.19 | -1.37 | -3.66 | -9.4% | 109 | 36.7% | 0.58 | +6.3% |
| `alpha_5621_nasdaq_15m_gp_ema20_min2_fundz_9_neg_v_0_35_so` | NASDAQ | 15m | short_only | -24.1% | -32.7% | 31.2% | -2.32 | -4.44 | 1.25 | +4.9% | 211 | 38.4% | 0.65 | +6.5% |
| `alpha_5622_nasdaq_30m_hurst_variance_regime_3_72_0_12_1_6_lo` | NASDAQ | 30m | long_only | -52.5% | -65.8% | 52.9% | -8.23 | -10.04 | -6.95 | -23.7% | 667 | 29.5% | 0.39 | +6.3% |
| `alpha_5623_nasdaq_15m_kalman_efficiency_trend_12_3_0_25_3_30_ls` | NASDAQ | 15m | long_short | -53.1% | -66.3% | 54.7% | -4.82 | -6.35 | -2.20 | -11.9% | 635 | 23.9% | 0.58 | +6.5% |
| `alpha_5624_nasdaq_30m_liquidity_sweep_reversal_60_0_38_6_so` | NASDAQ | 30m | short_only | -14.7% | -20.4% | 17.9% | -2.30 | -3.29 | 0.40 | +0.6% | 173 | 38.7% | 0.60 | +6.3% |
| `alpha_5625_nasdaq_4h_hurst_variance_regime_8_72_0_2_2_0_ls` | NASDAQ | 4h | long_short | -22.1% | -30.2% | 25.9% | -2.33 | -2.84 | -1.55 | -6.1% | 90 | 35.6% | 0.48 | +6.5% |
| `alpha_5626_nasdaq_1h_comp_heiken_ma_impulse_ef_agree_so` | NASDAQ | 1h | short_only | -21.2% | -29.0% | 22.3% | -2.52 | -3.78 | -0.71 | -2.8% | 119 | 32.8% | 0.55 | +6.3% |
| `alpha_5627_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 4h | long_only | -2.4% | -3.4% | 10.3% | -0.33 | 0.11 | -0.85 | -2.6% | 16 | 56.2% | 0.86 | +6.5% |
| `alpha_5628_nasdaq_5m_gp_sub_ema20_ret_4_max2_min_0_5_lo` | NASDAQ | 5m | long_only | -3.2% | -4.6% | 3.2% | -3.96 | -3.90 | -4.08 | -1.0% | 41 | 12.2% | 0.24 | +6.4% |
| `alpha_5629_nasdaq_30m_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 30m | long_short | -46.9% | -59.7% | 53.5% | -4.34 | -5.37 | -2.57 | -12.7% | 530 | 47.5% | 0.60 | +6.3% |
| `alpha_5630_nasdaq_5m_comp_kalman_eff_donchian_b_filter_so` | NASDAQ | 5m | short_only | -61.4% | -74.6% | 61.7% | -9.30 | -11.17 | -6.93 | -24.2% | 823 | 20.4% | 0.41 | +6.4% |
| `alpha_5631_nasdaq_1h_hurst_variance_regime_8_72_0_12_1_6_lo` | NASDAQ | 1h | long_only | -23.8% | -32.3% | 25.8% | -2.96 | -1.89 | -5.04 | -14.7% | 243 | 32.5% | 0.59 | +6.3% |
| `alpha_5632_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_absorp` | NASDAQ | 30m | long_short | -15.7% | -21.8% | 18.7% | -2.29 | -2.79 | -1.17 | -2.7% | 315 | 43.5% | 0.72 | +6.3% |
| `alpha_5633_nasdaq_4h_gp_ema20_min2_sub_volr_12_4_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.5% |
| `alpha_5634_nasdaq_30m_kalman_efficiency_trend_28_3_0_25_3_30_so` | NASDAQ | 30m | short_only | -5.2% | -7.4% | 13.8% | -0.48 | -1.89 | 1.43 | +5.4% | 76 | 36.8% | 0.84 | +6.3% |
| `alpha_5635_nasdaq_15m_comp_rsi_regime_vwap_volum_dip_in_ls` | NASDAQ | 15m | long_short | -0.8% | -1.2% | 1.3% | -1.61 | 0.45 | -3.60 | -0.9% | 6 | 16.7% | 0.23 | +6.5% |
| `alpha_5636_nasdaq_1d_gp_ema20_min2_diff4_wick_1_0_35_so` | NASDAQ | 1d | short_only | +11.0% | +16.2% | 9.2% | 0.97 | -0.28 | 2.30 | +12.8% | 2 | 50.0% | 7.92 | +6.7% |
| `alpha_5637_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 1h | long_short | -8.1% | -11.4% | 11.2% | -1.04 | -1.36 | -0.39 | -1.1% | 117 | 47.0% | 0.81 | +6.3% |
| `alpha_5638_nasdaq_4h_kalman_efficiency_trend_12_8_0_25_3_30_lo` | NASDAQ | 4h | long_only | -1.7% | -2.4% | 14.3% | -0.10 | 1.22 | -2.73 | -8.8% | 22 | 31.8% | 0.96 | +6.5% |
| `alpha_5639_nasdaq_30m_liquidity_sweep_reversal_60_0_38_10_so` | NASDAQ | 30m | short_only | -11.2% | -15.7% | 18.2% | -1.61 | -3.57 | 2.70 | +6.0% | 147 | 42.9% | 0.70 | +6.3% |
| `alpha_5640_xauusd_1d_kalman_efficiency_trend_28_8_0_25_3_30_lo` | XAUUSD | 1d | long_only | +53.8% | +7.4% | 21.9% | 0.59 | 0.31 | 0.98 | +37.5% | 17 | 47.1% | 2.82 | +92.3% |
| `alpha_5641_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 4h | long_only | +16.8% | +3.2% | 5.8% | 0.59 | 0.84 | 0.30 | +2.9% | 97 | 68.0% | 1.50 | +102.1% |
| `alpha_5642_xauusd_1d_gp_ema20_min2_ema8_ret_16_s_0_3_ls` | XAUUSD | 1d | long_short | -8.5% | -1.5% | 28.8% | -0.10 | -0.50 | 0.42 | +9.1% | 20 | 30.0% | 0.82 | +92.3% |
| `alpha_5643_xauusd_4h_asymmetric_semivariance_60_0_42_momentum_lo` | XAUUSD | 4h | long_only | +25.9% | +4.7% | 12.0% | 0.50 | 0.46 | 0.58 | +11.0% | 51 | 45.1% | 1.59 | +102.1% |
| `alpha_5644_xauusd_1h_comp_rsi_regime_impulse_ef_agree_ls` | XAUUSD | 1h | long_short | -70.8% | -26.5% | 71.1% | -1.79 | -2.25 | -1.19 | -28.0% | 1,322 | 33.8% | 0.68 | +102.3% |
| `alpha_5645_xauusd_4h_kalman_efficiency_trend_28_8_0_4_3_30_so` | XAUUSD | 4h | short_only | -6.8% | -1.4% | 27.6% | -0.08 | -0.06 | -0.11 | -4.3% | 61 | 31.1% | 0.91 | +102.1% |
| `alpha_5646_xauusd_30m_gp_ema20_min2_ltm05_volr_12_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +86.0% |
| `alpha_5647_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | XAUUSD | 1d | long_short | -7.2% | -1.2% | 16.8% | -0.16 | -0.44 | 0.06 | +0.1% | 22 | 45.5% | 0.75 | +92.3% |
| `alpha_5648_xauusd_4h_liquidity_sweep_reversal_60_0_38_10_so` | XAUUSD | 4h | short_only | -19.5% | -4.3% | 31.2% | -0.44 | -0.21 | -0.83 | -14.0% | 133 | 42.9% | 0.75 | +102.1% |
| `alpha_5649_xauusd_1d_hurst_variance_regime_4_96_0_12_1_6_ls` | XAUUSD | 1d | long_short | -26.0% | -4.9% | 33.0% | -0.41 | -0.76 | 0.09 | +0.5% | 130 | 43.9% | 0.78 | +92.3% |
| `alpha_5650_xauusd_5m_gp_ema20_min2_gt05_wick_1_s_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.0% |
| `alpha_5651_xauusd_1h_kalman_efficiency_trend_18_3_0_55_3_30_so` | XAUUSD | 1h | short_only | -8.3% | -2.1% | 14.7% | -0.21 | -0.87 | 0.42 | +5.8% | 137 | 35.8% | 0.88 | +102.3% |
| `alpha_5652_xauusd_1d_comp_heiken_ma_vwap_volum_filter_lo` | XAUUSD | 1d | long_only | +30.9% | +4.6% | 12.1% | 0.48 | 0.64 | 0.35 | +7.9% | 49 | 55.1% | 1.66 | +92.3% |
| `alpha_5653_xauusd_15m_gp_ema20_min2_sub_ret_8_wic_0_35_so` | XAUUSD | 15m | short_only | -14.6% | -6.2% | 35.2% | -0.32 | -0.84 | 0.77 | +9.0% | 549 | 27.1% | 0.92 | +58.0% |
| `alpha_5654_xauusd_4h_comp_rsi_regime_vwap_volum_dip_in_lo` | XAUUSD | 4h | long_only | -0.5% | -0.1% | 0.5% | -0.48 | 0.00 | -0.87 | -0.5% | 1 | 0.0% | 0.00 | +102.1% |
| `alpha_5655_xauusd_1d_asymmetric_semivariance_60_0_22_contrarian` | XAUUSD | 1d | long_only | -10.9% | -1.9% | 30.6% | -0.09 | 0.11 | -0.33 | -13.1% | 15 | 40.0% | 0.72 | +92.3% |
| `alpha_5656_xauusd_4h_hurst_variance_regime_3_96_0_12_1_6_ls` | XAUUSD | 4h | long_short | -46.3% | -11.7% | 48.0% | -1.12 | -1.08 | -1.26 | -24.8% | 911 | 42.4% | 0.76 | +102.1% |
| `alpha_5657_xauusd_1d_liquidity_sweep_reversal_40_0_38_16_so` | XAUUSD | 1d | short_only | -58.1% | -13.5% | 62.0% | -1.00 | -0.89 | -1.29 | -40.1% | 27 | 14.8% | 0.12 | +92.3% |
| `alpha_5658_xauusd_1h_gp_ema20_min2_ret_32_sub_re_0_3_ls` | XAUUSD | 1h | long_short | +10.3% | +2.5% | 18.7% | 0.25 | -0.40 | 0.94 | +22.8% | 337 | 41.8% | 1.09 | +102.3% |
| `alpha_5659_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 4h | long_only | +17.4% | +3.3% | 11.6% | 0.53 | 0.36 | 0.82 | +10.1% | 91 | 52.8% | 1.41 | +102.1% |
| `alpha_5660_xauusd_1h_kalman_efficiency_trend_12_5_0_55_3_30_ls` | XAUUSD | 1h | long_short | -15.9% | -4.3% | 39.5% | -0.16 | -0.72 | 0.58 | +14.4% | 513 | 34.3% | 0.95 | +102.3% |
| `alpha_5661_xauusd_4h_asymmetric_semivariance_36_0_42_momentum_so` | XAUUSD | 4h | short_only | -16.8% | -3.6% | 40.4% | -0.31 | -0.66 | 0.23 | +3.2% | 82 | 43.9% | 0.78 | +102.1% |
| `alpha_5662_ethusdt_4h_gp_ema20_min2_sub_ret_8_fun_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -64.4% |
| `alpha_5663_ethusdt_30m_kalman_efficiency_trend_28_3_0_4_3_30_so` | ETHUSDT | 30m | short_only | -20.9% | -7.5% | 48.0% | -0.09 | -0.30 | 0.37 | +6.4% | 243 | 35.0% | 0.98 | -37.4% |
| `alpha_5664_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 1h | long_only | +84.5% | +16.6% | 14.7% | 1.19 | 1.56 | 0.40 | +5.8% | 222 | 49.5% | 1.61 | +16.6% |
| `alpha_5665_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_35_so` | ETHUSDT | 1d | short_only | -86.7% | -28.5% | 93.0% | -0.12 | -0.03 | -0.37 | -55.8% | 28 | 53.6% | 0.85 | +110.9% |
| `alpha_5666_ethusdt_4h_comp_hurst_vari_liquidity_dip_in_so` | ETHUSDT | 4h | short_only | -59.7% | -16.7% | 74.3% | -0.48 | -0.14 | -1.31 | -46.0% | 175 | 51.4% | 0.82 | -64.4% |
| `alpha_5667_ethusdt_15m_kalman_efficiency_trend_12_8_0_25_3_30_ls` | ETHUSDT | 15m | long_short | -61.0% | -31.8% | 75.5% | -0.33 | -0.10 | -0.95 | -38.2% | 2,086 | 31.8% | 0.96 | -59.1% |
| `alpha_5668_ethusdt_30m_asymmetric_semivariance_24_0_42_momentum` | ETHUSDT | 30m | long_only | +42.9% | +12.6% | 46.1% | 0.49 | 0.69 | -0.08 | -8.1% | 730 | 38.4% | 1.11 | -37.4% |
| `alpha_5669_ethusdt_5m_comp_kalman_eff_donchian_b_filter_ls` | ETHUSDT | 5m | long_short | -97.5% | -91.8% | 97.7% | -4.70 | -4.93 | -4.14 | -59.9% | 3,218 | 28.6% | 0.72 | -43.5% |
| `alpha_5670_ethusdt_30m_liquidity_sweep_reversal_24_0_28_16_so` | ETHUSDT | 30m | short_only | -89.5% | -52.7% | 90.2% | -1.50 | -1.61 | -1.18 | -33.2% | 802 | 51.4% | 0.73 | -37.4% |
| `alpha_5671_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt` | ETHUSDT | 4h | long_only | -36.5% | -8.7% | 44.5% | -0.37 | -0.32 | -0.59 | -11.7% | 40 | 45.0% | 0.58 | -64.4% |
| `alpha_5672_ethusdt_1h_gp_ema20_min2_add_volr_12_4_0_3_ls` | ETHUSDT | 1h | long_short | -3.2% | -0.8% | 37.8% | 0.14 | -0.18 | 0.77 | +30.1% | 235 | 41.3% | 1.05 | +16.6% |
| `alpha_5673_ethusdt_1h_hurst_variance_regime_6_96_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -88.6% | -41.9% | 89.0% | -1.49 | -1.15 | -2.23 | -63.4% | 1,434 | 41.7% | 0.76 | +16.6% |
| `alpha_5674_ethusdt_5m_gp_ema20_min2_gt05_ret_8_wi_0_45_so` | ETHUSDT | 5m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -43.5% |
| `alpha_5675_ethusdt_15m_comp_rsi_regime_vwap_volum_filter_ls` | ETHUSDT | 15m | long_short | -95.1% | -70.6% | 95.4% | -2.54 | -2.51 | -2.64 | -56.3% | 3,816 | 36.8% | 0.83 | -59.1% |
| `alpha_5676_ethusdt_4h_kalman_efficiency_trend_28_8_0_4_3_30_lo` | ETHUSDT | 4h | long_only | +139.0% | +19.1% | 36.9% | 0.66 | 0.75 | 0.39 | +11.6% | 66 | 33.3% | 1.62 | -64.4% |
| `alpha_5677_ethusdt_1h_kalman_efficiency_trend_40_5_0_25_3_30_so` | ETHUSDT | 1h | short_only | -32.1% | -9.2% | 50.0% | -0.11 | -0.42 | 0.48 | +14.4% | 192 | 31.2% | 0.95 | +16.6% |
| `alpha_5678_ethusdt_30m_vwap_volume_dislocation_20_2_3_1_7_absorp` | ETHUSDT | 30m | long_short | -3.4% | -1.2% | 14.7% | -0.15 | -0.29 | 0.33 | +1.3% | 102 | 57.8% | 0.93 | -37.4% |
| `alpha_5679_ethusdt_4h_hurst_variance_regime_3_36_0_2_2_0_so` | ETHUSDT | 4h | short_only | -70.4% | -21.7% | 76.9% | -1.11 | -0.93 | -1.51 | -40.1% | 446 | 39.0% | 0.70 | -64.4% |
| `alpha_5680_ethusdt_15m_gp_ema20_min2_add_wick_12_w_0_35_so` | ETHUSDT | 15m | short_only | -17.2% | -7.4% | 42.7% | -0.10 | 0.13 | -0.98 | -15.1% | 322 | 41.0% | 0.98 | -59.1% |
| `alpha_5681_ethusdt_1h_comp_heiken_ma_ibs_revers_dip_in_lo` | ETHUSDT | 1h | long_only | -68.2% | -24.9% | 75.6% | -0.94 | 0.07 | -3.55 | -66.6% | 1,912 | 52.0% | 0.87 | +16.6% |
| `alpha_5682_ethusdt_30m_asymmetric_semivariance_24_0_42_momentum` | ETHUSDT | 30m | short_only | -32.7% | -12.3% | 53.2% | -0.15 | -0.38 | 0.47 | +9.8% | 738 | 37.8% | 0.97 | -37.4% |
| `alpha_5683_ethusdt_30m_hurst_variance_regime_3_48_0_16_1_8_ls` | ETHUSDT | 30m | long_short | -99.8% | -87.8% | 99.8% | -4.98 | -5.19 | -4.52 | -83.1% | 5,080 | 38.1% | 0.68 | -37.4% |
| `alpha_5684_ethusdt_1d_gp_ema20_min2_ema20_wick_12_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +110.9% |
| `alpha_5685_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 1h | long_only | +101.5% | +19.2% | 23.8% | 1.00 | 1.32 | 0.31 | +5.3% | 194 | 47.9% | 1.59 | +16.6% |
| `alpha_5686_ethusdt_30m_liquidity_sweep_reversal_40_0_28_16_lo` | ETHUSDT | 30m | long_only | -50.0% | -20.6% | 59.5% | -0.49 | -0.33 | -0.87 | -28.0% | 603 | 56.0% | 0.90 | -37.4% |
| `alpha_5687_ethusdt_15m_kalman_efficiency_trend_12_5_0_55_3_30_so` | ETHUSDT | 15m | short_only | +30.5% | +11.4% | 38.7% | 0.47 | 0.58 | 0.15 | +0.2% | 704 | 33.8% | 1.09 | -59.1% |
| `alpha_5688_ethusdt_5m_comp_kalman_eff_vwap_volum_dip_in_ls` | ETHUSDT | 5m | long_short | -42.0% | -30.8% | 43.7% | -3.06 | -2.70 | -4.11 | -17.5% | 385 | 34.0% | 0.61 | -43.5% |
| `alpha_5689_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 4h | long_short | -57.2% | -15.6% | 59.5% | -0.95 | -1.01 | -0.80 | -14.2% | 88 | 39.8% | 0.52 | -64.4% |
| `alpha_5690_ethusdt_30m_gp_ema20_add_max2_fundz_42_0_5_lo` | ETHUSDT | 30m | long_only | -42.5% | -16.8% | 63.1% | -0.32 | 0.31 | -1.78 | -47.8% | 437 | 50.3% | 0.92 | -37.4% |
| `alpha_5691_ethusdt_4h_hurst_variance_regime_3_48_0_12_1_6_so` | ETHUSDT | 4h | short_only | -88.3% | -34.9% | 90.3% | -1.37 | -1.18 | -1.78 | -60.0% | 697 | 39.9% | 0.69 | -64.4% |
| `alpha_5692_ethusdt_30m_comp_rsi_regime_vwap_volum_dip_in_so` | ETHUSDT | 30m | short_only | -3.0% | -1.0% | 4.1% | -0.80 | -0.98 | -1.05 | -2.1% | 5 | 20.0% | 0.18 | -37.4% |
| `alpha_5693_ethusdt_5m_gp_ema20_min2_fundz_9_ret_3_0_5_lo` | ETHUSDT | 5m | long_only | -2.8% | -1.9% | 6.4% | -0.81 | -0.62 | -1.24 | -1.3% | 14 | 35.7% | 0.48 | -43.5% |
| `alpha_5694_ethusdt_1h_kalman_efficiency_trend_40_5_0_4_3_30_so` | ETHUSDT | 1h | short_only | +28.6% | +6.5% | 30.9% | 0.36 | 0.28 | 0.49 | +14.7% | 141 | 36.2% | 1.19 | +16.6% |
| `alpha_5695_ethusdt_15m_comp_heiken_ma_impulse_ef_agree_ls` | ETHUSDT | 15m | long_short | -88.6% | -58.7% | 89.6% | -1.78 | -1.77 | -1.87 | -41.0% | 2,980 | 37.4% | 0.86 | -59.1% |
| `alpha_5696_ethusdt_1h_hurst_variance_regime_6_96_0_16_1_8_lo` | ETHUSDT | 1h | long_only | -87.6% | -40.7% | 88.0% | -1.61 | -0.95 | -3.05 | -69.9% | 1,174 | 39.5% | 0.72 | +16.6% |
| `alpha_5697_ethusdt_4h_kalman_efficiency_trend_28_8_0_55_3_30_lo` | ETHUSDT | 4h | long_only | +93.8% | +14.2% | 39.6% | 0.55 | 0.59 | 0.46 | +14.6% | 58 | 36.2% | 1.53 | -64.4% |
| `alpha_5698_ethusdt_30m_asymmetric_semivariance_36_0_22_momentum` | ETHUSDT | 30m | short_only | -30.1% | -11.2% | 63.5% | -0.06 | -0.44 | 0.92 | +30.4% | 650 | 36.8% | 0.98 | -37.4% |
| `alpha_5699_ethusdt_30m_liquidity_sweep_reversal_40_0_38_6_ls` | ETHUSDT | 30m | long_short | -88.7% | -51.5% | 88.9% | -1.93 | -1.78 | -2.30 | -52.0% | 1,501 | 51.8% | 0.76 | -37.4% |
| `alpha_5700_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_3_ls` | ETHUSDT | 1d | long_short | +2.9% | +0.5% | 28.2% | 0.14 | 0.23 | -0.18 | -7.5% | 5 | 60.0% | 1.31 | +110.9% |
| `alpha_5701_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_thrust` | ETHUSDT | 1h | long_short | -42.5% | -12.9% | 52.6% | -0.13 | 0.12 | -0.71 | -37.0% | 1,251 | 39.1% | 0.98 | +16.6% |
| `alpha_5702_ethusdt_4h_comp_hurst_vari_ibs_revers_dip_in_so` | ETHUSDT | 4h | short_only | -77.6% | -25.9% | 80.8% | -0.96 | -1.05 | -0.75 | -30.0% | 393 | 48.4% | 0.72 | -64.4% |
| `alpha_5703_ethusdt_15m_gp_ema20_min2_ema8_ret_32_s_0_35_so` | ETHUSDT | 15m | short_only | +24.7% | +9.4% | 42.5% | 0.42 | 0.55 | 0.04 | -3.2% | 521 | 35.3% | 1.10 | -59.1% |
| `alpha_5704_ethusdt_15m_kalman_efficiency_trend_12_3_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -53.2% | -26.6% | 60.6% | -0.60 | -0.50 | -0.86 | -23.5% | 992 | 29.8% | 0.90 | -59.1% |
| `alpha_5705_ethusdt_30m_vwap_volume_dislocation_20_2_3_1_7_absorp` | ETHUSDT | 30m | long_only | -4.0% | -1.3% | 14.3% | -0.25 | -0.44 | 0.15 | +0.6% | 55 | 61.8% | 0.87 | -37.4% |
| `alpha_5706_nasdaq_4h_gp_ema20_min2_gt05_ret_32_m_0_45_so` | NASDAQ | 4h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.5% |
| `alpha_5707_nasdaq_30m_liquidity_sweep_reversal_60_0_38_16_so` | NASDAQ | 30m | short_only | -9.1% | -12.8% | 15.5% | -1.16 | -2.96 | 2.68 | +6.7% | 124 | 46.8% | 0.75 | +6.3% |
| `alpha_5708_nasdaq_1d_gp_ema20_min2_gt05_wick_1_l_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.7% |
| `alpha_5709_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 1h | long_short | -9.1% | -12.8% | 12.0% | -0.99 | -1.18 | -0.66 | -2.3% | 104 | 48.1% | 0.80 | +6.3% |
| `alpha_5710_nasdaq_4h_comp_kalman_eff_liquidity_dip_in_so` | NASDAQ | 4h | short_only | +3.7% | +5.4% | 4.7% | 0.60 | -0.09 | 1.11 | +3.8% | 5 | 60.0% | 6.05 | +6.5% |
| `alpha_5711_nasdaq_30m_asymmetric_semivariance_24_0_42_momentum_l` | NASDAQ | 30m | long_short | -36.5% | -48.0% | 37.0% | -3.16 | -2.69 | -4.09 | -19.0% | 385 | 27.5% | 0.63 | +6.3% |
| `alpha_5712_nasdaq_15m_kalman_efficiency_trend_12_8_0_55_3_30_so` | NASDAQ | 15m | short_only | -28.1% | -37.8% | 30.0% | -2.81 | -4.68 | -0.35 | -2.1% | 233 | 22.8% | 0.60 | +6.5% |
| `alpha_5713_nasdaq_1h_hurst_variance_regime_8_72_0_16_1_8_lo` | NASDAQ | 1h | long_only | -20.9% | -28.7% | 23.6% | -2.70 | -1.56 | -4.81 | -13.8% | 216 | 32.9% | 0.60 | +6.3% |
| `alpha_5714_nasdaq_5m_gp_ema20_min2_neg_wick_12_v_0_45_so` | NASDAQ | 5m | short_only | -7.1% | -10.1% | 8.0% | -4.86 | -6.99 | -1.84 | -1.1% | 70 | 22.9% | 0.26 | +6.4% |
| `alpha_5715_nasdaq_4h_hurst_variance_regime_8_96_0_12_1_6_ls` | NASDAQ | 4h | long_short | -29.0% | -38.9% | 30.8% | -2.70 | -3.13 | -1.78 | -7.1% | 111 | 36.0% | 0.50 | +6.5% |
| `alpha_5716_nasdaq_30m_kalman_efficiency_trend_28_3_0_4_3_30_so` | NASDAQ | 30m | short_only | -7.7% | -10.8% | 12.5% | -0.84 | -1.70 | 0.30 | +0.8% | 63 | 34.9% | 0.74 | +6.3% |
| `alpha_5717_nasdaq_15m_comp_rsi_regime_impulse_ef_agree_lo` | NASDAQ | 15m | long_only | -47.0% | -59.8% | 48.3% | -8.02 | -8.46 | -7.26 | -17.7% | 532 | 26.7% | 0.43 | +6.5% |
| `alpha_5718_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 4h | long_short | -9.1% | -12.8% | 13.5% | -1.25 | -1.77 | -0.55 | -1.8% | 29 | 37.9% | 0.61 | +6.5% |
| `alpha_5719_nasdaq_1h_gp_ema20_min2_add_volr_12_4_0_3_ls` | NASDAQ | 1h | long_short | -7.1% | -10.1% | 11.2% | -0.59 | -1.20 | 0.56 | +1.8% | 71 | 39.4% | 0.84 | +6.3% |
| `alpha_5720_nasdaq_5m_comp_kalman_eff_impulse_ef_agree_lo` | NASDAQ | 5m | long_only | -70.3% | -82.5% | 70.8% | -18.85 | -21.05 | -15.71 | -31.1% | 1,010 | 17.0% | 0.20 | +6.4% |
| `alpha_5721_nasdaq_1h_kalman_efficiency_trend_40_5_0_55_3_30_so` | NASDAQ | 1h | short_only | -19.7% | -27.1% | 21.0% | -2.45 | -2.15 | -3.05 | -9.8% | 29 | 24.1% | 0.27 | +6.3% |
| `alpha_5722_nasdaq_30m_liquidity_sweep_reversal_24_0_38_6_lo` | NASDAQ | 30m | long_only | -8.2% | -11.6% | 15.6% | -1.10 | -0.13 | -2.67 | -7.5% | 214 | 42.5% | 0.82 | +6.3% |
| `alpha_5723_nasdaq_15m_gp_ema20_min2_max2_volr_12_0_35_so` | NASDAQ | 15m | short_only | -9.6% | -13.5% | 10.0% | -3.00 | -2.87 | -3.31 | -4.0% | 43 | 30.2% | 0.27 | +6.5% |
| `alpha_5724_nasdaq_30m_asymmetric_semivariance_36_0_22_momentum_l` | NASDAQ | 30m | long_short | -22.7% | -30.9% | 24.1% | -1.57 | -1.29 | -2.07 | -12.3% | 361 | 31.6% | 0.80 | +6.3% |
| `alpha_5725_nasdaq_30m_hurst_variance_regime_3_72_0_16_1_8_lo` | NASDAQ | 30m | long_only | -41.9% | -54.2% | 42.2% | -6.56 | -7.21 | -6.21 | -18.9% | 499 | 27.7% | 0.39 | +6.3% |
| `alpha_5726_nasdaq_1h_comp_rsi_regime_vwap_volum_dip_in_so` | NASDAQ | 1h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.3% |
| `alpha_5727_nasdaq_4h_kalman_efficiency_trend_12_8_0_4_3_30_lo` | NASDAQ | 4h | long_only | -3.7% | -5.3% | 15.5% | -0.31 | 0.84 | -2.72 | -8.5% | 21 | 28.6% | 0.88 | +6.5% |
| `alpha_5728_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_absorp` | NASDAQ | 30m | long_short | -19.6% | -27.0% | 21.8% | -2.28 | -2.00 | -2.82 | -9.6% | 290 | 50.0% | 0.72 | +6.3% |
| `alpha_5729_nasdaq_1d_gp_ema20_min2_mul_fundz_21_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.7% |
| `alpha_5730_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | NASDAQ | 1h | long_short | +0.3% | +0.4% | 7.3% | 0.09 | -0.91 | 3.14 | +4.6% | 71 | 46.5% | 1.03 | +6.3% |
| `alpha_5731_nasdaq_4h_hurst_variance_regime_8_96_0_16_1_8_ls` | NASDAQ | 4h | long_short | -25.5% | -34.5% | 27.8% | -2.47 | -2.79 | -1.91 | -7.7% | 104 | 38.5% | 0.51 | +6.5% |
| `alpha_5732_nasdaq_5m_comp_kalman_eff_vwap_volum_filter_lo` | NASDAQ | 5m | long_only | -74.6% | -86.0% | 74.8% | -19.84 | -20.92 | -18.78 | -37.6% | 1,259 | 18.2% | 0.21 | +6.4% |
| `alpha_5733_nasdaq_15m_kalman_efficiency_trend_18_3_0_25_3_30_so` | NASDAQ | 15m | short_only | -25.1% | -34.0% | 30.2% | -2.55 | -5.56 | 1.00 | +4.2% | 220 | 22.3% | 0.63 | +6.5% |
| `alpha_5734_nasdaq_30m_gp_ema20_min2_add_fundz_9_w_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.3% |
| `alpha_5735_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 4h | long_short | -5.3% | -7.6% | 7.0% | -1.55 | -2.99 | 1.47 | +1.6% | 14 | 28.6% | 0.35 | +6.5% |
| `alpha_5736_nasdaq_1h_hurst_variance_regime_8_72_0_2_2_0_lo` | NASDAQ | 1h | long_only | -21.0% | -28.7% | 22.0% | -3.00 | -1.76 | -5.14 | -14.1% | 192 | 30.2% | 0.56 | +6.3% |
| `alpha_5737_nasdaq_30m_comp_rsi_regime_vwap_volum_filter_so` | NASDAQ | 30m | short_only | -28.5% | -38.3% | 29.4% | -3.59 | -5.60 | -0.99 | -3.9% | 251 | 30.3% | 0.59 | +6.3% |
| `alpha_5738_nasdaq_5m_gp_ema20_min2_sub_ret_8_vol_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.4% |
| `alpha_5739_nasdaq_30m_liquidity_sweep_reversal_40_0_38_16_ls` | NASDAQ | 30m | long_short | -28.7% | -38.5% | 32.9% | -2.84 | -2.96 | -2.62 | -10.0% | 262 | 43.9% | 0.63 | +6.3% |
| `alpha_5740_nasdaq_30m_asymmetric_semivariance_24_0_42_momentum_s` | NASDAQ | 30m | short_only | -26.2% | -35.4% | 27.6% | -2.83 | -4.00 | -1.46 | -6.5% | 168 | 26.8% | 0.55 | +6.3% |
| `alpha_5741_nasdaq_15m_comp_rsi_regime_impulse_ef_agree_so` | NASDAQ | 15m | short_only | -43.3% | -55.7% | 43.8% | -6.14 | -8.47 | -2.98 | -10.3% | 493 | 24.8% | 0.48 | +6.5% |
| `alpha_5742_nasdaq_4h_kalman_efficiency_trend_12_8_0_55_3_30_lo` | NASDAQ | 4h | long_only | +0.9% | +1.3% | 12.7% | 0.17 | 1.83 | -3.01 | -9.2% | 17 | 35.3% | 1.09 | +6.5% |
| `alpha_5743_nasdaq_1d_gp_ema20_min2_fundz_42_neg_0_3_ls` | NASDAQ | 1d | long_short | +15.4% | +22.8% | 11.5% | 1.08 | 0.08 | 2.63 | +15.5% | 1 | 100.0% | 999.00 | +6.7% |
| `alpha_5744_nasdaq_1h_kalman_efficiency_trend_40_8_0_25_3_30_so` | NASDAQ | 1h | short_only | -15.3% | -21.2% | 17.3% | -1.55 | -1.51 | -1.66 | -6.1% | 41 | 26.8% | 0.48 | +6.3% |
| `alpha_5745_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | NASDAQ | 1h | long_short | -1.8% | -2.6% | 6.3% | -0.21 | -0.23 | -0.15 | -0.4% | 66 | 45.5% | 0.94 | +6.3% |
| `alpha_5746_nasdaq_4h_comp_kalman_eff_ibs_revers_dip_in_so` | NASDAQ | 4h | short_only | -2.5% | -3.6% | 6.4% | -0.29 | -1.35 | 0.93 | +2.9% | 60 | 53.3% | 0.91 | +6.5% |
| `alpha_5747_nasdaq_15m_gp_ema20_min2_ret_32_sub_re_0_3_ls` | NASDAQ | 15m | long_short | -23.7% | -32.2% | 26.1% | -2.08 | -3.60 | -0.08 | -1.0% | 226 | 30.5% | 0.68 | +6.5% |
| `alpha_5748_nasdaq_30m_hurst_variance_regime_3_72_0_2_2_0_lo` | NASDAQ | 30m | long_only | -28.4% | -38.2% | 28.9% | -5.22 | -6.56 | -4.17 | -10.9% | 362 | 26.2% | 0.43 | +6.3% |
| `alpha_5749_nasdaq_15m_kalman_efficiency_trend_18_3_0_4_3_30_so` | NASDAQ | 15m | short_only | -23.5% | -31.9% | 26.9% | -2.57 | -4.68 | 0.37 | +1.1% | 175 | 24.6% | 0.60 | +6.5% |
| `alpha_5750_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 4h | long_only | -0.9% | -1.3% | 3.8% | -0.33 | -1.52 | 1.00 | +1.1% | 7 | 42.9% | 0.73 | +6.5% |
| `alpha_5751_nasdaq_30m_liquidity_sweep_reversal_60_0_28_6_ls` | NASDAQ | 30m | long_short | -27.7% | -37.3% | 29.5% | -3.69 | -4.42 | -2.40 | -7.2% | 339 | 41.9% | 0.61 | +6.3% |
| `alpha_5752_nasdaq_1h_hurst_variance_regime_8_96_0_12_1_6_lo` | NASDAQ | 1h | long_only | -10.4% | -14.7% | 16.9% | -1.19 | -0.27 | -2.92 | -8.8% | 218 | 39.0% | 0.82 | +6.3% |
| `alpha_5753_nasdaq_5m_comp_kalman_eff_impulse_ef_agree_ls` | NASDAQ | 5m | long_short | -88.8% | -95.7% | 88.9% | -24.10 | -26.09 | -21.29 | -50.3% | 1,934 | 19.2% | 0.27 | +6.4% |
| `alpha_5754_nasdaq_30m_asymmetric_semivariance_36_0_22_momentum_s` | NASDAQ | 30m | short_only | -25.2% | -34.2% | 29.9% | -2.06 | -3.92 | 0.51 | +2.0% | 153 | 32.7% | 0.61 | +6.3% |
| `alpha_5755_nasdaq_4h_gp_ema20_min2_mul_ret_8_wic_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.5% |
| `alpha_5756_nasdaq_1h_comp_kalman_eff_liquidity_dip_in_so` | NASDAQ | 1h | short_only | -3.9% | -5.5% | 5.2% | -0.81 | -0.45 | -1.85 | -2.3% | 20 | 40.0% | 0.59 | +6.3% |
| `alpha_5757_nasdaq_4h_hurst_variance_regime_8_96_0_2_2_0_ls` | NASDAQ | 4h | long_short | -23.9% | -32.5% | 25.7% | -2.52 | -2.85 | -1.98 | -7.4% | 86 | 31.4% | 0.46 | +6.5% |
| `alpha_5758_nasdaq_5m_gp_ema20_min2_tanh_eff_8_vo_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +6.4% |
| `alpha_5759_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_absorp` | NASDAQ | 30m | long_short | -2.1% | -3.0% | 4.5% | -0.47 | -0.66 | -0.04 | -0.1% | 104 | 51.9% | 0.90 | +6.3% |
| `alpha_5760_nasdaq_30m_kalman_efficiency_trend_28_3_0_55_3_30_so` | NASDAQ | 30m | short_only | -4.6% | -6.6% | 10.3% | -0.57 | -1.45 | 0.53 | +1.4% | 46 | 39.1% | 0.79 | +6.3% |
| `alpha_5761_nasdaq_15m_comp_rsi_regime_vwap_volum_filter_lo` | NASDAQ | 15m | long_only | -44.2% | -56.8% | 45.4% | -7.53 | -9.23 | -5.39 | -15.1% | 554 | 28.3% | 0.44 | +6.5% |
| `alpha_5762_nasdaq_1d_gp_ema20_min2_sub_vsurge_36_0_35_so` | NASDAQ | 1d | short_only | +9.3% | +13.6% | 7.4% | 0.99 | 0.07 | 2.54 | +9.2% | 3 | 100.0% | 999.00 | +6.7% |
| `alpha_5763_nasdaq_1h_kalman_efficiency_trend_40_8_0_4_3_30_so` | NASDAQ | 1h | short_only | -16.1% | -22.3% | 17.7% | -1.67 | -1.53 | -1.94 | -7.2% | 38 | 28.9% | 0.45 | +6.3% |
| `alpha_5764_nasdaq_30m_liquidity_sweep_reversal_60_0_28_10_ls` | NASDAQ | 30m | long_short | -25.7% | -34.8% | 31.2% | -3.00 | -4.61 | -0.26 | -1.2% | 281 | 44.5% | 0.65 | +6.3% |
| `alpha_5765_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust` | NASDAQ | 1h | long_only | -16.9% | -23.4% | 19.2% | -2.36 | -1.32 | -4.12 | -11.5% | 94 | 38.3% | 0.55 | +6.3% |
| `alpha_5766_nasdaq_30m_asymmetric_semivariance_24_0_42_momentum_l` | NASDAQ | 30m | long_only | -14.1% | -19.7% | 18.0% | -1.48 | -0.13 | -4.16 | -13.0% | 201 | 31.3% | 0.73 | +6.3% |
| `alpha_5767_nasdaq_15m_kalman_efficiency_trend_12_3_0_4_3_30_ls` | NASDAQ | 15m | long_short | -47.5% | -60.4% | 49.3% | -4.43 | -5.49 | -2.45 | -11.7% | 513 | 24.8% | 0.58 | +6.5% |
| `alpha_5768_nasdaq_4h_hurst_variance_regime_3_36_0_12_1_6_so` | NASDAQ | 4h | short_only | -17.1% | -23.6% | 22.7% | -2.75 | -5.74 | 2.72 | +6.2% | 115 | 33.0% | 0.57 | +6.5% |
| `alpha_5769_xauusd_1d_kalman_efficiency_trend_28_8_0_4_3_30_lo` | XAUUSD | 1d | long_only | +72.0% | +9.5% | 15.2% | 0.74 | 0.32 | 1.33 | +53.6% | 14 | 50.0% | 4.79 | +92.3% |
| `alpha_5770_xauusd_4h_vwap_volume_dislocation_48_1_6_1_25_thrust` | XAUUSD | 4h | long_only | +10.2% | +2.0% | 16.7% | 0.27 | -0.47 | 1.50 | +25.4% | 231 | 48.9% | 1.13 | +102.1% |
| `alpha_5771_xauusd_1h_gp_ema20_min2_add_ret_32_vo_0_3_ls` | XAUUSD | 1h | long_short | -10.2% | -2.7% | 17.4% | -0.17 | -0.76 | 0.31 | +4.9% | 271 | 41.0% | 0.93 | +102.3% |
| `alpha_5772_xauusd_1d_comp_rsi_regime_liquidity_dip_in_lo` | XAUUSD | 1d | long_only | -5.5% | -0.9% | 17.0% | -0.10 | -0.14 | -0.11 | -3.5% | 15 | 60.0% | 0.71 | +92.3% |
| `alpha_5773_xauusd_4h_asymmetric_semivariance_60_0_22_momentum_so` | XAUUSD | 4h | short_only | -30.0% | -6.9% | 46.3% | -0.53 | -1.19 | 0.51 | +10.4% | 89 | 33.7% | 0.64 | +102.1% |
| `alpha_5774_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | XAUUSD | 1d | long_short | -8.8% | -1.5% | 20.1% | -0.16 | -0.30 | -0.08 | -2.9% | 18 | 33.3% | 0.56 | +92.3% |
| `alpha_5775_xauusd_1h_liquidity_sweep_reversal_16_0_28_6_so` | XAUUSD | 1h | short_only | -45.9% | -14.2% | 48.0% | -1.52 | -1.99 | -1.03 | -16.1% | 937 | 48.8% | 0.72 | +102.3% |
| `alpha_5776_xauusd_30m_gp_ema20_min2_sub_ret_8_wic_0_5_lo` | XAUUSD | 30m | long_only | +12.0% | +3.8% | 2.4% | 1.11 | 1.32 | 0.73 | +2.5% | 20 | 60.0% | 3.71 | +86.0% |
| `alpha_5777_xauusd_4h_kalman_efficiency_trend_28_3_0_25_3_30_ls` | XAUUSD | 4h | long_short | +28.7% | +5.2% | 18.2% | 0.41 | 0.13 | 0.82 | +24.8% | 145 | 40.7% | 1.29 | +102.1% |
| `alpha_5778_xauusd_1d_hurst_variance_regime_4_96_0_16_1_8_ls` | XAUUSD | 1d | long_short | -8.3% | -1.4% | 19.8% | -0.11 | -0.24 | 0.08 | +0.4% | 95 | 43.2% | 0.92 | +92.3% |
| `alpha_5779_xauusd_4h_comp_rsi_regime_vwap_volum_filter_lo` | XAUUSD | 4h | long_only | +30.7% | +5.5% | 13.8% | 0.58 | 0.32 | 1.00 | +20.8% | 259 | 51.4% | 1.28 | +102.1% |
| `alpha_5780_xauusd_5m_gp_ema20_min2_ema8_wick_4_l_0_5_lo` | XAUUSD | 5m | long_only | -0.0% | -0.0% | 0.0% | -0.82 | -0.98 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | +9.0% |
| `alpha_5781_xauusd_1h_kalman_efficiency_trend_18_5_0_25_3_30_so` | XAUUSD | 1h | short_only | -30.8% | -8.8% | 37.6% | -0.67 | -1.42 | -0.14 | -5.6% | 274 | 28.8% | 0.74 | +102.3% |
| `alpha_5782_xauusd_1d_asymmetric_semivariance_60_0_32_contrarian` | XAUUSD | 1d | long_only | +3.8% | +0.6% | 15.9% | 0.11 | 0.24 | -0.04 | -2.5% | 13 | 53.9% | 1.24 | +92.3% |
| `alpha_5783_xauusd_4h_liquidity_sweep_reversal_60_0_38_16_so` | XAUUSD | 4h | short_only | -26.7% | -6.0% | 40.4% | -0.54 | -0.13 | -1.22 | -22.5% | 110 | 46.4% | 0.70 | +102.1% |
| `alpha_5784_xauusd_15m_gp_ema20_min2_sub_ret_16_vo_0_3_ls` | XAUUSD | 15m | long_short | -26.8% | -11.9% | 31.7% | -1.05 | -1.57 | -0.21 | -2.8% | 563 | 36.9% | 0.80 | +58.0% |
| `alpha_5785_xauusd_1h_comp_asymmetric_ibs_revers_dip_in_lo` | XAUUSD | 1h | long_only | +5.0% | +1.2% | 13.2% | 0.19 | 0.87 | -0.72 | -10.2% | 1,514 | 54.8% | 1.04 | +102.3% |
| `alpha_5786_xauusd_4h_hurst_variance_regime_3_96_0_16_1_8_ls` | XAUUSD | 4h | long_short | -31.4% | -7.3% | 35.6% | -0.77 | -0.81 | -0.80 | -15.7% | 627 | 41.0% | 0.79 | +102.1% |
| `alpha_5787_xauusd_1d_liquidity_sweep_reversal_60_0_28_6_so` | XAUUSD | 1d | short_only | -30.3% | -5.8% | 42.5% | -0.58 | -0.74 | -0.50 | -13.7% | 39 | 46.1% | 0.34 | +92.3% |
| `alpha_5788_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 4h | long_short | +9.3% | +1.8% | 24.2% | 0.21 | -0.34 | 0.94 | +23.4% | 454 | 47.1% | 1.07 | +102.1% |
| `alpha_5789_xauusd_1d_gp_ema20_max2_mul_ret_32_wi_0_35_so` | XAUUSD | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +92.3% |
| `alpha_5790_xauusd_1h_kalman_efficiency_trend_12_3_0_55_3_30_lo` | XAUUSD | 1h | long_only | +5.8% | +1.4% | 25.4% | 0.18 | -0.07 | 0.63 | +10.2% | 239 | 41.0% | 1.09 | +102.3% |
| `alpha_5791_xauusd_4h_asymmetric_semivariance_60_0_32_momentum_so` | XAUUSD | 4h | short_only | -21.4% | -4.7% | 35.5% | -0.42 | -0.95 | 0.26 | +4.2% | 64 | 35.9% | 0.66 | +102.1% |
| `alpha_5792_xauusd_30m_gp_ema20_min2_mul_wick_1_wi_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +86.0% |
| `alpha_5793_xauusd_1d_hurst_variance_regime_4_96_0_2_2_0_ls` | XAUUSD | 1d | long_short | -0.6% | -0.1% | 16.0% | 0.02 | -0.48 | 0.81 | +12.7% | 56 | 42.9% | 1.02 | +92.3% |
| `alpha_5794_ethusdt_4h_gp_ema20_min2_sub_fundz_9_v_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -64.9% |
| `alpha_5795_ethusdt_30m_kalman_efficiency_trend_28_3_0_55_3_30_so` | ETHUSDT | 30m | short_only | +23.3% | +7.2% | 39.0% | 0.38 | 0.57 | -0.04 | -5.3% | 185 | 37.8% | 1.15 | -38.3% |
| `alpha_5796_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_thrust` | ETHUSDT | 1h | long_short | +25.7% | +5.9% | 40.7% | 0.34 | 0.10 | 0.89 | +30.5% | 901 | 42.2% | 1.07 | +14.8% |
| `alpha_5797_ethusdt_1d_gp_ema20_min2_gt05_volr_8_3_0_35_so` | ETHUSDT | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +107.8% |
| `alpha_5798_ethusdt_5m_comp_kalman_eff_donchian_b_filter_lo` | ETHUSDT | 5m | long_only | -83.6% | -70.5% | 85.0% | -3.36 | -3.52 | -2.98 | -38.0% | 1,637 | 28.2% | 0.72 | -44.4% |
| `alpha_5799_ethusdt_15m_kalman_efficiency_trend_12_8_0_25_3_30_so` | ETHUSDT | 15m | short_only | -8.3% | -3.5% | 59.2% | 0.13 | 0.08 | 0.28 | +2.7% | 1,019 | 33.1% | 1.02 | -59.7% |
| `alpha_5800_ethusdt_30m_asymmetric_semivariance_36_0_22_momentum` | ETHUSDT | 30m | long_short | -39.3% | -15.3% | 60.7% | -0.02 | -0.12 | 0.23 | -1.4% | 1,388 | 32.5% | 1.00 | -38.3% |
| `alpha_5801_ethusdt_4h_comp_heiken_ma_liquidity_dip_in_so` | ETHUSDT | 4h | short_only | -2.6% | -0.5% | 30.7% | 0.03 | -0.19 | 0.96 | +12.9% | 75 | 44.0% | 1.02 | -64.9% |
| `alpha_5802_ethusdt_1h_hurst_variance_regime_6_96_0_2_2_0_lo` | ETHUSDT | 1h | long_only | -84.7% | -37.4% | 84.9% | -1.74 | -1.42 | -2.42 | -56.0% | 928 | 38.5% | 0.67 | +14.8% |
| `alpha_5803_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 4h | long_short | -73.4% | -23.3% | 77.7% | -0.99 | -1.29 | -0.15 | -7.2% | 86 | 45.4% | 0.49 | -64.9% |
| `alpha_5804_ethusdt_30m_liquidity_sweep_reversal_40_0_38_6_lo` | ETHUSDT | 30m | long_only | -44.0% | -17.5% | 49.5% | -0.63 | -0.80 | -0.24 | -8.4% | 753 | 53.0% | 0.88 | -38.3% |
| `alpha_5805_ethusdt_5m_gp_ema20_min2_fundz_9_sub_v_0_45_so` | ETHUSDT | 5m | short_only | -56.0% | -42.6% | 57.7% | -2.94 | -2.72 | -4.09 | -20.4% | 737 | 40.6% | 0.67 | -44.4% |
| `alpha_5806_ethusdt_1h_kalman_efficiency_trend_40_5_0_55_3_30_so` | ETHUSDT | 1h | short_only | +25.7% | +5.9% | 30.8% | 0.34 | 0.24 | 0.53 | +15.8% | 121 | 38.8% | 1.19 | +14.8% |
| `alpha_5807_ethusdt_15m_gp_ema20_min2_max2_ret_8_vo_0_3_ls` | ETHUSDT | 15m | long_short | +49.7% | +17.8% | 40.9% | 0.60 | 0.76 | 0.15 | -0.5% | 686 | 40.2% | 1.12 | -59.7% |
| `alpha_5808_ethusdt_15m_comp_rsi_regime_vwap_volum_dip_in_lo` | ETHUSDT | 15m | long_only | +1.4% | +0.6% | 1.2% | 0.40 | 0.69 | -1.16 | -0.6% | 5 | 40.0% | 2.19 | -59.7% |
| `alpha_5809_ethusdt_4h_hurst_variance_regime_3_48_0_16_1_8_so` | ETHUSDT | 4h | short_only | -76.3% | -25.0% | 80.6% | -1.14 | -0.77 | -1.92 | -53.2% | 509 | 39.3% | 0.71 | -64.9% |
| `alpha_5810_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_absor` | ETHUSDT | 30m | long_only | -75.9% | -37.7% | 78.8% | -1.73 | -2.31 | -0.38 | -10.9% | 804 | 52.5% | 0.71 | -38.3% |
| `alpha_5811_ethusdt_4h_kalman_efficiency_trend_40_3_0_25_3_30_lo` | ETHUSDT | 4h | long_only | +140.3% | +19.2% | 28.1% | 0.74 | 0.68 | 0.94 | +36.4% | 50 | 48.0% | 1.90 | -64.9% |
| `alpha_5812_ethusdt_1h_gp_ema20_min2_mul_volr_12_4_0_3_ls` | ETHUSDT | 1h | long_short | -22.1% | -6.0% | 60.0% | 0.13 | -0.35 | 1.17 | +77.4% | 522 | 48.1% | 1.03 | +14.8% |
| `alpha_5813_ethusdt_30m_asymmetric_semivariance_36_0_32_momentum` | ETHUSDT | 30m | long_short | -57.2% | -24.5% | 63.3% | -0.27 | -0.28 | -0.24 | -19.1% | 1,166 | 32.5% | 0.96 | -38.3% |
| `alpha_5814_ethusdt_1h_comp_kalman_eff_liquidity_dip_in_so` | ETHUSDT | 1h | short_only | -42.6% | -13.0% | 47.6% | -1.09 | -1.42 | -0.48 | -8.7% | 108 | 39.8% | 0.57 | +14.8% |
| `alpha_5815_ethusdt_30m_hurst_variance_regime_3_48_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -93.8% | -60.2% | 94.9% | -3.42 | -3.71 | -2.85 | -53.0% | 1,879 | 34.6% | 0.63 | -38.3% |
| `alpha_5816_ethusdt_1d_gp_ema20_min2_ret_32_sub_vo_0_3_ls` | ETHUSDT | 1d | long_short | -29.6% | -5.7% | 83.3% | 0.20 | -0.06 | 1.30 | +115.8% | 21 | 42.9% | 1.13 | +107.8% |
| `alpha_5817_ethusdt_30m_liquidity_sweep_reversal_24_0_38_6_so` | ETHUSDT | 30m | short_only | -86.6% | -48.7% | 86.7% | -2.21 | -2.08 | -2.74 | -42.9% | 1,027 | 48.9% | 0.66 | -38.3% |
| `alpha_5818_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_thrust` | ETHUSDT | 1h | long_short | +40.7% | +8.9% | 42.0% | 0.41 | 0.22 | 0.84 | +34.0% | 842 | 40.9% | 1.09 | +14.8% |
| `alpha_5819_ethusdt_15m_kalman_efficiency_trend_12_8_0_4_3_30_so` | ETHUSDT | 15m | short_only | +49.0% | +17.6% | 42.0% | 0.60 | 0.65 | 0.46 | +7.7% | 868 | 33.3% | 1.11 | -59.7% |
| `alpha_5820_ethusdt_5m_comp_kalman_eff_impulse_ef_agree_lo` | ETHUSDT | 5m | long_only | -83.7% | -70.7% | 84.0% | -4.36 | -4.40 | -4.35 | -46.2% | 1,859 | 29.9% | 0.65 | -44.4% |
| `alpha_5821_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 4h | long_short | -90.9% | -38.1% | 92.5% | -1.21 | -1.38 | -0.81 | -38.3% | 287 | 48.8% | 0.61 | -64.9% |
| `alpha_5822_ethusdt_30m_gp_ema20_min2_sub_ret_16_wi_0_5_lo` | ETHUSDT | 30m | long_only | -0.1% | -0.0% | 2.1% | -0.05 | -0.07 | 0.00 | +0.0% | 2 | 50.0% | 0.89 | -38.3% |
| `alpha_5823_ethusdt_4h_hurst_variance_regime_3_48_0_2_2_0_so` | ETHUSDT | 4h | short_only | -71.1% | -22.0% | 73.8% | -1.29 | -0.92 | -2.05 | -47.6% | 342 | 38.6% | 0.61 | -64.9% |
| `alpha_5824_ethusdt_30m_comp_kalman_eff_liquidity_dip_in_so` | ETHUSDT | 30m | short_only | -42.1% | -16.6% | 52.0% | -0.99 | -1.13 | -0.64 | -9.8% | 175 | 43.4% | 0.68 | -38.3% |
| `alpha_5825_ethusdt_5m_gp_ema20_min2_ema20_wick_4_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -44.4% |
| `alpha_5826_ethusdt_1h_kalman_efficiency_trend_40_8_0_25_3_30_so` | ETHUSDT | 1h | short_only | -46.2% | -14.4% | 60.5% | -0.25 | -0.63 | 0.42 | +11.4% | 203 | 30.5% | 0.90 | +14.8% |
| `alpha_5827_ethusdt_15m_comp_heiken_ma_vwap_volum_filter_ls` | ETHUSDT | 15m | long_short | -94.6% | -69.4% | 95.0% | -2.52 | -2.51 | -2.57 | -54.8% | 3,729 | 36.7% | 0.83 | -59.7% |
| `alpha_5828_ethusdt_30m_asymmetric_semivariance_36_0_22_momentum` | ETHUSDT | 30m | long_only | +21.3% | +6.6% | 50.3% | 0.37 | 0.59 | -0.22 | -15.1% | 637 | 35.6% | 1.09 | -38.3% |
| `alpha_5829_ethusdt_1h_hurst_variance_regime_3_96_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -99.7% | -76.5% | 99.7% | -3.34 | -3.08 | -3.92 | -87.9% | 3,336 | 38.7% | 0.67 | +14.8% |
| `alpha_5830_ethusdt_4h_kalman_efficiency_trend_40_3_0_4_3_30_lo` | ETHUSDT | 4h | long_only | +176.0% | +22.5% | 23.8% | 0.88 | 0.86 | 0.93 | +34.5% | 40 | 47.5% | 2.37 | -64.9% |
| `alpha_5831_ethusdt_30m_liquidity_sweep_reversal_24_0_38_10_so` | ETHUSDT | 30m | short_only | -92.3% | -57.3% | 92.5% | -2.28 | -2.46 | -1.77 | -37.5% | 880 | 47.6% | 0.63 | -38.3% |
| `alpha_5832_ethusdt_15m_gp_ema20_min2_sub_ret_4_wic_0_3_ls` | ETHUSDT | 15m | long_short | -48.5% | -23.6% | 65.3% | -0.48 | -0.30 | -1.03 | -25.2% | 916 | 40.7% | 0.93 | -59.7% |
| `alpha_5833_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 1h | long_short | -10.2% | -2.7% | 41.2% | -0.04 | -0.37 | 0.60 | +13.6% | 502 | 41.2% | 0.99 | +14.8% |
| `alpha_5834_ethusdt_4h_comp_heiken_ma_ibs_revers_dip_in_so` | ETHUSDT | 4h | short_only | -65.0% | -18.9% | 80.4% | -0.39 | -0.61 | 0.13 | -2.7% | 587 | 47.7% | 0.89 | -64.9% |
| `alpha_5835_ethusdt_1d_gp_ema20_min2_max2_fundz_9_0_35_so` | ETHUSDT | 1d | short_only | +107.4% | +12.9% | 60.7% | 0.53 | 0.46 | 0.68 | +38.1% | 13 | 69.2% | 2.42 | +107.8% |
| `alpha_5836_ethusdt_15m_kalman_efficiency_trend_12_3_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -48.1% | -23.3% | 55.4% | -0.54 | -0.65 | -0.24 | -8.8% | 784 | 29.9% | 0.90 | -59.7% |
| `alpha_5837_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_absor` | ETHUSDT | 30m | long_only | -71.9% | -34.4% | 78.3% | -1.32 | -1.68 | -0.46 | -14.4% | 713 | 56.0% | 0.78 | -38.3% |
| `alpha_5838_ethusdt_5m_comp_kalman_eff_impulse_ef_agree_ls` | ETHUSDT | 5m | long_short | -97.6% | -92.0% | 97.7% | -6.04 | -5.99 | -6.14 | -67.3% | 3,742 | 30.7% | 0.67 | -44.4% |
| `alpha_5839_ethusdt_30m_hurst_variance_regime_3_72_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -96.7% | -67.9% | 97.0% | -3.23 | -3.42 | -2.80 | -61.1% | 2,926 | 38.6% | 0.69 | -38.3% |
| `alpha_5840_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_absorp` | ETHUSDT | 4h | long_short | -93.8% | -42.7% | 94.8% | -1.23 | -1.34 | -0.98 | -47.8% | 234 | 49.1% | 0.60 | -64.9% |
| `alpha_5841_ethusdt_1h_gp_ema20_min2_sub_volr_12_4_0_35_so` | ETHUSDT | 1h | short_only | -42.2% | -12.8% | 60.2% | -0.16 | -0.54 | 0.62 | +23.2% | 255 | 36.9% | 0.94 | +14.8% |
| `alpha_5842_ethusdt_30m_kalman_efficiency_trend_28_5_0_25_3_30_so` | ETHUSDT | 30m | short_only | -38.1% | -14.7% | 51.6% | -0.25 | -0.54 | 0.41 | +8.1% | 369 | 31.4% | 0.94 | -38.3% |
| `alpha_5843_ethusdt_1h_hurst_variance_regime_8_36_0_12_1_6_lo` | ETHUSDT | 1h | long_only | -88.6% | -41.9% | 89.9% | -1.34 | -0.86 | -2.41 | -68.5% | 1,447 | 45.1% | 0.79 | +14.8% |
| `alpha_5844_ethusdt_30m_asymmetric_semivariance_36_0_32_momentum` | ETHUSDT | 30m | short_only | -57.5% | -24.8% | 61.3% | -0.52 | -0.68 | -0.05 | -6.6% | 574 | 33.5% | 0.89 | -38.3% |
| `alpha_5845_ethusdt_4h_gp_ema20_min2_sub_ret_16_wi_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -64.9% |
| `alpha_5846_ethusdt_15m_comp_rsi_regime_liquidity_dip_in_ls` | ETHUSDT | 15m | long_short | -56.4% | -28.6% | 57.9% | -1.44 | -0.87 | -3.13 | -35.5% | 1,115 | 41.6% | 0.81 | -59.7% |
| `alpha_5847_ethusdt_30m_liquidity_sweep_reversal_40_0_38_10_ls` | ETHUSDT | 30m | long_short | -91.2% | -55.4% | 91.8% | -1.82 | -1.83 | -1.79 | -49.6% | 1,319 | 51.8% | 0.76 | -38.3% |
| `alpha_5848_ethusdt_1h_comp_kalman_eff_ibs_revers_dip_in_so` | ETHUSDT | 1h | short_only | -79.5% | -32.7% | 80.8% | -1.36 | -1.43 | -1.28 | -42.2% | 1,260 | 49.2% | 0.79 | +14.8% |
| `alpha_5849_ethusdt_5m_gp_ema20_min2_ret_16_ret_8_0_5_lo` | ETHUSDT | 5m | long_only | -29.5% | -21.0% | 37.2% | -1.26 | -1.27 | -1.25 | -10.2% | 445 | 31.7% | 0.79 | -44.4% |
| `alpha_5850_ethusdt_4h_hurst_variance_regime_3_72_0_12_1_6_so` | ETHUSDT | 4h | short_only | -76.8% | -25.3% | 79.3% | -1.05 | -0.83 | -1.49 | -49.3% | 586 | 40.8% | 0.75 | -64.9% |
| `alpha_5851_ethusdt_4h_kalman_efficiency_trend_40_3_0_55_3_30_lo` | ETHUSDT | 4h | long_only | +161.9% | +21.2% | 28.4% | 0.94 | 1.00 | 0.81 | +26.7% | 33 | 45.5% | 2.76 | -64.9% |
| `alpha_5852_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 1h | long_short | -6.0% | -1.5% | 42.8% | 0.06 | -0.33 | 0.73 | +23.1% | 487 | 42.7% | 1.01 | +14.8% |
| `alpha_5853_nasdaq_4h_gp_ema20_min2_tanh_wick_1_v_0_45_so` | NASDAQ | 4h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_5854_nasdaq_30m_asymmetric_semivariance_36_0_32_momentum_s` | NASDAQ | 30m | short_only | -25.0% | -33.8% | 27.6% | -2.42 | -3.75 | -0.14 | -1.0% | 131 | 31.3% | 0.58 | +9.0% |
| `alpha_5855_nasdaq_1d_gp_ema20_mul_min2_volr_12_4_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_5856_nasdaq_1h_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 1h | short_only | -16.7% | -23.0% | 17.3% | -2.32 | -3.54 | -0.78 | -2.6% | 141 | 34.0% | 0.65 | +9.0% |
| `alpha_5857_nasdaq_30m_liquidity_sweep_reversal_60_0_28_16_ls` | NASDAQ | 30m | long_short | -29.2% | -39.0% | 35.9% | -2.99 | -4.37 | -1.06 | -4.9% | 247 | 46.1% | 0.62 | +9.0% |
| `alpha_5858_nasdaq_4h_comp_rsi_regime_vwap_volum_filter_so` | NASDAQ | 4h | short_only | +1.6% | +2.3% | 6.8% | 0.24 | 0.39 | 0.02 | -0.2% | 36 | 47.2% | 1.11 | +9.2% |
| `alpha_5859_nasdaq_15m_kalman_efficiency_trend_12_3_0_55_3_30_ls` | NASDAQ | 15m | long_short | -40.3% | -52.2% | 42.0% | -4.05 | -4.92 | -2.41 | -10.0% | 429 | 24.7% | 0.60 | +9.2% |
| `alpha_5860_nasdaq_1h_hurst_variance_regime_8_96_0_16_1_8_lo` | NASDAQ | 1h | long_only | -10.5% | -14.7% | 17.8% | -1.25 | -0.69 | -2.27 | -6.9% | 193 | 38.9% | 0.79 | +9.0% |
| `alpha_5861_nasdaq_5m_gp_ema20_sub_gt05_volr_8_32_0_5_lo` | NASDAQ | 5m | long_only | -18.3% | -25.1% | 23.9% | -2.70 | -1.66 | -4.52 | -11.8% | 228 | 42.5% | 0.60 | +9.1% |
| `alpha_5862_nasdaq_30m_kalman_efficiency_trend_28_5_0_25_3_30_so` | NASDAQ | 30m | short_only | -9.9% | -13.8% | 13.3% | -0.90 | -1.58 | 0.15 | +0.2% | 82 | 31.7% | 0.73 | +9.0% |
| `alpha_5863_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 4h | long_short | -4.1% | -5.9% | 7.9% | -0.83 | -1.66 | 0.72 | +1.1% | 13 | 30.8% | 0.63 | +9.2% |
| `alpha_5864_nasdaq_15m_comp_rsi_regime_vwap_volum_filter_ls` | NASDAQ | 15m | long_short | -73.1% | -84.8% | 73.6% | -10.64 | -12.68 | -7.41 | -28.2% | 1,083 | 25.9% | 0.43 | +9.2% |
| `alpha_5865_nasdaq_4h_hurst_variance_regime_3_36_0_16_1_8_so` | NASDAQ | 4h | short_only | -14.2% | -19.7% | 20.7% | -2.37 | -5.42 | 3.20 | +7.0% | 99 | 36.4% | 0.60 | +9.2% |
| `alpha_5866_nasdaq_1h_gp_ema20_min2_min2_vsurge_3_0_3_ls` | NASDAQ | 1h | long_short | -15.4% | -21.3% | 23.5% | -0.96 | -2.46 | 1.19 | +6.7% | 53 | 41.5% | 0.70 | +9.0% |
| `alpha_5867_nasdaq_5m_comp_kalman_eff_impulse_ef_agree_so` | NASDAQ | 5m | short_only | -62.8% | -75.8% | 62.9% | -13.50 | -14.41 | -12.32 | -27.9% | 926 | 21.5% | 0.34 | +9.1% |
| `alpha_5868_nasdaq_30m_liquidity_sweep_reversal_24_0_38_10_lo` | NASDAQ | 30m | long_only | -7.4% | -10.4% | 20.1% | -0.84 | -0.03 | -2.26 | -7.0% | 177 | 47.5% | 0.85 | +9.0% |
| `alpha_5869_nasdaq_1h_kalman_efficiency_trend_40_8_0_55_3_30_so` | NASDAQ | 1h | short_only | -22.8% | -30.9% | 22.9% | -2.50 | -1.90 | -3.55 | -13.2% | 35 | 20.0% | 0.30 | +9.0% |
| `alpha_5870_nasdaq_30m_asymmetric_semivariance_36_0_22_momentum_l` | NASDAQ | 30m | long_only | -4.7% | -6.6% | 16.1% | -0.31 | 1.02 | -2.13 | -10.5% | 170 | 37.6% | 0.93 | +9.0% |
| `alpha_5871_nasdaq_15m_gp_ema20_min2_sub_ret_4_vsu_0_3_ls` | NASDAQ | 15m | long_short | -47.4% | -60.2% | 49.5% | -4.02 | -7.07 | -0.30 | -2.8% | 554 | 29.8% | 0.62 | +9.2% |
| `alpha_5872_nasdaq_30m_hurst_variance_regime_3_96_0_12_1_6_lo` | NASDAQ | 30m | long_only | -47.2% | -59.9% | 48.0% | -7.54 | -7.74 | -7.81 | -23.0% | 602 | 29.4% | 0.42 | +9.0% |
| `alpha_5873_nasdaq_1h_comp_kalman_eff_ibs_revers_dip_in_so` | NASDAQ | 1h | short_only | -14.6% | -20.2% | 14.9% | -2.69 | -3.32 | -1.93 | -4.4% | 248 | 44.8% | 0.69 | +9.0% |
| `alpha_5874_nasdaq_4h_kalman_efficiency_trend_18_3_0_25_3_30_lo` | NASDAQ | 4h | long_only | +5.7% | +8.3% | 6.7% | 0.75 | 1.71 | -1.77 | -3.9% | 18 | 50.0% | 1.51 | +9.2% |
| `alpha_5875_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_absorp` | NASDAQ | 30m | long_short | -7.2% | -10.1% | 9.2% | -1.07 | -0.56 | -1.88 | -5.0% | 103 | 53.4% | 0.76 | +9.0% |
| `alpha_5876_nasdaq_1d_gp_ema20_min2_sub_fundz_21_0_3_ls` | NASDAQ | 1d | long_short | +11.7% | +17.1% | 7.0% | 1.21 | 1.07 | 1.63 | +7.3% | 2 | 100.0% | 999.00 | +9.4% |
| `alpha_5877_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 1h | long_only | -5.5% | -7.8% | 7.1% | -1.07 | -0.92 | -1.42 | -2.3% | 61 | 47.5% | 0.71 | +9.0% |
| `alpha_5878_nasdaq_15m_kalman_efficiency_trend_18_3_0_55_3_30_so` | NASDAQ | 15m | short_only | -19.5% | -26.7% | 23.0% | -2.13 | -4.07 | 0.36 | +1.1% | 143 | 25.2% | 0.62 | +9.2% |
| `alpha_5879_nasdaq_4h_hurst_variance_regime_3_36_0_2_2_0_so` | NASDAQ | 4h | short_only | -15.0% | -20.8% | 19.2% | -2.87 | -5.37 | 2.37 | +4.1% | 83 | 32.5% | 0.49 | +9.2% |
| `alpha_5880_nasdaq_5m_comp_kalman_eff_vwap_volum_filter_ls` | NASDAQ | 5m | long_short | -92.3% | -97.5% | 92.3% | -27.77 | -29.97 | -25.37 | -57.8% | 2,400 | 20.1% | 0.25 | +9.1% |
| `alpha_5881_nasdaq_30m_gp_ema20_min2_max2_ret_32_w_0_5_lo` | NASDAQ | 30m | long_only | +1.1% | +1.6% | 1.1% | 0.67 | 1.06 | -2.19 | -0.4% | 7 | 57.1% | 1.93 | +9.0% |
| `alpha_5882_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 4h | long_short | -0.9% | -1.3% | 2.7% | -0.42 | -2.74 | 1.00 | +1.1% | 8 | 25.0% | 0.58 | +9.2% |
| `alpha_5883_nasdaq_1h_hurst_variance_regime_8_96_0_2_2_0_lo` | NASDAQ | 1h | long_only | -9.3% | -13.1% | 15.5% | -1.17 | -0.38 | -2.50 | -7.5% | 166 | 36.1% | 0.78 | +9.0% |
| `alpha_5884_nasdaq_30m_asymmetric_semivariance_36_0_42_momentum_s` | NASDAQ | 30m | short_only | -28.4% | -38.0% | 29.9% | -3.08 | -4.49 | -0.57 | -2.4% | 111 | 30.6% | 0.48 | +9.0% |
| `alpha_5885_nasdaq_15m_comp_asymmetric_liquidity_dip_in_so` | NASDAQ | 15m | short_only | -11.1% | -15.5% | 11.6% | -2.95 | -2.42 | -4.06 | -5.2% | 132 | 31.1% | 0.57 | +9.2% |
| `alpha_5886_nasdaq_5m_gp_ema20_min2_max2_volr_12_0_5_lo` | NASDAQ | 5m | long_only | -15.9% | -21.9% | 17.3% | -2.95 | -2.35 | -4.32 | -7.5% | 105 | 43.8% | 0.47 | +9.1% |
| `alpha_5887_nasdaq_30m_liquidity_sweep_reversal_60_0_38_6_ls` | NASDAQ | 30m | long_short | -26.1% | -35.2% | 28.3% | -3.57 | -4.19 | -2.62 | -7.9% | 301 | 41.2% | 0.60 | +9.0% |
| `alpha_5888_nasdaq_4h_kalman_efficiency_trend_18_3_0_4_3_30_lo` | NASDAQ | 4h | long_only | +3.9% | +5.6% | 6.9% | 0.57 | 1.82 | -2.16 | -5.0% | 14 | 50.0% | 1.38 | +9.2% |
| `alpha_5889_nasdaq_4h_comp_hurst_vari_vwap_volum_dip_in_so` | NASDAQ | 4h | short_only | -2.0% | -2.9% | 7.5% | -0.30 | -1.28 | 1.46 | +3.0% | 13 | 61.5% | 0.82 | +9.2% |
| `alpha_5890_nasdaq_1d_gp_ema20_min2_mul_volr_12_4_0_3_ls` | NASDAQ | 1d | long_short | +3.7% | +5.3% | 7.8% | 0.39 | -0.85 | 1.72 | +8.9% | 2 | 50.0% | 1.87 | +9.4% |
| `alpha_5891_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust` | NASDAQ | 1h | long_only | -5.4% | -7.6% | 7.1% | -0.92 | -0.53 | -1.73 | -3.3% | 57 | 49.1% | 0.75 | +9.0% |
| `alpha_5892_nasdaq_30m_comp_hurst_vari_vwap_volum_dip_in_so` | NASDAQ | 30m | short_only | -16.3% | -22.4% | 16.8% | -2.87 | -3.88 | -0.75 | -1.5% | 109 | 45.0% | 0.43 | +9.0% |
| `alpha_5893_nasdaq_15m_kalman_efficiency_trend_12_5_0_25_3_30_ls` | NASDAQ | 15m | long_short | -53.7% | -66.8% | 55.0% | -4.60 | -5.83 | -2.44 | -13.6% | 651 | 23.5% | 0.59 | +9.2% |
| `alpha_5894_nasdaq_30m_hurst_variance_regime_3_96_0_16_1_8_lo` | NASDAQ | 30m | long_only | -34.9% | -45.9% | 35.3% | -5.40 | -6.37 | -4.70 | -14.6% | 440 | 27.3% | 0.45 | +9.0% |
| `alpha_5895_nasdaq_15m_gp_ema20_min2_ret_32_sub_re_0_35_so` | NASDAQ | 15m | short_only | -11.8% | -16.5% | 20.6% | -0.91 | -3.01 | 1.89 | +9.4% | 166 | 25.9% | 0.80 | +9.2% |
| `alpha_5896_nasdaq_1h_kalman_efficiency_trend_12_8_0_55_3_30_lo` | NASDAQ | 1h | long_only | -3.4% | -4.9% | 14.5% | -0.30 | 1.09 | -3.03 | -9.5% | 70 | 35.7% | 0.92 | +9.0% |
| `alpha_5897_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti` | NASDAQ | 4h | long_short | -2.1% | -3.1% | 5.2% | -0.58 | -1.44 | 0.22 | +0.3% | 7 | 14.3% | 0.60 | +9.2% |
| `alpha_5898_nasdaq_30m_asymmetric_semivariance_36_0_32_momentum_l` | NASDAQ | 30m | long_short | -28.9% | -38.6% | 29.4% | -2.53 | -2.76 | -2.18 | -10.1% | 294 | 32.3% | 0.69 | +9.0% |
| `alpha_5899_nasdaq_1h_comp_rsi_regime_vwap_volum_filter_so` | NASDAQ | 1h | short_only | -15.5% | -21.5% | 18.3% | -1.84 | -3.67 | 0.68 | +2.1% | 124 | 37.1% | 0.67 | +9.0% |
| `alpha_5900_nasdaq_30m_liquidity_sweep_reversal_60_0_38_10_ls` | NASDAQ | 30m | long_short | -26.1% | -35.1% | 31.0% | -3.23 | -4.12 | -1.53 | -4.8% | 251 | 42.6% | 0.61 | +9.0% |
| `alpha_5901_nasdaq_4h_hurst_variance_regime_3_48_0_12_1_6_so` | NASDAQ | 4h | short_only | -16.5% | -22.7% | 22.0% | -2.32 | -4.36 | 2.08 | +4.9% | 118 | 33.9% | 0.59 | +9.2% |
| `alpha_5902_nasdaq_5m_gp_ema20_min2_max2_volr_8_3_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.1% |
| `alpha_5903_nasdaq_5m_comp_kalman_eff_vwap_volum_filter_so` | NASDAQ | 5m | short_only | -69.7% | -81.9% | 69.7% | -16.71 | -17.56 | -15.50 | -32.2% | 1,135 | 22.3% | 0.30 | +9.1% |
| `alpha_5904_nasdaq_1h_hurst_variance_regime_4_48_0_12_1_6_ls` | NASDAQ | 1h | long_short | -59.3% | -72.4% | 60.3% | -6.81 | -5.53 | -9.56 | -34.4% | 715 | 31.9% | 0.49 | +9.0% |
| `alpha_5905_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt` | NASDAQ | 30m | long_only | -6.5% | -9.2% | 7.6% | -2.33 | -2.05 | -2.89 | -3.2% | 14 | 14.3% | 0.13 | +9.0% |
| `alpha_5906_nasdaq_4h_gp_ema20_min2_add_volr_12_4_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.2% |
| `alpha_5907_nasdaq_30m_kalman_efficiency_trend_28_5_0_4_3_30_so` | NASDAQ | 30m | short_only | -4.3% | -6.1% | 9.3% | -0.36 | -1.11 | 0.83 | +2.9% | 67 | 32.8% | 0.86 | +9.0% |
| `alpha_5908_nasdaq_1d_gp_sub_ema20_ret_4_min2_add_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +9.4% |
| `alpha_5909_nasdaq_15m_comp_asymmetric_ibs_revers_dip_in_so` | NASDAQ | 15m | short_only | -70.9% | -82.9% | 71.0% | -14.97 | -19.61 | -9.65 | -27.5% | 1,157 | 24.8% | 0.26 | +9.2% |
| `alpha_5910_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | NASDAQ | 1h | long_only | -2.1% | -2.9% | 5.7% | -0.65 | -1.03 | 1.08 | +0.5% | 33 | 42.4% | 0.78 | +9.0% |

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

- `alpha_5743_nasdaq_1d_gp_ema20_min2_fundz_42_neg_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5762_nasdaq_1d_gp_ema20_min2_sub_vsurge_36_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_5636_nasdaq_1d_gp_ema20_min2_diff4_wick_1_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_5890_nasdaq_1d_gp_ema20_min2_mul_volr_12_4_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5603_nasdaq_1d_gp_ema20_min2_ret_16_sub_vo_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_5876_nasdaq_1d_gp_ema20_min2_sub_fundz_21_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5735_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_5889_nasdaq_4h_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_5769_xauusd_1d_kalman_efficiency_trend_28_8_0_4_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5816_ethusdt_1d_gp_ema20_min2_ret_32_sub_vo_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_5619_nasdaq_4h_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5530_ethusdt_1d_gp_ema20_min2_ret_32_sub_re_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_5812_ethusdt_1h_gp_ema20_min2_mul_volr_12_4_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5710_nasdaq_4h_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_5546_ethusdt_30m_gp_ema20_min2_max2_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5882_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_5750_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_5640_xauusd_1d_kalman_efficiency_trend_28_8_0_25_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5509_xauusd_1d_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5506_xauusd_1d_kalman_efficiency_trend_28_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5698_ethusdt_30m_asymmetric_semivariance_36_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5576_ethusdt_30m_asymmetric_semivariance_24_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5776_xauusd_30m_gp_ema20_min2_sub_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5863_nasdaq_4h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_5835_ethusdt_1d_gp_ema20_min2_max2_fundz_9_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_5841_ethusdt_1h_gp_ema20_min2_sub_volr_12_4_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5519_xauusd_1d_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `TRADES_LT_30`
- `alpha_5528_ethusdt_30m_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5677_ethusdt_1h_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5682_ethusdt_30m_asymmetric_semivariance_24_0_42_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5642_xauusd_1d_gp_ema20_min2_ema8_ret_16_s_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5826_ethusdt_1h_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5842_ethusdt_30m_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5512_xauusd_30m_gp_ema20_min2_gt05_ret_32_s_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5799_ethusdt_15m_kalman_efficiency_trend_12_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5584_nasdaq_4h_gp_ema20_min2_mul_volr_6_24_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_5800_ethusdt_30m_asymmetric_semivariance_36_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5897_nasdaq_4h_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_5807_ethusdt_15m_gp_ema20_min2_max2_ret_8_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5834_ethusdt_4h_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5647_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30`
- `alpha_5543_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_5703_ethusdt_15m_gp_ema20_min2_ema8_ret_32_s_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5858_nasdaq_4h_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5524_xauusd_4h_hurst_variance_regime_4_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_5508_xauusd_4h_gp_ema20_min2_tanh_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5527_ethusdt_4h_gp_ema20_min2_ret_16_sub_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5575_ethusdt_4h_gp_ema20_min2_ema20_wick_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5580_nasdaq_1d_gp_ema20_min2_mul_fundz_42_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5581_nasdaq_4h_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5588_nasdaq_5m_gp_ema20_min2_neg_wick_4_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5608_nasdaq_30m_gp_ema20_min2_gt05_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5613_nasdaq_5m_gp_ema20_min2_fundz_9_tanh_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5617_nasdaq_1d_gp_ema20_min2_mul_eff_16_ef_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5633_nasdaq_4h_gp_ema20_min2_sub_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5646_xauusd_30m_gp_ema20_min2_ltm05_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5650_xauusd_5m_gp_ema20_min2_gt05_wick_1_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5662_ethusdt_4h_gp_ema20_min2_sub_ret_8_fun_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5674_ethusdt_5m_gp_ema20_min2_gt05_ret_8_wi_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5684_ethusdt_1d_gp_ema20_min2_ema20_wick_12_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5706_nasdaq_4h_gp_ema20_min2_gt05_ret_32_m_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5708_nasdaq_1d_gp_ema20_min2_gt05_wick_1_l_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5726_nasdaq_1h_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5729_nasdaq_1d_gp_ema20_min2_mul_fundz_21_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5734_nasdaq_30m_gp_ema20_min2_add_fundz_9_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5738_nasdaq_5m_gp_ema20_min2_sub_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5755_nasdaq_4h_gp_ema20_min2_mul_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5758_nasdaq_5m_gp_ema20_min2_tanh_eff_8_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5789_xauusd_1d_gp_ema20_max2_mul_ret_32_wi_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5792_xauusd_30m_gp_ema20_min2_mul_wick_1_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5794_ethusdt_4h_gp_ema20_min2_sub_fundz_9_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5797_ethusdt_1d_gp_ema20_min2_gt05_volr_8_3_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5825_ethusdt_5m_gp_ema20_min2_ema20_wick_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5845_ethusdt_4h_gp_ema20_min2_sub_ret_16_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5853_nasdaq_4h_gp_ema20_min2_tanh_wick_1_v_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5855_nasdaq_1d_gp_ema20_mul_min2_volr_12_4_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5902_nasdaq_5m_gp_ema20_min2_max2_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5906_nasdaq_4h_gp_ema20_min2_add_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5908_nasdaq_1d_gp_sub_ema20_ret_4_min2_add_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5780_xauusd_5m_gp_ema20_min2_ema8_wick_4_l_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5534_ethusdt_5m_gp_ema20_max2_min2_fundz_9_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5822_ethusdt_30m_gp_ema20_min2_sub_ret_16_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5565_ethusdt_1d_gp_ema20_min2_mul_eff_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5549_ethusdt_1d_gp_ema20_min2_gt10_ret_16_v_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5795_ethusdt_30m_kalman_efficiency_trend_28_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5551_ethusdt_15m_kalman_efficiency_trend_12_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5782_xauusd_1d_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5759_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5844_ethusdt_30m_asymmetric_semivariance_36_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5567_ethusdt_4h_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5774_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5668_ethusdt_30m_asymmetric_semivariance_24_0_42_momentum`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5747_nasdaq_15m_gp_ema20_min2_ret_32_sub_re_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5772_xauusd_1d_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5645_xauusd_4h_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5568_ethusdt_15m_kalman_efficiency_trend_12_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5854_nasdaq_30m_asymmetric_semivariance_36_0_32_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5781_xauusd_1h_kalman_efficiency_trend_18_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5555_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5529_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5745_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5803_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5535_ethusdt_1h_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5700_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5784_xauusd_15m_gp_ema20_min2_sub_ret_16_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5533_ethusdt_30m_asymmetric_semivariance_24_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5828_ethusdt_30m_asymmetric_semivariance_36_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5609_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5813_ethusdt_30m_asymmetric_semivariance_36_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5836_ethusdt_15m_kalman_efficiency_trend_12_3_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5804_ethusdt_30m_liquidity_sweep_reversal_40_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5764_nasdaq_30m_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5516_xauusd_1d_hurst_variance_regime_4_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5871_nasdaq_15m_gp_ema20_min2_sub_ret_4_vsu_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5655_xauusd_1d_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5712_nasdaq_15m_kalman_efficiency_trend_12_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5517_xauusd_5m_gp_ema20_min2_mul_ret_8_vol_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5574_ethusdt_1h_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5665_ethusdt_1d_gp_ema20_min2_mul_fundz_42_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5810_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5637_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5615_nasdaq_30m_asymmetric_semivariance_24_0_32_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5592_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5837_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5562_ethusdt_30m_asymmetric_semivariance_24_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5814_ethusdt_1h_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5573_ethusdt_30m_kalman_efficiency_trend_40_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5599_nasdaq_1h_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5787_xauusd_1d_liquidity_sweep_reversal_60_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5515_xauusd_4h_liquidity_sweep_reversal_60_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5718_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5536_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5884_nasdaq_30m_asymmetric_semivariance_36_0_42_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5671_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5607_nasdaq_15m_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5824_ethusdt_30m_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5709_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5626_nasdaq_1h_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5701_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5785_xauusd_1h_comp_asymmetric_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5702_ethusdt_4h_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5892_nasdaq_30m_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5570_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5856_nasdaq_1h_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5548_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5689_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5786_xauusd_4h_hurst_variance_regime_3_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5821_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5648_xauusd_4h_liquidity_sweep_reversal_60_0_38_10_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5627_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5704_ethusdt_15m_kalman_efficiency_trend_12_3_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5521_xauusd_1d_liquidity_sweep_reversal_40_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5686_ethusdt_30m_liquidity_sweep_reversal_40_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5654_xauusd_4h_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5583_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5667_ethusdt_15m_kalman_efficiency_trend_12_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5840_ethusdt_4h_vwap_volume_dislocation_72_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5680_ethusdt_15m_gp_ema20_min2_add_wick_12_w_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5737_nasdaq_30m_comp_rsi_regime_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5775_xauusd_1h_liquidity_sweep_reversal_16_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5832_ethusdt_15m_gp_ema20_min2_sub_ret_4_wic_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5692_ethusdt_30m_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5857_nasdaq_30m_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5540_ethusdt_15m_gp_ema20_min2_fundz_42_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5532_ethusdt_15m_kalman_efficiency_trend_12_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5556_ethusdt_30m_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5569_ethusdt_15m_gp_ema20_min2_fundz_9_neg_w_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5808_ethusdt_15m_comp_rsi_regime_vwap_volum_dip_in_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5632_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5670_ethusdt_30m_liquidity_sweep_reversal_24_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5644_xauusd_1h_comp_rsi_regime_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5545_ethusdt_15m_comp_rsi_regime_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5783_xauusd_4h_liquidity_sweep_reversal_60_0_38_16_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5693_ethusdt_5m_gp_ema20_min2_fundz_9_ret_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5849_ethusdt_5m_gp_ema20_min2_ret_16_ret_8_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5656_xauusd_4h_hurst_variance_regime_3_96_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5523_xauusd_1h_gp_ema20_min2_mul_ret_32_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5848_ethusdt_1h_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5657_xauusd_1d_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5601_nasdaq_4h_kalman_efficiency_trend_12_5_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5666_ethusdt_4h_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5597_nasdaq_15m_gp_ema20_min2_ret_8_sub_ret_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5539_ethusdt_5m_comp_kalman_eff_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5877_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5596_nasdaq_1h_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5740_nasdaq_30m_asymmetric_semivariance_24_0_42_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5850_ethusdt_4h_hurst_variance_regime_3_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5679_ethusdt_4h_hurst_variance_regime_3_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5900_nasdaq_30m_liquidity_sweep_reversal_60_0_38_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5625_nasdaq_4h_hurst_variance_regime_8_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5559_ethusdt_5m_gp_ema20_min2_mul_ret_8_wic_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5561_ethusdt_4h_hurst_variance_regime_3_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5589_nasdaq_4h_hurst_variance_regime_8_72_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5744_nasdaq_1h_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5605_nasdaq_4h_hurst_variance_regime_8_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5544_ethusdt_4h_hurst_variance_regime_3_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5891_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5564_ethusdt_30m_liquidity_sweep_reversal_40_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5831_ethusdt_30m_liquidity_sweep_reversal_24_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5874_nasdaq_4h_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5691_ethusdt_4h_hurst_variance_regime_3_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5715_nasdaq_4h_hurst_variance_regime_8_96_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5690_ethusdt_30m_gp_ema20_add_max2_fundz_42_0_5_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5847_ethusdt_30m_liquidity_sweep_reversal_40_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5714_nasdaq_5m_gp_ema20_min2_neg_wick_12_v_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5756_nasdaq_1h_comp_kalman_eff_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5695_ethusdt_15m_comp_heiken_ma_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5875_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5731_nasdaq_4h_hurst_variance_regime_8_96_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5809_ethusdt_4h_hurst_variance_regime_3_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5873_nasdaq_1h_comp_kalman_eff_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5763_nasdaq_1h_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5757_nasdaq_4h_hurst_variance_regime_8_96_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5616_nasdaq_4h_kalman_efficiency_trend_12_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5604_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5823_ethusdt_4h_hurst_variance_regime_3_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5724_nasdaq_30m_asymmetric_semivariance_36_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5550_ethusdt_30m_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5870_nasdaq_30m_asymmetric_semivariance_36_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5888_nasdaq_4h_kalman_efficiency_trend_18_3_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5898_nasdaq_30m_asymmetric_semivariance_36_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5881_nasdaq_30m_gp_ema20_min2_max2_ret_32_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5611_nasdaq_30m_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5623_nasdaq_15m_kalman_efficiency_trend_12_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5673_ethusdt_1h_hurst_variance_regime_6_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5618_nasdaq_1h_kalman_efficiency_trend_40_5_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5868_nasdaq_30m_liquidity_sweep_reversal_24_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5860_nasdaq_1h_hurst_variance_regime_8_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5699_ethusdt_30m_liquidity_sweep_reversal_40_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5600_nasdaq_30m_hurst_variance_regime_3_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5751_nasdaq_30m_liquidity_sweep_reversal_60_0_28_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5859_nasdaq_15m_kalman_efficiency_trend_12_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5843_ethusdt_1h_hurst_variance_regime_8_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5802_ethusdt_1h_hurst_variance_regime_6_96_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5893_nasdaq_15m_kalman_efficiency_trend_12_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5767_nasdaq_15m_kalman_efficiency_trend_12_3_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5883_nasdaq_1h_hurst_variance_regime_8_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5629_nasdaq_30m_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5827_ethusdt_15m_comp_heiken_ma_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5598_nasdaq_30m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5739_nasdaq_30m_liquidity_sweep_reversal_40_0_38_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5887_nasdaq_30m_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5675_ethusdt_15m_comp_rsi_regime_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5585_nasdaq_30m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5722_nasdaq_30m_liquidity_sweep_reversal_24_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5560_ethusdt_15m_comp_rsi_regime_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5727_nasdaq_4h_kalman_efficiency_trend_12_8_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5638_nasdaq_4h_kalman_efficiency_trend_12_8_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5817_ethusdt_30m_liquidity_sweep_reversal_24_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5839_ethusdt_30m_hurst_variance_regime_3_72_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5728_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5815_ethusdt_30m_hurst_variance_regime_3_48_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5905_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5752_nasdaq_1h_hurst_variance_regime_8_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5553_ethusdt_5m_comp_kalman_eff_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5798_ethusdt_5m_comp_kalman_eff_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5741_nasdaq_15m_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5742_nasdaq_4h_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5896_nasdaq_1h_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5721_nasdaq_1h_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5602_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5696_ethusdt_1h_hurst_variance_regime_6_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5557_ethusdt_1h_hurst_variance_regime_6_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5537_ethusdt_30m_liquidity_sweep_reversal_24_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5846_ethusdt_15m_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5577_ethusdt_1h_hurst_variance_regime_3_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5723_nasdaq_15m_gp_ema20_min2_max2_volr_12_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5571_ethusdt_30m_hurst_variance_regime_3_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5538_ethusdt_1h_hurst_variance_regime_3_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5681_ethusdt_1h_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5869_nasdaq_1h_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5635_nasdaq_15m_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5620_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5552_ethusdt_30m_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5829_ethusdt_1h_hurst_variance_regime_3_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5885_nasdaq_15m_comp_asymmetric_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5628_nasdaq_5m_gp_sub_ema20_ret_4_max2_min_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5805_ethusdt_5m_gp_ema20_min2_fundz_9_sub_v_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5711_nasdaq_30m_asymmetric_semivariance_24_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5688_ethusdt_5m_comp_kalman_eff_vwap_volum_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5765_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5669_ethusdt_5m_comp_kalman_eff_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5766_nasdaq_30m_asymmetric_semivariance_24_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5748_nasdaq_30m_hurst_variance_regime_3_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5886_nasdaq_5m_gp_ema20_min2_max2_volr_12_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5572_ethusdt_5m_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5820_ethusdt_5m_comp_kalman_eff_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5861_nasdaq_5m_gp_ema20_sub_gt05_volr_8_32_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5683_ethusdt_30m_hurst_variance_regime_3_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5894_nasdaq_30m_hurst_variance_regime_3_96_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5713_nasdaq_1h_hurst_variance_regime_8_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5631_nasdaq_1h_hurst_variance_regime_8_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5614_nasdaq_15m_comp_heiken_ma_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5736_nasdaq_1h_hurst_variance_regime_8_72_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5761_nasdaq_15m_comp_rsi_regime_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5587_nasdaq_1h_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5610_nasdaq_1h_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5838_ethusdt_5m_comp_kalman_eff_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5725_nasdaq_30m_hurst_variance_regime_3_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5630_nasdaq_5m_comp_kalman_eff_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5591_nasdaq_15m_comp_rsi_regime_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5622_nasdaq_30m_hurst_variance_regime_3_72_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5717_nasdaq_15m_comp_rsi_regime_impulse_ef_agree_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5864_nasdaq_15m_comp_rsi_regime_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5606_nasdaq_5m_comp_kalman_eff_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5872_nasdaq_30m_hurst_variance_regime_3_96_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5904_nasdaq_1h_hurst_variance_regime_4_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5909_nasdaq_15m_comp_asymmetric_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5594_nasdaq_5m_comp_kalman_eff_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5867_nasdaq_5m_comp_kalman_eff_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5903_nasdaq_5m_comp_kalman_eff_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5720_nasdaq_5m_comp_kalman_eff_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5732_nasdaq_5m_comp_kalman_eff_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5753_nasdaq_5m_comp_kalman_eff_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5880_nasdaq_5m_comp_kalman_eff_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

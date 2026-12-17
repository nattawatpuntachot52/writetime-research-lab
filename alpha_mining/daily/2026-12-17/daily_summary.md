# Alpha_mining — Alpha Mining Daily Summary (2026-12-17)

- **Generated (UTC):** `2026-12-17T00:36:26Z`
- **Models Tested Today:** `134` (`ETHUSDT`: 53, `NASDAQ`: 60, `XAUUSD`: 21) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `5639`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=5639` trials = `0.850296`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-17 — 134 โมเดล)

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

- `alpha_5636_nasdaq_1d_gp_ema20_min2_diff4_wick_1_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_5603_nasdaq_1d_gp_ema20_min2_ret_16_sub_vo_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_5619_nasdaq_4h_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5530_ethusdt_1d_gp_ema20_min2_ret_32_sub_re_0_35_so`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_5546_ethusdt_30m_gp_ema20_min2_max2_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5509_xauusd_1d_comp_heiken_ma_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30`
- `alpha_5506_xauusd_1d_kalman_efficiency_trend_28_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5576_ethusdt_30m_asymmetric_semivariance_24_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5519_xauusd_1d_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `TRADES_LT_30`
- `alpha_5528_ethusdt_30m_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_5512_xauusd_30m_gp_ema20_min2_gt05_ret_32_s_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_5584_nasdaq_4h_gp_ema20_min2_mul_volr_6_24_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_5543_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_absor`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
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
- `alpha_5534_ethusdt_5m_gp_ema20_max2_min2_fundz_9_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5565_ethusdt_1d_gp_ema20_min2_mul_eff_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5549_ethusdt_1d_gp_ema20_min2_gt10_ret_16_v_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5551_ethusdt_15m_kalman_efficiency_trend_12_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5567_ethusdt_4h_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5568_ethusdt_15m_kalman_efficiency_trend_12_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5555_ethusdt_4h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5529_ethusdt_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5535_ethusdt_1h_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5533_ethusdt_30m_asymmetric_semivariance_24_0_22_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5609_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5516_xauusd_1d_hurst_variance_regime_4_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5517_xauusd_5m_gp_ema20_min2_mul_ret_8_vol_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5574_ethusdt_1h_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5637_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5615_nasdaq_30m_asymmetric_semivariance_24_0_32_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5592_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5562_ethusdt_30m_asymmetric_semivariance_24_0_32_momentum`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5573_ethusdt_30m_kalman_efficiency_trend_40_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5599_nasdaq_1h_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5515_xauusd_4h_liquidity_sweep_reversal_60_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5536_ethusdt_4h_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5607_nasdaq_15m_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5626_nasdaq_1h_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5570_ethusdt_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5548_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5627_nasdaq_4h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5521_xauusd_1d_liquidity_sweep_reversal_40_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5583_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5540_ethusdt_15m_gp_ema20_min2_fundz_42_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5532_ethusdt_15m_kalman_efficiency_trend_12_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5556_ethusdt_30m_comp_rsi_regime_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5569_ethusdt_15m_gp_ema20_min2_fundz_9_neg_w_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5632_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5545_ethusdt_15m_comp_rsi_regime_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5523_xauusd_1h_gp_ema20_min2_mul_ret_32_wi_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5601_nasdaq_4h_kalman_efficiency_trend_12_5_0_4_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5597_nasdaq_15m_gp_ema20_min2_ret_8_sub_ret_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5539_ethusdt_5m_comp_kalman_eff_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5596_nasdaq_1h_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5625_nasdaq_4h_hurst_variance_regime_8_72_0_2_2_0_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5559_ethusdt_5m_gp_ema20_min2_mul_ret_8_wic_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5561_ethusdt_4h_hurst_variance_regime_3_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5589_nasdaq_4h_hurst_variance_regime_8_72_0_12_1_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5605_nasdaq_4h_hurst_variance_regime_8_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5544_ethusdt_4h_hurst_variance_regime_3_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5564_ethusdt_30m_liquidity_sweep_reversal_40_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5616_nasdaq_4h_kalman_efficiency_trend_12_5_0_55_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5604_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5550_ethusdt_30m_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5611_nasdaq_30m_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5623_nasdaq_15m_kalman_efficiency_trend_12_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5618_nasdaq_1h_kalman_efficiency_trend_40_5_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5600_nasdaq_30m_hurst_variance_regime_3_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5629_nasdaq_30m_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5598_nasdaq_30m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5585_nasdaq_30m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5560_ethusdt_15m_comp_rsi_regime_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5638_nasdaq_4h_kalman_efficiency_trend_12_8_0_25_3_30_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5553_ethusdt_5m_comp_kalman_eff_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5602_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5557_ethusdt_1h_hurst_variance_regime_6_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5537_ethusdt_30m_liquidity_sweep_reversal_24_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5577_ethusdt_1h_hurst_variance_regime_3_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5571_ethusdt_30m_hurst_variance_regime_3_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5538_ethusdt_1h_hurst_variance_regime_3_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5635_nasdaq_15m_comp_rsi_regime_vwap_volum_dip_in_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5620_nasdaq_1h_vwap_volume_dislocation_72_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5552_ethusdt_30m_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5628_nasdaq_5m_gp_sub_ema20_ret_4_max2_min_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5572_ethusdt_5m_comp_kalman_eff_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5631_nasdaq_1h_hurst_variance_regime_8_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5614_nasdaq_15m_comp_heiken_ma_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5587_nasdaq_1h_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5610_nasdaq_1h_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5630_nasdaq_5m_comp_kalman_eff_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5591_nasdaq_15m_comp_rsi_regime_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5622_nasdaq_30m_hurst_variance_regime_3_72_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5606_nasdaq_5m_comp_kalman_eff_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_5594_nasdaq_5m_comp_kalman_eff_donchian_b_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

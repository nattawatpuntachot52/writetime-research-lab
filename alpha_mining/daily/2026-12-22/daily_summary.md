# Alpha_mining — Alpha Mining Daily Summary (2026-12-22)

- **Generated (UTC):** `2026-12-22T12:37:35Z`
- **Models Tested Today:** `622` (`ETHUSDT`: 240, `NASDAQ`: 240, `XAUUSD`: 142) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `8758`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=8758` trials = `0.94608`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-22 — 622 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_8137_xauusd_1d_kalman_efficiency_trend_28_8_0_4_3_30_so` | XAUUSD | 1d | short_only | -28.3% | -5.4% | 38.4% | -0.57 | -1.23 | 0.20 | +3.1% | 17 | 11.8% | 0.31 | +93.8% |
| `alpha_8138_xauusd_4h_gp_ema20_min2_max2_ret_16_v_0_5_lo` | XAUUSD | 4h | long_only | -9.4% | -2.0% | 13.3% | -0.23 | -0.69 | -0.06 | -2.4% | 13 | 30.8% | 0.46 | +101.7% |
| `alpha_8139_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | XAUUSD | 4h | long_short | -3.7% | -0.8% | 14.7% | -0.12 | -0.83 | 1.27 | +11.6% | 104 | 52.9% | 0.92 | +101.7% |
| `alpha_8140_xauusd_1h_asymmetric_semivariance_24_0_32_momentum_lo` | XAUUSD | 1h | long_only | -9.0% | -2.3% | 33.2% | -0.07 | 0.02 | -0.20 | -7.4% | 560 | 38.6% | 0.97 | +103.5% |
| `alpha_8141_xauusd_30m_comp_asymmetric_vwap_volum_dip_in_lo` | XAUUSD | 30m | long_only | +16.4% | +5.2% | 3.1% | 1.40 | 1.71 | 1.10 | +4.9% | 90 | 52.2% | 2.18 | +82.8% |
| `alpha_8142_xauusd_30m_kalman_efficiency_trend_12_3_0_55_3_30_ls` | XAUUSD | 30m | long_short | -20.4% | -7.3% | 35.0% | -0.35 | -0.60 | 0.14 | +0.8% | 680 | 33.4% | 0.92 | +82.8% |
| `alpha_8143_xauusd_1d_hurst_variance_regime_3_48_0_12_1_6_so` | XAUUSD | 1d | short_only | -55.6% | -12.7% | 57.5% | -1.50 | -0.99 | -2.35 | -38.8% | 130 | 34.6% | 0.38 | +93.8% |
| `alpha_8144_xauusd_1h_liquidity_sweep_reversal_60_0_28_6_lo` | XAUUSD | 1h | long_only | -16.3% | -4.4% | 26.7% | -0.58 | -0.29 | -0.99 | -12.5% | 391 | 47.8% | 0.83 | +103.5% |
| `alpha_8145_xauusd_15m_gp_ema20_min2_add_wick_12_w_0_3_ls` | XAUUSD | 15m | long_short | -16.4% | -7.0% | 28.4% | -0.56 | -1.16 | 0.65 | +5.8% | 474 | 35.4% | 0.88 | +57.0% |
| `alpha_8146_xauusd_4h_comp_heiken_ma_vwap_volum_filter_lo` | XAUUSD | 4h | long_only | +35.6% | +6.3% | 12.7% | 0.66 | 0.45 | 1.01 | +20.7% | 250 | 51.6% | 1.34 | +101.7% |
| `alpha_8147_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti` | XAUUSD | 1d | long_short | +7.2% | +1.2% | 3.2% | 0.34 | 0.41 | 0.19 | +1.2% | 10 | 50.0% | 3.11 | +93.8% |
| `alpha_8148_xauusd_1h_kalman_efficiency_trend_40_8_0_4_3_30_so` | XAUUSD | 1h | short_only | -6.8% | -1.7% | 18.7% | -0.11 | -0.43 | 0.19 | +2.1% | 136 | 36.0% | 0.92 | +103.5% |
| `alpha_8149_xauusd_5m_gp_ema20_min2_gt05_eff_32_w_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +11.4% |
| `alpha_8150_xauusd_1d_comp_heiken_ma_donchian_b_filter_so` | XAUUSD | 1d | short_only | +10.1% | +1.6% | 12.8% | 0.24 | -0.14 | 0.75 | +15.0% | 19 | 42.1% | 1.58 | +93.8% |
| `alpha_8151_xauusd_4h_liquidity_sweep_reversal_60_0_28_10_ls` | XAUUSD | 4h | long_short | -6.7% | -1.4% | 33.3% | -0.07 | -0.15 | 0.05 | -0.4% | 241 | 47.7% | 0.96 | +101.7% |
| `alpha_8152_xauusd_4h_hurst_variance_regime_8_36_0_12_1_6_lo` | XAUUSD | 4h | long_only | -29.0% | -6.6% | 33.6% | -0.66 | -0.63 | -0.75 | -14.5% | 425 | 40.9% | 0.79 | +101.7% |
| `alpha_8153_xauusd_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | XAUUSD | 1h | long_short | -35.0% | -10.2% | 35.5% | -1.92 | -1.71 | -2.40 | -20.7% | 397 | 46.4% | 0.57 | +103.5% |
| `alpha_8154_xauusd_30m_gp_ema20_min2_min2_volr_6_2_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +82.8% |
| `alpha_8155_xauusd_4h_kalman_efficiency_trend_40_3_0_25_3_30_ls` | XAUUSD | 4h | long_short | +49.5% | +8.4% | 20.2% | 0.59 | 0.68 | 0.55 | +15.5% | 104 | 43.3% | 1.52 | +101.7% |
| `alpha_8156_xauusd_1h_asymmetric_semivariance_24_0_32_momentum_so` | XAUUSD | 1h | short_only | -27.3% | -7.7% | 38.9% | -0.51 | -1.23 | -0.01 | -3.1% | 557 | 36.3% | 0.84 | +103.5% |
| `alpha_8157_xauusd_1d_gp_ema20_min2_gt05_wick_12_0_35_so` | XAUUSD | 1d | short_only | -21.9% | -4.0% | 25.2% | -0.67 | -0.80 | -0.63 | -10.1% | 6 | 0.0% | 0.00 | +93.8% |
| `alpha_8158_xauusd_1h_comp_heiken_ma_vwap_volum_filter_lo` | XAUUSD | 1h | long_only | -27.9% | -7.8% | 30.6% | -0.86 | -1.30 | -0.22 | -3.8% | 810 | 37.6% | 0.84 | +103.5% |
| `alpha_8159_xauusd_30m_kalman_efficiency_trend_12_3_0_55_3_30_so` | XAUUSD | 30m | short_only | -16.8% | -5.9% | 29.0% | -0.54 | -1.73 | 0.72 | +9.2% | 311 | 28.9% | 0.84 | +82.8% |
| `alpha_8160_xauusd_1h_hurst_variance_regime_3_96_0_2_2_0_lo` | XAUUSD | 1h | long_only | -11.2% | -2.9% | 23.8% | -0.47 | 0.82 | -2.29 | -20.1% | 734 | 52.5% | 0.90 | +103.5% |
| `alpha_8161_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b` | XAUUSD | 4h | long_short | -17.3% | -3.7% | 22.5% | -0.48 | -0.80 | -0.05 | -1.6% | 93 | 51.6% | 0.71 | +101.7% |
| `alpha_8162_xauusd_1d_hurst_variance_regime_3_48_0_16_1_8_so` | XAUUSD | 1d | short_only | -46.3% | -9.9% | 47.7% | -1.45 | -0.90 | -2.46 | -31.1% | 87 | 29.9% | 0.29 | +93.8% |
| `alpha_8163_xauusd_15m_gp_ema20_min2_ltm05_wick_12_0_3_ls` | XAUUSD | 15m | long_short | -14.8% | -6.3% | 23.3% | -0.53 | -0.88 | 0.07 | -0.0% | 490 | 37.4% | 0.89 | +57.0% |
| `alpha_8164_xauusd_4h_liquidity_sweep_reversal_60_0_28_16_ls` | XAUUSD | 4h | long_short | -17.5% | -3.8% | 42.9% | -0.23 | -0.34 | -0.08 | -4.1% | 204 | 52.5% | 0.89 | +101.7% |
| `alpha_8165_xauusd_30m_comp_asymmetric_ibs_revers_dip_in_lo` | XAUUSD | 30m | long_only | -14.9% | -5.2% | 27.8% | -0.51 | 0.40 | -2.31 | -20.4% | 2,312 | 49.6% | 0.93 | +82.8% |
| `alpha_8166_xauusd_1d_kalman_efficiency_trend_28_8_0_55_3_30_so` | XAUUSD | 1d | short_only | -22.3% | -4.1% | 32.3% | -0.45 | -1.06 | 0.17 | +2.4% | 14 | 14.3% | 0.38 | +93.8% |
| `alpha_8167_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti` | XAUUSD | 1d | long_only | +6.6% | +1.1% | 2.6% | 0.45 | 0.49 | 0.44 | +2.6% | 4 | 75.0% | 11.59 | +93.8% |
| `alpha_8168_xauusd_5m_gp_ema20_min2_ema8_wick_4_l_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +11.4% |
| `alpha_8169_xauusd_1h_asymmetric_semivariance_24_0_22_momentum_ls` | XAUUSD | 1h | long_short | -54.3% | -17.8% | 55.0% | -0.83 | -1.25 | -0.34 | -15.2% | 1,495 | 33.4% | 0.84 | +103.5% |
| `alpha_8170_xauusd_1h_liquidity_sweep_reversal_24_0_38_16_so` | XAUUSD | 1h | short_only | -42.0% | -12.7% | 50.8% | -1.21 | -1.76 | -0.38 | -7.1% | 507 | 48.3% | 0.71 | +103.5% |
| `alpha_8171_xauusd_4h_comp_rsi_regime_liquidity_dip_in_ls` | XAUUSD | 4h | long_short | -0.8% | -0.2% | 12.3% | -0.01 | 0.50 | -0.93 | -8.0% | 151 | 48.3% | 0.99 | +101.7% |
| `alpha_8172_xauusd_4h_hurst_variance_regime_8_36_0_16_1_8_lo` | XAUUSD | 4h | long_only | -25.4% | -5.7% | 29.4% | -0.61 | -0.38 | -0.99 | -16.6% | 384 | 41.9% | 0.80 | +101.7% |
| `alpha_8173_xauusd_1d_comp_hurst_vari_vwap_volum_dip_in_so` | XAUUSD | 1d | short_only | -14.6% | -2.6% | 28.2% | -0.17 | -0.47 | 0.17 | +2.8% | 20 | 45.0% | 0.70 | +93.8% |
| `alpha_8174_xauusd_1h_gp_ema20_min2_ret_16_tanh_v_0_3_ls` | XAUUSD | 1h | long_short | -21.1% | -5.8% | 38.4% | -0.37 | -1.19 | 0.30 | +5.1% | 351 | 35.6% | 0.87 | +103.5% |
| `alpha_8175_xauusd_30m_kalman_efficiency_trend_12_5_0_25_3_30_so` | XAUUSD | 30m | short_only | -39.5% | -15.4% | 47.8% | -1.16 | -2.54 | 0.40 | +5.4% | 544 | 26.5% | 0.74 | +82.8% |
| `alpha_8176_ethusdt_4h_gp_ema20_min2_add_ret_32_vo_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.1% |
| `alpha_8177_ethusdt_30m_kalman_efficiency_trend_40_5_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -25.9% | -9.5% | 45.3% | -0.13 | 0.17 | -0.89 | -25.9% | 250 | 32.4% | 0.97 | -30.0% |
| `alpha_8178_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus` | ETHUSDT | 15m | long_short | -98.2% | -80.5% | 98.4% | -4.01 | -4.11 | -3.80 | -63.8% | 4,357 | 36.2% | 0.77 | -49.6% |
| `alpha_8179_ethusdt_1h_gp_ema20_min2_sub_wick_4_vo_0_35_so` | ETHUSDT | 1h | short_only | -5.2% | -1.3% | 8.5% | -0.46 | 0.60 | -1.00 | -6.0% | 2 | 50.0% | 0.14 | +26.8% |
| `alpha_8180_ethusdt_5m_kalman_efficiency_trend_40_3_0_25_3_30_so` | ETHUSDT | 5m | short_only | -32.5% | -23.4% | 43.4% | -0.65 | -0.82 | -0.18 | -3.9% | 706 | 32.3% | 0.92 | -38.4% |
| `alpha_8181_ethusdt_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | ETHUSDT | 30m | long_only | -17.2% | -6.1% | 29.9% | -0.24 | -0.22 | -0.29 | -5.5% | 502 | 42.0% | 0.95 | -30.0% |
| `alpha_8182_ethusdt_1d_gp_ema20_min2_fundz_9_gt05_0_3_ls` | ETHUSDT | 1d | long_short | -82.4% | -25.2% | 88.7% | -0.31 | -0.38 | -0.13 | -25.2% | 70 | 47.1% | 0.78 | +163.2% |
| `alpha_8183_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria` | ETHUSDT | 15m | short_only | -89.5% | -60.0% | 91.7% | -1.85 | -2.17 | -1.04 | -31.4% | 1,407 | 53.1% | 0.75 | -49.6% |
| `alpha_8184_ethusdt_5m_comp_hurst_vari_liquidity_dip_in_ls` | ETHUSDT | 5m | long_short | -98.9% | -95.3% | 98.9% | -7.82 | -7.57 | -8.39 | -79.2% | 4,541 | 46.6% | 0.62 | -38.4% |
| `alpha_8185_ethusdt_1h_hurst_variance_regime_3_96_0_12_1_6_so` | ETHUSDT | 1h | short_only | -95.4% | -53.7% | 96.2% | -2.41 | -2.69 | -1.80 | -51.8% | 1,674 | 37.7% | 0.66 | +26.8% |
| `alpha_8186_ethusdt_15m_liquidity_sweep_reversal_60_0_28_6_lo` | ETHUSDT | 15m | long_only | -81.8% | -49.9% | 82.7% | -2.55 | -2.43 | -2.95 | -39.2% | 994 | 48.6% | 0.66 | -49.6% |
| `alpha_8187_ethusdt_15m_kalman_efficiency_trend_40_3_0_25_3_30_ls` | ETHUSDT | 15m | long_short | -26.7% | -11.9% | 62.2% | 0.01 | -0.14 | 0.44 | +7.7% | 808 | 30.4% | 1.00 | -49.6% |
| `alpha_8188_ethusdt_30m_gp_ema20_min2_sub_wick_4_ef_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -30.0% |
| `alpha_8189_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_absorpt` | ETHUSDT | 1h | long_short | -63.2% | -22.1% | 65.9% | -1.62 | -2.11 | -0.49 | -9.6% | 248 | 45.6% | 0.53 | +26.8% |
| `alpha_8190_ethusdt_5m_liquidity_sweep_reversal_16_0_38_10_so` | ETHUSDT | 5m | short_only | -94.5% | -85.9% | 94.6% | -5.98 | -6.05 | -5.87 | -52.2% | 3,120 | 43.8% | 0.64 | -38.4% |
| `alpha_8191_ethusdt_30m_hurst_variance_regime_8_36_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -95.6% | -64.5% | 96.2% | -2.43 | -2.16 | -3.07 | -68.9% | 2,224 | 42.4% | 0.74 | -30.0% |
| `alpha_8192_ethusdt_5m_gp_ema20_min2_max2_volr_6_2_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -38.4% |
| `alpha_8193_ethusdt_15m_asymmetric_semivariance_24_0_42_contraria` | ETHUSDT | 15m | short_only | -86.2% | -55.2% | 87.8% | -1.78 | -2.13 | -0.94 | -27.9% | 1,171 | 53.6% | 0.75 | -49.6% |
| `alpha_8194_ethusdt_5m_comp_hurst_vari_ibs_revers_dip_in_ls` | ETHUSDT | 5m | long_short | -100.0% | -100.0% | 100.0% | -23.52 | -22.47 | -26.37 | -98.1% | 13,956 | 35.4% | 0.41 | -38.4% |
| `alpha_8195_ethusdt_4h_gp_ema20_min2_fundz_21_mul_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.1% |
| `alpha_8196_ethusdt_15m_hurst_variance_regime_3_36_0_2_2_0_so` | ETHUSDT | 15m | short_only | -96.2% | -73.4% | 96.3% | -4.91 | -4.35 | -6.82 | -66.0% | 3,330 | 35.5% | 0.64 | -49.6% |
| `alpha_8197_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | long_short | -22.9% | -8.3% | 37.6% | -0.33 | -0.55 | 0.15 | +0.9% | 550 | 43.3% | 0.93 | -30.0% |
| `alpha_8198_ethusdt_30m_kalman_efficiency_trend_40_5_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -17.3% | -6.1% | 44.7% | -0.05 | 0.37 | -1.12 | -28.3% | 203 | 34.5% | 0.99 | -30.0% |
| `alpha_8199_ethusdt_1d_gp_ema20_min2_gt05_wick_12_0_35_so` | ETHUSDT | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +163.2% |
| `alpha_8200_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_absorpt` | ETHUSDT | 1h | long_short | -68.4% | -25.0% | 70.7% | -1.46 | -1.85 | -0.71 | -18.5% | 233 | 45.9% | 0.55 | +26.8% |
| `alpha_8201_ethusdt_5m_liquidity_sweep_reversal_16_0_38_16_so` | ETHUSDT | 5m | short_only | -95.1% | -87.0% | 95.2% | -4.91 | -4.69 | -5.52 | -60.2% | 2,705 | 45.8% | 0.67 | -38.4% |
| `alpha_8202_ethusdt_1h_hurst_variance_regime_8_72_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -97.5% | -60.2% | 97.8% | -1.99 | -1.91 | -2.19 | -71.6% | 2,002 | 41.4% | 0.74 | +26.8% |
| `alpha_8203_ethusdt_15m_kalman_efficiency_trend_12_3_0_55_3_30_lo` | ETHUSDT | 15m | long_only | -40.0% | -18.8% | 54.0% | -0.44 | -0.77 | 0.40 | +5.9% | 629 | 29.9% | 0.91 | -49.6% |
| `alpha_8204_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_lo` | ETHUSDT | 15m | long_only | -69.5% | -38.3% | 73.1% | -1.48 | -1.42 | -1.69 | -28.4% | 866 | 52.4% | 0.78 | -49.6% |
| `alpha_8205_ethusdt_5m_kalman_efficiency_trend_40_3_0_4_3_30_so` | ETHUSDT | 5m | short_only | -18.1% | -12.7% | 26.8% | -0.29 | -0.26 | -0.36 | -5.9% | 515 | 35.0% | 0.95 | -38.4% |
| `alpha_8206_ethusdt_15m_gp_ema20_min2_sub_vsurge_12_0_3_ls` | ETHUSDT | 15m | long_short | -14.2% | -6.0% | 23.6% | -0.39 | -0.63 | -0.03 | -1.4% | 234 | 42.7% | 0.88 | -49.6% |
| `alpha_8207_ethusdt_30m_hurst_variance_regime_8_36_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -91.4% | -55.7% | 92.6% | -1.96 | -1.76 | -2.44 | -59.2% | 2,040 | 42.1% | 0.77 | -30.0% |
| `alpha_8208_ethusdt_5m_comp_heiken_ma_vwap_volum_dip_in_so` | ETHUSDT | 5m | short_only | -21.7% | -15.3% | 22.0% | -3.88 | -4.33 | -2.96 | -5.9% | 236 | 25.4% | 0.37 | -38.4% |
| `alpha_8209_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria` | ETHUSDT | 15m | long_short | -98.8% | -83.3% | 98.9% | -2.95 | -3.29 | -2.03 | -55.7% | 2,950 | 57.1% | 0.75 | -49.6% |
| `alpha_8210_ethusdt_1h_gp_ema20_min2_fundz_9_sub_v_0_35_so` | ETHUSDT | 1h | short_only | -86.8% | -39.7% | 92.5% | -0.52 | -1.11 | 0.94 | +57.6% | 273 | 59.7% | 0.84 | +26.8% |
| `alpha_8211_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus` | ETHUSDT | 15m | long_only | -85.3% | -54.1% | 86.0% | -2.77 | -2.60 | -3.28 | -45.1% | 2,134 | 36.1% | 0.75 | -49.6% |
| `alpha_8212_ethusdt_4h_gp_ema20_min2_max2_fundz_42_0_45_so` | ETHUSDT | 4h | short_only | -62.1% | -17.6% | 81.6% | -0.33 | -0.39 | -0.19 | -18.8% | 78 | 39.7% | 0.75 | -61.1% |
| `alpha_8213_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | long_short | +11.5% | +3.7% | 30.7% | 0.27 | 0.39 | -0.02 | -3.4% | 503 | 46.5% | 1.06 | -30.0% |
| `alpha_8214_ethusdt_1h_hurst_variance_regime_8_96_0_12_1_6_ls` | ETHUSDT | 1h | long_short | -99.0% | -68.1% | 99.1% | -2.06 | -2.07 | -2.05 | -76.2% | 2,529 | 41.8% | 0.76 | +26.8% |
| `alpha_8215_ethusdt_30m_kalman_efficiency_trend_40_8_0_25_3_30_lo` | ETHUSDT | 30m | long_only | -34.2% | -13.0% | 58.6% | -0.15 | 0.11 | -0.90 | -28.2% | 323 | 30.0% | 0.96 | -30.0% |
| `alpha_8216_ethusdt_5m_liquidity_sweep_reversal_24_0_28_6_so` | ETHUSDT | 5m | short_only | -95.3% | -87.5% | 95.4% | -8.27 | -8.40 | -8.03 | -54.3% | 3,122 | 40.7% | 0.55 | -38.4% |
| `alpha_8217_ethusdt_1d_gp_ema20_min2_add_wick_12_w_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +163.2% |
| `alpha_8218_ethusdt_5m_comp_hurst_vari_liquidity_dip_in_lo` | ETHUSDT | 5m | long_only | -89.4% | -78.1% | 90.5% | -5.04 | -4.69 | -5.82 | -55.6% | 2,261 | 48.2% | 0.64 | -38.4% |
| `alpha_8219_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 1h | short_only | -75.0% | -29.3% | 78.2% | -1.19 | -1.43 | -0.68 | -23.4% | 564 | 58.3% | 0.73 | +26.8% |
| `alpha_8220_ethusdt_15m_hurst_variance_regime_3_72_0_12_1_6_lo` | ETHUSDT | 15m | long_only | -99.7% | -90.1% | 99.7% | -6.76 | -7.11 | -5.94 | -76.3% | 4,666 | 37.8% | 0.58 | -49.6% |
| `alpha_8221_ethusdt_15m_asymmetric_semivariance_24_0_42_contraria` | ETHUSDT | 15m | long_short | -97.8% | -78.8% | 98.1% | -2.57 | -2.97 | -1.49 | -45.6% | 2,415 | 56.1% | 0.76 | -49.6% |
| `alpha_8222_ethusdt_5m_kalman_efficiency_trend_40_3_0_55_3_30_so` | ETHUSDT | 5m | short_only | -20.7% | -14.5% | 26.4% | -0.42 | -0.39 | -0.52 | -6.7% | 390 | 33.3% | 0.93 | -38.4% |
| `alpha_8223_ethusdt_15m_liquidity_sweep_reversal_60_0_28_16_lo` | ETHUSDT | 15m | long_only | -70.6% | -39.2% | 75.3% | -1.29 | -1.17 | -1.72 | -30.7% | 771 | 54.0% | 0.79 | -49.6% |
| `alpha_8224_ethusdt_30m_gp_ema20_min2_max2_vsurge_3_0_5_lo` | ETHUSDT | 30m | long_only | +20.7% | +6.5% | 15.7% | 0.63 | 0.53 | 0.88 | +8.1% | 43 | 46.5% | 1.59 | -30.0% |
| `alpha_8225_ethusdt_30m_hurst_variance_regime_4_36_0_12_1_6_ls` | ETHUSDT | 30m | long_short | -99.9% | -91.5% | 99.9% | -4.61 | -4.69 | -4.42 | -86.8% | 6,328 | 41.1% | 0.71 | -30.0% |
| `alpha_8226_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_absorp` | ETHUSDT | 1h | short_only | -31.2% | -8.9% | 33.7% | -0.82 | -0.81 | -0.85 | -12.3% | 218 | 52.8% | 0.72 | +26.8% |
| `alpha_8227_ethusdt_4h_gp_ema20_add_mul_ret_16_wic_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.1% |
| `alpha_8228_ethusdt_15m_kalman_efficiency_trend_40_3_0_4_3_30_ls` | ETHUSDT | 15m | long_short | -29.3% | -13.1% | 55.6% | -0.07 | -0.12 | 0.07 | -3.7% | 587 | 32.2% | 0.99 | -49.6% |
| `alpha_8229_ethusdt_5m_comp_hurst_vari_donchian_b_filter_so` | ETHUSDT | 5m | short_only | -84.0% | -71.1% | 84.3% | -5.93 | -5.16 | -8.61 | -46.5% | 1,783 | 27.1% | 0.59 | -38.4% |
| `alpha_8230_ethusdt_5m_liquidity_sweep_reversal_24_0_28_10_so` | ETHUSDT | 5m | short_only | -92.1% | -82.0% | 92.5% | -5.19 | -5.32 | -4.95 | -44.9% | 2,699 | 44.9% | 0.65 | -38.4% |
| `alpha_8231_ethusdt_1d_gp_ema20_min2_neg_ret_32_su_0_3_ls` | ETHUSDT | 1d | long_short | -59.0% | -13.8% | 96.0% | 0.46 | 0.55 | 0.08 | -25.9% | 25 | 48.0% | 0.86 | +163.2% |
| `alpha_8232_ethusdt_1h_hurst_variance_regime_8_96_0_16_1_8_ls` | ETHUSDT | 1h | long_short | -97.7% | -60.9% | 97.9% | -1.90 | -1.81 | -2.11 | -72.9% | 2,151 | 41.6% | 0.76 | +26.8% |
| `alpha_8233_ethusdt_30m_kalman_efficiency_trend_40_8_0_4_3_30_lo` | ETHUSDT | 30m | long_only | -42.2% | -16.6% | 61.0% | -0.29 | -0.14 | -0.71 | -23.6% | 278 | 30.2% | 0.92 | -30.0% |
| `alpha_8234_ethusdt_15m_asymmetric_semivariance_36_0_22_contraria` | ETHUSDT | 15m | short_only | -82.4% | -50.6% | 85.5% | -1.20 | -1.40 | -0.69 | -25.5% | 1,085 | 54.5% | 0.80 | -49.6% |
| `alpha_8235_ethusdt_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | ETHUSDT | 30m | long_only | +7.0% | +2.3% | 34.9% | 0.21 | 0.81 | -1.47 | -23.6% | 434 | 44.0% | 1.05 | -30.0% |
| `alpha_8236_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus` | ETHUSDT | 15m | long_short | -94.9% | -70.2% | 96.5% | -2.36 | -2.45 | -2.14 | -52.9% | 3,931 | 34.6% | 0.84 | -49.6% |
| `alpha_8237_ethusdt_5m_gp_ema20_min2_mul_fundz_9_r_0_5_lo` | ETHUSDT | 5m | long_only | -0.7% | -0.5% | 1.3% | -0.50 | -0.60 | 0.00 | +0.0% | 2 | 50.0% | 0.35 | -38.4% |
| `alpha_8238_ethusdt_15m_liquidity_sweep_reversal_40_0_28_10_ls` | ETHUSDT | 15m | long_short | -97.5% | -77.5% | 97.5% | -3.26 | -3.58 | -2.39 | -50.3% | 2,310 | 49.4% | 0.71 | -49.6% |
| `alpha_8239_ethusdt_5m_kalman_efficiency_trend_40_5_0_25_3_30_so` | ETHUSDT | 5m | short_only | -38.3% | -27.9% | 47.1% | -0.73 | -0.72 | -0.76 | -11.6% | 819 | 31.4% | 0.91 | -38.4% |
| `alpha_8240_ethusdt_30m_hurst_variance_regime_8_36_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -90.4% | -54.1% | 92.1% | -1.96 | -1.77 | -2.41 | -57.0% | 1,822 | 40.7% | 0.76 | -30.0% |
| `alpha_8241_ethusdt_1h_gp_ema20_min2_sub_volr_6_24_0_3_ls` | ETHUSDT | 1h | long_short | +4.9% | +1.2% | 26.7% | 0.16 | 0.82 | -1.19 | -18.3% | 92 | 51.1% | 1.10 | +26.8% |
| `alpha_8242_ethusdt_5m_comp_heiken_ma_donchian_b_filter_so` | ETHUSDT | 5m | short_only | -93.0% | -83.6% | 94.2% | -4.61 | -4.90 | -3.88 | -46.2% | 2,226 | 25.4% | 0.69 | -38.4% |
| `alpha_8243_ethusdt_15m_asymmetric_semivariance_36_0_32_contraria` | ETHUSDT | 15m | short_only | -79.8% | -47.7% | 82.1% | -1.35 | -1.62 | -0.69 | -23.4% | 873 | 55.0% | 0.77 | -49.6% |
| `alpha_8244_ethusdt_4h_gp_ema20_min2_sub_ret_8_vol_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.1% |
| `alpha_8245_ethusdt_1h_hurst_variance_regime_8_96_0_2_2_0_ls` | ETHUSDT | 1h | long_short | -94.6% | -51.8% | 95.0% | -1.61 | -1.34 | -2.19 | -70.2% | 1,838 | 40.6% | 0.78 | +26.8% |
| `alpha_8246_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_absorp` | ETHUSDT | 1h | short_only | -49.0% | -15.5% | 51.9% | -1.00 | -0.94 | -1.13 | -24.4% | 214 | 57.9% | 0.65 | +26.8% |
| `alpha_8247_ethusdt_30m_kalman_efficiency_trend_40_8_0_55_3_30_lo` | ETHUSDT | 30m | long_only | -54.0% | -22.8% | 64.3% | -0.54 | -0.42 | -0.85 | -25.6% | 249 | 31.3% | 0.85 | -30.0% |
| `alpha_8248_ethusdt_5m_liquidity_sweep_reversal_24_0_28_16_so` | ETHUSDT | 5m | short_only | -91.0% | -80.4% | 92.0% | -4.13 | -4.09 | -4.24 | -49.2% | 2,345 | 47.7% | 0.70 | -38.4% |
| `alpha_8249_ethusdt_1d_gp_ema20_min2_ema8_ret_8_su_0_3_ls` | ETHUSDT | 1d | long_short | -57.1% | -13.2% | 91.0% | -0.02 | -0.51 | 1.77 | +168.3% | 19 | 57.9% | 1.30 | +163.2% |
| `alpha_8250_ethusdt_15m_hurst_variance_regime_3_72_0_16_1_8_lo` | ETHUSDT | 15m | long_only | -98.4% | -81.2% | 98.4% | -5.66 | -6.28 | -4.29 | -61.9% | 3,560 | 36.4% | 0.60 | -49.6% |
| `alpha_8251_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | long_only | -19.9% | -7.1% | 27.1% | -0.44 | -0.57 | -0.12 | -2.3% | 312 | 44.2% | 0.89 | -30.0% |
| `alpha_8252_ethusdt_15m_kalman_efficiency_trend_40_3_0_55_3_30_ls` | ETHUSDT | 15m | long_short | -18.6% | -8.0% | 48.6% | 0.01 | 0.16 | -0.41 | -14.3% | 458 | 33.8% | 1.00 | -49.6% |
| `alpha_8253_ethusdt_5m_comp_hurst_vari_liquidity_dip_in_so` | ETHUSDT | 5m | short_only | -89.7% | -78.6% | 90.0% | -5.60 | -5.37 | -6.11 | -53.2% | 2,280 | 45.0% | 0.59 | -38.4% |
| `alpha_8254_ethusdt_15m_liquidity_sweep_reversal_40_0_28_16_ls` | ETHUSDT | 15m | long_short | -97.1% | -76.4% | 97.3% | -2.69 | -3.03 | -1.75 | -43.9% | 1,991 | 52.2% | 0.75 | -49.6% |
| `alpha_8255_ethusdt_30m_gp_ema20_min2_add_volr_6_24_0_45_so` | ETHUSDT | 30m | short_only | -32.7% | -12.3% | 59.7% | -0.25 | -0.03 | -0.92 | -22.2% | 536 | 44.0% | 0.94 | -30.0% |
| `alpha_8256_nasdaq_4h_gp_ema20_min2_gt05_volr_6_2_0_45_so` | NASDAQ | 4h | short_only | -5.9% | -8.2% | 5.9% | -2.26 | -2.71 | 0.00 | +0.0% | 3 | 0.0% | 0.00 | +15.5% |
| `alpha_8257_nasdaq_1h_gp_ema20_min2_gt05_ret_32_s_0_35_so` | NASDAQ | 1h | short_only | -3.0% | -4.3% | 4.5% | -1.61 | -1.93 | 0.00 | +0.0% | 5 | 0.0% | 0.00 | +15.3% |
| `alpha_8258_nasdaq_15m_asymmetric_semivariance_60_0_32_momentum_s` | NASDAQ | 15m | short_only | -30.0% | -39.5% | 30.3% | -3.40 | -4.87 | -0.80 | -3.1% | 152 | 30.9% | 0.50 | +15.5% |
| `alpha_8259_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 30m | short_only | -15.4% | -21.0% | 15.8% | -2.35 | -3.36 | -0.46 | -1.2% | 167 | 36.5% | 0.64 | +15.3% |
| `alpha_8260_nasdaq_1d_gp_ema20_min2_max2_wick_1_w_0_3_ls` | NASDAQ | 1d | long_short | +3.3% | +4.7% | 7.8% | 0.36 | -0.84 | 1.65 | +8.4% | 2 | 50.0% | 1.78 | +15.7% |
| `alpha_8261_nasdaq_5m_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 5m | short_only | -80.8% | -90.2% | 80.8% | -19.63 | -23.63 | -13.85 | -34.9% | 1,810 | 20.4% | 0.26 | +15.4% |
| `alpha_8262_nasdaq_30m_kalman_efficiency_trend_28_5_0_55_3_30_lo` | NASDAQ | 30m | long_only | -6.2% | -8.6% | 15.4% | -0.69 | -0.18 | -1.81 | -4.8% | 78 | 33.3% | 0.83 | +15.3% |
| `alpha_8263_nasdaq_1h_hurst_variance_regime_4_36_0_12_1_6_so` | NASDAQ | 1h | short_only | -37.1% | -48.0% | 38.0% | -4.80 | -4.74 | -5.19 | -17.7% | 407 | 33.9% | 0.51 | +15.3% |
| `alpha_8264_nasdaq_5m_comp_heiken_ma_ibs_revers_dip_in_ls` | NASDAQ | 5m | long_short | -100.0% | -100.0% | 100.0% | -87.43 | -93.26 | -78.56 | -96.6% | 11,754 | 10.3% | 0.08 | +15.4% |
| `alpha_8265_nasdaq_15m_liquidity_sweep_reversal_24_0_38_6_lo` | NASDAQ | 15m | long_only | -35.1% | -45.6% | 35.5% | -5.98 | -5.41 | -7.30 | -18.6% | 412 | 35.0% | 0.42 | +15.5% |
| `alpha_8266_nasdaq_15m_kalman_efficiency_trend_18_8_0_25_3_30_ls` | NASDAQ | 15m | long_short | -42.6% | -54.3% | 47.1% | -3.02 | -4.36 | -0.92 | -6.7% | 491 | 26.1% | 0.67 | +15.5% |
| `alpha_8267_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 1h | long_only | -5.9% | -8.3% | 8.6% | -1.32 | 0.18 | -4.07 | -6.3% | 38 | 55.3% | 0.60 | +15.3% |
| `alpha_8268_nasdaq_30m_hurst_variance_regime_4_36_0_16_1_8_ls` | NASDAQ | 30m | long_short | -74.0% | -85.0% | 74.0% | -11.74 | -11.69 | -12.22 | -39.1% | 1,247 | 28.8% | 0.40 | +15.3% |
| `alpha_8269_nasdaq_5m_gp_ema20_min2_ret_32_sub_vo_0_45_so` | NASDAQ | 5m | short_only | -63.6% | -76.0% | 63.9% | -7.71 | -11.74 | -3.30 | -16.8% | 879 | 21.2% | 0.45 | +15.4% |
| `alpha_8270_nasdaq_15m_comp_hurst_vari_ibs_revers_dip_in_so` | NASDAQ | 15m | short_only | -73.2% | -84.3% | 73.3% | -17.25 | -17.78 | -16.09 | -31.3% | 1,335 | 19.2% | 0.23 | +15.5% |
| `alpha_8271_nasdaq_5m_kalman_efficiency_trend_12_8_0_4_3_30_ls` | NASDAQ | 5m | long_short | -87.4% | -94.6% | 87.6% | -12.94 | -15.66 | -8.91 | -41.1% | 1,837 | 20.6% | 0.43 | +15.4% |
| `alpha_8272_nasdaq_30m_gp_ema20_min2_gt05_wick_4_m_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.3% |
| `alpha_8273_nasdaq_15m_asymmetric_semivariance_60_0_32_momentum_l` | NASDAQ | 15m | long_short | -21.7% | -29.1% | 27.5% | -1.72 | -1.69 | -1.82 | -9.0% | 329 | 28.9% | 0.78 | +15.5% |
| `alpha_8274_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_absorp` | NASDAQ | 15m | long_only | -1.0% | -1.4% | 4.6% | -0.43 | -1.75 | 1.62 | +1.4% | 79 | 35.4% | 0.88 | +15.5% |
| `alpha_8275_nasdaq_1h_hurst_variance_regime_4_36_0_16_1_8_so` | NASDAQ | 1h | short_only | -36.6% | -47.4% | 37.4% | -5.55 | -5.75 | -5.55 | -16.1% | 350 | 30.0% | 0.44 | +15.3% |
| `alpha_8276_nasdaq_4h_gp_ema20_min2_gt05_volr_8_3_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8277_nasdaq_5m_liquidity_sweep_reversal_16_0_28_10_so` | NASDAQ | 5m | short_only | -76.5% | -87.0% | 76.6% | -15.16 | -19.50 | -9.46 | -29.4% | 1,550 | 25.9% | 0.33 | +15.4% |
| `alpha_8278_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 30m | long_only | -31.5% | -41.3% | 33.9% | -5.41 | -6.09 | -4.06 | -8.9% | 289 | 31.5% | 0.48 | +15.3% |
| `alpha_8279_nasdaq_1d_gp_ema20_min2_sub_ret_8_wic_0_3_ls` | NASDAQ | 1d | long_short | +5.3% | +7.5% | 10.6% | 0.44 | -0.33 | 1.72 | +9.6% | 2 | 50.0% | 2.43 | +15.7% |
| `alpha_8280_nasdaq_15m_hurst_variance_regime_3_36_0_2_2_0_ls` | NASDAQ | 15m | long_short | -86.6% | -94.1% | 86.6% | -15.69 | -18.02 | -11.70 | -40.5% | 2,040 | 20.6% | 0.30 | +15.5% |
| `alpha_8281_nasdaq_5m_comp_rsi_regime_vwap_volum_dip_in_so` | NASDAQ | 5m | short_only | -0.9% | -1.2% | 0.9% | -2.18 | -2.62 | 0.00 | +0.0% | 5 | 0.0% | 0.00 | +15.4% |
| `alpha_8282_nasdaq_30m_kalman_efficiency_trend_28_8_0_25_3_30_lo` | NASDAQ | 30m | long_only | -1.9% | -2.7% | 17.0% | -0.12 | 0.75 | -1.70 | -6.3% | 95 | 34.7% | 0.97 | +15.3% |
| `alpha_8283_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt` | NASDAQ | 1h | long_only | -8.6% | -11.9% | 10.6% | -1.58 | -0.90 | -2.79 | -5.6% | 32 | 43.8% | 0.50 | +15.3% |
| `alpha_8284_nasdaq_15m_liquidity_sweep_reversal_60_0_28_16_ls` | NASDAQ | 15m | long_short | -39.3% | -50.5% | 40.6% | -3.95 | -5.11 | -2.20 | -10.1% | 446 | 42.1% | 0.61 | +15.5% |
| `alpha_8285_nasdaq_5m_kalman_efficiency_trend_18_8_0_25_3_30_so` | NASDAQ | 5m | short_only | -61.0% | -73.5% | 61.1% | -8.27 | -11.08 | -4.63 | -18.8% | 762 | 18.6% | 0.45 | +15.4% |
| `alpha_8286_nasdaq_30m_hurst_variance_regime_4_36_0_2_2_0_ls` | NASDAQ | 30m | long_short | -69.9% | -81.6% | 70.0% | -10.93 | -11.97 | -9.84 | -33.8% | 1,045 | 27.4% | 0.37 | +15.3% |
| `alpha_8287_nasdaq_15m_asymmetric_semivariance_60_0_42_momentum_s` | NASDAQ | 15m | short_only | -23.7% | -31.7% | 24.7% | -2.95 | -3.98 | -1.51 | -5.3% | 113 | 31.0% | 0.50 | +15.5% |
| `alpha_8288_nasdaq_1h_gp_ema20_min2_fundz_9_sub_v_0_3_ls` | NASDAQ | 1h | long_short | -23.4% | -31.4% | 30.3% | -1.70 | -3.82 | 1.49 | +7.9% | 97 | 49.5% | 0.65 | +15.3% |
| `alpha_8289_nasdaq_15m_comp_heiken_ma_liquidity_dip_in_so` | NASDAQ | 15m | short_only | -8.2% | -11.4% | 8.3% | -2.39 | -2.40 | -2.35 | -2.5% | 139 | 24.5% | 0.59 | +15.5% |
| `alpha_8290_nasdaq_4h_gp_ema20_min2_sub_fundz_21_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8291_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_absorpti` | NASDAQ | 1h | long_only | -5.1% | -7.1% | 5.6% | -2.00 | -1.95 | -3.21 | -1.1% | 17 | 47.1% | 0.27 | +15.3% |
| `alpha_8292_nasdaq_15m_kalman_efficiency_trend_40_5_0_55_3_30_so` | NASDAQ | 15m | short_only | -9.2% | -12.7% | 14.1% | -0.89 | -1.87 | 0.53 | +1.7% | 88 | 31.8% | 0.77 | +15.5% |
| `alpha_8293_nasdaq_1d_gp_ema20_min2_gt10_ret_32_s_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8294_nasdaq_5m_comp_hurst_vari_impulse_ef_agree_lo` | NASDAQ | 5m | long_only | -59.8% | -72.4% | 60.0% | -19.42 | -20.89 | -17.68 | -26.3% | 927 | 13.6% | 0.18 | +15.4% |
| `alpha_8295_nasdaq_1h_hurst_variance_regime_4_36_0_2_2_0_so` | NASDAQ | 1h | short_only | -34.0% | -44.4% | 34.6% | -5.37 | -5.44 | -5.54 | -15.1% | 289 | 28.7% | 0.41 | +15.3% |
| `alpha_8296_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 30m | long_only | -27.3% | -36.3% | 31.6% | -3.47 | -4.39 | -1.94 | -6.3% | 248 | 32.7% | 0.60 | +15.3% |
| `alpha_8297_nasdaq_15m_liquidity_sweep_reversal_60_0_38_6_ls` | NASDAQ | 15m | long_short | -44.3% | -56.2% | 44.5% | -6.97 | -7.25 | -6.54 | -17.2% | 563 | 29.8% | 0.42 | +15.5% |
| `alpha_8298_nasdaq_30m_kalman_efficiency_trend_28_8_0_4_3_30_lo` | NASDAQ | 30m | long_only | -8.4% | -11.6% | 20.3% | -0.81 | 0.19 | -2.72 | -9.1% | 88 | 33.0% | 0.80 | +15.3% |
| `alpha_8299_nasdaq_15m_asymmetric_semivariance_60_0_42_momentum_l` | NASDAQ | 15m | long_short | -13.2% | -18.1% | 20.1% | -1.15 | -0.57 | -2.19 | -9.2% | 244 | 31.6% | 0.83 | +15.5% |
| `alpha_8300_nasdaq_30m_hurst_variance_regime_3_36_0_12_1_6_so` | NASDAQ | 30m | short_only | -60.1% | -72.6% | 60.1% | -12.25 | -13.06 | -11.11 | -25.8% | 834 | 24.7% | 0.34 | +15.3% |
| `alpha_8301_nasdaq_5m_gp_ema20_min2_sub_ret_8_wic_0_45_so` | NASDAQ | 5m | short_only | -41.0% | -52.5% | 41.2% | -7.79 | -11.87 | -5.13 | -14.9% | 406 | 22.7% | 0.31 | +15.4% |
| `alpha_8302_nasdaq_5m_kalman_efficiency_trend_12_8_0_55_3_30_ls` | NASDAQ | 5m | long_short | -84.8% | -93.0% | 85.1% | -12.49 | -14.67 | -9.22 | -40.1% | 1,666 | 20.4% | 0.44 | +15.4% |
| `alpha_8303_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_absorpt` | NASDAQ | 15m | long_short | -2.3% | -3.2% | 3.0% | -1.78 | -2.01 | -1.10 | -0.2% | 34 | 38.2% | 0.48 | +15.5% |
| `alpha_8304_nasdaq_4h_gp_ema20_min2_sub_ret_8_wic_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8305_nasdaq_15m_comp_heiken_ma_ibs_revers_dip_in_so` | NASDAQ | 15m | short_only | -81.5% | -90.8% | 81.6% | -18.54 | -21.51 | -13.85 | -36.3% | 1,632 | 24.6% | 0.27 | +15.5% |
| `alpha_8306_nasdaq_1h_hurst_variance_regime_4_48_0_12_1_6_so` | NASDAQ | 1h | short_only | -39.0% | -50.2% | 40.2% | -5.06 | -5.32 | -4.87 | -16.5% | 369 | 29.5% | 0.46 | +15.3% |
| `alpha_8307_nasdaq_30m_gp_ema20_min2_neg_wick_1_vo_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.3% |
| `alpha_8308_nasdaq_5m_comp_heiken_ma_impulse_ef_agree_lo` | NASDAQ | 5m | long_only | -80.5% | -90.0% | 81.0% | -20.13 | -22.28 | -17.00 | -39.5% | 1,412 | 18.1% | 0.24 | +15.4% |
| `alpha_8309_nasdaq_15m_hurst_variance_regime_3_48_0_12_1_6_ls` | NASDAQ | 15m | long_short | -94.7% | -98.4% | 94.7% | -20.21 | -24.08 | -15.12 | -56.9% | 3,033 | 22.0% | 0.30 | +15.5% |
| `alpha_8310_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_absorpti` | NASDAQ | 1h | long_only | -6.8% | -9.5% | 7.8% | -2.10 | -2.23 | -1.93 | -1.1% | 16 | 37.5% | 0.29 | +15.3% |
| `alpha_8311_nasdaq_1d_gp_ema20_min2_mul_eff_16_fu_0_3_ls` | NASDAQ | 1d | long_short | -5.7% | -7.9% | 9.5% | -0.98 | -0.74 | -1.41 | -3.9% | 2 | 0.0% | 0.00 | +15.7% |
| `alpha_8312_nasdaq_15m_liquidity_sweep_reversal_60_0_38_10_ls` | NASDAQ | 15m | long_short | -38.2% | -49.3% | 38.7% | -4.54 | -5.09 | -3.60 | -12.6% | 482 | 34.6% | 0.55 | +15.5% |
| `alpha_8313_nasdaq_5m_kalman_efficiency_trend_18_8_0_4_3_30_so` | NASDAQ | 5m | short_only | -56.8% | -69.3% | 57.0% | -7.42 | -10.86 | -3.63 | -15.9% | 675 | 18.4% | 0.46 | +15.4% |
| `alpha_8314_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 30m | short_only | -14.7% | -20.1% | 17.5% | -1.90 | -3.74 | 0.89 | +2.5% | 161 | 32.9% | 0.69 | +15.3% |
| `alpha_8315_nasdaq_15m_asymmetric_semivariance_36_0_32_momentum_l` | NASDAQ | 15m | long_only | -15.3% | -20.8% | 27.2% | -1.57 | -0.61 | -3.36 | -11.5% | 304 | 32.2% | 0.79 | +15.5% |
| `alpha_8316_nasdaq_30m_kalman_efficiency_trend_28_8_0_55_3_30_lo` | NASDAQ | 30m | long_only | -9.8% | -13.6% | 19.4% | -1.03 | -0.28 | -2.54 | -7.9% | 83 | 32.5% | 0.75 | +15.3% |
| `alpha_8317_nasdaq_1h_gp_ema20_min2_max2_ret_32_w_0_3_ls` | NASDAQ | 1h | long_short | -1.1% | -1.6% | 1.5% | -1.08 | -1.29 | 0.00 | +0.0% | 2 | 50.0% | 0.09 | +15.3% |
| `alpha_8318_nasdaq_5m_comp_hurst_vari_impulse_ef_agree_so` | NASDAQ | 5m | short_only | -58.7% | -71.2% | 58.7% | -16.57 | -18.47 | -14.47 | -25.6% | 848 | 13.0% | 0.20 | +15.4% |
| `alpha_8319_nasdaq_30m_hurst_variance_regime_4_48_0_12_1_6_ls` | NASDAQ | 30m | long_short | -73.0% | -84.2% | 73.0% | -10.32 | -10.16 | -10.96 | -39.1% | 1,313 | 31.1% | 0.44 | +15.3% |
| `alpha_8320_nasdaq_15m_kalman_efficiency_trend_40_8_0_25_3_30_so` | NASDAQ | 15m | short_only | -15.7% | -21.4% | 18.8% | -1.40 | -2.83 | 0.76 | +2.9% | 135 | 29.6% | 0.72 | +15.5% |
| `alpha_8321_nasdaq_4h_gp_ema20_min2_sub_ret_32_ef_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8322_nasdaq_15m_liquidity_sweep_reversal_60_0_38_16_ls` | NASDAQ | 15m | long_short | -39.0% | -50.2% | 39.4% | -4.21 | -4.67 | -3.53 | -14.0% | 408 | 40.4% | 0.57 | +15.5% |
| `alpha_8323_nasdaq_1h_hurst_variance_regime_4_48_0_16_1_8_so` | NASDAQ | 1h | short_only | -38.7% | -49.8% | 39.0% | -6.13 | -7.02 | -4.87 | -13.5% | 313 | 24.9% | 0.37 | +15.3% |
| `alpha_8324_nasdaq_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt` | NASDAQ | 1h | short_only | -15.0% | -20.5% | 16.1% | -2.73 | -3.67 | -1.23 | -2.7% | 89 | 37.1% | 0.43 | +15.3% |
| `alpha_8325_nasdaq_1d_gp_sub_ema20_ret_8_max2_gt0_0_3_ls` | NASDAQ | 1d | long_short | -10.9% | -15.0% | 19.7% | -0.88 | -3.43 | 2.19 | +11.0% | 17 | 29.4% | 0.60 | +15.7% |
| `alpha_8326_nasdaq_15m_asymmetric_semivariance_36_0_42_momentum_l` | NASDAQ | 15m | long_only | -14.3% | -19.5% | 25.7% | -1.71 | -1.50 | -2.11 | -6.6% | 253 | 30.8% | 0.76 | +15.5% |
| `alpha_8327_nasdaq_5m_comp_hurst_vari_vwap_volum_filter_lo` | NASDAQ | 5m | long_only | -43.3% | -55.0% | 43.6% | -13.27 | -12.13 | -16.04 | -19.3% | 587 | 16.2% | 0.21 | +15.4% |
| `alpha_8328_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 30m | short_only | -1.8% | -2.6% | 8.6% | -0.41 | -3.25 | 3.38 | +5.8% | 73 | 41.1% | 0.89 | +15.3% |
| `alpha_8329_nasdaq_15m_hurst_variance_regime_3_48_0_16_1_8_ls` | NASDAQ | 15m | long_short | -90.8% | -96.6% | 90.9% | -17.31 | -21.00 | -12.89 | -50.5% | 2,442 | 20.8% | 0.30 | +15.5% |
| `alpha_8330_nasdaq_5m_kalman_efficiency_trend_18_8_0_55_3_30_so` | NASDAQ | 5m | short_only | -53.1% | -65.7% | 53.4% | -6.98 | -10.08 | -3.17 | -13.1% | 596 | 18.1% | 0.45 | +15.4% |
| `alpha_8331_nasdaq_15m_gp_ema20_min2_min2_eff_32_v_0_3_ls` | NASDAQ | 15m | long_short | -27.1% | -36.0% | 31.0% | -2.49 | -4.96 | 0.83 | +3.5% | 213 | 28.2% | 0.63 | +15.5% |
| `alpha_8332_nasdaq_30m_kalman_efficiency_trend_40_3_0_25_3_30_lo` | NASDAQ | 30m | long_only | -2.0% | -2.8% | 12.4% | -0.18 | -0.11 | -0.31 | -1.1% | 76 | 35.5% | 0.95 | +15.3% |
| `alpha_8333_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_absorp` | NASDAQ | 15m | long_short | -37.8% | -48.9% | 40.3% | -6.56 | -7.91 | -4.05 | -9.5% | 598 | 33.4% | 0.51 | +15.5% |
| `alpha_8334_nasdaq_30m_hurst_variance_regime_6_96_0_2_2_0_lo` | NASDAQ | 30m | long_only | -31.9% | -41.9% | 32.4% | -5.18 | -5.15 | -5.31 | -12.8% | 380 | 29.5% | 0.49 | +15.3% |
| `alpha_8335_nasdaq_4h_gp_ema20_min2_mul_volr_6_24_0_45_so` | NASDAQ | 4h | short_only | +1.1% | +1.6% | 8.1% | 0.18 | -0.82 | 1.21 | +6.3% | 11 | 54.5% | 1.15 | +15.5% |
| `alpha_8336_xauusd_1d_kalman_efficiency_trend_40_3_0_25_3_30_so` | XAUUSD | 1d | short_only | -10.2% | -1.8% | 30.1% | -0.16 | -1.24 | 0.69 | +16.6% | 9 | 22.2% | 0.64 | +91.4% |
| `alpha_8337_xauusd_4h_gp_ema20_min2_ret_32_sub_vo_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +99.2% |
| `alpha_8338_xauusd_4h_comp_rsi_regime_liquidity_dip_in_lo` | XAUUSD | 4h | long_only | +13.1% | +2.5% | 5.1% | 0.72 | 1.31 | -0.11 | -0.9% | 82 | 56.1% | 1.68 | +99.2% |
| `alpha_8339_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt` | XAUUSD | 1d | long_short | -14.4% | -2.6% | 30.9% | -0.24 | -0.66 | 0.21 | +3.6% | 40 | 42.5% | 0.76 | +91.4% |
| `alpha_8340_xauusd_30m_kalman_efficiency_trend_12_3_0_25_3_30_lo` | XAUUSD | 30m | long_only | -22.4% | -8.1% | 28.0% | -0.46 | 0.05 | -1.65 | -21.7% | 584 | 31.9% | 0.88 | +80.5% |
| `alpha_8341_xauusd_1h_gp_ema20_add_max2_ret_32_vo_0_5_lo` | XAUUSD | 1h | long_only | -0.9% | -0.2% | 13.1% | 0.01 | -0.22 | 0.25 | +2.6% | 60 | 41.7% | 0.99 | +101.0% |
| `alpha_8342_xauusd_4h_liquidity_sweep_reversal_60_0_38_6_ls` | XAUUSD | 4h | long_short | -16.4% | -3.5% | 28.8% | -0.39 | -0.41 | -0.34 | -5.0% | 251 | 45.0% | 0.84 | +99.2% |
| `alpha_8343_xauusd_1d_hurst_variance_regime_3_48_0_2_2_0_so` | XAUUSD | 1d | short_only | -34.2% | -6.8% | 34.4% | -1.24 | -0.76 | -2.04 | -23.6% | 64 | 31.2% | 0.30 | +91.4% |
| `alpha_8344_xauusd_30m_comp_asymmetric_vwap_volum_dip_in_ls` | XAUUSD | 30m | long_short | +19.7% | +6.2% | 5.7% | 1.05 | 0.87 | 1.42 | +11.5% | 182 | 45.6% | 1.55 | +80.5% |
| `alpha_8345_xauusd_4h_vwap_volume_dislocation_20_1_6_1_25_thrust` | XAUUSD | 4h | short_only | -4.4% | -0.9% | 19.1% | -0.06 | -0.36 | 0.29 | +4.3% | 239 | 38.5% | 0.97 | +99.2% |
| `alpha_8346_xauusd_15m_gp_ema20_min2_add_volr_6_24_0_3_ls` | XAUUSD | 15m | long_short | -30.3% | -13.6% | 30.8% | -2.52 | -3.31 | -0.83 | -3.8% | 261 | 33.7% | 0.43 | +55.0% |
| `alpha_8347_xauusd_1h_comp_hurst_vari_liquidity_dip_in_lo` | XAUUSD | 1h | long_only | -15.6% | -4.2% | 30.4% | -0.39 | 0.23 | -1.09 | -18.5% | 485 | 55.5% | 0.88 | +101.0% |
| `alpha_8348_xauusd_4h_kalman_efficiency_trend_18_3_0_4_3_30_lo` | XAUUSD | 4h | long_only | +36.3% | +6.4% | 17.6% | 0.60 | 0.52 | 0.76 | +17.0% | 92 | 43.5% | 1.65 | +99.2% |
| `alpha_8349_xauusd_30m_liquidity_sweep_reversal_16_0_28_6_so` | XAUUSD | 30m | short_only | -43.3% | -17.2% | 46.4% | -1.76 | -2.83 | -0.25 | -3.7% | 1,359 | 45.2% | 0.77 | +80.5% |
| `alpha_8350_xauusd_5m_gp_ema20_min2_sub_eff_8_vol_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +10.0% |
| `alpha_8351_xauusd_1d_comp_heiken_ma_vwap_volum_dip_in_so` | XAUUSD | 1d | short_only | +0.2% | +0.0% | 0.1% | 0.25 | 0.30 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +91.4% |
| `alpha_8352_xauusd_30m_vwap_volume_dislocation_20_1_6_1_25_absorp` | XAUUSD | 30m | long_short | -29.1% | -10.8% | 40.6% | -1.05 | -0.56 | -1.79 | -21.5% | 1,308 | 53.7% | 0.84 | +80.5% |
| `alpha_8353_xauusd_4h_hurst_variance_regime_8_36_0_2_2_0_lo` | XAUUSD | 4h | long_only | -19.4% | -4.2% | 23.4% | -0.50 | -0.30 | -0.84 | -12.7% | 342 | 40.9% | 0.82 | +99.2% |
| `alpha_8354_xauusd_1d_gp_ema20_min2_max2_ret_8_vo_0_3_ls` | XAUUSD | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +91.4% |
| `alpha_8355_xauusd_1d_kalman_efficiency_trend_40_3_0_4_3_30_so` | XAUUSD | 1d | short_only | -6.9% | -1.2% | 19.8% | -0.15 | -0.92 | 0.29 | +4.8% | 5 | 20.0% | 0.69 | +91.4% |
| `alpha_8356_xauusd_30m_hurst_variance_regime_3_36_0_12_1_6_lo` | XAUUSD | 30m | long_only | -34.5% | -13.1% | 50.7% | -1.23 | -0.35 | -2.64 | -29.3% | 3,205 | 45.3% | 0.88 | +80.5% |
| `alpha_8357_xauusd_1h_comp_hurst_vari_vwap_volum_filter_ls` | XAUUSD | 1h | long_short | -22.8% | -6.3% | 23.0% | -1.37 | -0.99 | -2.01 | -14.8% | 367 | 32.1% | 0.63 | +101.0% |
| `alpha_8358_xauusd_4h_vwap_volume_dislocation_20_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -5.9% | -1.2% | 14.4% | -0.18 | -0.80 | 0.45 | +5.6% | 146 | 43.1% | 0.91 | +99.2% |
| `alpha_8359_xauusd_30m_kalman_efficiency_trend_12_5_0_25_3_30_ls` | XAUUSD | 30m | long_short | -52.1% | -21.7% | 53.7% | -1.03 | -1.18 | -0.80 | -19.5% | 1,157 | 28.5% | 0.83 | +80.5% |
| `alpha_8360_xauusd_15m_gp_ema20_min2_ret_16_sub_re_0_3_ls` | XAUUSD | 15m | long_short | -59.2% | -30.5% | 60.8% | -2.17 | -2.93 | -0.75 | -10.8% | 1,248 | 31.2% | 0.72 | +55.0% |
| `alpha_8361_xauusd_30m_liquidity_sweep_reversal_16_0_28_6_lo` | XAUUSD | 30m | long_only | -26.9% | -9.9% | 40.2% | -1.04 | -0.55 | -1.81 | -19.6% | 1,248 | 50.1% | 0.85 | +80.5% |
| `alpha_8362_xauusd_1d_hurst_variance_regime_3_72_0_12_1_6_so` | XAUUSD | 1d | short_only | -34.5% | -6.8% | 38.4% | -0.95 | -0.46 | -1.92 | -24.9% | 90 | 38.9% | 0.47 | +91.4% |
| `alpha_8363_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt` | XAUUSD | 1d | long_only | +2.5% | +0.4% | 7.6% | 0.15 | -0.18 | 0.53 | +4.1% | 10 | 60.0% | 1.40 | +91.4% |
| `alpha_8364_xauusd_4h_liquidity_sweep_reversal_60_0_38_10_ls` | XAUUSD | 4h | long_short | -18.2% | -3.9% | 35.3% | -0.33 | -0.33 | -0.35 | -7.7% | 220 | 45.0% | 0.85 | +99.2% |
| `alpha_8365_xauusd_5m_gp_ema20_min2_add_vsurge_12_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +10.0% |
| `alpha_8366_xauusd_4h_kalman_efficiency_trend_40_3_0_4_3_30_ls` | XAUUSD | 4h | long_short | +18.4% | +3.4% | 27.3% | 0.30 | 0.51 | 0.11 | +0.1% | 82 | 41.5% | 1.26 | +99.2% |
| `alpha_8367_xauusd_1d_comp_hurst_vari_liquidity_dip_in_so` | XAUUSD | 1d | short_only | -20.6% | -3.8% | 33.7% | -0.31 | -0.51 | 0.05 | -0.1% | 39 | 41.0% | 0.67 | +91.4% |
| `alpha_8368_xauusd_1h_gp_ema20_min2_gt05_volr_12_0_5_lo` | XAUUSD | 1h | long_only | -4.7% | -1.2% | 7.2% | -0.59 | 0.41 | -1.22 | -5.2% | 4 | 25.0% | 0.13 | +101.0% |
| `alpha_8369_xauusd_30m_vwap_volume_dislocation_20_1_6_1_25_absorp` | XAUUSD | 30m | long_short | -33.9% | -12.8% | 47.4% | -1.04 | -0.48 | -1.90 | -26.1% | 1,249 | 61.2% | 0.83 | +80.5% |
| `alpha_8370_xauusd_4h_hurst_variance_regime_8_48_0_12_1_6_lo` | XAUUSD | 4h | long_only | -24.6% | -5.5% | 30.9% | -0.54 | -0.33 | -0.88 | -16.7% | 446 | 42.8% | 0.82 | +99.2% |
| `alpha_8371_xauusd_30m_comp_asymmetric_impulse_ef_agree_so` | XAUUSD | 30m | short_only | -35.5% | -13.5% | 44.6% | -1.49 | -2.61 | -0.41 | -5.7% | 588 | 33.5% | 0.72 | +80.5% |
| `alpha_8372_xauusd_1d_kalman_efficiency_trend_40_3_0_55_3_30_so` | XAUUSD | 1d | short_only | -7.9% | -1.4% | 19.3% | -0.20 | -1.00 | 0.16 | +2.0% | 4 | 25.0% | 0.50 | +91.4% |
| `alpha_8373_xauusd_30m_gp_ema20_min2_max2_ret_16_v_0_3_ls` | XAUUSD | 30m | long_short | -1.1% | -0.4% | 26.1% | 0.08 | -0.45 | 0.93 | +19.9% | 912 | 35.6% | 1.01 | +80.5% |
| `alpha_8374_xauusd_1h_comp_hurst_vari_vwap_volum_filter_so` | XAUUSD | 1h | short_only | -14.4% | -3.8% | 14.6% | -1.22 | -1.15 | -1.44 | -7.4% | 171 | 26.3% | 0.52 | +101.0% |
| `alpha_8375_xauusd_4h_liquidity_sweep_reversal_60_0_38_16_ls` | XAUUSD | 4h | long_short | -21.0% | -4.6% | 42.3% | -0.32 | -0.32 | -0.33 | -9.1% | 187 | 50.8% | 0.84 | +99.2% |
| `alpha_8376_xauusd_30m_hurst_variance_regime_3_36_0_16_1_8_lo` | XAUUSD | 30m | long_only | -28.5% | -10.5% | 40.0% | -1.07 | -0.55 | -1.88 | -20.8% | 2,479 | 43.4% | 0.88 | +80.5% |
| `alpha_8377_xauusd_15m_gp_ema20_min2_gt05_eff_16_s_0_35_so` | XAUUSD | 15m | short_only | -4.0% | -1.6% | 23.0% | -0.09 | -0.83 | 1.32 | +12.3% | 276 | 38.0% | 0.97 | +55.0% |
| `alpha_8378_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt` | XAUUSD | 1d | long_only | +20.9% | +3.2% | 4.3% | 0.75 | 0.67 | 0.93 | +10.9% | 10 | 70.0% | 11.43 | +91.4% |
| `alpha_8379_xauusd_4h_comp_rsi_regime_ibs_revers_dip_in_ls` | XAUUSD | 4h | long_short | -24.9% | -5.6% | 28.4% | -0.45 | -0.24 | -0.78 | -17.4% | 933 | 57.8% | 0.90 | +99.2% |
| `alpha_8380_xauusd_30m_kalman_efficiency_trend_12_5_0_4_3_30_so` | XAUUSD | 30m | short_only | -19.5% | -7.0% | 32.4% | -0.53 | -1.69 | 0.83 | +12.4% | 424 | 31.6% | 0.86 | +80.5% |
| `alpha_8381_ethusdt_4h_gp_ema20_min2_max2_ret_8_wi_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.1% |
| `alpha_8382_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | long_only | -0.3% | -0.1% | 23.8% | 0.08 | 0.25 | -0.29 | -6.0% | 285 | 47.4% | 1.02 | -30.0% |
| `alpha_8383_ethusdt_15m_kalman_efficiency_trend_40_5_0_25_3_30_ls` | ETHUSDT | 15m | long_short | -4.0% | -1.6% | 66.6% | 0.25 | 0.20 | 0.40 | +6.1% | 924 | 31.5% | 1.04 | -49.6% |
| `alpha_8384_ethusdt_1h_gp_ema20_min2_mul_ret_32_vs_0_35_so` | ETHUSDT | 1h | short_only | -38.3% | -11.4% | 46.6% | -0.16 | -0.18 | -0.13 | -14.1% | 203 | 37.4% | 0.92 | +26.8% |
| `alpha_8385_ethusdt_5m_kalman_efficiency_trend_40_5_0_4_3_30_so` | ETHUSDT | 5m | short_only | -34.4% | -24.8% | 45.0% | -0.70 | -0.71 | -0.67 | -9.6% | 646 | 31.3% | 0.91 | -38.4% |
| `alpha_8386_ethusdt_1d_gp_ema20_min2_max2_ret_16_r_0_3_ls` | ETHUSDT | 1d | long_short | +94.4% | +11.7% | 50.4% | 0.50 | 0.32 | 0.90 | +57.1% | 18 | 61.1% | 2.26 | +163.2% |
| `alpha_8387_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus` | ETHUSDT | 15m | long_only | -72.5% | -40.9% | 78.6% | -1.49 | -1.69 | -1.00 | -23.0% | 1,917 | 35.5% | 0.85 | -49.6% |
| `alpha_8388_ethusdt_5m_comp_hurst_vari_ibs_revers_dip_in_so` | ETHUSDT | 5m | short_only | -99.8% | -98.6% | 99.8% | -17.09 | -16.56 | -18.37 | -86.7% | 7,008 | 35.1% | 0.41 | -38.4% |
| `alpha_8389_ethusdt_15m_asymmetric_semivariance_36_0_22_contraria` | ETHUSDT | 15m | long_short | -98.0% | -79.7% | 98.4% | -2.31 | -2.38 | -2.19 | -57.9% | 2,300 | 57.6% | 0.77 | -49.6% |
| `alpha_8390_ethusdt_30m_hurst_variance_regime_8_48_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -97.1% | -69.3% | 97.7% | -2.84 | -2.87 | -2.78 | -64.5% | 2,158 | 41.8% | 0.70 | -30.0% |
| `alpha_8391_ethusdt_5m_liquidity_sweep_reversal_24_0_38_6_so` | ETHUSDT | 5m | short_only | -93.9% | -84.9% | 93.9% | -8.11 | -8.29 | -7.73 | -51.2% | 2,813 | 39.5% | 0.54 | -38.4% |
| `alpha_8392_ethusdt_1h_hurst_variance_regime_3_96_0_16_1_8_so` | ETHUSDT | 1h | short_only | -82.5% | -35.4% | 86.8% | -1.68 | -2.37 | -0.42 | -17.1% | 1,209 | 36.4% | 0.72 | +26.8% |
| `alpha_8393_ethusdt_30m_gp_ema20_min2_gt10_ret_16_m_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -30.0% |
| `alpha_8394_ethusdt_15m_liquidity_sweep_reversal_40_0_38_6_ls` | ETHUSDT | 15m | long_short | -97.8% | -78.9% | 97.9% | -4.29 | -4.74 | -3.09 | -50.4% | 2,465 | 46.8% | 0.65 | -49.6% |
| `alpha_8395_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | +12.2% | +2.9% | 9.1% | 0.65 | 0.43 | 1.77 | +5.8% | 58 | 60.3% | 1.56 | +26.8% |
| `alpha_8396_ethusdt_5m_gp_ema20_min2_tanh_volr_6_2_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -38.4% |
| `alpha_8397_ethusdt_15m_kalman_efficiency_trend_40_5_0_4_3_30_ls` | ETHUSDT | 15m | long_short | -4.5% | -1.8% | 59.4% | 0.21 | 0.15 | 0.38 | +5.6% | 736 | 31.1% | 1.04 | -49.6% |
| `alpha_8398_ethusdt_4h_gp_ema20_min2_ret_16_tanh_v_0_5_lo` | ETHUSDT | 4h | long_only | +3.5% | +0.7% | 2.3% | 0.43 | 0.00 | 0.79 | +3.5% | 1 | 100.0% | 999.00 | -61.1% |
| `alpha_8399_ethusdt_5m_comp_heiken_ma_liquidity_dip_in_ls` | ETHUSDT | 5m | long_short | -86.1% | -73.7% | 86.4% | -7.25 | -6.95 | -8.07 | -45.5% | 1,887 | 24.4% | 0.50 | -38.4% |
| `alpha_8400_ethusdt_15m_asymmetric_semivariance_36_0_42_contraria` | ETHUSDT | 15m | short_only | -72.8% | -41.1% | 74.6% | -1.20 | -1.47 | -0.52 | -17.8% | 729 | 56.2% | 0.77 | -49.6% |
| `alpha_8401_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_thrus` | ETHUSDT | 30m | short_only | -50.6% | -20.9% | 61.1% | -0.90 | -1.26 | 0.09 | -0.2% | 775 | 38.2% | 0.85 | -30.0% |
| `alpha_8402_ethusdt_15m_hurst_variance_regime_3_72_0_2_2_0_lo` | ETHUSDT | 15m | long_only | -95.2% | -70.8% | 95.4% | -4.92 | -5.47 | -3.69 | -50.5% | 2,546 | 34.0% | 0.59 | -49.6% |
| `alpha_8403_ethusdt_5m_kalman_efficiency_trend_12_8_0_4_3_30_ls` | ETHUSDT | 5m | long_short | -97.0% | -90.8% | 97.7% | -3.96 | -3.93 | -4.05 | -65.4% | 3,510 | 26.0% | 0.76 | -38.4% |
| `alpha_8404_ethusdt_1d_gp_ema20_min2_ema8_volr_6_2_0_3_ls` | ETHUSDT | 1d | long_short | -28.1% | -5.3% | 32.7% | -0.59 | -0.71 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | +163.2% |
| `alpha_8405_ethusdt_1h_hurst_variance_regime_3_96_0_2_2_0_so` | ETHUSDT | 1h | short_only | -67.0% | -24.2% | 75.3% | -1.42 | -2.54 | 0.17 | +1.7% | 797 | 35.5% | 0.72 | +26.8% |
| `alpha_8406_ethusdt_5m_liquidity_sweep_reversal_16_0_28_10_lo` | ETHUSDT | 5m | long_only | -98.5% | -94.2% | 98.5% | -7.92 | -8.27 | -7.08 | -66.9% | 3,372 | 44.7% | 0.58 | -38.4% |
| `alpha_8407_ethusdt_1h_vwap_volume_dislocation_20_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | -5.8% | -1.5% | 18.4% | -0.17 | -0.27 | 0.28 | +1.3% | 58 | 67.2% | 0.89 | +26.8% |
| `alpha_8408_ethusdt_30m_hurst_variance_regime_8_48_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -94.8% | -62.5% | 95.8% | -2.38 | -2.48 | -2.14 | -54.6% | 1,945 | 40.9% | 0.72 | -30.0% |
| `alpha_8409_ethusdt_15m_liquidity_sweep_reversal_40_0_38_10_ls` | ETHUSDT | 15m | long_short | -97.6% | -78.1% | 97.7% | -3.55 | -4.11 | -2.07 | -44.4% | 2,123 | 48.2% | 0.68 | -49.6% |
| `alpha_8410_ethusdt_15m_gp_ema20_min2_ret_16_tanh_e_0_3_ls` | ETHUSDT | 15m | long_short | -37.4% | -17.3% | 54.6% | -0.17 | -0.13 | -0.31 | -13.3% | 1,038 | 37.3% | 0.97 | -49.6% |
| `alpha_8411_ethusdt_5m_comp_hurst_vari_ibs_revers_dip_in_lo` | ETHUSDT | 5m | long_only | -99.8% | -98.7% | 99.8% | -15.14 | -14.24 | -18.07 | -85.8% | 6,948 | 35.7% | 0.41 | -38.4% |
| `alpha_8412_ethusdt_15m_asymmetric_semivariance_60_0_22_contraria` | ETHUSDT | 15m | short_only | -79.8% | -47.8% | 84.5% | -1.14 | -1.37 | -0.46 | -18.0% | 640 | 56.4% | 0.76 | -49.6% |
| `alpha_8413_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_thrus` | ETHUSDT | 30m | short_only | -48.6% | -19.8% | 57.9% | -0.66 | -0.87 | -0.03 | -3.1% | 742 | 35.9% | 0.89 | -30.0% |
| `alpha_8414_ethusdt_1h_gp_ema20_min2_sub_volr_6_24_0_3_ls` | ETHUSDT | 1h | long_short | +7.6% | +1.8% | 58.3% | 0.28 | -0.02 | 0.94 | +50.6% | 536 | 46.1% | 1.07 | +26.8% |
| `alpha_8415_ethusdt_5m_kalman_efficiency_trend_40_5_0_55_3_30_so` | ETHUSDT | 5m | short_only | -30.3% | -21.7% | 37.1% | -0.60 | -0.55 | -0.74 | -10.4% | 529 | 33.6% | 0.91 | -38.4% |
| `alpha_8416_ethusdt_4h_gp_ema20_min2_mul_ret_8_wic_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.1% |
| `alpha_8417_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_thrus` | ETHUSDT | 15m | long_only | -66.7% | -36.1% | 68.8% | -2.10 | -1.74 | -3.35 | -33.0% | 1,181 | 37.0% | 0.76 | -49.6% |
| `alpha_8418_ethusdt_30m_hurst_variance_regime_4_36_0_16_1_8_ls` | ETHUSDT | 30m | long_short | -99.9% | -88.7% | 99.9% | -4.68 | -4.62 | -4.82 | -86.2% | 5,427 | 39.2% | 0.70 | -30.0% |
| `alpha_8419_ethusdt_5m_liquidity_sweep_reversal_24_0_38_10_so` | ETHUSDT | 5m | short_only | -90.6% | -79.8% | 91.0% | -5.43 | -5.67 | -4.83 | -42.5% | 2,481 | 44.3% | 0.64 | -38.4% |
| `alpha_8420_ethusdt_15m_kalman_efficiency_trend_40_5_0_55_3_30_ls` | ETHUSDT | 15m | long_short | -23.7% | -10.4% | 57.0% | 0.01 | 0.07 | -0.17 | -10.7% | 607 | 32.0% | 1.00 | -49.6% |
| `alpha_8421_ethusdt_1d_gp_ema20_min2_mul_volr_6_24_0_3_ls` | ETHUSDT | 1d | long_short | -32.7% | -6.4% | 43.4% | -0.27 | -0.32 | 0.00 | +0.0% | 2 | 50.0% | 0.13 | +163.2% |
| `alpha_8422_ethusdt_1h_hurst_variance_regime_4_36_0_12_1_6_so` | ETHUSDT | 1h | short_only | -92.7% | -48.0% | 93.9% | -1.84 | -2.19 | -1.12 | -42.6% | 2,103 | 40.9% | 0.77 | +26.8% |
| `alpha_8423_ethusdt_5m_comp_heiken_ma_liquidity_dip_in_lo` | ETHUSDT | 5m | long_only | -66.2% | -52.0% | 67.1% | -5.77 | -6.35 | -4.53 | -23.6% | 953 | 24.3% | 0.48 | -38.4% |
| `alpha_8424_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp` | ETHUSDT | 1h | short_only | -74.8% | -29.2% | 76.6% | -1.46 | -1.79 | -0.55 | -13.6% | 566 | 50.5% | 0.69 | +26.8% |
| `alpha_8425_ethusdt_30m_gp_ema20_min2_ret_32_sub_wi_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -30.0% |
| `alpha_8426_ethusdt_15m_asymmetric_semivariance_36_0_32_contraria` | ETHUSDT | 15m | long_short | -96.8% | -75.3% | 97.3% | -2.20 | -2.32 | -1.90 | -51.3% | 1,801 | 57.0% | 0.76 | -49.6% |
| `alpha_8427_ethusdt_15m_liquidity_sweep_reversal_60_0_38_6_lo` | ETHUSDT | 15m | long_only | -76.0% | -44.0% | 77.6% | -2.40 | -2.43 | -2.35 | -31.4% | 901 | 47.6% | 0.67 | -49.6% |
| `alpha_8428_ethusdt_5m_kalman_efficiency_trend_40_8_0_25_3_30_so` | ETHUSDT | 5m | short_only | -40.9% | -30.0% | 55.3% | -0.70 | -0.85 | -0.27 | -6.3% | 881 | 30.4% | 0.91 | -38.4% |
| `alpha_8429_ethusdt_15m_hurst_variance_regime_3_96_0_12_1_6_lo` | ETHUSDT | 15m | long_only | -99.5% | -88.3% | 99.5% | -6.91 | -7.90 | -4.68 | -66.1% | 4,277 | 37.3% | 0.58 | -49.6% |
| `alpha_8430_ethusdt_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -20.8% | -7.5% | 38.6% | -0.40 | -0.83 | 0.81 | +9.7% | 344 | 40.4% | 0.90 | -30.0% |
| `alpha_8431_ethusdt_4h_gp_ema20_min2_max2_ret_4_wi_0_5_lo` | ETHUSDT | 4h | long_only | +71.7% | +11.4% | 22.2% | 0.75 | 0.77 | 0.71 | +17.3% | 20 | 45.0% | 2.46 | -61.1% |
| `alpha_8432_ethusdt_5m_comp_heiken_ma_ibs_revers_dip_in_ls` | ETHUSDT | 5m | long_short | -100.0% | -100.0% | 100.0% | -31.94 | -32.69 | -30.39 | -99.8% | 21,720 | 31.7% | 0.40 | -38.4% |
| `alpha_8433_ethusdt_1h_hurst_variance_regime_4_36_0_16_1_8_so` | ETHUSDT | 1h | short_only | -90.7% | -44.9% | 92.0% | -1.83 | -2.01 | -1.48 | -48.0% | 1,769 | 40.6% | 0.76 | +26.8% |
| `alpha_8434_ethusdt_1d_gp_ema20_sub_wick_4_zs24_fu_0_3_ls` | ETHUSDT | 1d | long_short | -7.2% | -1.2% | 37.5% | -0.01 | -0.24 | 0.58 | +14.1% | 11 | 54.5% | 0.96 | +163.2% |
| `alpha_8435_ethusdt_5m_liquidity_sweep_reversal_16_0_28_16_lo` | ETHUSDT | 5m | long_only | -97.1% | -90.9% | 97.3% | -5.26 | -5.42 | -4.90 | -61.8% | 2,895 | 48.3% | 0.66 | -38.4% |
| `alpha_8436_ethusdt_15m_kalman_efficiency_trend_40_8_0_25_3_30_ls` | ETHUSDT | 15m | long_short | +22.1% | +8.5% | 57.4% | 0.43 | 0.30 | 0.82 | +23.1% | 977 | 31.2% | 1.07 | -49.6% |
| `alpha_8437_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp` | ETHUSDT | 1h | short_only | -71.1% | -26.7% | 75.3% | -1.06 | -1.32 | -0.42 | -15.6% | 509 | 56.0% | 0.75 | +26.8% |
| `alpha_8438_ethusdt_15m_asymmetric_semivariance_36_0_42_contraria` | ETHUSDT | 15m | long_short | -93.9% | -67.8% | 94.6% | -1.86 | -1.79 | -2.11 | -53.0% | 1,457 | 56.9% | 0.77 | -49.6% |
| `alpha_8439_ethusdt_30m_hurst_variance_regime_8_48_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -91.1% | -55.3% | 93.0% | -2.08 | -2.16 | -1.89 | -49.2% | 1,695 | 39.6% | 0.74 | -30.0% |
| `alpha_8440_ethusdt_1h_gp_ema20_min2_ltm05_volr_12_0_3_ls` | ETHUSDT | 1h | long_short | -20.4% | -5.5% | 50.6% | -0.06 | -0.63 | 1.16 | +45.4% | 266 | 45.5% | 0.98 | +26.8% |
| `alpha_8441_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_thrus` | ETHUSDT | 15m | long_only | -57.8% | -29.6% | 62.7% | -1.29 | -1.34 | -1.17 | -19.3% | 1,132 | 37.4% | 0.84 | -49.6% |
| `alpha_8442_ethusdt_5m_kalman_efficiency_trend_40_8_0_4_3_30_so` | ETHUSDT | 5m | short_only | -34.2% | -24.7% | 44.9% | -0.60 | -0.60 | -0.60 | -10.4% | 737 | 31.3% | 0.92 | -38.4% |
| `alpha_8443_ethusdt_15m_liquidity_sweep_reversal_60_0_38_10_lo` | ETHUSDT | 15m | long_only | -68.0% | -37.0% | 71.8% | -1.50 | -1.54 | -1.41 | -23.1% | 789 | 51.6% | 0.77 | -49.6% |
| `alpha_8444_ethusdt_30m_gp_ema20_min2_ret_8_sub_fun_0_5_lo` | ETHUSDT | 30m | long_only | +3.4% | +1.1% | 4.9% | 0.39 | 0.90 | -0.87 | -2.2% | 11 | 72.7% | 1.95 | -30.0% |
| `alpha_8445_ethusdt_5m_comp_heiken_ma_liquidity_dip_in_so` | ETHUSDT | 5m | short_only | -58.9% | -45.2% | 59.2% | -4.79 | -3.99 | -7.29 | -28.6% | 934 | 24.5% | 0.52 | -38.4% |
| `alpha_8446_ethusdt_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -31.1% | -11.7% | 42.6% | -0.53 | -0.82 | 0.29 | +3.1% | 341 | 37.2% | 0.87 | -30.0% |
| `alpha_8447_ethusdt_15m_asymmetric_semivariance_60_0_22_contraria` | ETHUSDT | 15m | long_short | -91.6% | -63.4% | 93.6% | -1.43 | -1.54 | -1.17 | -38.5% | 1,326 | 60.3% | 0.81 | -49.6% |
| `alpha_8448_ethusdt_4h_gp_min2_diff4_sub_ret_32_ef_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -61.1% |
| `alpha_8449_ethusdt_1h_hurst_variance_regime_4_36_0_2_2_0_so` | ETHUSDT | 1h | short_only | -89.1% | -42.6% | 90.8% | -1.90 | -2.18 | -1.39 | -43.7% | 1,493 | 39.1% | 0.73 | +26.8% |
| `alpha_8450_ethusdt_5m_liquidity_sweep_reversal_16_0_28_6_ls` | ETHUSDT | 5m | long_short | -100.0% | -99.7% | 100.0% | -14.50 | -14.60 | -14.27 | -91.3% | 8,004 | 41.4% | 0.53 | -38.4% |
| `alpha_8451_ethusdt_1d_gp_ema20_min2_sub_volr_8_32_0_3_ls` | ETHUSDT | 1d | long_short | -90.7% | -32.7% | 91.2% | -0.68 | -0.82 | 0.00 | +0.0% | 3 | 33.3% | 0.04 | +163.2% |
| `alpha_8452_ethusdt_30m_hurst_variance_regime_8_72_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -94.9% | -62.8% | 96.4% | -2.32 | -2.41 | -2.11 | -54.6% | 2,140 | 41.0% | 0.74 | -30.0% |
| `alpha_8453_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 1h | short_only | -52.3% | -16.9% | 53.2% | -1.16 | -1.39 | -0.58 | -10.7% | 265 | 48.7% | 0.64 | +26.8% |
| `alpha_8454_ethusdt_15m_kalman_efficiency_trend_40_8_0_4_3_30_ls` | ETHUSDT | 15m | long_short | +26.3% | +9.9% | 52.6% | 0.44 | 0.47 | 0.38 | +5.5% | 823 | 32.0% | 1.08 | -49.6% |
| `alpha_8455_ethusdt_5m_comp_heiken_ma_ibs_revers_dip_in_lo` | ETHUSDT | 5m | long_only | -100.0% | -99.9% | 100.0% | -29.69 | -30.18 | -28.58 | -95.7% | 11,012 | 30.4% | 0.36 | -38.4% |
| `alpha_8456_ethusdt_15m_hurst_variance_regime_3_36_0_2_2_0_ls` | ETHUSDT | 15m | long_short | -99.9% | -94.9% | 99.9% | -7.31 | -6.94 | -8.62 | -87.9% | 6,731 | 35.7% | 0.61 | -49.6% |
| `alpha_8457_ethusdt_5m_gp_ema20_min2_ema8_ret_32_s_0_5_lo` | ETHUSDT | 5m | long_only | +0.5% | +0.3% | 1.6% | 0.82 | 0.00 | 1.51 | +0.5% | 1 | 100.0% | 999.00 | -38.4% |
| `alpha_8458_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus` | ETHUSDT | 30m | short_only | -60.9% | -26.8% | 63.1% | -0.88 | -0.67 | -1.47 | -32.2% | 1,087 | 37.4% | 0.87 | -30.0% |
| `alpha_8459_ethusdt_15m_liquidity_sweep_reversal_40_0_38_16_ls` | ETHUSDT | 15m | long_short | -97.5% | -77.5% | 97.6% | -3.01 | -3.48 | -1.69 | -41.6% | 1,845 | 50.9% | 0.71 | -49.6% |
| `alpha_8460_ethusdt_5m_kalman_efficiency_trend_40_8_0_55_3_30_so` | ETHUSDT | 5m | short_only | -32.7% | -23.6% | 42.8% | -0.60 | -0.59 | -0.61 | -9.9% | 626 | 31.6% | 0.91 | -38.4% |
| `alpha_8461_nasdaq_4h_gp_ema20_add_gt05_volr_8_32_0_45_so` | NASDAQ | 4h | short_only | +1.8% | +2.5% | 1.3% | 0.94 | 0.00 | 1.71 | +1.8% | 1 | 100.0% | 999.00 | +15.5% |
| `alpha_8462_nasdaq_1h_gp_ema20_min2_gt05_eff_8_mi_0_35_so` | NASDAQ | 1h | short_only | -12.8% | -17.5% | 14.8% | -2.00 | -0.16 | -4.51 | -12.2% | 31 | 35.5% | 0.38 | +15.3% |
| `alpha_8463_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 30m | short_only | +1.8% | +2.5% | 9.0% | 0.34 | -2.12 | 3.89 | +9.4% | 73 | 41.1% | 1.10 | +15.3% |
| `alpha_8464_nasdaq_15m_kalman_efficiency_trend_40_8_0_4_3_30_so` | NASDAQ | 15m | short_only | -15.8% | -21.5% | 17.3% | -1.53 | -2.78 | 0.27 | +0.7% | 115 | 29.6% | 0.69 | +15.5% |
| `alpha_8465_nasdaq_1d_gp_ema20_add_max2_ret_8_vol_0_3_ls` | NASDAQ | 1d | long_short | -8.6% | -12.0% | 15.1% | -0.71 | -0.26 | -1.35 | -6.8% | 4 | 25.0% | 0.04 | +15.7% |
| `alpha_8466_nasdaq_15m_asymmetric_semivariance_60_0_22_momentum_l` | NASDAQ | 15m | long_only | -1.2% | -1.7% | 16.4% | -0.02 | 0.58 | -1.05 | -4.6% | 217 | 33.2% | 1.00 | +15.5% |
| `alpha_8467_nasdaq_5m_liquidity_sweep_reversal_16_0_28_16_so` | NASDAQ | 5m | short_only | -72.2% | -83.6% | 72.2% | -11.30 | -15.03 | -6.67 | -25.9% | 1,315 | 30.0% | 0.40 | +15.4% |
| `alpha_8468_nasdaq_1h_hurst_variance_regime_4_48_0_2_2_0_so` | NASDAQ | 1h | short_only | -35.1% | -45.6% | 35.8% | -5.80 | -6.43 | -5.26 | -14.4% | 261 | 24.9% | 0.36 | +15.3% |
| `alpha_8469_nasdaq_5m_comp_heiken_ma_vwap_volum_filter_lo` | NASDAQ | 5m | long_only | -81.1% | -90.4% | 81.3% | -22.03 | -23.28 | -20.70 | -43.1% | 1,564 | 19.2% | 0.24 | +15.4% |
| `alpha_8470_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 15m | long_short | -75.8% | -86.5% | 76.5% | -12.55 | -15.57 | -8.35 | -30.1% | 1,238 | 25.3% | 0.38 | +15.5% |
| `alpha_8471_nasdaq_30m_kalman_efficiency_trend_40_3_0_4_3_30_lo` | NASDAQ | 30m | long_only | -0.7% | -1.0% | 8.5% | -0.05 | -0.30 | 0.51 | +1.1% | 57 | 43.9% | 0.98 | +15.3% |
| `alpha_8472_nasdaq_30m_hurst_variance_regime_4_48_0_16_1_8_ls` | NASDAQ | 30m | long_short | -68.1% | -80.1% | 68.4% | -9.89 | -10.45 | -9.48 | -34.0% | 1,128 | 30.1% | 0.43 | +15.3% |
| `alpha_8473_nasdaq_15m_liquidity_sweep_reversal_24_0_38_10_lo` | NASDAQ | 15m | long_only | -31.1% | -40.8% | 33.0% | -4.27 | -3.37 | -5.96 | -17.7% | 349 | 37.2% | 0.53 | +15.5% |
| `alpha_8474_nasdaq_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt` | NASDAQ | 1h | short_only | -10.5% | -14.5% | 14.9% | -1.61 | -2.92 | 0.48 | +1.1% | 82 | 47.6% | 0.61 | +15.3% |
| `alpha_8475_nasdaq_5m_gp_ema20_min2_sub_wick_4_wi_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.4% |
| `alpha_8476_nasdaq_5m_kalman_efficiency_trend_18_3_0_25_3_30_ls` | NASDAQ | 5m | long_short | -82.4% | -91.4% | 82.8% | -11.85 | -14.79 | -7.77 | -35.2% | 1,523 | 19.1% | 0.43 | +15.4% |
| `alpha_8477_nasdaq_30m_gp_ema20_min2_min2_ret_32_w_0_45_so` | NASDAQ | 30m | short_only | -0.3% | -0.5% | 9.9% | 0.05 | -0.68 | 1.03 | +4.3% | 85 | 38.8% | 1.01 | +15.3% |
| `alpha_8478_nasdaq_15m_hurst_variance_regime_3_48_0_2_2_0_ls` | NASDAQ | 15m | long_short | -83.8% | -92.3% | 84.0% | -14.22 | -16.60 | -11.20 | -42.4% | 1,884 | 20.2% | 0.31 | +15.5% |
| `alpha_8479_nasdaq_15m_asymmetric_semivariance_60_0_32_momentum_l` | NASDAQ | 15m | long_only | +5.5% | +7.8% | 11.6% | 0.63 | 1.58 | -1.20 | -4.0% | 168 | 30.4% | 1.14 | +15.5% |
| `alpha_8480_nasdaq_4h_gp_ema20_min2_ema20_ret_4_g_0_45_so` | NASDAQ | 4h | short_only | +0.6% | +0.9% | 2.5% | 0.22 | 0.51 | -0.23 | -0.3% | 2 | 50.0% | 2.99 | +15.5% |
| `alpha_8481_nasdaq_5m_comp_heiken_ma_impulse_ef_agree_so` | NASDAQ | 5m | short_only | -73.4% | -84.6% | 73.6% | -14.17 | -16.56 | -11.27 | -33.6% | 1,288 | 22.1% | 0.34 | +15.4% |
| `alpha_8482_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 30m | long_only | -19.9% | -26.9% | 22.3% | -4.46 | -4.64 | -4.03 | -5.6% | 144 | 27.8% | 0.42 | +15.3% |
| `alpha_8483_nasdaq_1d_gp_ema20_min2_ret_16_sub_re_0_3_ls` | NASDAQ | 1d | long_short | -0.3% | -0.5% | 10.8% | 0.08 | -0.82 | 1.15 | +6.3% | 4 | 25.0% | 0.99 | +15.7% |
| `alpha_8484_nasdaq_1h_hurst_variance_regime_4_72_0_12_1_6_so` | NASDAQ | 1h | short_only | -38.3% | -49.4% | 38.3% | -4.87 | -6.05 | -3.35 | -12.3% | 338 | 30.8% | 0.47 | +15.3% |
| `alpha_8485_nasdaq_5m_liquidity_sweep_reversal_16_0_28_10_ls` | NASDAQ | 5m | long_short | -94.3% | -98.2% | 94.3% | -23.86 | -26.27 | -20.49 | -59.3% | 3,065 | 28.2% | 0.33 | +15.4% |
| `alpha_8486_nasdaq_30m_kalman_efficiency_trend_40_3_0_55_3_30_lo` | NASDAQ | 30m | long_only | +0.3% | +0.4% | 8.3% | 0.09 | 0.96 | -2.30 | -3.6% | 41 | 43.9% | 1.03 | +15.3% |
| `alpha_8487_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | +1.4% | +1.9% | 1.8% | 0.76 | 0.80 | 0.90 | +0.8% | 13 | 53.9% | 2.00 | +15.3% |
| `alpha_8488_nasdaq_15m_liquidity_sweep_reversal_24_0_38_16_lo` | NASDAQ | 15m | long_only | -30.4% | -40.1% | 32.0% | -3.44 | -2.82 | -4.61 | -17.4% | 298 | 41.6% | 0.55 | +15.5% |
| `alpha_8489_nasdaq_5m_kalman_efficiency_trend_18_3_0_4_3_30_ls` | NASDAQ | 5m | long_short | -74.6% | -85.5% | 75.0% | -10.32 | -12.90 | -6.30 | -26.3% | 1,244 | 19.2% | 0.44 | +15.4% |
| `alpha_8490_nasdaq_30m_hurst_variance_regime_4_48_0_2_2_0_ls` | NASDAQ | 30m | long_short | -64.6% | -76.9% | 65.9% | -9.66 | -10.57 | -8.89 | -31.2% | 922 | 29.5% | 0.39 | +15.3% |
| `alpha_8491_nasdaq_15m_asymmetric_semivariance_60_0_42_momentum_l` | NASDAQ | 15m | long_only | +4.9% | +7.0% | 11.2% | 0.64 | 1.67 | -1.66 | -4.2% | 129 | 33.3% | 1.16 | +15.5% |
| `alpha_8492_nasdaq_1h_gp_ema20_min2_max2_volr_6_2_0_3_ls` | NASDAQ | 1h | long_short | -19.3% | -26.0% | 20.1% | -1.80 | -1.71 | -1.97 | -7.6% | 76 | 32.9% | 0.56 | +15.3% |
| `alpha_8493_nasdaq_5m_comp_hurst_vari_vwap_volum_filter_so` | NASDAQ | 5m | short_only | -41.4% | -52.9% | 41.5% | -10.64 | -11.68 | -9.77 | -17.5% | 536 | 18.3% | 0.28 | +15.4% |
| `alpha_8494_nasdaq_15m_kalman_efficiency_trend_40_8_0_55_3_30_so` | NASDAQ | 15m | short_only | -13.0% | -17.9% | 15.9% | -1.29 | -2.44 | 0.39 | +1.2% | 101 | 32.7% | 0.72 | +15.5% |
| `alpha_8495_nasdaq_4h_gp_ema20_min2_ltm05_fundz_9_0_5_lo` | NASDAQ | 4h | long_only | +2.0% | +2.8% | 4.9% | 0.57 | 1.38 | -2.87 | -1.9% | 7 | 42.9% | 1.56 | +15.5% |
| `alpha_8496_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 15m | short_only | -53.1% | -65.6% | 53.2% | -8.76 | -10.85 | -6.18 | -19.1% | 603 | 24.1% | 0.37 | +15.5% |
| `alpha_8497_nasdaq_1d_gp_ema20_max2_max2_volr_12_0_3_ls` | NASDAQ | 1d | long_short | -11.6% | -15.9% | 17.1% | -0.73 | 0.16 | -1.84 | -12.2% | 4 | 0.0% | 0.00 | +15.7% |
| `alpha_8498_nasdaq_1h_hurst_variance_regime_4_72_0_16_1_8_so` | NASDAQ | 1h | short_only | -34.0% | -44.3% | 34.5% | -5.14 | -5.63 | -4.81 | -14.4% | 264 | 30.7% | 0.42 | +15.3% |
| `alpha_8499_nasdaq_5m_liquidity_sweep_reversal_16_0_28_16_ls` | NASDAQ | 5m | long_short | -91.3% | -96.8% | 91.3% | -17.30 | -21.27 | -12.68 | -51.0% | 2,656 | 31.6% | 0.40 | +15.4% |
| `alpha_8500_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 30m | long_only | -16.7% | -22.8% | 22.7% | -2.66 | -3.05 | -1.87 | -4.2% | 138 | 30.4% | 0.59 | +15.3% |
| `alpha_8501_nasdaq_15m_hurst_variance_regime_3_72_0_12_1_6_ls` | NASDAQ | 15m | long_short | -94.2% | -98.2% | 94.3% | -19.36 | -21.85 | -16.36 | -60.1% | 2,839 | 21.6% | 0.29 | +15.5% |
| `alpha_8502_nasdaq_30m_kalman_efficiency_trend_40_5_0_25_3_30_lo` | NASDAQ | 30m | long_only | -7.0% | -9.7% | 16.7% | -0.73 | 0.14 | -2.28 | -7.4% | 85 | 30.6% | 0.82 | +15.3% |
| `alpha_8503_nasdaq_5m_comp_heiken_ma_vwap_volum_filter_so` | NASDAQ | 5m | short_only | -76.3% | -86.9% | 76.4% | -17.85 | -20.05 | -14.74 | -35.6% | 1,435 | 22.2% | 0.32 | +15.4% |
| `alpha_8504_nasdaq_15m_gp_ema20_min2_min2_vsurge_3_0_3_ls` | NASDAQ | 15m | long_short | -26.1% | -34.8% | 31.4% | -1.62 | -3.58 | 0.86 | +5.0% | 155 | 30.3% | 0.66 | +15.5% |
| `alpha_8505_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | +1.3% | +1.8% | 1.7% | 0.70 | 0.39 | 1.12 | +1.0% | 13 | 61.5% | 1.88 | +15.3% |
| `alpha_8506_nasdaq_15m_liquidity_sweep_reversal_40_0_28_6_lo` | NASDAQ | 15m | long_only | -27.3% | -36.2% | 28.1% | -3.99 | -3.73 | -4.72 | -14.4% | 361 | 38.2% | 0.52 | +15.5% |
| `alpha_8507_nasdaq_15m_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 15m | long_short | -63.4% | -75.8% | 63.5% | -6.73 | -7.20 | -6.65 | -33.2% | 1,080 | 42.0% | 0.56 | +15.5% |
| `alpha_8508_nasdaq_30m_hurst_variance_regime_8_36_0_12_1_6_lo` | NASDAQ | 30m | long_only | -41.8% | -53.4% | 43.7% | -5.17 | -4.00 | -7.51 | -24.0% | 528 | 37.1% | 0.53 | +15.3% |
| `alpha_8509_nasdaq_5m_kalman_efficiency_trend_28_3_0_25_3_30_so` | NASDAQ | 5m | short_only | -50.3% | -62.7% | 50.4% | -6.32 | -9.78 | -1.97 | -8.6% | 529 | 20.6% | 0.45 | +15.4% |
| `alpha_8510_nasdaq_4h_gp_ema20_min2_max2_ret_8_wi_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8511_nasdaq_1d_gp_ema20_min2_fundz_9_zs24_0_3_ls` | NASDAQ | 1d | long_short | +3.8% | +5.4% | 12.5% | 0.34 | -0.58 | 1.72 | +10.9% | 1 | 100.0% | 999.00 | +15.7% |
| `alpha_8512_nasdaq_5m_liquidity_sweep_reversal_16_0_38_6_so` | NASDAQ | 5m | short_only | -76.5% | -87.1% | 76.5% | -18.07 | -23.22 | -12.19 | -32.6% | 1,564 | 19.9% | 0.25 | +15.4% |
| `alpha_8513_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti` | NASDAQ | 1h | short_only | +0.1% | +0.2% | 0.0% | 1.19 | 1.42 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +15.3% |
| `alpha_8514_nasdaq_30m_gp_ema20_min2_ltm05_wick_12_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.3% |
| `alpha_8515_nasdaq_15m_kalman_efficiency_trend_18_8_0_4_3_30_ls` | NASDAQ | 15m | long_short | -42.9% | -54.7% | 47.3% | -3.33 | -4.21 | -1.98 | -12.0% | 440 | 26.4% | 0.65 | +15.5% |
| `alpha_8516_nasdaq_1h_hurst_variance_regime_4_72_0_2_2_0_so` | NASDAQ | 1h | short_only | -32.9% | -43.0% | 32.9% | -5.58 | -5.59 | -5.81 | -14.4% | 213 | 26.3% | 0.34 | +15.3% |
| `alpha_8517_nasdaq_5m_comp_hurst_vari_vwap_volum_dip_in_lo` | NASDAQ | 5m | long_only | -37.0% | -47.8% | 37.9% | -7.03 | -7.75 | -5.69 | -11.8% | 523 | 34.2% | 0.41 | +15.4% |
| `alpha_8518_nasdaq_15m_asymmetric_semivariance_24_0_32_contrarian` | NASDAQ | 15m | long_short | -46.8% | -58.9% | 47.3% | -4.22 | -4.03 | -4.69 | -22.8% | 916 | 43.5% | 0.67 | +15.5% |
| `alpha_8519_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -15.0% | -20.5% | 17.4% | -4.16 | -4.19 | -4.07 | -4.5% | 78 | 26.9% | 0.35 | +15.3% |
| `alpha_8520_nasdaq_1h_gp_ema20_min2_sub_volr_6_24_0_3_ls` | NASDAQ | 1h | long_short | -8.1% | -11.3% | 19.0% | -0.61 | -2.50 | 2.37 | +11.0% | 122 | 41.8% | 0.86 | +15.3% |
| `alpha_8521_nasdaq_30m_kalman_efficiency_trend_40_5_0_4_3_30_lo` | NASDAQ | 30m | long_only | -5.4% | -7.6% | 13.0% | -0.61 | -0.23 | -1.31 | -4.0% | 70 | 35.7% | 0.83 | +15.3% |
| `alpha_8522_nasdaq_15m_liquidity_sweep_reversal_40_0_28_10_lo` | NASDAQ | 15m | long_only | -20.7% | -27.9% | 23.9% | -2.43 | -1.88 | -3.41 | -12.1% | 302 | 40.4% | 0.67 | +15.5% |
| `alpha_8523_nasdaq_30m_hurst_variance_regime_4_72_0_12_1_6_ls` | NASDAQ | 30m | long_short | -71.0% | -82.6% | 71.5% | -9.86 | -9.52 | -10.77 | -37.7% | 1,229 | 31.1% | 0.43 | +15.3% |
| `alpha_8524_nasdaq_5m_comp_rsi_regime_liquidity_dip_in_so` | NASDAQ | 5m | short_only | -35.3% | -45.9% | 35.9% | -10.27 | -12.23 | -7.03 | -10.0% | 425 | 19.3% | 0.25 | +15.4% |
| `alpha_8525_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 15m | long_only | -48.5% | -60.7% | 50.6% | -9.13 | -11.44 | -5.55 | -13.7% | 635 | 26.5% | 0.38 | +15.5% |
| `alpha_8526_nasdaq_5m_gp_ema20_add_gt05_eff_8_min_0_45_so` | NASDAQ | 5m | short_only | -24.1% | -32.2% | 24.5% | -4.94 | -5.56 | -3.64 | -6.3% | 203 | 21.2% | 0.40 | +15.4% |
| `alpha_8527_nasdaq_15m_hurst_variance_regime_3_72_0_16_1_8_ls` | NASDAQ | 15m | long_short | -89.9% | -96.0% | 89.9% | -16.14 | -19.55 | -12.72 | -52.1% | 2,216 | 20.9% | 0.28 | +15.5% |
| `alpha_8528_nasdaq_5m_liquidity_sweep_reversal_16_0_38_10_so` | NASDAQ | 5m | short_only | -71.8% | -83.2% | 71.9% | -13.61 | -18.18 | -8.67 | -28.3% | 1,375 | 25.4% | 0.33 | +15.4% |
| `alpha_8529_nasdaq_1d_gp_ema20_min2_sub_volr_8_32_0_3_ls` | NASDAQ | 1d | long_short | +5.1% | +7.3% | 3.0% | 1.36 | -0.33 | 2.97 | +5.6% | 1 | 100.0% | 999.00 | +15.7% |
| `alpha_8530_nasdaq_5m_kalman_efficiency_trend_28_3_0_4_3_30_so` | NASDAQ | 5m | short_only | -44.1% | -55.9% | 44.1% | -5.47 | -9.17 | -1.11 | -5.0% | 427 | 19.2% | 0.46 | +15.4% |
| `alpha_8531_nasdaq_15m_asymmetric_semivariance_24_0_42_contrarian` | NASDAQ | 15m | long_short | -46.9% | -59.1% | 47.2% | -4.66 | -4.37 | -5.33 | -23.6% | 768 | 43.1% | 0.62 | +15.5% |
| `alpha_8532_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti` | NASDAQ | 1h | short_only | +0.1% | +0.2% | 0.0% | 1.19 | 1.42 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +15.3% |
| `alpha_8533_nasdaq_4h_gp_ema20_min2_sub_ret_8_vsu_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8534_nasdaq_1h_hurst_variance_regime_4_96_0_12_1_6_so` | NASDAQ | 1h | short_only | -32.5% | -42.5% | 32.7% | -3.74 | -3.32 | -4.64 | -18.0% | 302 | 33.1% | 0.52 | +15.3% |
| `alpha_8535_nasdaq_30m_kalman_efficiency_trend_40_5_0_55_3_30_lo` | NASDAQ | 30m | long_only | -5.5% | -7.7% | 12.6% | -0.73 | -0.45 | -1.48 | -3.0% | 59 | 39.0% | 0.81 | +15.3% |
| `alpha_8536_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -11.1% | -15.3% | 18.1% | -2.14 | -2.86 | -0.81 | -1.6% | 76 | 27.6% | 0.59 | +15.3% |
| `alpha_8537_nasdaq_15m_liquidity_sweep_reversal_40_0_28_16_lo` | NASDAQ | 15m | long_only | -20.5% | -27.6% | 23.4% | -2.13 | -1.29 | -3.50 | -13.9% | 247 | 44.9% | 0.68 | +15.5% |
| `alpha_8538_nasdaq_5m_comp_rsi_regime_ibs_revers_dip_in_so` | NASDAQ | 5m | short_only | -99.0% | -99.8% | 99.0% | -50.84 | -51.55 | -49.71 | -76.1% | 4,542 | 12.7% | 0.10 | +15.4% |
| `alpha_8539_nasdaq_30m_hurst_variance_regime_4_72_0_16_1_8_ls` | NASDAQ | 30m | long_short | -64.5% | -76.8% | 65.1% | -9.13 | -9.09 | -9.55 | -32.7% | 1,015 | 29.4% | 0.42 | +15.3% |
| `alpha_8540_nasdaq_15m_kalman_efficiency_trend_18_8_0_55_3_30_ls` | NASDAQ | 15m | long_short | -36.3% | -47.1% | 41.4% | -2.82 | -3.76 | -1.27 | -7.5% | 398 | 27.1% | 0.69 | +15.5% |
| `alpha_8541_xauusd_15m_intraday_orb_7_0_60_20_0_0_1_2_breakout_1` | XAUUSD | 15m | long_short | -31.5% | -14.2% | 34.2% | -1.17 | -1.41 | -0.70 | -7.5% | 884 | 33.9% | 0.84 | +55.0% |
| `alpha_8542_xauusd_5m_daily_anchored_vwap_0_7_21_1_8_0_2_6_16_mea` | XAUUSD | 5m | long_short | -42.9% | -31.6% | 43.3% | -3.47 | -3.27 | -4.07 | -15.9% | 1,180 | 47.6% | 0.66 | +10.0% |
| `alpha_8543_xauusd_15m_session_gated_reversal_7_20_10_25_0_75_0_5` | XAUUSD | 15m | long_short | -21.2% | -9.2% | 23.6% | -1.16 | -1.40 | -0.73 | -5.2% | 770 | 50.0% | 0.82 | +55.0% |
| `alpha_8544_xauusd_30m_prev_day_hl_intraday_7_21_sweep_fade_12_2` | XAUUSD | 30m | long_short | -29.9% | -11.1% | 31.6% | -1.46 | -1.35 | -1.67 | -13.9% | 715 | 47.1% | 0.76 | +80.5% |
| `alpha_8545_xauusd_15m_intraday_squeeze_breakout_7_21_20_1_8_1_5` | XAUUSD | 15m | long_short | -57.8% | -29.5% | 58.7% | -3.74 | -4.58 | -1.82 | -11.9% | 1,363 | 28.3% | 0.64 | +55.0% |
| `alpha_8546_xauusd_5m_intraday_cvd_imbalance_0_7_21_16_1_5_12_tre` | XAUUSD | 5m | long_short | -91.5% | -81.1% | 91.5% | -9.90 | -9.31 | -11.44 | -55.4% | 5,761 | 27.8% | 0.57 | +10.0% |
| `alpha_8547_xauusd_30m_overnight_gap_intraday_20_7_20_0_35_4_0_16` | XAUUSD | 30m | long_short | -48.2% | -19.6% | 51.2% | -1.98 | -1.34 | -3.02 | -34.5% | 488 | 48.6% | 0.63 | +80.5% |
| `alpha_8548_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | XAUUSD | 15m | long_only | -24.7% | -10.9% | 26.2% | -2.27 | -2.06 | -2.69 | -11.0% | 228 | 36.8% | 0.45 | +55.0% |
| `alpha_8549_xauusd_4h_kalman_efficiency_trend_18_3_0_55_3_30_lo` | XAUUSD | 4h | long_only | +40.0% | +7.0% | 16.0% | 0.69 | 0.43 | 1.13 | +24.9% | 71 | 46.5% | 2.06 | +99.2% |
| `alpha_8550_xauusd_30m_gp_ema20_min2_sub_ret_8_wic_0_5_lo_eod0` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +80.5% |
| `alpha_8551_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt` | XAUUSD | 1d | long_only | +1.9% | +0.3% | 2.3% | 0.18 | 0.29 | 0.08 | +0.3% | 6 | 50.0% | 1.85 | +91.4% |
| `alpha_8552_xauusd_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_l` | XAUUSD | 5m | long_short | -8.7% | -6.0% | 19.6% | -0.39 | -0.45 | -0.24 | -1.8% | 540 | 30.0% | 0.94 | +10.0% |
| `alpha_8553_xauusd_4h_gp_ema20_min2_add_volr_8_32_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +99.2% |
| `alpha_8554_xauusd_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | XAUUSD | 15m | long_only | -66.6% | -35.9% | 67.2% | -4.75 | -5.38 | -3.46 | -22.8% | 2,176 | 29.6% | 0.61 | +55.0% |
| `alpha_8555_xauusd_1d_kalman_efficiency_trend_40_5_0_25_3_30_so` | XAUUSD | 1d | short_only | -8.8% | -1.5% | 29.7% | -0.12 | -0.89 | 0.69 | +16.6% | 11 | 36.4% | 0.71 | +91.4% |
| `alpha_8556_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea` | XAUUSD | 5m | short_only | -57.4% | -43.8% | 57.4% | -5.45 | -5.34 | -5.95 | -20.4% | 1,585 | 45.9% | 0.55 | +10.0% |
| `alpha_8557_xauusd_30m_asymmetric_semivariance_24_0_22_momentum_l` | XAUUSD | 30m | long_short | -53.2% | -22.3% | 66.1% | -1.09 | -2.62 | 1.02 | +25.1% | 2,288 | 29.2% | 0.86 | +80.5% |
| `alpha_8558_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | XAUUSD | 15m | long_short | -52.8% | -26.3% | 54.8% | -2.13 | -1.49 | -3.50 | -32.4% | 498 | 48.4% | 0.65 | +55.0% |
| `alpha_8559_xauusd_1h_comp_hurst_vari_impulse_ef_agree_ls` | XAUUSD | 1h | long_short | -24.2% | -6.7% | 25.2% | -1.21 | -1.46 | -1.11 | -10.9% | 568 | 35.2% | 0.71 | +101.0% |
| `alpha_8560_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | XAUUSD | 5m | long_only | -13.1% | -9.1% | 13.8% | -2.32 | -1.96 | -3.76 | -4.8% | 479 | 38.0% | 0.61 | +10.0% |
| `alpha_8561_xauusd_1h_gp_ema20_min2_add_ret_8_vol_0_5_lo` | XAUUSD | 1h | long_only | -1.1% | -0.3% | 7.9% | -0.05 | 0.73 | -0.77 | -6.0% | 30 | 53.3% | 0.94 | +101.0% |
| `alpha_8562_xauusd_30m_gp_ema20_min2_sub_ret_8_wic_0_5_lo_eod0` | XAUUSD | 30m | long_only | +0.3% | +0.1% | 0.2% | 0.58 | 0.69 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +80.5% |
| `alpha_8563_xauusd_4h_vwap_volume_dislocation_20_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -1.5% | -0.3% | 12.2% | -0.01 | -0.32 | 0.36 | +4.8% | 140 | 43.6% | 0.99 | +99.2% |
| `alpha_8564_xauusd_15m_comp_kalman_eff_prev_day_h_agree_ls_eod21` | XAUUSD | 15m | long_short | +0.9% | +0.4% | 4.7% | 0.14 | -0.03 | 0.57 | +1.2% | 126 | 38.9% | 1.06 | +55.0% |
| `alpha_8565_xauusd_1d_hurst_variance_regime_3_72_0_16_1_8_so` | XAUUSD | 1d | short_only | -25.4% | -4.8% | 28.5% | -0.83 | -0.18 | -2.49 | -21.5% | 65 | 36.9% | 0.46 | +91.4% |
| `alpha_8566_xauusd_5m_asia_range_breakout_0_7_20_0_0_so_eod20` | XAUUSD | 5m | short_only | +11.6% | +7.7% | 10.0% | 0.65 | 0.51 | 0.98 | +5.2% | 273 | 42.9% | 1.16 | +10.0% |
| `alpha_8567_xauusd_30m_kalman_efficiency_trend_12_5_0_4_3_30_ls` | XAUUSD | 30m | long_short | -31.0% | -11.6% | 39.6% | -0.52 | -0.55 | -0.47 | -11.8% | 927 | 32.1% | 0.90 | +80.5% |
| `alpha_8568_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | XAUUSD | 5m | short_only | -30.6% | -21.9% | 30.9% | -2.78 | -2.36 | -4.23 | -12.1% | 1,067 | 26.5% | 0.70 | +10.0% |
| `alpha_8569_xauusd_4h_comp_rsi_regime_ibs_revers_dip_in_lo` | XAUUSD | 4h | long_only | +8.3% | +1.6% | 19.1% | 0.24 | 0.23 | 0.27 | +2.9% | 492 | 60.8% | 1.08 | +99.2% |
| `alpha_8570_xauusd_15m_gp_ema20_min2_ema8_ret_8_su_0_5_lo_eod0` | XAUUSD | 15m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +55.0% |
| `alpha_8571_xauusd_15m_gp_ema20_min2_mul_ret_8_vol_0_3_ls` | XAUUSD | 15m | long_short | -56.2% | -28.5% | 57.0% | -1.87 | -2.04 | -1.54 | -20.9% | 1,306 | 34.0% | 0.76 | +55.0% |
| `alpha_8572_xauusd_5m_comp_kalman_eff_prev_day_h_agree_ls_eod21` | XAUUSD | 5m | long_short | -10.0% | -6.9% | 11.5% | -1.77 | -2.07 | -0.92 | -1.3% | 190 | 32.6% | 0.57 | +10.0% |
| `alpha_8573_xauusd_30m_liquidity_sweep_reversal_16_0_28_10_so` | XAUUSD | 30m | short_only | -51.0% | -21.1% | 55.8% | -1.82 | -2.74 | -0.47 | -7.6% | 1,160 | 47.1% | 0.74 | +80.5% |
| `alpha_8574_xauusd_30m_gp_ema20_min2_sub_ret_8_wic_0_35_so_eod20` | XAUUSD | 30m | short_only | -21.9% | -7.9% | 35.3% | -0.58 | -2.53 | 1.07 | +19.0% | 542 | 33.4% | 0.87 | +80.5% |
| `alpha_8575_xauusd_1d_comp_hurst_vari_ibs_revers_dip_in_so` | XAUUSD | 1d | short_only | -16.6% | -3.0% | 31.1% | -0.25 | -0.48 | -0.01 | -2.2% | 82 | 50.0% | 0.77 | +91.4% |
| `alpha_8576_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | XAUUSD | 15m | long_short | -28.9% | -12.9% | 31.2% | -2.25 | -2.48 | -1.84 | -9.1% | 474 | 40.7% | 0.59 | +55.0% |
| `alpha_8577_xauusd_5m_gp_ema20_min2_ret_32_tanh_w_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +10.0% |
| `alpha_8578_xauusd_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre` | XAUUSD | 5m | long_only | -76.4% | -62.3% | 76.5% | -9.52 | -9.78 | -9.11 | -36.9% | 3,591 | 26.9% | 0.55 | +10.0% |
| `alpha_8579_xauusd_1h_kalman_efficiency_trend_12_5_0_55_3_30_lo` | XAUUSD | 1h | long_only | +5.2% | +1.3% | 27.4% | 0.16 | -0.02 | 0.51 | +8.1% | 272 | 38.2% | 1.07 | +101.0% |
| `alpha_8580_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | XAUUSD | 15m | long_only | -36.0% | -16.6% | 39.0% | -1.73 | -1.03 | -3.04 | -23.9% | 213 | 51.2% | 0.58 | +55.0% |
| `alpha_8581_xauusd_4h_hurst_variance_regime_4_72_0_12_1_6_ls` | XAUUSD | 4h | long_short | -56.8% | -15.5% | 58.5% | -1.38 | -0.95 | -2.14 | -38.1% | 992 | 41.0% | 0.73 | +99.2% |
| `alpha_8582_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_s` | XAUUSD | 5m | short_only | -6.8% | -4.7% | 8.5% | -1.75 | -2.21 | -0.46 | -0.5% | 164 | 37.2% | 0.62 | +10.0% |
| `alpha_8583_xauusd_30m_vwap_volume_dislocation_20_2_0_1_45_absorp` | XAUUSD | 30m | long_short | -15.4% | -5.4% | 21.4% | -0.93 | -0.51 | -1.58 | -10.9% | 413 | 50.1% | 0.77 | +80.5% |
| `alpha_8584_xauusd_15m_comp_kalman_eff_session_ga_dip_in_ls_eod21` | XAUUSD | 15m | long_short | -1.1% | -0.5% | 1.5% | -1.37 | -1.17 | -1.81 | -0.5% | 10 | 10.0% | 0.03 | +55.0% |
| `alpha_8585_xauusd_30m_asymmetric_semivariance_24_0_22_momentum_l` | XAUUSD | 30m | long_only | +11.9% | +3.8% | 27.3% | 0.32 | 0.83 | -0.43 | -9.5% | 1,035 | 36.5% | 1.06 | +80.5% |
| `alpha_8586_xauusd_30m_gp_ema20_mul_gt05_wick_1_su_0_35_so_eod20` | XAUUSD | 30m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +80.5% |
| `alpha_8587_xauusd_1d_gp_ema20_min2_ema20_ret_32_0_3_ls` | XAUUSD | 1d | long_short | -6.7% | -1.1% | 29.9% | -0.04 | -0.81 | 0.71 | +22.1% | 16 | 50.0% | 0.84 | +91.4% |
| `alpha_8588_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa` | XAUUSD | 5m | long_short | -38.8% | -28.3% | 42.4% | -2.00 | -1.38 | -3.71 | -21.4% | 333 | 53.1% | 0.68 | +10.0% |
| `alpha_8589_xauusd_30m_comp_asymmetric_donchian_b_filter_so` | XAUUSD | 30m | short_only | -30.6% | -11.4% | 42.2% | -0.95 | -2.30 | 0.77 | +10.6% | 460 | 31.5% | 0.78 | +80.5% |
| `alpha_8590_xauusd_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | XAUUSD | 15m | long_short | -90.6% | -61.7% | 90.7% | -6.19 | -6.49 | -5.52 | -47.5% | 4,374 | 28.1% | 0.61 | +55.0% |
| `alpha_8591_xauusd_30m_hurst_variance_regime_3_36_0_2_2_0_lo` | XAUUSD | 30m | long_only | -29.0% | -10.8% | 36.5% | -1.26 | -0.88 | -1.87 | -18.9% | 1,884 | 40.3% | 0.84 | +80.5% |
| `alpha_8592_xauusd_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_l` | XAUUSD | 5m | long_only | -10.4% | -7.2% | 20.3% | -0.67 | -0.95 | -0.03 | -0.4% | 430 | 33.5% | 0.90 | +10.0% |
| `alpha_8593_xauusd_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | XAUUSD | 4h | short_only | +1.4% | +0.3% | 9.6% | 0.09 | -0.10 | 0.31 | +2.6% | 86 | 45.4% | 1.05 | +99.2% |
| `alpha_8594_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | XAUUSD | 5m | short_only | -42.9% | -31.5% | 43.0% | -4.70 | -5.04 | -3.83 | -10.8% | 1,014 | 45.7% | 0.58 | +10.0% |
| `alpha_8595_xauusd_1d_kalman_efficiency_trend_40_5_0_4_3_30_so` | XAUUSD | 1d | short_only | -1.0% | -0.2% | 25.0% | 0.03 | -0.63 | 0.62 | +14.8% | 8 | 37.5% | 1.01 | +91.4% |
| `alpha_8596_xauusd_30m_gp_ema20_ret_8_0_45_so_eod21` | XAUUSD | 30m | short_only | -17.0% | -6.0% | 23.8% | -0.68 | -1.32 | -0.06 | -1.3% | 395 | 34.9% | 0.83 | +80.5% |
| `alpha_8597_xauusd_1h_comp_rsi_regime_liquidity_dip_in_ls` | XAUUSD | 1h | long_short | -41.8% | -12.6% | 43.2% | -1.87 | -2.63 | -0.83 | -9.2% | 507 | 34.5% | 0.61 | +101.0% |
| `alpha_8598_xauusd_15m_comp_kalman_eff_prev_day_h_agree_lo_eod21` | XAUUSD | 15m | long_only | +1.4% | +0.6% | 3.4% | 0.24 | 0.04 | 0.66 | +1.3% | 60 | 41.7% | 1.15 | +55.0% |
| `alpha_8599_ethusdt_15m_intraday_orb_13_30_30_21_0_1_2_0_breakout` | ETHUSDT | 15m | long_short | +8.0% | +3.2% | 51.2% | 0.26 | 0.06 | 0.87 | +16.3% | 805 | 40.6% | 1.04 | -51.3% |
| `alpha_8600_ethusdt_5m_daily_anchored_vwap_0_7_22_2_0_0_2_8_18_me` | ETHUSDT | 5m | long_short | -76.3% | -62.3% | 77.5% | -3.28 | -3.32 | -3.21 | -36.5% | 969 | 51.6% | 0.68 | -40.5% |
| `alpha_8601_ethusdt_15m_session_gated_reversal_12_20_10_24_0_76_0` | ETHUSDT | 15m | long_short | -65.8% | -35.3% | 71.2% | -1.83 | -1.56 | -2.53 | -32.8% | 519 | 50.3% | 0.69 | -51.3% |
| `alpha_8602_ethusdt_30m_prev_day_hl_intraday_7_21_sweep_fade_12_2` | ETHUSDT | 30m | long_short | -61.8% | -27.4% | 68.6% | -0.90 | -0.60 | -1.71 | -36.6% | 757 | 50.9% | 0.84 | -32.5% |
| `alpha_8603_ethusdt_15m_intraday_squeeze_breakout_6_22_20_1_8_1_5` | ETHUSDT | 15m | long_short | -71.2% | -39.7% | 74.5% | -1.25 | -1.35 | -0.98 | -22.9% | 1,971 | 33.3% | 0.88 | -51.3% |
| `alpha_8604_ethusdt_5m_intraday_cvd_imbalance_0_12_21_16_1_6_12_d` | ETHUSDT | 5m | long_short | -88.1% | -76.4% | 88.4% | -4.58 | -4.64 | -4.58 | -39.5% | 1,866 | 42.8% | 0.64 | -40.5% |
| `alpha_8605_ethusdt_30m_overnight_gap_intraday_20_13_21_0_6_5_0_1` | ETHUSDT | 30m | long_short | +30.4% | +9.2% | 45.1% | 0.42 | 0.26 | 0.90 | +23.3% | 666 | 47.0% | 1.09 | -32.5% |
| `alpha_8606_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | ETHUSDT | 15m | long_only | -33.6% | -15.3% | 39.8% | -1.12 | -1.34 | -0.38 | -2.9% | 267 | 46.4% | 0.73 | -51.3% |
| `alpha_8607_ethusdt_4h_gp_ema20_min2_ema8_ret_32_r_0_5_lo` | ETHUSDT | 4h | long_only | +65.3% | +10.6% | 13.7% | 0.81 | 0.56 | 1.27 | +32.6% | 22 | 45.5% | 3.15 | -62.5% |
| `alpha_8608_ethusdt_30m_gp_ema20_min2_sub_ret_4_wic_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +7.4% | +2.4% | 2.4% | 0.55 | -0.39 | 1.06 | +7.8% | 4 | 75.0% | 15.43 | -32.5% |
| `alpha_8609_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus` | ETHUSDT | 30m | short_only | -51.9% | -21.6% | 60.0% | -0.55 | -0.63 | -0.32 | -12.4% | 941 | 37.0% | 0.91 | -32.5% |
| `alpha_8610_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1` | ETHUSDT | 5m | short_only | +3.8% | +2.5% | 25.1% | 0.23 | 0.52 | -0.69 | -8.2% | 436 | 35.3% | 1.04 | -40.5% |
| `alpha_8611_ethusdt_15m_kalman_efficiency_trend_40_8_0_55_3_30_ls` | ETHUSDT | 15m | long_short | -31.0% | -14.0% | 59.0% | -0.03 | -0.02 | -0.05 | -8.1% | 723 | 30.1% | 0.99 | -51.3% |
| `alpha_8612_ethusdt_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_t` | ETHUSDT | 15m | long_short | -95.5% | -71.5% | 95.8% | -2.46 | -1.97 | -4.23 | -68.2% | 4,362 | 32.0% | 0.83 | -51.3% |
| `alpha_8613_ethusdt_1h_gp_ema20_min2_ret_4_sub_wic_0_35_so` | ETHUSDT | 1h | short_only | -90.3% | -44.2% | 95.9% | -0.54 | -1.20 | 1.22 | +93.6% | 110 | 46.4% | 0.75 | +22.4% |
| `alpha_8614_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_me` | ETHUSDT | 5m | short_only | -88.5% | -76.9% | 89.0% | -5.18 | -5.46 | -4.48 | -38.5% | 1,689 | 49.6% | 0.56 | -40.5% |
| `alpha_8615_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_l` | ETHUSDT | 5m | long_only | -94.7% | -86.3% | 95.8% | -3.96 | -3.77 | -4.43 | -61.9% | 2,936 | 29.7% | 0.72 | -40.5% |
| `alpha_8616_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 15m | long_only | -65.1% | -34.7% | 72.6% | -1.66 | -2.21 | -0.03 | -1.9% | 351 | 57.8% | 0.68 | -51.3% |
| `alpha_8617_ethusdt_1d_gp_ema20_min2_min2_eff_16_w_0_3_ls` | ETHUSDT | 1d | long_short | +74.1% | +9.7% | 42.3% | 0.45 | 0.20 | 0.97 | +64.2% | 18 | 61.1% | 2.22 | +154.0% |
| `alpha_8618_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | ETHUSDT | 5m | long_short | -38.7% | -28.2% | 40.6% | -2.75 | -2.63 | -3.04 | -14.7% | 696 | 45.8% | 0.67 | -40.5% |
| `alpha_8619_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 15m | long_only | -34.9% | -16.0% | 39.3% | -1.10 | -1.31 | -0.50 | -4.8% | 523 | 37.7% | 0.79 | -51.3% |
| `alpha_8620_ethusdt_30m_gp_ema20_min2_max2_ret_8_vs_0_35_so_eod20` | ETHUSDT | 30m | short_only | -10.4% | -3.6% | 13.7% | -0.90 | 0.02 | -2.39 | -10.4% | 68 | 35.3% | 0.60 | -32.5% |
| `alpha_8621_ethusdt_5m_comp_heiken_ma_ibs_revers_dip_in_so` | ETHUSDT | 5m | short_only | -100.0% | -99.9% | 100.0% | -21.45 | -22.18 | -20.10 | -95.2% | 10,737 | 33.1% | 0.43 | -40.5% |
| `alpha_8622_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | long_short | -98.7% | -94.6% | 98.7% | -8.98 | -8.91 | -9.14 | -72.7% | 3,944 | 29.6% | 0.61 | -40.5% |
| `alpha_8623_ethusdt_30m_hurst_variance_regime_8_72_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -89.7% | -52.9% | 92.7% | -1.77 | -1.92 | -1.42 | -42.6% | 1,886 | 40.5% | 0.78 | -32.5% |
| `alpha_8624_ethusdt_15m_comp_kalman_eff_prev_day_h_agree_lo_eod21` | ETHUSDT | 15m | long_only | -5.7% | -2.4% | 13.0% | -0.41 | -0.46 | -0.26 | -0.6% | 60 | 40.0% | 0.77 | -51.3% |
| `alpha_8625_ethusdt_5m_kalman_efficiency_trend_12_8_0_55_3_30_ls` | ETHUSDT | 5m | long_short | -95.3% | -87.4% | 96.3% | -3.50 | -3.66 | -3.11 | -54.8% | 3,082 | 26.6% | 0.77 | -40.5% |
| `alpha_8626_ethusdt_5m_asia_range_breakout_0_7_20_0_0_so_eod20` | ETHUSDT | 5m | short_only | +17.1% | +11.3% | 20.9% | 0.49 | 0.77 | -0.49 | -5.9% | 298 | 46.6% | 1.10 | -40.5% |
| `alpha_8627_ethusdt_15m_liquidity_sweep_reversal_60_0_38_16_lo` | ETHUSDT | 15m | long_only | -73.7% | -41.8% | 77.6% | -1.50 | -1.43 | -1.77 | -31.0% | 712 | 52.1% | 0.75 | -51.3% |
| `alpha_8628_ethusdt_15m_gp_ema20_min2_min2_ret_8_wi_0_5_lo_eod0` | ETHUSDT | 15m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -51.3% |
| `alpha_8629_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp` | ETHUSDT | 1h | short_only | -47.8% | -15.0% | 55.2% | -0.76 | -0.95 | -0.38 | -11.7% | 255 | 54.5% | 0.74 | +22.4% |
| `alpha_8630_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_ls_eod21` | ETHUSDT | 5m | long_short | -24.2% | -17.1% | 24.3% | -2.71 | -2.10 | -4.69 | -10.9% | 161 | 33.5% | 0.46 | -40.5% |
| `alpha_8631_ethusdt_15m_asymmetric_semivariance_60_0_32_contraria` | ETHUSDT | 15m | long_short | -92.8% | -65.6% | 94.1% | -1.81 | -2.05 | -1.15 | -35.8% | 981 | 57.7% | 0.75 | -51.3% |
| `alpha_8632_ethusdt_30m_gp_ema20_min2_mul_volr_6_24_0_35_so_eod20` | ETHUSDT | 30m | short_only | -71.6% | -34.1% | 80.1% | -0.55 | -0.72 | -0.14 | -17.3% | 1,056 | 47.2% | 0.92 | -32.5% |
| `alpha_8633_ethusdt_1h_hurst_variance_regime_4_48_0_12_1_6_so` | ETHUSDT | 1h | short_only | -90.7% | -44.8% | 92.4% | -1.68 | -2.13 | -0.71 | -30.7% | 2,005 | 41.9% | 0.78 | +22.4% |
| `alpha_8634_ethusdt_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_t` | ETHUSDT | 15m | long_only | -82.3% | -50.4% | 83.3% | -2.03 | -1.51 | -3.63 | -52.6% | 2,157 | 31.2% | 0.80 | -51.3% |
| `alpha_8635_ethusdt_30m_gp_ema20_add_ema20_wick_4_s_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -32.5% |
| `alpha_8636_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | ETHUSDT | 5m | long_short | -42.9% | -31.6% | 43.3% | -3.16 | -2.87 | -3.85 | -18.2% | 330 | 42.7% | 0.53 | -40.5% |
| `alpha_8637_ethusdt_5m_liquidity_sweep_reversal_24_0_38_16_so` | ETHUSDT | 5m | short_only | -90.1% | -79.0% | 91.2% | -4.32 | -4.48 | -3.93 | -46.1% | 2,177 | 46.9% | 0.68 | -40.5% |
| `alpha_8638_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | ETHUSDT | 5m | short_only | -56.9% | -43.4% | 61.4% | -1.77 | -1.99 | -1.17 | -14.1% | 253 | 61.7% | 0.66 | -40.5% |
| `alpha_8639_ethusdt_4h_gp_ema20_sub_gt05_wick_1_ma_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -62.5% |
| `alpha_8640_ethusdt_15m_comp_kalman_eff_prev_day_h_agree_ls_eod21` | ETHUSDT | 15m | long_short | -5.4% | -2.2% | 13.2% | -0.29 | -0.13 | -0.98 | -3.2% | 135 | 43.0% | 0.89 | -51.3% |
| `alpha_8641_ethusdt_15m_hurst_variance_regime_3_48_0_12_1_6_ls` | ETHUSDT | 15m | long_short | -100.0% | -98.9% | 100.0% | -8.85 | -8.38 | -10.59 | -95.9% | 10,291 | 38.0% | 0.62 | -51.3% |
| `alpha_8642_ethusdt_30m_gp_ema20_min2_mul_fundz_9_r_0_45_so_eod21` | ETHUSDT | 30m | short_only | -3.3% | -1.1% | 45.2% | 0.06 | -0.34 | 1.17 | +21.5% | 388 | 47.7% | 1.02 | -32.5% |
| `alpha_8643_ethusdt_5m_kalman_efficiency_trend_18_3_0_25_3_30_ls` | ETHUSDT | 5m | long_short | -91.3% | -80.8% | 93.1% | -2.92 | -2.99 | -2.76 | -47.8% | 2,775 | 26.9% | 0.80 | -40.5% |
| `alpha_8644_ethusdt_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | ETHUSDT | 5m | long_only | -97.7% | -92.3% | 97.7% | -8.30 | -8.39 | -8.19 | -70.6% | 3,678 | 26.8% | 0.59 | -40.5% |
| `alpha_8645_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus` | ETHUSDT | 30m | short_only | -51.2% | -21.2% | 60.6% | -1.02 | -1.43 | 0.05 | -0.8% | 650 | 38.5% | 0.83 | -32.5% |
| `alpha_8646_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | ETHUSDT | 15m | long_short | -66.7% | -36.0% | 68.0% | -2.26 | -2.24 | -2.52 | -23.1% | 521 | 44.5% | 0.63 | -51.3% |
| `alpha_8647_ethusdt_5m_gp_ema20_min2_add_volr_12_4_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -40.5% |
| `alpha_8648_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 15m | long_short | -88.4% | -58.2% | 90.8% | -2.14 | -2.58 | -0.86 | -20.2% | 766 | 58.5% | 0.71 | -51.3% |
| `alpha_8649_ethusdt_15m_asymmetric_semivariance_60_0_42_contraria` | ETHUSDT | 15m | long_short | -85.7% | -54.5% | 87.4% | -1.45 | -1.48 | -1.40 | -37.2% | 749 | 55.9% | 0.76 | -51.3% |
| `alpha_8650_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1` | ETHUSDT | 5m | long_only | -32.4% | -23.3% | 42.3% | -0.74 | -0.93 | -0.26 | -4.6% | 423 | 31.2% | 0.89 | -40.5% |
| `alpha_8651_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | -8.9% | -2.3% | 16.6% | -0.35 | -0.43 | -0.14 | -1.2% | 89 | 51.7% | 0.82 | +22.4% |
| `alpha_8652_ethusdt_30m_gp_ema20_min2_fundz_21_mul_0_45_so_eod21` | ETHUSDT | 30m | short_only | -51.0% | -21.1% | 64.2% | -0.25 | -0.29 | -0.16 | -14.2% | 1,290 | 42.6% | 0.96 | -32.5% |
| `alpha_8653_ethusdt_15m_kalman_efficiency_trend_12_5_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -63.5% | -33.6% | 71.1% | -0.78 | -0.67 | -1.08 | -29.9% | 1,074 | 29.1% | 0.88 | -51.3% |
| `alpha_8654_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_me` | ETHUSDT | 5m | long_only | -83.5% | -70.4% | 83.8% | -4.47 | -4.55 | -4.28 | -40.1% | 1,677 | 54.9% | 0.64 | -40.5% |
| `alpha_8655_ethusdt_1d_gp_ema20_min2_mul_ret_4_wic_0_35_so` | ETHUSDT | 1d | short_only | -24.8% | -4.6% | 32.4% | -0.43 | -0.51 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | +154.0% |
| `alpha_8656_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | ETHUSDT | 5m | short_only | -19.2% | -13.4% | 22.1% | -1.75 | -2.03 | -1.05 | -3.7% | 350 | 44.6% | 0.69 | -40.5% |
| `alpha_8657_ethusdt_5m_hurst_variance_regime_3_36_0_12_1_6_ls` | ETHUSDT | 5m | long_short | -100.0% | -100.0% | 100.0% | -27.54 | -26.60 | -29.97 | -99.8% | 19,321 | 31.8% | 0.43 | -40.5% |
| `alpha_8658_ethusdt_15m_comp_kalman_eff_prev_day_h_agree_so_eod21` | ETHUSDT | 15m | short_only | +0.3% | +0.1% | 6.3% | 0.05 | 0.40 | -1.04 | -2.6% | 75 | 45.3% | 1.03 | -51.3% |
| `alpha_8659_ethusdt_15m_liquidity_sweep_reversal_60_0_28_6_ls` | ETHUSDT | 15m | long_short | -97.2% | -76.6% | 97.2% | -3.97 | -3.86 | -4.38 | -62.9% | 2,103 | 48.6% | 0.64 | -51.3% |
| `alpha_8660_ethusdt_5m_asia_range_breakout_0_7_20_0_0_ls_eod20` | ETHUSDT | 5m | long_short | +86.2% | +52.3% | 31.6% | 1.19 | 1.45 | 0.43 | +4.1% | 506 | 46.6% | 1.20 | -40.5% |
| `alpha_8661_ethusdt_5m_asymmetric_semivariance_24_0_32_momentum_l` | ETHUSDT | 5m | long_only | -91.9% | -81.7% | 93.5% | -3.60 | -3.18 | -4.53 | -62.2% | 2,522 | 29.3% | 0.72 | -40.5% |
| `alpha_8662_ethusdt_15m_gp_ema20_min2_ret_8_sub_ret_0_5_lo_eod0` | ETHUSDT | 15m | long_only | +0.2% | +0.1% | 0.9% | 0.20 | -0.76 | 1.16 | +0.7% | 2 | 50.0% | 1.59 | -51.3% |
| `alpha_8663_ethusdt_1h_hurst_variance_regime_4_48_0_16_1_8_so` | ETHUSDT | 1h | short_only | -88.9% | -42.3% | 90.8% | -1.69 | -2.20 | -0.61 | -25.0% | 1,646 | 39.7% | 0.76 | +22.4% |
| `alpha_8664_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | long_short | -96.8% | -90.3% | 97.0% | -6.77 | -6.80 | -6.70 | -64.9% | 3,376 | 26.9% | 0.66 | -40.5% |
| `alpha_8665_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 5m | long_short | -98.9% | -95.2% | 98.9% | -10.69 | -10.39 | -11.83 | -71.2% | 4,437 | 42.8% | 0.53 | -40.5% |
| `alpha_8666_ethusdt_30m_gp_ema20_add_sub_ret_4_vsur_0_35_so_eod20` | ETHUSDT | 30m | short_only | -9.1% | -3.1% | 13.4% | -0.48 | -0.35 | -1.12 | -3.7% | 33 | 42.4% | 0.63 | -32.5% |
| `alpha_8667_ethusdt_30m_hurst_variance_regime_8_72_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -88.3% | -50.9% | 91.0% | -1.82 | -2.03 | -1.34 | -38.8% | 1,647 | 38.7% | 0.75 | -32.5% |
| `alpha_8668_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_lo_eod2` | ETHUSDT | 15m | long_only | -1.9% | -0.8% | 2.4% | -1.05 | -1.34 | -0.02 | -0.0% | 6 | 16.7% | 0.13 | -51.3% |
| `alpha_8669_ethusdt_15m_gp_ema20_min2_diff4_wick_12_0_35_so` | ETHUSDT | 15m | short_only | -7.2% | -3.0% | 11.9% | -0.38 | 0.28 | -2.56 | -10.1% | 51 | 31.4% | 0.79 | -51.3% |
| `alpha_8670_ethusdt_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | ETHUSDT | 5m | long_short | -100.0% | -99.5% | 100.0% | -11.90 | -11.20 | -13.65 | -92.2% | 7,426 | 27.3% | 0.59 | -40.5% |
| `alpha_8671_ethusdt_5m_liquidity_sweep_reversal_40_0_28_6_so` | ETHUSDT | 5m | short_only | -90.1% | -79.0% | 90.2% | -6.97 | -7.34 | -6.06 | -41.2% | 2,271 | 41.8% | 0.54 | -40.5% |
| `alpha_8672_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | ETHUSDT | 5m | long_only | -33.9% | -24.4% | 34.5% | -2.87 | -3.41 | -1.63 | -7.0% | 170 | 43.5% | 0.44 | -40.5% |
| `alpha_8673_ethusdt_1h_gp_ema20_min2_gt10_ret_32_s_0_3_ls` | ETHUSDT | 1h | long_short | +2.0% | +0.5% | 1.6% | 0.35 | -0.47 | 0.94 | +2.7% | 3 | 33.3% | 3.62 | +22.4% |
| `alpha_8674_ethusdt_30m_gp_ema20_min2_gt05_volr_6_2_0_3_ls_eod22` | ETHUSDT | 30m | long_short | -71.9% | -34.4% | 81.6% | -0.64 | -0.75 | -0.38 | -22.8% | 1,337 | 44.6% | 0.91 | -32.5% |
| `alpha_8675_ethusdt_15m_kalman_efficiency_trend_12_5_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -44.4% | -21.2% | 55.8% | -0.41 | -0.51 | -0.15 | -8.2% | 880 | 30.3% | 0.93 | -51.3% |
| `alpha_8676_ethusdt_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 5m | short_only | -20.6% | -14.4% | 22.1% | -2.32 | -2.67 | -1.41 | -3.7% | 220 | 36.4% | 0.59 | -40.5% |
| `alpha_8677_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus` | ETHUSDT | 30m | short_only | -47.6% | -19.3% | 57.6% | -0.66 | -0.92 | 0.03 | -1.9% | 604 | 38.6% | 0.88 | -32.5% |
| `alpha_8678_ethusdt_4h_gp_sub_ema20_ret_4_max2_gt0_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -62.5% |
| `alpha_8679_nasdaq_15m_intraday_orb_13_30_30_20_0_0_1_5_breakout` | NASDAQ | 15m | long_short | -28.5% | -37.6% | 31.0% | -3.71 | -4.96 | -2.17 | -7.7% | 248 | 32.7% | 0.55 | +15.7% |
| `alpha_8680_nasdaq_5m_daily_anchored_vwap_13_13_20_1_6_0_2_6_18_t` | NASDAQ | 5m | long_short | -64.4% | -76.6% | 65.0% | -11.01 | -13.51 | -7.79 | -24.7% | 932 | 23.9% | 0.39 | +15.5% |
| `alpha_8681_nasdaq_15m_session_gated_reversal_13_20_10_25_0_75_0` | NASDAQ | 15m | long_short | -18.7% | -25.2% | 19.4% | -3.16 | -2.59 | -4.26 | -9.5% | 165 | 40.6% | 0.52 | +15.7% |
| `alpha_8682_nasdaq_30m_prev_day_hl_intraday_13_20_breakout_12_1_l` | NASDAQ | 30m | long_short | -7.3% | -10.1% | 12.8% | -0.74 | -2.05 | 1.35 | +4.6% | 174 | 39.7% | 0.88 | +15.5% |
| `alpha_8683_nasdaq_15m_intraday_squeeze_breakout_13_20_20_1_8_1_5` | NASDAQ | 15m | long_short | -23.0% | -30.7% | 24.9% | -4.18 | -5.66 | -1.89 | -4.3% | 204 | 25.0% | 0.50 | +15.7% |
| `alpha_8684_nasdaq_5m_intraday_cvd_imbalance_13_13_20_16_1_5_12_t` | NASDAQ | 5m | long_short | -76.8% | -87.2% | 76.9% | -14.98 | -16.96 | -11.95 | -34.5% | 1,362 | 23.2% | 0.35 | +15.5% |
| `alpha_8685_nasdaq_30m_overnight_gap_intraday_20_13_20_0_35_3_5_1` | NASDAQ | 30m | long_short | -27.1% | -35.8% | 29.2% | -2.83 | -2.46 | -3.60 | -15.4% | 169 | 45.0% | 0.59 | +15.5% |
| `alpha_8686_nasdaq_30m_gp_ema20_min2_ret_4_tanh_vo_0_35_so_eod20` | NASDAQ | 30m | short_only | -37.5% | -48.3% | 38.0% | -3.34 | -4.68 | -1.58 | -8.8% | 258 | 32.6% | 0.60 | +15.5% |
| `alpha_8687_nasdaq_4h_gp_ema20_min2_mul_wick_1_wi_0_45_so` | NASDAQ | 4h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8688_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | NASDAQ | 15m | long_short | -18.8% | -25.4% | 19.7% | -4.30 | -4.79 | -3.54 | -6.0% | 173 | 38.7% | 0.44 | +15.7% |
| `alpha_8689_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 30m | short_only | -23.4% | -31.3% | 23.7% | -3.32 | -4.05 | -2.18 | -6.3% | 226 | 32.3% | 0.58 | +15.5% |
| `alpha_8690_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_s` | NASDAQ | 5m | short_only | -27.2% | -36.0% | 27.9% | -4.09 | -4.56 | -3.54 | -10.1% | 205 | 20.5% | 0.51 | +15.5% |
| `alpha_8691_nasdaq_1d_gp_ema20_min2_min2_volr_12_0_35_so` | NASDAQ | 1d | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.8% |
| `alpha_8692_nasdaq_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | NASDAQ | 15m | long_short | -80.3% | -89.8% | 80.5% | -12.49 | -13.21 | -11.61 | -42.0% | 1,331 | 22.2% | 0.38 | +15.7% |
| `alpha_8693_nasdaq_15m_kalman_efficiency_trend_28_3_0_25_3_30_ls` | NASDAQ | 15m | long_short | -37.2% | -48.0% | 40.2% | -3.09 | -4.16 | -1.37 | -7.7% | 352 | 27.0% | 0.65 | +15.7% |
| `alpha_8694_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea` | NASDAQ | 5m | short_only | -61.9% | -74.2% | 62.1% | -12.25 | -13.24 | -10.43 | -24.1% | 891 | 24.0% | 0.25 | +15.5% |
| `alpha_8695_nasdaq_1h_hurst_variance_regime_4_96_0_16_1_8_so` | NASDAQ | 1h | short_only | -29.4% | -38.6% | 30.1% | -4.02 | -2.89 | -6.10 | -17.8% | 245 | 31.4% | 0.49 | +15.5% |
| `alpha_8696_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | NASDAQ | 15m | long_only | -13.0% | -17.7% | 20.1% | -1.75 | -1.64 | -2.10 | -7.0% | 67 | 55.2% | 0.60 | +15.7% |
| `alpha_8697_nasdaq_5m_liquidity_sweep_reversal_16_0_38_16_so` | NASDAQ | 5m | short_only | -67.9% | -79.8% | 68.1% | -10.22 | -14.18 | -5.97 | -24.2% | 1,204 | 29.2% | 0.40 | +15.5% |
| `alpha_8698_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 5m | short_only | -15.2% | -20.7% | 15.4% | -8.46 | -10.74 | -4.11 | -2.6% | 209 | 20.6% | 0.23 | +15.5% |
| `alpha_8699_nasdaq_15m_asymmetric_semivariance_36_0_22_contrarian` | NASDAQ | 15m | long_short | -45.3% | -57.1% | 46.1% | -3.79 | -3.47 | -4.51 | -24.4% | 742 | 46.4% | 0.66 | +15.7% |
| `alpha_8700_nasdaq_30m_gp_ema20_min2_add_volr_8_32_0_45_so_eod21` | NASDAQ | 30m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8701_nasdaq_1h_gp_ema20_min2_sub_ret_8_vol_0_3_ls` | NASDAQ | 1h | long_short | -16.0% | -21.7% | 21.4% | -0.97 | -2.23 | 0.64 | +3.3% | 88 | 35.2% | 0.75 | +15.5% |
| `alpha_8702_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | NASDAQ | 5m | long_short | -76.0% | -86.5% | 76.1% | -17.24 | -19.19 | -14.59 | -36.0% | 1,251 | 19.6% | 0.28 | +15.5% |
| `alpha_8703_nasdaq_30m_kalman_efficiency_trend_40_8_0_25_3_30_lo` | NASDAQ | 30m | long_only | -7.1% | -9.8% | 19.5% | -0.66 | 0.37 | -2.50 | -8.9% | 86 | 31.4% | 0.84 | +15.5% |
| `alpha_8704_nasdaq_15m_comp_kalman_eff_prev_day_h_agree_lo_eod21` | NASDAQ | 15m | long_only | -2.2% | -3.1% | 3.5% | -1.59 | -1.73 | -1.73 | -0.2% | 24 | 29.2% | 0.44 | +15.7% |
| `alpha_8705_nasdaq_5m_comp_heiken_ma_vwap_volum_dip_in_lo` | NASDAQ | 5m | long_only | -7.1% | -9.9% | 7.4% | -6.66 | -6.16 | -7.78 | -3.0% | 81 | 12.3% | 0.15 | +15.5% |
| `alpha_8706_nasdaq_5m_asia_range_breakout_0_7_20_0_0_so_eod20` | NASDAQ | 5m | short_only | -21.0% | -28.1% | 22.6% | -2.24 | -3.37 | -0.95 | -4.3% | 149 | 33.6% | 0.64 | +15.5% |
| `alpha_8707_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 1h | short_only | -12.3% | -16.8% | 14.2% | -2.88 | -2.75 | -3.17 | -4.6% | 80 | 33.8% | 0.45 | +15.5% |
| `alpha_8708_nasdaq_15m_gp_ema20_min2_sub_fundz_9_v_0_5_lo_eod0` | NASDAQ | 15m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8709_nasdaq_15m_liquidity_sweep_reversal_40_0_38_6_lo` | NASDAQ | 15m | long_only | -27.7% | -36.6% | 27.7% | -4.80 | -4.08 | -6.25 | -15.4% | 309 | 35.0% | 0.44 | +15.7% |
| `alpha_8710_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_ls_eod21` | NASDAQ | 5m | long_short | -13.6% | -18.6% | 13.9% | -4.75 | -5.91 | -3.03 | -3.4% | 111 | 18.9% | 0.28 | +15.5% |
| `alpha_8711_nasdaq_30m_hurst_variance_regime_4_72_0_2_2_0_ls` | NASDAQ | 30m | long_short | -56.8% | -69.2% | 57.8% | -7.69 | -8.15 | -7.30 | -25.9% | 826 | 28.9% | 0.43 | +15.5% |
| `alpha_8712_nasdaq_30m_gp_ema20_ema8_min2_fundz_42_0_35_so_eod20` | NASDAQ | 30m | short_only | -25.2% | -33.6% | 31.6% | -2.32 | -4.74 | 1.75 | +7.4% | 200 | 35.5% | 0.66 | +15.5% |
| `alpha_8713_nasdaq_5m_kalman_efficiency_trend_28_3_0_55_3_30_so` | NASDAQ | 5m | short_only | -37.9% | -48.8% | 37.9% | -4.97 | -8.19 | -1.25 | -5.1% | 344 | 20.4% | 0.46 | +15.5% |
| `alpha_8714_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | NASDAQ | 15m | long_short | -33.7% | -43.8% | 35.6% | -3.56 | -3.71 | -3.52 | -14.6% | 155 | 49.0% | 0.51 | +15.7% |
| `alpha_8715_nasdaq_30m_gp_ema20_min2_gt05_wick_12_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8716_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l` | NASDAQ | 5m | long_only | -11.8% | -16.1% | 12.9% | -3.91 | -3.23 | -5.20 | -6.2% | 87 | 29.9% | 0.32 | +15.5% |
| `alpha_8717_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_thrust` | NASDAQ | 15m | long_short | -74.2% | -85.1% | 75.1% | -10.41 | -12.68 | -7.00 | -28.6% | 1,145 | 25.5% | 0.44 | +15.7% |
| `alpha_8718_nasdaq_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre` | NASDAQ | 5m | short_only | -86.5% | -94.0% | 86.5% | -23.88 | -26.24 | -20.57 | -46.5% | 1,842 | 17.4% | 0.27 | +15.5% |
| `alpha_8719_nasdaq_4h_gp_ema20_min2_sub_volr_12_4_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8720_nasdaq_15m_comp_kalman_eff_prev_day_h_agree_ls_eod21` | NASDAQ | 15m | long_short | -4.5% | -6.3% | 5.8% | -1.83 | -1.67 | -2.34 | -1.5% | 60 | 28.3% | 0.56 | +15.7% |
| `alpha_8721_nasdaq_15m_hurst_variance_regime_3_72_0_2_2_0_ls` | NASDAQ | 15m | long_short | -82.0% | -91.0% | 82.0% | -13.64 | -15.77 | -10.73 | -39.8% | 1,642 | 19.2% | 0.28 | +15.7% |
| `alpha_8722_nasdaq_30m_gp_ema20_zs24_fundz_42_0_5_lo_eod0` | NASDAQ | 30m | long_only | -7.8% | -10.7% | 14.4% | -0.66 | -0.53 | -0.90 | -4.0% | 298 | 45.6% | 0.90 | +15.5% |
| `alpha_8723_nasdaq_5m_comp_hurst_vari_donchian_b_filter_so` | NASDAQ | 5m | short_only | -58.5% | -70.9% | 58.5% | -13.38 | -14.67 | -12.03 | -26.0% | 883 | 19.1% | 0.30 | +15.5% |
| `alpha_8724_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa` | NASDAQ | 5m | short_only | -24.3% | -32.4% | 25.6% | -3.36 | -3.69 | -2.81 | -7.9% | 91 | 50.5% | 0.42 | +15.5% |
| `alpha_8725_nasdaq_15m_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 15m | short_only | -49.0% | -61.2% | 49.1% | -5.20 | -6.83 | -2.87 | -13.5% | 473 | 32.6% | 0.50 | +15.7% |
| `alpha_8726_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | NASDAQ | 15m | long_only | -12.1% | -16.6% | 13.1% | -3.15 | -2.70 | -4.03 | -6.3% | 84 | 42.9% | 0.43 | +15.7% |
| `alpha_8727_nasdaq_1d_gp_ema20_min2_ret_16_sub_re_0_3_ls` | NASDAQ | 1d | long_short | -11.4% | -15.6% | 21.1% | -0.79 | -2.59 | 0.93 | +5.0% | 6 | 16.7% | 0.45 | +15.8% |
| `alpha_8728_nasdaq_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | NASDAQ | 15m | long_only | -55.2% | -67.6% | 55.8% | -10.24 | -9.72 | -11.51 | -26.6% | 677 | 24.4% | 0.36 | +15.7% |
| `alpha_8729_nasdaq_5m_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 5m | short_only | -74.0% | -84.9% | 74.3% | -16.81 | -21.04 | -11.49 | -30.1% | 1,495 | 20.3% | 0.25 | +15.5% |
| `alpha_8730_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_l` | NASDAQ | 5m | long_short | -18.4% | -24.9% | 23.2% | -2.14 | -4.23 | 0.50 | +1.5% | 257 | 26.1% | 0.74 | +15.5% |
| `alpha_8731_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 30m | long_only | -24.9% | -33.1% | 27.2% | -4.55 | -4.82 | -4.04 | -7.9% | 226 | 30.1% | 0.49 | +15.5% |
| `alpha_8732_nasdaq_30m_gp_min2_diff4_sub_ret_32_ef_0_35_so_eod20` | NASDAQ | 30m | short_only | -33.8% | -43.9% | 33.8% | -8.56 | -9.24 | -7.39 | -11.5% | 312 | 24.0% | 0.26 | +15.5% |
| `alpha_8733_nasdaq_1h_hurst_variance_regime_4_96_0_2_2_0_so` | NASDAQ | 1h | short_only | -29.5% | -38.8% | 29.8% | -4.68 | -3.95 | -6.14 | -16.4% | 185 | 25.4% | 0.34 | +15.5% |
| `alpha_8734_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea` | NASDAQ | 5m | long_short | -83.4% | -92.0% | 83.6% | -18.03 | -18.35 | -18.21 | -47.2% | 1,647 | 28.9% | 0.29 | +15.5% |
| `alpha_8735_nasdaq_30m_kalman_efficiency_trend_40_8_0_4_3_30_lo` | NASDAQ | 30m | long_only | -8.3% | -11.4% | 18.5% | -0.83 | -0.44 | -1.57 | -5.4% | 79 | 30.4% | 0.79 | +15.5% |
| `alpha_8736_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | NASDAQ | 5m | short_only | -49.9% | -62.2% | 50.1% | -11.17 | -12.81 | -8.97 | -18.8% | 626 | 19.3% | 0.31 | +15.5% |
| `alpha_8737_nasdaq_5m_gp_ema20_min2_ret_32_sub_ef_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8738_nasdaq_15m_comp_kalman_eff_prev_day_h_agree_so_eod21` | NASDAQ | 15m | short_only | -2.3% | -3.3% | 3.9% | -1.12 | -0.76 | -1.99 | -1.2% | 36 | 27.8% | 0.63 | +15.7% |
| `alpha_8739_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_absorpt` | NASDAQ | 1h | short_only | -6.6% | -9.2% | 11.7% | -1.24 | -1.92 | -0.06 | -0.2% | 73 | 46.6% | 0.71 | +15.5% |
| `alpha_8740_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 5m | long_short | -26.8% | -35.5% | 27.0% | -11.64 | -14.09 | -7.47 | -6.7% | 391 | 24.3% | 0.22 | +15.5% |
| `alpha_8741_nasdaq_15m_liquidity_sweep_reversal_40_0_38_10_lo` | NASDAQ | 15m | long_only | -23.2% | -31.0% | 25.1% | -3.29 | -2.51 | -4.72 | -13.3% | 265 | 37.4% | 0.57 | +15.7% |
| `alpha_8742_nasdaq_15m_gp_ema20_min2_gt05_volr_6_2_0_35_so_eod20` | NASDAQ | 15m | short_only | -13.1% | -17.9% | 13.6% | -3.94 | -4.24 | -3.57 | -4.5% | 71 | 22.5% | 0.25 | +15.7% |
| `alpha_8743_nasdaq_30m_hurst_variance_regime_4_96_0_12_1_6_ls` | NASDAQ | 30m | long_short | -68.6% | -80.3% | 69.1% | -8.76 | -7.77 | -10.99 | -38.0% | 1,127 | 30.4% | 0.44 | +15.5% |
| `alpha_8744_nasdaq_5m_asia_range_breakout_0_7_20_0_0_lo_eod20` | NASDAQ | 5m | long_only | -2.9% | -4.1% | 16.6% | -0.23 | -0.80 | 0.79 | +2.5% | 175 | 38.9% | 0.96 | +15.5% |
| `alpha_8745_nasdaq_5m_kalman_efficiency_trend_18_3_0_55_3_30_ls` | NASDAQ | 5m | long_short | -73.1% | -84.2% | 73.4% | -10.13 | -12.36 | -6.62 | -26.7% | 1,055 | 19.1% | 0.42 | +15.5% |
| `alpha_8746_nasdaq_30m_gp_ema20_mul_fundz_21_ret_3_0_5_lo_eod0` | NASDAQ | 30m | long_only | +4.1% | +5.8% | 4.3% | 0.76 | 0.27 | 1.47 | +3.3% | 72 | 45.8% | 1.27 | +15.5% |
| `alpha_8747_nasdaq_15m_gp_ema20_min2_max2_fundz_9_0_3_ls` | NASDAQ | 15m | long_short | -23.7% | -31.6% | 26.9% | -2.20 | -3.80 | 0.30 | +0.9% | 244 | 31.1% | 0.68 | +15.7% |
| `alpha_8748_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l` | NASDAQ | 5m | long_short | -16.4% | -22.2% | 16.7% | -5.58 | -7.05 | -4.08 | -5.3% | 178 | 26.4% | 0.33 | +15.5% |
| `alpha_8749_nasdaq_15m_asymmetric_semivariance_24_0_32_contrarian` | NASDAQ | 15m | short_only | -40.9% | -52.3% | 41.5% | -4.52 | -5.83 | -2.39 | -9.8% | 443 | 34.1% | 0.54 | +15.7% |
| `alpha_8750_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_ls_eod21` | NASDAQ | 15m | long_short | -0.9% | -1.3% | 1.3% | -1.27 | -1.52 | 0.00 | +0.0% | 5 | 40.0% | 0.17 | +15.7% |
| `alpha_8751_nasdaq_5m_comp_hurst_vari_donchian_b_filter_lo` | NASDAQ | 5m | long_only | -64.9% | -77.0% | 65.1% | -17.50 | -19.58 | -13.77 | -24.3% | 1,093 | 17.3% | 0.24 | +15.5% |
| `alpha_8752_nasdaq_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre` | NASDAQ | 5m | long_only | -85.6% | -93.5% | 85.7% | -21.13 | -23.70 | -18.25 | -47.3% | 1,868 | 17.9% | 0.26 | +15.5% |
| `alpha_8753_nasdaq_1h_gp_ema20_min2_min2_ret_32_v_0_3_ls` | NASDAQ | 1h | long_short | -14.4% | -19.6% | 23.2% | -0.77 | -2.24 | 1.41 | +8.7% | 33 | 42.4% | 0.66 | +15.5% |
| `alpha_8754_nasdaq_30m_gp_mul_eff_32_ema20_wick_12_0_3_ls_eod22` | NASDAQ | 30m | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8755_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 15m | long_short | -54.3% | -66.7% | 55.1% | -8.51 | -11.32 | -5.04 | -16.9% | 710 | 25.6% | 0.42 | +15.7% |
| `alpha_8756_nasdaq_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | NASDAQ | 5m | short_only | -6.6% | -9.1% | 6.8% | -4.30 | -4.75 | -3.24 | -1.5% | 55 | 23.6% | 0.25 | +15.5% |
| `alpha_8757_nasdaq_4h_gp_ema20_min2_ret_8_sub_vol_0_45_so` | NASDAQ | 4h | short_only | -4.9% | -6.8% | 11.0% | -0.38 | -0.86 | 0.52 | +1.6% | 28 | 46.4% | 0.80 | +15.7% |
| `alpha_8758_nasdaq_1h_hurst_variance_regime_6_36_0_12_1_6_so` | NASDAQ | 1h | short_only | -29.3% | -38.5% | 30.0% | -3.81 | -3.83 | -3.88 | -12.0% | 321 | 35.2% | 0.56 | +15.5% |

## 2. Cumulative Top-9 Ranking Board (OOS Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | OOS Sharpe | OOS Ret | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_4824_nasdaq_15m_gp_ema20_min2_min2_fundz_9_0_3_ls` | NASDAQ | 15m | 4.26 | +9.6% | 26.1% | 218 | 0.00 | `2026-12-15` |
| **#2** | `alpha_5187_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 30m | 4.02 | +9.1% | 20.8% | 195 | 0.00 | `2026-12-16` |
| **#3** | `alpha_5595_nasdaq_30m_liquidity_sweep_reversal_60_0_28_10_so` | NASDAQ | 30m | 4.01 | +9.2% | 21.2% | 163 | 0.00 | `2026-12-17` |
| **#4** | `alpha_3083_nasdaq_4h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 4h | 3.92 | +11.8% | 13.5% | 40 | 0.00 | `2026-12-12` |
| **#5** | `alpha_8463_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 30m | 3.89 | +9.4% | 9.0% | 73 | 0.00 | `2026-12-22` |
| **#6** | `alpha_4317_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | 3.55 | +7.7% | 12.9% | 94 | 0.00 | `2026-12-14` |
| **#7** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |
| **#8** | `alpha_4520_nasdaq_1h_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 1h | 3.46 | +12.0% | 18.4% | 107 | 0.00 | `2026-12-14` |
| **#9** | `alpha_3694_nasdaq_1h_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 1h | 3.41 | +18.8% | 14.7% | 103 | 0.00 | `2026-12-13` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_8529_nasdaq_1d_gp_ema20_min2_sub_volr_8_32_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8325_nasdaq_1d_gp_sub_ema20_ret_8_max2_gt0_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8249_ethusdt_1d_gp_ema20_min2_ema8_ret_8_su_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_8511_nasdaq_1d_gp_ema20_min2_fundz_9_zs24_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8279_nasdaq_1d_gp_ema20_min2_sub_ret_8_wic_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8461_nasdaq_4h_gp_ema20_add_gt05_volr_8_32_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_8260_nasdaq_1d_gp_ema20_min2_max2_wick_1_w_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8457_ethusdt_5m_gp_ema20_min2_ema8_ret_32_s_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_8607_ethusdt_4h_gp_ema20_min2_ema8_ret_32_r_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_8613_ethusdt_1h_gp_ema20_min2_ret_4_sub_wic_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8335_nasdaq_4h_gp_ema20_min2_mul_volr_6_24_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_8662_ethusdt_15m_gp_ema20_min2_ret_8_sub_ret_0_5_lo_eod0`: เหตุผล `TRADES_LT_30`
- `alpha_8440_ethusdt_1h_gp_ema20_min2_ltm05_volr_12_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8483_nasdaq_1d_gp_ema20_min2_ret_16_sub_re_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8505_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_8608_ethusdt_30m_gp_ema20_min2_sub_ret_4_wic_0_5_lo_eod0`: เหตุผล `TRADES_LT_30`
- `alpha_8557_xauusd_30m_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8617_ethusdt_1d_gp_ema20_min2_min2_eff_16_w_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8210_ethusdt_1h_gp_ema20_min2_fundz_9_sub_v_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8414_ethusdt_1h_gp_ema20_min2_sub_volr_6_24_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8673_ethusdt_1h_gp_ema20_min2_gt10_ret_32_s_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8378_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_8727_nasdaq_1d_gp_ema20_min2_ret_16_sub_re_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8487_nasdaq_1h_vwap_volume_dislocation_20_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_8386_ethusdt_1d_gp_ema20_min2_max2_ret_16_r_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_8599_ethusdt_15m_intraday_orb_13_30_30_21_0_1_2_0_breakout`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8436_ethusdt_15m_kalman_efficiency_trend_40_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8398_ethusdt_4h_gp_ema20_min2_ret_16_tanh_v_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_8150_xauusd_1d_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `TRADES_LT_30`
- `alpha_8431_ethusdt_4h_gp_ema20_min2_max2_ret_4_wi_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_8587_xauusd_1d_gp_ema20_min2_ema20_ret_32_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8555_xauusd_1d_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8336_xauusd_1d_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8595_xauusd_1d_kalman_efficiency_trend_40_5_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8434_ethusdt_1d_gp_ema20_sub_wick_4_zs24_fu_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8363_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_8757_nasdaq_4h_gp_ema20_min2_ret_8_sub_vol_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_8187_ethusdt_15m_kalman_efficiency_trend_40_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8167_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_8203_ethusdt_15m_kalman_efficiency_trend_12_3_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8383_ethusdt_15m_kalman_efficiency_trend_40_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8454_ethusdt_15m_kalman_efficiency_trend_40_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8397_ethusdt_15m_kalman_efficiency_trend_40_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8355_xauusd_1d_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8137_xauusd_1d_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8147_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_8173_xauusd_1d_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_8405_ethusdt_1h_hurst_variance_regime_3_96_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8166_xauusd_1d_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8372_xauusd_1d_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8401_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8231_ethusdt_1d_gp_ema20_min2_neg_ret_32_su_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8551_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_8228_ethusdt_15m_kalman_efficiency_trend_40_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8163_xauusd_15m_gp_ema20_min2_ltm05_wick_12_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_8151_xauusd_4h_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_8367_xauusd_1d_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_8645_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8677_ethusdt_30m_vwap_volume_dislocation_32_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8149_xauusd_5m_gp_ema20_min2_gt05_eff_32_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8154_xauusd_30m_gp_ema20_min2_min2_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8168_xauusd_5m_gp_ema20_min2_ema8_wick_4_l_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8176_ethusdt_4h_gp_ema20_min2_add_ret_32_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8188_ethusdt_30m_gp_ema20_min2_sub_wick_4_ef_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8192_ethusdt_5m_gp_ema20_min2_max2_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8195_ethusdt_4h_gp_ema20_min2_fundz_21_mul_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8199_ethusdt_1d_gp_ema20_min2_gt05_wick_12_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8217_ethusdt_1d_gp_ema20_min2_add_wick_12_w_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8227_ethusdt_4h_gp_ema20_add_mul_ret_16_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8244_ethusdt_4h_gp_ema20_min2_sub_ret_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8272_nasdaq_30m_gp_ema20_min2_gt05_wick_4_m_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8276_nasdaq_4h_gp_ema20_min2_gt05_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8290_nasdaq_4h_gp_ema20_min2_sub_fundz_21_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8293_nasdaq_1d_gp_ema20_min2_gt10_ret_32_s_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8304_nasdaq_4h_gp_ema20_min2_sub_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8307_nasdaq_30m_gp_ema20_min2_neg_wick_1_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8321_nasdaq_4h_gp_ema20_min2_sub_ret_32_ef_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8337_xauusd_4h_gp_ema20_min2_ret_32_sub_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8350_xauusd_5m_gp_ema20_min2_sub_eff_8_vol_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8354_xauusd_1d_gp_ema20_min2_max2_ret_8_vo_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8365_xauusd_5m_gp_ema20_min2_add_vsurge_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8381_ethusdt_4h_gp_ema20_min2_max2_ret_8_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8393_ethusdt_30m_gp_ema20_min2_gt10_ret_16_m_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8396_ethusdt_5m_gp_ema20_min2_tanh_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8416_ethusdt_4h_gp_ema20_min2_mul_ret_8_wic_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8425_ethusdt_30m_gp_ema20_min2_ret_32_sub_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8448_ethusdt_4h_gp_min2_diff4_sub_ret_32_ef_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8475_nasdaq_5m_gp_ema20_min2_sub_wick_4_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8510_nasdaq_4h_gp_ema20_min2_max2_ret_8_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8514_nasdaq_30m_gp_ema20_min2_ltm05_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8533_nasdaq_4h_gp_ema20_min2_sub_ret_8_vsu_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8550_xauusd_30m_gp_ema20_min2_sub_ret_8_wic_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8553_xauusd_4h_gp_ema20_min2_add_volr_8_32_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8570_xauusd_15m_gp_ema20_min2_ema8_ret_8_su_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8577_xauusd_5m_gp_ema20_min2_ret_32_tanh_w_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8586_xauusd_30m_gp_ema20_mul_gt05_wick_1_su_0_35_so_eod20`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8628_ethusdt_15m_gp_ema20_min2_min2_ret_8_wi_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8635_ethusdt_30m_gp_ema20_add_ema20_wick_4_s_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8639_ethusdt_4h_gp_ema20_sub_gt05_wick_1_ma_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8647_ethusdt_5m_gp_ema20_min2_add_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8678_ethusdt_4h_gp_sub_ema20_ret_4_max2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8687_nasdaq_4h_gp_ema20_min2_mul_wick_1_wi_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8691_nasdaq_1d_gp_ema20_min2_min2_volr_12_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8700_nasdaq_30m_gp_ema20_min2_add_volr_8_32_0_45_so_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8708_nasdaq_15m_gp_ema20_min2_sub_fundz_9_v_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8715_nasdaq_30m_gp_ema20_min2_gt05_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8719_nasdaq_4h_gp_ema20_min2_sub_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8737_nasdaq_5m_gp_ema20_min2_ret_32_sub_ef_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8754_nasdaq_30m_gp_mul_eff_32_ema20_wick_12_0_3_ls_eod22`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8513_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8532_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8351_xauusd_1d_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8562_xauusd_30m_gp_ema20_min2_sub_ret_8_wic_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8281_nasdaq_5m_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8237_ethusdt_5m_gp_ema20_min2_mul_fundz_9_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8750_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_ls_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8317_nasdaq_1h_gp_ema20_min2_max2_ret_32_w_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8257_nasdaq_1h_gp_ema20_min2_gt05_ret_32_s_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8256_nasdaq_4h_gp_ema20_min2_gt05_volr_6_2_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8655_ethusdt_1d_gp_ema20_min2_mul_ret_4_wic_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8404_ethusdt_1d_gp_ema20_min2_ema8_volr_6_2_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8421_ethusdt_1d_gp_ema20_min2_mul_volr_6_24_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8451_ethusdt_1d_gp_ema20_min2_sub_volr_8_32_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8156_xauusd_1h_asymmetric_semivariance_24_0_32_momentum_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8575_xauusd_1d_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8213_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8668_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_lo_eod2`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8206_ethusdt_15m_gp_ema20_min2_sub_vsurge_12_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8413_ethusdt_30m_vwap_volume_dislocation_20_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8592_xauusd_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8616_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8611_ethusdt_15m_kalman_efficiency_trend_40_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8161_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8596_xauusd_30m_gp_ema20_ret_8_0_45_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8138_xauusd_4h_gp_ema20_min2_max2_ret_16_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8739_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8164_xauusd_4h_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8338_xauusd_4h_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8251_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8182_ethusdt_1d_gp_ema20_min2_fundz_9_gt05_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8384_ethusdt_1h_gp_ema20_min2_mul_ret_32_vs_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8651_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8632_ethusdt_30m_gp_ema20_min2_mul_volr_6_24_0_35_so_eod20`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8675_ethusdt_15m_kalman_efficiency_trend_12_5_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8652_ethusdt_30m_gp_ema20_min2_fundz_21_mul_0_45_so_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8420_ethusdt_15m_kalman_efficiency_trend_40_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8180_ethusdt_5m_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8212_ethusdt_4h_gp_ema20_min2_max2_fundz_42_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8140_xauusd_1h_asymmetric_semivariance_24_0_32_momentum_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8158_xauusd_1h_comp_heiken_ma_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8480_nasdaq_4h_gp_ema20_min2_ema20_ret_4_g_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8552_xauusd_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8349_xauusd_30m_liquidity_sweep_reversal_16_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8650_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8624_ethusdt_15m_comp_kalman_eff_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8428_ethusdt_5m_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8382_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8181_ethusdt_30m_vwap_volume_dislocation_72_2_0_1_45_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8332_nasdaq_30m_kalman_efficiency_trend_40_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8410_ethusdt_15m_gp_ema20_min2_ret_16_tanh_e_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8609_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8375_xauusd_4h_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8169_xauusd_1h_asymmetric_semivariance_24_0_22_momentum_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8342_xauusd_4h_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8364_xauusd_4h_liquidity_sweep_reversal_60_0_38_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8205_ethusdt_5m_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8674_ethusdt_30m_gp_ema20_min2_gt05_volr_6_2_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8170_xauusd_1h_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8606_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8629_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8371_xauusd_30m_comp_asymmetric_impulse_ef_agree_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8252_ethusdt_15m_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8437_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8392_ethusdt_1h_hurst_variance_regime_3_96_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8585_xauusd_30m_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8582_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8259_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8412_ethusdt_15m_asymmetric_semivariance_60_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8567_xauusd_30m_kalman_efficiency_trend_12_5_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8573_xauusd_30m_liquidity_sweep_reversal_16_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8626_ethusdt_5m_asia_range_breakout_0_7_20_0_0_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8189_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8619_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8222_ethusdt_5m_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8400_ethusdt_15m_asymmetric_semivariance_36_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8424_ethusdt_1h_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8453_ethusdt_1h_vwap_volume_dislocation_32_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8442_ethusdt_5m_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8663_ethusdt_1h_hurst_variance_regime_4_48_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8460_ethusdt_5m_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8157_xauusd_1d_gp_ema20_min2_gt05_wick_12_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8385_ethusdt_5m_kalman_efficiency_trend_40_5_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8219_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8234_ethusdt_15m_asymmetric_semivariance_36_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8243_ethusdt_15m_asymmetric_semivariance_36_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8610_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8541_xauusd_15m_intraday_orb_7_0_60_20_0_0_1_2_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8233_ethusdt_30m_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8200_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8633_ethusdt_1h_hurst_variance_regime_4_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8543_xauusd_15m_session_gated_reversal_7_20_10_25_0_75_0_5`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8415_ethusdt_5m_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8360_xauusd_15m_gp_ema20_min2_ret_16_sub_re_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8152_xauusd_4h_hurst_variance_regime_8_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8239_ethusdt_5m_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8561_xauusd_1h_gp_ema20_min2_add_ret_8_vol_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8379_xauusd_4h_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8359_xauusd_30m_kalman_efficiency_trend_12_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8258_nasdaq_15m_asymmetric_semivariance_60_0_32_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8536_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8597_xauusd_1h_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8346_xauusd_15m_gp_ema20_min2_add_volr_6_24_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8353_xauusd_4h_hurst_variance_regime_8_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8247_ethusdt_30m_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8226_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8648_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8444_ethusdt_30m_gp_ema20_min2_ret_8_sub_fun_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8370_xauusd_4h_hurst_variance_regime_8_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8177_ethusdt_30m_kalman_efficiency_trend_40_5_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8215_ethusdt_30m_kalman_efficiency_trend_40_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8722_nasdaq_30m_gp_ema20_zs24_fundz_42_0_5_lo_eod0`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8266_nasdaq_15m_kalman_efficiency_trend_18_8_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8572_xauusd_5m_comp_kalman_eff_prev_day_h_agree_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8255_ethusdt_30m_gp_ema20_min2_add_volr_6_24_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8171_xauusd_4h_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8193_ethusdt_15m_asymmetric_semivariance_24_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8706_nasdaq_5m_asia_range_breakout_0_7_20_0_0_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8603_ethusdt_15m_intraday_squeeze_breakout_6_22_20_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8640_ethusdt_15m_comp_kalman_eff_prev_day_h_agree_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8172_xauusd_4h_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8144_xauusd_1h_liquidity_sweep_reversal_60_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8179_ethusdt_1h_gp_ema20_min2_sub_wick_4_vo_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8387_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8183_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8658_ethusdt_15m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8656_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8466_nasdaq_15m_asymmetric_semivariance_60_0_22_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8653_ethusdt_15m_kalman_efficiency_trend_12_5_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8347_xauusd_1h_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8303_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8530_nasdaq_5m_kalman_efficiency_trend_28_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8559_xauusd_1h_comp_hurst_vari_impulse_ef_agree_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8198_ethusdt_30m_kalman_efficiency_trend_40_5_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8422_ethusdt_1h_hurst_variance_regime_4_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8666_ethusdt_30m_gp_ema20_add_sub_ret_4_vsur_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8246_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8631_ethusdt_15m_asymmetric_semivariance_60_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8447_ethusdt_15m_asymmetric_semivariance_60_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8441_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8638_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8241_ethusdt_1h_gp_ema20_min2_sub_volr_6_24_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8479_nasdaq_15m_asymmetric_semivariance_60_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8368_xauusd_1h_gp_ema20_min2_gt05_volr_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8324_nasdaq_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8713_nasdaq_5m_kalman_efficiency_trend_28_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8540_nasdaq_15m_kalman_efficiency_trend_18_8_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8521_nasdaq_30m_kalman_efficiency_trend_40_5_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8667_ethusdt_30m_hurst_variance_regime_8_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8465_nasdaq_1d_gp_ema20_add_max2_ret_8_vol_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8693_nasdaq_15m_kalman_efficiency_trend_28_3_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8449_ethusdt_1h_hurst_variance_regime_4_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8649_ethusdt_15m_asymmetric_semivariance_60_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8443_ethusdt_15m_liquidity_sweep_reversal_60_0_38_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8676_ethusdt_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8311_nasdaq_1d_gp_ema20_min2_mul_eff_16_fu_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8623_ethusdt_30m_hurst_variance_regime_8_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8374_xauusd_1h_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8235_ethusdt_30m_vwap_volume_dislocation_72_2_0_1_45_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8458_ethusdt_30m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8433_ethusdt_1h_hurst_variance_regime_4_36_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8535_nasdaq_30m_kalman_efficiency_trend_40_5_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8221_ethusdt_15m_asymmetric_semivariance_24_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8287_nasdaq_15m_asymmetric_semivariance_60_0_42_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8571_xauusd_15m_gp_ema20_min2_mul_ret_8_vol_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8735_nasdaq_30m_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8583_xauusd_30m_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8686_nasdaq_30m_gp_ema20_min2_ret_4_tanh_vo_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8672_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8340_xauusd_30m_kalman_efficiency_trend_12_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8491_nasdaq_15m_asymmetric_semivariance_60_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8544_xauusd_30m_prev_day_hl_intraday_7_21_sweep_fade_12_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8459_ethusdt_15m_liquidity_sweep_reversal_40_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8204_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8282_nasdaq_30m_kalman_efficiency_trend_28_8_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8602_ethusdt_30m_prev_day_hl_intraday_7_21_sweep_fade_12_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8223_ethusdt_15m_liquidity_sweep_reversal_60_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8704_nasdaq_15m_comp_kalman_eff_prev_day_h_agree_lo_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8254_ethusdt_15m_liquidity_sweep_reversal_40_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8627_ethusdt_15m_liquidity_sweep_reversal_60_0_38_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8352_xauusd_30m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8185_ethusdt_1h_hurst_variance_regime_3_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8584_xauusd_15m_comp_kalman_eff_session_ga_dip_in_ls_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8361_xauusd_30m_liquidity_sweep_reversal_16_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8262_nasdaq_30m_kalman_efficiency_trend_28_5_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8545_xauusd_15m_intraday_squeeze_breakout_7_21_20_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8273_nasdaq_15m_asymmetric_semivariance_60_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8497_nasdaq_1d_gp_ema20_max2_max2_volr_12_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8576_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8500_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8591_xauusd_30m_hurst_variance_regime_3_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8376_xauusd_30m_hurst_variance_regime_3_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8683_nasdaq_15m_intraday_squeeze_breakout_13_20_20_1_8_1_5`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8439_ethusdt_30m_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8426_ethusdt_15m_asymmetric_semivariance_36_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8369_xauusd_30m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8362_xauusd_1d_hurst_variance_regime_3_72_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8310_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8296_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8509_nasdaq_5m_kalman_efficiency_trend_28_3_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8492_nasdaq_1h_gp_ema20_min2_max2_volr_6_2_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8515_nasdaq_15m_kalman_efficiency_trend_18_8_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8738_nasdaq_15m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8357_xauusd_1h_comp_hurst_vari_vwap_volum_filter_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8209_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8343_xauusd_1d_hurst_variance_regime_3_48_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8214_ethusdt_1h_hurst_variance_regime_8_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8409_ethusdt_15m_liquidity_sweep_reversal_40_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8696_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8452_ethusdt_30m_hurst_variance_regime_8_72_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8326_nasdaq_15m_asymmetric_semivariance_36_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8232_ethusdt_1h_hurst_variance_regime_8_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8438_ethusdt_15m_asymmetric_semivariance_36_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8236_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8408_ethusdt_30m_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8581_xauusd_4h_hurst_variance_regime_4_72_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8679_nasdaq_15m_intraday_orb_13_30_30_20_0_0_1_5_breakout`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8689_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8202_ethusdt_1h_hurst_variance_regime_8_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8299_nasdaq_15m_asymmetric_semivariance_60_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8389_ethusdt_15m_asymmetric_semivariance_36_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8245_ethusdt_1h_hurst_variance_regime_8_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8284_nasdaq_15m_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8502_nasdaq_30m_kalman_efficiency_trend_40_5_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8160_xauusd_1h_hurst_variance_regime_3_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8486_nasdaq_30m_kalman_efficiency_trend_40_3_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8165_xauusd_30m_comp_asymmetric_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8720_nasdaq_15m_comp_kalman_eff_prev_day_h_agree_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8427_ethusdt_15m_liquidity_sweep_reversal_60_0_38_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8289_nasdaq_15m_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8143_xauusd_1d_hurst_variance_regime_3_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8620_ethusdt_30m_gp_ema20_min2_max2_ret_8_vs_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8749_nasdaq_15m_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8238_ethusdt_15m_liquidity_sweep_reversal_40_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8153_xauusd_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8240_ethusdt_30m_hurst_variance_regime_8_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8207_ethusdt_30m_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8162_xauusd_1d_hurst_variance_regime_3_48_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8565_xauusd_1d_hurst_variance_regime_3_72_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8703_nasdaq_30m_kalman_efficiency_trend_40_8_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8646_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8601_ethusdt_15m_session_gated_reversal_12_20_10_24_0_76_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8316_nasdaq_30m_kalman_efficiency_trend_28_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8669_ethusdt_15m_gp_ema20_min2_diff4_wick_12_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8356_xauusd_30m_hurst_variance_regime_3_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8548_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8298_nasdaq_30m_kalman_efficiency_trend_28_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8643_ethusdt_5m_kalman_efficiency_trend_18_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8390_ethusdt_30m_hurst_variance_regime_8_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8283_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8724_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8495_nasdaq_4h_gp_ema20_min2_ltm05_fundz_9_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8725_nasdaq_15m_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8186_ethusdt_15m_liquidity_sweep_reversal_60_0_28_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8208_ethusdt_5m_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8547_xauusd_30m_overnight_gap_intraday_20_7_20_0_35_4_0_16`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8710_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8618_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8580_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8191_ethusdt_30m_hurst_variance_regime_8_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8394_ethusdt_15m_liquidity_sweep_reversal_40_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8625_ethusdt_5m_kalman_efficiency_trend_12_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8707_nasdaq_1h_vwap_volume_dislocation_32_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8330_nasdaq_5m_kalman_efficiency_trend_18_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8600_ethusdt_5m_daily_anchored_vwap_0_7_22_2_0_0_2_8_18_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8291_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8756_nasdaq_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8211_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8269_nasdaq_5m_gp_ema20_min2_ret_32_sub_vo_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8417_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8484_nasdaq_1h_hurst_variance_regime_4_72_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8315_nasdaq_15m_asymmetric_semivariance_36_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8522_nasdaq_15m_liquidity_sweep_reversal_40_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8554_xauusd_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8537_nasdaq_15m_liquidity_sweep_reversal_40_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8558_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8714_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8322_nasdaq_15m_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8688_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8690_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8742_nasdaq_15m_gp_ema20_min2_gt05_volr_6_2_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8312_nasdaq_15m_liquidity_sweep_reversal_60_0_38_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8685_nasdaq_30m_overnight_gap_intraday_20_13_20_0_35_3_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8634_ethusdt_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8313_nasdaq_5m_kalman_efficiency_trend_18_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8526_nasdaq_5m_gp_ema20_add_gt05_eff_8_min_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8402_ethusdt_15m_hurst_variance_regime_3_72_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8588_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8560_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8178_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8594_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8636_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8242_ethusdt_5m_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8758_nasdaq_1h_hurst_variance_regime_6_36_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8637_ethusdt_5m_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8726_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8482_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8731_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8403_ethusdt_5m_kalman_efficiency_trend_12_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8333_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8278_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8542_xauusd_5m_daily_anchored_vwap_0_7_21_1_8_0_2_6_16_mea`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8267_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8519_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8748_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8698_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8612_ethusdt_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8568_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8248_ethusdt_5m_liquidity_sweep_reversal_24_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8681_nasdaq_15m_session_gated_reversal_13_20_10_25_0_75_0`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8654_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8250_ethusdt_15m_hurst_variance_regime_3_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8659_ethusdt_15m_liquidity_sweep_reversal_60_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8225_ethusdt_30m_hurst_variance_regime_4_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8615_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8614_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8699_nasdaq_15m_asymmetric_semivariance_36_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8462_nasdaq_1h_gp_ema20_min2_gt05_eff_8_mi_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8661_ethusdt_5m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8423_ethusdt_5m_comp_heiken_ma_liquidity_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8604_ethusdt_5m_intraday_cvd_imbalance_0_12_21_16_1_6_12_d`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8488_nasdaq_15m_liquidity_sweep_reversal_24_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8285_nasdaq_5m_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8534_nasdaq_1h_hurst_variance_regime_4_96_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8429_ethusdt_15m_hurst_variance_regime_3_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8518_nasdaq_15m_asymmetric_semivariance_24_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8630_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8741_nasdaq_15m_liquidity_sweep_reversal_40_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8506_nasdaq_15m_liquidity_sweep_reversal_40_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8498_nasdaq_1h_hurst_variance_regime_4_72_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8418_ethusdt_30m_hurst_variance_regime_4_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8419_ethusdt_5m_liquidity_sweep_reversal_24_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8306_nasdaq_1h_hurst_variance_regime_4_48_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8323_nasdaq_1h_hurst_variance_regime_4_48_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8435_ethusdt_5m_liquidity_sweep_reversal_16_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8230_ethusdt_5m_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8755_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8301_nasdaq_5m_gp_ema20_min2_sub_ret_8_wic_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8263_nasdaq_1h_hurst_variance_regime_4_36_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8716_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8468_nasdaq_1h_hurst_variance_regime_4_48_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8334_nasdaq_30m_hurst_variance_regime_6_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8531_nasdaq_15m_asymmetric_semivariance_24_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8590_xauusd_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8201_ethusdt_5m_liquidity_sweep_reversal_16_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8295_nasdaq_1h_hurst_variance_regime_4_36_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8275_nasdaq_1h_hurst_variance_regime_4_36_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8525_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8517_nasdaq_5m_comp_hurst_vari_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8516_nasdaq_1h_hurst_variance_regime_4_72_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8218_ethusdt_5m_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8190_ethusdt_5m_liquidity_sweep_reversal_16_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8220_ethusdt_15m_hurst_variance_regime_3_72_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8556_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8473_nasdaq_15m_liquidity_sweep_reversal_24_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8697_nasdaq_5m_liquidity_sweep_reversal_16_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8671_ethusdt_5m_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8695_nasdaq_1h_hurst_variance_regime_4_96_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8253_ethusdt_5m_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8733_nasdaq_1h_hurst_variance_regime_4_96_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8496_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8709_nasdaq_15m_liquidity_sweep_reversal_40_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8489_nasdaq_5m_kalman_efficiency_trend_18_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8297_nasdaq_15m_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8745_nasdaq_5m_kalman_efficiency_trend_18_3_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8507_nasdaq_15m_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8467_nasdaq_5m_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8664_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8196_ethusdt_15m_hurst_variance_regime_3_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8717_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8524_nasdaq_5m_comp_rsi_regime_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8406_ethusdt_5m_liquidity_sweep_reversal_16_0_28_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8445_ethusdt_5m_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8265_nasdaq_15m_liquidity_sweep_reversal_24_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8711_nasdaq_30m_hurst_variance_regime_4_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8732_nasdaq_30m_gp_min2_diff4_sub_ret_32_ef_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8740_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8508_nasdaq_30m_hurst_variance_regime_8_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8391_ethusdt_5m_liquidity_sweep_reversal_24_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8476_nasdaq_5m_kalman_efficiency_trend_18_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8705_nasdaq_5m_comp_heiken_ma_vwap_volum_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8680_nasdaq_5m_daily_anchored_vwap_13_13_20_1_6_0_2_6_18_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8216_ethusdt_5m_liquidity_sweep_reversal_24_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8399_ethusdt_5m_comp_heiken_ma_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8644_ethusdt_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8470_nasdaq_15m_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8184_ethusdt_5m_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8229_ethusdt_5m_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8456_ethusdt_15m_hurst_variance_regime_3_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8528_nasdaq_5m_liquidity_sweep_reversal_16_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8490_nasdaq_30m_hurst_variance_regime_4_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8271_nasdaq_5m_kalman_efficiency_trend_12_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8736_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8578_xauusd_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8622_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8302_nasdaq_5m_kalman_efficiency_trend_12_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8277_nasdaq_5m_liquidity_sweep_reversal_16_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8472_nasdaq_30m_hurst_variance_regime_4_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8539_nasdaq_30m_hurst_variance_regime_4_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8493_nasdaq_5m_comp_hurst_vari_vwap_volum_filter_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8286_nasdaq_30m_hurst_variance_regime_4_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8694_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8641_ethusdt_15m_hurst_variance_regime_3_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8721_nasdaq_15m_hurst_variance_regime_3_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8523_nasdaq_30m_hurst_variance_regime_4_72_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8319_nasdaq_30m_hurst_variance_regime_4_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8743_nasdaq_30m_hurst_variance_regime_4_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8300_nasdaq_30m_hurst_variance_regime_3_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8478_nasdaq_15m_hurst_variance_regime_3_48_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8481_nasdaq_5m_comp_heiken_ma_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8546_xauusd_5m_intraday_cvd_imbalance_0_7_21_16_1_5_12_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8729_nasdaq_5m_liquidity_sweep_reversal_24_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8728_nasdaq_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8692_nasdaq_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8280_nasdaq_15m_hurst_variance_regime_3_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8665_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8684_nasdaq_5m_intraday_cvd_imbalance_13_13_20_16_1_5_12_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8723_nasdaq_5m_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8512_nasdaq_5m_liquidity_sweep_reversal_16_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8268_nasdaq_30m_hurst_variance_regime_4_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8499_nasdaq_5m_liquidity_sweep_reversal_16_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8527_nasdaq_15m_hurst_variance_regime_3_72_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8329_nasdaq_15m_hurst_variance_regime_3_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8670_ethusdt_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8751_nasdaq_5m_comp_hurst_vari_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8305_nasdaq_15m_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8261_nasdaq_5m_liquidity_sweep_reversal_16_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8450_ethusdt_5m_liquidity_sweep_reversal_16_0_28_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8318_nasdaq_5m_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8702_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8503_nasdaq_5m_comp_heiken_ma_vwap_volum_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8309_nasdaq_15m_hurst_variance_regime_3_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8327_nasdaq_5m_comp_hurst_vari_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8270_nasdaq_15m_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8501_nasdaq_15m_hurst_variance_regime_3_72_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8308_nasdaq_5m_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8294_nasdaq_5m_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8411_ethusdt_5m_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8734_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8752_nasdaq_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8388_ethusdt_5m_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8621_ethusdt_5m_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8485_nasdaq_5m_liquidity_sweep_reversal_16_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8718_nasdaq_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8469_nasdaq_5m_comp_heiken_ma_vwap_volum_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8194_ethusdt_5m_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8455_ethusdt_5m_comp_heiken_ma_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8657_ethusdt_5m_hurst_variance_regime_3_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8432_ethusdt_5m_comp_heiken_ma_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8538_nasdaq_5m_comp_rsi_regime_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8264_nasdaq_5m_comp_heiken_ma_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

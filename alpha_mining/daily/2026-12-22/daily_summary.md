# Alpha_mining — Alpha Mining Daily Summary (2026-12-22)

- **Generated (UTC):** `2026-12-22T00:37:15Z`
- **Models Tested Today:** `199` (`ETHUSDT`: 80, `NASDAQ`: 80, `XAUUSD`: 39) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `8335`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=8335` trials = `0.929991`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-22 — 199 โมเดล)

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
| **#9** | `alpha_8328_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 30m | 3.38 | +5.8% | 8.6% | 73 | 0.00 | `2026-12-22` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_8325_nasdaq_1d_gp_sub_ema20_ret_8_max2_gt0_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8249_ethusdt_1d_gp_ema20_min2_ema8_ret_8_su_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_8279_nasdaq_1d_gp_ema20_min2_sub_ret_8_wic_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8260_nasdaq_1d_gp_ema20_min2_max2_wick_1_w_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8335_nasdaq_4h_gp_ema20_min2_mul_volr_6_24_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_8210_ethusdt_1h_gp_ema20_min2_fundz_9_sub_v_0_35_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8150_xauusd_1d_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `TRADES_LT_30`
- `alpha_8187_ethusdt_15m_kalman_efficiency_trend_40_3_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8167_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_8203_ethusdt_15m_kalman_efficiency_trend_12_3_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8137_xauusd_1d_kalman_efficiency_trend_28_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8147_xauusd_1d_vwap_volume_dislocation_48_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_8173_xauusd_1d_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_8166_xauusd_1d_kalman_efficiency_trend_28_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8231_ethusdt_1d_gp_ema20_min2_neg_ret_32_su_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8228_ethusdt_15m_kalman_efficiency_trend_40_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8163_xauusd_15m_gp_ema20_min2_ltm05_wick_12_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_8151_xauusd_4h_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `OOS_NOT_PROFITABLE`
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
- `alpha_8281_nasdaq_5m_comp_rsi_regime_vwap_volum_dip_in_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8237_ethusdt_5m_gp_ema20_min2_mul_fundz_9_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8317_nasdaq_1h_gp_ema20_min2_max2_ret_32_w_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8257_nasdaq_1h_gp_ema20_min2_gt05_ret_32_s_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8256_nasdaq_4h_gp_ema20_min2_gt05_volr_6_2_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8156_xauusd_1h_asymmetric_semivariance_24_0_32_momentum_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8213_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8206_ethusdt_15m_gp_ema20_min2_sub_vsurge_12_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8161_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_thrust_b`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8138_xauusd_4h_gp_ema20_min2_max2_ret_16_v_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8164_xauusd_4h_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8251_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8182_ethusdt_1d_gp_ema20_min2_fundz_9_gt05_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8180_ethusdt_5m_kalman_efficiency_trend_40_3_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8212_ethusdt_4h_gp_ema20_min2_max2_fundz_42_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8140_xauusd_1h_asymmetric_semivariance_24_0_32_momentum_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8158_xauusd_1h_comp_heiken_ma_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8181_ethusdt_30m_vwap_volume_dislocation_72_2_0_1_45_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8332_nasdaq_30m_kalman_efficiency_trend_40_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8169_xauusd_1h_asymmetric_semivariance_24_0_22_momentum_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8205_ethusdt_5m_kalman_efficiency_trend_40_3_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8170_xauusd_1h_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8252_ethusdt_15m_kalman_efficiency_trend_40_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8259_nasdaq_30m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8189_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8222_ethusdt_5m_kalman_efficiency_trend_40_3_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8157_xauusd_1d_gp_ema20_min2_gt05_wick_12_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8219_ethusdt_1h_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8234_ethusdt_15m_asymmetric_semivariance_36_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8243_ethusdt_15m_asymmetric_semivariance_36_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8233_ethusdt_30m_kalman_efficiency_trend_40_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8200_ethusdt_1h_vwap_volume_dislocation_72_2_3_1_7_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8152_xauusd_4h_hurst_variance_regime_8_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8239_ethusdt_5m_kalman_efficiency_trend_40_5_0_25_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8258_nasdaq_15m_asymmetric_semivariance_60_0_32_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8247_ethusdt_30m_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8226_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8177_ethusdt_30m_kalman_efficiency_trend_40_5_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8215_ethusdt_30m_kalman_efficiency_trend_40_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8266_nasdaq_15m_kalman_efficiency_trend_18_8_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8255_ethusdt_30m_gp_ema20_min2_add_volr_6_24_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8171_xauusd_4h_comp_rsi_regime_liquidity_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8193_ethusdt_15m_asymmetric_semivariance_24_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8172_xauusd_4h_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8144_xauusd_1h_liquidity_sweep_reversal_60_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8179_ethusdt_1h_gp_ema20_min2_sub_wick_4_vo_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8183_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8303_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8198_ethusdt_30m_kalman_efficiency_trend_40_5_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8246_ethusdt_1h_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8241_ethusdt_1h_gp_ema20_min2_sub_volr_6_24_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8324_nasdaq_1h_vwap_volume_dislocation_20_1_6_1_25_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8311_nasdaq_1d_gp_ema20_min2_mul_eff_16_fu_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8235_ethusdt_30m_vwap_volume_dislocation_72_2_0_1_45_thrus`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8221_ethusdt_15m_asymmetric_semivariance_24_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8287_nasdaq_15m_asymmetric_semivariance_60_0_42_momentum_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8204_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8282_nasdaq_30m_kalman_efficiency_trend_28_8_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8223_ethusdt_15m_liquidity_sweep_reversal_60_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8254_ethusdt_15m_liquidity_sweep_reversal_40_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8185_ethusdt_1h_hurst_variance_regime_3_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8262_nasdaq_30m_kalman_efficiency_trend_28_5_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8273_nasdaq_15m_asymmetric_semivariance_60_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8310_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8296_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8209_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8214_ethusdt_1h_hurst_variance_regime_8_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8326_nasdaq_15m_asymmetric_semivariance_36_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8232_ethusdt_1h_hurst_variance_regime_8_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8236_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8202_ethusdt_1h_hurst_variance_regime_8_72_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8299_nasdaq_15m_asymmetric_semivariance_60_0_42_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8245_ethusdt_1h_hurst_variance_regime_8_96_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8284_nasdaq_15m_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8160_xauusd_1h_hurst_variance_regime_3_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8165_xauusd_30m_comp_asymmetric_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8289_nasdaq_15m_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8143_xauusd_1d_hurst_variance_regime_3_48_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8238_ethusdt_15m_liquidity_sweep_reversal_40_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8153_xauusd_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8240_ethusdt_30m_hurst_variance_regime_8_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8207_ethusdt_30m_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8162_xauusd_1d_hurst_variance_regime_3_48_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8316_nasdaq_30m_kalman_efficiency_trend_28_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8298_nasdaq_30m_kalman_efficiency_trend_28_8_0_4_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8283_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8186_ethusdt_15m_liquidity_sweep_reversal_60_0_28_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8208_ethusdt_5m_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8191_ethusdt_30m_hurst_variance_regime_8_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8330_nasdaq_5m_kalman_efficiency_trend_18_8_0_55_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8291_nasdaq_1h_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8211_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8269_nasdaq_5m_gp_ema20_min2_ret_32_sub_vo_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8315_nasdaq_15m_asymmetric_semivariance_36_0_32_momentum_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8322_nasdaq_15m_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8312_nasdaq_15m_liquidity_sweep_reversal_60_0_38_10_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8313_nasdaq_5m_kalman_efficiency_trend_18_8_0_4_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8178_ethusdt_15m_vwap_volume_dislocation_20_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8242_ethusdt_5m_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8333_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8278_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8267_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8248_ethusdt_5m_liquidity_sweep_reversal_24_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8250_ethusdt_15m_hurst_variance_regime_3_72_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8225_ethusdt_30m_hurst_variance_regime_4_36_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8285_nasdaq_5m_kalman_efficiency_trend_18_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8306_nasdaq_1h_hurst_variance_regime_4_48_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8323_nasdaq_1h_hurst_variance_regime_4_48_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8230_ethusdt_5m_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8301_nasdaq_5m_gp_ema20_min2_sub_ret_8_wic_0_45_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8263_nasdaq_1h_hurst_variance_regime_4_36_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8334_nasdaq_30m_hurst_variance_regime_6_96_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8201_ethusdt_5m_liquidity_sweep_reversal_16_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8295_nasdaq_1h_hurst_variance_regime_4_36_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8275_nasdaq_1h_hurst_variance_regime_4_36_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8218_ethusdt_5m_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8190_ethusdt_5m_liquidity_sweep_reversal_16_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8220_ethusdt_15m_hurst_variance_regime_3_72_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8253_ethusdt_5m_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8297_nasdaq_15m_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8196_ethusdt_15m_hurst_variance_regime_3_36_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8265_nasdaq_15m_liquidity_sweep_reversal_24_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8216_ethusdt_5m_liquidity_sweep_reversal_24_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8184_ethusdt_5m_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8229_ethusdt_5m_comp_hurst_vari_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8271_nasdaq_5m_kalman_efficiency_trend_12_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8302_nasdaq_5m_kalman_efficiency_trend_12_8_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8277_nasdaq_5m_liquidity_sweep_reversal_16_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8286_nasdaq_30m_hurst_variance_regime_4_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8319_nasdaq_30m_hurst_variance_regime_4_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8300_nasdaq_30m_hurst_variance_regime_3_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8280_nasdaq_15m_hurst_variance_regime_3_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8268_nasdaq_30m_hurst_variance_regime_4_36_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8329_nasdaq_15m_hurst_variance_regime_3_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8305_nasdaq_15m_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8261_nasdaq_5m_liquidity_sweep_reversal_16_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8318_nasdaq_5m_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8309_nasdaq_15m_hurst_variance_regime_3_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8327_nasdaq_5m_comp_hurst_vari_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8270_nasdaq_15m_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8308_nasdaq_5m_comp_heiken_ma_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8294_nasdaq_5m_comp_hurst_vari_impulse_ef_agree_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8194_ethusdt_5m_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8264_nasdaq_5m_comp_heiken_ma_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

# Alpha_mining — Alpha Mining Daily Summary (2026-12-23)

- **Generated (UTC):** `2026-12-23T12:37:28Z`
- **Models Tested Today:** `609` (`ETHUSDT`: 197, `NASDAQ`: 240, `XAUUSD`: 172) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `9367`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=9367` trials = `0.952356`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-23 — 609 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_8759_xauusd_30m_gp_ema20_add_max2_wick_12_w_0_5_lo_eod0` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +79.3% |
| `alpha_8760_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_so` | XAUUSD | 1d | short_only | -4.7% | -0.8% | 16.9% | -0.08 | -0.86 | 0.52 | +9.6% | 6 | 16.7% | 0.78 | +90.7% |
| `alpha_8761_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | XAUUSD | 15m | short_only | -6.0% | -2.5% | 10.6% | -0.68 | -1.03 | 0.02 | +0.0% | 281 | 45.5% | 0.83 | +53.2% |
| `alpha_8762_xauusd_4h_gp_ema20_min2_ema8_eff_8_re_0_5_lo` | XAUUSD | 4h | long_only | +5.0% | +1.0% | 8.0% | 0.20 | -0.46 | 0.55 | +7.8% | 10 | 40.0% | 1.94 | +99.1% |
| `alpha_8763_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea` | XAUUSD | 5m | long_only | -52.9% | -40.0% | 53.5% | -4.49 | -4.16 | -5.42 | -21.9% | 1,575 | 49.5% | 0.60 | +8.7% |
| `alpha_8764_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt` | XAUUSD | 1d | long_only | +15.6% | +2.5% | 2.6% | 0.79 | 0.84 | 0.79 | +6.1% | 6 | 66.7% | 10.02 | +90.7% |
| `alpha_8765_xauusd_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | XAUUSD | 15m | short_only | -71.9% | -40.3% | 72.2% | -4.51 | -4.63 | -4.25 | -31.2% | 2,198 | 26.5% | 0.60 | +53.2% |
| `alpha_8766_xauusd_4h_comp_hurst_vari_donchian_b_filter_lo` | XAUUSD | 4h | long_only | -10.9% | -2.3% | 21.6% | -0.21 | 0.06 | -0.52 | -11.4% | 167 | 40.7% | 0.86 | +99.1% |
| `alpha_8767_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa` | XAUUSD | 5m | long_only | -32.9% | -23.7% | 37.8% | -2.09 | -1.67 | -3.19 | -15.5% | 153 | 51.6% | 0.55 | +8.7% |
| `alpha_8768_xauusd_30m_kalman_efficiency_trend_12_5_0_55_3_30_ls` | XAUUSD | 30m | long_short | -28.2% | -10.4% | 36.9% | -0.47 | -0.66 | -0.15 | -5.4% | 791 | 32.5% | 0.90 | +79.3% |
| `alpha_8769_xauusd_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21` | XAUUSD | 15m | long_short | -32.3% | -14.6% | 32.7% | -1.94 | -1.73 | -2.41 | -13.6% | 631 | 42.3% | 0.69 | +53.2% |
| `alpha_8770_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_l` | XAUUSD | 30m | long_short | -41.7% | -16.4% | 55.9% | -0.83 | -1.89 | 0.70 | +13.9% | 1,777 | 31.7% | 0.88 | +79.3% |
| `alpha_8771_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | XAUUSD | 5m | long_only | -10.2% | -7.0% | 20.7% | -0.71 | -0.74 | -0.64 | -3.2% | 392 | 34.4% | 0.89 | +8.7% |
| `alpha_8772_xauusd_1h_gp_ema20_min2_sub_volr_12_4_0_5_lo` | XAUUSD | 1h | long_only | +0.5% | +0.1% | 0.7% | 0.60 | 0.00 | 1.09 | +0.5% | 2 | 50.0% | 14.50 | +99.6% |
| `alpha_8773_xauusd_30m_gp_ema20_min2_add_volr_6_24_0_3_ls_eod22` | XAUUSD | 30m | long_short | -22.2% | -8.0% | 24.7% | -1.84 | -2.37 | -1.47 | -8.5% | 243 | 39.1% | 0.48 | +79.3% |
| `alpha_8774_xauusd_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | XAUUSD | 4h | short_only | +0.9% | +0.2% | 9.5% | 0.06 | 0.03 | 0.11 | +0.8% | 85 | 40.0% | 1.04 | +99.1% |
| `alpha_8775_xauusd_5m_asia_range_breakout_0_7_20_0_0_lo_eod20` | XAUUSD | 5m | long_only | -5.3% | -3.6% | 20.1% | -0.29 | -0.36 | -0.11 | -0.7% | 295 | 49.5% | 0.94 | +8.7% |
| `alpha_8776_xauusd_1d_hurst_variance_regime_3_72_0_2_2_0_so` | XAUUSD | 1d | short_only | -10.2% | -1.8% | 14.1% | -0.42 | 0.20 | -1.69 | -12.7% | 35 | 42.9% | 0.65 | +90.7% |
| `alpha_8777_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | XAUUSD | 5m | short_only | -25.3% | -17.9% | 25.3% | -5.14 | -5.55 | -4.62 | -9.2% | 475 | 32.0% | 0.32 | +8.7% |
| `alpha_8778_xauusd_1h_comp_rsi_regime_ibs_revers_dip_in_ls` | XAUUSD | 1h | long_short | -48.0% | -15.1% | 48.4% | -1.30 | -1.66 | -0.99 | -19.5% | 3,380 | 50.1% | 0.86 | +99.6% |
| `alpha_8779_xauusd_15m_gp_ema20_min2_add_ret_16_wi_0_3_ls_eod22` | XAUUSD | 15m | long_short | -56.5% | -28.7% | 58.0% | -2.05 | -1.91 | -2.34 | -28.5% | 1,655 | 33.1% | 0.76 | +53.2% |
| `alpha_8780_xauusd_30m_liquidity_sweep_reversal_16_0_28_10_lo` | XAUUSD | 30m | long_only | -24.1% | -8.7% | 36.7% | -0.69 | -0.16 | -1.43 | -21.1% | 1,077 | 49.5% | 0.89 | +79.3% |
| `alpha_8781_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | XAUUSD | 5m | long_only | -31.4% | -22.6% | 33.1% | -3.87 | -4.01 | -3.68 | -11.7% | 938 | 32.1% | 0.63 | +8.7% |
| `alpha_8782_xauusd_15m_gp_ema20_min2_mul_ret_32_vo_0_3_ls` | XAUUSD | 15m | long_short | -37.5% | -17.4% | 41.0% | -1.18 | -1.72 | -0.24 | -4.4% | 1,007 | 33.4% | 0.82 | +53.2% |
| `alpha_8783_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | XAUUSD | 15m | short_only | -25.4% | -11.2% | 26.5% | -1.21 | -1.00 | -1.74 | -11.1% | 287 | 46.7% | 0.73 | +53.2% |
| `alpha_8784_xauusd_4h_kalman_efficiency_trend_18_5_0_25_3_30_lo` | XAUUSD | 4h | long_only | +25.1% | +4.6% | 25.2% | 0.41 | 0.51 | 0.28 | +5.3% | 115 | 45.2% | 1.32 | +99.1% |
| `alpha_8785_xauusd_30m_gp_ema20_eff_16_0_3_ls_eod22` | XAUUSD | 30m | long_short | -16.1% | -5.7% | 26.5% | -0.41 | 0.12 | -1.14 | -17.3% | 678 | 39.7% | 0.92 | +79.3% |
| `alpha_8786_xauusd_1d_comp_heiken_ma_liquidity_dip_in_so` | XAUUSD | 1d | short_only | -5.2% | -0.9% | 8.2% | -0.37 | -0.73 | 0.91 | +2.7% | 12 | 41.7% | 0.50 | +90.7% |
| `alpha_8787_xauusd_15m_comp_kalman_eff_session_ga_dip_in_lo_eod21` | XAUUSD | 15m | long_only | -0.4% | -0.2% | 0.5% | -0.93 | -0.76 | -1.48 | -0.4% | 4 | 0.0% | 0.00 | +53.2% |
| `alpha_8788_xauusd_5m_gp_ema20_min2_ema8_ret_32_s_0_5_lo` | XAUUSD | 5m | long_only | +1.8% | +1.2% | 3.8% | 0.43 | 0.80 | -1.91 | -1.0% | 92 | 34.8% | 1.27 | +8.7% |
| `alpha_8789_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l` | XAUUSD | 5m | long_short | -13.7% | -9.5% | 15.2% | -2.44 | -3.25 | -0.48 | -0.9% | 298 | 38.3% | 0.59 | +8.7% |
| `alpha_8790_xauusd_4h_hurst_variance_regime_4_72_0_16_1_8_ls` | XAUUSD | 4h | long_short | -44.1% | -11.0% | 45.4% | -1.10 | -0.75 | -1.72 | -28.3% | 762 | 40.0% | 0.76 | +99.1% |
| `alpha_8791_xauusd_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | XAUUSD | 15m | long_short | -76.0% | -44.0% | 76.9% | -4.08 | -4.43 | -3.33 | -31.1% | 3,177 | 29.9% | 0.70 | +53.2% |
| `alpha_8792_xauusd_1h_kalman_efficiency_trend_12_8_0_25_3_30_lo` | XAUUSD | 1h | long_only | +7.5% | +1.8% | 24.1% | 0.20 | 0.37 | -0.09 | -3.7% | 380 | 35.3% | 1.07 | +99.6% |
| `alpha_8793_xauusd_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21` | XAUUSD | 5m | long_only | -5.9% | -4.0% | 7.4% | -1.32 | -1.33 | -1.32 | -1.6% | 83 | 31.3% | 0.50 | +8.7% |
| `alpha_8794_xauusd_30m_vwap_volume_dislocation_20_2_0_1_45_absorp` | XAUUSD | 30m | long_short | -19.0% | -6.8% | 24.5% | -1.04 | -0.51 | -1.87 | -14.0% | 410 | 57.3% | 0.76 | +79.3% |
| `alpha_8795_xauusd_30m_gp_ema20_min2_mul_wick_12_w_0_45_so_eod21` | XAUUSD | 30m | short_only | -14.6% | -5.1% | 18.7% | -0.40 | -1.35 | 0.37 | +4.6% | 429 | 37.8% | 0.89 | +79.3% |
| `alpha_8796_xauusd_30m_comp_asymmetric_vwap_volum_dip_in_so` | XAUUSD | 30m | short_only | +2.8% | +0.9% | 7.0% | 0.22 | -0.58 | 0.93 | +6.3% | 92 | 39.1% | 1.15 | +79.3% |
| `alpha_8797_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | XAUUSD | 15m | long_short | -22.1% | -9.6% | 25.9% | -1.27 | -1.35 | -1.16 | -8.0% | 644 | 46.7% | 0.79 | +53.2% |
| `alpha_8798_xauusd_1d_gp_ema20_min2_add_eff_16_wi_0_3_ls` | XAUUSD | 1d | long_short | -3.5% | -0.6% | 19.1% | -0.01 | -0.51 | 0.20 | +3.7% | 10 | 40.0% | 0.88 | +90.7% |
| `alpha_8799_xauusd_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre` | XAUUSD | 5m | short_only | -79.1% | -65.4% | 79.2% | -8.29 | -7.50 | -11.50 | -38.2% | 3,797 | 26.6% | 0.56 | +8.7% |
| `alpha_8800_xauusd_30m_asymmetric_semivariance_24_0_22_momentum_s` | XAUUSD | 30m | short_only | -51.3% | -21.3% | 65.6% | -1.30 | -3.62 | 1.41 | +32.8% | 1,016 | 29.8% | 0.74 | +79.3% |
| `alpha_8801_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | XAUUSD | 5m | long_only | -38.4% | -28.0% | 38.9% | -3.62 | -3.52 | -3.89 | -13.7% | 993 | 48.9% | 0.63 | +8.7% |
| `alpha_8802_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 4h | short_only | -8.4% | -1.7% | 22.1% | -0.20 | -0.64 | 0.19 | +2.2% | 206 | 43.2% | 0.91 | +99.1% |
| `alpha_8803_xauusd_30m_gp_ema20_mul_sub_volr_8_32_0_5_lo_eod0` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +79.3% |
| `alpha_8804_xauusd_30m_hurst_variance_regime_3_48_0_12_1_6_lo` | XAUUSD | 30m | long_only | -31.3% | -11.7% | 47.8% | -1.09 | -0.24 | -2.42 | -27.4% | 2,974 | 46.2% | 0.89 | +79.3% |
| `alpha_8805_xauusd_15m_comp_kalman_eff_prev_day_h_agree_so_eod21` | XAUUSD | 15m | short_only | -0.5% | -0.2% | 2.7% | -0.11 | -0.11 | -0.10 | -0.1% | 66 | 36.4% | 0.95 | +53.2% |
| `alpha_8806_xauusd_1d_kalman_efficiency_trend_40_8_0_25_3_30_so` | XAUUSD | 1d | short_only | -5.0% | -0.9% | 26.1% | -0.04 | -0.63 | 0.69 | +16.6% | 11 | 27.3% | 0.83 | +90.7% |
| `alpha_8807_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | XAUUSD | 5m | long_short | +0.3% | +0.2% | 14.6% | 0.08 | 0.19 | -0.19 | -1.5% | 528 | 34.1% | 1.01 | +8.7% |
| `alpha_8808_xauusd_1h_comp_rsi_regime_liquidity_dip_in_lo` | XAUUSD | 1h | long_only | -22.2% | -6.1% | 24.6% | -1.20 | -1.36 | -1.08 | -8.9% | 253 | 36.8% | 0.64 | +99.6% |
| `alpha_8809_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | XAUUSD | 5m | short_only | -21.5% | -15.1% | 21.5% | -4.26 | -4.52 | -3.88 | -7.6% | 432 | 38.4% | 0.42 | +8.7% |
| `alpha_8810_xauusd_15m_gp_ema20_min2_wick_12_zs24_0_3_ls` | XAUUSD | 15m | long_short | -53.4% | -26.7% | 64.6% | -1.24 | -1.90 | 0.17 | +0.8% | 1,056 | 44.0% | 0.81 | +53.2% |
| `alpha_8811_xauusd_15m_gp_ema20_max2_ema20_wick_4_0_3_ls_eod22` | XAUUSD | 15m | long_short | -10.8% | -4.5% | 14.7% | -0.68 | 0.04 | -1.88 | -10.9% | 441 | 44.9% | 0.85 | +53.2% |
| `alpha_8812_xauusd_30m_liquidity_sweep_reversal_16_0_28_16_so` | XAUUSD | 30m | short_only | -53.9% | -22.7% | 59.2% | -1.70 | -2.61 | -0.29 | -6.1% | 981 | 48.2% | 0.74 | +79.3% |
| `alpha_8813_xauusd_5m_asia_range_breakout_0_7_20_0_8_lo_eod20` | XAUUSD | 5m | long_only | -0.5% | -0.4% | 7.6% | -0.03 | -0.15 | 0.30 | +0.7% | 156 | 46.1% | 0.99 | +8.7% |
| `alpha_8814_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt` | XAUUSD | 1d | long_short | -4.1% | -0.7% | 37.7% | -0.01 | -0.24 | 0.21 | +4.1% | 33 | 42.4% | 0.96 | +90.7% |
| `alpha_8815_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | XAUUSD | 5m | short_only | -29.6% | -21.2% | 29.6% | -2.81 | -2.19 | -4.78 | -13.5% | 881 | 24.4% | 0.67 | +8.7% |
| `alpha_8816_xauusd_1h_kalman_efficiency_trend_12_8_0_4_3_30_lo` | XAUUSD | 1h | long_only | +11.8% | +2.8% | 22.4% | 0.27 | 0.35 | 0.13 | +0.8% | 319 | 36.7% | 1.11 | +99.6% |
| `alpha_8817_xauusd_30m_gp_ema20_ema20_ret_16_0_5_lo_eod0` | XAUUSD | 30m | long_only | +14.8% | +4.7% | 11.4% | 0.52 | 0.85 | -0.10 | -1.6% | 310 | 43.2% | 1.17 | +79.3% |
| `alpha_8818_xauusd_4h_hurst_variance_regime_8_48_0_16_1_8_lo` | XAUUSD | 4h | long_only | -21.3% | -4.7% | 26.9% | -0.46 | -0.32 | -0.68 | -13.8% | 395 | 42.8% | 0.84 | +99.1% |
| `alpha_8819_xauusd_15m_comp_daily_anch_prev_day_h_agree_ls_eod21` | XAUUSD | 15m | long_short | -11.0% | -4.6% | 11.3% | -1.41 | -1.46 | -1.28 | -2.9% | 242 | 38.4% | 0.66 | +53.2% |
| `alpha_8820_xauusd_5m_gp_ema20_min2_neg_vsurge_12_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.7% |
| `alpha_8821_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa` | XAUUSD | 5m | short_only | -8.0% | -5.5% | 13.3% | -0.52 | -0.04 | -1.88 | -7.0% | 180 | 55.0% | 0.88 | +8.7% |
| `alpha_8822_xauusd_1d_hurst_variance_regime_3_96_0_12_1_6_so` | XAUUSD | 1d | short_only | -33.8% | -6.6% | 33.8% | -1.02 | -0.70 | -1.70 | -19.9% | 64 | 35.9% | 0.33 | +90.7% |
| `alpha_8823_xauusd_15m_gp_zs24_min2_ema20_ret_32_s_0_3_ls_eod22` | XAUUSD | 15m | long_short | -99.5% | -88.9% | 99.6% | -9.58 | -10.52 | -7.53 | -72.6% | 13,108 | 33.9% | 0.59 | +53.2% |
| `alpha_8824_xauusd_4h_comp_hurst_vari_liquidity_dip_in_ls` | XAUUSD | 4h | long_short | -51.4% | -13.5% | 56.5% | -1.15 | -0.75 | -1.86 | -34.2% | 309 | 43.7% | 0.62 | +99.1% |
| `alpha_8825_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l` | XAUUSD | 5m | long_only | -7.9% | -5.4% | 9.0% | -1.66 | -2.00 | -0.91 | -1.4% | 156 | 42.3% | 0.60 | +8.7% |
| `alpha_8826_xauusd_30m_asymmetric_semivariance_24_0_42_momentum_l` | XAUUSD | 30m | long_short | -29.9% | -11.2% | 44.0% | -0.56 | -1.17 | 0.25 | +2.9% | 1,398 | 32.0% | 0.91 | +79.3% |
| `alpha_8827_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | ETHUSDT | 15m | short_only | -50.2% | -24.7% | 51.2% | -2.05 | -1.76 | -3.10 | -21.1% | 285 | 43.9% | 0.55 | -50.0% |
| `alpha_8828_ethusdt_4h_gp_ema20_min2_ret_16_sub_vo_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -63.7% |
| `alpha_8829_ethusdt_30m_gp_ema20_min2_mul_fundz_9_w_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_8830_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -20.4% | -7.3% | 41.3% | -0.41 | -0.91 | 0.83 | +10.6% | 304 | 37.8% | 0.89 | -32.9% |
| `alpha_8831_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_me` | ETHUSDT | 5m | long_short | -98.1% | -93.2% | 98.2% | -7.18 | -7.54 | -6.32 | -63.1% | 3,360 | 52.2% | 0.60 | -40.2% |
| `alpha_8832_ethusdt_15m_kalman_efficiency_trend_12_5_0_55_3_30_lo` | ETHUSDT | 15m | long_only | -38.3% | -17.8% | 50.9% | -0.33 | -0.51 | 0.14 | -0.6% | 752 | 29.5% | 0.94 | -50.0% |
| `alpha_8833_ethusdt_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_t` | ETHUSDT | 15m | short_only | -73.6% | -41.8% | 76.5% | -1.46 | -1.31 | -2.12 | -32.2% | 2,202 | 32.8% | 0.86 | -50.0% |
| `alpha_8834_ethusdt_1h_gp_ema20_min2_fundz_21_sub_0_3_ls` | ETHUSDT | 1h | long_short | -89.2% | -42.7% | 95.4% | -0.74 | -1.74 | 1.44 | +119.4% | 427 | 47.3% | 0.81 | +22.0% |
| `alpha_8835_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | ETHUSDT | 5m | long_only | -44.5% | -32.9% | 52.0% | -1.51 | -2.31 | 0.86 | +7.0% | 225 | 62.2% | 0.71 | -40.2% |
| `alpha_8836_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_s` | ETHUSDT | 5m | short_only | -97.1% | -90.8% | 97.4% | -5.12 | -5.40 | -4.42 | -56.9% | 2,844 | 29.4% | 0.68 | -40.2% |
| `alpha_8837_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | ETHUSDT | 5m | long_only | -7.4% | -5.1% | 32.4% | -0.05 | -0.13 | 0.15 | +0.2% | 372 | 33.9% | 0.99 | -40.2% |
| `alpha_8838_ethusdt_1d_gp_ema20_max2_ema20_wick_4_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +142.8% |
| `alpha_8839_ethusdt_15m_comp_kalman_eff_intraday_s_filter_ls_eod2` | ETHUSDT | 15m | long_short | -48.8% | -23.8% | 57.4% | -0.76 | -0.94 | -0.25 | -7.0% | 1,440 | 37.1% | 0.91 | -50.0% |
| `alpha_8840_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 15m | long_only | -32.4% | -14.7% | 47.9% | -0.82 | -1.43 | 0.64 | +7.2% | 515 | 36.5% | 0.85 | -50.0% |
| `alpha_8841_ethusdt_30m_gp_ema20_min2_mul_volr_8_32_0_35_so_eod20` | ETHUSDT | 30m | short_only | -32.2% | -12.1% | 49.9% | -0.14 | -0.28 | 0.20 | +0.1% | 861 | 38.7% | 0.98 | -32.9% |
| `alpha_8842_ethusdt_5m_kalman_efficiency_trend_18_3_0_4_3_30_ls` | ETHUSDT | 5m | long_short | -87.4% | -75.4% | 90.0% | -2.73 | -2.88 | -2.36 | -40.0% | 2,117 | 27.9% | 0.79 | -40.2% |
| `alpha_8843_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | ETHUSDT | 5m | long_only | -24.1% | -17.1% | 26.9% | -2.15 | -1.74 | -3.09 | -11.4% | 344 | 47.1% | 0.65 | -40.2% |
| `alpha_8844_ethusdt_1h_hurst_variance_regime_4_48_0_2_2_0_so` | ETHUSDT | 1h | short_only | -88.6% | -41.9% | 90.7% | -1.90 | -2.38 | -0.92 | -30.6% | 1,349 | 37.7% | 0.71 | +22.0% |
| `alpha_8845_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | short_only | -88.3% | -76.7% | 88.5% | -6.80 | -6.54 | -7.46 | -49.6% | 2,034 | 29.9% | 0.63 | -40.2% |
| `alpha_8846_ethusdt_5m_liquidity_sweep_reversal_40_0_28_10_so` | ETHUSDT | 5m | short_only | -82.7% | -69.5% | 83.7% | -4.21 | -4.74 | -2.82 | -27.1% | 1,961 | 46.4% | 0.67 | -40.2% |
| `alpha_8847_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 15m | long_short | -39.0% | -18.2% | 48.8% | -1.12 | -1.11 | -1.21 | -11.4% | 678 | 48.1% | 0.83 | -50.0% |
| `alpha_8848_ethusdt_30m_gp_ema20_min2_ema8_ret_32_m_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_8849_ethusdt_5m_asia_range_breakout_0_7_20_0_0_lo_eod20` | ETHUSDT | 5m | long_only | +2.2% | +1.5% | 34.3% | 0.21 | 0.27 | 0.04 | -1.4% | 316 | 45.9% | 1.04 | -40.2% |
| `alpha_8850_ethusdt_15m_asymmetric_semivariance_24_0_22_contraria` | ETHUSDT | 15m | long_only | -90.3% | -61.3% | 92.2% | -1.72 | -1.84 | -1.40 | -36.2% | 1,542 | 52.9% | 0.79 | -50.0% |
| `alpha_8851_ethusdt_15m_gp_ema20_min2_mul_volr_6_24_0_3_ls_eod22` | ETHUSDT | 15m | long_short | -15.3% | -6.5% | 49.8% | 0.02 | 0.03 | -0.04 | -4.3% | 981 | 39.0% | 1.00 | -50.0% |
| `alpha_8852_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | -13.3% | -3.5% | 21.9% | -0.37 | -0.60 | 0.18 | +1.4% | 89 | 49.4% | 0.81 | +22.0% |
| `alpha_8853_ethusdt_30m_gp_ema20_min2_eff_8_mul_ret_0_45_so_eod21` | ETHUSDT | 30m | short_only | -28.9% | -10.7% | 55.0% | -0.21 | 0.46 | -1.89 | -42.1% | 668 | 41.3% | 0.96 | -32.9% |
| `alpha_8854_ethusdt_30m_hurst_variance_regime_4_36_0_2_2_0_ls` | ETHUSDT | 30m | long_short | -99.5% | -82.7% | 99.6% | -4.08 | -3.77 | -4.82 | -84.5% | 4,469 | 38.4% | 0.71 | -32.9% |
| `alpha_8855_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21` | ETHUSDT | 5m | long_only | -10.4% | -7.1% | 12.2% | -1.47 | -1.57 | -1.22 | -2.0% | 62 | 33.9% | 0.51 | -40.2% |
| `alpha_8856_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_ls` | ETHUSDT | 15m | long_short | -94.4% | -69.0% | 94.5% | -2.76 | -2.74 | -2.90 | -52.1% | 1,802 | 50.9% | 0.73 | -50.0% |
| `alpha_8857_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 15m | long_short | -58.6% | -30.1% | 64.3% | -1.30 | -1.38 | -1.09 | -16.8% | 699 | 49.6% | 0.80 | -50.0% |
| `alpha_8858_ethusdt_5m_gp_ema20_min2_max2_vsurge_3_0_5_lo` | ETHUSDT | 5m | long_only | +1.5% | +1.0% | 11.6% | 0.16 | -0.02 | 0.66 | +2.2% | 33 | 48.5% | 1.12 | -40.2% |
| `alpha_8859_ethusdt_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | ETHUSDT | 5m | short_only | -98.0% | -93.0% | 98.0% | -9.13 | -8.12 | -12.29 | -73.5% | 3,744 | 27.8% | 0.59 | -40.2% |
| `alpha_8860_ethusdt_15m_hurst_variance_regime_3_96_0_16_1_8_lo` | ETHUSDT | 15m | long_only | -98.7% | -82.7% | 98.7% | -6.52 | -7.42 | -4.64 | -62.5% | 3,104 | 34.2% | 0.54 | -50.0% |
| `alpha_8861_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_lo_eod21` | ETHUSDT | 15m | long_only | -24.9% | -11.0% | 38.7% | -0.61 | -0.91 | 0.34 | +2.7% | 364 | 46.1% | 0.87 | -50.0% |
| `alpha_8862_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -31.5% | -11.8% | 49.2% | -0.55 | -1.12 | 0.78 | +12.6% | 301 | 38.5% | 0.86 | -32.9% |
| `alpha_8863_ethusdt_30m_gp_ema20_sub_gt05_eff_32_wi_0_45_so_eod21` | ETHUSDT | 30m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_8864_ethusdt_5m_kalman_efficiency_trend_18_3_0_55_3_30_ls` | ETHUSDT | 5m | long_short | -73.5% | -59.3% | 78.7% | -1.85 | -2.27 | -0.87 | -18.8% | 1,616 | 29.3% | 0.83 | -40.2% |
| `alpha_8865_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 5m | long_short | -54.1% | -41.0% | 54.3% | -3.05 | -2.76 | -4.00 | -22.1% | 509 | 42.6% | 0.62 | -40.2% |
| `alpha_8866_ethusdt_4h_gp_ema20_min2_sub_ret_4_vol_0_45_so` | ETHUSDT | 4h | short_only | -20.5% | -4.5% | 52.3% | -0.10 | 0.20 | -0.90 | -25.4% | 31 | 51.6% | 0.85 | -63.7% |
| `alpha_8867_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t` | ETHUSDT | 15m | long_short | -82.0% | -50.2% | 84.0% | -1.35 | -1.00 | -2.52 | -49.6% | 3,200 | 33.1% | 0.89 | -50.0% |
| `alpha_8868_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_l` | ETHUSDT | 5m | long_short | -99.9% | -99.1% | 99.9% | -7.21 | -7.28 | -7.04 | -87.0% | 6,328 | 26.2% | 0.67 | -40.2% |
| `alpha_8869_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 15m | short_only | -68.9% | -37.8% | 74.0% | -1.48 | -1.62 | -1.10 | -18.6% | 420 | 59.0% | 0.72 | -50.0% |
| `alpha_8870_ethusdt_15m_kalman_efficiency_trend_12_8_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -55.8% | -28.2% | 63.5% | -0.56 | -0.31 | -1.23 | -33.4% | 1,072 | 30.5% | 0.91 | -50.0% |
| `alpha_8871_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me` | ETHUSDT | 5m | long_only | -57.9% | -44.4% | 61.9% | -2.37 | -2.23 | -2.76 | -23.8% | 955 | 57.0% | 0.74 | -40.2% |
| `alpha_8872_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 1h | short_only | -67.0% | -24.2% | 69.5% | -1.20 | -1.41 | -0.63 | -15.0% | 514 | 50.2% | 0.73 | +22.0% |
| `alpha_8873_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +3.7% | +1.2% | 4.9% | 0.40 | 0.10 | 1.16 | +3.1% | 12 | 58.3% | 1.89 | -32.9% |
| `alpha_8874_ethusdt_1d_gp_ema20_min2_ema8_fundz_9_0_35_so` | ETHUSDT | 1d | short_only | -100.0% | -100.0% | 100.0% | -0.00 | 0.30 | -2.04 | -100.0% | 18 | 50.0% | 0.52 | +142.8% |
| `alpha_8875_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1` | ETHUSDT | 5m | long_short | -5.2% | -3.6% | 36.0% | 0.07 | 0.01 | 0.25 | +1.4% | 537 | 33.0% | 1.01 | -40.2% |
| `alpha_8876_ethusdt_5m_hurst_variance_regime_3_36_0_12_1_6_lo` | ETHUSDT | 5m | long_only | -100.0% | -99.8% | 100.0% | -18.72 | -18.52 | -19.23 | -95.2% | 9,769 | 32.3% | 0.45 | -40.2% |
| `alpha_8877_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | ETHUSDT | 5m | short_only | -17.3% | -12.1% | 20.2% | -1.39 | -1.22 | -1.82 | -6.8% | 332 | 51.8% | 0.74 | -40.2% |
| `alpha_8878_ethusdt_15m_liquidity_sweep_reversal_60_0_28_16_ls` | ETHUSDT | 15m | long_short | -93.8% | -67.6% | 94.4% | -2.28 | -2.16 | -2.74 | -53.5% | 1,585 | 54.1% | 0.76 | -50.0% |
| `alpha_8879_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_ls_eod2` | ETHUSDT | 15m | long_short | -3.0% | -1.2% | 3.5% | -1.45 | -1.34 | -1.70 | -1.1% | 9 | 11.1% | 0.09 | -50.0% |
| `alpha_8880_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria` | ETHUSDT | 15m | long_only | -89.4% | -59.8% | 92.1% | -1.92 | -2.42 | -0.44 | -14.6% | 1,375 | 55.3% | 0.76 | -50.0% |
| `alpha_8881_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | long_only | -88.4% | -76.7% | 88.8% | -6.39 | -6.57 | -5.98 | -45.8% | 1,902 | 29.2% | 0.59 | -40.2% |
| `alpha_8882_ethusdt_1h_hurst_variance_regime_4_72_0_12_1_6_so` | ETHUSDT | 1h | short_only | -92.3% | -47.4% | 94.2% | -1.82 | -2.26 | -0.88 | -34.9% | 1,854 | 41.0% | 0.75 | +22.0% |
| `alpha_8883_ethusdt_15m_gp_ema20_min2_add_volr_8_32_0_35_so_eod20` | ETHUSDT | 15m | short_only | +2.8% | +1.1% | 4.3% | 0.44 | 0.91 | -0.11 | -0.3% | 25 | 60.0% | 1.45 | -50.0% |
| `alpha_8884_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 5m | long_short | -98.8% | -95.1% | 98.8% | -8.60 | -8.38 | -9.27 | -72.6% | 4,183 | 51.8% | 0.58 | -40.2% |
| `alpha_8885_ethusdt_5m_asia_range_breakout_0_7_20_0_8_ls_eod20` | ETHUSDT | 5m | long_short | -2.9% | -1.9% | 9.1% | -0.18 | -0.95 | 0.14 | +0.5% | 51 | 31.4% | 0.88 | -40.2% |
| `alpha_8886_nasdaq_30m_gp_ema20_min2_mul_ret_32_wi_0_35_so_eod20` | NASDAQ | 30m | short_only | -6.0% | -8.3% | 7.3% | -2.11 | -2.35 | -2.41 | -0.5% | 12 | 25.0% | 0.14 | +15.5% |
| `alpha_8887_nasdaq_4h_gp_ema20_min2_max2_ret_8_vo_0_45_so` | NASDAQ | 4h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8888_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | NASDAQ | 15m | short_only | -14.4% | -19.6% | 15.3% | -4.03 | -3.94 | -4.26 | -5.5% | 115 | 35.6% | 0.38 | +15.7% |
| `alpha_8889_nasdaq_1d_gp_ema20_min2_ret_16_sub_vo_0_35_so` | NASDAQ | 1d | short_only | +2.9% | +4.1% | 11.8% | 0.32 | -1.48 | 2.02 | +11.4% | 3 | 33.3% | 1.46 | +15.8% |
| `alpha_8890_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | NASDAQ | 5m | short_only | -27.3% | -36.1% | 28.4% | -4.09 | -4.76 | -3.28 | -9.5% | 197 | 21.3% | 0.51 | +15.5% |
| `alpha_8891_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 30m | short_only | -27.3% | -36.1% | 27.5% | -3.49 | -4.99 | -1.16 | -4.0% | 204 | 32.4% | 0.56 | +15.5% |
| `alpha_8892_nasdaq_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | NASDAQ | 15m | short_only | -56.0% | -68.4% | 56.2% | -8.45 | -10.30 | -6.15 | -20.9% | 654 | 19.9% | 0.40 | +15.7% |
| `alpha_8893_nasdaq_15m_kalman_efficiency_trend_28_3_0_4_3_30_ls` | NASDAQ | 15m | long_short | -20.2% | -27.2% | 28.6% | -1.72 | -3.05 | 0.59 | +2.2% | 269 | 28.6% | 0.77 | +15.7% |
| `alpha_8894_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | NASDAQ | 5m | long_short | -64.6% | -76.7% | 65.0% | -10.88 | -11.00 | -11.25 | -32.8% | 1,067 | 32.4% | 0.40 | +15.5% |
| `alpha_8895_nasdaq_1h_hurst_variance_regime_6_36_0_16_1_8_so` | NASDAQ | 1h | short_only | -27.1% | -35.8% | 28.3% | -3.69 | -3.79 | -3.68 | -11.1% | 283 | 32.5% | 0.54 | +15.5% |
| `alpha_8896_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | NASDAQ | 15m | short_only | -23.8% | -31.7% | 24.9% | -3.19 | -3.36 | -2.90 | -8.2% | 88 | 44.3% | 0.44 | +15.7% |
| `alpha_8897_nasdaq_5m_asymmetric_semivariance_24_0_22_momentum_ls` | NASDAQ | 5m | long_short | -96.3% | -99.0% | 96.3% | -18.31 | -22.28 | -13.48 | -61.4% | 3,098 | 18.5% | 0.37 | +15.5% |
| `alpha_8898_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 5m | long_only | -13.7% | -18.7% | 13.9% | -7.53 | -7.84 | -6.90 | -4.2% | 182 | 28.6% | 0.22 | +15.5% |
| `alpha_8899_nasdaq_15m_liquidity_sweep_reversal_40_0_38_16_lo` | NASDAQ | 15m | long_only | -24.0% | -32.1% | 25.7% | -2.85 | -2.17 | -4.05 | -14.3% | 220 | 42.7% | 0.57 | +15.7% |
| `alpha_8900_nasdaq_30m_gp_sub_ema20_ret_4_add_gt05_0_3_ls_eod22` | NASDAQ | 30m | long_short | -3.0% | -4.3% | 5.1% | -0.80 | 0.45 | -3.10 | -4.0% | 64 | 34.4% | 0.76 | +15.5% |
| `alpha_8901_nasdaq_1h_gp_ema20_min2_sub_ret_32_vo_0_35_so` | NASDAQ | 1h | short_only | -8.6% | -11.9% | 22.2% | -0.43 | -2.28 | 2.19 | +14.4% | 78 | 34.6% | 0.85 | +15.5% |
| `alpha_8902_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | NASDAQ | 5m | long_only | -52.1% | -64.4% | 52.1% | -14.62 | -15.04 | -13.98 | -21.1% | 625 | 19.8% | 0.25 | +15.5% |
| `alpha_8903_nasdaq_30m_kalman_efficiency_trend_40_8_0_55_3_30_lo` | NASDAQ | 30m | long_only | -8.5% | -11.7% | 17.6% | -0.91 | -0.81 | -1.12 | -3.8% | 68 | 35.3% | 0.76 | +15.5% |
| `alpha_8904_nasdaq_15m_comp_kalman_eff_intraday_s_filter_ls_eod21` | NASDAQ | 15m | long_short | -33.5% | -43.6% | 34.6% | -5.34 | -9.13 | -1.34 | -4.4% | 330 | 23.0% | 0.47 | +15.7% |
| `alpha_8905_nasdaq_5m_comp_heiken_ma_donchian_b_filter_so` | NASDAQ | 5m | short_only | -69.9% | -81.5% | 69.9% | -10.90 | -12.98 | -7.61 | -26.2% | 1,081 | 19.9% | 0.39 | +15.5% |
| `alpha_8906_nasdaq_5m_asia_range_breakout_0_7_20_0_8_so_eod20` | NASDAQ | 5m | short_only | -16.6% | -22.5% | 18.5% | -2.85 | -3.01 | -2.52 | -4.9% | 97 | 27.8% | 0.49 | +15.5% |
| `alpha_8907_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 15m | long_short | -54.0% | -66.4% | 55.8% | -7.18 | -9.71 | -3.45 | -13.2% | 688 | 27.0% | 0.49 | +15.7% |
| `alpha_8908_nasdaq_15m_gp_ema20_min2_ema20_wick_4_0_5_lo_eod0` | NASDAQ | 15m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8909_nasdaq_30m_hurst_variance_regime_8_36_0_16_1_8_lo` | NASDAQ | 30m | long_only | -38.7% | -49.7% | 41.1% | -5.26 | -4.14 | -7.54 | -21.3% | 470 | 36.4% | 0.53 | +15.5% |
| `alpha_8910_nasdaq_30m_gp_ema20_gt05_wick_12_0_3_ls_eod22` | NASDAQ | 30m | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8911_nasdaq_5m_liquidity_sweep_reversal_24_0_28_10_so` | NASDAQ | 5m | short_only | -70.7% | -82.2% | 71.1% | -14.10 | -17.61 | -9.53 | -27.5% | 1,277 | 25.5% | 0.30 | +15.5% |
| `alpha_8912_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_so_eod21` | NASDAQ | 5m | short_only | -7.8% | -10.8% | 8.2% | -4.31 | -6.08 | -0.88 | -0.6% | 62 | 17.7% | 0.20 | +15.5% |
| `alpha_8913_nasdaq_15m_asymmetric_semivariance_36_0_32_contrarian` | NASDAQ | 15m | long_short | -38.6% | -49.6% | 39.5% | -3.34 | -3.43 | -3.28 | -16.1% | 596 | 46.5% | 0.67 | +15.7% |
| `alpha_8914_nasdaq_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre` | NASDAQ | 5m | long_short | -98.1% | -99.6% | 98.1% | -31.49 | -33.97 | -28.20 | -71.8% | 3,710 | 17.7% | 0.26 | +15.5% |
| `alpha_8915_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | -1.2% | -1.7% | 3.2% | -0.54 | -0.83 | -0.00 | -0.0% | 34 | 47.1% | 0.86 | +15.5% |
| `alpha_8916_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | NASDAQ | 15m | long_only | -16.7% | -22.6% | 17.6% | -2.84 | -2.15 | -4.04 | -10.4% | 113 | 43.4% | 0.52 | +15.7% |
| `alpha_8917_nasdaq_30m_gp_ema20_min2_min2_ret_16_r_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8918_nasdaq_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24_f` | NASDAQ | 5m | short_only | -4.6% | -6.4% | 4.6% | -3.74 | -2.95 | -5.20 | -2.5% | 31 | 22.6% | 0.17 | +15.5% |
| `alpha_8919_nasdaq_5m_kalman_efficiency_trend_18_5_0_25_3_30_ls` | NASDAQ | 5m | long_short | -83.4% | -92.0% | 83.7% | -11.70 | -14.42 | -7.88 | -36.8% | 1,580 | 20.5% | 0.44 | +15.5% |
| `alpha_8920_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21` | NASDAQ | 15m | long_short | -13.8% | -18.9% | 15.8% | -2.56 | -4.50 | -0.94 | -2.5% | 187 | 33.7% | 0.59 | +15.7% |
| `alpha_8921_nasdaq_4h_gp_ema20_min2_gt10_volr_8_3_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8922_nasdaq_30m_gp_ema20_min2_max2_wick_1_w_0_45_so_eod21` | NASDAQ | 30m | short_only | -9.6% | -13.2% | 11.4% | -2.68 | -6.06 | 0.38 | +0.6% | 46 | 17.4% | 0.38 | +15.5% |
| `alpha_8923_nasdaq_15m_hurst_variance_regime_3_96_0_12_1_6_ls` | NASDAQ | 15m | long_short | -91.8% | -97.0% | 91.9% | -18.61 | -20.03 | -16.53 | -54.6% | 2,654 | 21.5% | 0.32 | +15.7% |
| `alpha_8924_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l` | NASDAQ | 5m | long_only | -18.0% | -24.3% | 18.6% | -4.18 | -3.11 | -6.08 | -11.4% | 138 | 39.9% | 0.38 | +15.5% |
| `alpha_8925_nasdaq_1d_gp_ema20_min2_eff_8_gt05_vo_0_3_ls` | NASDAQ | 1d | long_short | +4.3% | +6.1% | 4.9% | 0.64 | 0.00 | 1.16 | +4.3% | 1 | 100.0% | 999.00 | +15.8% |
| `alpha_8926_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | NASDAQ | 15m | long_short | -69.8% | -81.4% | 70.2% | -9.22 | -10.10 | -7.83 | -30.2% | 975 | 22.9% | 0.43 | +15.7% |
| `alpha_8927_nasdaq_5m_comp_hurst_vari_vwap_volum_dip_in_so` | NASDAQ | 5m | short_only | -38.1% | -49.0% | 38.3% | -8.07 | -10.09 | -5.16 | -10.9% | 560 | 27.1% | 0.36 | +15.5% |
| `alpha_8928_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | NASDAQ | 15m | long_short | -13.6% | -18.6% | 15.5% | -4.48 | -5.51 | -2.56 | -2.8% | 97 | 34.0% | 0.36 | +15.7% |
| `alpha_8929_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 30m | long_only | -20.3% | -27.3% | 26.1% | -2.75 | -3.44 | -1.78 | -5.5% | 200 | 31.0% | 0.62 | +15.5% |
| `alpha_8930_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_l` | NASDAQ | 5m | long_only | -16.6% | -22.4% | 24.8% | -2.05 | -4.49 | 1.04 | +3.4% | 222 | 27.5% | 0.73 | +15.5% |
| `alpha_8931_nasdaq_1h_hurst_variance_regime_6_36_0_2_2_0_so` | NASDAQ | 1h | short_only | -25.1% | -33.4% | 26.4% | -3.92 | -4.45 | -3.29 | -8.9% | 254 | 34.2% | 0.52 | +15.5% |
| `alpha_8932_nasdaq_30m_gp_ema20_min2_gt05_eff_16_w_0_35_so_eod20` | NASDAQ | 30m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8933_nasdaq_15m_liquidity_sweep_reversal_60_0_28_6_lo` | NASDAQ | 15m | long_only | -21.8% | -29.2% | 23.7% | -3.26 | -3.01 | -3.92 | -11.6% | 288 | 39.6% | 0.56 | +15.7% |
| `alpha_8934_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea` | NASDAQ | 5m | long_only | -56.4% | -68.9% | 56.8% | -9.19 | -8.67 | -10.68 | -30.5% | 756 | 34.7% | 0.33 | +15.5% |
| `alpha_8935_nasdaq_5m_asymmetric_semivariance_24_0_22_momentum_so` | NASDAQ | 5m | short_only | -80.4% | -89.8% | 80.6% | -11.99 | -15.34 | -8.07 | -35.7% | 1,350 | 20.4% | 0.37 | +15.5% |
| `alpha_8936_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 5m | short_only | -13.6% | -18.6% | 13.8% | -7.20 | -8.79 | -3.80 | -2.4% | 198 | 26.8% | 0.26 | +15.5% |
| `alpha_8937_nasdaq_15m_kalman_efficiency_trend_28_3_0_55_3_30_ls` | NASDAQ | 15m | long_short | -8.8% | -12.2% | 18.6% | -0.75 | -1.16 | -0.07 | -0.6% | 198 | 32.3% | 0.87 | +15.7% |
| `alpha_8938_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_lo_eod21` | NASDAQ | 15m | long_only | -0.9% | -1.3% | 1.3% | -1.27 | -1.52 | 0.00 | +0.0% | 5 | 40.0% | 0.17 | +15.7% |
| `alpha_8939_nasdaq_5m_gp_ema20_min2_add_volr_12_4_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8940_nasdaq_5m_asia_range_breakout_0_7_20_0_0_ls_eod20` | NASDAQ | 5m | long_short | -16.3% | -22.1% | 20.6% | -1.29 | -1.73 | -0.74 | -4.3% | 248 | 37.5% | 0.82 | +15.5% |
| `alpha_8941_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | +3.1% | +4.4% | 2.9% | 0.93 | -0.40 | 2.70 | +3.9% | 33 | 60.6% | 1.41 | +15.5% |
| `alpha_8942_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | NASDAQ | 15m | long_short | -32.5% | -42.5% | 33.3% | -4.71 | -4.12 | -5.95 | -17.9% | 254 | 39.4% | 0.48 | +15.7% |
| `alpha_8943_nasdaq_15m_asymmetric_semivariance_36_0_42_contrarian` | NASDAQ | 15m | long_short | -35.0% | -45.4% | 36.9% | -3.36 | -3.77 | -2.91 | -13.6% | 480 | 44.8% | 0.64 | +15.7% |
| `alpha_8944_nasdaq_30m_gp_ema20_ema8_max2_fundz_42_0_45_so_eod21` | NASDAQ | 30m | short_only | -0.7% | -0.9% | 1.0% | -1.83 | 0.00 | -3.38 | -0.7% | 4 | 0.0% | 0.00 | +15.5% |
| `alpha_8945_nasdaq_30m_hurst_variance_regime_8_36_0_2_2_0_lo` | NASDAQ | 30m | long_only | -39.8% | -51.0% | 42.5% | -5.39 | -4.74 | -6.76 | -21.2% | 417 | 31.6% | 0.48 | +15.5% |
| `alpha_8946_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | NASDAQ | 5m | long_only | -46.2% | -58.2% | 46.3% | -12.68 | -13.62 | -11.32 | -18.0% | 521 | 16.9% | 0.26 | +15.5% |
| `alpha_8947_nasdaq_5m_liquidity_sweep_reversal_24_0_28_16_so` | NASDAQ | 5m | short_only | -66.5% | -78.5% | 66.8% | -10.79 | -13.80 | -7.20 | -25.3% | 1,076 | 29.5% | 0.37 | +15.5% |
| `alpha_8948_nasdaq_15m_gp_ema20_min2_gt05_wick_4_v_0_35_so_eod20` | NASDAQ | 15m | short_only | -9.4% | -13.0% | 10.1% | -3.22 | -3.37 | -2.96 | -3.0% | 62 | 27.4% | 0.32 | +15.7% |
| `alpha_8949_nasdaq_1h_gp_ema20_min2_ema20_vsurge_0_3_ls` | NASDAQ | 1h | long_short | -13.4% | -18.2% | 14.4% | -2.19 | -3.80 | -0.44 | -1.4% | 69 | 33.3% | 0.50 | +15.5% |
| `alpha_8950_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa` | NASDAQ | 5m | long_short | -34.3% | -44.6% | 36.2% | -3.74 | -4.24 | -3.19 | -13.1% | 162 | 53.1% | 0.49 | +15.5% |
| `alpha_8951_nasdaq_5m_kalman_efficiency_trend_28_5_0_25_3_30_so` | NASDAQ | 5m | short_only | -51.4% | -63.7% | 51.7% | -6.32 | -10.16 | -1.84 | -8.6% | 560 | 20.2% | 0.47 | +15.5% |
| `alpha_8952_nasdaq_30m_gp_min2_diff4_min2_eff_8_vo_0_5_lo_eod0` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8953_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 15m | long_short | -30.5% | -40.0% | 31.9% | -5.68 | -6.93 | -3.59 | -7.9% | 333 | 28.8% | 0.46 | +15.7% |
| `alpha_8954_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre` | NASDAQ | 5m | short_only | -74.6% | -85.4% | 74.7% | -15.86 | -19.52 | -10.89 | -30.1% | 1,301 | 19.7% | 0.32 | +15.5% |
| `alpha_8955_nasdaq_4h_gp_ema20_min2_gt05_volr_8_3_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8956_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_lo_eod21` | NASDAQ | 15m | long_only | -9.7% | -13.3% | 14.1% | -2.07 | -4.98 | 0.18 | +0.3% | 113 | 30.1% | 0.55 | +15.7% |
| `alpha_8957_nasdaq_5m_comp_heiken_ma_donchian_b_filter_lo` | NASDAQ | 5m | long_only | -69.8% | -81.4% | 70.9% | -11.00 | -12.14 | -8.95 | -28.4% | 1,165 | 20.8% | 0.40 | +15.5% |
| `alpha_8958_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | NASDAQ | 5m | long_short | -21.8% | -29.2% | 26.7% | -2.60 | -4.25 | -0.50 | -2.2% | 256 | 28.5% | 0.69 | +15.5% |
| `alpha_8959_nasdaq_1h_hurst_variance_regime_6_48_0_12_1_6_so` | NASDAQ | 1h | short_only | -32.0% | -41.8% | 32.2% | -4.03 | -4.36 | -3.80 | -13.4% | 310 | 35.5% | 0.51 | +15.5% |
| `alpha_8960_nasdaq_15m_gp_ema20_min2_max2_ret_32_w_0_35_so_eod20` | NASDAQ | 15m | short_only | -17.1% | -23.2% | 17.5% | -2.67 | -3.20 | -2.32 | -6.8% | 162 | 32.1% | 0.57 | +15.7% |
| `alpha_8961_nasdaq_1d_gp_ema20_min2_ret_32_ret_8_0_3_ls` | NASDAQ | 1d | long_short | -7.7% | -10.7% | 15.4% | -0.48 | -1.09 | -0.01 | -1.0% | 5 | 20.0% | 0.34 | +15.8% |
| `alpha_8962_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l` | NASDAQ | 5m | long_short | -32.1% | -41.9% | 32.5% | -7.12 | -6.61 | -8.43 | -16.0% | 305 | 31.8% | 0.35 | +15.5% |
| `alpha_8963_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 30m | long_only | -11.1% | -15.3% | 14.8% | -2.43 | -3.49 | -0.24 | -0.4% | 129 | 33.3% | 0.60 | +15.5% |
| `alpha_8964_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | NASDAQ | 5m | long_only | -39.5% | -50.6% | 40.6% | -5.89 | -5.41 | -7.04 | -20.9% | 485 | 37.3% | 0.43 | +15.5% |
| `alpha_8965_nasdaq_15m_liquidity_sweep_reversal_60_0_28_10_lo` | NASDAQ | 15m | long_only | -17.9% | -24.2% | 21.9% | -2.24 | -2.15 | -2.56 | -8.9% | 241 | 39.4% | 0.66 | +15.7% |
| `alpha_8966_xauusd_15m_comp_kalman_eff_intraday_s_filter_lo_eod21` | XAUUSD | 15m | long_only | -32.4% | -14.7% | 32.9% | -2.89 | -3.00 | -2.69 | -11.2% | 535 | 34.2% | 0.58 | +52.6% |
| `alpha_8967_xauusd_1d_kalman_efficiency_trend_40_8_0_4_3_30_so` | XAUUSD | 1d | short_only | -3.5% | -0.6% | 26.1% | -0.02 | -0.75 | 0.80 | +19.3% | 9 | 33.3% | 0.91 | +89.9% |
| `alpha_8968_xauusd_30m_gp_ema20_min2_neg_ret_32_su_0_3_ls_eod22` | XAUUSD | 30m | long_short | -53.1% | -22.2% | 60.8% | -1.54 | -1.92 | -0.74 | -11.7% | 768 | 45.2% | 0.71 | +78.6% |
| `alpha_8969_xauusd_4h_gp_ema20_min2_sub_ret_8_ret_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +98.3% |
| `alpha_8970_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | XAUUSD | 5m | long_only | -10.1% | -6.9% | 11.4% | -1.58 | -1.42 | -2.40 | -3.1% | 451 | 45.7% | 0.70 | +8.2% |
| `alpha_8971_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti` | XAUUSD | 1d | long_only | +2.5% | +0.4% | 2.2% | 0.27 | 0.65 | 0.08 | +0.3% | 3 | 66.7% | 10.11 | +89.9% |
| `alpha_8972_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | XAUUSD | 15m | short_only | +1.5% | +0.6% | 12.4% | 0.15 | -0.60 | 1.79 | +6.8% | 373 | 49.1% | 1.03 | +52.6% |
| `alpha_8973_xauusd_1h_comp_heiken_ma_vwap_volum_filter_ls` | XAUUSD | 1h | long_short | -59.6% | -20.3% | 59.9% | -1.71 | -3.00 | -0.17 | -5.2% | 1,521 | 35.9% | 0.77 | +98.8% |
| `alpha_8974_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | XAUUSD | 5m | long_only | -27.3% | -19.4% | 29.3% | -3.03 | -3.07 | -2.94 | -8.9% | 745 | 27.8% | 0.64 | +8.2% |
| `alpha_8975_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_l` | XAUUSD | 30m | long_only | +33.5% | +10.1% | 26.3% | 0.77 | 1.09 | 0.30 | +3.3% | 871 | 36.9% | 1.17 | +78.6% |
| `alpha_8976_xauusd_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_s` | XAUUSD | 5m | short_only | -12.4% | -8.6% | 16.9% | -0.65 | -0.08 | -2.24 | -10.6% | 431 | 26.4% | 0.89 | +8.2% |
| `alpha_8977_xauusd_4h_kalman_efficiency_trend_40_3_0_55_3_30_ls` | XAUUSD | 4h | long_short | +39.1% | +6.8% | 14.1% | 0.59 | 0.37 | 0.94 | +25.3% | 58 | 41.4% | 1.79 | +98.3% |
| `alpha_8978_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_short | -22.9% | -10.0% | 24.3% | -1.75 | -1.28 | -2.93 | -11.7% | 339 | 44.0% | 0.64 | +52.6% |
| `alpha_8979_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 4h | short_only | -14.2% | -3.0% | 27.7% | -0.33 | -0.34 | -0.38 | -7.8% | 183 | 43.2% | 0.85 | +98.3% |
| `alpha_8980_xauusd_30m_gp_ema20_min2_mul_wick_1_wi_0_5_lo_eod0` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +78.6% |
| `alpha_8981_xauusd_5m_gp_ema20_min2_max2_volr_12_0_5_lo` | XAUUSD | 5m | long_only | +0.5% | +0.3% | 4.0% | 0.14 | 0.16 | 0.07 | +0.1% | 46 | 37.0% | 1.08 | +8.2% |
| `alpha_8982_xauusd_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean` | XAUUSD | 5m | short_only | -32.4% | -23.3% | 33.3% | -2.71 | -3.23 | -1.31 | -5.0% | 624 | 53.5% | 0.61 | +8.2% |
| `alpha_8983_xauusd_1d_hurst_variance_regime_3_96_0_16_1_8_so` | XAUUSD | 1d | short_only | -25.8% | -4.9% | 26.9% | -0.84 | -0.58 | -1.34 | -14.9% | 41 | 29.3% | 0.29 | +89.9% |
| `alpha_8984_xauusd_15m_asia_range_breakout_0_7_20_0_0_ls_eod20` | XAUUSD | 15m | long_short | +8.3% | +3.3% | 15.3% | 0.31 | -0.14 | 1.28 | +13.4% | 776 | 44.5% | 1.06 | +52.6% |
| `alpha_8985_xauusd_30m_kalman_efficiency_trend_12_8_0_25_3_30_ls` | XAUUSD | 30m | long_short | -28.3% | -10.5% | 36.0% | -0.44 | -0.60 | -0.24 | -8.5% | 1,151 | 29.4% | 0.93 | +78.6% |
| `alpha_8986_xauusd_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | XAUUSD | 15m | long_only | -47.0% | -22.7% | 47.4% | -2.84 | -3.12 | -2.25 | -15.2% | 1,577 | 31.4% | 0.72 | +52.6% |
| `alpha_8987_xauusd_4h_comp_hurst_vari_liquidity_dip_in_lo` | XAUUSD | 4h | long_only | -7.9% | -1.6% | 17.4% | -0.16 | -0.10 | -0.26 | -5.0% | 140 | 51.4% | 0.91 | +98.3% |
| `alpha_8988_xauusd_5m_comp_kalman_eff_intraday_s_filter_ls_eod21` | XAUUSD | 5m | long_short | -31.4% | -22.5% | 32.4% | -2.88 | -2.99 | -2.63 | -9.5% | 1,154 | 31.3% | 0.73 | +8.2% |
| `alpha_8989_xauusd_30m_liquidity_sweep_reversal_16_0_38_6_so` | XAUUSD | 30m | short_only | -43.7% | -17.4% | 46.8% | -2.08 | -2.71 | -1.13 | -11.4% | 1,219 | 44.7% | 0.73 | +78.6% |
| `alpha_8990_xauusd_30m_gp_ema20_min2_ltm05_volr_12_0_35_so_eod20` | XAUUSD | 30m | short_only | -34.9% | -13.3% | 36.5% | -2.07 | -2.90 | -0.91 | -7.3% | 360 | 38.6% | 0.56 | +78.6% |
| `alpha_8991_xauusd_15m_gp_ema20_min2_ret_16_sub_vo_0_3_ls` | XAUUSD | 15m | long_short | -65.1% | -34.8% | 67.1% | -2.07 | -2.76 | -0.74 | -13.0% | 1,032 | 36.2% | 0.70 | +52.6% |
| `alpha_8992_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l` | XAUUSD | 5m | long_only | -17.2% | -12.0% | 18.7% | -2.58 | -2.04 | -3.82 | -8.2% | 238 | 42.9% | 0.52 | +8.2% |
| `alpha_8993_xauusd_1h_kalman_efficiency_trend_12_8_0_55_3_30_lo` | XAUUSD | 1h | long_only | +6.5% | +1.6% | 22.6% | 0.18 | 0.25 | 0.07 | -0.2% | 289 | 36.7% | 1.08 | +98.8% |
| `alpha_8994_xauusd_15m_gp_ema20_min2_mul_ret_16_re_0_3_ls_eod22` | XAUUSD | 15m | long_short | -9.9% | -4.1% | 10.2% | -2.64 | -2.92 | -1.99 | -2.3% | 118 | 27.1% | 0.30 | +52.6% |
| `alpha_8995_xauusd_1d_comp_heiken_ma_ibs_revers_dip_in_so` | XAUUSD | 1d | short_only | -13.0% | -2.3% | 22.8% | -0.30 | -0.74 | 0.13 | +1.4% | 87 | 51.7% | 0.78 | +89.9% |
| `alpha_8996_xauusd_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre` | XAUUSD | 5m | long_only | -68.7% | -54.4% | 68.9% | -7.66 | -7.47 | -8.12 | -31.7% | 2,586 | 28.0% | 0.56 | +8.2% |
| `alpha_8997_xauusd_4h_hurst_variance_regime_8_48_0_2_2_0_lo` | XAUUSD | 4h | long_only | -22.4% | -4.9% | 27.5% | -0.56 | -0.46 | -0.74 | -13.1% | 331 | 39.9% | 0.80 | +98.3% |
| `alpha_8998_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | short_only | -15.7% | -6.7% | 16.0% | -1.85 | -1.84 | -1.90 | -5.0% | 190 | 43.7% | 0.54 | +52.6% |
| `alpha_8999_xauusd_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt` | XAUUSD | 30m | long_short | -2.7% | -0.9% | 9.5% | -0.25 | 1.10 | -1.53 | -7.1% | 112 | 53.6% | 0.88 | +78.6% |
| `alpha_9000_xauusd_5m_asia_range_breakout_0_7_20_0_0_ls_eod20` | XAUUSD | 5m | long_short | +16.9% | +11.1% | 10.9% | 0.75 | 0.62 | 1.08 | +7.0% | 480 | 46.9% | 1.13 | +8.2% |
| `alpha_9001_xauusd_1h_gp_sub_ema20_ret_4_min2_gt0_0_5_lo` | XAUUSD | 1h | long_only | +0.7% | +0.2% | 3.8% | 0.10 | 0.16 | 0.11 | +0.4% | 9 | 55.6% | 1.21 | +98.8% |
| `alpha_9002_xauusd_30m_gp_ema20_min2_mul_ret_16_re_0_3_ls_eod22` | XAUUSD | 30m | long_short | -12.0% | -4.1% | 17.4% | -0.74 | -1.67 | 0.36 | +2.3% | 295 | 43.4% | 0.78 | +78.6% |
| `alpha_9003_xauusd_30m_comp_asymmetric_ibs_revers_dip_in_ls` | XAUUSD | 30m | long_short | -55.9% | -23.8% | 58.9% | -1.85 | -1.35 | -2.70 | -37.9% | 4,508 | 48.0% | 0.82 | +78.6% |
| `alpha_9004_xauusd_15m_comp_kalman_eff_liquidity_dip_in_lo_eod21` | XAUUSD | 15m | long_only | -19.6% | -8.5% | 21.9% | -1.45 | -1.23 | -2.20 | -7.6% | 349 | 44.1% | 0.69 | +52.6% |
| `alpha_9005_xauusd_1d_gp_sub_ema20_neg_ret_8_min2_0_3_ls` | XAUUSD | 1d | long_short | +7.5% | +1.2% | 26.4% | 0.15 | 0.32 | 0.09 | -0.7% | 26 | 65.4% | 1.24 | +89.9% |
| `alpha_9006_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | XAUUSD | 5m | short_only | -7.1% | -4.9% | 8.9% | -1.73 | -2.37 | 0.59 | +0.5% | 131 | 47.3% | 0.61 | +8.2% |
| `alpha_9007_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_s` | XAUUSD | 30m | short_only | -55.9% | -23.8% | 61.0% | -1.72 | -3.62 | 0.47 | +7.2% | 826 | 29.1% | 0.67 | +78.6% |
| `alpha_9008_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | XAUUSD | 15m | long_only | -23.9% | -10.5% | 25.4% | -1.78 | -1.22 | -2.71 | -15.3% | 293 | 43.7% | 0.61 | +52.6% |
| `alpha_9009_xauusd_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -1.7% | -0.3% | 17.8% | -0.03 | -0.30 | 0.21 | +2.4% | 120 | 44.2% | 0.99 | +98.3% |
| `alpha_9010_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 15m | short_only | -35.3% | -16.2% | 40.2% | -0.96 | -0.62 | -2.06 | -19.2% | 367 | 48.2% | 0.80 | -50.0% |
| `alpha_9011_ethusdt_4h_gp_ema20_min2_ltm05_wick_12_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -63.7% |
| `alpha_9012_ethusdt_30m_gp_ema20_min2_mul_eff_16_vs_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_9013_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus` | ETHUSDT | 30m | short_only | -57.8% | -24.9% | 60.9% | -0.86 | -0.48 | -1.77 | -38.3% | 886 | 38.7% | 0.86 | -32.9% |
| `alpha_9014_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | ETHUSDT | 5m | long_only | -24.4% | -17.3% | 27.7% | -1.93 | -1.34 | -3.15 | -13.9% | 312 | 52.2% | 0.67 | -40.2% |
| `alpha_9015_ethusdt_15m_kalman_efficiency_trend_12_8_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -37.1% | -17.2% | 54.8% | -0.26 | -0.19 | -0.46 | -16.2% | 923 | 30.4% | 0.95 | -50.0% |
| `alpha_9016_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | ETHUSDT | 5m | short_only | +4.8% | +3.3% | 24.7% | 0.25 | 0.29 | 0.13 | +0.2% | 388 | 37.1% | 1.04 | -40.2% |
| `alpha_9017_ethusdt_1d_gp_ema20_min2_sub_ret_4_wic_0_3_ls` | ETHUSDT | 1d | long_short | -46.3% | -9.9% | 72.9% | 0.02 | -0.05 | 0.22 | -0.7% | 36 | 52.8% | 0.99 | +142.8% |
| `alpha_9018_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21` | ETHUSDT | 15m | long_short | -64.9% | -34.7% | 66.8% | -1.63 | -1.83 | -1.03 | -13.2% | 691 | 44.4% | 0.76 | -50.0% |
| `alpha_9019_ethusdt_5m_asymmetric_semivariance_24_0_32_momentum_s` | ETHUSDT | 5m | short_only | -95.8% | -88.4% | 96.0% | -5.09 | -5.58 | -3.90 | -50.0% | 2,432 | 28.3% | 0.67 | -40.2% |
| `alpha_9020_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | long_only | -81.1% | -67.6% | 81.9% | -4.69 | -4.82 | -4.41 | -39.7% | 1,623 | 26.4% | 0.65 | -40.2% |
| `alpha_9021_ethusdt_1h_gp_ema20_min2_fundz_21_max2_0_3_ls` | ETHUSDT | 1h | long_short | -81.3% | -34.3% | 88.6% | -0.57 | -1.21 | 0.79 | +39.8% | 474 | 46.0% | 0.86 | +22.0% |
| `alpha_9022_ethusdt_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_t` | ETHUSDT | 15m | long_short | -57.5% | -29.4% | 66.4% | -0.62 | -0.23 | -1.95 | -39.3% | 2,190 | 35.5% | 0.94 | -50.0% |
| `alpha_9023_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_thrus` | ETHUSDT | 15m | long_only | -84.3% | -52.8% | 85.3% | -2.69 | -2.48 | -3.32 | -44.5% | 1,773 | 34.8% | 0.73 | -50.0% |
| `alpha_9024_ethusdt_30m_gp_ema20_min2_sub_volr_12_4_0_35_so_eod20` | ETHUSDT | 30m | short_only | -85.7% | -47.6% | 87.8% | -0.82 | -0.95 | -0.48 | -29.0% | 1,351 | 51.5% | 0.89 | -32.9% |
| `alpha_9025_ethusdt_5m_kalman_efficiency_trend_18_5_0_25_3_30_ls` | ETHUSDT | 5m | long_short | -94.5% | -85.9% | 95.9% | -3.19 | -3.48 | -2.48 | -47.9% | 3,038 | 25.7% | 0.78 | -40.2% |
| `alpha_9026_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me` | ETHUSDT | 5m | short_only | -74.7% | -60.6% | 75.6% | -3.67 | -3.92 | -3.05 | -26.8% | 946 | 51.2% | 0.59 | -40.2% |
| `alpha_9027_ethusdt_1h_hurst_variance_regime_4_72_0_16_1_8_so` | ETHUSDT | 1h | short_only | -87.8% | -40.9% | 90.1% | -1.63 | -2.08 | -0.68 | -26.9% | 1,456 | 39.3% | 0.74 | +22.0% |
| `alpha_9028_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 15m | long_only | -12.4% | -5.2% | 23.2% | -0.40 | -0.21 | -1.01 | -7.1% | 305 | 48.9% | 0.91 | -50.0% |
| `alpha_9029_ethusdt_5m_liquidity_sweep_reversal_40_0_28_16_so` | ETHUSDT | 5m | short_only | -83.0% | -69.9% | 84.6% | -3.45 | -3.73 | -2.80 | -35.1% | 1,724 | 49.6% | 0.70 | -40.2% |
| `alpha_9030_ethusdt_5m_asia_range_breakout_0_7_20_0_8_so_eod20` | ETHUSDT | 5m | short_only | -11.8% | -8.2% | 12.0% | -2.67 | -2.76 | -2.82 | -5.4% | 22 | 4.5% | 0.08 | -40.2% |
| `alpha_9031_ethusdt_30m_gp_ema20_min2_sub_ret_8_fun_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_9032_ethusdt_15m_asia_range_breakout_0_7_20_0_0_ls_eod20` | ETHUSDT | 15m | long_short | +98.5% | +32.1% | 43.6% | 0.85 | 1.22 | -0.32 | -11.2% | 822 | 46.1% | 1.15 | -50.0% |
| `alpha_9033_ethusdt_15m_asymmetric_semivariance_24_0_42_contraria` | ETHUSDT | 15m | long_only | -86.0% | -55.0% | 90.2% | -1.77 | -2.29 | -0.17 | -7.2% | 1,164 | 54.7% | 0.76 | -50.0% |
| `alpha_9034_ethusdt_30m_gp_ema20_add_mul_volr_12_48_0_3_ls_eod22` | ETHUSDT | 30m | long_short | +17.0% | +5.4% | 22.0% | 0.43 | -0.00 | 1.28 | +19.4% | 92 | 54.4% | 1.26 | -32.9% |
| `alpha_9035_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 1h | short_only | -69.3% | -25.6% | 72.6% | -1.01 | -1.16 | -0.64 | -20.1% | 439 | 51.9% | 0.75 | +22.0% |
| `alpha_9036_ethusdt_5m_comp_kalman_eff_intraday_s_filter_lo_eod21` | ETHUSDT | 5m | long_only | -67.0% | -52.8% | 67.9% | -4.19 | -3.87 | -4.99 | -31.2% | 1,132 | 30.7% | 0.65 | -40.2% |
| `alpha_9037_ethusdt_30m_hurst_variance_regime_4_48_0_12_1_6_ls` | ETHUSDT | 30m | long_short | -99.9% | -91.7% | 100.0% | -4.90 | -5.42 | -3.67 | -81.3% | 5,914 | 40.8% | 0.70 | -32.9% |
| `alpha_9038_ethusdt_15m_gp_ema20_min2_sub_ret_8_vsu_0_5_lo_eod0` | ETHUSDT | 15m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -50.0% |
| `alpha_9039_ethusdt_15m_liquidity_sweep_reversal_60_0_38_6_ls` | ETHUSDT | 15m | long_short | -96.0% | -72.8% | 96.0% | -3.88 | -3.97 | -3.71 | -53.3% | 1,899 | 47.3% | 0.64 | -50.0% |
| `alpha_9040_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | ETHUSDT | 5m | long_short | -74.1% | -59.9% | 77.0% | -2.22 | -2.84 | -0.49 | -9.2% | 466 | 61.6% | 0.69 | -40.2% |
| `alpha_9041_ethusdt_5m_gp_ema20_min2_add_ret_32_wi_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -40.2% |
| `alpha_9042_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | ETHUSDT | 5m | short_only | -17.8% | -12.5% | 19.6% | -1.75 | -0.83 | -4.28 | -11.9% | 183 | 41.0% | 0.63 | -40.2% |
| `alpha_9043_ethusdt_15m_hurst_variance_regime_3_96_0_2_2_0_lo` | ETHUSDT | 15m | long_only | -95.0% | -70.4% | 95.1% | -5.47 | -5.83 | -4.72 | -56.1% | 2,169 | 33.0% | 0.54 | -50.0% |
| `alpha_9044_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t` | ETHUSDT | 15m | long_only | -47.9% | -23.3% | 52.0% | -0.69 | -0.61 | -0.93 | -18.7% | 1,538 | 32.8% | 0.91 | -50.0% |
| `alpha_9045_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 5m | short_only | -90.7% | -80.0% | 90.9% | -8.55 | -8.32 | -9.30 | -49.4% | 2,142 | 41.7% | 0.48 | -40.2% |
| `alpha_9046_ethusdt_30m_gp_ema20_min2_min2_ret_32_w_0_45_so_eod21` | ETHUSDT | 30m | short_only | -23.8% | -8.6% | 38.2% | -0.07 | -0.07 | -0.07 | -7.6% | 820 | 42.2% | 0.99 | -32.9% |
| `alpha_9047_ethusdt_4h_gp_ema20_min2_max2_wick_12_0_45_so` | ETHUSDT | 4h | short_only | -5.7% | -1.2% | 18.9% | -0.08 | 0.11 | -0.57 | -7.6% | 5 | 60.0% | 0.51 | -63.7% |
| `alpha_9048_ethusdt_15m_comp_kalman_eff_intraday_s_filter_lo_eod2` | ETHUSDT | 15m | long_only | -46.6% | -22.5% | 48.9% | -1.25 | -1.32 | -1.08 | -14.3% | 721 | 35.5% | 0.81 | -50.0% |
| `alpha_9049_ethusdt_15m_kalman_efficiency_trend_12_8_0_55_3_30_lo` | ETHUSDT | 15m | long_only | -34.9% | -16.0% | 48.8% | -0.24 | -0.25 | -0.20 | -9.6% | 806 | 31.4% | 0.95 | -50.0% |
| `alpha_9050_ethusdt_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | ETHUSDT | 5m | long_short | -99.6% | -97.6% | 99.6% | -8.51 | -7.57 | -11.32 | -85.0% | 5,311 | 28.6% | 0.64 | -40.2% |
| `alpha_9051_ethusdt_5m_asymmetric_semivariance_24_0_32_momentum_l` | ETHUSDT | 5m | long_short | -99.7% | -97.9% | 99.7% | -6.10 | -6.13 | -6.03 | -82.3% | 5,147 | 27.1% | 0.69 | -40.2% |
| `alpha_9052_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | ETHUSDT | 15m | long_short | -59.6% | -30.8% | 66.3% | -1.07 | -1.19 | -0.70 | -12.0% | 653 | 52.1% | 0.82 | -50.0% |
| `alpha_9053_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus` | ETHUSDT | 30m | short_only | -43.3% | -17.2% | 50.0% | -0.40 | -0.23 | -0.81 | -25.1% | 733 | 39.7% | 0.93 | -32.9% |
| `alpha_9054_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1` | ETHUSDT | 5m | short_only | +32.8% | +21.2% | 22.3% | 0.90 | 1.06 | 0.47 | +3.3% | 346 | 35.5% | 1.18 | -40.2% |
| `alpha_9055_ethusdt_1d_gp_ema20_min2_mul_volr_12_4_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +142.8% |
| `alpha_9056_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | long_short | -31.6% | -14.3% | 45.7% | -0.69 | -0.20 | -2.18 | -23.9% | 541 | 49.0% | 0.88 | -50.0% |
| `alpha_9057_ethusdt_1h_hurst_variance_regime_4_72_0_2_2_0_so` | ETHUSDT | 1h | short_only | -76.1% | -30.1% | 80.6% | -1.35 | -1.81 | -0.46 | -17.3% | 1,133 | 38.9% | 0.77 | +22.0% |
| `alpha_9058_ethusdt_30m_gp_ema20_wick_1_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_9059_ethusdt_5m_kalman_efficiency_trend_18_5_0_4_3_30_ls` | ETHUSDT | 5m | long_short | -88.4% | -76.7% | 91.6% | -2.53 | -2.57 | -2.44 | -43.5% | 2,469 | 27.7% | 0.81 | -40.2% |
| `alpha_9060_ethusdt_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mea` | ETHUSDT | 5m | short_only | -56.9% | -43.5% | 59.8% | -2.05 | -2.24 | -1.69 | -20.9% | 467 | 58.9% | 0.63 | -40.2% |
| `alpha_9061_ethusdt_15m_liquidity_sweep_reversal_60_0_38_10_ls` | ETHUSDT | 15m | long_short | -94.6% | -69.3% | 94.6% | -2.99 | -3.20 | -2.44 | -44.7% | 1,640 | 49.7% | 0.70 | -50.0% |
| `alpha_9062_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | ETHUSDT | 5m | long_short | -37.5% | -27.3% | 39.8% | -2.34 | -1.78 | -3.60 | -19.7% | 644 | 52.0% | 0.70 | -40.2% |
| `alpha_9063_ethusdt_15m_asymmetric_semivariance_36_0_22_contraria` | ETHUSDT | 15m | long_only | -85.6% | -54.6% | 90.6% | -1.42 | -1.46 | -1.36 | -34.4% | 1,060 | 56.2% | 0.79 | -50.0% |
| `alpha_9064_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | long_only | -92.5% | -82.7% | 92.6% | -6.94 | -6.70 | -7.51 | -56.0% | 2,271 | 25.4% | 0.59 | -40.2% |
| `alpha_9065_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 1h | short_only | -51.9% | -16.7% | 57.3% | -1.03 | -1.54 | 0.41 | +5.9% | 271 | 48.7% | 0.66 | +22.0% |
| `alpha_9066_ethusdt_15m_comp_kalman_eff_intraday_s_filter_so_eod2` | ETHUSDT | 15m | short_only | -4.1% | -1.7% | 33.8% | 0.04 | -0.17 | 0.68 | +8.5% | 719 | 38.7% | 1.01 | -50.0% |
| `alpha_9067_ethusdt_30m_hurst_variance_regime_8_96_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -93.9% | -60.4% | 95.0% | -2.19 | -2.27 | -2.01 | -54.6% | 2,012 | 40.0% | 0.74 | -32.9% |
| `alpha_9068_ethusdt_30m_gp_ema20_add_ret_16_ret_32_0_3_ls_eod22` | ETHUSDT | 30m | long_short | -81.2% | -42.6% | 83.2% | -0.86 | -1.16 | -0.14 | -15.0% | 1,458 | 37.9% | 0.89 | -32.9% |
| `alpha_9069_ethusdt_5m_liquidity_sweep_reversal_40_0_38_6_so` | ETHUSDT | 5m | short_only | -85.6% | -73.1% | 85.7% | -6.52 | -7.04 | -5.28 | -36.5% | 2,033 | 41.1% | 0.55 | -40.2% |
| `alpha_9070_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 15m | long_only | -38.0% | -17.6% | 48.4% | -0.93 | -1.36 | 0.33 | +2.9% | 349 | 51.9% | 0.79 | -50.0% |
| `alpha_9071_ethusdt_15m_gp_ema20_min2_max2_ret_8_wi_0_3_ls` | ETHUSDT | 15m | long_short | +3.4% | +1.4% | 56.1% | 0.27 | 0.37 | -0.01 | -6.4% | 1,166 | 37.2% | 1.04 | -50.0% |
| `alpha_9072_ethusdt_5m_asia_range_breakout_0_7_20_1_2_so_eod20` | ETHUSDT | 5m | short_only | -3.4% | -2.3% | 11.4% | -0.13 | 0.46 | -2.09 | -8.5% | 55 | 34.5% | 0.93 | -40.2% |
| `alpha_9073_ethusdt_5m_hurst_variance_regime_3_36_0_16_1_8_lo` | ETHUSDT | 5m | long_only | -99.9% | -99.3% | 99.9% | -15.89 | -15.72 | -16.28 | -89.4% | 7,690 | 31.6% | 0.46 | -40.2% |
| `alpha_9074_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t` | ETHUSDT | 15m | short_only | -65.5% | -35.1% | 69.2% | -1.19 | -0.79 | -2.68 | -38.0% | 1,662 | 33.4% | 0.88 | -50.0% |
| `alpha_9075_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_9076_ethusdt_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 5m | long_short | -38.8% | -28.3% | 39.0% | -3.21 | -3.47 | -2.56 | -9.9% | 411 | 39.9% | 0.59 | -40.2% |
| `alpha_9077_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_thrus` | ETHUSDT | 15m | long_short | -88.1% | -57.9% | 89.4% | -2.56 | -2.65 | -2.40 | -37.6% | 2,405 | 37.3% | 0.79 | -50.0% |
| `alpha_9078_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 15m | short_only | -30.3% | -13.7% | 40.3% | -1.18 | -1.35 | -0.69 | -4.6% | 373 | 47.5% | 0.77 | -50.0% |
| `alpha_9079_ethusdt_5m_kalman_efficiency_trend_18_5_0_55_3_30_ls` | ETHUSDT | 5m | long_short | -87.4% | -75.4% | 89.9% | -2.63 | -2.71 | -2.42 | -41.8% | 2,078 | 27.9% | 0.79 | -40.2% |
| `alpha_9080_ethusdt_30m_gp_tanh_fundz_9_0_5_lo_eod0` | ETHUSDT | 30m | long_only | -57.4% | -24.7% | 63.0% | -0.86 | -0.61 | -1.57 | -31.3% | 1,353 | 47.2% | 0.88 | -32.9% |
| `alpha_9081_ethusdt_1h_gp_ema20_min2_ema8_ret_32_s_0_35_so` | ETHUSDT | 1h | short_only | +43.0% | +9.4% | 44.8% | 0.42 | 0.39 | 0.49 | +15.1% | 192 | 40.6% | 1.19 | +22.0% |
| `alpha_9082_ethusdt_5m_comp_kalman_eff_intraday_s_filter_ls_eod21` | ETHUSDT | 5m | long_short | -91.9% | -81.8% | 92.7% | -6.34 | -6.46 | -6.05 | -50.0% | 2,306 | 30.9% | 0.63 | -40.2% |
| `alpha_9083_ethusdt_5m_asymmetric_semivariance_24_0_42_momentum_l` | ETHUSDT | 5m | long_only | -85.2% | -72.6% | 88.3% | -3.15 | -2.92 | -3.69 | -49.6% | 2,102 | 30.0% | 0.75 | -40.2% |
| `alpha_9084_ethusdt_15m_gp_ema20_min2_min2_ret_8_vo_0_5_lo_eod0` | ETHUSDT | 15m | long_only | +8.0% | +3.2% | 1.8% | 0.65 | 0.00 | 1.19 | +8.0% | 2 | 100.0% | 999.00 | -50.0% |
| `alpha_9085_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus` | ETHUSDT | 30m | short_only | -30.7% | -11.5% | 47.9% | -0.48 | -0.85 | 0.54 | +7.8% | 515 | 39.8% | 0.90 | -32.9% |
| `alpha_9086_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | ETHUSDT | 5m | long_short | +11.8% | +7.9% | 33.4% | 0.39 | 0.13 | 1.06 | +13.6% | 498 | 35.1% | 1.06 | -40.2% |
| `alpha_9087_ethusdt_15m_kalman_efficiency_trend_18_3_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -2.3% | -0.9% | 47.4% | 0.16 | 0.19 | 0.10 | -2.0% | 707 | 33.4% | 1.03 | -50.0% |
| `alpha_9088_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 5m | long_only | -41.4% | -30.4% | 42.4% | -2.49 | -2.80 | -1.62 | -8.1% | 258 | 44.2% | 0.55 | -40.2% |
| `alpha_9089_ethusdt_4h_gp_ema20_min2_ema20_wick_4_0_45_so` | ETHUSDT | 4h | short_only | +8.3% | +1.6% | 15.7% | 0.21 | 0.08 | 0.67 | +7.1% | 17 | 35.3% | 1.39 | -63.7% |
| `alpha_9090_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | NASDAQ | 15m | short_only | -19.1% | -25.8% | 20.3% | -3.57 | -3.20 | -4.35 | -9.6% | 158 | 38.6% | 0.48 | +15.7% |
| `alpha_9091_nasdaq_4h_gp_ema20_min2_mul_vsurge_36_0_45_so` | NASDAQ | 4h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_9092_nasdaq_30m_gp_ema20_min2_gt05_eff_16_s_0_45_so_eod21` | NASDAQ | 30m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_9093_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 30m | short_only | -13.5% | -18.4% | 14.7% | -2.34 | -3.41 | -1.00 | -2.5% | 130 | 39.2% | 0.60 | +15.5% |
| `alpha_9094_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | NASDAQ | 5m | short_only | -41.5% | -52.9% | 41.8% | -8.68 | -9.77 | -7.15 | -15.0% | 582 | 28.4% | 0.37 | +15.5% |
| `alpha_9095_nasdaq_1d_gp_ema20_min2_sub_ret_32_vo_0_35_so` | NASDAQ | 1d | short_only | -5.3% | -7.4% | 9.2% | -0.41 | 0.00 | -0.75 | -5.3% | 1 | 0.0% | 0.00 | +15.8% |
| `alpha_9096_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_s` | NASDAQ | 5m | short_only | -27.2% | -36.0% | 27.9% | -4.09 | -4.56 | -3.54 | -10.1% | 205 | 20.5% | 0.51 | +15.5% |
| `alpha_9097_nasdaq_15m_kalman_efficiency_trend_28_5_0_25_3_30_ls` | NASDAQ | 15m | long_short | -31.5% | -41.3% | 35.5% | -2.36 | -3.34 | -0.89 | -5.7% | 369 | 27.1% | 0.72 | +15.7% |
| `alpha_9098_nasdaq_15m_comp_daily_anch_prev_day_h_agree_ls_eod21` | NASDAQ | 15m | long_short | -9.7% | -13.3% | 10.2% | -3.34 | -3.18 | -3.95 | -2.8% | 87 | 28.7% | 0.40 | +15.7% |
| `alpha_9099_nasdaq_1h_hurst_variance_regime_6_48_0_16_1_8_so` | NASDAQ | 1h | short_only | -32.1% | -42.0% | 32.4% | -4.44 | -4.98 | -3.98 | -13.1% | 260 | 29.6% | 0.43 | +15.5% |
| `alpha_9100_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 5m | long_only | -12.3% | -16.8% | 12.9% | -6.76 | -7.36 | -5.34 | -3.0% | 170 | 32.4% | 0.26 | +15.5% |
| `alpha_9101_nasdaq_5m_asymmetric_semivariance_24_0_32_momentum_ls` | NASDAQ | 5m | long_short | -93.2% | -97.7% | 93.4% | -16.06 | -18.74 | -12.83 | -56.6% | 2,573 | 19.8% | 0.38 | +15.5% |
| `alpha_9102_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | NASDAQ | 15m | long_short | -60.1% | -72.5% | 61.0% | -7.50 | -8.92 | -5.17 | -20.3% | 685 | 25.3% | 0.48 | +15.7% |
| `alpha_9103_nasdaq_15m_liquidity_sweep_reversal_60_0_28_16_lo` | NASDAQ | 15m | long_only | -16.1% | -21.8% | 21.9% | -1.75 | -1.25 | -2.58 | -10.0% | 199 | 45.2% | 0.71 | +15.7% |
| `alpha_9104_nasdaq_30m_gp_ema20_min2_sub_ret_16_vo_0_3_ls_eod22` | NASDAQ | 30m | long_short | -24.1% | -32.1% | 26.3% | -2.54 | -3.18 | -1.50 | -5.9% | 205 | 31.2% | 0.65 | +15.5% |
| `alpha_9105_nasdaq_1h_gp_ema20_min2_sub_fundz_9_v_0_35_so` | NASDAQ | 1h | short_only | -4.2% | -5.9% | 19.3% | -0.27 | -2.47 | 3.81 | +16.8% | 45 | 37.8% | 0.91 | +15.5% |
| `alpha_9106_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | NASDAQ | 5m | short_only | -44.5% | -56.2% | 44.7% | -10.19 | -13.53 | -6.90 | -15.4% | 525 | 18.5% | 0.30 | +15.5% |
| `alpha_9107_nasdaq_5m_comp_hurst_vari_liquidity_dip_in_lo` | NASDAQ | 5m | long_only | -54.3% | -66.7% | 54.9% | -9.43 | -8.50 | -11.56 | -27.6% | 960 | 30.9% | 0.38 | +15.5% |
| `alpha_9108_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | NASDAQ | 15m | long_only | -3.1% | -4.3% | 5.4% | -1.33 | -1.84 | -0.47 | -0.4% | 45 | 42.2% | 0.65 | +15.7% |
| `alpha_9109_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 15m | long_short | -33.4% | -43.6% | 34.8% | -5.08 | -7.20 | -2.44 | -7.6% | 330 | 24.6% | 0.48 | +15.7% |
| `alpha_9110_nasdaq_5m_asia_range_breakout_0_7_20_1_2_so_eod20` | NASDAQ | 5m | short_only | -22.8% | -30.5% | 24.5% | -2.96 | -3.63 | -1.82 | -5.6% | 129 | 30.2% | 0.53 | +15.5% |
| `alpha_9111_nasdaq_30m_hurst_variance_regime_8_48_0_12_1_6_lo` | NASDAQ | 30m | long_only | -37.6% | -48.5% | 41.2% | -4.27 | -2.77 | -6.88 | -25.6% | 487 | 38.0% | 0.55 | +15.5% |
| `alpha_9112_nasdaq_15m_asia_range_breakout_0_7_20_0_0_ls_eod20` | NASDAQ | 15m | long_short | -17.2% | -23.3% | 23.1% | -1.42 | -2.19 | -0.34 | -2.2% | 244 | 38.5% | 0.80 | +15.7% |
| `alpha_9113_nasdaq_5m_liquidity_sweep_reversal_24_0_38_6_so` | NASDAQ | 5m | short_only | -69.3% | -81.0% | 69.6% | -15.12 | -20.46 | -9.80 | -27.5% | 1,280 | 20.1% | 0.24 | +15.5% |
| `alpha_9114_nasdaq_30m_gp_ema20_min2_sub_wick_4_wi_0_5_lo_eod0` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_9115_nasdaq_15m_asymmetric_semivariance_60_0_22_contrarian` | NASDAQ | 15m | long_short | -42.6% | -54.2% | 45.8% | -3.55 | -4.88 | -2.36 | -15.0% | 446 | 48.9% | 0.62 | +15.7% |
| `alpha_9116_nasdaq_5m_comp_kalman_eff_intraday_s_filter_so_eod21` | NASDAQ | 5m | short_only | -34.8% | -45.2% | 34.9% | -7.83 | -9.54 | -6.41 | -13.7% | 349 | 19.2% | 0.30 | +15.5% |
| `alpha_9117_nasdaq_5m_kalman_efficiency_trend_28_5_0_4_3_30_so` | NASDAQ | 5m | short_only | -44.8% | -56.6% | 45.1% | -5.37 | -9.19 | -0.66 | -3.3% | 471 | 20.0% | 0.49 | +15.5% |
| `alpha_9118_nasdaq_15m_gp_ema20_min2_ret_16_sub_vo_0_3_ls_eod22` | NASDAQ | 15m | long_short | -44.3% | -56.0% | 44.8% | -4.88 | -7.18 | -2.20 | -10.5% | 391 | 25.6% | 0.52 | +15.7% |
| `alpha_9119_nasdaq_30m_gp_ema20_min2_max2_ret_32_w_0_5_lo` | NASDAQ | 30m | long_only | -6.1% | -8.5% | 18.3% | -0.61 | -0.04 | -1.66 | -5.6% | 80 | 30.0% | 0.84 | +15.5% |
| `alpha_9120_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa` | NASDAQ | 5m | long_only | -13.1% | -18.0% | 19.3% | -1.82 | -2.07 | -1.74 | -5.7% | 71 | 56.3% | 0.58 | +15.5% |
| `alpha_9121_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 1h | short_only | +3.3% | +4.7% | 0.6% | 1.86 | 1.10 | 3.07 | +2.2% | 10 | 80.0% | 6.26 | +15.5% |
| `alpha_9122_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_s` | NASDAQ | 5m | short_only | -10.3% | -14.1% | 10.6% | -4.87 | -6.65 | -2.65 | -2.3% | 120 | 26.7% | 0.32 | +15.5% |
| `alpha_9123_nasdaq_4h_gp_ema20_min2_min2_ret_8_vo_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_9124_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | NASDAQ | 15m | long_only | -40.8% | -52.2% | 42.3% | -7.14 | -7.14 | -7.25 | -16.7% | 489 | 27.2% | 0.45 | +15.7% |
| `alpha_9125_nasdaq_15m_hurst_variance_regime_3_96_0_16_1_8_ls` | NASDAQ | 15m | long_short | -85.7% | -93.5% | 85.8% | -15.02 | -15.99 | -13.54 | -46.0% | 1,970 | 20.5% | 0.30 | +15.7% |
| `alpha_9126_nasdaq_30m_gp_ema20_min2_ret_32_sub_ef_0_3_ls_eod22` | NASDAQ | 30m | long_short | -7.5% | -10.4% | 12.5% | -0.59 | -0.84 | -0.31 | -2.0% | 187 | 34.8% | 0.89 | +15.5% |
| `alpha_9127_nasdaq_1d_gp_ema20_max2_mul_ret_16_wi_0_3_ls` | NASDAQ | 1d | long_short | +2.8% | +3.9% | 6.4% | 0.43 | 0.00 | 0.79 | +2.8% | 1 | 100.0% | 999.00 | +15.8% |
| `alpha_9128_nasdaq_15m_comp_kalman_eff_intraday_s_filter_so_eod21` | NASDAQ | 15m | short_only | -17.9% | -24.2% | 20.1% | -3.27 | -8.02 | 0.69 | +1.7% | 141 | 17.7% | 0.49 | +15.7% |
| `alpha_9129_nasdaq_5m_comp_heiken_ma_vwap_volum_dip_in_so` | NASDAQ | 5m | short_only | -7.8% | -10.8% | 8.1% | -6.59 | -6.46 | -7.02 | -3.1% | 74 | 10.8% | 0.13 | +15.5% |
| `alpha_9130_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre` | NASDAQ | 5m | long_short | -94.1% | -98.1% | 94.1% | -23.01 | -25.92 | -19.31 | -59.0% | 2,635 | 20.0% | 0.31 | +15.5% |
| `alpha_9131_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 30m | long_only | -6.1% | -8.5% | 15.3% | -1.03 | -2.48 | 1.45 | +3.0% | 122 | 36.1% | 0.81 | +15.5% |
| `alpha_9132_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | NASDAQ | 15m | long_only | -17.6% | -23.8% | 19.9% | -2.64 | -2.19 | -3.69 | -12.1% | 103 | 45.6% | 0.48 | +15.7% |
| `alpha_9133_nasdaq_15m_kalman_efficiency_trend_28_5_0_4_3_30_ls` | NASDAQ | 15m | long_short | -25.5% | -33.9% | 29.6% | -1.97 | -3.08 | -0.10 | -1.1% | 307 | 28.7% | 0.75 | +15.7% |
| `alpha_9134_nasdaq_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean` | NASDAQ | 5m | short_only | -31.0% | -40.6% | 31.4% | -6.14 | -6.46 | -5.51 | -10.1% | 333 | 38.4% | 0.35 | +15.5% |
| `alpha_9135_nasdaq_1h_hurst_variance_regime_6_48_0_2_2_0_so` | NASDAQ | 1h | short_only | -25.9% | -34.4% | 26.6% | -3.98 | -4.75 | -3.18 | -9.3% | 224 | 31.7% | 0.46 | +15.5% |
| `alpha_9136_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | NASDAQ | 15m | long_short | -11.5% | -15.8% | 12.6% | -3.55 | -2.86 | -4.84 | -6.0% | 55 | 30.9% | 0.36 | +15.7% |
| `alpha_9137_nasdaq_5m_asymmetric_semivariance_24_0_42_momentum_ls` | NASDAQ | 5m | long_short | -87.9% | -94.9% | 88.2% | -14.18 | -16.92 | -10.43 | -44.6% | 2,112 | 20.4% | 0.40 | +15.5% |
| `alpha_9138_nasdaq_30m_gp_ema20_min2_mul_volr_12_4_0_5_lo_eod0` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_9139_nasdaq_15m_liquidity_sweep_reversal_60_0_38_6_lo` | NASDAQ | 15m | long_only | -23.7% | -31.6% | 24.3% | -4.32 | -3.66 | -5.62 | -13.0% | 246 | 35.0% | 0.45 | +15.7% |
| `alpha_9140_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_so` | NASDAQ | 5m | short_only | -26.9% | -35.6% | 27.6% | -3.88 | -5.21 | -2.31 | -7.4% | 203 | 20.2% | 0.52 | +15.5% |
| `alpha_9141_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 1h | short_only | +4.3% | +6.1% | 0.5% | 2.33 | 1.83 | 3.24 | +2.3% | 10 | 90.0% | 248.49 | +15.5% |
| `alpha_9142_nasdaq_15m_asia_range_breakout_0_7_20_0_0_lo_eod20` | NASDAQ | 15m | long_only | -6.2% | -8.7% | 17.9% | -0.59 | -1.11 | 0.34 | +0.9% | 171 | 39.8% | 0.89 | +15.7% |
| `alpha_9143_nasdaq_5m_gp_ema20_min2_add_volr_6_24_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_9144_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 5m | long_short | -24.3% | -32.3% | 24.3% | -10.15 | -12.09 | -6.28 | -5.3% | 368 | 29.4% | 0.26 | +15.5% |
| `alpha_9145_nasdaq_30m_hurst_variance_regime_4_96_0_16_1_8_ls` | NASDAQ | 30m | long_short | -60.3% | -72.7% | 61.5% | -7.87 | -7.80 | -8.15 | -28.3% | 929 | 29.3% | 0.45 | +15.5% |
| `alpha_9146_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0` | NASDAQ | 5m | short_only | -62.2% | -74.5% | 62.4% | -14.12 | -16.15 | -11.50 | -26.0% | 901 | 17.9% | 0.31 | +15.5% |
| `alpha_9147_nasdaq_5m_liquidity_sweep_reversal_24_0_38_10_so` | NASDAQ | 5m | short_only | -64.7% | -76.8% | 65.2% | -12.12 | -16.55 | -7.70 | -24.3% | 1,120 | 25.4% | 0.31 | +15.5% |
| `alpha_9148_nasdaq_30m_gp_ema20_add_max2_ret_8_vsu_0_45_so_eod21` | NASDAQ | 30m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_9149_nasdaq_15m_asymmetric_semivariance_60_0_32_contrarian` | NASDAQ | 15m | long_short | -35.0% | -45.4% | 36.6% | -3.29 | -4.07 | -2.17 | -10.3% | 330 | 46.7% | 0.62 | +15.7% |
| `alpha_9150_nasdaq_15m_comp_kalman_eff_intraday_s_filter_lo_eod21` | NASDAQ | 15m | long_only | -19.0% | -25.6% | 21.0% | -4.54 | -4.89 | -3.93 | -6.0% | 189 | 27.0% | 0.44 | +15.7% |
| `alpha_9151_nasdaq_5m_kalman_efficiency_trend_28_5_0_55_3_30_so` | NASDAQ | 5m | short_only | -43.5% | -55.2% | 43.9% | -5.33 | -8.97 | -0.91 | -4.2% | 413 | 20.3% | 0.46 | +15.5% |
| `alpha_9152_nasdaq_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | NASDAQ | 5m | long_short | -9.8% | -13.5% | 10.5% | -4.48 | -5.19 | -3.10 | -2.4% | 101 | 31.7% | 0.36 | +15.5% |
| `alpha_9153_nasdaq_4h_gp_ema20_min2_ltm05_eff_32_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_9154_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | NASDAQ | 15m | long_short | -35.1% | -45.5% | 36.0% | -4.48 | -3.49 | -6.34 | -22.7% | 232 | 40.5% | 0.46 | +15.7% |
| `alpha_9155_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 15m | long_short | -69.1% | -80.8% | 70.2% | -10.24 | -11.28 | -8.42 | -28.3% | 1,012 | 24.9% | 0.41 | +15.7% |
| `alpha_9156_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre` | NASDAQ | 5m | long_only | -76.6% | -87.0% | 76.8% | -17.82 | -19.35 | -16.95 | -41.4% | 1,334 | 20.3% | 0.29 | +15.5% |
| `alpha_9157_nasdaq_1h_gp_ema20_min2_sub_volr_12_4_0_35_so` | NASDAQ | 1h | short_only | -15.4% | -21.0% | 19.5% | -1.01 | -1.70 | 0.00 | -0.8% | 72 | 38.9% | 0.71 | +15.5% |
| `alpha_9158_nasdaq_30m_gp_ema20_add_mul_ret_16_wic_0_35_so_eod20` | NASDAQ | 30m | short_only | -0.2% | -0.3% | 0.2% | -1.19 | -1.42 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | +15.5% |
| `alpha_9159_nasdaq_5m_comp_hurst_vari_ibs_revers_dip_in_lo` | NASDAQ | 5m | long_only | -97.4% | -99.4% | 97.4% | -41.17 | -45.34 | -34.78 | -67.0% | 3,737 | 11.4% | 0.10 | +15.5% |
| `alpha_9160_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | NASDAQ | 15m | long_only | -34.4% | -44.7% | 36.1% | -5.54 | -5.86 | -4.93 | -11.7% | 347 | 28.2% | 0.48 | +15.7% |
| `alpha_9161_nasdaq_30m_hurst_variance_regime_8_48_0_16_1_8_lo` | NASDAQ | 30m | long_only | -35.6% | -46.2% | 39.5% | -4.56 | -3.03 | -7.31 | -23.5% | 432 | 35.9% | 0.54 | +15.5% |
| `alpha_9162_nasdaq_5m_asia_range_breakout_0_7_20_0_8_ls_eod20` | NASDAQ | 5m | long_short | -20.4% | -27.4% | 22.1% | -2.72 | -2.96 | -2.14 | -5.0% | 165 | 31.5% | 0.60 | +15.5% |
| `alpha_9163_nasdaq_1d_gp_neg_min2_ema20_volr_6_24_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +15.8% |
| `alpha_9164_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | NASDAQ | 15m | short_only | -10.9% | -14.9% | 11.3% | -4.95 | -5.70 | -3.34 | -2.4% | 52 | 26.9% | 0.18 | +15.7% |
| `alpha_9165_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 30m | short_only | -14.3% | -19.5% | 17.9% | -2.08 | -3.65 | 0.11 | +0.1% | 121 | 38.8% | 0.64 | +15.5% |
| `alpha_9166_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21` | NASDAQ | 5m | long_only | -6.3% | -8.8% | 6.5% | -2.61 | -2.44 | -3.03 | -2.9% | 49 | 20.4% | 0.36 | +15.5% |
| `alpha_9167_nasdaq_15m_kalman_efficiency_trend_28_5_0_55_3_30_ls` | NASDAQ | 15m | long_short | -13.7% | -18.7% | 22.1% | -1.04 | -1.80 | 0.22 | +0.5% | 257 | 30.4% | 0.85 | +15.7% |
| `alpha_9168_nasdaq_30m_gp_ema20_add_ema20_ret_32_r_0_35_so_eod20` | NASDAQ | 30m | short_only | -9.7% | -13.3% | 12.6% | -1.18 | -0.67 | -2.00 | -6.5% | 104 | 33.6% | 0.75 | +15.5% |
| `alpha_9169_nasdaq_15m_liquidity_sweep_reversal_60_0_38_10_lo` | NASDAQ | 15m | long_only | -20.9% | -28.1% | 22.5% | -3.21 | -2.55 | -4.42 | -11.6% | 212 | 36.3% | 0.55 | +15.7% |
| `alpha_9170_xauusd_30m_gp_ema20_mul_gt05_wick_4_vo_0_5_lo_eod0` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +78.6% |
| `alpha_9171_xauusd_1d_kalman_efficiency_trend_40_8_0_55_3_30_so` | XAUUSD | 1d | short_only | -7.5% | -1.3% | 28.2% | -0.10 | -0.80 | 0.63 | +15.0% | 8 | 37.5% | 0.73 | +89.9% |
| `alpha_9172_xauusd_15m_comp_daily_anch_prev_day_h_agree_lo_eod21` | XAUUSD | 15m | long_only | -7.9% | -3.3% | 8.1% | -1.47 | -1.17 | -2.04 | -4.0% | 96 | 34.4% | 0.51 | +52.6% |
| `alpha_9173_xauusd_4h_gp_ema20_min2_ret_32_sub_re_0_5_lo` | XAUUSD | 4h | long_only | -1.2% | -0.2% | 8.6% | -0.05 | -0.79 | 0.15 | +1.2% | 12 | 33.3% | 0.92 | +98.3% |
| `alpha_9174_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea` | XAUUSD | 5m | long_short | -79.8% | -66.1% | 80.0% | -7.71 | -7.47 | -8.44 | -37.1% | 3,165 | 47.7% | 0.58 | +8.2% |
| `alpha_9175_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_thrust` | XAUUSD | 1h | long_only | -39.4% | -11.8% | 39.5% | -1.47 | -2.06 | -0.56 | -7.3% | 963 | 36.1% | 0.76 | +98.8% |
| `alpha_9176_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_only | -8.5% | -3.6% | 10.8% | -0.76 | -0.18 | -2.21 | -7.0% | 149 | 44.3% | 0.75 | +52.6% |
| `alpha_9177_xauusd_4h_comp_hurst_vari_ibs_revers_dip_in_ls` | XAUUSD | 4h | long_short | -53.7% | -14.3% | 55.4% | -1.34 | -1.16 | -1.71 | -29.2% | 816 | 51.2% | 0.70 | +98.3% |
| `alpha_9178_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | XAUUSD | 5m | short_only | -7.2% | -4.9% | 12.4% | -0.35 | 0.24 | -1.95 | -9.3% | 399 | 29.1% | 0.94 | +8.2% |
| `alpha_9179_xauusd_1h_asymmetric_semivariance_24_0_42_momentum_lo` | XAUUSD | 1h | long_only | -16.9% | -4.5% | 32.2% | -0.23 | -0.18 | -0.32 | -9.5% | 472 | 37.9% | 0.92 | +98.8% |
| `alpha_9180_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 15m | long_short | -24.5% | -10.8% | 27.4% | -1.29 | -1.33 | -1.21 | -8.5% | 600 | 47.7% | 0.78 | +52.6% |
| `alpha_9181_xauusd_30m_kalman_efficiency_trend_12_8_0_4_3_30_ls` | XAUUSD | 30m | long_short | -32.1% | -12.1% | 38.8% | -0.50 | -0.64 | -0.26 | -8.5% | 986 | 30.7% | 0.91 | +78.6% |
| `alpha_9182_xauusd_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre` | XAUUSD | 5m | long_only | -57.5% | -43.9% | 57.7% | -6.06 | -5.74 | -6.83 | -24.7% | 1,687 | 29.2% | 0.57 | +8.2% |
| `alpha_9183_xauusd_1d_hurst_variance_regime_3_96_0_2_2_0_so` | XAUUSD | 1d | short_only | -9.4% | -1.6% | 12.2% | -0.46 | 0.13 | -1.55 | -10.8% | 24 | 54.2% | 0.58 | +89.9% |
| `alpha_9184_xauusd_30m_gp_ema20_min2_ret_32_sub_vo_0_3_ls_eod22` | XAUUSD | 30m | long_short | -36.8% | -14.1% | 46.2% | -0.86 | -2.27 | 0.61 | +11.2% | 982 | 44.1% | 0.85 | +78.6% |
| `alpha_9185_xauusd_5m_gp_ema20_min2_ltm05_volr_12_0_5_lo` | XAUUSD | 5m | long_only | -4.4% | -3.0% | 4.5% | -3.94 | -4.10 | -3.59 | -1.2% | 82 | 13.4% | 0.14 | +8.2% |
| `alpha_9186_xauusd_15m_asia_range_breakout_0_7_20_0_0_so_eod20` | XAUUSD | 15m | short_only | +3.7% | +1.5% | 17.5% | 0.20 | -0.62 | 1.89 | +16.2% | 414 | 41.5% | 1.05 | +52.6% |
| `alpha_9187_xauusd_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -11.7% | -2.5% | 22.2% | -0.32 | -0.14 | -0.55 | -9.4% | 114 | 43.9% | 0.82 | +98.3% |
| `alpha_9188_xauusd_5m_session_gated_reversal_7_13_10_25_0_75_0_50` | XAUUSD | 5m | long_only | -12.3% | -8.5% | 13.0% | -2.21 | -1.80 | -3.83 | -4.8% | 451 | 37.2% | 0.62 | +8.2% |
| `alpha_9189_xauusd_15m_comp_kalman_eff_vwap_volum_filter_ls` | XAUUSD | 15m | long_short | -65.5% | -35.1% | 65.5% | -3.30 | -3.05 | -3.85 | -32.8% | 2,391 | 33.6% | 0.71 | +52.6% |
| `alpha_9190_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0` | XAUUSD | 5m | short_only | -45.3% | -33.5% | 45.9% | -3.92 | -3.38 | -5.66 | -19.1% | 1,622 | 25.2% | 0.67 | +8.2% |
| `alpha_9191_xauusd_1h_liquidity_sweep_reversal_60_0_28_10_lo` | XAUUSD | 1h | long_only | -25.6% | -7.1% | 34.1% | -0.86 | -0.32 | -1.57 | -21.6% | 339 | 50.4% | 0.75 | +98.8% |
| `alpha_9192_xauusd_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | XAUUSD | 15m | long_short | -68.3% | -37.2% | 68.6% | -3.23 | -3.40 | -2.82 | -25.9% | 2,172 | 31.0% | 0.71 | +52.6% |
| `alpha_9193_xauusd_1d_gp_ema20_min2_neg_wick_4_vo_0_3_ls` | XAUUSD | 1d | long_short | -2.8% | -0.5% | 5.1% | -0.33 | -0.39 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | +89.9% |
| `alpha_9194_xauusd_30m_gp_ema20_min2_mul_ret_8_wic_0_3_ls_eod22` | XAUUSD | 30m | long_short | -68.7% | -32.0% | 72.6% | -1.87 | -3.54 | 0.29 | +3.8% | 1,487 | 42.2% | 0.76 | +78.6% |
| `alpha_9195_xauusd_4h_kalman_efficiency_trend_40_5_0_25_3_30_ls` | XAUUSD | 4h | long_short | +30.2% | +5.4% | 26.8% | 0.40 | 0.56 | 0.24 | +4.5% | 123 | 39.8% | 1.29 | +98.3% |
| `alpha_9196_xauusd_5m_comp_kalman_eff_intraday_s_filter_lo_eod21` | XAUUSD | 5m | long_only | -17.7% | -12.3% | 20.4% | -2.26 | -2.51 | -1.69 | -4.2% | 539 | 33.4% | 0.69 | +8.2% |
| `alpha_9197_xauusd_30m_comp_kalman_eff_ibs_revers_dip_in_lo` | XAUUSD | 30m | long_only | -37.3% | -14.3% | 38.4% | -1.94 | -0.56 | -4.54 | -31.4% | 2,288 | 48.2% | 0.79 | +78.6% |
| `alpha_9198_xauusd_15m_gp_ema20_min2_mul_wick_1_wi_0_3_ls_eod22` | XAUUSD | 15m | long_short | -15.6% | -6.6% | 17.7% | -1.55 | -2.53 | -0.15 | -0.7% | 346 | 37.6% | 0.64 | +52.6% |
| `alpha_9199_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti` | XAUUSD | 1d | long_only | +12.7% | +2.0% | 2.6% | 0.75 | 0.91 | 0.79 | +6.1% | 3 | 100.0% | 999.00 | +89.9% |
| `alpha_9200_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_s` | XAUUSD | 5m | short_only | -8.8% | -6.1% | 12.1% | -1.53 | -2.66 | 1.80 | +2.7% | 255 | 42.8% | 0.70 | +8.2% |
| `alpha_9201_xauusd_1h_kalman_efficiency_trend_40_8_0_55_3_30_so` | XAUUSD | 1h | short_only | -8.2% | -2.1% | 21.3% | -0.16 | -0.46 | 0.10 | +0.4% | 112 | 37.5% | 0.89 | +98.8% |
| `alpha_9202_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_only | -12.3% | -5.2% | 12.9% | -0.84 | -0.70 | -1.31 | -4.8% | 81 | 44.4% | 0.62 | +52.6% |
| `alpha_9203_xauusd_4h_hurst_variance_regime_8_72_0_12_1_6_lo` | XAUUSD | 4h | long_only | -13.9% | -2.9% | 19.9% | -0.29 | -0.16 | -0.52 | -9.1% | 418 | 40.7% | 0.89 | +98.3% |
| `alpha_9204_xauusd_5m_asia_range_breakout_0_7_20_0_8_so_eod20` | XAUUSD | 5m | short_only | -5.0% | -3.4% | 12.8% | -0.59 | -1.23 | 0.99 | +2.3% | 145 | 35.9% | 0.83 | +8.2% |
| `alpha_9205_xauusd_15m_gp_ema20_min2_ema20_volr_6_0_3_ls` | XAUUSD | 15m | long_short | -40.4% | -18.9% | 41.5% | -2.10 | -2.77 | -0.75 | -6.1% | 652 | 42.0% | 0.67 | +52.6% |
| `alpha_9206_xauusd_30m_gp_ema20_min2_ret_8_zs24_ef_0_3_ls_eod22` | XAUUSD | 30m | long_short | -75.4% | -37.2% | 76.0% | -2.73 | -3.89 | -1.41 | -26.8% | 2,282 | 34.2% | 0.73 | +78.6% |
| `alpha_9207_xauusd_1h_asymmetric_semivariance_24_0_42_momentum_so` | XAUUSD | 1h | short_only | -27.1% | -7.6% | 37.2% | -0.55 | -1.54 | 0.11 | +0.2% | 463 | 34.8% | 0.81 | +98.8% |
| `alpha_9208_xauusd_15m_comp_kalman_eff_intraday_s_filter_so_eod21` | XAUUSD | 15m | short_only | -13.5% | -5.7% | 16.1% | -0.91 | -0.89 | -0.96 | -4.9% | 465 | 33.3% | 0.82 | +52.6% |
| `alpha_9209_xauusd_30m_gp_ema20_min2_gt05_ret_32_l_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +78.6% |
| `alpha_9210_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | XAUUSD | 5m | long_only | +0.2% | +0.1% | 3.4% | 0.05 | 0.12 | -0.10 | -0.2% | 110 | 56.4% | 1.02 | +8.2% |
| `alpha_9211_xauusd_1h_comp_heiken_ma_impulse_ef_agree_ls` | XAUUSD | 1h | long_short | -53.6% | -17.5% | 53.6% | -1.16 | -1.65 | -0.46 | -12.5% | 1,106 | 39.5% | 0.77 | +98.8% |
| `alpha_9212_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 15m | long_only | -27.1% | -12.0% | 29.0% | -1.76 | -1.27 | -2.69 | -15.7% | 270 | 44.1% | 0.59 | +52.6% |
| `alpha_9213_xauusd_1d_hurst_variance_regime_4_36_0_12_1_6_so` | XAUUSD | 1d | short_only | -49.9% | -10.9% | 51.6% | -1.22 | -0.94 | -1.76 | -29.3% | 122 | 37.7% | 0.45 | +89.9% |
| `alpha_9214_xauusd_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_s` | XAUUSD | 5m | short_only | -19.6% | -13.7% | 21.7% | -1.20 | -0.79 | -2.24 | -10.6% | 426 | 25.8% | 0.81 | +8.2% |
| `alpha_9215_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 4h | short_only | -5.7% | -1.2% | 10.1% | -0.24 | -0.59 | 0.12 | +0.9% | 68 | 47.1% | 0.83 | +98.3% |
| `alpha_9216_xauusd_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | XAUUSD | 15m | long_only | -40.8% | -19.2% | 41.3% | -2.51 | -2.58 | -2.36 | -14.3% | 1,063 | 32.5% | 0.71 | +52.6% |
| `alpha_9217_xauusd_30m_kalman_efficiency_trend_12_8_0_55_3_30_ls` | XAUUSD | 30m | long_short | -18.9% | -6.7% | 33.8% | -0.24 | -0.40 | 0.04 | -1.6% | 854 | 31.5% | 0.95 | +78.6% |
| `alpha_9218_xauusd_30m_gp_ema20_min2_ret_32_sub_re_0_45_so_eod21` | XAUUSD | 30m | short_only | -5.1% | -1.7% | 21.5% | -0.08 | -1.46 | 1.09 | +19.0% | 464 | 39.0% | 0.98 | +78.6% |
| `alpha_9219_xauusd_1h_liquidity_sweep_reversal_40_0_28_6_so` | XAUUSD | 1h | short_only | -41.0% | -12.4% | 44.0% | -1.61 | -2.32 | -0.80 | -10.6% | 587 | 46.9% | 0.65 | +98.8% |
| `alpha_9220_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | XAUUSD | 5m | long_short | -64.6% | -50.5% | 64.7% | -6.04 | -6.22 | -5.63 | -22.4% | 2,009 | 47.3% | 0.60 | +8.2% |
| `alpha_9221_xauusd_15m_comp_kalman_eff_vwap_volum_filter_lo` | XAUUSD | 15m | long_only | -35.1% | -16.1% | 35.2% | -1.94 | -1.97 | -1.89 | -13.2% | 1,282 | 34.6% | 0.77 | +52.6% |
| `alpha_9222_xauusd_15m_asia_range_breakout_0_7_20_0_0_lo_eod20` | XAUUSD | 15m | long_only | -8.6% | -3.6% | 17.6% | -0.35 | -0.20 | -0.68 | -5.0% | 470 | 46.0% | 0.93 | +52.6% |
| `alpha_9223_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt` | XAUUSD | 1d | long_short | -14.8% | -2.6% | 17.5% | -0.43 | -0.28 | -0.71 | -8.9% | 20 | 35.0% | 0.47 | +89.9% |
| `alpha_9224_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | XAUUSD | 5m | long_short | -35.2% | -25.4% | 35.2% | -5.37 | -4.96 | -6.42 | -13.8% | 953 | 34.9% | 0.45 | +8.2% |
| `alpha_9225_xauusd_5m_gp_ema20_min2_min2_volr_6_2_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +8.2% |
| `alpha_9226_xauusd_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5_1` | XAUUSD | 5m | short_only | -7.4% | -5.1% | 9.7% | -0.78 | -0.35 | -2.68 | -4.7% | 473 | 30.4% | 0.87 | +8.2% |
| `alpha_9227_xauusd_1h_hurst_variance_regime_4_36_0_12_1_6_lo` | XAUUSD | 1h | long_only | -37.6% | -11.1% | 44.2% | -1.10 | -0.02 | -2.58 | -36.8% | 1,823 | 50.9% | 0.84 | +98.8% |
| `alpha_9228_xauusd_15m_comp_kalman_eff_intraday_s_filter_ls_eod21` | XAUUSD | 15m | long_short | -41.5% | -19.6% | 42.1% | -2.56 | -2.59 | -2.51 | -15.5% | 1,000 | 33.8% | 0.69 | +52.6% |
| `alpha_9229_xauusd_4h_kalman_efficiency_trend_40_5_0_4_3_30_ls` | XAUUSD | 4h | long_short | +33.2% | +5.9% | 25.6% | 0.44 | 0.62 | 0.28 | +5.7% | 98 | 40.8% | 1.38 | +98.3% |
| `alpha_9230_ethusdt_30m_gp_ema20_min2_add_ret_4_wic_0_3_ls_eod22` | ETHUSDT | 30m | long_short | -64.0% | -28.8% | 65.2% | -0.92 | -1.10 | -0.49 | -16.3% | 608 | 38.6% | 0.82 | -30.2% |
| `alpha_9231_ethusdt_4h_gp_ema20_min2_mul_fundz_21_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -62.2% |
| `alpha_9232_ethusdt_15m_comp_daily_anch_prev_day_h_agree_lo_eod21` | ETHUSDT | 15m | long_only | -8.8% | -3.7% | 16.3% | -0.46 | -0.58 | -0.08 | -0.5% | 111 | 36.9% | 0.83 | -48.0% |
| `alpha_9233_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus` | ETHUSDT | 30m | short_only | -30.1% | -11.2% | 49.8% | -0.32 | -0.60 | 0.37 | +5.6% | 469 | 41.1% | 0.93 | -30.2% |
| `alpha_9234_ethusdt_5m_gp_ema20_add_min2_wick_1_wi_0_35_so_eod20` | ETHUSDT | 5m | short_only | -3.8% | -2.6% | 4.5% | -0.82 | -0.98 | 0.00 | +0.0% | 1 | 0.0% | 0.00 | -37.8% |
| `alpha_9235_ethusdt_15m_kalman_efficiency_trend_18_3_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -0.2% | -0.1% | 36.9% | 0.17 | -0.06 | 0.76 | +16.3% | 552 | 33.5% | 1.04 | -48.0% |
| `alpha_9236_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | ETHUSDT | 15m | long_only | -37.1% | -17.2% | 56.2% | -0.69 | -1.36 | 1.70 | +21.8% | 324 | 54.3% | 0.83 | -48.0% |
| `alpha_9237_ethusdt_1d_gp_ema20_min2_ret_16_sub_vo_0_3_ls` | ETHUSDT | 1d | long_short | -96.1% | -41.9% | 98.4% | -0.49 | -0.70 | 0.18 | -7.1% | 26 | 38.5% | 0.55 | +152.5% |
| `alpha_9238_ethusdt_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | ETHUSDT | 5m | short_only | -94.6% | -86.2% | 94.7% | -6.95 | -5.93 | -10.56 | -64.3% | 2,713 | 29.1% | 0.63 | -37.8% |
| `alpha_9239_ethusdt_5m_asymmetric_semivariance_24_0_42_momentum_s` | ETHUSDT | 5m | short_only | -91.2% | -80.7% | 92.3% | -4.21 | -4.58 | -3.29 | -41.4% | 2,020 | 30.1% | 0.70 | -37.8% |
| `alpha_9240_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | long_only | -11.9% | -5.0% | 25.0% | -0.34 | 0.16 | -1.69 | -13.7% | 248 | 46.8% | 0.91 | -48.0% |
| `alpha_9241_ethusdt_1h_gp_ema20_min2_gt10_volr_8_3_0_3_ls` | ETHUSDT | 1h | long_short | +3.7% | +0.9% | 2.4% | 0.37 | -0.26 | 0.75 | +4.1% | 4 | 25.0% | 3.36 | +26.9% |
| `alpha_9242_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me` | ETHUSDT | 5m | long_short | -89.7% | -78.5% | 89.9% | -4.39 | -4.46 | -4.25 | -45.1% | 1,905 | 54.0% | 0.66 | -37.8% |
| `alpha_9243_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_thrus` | ETHUSDT | 15m | long_only | -76.7% | -44.7% | 81.3% | -1.80 | -1.88 | -1.62 | -31.7% | 1,532 | 36.0% | 0.81 | -48.0% |
| `alpha_9244_ethusdt_15m_asia_range_breakout_0_7_20_0_0_so_eod20` | ETHUSDT | 15m | short_only | +63.2% | +22.0% | 27.8% | 0.79 | 1.02 | -0.03 | -2.0% | 474 | 46.0% | 1.18 | -48.0% |
| `alpha_9245_ethusdt_5m_liquidity_sweep_reversal_40_0_38_10_so` | ETHUSDT | 5m | short_only | -74.7% | -60.5% | 76.8% | -3.60 | -4.11 | -2.31 | -22.0% | 1,802 | 46.6% | 0.71 | -37.8% |
| `alpha_9246_ethusdt_30m_gp_ema20_add_gt05_volr_8_32_0_45_so_eod21` | ETHUSDT | 30m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -30.2% |
| `alpha_9247_ethusdt_30m_hurst_variance_regime_8_96_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -89.1% | -52.0% | 91.2% | -1.78 | -2.02 | -1.24 | -39.5% | 1,754 | 39.2% | 0.77 | -30.2% |
| `alpha_9248_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1` | ETHUSDT | 5m | long_short | +30.3% | +19.6% | 20.3% | 0.77 | 0.39 | 1.66 | +20.9% | 433 | 32.8% | 1.14 | -37.8% |
| `alpha_9249_ethusdt_5m_kalman_efficiency_trend_18_8_0_25_3_30_ls` | ETHUSDT | 5m | long_short | -95.7% | -88.0% | 96.8% | -3.29 | -3.76 | -2.18 | -46.8% | 3,098 | 26.1% | 0.78 | -37.8% |
| `alpha_9250_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5` | ETHUSDT | 5m | long_only | -19.7% | -13.8% | 22.5% | -1.64 | -1.07 | -3.01 | -11.1% | 345 | 48.1% | 0.72 | -37.8% |
| `alpha_9251_ethusdt_15m_asymmetric_semivariance_60_0_32_contraria` | ETHUSDT | 15m | short_only | -74.8% | -42.9% | 79.0% | -1.13 | -1.33 | -0.55 | -17.3% | 488 | 55.5% | 0.74 | -48.0% |
| `alpha_9252_ethusdt_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_t` | ETHUSDT | 15m | long_only | -44.0% | -21.0% | 49.4% | -0.71 | -0.49 | -1.39 | -22.1% | 1,046 | 35.0% | 0.90 | -48.0% |
| `alpha_9253_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 1h | short_only | -61.6% | -21.3% | 67.3% | -1.08 | -1.60 | 0.07 | -1.1% | 251 | 49.4% | 0.65 | +26.9% |
| `alpha_9254_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | long_short | -99.5% | -97.1% | 99.5% | -10.14 | -9.42 | -11.96 | -83.4% | 4,679 | 25.3% | 0.60 | -37.8% |
| `alpha_9255_ethusdt_30m_gp_ema20_min2_neg_wick_4_su_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | -30.2% |
| `alpha_9256_ethusdt_30m_gp_min2_ema20_wick_12_min2_0_35_so_eod20` | ETHUSDT | 30m | short_only | -99.1% | -79.1% | 99.1% | -3.08 | -3.13 | -2.95 | -72.2% | 4,545 | 37.3% | 0.77 | -30.2% |
| `alpha_9257_ethusdt_15m_liquidity_sweep_reversal_60_0_38_16_ls` | ETHUSDT | 15m | long_short | -95.0% | -70.4% | 95.6% | -2.67 | -2.80 | -2.37 | -47.4% | 1,453 | 52.6% | 0.71 | -48.0% |
| `alpha_9258_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_so_eod21` | ETHUSDT | 5m | short_only | -15.4% | -10.7% | 15.8% | -2.36 | -1.39 | -5.15 | -9.1% | 99 | 33.3% | 0.41 | -37.8% |
| `alpha_9259_ethusdt_1h_hurst_variance_regime_4_96_0_12_1_6_so` | ETHUSDT | 1h | short_only | -89.7% | -43.3% | 92.1% | -1.65 | -2.17 | -0.56 | -25.1% | 1,705 | 41.2% | 0.76 | +26.9% |
| `alpha_9260_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_10` | ETHUSDT | 15m | long_only | -32.3% | -14.6% | 38.2% | -1.05 | -1.49 | 0.24 | +1.6% | 229 | 48.5% | 0.73 | -48.0% |
| `alpha_9261_ethusdt_5m_gp_ema20_add_ema8_volr_6_24_0_5_lo` | ETHUSDT | 5m | long_only | +0.9% | +0.6% | 4.6% | 0.14 | 0.15 | 0.13 | +0.3% | 38 | 47.4% | 1.08 | -37.8% |
| `alpha_9262_ethusdt_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 5m | long_short | -30.1% | -21.5% | 31.9% | -2.02 | -1.90 | -2.35 | -10.5% | 335 | 45.4% | 0.69 | -37.8% |
| `alpha_9263_ethusdt_15m_hurst_variance_regime_3_48_0_16_1_8_ls` | ETHUSDT | 15m | long_short | -100.0% | -97.2% | 100.0% | -7.96 | -7.73 | -8.73 | -91.9% | 8,073 | 36.5% | 0.61 | -48.0% |
| `alpha_9264_ethusdt_15m_asia_range_breakout_0_7_20_0_0_lo_eod20` | ETHUSDT | 15m | long_only | -22.9% | -10.0% | 38.2% | -0.15 | 0.05 | -0.76 | -16.3% | 501 | 44.5% | 0.97 | -48.0% |
| `alpha_9265_ethusdt_5m_vwap_volume_dislocation_20_2_0_1_45_absorp` | ETHUSDT | 5m | long_short | -70.7% | -56.4% | 71.6% | -6.04 | -6.02 | -6.25 | -27.2% | 1,072 | 41.6% | 0.48 | -37.8% |
| `alpha_9266_ethusdt_15m_gp_ema20_min2_mul_vsurge_20_0_3_ls_eod22` | ETHUSDT | 15m | long_short | -0.8% | -0.3% | 17.3% | 0.00 | -0.68 | 1.34 | +9.6% | 113 | 40.7% | 1.00 | -48.0% |
| `alpha_9267_ethusdt_4h_gp_ema20_min2_ema20_ret_16_0_5_lo` | ETHUSDT | 4h | long_only | +7.7% | +1.5% | 5.1% | 0.31 | 0.43 | 0.12 | +0.8% | 2 | 100.0% | 999.00 | -62.2% |
| `alpha_9268_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 5m | short_only | -19.6% | -13.7% | 23.1% | -1.37 | -0.48 | -4.14 | -14.5% | 273 | 41.8% | 0.76 | -37.8% |
| `alpha_9269_ethusdt_15m_kalman_efficiency_trend_18_3_0_55_3_30_lo` | ETHUSDT | 15m | long_only | +6.6% | +2.6% | 44.0% | 0.24 | 0.04 | 0.73 | +14.9% | 430 | 32.3% | 1.06 | -48.0% |
| `alpha_9270_ethusdt_30m_gp_ema20_eff_8_0_5_lo_eod0` | ETHUSDT | 30m | long_only | -3.1% | -1.0% | 26.4% | 0.00 | 0.10 | -0.27 | -4.0% | 123 | 32.5% | 1.00 | -30.2% |
| `alpha_9271_ethusdt_5m_asymmetric_semivariance_36_0_22_momentum_s` | ETHUSDT | 5m | short_only | -86.0% | -73.5% | 88.4% | -2.82 | -3.24 | -1.56 | -21.5% | 1,912 | 30.7% | 0.77 | -37.8% |
| `alpha_9272_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_so_eod2` | ETHUSDT | 15m | short_only | -1.1% | -0.5% | 1.2% | -1.09 | 0.00 | -1.99 | -1.1% | 3 | 0.0% | 0.00 | -48.0% |
| `alpha_9273_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -34.2% | -13.0% | 45.6% | -0.83 | -1.26 | 0.16 | +1.2% | 278 | 40.3% | 0.79 | -30.2% |
| `alpha_9274_ethusdt_5m_asia_range_breakout_0_7_20_1_2_ls_eod20` | ETHUSDT | 5m | long_short | -5.9% | -4.1% | 17.2% | -0.17 | 0.07 | -0.60 | -5.8% | 110 | 40.0% | 0.94 | -37.8% |
| `alpha_9275_ethusdt_1d_gp_ema20_min2_sub_volr_12_4_0_3_ls` | ETHUSDT | 1d | long_short | -100.0% | -52.5% | 100.0% | 0.53 | 0.72 | 0.31 | -100.0% | 18 | 50.0% | 0.53 | +152.5% |
| `alpha_9276_ethusdt_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10` | ETHUSDT | 15m | long_short | -64.9% | -34.6% | 68.4% | -0.81 | -0.51 | -1.78 | -38.4% | 2,546 | 34.0% | 0.92 | -48.0% |
| `alpha_9277_ethusdt_1h_hurst_variance_regime_4_96_0_16_1_8_so` | ETHUSDT | 1h | short_only | -83.7% | -36.5% | 86.9% | -1.58 | -2.14 | -0.54 | -21.9% | 1,266 | 38.9% | 0.74 | +26.9% |
| `alpha_9278_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1` | ETHUSDT | 5m | long_only | -22.4% | -15.7% | 40.1% | -0.60 | -0.80 | -0.12 | -2.4% | 347 | 30.0% | 0.89 | -37.8% |
| `alpha_9279_ethusdt_5m_kalman_efficiency_trend_18_8_0_4_3_30_ls` | ETHUSDT | 5m | long_short | -90.2% | -79.2% | 93.0% | -2.55 | -2.82 | -1.91 | -40.7% | 2,639 | 27.5% | 0.81 | -37.8% |
| `alpha_9280_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | short_only | -21.1% | -9.2% | 31.8% | -0.57 | -0.38 | -1.18 | -10.4% | 294 | 51.0% | 0.87 | -48.0% |
| `alpha_9281_ethusdt_15m_asymmetric_semivariance_36_0_32_contraria` | ETHUSDT | 15m | long_only | -82.7% | -50.9% | 88.1% | -1.53 | -1.70 | -1.08 | -26.5% | 874 | 56.0% | 0.77 | -48.0% |
| `alpha_9282_ethusdt_30m_gp_neg_min2_sub_ret_8_eff_8_0_5_lo_eod0` | ETHUSDT | 30m | long_only | -5.3% | -1.8% | 20.0% | -0.18 | -0.61 | 0.59 | +4.8% | 94 | 51.1% | 0.91 | -30.2% |
| `alpha_9283_ethusdt_5m_liquidity_sweep_reversal_40_0_38_16_so` | ETHUSDT | 5m | short_only | -78.8% | -65.0% | 81.3% | -3.31 | -3.69 | -2.48 | -30.9% | 1,597 | 49.0% | 0.71 | -37.8% |
| `alpha_9284_ethusdt_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mea` | ETHUSDT | 5m | long_short | -80.1% | -66.4% | 82.3% | -2.85 | -3.08 | -2.30 | -32.8% | 958 | 60.9% | 0.65 | -37.8% |
| `alpha_9285_ethusdt_30m_hurst_variance_regime_8_96_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -85.5% | -47.3% | 88.2% | -1.68 | -1.98 | -0.99 | -30.9% | 1,504 | 37.8% | 0.76 | -30.2% |
| `alpha_9286_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | short_only | -83.1% | -70.0% | 83.4% | -5.05 | -4.89 | -5.46 | -42.7% | 1,749 | 27.3% | 0.66 | -37.8% |
| `alpha_9287_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | -12.7% | -3.3% | 22.2% | -0.32 | -0.72 | 0.23 | +2.5% | 125 | 52.8% | 0.85 | +26.9% |
| `alpha_9288_nasdaq_30m_gp_ema20_add_mul_ret_8_wick_0_45_so_eod21` | NASDAQ | 30m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +13.9% |
| `alpha_9289_nasdaq_4h_gp_ema20_min2_add_wick_1_wi_0_45_so` | NASDAQ | 4h | short_only | +1.3% | +1.9% | 3.9% | 0.39 | 0.95 | -0.14 | -0.3% | 5 | 80.0% | 1.46 | +14.1% |
| `alpha_9290_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | NASDAQ | 15m | short_only | -48.5% | -60.5% | 49.3% | -6.31 | -8.07 | -4.05 | -15.5% | 488 | 18.9% | 0.43 | +14.1% |
| `alpha_9291_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 30m | short_only | -6.2% | -8.5% | 8.6% | -1.46 | -2.60 | 1.03 | +1.3% | 65 | 44.6% | 0.65 | +13.9% |
| `alpha_9292_nasdaq_5m_gp_ema20_min2_mul_ret_32_vs_0_35_so_eod20` | NASDAQ | 5m | short_only | -58.9% | -71.2% | 59.7% | -8.81 | -12.22 | -4.15 | -15.0% | 655 | 29.3% | 0.41 | +14.0% |
| `alpha_9293_nasdaq_1d_gp_ema20_min2_ema8_ret_32_s_0_3_ls` | NASDAQ | 1d | long_short | -2.8% | -3.9% | 9.6% | -0.14 | -1.02 | 0.43 | +1.8% | 2 | 50.0% | 0.40 | +14.3% |
| `alpha_9294_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1` | NASDAQ | 15m | long_short | -21.4% | -28.6% | 21.8% | -3.98 | -3.66 | -4.70 | -10.4% | 139 | 36.0% | 0.42 | +14.1% |
| `alpha_9295_nasdaq_5m_asymmetric_semivariance_24_0_32_momentum_so` | NASDAQ | 5m | short_only | -75.8% | -86.2% | 75.9% | -11.22 | -14.20 | -7.99 | -33.9% | 1,177 | 20.0% | 0.36 | +14.0% |
| `alpha_9296_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_tre` | NASDAQ | 5m | short_only | -66.4% | -78.2% | 66.5% | -14.62 | -18.53 | -9.20 | -22.8% | 1,153 | 25.1% | 0.37 | +14.0% |
| `alpha_9297_nasdaq_15m_liquidity_sweep_reversal_60_0_38_16_lo` | NASDAQ | 15m | long_only | -19.9% | -26.7% | 23.1% | -2.42 | -1.59 | -3.79 | -12.9% | 176 | 42.6% | 0.59 | +14.1% |
| `alpha_9298_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 15m | long_short | +10.5% | +15.0% | 9.6% | 0.88 | 1.71 | -0.11 | -1.2% | 149 | 48.3% | 1.18 | +14.1% |
| `alpha_9299_nasdaq_1h_hurst_variance_regime_6_72_0_12_1_6_so` | NASDAQ | 1h | short_only | -21.3% | -28.5% | 21.6% | -2.50 | -2.53 | -2.59 | -9.2% | 278 | 39.6% | 0.67 | +13.9% |
| `alpha_9300_nasdaq_5m_comp_kalman_eff_intraday_s_filter_lo_eod21` | NASDAQ | 5m | long_only | -33.6% | -43.6% | 33.6% | -10.49 | -12.27 | -7.55 | -9.9% | 368 | 19.6% | 0.26 | +14.0% |
| `alpha_9301_nasdaq_15m_kalman_efficiency_trend_28_8_0_25_3_30_ls` | NASDAQ | 15m | long_short | -33.7% | -43.8% | 38.4% | -2.47 | -2.73 | -2.16 | -13.0% | 377 | 28.1% | 0.71 | +14.1% |
| `alpha_9302_nasdaq_30m_gp_ema20_min2_fundz_42_neg_0_5_lo_eod0` | NASDAQ | 30m | long_only | -6.6% | -9.1% | 7.5% | -1.71 | -1.76 | -1.59 | -1.8% | 31 | 32.3% | 0.40 | +13.9% |
| `alpha_9303_nasdaq_1h_gp_ema20_min2_gt05_ret_8_lt_0_3_ls` | NASDAQ | 1h | long_short | +0.9% | +1.3% | 0.9% | 0.94 | 0.74 | 1.30 | +0.5% | 5 | 40.0% | 5.85 | +13.9% |
| `alpha_9304_nasdaq_15m_asia_range_breakout_0_7_20_0_0_so_eod20` | NASDAQ | 15m | short_only | -19.8% | -26.6% | 22.6% | -2.17 | -3.44 | -0.57 | -2.6% | 142 | 35.2% | 0.64 | +14.1% |
| `alpha_9305_nasdaq_5m_comp_hurst_vari_liquidity_dip_in_so` | NASDAQ | 5m | short_only | -64.6% | -76.6% | 64.9% | -14.02 | -16.46 | -10.61 | -25.6% | 1,042 | 23.6% | 0.26 | +14.0% |
| `alpha_9306_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l` | NASDAQ | 5m | long_short | -20.7% | -27.7% | 25.6% | -2.57 | -4.23 | -0.28 | -1.2% | 257 | 26.1% | 0.70 | +14.0% |
| `alpha_9307_nasdaq_30m_hurst_variance_regime_8_48_0_2_2_0_lo` | NASDAQ | 30m | long_only | -32.2% | -42.0% | 36.0% | -4.24 | -2.90 | -6.64 | -20.7% | 398 | 33.7% | 0.55 | +13.9% |
| `alpha_9308_nasdaq_5m_session_gated_reversal_7_13_10_25_0_75_0_50` | NASDAQ | 5m | short_only | -14.5% | -19.6% | 14.6% | -7.35 | -9.38 | -3.73 | -2.7% | 203 | 24.1% | 0.25 | +14.0% |
| `alpha_9309_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 1h | short_only | -6.2% | -8.6% | 10.6% | -1.49 | -2.17 | 0.08 | +0.1% | 81 | 40.7% | 0.69 | +13.9% |
| `alpha_9310_nasdaq_15m_comp_intraday_c_prev_day_h_agree_ls_eod21` | NASDAQ | 15m | long_short | -20.5% | -27.5% | 21.0% | -4.79 | -4.47 | -5.58 | -10.0% | 165 | 25.4% | 0.38 | +14.1% |
| `alpha_9311_nasdaq_15m_asymmetric_semivariance_60_0_42_contrarian` | NASDAQ | 15m | long_short | -30.1% | -39.4% | 30.7% | -3.14 | -4.25 | -1.42 | -6.0% | 245 | 46.5% | 0.59 | +14.1% |
| `alpha_9312_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0` | NASDAQ | 5m | long_only | -64.8% | -76.8% | 64.9% | -15.60 | -18.18 | -12.01 | -26.1% | 920 | 18.3% | 0.27 | +14.0% |
| `alpha_9313_nasdaq_5m_liquidity_sweep_reversal_24_0_38_16_so` | NASDAQ | 5m | short_only | -61.0% | -73.2% | 61.4% | -9.05 | -13.04 | -5.23 | -21.0% | 979 | 28.8% | 0.39 | +14.0% |
| `alpha_9314_nasdaq_30m_gp_ema20_ret_4_0_45_so_eod21` | NASDAQ | 30m | short_only | -13.5% | -18.4% | 15.0% | -2.20 | -3.07 | -0.83 | -2.1% | 97 | 30.9% | 0.59 | +13.9% |
| `alpha_9315_nasdaq_30m_gp_ema20_min2_sub_vsurge_36_0_5_lo` | NASDAQ | 30m | long_only | +0.2% | +0.3% | 0.2% | 1.18 | 1.42 | 0.00 | +0.0% | 1 | 100.0% | 999.00 | +13.9% |
| `alpha_9316_nasdaq_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10_t` | NASDAQ | 15m | long_short | -64.3% | -76.3% | 64.6% | -8.45 | -9.60 | -7.04 | -28.1% | 811 | 23.9% | 0.44 | +14.1% |
| `alpha_9317_nasdaq_5m_kalman_efficiency_trend_28_8_0_25_3_30_so` | NASDAQ | 5m | short_only | -49.9% | -61.9% | 50.8% | -5.71 | -9.78 | -0.84 | -4.5% | 569 | 21.3% | 0.50 | +14.0% |
| `alpha_9318_nasdaq_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | NASDAQ | 5m | long_only | -3.7% | -5.2% | 4.4% | -2.18 | -2.45 | -1.78 | -1.1% | 47 | 40.4% | 0.48 | +14.0% |
| `alpha_9319_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 15m | long_short | -66.6% | -78.5% | 67.7% | -8.19 | -10.10 | -5.21 | -22.6% | 888 | 27.9% | 0.48 | +14.1% |
| `alpha_9320_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | NASDAQ | 15m | short_only | -20.8% | -27.9% | 22.1% | -3.32 | -2.18 | -5.31 | -13.2% | 144 | 39.6% | 0.48 | +14.1% |
| `alpha_9321_nasdaq_4h_gp_ema20_min2_min2_vsurge_2_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +14.1% |
| `alpha_9322_nasdaq_5m_asia_range_breakout_0_7_20_1_2_ls_eod20` | NASDAQ | 5m | long_short | -19.4% | -26.1% | 20.9% | -2.00 | -2.03 | -1.93 | -6.6% | 218 | 34.9% | 0.72 | +14.0% |
| `alpha_9323_nasdaq_15m_hurst_variance_regime_3_48_0_12_1_6_lo` | NASDAQ | 15m | long_only | -74.4% | -85.2% | 74.9% | -13.53 | -16.60 | -9.84 | -32.5% | 1,507 | 23.2% | 0.34 | +14.1% |
| `alpha_9324_nasdaq_30m_gp_neg_min2_gt05_volr_6_24_0_5_lo_eod0` | NASDAQ | 30m | long_only | -13.8% | -18.8% | 16.2% | -1.89 | -1.22 | -3.10 | -8.5% | 269 | 46.8% | 0.72 | +13.9% |
| `alpha_9325_nasdaq_1d_gp_ema20_min2_mul_ret_4_vsu_0_3_ls` | NASDAQ | 1d | long_short | +3.9% | +5.4% | 9.7% | 0.40 | -1.23 | 2.19 | +11.9% | 2 | 50.0% | 2.20 | +14.3% |
| `alpha_9326_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | NASDAQ | 15m | short_only | -7.1% | -9.8% | 7.6% | -3.64 | -2.53 | -5.67 | -4.2% | 27 | 22.2% | 0.19 | +14.1% |
| `alpha_9327_nasdaq_5m_comp_hurst_vari_ibs_revers_dip_in_so` | NASDAQ | 5m | short_only | -97.9% | -99.6% | 97.9% | -43.06 | -48.73 | -34.41 | -66.7% | 3,857 | 9.4% | 0.08 | +14.0% |
| `alpha_9328_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_24_2_l` | NASDAQ | 5m | long_short | -33.0% | -43.0% | 33.7% | -5.38 | -4.37 | -7.35 | -19.6% | 294 | 35.7% | 0.43 | +14.0% |
| `alpha_9329_nasdaq_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -9.6% | -13.2% | 14.2% | -2.91 | -5.18 | 1.23 | +1.4% | 72 | 27.8% | 0.47 | +13.9% |
| `alpha_9330_nasdaq_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre` | NASDAQ | 5m | long_only | -62.9% | -75.0% | 63.2% | -12.25 | -13.04 | -11.41 | -29.1% | 913 | 22.9% | 0.34 | +14.0% |
| `alpha_9331_nasdaq_15m_kalman_efficiency_trend_28_8_0_4_3_30_ls` | NASDAQ | 15m | long_short | -31.4% | -41.0% | 36.3% | -2.36 | -2.74 | -1.80 | -10.3% | 331 | 29.9% | 0.71 | +14.1% |
| `alpha_9332_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_so_eod21` | NASDAQ | 15m | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +14.1% |
| `alpha_9333_nasdaq_5m_asymmetric_semivariance_24_0_42_momentum_so` | NASDAQ | 5m | short_only | -64.4% | -76.4% | 64.5% | -10.23 | -13.03 | -6.77 | -23.7% | 971 | 21.6% | 0.40 | +14.0% |
| `alpha_9334_nasdaq_15m_asia_range_breakout_0_7_20_0_8_ls_eod20` | NASDAQ | 15m | long_short | -18.5% | -24.9% | 21.2% | -2.49 | -3.23 | -0.51 | -1.2% | 161 | 34.2% | 0.62 | +14.1% |
| `alpha_9335_nasdaq_1h_hurst_variance_regime_6_72_0_16_1_8_so` | NASDAQ | 1h | short_only | -23.1% | -30.8% | 23.4% | -3.14 | -2.47 | -4.37 | -12.9% | 224 | 37.0% | 0.57 | +13.9% |
| `alpha_9336_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | NASDAQ | 5m | long_only | -15.0% | -20.4% | 23.8% | -1.80 | -3.58 | 0.67 | +2.0% | 217 | 29.9% | 0.75 | +14.0% |
| `alpha_9337_nasdaq_5m_liquidity_sweep_reversal_16_0_28_16_lo` | NASDAQ | 5m | long_only | -67.8% | -79.6% | 68.6% | -9.24 | -9.96 | -8.52 | -32.9% | 1,274 | 34.4% | 0.48 | +14.0% |
| `alpha_9338_nasdaq_30m_gp_add_min2_neg_fundz_21_vo_0_35_so_eod20` | NASDAQ | 30m | short_only | -29.8% | -39.0% | 30.1% | -3.84 | -5.66 | -1.03 | -3.6% | 223 | 33.2% | 0.50 | +13.9% |
| `alpha_9339_nasdaq_15m_gp_ema20_min2_ret_32_sub_vo_0_3_ls` | NASDAQ | 15m | long_short | -36.6% | -47.2% | 37.8% | -3.47 | -5.70 | -0.39 | -2.5% | 231 | 26.0% | 0.53 | +14.1% |
| `alpha_9340_nasdaq_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean` | NASDAQ | 5m | long_short | -50.3% | -62.4% | 51.7% | -7.18 | -6.57 | -8.59 | -27.0% | 637 | 40.0% | 0.41 | +14.0% |
| `alpha_9341_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 1h | short_only | -4.5% | -6.3% | 13.4% | -0.77 | -2.45 | 2.76 | +5.0% | 72 | 45.8% | 0.82 | +13.9% |
| `alpha_9342_nasdaq_15m_gp_ema20_min2_gt05_wick_4_r_0_3_ls_eod22` | NASDAQ | 15m | long_short | -32.4% | -42.2% | 33.6% | -3.54 | -5.44 | -0.87 | -4.0% | 290 | 28.3% | 0.59 | +14.1% |
| `alpha_9343_nasdaq_30m_hurst_variance_regime_8_72_0_12_1_6_lo` | NASDAQ | 30m | long_only | -37.8% | -48.6% | 39.9% | -4.68 | -3.17 | -7.65 | -23.7% | 478 | 36.6% | 0.54 | +13.9% |
| `alpha_9344_nasdaq_5m_session_gated_reversal_7_13_10_25_0_75_0_50` | NASDAQ | 5m | long_only | -13.6% | -18.5% | 13.8% | -7.22 | -7.40 | -6.83 | -4.3% | 173 | 26.0% | 0.22 | +14.0% |
| `alpha_9345_nasdaq_5m_kalman_efficiency_trend_18_5_0_4_3_30_ls` | NASDAQ | 5m | long_short | -79.0% | -88.8% | 79.2% | -10.54 | -13.69 | -6.28 | -30.3% | 1,373 | 20.0% | 0.45 | +14.0% |
| `alpha_9346_nasdaq_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5_1` | NASDAQ | 5m | short_only | -24.9% | -33.0% | 25.3% | -6.26 | -8.79 | -3.64 | -6.8% | 293 | 22.9% | 0.38 | +14.0% |
| `alpha_9347_nasdaq_15m_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 15m | long_only | -36.3% | -46.8% | 38.4% | -3.29 | -2.24 | -5.05 | -24.5% | 451 | 41.7% | 0.60 | +14.1% |
| `alpha_9348_nasdaq_15m_comp_daily_anch_prev_day_h_agree_lo_eod21` | NASDAQ | 15m | long_only | -2.5% | -3.5% | 5.3% | -1.07 | -0.73 | -3.24 | -1.1% | 34 | 41.2% | 0.64 | +14.1% |
| `alpha_9349_nasdaq_5m_vwap_volume_dislocation_20_1_6_1_25_absorpt` | NASDAQ | 5m | long_short | -75.7% | -86.2% | 75.8% | -18.64 | -22.48 | -13.99 | -34.1% | 1,593 | 30.8% | 0.29 | +14.0% |
| `alpha_9350_nasdaq_30m_gp_sub_ret_8_mul_tanh_wick_0_35_so_eod20` | NASDAQ | 30m | short_only | -28.2% | -37.1% | 29.2% | -3.60 | -4.67 | -2.42 | -8.8% | 326 | 23.9% | 0.59 | +13.9% |
| `alpha_9351_nasdaq_4h_gp_ema20_min2_gt05_wick_4_w_0_45_so` | NASDAQ | 4h | short_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +14.1% |
| `alpha_9352_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | NASDAQ | 15m | long_only | -5.6% | -7.7% | 7.0% | -1.96 | -1.69 | -2.48 | -2.8% | 29 | 37.9% | 0.47 | +14.1% |
| `alpha_9353_nasdaq_5m_hurst_variance_regime_3_36_0_2_2_0_lo` | NASDAQ | 5m | long_only | -94.9% | -98.4% | 94.9% | -32.93 | -34.57 | -31.34 | -63.1% | 2,952 | 11.9% | 0.13 | +14.0% |
| `alpha_9354_nasdaq_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre` | NASDAQ | 5m | long_short | -86.5% | -94.0% | 86.6% | -17.07 | -19.70 | -13.92 | -47.0% | 1,788 | 23.1% | 0.34 | +14.0% |
| `alpha_9355_nasdaq_1h_gp_sub_ema20_fundz_42_min2_0_3_ls` | NASDAQ | 1h | long_short | -18.7% | -25.1% | 25.8% | -1.65 | -1.55 | -1.87 | -8.7% | 126 | 43.6% | 0.66 | +13.9% |
| `alpha_9356_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1` | NASDAQ | 15m | long_only | -14.2% | -19.3% | 14.6% | -3.09 | -2.76 | -3.96 | -8.5% | 68 | 39.7% | 0.37 | +14.1% |
| `alpha_9357_nasdaq_5m_comp_heiken_ma_liquidity_dip_in_so` | NASDAQ | 5m | short_only | -30.0% | -39.3% | 31.2% | -9.81 | -12.72 | -5.70 | -7.6% | 366 | 18.9% | 0.28 | +14.0% |
| `alpha_9358_nasdaq_5m_asia_range_breakout_0_7_20_1_8_so_eod20` | NASDAQ | 5m | short_only | -22.8% | -30.4% | 24.9% | -2.49 | -3.75 | -1.09 | -4.9% | 145 | 32.4% | 0.60 | +14.0% |
| `alpha_9359_nasdaq_15m_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 15m | long_short | -50.4% | -62.5% | 50.7% | -8.23 | -10.05 | -6.54 | -20.7% | 598 | 25.9% | 0.41 | +14.1% |
| `alpha_9360_nasdaq_30m_gp_min2_ret_16_vsurge_20_0_3_ls_eod22` | NASDAQ | 30m | long_short | -85.1% | -93.0% | 85.3% | -12.24 | -15.34 | -7.03 | -31.5% | 1,655 | 22.1% | 0.40 | +13.9% |
| `alpha_9361_nasdaq_30m_gp_ema20_min2_sub_ret_8_eff_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | +0.0% | 0.0% | 0.00 | 0.00 | 0.00 | +0.0% | 0 | 0.0% | 0.00 | +13.9% |
| `alpha_9362_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | NASDAQ | 15m | short_only | -39.1% | -50.1% | 39.6% | -5.50 | -7.69 | -2.78 | -9.7% | 340 | 22.4% | 0.48 | +14.1% |
| `alpha_9363_nasdaq_5m_liquidity_sweep_reversal_40_0_28_6_so` | NASDAQ | 5m | short_only | -66.9% | -78.7% | 67.0% | -15.86 | -18.75 | -11.23 | -24.3% | 1,193 | 20.3% | 0.24 | +14.0% |
| `alpha_9364_nasdaq_5m_comp_kalman_eff_intraday_s_filter_ls_eod21` | NASDAQ | 5m | long_short | -56.8% | -69.2% | 56.8% | -11.82 | -15.32 | -8.50 | -22.5% | 720 | 19.4% | 0.28 | +14.0% |
| `alpha_9365_nasdaq_15m_kalman_efficiency_trend_28_8_0_55_3_30_ls` | NASDAQ | 15m | long_short | -22.7% | -30.3% | 28.5% | -1.68 | -2.28 | -0.70 | -4.2% | 291 | 29.9% | 0.78 | +14.1% |
| `alpha_9366_nasdaq_15m_asia_range_breakout_0_7_20_0_8_lo_eod20` | NASDAQ | 15m | long_only | -11.3% | -15.4% | 19.0% | -1.79 | -2.12 | -0.98 | -1.9% | 122 | 36.9% | 0.68 | +14.1% |
| `alpha_9367_nasdaq_30m_hurst_variance_regime_8_72_0_16_1_8_lo` | NASDAQ | 30m | long_only | -39.0% | -49.9% | 41.4% | -5.38 | -4.22 | -7.62 | -22.6% | 444 | 35.1% | 0.48 | +13.9% |

## 2. Cumulative Top-9 Ranking Board (OOS Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | OOS Sharpe | OOS Ret | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_4824_nasdaq_15m_gp_ema20_min2_min2_fundz_9_0_3_ls` | NASDAQ | 15m | 4.26 | +9.6% | 26.1% | 218 | 0.00 | `2026-12-15` |
| **#2** | `alpha_5187_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 30m | 4.02 | +9.1% | 20.8% | 195 | 0.00 | `2026-12-16` |
| **#3** | `alpha_5595_nasdaq_30m_liquidity_sweep_reversal_60_0_28_10_so` | NASDAQ | 30m | 4.01 | +9.2% | 21.2% | 163 | 0.00 | `2026-12-17` |
| **#4** | `alpha_3083_nasdaq_4h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 4h | 3.92 | +11.8% | 13.5% | 40 | 0.00 | `2026-12-12` |
| **#5** | `alpha_8463_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 30m | 3.89 | +9.4% | 9.0% | 73 | 0.00 | `2026-12-22` |
| **#6** | `alpha_9105_nasdaq_1h_gp_ema20_min2_sub_fundz_9_v_0_35_so` | NASDAQ | 1h | 3.81 | +16.8% | 19.3% | 45 | 0.00 | `2026-12-23` |
| **#7** | `alpha_4317_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | 3.55 | +7.7% | 12.9% | 94 | 0.00 | `2026-12-14` |
| **#8** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |
| **#9** | `alpha_4520_nasdaq_1h_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 1h | 3.46 | +12.0% | 18.4% | 107 | 0.00 | `2026-12-14` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_9141_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_9121_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_9325_nasdaq_1d_gp_ema20_min2_mul_ret_4_vsu_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8889_nasdaq_1d_gp_ema20_min2_ret_16_sub_vo_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_9236_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8834_ethusdt_1h_gp_ema20_min2_fundz_21_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8800_xauusd_30m_asymmetric_semivariance_24_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_9303_nasdaq_1h_gp_ema20_min2_gt05_ret_8_lt_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_9084_ethusdt_15m_gp_ema20_min2_min2_ret_8_vo_0_5_lo_eod0`: เหตุผล `TRADES_LT_30`
- `alpha_8925_nasdaq_1d_gp_ema20_min2_eff_8_gt05_vo_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8873_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo_eod0`: เหตุผล `TRADES_LT_30`
- `alpha_8772_xauusd_1h_gp_ema20_min2_sub_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_8786_xauusd_1d_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_8835_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8967_xauusd_1d_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8764_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_9199_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_9127_nasdaq_1d_gp_ema20_max2_mul_ret_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_9021_ethusdt_1h_gp_ema20_min2_fundz_21_max2_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_9241_ethusdt_1h_gp_ema20_min2_gt10_volr_8_3_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8770_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8806_xauusd_1d_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_9089_ethusdt_4h_gp_ema20_min2_ema20_wick_4_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_9171_xauusd_1d_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8762_xauusd_4h_gp_ema20_min2_ema8_eff_8_re_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_8760_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_9007_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_9293_nasdaq_1d_gp_ema20_min2_ema8_ret_32_s_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_9065_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_9275_ethusdt_1d_gp_ema20_min2_sub_volr_12_4_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_9194_xauusd_30m_gp_ema20_min2_mul_ret_8_wic_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_9017_ethusdt_1d_gp_ema20_min2_sub_ret_4_wic_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8798_xauusd_1d_gp_ema20_min2_add_eff_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_9237_ethusdt_1d_gp_ema20_min2_ret_16_sub_vo_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8810_xauusd_15m_gp_ema20_min2_wick_12_zs24_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_9173_xauusd_4h_gp_ema20_min2_ret_32_sub_re_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_8832_ethusdt_15m_kalman_efficiency_trend_12_5_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_9267_ethusdt_4h_gp_ema20_min2_ema20_ret_16_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_9001_xauusd_1h_gp_sub_ema20_ret_4_min2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_9087_ethusdt_15m_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_9005_xauusd_1d_gp_sub_ema20_neg_ret_8_min2_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE`
- `alpha_8971_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_8993_xauusd_1h_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_9253_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8849_ethusdt_5m_asia_range_breakout_0_7_20_0_0_lo_eod20`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_9217_xauusd_30m_kalman_efficiency_trend_12_8_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_9157_nasdaq_1h_gp_ema20_min2_sub_volr_12_4_0_35_so`: เหตุผล `OOS_NOT_PROFITABLE`
- `alpha_8759_xauusd_30m_gp_ema20_add_max2_wick_12_w_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8803_xauusd_30m_gp_ema20_mul_sub_volr_8_32_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8820_xauusd_5m_gp_ema20_min2_neg_vsurge_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8828_ethusdt_4h_gp_ema20_min2_ret_16_sub_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8829_ethusdt_30m_gp_ema20_min2_mul_fundz_9_w_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8838_ethusdt_1d_gp_ema20_max2_ema20_wick_4_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8848_ethusdt_30m_gp_ema20_min2_ema8_ret_32_m_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8863_ethusdt_30m_gp_ema20_sub_gt05_eff_32_wi_0_45_so_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8887_nasdaq_4h_gp_ema20_min2_max2_ret_8_vo_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8908_nasdaq_15m_gp_ema20_min2_ema20_wick_4_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8910_nasdaq_30m_gp_ema20_gt05_wick_12_0_3_ls_eod22`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8917_nasdaq_30m_gp_ema20_min2_min2_ret_16_r_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8921_nasdaq_4h_gp_ema20_min2_gt10_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8932_nasdaq_30m_gp_ema20_min2_gt05_eff_16_w_0_35_so_eod20`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8939_nasdaq_5m_gp_ema20_min2_add_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8952_nasdaq_30m_gp_min2_diff4_min2_eff_8_vo_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8955_nasdaq_4h_gp_ema20_min2_gt05_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8969_xauusd_4h_gp_ema20_min2_sub_ret_8_ret_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8980_xauusd_30m_gp_ema20_min2_mul_wick_1_wi_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9011_ethusdt_4h_gp_ema20_min2_ltm05_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9012_ethusdt_30m_gp_ema20_min2_mul_eff_16_vs_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9031_ethusdt_30m_gp_ema20_min2_sub_ret_8_fun_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9038_ethusdt_15m_gp_ema20_min2_sub_ret_8_vsu_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9041_ethusdt_5m_gp_ema20_min2_add_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9055_ethusdt_1d_gp_ema20_min2_mul_volr_12_4_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9058_ethusdt_30m_gp_ema20_wick_1_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9075_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9091_nasdaq_4h_gp_ema20_min2_mul_vsurge_36_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9092_nasdaq_30m_gp_ema20_min2_gt05_eff_16_s_0_45_so_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9114_nasdaq_30m_gp_ema20_min2_sub_wick_4_wi_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9123_nasdaq_4h_gp_ema20_min2_min2_ret_8_vo_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9138_nasdaq_30m_gp_ema20_min2_mul_volr_12_4_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9143_nasdaq_5m_gp_ema20_min2_add_volr_6_24_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9148_nasdaq_30m_gp_ema20_add_max2_ret_8_vsu_0_45_so_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9153_nasdaq_4h_gp_ema20_min2_ltm05_eff_32_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9163_nasdaq_1d_gp_neg_min2_ema20_volr_6_24_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9170_xauusd_30m_gp_ema20_mul_gt05_wick_4_vo_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9209_xauusd_30m_gp_ema20_min2_gt05_ret_32_l_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9225_xauusd_5m_gp_ema20_min2_min2_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9231_ethusdt_4h_gp_ema20_min2_mul_fundz_21_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9246_ethusdt_30m_gp_ema20_add_gt05_volr_8_32_0_45_so_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9255_ethusdt_30m_gp_ema20_min2_neg_wick_4_su_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9288_nasdaq_30m_gp_ema20_add_mul_ret_8_wick_0_45_so_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9321_nasdaq_4h_gp_ema20_min2_min2_vsurge_2_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9332_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_so_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9351_nasdaq_4h_gp_ema20_min2_gt05_wick_4_w_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9361_nasdaq_30m_gp_ema20_min2_sub_ret_8_eff_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9158_nasdaq_30m_gp_ema20_add_mul_ret_16_wic_0_35_so_eod20`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9315_nasdaq_30m_gp_ema20_min2_sub_vsurge_36_0_5_lo`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8938_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_lo_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9234_ethusdt_5m_gp_ema20_add_min2_wick_1_wi_0_35_so_eod20`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9193_xauusd_1d_gp_ema20_min2_neg_wick_4_vo_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8915_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9071_ethusdt_15m_gp_ema20_min2_max2_ret_8_wi_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8961_nasdaq_1d_gp_ema20_min2_ret_32_ret_8_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9244_ethusdt_15m_asia_range_breakout_0_7_20_0_0_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8851_ethusdt_15m_gp_ema20_min2_mul_volr_6_24_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9046_ethusdt_30m_gp_ema20_min2_min2_ret_32_w_0_45_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8937_nasdaq_15m_kalman_efficiency_trend_28_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9232_ethusdt_15m_comp_daily_anch_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8792_xauusd_1h_kalman_efficiency_trend_12_8_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9133_nasdaq_15m_kalman_efficiency_trend_28_5_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9210_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8817_xauusd_30m_gp_ema20_ema20_ret_16_0_5_lo_eod0`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8805_xauusd_15m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8883_ethusdt_15m_gp_ema20_min2_add_volr_8_32_0_35_so_eod20`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9298_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8775_xauusd_5m_asia_range_breakout_0_7_20_0_0_lo_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9278_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9068_ethusdt_30m_gp_ema20_add_ret_16_ret_32_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9289_nasdaq_4h_gp_ema20_min2_add_wick_1_wi_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9198_xauusd_15m_gp_ema20_min2_mul_wick_1_wi_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8768_xauusd_30m_kalman_efficiency_trend_12_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9033_ethusdt_15m_asymmetric_semivariance_24_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8973_xauusd_1h_comp_heiken_ma_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8807_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9049_ethusdt_15m_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8985_xauusd_30m_kalman_efficiency_trend_12_8_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8782_xauusd_15m_gp_ema20_min2_mul_ret_32_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8963_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8839_ethusdt_15m_comp_kalman_eff_intraday_s_filter_ls_eod2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9181_xauusd_30m_kalman_efficiency_trend_12_8_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8987_xauusd_4h_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9270_ethusdt_30m_gp_ema20_eff_8_0_5_lo_eod0`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9306_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8812_xauusd_30m_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9126_nasdaq_30m_gp_ema20_min2_ret_32_sub_ef_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9032_ethusdt_15m_asia_range_breakout_0_7_20_0_0_ls_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9179_xauusd_1h_asymmetric_semivariance_24_0_42_momentum_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9112_nasdaq_15m_asia_range_breakout_0_7_20_0_0_ls_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8979_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9339_nasdaq_15m_gp_ema20_min2_ret_32_sub_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8949_nasdaq_1h_gp_ema20_min2_ema20_vsurge_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8880_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9057_ethusdt_1h_hurst_variance_regime_4_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9211_xauusd_1h_comp_heiken_ma_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9015_ethusdt_15m_kalman_efficiency_trend_12_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9108_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8789_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9024_ethusdt_30m_gp_ema20_min2_sub_volr_12_4_0_35_so_eod20`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9230_ethusdt_30m_gp_ema20_min2_add_ret_4_wic_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9040_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8958_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9334_nasdaq_15m_asia_range_breakout_0_7_20_0_8_ls_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9203_xauusd_4h_hurst_variance_regime_8_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8766_xauusd_4h_comp_hurst_vari_donchian_b_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9277_ethusdt_1h_hurst_variance_regime_4_96_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9187_xauusd_4h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9251_ethusdt_15m_asymmetric_semivariance_60_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9259_ethusdt_1h_hurst_variance_regime_4_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9175_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9304_nasdaq_15m_asia_range_breakout_0_7_20_0_0_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9047_ethusdt_4h_gp_ema20_min2_max2_wick_12_0_45_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9274_ethusdt_5m_asia_range_breakout_0_7_20_1_2_ls_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8872_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8771_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9035_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9117_nasdaq_5m_kalman_efficiency_trend_28_5_0_4_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9222_xauusd_15m_asia_range_breakout_0_7_20_0_0_lo_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9027_ethusdt_1h_hurst_variance_regime_4_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8818_xauusd_4h_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9078_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9365_nasdaq_15m_kalman_efficiency_trend_28_8_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9052_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9223_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8991_xauusd_15m_gp_ema20_min2_ret_16_sub_vo_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8997_xauusd_4h_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8940_nasdaq_5m_asia_range_breakout_0_7_20_0_0_ls_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8968_xauusd_30m_gp_ema20_min2_neg_ret_32_su_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9205_xauusd_15m_gp_ema20_min2_ema20_volr_6_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9095_nasdaq_1d_gp_ema20_min2_sub_ret_32_vo_0_35_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9264_ethusdt_15m_asia_range_breakout_0_7_20_0_0_lo_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9219_xauusd_1h_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9053_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9314_nasdaq_30m_gp_ema20_ret_4_0_45_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9317_nasdaq_5m_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9342_nasdaq_15m_gp_ema20_min2_gt05_wick_4_r_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8864_ethusdt_5m_kalman_efficiency_trend_18_3_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8882_ethusdt_1h_hurst_variance_regime_4_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8912_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9097_nasdaq_15m_kalman_efficiency_trend_28_5_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8866_ethusdt_4h_gp_ema20_min2_sub_ret_4_vol_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8825_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8990_xauusd_30m_gp_ema20_min2_ltm05_volr_12_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9151_nasdaq_5m_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8844_ethusdt_1h_hurst_variance_regime_4_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9044_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8920_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9208_xauusd_15m_comp_kalman_eff_intraday_s_filter_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9366_nasdaq_15m_asia_range_breakout_0_7_20_0_8_lo_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9285_ethusdt_30m_hurst_variance_regime_8_96_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8778_xauusd_1h_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9093_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9028_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9338_nasdaq_30m_gp_add_min2_neg_fundz_21_vo_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9018_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9048_ethusdt_15m_comp_kalman_eff_intraday_s_filter_lo_eod2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9281_ethusdt_15m_asymmetric_semivariance_36_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8808_xauusd_1h_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9358_nasdaq_5m_asia_range_breakout_0_7_20_1_8_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8857_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8869_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8903_nasdaq_30m_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8989_xauusd_30m_liquidity_sweep_reversal_16_0_38_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8785_xauusd_30m_gp_ema20_eff_16_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8797_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8891_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9280_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9180_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8847_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8855_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8870_ethusdt_15m_kalman_efficiency_trend_12_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9247_ethusdt_30m_hurst_variance_regime_8_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8819_xauusd_15m_comp_daily_anch_prev_day_h_agree_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9202_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8982_xauusd_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8793_xauusd_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8983_xauusd_1d_hurst_variance_regime_3_96_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8904_nasdaq_15m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9063_ethusdt_15m_asymmetric_semivariance_36_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9252_ethusdt_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_t`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8850_ethusdt_15m_asymmetric_semivariance_24_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9206_xauusd_30m_gp_ema20_min2_ret_8_zs24_ef_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9311_nasdaq_15m_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8780_xauusd_30m_liquidity_sweep_reversal_16_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8773_xauusd_30m_gp_ema20_min2_add_volr_6_24_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8787_xauusd_15m_comp_kalman_eff_session_ga_dip_in_lo_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9104_nasdaq_30m_gp_ema20_min2_sub_ret_16_vo_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8999_xauusd_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9183_xauusd_1d_hurst_variance_regime_3_96_0_2_2_0_so`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9271_ethusdt_5m_asymmetric_semivariance_36_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9191_xauusd_1h_liquidity_sweep_reversal_60_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9080_ethusdt_30m_gp_tanh_fundz_9_0_5_lo_eod0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9302_nasdaq_30m_gp_ema20_min2_fundz_42_neg_0_5_lo_eod0`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9243_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9088_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9119_nasdaq_30m_gp_ema20_min2_max2_ret_32_w_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9196_xauusd_5m_comp_kalman_eff_intraday_s_filter_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9060_ethusdt_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8776_xauusd_1d_hurst_variance_regime_3_72_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9240_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8879_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_ls_eod2`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8822_xauusd_1d_hurst_variance_regime_3_96_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9177_xauusd_4h_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8790_xauusd_4h_hurst_variance_regime_4_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8783_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9120_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9213_xauusd_1d_hurst_variance_regime_4_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9013_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8929_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9318_nasdaq_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9276_ethusdt_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9331_nasdaq_15m_kalman_efficiency_trend_28_8_0_4_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9110_nasdaq_5m_asia_range_breakout_0_7_20_1_2_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8877_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8951_nasdaq_5m_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8824_xauusd_4h_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8794_xauusd_30m_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9355_nasdaq_1h_gp_sub_ema20_fundz_42_min2_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8811_xauusd_15m_gp_ema20_max2_ema20_wick_4_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8821_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9221_xauusd_15m_comp_kalman_eff_vwap_volum_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8853_ethusdt_30m_gp_ema20_min2_eff_8_mul_ret_0_45_so_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8998_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8788_xauusd_5m_gp_ema20_min2_ema8_ret_32_s_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9279_ethusdt_5m_kalman_efficiency_trend_18_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9322_nasdaq_5m_asia_range_breakout_0_7_20_1_2_ls_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9022_ethusdt_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9178_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8994_xauusd_15m_gp_ema20_min2_mul_ret_16_re_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9272_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_so_eod2`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9168_nasdaq_30m_gp_ema20_add_ema20_ret_32_r_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9067_ethusdt_30m_hurst_variance_regime_8_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9172_xauusd_15m_comp_daily_anch_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8874_ethusdt_1d_gp_ema20_min2_ema8_fundz_9_0_35_so`: เหตุผล `LIQUIDATED, TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9010_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9072_ethusdt_5m_asia_range_breakout_0_7_20_1_2_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8833_ethusdt_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9162_nasdaq_5m_asia_range_breakout_0_7_20_0_8_ls_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9301_nasdaq_15m_kalman_efficiency_trend_28_8_0_25_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9149_nasdaq_15m_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9056_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9249_ethusdt_5m_kalman_efficiency_trend_18_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9004_xauusd_15m_comp_kalman_eff_liquidity_dip_in_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9118_nasdaq_15m_gp_ema20_min2_ret_16_sub_vo_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9176_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8976_xauusd_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9214_xauusd_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8986_xauusd_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9284_ethusdt_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9245_ethusdt_5m_liquidity_sweep_reversal_40_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9140_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8960_nasdaq_15m_gp_ema20_min2_max2_ret_32_w_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8779_xauusd_15m_gp_ema20_min2_add_ret_16_wi_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9262_ethusdt_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9115_nasdaq_15m_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8842_ethusdt_5m_kalman_efficiency_trend_18_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9216_xauusd_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9257_ethusdt_15m_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9077_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8970_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8886_nasdaq_30m_gp_ema20_min2_mul_ret_32_wi_0_35_so_eod20`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8769_xauusd_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8804_xauusd_30m_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9350_nasdaq_30m_gp_sub_ret_8_mul_tanh_wick_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9079_ethusdt_5m_kalman_efficiency_trend_18_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9061_ethusdt_15m_liquidity_sweep_reversal_60_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9109_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9059_ethusdt_5m_kalman_efficiency_trend_18_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9352_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9283_ethusdt_5m_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9025_ethusdt_5m_kalman_efficiency_trend_18_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9228_xauusd_15m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8906_nasdaq_5m_asia_range_breakout_0_7_20_0_8_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8867_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9076_ethusdt_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8965_nasdaq_15m_liquidity_sweep_reversal_60_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8928_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9103_nasdaq_15m_liquidity_sweep_reversal_60_0_28_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9227_xauusd_1h_hurst_variance_regime_4_36_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9299_nasdaq_1h_hurst_variance_regime_6_72_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8988_xauusd_5m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9122_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9226_xauusd_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9074_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9212_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8966_xauusd_15m_comp_kalman_eff_intraday_s_filter_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9003_xauusd_30m_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9008_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8878_ethusdt_15m_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8871_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9362_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9029_ethusdt_5m_liquidity_sweep_reversal_40_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9030_ethusdt_5m_asia_range_breakout_0_7_20_0_8_so_eod20`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8846_ethusdt_5m_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9192_xauusd_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8856_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8896_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8943_nasdaq_15m_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8978_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8974_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9256_ethusdt_30m_gp_min2_ema20_wick_12_min2_0_35_so_eod20`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8948_nasdaq_15m_gp_ema20_min2_gt05_wick_4_v_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9250_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9166_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9026_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8843_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8900_nasdaq_30m_gp_sub_ema20_ret_4_add_gt05_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9324_nasdaq_30m_gp_neg_min2_gt05_volr_6_24_0_5_lo_eod0`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9152_nasdaq_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8827_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9014_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9135_nasdaq_1h_hurst_variance_regime_6_48_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8767_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8950_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9348_nasdaq_15m_comp_daily_anch_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8913_nasdaq_15m_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8890_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8931_nasdaq_1h_hurst_variance_regime_6_36_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9239_ethusdt_5m_asymmetric_semivariance_24_0_42_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9023_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8791_xauusd_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9164_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8944_nasdaq_30m_gp_ema20_ema8_max2_fundz_42_0_45_so_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8907_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9096_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_s`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8953_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9185_xauusd_5m_gp_ema20_min2_ltm05_volr_12_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9062_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9346_nasdaq_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9037_ethusdt_30m_hurst_variance_regime_4_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8895_nasdaq_1h_hurst_variance_regime_6_36_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8781_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9083_ethusdt_5m_asymmetric_semivariance_24_0_42_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9132_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9039_ethusdt_15m_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9308_nasdaq_5m_session_gated_reversal_7_13_10_25_0_75_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9297_nasdaq_15m_liquidity_sweep_reversal_60_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8959_nasdaq_1h_hurst_variance_regime_6_48_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8936_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8992_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9188_xauusd_5m_session_gated_reversal_7_13_10_25_0_75_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9189_xauusd_15m_comp_kalman_eff_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8809_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8801_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9019_ethusdt_5m_asymmetric_semivariance_24_0_32_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8933_nasdaq_15m_liquidity_sweep_reversal_60_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9150_nasdaq_15m_comp_kalman_eff_intraday_s_filter_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9098_nasdaq_15m_comp_daily_anch_prev_day_h_agree_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9356_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9099_nasdaq_1h_hurst_variance_regime_6_48_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8865_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8916_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9290_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8899_nasdaq_15m_liquidity_sweep_reversal_40_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9268_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9292_nasdaq_5m_gp_ema20_min2_mul_ret_32_vs_0_35_so_eod20`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9242_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8765_xauusd_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8888_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9042_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9090_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9335_nasdaq_1h_hurst_variance_regime_6_72_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9020_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9169_nasdaq_15m_liquidity_sweep_reversal_60_0_38_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8836_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9197_xauusd_30m_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8777_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8860_ethusdt_15m_hurst_variance_regime_3_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9294_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9043_ethusdt_15m_hurst_variance_regime_3_96_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8815_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8854_ethusdt_30m_hurst_variance_regime_4_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9136_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9160_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9036_ethusdt_5m_comp_kalman_eff_intraday_s_filter_lo_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9347_nasdaq_15m_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9258_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8927_nasdaq_5m_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9102_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8918_nasdaq_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9319_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9313_nasdaq_5m_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9069_ethusdt_5m_liquidity_sweep_reversal_40_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9320_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9100_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8763_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9286_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9134_nasdaq_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9310_nasdaq_15m_comp_intraday_c_prev_day_h_agree_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9139_nasdaq_15m_liquidity_sweep_reversal_60_0_38_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9220_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9190_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9326_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9357_nasdaq_5m_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8942_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8881_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9051_ethusdt_5m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9082_ethusdt_5m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8924_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8892_nasdaq_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9265_ethusdt_5m_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9144_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9345_nasdaq_5m_kalman_efficiency_trend_18_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8831_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9154_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9116_nasdaq_5m_comp_kalman_eff_intraday_s_filter_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9224_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9359_nasdaq_15m_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9307_nasdaq_30m_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8945_nasdaq_30m_hurst_variance_regime_8_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9333_nasdaq_5m_asymmetric_semivariance_24_0_42_momentum_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9182_xauusd_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9344_nasdaq_5m_session_gated_reversal_7_13_10_25_0_75_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9111_nasdaq_30m_hurst_variance_regime_8_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8898_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9106_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9129_nasdaq_5m_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9360_nasdaq_30m_gp_min2_ret_16_vsurge_20_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8868_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9316_nasdaq_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8964_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9094_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8947_nasdaq_5m_liquidity_sweep_reversal_24_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9124_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9161_nasdaq_30m_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9328_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_24_2_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8845_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9064_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8823_xauusd_15m_gp_zs24_min2_ema20_ret_32_s_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8909_nasdaq_30m_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9300_nasdaq_5m_comp_kalman_eff_intraday_s_filter_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8905_nasdaq_5m_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9367_nasdaq_30m_hurst_variance_regime_8_72_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9343_nasdaq_30m_hurst_variance_regime_8_72_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9147_nasdaq_5m_liquidity_sweep_reversal_24_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8926_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8919_nasdaq_5m_kalman_efficiency_trend_18_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9295_nasdaq_5m_asymmetric_semivariance_24_0_32_momentum_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8935_nasdaq_5m_asymmetric_semivariance_24_0_22_momentum_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8996_xauusd_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9145_nasdaq_30m_hurst_variance_regime_4_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9155_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8962_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9174_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9364_nasdaq_5m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9337_nasdaq_5m_liquidity_sweep_reversal_16_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9340_nasdaq_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9263_ethusdt_15m_hurst_variance_regime_3_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8957_nasdaq_5m_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9296_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8884_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9045_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8911_nasdaq_5m_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9113_nasdaq_5m_liquidity_sweep_reversal_24_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9323_nasdaq_15m_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9137_nasdaq_5m_asymmetric_semivariance_24_0_42_momentum_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9238_ethusdt_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9305_nasdaq_5m_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8934_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8954_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9363_nasdaq_5m_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8894_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9050_ethusdt_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8946_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9330_nasdaq_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8799_xauusd_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9146_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9107_nasdaq_5m_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9254_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9312_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8859_ethusdt_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9101_nasdaq_5m_asymmetric_semivariance_24_0_32_momentum_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8897_nasdaq_5m_asymmetric_semivariance_24_0_22_momentum_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9125_nasdaq_15m_hurst_variance_regime_3_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9354_nasdaq_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8902_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9349_nasdaq_5m_vwap_volume_dislocation_20_1_6_1_25_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9073_ethusdt_5m_hurst_variance_regime_3_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8923_nasdaq_15m_hurst_variance_regime_3_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9156_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8876_ethusdt_5m_hurst_variance_regime_3_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9130_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8914_nasdaq_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9353_nasdaq_5m_hurst_variance_regime_3_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9327_nasdaq_5m_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_9159_nasdaq_5m_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

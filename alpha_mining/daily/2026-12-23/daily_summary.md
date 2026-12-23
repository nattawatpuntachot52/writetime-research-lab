# Alpha_mining — Alpha Mining Daily Summary (2026-12-23)

- **Generated (UTC):** `2026-12-23T00:37:04Z`
- **Models Tested Today:** `207` (`ETHUSDT`: 59, `NASDAQ`: 80, `XAUUSD`: 68) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `8965`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=8965` trials = `0.946191`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side).

## 1. โมเดลที่ Mine วันนี้ (2026-12-23 — 207 โมเดล)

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

- `alpha_8889_nasdaq_1d_gp_ema20_min2_ret_16_sub_vo_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_8834_ethusdt_1h_gp_ema20_min2_fundz_21_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8800_xauusd_30m_asymmetric_semivariance_24_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8925_nasdaq_1d_gp_ema20_min2_eff_8_gt05_vo_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8873_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo_eod0`: เหตุผล `TRADES_LT_30`
- `alpha_8772_xauusd_1h_gp_ema20_min2_sub_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_8786_xauusd_1d_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30`
- `alpha_8835_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8764_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_8770_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8806_xauusd_1d_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8762_xauusd_4h_gp_ema20_min2_ema8_eff_8_re_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_8760_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30`
- `alpha_8798_xauusd_1d_gp_ema20_min2_add_eff_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8810_xauusd_15m_gp_ema20_min2_wick_12_zs24_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8832_ethusdt_15m_kalman_efficiency_trend_12_5_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE`
- `alpha_8849_ethusdt_5m_asia_range_breakout_0_7_20_0_0_lo_eod20`: เหตุผล `OOS_NOT_PROFITABLE`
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
- `alpha_8938_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_lo_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8915_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8961_nasdaq_1d_gp_ema20_min2_ret_32_ret_8_0_3_ls`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8851_ethusdt_15m_gp_ema20_min2_mul_volr_6_24_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8937_nasdaq_15m_kalman_efficiency_trend_28_3_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8792_xauusd_1h_kalman_efficiency_trend_12_8_0_25_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8817_xauusd_30m_gp_ema20_ema20_ret_16_0_5_lo_eod0`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8805_xauusd_15m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8883_ethusdt_15m_gp_ema20_min2_add_volr_8_32_0_35_so_eod20`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8775_xauusd_5m_asia_range_breakout_0_7_20_0_0_lo_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8768_xauusd_30m_kalman_efficiency_trend_12_5_0_55_3_30_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8807_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8782_xauusd_15m_gp_ema20_min2_mul_ret_32_vo_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8963_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8839_ethusdt_15m_comp_kalman_eff_intraday_s_filter_ls_eod2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8812_xauusd_30m_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8949_nasdaq_1h_gp_ema20_min2_ema20_vsurge_0_3_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8880_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8789_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8958_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8766_xauusd_4h_comp_hurst_vari_donchian_b_filter_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8872_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8771_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8818_xauusd_4h_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8940_nasdaq_5m_asia_range_breakout_0_7_20_0_0_ls_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8864_ethusdt_5m_kalman_efficiency_trend_18_3_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8882_ethusdt_1h_hurst_variance_regime_4_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8912_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8866_ethusdt_4h_gp_ema20_min2_sub_ret_4_vol_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8825_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8844_ethusdt_1h_hurst_variance_regime_4_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8920_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8778_xauusd_1h_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8808_xauusd_1h_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8857_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8869_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8903_nasdaq_30m_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8785_xauusd_30m_gp_ema20_eff_16_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8797_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8891_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8847_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8855_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8870_ethusdt_15m_kalman_efficiency_trend_12_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8819_xauusd_15m_comp_daily_anch_prev_day_h_agree_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8793_xauusd_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8904_nasdaq_15m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8850_ethusdt_15m_asymmetric_semivariance_24_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8780_xauusd_30m_liquidity_sweep_reversal_16_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8773_xauusd_30m_gp_ema20_min2_add_volr_6_24_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8787_xauusd_15m_comp_kalman_eff_session_ga_dip_in_lo_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8776_xauusd_1d_hurst_variance_regime_3_72_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8879_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_ls_eod2`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8822_xauusd_1d_hurst_variance_regime_3_96_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8790_xauusd_4h_hurst_variance_regime_4_72_0_16_1_8_ls`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8783_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8929_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8877_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8951_nasdaq_5m_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8824_xauusd_4h_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8794_xauusd_30m_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8811_xauusd_15m_gp_ema20_max2_ema20_wick_4_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8821_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8853_ethusdt_30m_gp_ema20_min2_eff_8_mul_ret_0_45_so_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8788_xauusd_5m_gp_ema20_min2_ema8_ret_32_s_0_5_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8874_ethusdt_1d_gp_ema20_min2_ema8_fundz_9_0_35_so`: เหตุผล `LIQUIDATED, TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8833_ethusdt_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8960_nasdaq_15m_gp_ema20_min2_max2_ret_32_w_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8779_xauusd_15m_gp_ema20_min2_add_ret_16_wi_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8842_ethusdt_5m_kalman_efficiency_trend_18_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8886_nasdaq_30m_gp_ema20_min2_mul_ret_32_wi_0_35_so_eod20`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8769_xauusd_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8804_xauusd_30m_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8906_nasdaq_5m_asia_range_breakout_0_7_20_0_8_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8867_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8965_nasdaq_15m_liquidity_sweep_reversal_60_0_28_10_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8928_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8878_ethusdt_15m_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8871_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8846_ethusdt_5m_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8856_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8896_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8943_nasdaq_15m_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8948_nasdaq_15m_gp_ema20_min2_gt05_wick_4_v_0_35_so_eod20`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8843_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8900_nasdaq_30m_gp_sub_ema20_ret_4_add_gt05_0_3_ls_eod22`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8827_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8767_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8950_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8913_nasdaq_15m_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8890_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8931_nasdaq_1h_hurst_variance_regime_6_36_0_2_2_0_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8791_xauusd_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8944_nasdaq_30m_gp_ema20_ema8_max2_fundz_42_0_45_so_eod21`: เหตุผล `TRADES_LT_30, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8907_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8953_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8895_nasdaq_1h_hurst_variance_regime_6_36_0_16_1_8_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8781_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8959_nasdaq_1h_hurst_variance_regime_6_48_0_12_1_6_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8936_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8809_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8801_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8933_nasdaq_15m_liquidity_sweep_reversal_60_0_28_6_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8865_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8916_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8899_nasdaq_15m_liquidity_sweep_reversal_40_0_38_16_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8765_xauusd_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8888_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8836_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8777_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8860_ethusdt_15m_hurst_variance_regime_3_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8815_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8854_ethusdt_30m_hurst_variance_regime_4_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8927_nasdaq_5m_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8918_nasdaq_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24_f`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8763_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8942_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8881_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8924_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8892_nasdaq_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8831_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8945_nasdaq_30m_hurst_variance_regime_8_36_0_2_2_0_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8898_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8868_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8964_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8947_nasdaq_5m_liquidity_sweep_reversal_24_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8845_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8823_xauusd_15m_gp_zs24_min2_ema20_ret_32_s_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8909_nasdaq_30m_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8905_nasdaq_5m_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8926_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8919_nasdaq_5m_kalman_efficiency_trend_18_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8935_nasdaq_5m_asymmetric_semivariance_24_0_22_momentum_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8962_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8957_nasdaq_5m_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8884_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8911_nasdaq_5m_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8934_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8954_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8894_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8946_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8799_xauusd_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8859_ethusdt_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8897_nasdaq_5m_asymmetric_semivariance_24_0_22_momentum_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8902_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8923_nasdaq_15m_hurst_variance_regime_3_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8876_ethusdt_5m_hurst_variance_regime_3_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`
- `alpha_8914_nasdaq_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, OOS_NOT_PROFITABLE, OOS_SHARPE_LE_0`

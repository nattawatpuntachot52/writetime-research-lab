# Alpha_mining — Alpha Mining Daily Summary (2026-12-23)

- **Generated (UTC):** `2026-12-27T17:02:04Z`
- **Models Tested Today:** `609` (`ETHUSDT`: 197, `NASDAQ`: 240, `XAUUSD`: 172) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `11208`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=11208` trials = `0.95172`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, Box Inventory Cap Max 1 oz XAU / 100 oz XAG, Cash Ref $1,000, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-23 — 609 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_8759_xauusd_30m_gp_ema20_add_max2_wick_12_w_0_5_lo_eod0` | XAUUSD | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +79.3% |
| `alpha_8760_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_so` | XAUUSD | 1d | short_only | -4.7% | $-468 | -0.8% | 16.9% | -0.08 | -0.12 | 6 | 16.7% | 0.78 | +90.7% |
| `alpha_8761_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | XAUUSD | 15m | short_only | -6.0% | $-601 | -2.5% | 10.6% | -0.68 | -0.96 | 281 | 45.5% | 0.83 | +53.2% |
| `alpha_8762_xauusd_4h_gp_ema20_min2_ema8_eff_8_re_0_5_lo` | XAUUSD | 4h | long_only | +5.0% | $+502 | +1.0% | 8.0% | 0.20 | 0.32 | 10 | 40.0% | 1.94 | +99.1% |
| `alpha_8763_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea` | XAUUSD | 5m | long_only | -52.9% | $-5,292 | -40.0% | 53.5% | -4.49 | -4.75 | 1,575 | 49.5% | 0.60 | +8.7% |
| `alpha_8764_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt` | XAUUSD | 1d | long_only | +15.6% | $+1,562 | +2.5% | 2.6% | 0.79 | 1.52 | 6 | 66.7% | 10.02 | +90.7% |
| `alpha_8765_xauusd_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | XAUUSD | 15m | short_only | -71.9% | $-7,189 | -40.3% | 72.2% | -4.51 | -6.03 | 2,198 | 26.5% | 0.60 | +53.2% |
| `alpha_8766_xauusd_4h_comp_hurst_vari_donchian_b_filter_lo` | XAUUSD | 4h | long_only | -10.9% | $-1,090 | -2.3% | 21.6% | -0.21 | -0.26 | 167 | 40.7% | 0.86 | +99.1% |
| `alpha_8767_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa` | XAUUSD | 5m | long_only | -32.9% | $-3,293 | -23.7% | 37.8% | -2.09 | -2.40 | 153 | 51.6% | 0.55 | +8.7% |
| `alpha_8768_xauusd_30m_kalman_efficiency_trend_12_5_0_55_3_30_ls` | XAUUSD | 30m | long_short | -28.2% | $-2,823 | -10.4% | 36.9% | -0.47 | -0.65 | 791 | 32.5% | 0.90 | +79.3% |
| `alpha_8769_xauusd_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21` | XAUUSD | 15m | long_short | -32.3% | $-3,225 | -14.6% | 32.7% | -1.94 | -2.47 | 631 | 42.3% | 0.69 | +53.2% |
| `alpha_8770_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_l` | XAUUSD | 30m | long_short | -41.7% | $-4,166 | -16.4% | 55.9% | -0.83 | -1.28 | 1,777 | 31.7% | 0.88 | +79.3% |
| `alpha_8771_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | XAUUSD | 5m | long_only | -10.2% | $-1,021 | -7.0% | 20.7% | -0.71 | -1.18 | 392 | 34.4% | 0.89 | +8.7% |
| `alpha_8772_xauusd_1h_gp_ema20_min2_sub_volr_12_4_0_5_lo` | XAUUSD | 1h | long_only | +0.5% | $+47 | +0.1% | 0.7% | 0.60 | 8.91 | 2 | 50.0% | 14.50 | +99.6% |
| `alpha_8773_xauusd_30m_gp_ema20_min2_add_volr_6_24_0_3_ls_eod22` | XAUUSD | 30m | long_short | -22.2% | $-2,222 | -8.0% | 24.7% | -1.84 | -2.15 | 243 | 39.1% | 0.48 | +79.3% |
| `alpha_8774_xauusd_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | XAUUSD | 4h | short_only | +0.9% | $+92 | +0.2% | 9.5% | 0.06 | 0.10 | 85 | 40.0% | 1.04 | +99.1% |
| `alpha_8775_xauusd_5m_asia_range_breakout_0_7_20_0_0_lo_eod20` | XAUUSD | 5m | long_only | -5.3% | $-528 | -3.6% | 20.1% | -0.29 | -0.38 | 295 | 49.5% | 0.94 | +8.7% |
| `alpha_8776_xauusd_1d_hurst_variance_regime_3_72_0_2_2_0_so` | XAUUSD | 1d | short_only | -10.2% | $-1,018 | -1.8% | 14.1% | -0.42 | -0.58 | 35 | 42.9% | 0.65 | +90.7% |
| `alpha_8777_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | XAUUSD | 5m | short_only | -25.3% | $-2,529 | -17.9% | 25.3% | -5.14 | -5.18 | 475 | 32.0% | 0.32 | +8.7% |
| `alpha_8778_xauusd_1h_comp_rsi_regime_ibs_revers_dip_in_ls` | XAUUSD | 1h | long_short | -48.0% | $-4,796 | -15.1% | 48.4% | -1.30 | -1.77 | 3,380 | 50.1% | 0.86 | +99.6% |
| `alpha_8779_xauusd_15m_gp_ema20_min2_add_ret_16_wi_0_3_ls_eod22` | XAUUSD | 15m | long_short | -56.5% | $-5,655 | -28.7% | 58.0% | -2.05 | -2.91 | 1,655 | 33.1% | 0.76 | +53.2% |
| `alpha_8780_xauusd_30m_liquidity_sweep_reversal_16_0_28_10_lo` | XAUUSD | 30m | long_only | -24.1% | $-2,406 | -8.7% | 36.7% | -0.69 | -0.90 | 1,077 | 49.5% | 0.89 | +79.3% |
| `alpha_8781_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | XAUUSD | 5m | long_only | -31.4% | $-3,144 | -22.6% | 33.1% | -3.87 | -5.00 | 938 | 32.1% | 0.63 | +8.7% |
| `alpha_8782_xauusd_15m_gp_ema20_min2_mul_ret_32_vo_0_3_ls` | XAUUSD | 15m | long_short | -37.5% | $-3,754 | -17.4% | 41.0% | -1.18 | -1.79 | 1,007 | 33.4% | 0.82 | +53.2% |
| `alpha_8783_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | XAUUSD | 15m | short_only | -25.4% | $-2,540 | -11.2% | 26.5% | -1.21 | -1.59 | 287 | 46.7% | 0.73 | +53.2% |
| `alpha_8784_xauusd_4h_kalman_efficiency_trend_18_5_0_25_3_30_lo` | XAUUSD | 4h | long_only | +25.1% | $+2,512 | +4.6% | 25.2% | 0.41 | 0.56 | 115 | 45.2% | 1.32 | +99.1% |
| `alpha_8785_xauusd_30m_gp_ema20_eff_16_0_3_ls_eod22` | XAUUSD | 30m | long_short | -16.1% | $-1,606 | -5.7% | 26.5% | -0.41 | -0.61 | 678 | 39.7% | 0.92 | +79.3% |
| `alpha_8786_xauusd_1d_comp_heiken_ma_liquidity_dip_in_so` | XAUUSD | 1d | short_only | -5.2% | $-525 | -0.9% | 8.2% | -0.37 | -0.47 | 12 | 41.7% | 0.50 | +90.7% |
| `alpha_8787_xauusd_15m_comp_kalman_eff_session_ga_dip_in_lo_eod21` | XAUUSD | 15m | long_only | -0.4% | $-42 | -0.2% | 0.5% | -0.93 | -0.92 | 4 | 0.0% | 0.00 | +53.2% |
| `alpha_8788_xauusd_5m_gp_ema20_min2_ema8_ret_32_s_0_5_lo` | XAUUSD | 5m | long_only | +1.8% | $+178 | +1.2% | 3.8% | 0.43 | 0.97 | 92 | 34.8% | 1.27 | +8.7% |
| `alpha_8789_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l` | XAUUSD | 5m | long_short | -13.7% | $-1,366 | -9.5% | 15.2% | -2.44 | -2.94 | 298 | 38.3% | 0.59 | +8.7% |
| `alpha_8790_xauusd_4h_hurst_variance_regime_4_72_0_16_1_8_ls` | XAUUSD | 4h | long_short | -44.1% | $-4,410 | -11.0% | 45.4% | -1.10 | -1.43 | 762 | 40.0% | 0.76 | +99.1% |
| `alpha_8791_xauusd_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | XAUUSD | 15m | long_short | -76.0% | $-7,605 | -44.0% | 76.9% | -4.08 | -5.24 | 3,177 | 29.9% | 0.70 | +53.2% |
| `alpha_8792_xauusd_1h_kalman_efficiency_trend_12_8_0_25_3_30_lo` | XAUUSD | 1h | long_only | +7.5% | $+749 | +1.8% | 24.1% | 0.20 | 0.27 | 380 | 35.3% | 1.07 | +99.6% |
| `alpha_8793_xauusd_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21` | XAUUSD | 5m | long_only | -5.9% | $-587 | -4.0% | 7.4% | -1.32 | -1.50 | 83 | 31.3% | 0.50 | +8.7% |
| `alpha_8794_xauusd_30m_vwap_volume_dislocation_20_2_0_1_45_absorp` | XAUUSD | 30m | long_short | -19.0% | $-1,902 | -6.8% | 24.5% | -1.04 | -1.28 | 410 | 57.3% | 0.76 | +79.3% |
| `alpha_8795_xauusd_30m_gp_ema20_min2_mul_wick_12_w_0_45_so_eod21` | XAUUSD | 30m | short_only | -14.6% | $-1,460 | -5.1% | 18.7% | -0.40 | -0.66 | 429 | 37.8% | 0.89 | +79.3% |
| `alpha_8796_xauusd_30m_comp_asymmetric_vwap_volum_dip_in_so` | XAUUSD | 30m | short_only | +2.8% | $+284 | +0.9% | 7.0% | 0.22 | 0.48 | 92 | 39.1% | 1.15 | +79.3% |
| `alpha_8797_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | XAUUSD | 15m | long_short | -22.1% | $-2,209 | -9.6% | 25.9% | -1.27 | -1.60 | 644 | 46.7% | 0.79 | +53.2% |
| `alpha_8798_xauusd_1d_gp_ema20_min2_add_eff_16_wi_0_3_ls` | XAUUSD | 1d | long_short | -3.5% | $-346 | -0.6% | 19.1% | -0.01 | -0.01 | 10 | 40.0% | 0.88 | +90.7% |
| `alpha_8799_xauusd_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre` | XAUUSD | 5m | short_only | -79.1% | $-7,912 | -65.4% | 79.2% | -8.29 | -9.54 | 3,797 | 26.6% | 0.56 | +8.7% |
| `alpha_8800_xauusd_30m_asymmetric_semivariance_24_0_22_momentum_s` | XAUUSD | 30m | short_only | -51.3% | $-5,133 | -21.3% | 65.6% | -1.30 | -2.05 | 1,016 | 29.8% | 0.74 | +79.3% |
| `alpha_8801_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | XAUUSD | 5m | long_only | -38.4% | $-3,842 | -28.0% | 38.9% | -3.62 | -4.01 | 993 | 48.9% | 0.63 | +8.7% |
| `alpha_8802_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 4h | short_only | -8.4% | $-837 | -1.7% | 22.1% | -0.20 | -0.30 | 206 | 43.2% | 0.91 | +99.1% |
| `alpha_8803_xauusd_30m_gp_ema20_mul_sub_volr_8_32_0_5_lo_eod0` | XAUUSD | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +79.3% |
| `alpha_8804_xauusd_30m_hurst_variance_regime_3_48_0_12_1_6_lo` | XAUUSD | 30m | long_only | -31.3% | $-3,129 | -11.7% | 47.8% | -1.09 | -1.39 | 2,974 | 46.2% | 0.89 | +79.3% |
| `alpha_8805_xauusd_15m_comp_kalman_eff_prev_day_h_agree_so_eod21` | XAUUSD | 15m | short_only | -0.5% | $-47 | -0.2% | 2.7% | -0.11 | -0.18 | 66 | 36.4% | 0.95 | +53.2% |
| `alpha_8806_xauusd_1d_kalman_efficiency_trend_40_8_0_25_3_30_so` | XAUUSD | 1d | short_only | -5.0% | $-504 | -0.9% | 26.1% | -0.04 | -0.06 | 11 | 27.3% | 0.83 | +90.7% |
| `alpha_8807_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | XAUUSD | 5m | long_short | +0.3% | $+27 | +0.2% | 14.6% | 0.08 | 0.15 | 528 | 34.1% | 1.01 | +8.7% |
| `alpha_8808_xauusd_1h_comp_rsi_regime_liquidity_dip_in_lo` | XAUUSD | 1h | long_only | -22.2% | $-2,224 | -6.1% | 24.6% | -1.20 | -1.52 | 253 | 36.8% | 0.64 | +99.6% |
| `alpha_8809_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | XAUUSD | 5m | short_only | -21.5% | $-2,147 | -15.1% | 21.5% | -4.26 | -4.50 | 432 | 38.4% | 0.42 | +8.7% |
| `alpha_8810_xauusd_15m_gp_ema20_min2_wick_12_zs24_0_3_ls` | XAUUSD | 15m | long_short | -53.4% | $-5,344 | -26.7% | 64.6% | -1.24 | -1.74 | 1,056 | 44.0% | 0.81 | +53.2% |
| `alpha_8811_xauusd_15m_gp_ema20_max2_ema20_wick_4_0_3_ls_eod22` | XAUUSD | 15m | long_short | -10.8% | $-1,082 | -4.5% | 14.7% | -0.68 | -0.89 | 441 | 44.9% | 0.85 | +53.2% |
| `alpha_8812_xauusd_30m_liquidity_sweep_reversal_16_0_28_16_so` | XAUUSD | 30m | short_only | -53.9% | $-5,394 | -22.7% | 59.2% | -1.70 | -2.17 | 981 | 48.2% | 0.74 | +79.3% |
| `alpha_8813_xauusd_5m_asia_range_breakout_0_7_20_0_8_lo_eod20` | XAUUSD | 5m | long_only | -0.5% | $-53 | -0.4% | 7.6% | -0.03 | -0.04 | 156 | 46.1% | 0.99 | +8.7% |
| `alpha_8814_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt` | XAUUSD | 1d | long_short | -4.1% | $-409 | -0.7% | 37.7% | -0.01 | -0.01 | 33 | 42.4% | 0.96 | +90.7% |
| `alpha_8815_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | XAUUSD | 5m | short_only | -29.6% | $-2,958 | -21.2% | 29.6% | -2.81 | -4.53 | 881 | 24.4% | 0.67 | +8.7% |
| `alpha_8816_xauusd_1h_kalman_efficiency_trend_12_8_0_4_3_30_lo` | XAUUSD | 1h | long_only | +11.8% | $+1,177 | +2.8% | 22.4% | 0.27 | 0.37 | 319 | 36.7% | 1.11 | +99.6% |
| `alpha_8817_xauusd_30m_gp_ema20_ema20_ret_16_0_5_lo_eod0` | XAUUSD | 30m | long_only | +14.8% | $+1,481 | +4.7% | 11.4% | 0.52 | 0.84 | 310 | 43.2% | 1.17 | +79.3% |
| `alpha_8818_xauusd_4h_hurst_variance_regime_8_48_0_16_1_8_lo` | XAUUSD | 4h | long_only | -21.3% | $-2,126 | -4.7% | 26.9% | -0.46 | -0.64 | 395 | 42.8% | 0.84 | +99.1% |
| `alpha_8819_xauusd_15m_comp_daily_anch_prev_day_h_agree_ls_eod21` | XAUUSD | 15m | long_short | -11.0% | $-1,098 | -4.6% | 11.3% | -1.41 | -1.93 | 242 | 38.4% | 0.66 | +53.2% |
| `alpha_8820_xauusd_5m_gp_ema20_min2_neg_vsurge_12_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +8.7% |
| `alpha_8821_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa` | XAUUSD | 5m | short_only | -8.0% | $-801 | -5.5% | 13.3% | -0.52 | -0.68 | 180 | 55.0% | 0.88 | +8.7% |
| `alpha_8822_xauusd_1d_hurst_variance_regime_3_96_0_12_1_6_so` | XAUUSD | 1d | short_only | -33.8% | $-3,376 | -6.6% | 33.8% | -1.02 | -1.35 | 64 | 35.9% | 0.33 | +90.7% |
| `alpha_8823_xauusd_15m_gp_zs24_min2_ema20_ret_32_s_0_3_ls_eod22` | XAUUSD | 15m | long_short | -99.5% | $-9,955 | -88.9% | 99.6% | -9.58 | -9.57 | 13,108 | 33.9% | 0.59 | +53.2% |
| `alpha_8824_xauusd_4h_comp_hurst_vari_liquidity_dip_in_ls` | XAUUSD | 4h | long_short | -51.4% | $-5,143 | -13.5% | 56.5% | -1.15 | -1.49 | 309 | 43.7% | 0.62 | +99.1% |
| `alpha_8825_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l` | XAUUSD | 5m | long_only | -7.9% | $-787 | -5.4% | 9.0% | -1.66 | -1.91 | 156 | 42.3% | 0.60 | +8.7% |
| `alpha_8826_xauusd_30m_asymmetric_semivariance_24_0_42_momentum_l` | XAUUSD | 30m | long_short | -29.9% | $-2,993 | -11.2% | 44.0% | -0.56 | -0.88 | 1,398 | 32.0% | 0.91 | +79.3% |
| `alpha_8827_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | ETHUSDT | 15m | short_only | -50.2% | $-5,023 | -24.7% | 51.2% | -2.05 | -2.31 | 285 | 43.9% | 0.55 | -50.0% |
| `alpha_8828_ethusdt_4h_gp_ema20_min2_ret_16_sub_vo_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -63.7% |
| `alpha_8829_ethusdt_30m_gp_ema20_min2_mul_fundz_9_w_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_8830_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -20.4% | $-2,038 | -7.3% | 41.3% | -0.41 | -0.65 | 304 | 37.8% | 0.89 | -32.9% |
| `alpha_8831_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_me` | ETHUSDT | 5m | long_short | -98.1% | $-9,812 | -93.2% | 98.2% | -7.18 | -7.28 | 3,360 | 52.2% | 0.60 | -40.2% |
| `alpha_8832_ethusdt_15m_kalman_efficiency_trend_12_5_0_55_3_30_lo` | ETHUSDT | 15m | long_only | -38.3% | $-3,830 | -17.8% | 50.9% | -0.33 | -0.63 | 752 | 29.5% | 0.94 | -50.0% |
| `alpha_8833_ethusdt_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_t` | ETHUSDT | 15m | short_only | -73.6% | $-7,356 | -41.8% | 76.5% | -1.46 | -2.24 | 2,202 | 32.8% | 0.86 | -50.0% |
| `alpha_8834_ethusdt_1h_gp_ema20_min2_fundz_21_sub_0_3_ls` | ETHUSDT | 1h | long_short | -89.2% | $-8,920 | -42.7% | 95.4% | -0.74 | -0.98 | 427 | 47.3% | 0.81 | +22.0% |
| `alpha_8835_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | ETHUSDT | 5m | long_only | -44.5% | $-4,453 | -32.9% | 52.0% | -1.51 | -1.77 | 225 | 62.2% | 0.71 | -40.2% |
| `alpha_8836_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_s` | ETHUSDT | 5m | short_only | -97.1% | $-9,706 | -90.8% | 97.4% | -5.12 | -6.34 | 2,844 | 29.4% | 0.68 | -40.2% |
| `alpha_8837_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | ETHUSDT | 5m | long_only | -7.4% | $-738 | -5.1% | 32.4% | -0.05 | -0.09 | 372 | 33.9% | 0.99 | -40.2% |
| `alpha_8838_ethusdt_1d_gp_ema20_max2_ema20_wick_4_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +142.8% |
| `alpha_8839_ethusdt_15m_comp_kalman_eff_intraday_s_filter_ls_eod2` | ETHUSDT | 15m | long_short | -48.8% | $-4,878 | -23.8% | 57.4% | -0.76 | -1.15 | 1,440 | 37.1% | 0.91 | -50.0% |
| `alpha_8840_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_thrust` | ETHUSDT | 15m | long_only | -32.4% | $-3,236 | -14.7% | 47.9% | -0.82 | -1.37 | 515 | 36.5% | 0.85 | -50.0% |
| `alpha_8841_ethusdt_30m_gp_ema20_min2_mul_volr_8_32_0_35_so_eod20` | ETHUSDT | 30m | short_only | -32.2% | $-3,221 | -12.1% | 49.9% | -0.14 | -0.22 | 861 | 38.7% | 0.98 | -32.9% |
| `alpha_8842_ethusdt_5m_kalman_efficiency_trend_18_3_0_4_3_30_ls` | ETHUSDT | 5m | long_short | -87.4% | $-8,739 | -75.4% | 90.0% | -2.73 | -3.73 | 2,117 | 27.9% | 0.79 | -40.2% |
| `alpha_8843_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | ETHUSDT | 5m | long_only | -24.1% | $-2,412 | -17.1% | 26.9% | -2.15 | -2.49 | 344 | 47.1% | 0.65 | -40.2% |
| `alpha_8844_ethusdt_1h_hurst_variance_regime_4_48_0_2_2_0_so` | ETHUSDT | 1h | short_only | -88.6% | $-8,857 | -41.9% | 90.7% | -1.90 | -2.40 | 1,349 | 37.7% | 0.71 | +22.0% |
| `alpha_8845_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | short_only | -88.3% | $-8,832 | -76.7% | 88.5% | -6.80 | -7.88 | 2,034 | 29.9% | 0.63 | -40.2% |
| `alpha_8846_ethusdt_5m_liquidity_sweep_reversal_40_0_28_10_so` | ETHUSDT | 5m | short_only | -82.7% | $-8,269 | -69.5% | 83.7% | -4.21 | -4.75 | 1,961 | 46.4% | 0.67 | -40.2% |
| `alpha_8847_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 15m | long_short | -39.0% | $-3,897 | -18.2% | 48.8% | -1.12 | -1.47 | 678 | 48.1% | 0.83 | -50.0% |
| `alpha_8848_ethusdt_30m_gp_ema20_min2_ema8_ret_32_m_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_8849_ethusdt_5m_asia_range_breakout_0_7_20_0_0_lo_eod20` | ETHUSDT | 5m | long_only | +2.2% | $+216 | +1.5% | 34.3% | 0.21 | 0.34 | 316 | 45.9% | 1.04 | -40.2% |
| `alpha_8850_ethusdt_15m_asymmetric_semivariance_24_0_22_contraria` | ETHUSDT | 15m | long_only | -90.3% | $-9,034 | -61.3% | 92.2% | -1.72 | -2.21 | 1,542 | 52.9% | 0.79 | -50.0% |
| `alpha_8851_ethusdt_15m_gp_ema20_min2_mul_volr_6_24_0_3_ls_eod22` | ETHUSDT | 15m | long_short | -15.3% | $-1,530 | -6.5% | 49.8% | 0.02 | 0.03 | 981 | 39.0% | 1.00 | -50.0% |
| `alpha_8852_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | -13.3% | $-1,329 | -3.5% | 21.9% | -0.37 | -0.48 | 89 | 49.4% | 0.81 | +22.0% |
| `alpha_8853_ethusdt_30m_gp_ema20_min2_eff_8_mul_ret_0_45_so_eod21` | ETHUSDT | 30m | short_only | -28.9% | $-2,886 | -10.7% | 55.0% | -0.21 | -0.33 | 668 | 41.3% | 0.96 | -32.9% |
| `alpha_8854_ethusdt_30m_hurst_variance_regime_4_36_0_2_2_0_ls` | ETHUSDT | 30m | long_short | -99.5% | $-9,949 | -82.7% | 99.6% | -4.08 | -4.89 | 4,469 | 38.4% | 0.71 | -32.9% |
| `alpha_8855_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21` | ETHUSDT | 5m | long_only | -10.4% | $-1,036 | -7.1% | 12.2% | -1.47 | -1.82 | 62 | 33.9% | 0.51 | -40.2% |
| `alpha_8856_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_ls` | ETHUSDT | 15m | long_short | -94.4% | $-9,439 | -69.0% | 94.5% | -2.76 | -3.26 | 1,802 | 50.9% | 0.73 | -50.0% |
| `alpha_8857_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 15m | long_short | -58.6% | $-5,862 | -30.1% | 64.3% | -1.30 | -1.60 | 699 | 49.6% | 0.80 | -50.0% |
| `alpha_8858_ethusdt_5m_gp_ema20_min2_max2_vsurge_3_0_5_lo` | ETHUSDT | 5m | long_only | +1.5% | $+154 | +1.0% | 11.6% | 0.16 | 0.25 | 33 | 48.5% | 1.12 | -40.2% |
| `alpha_8859_ethusdt_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | ETHUSDT | 5m | short_only | -98.0% | $-9,800 | -93.0% | 98.0% | -9.13 | -9.52 | 3,744 | 27.8% | 0.59 | -40.2% |
| `alpha_8860_ethusdt_15m_hurst_variance_regime_3_96_0_16_1_8_lo` | ETHUSDT | 15m | long_only | -98.7% | $-9,867 | -82.7% | 98.7% | -6.52 | -6.87 | 3,104 | 34.2% | 0.54 | -50.0% |
| `alpha_8861_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_lo_eod21` | ETHUSDT | 15m | long_only | -24.9% | $-2,488 | -11.0% | 38.7% | -0.61 | -0.91 | 364 | 46.1% | 0.87 | -50.0% |
| `alpha_8862_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -31.5% | $-3,151 | -11.8% | 49.2% | -0.55 | -0.84 | 301 | 38.5% | 0.86 | -32.9% |
| `alpha_8863_ethusdt_30m_gp_ema20_sub_gt05_eff_32_wi_0_45_so_eod21` | ETHUSDT | 30m | short_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_8864_ethusdt_5m_kalman_efficiency_trend_18_3_0_55_3_30_ls` | ETHUSDT | 5m | long_short | -73.5% | $-7,349 | -59.3% | 78.7% | -1.85 | -2.75 | 1,616 | 29.3% | 0.83 | -40.2% |
| `alpha_8865_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 5m | long_short | -54.1% | $-5,413 | -41.0% | 54.3% | -3.05 | -3.49 | 509 | 42.6% | 0.62 | -40.2% |
| `alpha_8866_ethusdt_4h_gp_ema20_min2_sub_ret_4_vol_0_45_so` | ETHUSDT | 4h | short_only | -20.5% | $-2,046 | -4.5% | 52.3% | -0.10 | -0.13 | 31 | 51.6% | 0.85 | -63.7% |
| `alpha_8867_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t` | ETHUSDT | 15m | long_short | -82.0% | $-8,204 | -50.2% | 84.0% | -1.35 | -2.02 | 3,200 | 33.1% | 0.89 | -50.0% |
| `alpha_8868_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_l` | ETHUSDT | 5m | long_short | -99.9% | $-9,991 | -99.1% | 99.9% | -7.21 | -8.03 | 6,328 | 26.2% | 0.67 | -40.2% |
| `alpha_8869_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 15m | short_only | -68.9% | $-6,895 | -37.8% | 74.0% | -1.48 | -1.68 | 420 | 59.0% | 0.72 | -50.0% |
| `alpha_8870_ethusdt_15m_kalman_efficiency_trend_12_8_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -55.8% | $-5,577 | -28.2% | 63.5% | -0.56 | -1.01 | 1,072 | 30.5% | 0.91 | -50.0% |
| `alpha_8871_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me` | ETHUSDT | 5m | long_only | -57.9% | $-5,793 | -44.4% | 61.9% | -2.37 | -2.71 | 955 | 57.0% | 0.74 | -40.2% |
| `alpha_8872_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 1h | short_only | -67.0% | $-6,701 | -24.2% | 69.5% | -1.20 | -1.38 | 514 | 50.2% | 0.73 | +22.0% |
| `alpha_8873_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +3.7% | $+370 | +1.2% | 4.9% | 0.40 | 1.02 | 12 | 58.3% | 1.89 | -32.9% |
| `alpha_8874_ethusdt_1d_gp_ema20_min2_ema8_fundz_9_0_35_so` | ETHUSDT | 1d | short_only | -100.0% | $-10,000 | -100.0% | 100.0% | -0.00 | -0.00 | 18 | 50.0% | 0.52 | +142.8% |
| `alpha_8875_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1` | ETHUSDT | 5m | long_short | -5.2% | $-522 | -3.6% | 36.0% | 0.07 | 0.14 | 537 | 33.0% | 1.01 | -40.2% |
| `alpha_8876_ethusdt_5m_hurst_variance_regime_3_36_0_12_1_6_lo` | ETHUSDT | 5m | long_only | -100.0% | $-9,999 | -99.8% | 100.0% | -18.72 | -13.76 | 9,769 | 32.3% | 0.45 | -40.2% |
| `alpha_8877_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | ETHUSDT | 5m | short_only | -17.3% | $-1,727 | -12.1% | 20.2% | -1.39 | -1.64 | 332 | 51.8% | 0.74 | -40.2% |
| `alpha_8878_ethusdt_15m_liquidity_sweep_reversal_60_0_28_16_ls` | ETHUSDT | 15m | long_short | -93.8% | $-9,375 | -67.6% | 94.4% | -2.28 | -2.75 | 1,585 | 54.1% | 0.76 | -50.0% |
| `alpha_8879_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_ls_eod2` | ETHUSDT | 15m | long_short | -3.0% | $-303 | -1.2% | 3.5% | -1.45 | -1.48 | 9 | 11.1% | 0.09 | -50.0% |
| `alpha_8880_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria` | ETHUSDT | 15m | long_only | -89.4% | $-8,941 | -59.8% | 92.1% | -1.92 | -2.35 | 1,375 | 55.3% | 0.76 | -50.0% |
| `alpha_8881_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | long_only | -88.4% | $-8,835 | -76.7% | 88.8% | -6.39 | -7.55 | 1,902 | 29.2% | 0.59 | -40.2% |
| `alpha_8882_ethusdt_1h_hurst_variance_regime_4_72_0_12_1_6_so` | ETHUSDT | 1h | short_only | -92.3% | $-9,230 | -47.4% | 94.2% | -1.82 | -2.27 | 1,854 | 41.0% | 0.75 | +22.0% |
| `alpha_8883_ethusdt_15m_gp_ema20_min2_add_volr_8_32_0_35_so_eod20` | ETHUSDT | 15m | short_only | +2.8% | $+281 | +1.1% | 4.3% | 0.44 | 0.69 | 25 | 60.0% | 1.45 | -50.0% |
| `alpha_8884_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 5m | long_short | -98.8% | $-9,882 | -95.1% | 98.8% | -8.60 | -8.48 | 4,183 | 51.8% | 0.58 | -40.2% |
| `alpha_8885_ethusdt_5m_asia_range_breakout_0_7_20_0_8_ls_eod20` | ETHUSDT | 5m | long_short | -2.9% | $-285 | -1.9% | 9.1% | -0.18 | -0.45 | 51 | 31.4% | 0.88 | -40.2% |
| `alpha_8886_nasdaq_30m_gp_ema20_min2_mul_ret_32_wi_0_35_so_eod20` | NASDAQ | 30m | short_only | -6.0% | $-597 | -8.3% | 7.3% | -2.11 | -2.18 | 12 | 25.0% | 0.14 | +15.5% |
| `alpha_8887_nasdaq_4h_gp_ema20_min2_max2_ret_8_vo_0_45_so` | NASDAQ | 4h | short_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8888_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | NASDAQ | 15m | short_only | -14.4% | $-1,437 | -19.6% | 15.3% | -4.03 | -4.48 | 115 | 35.6% | 0.38 | +15.7% |
| `alpha_8889_nasdaq_1d_gp_ema20_min2_ret_16_sub_vo_0_35_so` | NASDAQ | 1d | short_only | +2.9% | $+287 | +4.1% | 11.8% | 0.32 | 0.51 | 3 | 33.3% | 1.46 | +15.8% |
| `alpha_8890_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | NASDAQ | 5m | short_only | -27.3% | $-2,729 | -36.1% | 28.4% | -4.09 | -6.33 | 197 | 21.3% | 0.51 | +15.5% |
| `alpha_8891_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 30m | short_only | -27.3% | $-2,726 | -36.1% | 27.5% | -3.49 | -4.67 | 204 | 32.4% | 0.56 | +15.5% |
| `alpha_8892_nasdaq_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr` | NASDAQ | 15m | short_only | -56.0% | $-5,599 | -68.4% | 56.2% | -8.45 | -9.42 | 654 | 19.9% | 0.40 | +15.7% |
| `alpha_8893_nasdaq_15m_kalman_efficiency_trend_28_3_0_4_3_30_ls` | NASDAQ | 15m | long_short | -20.2% | $-2,022 | -27.2% | 28.6% | -1.72 | -2.54 | 269 | 28.6% | 0.77 | +15.7% |
| `alpha_8894_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | NASDAQ | 5m | long_short | -64.6% | $-6,458 | -76.7% | 65.0% | -10.88 | -10.13 | 1,067 | 32.4% | 0.40 | +15.5% |
| `alpha_8895_nasdaq_1h_hurst_variance_regime_6_36_0_16_1_8_so` | NASDAQ | 1h | short_only | -27.1% | $-2,709 | -35.8% | 28.3% | -3.69 | -4.55 | 283 | 32.5% | 0.54 | +15.5% |
| `alpha_8896_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | NASDAQ | 15m | short_only | -23.8% | $-2,378 | -31.7% | 24.9% | -3.19 | -3.48 | 88 | 44.3% | 0.44 | +15.7% |
| `alpha_8897_nasdaq_5m_asymmetric_semivariance_24_0_22_momentum_ls` | NASDAQ | 5m | long_short | -96.3% | $-9,627 | -99.0% | 96.3% | -18.31 | -13.80 | 3,098 | 18.5% | 0.37 | +15.5% |
| `alpha_8898_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 5m | long_only | -13.7% | $-1,367 | -18.7% | 13.9% | -7.53 | -7.22 | 182 | 28.6% | 0.22 | +15.5% |
| `alpha_8899_nasdaq_15m_liquidity_sweep_reversal_40_0_38_16_lo` | NASDAQ | 15m | long_only | -24.0% | $-2,405 | -32.1% | 25.7% | -2.85 | -3.22 | 220 | 42.7% | 0.57 | +15.7% |
| `alpha_8900_nasdaq_30m_gp_sub_ema20_ret_4_add_gt05_0_3_ls_eod22` | NASDAQ | 30m | long_short | -3.0% | $-305 | -4.3% | 5.1% | -0.80 | -1.10 | 64 | 34.4% | 0.76 | +15.5% |
| `alpha_8901_nasdaq_1h_gp_ema20_min2_sub_ret_32_vo_0_35_so` | NASDAQ | 1h | short_only | -8.6% | $-865 | -11.9% | 22.2% | -0.43 | -0.66 | 78 | 34.6% | 0.85 | +15.5% |
| `alpha_8902_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | NASDAQ | 5m | long_only | -52.1% | $-5,206 | -64.4% | 52.1% | -14.62 | -12.00 | 625 | 19.8% | 0.25 | +15.5% |
| `alpha_8903_nasdaq_30m_kalman_efficiency_trend_40_8_0_55_3_30_lo` | NASDAQ | 30m | long_only | -8.5% | $-846 | -11.7% | 17.6% | -0.91 | -1.37 | 68 | 35.3% | 0.76 | +15.5% |
| `alpha_8904_nasdaq_15m_comp_kalman_eff_intraday_s_filter_ls_eod21` | NASDAQ | 15m | long_short | -33.5% | $-3,347 | -43.6% | 34.6% | -5.34 | -6.84 | 330 | 23.0% | 0.47 | +15.7% |
| `alpha_8905_nasdaq_5m_comp_heiken_ma_donchian_b_filter_so` | NASDAQ | 5m | short_only | -69.9% | $-6,991 | -81.5% | 69.9% | -10.90 | -11.31 | 1,081 | 19.9% | 0.39 | +15.5% |
| `alpha_8906_nasdaq_5m_asia_range_breakout_0_7_20_0_8_so_eod20` | NASDAQ | 5m | short_only | -16.6% | $-1,657 | -22.5% | 18.5% | -2.85 | -3.61 | 97 | 27.8% | 0.49 | +15.5% |
| `alpha_8907_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_thrust` | NASDAQ | 15m | long_short | -54.0% | $-5,400 | -66.4% | 55.8% | -7.18 | -8.12 | 688 | 27.0% | 0.49 | +15.7% |
| `alpha_8908_nasdaq_15m_gp_ema20_min2_ema20_wick_4_0_5_lo_eod0` | NASDAQ | 15m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8909_nasdaq_30m_hurst_variance_regime_8_36_0_16_1_8_lo` | NASDAQ | 30m | long_only | -38.7% | $-3,868 | -49.7% | 41.1% | -5.26 | -5.79 | 470 | 36.4% | 0.53 | +15.5% |
| `alpha_8910_nasdaq_30m_gp_ema20_gt05_wick_12_0_3_ls_eod22` | NASDAQ | 30m | long_short | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8911_nasdaq_5m_liquidity_sweep_reversal_24_0_28_10_so` | NASDAQ | 5m | short_only | -70.7% | $-7,072 | -82.2% | 71.1% | -14.10 | -11.95 | 1,277 | 25.5% | 0.30 | +15.5% |
| `alpha_8912_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_so_eod21` | NASDAQ | 5m | short_only | -7.8% | $-783 | -10.8% | 8.2% | -4.31 | -4.77 | 62 | 17.7% | 0.20 | +15.5% |
| `alpha_8913_nasdaq_15m_asymmetric_semivariance_36_0_32_contrarian` | NASDAQ | 15m | long_short | -38.6% | $-3,856 | -49.6% | 39.5% | -3.34 | -4.12 | 596 | 46.5% | 0.67 | +15.7% |
| `alpha_8914_nasdaq_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre` | NASDAQ | 5m | long_short | -98.1% | $-9,806 | -99.6% | 98.1% | -31.49 | -16.39 | 3,710 | 17.7% | 0.26 | +15.5% |
| `alpha_8915_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | -1.2% | $-124 | -1.7% | 3.2% | -0.54 | -0.74 | 34 | 47.1% | 0.86 | +15.5% |
| `alpha_8916_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | NASDAQ | 15m | long_only | -16.7% | $-1,666 | -22.6% | 17.6% | -2.84 | -3.05 | 113 | 43.4% | 0.52 | +15.7% |
| `alpha_8917_nasdaq_30m_gp_ema20_min2_min2_ret_16_r_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8918_nasdaq_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24_f` | NASDAQ | 5m | short_only | -4.6% | $-457 | -6.4% | 4.6% | -3.74 | -3.86 | 31 | 22.6% | 0.17 | +15.5% |
| `alpha_8919_nasdaq_5m_kalman_efficiency_trend_18_5_0_25_3_30_ls` | NASDAQ | 5m | long_short | -83.4% | $-8,338 | -92.0% | 83.7% | -11.70 | -11.01 | 1,580 | 20.5% | 0.44 | +15.5% |
| `alpha_8920_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21` | NASDAQ | 15m | long_short | -13.8% | $-1,383 | -18.9% | 15.8% | -2.56 | -3.88 | 187 | 33.7% | 0.59 | +15.7% |
| `alpha_8921_nasdaq_4h_gp_ema20_min2_gt10_volr_8_3_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8922_nasdaq_30m_gp_ema20_min2_max2_wick_1_w_0_45_so_eod21` | NASDAQ | 30m | short_only | -9.6% | $-961 | -13.2% | 11.4% | -2.68 | -3.68 | 46 | 17.4% | 0.38 | +15.5% |
| `alpha_8923_nasdaq_15m_hurst_variance_regime_3_96_0_12_1_6_ls` | NASDAQ | 15m | long_short | -91.8% | $-9,179 | -97.0% | 91.9% | -18.61 | -13.64 | 2,654 | 21.5% | 0.32 | +15.7% |
| `alpha_8924_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l` | NASDAQ | 5m | long_only | -18.0% | $-1,797 | -24.3% | 18.6% | -4.18 | -4.39 | 138 | 39.9% | 0.38 | +15.5% |
| `alpha_8925_nasdaq_1d_gp_ema20_min2_eff_8_gt05_vo_0_3_ls` | NASDAQ | 1d | long_short | +4.3% | $+430 | +6.1% | 4.9% | 0.64 | 1.24 | 1 | 100.0% | 999.00 | +15.8% |
| `alpha_8926_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | NASDAQ | 15m | long_short | -69.8% | $-6,976 | -81.4% | 70.2% | -9.22 | -9.53 | 975 | 22.9% | 0.43 | +15.7% |
| `alpha_8927_nasdaq_5m_comp_hurst_vari_vwap_volum_dip_in_so` | NASDAQ | 5m | short_only | -38.1% | $-3,811 | -49.0% | 38.3% | -8.07 | -8.07 | 560 | 27.1% | 0.36 | +15.5% |
| `alpha_8928_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | NASDAQ | 15m | long_short | -13.6% | $-1,363 | -18.6% | 15.5% | -4.48 | -4.97 | 97 | 34.0% | 0.36 | +15.7% |
| `alpha_8929_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 30m | long_only | -20.3% | $-2,028 | -27.3% | 26.1% | -2.75 | -3.71 | 200 | 31.0% | 0.62 | +15.5% |
| `alpha_8930_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_l` | NASDAQ | 5m | long_only | -16.6% | $-1,655 | -22.4% | 24.8% | -2.05 | -3.61 | 222 | 27.5% | 0.73 | +15.5% |
| `alpha_8931_nasdaq_1h_hurst_variance_regime_6_36_0_2_2_0_so` | NASDAQ | 1h | short_only | -25.1% | $-2,510 | -33.4% | 26.4% | -3.92 | -4.62 | 254 | 34.2% | 0.52 | +15.5% |
| `alpha_8932_nasdaq_30m_gp_ema20_min2_gt05_eff_16_w_0_35_so_eod20` | NASDAQ | 30m | short_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8933_nasdaq_15m_liquidity_sweep_reversal_60_0_28_6_lo` | NASDAQ | 15m | long_only | -21.8% | $-2,182 | -29.2% | 23.7% | -3.26 | -3.65 | 288 | 39.6% | 0.56 | +15.7% |
| `alpha_8934_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea` | NASDAQ | 5m | long_only | -56.4% | $-5,644 | -68.9% | 56.8% | -9.19 | -8.57 | 756 | 34.7% | 0.33 | +15.5% |
| `alpha_8935_nasdaq_5m_asymmetric_semivariance_24_0_22_momentum_so` | NASDAQ | 5m | short_only | -80.4% | $-8,037 | -89.8% | 80.6% | -11.99 | -11.23 | 1,350 | 20.4% | 0.37 | +15.5% |
| `alpha_8936_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 5m | short_only | -13.6% | $-1,364 | -18.6% | 13.8% | -7.20 | -7.20 | 198 | 26.8% | 0.26 | +15.5% |
| `alpha_8937_nasdaq_15m_kalman_efficiency_trend_28_3_0_55_3_30_ls` | NASDAQ | 15m | long_short | -8.8% | $-885 | -12.2% | 18.6% | -0.75 | -1.20 | 198 | 32.3% | 0.87 | +15.7% |
| `alpha_8938_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_lo_eod21` | NASDAQ | 15m | long_only | -0.9% | $-94 | -1.3% | 1.3% | -1.27 | -1.29 | 5 | 40.0% | 0.17 | +15.7% |
| `alpha_8939_nasdaq_5m_gp_ema20_min2_add_volr_12_4_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8940_nasdaq_5m_asia_range_breakout_0_7_20_0_0_ls_eod20` | NASDAQ | 5m | long_short | -16.3% | $-1,630 | -22.1% | 20.6% | -1.29 | -1.77 | 248 | 37.5% | 0.82 | +15.5% |
| `alpha_8941_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | +3.1% | $+312 | +4.4% | 2.9% | 0.93 | 1.60 | 33 | 60.6% | 1.41 | +15.5% |
| `alpha_8942_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | NASDAQ | 15m | long_short | -32.5% | $-3,255 | -42.5% | 33.3% | -4.71 | -5.06 | 254 | 39.4% | 0.48 | +15.7% |
| `alpha_8943_nasdaq_15m_asymmetric_semivariance_36_0_42_contrarian` | NASDAQ | 15m | long_short | -35.0% | $-3,499 | -45.4% | 36.9% | -3.36 | -4.03 | 480 | 44.8% | 0.64 | +15.7% |
| `alpha_8944_nasdaq_30m_gp_ema20_ema8_max2_fundz_42_0_45_so_eod21` | NASDAQ | 30m | short_only | -0.7% | $-67 | -0.9% | 1.0% | -1.83 | -1.83 | 4 | 0.0% | 0.00 | +15.5% |
| `alpha_8945_nasdaq_30m_hurst_variance_regime_8_36_0_2_2_0_lo` | NASDAQ | 30m | long_only | -39.8% | $-3,982 | -51.0% | 42.5% | -5.39 | -5.91 | 417 | 31.6% | 0.48 | +15.5% |
| `alpha_8946_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | NASDAQ | 5m | long_only | -46.2% | $-4,625 | -58.2% | 46.3% | -12.68 | -11.55 | 521 | 16.9% | 0.26 | +15.5% |
| `alpha_8947_nasdaq_5m_liquidity_sweep_reversal_24_0_28_16_so` | NASDAQ | 5m | short_only | -66.5% | $-6,653 | -78.5% | 66.8% | -10.79 | -10.42 | 1,076 | 29.5% | 0.37 | +15.5% |
| `alpha_8948_nasdaq_15m_gp_ema20_min2_gt05_wick_4_v_0_35_so_eod20` | NASDAQ | 15m | short_only | -9.4% | $-945 | -13.0% | 10.1% | -3.22 | -3.69 | 62 | 27.4% | 0.32 | +15.7% |
| `alpha_8949_nasdaq_1h_gp_ema20_min2_ema20_vsurge_0_3_ls` | NASDAQ | 1h | long_short | -13.4% | $-1,335 | -18.2% | 14.4% | -2.19 | -2.83 | 69 | 33.3% | 0.50 | +15.5% |
| `alpha_8950_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa` | NASDAQ | 5m | long_short | -34.3% | $-3,428 | -44.6% | 36.2% | -3.74 | -3.99 | 162 | 53.1% | 0.49 | +15.5% |
| `alpha_8951_nasdaq_5m_kalman_efficiency_trend_28_5_0_25_3_30_so` | NASDAQ | 5m | short_only | -51.4% | $-5,143 | -63.7% | 51.7% | -6.32 | -7.89 | 560 | 20.2% | 0.47 | +15.5% |
| `alpha_8952_nasdaq_30m_gp_min2_diff4_min2_eff_8_vo_0_5_lo_eod0` | NASDAQ | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_8953_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 15m | long_short | -30.5% | $-3,050 | -40.0% | 31.9% | -5.68 | -6.46 | 333 | 28.8% | 0.46 | +15.7% |
| `alpha_8954_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre` | NASDAQ | 5m | short_only | -74.6% | $-7,463 | -85.4% | 74.7% | -15.86 | -13.26 | 1,301 | 19.7% | 0.32 | +15.5% |
| `alpha_8955_nasdaq_4h_gp_ema20_min2_gt05_volr_8_3_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_8956_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_lo_eod21` | NASDAQ | 15m | long_only | -9.7% | $-967 | -13.3% | 14.1% | -2.07 | -3.59 | 113 | 30.1% | 0.55 | +15.7% |
| `alpha_8957_nasdaq_5m_comp_heiken_ma_donchian_b_filter_lo` | NASDAQ | 5m | long_only | -69.8% | $-6,980 | -81.4% | 70.9% | -11.00 | -10.91 | 1,165 | 20.8% | 0.40 | +15.5% |
| `alpha_8958_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | NASDAQ | 5m | long_short | -21.8% | $-2,181 | -29.2% | 26.7% | -2.60 | -4.35 | 256 | 28.5% | 0.69 | +15.5% |
| `alpha_8959_nasdaq_1h_hurst_variance_regime_6_48_0_12_1_6_so` | NASDAQ | 1h | short_only | -32.0% | $-3,196 | -41.8% | 32.2% | -4.03 | -4.82 | 310 | 35.5% | 0.51 | +15.5% |
| `alpha_8960_nasdaq_15m_gp_ema20_min2_max2_ret_32_w_0_35_so_eod20` | NASDAQ | 15m | short_only | -17.1% | $-1,710 | -23.2% | 17.5% | -2.67 | -3.57 | 162 | 32.1% | 0.57 | +15.7% |
| `alpha_8961_nasdaq_1d_gp_ema20_min2_ret_32_ret_8_0_3_ls` | NASDAQ | 1d | long_short | -7.7% | $-772 | -10.7% | 15.4% | -0.48 | -0.70 | 5 | 20.0% | 0.34 | +15.8% |
| `alpha_8962_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l` | NASDAQ | 5m | long_short | -32.1% | $-3,208 | -41.9% | 32.5% | -7.12 | -7.16 | 305 | 31.8% | 0.35 | +15.5% |
| `alpha_8963_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 30m | long_only | -11.1% | $-1,112 | -15.3% | 14.8% | -2.43 | -3.31 | 129 | 33.3% | 0.60 | +15.5% |
| `alpha_8964_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | NASDAQ | 5m | long_only | -39.5% | $-3,947 | -50.6% | 40.6% | -5.89 | -6.06 | 485 | 37.3% | 0.43 | +15.5% |
| `alpha_8965_nasdaq_15m_liquidity_sweep_reversal_60_0_28_10_lo` | NASDAQ | 15m | long_only | -17.9% | $-1,791 | -24.2% | 21.9% | -2.24 | -2.65 | 241 | 39.4% | 0.66 | +15.7% |
| `alpha_8966_xauusd_15m_comp_kalman_eff_intraday_s_filter_lo_eod21` | XAUUSD | 15m | long_only | -32.4% | $-3,242 | -14.7% | 32.9% | -2.89 | -3.61 | 535 | 34.2% | 0.58 | +52.6% |
| `alpha_8967_xauusd_1d_kalman_efficiency_trend_40_8_0_4_3_30_so` | XAUUSD | 1d | short_only | -3.5% | $-348 | -0.6% | 26.1% | -0.02 | -0.03 | 9 | 33.3% | 0.91 | +89.9% |
| `alpha_8968_xauusd_30m_gp_ema20_min2_neg_ret_32_su_0_3_ls_eod22` | XAUUSD | 30m | long_short | -53.1% | $-5,309 | -22.2% | 60.8% | -1.54 | -2.20 | 768 | 45.2% | 0.71 | +78.6% |
| `alpha_8969_xauusd_4h_gp_ema20_min2_sub_ret_8_ret_0_5_lo` | XAUUSD | 4h | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +98.3% |
| `alpha_8970_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | XAUUSD | 5m | long_only | -10.1% | $-1,007 | -6.9% | 11.4% | -1.58 | -1.82 | 451 | 45.7% | 0.70 | +8.2% |
| `alpha_8971_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti` | XAUUSD | 1d | long_only | +2.5% | $+255 | +0.4% | 2.2% | 0.27 | 0.42 | 3 | 66.7% | 10.11 | +89.9% |
| `alpha_8972_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | XAUUSD | 15m | short_only | +1.5% | $+152 | +0.6% | 12.4% | 0.15 | 0.22 | 373 | 49.1% | 1.03 | +52.6% |
| `alpha_8973_xauusd_1h_comp_heiken_ma_vwap_volum_filter_ls` | XAUUSD | 1h | long_short | -59.6% | $-5,962 | -20.3% | 59.9% | -1.71 | -2.45 | 1,521 | 35.9% | 0.77 | +98.8% |
| `alpha_8974_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | XAUUSD | 5m | long_only | -27.3% | $-2,732 | -19.4% | 29.3% | -3.03 | -3.79 | 745 | 27.8% | 0.64 | +8.2% |
| `alpha_8975_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_l` | XAUUSD | 30m | long_only | +33.5% | $+3,351 | +10.1% | 26.3% | 0.77 | 1.33 | 871 | 36.9% | 1.17 | +78.6% |
| `alpha_8976_xauusd_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_s` | XAUUSD | 5m | short_only | -12.4% | $-1,238 | -8.6% | 16.9% | -0.65 | -1.26 | 431 | 26.4% | 0.89 | +8.2% |
| `alpha_8977_xauusd_4h_kalman_efficiency_trend_40_3_0_55_3_30_ls` | XAUUSD | 4h | long_short | +39.1% | $+3,911 | +6.8% | 14.1% | 0.59 | 0.89 | 58 | 41.4% | 1.79 | +98.3% |
| `alpha_8978_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_short | -22.9% | $-2,292 | -10.0% | 24.3% | -1.75 | -2.30 | 339 | 44.0% | 0.64 | +52.6% |
| `alpha_8979_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust` | XAUUSD | 4h | short_only | -14.2% | $-1,419 | -3.0% | 27.7% | -0.33 | -0.46 | 183 | 43.2% | 0.85 | +98.3% |
| `alpha_8980_xauusd_30m_gp_ema20_min2_mul_wick_1_wi_0_5_lo_eod0` | XAUUSD | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +78.6% |
| `alpha_8981_xauusd_5m_gp_ema20_min2_max2_volr_12_0_5_lo` | XAUUSD | 5m | long_only | +0.5% | $+49 | +0.3% | 4.0% | 0.14 | 0.27 | 46 | 37.0% | 1.08 | +8.2% |
| `alpha_8982_xauusd_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean` | XAUUSD | 5m | short_only | -32.4% | $-3,241 | -23.3% | 33.3% | -2.71 | -2.99 | 624 | 53.5% | 0.61 | +8.2% |
| `alpha_8983_xauusd_1d_hurst_variance_regime_3_96_0_16_1_8_so` | XAUUSD | 1d | short_only | -25.8% | $-2,584 | -4.9% | 26.9% | -0.84 | -1.11 | 41 | 29.3% | 0.29 | +89.9% |
| `alpha_8984_xauusd_15m_asia_range_breakout_0_7_20_0_0_ls_eod20` | XAUUSD | 15m | long_short | +8.3% | $+835 | +3.3% | 15.3% | 0.31 | 0.46 | 776 | 44.5% | 1.06 | +52.6% |
| `alpha_8985_xauusd_30m_kalman_efficiency_trend_12_8_0_25_3_30_ls` | XAUUSD | 30m | long_short | -28.3% | $-2,829 | -10.5% | 36.0% | -0.44 | -0.66 | 1,151 | 29.4% | 0.93 | +78.6% |
| `alpha_8986_xauusd_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | XAUUSD | 15m | long_only | -47.0% | $-4,703 | -22.7% | 47.4% | -2.84 | -4.02 | 1,577 | 31.4% | 0.72 | +52.6% |
| `alpha_8987_xauusd_4h_comp_hurst_vari_liquidity_dip_in_lo` | XAUUSD | 4h | long_only | -7.9% | $-787 | -1.6% | 17.4% | -0.16 | -0.22 | 140 | 51.4% | 0.91 | +98.3% |
| `alpha_8988_xauusd_5m_comp_kalman_eff_intraday_s_filter_ls_eod21` | XAUUSD | 5m | long_short | -31.4% | $-3,136 | -22.5% | 32.4% | -2.88 | -3.86 | 1,154 | 31.3% | 0.73 | +8.2% |
| `alpha_8989_xauusd_30m_liquidity_sweep_reversal_16_0_38_6_so` | XAUUSD | 30m | short_only | -43.7% | $-4,369 | -17.4% | 46.8% | -2.08 | -2.62 | 1,219 | 44.7% | 0.73 | +78.6% |
| `alpha_8990_xauusd_30m_gp_ema20_min2_ltm05_volr_12_0_35_so_eod20` | XAUUSD | 30m | short_only | -34.9% | $-3,488 | -13.3% | 36.5% | -2.07 | -2.61 | 360 | 38.6% | 0.56 | +78.6% |
| `alpha_8991_xauusd_15m_gp_ema20_min2_ret_16_sub_vo_0_3_ls` | XAUUSD | 15m | long_short | -65.1% | $-6,508 | -34.8% | 67.1% | -2.07 | -2.92 | 1,032 | 36.2% | 0.70 | +52.6% |
| `alpha_8992_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l` | XAUUSD | 5m | long_only | -17.2% | $-1,716 | -12.0% | 18.7% | -2.58 | -2.93 | 238 | 42.9% | 0.52 | +8.2% |
| `alpha_8993_xauusd_1h_kalman_efficiency_trend_12_8_0_55_3_30_lo` | XAUUSD | 1h | long_only | +6.5% | $+645 | +1.6% | 22.6% | 0.18 | 0.25 | 289 | 36.7% | 1.08 | +98.8% |
| `alpha_8994_xauusd_15m_gp_ema20_min2_mul_ret_16_re_0_3_ls_eod22` | XAUUSD | 15m | long_short | -9.9% | $-985 | -4.1% | 10.2% | -2.64 | -2.89 | 118 | 27.1% | 0.30 | +52.6% |
| `alpha_8995_xauusd_1d_comp_heiken_ma_ibs_revers_dip_in_so` | XAUUSD | 1d | short_only | -13.0% | $-1,302 | -2.3% | 22.8% | -0.30 | -0.40 | 87 | 51.7% | 0.78 | +89.9% |
| `alpha_8996_xauusd_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre` | XAUUSD | 5m | long_only | -68.7% | $-6,867 | -54.4% | 68.9% | -7.66 | -8.47 | 2,586 | 28.0% | 0.56 | +8.2% |
| `alpha_8997_xauusd_4h_hurst_variance_regime_8_48_0_2_2_0_lo` | XAUUSD | 4h | long_only | -22.4% | $-2,239 | -4.9% | 27.5% | -0.56 | -0.79 | 331 | 39.9% | 0.80 | +98.3% |
| `alpha_8998_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | short_only | -15.7% | $-1,572 | -6.7% | 16.0% | -1.85 | -2.19 | 190 | 43.7% | 0.54 | +52.6% |
| `alpha_8999_xauusd_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt` | XAUUSD | 30m | long_short | -2.7% | $-266 | -0.9% | 9.5% | -0.25 | -0.32 | 112 | 53.6% | 0.88 | +78.6% |
| `alpha_9000_xauusd_5m_asia_range_breakout_0_7_20_0_0_ls_eod20` | XAUUSD | 5m | long_short | +16.9% | $+1,688 | +11.1% | 10.9% | 0.75 | 1.09 | 480 | 46.9% | 1.13 | +8.2% |
| `alpha_9001_xauusd_1h_gp_sub_ema20_ret_4_min2_gt0_0_5_lo` | XAUUSD | 1h | long_only | +0.7% | $+72 | +0.2% | 3.8% | 0.10 | 0.13 | 9 | 55.6% | 1.21 | +98.8% |
| `alpha_9002_xauusd_30m_gp_ema20_min2_mul_ret_16_re_0_3_ls_eod22` | XAUUSD | 30m | long_short | -12.0% | $-1,196 | -4.1% | 17.4% | -0.74 | -0.97 | 295 | 43.4% | 0.78 | +78.6% |
| `alpha_9003_xauusd_30m_comp_asymmetric_ibs_revers_dip_in_ls` | XAUUSD | 30m | long_short | -55.9% | $-5,592 | -23.8% | 58.9% | -1.85 | -2.52 | 4,508 | 48.0% | 0.82 | +78.6% |
| `alpha_9004_xauusd_15m_comp_kalman_eff_liquidity_dip_in_lo_eod21` | XAUUSD | 15m | long_only | -19.6% | $-1,963 | -8.5% | 21.9% | -1.45 | -1.79 | 349 | 44.1% | 0.69 | +52.6% |
| `alpha_9005_xauusd_1d_gp_sub_ema20_neg_ret_8_min2_0_3_ls` | XAUUSD | 1d | long_short | +7.5% | $+746 | +1.2% | 26.4% | 0.15 | 0.25 | 26 | 65.4% | 1.24 | +89.9% |
| `alpha_9006_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | XAUUSD | 5m | short_only | -7.1% | $-712 | -4.9% | 8.9% | -1.73 | -2.09 | 131 | 47.3% | 0.61 | +8.2% |
| `alpha_9007_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_s` | XAUUSD | 30m | short_only | -55.9% | $-5,593 | -23.8% | 61.0% | -1.72 | -2.69 | 826 | 29.1% | 0.67 | +78.6% |
| `alpha_9008_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | XAUUSD | 15m | long_only | -23.9% | $-2,394 | -10.5% | 25.4% | -1.78 | -2.08 | 293 | 43.7% | 0.61 | +52.6% |
| `alpha_9009_xauusd_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -1.7% | $-166 | -0.3% | 17.8% | -0.03 | -0.04 | 120 | 44.2% | 0.99 | +98.3% |
| `alpha_9010_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 15m | short_only | -35.3% | $-3,525 | -16.2% | 40.2% | -0.96 | -1.17 | 367 | 48.2% | 0.80 | -50.0% |
| `alpha_9011_ethusdt_4h_gp_ema20_min2_ltm05_wick_12_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -63.7% |
| `alpha_9012_ethusdt_30m_gp_ema20_min2_mul_eff_16_vs_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_9013_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus` | ETHUSDT | 30m | short_only | -57.8% | $-5,779 | -24.9% | 60.9% | -0.86 | -1.34 | 886 | 38.7% | 0.86 | -32.9% |
| `alpha_9014_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | ETHUSDT | 5m | long_only | -24.4% | $-2,445 | -17.3% | 27.7% | -1.93 | -2.24 | 312 | 52.2% | 0.67 | -40.2% |
| `alpha_9015_ethusdt_15m_kalman_efficiency_trend_12_8_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -37.1% | $-3,713 | -17.2% | 54.8% | -0.26 | -0.49 | 923 | 30.4% | 0.95 | -50.0% |
| `alpha_9016_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | ETHUSDT | 5m | short_only | +4.8% | $+484 | +3.3% | 24.7% | 0.25 | 0.49 | 388 | 37.1% | 1.04 | -40.2% |
| `alpha_9017_ethusdt_1d_gp_ema20_min2_sub_ret_4_wic_0_3_ls` | ETHUSDT | 1d | long_short | -46.3% | $-4,629 | -9.9% | 72.9% | 0.02 | 0.03 | 36 | 52.8% | 0.99 | +142.8% |
| `alpha_9018_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21` | ETHUSDT | 15m | long_short | -64.9% | $-6,492 | -34.7% | 66.8% | -1.63 | -2.15 | 691 | 44.4% | 0.76 | -50.0% |
| `alpha_9019_ethusdt_5m_asymmetric_semivariance_24_0_32_momentum_s` | ETHUSDT | 5m | short_only | -95.8% | $-9,584 | -88.4% | 96.0% | -5.09 | -6.29 | 2,432 | 28.3% | 0.67 | -40.2% |
| `alpha_9020_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | long_only | -81.1% | $-8,108 | -67.6% | 81.9% | -4.69 | -6.20 | 1,623 | 26.4% | 0.65 | -40.2% |
| `alpha_9021_ethusdt_1h_gp_ema20_min2_fundz_21_max2_0_3_ls` | ETHUSDT | 1h | long_short | -81.3% | $-8,132 | -34.3% | 88.6% | -0.57 | -0.77 | 474 | 46.0% | 0.86 | +22.0% |
| `alpha_9022_ethusdt_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_t` | ETHUSDT | 15m | long_short | -57.5% | $-5,750 | -29.4% | 66.4% | -0.62 | -0.95 | 2,190 | 35.5% | 0.94 | -50.0% |
| `alpha_9023_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_thrus` | ETHUSDT | 15m | long_only | -84.3% | $-8,427 | -52.8% | 85.3% | -2.69 | -3.86 | 1,773 | 34.8% | 0.73 | -50.0% |
| `alpha_9024_ethusdt_30m_gp_ema20_min2_sub_volr_12_4_0_35_so_eod20` | ETHUSDT | 30m | short_only | -85.7% | $-8,570 | -47.6% | 87.8% | -0.82 | -1.08 | 1,351 | 51.5% | 0.89 | -32.9% |
| `alpha_9025_ethusdt_5m_kalman_efficiency_trend_18_5_0_25_3_30_ls` | ETHUSDT | 5m | long_short | -94.5% | $-9,446 | -85.9% | 95.9% | -3.19 | -4.26 | 3,038 | 25.7% | 0.78 | -40.2% |
| `alpha_9026_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me` | ETHUSDT | 5m | short_only | -74.7% | $-7,474 | -60.6% | 75.6% | -3.67 | -3.95 | 946 | 51.2% | 0.59 | -40.2% |
| `alpha_9027_ethusdt_1h_hurst_variance_regime_4_72_0_16_1_8_so` | ETHUSDT | 1h | short_only | -87.8% | $-8,776 | -40.9% | 90.1% | -1.63 | -2.04 | 1,456 | 39.3% | 0.74 | +22.0% |
| `alpha_9028_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 15m | long_only | -12.4% | $-1,239 | -5.2% | 23.2% | -0.40 | -0.57 | 305 | 48.9% | 0.91 | -50.0% |
| `alpha_9029_ethusdt_5m_liquidity_sweep_reversal_40_0_28_16_so` | ETHUSDT | 5m | short_only | -83.0% | $-8,296 | -69.9% | 84.6% | -3.45 | -3.93 | 1,724 | 49.6% | 0.70 | -40.2% |
| `alpha_9030_ethusdt_5m_asia_range_breakout_0_7_20_0_8_so_eod20` | ETHUSDT | 5m | short_only | -11.8% | $-1,184 | -8.2% | 12.0% | -2.67 | -2.77 | 22 | 4.5% | 0.08 | -40.2% |
| `alpha_9031_ethusdt_30m_gp_ema20_min2_sub_ret_8_fun_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_9032_ethusdt_15m_asia_range_breakout_0_7_20_0_0_ls_eod20` | ETHUSDT | 15m | long_short | +98.5% | $+9,847 | +32.1% | 43.6% | 0.85 | 1.39 | 822 | 46.1% | 1.15 | -50.0% |
| `alpha_9033_ethusdt_15m_asymmetric_semivariance_24_0_42_contraria` | ETHUSDT | 15m | long_only | -86.0% | $-8,597 | -55.0% | 90.2% | -1.77 | -2.14 | 1,164 | 54.7% | 0.76 | -50.0% |
| `alpha_9034_ethusdt_30m_gp_ema20_add_mul_volr_12_48_0_3_ls_eod22` | ETHUSDT | 30m | long_short | +17.0% | $+1,698 | +5.4% | 22.0% | 0.43 | 0.69 | 92 | 54.4% | 1.26 | -32.9% |
| `alpha_9035_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp` | ETHUSDT | 1h | short_only | -69.3% | $-6,927 | -25.6% | 72.6% | -1.01 | -1.18 | 439 | 51.9% | 0.75 | +22.0% |
| `alpha_9036_ethusdt_5m_comp_kalman_eff_intraday_s_filter_lo_eod21` | ETHUSDT | 5m | long_only | -67.0% | $-6,698 | -52.8% | 67.9% | -4.19 | -5.40 | 1,132 | 30.7% | 0.65 | -40.2% |
| `alpha_9037_ethusdt_30m_hurst_variance_regime_4_48_0_12_1_6_ls` | ETHUSDT | 30m | long_short | -99.9% | $-9,994 | -91.7% | 100.0% | -4.90 | -5.66 | 5,914 | 40.8% | 0.70 | -32.9% |
| `alpha_9038_ethusdt_15m_gp_ema20_min2_sub_ret_8_vsu_0_5_lo_eod0` | ETHUSDT | 15m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -50.0% |
| `alpha_9039_ethusdt_15m_liquidity_sweep_reversal_60_0_38_6_ls` | ETHUSDT | 15m | long_short | -96.0% | $-9,596 | -72.8% | 96.0% | -3.88 | -4.40 | 1,899 | 47.3% | 0.64 | -50.0% |
| `alpha_9040_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f` | ETHUSDT | 5m | long_short | -74.1% | $-7,406 | -59.9% | 77.0% | -2.22 | -2.49 | 466 | 61.6% | 0.69 | -40.2% |
| `alpha_9041_ethusdt_5m_gp_ema20_min2_add_ret_32_wi_0_5_lo` | ETHUSDT | 5m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -40.2% |
| `alpha_9042_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1` | ETHUSDT | 5m | short_only | -17.8% | $-1,782 | -12.5% | 19.6% | -1.75 | -2.22 | 183 | 41.0% | 0.63 | -40.2% |
| `alpha_9043_ethusdt_15m_hurst_variance_regime_3_96_0_2_2_0_lo` | ETHUSDT | 15m | long_only | -95.0% | $-9,502 | -70.4% | 95.1% | -5.47 | -5.89 | 2,169 | 33.0% | 0.54 | -50.0% |
| `alpha_9044_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t` | ETHUSDT | 15m | long_only | -47.9% | $-4,794 | -23.3% | 52.0% | -0.69 | -1.23 | 1,538 | 32.8% | 0.91 | -50.0% |
| `alpha_9045_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp` | ETHUSDT | 5m | short_only | -90.7% | $-9,072 | -80.0% | 90.9% | -8.55 | -8.33 | 2,142 | 41.7% | 0.48 | -40.2% |
| `alpha_9046_ethusdt_30m_gp_ema20_min2_min2_ret_32_w_0_45_so_eod21` | ETHUSDT | 30m | short_only | -23.8% | $-2,381 | -8.6% | 38.2% | -0.07 | -0.11 | 820 | 42.2% | 0.99 | -32.9% |
| `alpha_9047_ethusdt_4h_gp_ema20_min2_max2_wick_12_0_45_so` | ETHUSDT | 4h | short_only | -5.7% | $-574 | -1.2% | 18.9% | -0.08 | -0.10 | 5 | 60.0% | 0.51 | -63.7% |
| `alpha_9048_ethusdt_15m_comp_kalman_eff_intraday_s_filter_lo_eod2` | ETHUSDT | 15m | long_only | -46.6% | $-4,659 | -22.5% | 48.9% | -1.25 | -1.87 | 721 | 35.5% | 0.81 | -50.0% |
| `alpha_9049_ethusdt_15m_kalman_efficiency_trend_12_8_0_55_3_30_lo` | ETHUSDT | 15m | long_only | -34.9% | $-3,493 | -16.0% | 48.8% | -0.24 | -0.45 | 806 | 31.4% | 0.95 | -50.0% |
| `alpha_9050_ethusdt_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | ETHUSDT | 5m | long_short | -99.6% | $-9,960 | -97.6% | 99.6% | -8.51 | -9.26 | 5,311 | 28.6% | 0.64 | -40.2% |
| `alpha_9051_ethusdt_5m_asymmetric_semivariance_24_0_32_momentum_l` | ETHUSDT | 5m | long_short | -99.7% | $-9,966 | -97.9% | 99.7% | -6.10 | -7.12 | 5,147 | 27.1% | 0.69 | -40.2% |
| `alpha_9052_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | ETHUSDT | 15m | long_short | -59.6% | $-5,962 | -30.8% | 66.3% | -1.07 | -1.31 | 653 | 52.1% | 0.82 | -50.0% |
| `alpha_9053_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus` | ETHUSDT | 30m | short_only | -43.3% | $-4,332 | -17.2% | 50.0% | -0.40 | -0.66 | 733 | 39.7% | 0.93 | -32.9% |
| `alpha_9054_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1` | ETHUSDT | 5m | short_only | +32.8% | $+3,282 | +21.2% | 22.3% | 0.90 | 2.04 | 346 | 35.5% | 1.18 | -40.2% |
| `alpha_9055_ethusdt_1d_gp_ema20_min2_mul_volr_12_4_0_3_ls` | ETHUSDT | 1d | long_short | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +142.8% |
| `alpha_9056_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | long_short | -31.6% | $-3,160 | -14.3% | 45.7% | -0.69 | -0.90 | 541 | 49.0% | 0.88 | -50.0% |
| `alpha_9057_ethusdt_1h_hurst_variance_regime_4_72_0_2_2_0_so` | ETHUSDT | 1h | short_only | -76.1% | $-7,614 | -30.1% | 80.6% | -1.35 | -1.70 | 1,133 | 38.9% | 0.77 | +22.0% |
| `alpha_9058_ethusdt_30m_gp_ema20_wick_1_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_9059_ethusdt_5m_kalman_efficiency_trend_18_5_0_4_3_30_ls` | ETHUSDT | 5m | long_short | -88.4% | $-8,836 | -76.7% | 91.6% | -2.53 | -3.50 | 2,469 | 27.7% | 0.81 | -40.2% |
| `alpha_9060_ethusdt_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mea` | ETHUSDT | 5m | short_only | -56.9% | $-5,689 | -43.5% | 59.8% | -2.05 | -2.21 | 467 | 58.9% | 0.63 | -40.2% |
| `alpha_9061_ethusdt_15m_liquidity_sweep_reversal_60_0_38_10_ls` | ETHUSDT | 15m | long_short | -94.6% | $-9,455 | -69.3% | 94.6% | -2.99 | -3.46 | 1,640 | 49.7% | 0.70 | -50.0% |
| `alpha_9062_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | ETHUSDT | 5m | long_short | -37.5% | $-3,750 | -27.3% | 39.8% | -2.34 | -2.76 | 644 | 52.0% | 0.70 | -40.2% |
| `alpha_9063_ethusdt_15m_asymmetric_semivariance_36_0_22_contraria` | ETHUSDT | 15m | long_only | -85.6% | $-8,564 | -54.6% | 90.6% | -1.42 | -1.79 | 1,060 | 56.2% | 0.79 | -50.0% |
| `alpha_9064_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | long_only | -92.5% | $-9,252 | -82.7% | 92.6% | -6.94 | -7.97 | 2,271 | 25.4% | 0.59 | -40.2% |
| `alpha_9065_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 1h | short_only | -51.9% | $-5,192 | -16.7% | 57.3% | -1.03 | -1.16 | 271 | 48.7% | 0.66 | +22.0% |
| `alpha_9066_ethusdt_15m_comp_kalman_eff_intraday_s_filter_so_eod2` | ETHUSDT | 15m | short_only | -4.1% | $-409 | -1.7% | 33.8% | 0.04 | 0.06 | 719 | 38.7% | 1.01 | -50.0% |
| `alpha_9067_ethusdt_30m_hurst_variance_regime_8_96_0_12_1_6_lo` | ETHUSDT | 30m | long_only | -93.9% | $-9,386 | -60.4% | 95.0% | -2.19 | -2.81 | 2,012 | 40.0% | 0.74 | -32.9% |
| `alpha_9068_ethusdt_30m_gp_ema20_add_ret_16_ret_32_0_3_ls_eod22` | ETHUSDT | 30m | long_short | -81.2% | $-8,119 | -42.6% | 83.2% | -0.86 | -1.32 | 1,458 | 37.9% | 0.89 | -32.9% |
| `alpha_9069_ethusdt_5m_liquidity_sweep_reversal_40_0_38_6_so` | ETHUSDT | 5m | short_only | -85.6% | $-8,558 | -73.1% | 85.7% | -6.52 | -6.84 | 2,033 | 41.1% | 0.55 | -40.2% |
| `alpha_9070_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 15m | long_only | -38.0% | $-3,798 | -17.6% | 48.4% | -0.93 | -1.14 | 349 | 51.9% | 0.79 | -50.0% |
| `alpha_9071_ethusdt_15m_gp_ema20_min2_max2_ret_8_wi_0_3_ls` | ETHUSDT | 15m | long_short | +3.4% | $+337 | +1.4% | 56.1% | 0.27 | 0.46 | 1,166 | 37.2% | 1.04 | -50.0% |
| `alpha_9072_ethusdt_5m_asia_range_breakout_0_7_20_1_2_so_eod20` | ETHUSDT | 5m | short_only | -3.4% | $-337 | -2.3% | 11.4% | -0.13 | -0.25 | 55 | 34.5% | 0.93 | -40.2% |
| `alpha_9073_ethusdt_5m_hurst_variance_regime_3_36_0_16_1_8_lo` | ETHUSDT | 5m | long_only | -99.9% | $-9,993 | -99.3% | 99.9% | -15.89 | -12.68 | 7,690 | 31.6% | 0.46 | -40.2% |
| `alpha_9074_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t` | ETHUSDT | 15m | short_only | -65.5% | $-6,551 | -35.1% | 69.2% | -1.19 | -1.89 | 1,662 | 33.4% | 0.88 | -50.0% |
| `alpha_9075_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -32.9% |
| `alpha_9076_ethusdt_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 5m | long_short | -38.8% | $-3,877 | -28.3% | 39.0% | -3.21 | -3.78 | 411 | 39.9% | 0.59 | -40.2% |
| `alpha_9077_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_thrus` | ETHUSDT | 15m | long_short | -88.1% | $-8,809 | -57.9% | 89.4% | -2.56 | -3.61 | 2,405 | 37.3% | 0.79 | -50.0% |
| `alpha_9078_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | ETHUSDT | 15m | short_only | -30.3% | $-3,033 | -13.7% | 40.3% | -1.18 | -1.44 | 373 | 47.5% | 0.77 | -50.0% |
| `alpha_9079_ethusdt_5m_kalman_efficiency_trend_18_5_0_55_3_30_ls` | ETHUSDT | 5m | long_short | -87.4% | $-8,739 | -75.4% | 89.9% | -2.63 | -3.65 | 2,078 | 27.9% | 0.79 | -40.2% |
| `alpha_9080_ethusdt_30m_gp_tanh_fundz_9_0_5_lo_eod0` | ETHUSDT | 30m | long_only | -57.4% | $-5,740 | -24.7% | 63.0% | -0.86 | -1.22 | 1,353 | 47.2% | 0.88 | -32.9% |
| `alpha_9081_ethusdt_1h_gp_ema20_min2_ema8_ret_32_s_0_35_so` | ETHUSDT | 1h | short_only | +43.0% | $+4,301 | +9.4% | 44.8% | 0.42 | 0.67 | 192 | 40.6% | 1.19 | +22.0% |
| `alpha_9082_ethusdt_5m_comp_kalman_eff_intraday_s_filter_ls_eod21` | ETHUSDT | 5m | long_short | -91.9% | $-9,188 | -81.8% | 92.7% | -6.34 | -7.28 | 2,306 | 30.9% | 0.63 | -40.2% |
| `alpha_9083_ethusdt_5m_asymmetric_semivariance_24_0_42_momentum_l` | ETHUSDT | 5m | long_only | -85.2% | $-8,517 | -72.6% | 88.3% | -3.15 | -4.47 | 2,102 | 30.0% | 0.75 | -40.2% |
| `alpha_9084_ethusdt_15m_gp_ema20_min2_min2_ret_8_vo_0_5_lo_eod0` | ETHUSDT | 15m | long_only | +8.0% | $+804 | +3.2% | 1.8% | 0.65 | 0.00 | 2 | 100.0% | 999.00 | -50.0% |
| `alpha_9085_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus` | ETHUSDT | 30m | short_only | -30.7% | $-3,070 | -11.5% | 47.9% | -0.48 | -0.72 | 515 | 39.8% | 0.90 | -32.9% |
| `alpha_9086_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | ETHUSDT | 5m | long_short | +11.8% | $+1,182 | +7.9% | 33.4% | 0.39 | 0.78 | 498 | 35.1% | 1.06 | -40.2% |
| `alpha_9087_ethusdt_15m_kalman_efficiency_trend_18_3_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -2.3% | $-231 | -0.9% | 47.4% | 0.16 | 0.32 | 707 | 33.4% | 1.03 | -50.0% |
| `alpha_9088_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 5m | long_only | -41.4% | $-4,138 | -30.4% | 42.4% | -2.49 | -2.76 | 258 | 44.2% | 0.55 | -40.2% |
| `alpha_9089_ethusdt_4h_gp_ema20_min2_ema20_wick_4_0_45_so` | ETHUSDT | 4h | short_only | +8.3% | $+830 | +1.6% | 15.7% | 0.21 | 0.36 | 17 | 35.3% | 1.39 | -63.7% |
| `alpha_9090_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | NASDAQ | 15m | short_only | -19.1% | $-1,911 | -25.8% | 20.3% | -3.57 | -3.89 | 158 | 38.6% | 0.48 | +15.7% |
| `alpha_9091_nasdaq_4h_gp_ema20_min2_mul_vsurge_36_0_45_so` | NASDAQ | 4h | short_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_9092_nasdaq_30m_gp_ema20_min2_gt05_eff_16_s_0_45_so_eod21` | NASDAQ | 30m | short_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_9093_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 30m | short_only | -13.5% | $-1,351 | -18.4% | 14.7% | -2.34 | -2.84 | 130 | 39.2% | 0.60 | +15.5% |
| `alpha_9094_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | NASDAQ | 5m | short_only | -41.5% | $-4,148 | -52.9% | 41.8% | -8.68 | -8.60 | 582 | 28.4% | 0.37 | +15.5% |
| `alpha_9095_nasdaq_1d_gp_ema20_min2_sub_ret_32_vo_0_35_so` | NASDAQ | 1d | short_only | -5.3% | $-534 | -7.4% | 9.2% | -0.41 | -0.61 | 1 | 0.0% | 0.00 | +15.8% |
| `alpha_9096_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_s` | NASDAQ | 5m | short_only | -27.2% | $-2,720 | -36.0% | 27.9% | -4.09 | -6.53 | 205 | 20.5% | 0.51 | +15.5% |
| `alpha_9097_nasdaq_15m_kalman_efficiency_trend_28_5_0_25_3_30_ls` | NASDAQ | 15m | long_short | -31.5% | $-3,155 | -41.3% | 35.5% | -2.36 | -3.24 | 369 | 27.1% | 0.72 | +15.7% |
| `alpha_9098_nasdaq_15m_comp_daily_anch_prev_day_h_agree_ls_eod21` | NASDAQ | 15m | long_short | -9.7% | $-967 | -13.3% | 10.2% | -3.34 | -3.78 | 87 | 28.7% | 0.40 | +15.7% |
| `alpha_9099_nasdaq_1h_hurst_variance_regime_6_48_0_16_1_8_so` | NASDAQ | 1h | short_only | -32.1% | $-3,215 | -42.0% | 32.4% | -4.44 | -5.12 | 260 | 29.6% | 0.43 | +15.5% |
| `alpha_9100_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 5m | long_only | -12.3% | $-1,231 | -16.8% | 12.9% | -6.76 | -6.63 | 170 | 32.4% | 0.26 | +15.5% |
| `alpha_9101_nasdaq_5m_asymmetric_semivariance_24_0_32_momentum_ls` | NASDAQ | 5m | long_short | -93.2% | $-9,319 | -97.7% | 93.4% | -16.06 | -13.06 | 2,573 | 19.8% | 0.38 | +15.5% |
| `alpha_9102_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | NASDAQ | 15m | long_short | -60.1% | $-6,010 | -72.5% | 61.0% | -7.50 | -8.07 | 685 | 25.3% | 0.48 | +15.7% |
| `alpha_9103_nasdaq_15m_liquidity_sweep_reversal_60_0_28_16_lo` | NASDAQ | 15m | long_only | -16.1% | $-1,607 | -21.8% | 21.9% | -1.75 | -2.08 | 199 | 45.2% | 0.71 | +15.7% |
| `alpha_9104_nasdaq_30m_gp_ema20_min2_sub_ret_16_vo_0_3_ls_eod22` | NASDAQ | 30m | long_short | -24.1% | $-2,409 | -32.1% | 26.3% | -2.54 | -3.60 | 205 | 31.2% | 0.65 | +15.5% |
| `alpha_9105_nasdaq_1h_gp_ema20_min2_sub_fundz_9_v_0_35_so` | NASDAQ | 1h | short_only | -4.2% | $-422 | -5.9% | 19.3% | -0.27 | -0.43 | 45 | 37.8% | 0.91 | +15.5% |
| `alpha_9106_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1` | NASDAQ | 5m | short_only | -44.5% | $-4,448 | -56.2% | 44.7% | -10.19 | -10.78 | 525 | 18.5% | 0.30 | +15.5% |
| `alpha_9107_nasdaq_5m_comp_hurst_vari_liquidity_dip_in_lo` | NASDAQ | 5m | long_only | -54.3% | $-5,433 | -66.7% | 54.9% | -9.43 | -9.11 | 960 | 30.9% | 0.38 | +15.5% |
| `alpha_9108_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | NASDAQ | 15m | long_only | -3.1% | $-309 | -4.3% | 5.4% | -1.33 | -1.69 | 45 | 42.2% | 0.65 | +15.7% |
| `alpha_9109_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 15m | long_short | -33.4% | $-3,344 | -43.6% | 34.8% | -5.08 | -6.23 | 330 | 24.6% | 0.48 | +15.7% |
| `alpha_9110_nasdaq_5m_asia_range_breakout_0_7_20_1_2_so_eod20` | NASDAQ | 5m | short_only | -22.8% | $-2,283 | -30.5% | 24.5% | -2.96 | -3.74 | 129 | 30.2% | 0.53 | +15.5% |
| `alpha_9111_nasdaq_30m_hurst_variance_regime_8_48_0_12_1_6_lo` | NASDAQ | 30m | long_only | -37.6% | $-3,764 | -48.5% | 41.2% | -4.27 | -4.83 | 487 | 38.0% | 0.55 | +15.5% |
| `alpha_9112_nasdaq_15m_asia_range_breakout_0_7_20_0_0_ls_eod20` | NASDAQ | 15m | long_short | -17.2% | $-1,724 | -23.3% | 23.1% | -1.42 | -1.91 | 244 | 38.5% | 0.80 | +15.7% |
| `alpha_9113_nasdaq_5m_liquidity_sweep_reversal_24_0_38_6_so` | NASDAQ | 5m | short_only | -69.3% | $-6,932 | -81.0% | 69.6% | -15.12 | -12.71 | 1,280 | 20.1% | 0.24 | +15.5% |
| `alpha_9114_nasdaq_30m_gp_ema20_min2_sub_wick_4_wi_0_5_lo_eod0` | NASDAQ | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_9115_nasdaq_15m_asymmetric_semivariance_60_0_22_contrarian` | NASDAQ | 15m | long_short | -42.6% | $-4,261 | -54.2% | 45.8% | -3.55 | -4.36 | 446 | 48.9% | 0.62 | +15.7% |
| `alpha_9116_nasdaq_5m_comp_kalman_eff_intraday_s_filter_so_eod21` | NASDAQ | 5m | short_only | -34.8% | $-3,480 | -45.2% | 34.9% | -7.83 | -8.91 | 349 | 19.2% | 0.30 | +15.5% |
| `alpha_9117_nasdaq_5m_kalman_efficiency_trend_28_5_0_4_3_30_so` | NASDAQ | 5m | short_only | -44.8% | $-4,479 | -56.6% | 45.1% | -5.37 | -7.03 | 471 | 20.0% | 0.49 | +15.5% |
| `alpha_9118_nasdaq_15m_gp_ema20_min2_ret_16_sub_vo_0_3_ls_eod22` | NASDAQ | 15m | long_short | -44.3% | $-4,428 | -56.0% | 44.8% | -4.88 | -6.33 | 391 | 25.6% | 0.52 | +15.7% |
| `alpha_9119_nasdaq_30m_gp_ema20_min2_max2_ret_32_w_0_5_lo` | NASDAQ | 30m | long_only | -6.1% | $-614 | -8.5% | 18.3% | -0.61 | -0.92 | 80 | 30.0% | 0.84 | +15.5% |
| `alpha_9120_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa` | NASDAQ | 5m | long_only | -13.1% | $-1,314 | -18.0% | 19.3% | -1.82 | -1.97 | 71 | 56.3% | 0.58 | +15.5% |
| `alpha_9121_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 1h | short_only | +3.3% | $+331 | +4.7% | 0.6% | 1.86 | 6.62 | 10 | 80.0% | 6.26 | +15.5% |
| `alpha_9122_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_s` | NASDAQ | 5m | short_only | -10.3% | $-1,028 | -14.1% | 10.6% | -4.87 | -5.81 | 120 | 26.7% | 0.32 | +15.5% |
| `alpha_9123_nasdaq_4h_gp_ema20_min2_min2_ret_8_vo_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_9124_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | NASDAQ | 15m | long_only | -40.8% | $-4,083 | -52.2% | 42.3% | -7.14 | -7.91 | 489 | 27.2% | 0.45 | +15.7% |
| `alpha_9125_nasdaq_15m_hurst_variance_regime_3_96_0_16_1_8_ls` | NASDAQ | 15m | long_short | -85.7% | $-8,575 | -93.5% | 85.8% | -15.02 | -12.07 | 1,970 | 20.5% | 0.30 | +15.7% |
| `alpha_9126_nasdaq_30m_gp_ema20_min2_ret_32_sub_ef_0_3_ls_eod22` | NASDAQ | 30m | long_short | -7.5% | $-753 | -10.4% | 12.5% | -0.59 | -0.95 | 187 | 34.8% | 0.89 | +15.5% |
| `alpha_9127_nasdaq_1d_gp_ema20_max2_mul_ret_16_wi_0_3_ls` | NASDAQ | 1d | long_short | +2.8% | $+276 | +3.9% | 6.4% | 0.43 | 0.57 | 1 | 100.0% | 999.00 | +15.8% |
| `alpha_9128_nasdaq_15m_comp_kalman_eff_intraday_s_filter_so_eod21` | NASDAQ | 15m | short_only | -17.9% | $-1,788 | -24.2% | 20.1% | -3.27 | -4.95 | 141 | 17.7% | 0.49 | +15.7% |
| `alpha_9129_nasdaq_5m_comp_heiken_ma_vwap_volum_dip_in_so` | NASDAQ | 5m | short_only | -7.8% | $-779 | -10.8% | 8.1% | -6.59 | -6.61 | 74 | 10.8% | 0.13 | +15.5% |
| `alpha_9130_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre` | NASDAQ | 5m | long_short | -94.1% | $-9,407 | -98.1% | 94.1% | -23.01 | -14.90 | 2,635 | 20.0% | 0.31 | +15.5% |
| `alpha_9131_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust` | NASDAQ | 30m | long_only | -6.1% | $-615 | -8.5% | 15.3% | -1.03 | -1.55 | 122 | 36.1% | 0.81 | +15.5% |
| `alpha_9132_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | NASDAQ | 15m | long_only | -17.6% | $-1,761 | -23.8% | 19.9% | -2.64 | -2.82 | 103 | 45.6% | 0.48 | +15.7% |
| `alpha_9133_nasdaq_15m_kalman_efficiency_trend_28_5_0_4_3_30_ls` | NASDAQ | 15m | long_short | -25.5% | $-2,554 | -33.9% | 29.6% | -1.97 | -2.78 | 307 | 28.7% | 0.75 | +15.7% |
| `alpha_9134_nasdaq_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean` | NASDAQ | 5m | short_only | -31.0% | $-3,098 | -40.6% | 31.4% | -6.14 | -6.24 | 333 | 38.4% | 0.35 | +15.5% |
| `alpha_9135_nasdaq_1h_hurst_variance_regime_6_48_0_2_2_0_so` | NASDAQ | 1h | short_only | -25.9% | $-2,590 | -34.4% | 26.6% | -3.98 | -4.55 | 224 | 31.7% | 0.46 | +15.5% |
| `alpha_9136_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | NASDAQ | 15m | long_short | -11.5% | $-1,152 | -15.8% | 12.6% | -3.55 | -3.96 | 55 | 30.9% | 0.36 | +15.7% |
| `alpha_9137_nasdaq_5m_asymmetric_semivariance_24_0_42_momentum_ls` | NASDAQ | 5m | long_short | -87.9% | $-8,794 | -94.9% | 88.2% | -14.18 | -12.32 | 2,112 | 20.4% | 0.40 | +15.5% |
| `alpha_9138_nasdaq_30m_gp_ema20_min2_mul_volr_12_4_0_5_lo_eod0` | NASDAQ | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_9139_nasdaq_15m_liquidity_sweep_reversal_60_0_38_6_lo` | NASDAQ | 15m | long_only | -23.7% | $-2,370 | -31.6% | 24.3% | -4.32 | -4.63 | 246 | 35.0% | 0.45 | +15.7% |
| `alpha_9140_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_so` | NASDAQ | 5m | short_only | -26.9% | $-2,692 | -35.6% | 27.6% | -3.88 | -6.36 | 203 | 20.2% | 0.52 | +15.5% |
| `alpha_9141_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti` | NASDAQ | 1h | short_only | +4.3% | $+433 | +6.1% | 0.5% | 2.33 | 10.38 | 10 | 90.0% | 248.49 | +15.5% |
| `alpha_9142_nasdaq_15m_asia_range_breakout_0_7_20_0_0_lo_eod20` | NASDAQ | 15m | long_only | -6.2% | $-625 | -8.7% | 17.9% | -0.59 | -0.83 | 171 | 39.8% | 0.89 | +15.7% |
| `alpha_9143_nasdaq_5m_gp_ema20_min2_add_volr_6_24_0_5_lo` | NASDAQ | 5m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_9144_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 5m | long_short | -24.3% | $-2,427 | -32.3% | 24.3% | -10.15 | -9.36 | 368 | 29.4% | 0.26 | +15.5% |
| `alpha_9145_nasdaq_30m_hurst_variance_regime_4_96_0_16_1_8_ls` | NASDAQ | 30m | long_short | -60.3% | $-6,035 | -72.7% | 61.5% | -7.87 | -8.00 | 929 | 29.3% | 0.45 | +15.5% |
| `alpha_9146_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0` | NASDAQ | 5m | short_only | -62.2% | $-6,221 | -74.5% | 62.4% | -14.12 | -12.71 | 901 | 17.9% | 0.31 | +15.5% |
| `alpha_9147_nasdaq_5m_liquidity_sweep_reversal_24_0_38_10_so` | NASDAQ | 5m | short_only | -64.7% | $-6,470 | -76.8% | 65.2% | -12.12 | -11.22 | 1,120 | 25.4% | 0.31 | +15.5% |
| `alpha_9148_nasdaq_30m_gp_ema20_add_max2_ret_8_vsu_0_45_so_eod21` | NASDAQ | 30m | short_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.5% |
| `alpha_9149_nasdaq_15m_asymmetric_semivariance_60_0_32_contrarian` | NASDAQ | 15m | long_short | -35.0% | $-3,501 | -45.4% | 36.6% | -3.29 | -3.95 | 330 | 46.7% | 0.62 | +15.7% |
| `alpha_9150_nasdaq_15m_comp_kalman_eff_intraday_s_filter_lo_eod21` | NASDAQ | 15m | long_only | -19.0% | $-1,898 | -25.6% | 21.0% | -4.54 | -5.51 | 189 | 27.0% | 0.44 | +15.7% |
| `alpha_9151_nasdaq_5m_kalman_efficiency_trend_28_5_0_55_3_30_so` | NASDAQ | 5m | short_only | -43.5% | $-4,354 | -55.2% | 43.9% | -5.33 | -6.90 | 413 | 20.3% | 0.46 | +15.5% |
| `alpha_9152_nasdaq_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | NASDAQ | 5m | long_short | -9.8% | $-983 | -13.5% | 10.5% | -4.48 | -5.04 | 101 | 31.7% | 0.36 | +15.5% |
| `alpha_9153_nasdaq_4h_gp_ema20_min2_ltm05_eff_32_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.7% |
| `alpha_9154_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | NASDAQ | 15m | long_short | -35.1% | $-3,506 | -45.5% | 36.0% | -4.48 | -4.88 | 232 | 40.5% | 0.46 | +15.7% |
| `alpha_9155_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 15m | long_short | -69.1% | $-6,910 | -80.8% | 70.2% | -10.24 | -9.88 | 1,012 | 24.9% | 0.41 | +15.7% |
| `alpha_9156_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre` | NASDAQ | 5m | long_only | -76.6% | $-7,662 | -87.0% | 76.8% | -17.82 | -13.50 | 1,334 | 20.3% | 0.29 | +15.5% |
| `alpha_9157_nasdaq_1h_gp_ema20_min2_sub_volr_12_4_0_35_so` | NASDAQ | 1h | short_only | -15.4% | $-1,543 | -21.0% | 19.5% | -1.01 | -1.44 | 72 | 38.9% | 0.71 | +15.5% |
| `alpha_9158_nasdaq_30m_gp_ema20_add_mul_ret_16_wic_0_35_so_eod20` | NASDAQ | 30m | short_only | -0.2% | $-19 | -0.3% | 0.2% | -1.19 | -1.18 | 1 | 0.0% | 0.00 | +15.5% |
| `alpha_9159_nasdaq_5m_comp_hurst_vari_ibs_revers_dip_in_lo` | NASDAQ | 5m | long_only | -97.4% | $-9,744 | -99.4% | 97.4% | -41.17 | -17.33 | 3,737 | 11.4% | 0.10 | +15.5% |
| `alpha_9160_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | NASDAQ | 15m | long_only | -34.4% | $-3,443 | -44.7% | 36.1% | -5.54 | -6.66 | 347 | 28.2% | 0.48 | +15.7% |
| `alpha_9161_nasdaq_30m_hurst_variance_regime_8_48_0_16_1_8_lo` | NASDAQ | 30m | long_only | -35.6% | $-3,565 | -46.2% | 39.5% | -4.56 | -5.17 | 432 | 35.9% | 0.54 | +15.5% |
| `alpha_9162_nasdaq_5m_asia_range_breakout_0_7_20_0_8_ls_eod20` | NASDAQ | 5m | long_short | -20.4% | $-2,040 | -27.4% | 22.1% | -2.72 | -3.53 | 165 | 31.5% | 0.60 | +15.5% |
| `alpha_9163_nasdaq_1d_gp_neg_min2_ema20_volr_6_24_0_3_ls` | NASDAQ | 1d | long_short | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +15.8% |
| `alpha_9164_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | NASDAQ | 15m | short_only | -10.9% | $-1,088 | -14.9% | 11.3% | -4.95 | -5.00 | 52 | 26.9% | 0.18 | +15.7% |
| `alpha_9165_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 30m | short_only | -14.3% | $-1,429 | -19.5% | 17.9% | -2.08 | -2.70 | 121 | 38.8% | 0.64 | +15.5% |
| `alpha_9166_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21` | NASDAQ | 5m | long_only | -6.3% | $-631 | -8.8% | 6.5% | -2.61 | -2.94 | 49 | 20.4% | 0.36 | +15.5% |
| `alpha_9167_nasdaq_15m_kalman_efficiency_trend_28_5_0_55_3_30_ls` | NASDAQ | 15m | long_short | -13.7% | $-1,369 | -18.7% | 22.1% | -1.04 | -1.56 | 257 | 30.4% | 0.85 | +15.7% |
| `alpha_9168_nasdaq_30m_gp_ema20_add_ema20_ret_32_r_0_35_so_eod20` | NASDAQ | 30m | short_only | -9.7% | $-965 | -13.3% | 12.6% | -1.18 | -1.80 | 104 | 33.6% | 0.75 | +15.5% |
| `alpha_9169_nasdaq_15m_liquidity_sweep_reversal_60_0_38_10_lo` | NASDAQ | 15m | long_only | -20.9% | $-2,094 | -28.1% | 22.5% | -3.21 | -3.64 | 212 | 36.3% | 0.55 | +15.7% |
| `alpha_9170_xauusd_30m_gp_ema20_mul_gt05_wick_4_vo_0_5_lo_eod0` | XAUUSD | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +78.6% |
| `alpha_9171_xauusd_1d_kalman_efficiency_trend_40_8_0_55_3_30_so` | XAUUSD | 1d | short_only | -7.5% | $-751 | -1.3% | 28.2% | -0.10 | -0.13 | 8 | 37.5% | 0.73 | +89.9% |
| `alpha_9172_xauusd_15m_comp_daily_anch_prev_day_h_agree_lo_eod21` | XAUUSD | 15m | long_only | -7.9% | $-791 | -3.3% | 8.1% | -1.47 | -1.85 | 96 | 34.4% | 0.51 | +52.6% |
| `alpha_9173_xauusd_4h_gp_ema20_min2_ret_32_sub_re_0_5_lo` | XAUUSD | 4h | long_only | -1.2% | $-123 | -0.2% | 8.6% | -0.05 | -0.06 | 12 | 33.3% | 0.92 | +98.3% |
| `alpha_9174_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea` | XAUUSD | 5m | long_short | -79.8% | $-7,977 | -66.1% | 80.0% | -7.71 | -7.94 | 3,165 | 47.7% | 0.58 | +8.2% |
| `alpha_9175_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_thrust` | XAUUSD | 1h | long_only | -39.4% | $-3,943 | -11.8% | 39.5% | -1.47 | -2.18 | 963 | 36.1% | 0.76 | +98.8% |
| `alpha_9176_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_only | -8.5% | $-854 | -3.6% | 10.8% | -0.76 | -1.09 | 149 | 44.3% | 0.75 | +52.6% |
| `alpha_9177_xauusd_4h_comp_hurst_vari_ibs_revers_dip_in_ls` | XAUUSD | 4h | long_short | -53.7% | $-5,370 | -14.3% | 55.4% | -1.34 | -1.74 | 816 | 51.2% | 0.70 | +98.3% |
| `alpha_9178_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | XAUUSD | 5m | short_only | -7.2% | $-717 | -4.9% | 12.4% | -0.35 | -0.68 | 399 | 29.1% | 0.94 | +8.2% |
| `alpha_9179_xauusd_1h_asymmetric_semivariance_24_0_42_momentum_lo` | XAUUSD | 1h | long_only | -16.9% | $-1,694 | -4.5% | 32.2% | -0.23 | -0.30 | 472 | 37.9% | 0.92 | +98.8% |
| `alpha_9180_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 15m | long_short | -24.5% | $-2,453 | -10.8% | 27.4% | -1.29 | -1.59 | 600 | 47.7% | 0.78 | +52.6% |
| `alpha_9181_xauusd_30m_kalman_efficiency_trend_12_8_0_4_3_30_ls` | XAUUSD | 30m | long_short | -32.1% | $-3,210 | -12.1% | 38.8% | -0.50 | -0.68 | 986 | 30.7% | 0.91 | +78.6% |
| `alpha_9182_xauusd_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre` | XAUUSD | 5m | long_only | -57.5% | $-5,749 | -43.9% | 57.7% | -6.06 | -7.03 | 1,687 | 29.2% | 0.57 | +8.2% |
| `alpha_9183_xauusd_1d_hurst_variance_regime_3_96_0_2_2_0_so` | XAUUSD | 1d | short_only | -9.4% | $-943 | -1.6% | 12.2% | -0.46 | -0.62 | 24 | 54.2% | 0.58 | +89.9% |
| `alpha_9184_xauusd_30m_gp_ema20_min2_ret_32_sub_vo_0_3_ls_eod22` | XAUUSD | 30m | long_short | -36.8% | $-3,676 | -14.1% | 46.2% | -0.86 | -1.30 | 982 | 44.1% | 0.85 | +78.6% |
| `alpha_9185_xauusd_5m_gp_ema20_min2_ltm05_volr_12_0_5_lo` | XAUUSD | 5m | long_only | -4.4% | $-437 | -3.0% | 4.5% | -3.94 | -4.20 | 82 | 13.4% | 0.14 | +8.2% |
| `alpha_9186_xauusd_15m_asia_range_breakout_0_7_20_0_0_so_eod20` | XAUUSD | 15m | short_only | +3.7% | $+374 | +1.5% | 17.5% | 0.20 | 0.30 | 414 | 41.5% | 1.05 | +52.6% |
| `alpha_9187_xauusd_4h_vwap_volume_dislocation_32_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -11.7% | $-1,167 | -2.5% | 22.2% | -0.32 | -0.43 | 114 | 43.9% | 0.82 | +98.3% |
| `alpha_9188_xauusd_5m_session_gated_reversal_7_13_10_25_0_75_0_50` | XAUUSD | 5m | long_only | -12.3% | $-1,232 | -8.5% | 13.0% | -2.21 | -2.46 | 451 | 37.2% | 0.62 | +8.2% |
| `alpha_9189_xauusd_15m_comp_kalman_eff_vwap_volum_filter_ls` | XAUUSD | 15m | long_short | -65.5% | $-6,547 | -35.1% | 65.5% | -3.30 | -4.28 | 2,391 | 33.6% | 0.71 | +52.6% |
| `alpha_9190_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0` | XAUUSD | 5m | short_only | -45.3% | $-4,535 | -33.5% | 45.9% | -3.92 | -6.03 | 1,622 | 25.2% | 0.67 | +8.2% |
| `alpha_9191_xauusd_1h_liquidity_sweep_reversal_60_0_28_10_lo` | XAUUSD | 1h | long_only | -25.6% | $-2,563 | -7.1% | 34.1% | -0.86 | -1.09 | 339 | 50.4% | 0.75 | +98.8% |
| `alpha_9192_xauusd_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | XAUUSD | 15m | long_short | -68.3% | $-6,828 | -37.2% | 68.6% | -3.23 | -4.08 | 2,172 | 31.0% | 0.71 | +52.6% |
| `alpha_9193_xauusd_1d_gp_ema20_min2_neg_wick_4_vo_0_3_ls` | XAUUSD | 1d | long_short | -2.8% | $-283 | -0.5% | 5.1% | -0.33 | -0.38 | 1 | 0.0% | 0.00 | +89.9% |
| `alpha_9194_xauusd_30m_gp_ema20_min2_mul_ret_8_wic_0_3_ls_eod22` | XAUUSD | 30m | long_short | -68.7% | $-6,874 | -32.0% | 72.6% | -1.87 | -2.56 | 1,487 | 42.2% | 0.76 | +78.6% |
| `alpha_9195_xauusd_4h_kalman_efficiency_trend_40_5_0_25_3_30_ls` | XAUUSD | 4h | long_short | +30.2% | $+3,019 | +5.4% | 26.8% | 0.40 | 0.57 | 123 | 39.8% | 1.29 | +98.3% |
| `alpha_9196_xauusd_5m_comp_kalman_eff_intraday_s_filter_lo_eod21` | XAUUSD | 5m | long_only | -17.7% | $-1,770 | -12.3% | 20.4% | -2.26 | -3.07 | 539 | 33.4% | 0.69 | +8.2% |
| `alpha_9197_xauusd_30m_comp_kalman_eff_ibs_revers_dip_in_lo` | XAUUSD | 30m | long_only | -37.3% | $-3,725 | -14.3% | 38.4% | -1.94 | -2.52 | 2,288 | 48.2% | 0.79 | +78.6% |
| `alpha_9198_xauusd_15m_gp_ema20_min2_mul_wick_1_wi_0_3_ls_eod22` | XAUUSD | 15m | long_short | -15.6% | $-1,558 | -6.6% | 17.7% | -1.55 | -2.00 | 346 | 37.6% | 0.64 | +52.6% |
| `alpha_9199_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti` | XAUUSD | 1d | long_only | +12.7% | $+1,269 | +2.0% | 2.6% | 0.75 | 1.49 | 3 | 100.0% | 999.00 | +89.9% |
| `alpha_9200_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_s` | XAUUSD | 5m | short_only | -8.8% | $-884 | -6.1% | 12.1% | -1.53 | -1.97 | 255 | 42.8% | 0.70 | +8.2% |
| `alpha_9201_xauusd_1h_kalman_efficiency_trend_40_8_0_55_3_30_so` | XAUUSD | 1h | short_only | -8.2% | $-816 | -2.1% | 21.3% | -0.16 | -0.24 | 112 | 37.5% | 0.89 | +98.8% |
| `alpha_9202_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_only | -12.3% | $-1,227 | -5.2% | 12.9% | -0.84 | -1.07 | 81 | 44.4% | 0.62 | +52.6% |
| `alpha_9203_xauusd_4h_hurst_variance_regime_8_72_0_12_1_6_lo` | XAUUSD | 4h | long_only | -13.9% | $-1,388 | -2.9% | 19.9% | -0.29 | -0.41 | 418 | 40.7% | 0.89 | +98.3% |
| `alpha_9204_xauusd_5m_asia_range_breakout_0_7_20_0_8_so_eod20` | XAUUSD | 5m | short_only | -5.0% | $-504 | -3.4% | 12.8% | -0.59 | -0.90 | 145 | 35.9% | 0.83 | +8.2% |
| `alpha_9205_xauusd_15m_gp_ema20_min2_ema20_volr_6_0_3_ls` | XAUUSD | 15m | long_short | -40.4% | $-4,035 | -18.9% | 41.5% | -2.10 | -2.61 | 652 | 42.0% | 0.67 | +52.6% |
| `alpha_9206_xauusd_30m_gp_ema20_min2_ret_8_zs24_ef_0_3_ls_eod22` | XAUUSD | 30m | long_short | -75.4% | $-7,540 | -37.2% | 76.0% | -2.73 | -3.79 | 2,282 | 34.2% | 0.73 | +78.6% |
| `alpha_9207_xauusd_1h_asymmetric_semivariance_24_0_42_momentum_so` | XAUUSD | 1h | short_only | -27.1% | $-2,709 | -7.6% | 37.2% | -0.55 | -0.86 | 463 | 34.8% | 0.81 | +98.8% |
| `alpha_9208_xauusd_15m_comp_kalman_eff_intraday_s_filter_so_eod21` | XAUUSD | 15m | short_only | -13.5% | $-1,347 | -5.7% | 16.1% | -0.91 | -1.36 | 465 | 33.3% | 0.82 | +52.6% |
| `alpha_9209_xauusd_30m_gp_ema20_min2_gt05_ret_32_l_0_5_lo` | XAUUSD | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +78.6% |
| `alpha_9210_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | XAUUSD | 5m | long_only | +0.2% | $+18 | +0.1% | 3.4% | 0.05 | 0.07 | 110 | 56.4% | 1.02 | +8.2% |
| `alpha_9211_xauusd_1h_comp_heiken_ma_impulse_ef_agree_ls` | XAUUSD | 1h | long_short | -53.6% | $-5,361 | -17.5% | 53.6% | -1.16 | -1.50 | 1,106 | 39.5% | 0.77 | +98.8% |
| `alpha_9212_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 15m | long_only | -27.1% | $-2,710 | -12.0% | 29.0% | -1.76 | -2.03 | 270 | 44.1% | 0.59 | +52.6% |
| `alpha_9213_xauusd_1d_hurst_variance_regime_4_36_0_12_1_6_so` | XAUUSD | 1d | short_only | -49.9% | $-4,992 | -10.9% | 51.6% | -1.22 | -1.56 | 122 | 37.7% | 0.45 | +89.9% |
| `alpha_9214_xauusd_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_s` | XAUUSD | 5m | short_only | -19.6% | $-1,958 | -13.7% | 21.7% | -1.20 | -2.21 | 426 | 25.8% | 0.81 | +8.2% |
| `alpha_9215_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 4h | short_only | -5.7% | $-570 | -1.2% | 10.1% | -0.24 | -0.32 | 68 | 47.1% | 0.83 | +98.3% |
| `alpha_9216_xauusd_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | XAUUSD | 15m | long_only | -40.8% | $-4,085 | -19.2% | 41.3% | -2.51 | -3.55 | 1,063 | 32.5% | 0.71 | +52.6% |
| `alpha_9217_xauusd_30m_kalman_efficiency_trend_12_8_0_55_3_30_ls` | XAUUSD | 30m | long_short | -18.9% | $-1,891 | -6.7% | 33.8% | -0.24 | -0.34 | 854 | 31.5% | 0.95 | +78.6% |
| `alpha_9218_xauusd_30m_gp_ema20_min2_ret_32_sub_re_0_45_so_eod21` | XAUUSD | 30m | short_only | -5.1% | $-510 | -1.7% | 21.5% | -0.08 | -0.15 | 464 | 39.0% | 0.98 | +78.6% |
| `alpha_9219_xauusd_1h_liquidity_sweep_reversal_40_0_28_6_so` | XAUUSD | 1h | short_only | -41.0% | $-4,096 | -12.4% | 44.0% | -1.61 | -1.92 | 587 | 46.9% | 0.65 | +98.8% |
| `alpha_9220_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea` | XAUUSD | 5m | long_short | -64.6% | $-6,465 | -50.5% | 64.7% | -6.04 | -6.56 | 2,009 | 47.3% | 0.60 | +8.2% |
| `alpha_9221_xauusd_15m_comp_kalman_eff_vwap_volum_filter_lo` | XAUUSD | 15m | long_only | -35.1% | $-3,511 | -16.1% | 35.2% | -1.94 | -2.76 | 1,282 | 34.6% | 0.77 | +52.6% |
| `alpha_9222_xauusd_15m_asia_range_breakout_0_7_20_0_0_lo_eod20` | XAUUSD | 15m | long_only | -8.6% | $-858 | -3.6% | 17.6% | -0.35 | -0.48 | 470 | 46.0% | 0.93 | +52.6% |
| `alpha_9223_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt` | XAUUSD | 1d | long_short | -14.8% | $-1,478 | -2.6% | 17.5% | -0.43 | -0.56 | 20 | 35.0% | 0.47 | +89.9% |
| `alpha_9224_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50` | XAUUSD | 5m | long_short | -35.2% | $-3,520 | -25.4% | 35.2% | -5.37 | -5.70 | 953 | 34.9% | 0.45 | +8.2% |
| `alpha_9225_xauusd_5m_gp_ema20_min2_min2_volr_6_2_0_5_lo` | XAUUSD | 5m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +8.2% |
| `alpha_9226_xauusd_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5_1` | XAUUSD | 5m | short_only | -7.4% | $-739 | -5.1% | 9.7% | -0.78 | -1.49 | 473 | 30.4% | 0.87 | +8.2% |
| `alpha_9227_xauusd_1h_hurst_variance_regime_4_36_0_12_1_6_lo` | XAUUSD | 1h | long_only | -37.6% | $-3,762 | -11.1% | 44.2% | -1.10 | -1.32 | 1,823 | 50.9% | 0.84 | +98.8% |
| `alpha_9228_xauusd_15m_comp_kalman_eff_intraday_s_filter_ls_eod21` | XAUUSD | 15m | long_short | -41.5% | $-4,152 | -19.6% | 42.1% | -2.56 | -3.35 | 1,000 | 33.8% | 0.69 | +52.6% |
| `alpha_9229_xauusd_4h_kalman_efficiency_trend_40_5_0_4_3_30_ls` | XAUUSD | 4h | long_short | +33.2% | $+3,322 | +5.9% | 25.6% | 0.44 | 0.63 | 98 | 40.8% | 1.38 | +98.3% |
| `alpha_9230_ethusdt_30m_gp_ema20_min2_add_ret_4_wic_0_3_ls_eod22` | ETHUSDT | 30m | long_short | -64.0% | $-6,404 | -28.8% | 65.2% | -0.92 | -1.41 | 608 | 38.6% | 0.82 | -30.2% |
| `alpha_9231_ethusdt_4h_gp_ema20_min2_mul_fundz_21_0_5_lo` | ETHUSDT | 4h | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -62.2% |
| `alpha_9232_ethusdt_15m_comp_daily_anch_prev_day_h_agree_lo_eod21` | ETHUSDT | 15m | long_only | -8.8% | $-885 | -3.7% | 16.3% | -0.46 | -0.67 | 111 | 36.9% | 0.83 | -48.0% |
| `alpha_9233_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus` | ETHUSDT | 30m | short_only | -30.1% | $-3,011 | -11.2% | 49.8% | -0.32 | -0.50 | 469 | 41.1% | 0.93 | -30.2% |
| `alpha_9234_ethusdt_5m_gp_ema20_add_min2_wick_1_wi_0_35_so_eod20` | ETHUSDT | 5m | short_only | -3.8% | $-375 | -2.6% | 4.5% | -0.82 | -0.82 | 1 | 0.0% | 0.00 | -37.8% |
| `alpha_9235_ethusdt_15m_kalman_efficiency_trend_18_3_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -0.2% | $-19 | -0.1% | 36.9% | 0.17 | 0.33 | 552 | 33.5% | 1.04 | -48.0% |
| `alpha_9236_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | ETHUSDT | 15m | long_only | -37.1% | $-3,715 | -17.2% | 56.2% | -0.69 | -0.84 | 324 | 54.3% | 0.83 | -48.0% |
| `alpha_9237_ethusdt_1d_gp_ema20_min2_ret_16_sub_vo_0_3_ls` | ETHUSDT | 1d | long_short | -96.1% | $-9,613 | -41.9% | 98.4% | -0.49 | -0.66 | 26 | 38.5% | 0.55 | +152.5% |
| `alpha_9238_ethusdt_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | ETHUSDT | 5m | short_only | -94.6% | $-9,465 | -86.2% | 94.7% | -6.95 | -8.00 | 2,713 | 29.1% | 0.63 | -37.8% |
| `alpha_9239_ethusdt_5m_asymmetric_semivariance_24_0_42_momentum_s` | ETHUSDT | 5m | short_only | -91.2% | $-9,123 | -80.7% | 92.3% | -4.21 | -5.23 | 2,020 | 30.1% | 0.70 | -37.8% |
| `alpha_9240_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | long_only | -11.9% | $-1,190 | -5.0% | 25.0% | -0.34 | -0.50 | 248 | 46.8% | 0.91 | -48.0% |
| `alpha_9241_ethusdt_1h_gp_ema20_min2_gt10_volr_8_3_0_3_ls` | ETHUSDT | 1h | long_short | +3.7% | $+372 | +0.9% | 2.4% | 0.37 | 1.36 | 4 | 25.0% | 3.36 | +26.9% |
| `alpha_9242_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me` | ETHUSDT | 5m | long_short | -89.7% | $-8,967 | -78.5% | 89.9% | -4.39 | -4.88 | 1,905 | 54.0% | 0.66 | -37.8% |
| `alpha_9243_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_thrus` | ETHUSDT | 15m | long_only | -76.7% | $-7,673 | -44.7% | 81.3% | -1.80 | -2.79 | 1,532 | 36.0% | 0.81 | -48.0% |
| `alpha_9244_ethusdt_15m_asia_range_breakout_0_7_20_0_0_so_eod20` | ETHUSDT | 15m | short_only | +63.2% | $+6,323 | +22.0% | 27.8% | 0.79 | 1.24 | 474 | 46.0% | 1.18 | -48.0% |
| `alpha_9245_ethusdt_5m_liquidity_sweep_reversal_40_0_38_10_so` | ETHUSDT | 5m | short_only | -74.7% | $-7,468 | -60.5% | 76.8% | -3.60 | -4.16 | 1,802 | 46.6% | 0.71 | -37.8% |
| `alpha_9246_ethusdt_30m_gp_ema20_add_gt05_volr_8_32_0_45_so_eod21` | ETHUSDT | 30m | short_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -30.2% |
| `alpha_9247_ethusdt_30m_hurst_variance_regime_8_96_0_16_1_8_lo` | ETHUSDT | 30m | long_only | -89.1% | $-8,906 | -52.0% | 91.2% | -1.78 | -2.30 | 1,754 | 39.2% | 0.77 | -30.2% |
| `alpha_9248_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1` | ETHUSDT | 5m | long_short | +30.3% | $+3,026 | +19.6% | 20.3% | 0.77 | 1.74 | 433 | 32.8% | 1.14 | -37.8% |
| `alpha_9249_ethusdt_5m_kalman_efficiency_trend_18_8_0_25_3_30_ls` | ETHUSDT | 5m | long_short | -95.7% | $-9,566 | -88.0% | 96.8% | -3.29 | -4.40 | 3,098 | 26.1% | 0.78 | -37.8% |
| `alpha_9250_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5` | ETHUSDT | 5m | long_only | -19.7% | $-1,972 | -13.8% | 22.5% | -1.64 | -1.96 | 345 | 48.1% | 0.72 | -37.8% |
| `alpha_9251_ethusdt_15m_asymmetric_semivariance_60_0_32_contraria` | ETHUSDT | 15m | short_only | -74.8% | $-7,483 | -42.9% | 79.0% | -1.13 | -1.37 | 488 | 55.5% | 0.74 | -48.0% |
| `alpha_9252_ethusdt_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_t` | ETHUSDT | 15m | long_only | -44.0% | $-4,399 | -21.0% | 49.4% | -0.71 | -1.21 | 1,046 | 35.0% | 0.90 | -48.0% |
| `alpha_9253_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp` | ETHUSDT | 1h | short_only | -61.6% | $-6,160 | -21.3% | 67.3% | -1.08 | -1.23 | 251 | 49.4% | 0.65 | +26.9% |
| `alpha_9254_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | long_short | -99.5% | $-9,947 | -97.1% | 99.5% | -10.14 | -10.03 | 4,679 | 25.3% | 0.60 | -37.8% |
| `alpha_9255_ethusdt_30m_gp_ema20_min2_neg_wick_4_su_0_5_lo` | ETHUSDT | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | -30.2% |
| `alpha_9256_ethusdt_30m_gp_min2_ema20_wick_12_min2_0_35_so_eod20` | ETHUSDT | 30m | short_only | -99.1% | $-9,910 | -79.1% | 99.1% | -3.08 | -4.17 | 4,545 | 37.3% | 0.77 | -30.2% |
| `alpha_9257_ethusdt_15m_liquidity_sweep_reversal_60_0_38_16_ls` | ETHUSDT | 15m | long_short | -95.0% | $-9,503 | -70.4% | 95.6% | -2.67 | -3.13 | 1,453 | 52.6% | 0.71 | -48.0% |
| `alpha_9258_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_so_eod21` | ETHUSDT | 5m | short_only | -15.4% | $-1,541 | -10.7% | 15.8% | -2.36 | -2.66 | 99 | 33.3% | 0.41 | -37.8% |
| `alpha_9259_ethusdt_1h_hurst_variance_regime_4_96_0_12_1_6_so` | ETHUSDT | 1h | short_only | -89.7% | $-8,967 | -43.3% | 92.1% | -1.65 | -2.09 | 1,705 | 41.2% | 0.76 | +26.9% |
| `alpha_9260_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_10` | ETHUSDT | 15m | long_only | -32.3% | $-3,227 | -14.6% | 38.2% | -1.05 | -1.31 | 229 | 48.5% | 0.73 | -48.0% |
| `alpha_9261_ethusdt_5m_gp_ema20_add_ema8_volr_6_24_0_5_lo` | ETHUSDT | 5m | long_only | +0.9% | $+88 | +0.6% | 4.6% | 0.14 | 0.23 | 38 | 47.4% | 1.08 | -37.8% |
| `alpha_9262_ethusdt_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 5m | long_short | -30.1% | $-3,008 | -21.5% | 31.9% | -2.02 | -2.48 | 335 | 45.4% | 0.69 | -37.8% |
| `alpha_9263_ethusdt_15m_hurst_variance_regime_3_48_0_16_1_8_ls` | ETHUSDT | 15m | long_short | -100.0% | $-9,998 | -97.2% | 100.0% | -7.96 | -8.07 | 8,073 | 36.5% | 0.61 | -48.0% |
| `alpha_9264_ethusdt_15m_asia_range_breakout_0_7_20_0_0_lo_eod20` | ETHUSDT | 15m | long_only | -22.9% | $-2,287 | -10.0% | 38.2% | -0.15 | -0.23 | 501 | 44.5% | 0.97 | -48.0% |
| `alpha_9265_ethusdt_5m_vwap_volume_dislocation_20_2_0_1_45_absorp` | ETHUSDT | 5m | long_short | -70.7% | $-7,070 | -56.4% | 71.6% | -6.04 | -6.29 | 1,072 | 41.6% | 0.48 | -37.8% |
| `alpha_9266_ethusdt_15m_gp_ema20_min2_mul_vsurge_20_0_3_ls_eod22` | ETHUSDT | 15m | long_short | -0.8% | $-83 | -0.3% | 17.3% | 0.00 | 0.01 | 113 | 40.7% | 1.00 | -48.0% |
| `alpha_9267_ethusdt_4h_gp_ema20_min2_ema20_ret_16_0_5_lo` | ETHUSDT | 4h | long_only | +7.7% | $+765 | +1.5% | 5.1% | 0.31 | 0.55 | 2 | 100.0% | 999.00 | -62.2% |
| `alpha_9268_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2` | ETHUSDT | 5m | short_only | -19.6% | $-1,963 | -13.7% | 23.1% | -1.37 | -1.75 | 273 | 41.8% | 0.76 | -37.8% |
| `alpha_9269_ethusdt_15m_kalman_efficiency_trend_18_3_0_55_3_30_lo` | ETHUSDT | 15m | long_only | +6.6% | $+661 | +2.6% | 44.0% | 0.24 | 0.48 | 430 | 32.3% | 1.06 | -48.0% |
| `alpha_9270_ethusdt_30m_gp_ema20_eff_8_0_5_lo_eod0` | ETHUSDT | 30m | long_only | -3.1% | $-309 | -1.0% | 26.4% | 0.00 | 0.01 | 123 | 32.5% | 1.00 | -30.2% |
| `alpha_9271_ethusdt_5m_asymmetric_semivariance_36_0_22_momentum_s` | ETHUSDT | 5m | short_only | -86.0% | $-8,596 | -73.5% | 88.4% | -2.82 | -3.78 | 1,912 | 30.7% | 0.77 | -37.8% |
| `alpha_9272_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_so_eod2` | ETHUSDT | 15m | short_only | -1.1% | $-111 | -0.5% | 1.2% | -1.09 | -1.09 | 3 | 0.0% | 0.00 | -48.0% |
| `alpha_9273_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -34.2% | $-3,419 | -13.0% | 45.6% | -0.83 | -1.15 | 278 | 40.3% | 0.79 | -30.2% |
| `alpha_9274_ethusdt_5m_asia_range_breakout_0_7_20_1_2_ls_eod20` | ETHUSDT | 5m | long_short | -5.9% | $-594 | -4.1% | 17.2% | -0.17 | -0.31 | 110 | 40.0% | 0.94 | -37.8% |
| `alpha_9275_ethusdt_1d_gp_ema20_min2_sub_volr_12_4_0_3_ls` | ETHUSDT | 1d | long_short | -100.0% | $-9,884 | -52.5% | 100.0% | 0.53 | 1.53 | 18 | 50.0% | 0.53 | +152.5% |
| `alpha_9276_ethusdt_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10` | ETHUSDT | 15m | long_short | -64.9% | $-6,489 | -34.6% | 68.4% | -0.81 | -1.30 | 2,546 | 34.0% | 0.92 | -48.0% |
| `alpha_9277_ethusdt_1h_hurst_variance_regime_4_96_0_16_1_8_so` | ETHUSDT | 1h | short_only | -83.7% | $-8,370 | -36.5% | 86.9% | -1.58 | -2.09 | 1,266 | 38.9% | 0.74 | +26.9% |
| `alpha_9278_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1` | ETHUSDT | 5m | long_only | -22.4% | $-2,236 | -15.7% | 40.1% | -0.60 | -1.21 | 347 | 30.0% | 0.89 | -37.8% |
| `alpha_9279_ethusdt_5m_kalman_efficiency_trend_18_8_0_4_3_30_ls` | ETHUSDT | 5m | long_short | -90.2% | $-9,019 | -79.2% | 93.0% | -2.55 | -3.54 | 2,639 | 27.5% | 0.81 | -37.8% |
| `alpha_9280_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | short_only | -21.1% | $-2,110 | -9.2% | 31.8% | -0.57 | -0.70 | 294 | 51.0% | 0.87 | -48.0% |
| `alpha_9281_ethusdt_15m_asymmetric_semivariance_36_0_32_contraria` | ETHUSDT | 15m | long_only | -82.7% | $-8,269 | -50.9% | 88.1% | -1.53 | -1.88 | 874 | 56.0% | 0.77 | -48.0% |
| `alpha_9282_ethusdt_30m_gp_neg_min2_sub_ret_8_eff_8_0_5_lo_eod0` | ETHUSDT | 30m | long_only | -5.3% | $-526 | -1.8% | 20.0% | -0.18 | -0.25 | 94 | 51.1% | 0.91 | -30.2% |
| `alpha_9283_ethusdt_5m_liquidity_sweep_reversal_40_0_38_16_so` | ETHUSDT | 5m | short_only | -78.8% | $-7,879 | -65.0% | 81.3% | -3.31 | -3.77 | 1,597 | 49.0% | 0.71 | -37.8% |
| `alpha_9284_ethusdt_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mea` | ETHUSDT | 5m | long_short | -80.1% | $-8,007 | -66.4% | 82.3% | -2.85 | -3.13 | 958 | 60.9% | 0.65 | -37.8% |
| `alpha_9285_ethusdt_30m_hurst_variance_regime_8_96_0_2_2_0_lo` | ETHUSDT | 30m | long_only | -85.5% | $-8,551 | -47.3% | 88.2% | -1.68 | -2.19 | 1,504 | 37.8% | 0.76 | -30.2% |
| `alpha_9286_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5` | ETHUSDT | 5m | short_only | -83.1% | $-8,310 | -70.0% | 83.4% | -5.05 | -6.53 | 1,749 | 27.3% | 0.66 | -37.8% |
| `alpha_9287_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | -12.7% | $-1,273 | -3.3% | 22.2% | -0.32 | -0.40 | 125 | 52.8% | 0.85 | +26.9% |
| `alpha_9288_nasdaq_30m_gp_ema20_add_mul_ret_8_wick_0_45_so_eod21` | NASDAQ | 30m | short_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +13.9% |
| `alpha_9289_nasdaq_4h_gp_ema20_min2_add_wick_1_wi_0_45_so` | NASDAQ | 4h | short_only | +1.3% | $+135 | +1.9% | 3.9% | 0.39 | 0.70 | 5 | 80.0% | 1.46 | +14.1% |
| `alpha_9290_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr` | NASDAQ | 15m | short_only | -48.5% | $-4,846 | -60.5% | 49.3% | -6.31 | -7.96 | 488 | 18.9% | 0.43 | +14.1% |
| `alpha_9291_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 30m | short_only | -6.2% | $-618 | -8.5% | 8.6% | -1.46 | -1.75 | 65 | 44.6% | 0.65 | +13.9% |
| `alpha_9292_nasdaq_5m_gp_ema20_min2_mul_ret_32_vs_0_35_so_eod20` | NASDAQ | 5m | short_only | -58.9% | $-5,894 | -71.2% | 59.7% | -8.81 | -9.30 | 655 | 29.3% | 0.41 | +14.0% |
| `alpha_9293_nasdaq_1d_gp_ema20_min2_ema8_ret_32_s_0_3_ls` | NASDAQ | 1d | long_short | -2.8% | $-283 | -3.9% | 9.6% | -0.14 | -0.22 | 2 | 50.0% | 0.40 | +14.3% |
| `alpha_9294_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1` | NASDAQ | 15m | long_short | -21.4% | $-2,137 | -28.6% | 21.8% | -3.98 | -4.43 | 139 | 36.0% | 0.42 | +14.1% |
| `alpha_9295_nasdaq_5m_asymmetric_semivariance_24_0_32_momentum_so` | NASDAQ | 5m | short_only | -75.8% | $-7,577 | -86.2% | 75.9% | -11.22 | -10.79 | 1,177 | 20.0% | 0.36 | +14.0% |
| `alpha_9296_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_tre` | NASDAQ | 5m | short_only | -66.4% | $-6,636 | -78.2% | 66.5% | -14.62 | -12.44 | 1,153 | 25.1% | 0.37 | +14.0% |
| `alpha_9297_nasdaq_15m_liquidity_sweep_reversal_60_0_38_16_lo` | NASDAQ | 15m | long_only | -19.9% | $-1,994 | -26.7% | 23.1% | -2.42 | -2.76 | 176 | 42.6% | 0.59 | +14.1% |
| `alpha_9298_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 15m | long_short | +10.5% | $+1,050 | +15.0% | 9.6% | 0.88 | 1.32 | 149 | 48.3% | 1.18 | +14.1% |
| `alpha_9299_nasdaq_1h_hurst_variance_regime_6_72_0_12_1_6_so` | NASDAQ | 1h | short_only | -21.3% | $-2,128 | -28.5% | 21.6% | -2.50 | -3.10 | 278 | 39.6% | 0.67 | +13.9% |
| `alpha_9300_nasdaq_5m_comp_kalman_eff_intraday_s_filter_lo_eod21` | NASDAQ | 5m | long_only | -33.6% | $-3,358 | -43.6% | 33.6% | -10.49 | -10.05 | 368 | 19.6% | 0.26 | +14.0% |
| `alpha_9301_nasdaq_15m_kalman_efficiency_trend_28_8_0_25_3_30_ls` | NASDAQ | 15m | long_short | -33.7% | $-3,375 | -43.8% | 38.4% | -2.47 | -3.34 | 377 | 28.1% | 0.71 | +14.1% |
| `alpha_9302_nasdaq_30m_gp_ema20_min2_fundz_42_neg_0_5_lo_eod0` | NASDAQ | 30m | long_only | -6.6% | $-661 | -9.1% | 7.5% | -1.71 | -1.86 | 31 | 32.3% | 0.40 | +13.9% |
| `alpha_9303_nasdaq_1h_gp_ema20_min2_gt05_ret_8_lt_0_3_ls` | NASDAQ | 1h | long_short | +0.9% | $+91 | +1.3% | 0.9% | 0.94 | 1.95 | 5 | 40.0% | 5.85 | +13.9% |
| `alpha_9304_nasdaq_15m_asia_range_breakout_0_7_20_0_0_so_eod20` | NASDAQ | 15m | short_only | -19.8% | $-1,984 | -26.6% | 22.6% | -2.17 | -2.75 | 142 | 35.2% | 0.64 | +14.1% |
| `alpha_9305_nasdaq_5m_comp_hurst_vari_liquidity_dip_in_so` | NASDAQ | 5m | short_only | -64.6% | $-6,457 | -76.6% | 64.9% | -14.02 | -11.86 | 1,042 | 23.6% | 0.26 | +14.0% |
| `alpha_9306_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l` | NASDAQ | 5m | long_short | -20.7% | $-2,067 | -27.7% | 25.6% | -2.57 | -4.40 | 257 | 26.1% | 0.70 | +14.0% |
| `alpha_9307_nasdaq_30m_hurst_variance_regime_8_48_0_2_2_0_lo` | NASDAQ | 30m | long_only | -32.2% | $-3,223 | -42.0% | 36.0% | -4.24 | -4.95 | 398 | 33.7% | 0.55 | +13.9% |
| `alpha_9308_nasdaq_5m_session_gated_reversal_7_13_10_25_0_75_0_50` | NASDAQ | 5m | short_only | -14.5% | $-1,445 | -19.6% | 14.6% | -7.35 | -7.39 | 203 | 24.1% | 0.25 | +14.0% |
| `alpha_9309_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 1h | short_only | -6.2% | $-625 | -8.6% | 10.6% | -1.49 | -1.84 | 81 | 40.7% | 0.69 | +13.9% |
| `alpha_9310_nasdaq_15m_comp_intraday_c_prev_day_h_agree_ls_eod21` | NASDAQ | 15m | long_short | -20.5% | $-2,049 | -27.5% | 21.0% | -4.79 | -5.05 | 165 | 25.4% | 0.38 | +14.1% |
| `alpha_9311_nasdaq_15m_asymmetric_semivariance_60_0_42_contrarian` | NASDAQ | 15m | long_short | -30.1% | $-3,009 | -39.4% | 30.7% | -3.14 | -3.73 | 245 | 46.5% | 0.59 | +14.1% |
| `alpha_9312_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0` | NASDAQ | 5m | long_only | -64.8% | $-6,481 | -76.8% | 64.9% | -15.60 | -12.71 | 920 | 18.3% | 0.27 | +14.0% |
| `alpha_9313_nasdaq_5m_liquidity_sweep_reversal_24_0_38_16_so` | NASDAQ | 5m | short_only | -61.0% | $-6,100 | -73.2% | 61.4% | -9.05 | -9.51 | 979 | 28.8% | 0.39 | +14.0% |
| `alpha_9314_nasdaq_30m_gp_ema20_ret_4_0_45_so_eod21` | NASDAQ | 30m | short_only | -13.5% | $-1,353 | -18.4% | 15.0% | -2.20 | -2.91 | 97 | 30.9% | 0.59 | +13.9% |
| `alpha_9315_nasdaq_30m_gp_ema20_min2_sub_vsurge_36_0_5_lo` | NASDAQ | 30m | long_only | +0.2% | $+23 | +0.3% | 0.2% | 1.18 | 0.00 | 1 | 100.0% | 999.00 | +13.9% |
| `alpha_9316_nasdaq_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10_t` | NASDAQ | 15m | long_short | -64.3% | $-6,428 | -76.3% | 64.6% | -8.45 | -8.95 | 811 | 23.9% | 0.44 | +14.1% |
| `alpha_9317_nasdaq_5m_kalman_efficiency_trend_28_8_0_25_3_30_so` | NASDAQ | 5m | short_only | -49.9% | $-4,985 | -61.9% | 50.8% | -5.71 | -7.48 | 569 | 21.3% | 0.50 | +14.0% |
| `alpha_9318_nasdaq_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | NASDAQ | 5m | long_only | -3.7% | $-372 | -5.2% | 4.4% | -2.18 | -2.53 | 47 | 40.4% | 0.48 | +14.0% |
| `alpha_9319_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_thrust` | NASDAQ | 15m | long_short | -66.6% | $-6,662 | -78.5% | 67.7% | -8.19 | -8.58 | 888 | 27.9% | 0.48 | +14.1% |
| `alpha_9320_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | NASDAQ | 15m | short_only | -20.8% | $-2,082 | -27.9% | 22.1% | -3.32 | -3.76 | 144 | 39.6% | 0.48 | +14.1% |
| `alpha_9321_nasdaq_4h_gp_ema20_min2_min2_vsurge_2_0_5_lo` | NASDAQ | 4h | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +14.1% |
| `alpha_9322_nasdaq_5m_asia_range_breakout_0_7_20_1_2_ls_eod20` | NASDAQ | 5m | long_short | -19.4% | $-1,941 | -26.1% | 20.9% | -2.00 | -2.72 | 218 | 34.9% | 0.72 | +14.0% |
| `alpha_9323_nasdaq_15m_hurst_variance_regime_3_48_0_12_1_6_lo` | NASDAQ | 15m | long_only | -74.4% | $-7,442 | -85.2% | 74.9% | -13.53 | -11.82 | 1,507 | 23.2% | 0.34 | +14.1% |
| `alpha_9324_nasdaq_30m_gp_neg_min2_gt05_volr_6_24_0_5_lo_eod0` | NASDAQ | 30m | long_only | -13.8% | $-1,381 | -18.8% | 16.2% | -1.89 | -2.24 | 269 | 46.8% | 0.72 | +13.9% |
| `alpha_9325_nasdaq_1d_gp_ema20_min2_mul_ret_4_vsu_0_3_ls` | NASDAQ | 1d | long_short | +3.9% | $+385 | +5.4% | 9.7% | 0.40 | 0.64 | 2 | 50.0% | 2.20 | +14.3% |
| `alpha_9326_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | NASDAQ | 15m | short_only | -7.1% | $-710 | -9.8% | 7.6% | -3.64 | -3.76 | 27 | 22.2% | 0.19 | +14.1% |
| `alpha_9327_nasdaq_5m_comp_hurst_vari_ibs_revers_dip_in_so` | NASDAQ | 5m | short_only | -97.9% | $-9,790 | -99.6% | 97.9% | -43.06 | -17.47 | 3,857 | 9.4% | 0.08 | +14.0% |
| `alpha_9328_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_24_2_l` | NASDAQ | 5m | long_short | -33.0% | $-3,305 | -43.0% | 33.7% | -5.38 | -5.63 | 294 | 35.7% | 0.43 | +14.0% |
| `alpha_9329_nasdaq_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -9.6% | $-962 | -13.2% | 14.2% | -2.91 | -3.55 | 72 | 27.8% | 0.47 | +13.9% |
| `alpha_9330_nasdaq_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre` | NASDAQ | 5m | long_only | -62.9% | $-6,290 | -75.0% | 63.2% | -12.25 | -11.19 | 913 | 22.9% | 0.34 | +14.0% |
| `alpha_9331_nasdaq_15m_kalman_efficiency_trend_28_8_0_4_3_30_ls` | NASDAQ | 15m | long_short | -31.4% | $-3,140 | -41.0% | 36.3% | -2.36 | -3.23 | 331 | 29.9% | 0.71 | +14.1% |
| `alpha_9332_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_so_eod21` | NASDAQ | 15m | short_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +14.1% |
| `alpha_9333_nasdaq_5m_asymmetric_semivariance_24_0_42_momentum_so` | NASDAQ | 5m | short_only | -64.4% | $-6,439 | -76.4% | 64.5% | -10.23 | -10.52 | 971 | 21.6% | 0.40 | +14.0% |
| `alpha_9334_nasdaq_15m_asia_range_breakout_0_7_20_0_8_ls_eod20` | NASDAQ | 15m | long_short | -18.5% | $-1,853 | -24.9% | 21.2% | -2.49 | -3.25 | 161 | 34.2% | 0.62 | +14.1% |
| `alpha_9335_nasdaq_1h_hurst_variance_regime_6_72_0_16_1_8_so` | NASDAQ | 1h | short_only | -23.1% | $-2,314 | -30.8% | 23.4% | -3.14 | -3.73 | 224 | 37.0% | 0.57 | +13.9% |
| `alpha_9336_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1` | NASDAQ | 5m | long_only | -15.0% | $-1,503 | -20.4% | 23.8% | -1.80 | -3.18 | 217 | 29.9% | 0.75 | +14.0% |
| `alpha_9337_nasdaq_5m_liquidity_sweep_reversal_16_0_28_16_lo` | NASDAQ | 5m | long_only | -67.8% | $-6,785 | -79.6% | 68.6% | -9.24 | -9.30 | 1,274 | 34.4% | 0.48 | +14.0% |
| `alpha_9338_nasdaq_30m_gp_add_min2_neg_fundz_21_vo_0_35_so_eod20` | NASDAQ | 30m | short_only | -29.8% | $-2,980 | -39.0% | 30.1% | -3.84 | -4.96 | 223 | 33.2% | 0.50 | +13.9% |
| `alpha_9339_nasdaq_15m_gp_ema20_min2_ret_32_sub_vo_0_3_ls` | NASDAQ | 15m | long_short | -36.6% | $-3,661 | -47.2% | 37.8% | -3.47 | -4.70 | 231 | 26.0% | 0.53 | +14.1% |
| `alpha_9340_nasdaq_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean` | NASDAQ | 5m | long_short | -50.3% | $-5,031 | -62.4% | 51.7% | -7.18 | -7.17 | 637 | 40.0% | 0.41 | +14.0% |
| `alpha_9341_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt` | NASDAQ | 1h | short_only | -4.5% | $-453 | -6.3% | 13.4% | -0.77 | -1.00 | 72 | 45.8% | 0.82 | +13.9% |
| `alpha_9342_nasdaq_15m_gp_ema20_min2_gt05_wick_4_r_0_3_ls_eod22` | NASDAQ | 15m | long_short | -32.4% | $-3,240 | -42.2% | 33.6% | -3.54 | -4.87 | 290 | 28.3% | 0.59 | +14.1% |
| `alpha_9343_nasdaq_30m_hurst_variance_regime_8_72_0_12_1_6_lo` | NASDAQ | 30m | long_only | -37.8% | $-3,782 | -48.6% | 39.9% | -4.68 | -5.40 | 478 | 36.6% | 0.54 | +13.9% |
| `alpha_9344_nasdaq_5m_session_gated_reversal_7_13_10_25_0_75_0_50` | NASDAQ | 5m | long_only | -13.6% | $-1,359 | -18.5% | 13.8% | -7.22 | -6.95 | 173 | 26.0% | 0.22 | +14.0% |
| `alpha_9345_nasdaq_5m_kalman_efficiency_trend_18_5_0_4_3_30_ls` | NASDAQ | 5m | long_short | -79.0% | $-7,902 | -88.8% | 79.2% | -10.54 | -10.45 | 1,373 | 20.0% | 0.45 | +14.0% |
| `alpha_9346_nasdaq_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5_1` | NASDAQ | 5m | short_only | -24.9% | $-2,491 | -33.0% | 25.3% | -6.26 | -7.65 | 293 | 22.9% | 0.38 | +14.0% |
| `alpha_9347_nasdaq_15m_asymmetric_semivariance_24_0_22_contrarian` | NASDAQ | 15m | long_only | -36.3% | $-3,632 | -46.8% | 38.4% | -3.29 | -3.80 | 451 | 41.7% | 0.60 | +14.1% |
| `alpha_9348_nasdaq_15m_comp_daily_anch_prev_day_h_agree_lo_eod21` | NASDAQ | 15m | long_only | -2.5% | $-249 | -3.5% | 5.3% | -1.07 | -1.31 | 34 | 41.2% | 0.64 | +14.1% |
| `alpha_9349_nasdaq_5m_vwap_volume_dislocation_20_1_6_1_25_absorpt` | NASDAQ | 5m | long_short | -75.7% | $-7,566 | -86.2% | 75.8% | -18.64 | -13.75 | 1,593 | 30.8% | 0.29 | +14.0% |
| `alpha_9350_nasdaq_30m_gp_sub_ret_8_mul_tanh_wick_0_35_so_eod20` | NASDAQ | 30m | short_only | -28.2% | $-2,821 | -37.1% | 29.2% | -3.60 | -5.25 | 326 | 23.9% | 0.59 | +13.9% |
| `alpha_9351_nasdaq_4h_gp_ema20_min2_gt05_wick_4_w_0_45_so` | NASDAQ | 4h | short_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +14.1% |
| `alpha_9352_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | NASDAQ | 15m | long_only | -5.6% | $-558 | -7.7% | 7.0% | -1.96 | -2.28 | 29 | 37.9% | 0.47 | +14.1% |
| `alpha_9353_nasdaq_5m_hurst_variance_regime_3_36_0_2_2_0_lo` | NASDAQ | 5m | long_only | -94.9% | $-9,487 | -98.4% | 94.9% | -32.93 | -16.54 | 2,952 | 11.9% | 0.13 | +14.0% |
| `alpha_9354_nasdaq_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre` | NASDAQ | 5m | long_short | -86.5% | $-8,654 | -94.0% | 86.6% | -17.07 | -13.16 | 1,788 | 23.1% | 0.34 | +14.0% |
| `alpha_9355_nasdaq_1h_gp_sub_ema20_fundz_42_min2_0_3_ls` | NASDAQ | 1h | long_short | -18.7% | $-1,866 | -25.1% | 25.8% | -1.65 | -2.06 | 126 | 43.6% | 0.66 | +13.9% |
| `alpha_9356_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1` | NASDAQ | 15m | long_only | -14.2% | $-1,424 | -19.3% | 14.6% | -3.09 | -3.30 | 68 | 39.7% | 0.37 | +14.1% |
| `alpha_9357_nasdaq_5m_comp_heiken_ma_liquidity_dip_in_so` | NASDAQ | 5m | short_only | -30.0% | $-2,998 | -39.3% | 31.2% | -9.81 | -9.76 | 366 | 18.9% | 0.28 | +14.0% |
| `alpha_9358_nasdaq_5m_asia_range_breakout_0_7_20_1_8_so_eod20` | NASDAQ | 5m | short_only | -22.8% | $-2,281 | -30.4% | 24.9% | -2.49 | -3.18 | 145 | 32.4% | 0.60 | +14.0% |
| `alpha_9359_nasdaq_15m_vwap_volume_dislocation_32_2_0_1_45_thrust` | NASDAQ | 15m | long_short | -50.4% | $-5,039 | -62.5% | 50.7% | -8.23 | -8.84 | 598 | 25.9% | 0.41 | +14.1% |
| `alpha_9360_nasdaq_30m_gp_min2_ret_16_vsurge_20_0_3_ls_eod22` | NASDAQ | 30m | long_short | -85.1% | $-8,509 | -93.0% | 85.3% | -12.24 | -11.32 | 1,655 | 22.1% | 0.40 | +13.9% |
| `alpha_9361_nasdaq_30m_gp_ema20_min2_sub_ret_8_eff_0_5_lo` | NASDAQ | 30m | long_only | +0.0% | $+0 | +0.0% | 0.0% | 0.00 | 0.00 | 0 | 0.0% | 0.00 | +13.9% |
| `alpha_9362_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr` | NASDAQ | 15m | short_only | -39.1% | $-3,912 | -50.1% | 39.6% | -5.50 | -6.66 | 340 | 22.4% | 0.48 | +14.1% |
| `alpha_9363_nasdaq_5m_liquidity_sweep_reversal_40_0_28_6_so` | NASDAQ | 5m | short_only | -66.9% | $-6,692 | -78.7% | 67.0% | -15.86 | -12.72 | 1,193 | 20.3% | 0.24 | +14.0% |
| `alpha_9364_nasdaq_5m_comp_kalman_eff_intraday_s_filter_ls_eod21` | NASDAQ | 5m | long_short | -56.8% | $-5,685 | -69.2% | 56.8% | -11.82 | -11.42 | 720 | 19.4% | 0.28 | +14.0% |
| `alpha_9365_nasdaq_15m_kalman_efficiency_trend_28_8_0_55_3_30_ls` | NASDAQ | 15m | long_short | -22.7% | $-2,270 | -30.3% | 28.5% | -1.68 | -2.45 | 291 | 29.9% | 0.78 | +14.1% |
| `alpha_9366_nasdaq_15m_asia_range_breakout_0_7_20_0_8_lo_eod20` | NASDAQ | 15m | long_only | -11.3% | $-1,127 | -15.4% | 19.0% | -1.79 | -2.31 | 122 | 36.9% | 0.68 | +14.1% |
| `alpha_9367_nasdaq_30m_hurst_variance_regime_8_72_0_16_1_8_lo` | NASDAQ | 30m | long_only | -39.0% | $-3,899 | -49.9% | 41.4% | -5.38 | -6.05 | 444 | 35.1% | 0.48 | +13.9% |

## 2. Cumulative Top-9 Ranking Board (Full Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | Sharpe | Return | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo` | XAUUSD | 5m | 2.31 | +7.3% | 2.1% | 33 | 0.00 | `2026-12-16` |
| **#2** | `alpha_2537_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.84 | +13.3% | 4.3% | 35 | 0.00 | `2026-12-11` |
| **#3** | `alpha_2571_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.65 | +13.5% | 4.6% | 35 | 0.00 | `2026-12-11` |
| **#4** | `alpha_7145_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 4h | 1.64 | +9.5% | 3.3% | 84 | 0.00 | `2026-12-20` |
| **#5** | `alpha_335_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_lo` | NASDAQ | 30m | 1.64 | +7.0% | 5.2% | 47 | 0.00 | `2026-11-28` |
| **#6** | `alpha_7400_xauusd_30m_gp_ema20_min2_add_ret_32_vo_0_5_lo` | XAUUSD | 30m | 1.49 | +17.7% | 2.7% | 38 | 0.00 | `2026-12-20` |
| **#7** | `alpha_8141_xauusd_30m_comp_asymmetric_vwap_volum_dip_in_lo` | XAUUSD | 30m | 1.40 | +16.4% | 3.1% | 90 | 0.00 | `2026-12-22` |
| **#8** | `alpha_3810_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 4h | 1.35 | +423.1% | 27.0% | 137 | 0.00 | `2026-12-13` |
| **#9** | `alpha_1366_nasdaq_4h_comp_rsi_regime_impulse_ef_agree_ls` | NASDAQ | 4h | 1.32 | +13.8% | 10.6% | 57 | 0.00 | `2026-12-07` |

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_9141_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_9121_nasdaq_1h_vwap_volume_dislocation_32_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_9315_nasdaq_30m_gp_ema20_min2_sub_vsurge_36_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_9303_nasdaq_1h_gp_ema20_min2_gt05_ret_8_lt_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8764_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30`
- `alpha_9199_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_9084_ethusdt_15m_gp_ema20_min2_min2_ret_8_vo_0_5_lo_eod0`: เหตุผล `TRADES_LT_30`
- `alpha_8925_nasdaq_1d_gp_ema20_min2_eff_8_gt05_vo_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8772_xauusd_1h_gp_ema20_min2_sub_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_9275_ethusdt_1d_gp_ema20_min2_sub_volr_12_4_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE`
- `alpha_8883_ethusdt_15m_gp_ema20_min2_add_volr_8_32_0_35_so_eod20`: เหตุผล `TRADES_LT_30`
- `alpha_9127_nasdaq_1d_gp_ema20_max2_mul_ret_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8873_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo_eod0`: เหตุผล `TRADES_LT_30`
- `alpha_9325_nasdaq_1d_gp_ema20_min2_mul_ret_4_vsu_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_9289_nasdaq_4h_gp_ema20_min2_add_wick_1_wi_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_9241_ethusdt_1h_gp_ema20_min2_gt10_volr_8_3_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_8889_nasdaq_1d_gp_ema20_min2_ret_16_sub_vo_0_35_so`: เหตุผล `TRADES_LT_30`
- `alpha_9267_ethusdt_4h_gp_ema20_min2_ema20_ret_16_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_9071_ethusdt_15m_gp_ema20_min2_max2_ret_8_wi_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_8971_xauusd_1d_vwap_volume_dislocation_72_2_3_1_7_absorpti`: เหตุผล `TRADES_LT_30`
- `alpha_9089_ethusdt_4h_gp_ema20_min2_ema20_wick_4_0_45_so`: เหตุผล `TRADES_LT_30`
- `alpha_8762_xauusd_4h_gp_ema20_min2_ema8_eff_8_re_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_9235_ethusdt_15m_kalman_efficiency_trend_18_3_0_4_3_30_lo`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9087_ethusdt_15m_kalman_efficiency_trend_18_3_0_25_3_30_lo`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9005_xauusd_1d_gp_sub_ema20_neg_ret_8_min2_0_3_ls`: เหตุผล `TRADES_LT_30`
- `alpha_9001_xauusd_1h_gp_sub_ema20_ret_4_min2_gt0_0_5_lo`: เหตุผล `TRADES_LT_30`
- `alpha_8875_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9066_ethusdt_15m_comp_kalman_eff_intraday_s_filter_so_eod2`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9017_ethusdt_1d_gp_ema20_min2_sub_ret_4_wic_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE`
- `alpha_8851_ethusdt_15m_gp_ema20_min2_mul_volr_6_24_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9270_ethusdt_30m_gp_ema20_eff_8_0_5_lo_eod0`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9266_ethusdt_15m_gp_ema20_min2_mul_vsurge_20_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_8759_xauusd_30m_gp_ema20_add_max2_wick_12_w_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8803_xauusd_30m_gp_ema20_mul_sub_volr_8_32_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8820_xauusd_5m_gp_ema20_min2_neg_vsurge_12_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8828_ethusdt_4h_gp_ema20_min2_ret_16_sub_vo_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8829_ethusdt_30m_gp_ema20_min2_mul_fundz_9_w_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8838_ethusdt_1d_gp_ema20_max2_ema20_wick_4_0_3_ls`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8848_ethusdt_30m_gp_ema20_min2_ema8_ret_32_m_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8863_ethusdt_30m_gp_ema20_sub_gt05_eff_32_wi_0_45_so_eod21`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8887_nasdaq_4h_gp_ema20_min2_max2_ret_8_vo_0_45_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8908_nasdaq_15m_gp_ema20_min2_ema20_wick_4_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8910_nasdaq_30m_gp_ema20_gt05_wick_12_0_3_ls_eod22`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8917_nasdaq_30m_gp_ema20_min2_min2_ret_16_r_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8921_nasdaq_4h_gp_ema20_min2_gt10_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8932_nasdaq_30m_gp_ema20_min2_gt05_eff_16_w_0_35_so_eod20`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8939_nasdaq_5m_gp_ema20_min2_add_volr_12_4_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8952_nasdaq_30m_gp_min2_diff4_min2_eff_8_vo_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8955_nasdaq_4h_gp_ema20_min2_gt05_volr_8_3_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8969_xauusd_4h_gp_ema20_min2_sub_ret_8_ret_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8980_xauusd_30m_gp_ema20_min2_mul_wick_1_wi_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9011_ethusdt_4h_gp_ema20_min2_ltm05_wick_12_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9012_ethusdt_30m_gp_ema20_min2_mul_eff_16_vs_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9031_ethusdt_30m_gp_ema20_min2_sub_ret_8_fun_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9038_ethusdt_15m_gp_ema20_min2_sub_ret_8_vsu_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9041_ethusdt_5m_gp_ema20_min2_add_ret_32_wi_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9055_ethusdt_1d_gp_ema20_min2_mul_volr_12_4_0_3_ls`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9058_ethusdt_30m_gp_ema20_wick_1_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9075_ethusdt_30m_gp_ema20_min2_mul_fundz_42_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9091_nasdaq_4h_gp_ema20_min2_mul_vsurge_36_0_45_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9092_nasdaq_30m_gp_ema20_min2_gt05_eff_16_s_0_45_so_eod21`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9114_nasdaq_30m_gp_ema20_min2_sub_wick_4_wi_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9123_nasdaq_4h_gp_ema20_min2_min2_ret_8_vo_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9138_nasdaq_30m_gp_ema20_min2_mul_volr_12_4_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9143_nasdaq_5m_gp_ema20_min2_add_volr_6_24_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9148_nasdaq_30m_gp_ema20_add_max2_ret_8_vsu_0_45_so_eod21`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9153_nasdaq_4h_gp_ema20_min2_ltm05_eff_32_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9163_nasdaq_1d_gp_neg_min2_ema20_volr_6_24_0_3_ls`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9170_xauusd_30m_gp_ema20_mul_gt05_wick_4_vo_0_5_lo_eod0`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9209_xauusd_30m_gp_ema20_min2_gt05_ret_32_l_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9225_xauusd_5m_gp_ema20_min2_min2_volr_6_2_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9231_ethusdt_4h_gp_ema20_min2_mul_fundz_21_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9246_ethusdt_30m_gp_ema20_add_gt05_volr_8_32_0_45_so_eod21`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9255_ethusdt_30m_gp_ema20_min2_neg_wick_4_su_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9288_nasdaq_30m_gp_ema20_add_mul_ret_8_wick_0_45_so_eod21`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9321_nasdaq_4h_gp_ema20_min2_min2_vsurge_2_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9332_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_so_eod21`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9351_nasdaq_4h_gp_ema20_min2_gt05_wick_4_w_0_45_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9361_nasdaq_30m_gp_ema20_min2_sub_ret_8_eff_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8874_ethusdt_1d_gp_ema20_min2_ema8_fundz_9_0_35_so`: เหตุผล `LIQUIDATED, TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8814_xauusd_1d_vwap_volume_dislocation_72_1_6_1_25_absorpt`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8798_xauusd_1d_gp_ema20_min2_add_eff_16_wi_0_3_ls`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8967_xauusd_1d_kalman_efficiency_trend_40_8_0_4_3_30_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9009_xauusd_4h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8813_xauusd_5m_asia_range_breakout_0_7_20_0_8_lo_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8806_xauusd_1d_kalman_efficiency_trend_40_8_0_25_3_30_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9173_xauusd_4h_gp_ema20_min2_ret_32_sub_re_0_5_lo`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8837_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9046_ethusdt_30m_gp_ema20_min2_min2_ret_32_w_0_45_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9047_ethusdt_4h_gp_ema20_min2_max2_wick_12_0_45_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9218_xauusd_30m_gp_ema20_min2_ret_32_sub_re_0_45_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8760_xauusd_1d_kalman_efficiency_trend_40_5_0_55_3_30_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9171_xauusd_1d_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8866_ethusdt_4h_gp_ema20_min2_sub_ret_4_vol_0_45_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8805_xauusd_15m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9072_ethusdt_5m_asia_range_breakout_0_7_20_1_2_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9293_nasdaq_1d_gp_ema20_min2_ema8_ret_32_s_0_3_ls`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8841_ethusdt_30m_gp_ema20_min2_mul_volr_8_32_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9264_ethusdt_15m_asia_range_breakout_0_7_20_0_0_lo_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9201_xauusd_1h_kalman_efficiency_trend_40_8_0_55_3_30_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8987_xauusd_4h_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9274_ethusdt_5m_asia_range_breakout_0_7_20_1_2_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9282_ethusdt_30m_gp_neg_min2_sub_ret_8_eff_8_0_5_lo_eod0`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8885_ethusdt_5m_asia_range_breakout_0_7_20_0_8_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8802_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8766_xauusd_4h_comp_hurst_vari_donchian_b_filter_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8853_ethusdt_30m_gp_ema20_min2_eff_8_mul_ret_0_45_so_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9179_xauusd_1h_asymmetric_semivariance_24_0_42_momentum_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9215_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9049_ethusdt_15m_kalman_efficiency_trend_12_8_0_55_3_30_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9217_xauusd_30m_kalman_efficiency_trend_12_8_0_55_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8999_xauusd_30m_vwap_volume_dislocation_20_2_3_1_7_absorpt`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9015_ethusdt_15m_kalman_efficiency_trend_12_8_0_4_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9105_nasdaq_1h_gp_ema20_min2_sub_fundz_9_v_0_35_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8775_xauusd_5m_asia_range_breakout_0_7_20_0_0_lo_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9203_xauusd_4h_hurst_variance_regime_8_72_0_12_1_6_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8995_xauusd_1d_comp_heiken_ma_ibs_revers_dip_in_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9187_xauusd_4h_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9287_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9233_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9193_xauusd_1d_gp_ema20_min2_neg_wick_4_vo_0_3_ls`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8979_xauusd_4h_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8832_ethusdt_15m_kalman_efficiency_trend_12_5_0_55_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9240_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9178_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9222_xauusd_15m_asia_range_breakout_0_7_20_0_0_lo_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8852_ethusdt_1h_vwap_volume_dislocation_32_2_3_1_7_absorpt`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8786_xauusd_1d_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9028_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9053_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8795_xauusd_30m_gp_ema20_min2_mul_wick_12_w_0_45_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8830_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9095_nasdaq_1d_gp_ema20_min2_sub_ret_32_vo_0_35_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8785_xauusd_30m_gp_ema20_eff_16_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8776_xauusd_1d_hurst_variance_regime_3_72_0_2_2_0_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8901_nasdaq_1h_gp_ema20_min2_sub_ret_32_vo_0_35_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9223_xauusd_1d_vwap_volume_dislocation_72_2_0_1_45_absorpt`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8985_xauusd_30m_kalman_efficiency_trend_12_8_0_25_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9183_xauusd_1d_hurst_variance_regime_3_96_0_2_2_0_so`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9232_ethusdt_15m_comp_daily_anch_prev_day_h_agree_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8818_xauusd_4h_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8768_xauusd_30m_kalman_efficiency_trend_12_5_0_55_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9085_ethusdt_30m_vwap_volume_dislocation_48_2_0_1_45_thrus`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8961_nasdaq_1d_gp_ema20_min2_ret_32_ret_8_0_3_ls`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9237_ethusdt_1d_gp_ema20_min2_ret_16_sub_vo_0_3_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9181_xauusd_30m_kalman_efficiency_trend_12_8_0_4_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8821_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8915_nasdaq_1h_vwap_volume_dislocation_32_2_0_1_45_absorpt`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9207_xauusd_1h_asymmetric_semivariance_24_0_42_momentum_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8862_ethusdt_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8870_ethusdt_15m_kalman_efficiency_trend_12_8_0_25_3_30_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8997_xauusd_4h_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8826_xauusd_30m_asymmetric_semivariance_24_0_42_momentum_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9280_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9021_ethusdt_1h_gp_ema20_min2_fundz_21_max2_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9126_nasdaq_30m_gp_ema20_min2_ret_32_sub_ef_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9142_nasdaq_15m_asia_range_breakout_0_7_20_0_0_lo_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9204_xauusd_5m_asia_range_breakout_0_7_20_0_8_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9278_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8861_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9119_nasdaq_30m_gp_ema20_min2_max2_ret_32_w_0_5_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9022_ethusdt_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8976_xauusd_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_s`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8811_xauusd_15m_gp_ema20_max2_ema20_wick_4_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8761_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9236_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9044_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9056_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8780_xauusd_30m_liquidity_sweep_reversal_16_0_28_10_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9252_ethusdt_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_t`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8771_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8834_ethusdt_1h_gp_ema20_min2_fundz_21_sub_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9002_xauusd_30m_gp_ema20_min2_mul_ret_16_re_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8937_nasdaq_15m_kalman_efficiency_trend_28_3_0_55_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9176_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8839_ethusdt_15m_comp_kalman_eff_intraday_s_filter_ls_eod2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9341_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9226_xauusd_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8900_nasdaq_30m_gp_sub_ema20_ret_4_add_gt05_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9276_ethusdt_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9234_ethusdt_5m_gp_ema20_add_min2_wick_1_wi_0_35_so_eod20`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8840_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9024_ethusdt_30m_gp_ema20_min2_sub_volr_12_4_0_35_so_eod20`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9273_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8770_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8983_xauusd_1d_hurst_variance_regime_3_96_0_16_1_8_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9202_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9080_ethusdt_30m_gp_tanh_fundz_9_0_5_lo_eod0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9191_xauusd_1h_liquidity_sweep_reversal_60_0_28_10_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9184_xauusd_30m_gp_ema20_min2_ret_32_sub_vo_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9068_ethusdt_30m_gp_ema20_add_ret_16_ret_32_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9013_ethusdt_30m_vwap_volume_dislocation_48_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9208_xauusd_15m_comp_kalman_eff_intraday_s_filter_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8903_nasdaq_30m_kalman_efficiency_trend_40_8_0_55_3_30_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9230_ethusdt_30m_gp_ema20_min2_add_ret_4_wic_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8787_xauusd_15m_comp_kalman_eff_session_ga_dip_in_lo_eod21`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9070_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9010_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9157_nasdaq_1h_gp_ema20_min2_sub_volr_12_4_0_35_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9035_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8822_xauusd_1d_hurst_variance_regime_3_96_0_12_1_6_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9065_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9131_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8794_xauusd_30m_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9167_nasdaq_15m_kalman_efficiency_trend_28_5_0_55_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9260_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_10`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9052_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9348_nasdaq_15m_comp_daily_anch_prev_day_h_agree_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9253_ethusdt_1h_vwap_volume_dislocation_48_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8804_xauusd_30m_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9272_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_so_eod2`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9227_xauusd_1h_hurst_variance_regime_4_36_0_12_1_6_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8790_xauusd_4h_hurst_variance_regime_4_72_0_16_1_8_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8847_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9251_ethusdt_15m_asymmetric_semivariance_60_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8824_xauusd_4h_comp_hurst_vari_liquidity_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9211_xauusd_1h_comp_heiken_ma_impulse_ef_agree_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8782_xauusd_15m_gp_ema20_min2_mul_ret_32_vo_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9168_nasdaq_30m_gp_ema20_add_ema20_ret_32_r_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9078_ethusdt_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9158_nasdaq_30m_gp_ema20_add_mul_ret_16_wic_0_35_so_eod20`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9074_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9214_xauusd_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_s`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8872_ethusdt_1h_vwap_volume_dislocation_48_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8808_xauusd_1h_comp_rsi_regime_liquidity_dip_in_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8783_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9213_xauusd_1d_hurst_variance_regime_4_36_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8810_xauusd_15m_gp_ema20_min2_wick_12_zs24_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9048_ethusdt_15m_comp_kalman_eff_intraday_s_filter_lo_eod2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8797_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8938_nasdaq_15m_comp_kalman_eff_session_ga_dip_in_lo_eod21`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9180_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8940_nasdaq_5m_asia_range_breakout_0_7_20_0_0_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8800_xauusd_30m_asymmetric_semivariance_24_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8857_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8778_xauusd_1h_comp_rsi_regime_ibs_revers_dip_in_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8793_xauusd_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9108_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9177_xauusd_4h_comp_hurst_vari_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8867_ethusdt_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9057_ethusdt_1h_hurst_variance_regime_4_72_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9268_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8877_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8819_xauusd_15m_comp_daily_anch_prev_day_h_agree_ls_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9063_ethusdt_15m_asymmetric_semivariance_36_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9112_nasdaq_15m_asia_range_breakout_0_7_20_0_0_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8879_ethusdt_15m_comp_kalman_eff_session_ga_dip_in_ls_eod2`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9004_xauusd_15m_comp_kalman_eff_liquidity_dip_in_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8833_ethusdt_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9291_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9172_xauusd_15m_comp_daily_anch_prev_day_h_agree_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9175_xauusd_1h_vwap_volume_dislocation_20_1_6_1_25_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8855_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8869_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9309_nasdaq_1h_vwap_volume_dislocation_48_1_6_1_25_absorpt`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8835_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9200_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_s`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9281_ethusdt_15m_asymmetric_semivariance_36_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8968_xauusd_30m_gp_ema20_min2_neg_ret_32_su_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9198_xauusd_15m_gp_ema20_min2_mul_wick_1_wi_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8970_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9277_ethusdt_1h_hurst_variance_regime_4_96_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9219_xauusd_1h_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9018_ethusdt_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9027_ethusdt_1h_hurst_variance_regime_4_72_0_16_1_8_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9250_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9355_nasdaq_1h_gp_sub_ema20_fundz_42_min2_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9259_ethusdt_1h_hurst_variance_regime_4_96_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8825_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9285_ethusdt_30m_hurst_variance_regime_8_96_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9365_nasdaq_15m_kalman_efficiency_trend_28_8_0_55_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8812_xauusd_30m_liquidity_sweep_reversal_16_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8973_xauusd_1h_comp_heiken_ma_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9302_nasdaq_30m_gp_ema20_min2_fundz_42_neg_0_5_lo_eod0`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8893_nasdaq_15m_kalman_efficiency_trend_28_3_0_4_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8850_ethusdt_15m_asymmetric_semivariance_24_0_22_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9007_xauusd_30m_asymmetric_semivariance_24_0_32_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9006_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9103_nasdaq_15m_liquidity_sweep_reversal_60_0_28_16_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8978_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9042_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9212_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9033_ethusdt_15m_asymmetric_semivariance_24_0_42_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9247_ethusdt_30m_hurst_variance_regime_8_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9008_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9366_nasdaq_15m_asia_range_breakout_0_7_20_0_8_lo_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9336_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9243_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8882_ethusdt_1h_hurst_variance_regime_4_72_0_12_1_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9120_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8944_nasdaq_30m_gp_ema20_ema8_max2_fundz_42_0_45_so_eod21`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8773_xauusd_30m_gp_ema20_min2_add_volr_6_24_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9003_xauusd_30m_comp_asymmetric_ibs_revers_dip_in_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8864_ethusdt_5m_kalman_efficiency_trend_18_3_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8998_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9194_xauusd_30m_gp_ema20_min2_mul_ret_8_wic_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9324_nasdaq_30m_gp_neg_min2_gt05_volr_6_24_0_5_lo_eod0`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8844_ethusdt_1h_hurst_variance_regime_4_48_0_2_2_0_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8880_ethusdt_15m_asymmetric_semivariance_24_0_32_contraria`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9014_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8769_xauusd_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9221_xauusd_15m_comp_kalman_eff_vwap_volum_filter_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9197_xauusd_30m_comp_kalman_eff_ibs_revers_dip_in_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9352_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9133_nasdaq_15m_kalman_efficiency_trend_28_5_0_4_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9322_nasdaq_5m_asia_range_breakout_0_7_20_1_2_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9262_ethusdt_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8779_xauusd_15m_gp_ema20_min2_add_ret_16_wi_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8930_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_breakout_1_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8827_ethusdt_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9060_ethusdt_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8991_xauusd_15m_gp_ema20_min2_ret_16_sub_vo_0_3_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8990_xauusd_30m_gp_ema20_min2_ltm05_volr_12_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8956_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8989_xauusd_30m_liquidity_sweep_reversal_16_0_38_6_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9165_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8767_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9205_xauusd_15m_gp_ema20_min2_ema20_volr_6_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8886_nasdaq_30m_gp_ema20_min2_mul_ret_32_wi_0_35_so_eod20`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8843_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9304_nasdaq_15m_asia_range_breakout_0_7_20_0_0_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9318_nasdaq_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9067_ethusdt_30m_hurst_variance_regime_8_96_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8949_nasdaq_1h_gp_ema20_min2_ema20_vsurge_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9314_nasdaq_30m_gp_ema20_ret_4_0_45_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9188_xauusd_5m_session_gated_reversal_7_13_10_25_0_75_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9040_ethusdt_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8965_nasdaq_15m_liquidity_sweep_reversal_60_0_28_10_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9196_xauusd_5m_comp_kalman_eff_intraday_s_filter_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8878_ethusdt_15m_liquidity_sweep_reversal_60_0_28_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9062_ethusdt_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9093_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9331_nasdaq_15m_kalman_efficiency_trend_28_8_0_4_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9258_ethusdt_5m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9097_nasdaq_15m_kalman_efficiency_trend_28_5_0_25_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8871_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9297_nasdaq_15m_liquidity_sweep_reversal_60_0_38_16_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8963_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8789_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9301_nasdaq_15m_kalman_efficiency_trend_28_8_0_25_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9088_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9334_nasdaq_15m_asia_range_breakout_0_7_20_0_8_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9358_nasdaq_5m_asia_range_breakout_0_7_20_1_8_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9299_nasdaq_1h_hurst_variance_regime_6_72_0_12_1_6_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9216_xauusd_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9059_ethusdt_5m_kalman_efficiency_trend_18_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9104_nasdaq_30m_gp_ema20_min2_sub_ret_16_vo_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9279_ethusdt_5m_kalman_efficiency_trend_18_8_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8920_nasdaq_15m_comp_kalman_eff_liquidity_dip_in_ls_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9228_xauusd_15m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9077_ethusdt_15m_vwap_volume_dislocation_20_2_0_1_45_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9306_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8992_xauusd_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8958_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9166_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9079_ethusdt_5m_kalman_efficiency_trend_18_5_0_55_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9132_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8994_xauusd_15m_gp_ema20_min2_mul_ret_16_re_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8960_nasdaq_15m_gp_ema20_min2_max2_ret_32_w_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9257_ethusdt_15m_liquidity_sweep_reversal_60_0_38_16_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9030_ethusdt_5m_asia_range_breakout_0_7_20_0_8_so_eod20`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8922_nasdaq_30m_gp_ema20_min2_max2_wick_1_w_0_45_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9023_ethusdt_15m_vwap_volume_dislocation_32_1_6_1_25_thrus`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8982_xauusd_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9162_nasdaq_5m_asia_range_breakout_0_7_20_0_8_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8842_ethusdt_5m_kalman_efficiency_trend_18_3_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9206_xauusd_30m_gp_ema20_min2_ret_8_zs24_ef_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8929_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8856_ethusdt_15m_liquidity_sweep_reversal_60_0_28_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8815_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9271_ethusdt_5m_asymmetric_semivariance_36_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8986_xauusd_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8916_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9284_ethusdt_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8899_nasdaq_15m_liquidity_sweep_reversal_40_0_38_16_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8906_nasdaq_5m_asia_range_breakout_0_7_20_0_8_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8988_xauusd_5m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8966_xauusd_15m_comp_kalman_eff_intraday_s_filter_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9329_nasdaq_30m_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9110_nasdaq_5m_asia_range_breakout_0_7_20_1_2_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9061_ethusdt_15m_liquidity_sweep_reversal_60_0_38_10_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8974_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8865_ethusdt_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9256_ethusdt_30m_gp_min2_ema20_wick_12_min2_0_35_so_eod20`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9356_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9311_nasdaq_15m_asymmetric_semivariance_60_0_42_contrarian`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9335_nasdaq_1h_hurst_variance_regime_6_72_0_16_1_8_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9083_ethusdt_5m_asymmetric_semivariance_24_0_42_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8896_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_f`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9025_ethusdt_5m_kalman_efficiency_trend_18_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9169_nasdaq_15m_liquidity_sweep_reversal_60_0_38_10_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9076_ethusdt_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8948_nasdaq_15m_gp_ema20_min2_gt05_wick_4_v_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9192_xauusd_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8933_nasdaq_15m_liquidity_sweep_reversal_60_0_28_6_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9128_nasdaq_15m_comp_kalman_eff_intraday_s_filter_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9149_nasdaq_15m_asymmetric_semivariance_60_0_32_contrarian`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9347_nasdaq_15m_asymmetric_semivariance_24_0_22_contrarian`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9249_ethusdt_5m_kalman_efficiency_trend_18_8_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9189_xauusd_15m_comp_kalman_eff_vwap_volum_filter_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9283_ethusdt_5m_liquidity_sweep_reversal_40_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9320_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9098_nasdaq_15m_comp_daily_anch_prev_day_h_agree_ls_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8913_nasdaq_15m_asymmetric_semivariance_36_0_32_contrarian`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8943_nasdaq_15m_asymmetric_semivariance_36_0_42_contrarian`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9029_ethusdt_5m_liquidity_sweep_reversal_40_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9339_nasdaq_15m_gp_ema20_min2_ret_32_sub_vo_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8891_nasdaq_30m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9342_nasdaq_15m_gp_ema20_min2_gt05_wick_4_r_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9136_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9115_nasdaq_15m_asymmetric_semivariance_60_0_22_contrarian`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9090_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9350_nasdaq_30m_gp_sub_ret_8_mul_tanh_wick_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9245_ethusdt_5m_liquidity_sweep_reversal_40_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8801_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9326_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `TRADES_LT_30, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9026_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8895_nasdaq_1h_hurst_variance_regime_6_36_0_16_1_8_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8950_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_fa`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8918_nasdaq_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24_f`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9338_nasdaq_30m_gp_add_min2_neg_fundz_21_vo_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8781_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9039_ethusdt_15m_liquidity_sweep_reversal_60_0_38_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9140_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9190_xauusd_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8931_nasdaq_1h_hurst_variance_regime_6_36_0_2_2_0_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9185_xauusd_5m_gp_ema20_min2_ltm05_volr_12_0_5_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9135_nasdaq_1h_hurst_variance_regime_6_48_0_2_2_0_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9294_nasdaq_15m_prev_day_hl_intraday_13_21_sweep_fade_10_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8888_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_10_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8959_nasdaq_1h_hurst_variance_regime_6_48_0_12_1_6_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8791_xauusd_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8854_ethusdt_30m_hurst_variance_regime_4_36_0_2_2_0_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9096_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_s`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8890_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8924_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9036_ethusdt_5m_comp_kalman_eff_intraday_s_filter_lo_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8846_ethusdt_5m_liquidity_sweep_reversal_40_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9239_ethusdt_5m_asymmetric_semivariance_24_0_42_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9307_nasdaq_30m_hurst_variance_regime_8_48_0_2_2_0_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8809_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9111_nasdaq_30m_hurst_variance_regime_8_48_0_12_1_6_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8912_nasdaq_5m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9139_nasdaq_15m_liquidity_sweep_reversal_60_0_38_6_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9242_ethusdt_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9099_nasdaq_1h_hurst_variance_regime_6_48_0_16_1_8_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8928_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9152_nasdaq_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9154_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8763_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8765_xauusd_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9150_nasdaq_15m_comp_kalman_eff_intraday_s_filter_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9161_nasdaq_30m_hurst_variance_regime_8_48_0_16_1_8_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9343_nasdaq_30m_hurst_variance_regime_8_72_0_12_1_6_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9020_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8942_nasdaq_15m_prev_day_hl_intraday_7_21_sweep_fade_16_2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9310_nasdaq_15m_comp_intraday_c_prev_day_h_agree_ls_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9122_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_10_1_s`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9118_nasdaq_15m_gp_ema20_min2_ret_16_sub_vo_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9037_ethusdt_30m_hurst_variance_regime_4_48_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9164_nasdaq_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9286_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9109_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9019_ethusdt_5m_asymmetric_semivariance_24_0_32_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8836_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_s`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8777_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8909_nasdaq_30m_hurst_variance_regime_8_36_0_16_1_8_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9151_nasdaq_5m_kalman_efficiency_trend_28_5_0_55_3_30_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8904_nasdaq_15m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9117_nasdaq_5m_kalman_efficiency_trend_28_5_0_4_3_30_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9224_xauusd_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9367_nasdaq_30m_hurst_variance_regime_8_72_0_16_1_8_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9328_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_24_2_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8945_nasdaq_30m_hurst_variance_regime_8_36_0_2_2_0_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9043_ethusdt_15m_hurst_variance_regime_3_96_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9362_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9160_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8953_nasdaq_15m_vwap_volume_dislocation_20_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9317_nasdaq_5m_kalman_efficiency_trend_28_8_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8964_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9220_xauusd_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9265_ethusdt_5m_vwap_volume_dislocation_20_2_0_1_45_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9182_xauusd_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9051_ethusdt_5m_asymmetric_semivariance_24_0_32_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9134_nasdaq_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9346_nasdaq_5m_intraday_squeeze_breakout_6_21_20_2_0_1_5_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9290_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8951_nasdaq_5m_kalman_efficiency_trend_28_5_0_25_3_30_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9082_ethusdt_5m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8881_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8860_ethusdt_15m_hurst_variance_regime_3_96_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9069_ethusdt_5m_liquidity_sweep_reversal_40_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9129_nasdaq_5m_comp_heiken_ma_vwap_volum_dip_in_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9100_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8845_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9064_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9238_ethusdt_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8962_nasdaq_5m_prev_day_hl_intraday_7_21_sweep_fade_16_2_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9124_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9340_nasdaq_5m_daily_anchored_vwap_0_0_21_2_3_0_3_6_0_mean`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8907_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8831_ethusdt_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_me`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8936_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8868_ethusdt_5m_asymmetric_semivariance_24_0_22_momentum_l`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9344_nasdaq_5m_session_gated_reversal_7_13_10_25_0_75_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9308_nasdaq_5m_session_gated_reversal_7_13_10_25_0_75_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9102_nasdaq_15m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8898_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8996_xauusd_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9174_xauusd_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9116_nasdaq_5m_comp_kalman_eff_intraday_s_filter_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9145_nasdaq_30m_hurst_variance_regime_4_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9263_ethusdt_15m_hurst_variance_regime_3_48_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8927_nasdaq_5m_comp_hurst_vari_vwap_volum_dip_in_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9319_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9359_nasdaq_15m_vwap_volume_dislocation_32_2_0_1_45_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8799_xauusd_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8892_nasdaq_15m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9316_nasdaq_15m_intraday_cvd_imbalance_0_13_21_12_1_4_10_t`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9050_ethusdt_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9045_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8884_ethusdt_5m_vwap_volume_dislocation_20_1_6_1_25_absorp`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9094_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9292_nasdaq_5m_gp_ema20_min2_mul_ret_32_vs_0_35_so_eod20`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9313_nasdaq_5m_liquidity_sweep_reversal_24_0_38_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8859_ethusdt_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8934_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8926_nasdaq_15m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tr`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9337_nasdaq_5m_liquidity_sweep_reversal_16_0_28_16_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9107_nasdaq_5m_comp_hurst_vari_liquidity_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8823_xauusd_15m_gp_zs24_min2_ema20_ret_32_s_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9357_nasdaq_5m_comp_heiken_ma_liquidity_dip_in_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9254_ethusdt_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9144_nasdaq_5m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9106_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9333_nasdaq_5m_asymmetric_semivariance_24_0_42_momentum_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9155_nasdaq_15m_vwap_volume_dislocation_32_1_6_1_25_thrust`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9300_nasdaq_5m_comp_kalman_eff_intraday_s_filter_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9345_nasdaq_5m_kalman_efficiency_trend_18_5_0_4_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8947_nasdaq_5m_liquidity_sweep_reversal_24_0_28_16_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8894_nasdaq_5m_daily_anchored_vwap_0_0_21_2_0_0_1_6_18_mea`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8905_nasdaq_5m_comp_heiken_ma_donchian_b_filter_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8957_nasdaq_5m_comp_heiken_ma_donchian_b_filter_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9295_nasdaq_5m_asymmetric_semivariance_24_0_32_momentum_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8919_nasdaq_5m_kalman_efficiency_trend_18_5_0_25_3_30_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9364_nasdaq_5m_comp_kalman_eff_intraday_s_filter_ls_eod21`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8935_nasdaq_5m_asymmetric_semivariance_24_0_22_momentum_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9147_nasdaq_5m_liquidity_sweep_reversal_24_0_38_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9360_nasdaq_30m_gp_min2_ret_16_vsurge_20_0_3_ls_eod22`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9330_nasdaq_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8946_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9323_nasdaq_15m_hurst_variance_regime_3_48_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9305_nasdaq_5m_comp_hurst_vari_liquidity_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8911_nasdaq_5m_liquidity_sweep_reversal_24_0_28_10_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9146_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9137_nasdaq_5m_asymmetric_semivariance_24_0_42_momentum_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8902_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_1`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9296_nasdaq_5m_daily_anchored_vwap_0_0_21_1_6_0_2_6_12_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9125_nasdaq_15m_hurst_variance_regime_3_96_0_16_1_8_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9113_nasdaq_5m_liquidity_sweep_reversal_24_0_38_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9312_nasdaq_5m_intraday_squeeze_breakout_6_21_16_1_8_1_5_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9363_nasdaq_5m_liquidity_sweep_reversal_40_0_28_6_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8954_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9073_ethusdt_5m_hurst_variance_regime_3_36_0_16_1_8_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9101_nasdaq_5m_asymmetric_semivariance_24_0_32_momentum_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9354_nasdaq_5m_intraday_cvd_imbalance_0_7_21_24_1_8_18_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9156_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8897_nasdaq_5m_asymmetric_semivariance_24_0_22_momentum_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8923_nasdaq_15m_hurst_variance_regime_3_96_0_12_1_6_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9349_nasdaq_5m_vwap_volume_dislocation_20_1_6_1_25_absorpt`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8876_ethusdt_5m_hurst_variance_regime_3_36_0_12_1_6_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9130_nasdaq_5m_intraday_cvd_imbalance_0_7_21_16_1_6_14_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_8914_nasdaq_5m_intraday_cvd_imbalance_0_7_21_12_1_4_10_tre`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9353_nasdaq_5m_hurst_variance_regime_3_36_0_2_2_0_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9159_nasdaq_5m_comp_hurst_vari_ibs_revers_dip_in_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9327_nasdaq_5m_comp_hurst_vari_ibs_revers_dip_in_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`

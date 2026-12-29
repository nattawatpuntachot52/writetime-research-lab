# Alpha_mining — Alpha Mining Daily Summary (2026-12-29)

- **Generated (UTC):** `2026-12-29T18:48:50Z`
- **Models Tested Today:** `125` (`ETHUSDT`: 36, `GSR`: 30, `NASDAQ`: 10, `XAUUSD`: 49) | **Rounds:** `[1, 2, 3, 4, 5]` | **Cumulative Trials (`N_trials`):** `13091`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=13091` trials = `0.230745`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-29 — 125 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_11523_xauusd_30m_gp_ema20_min2_sub_ret_32_vo_0_5_lo_eod0` | XAUUSD | 30m | long_only | +6.8% | $+684 | +2.2% | 7.2% | 0.42 | 0.71 | 110 | 45.5% | 1.25 | +77.5% |
| `alpha_11524_xauusd_4h_kalman_efficiency_trend_28_3_0_55_3_30_lo` | XAUUSD | 4h | long_only | +28.7% | $+2,872 | +5.2% | 13.4% | 0.53 | 0.81 | 53 | 41.5% | 1.85 | +99.0% |
| `alpha_11527_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 5m | long_only | +1.1% | $+113 | +0.8% | 2.5% | 0.27 | 0.39 | 77 | 53.2% | 1.11 | +8.0% |
| `alpha_11528_xauusd_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | XAUUSD | 4h | long_only | +11.7% | $+1,167 | +2.2% | 20.4% | 0.29 | 0.40 | 593 | 60.5% | 1.09 | +99.0% |
| `alpha_11530_xauusd_1h_kalman_efficiency_trend_18_3_0_55_3_30_lo` | XAUUSD | 1h | long_only | +12.1% | $+1,209 | +2.9% | 22.4% | 0.30 | 0.39 | 164 | 43.9% | 1.18 | +98.6% |
| `alpha_11539_xauusd_15m_asia_range_breakout_0_6_18_1_2_ls_eod18` | XAUUSD | 15m | long_short | +7.3% | $+731 | +2.9% | 21.3% | 0.33 | 0.50 | 654 | 44.0% | 1.06 | +50.5% |
| `alpha_11548_xauusd_30m_gp_ema20_min2_max2_ret_32_w_0_3_ls` | XAUUSD | 30m | long_short | +3.0% | $+298 | +1.0% | 11.1% | 0.29 | 0.42 | 55 | 49.1% | 1.22 | +77.5% |
| `alpha_11555_xauusd_5m_asia_range_breakout_0_6_18_0_8_lo_eod18` | XAUUSD | 5m | long_only | +4.4% | $+436 | +2.9% | 7.4% | 0.48 | 0.69 | 165 | 46.7% | 1.16 | +8.0% |
| `alpha_11561_xauusd_30m_comp_daily_anch_liquidity_dip_in_lo_eod21` | XAUUSD | 30m | long_only | +4.0% | $+400 | +1.3% | 7.0% | 0.38 | 0.74 | 210 | 42.4% | 1.17 | +77.5% |
| `alpha_11562_xauusd_1h_kalman_efficiency_trend_18_5_0_25_3_30_lo` | XAUUSD | 1h | long_only | +10.3% | $+1,027 | +2.5% | 22.3% | 0.24 | 0.34 | 286 | 36.4% | 1.10 | +98.6% |
| `alpha_11563_ethusdt_30m_gp_ema20_min2_add_ret_32_wi_0_35_so_eod2` | ETHUSDT | 30m | short_only | +5.8% | $+578 | +1.9% | 35.0% | 0.20 | 0.33 | 282 | 40.4% | 1.06 | -30.3% |
| `alpha_11579_ethusdt_15m_asia_range_breakout_0_6_18_1_8_so_eod18` | ETHUSDT | 15m | short_only | +9.9% | $+994 | +3.9% | 19.3% | 0.29 | 0.46 | 227 | 41.9% | 1.10 | -49.1% |
| `alpha_11582_ethusdt_1h_gp_ema20_add_gt05_volr_6_24_0_3_ls` | ETHUSDT | 1h | long_short | +122.7% | $+12,272 | +22.2% | 27.3% | 0.86 | 1.44 | 173 | 40.5% | 1.47 | +31.5% |
| `alpha_11585_ethusdt_15m_session_gated_reversal_7_13_14_28_0_72_0` | ETHUSDT | 15m | long_only | +8.1% | $+808 | +3.2% | 15.7% | 0.38 | 0.52 | 153 | 56.9% | 1.15 | -49.1% |
| `alpha_11597_ethusdt_5m_prev_day_hl_intraday_13_21_sweep_fade_24` | ETHUSDT | 5m | short_only | +0.6% | $+59 | +0.4% | 14.3% | 0.09 | 0.13 | 199 | 49.8% | 1.02 | -38.6% |
| `alpha_11605_ethusdt_5m_asia_range_breakout_0_7_17_0_0_ls_eod17` | ETHUSDT | 5m | long_short | +55.0% | $+5,504 | +34.6% | 28.3% | 0.99 | 1.66 | 492 | 44.1% | 1.17 | -38.6% |
| `alpha_11611_ethusdt_15m_gp_ema20_sub_ret_32_sub_ret_0_45_so_eod2` | ETHUSDT | 15m | short_only | +1.3% | $+134 | +0.5% | 21.0% | 0.12 | 0.24 | 214 | 38.3% | 1.04 | -49.1% |
| `alpha_11627_ethusdt_15m_asia_range_breakout_0_7_17_0_0_so_eod17` | ETHUSDT | 15m | short_only | +26.2% | $+2,616 | +9.9% | 28.8% | 0.51 | 0.76 | 430 | 44.9% | 1.12 | -49.1% |
| `alpha_11685_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_so_eod21` | NASDAQ | 30m | short_only | +4.3% | $+435 | +6.0% | 4.8% | 0.91 | 1.80 | 64 | 42.2% | 1.34 | +15.1% |
| `alpha_11697_nasdaq_15m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 15m | long_short | +7.1% | $+709 | +9.9% | 8.6% | 0.63 | 0.99 | 178 | 43.3% | 1.13 | +15.3% |
| `alpha_11730_gsr_1h_gsr_nuclear_decay_cascade_ols_cvd_pyr3_240_48` | GSR | 1h | short_only | +4.0% | $+316 | +1.0% | 1.8% | 0.79 | 1.84 | 154 | 46.1% | 2.05 | +14.3% |
| `alpha_11742_gsr_1h_gsr_ou_halflife_vp_vt_pyr3_240_1_7_0_15_6_0_1` | GSR | 1h | short_only | +2.5% | $+198 | +0.6% | 2.4% | 0.44 | 0.77 | 171 | 42.1% | 1.36 | +14.3% |
| `alpha_11750_gsr_4h_gsr_quantum_potential_well_mv_cvd_80_1_7_0_2` | GSR | 4h | long_only | +5.4% | $+434 | +1.3% | 9.3% | 0.48 | 0.70 | 42 | 66.7% | 1.54 | +15.1% |
| `alpha_11754_gsr_4h_gsr_modern_math_manifold_atr_cvd_20_96_1_4_0` | GSR | 4h | long_short | +0.7% | $+53 | +0.2% | 13.4% | 0.06 | 0.09 | 59 | 67.8% | 1.04 | +15.1% |
| `alpha_11776_gsr_4h_gsr_squeeze_breakout_mv_cvd_20_2_0_1_5_4_12_2` | GSR | 4h | long_only | +2.9% | $+235 | +0.7% | 2.1% | 0.54 | 0.79 | 41 | 48.8% | 1.74 | +15.1% |
| `alpha_11784_gsr_1h_gsr_nuclear_decay_cascade_ols_vt_pyr3_240_48` | GSR | 1h | short_only | +5.4% | $+436 | +1.3% | 1.8% | 0.93 | 2.19 | 154 | 46.1% | 2.25 | +14.3% |
| `alpha_11795_xauusd_4h_kalman_efficiency_trend_28_5_0_25_3_30_lo` | XAUUSD | 4h | long_only | +55.8% | $+5,582 | +9.3% | 16.3% | 0.74 | 1.06 | 80 | 46.2% | 1.93 | +98.2% |
| `alpha_11801_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_thrust` | XAUUSD | 4h | short_only | +6.1% | $+614 | +1.2% | 6.3% | 0.43 | 0.84 | 39 | 53.9% | 1.57 | +98.2% |
| `alpha_11804_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | XAUUSD | 5m | long_short | +5.4% | $+545 | +3.7% | 11.8% | 0.33 | 0.65 | 508 | 34.8% | 1.05 | +7.5% |
| `alpha_11810_xauusd_15m_asia_range_breakout_0_6_18_1_8_ls_eod18` | XAUUSD | 15m | long_short | +27.9% | $+2,786 | +10.5% | 13.3% | 0.90 | 1.46 | 749 | 45.7% | 1.17 | +49.9% |
| `alpha_11832_xauusd_5m_asia_range_breakout_0_6_18_1_2_lo_eod18` | XAUUSD | 5m | long_only | +1.0% | $+100 | +0.7% | 8.9% | 0.12 | 0.17 | 239 | 47.7% | 1.03 | +7.5% |
| `alpha_11835_xauusd_1h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | XAUUSD | 1h | long_only | +4.6% | $+459 | +1.1% | 26.9% | 0.15 | 0.20 | 203 | 40.9% | 1.07 | +97.8% |
| `alpha_11845_xauusd_4h_kalman_efficiency_trend_28_5_0_4_3_30_lo` | XAUUSD | 4h | long_only | +54.6% | $+5,461 | +9.1% | 19.3% | 0.75 | 1.08 | 70 | 45.7% | 2.13 | +98.2% |
| `alpha_11848_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 5m | long_short | +1.1% | $+111 | +0.7% | 5.7% | 0.17 | 0.25 | 135 | 51.1% | 1.06 | +7.5% |
| `alpha_11853_xauusd_5m_gp_ema20_min2_max2_ret_16_v_0_5_lo` | XAUUSD | 5m | long_only | +0.8% | $+85 | +0.6% | 12.8% | 0.12 | 0.18 | 186 | 46.8% | 1.04 | +7.5% |
| `alpha_11865_xauusd_15m_gp_ema20_sub_ret_32_volr_6_0_3_ls` | XAUUSD | 15m | long_short | +0.8% | $+79 | +0.3% | 18.6% | 0.09 | 0.15 | 906 | 35.8% | 1.02 | +49.9% |
| `alpha_11882_ethusdt_15m_session_gated_reversal_7_13_14_28_0_72_0` | ETHUSDT | 15m | short_only | +8.5% | $+848 | +3.4% | 11.9% | 0.50 | 0.69 | 165 | 52.1% | 1.17 | -49.1% |
| `alpha_11886_ethusdt_30m_comp_kalman_eff_intraday_s_filter_so_eod` | ETHUSDT | 30m | short_only | +1.9% | $+194 | +0.6% | 22.7% | 0.14 | 0.25 | 514 | 37.5% | 1.03 | -30.3% |
| `alpha_11902_ethusdt_15m_asia_range_breakout_0_7_17_0_0_ls_eod17` | ETHUSDT | 15m | long_short | +47.2% | $+4,718 | +17.0% | 32.2% | 0.62 | 1.00 | 787 | 44.4% | 1.10 | -49.1% |
| `alpha_11905_ethusdt_1d_gp_ema20_min2_ret_32_sub_re_0_3_ls` | ETHUSDT | 1d | long_short | +181.6% | $+18,155 | +18.9% | 49.8% | 0.60 | 0.88 | 30 | 63.3% | 2.60 | +109.5% |
| `alpha_11924_ethusdt_15m_overnight_gap_intraday_20_13_21_0_3_4_5` | ETHUSDT | 15m | short_only | +42.8% | $+4,283 | +15.6% | 33.5% | 0.62 | 0.91 | 389 | 47.8% | 1.16 | -49.1% |
| `alpha_12016_nasdaq_5m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 5m | long_short | +3.8% | $+385 | +5.3% | 12.0% | 0.38 | 0.59 | 197 | 44.2% | 1.07 | +15.2% |
| `alpha_12023_nasdaq_30m_gp_ema20_min2_sub_ret_32_vo_0_5_lo` | NASDAQ | 30m | long_only | +3.5% | $+348 | +4.8% | 5.3% | 0.89 | 1.58 | 30 | 40.0% | 1.48 | +15.1% |
| `alpha_12041_gsr_1h_gsr_nuclear_decay_cascade_atr_cvd_pyr3_240_48` | GSR | 1h | long_only | +0.5% | $+37 | +0.1% | 3.4% | 0.11 | 0.16 | 200 | 34.0% | 1.08 | +14.3% |
| `alpha_12045_gsr_1h_gsr_ou_halflife_ols_vt_pyr3_240_1_7_0_15_6_0` | GSR | 1h | short_only | +4.4% | $+353 | +1.1% | 1.8% | 0.75 | 1.65 | 171 | 42.7% | 1.83 | +14.3% |
| `alpha_12055_gsr_4h_gsr_quantum_potential_well_tls_cvd_80_1_7_0_2` | GSR | 4h | long_short | +9.1% | $+730 | +2.2% | 7.9% | 0.64 | 0.99 | 83 | 57.8% | 1.49 | +15.1% |
| `alpha_12071_gsr_4h_gsr_ou_halflife_kf_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +6.4% | $+509 | +1.6% | 6.0% | 0.54 | 0.86 | 71 | 53.5% | 1.43 | +15.1% |
| `alpha_12077_gsr_1h_gsr_nuclear_decay_cascade_ols_vt_pyr3_240_48` | GSR | 1h | long_only | +1.2% | $+98 | +0.3% | 3.3% | 0.27 | 0.43 | 200 | 37.0% | 1.21 | +14.3% |
| `alpha_12089_gsr_4h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | long_only | +6.8% | $+545 | +1.7% | 6.9% | 0.47 | 0.69 | 72 | 66.7% | 1.44 | +15.1% |
| `alpha_12100_xauusd_4h_kalman_efficiency_trend_28_5_0_55_3_30_lo` | XAUUSD | 4h | long_only | +43.4% | $+4,336 | +7.5% | 19.2% | 0.66 | 0.94 | 60 | 43.3% | 2.07 | +98.2% |
| `alpha_12104_xauusd_1h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | XAUUSD | 1h | long_only | +22.0% | $+2,200 | +5.1% | 24.1% | 0.41 | 0.57 | 285 | 37.2% | 1.18 | +97.8% |
| `alpha_12113_xauusd_5m_asia_range_breakout_0_6_18_0_8_so_eod18` | XAUUSD | 5m | short_only | +4.4% | $+437 | +2.9% | 14.1% | 0.44 | 0.79 | 158 | 42.4% | 1.15 | +7.5% |
| `alpha_12116_xauusd_5m_gp_ema20_min2_add_volr_12_4_0_5_lo` | XAUUSD | 5m | long_only | +4.3% | $+432 | +2.9% | 2.1% | 1.08 | 2.72 | 45 | 46.7% | 1.89 | +7.5% |
| `alpha_12122_xauusd_30m_kalman_efficiency_trend_12_8_0_25_3_30_lo` | XAUUSD | 30m | long_only | +7.2% | $+725 | +2.3% | 29.0% | 0.23 | 0.39 | 603 | 32.3% | 1.05 | +76.8% |
| `alpha_12127_xauusd_15m_asia_range_breakout_0_7_17_0_0_ls_eod17` | XAUUSD | 15m | long_short | +2.5% | $+251 | +1.0% | 15.4% | 0.14 | 0.21 | 735 | 46.5% | 1.03 | +49.9% |
| `alpha_12139_xauusd_15m_comp_daily_anch_liquidity_dip_in_so_eod21` | XAUUSD | 15m | short_only | +0.1% | $+13 | +0.1% | 6.0% | 0.03 | 0.05 | 307 | 42.4% | 1.01 | +49.9% |
| `alpha_12140_xauusd_1h_kalman_efficiency_trend_18_8_0_4_3_30_lo` | XAUUSD | 1h | long_only | +15.5% | $+1,550 | +3.7% | 21.2% | 0.33 | 0.45 | 255 | 37.2% | 1.15 | +97.8% |
| `alpha_12151_xauusd_15m_session_gated_reversal_7_13_10_25_0_75_0` | XAUUSD | 15m | long_only | +1.8% | $+178 | +0.7% | 6.0% | 0.21 | 0.30 | 156 | 55.1% | 1.09 | +49.9% |
| `alpha_12154_xauusd_4h_kalman_efficiency_trend_28_8_0_25_3_30_lo` | XAUUSD | 4h | long_only | +70.3% | $+7,030 | +11.2% | 18.4% | 0.84 | 1.20 | 80 | 45.0% | 2.01 | +98.2% |
| `alpha_12163_ethusdt_30m_comp_intraday_c_prev_day_h_agree_so_eod2` | ETHUSDT | 30m | short_only | +12.5% | $+1,249 | +4.0% | 9.9% | 0.48 | 0.84 | 203 | 43.8% | 1.17 | -30.3% |
| `alpha_12169_ethusdt_5m_intraday_orb_13_30_30_21_0_0_0_0_breakout` | ETHUSDT | 5m | long_only | +21.6% | $+2,159 | +14.2% | 24.1% | 0.62 | 1.21 | 364 | 41.2% | 1.13 | -38.6% |
| `alpha_12172_ethusdt_1h_gp_ema20_min2_gt05_eff_16_s_0_35_so` | ETHUSDT | 1h | short_only | +27.8% | $+2,778 | +6.3% | 31.2% | 0.36 | 0.55 | 119 | 39.5% | 1.21 | +31.5% |
| `alpha_12173_ethusdt_5m_asia_range_breakout_0_7_17_1_2_ls_eod17` | ETHUSDT | 5m | long_short | +6.2% | $+615 | +4.1% | 12.6% | 0.37 | 0.69 | 108 | 40.7% | 1.16 | -38.6% |
| `alpha_12177_ethusdt_30m_gp_ema20_min2_add_wick_1_wi_0_45_so_eod2` | ETHUSDT | 30m | short_only | +19.0% | $+1,897 | +5.9% | 36.0% | 0.42 | 0.70 | 193 | 43.0% | 1.16 | -30.3% |
| `alpha_12185_ethusdt_5m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | ETHUSDT | 5m | long_short | +44.6% | $+4,456 | +28.4% | 47.1% | 0.78 | 1.22 | 490 | 47.5% | 1.14 | -38.6% |
| `alpha_12193_ethusdt_30m_gp_ema20_min2_sub_ret_8_vol_0_35_so_eod2` | ETHUSDT | 30m | short_only | +3.3% | $+327 | +1.1% | 36.1% | 0.17 | 0.28 | 425 | 40.5% | 1.04 | -30.3% |
| `alpha_12247_nasdaq_15m_overnight_gap_intraday_20_13_21_0_8_4_5_2` | NASDAQ | 15m | short_only | +4.0% | $+398 | +5.5% | 6.4% | 0.62 | 1.14 | 44 | 45.5% | 1.25 | +15.3% |
| `alpha_12272_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_absor` | NASDAQ | 30m | short_only | +2.5% | $+254 | +3.5% | 2.3% | 0.96 | 1.30 | 54 | 57.4% | 1.37 | +15.1% |
| `alpha_12283_nasdaq_15m_overnight_gap_intraday_20_13_21_0_8_4_5_2` | NASDAQ | 15m | long_short | +8.8% | $+883 | +12.3% | 6.6% | 0.97 | 1.53 | 89 | 50.6% | 1.28 | +15.3% |
| `alpha_12326_gsr_4h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | long_short | +3.5% | $+283 | +0.9% | 7.6% | 0.19 | 0.27 | 140 | 55.0% | 1.11 | +15.1% |
| `alpha_12338_gsr_1h_gsr_ou_halflife_ols_vt_pyr3_240_1_9_0_2_6_0_1` | GSR | 1h | long_short | +6.2% | $+494 | +1.5% | 2.1% | 0.90 | 1.61 | 284 | 38.4% | 1.73 | +14.3% |
| `alpha_12344_gsr_4h_gsr_quantum_potential_well_mv_cvd_80_1_7_0_2` | GSR | 4h | long_short | +7.6% | $+609 | +1.9% | 9.3% | 0.52 | 0.78 | 83 | 61.5% | 1.38 | +15.1% |
| `alpha_12360_gsr_4h_gsr_ou_halflife_kf_48_1_9_0_2_2_0_45_0_hw48_l` | GSR | 4h | long_only | +2.1% | $+168 | +0.5% | 5.7% | 0.21 | 0.32 | 60 | 50.0% | 1.18 | +15.1% |
| `alpha_12376_gsr_1h_gsr_nuclear_decay_cascade_vp_vt_pyr3_240_48_1` | GSR | 1h | short_only | +3.8% | $+304 | +0.9% | 2.4% | 0.69 | 1.31 | 154 | 45.5% | 1.69 | +14.3% |
| `alpha_12388_gsr_4h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 4h | short_only | +0.4% | $+28 | +0.1% | 5.8% | 0.04 | 0.06 | 118 | 53.4% | 1.02 | +15.1% |
| `alpha_12393_xauusd_4h_kalman_efficiency_trend_28_8_0_4_3_30_lo` | XAUUSD | 4h | long_only | +69.6% | $+6,957 | +11.1% | 19.0% | 0.86 | 1.24 | 71 | 46.5% | 2.29 | +98.2% |
| `alpha_12397_xauusd_1h_kalman_efficiency_trend_18_8_0_55_3_30_lo` | XAUUSD | 1h | long_only | +11.2% | $+1,121 | +2.7% | 22.5% | 0.26 | 0.35 | 227 | 37.9% | 1.13 | +97.8% |
| `alpha_12430_xauusd_5m_asia_range_breakout_0_6_18_1_8_lo_eod18` | XAUUSD | 5m | long_only | +1.9% | $+192 | +1.3% | 12.6% | 0.18 | 0.25 | 282 | 48.6% | 1.04 | +7.5% |
| `alpha_12431_xauusd_1h_kalman_efficiency_trend_28_3_0_25_3_30_lo` | XAUUSD | 1h | long_only | +6.3% | $+630 | +1.5% | 25.3% | 0.18 | 0.25 | 195 | 40.5% | 1.09 | +97.8% |
| `alpha_12437_xauusd_1h_gp_ema20_max2_add_ret_8_wic_0_5_lo` | XAUUSD | 1h | long_only | +11.2% | $+1,125 | +2.7% | 7.8% | 0.62 | 0.94 | 38 | 63.2% | 1.93 | +97.8% |
| `alpha_12442_xauusd_15m_prev_day_hl_intraday_7_21_breakout_24_2_l` | XAUUSD | 15m | long_only | +2.4% | $+243 | +1.0% | 12.9% | 0.16 | 0.25 | 369 | 42.3% | 1.04 | +49.9% |
| `alpha_12447_xauusd_4h_kalman_efficiency_trend_28_8_0_55_3_30_lo` | XAUUSD | 4h | long_only | +64.1% | $+6,412 | +10.4% | 19.1% | 0.82 | 1.18 | 64 | 45.3% | 2.29 | +98.2% |
| `alpha_12448_xauusd_30m_gp_ema20_min2_ret_32_zs24_v_0_5_lo_eod0` | XAUUSD | 30m | long_only | +1.5% | $+148 | +0.5% | 4.5% | 0.21 | 0.34 | 56 | 51.8% | 1.15 | +76.8% |
| `alpha_12461_xauusd_30m_kalman_efficiency_trend_12_8_0_55_3_30_lo` | XAUUSD | 30m | long_only | +0.3% | $+27 | +0.1% | 26.6% | 0.09 | 0.12 | 460 | 34.1% | 1.03 | +76.8% |
| `alpha_12472_ethusdt_30m_gp_ema20_min2_max2_eff_16_v_0_45_so_eod2` | ETHUSDT | 30m | short_only | +6.9% | $+691 | +2.2% | 42.2% | 0.23 | 0.36 | 555 | 43.2% | 1.05 | -30.5% |
| `alpha_12480_ethusdt_30m_comp_intraday_c_liquidity_dip_in_so_eod2` | ETHUSDT | 30m | short_only | +3.2% | $+319 | +1.0% | 22.3% | 0.14 | 0.23 | 316 | 52.5% | 1.05 | -30.5% |
| `alpha_12484_ethusdt_15m_intraday_orb_7_0_60_20_0_15_1_5_breakout` | ETHUSDT | 15m | long_short | +1.4% | $+140 | +0.6% | 41.8% | 0.19 | 0.35 | 821 | 38.2% | 1.03 | -49.3% |
| `alpha_12488_ethusdt_15m_asia_range_breakout_0_7_17_0_8_lo_eod17` | ETHUSDT | 15m | long_only | +7.3% | $+733 | +2.9% | 6.0% | 0.49 | 1.67 | 48 | 43.8% | 1.65 | -49.3% |
| `alpha_12510_ethusdt_5m_asia_range_breakout_0_6_18_0_8_lo_eod18` | ETHUSDT | 5m | long_only | +7.4% | $+739 | +4.9% | 4.5% | 0.64 | 2.22 | 48 | 33.3% | 1.65 | -38.8% |
| `alpha_12530_ethusdt_15m_overnight_gap_intraday_20_13_21_0_5_4_5` | ETHUSDT | 15m | short_only | +19.5% | $+1,947 | +7.5% | 30.9% | 0.42 | 0.59 | 356 | 49.2% | 1.11 | -49.3% |
| `alpha_12534_ethusdt_5m_intraday_orb_13_30_30_21_0_15_1_5_breakou` | ETHUSDT | 5m | long_only | +5.5% | $+552 | +3.7% | 18.3% | 0.27 | 0.55 | 294 | 39.1% | 1.06 | -38.8% |
| `alpha_12538_ethusdt_5m_asia_range_breakout_0_7_17_1_8_ls_eod17` | ETHUSDT | 5m | long_short | +22.7% | $+2,271 | +14.8% | 22.5% | 0.71 | 1.29 | 232 | 41.4% | 1.18 | -38.8% |
| `alpha_12545_ethusdt_1h_gp_sub_ema20_ret_4_min2_gt0_0_3_ls` | ETHUSDT | 1h | long_short | +42.2% | $+4,225 | +9.2% | 31.1% | 0.52 | 0.94 | 226 | 41.6% | 1.22 | +31.2% |
| `alpha_12549_ethusdt_15m_gp_ema20_min2_ltm05_volr_12_0_35_so` | ETHUSDT | 15m | short_only | +18.1% | $+1,815 | +7.0% | 43.8% | 0.37 | 0.61 | 518 | 39.0% | 1.08 | -49.3% |
| `alpha_12552_nasdaq_15m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 15m | long_only | +1.4% | $+136 | +1.9% | 11.0% | 0.21 | 0.30 | 101 | 44.5% | 1.06 | +15.6% |
| `alpha_12574_nasdaq_30m_comp_intraday_c_liquidity_dip_in_so_eod21` | NASDAQ | 30m | short_only | +0.1% | $+11 | +0.1% | 7.1% | 0.06 | 0.12 | 88 | 34.1% | 1.02 | +15.4% |
| `alpha_12631_gsr_4h_gsr_vol_spread_divergence_vp_cvd_24_72_24_1_4` | GSR | 4h | long_short | +1.4% | $+111 | +0.3% | 3.7% | 0.20 | 0.28 | 53 | 54.7% | 1.18 | +15.1% |
| `alpha_12635_gsr_4h_gsr_coint_residual_vp_kalman_60_1_8_0_2_0_55` | GSR | 4h | short_only | +1.4% | $+111 | +0.3% | 4.3% | 0.14 | 0.19 | 63 | 52.4% | 1.09 | +15.1% |
| `alpha_12641_gsr_4h_gsr_zscore_reversion_mv_36_1_6_0_1_0_0_0_hw40` | GSR | 4h | long_short | +0.0% | $+2 | +0.0% | 10.4% | 0.03 | 0.04 | 140 | 56.4% | 1.00 | +15.1% |
| `alpha_12643_gsr_1h_gsr_nuclear_decay_cascade_tls_cvd_pyr3_240_48` | GSR | 1h | short_only | +3.5% | $+279 | +0.9% | 2.0% | 0.71 | 1.54 | 154 | 45.5% | 1.84 | +14.3% |
| `alpha_12649_gsr_4h_donchian_breakout_dn_35_14_hw60_so` | GSR | 4h | short_only | +1.1% | $+90 | +0.3% | 14.9% | 0.08 | 0.11 | 56 | 30.4% | 1.04 | +15.1% |
| `alpha_12653_gsr_1h_gsr_ou_halflife_mv_vt_pyr3_240_1_9_0_2_6_0_14` | GSR | 1h | long_short | +4.0% | $+323 | +1.0% | 2.3% | 0.58 | 0.92 | 284 | 37.0% | 1.39 | +14.3% |
| `alpha_12816_xauusd_4h_kalman_efficiency_trend_40_3_0_25_3_30_lo` | XAUUSD | 4h | long_only | +71.6% | $+7,160 | +11.4% | 15.3% | 0.94 | 1.41 | 57 | 47.4% | 2.45 | +98.2% |
| `alpha_12820_xauusd_1h_kalman_efficiency_trend_28_3_0_4_3_30_lo` | XAUUSD | 1h | long_only | +12.0% | $+1,198 | +2.9% | 24.5% | 0.29 | 0.38 | 153 | 40.5% | 1.18 | +97.8% |
| `alpha_12822_xauusd_4h_vwap_volume_dislocation_72_1_6_1_25_absorp` | XAUUSD | 4h | long_only | +4.3% | $+425 | +0.8% | 10.9% | 0.15 | 0.23 | 95 | 43.2% | 1.13 | +98.2% |
| `alpha_12825_xauusd_30m_comp_kalman_eff_prev_day_h_agree_so_eod21` | XAUUSD | 30m | short_only | +0.3% | $+32 | +0.1% | 2.0% | 0.09 | 0.13 | 37 | 48.6% | 1.08 | +76.8% |
| `alpha_12835_xauusd_30m_gp_ema20_min2_sub_ret_32_ef_0_45_so_eod21` | XAUUSD | 30m | short_only | +0.3% | $+33 | +0.1% | 5.9% | 0.05 | 0.06 | 117 | 48.7% | 1.02 | +76.8% |
| `alpha_12840_xauusd_30m_kalman_efficiency_trend_18_3_0_25_3_30_lo` | XAUUSD | 30m | long_only | +3.6% | $+356 | +1.2% | 25.4% | 0.15 | 0.21 | 408 | 34.6% | 1.05 | +76.8% |
| `alpha_12843_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | XAUUSD | 15m | short_only | +26.2% | $+2,622 | +9.9% | 13.9% | 0.99 | 1.70 | 199 | 52.3% | 1.37 | +49.9% |
| `alpha_12847_xauusd_15m_prev_day_hl_intraday_13_21_sweep_fade_16` | XAUUSD | 15m | short_only | +6.8% | $+680 | +2.7% | 7.4% | 0.66 | 0.96 | 253 | 54.5% | 1.21 | +49.9% |
| `alpha_12853_xauusd_5m_asia_range_breakout_0_6_18_1_2_so_eod18` | XAUUSD | 5m | short_only | +7.7% | $+774 | +5.2% | 14.9% | 0.58 | 0.97 | 223 | 43.5% | 1.16 | +7.5% |
| `alpha_12855_xauusd_30m_gp_ema20_min2_mul_ret_32_wi_0_3_ls_eod22` | XAUUSD | 30m | long_short | +2.0% | $+200 | +0.7% | 13.9% | 0.11 | 0.20 | 363 | 43.8% | 1.03 | +76.8% |
| `alpha_12856_ethusdt_30m_gp_ema20_min2_add_ret_32_wi_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +25.8% | $+2,575 | +7.9% | 10.5% | 0.69 | 1.55 | 82 | 51.2% | 1.50 | -30.5% |
| `alpha_12867_ethusdt_1h_gp_ema20_add_mul_eff_16_ret_0_35_so` | ETHUSDT | 1h | short_only | +45.2% | $+4,519 | +9.8% | 18.9% | 0.57 | 1.00 | 78 | 43.6% | 1.49 | +31.2% |
| `alpha_12870_ethusdt_15m_asia_range_breakout_0_7_17_1_2_lo_eod17` | ETHUSDT | 15m | long_only | +10.4% | $+1,040 | +4.1% | 10.9% | 0.48 | 0.92 | 97 | 45.4% | 1.30 | -49.3% |
| `alpha_12886_ethusdt_15m_intraday_orb_7_0_60_20_0_0_1_0_breakout` | ETHUSDT | 15m | long_short | +38.9% | $+3,887 | +14.3% | 23.0% | 0.60 | 1.22 | 694 | 36.5% | 1.10 | -49.3% |
| `alpha_12918_ethusdt_5m_intraday_orb_13_30_30_21_0_0_0_0_breakout` | ETHUSDT | 5m | long_short | +18.6% | $+1,858 | +12.2% | 31.1% | 0.51 | 0.97 | 531 | 40.3% | 1.08 | -38.8% |
| `alpha_12920_ethusdt_15m_asia_range_breakout_0_7_17_1_2_so_eod17` | ETHUSDT | 15m | short_only | +2.6% | $+259 | +1.0% | 10.7% | 0.17 | 0.31 | 62 | 38.7% | 1.11 | -49.3% |
| `alpha_12944_nasdaq_15m_overnight_gap_intraday_20_13_21_0_8_4_5_2` | NASDAQ | 15m | long_only | +4.7% | $+467 | +6.4% | 5.6% | 0.75 | 1.04 | 45 | 55.6% | 1.32 | +15.6% |
| `alpha_13021_gsr_4h_gsr_coint_residual_ols_kalman_60_1_8_0_2_0_55` | GSR | 4h | short_only | +0.4% | $+33 | +0.1% | 4.2% | 0.05 | 0.07 | 63 | 57.1% | 1.03 | +15.1% |
| `alpha_13049_gsr_4h_gsr_quantum_potential_well_kf_cvd_80_1_7_0_2` | GSR | 4h | short_only | +2.9% | $+234 | +0.7% | 4.2% | 0.30 | 0.49 | 41 | 53.7% | 1.34 | +15.1% |
| `alpha_13057_gsr_4h_gsr_ou_halflife_tls_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +9.7% | $+775 | +2.3% | 4.2% | 0.80 | 1.30 | 71 | 56.3% | 1.86 | +15.1% |
| `alpha_13073_gsr_4h_gsr_squeeze_breakout_atr_cvd_20_2_0_1_5_4_12` | GSR | 4h | long_only | +3.0% | $+242 | +0.7% | 2.1% | 0.57 | 0.83 | 41 | 48.8% | 1.80 | +15.1% |
| `alpha_13079_gsr_1h_gsr_nuclear_decay_cascade_ols_vt_pyr3_240_48` | GSR | 1h | long_short | +6.0% | $+478 | +1.5% | 1.6% | 0.97 | 1.90 | 270 | 40.4% | 1.82 | +14.3% |
| `alpha_13085_gsr_4h_gsr_zscore_reversion_tls_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | long_only | +5.8% | $+461 | +1.4% | 7.6% | 0.39 | 0.56 | 72 | 66.7% | 1.35 | +15.1% |

## 2. Cumulative Top-9 Ranking Board (Full Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | Sharpe | Return | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo` | XAUUSD | 5m | 2.31 | +7.3% | 2.1% | 33 | 0.48 | `2026-12-16` |
| **#2** | `alpha_2537_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.84 | +13.3% | 4.3% | 35 | 0.00 | `2026-12-11` |
| **#3** | `alpha_2571_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.65 | +13.5% | 4.6% | 35 | 0.00 | `2026-12-11` |
| **#4** | `alpha_7145_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 4h | 1.64 | +9.5% | 3.3% | 84 | 0.00 | `2026-12-20` |
| **#5** | `alpha_335_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_lo` | NASDAQ | 30m | 1.64 | +7.0% | 5.2% | 47 | 0.00 | `2026-11-28` |
| **#6** | `alpha_7400_xauusd_30m_gp_ema20_min2_add_ret_32_vo_0_5_lo` | XAUUSD | 30m | 1.49 | +17.7% | 2.7% | 38 | 0.07 | `2026-12-20` |
| **#7** | `alpha_8141_xauusd_30m_comp_asymmetric_vwap_volum_dip_in_lo` | XAUUSD | 30m | 1.40 | +16.4% | 3.1% | 90 | 0.05 | `2026-12-22` |
| **#8** | `alpha_3810_ethusdt_4h_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 4h | 1.35 | +423.1% | 27.0% | 137 | 0.00 | `2026-12-13` |
| **#9** | `alpha_1366_nasdaq_4h_comp_rsi_regime_impulse_ef_agree_ls` | NASDAQ | 4h | 1.32 | +13.8% | 10.6% | 57 | 0.00 | `2026-12-07` |

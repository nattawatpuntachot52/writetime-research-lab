# Alpha_mining — Alpha Mining Daily Summary (2026-12-28)

- **Generated (UTC):** `2026-12-28T21:29:14Z`
- **Models Tested Today:** `109` (`ETHUSDT`: 24, `GSR`: 39, `NASDAQ`: 7, `XAUUSD`: 39) | **Rounds:** `[1, 2, 3, 4, 5]` | **Cumulative Trials (`N_trials`):** `12387`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=12387` trials = `0.952528`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-28 — 109 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_11272_xauusd_4h_kalman_efficiency_trend_28_3_0_4_3_30_lo` | XAUUSD | 4h | long_only | +46.3% | $+4,635 | +7.9% | 14.9% | 0.74 | 1.12 | 60 | 38.3% | 2.24 | +99.5% |
| `alpha_11276_xauusd_4h_comp_heiken_ma_liquidity_dip_in_lo` | XAUUSD | 4h | long_only | +4.5% | $+454 | +0.9% | 5.4% | 0.21 | 0.29 | 87 | 50.6% | 1.18 | +99.5% |
| `alpha_11278_xauusd_1h_kalman_efficiency_trend_18_3_0_25_3_30_lo` | XAUUSD | 1h | long_only | +7.4% | $+740 | +1.8% | 23.3% | 0.20 | 0.27 | 270 | 36.7% | 1.09 | +100.1% |
| `alpha_11283_xauusd_15m_asia_range_breakout_0_7_20_1_8_so_eod20` | XAUUSD | 15m | short_only | +1.0% | $+101 | +0.4% | 17.6% | 0.09 | 0.15 | 384 | 41.1% | 1.02 | +53.6% |
| `alpha_11306_xauusd_4h_gp_ema20_add_min2_ret_32_vs_0_45_so` | XAUUSD | 4h | short_only | +1.8% | $+184 | +0.4% | 23.3% | 0.09 | 0.13 | 53 | 52.8% | 1.08 | +99.5% |
| `alpha_11312_xauusd_1h_kalman_efficiency_trend_18_3_0_4_3_30_lo` | XAUUSD | 1h | long_only | +10.4% | $+1,037 | +2.5% | 25.1% | 0.26 | 0.35 | 204 | 43.1% | 1.14 | +100.1% |
| `alpha_11318_xauusd_4h_vwap_volume_dislocation_72_2_0_1_45_thrust` | XAUUSD | 4h | short_only | +6.6% | $+662 | +1.3% | 6.9% | 0.32 | 0.51 | 66 | 47.0% | 1.30 | +99.5% |
| `alpha_11325_xauusd_15m_session_gated_reversal_7_13_8_22_0_78_0_5` | XAUUSD | 15m | long_only | +1.4% | $+138 | +0.6% | 6.0% | 0.16 | 0.24 | 160 | 56.2% | 1.07 | +53.6% |
| `alpha_11331_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 5m | long_short | +20.1% | $+2,010 | +13.2% | 15.5% | 0.81 | 1.22 | 328 | 51.8% | 1.17 | +8.2% |
| `alpha_11342_ethusdt_30m_gp_ema20_add_max2_ret_32_re_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +45.7% | $+4,568 | +13.3% | 14.9% | 0.97 | 2.09 | 88 | 51.1% | 1.77 | -31.5% |
| `alpha_11345_ethusdt_15m_kalman_efficiency_trend_40_8_0_25_3_30_l` | ETHUSDT | 15m | long_only | +4.3% | $+431 | +1.7% | 46.0% | 0.24 | 0.46 | 481 | 31.6% | 1.06 | -49.0% |
| `alpha_11401_ethusdt_30m_gp_sub_ema20_ret_4_min2_gt0_0_5_lo` | ETHUSDT | 30m | long_only | +29.7% | $+2,965 | +9.0% | 14.6% | 0.65 | 1.46 | 88 | 52.3% | 1.54 | -31.5% |
| `alpha_11408_ethusdt_15m_asia_range_breakout_0_6_18_1_8_ls_eod18` | ETHUSDT | 15m | long_short | +78.0% | $+7,803 | +26.4% | 25.4% | 1.06 | 2.01 | 392 | 44.1% | 1.29 | -49.0% |
| `alpha_11502_gsr_1h_gsr_ou_halflife_ols_cvd_pyr3_288_1_9_0_2_8_0` | GSR | 1h | long_short | +7.9% | $+630 | +1.9% | 2.5% | 1.16 | 2.67 | 266 | 40.6% | 2.18 | +13.2% |
| `alpha_11503_gsr_1h_gsr_nuclear_decay_cascade_ols_cvd_pyr3_288_56` | GSR | 1h | long_short | +7.0% | $+561 | +1.7% | 2.0% | 1.06 | 2.68 | 245 | 40.4% | 2.31 | +13.2% |
| `alpha_11504_gsr_1h_gsr_ou_halflife_ols_cvd_pyr3_192_1_9_0_2_5_0` | GSR | 1h | long_short | +5.4% | $+429 | +1.3% | 1.3% | 0.97 | 1.84 | 283 | 44.2% | 1.76 | +13.2% |
| `alpha_11505_gsr_1h_gsr_ou_halflife_ols_vt_pyr3_192_1_9_0_2_5_0_1` | GSR | 1h | long_short | +7.1% | $+572 | +1.7% | 2.4% | 0.94 | 1.77 | 283 | 44.9% | 1.78 | +13.2% |
| `alpha_11506_gsr_1h_gsr_nuclear_decay_cascade_ols_cvd_pyr3_240_48` | GSR | 1h | long_short | +4.7% | $+376 | +1.2% | 1.2% | 0.91 | 1.75 | 270 | 40.4% | 1.80 | +13.2% |
| `alpha_11507_gsr_1h_gsr_ou_halflife_ols_cvd_eq3_192_1_9_0_2_5_0_1` | GSR | 1h | long_short | +5.6% | $+449 | +1.4% | 1.5% | 0.87 | 1.57 | 283 | 44.9% | 1.62 | +13.2% |
| `alpha_11508_gsr_1h_gsr_nuclear_decay_cascade_ols_cvd_eq3_240_48` | GSR | 1h | long_short | +5.0% | $+398 | +1.2% | 1.5% | 0.87 | 1.64 | 270 | 40.4% | 1.67 | +13.2% |
| `alpha_11509_gsr_1h_gsr_ou_halflife_ols_cvd_pyr3_192_1_7_0_15_5_0` | GSR | 1h | long_only | +4.0% | $+321 | +1.0% | 2.1% | 0.80 | 1.37 | 162 | 55.6% | 1.93 | +13.2% |
| `alpha_11510_gsr_1h_gsr_nuclear_decay_cascade_ols_cvd_240_48_1_9` | GSR | 1h | long_short | +5.1% | $+407 | +1.3% | 2.7% | 0.61 | 1.09 | 156 | 39.7% | 1.38 | +13.2% |
| `alpha_11511_gsr_1h_gsr_ou_halflife_ols_cvd_192_1_9_0_2_5_0_120_0` | GSR | 1h | long_short | +5.8% | $+460 | +1.4% | 3.0% | 0.60 | 1.02 | 154 | 42.2% | 1.34 | +13.2% |
| `alpha_11512_gsr_1h_gsr_quantum_potential_well_ols_cvd_288_1_7_0` | GSR | 1h | long_only | +4.8% | $+387 | +1.2% | 6.6% | 0.51 | 0.73 | 65 | 49.2% | 1.42 | +13.2% |
| `alpha_11513_gsr_1h_gsr_quantum_potential_well_ols_cvd_192_2_0_0` | GSR | 1h | long_short | +5.9% | $+474 | +1.5% | 6.8% | 0.46 | 0.71 | 135 | 47.4% | 1.25 | +13.2% |
| `alpha_11514_gsr_1h_gsr_modern_math_manifold_ols_cvd_pyr3_64_336` | GSR | 1h | long_only | +5.8% | $+460 | +1.4% | 8.4% | 0.43 | 0.72 | 93 | 69.9% | 2.30 | +13.2% |
| `alpha_11515_gsr_1h_gsr_modern_math_manifold_ols_cvd_pyr3_64_336` | GSR | 1h | long_short | +5.6% | $+449 | +1.4% | 8.2% | 0.34 | 0.55 | 180 | 65.0% | 1.52 | +13.2% |
| `alpha_11516_gsr_1h_damped_oscillator_reversion_ols_cvd_192_48_1` | GSR | 1h | long_only | +2.5% | $+204 | +0.6% | 7.2% | 0.24 | 0.34 | 226 | 62.8% | 1.13 | +13.2% |
| `alpha_11517_gsr_1h_gsr_coint_residual_kf_cvd_pyr3_ols_288_2_0_0` | GSR | 1h | long_short | +1.8% | $+141 | +0.4% | 4.5% | 0.22 | 0.29 | 195 | 65.1% | 1.18 | +13.2% |
| `alpha_11518_gsr_30m_gsr_ou_halflife_ols_cvd_pyr3_480_1_9_0_2_12` | GSR | 30m | long_short | +3.8% | $+303 | +0.9% | 1.3% | 0.83 | 1.59 | 249 | 39.0% | 1.77 | +12.4% |
| `alpha_11519_gsr_30m_session_gated_reversal_ols_cvd_7_20_10_24_0` | GSR | 30m | short_only | +4.0% | $+323 | +1.0% | 1.5% | 0.78 | 1.70 | 173 | 49.1% | 1.67 | +12.4% |
| `alpha_11520_gsr_30m_session_gated_reversal_ols_cvd_7_20_8_22_0_7` | GSR | 30m | short_only | +3.3% | $+262 | +0.8% | 1.9% | 0.65 | 1.39 | 215 | 49.3% | 1.47 | +12.4% |
| `alpha_11521_gsr_15m_gsr_nuclear_decay_cascade_ols_cvd_360_72_2_0` | GSR | 15m | long_only | +1.9% | $+152 | +0.6% | 3.2% | 0.41 | 0.63 | 155 | 40.6% | 1.18 | -0.3% |
| `alpha_11522_gsr_15m_gsr_ou_halflife_ols_cvd_eq3_360_2_0_0_15_10` | GSR | 15m | long_only | +1.1% | $+91 | +0.4% | 2.4% | 0.33 | 0.47 | 295 | 39.7% | 1.16 | -0.3% |
| `alpha_11523_xauusd_30m_gp_ema20_min2_sub_ret_32_vo_0_5_lo_eod0` | XAUUSD | 30m | long_only | +6.8% | $+684 | +2.2% | 7.2% | 0.42 | 0.71 | 110 | 45.5% | 1.25 | +77.5% |
| `alpha_11524_xauusd_4h_kalman_efficiency_trend_28_3_0_55_3_30_lo` | XAUUSD | 4h | long_only | +28.7% | $+2,872 | +5.2% | 13.4% | 0.53 | 0.81 | 53 | 41.5% | 1.85 | +98.5% |
| `alpha_11527_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 5m | long_only | +1.1% | $+113 | +0.8% | 2.5% | 0.27 | 0.39 | 77 | 53.2% | 1.11 | +7.6% |
| `alpha_11528_xauusd_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | XAUUSD | 4h | long_only | +11.7% | $+1,167 | +2.2% | 20.4% | 0.29 | 0.40 | 593 | 60.5% | 1.09 | +98.5% |
| `alpha_11530_xauusd_1h_kalman_efficiency_trend_18_3_0_55_3_30_lo` | XAUUSD | 1h | long_only | +11.6% | $+1,162 | +2.8% | 22.4% | 0.29 | 0.38 | 165 | 43.6% | 1.18 | +99.2% |
| `alpha_11539_xauusd_15m_asia_range_breakout_0_6_18_1_2_ls_eod18` | XAUUSD | 15m | long_short | +8.4% | $+845 | +3.3% | 21.5% | 0.37 | 0.57 | 655 | 44.1% | 1.07 | +52.9% |
| `alpha_11548_xauusd_30m_gp_ema20_min2_max2_ret_32_w_0_3_ls` | XAUUSD | 30m | long_short | +3.0% | $+298 | +1.0% | 11.1% | 0.29 | 0.42 | 55 | 49.1% | 1.22 | +77.5% |
| `alpha_11555_xauusd_5m_asia_range_breakout_0_6_18_0_8_lo_eod18` | XAUUSD | 5m | long_only | +4.2% | $+424 | +2.8% | 7.4% | 0.47 | 0.68 | 166 | 46.4% | 1.15 | +7.6% |
| `alpha_11561_xauusd_30m_comp_daily_anch_liquidity_dip_in_lo_eod21` | XAUUSD | 30m | long_only | +3.9% | $+390 | +1.3% | 7.0% | 0.38 | 0.72 | 211 | 42.2% | 1.16 | +77.5% |
| `alpha_11562_xauusd_1h_kalman_efficiency_trend_18_5_0_25_3_30_lo` | XAUUSD | 1h | long_only | +10.4% | $+1,039 | +2.5% | 22.3% | 0.25 | 0.34 | 286 | 36.0% | 1.10 | +99.2% |
| `alpha_11563_ethusdt_30m_gp_ema20_min2_add_ret_32_wi_0_35_so_eod2` | ETHUSDT | 30m | short_only | +5.8% | $+578 | +1.9% | 35.0% | 0.20 | 0.33 | 282 | 40.4% | 1.06 | -31.5% |
| `alpha_11579_ethusdt_15m_asia_range_breakout_0_6_18_1_8_so_eod18` | ETHUSDT | 15m | short_only | +9.9% | $+994 | +3.9% | 19.3% | 0.29 | 0.46 | 227 | 41.9% | 1.10 | -49.0% |
| `alpha_11582_ethusdt_1h_gp_ema20_add_gt05_volr_6_24_0_3_ls` | ETHUSDT | 1h | long_short | +122.7% | $+12,272 | +22.2% | 27.3% | 0.86 | 1.44 | 173 | 40.5% | 1.47 | +32.2% |
| `alpha_11585_ethusdt_15m_session_gated_reversal_7_13_14_28_0_72_0` | ETHUSDT | 15m | long_only | +8.1% | $+808 | +3.2% | 15.7% | 0.38 | 0.52 | 153 | 56.9% | 1.15 | -49.0% |
| `alpha_11597_ethusdt_5m_prev_day_hl_intraday_13_21_sweep_fade_24` | ETHUSDT | 5m | short_only | +1.6% | $+160 | +1.1% | 14.3% | 0.15 | 0.21 | 197 | 50.2% | 1.04 | -37.2% |
| `alpha_11605_ethusdt_5m_asia_range_breakout_0_7_17_0_0_ls_eod17` | ETHUSDT | 5m | long_short | +51.5% | $+5,147 | +32.5% | 28.3% | 0.95 | 1.59 | 492 | 43.9% | 1.16 | -37.2% |
| `alpha_11611_ethusdt_15m_gp_ema20_sub_ret_32_sub_ret_0_45_so_eod2` | ETHUSDT | 15m | short_only | +1.3% | $+134 | +0.5% | 21.0% | 0.12 | 0.24 | 214 | 38.3% | 1.04 | -49.0% |
| `alpha_11627_ethusdt_15m_asia_range_breakout_0_7_17_0_0_so_eod17` | ETHUSDT | 15m | short_only | +26.2% | $+2,616 | +9.9% | 28.8% | 0.51 | 0.76 | 430 | 44.9% | 1.12 | -49.0% |
| `alpha_11685_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_so_eod21` | NASDAQ | 30m | short_only | +4.6% | $+458 | +6.4% | 4.8% | 0.95 | 1.90 | 63 | 42.9% | 1.36 | +15.3% |
| `alpha_11697_nasdaq_15m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 15m | long_short | +7.1% | $+709 | +9.9% | 8.6% | 0.63 | 1.00 | 178 | 43.3% | 1.13 | +15.5% |
| `alpha_11730_gsr_1h_gsr_nuclear_decay_cascade_ols_cvd_pyr3_240_48` | GSR | 1h | short_only | +4.0% | $+316 | +1.0% | 1.8% | 0.79 | 1.84 | 154 | 46.1% | 2.05 | +14.3% |
| `alpha_11742_gsr_1h_gsr_ou_halflife_vp_vt_pyr3_240_1_7_0_15_6_0_1` | GSR | 1h | short_only | +2.5% | $+198 | +0.6% | 2.4% | 0.44 | 0.77 | 171 | 42.1% | 1.36 | +14.3% |
| `alpha_11750_gsr_4h_gsr_quantum_potential_well_mv_cvd_80_1_7_0_2` | GSR | 4h | long_only | +5.4% | $+434 | +1.3% | 9.3% | 0.48 | 0.70 | 42 | 66.7% | 1.54 | +15.1% |
| `alpha_11754_gsr_4h_gsr_modern_math_manifold_atr_cvd_20_96_1_4_0` | GSR | 4h | long_short | +0.7% | $+53 | +0.2% | 13.4% | 0.06 | 0.09 | 59 | 67.8% | 1.04 | +15.1% |
| `alpha_11776_gsr_4h_gsr_squeeze_breakout_mv_cvd_20_2_0_1_5_4_12_2` | GSR | 4h | long_only | +2.9% | $+235 | +0.7% | 2.1% | 0.54 | 0.79 | 41 | 48.8% | 1.74 | +15.1% |
| `alpha_11784_gsr_1h_gsr_nuclear_decay_cascade_ols_vt_pyr3_240_48` | GSR | 1h | short_only | +5.4% | $+436 | +1.3% | 1.8% | 0.93 | 2.19 | 154 | 46.1% | 2.25 | +14.3% |
| `alpha_11795_xauusd_4h_kalman_efficiency_trend_28_5_0_25_3_30_lo` | XAUUSD | 4h | long_only | +52.6% | $+5,256 | +8.8% | 16.3% | 0.71 | 1.01 | 81 | 45.7% | 1.85 | +98.5% |
| `alpha_11801_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_thrust` | XAUUSD | 4h | short_only | +6.1% | $+614 | +1.2% | 6.3% | 0.43 | 0.84 | 39 | 53.9% | 1.57 | +98.5% |
| `alpha_11804_xauusd_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | XAUUSD | 5m | long_short | +5.6% | $+556 | +3.7% | 11.8% | 0.34 | 0.66 | 508 | 34.8% | 1.06 | +7.6% |
| `alpha_11810_xauusd_15m_asia_range_breakout_0_6_18_1_8_ls_eod18` | XAUUSD | 15m | long_short | +29.4% | $+2,939 | +11.0% | 13.6% | 0.94 | 1.52 | 749 | 45.8% | 1.18 | +52.9% |
| `alpha_11832_xauusd_5m_asia_range_breakout_0_6_18_1_2_lo_eod18` | XAUUSD | 5m | long_only | +0.9% | $+89 | +0.6% | 8.9% | 0.11 | 0.15 | 240 | 47.5% | 1.03 | +7.6% |
| `alpha_11835_xauusd_1h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | XAUUSD | 1h | long_only | +4.1% | $+411 | +1.0% | 26.9% | 0.14 | 0.19 | 204 | 40.7% | 1.07 | +99.2% |
| `alpha_11845_xauusd_4h_kalman_efficiency_trend_28_5_0_4_3_30_lo` | XAUUSD | 4h | long_only | +53.2% | $+5,319 | +8.9% | 19.3% | 0.74 | 1.06 | 70 | 45.7% | 2.08 | +98.5% |
| `alpha_11848_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 5m | long_short | +1.0% | $+95 | +0.6% | 5.7% | 0.15 | 0.22 | 135 | 50.4% | 1.05 | +7.6% |
| `alpha_11853_xauusd_5m_gp_ema20_min2_max2_ret_16_v_0_5_lo` | XAUUSD | 5m | long_only | +1.4% | $+142 | +1.0% | 12.8% | 0.18 | 0.27 | 187 | 46.5% | 1.06 | +7.6% |
| `alpha_11865_xauusd_15m_gp_ema20_sub_ret_32_volr_6_0_3_ls` | XAUUSD | 15m | long_short | +0.3% | $+30 | +0.1% | 18.6% | 0.08 | 0.13 | 906 | 35.8% | 1.01 | +52.9% |
| `alpha_11882_ethusdt_15m_session_gated_reversal_7_13_14_28_0_72_0` | ETHUSDT | 15m | short_only | +6.7% | $+668 | +2.7% | 11.9% | 0.40 | 0.54 | 166 | 51.8% | 1.13 | -49.0% |
| `alpha_11886_ethusdt_30m_comp_kalman_eff_intraday_s_filter_so_eod` | ETHUSDT | 30m | short_only | +1.9% | $+194 | +0.6% | 22.7% | 0.14 | 0.25 | 514 | 37.5% | 1.03 | -31.5% |
| `alpha_11902_ethusdt_15m_asia_range_breakout_0_7_17_0_0_ls_eod17` | ETHUSDT | 15m | long_short | +46.4% | $+4,636 | +16.7% | 32.2% | 0.62 | 0.99 | 788 | 44.3% | 1.10 | -49.0% |
| `alpha_11905_ethusdt_1d_gp_ema20_min2_ret_32_sub_re_0_3_ls` | ETHUSDT | 1d | long_short | +173.1% | $+17,313 | +18.2% | 49.8% | 0.59 | 0.87 | 30 | 60.0% | 2.55 | +115.1% |
| `alpha_11924_ethusdt_15m_overnight_gap_intraday_20_13_21_0_3_4_5` | ETHUSDT | 15m | short_only | +42.8% | $+4,283 | +15.6% | 33.5% | 0.62 | 0.90 | 389 | 47.8% | 1.16 | -49.0% |
| `alpha_11957_nasdaq_1h_gp_ema20_min2_sub_ret_32_vo_0_3_ls` | NASDAQ | 1h | long_short | +3.1% | $+310 | +4.3% | 7.7% | 0.36 | 0.61 | 58 | 53.5% | 1.13 | +15.1% |
| `alpha_12016_nasdaq_5m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 5m | long_short | +3.8% | $+385 | +5.3% | 12.0% | 0.38 | 0.59 | 197 | 44.2% | 1.07 | +15.2% |
| `alpha_12027_gsr_4h_gsr_vol_spread_divergence_vp_cvd_24_72_24_1_4` | GSR | 4h | long_short | +1.4% | $+111 | +0.3% | 3.7% | 0.20 | 0.28 | 53 | 54.7% | 1.18 | +15.1% |
| `alpha_12041_gsr_1h_gsr_nuclear_decay_cascade_atr_cvd_pyr3_240_48` | GSR | 1h | long_only | +0.5% | $+37 | +0.1% | 3.4% | 0.11 | 0.16 | 200 | 34.0% | 1.08 | +14.3% |
| `alpha_12045_gsr_1h_gsr_ou_halflife_ols_vt_pyr3_240_1_7_0_15_6_0` | GSR | 1h | short_only | +4.4% | $+353 | +1.1% | 1.8% | 0.75 | 1.65 | 171 | 42.7% | 1.83 | +14.3% |
| `alpha_12055_gsr_4h_gsr_quantum_potential_well_tls_cvd_80_1_7_0_2` | GSR | 4h | long_short | +9.1% | $+730 | +2.2% | 7.9% | 0.64 | 0.99 | 83 | 57.8% | 1.49 | +15.1% |
| `alpha_12061_gsr_4h_damped_oscillator_reversion_ols_36_14_1_0_1_8` | GSR | 4h | long_short | +6.2% | $+493 | +1.5% | 7.5% | 0.34 | 0.48 | 235 | 55.7% | 1.18 | +15.1% |
| `alpha_12067_gsr_4h_gsr_ou_halflife_mv_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | +6.5% | $+521 | +1.6% | 6.4% | 0.39 | 0.58 | 137 | 51.1% | 1.22 | +15.1% |
| `alpha_12091_xauusd_4h_kalman_efficiency_trend_28_5_0_55_3_30_lo` | XAUUSD | 4h | long_only | +43.4% | $+4,336 | +7.5% | 19.2% | 0.66 | 0.94 | 60 | 43.3% | 2.07 | +98.5% |
| `alpha_12095_xauusd_1h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | XAUUSD | 1h | long_only | +24.0% | $+2,397 | +5.5% | 23.5% | 0.44 | 0.61 | 284 | 38.0% | 1.20 | +99.2% |
| `alpha_12104_xauusd_5m_asia_range_breakout_0_6_18_0_8_so_eod18` | XAUUSD | 5m | short_only | +4.2% | $+418 | +2.8% | 14.1% | 0.43 | 0.76 | 159 | 42.1% | 1.15 | +7.6% |
| `alpha_12115_xauusd_30m_kalman_efficiency_trend_12_8_0_25_3_30_lo` | XAUUSD | 30m | long_only | +7.3% | $+734 | +2.4% | 29.0% | 0.23 | 0.39 | 603 | 32.3% | 1.05 | +77.5% |
| `alpha_12118_xauusd_15m_asia_range_breakout_0_7_17_0_0_ls_eod17` | XAUUSD | 15m | long_short | +3.6% | $+362 | +1.5% | 15.7% | 0.18 | 0.26 | 735 | 46.7% | 1.03 | +52.9% |
| `alpha_12130_xauusd_15m_comp_daily_anch_liquidity_dip_in_so_eod21` | XAUUSD | 15m | short_only | +0.1% | $+13 | +0.1% | 6.0% | 0.03 | 0.05 | 307 | 42.4% | 1.01 | +52.9% |
| `alpha_12131_xauusd_1h_kalman_efficiency_trend_18_8_0_4_3_30_lo` | XAUUSD | 1h | long_only | +17.1% | $+1,711 | +4.0% | 20.7% | 0.35 | 0.48 | 254 | 37.8% | 1.16 | +99.2% |
| `alpha_12145_xauusd_4h_kalman_efficiency_trend_28_8_0_25_3_30_lo` | XAUUSD | 4h | long_only | +67.9% | $+6,794 | +10.9% | 18.4% | 0.82 | 1.17 | 81 | 44.4% | 1.96 | +98.5% |
| `alpha_12152_xauusd_15m_session_gated_reversal_7_13_10_25_0_75_0` | XAUUSD | 15m | long_only | +1.8% | $+178 | +0.7% | 6.0% | 0.21 | 0.30 | 156 | 55.1% | 1.09 | +52.9% |
| `alpha_12154_xauusd_5m_asia_range_breakout_0_7_20_1_8_ls_eod20` | XAUUSD | 5m | long_short | +7.1% | $+708 | +4.7% | 10.0% | 0.41 | 0.60 | 443 | 46.3% | 1.07 | +7.6% |
| `alpha_12163_ethusdt_30m_comp_intraday_c_prev_day_h_agree_so_eod2` | ETHUSDT | 30m | short_only | +12.5% | $+1,249 | +4.0% | 9.9% | 0.48 | 0.84 | 203 | 43.8% | 1.17 | -31.5% |
| `alpha_12169_ethusdt_5m_intraday_orb_13_30_30_21_0_0_0_0_breakout` | ETHUSDT | 5m | long_only | +21.6% | $+2,159 | +14.1% | 24.1% | 0.62 | 1.21 | 364 | 41.2% | 1.13 | -37.3% |
| `alpha_12173_ethusdt_5m_asia_range_breakout_0_7_17_1_2_ls_eod17` | ETHUSDT | 5m | long_short | +4.1% | $+415 | +2.8% | 12.6% | 0.27 | 0.50 | 109 | 40.4% | 1.11 | -37.3% |
| `alpha_12174_ethusdt_1h_gp_ema20_sub_ret_32_sub_ret_0_35_so` | ETHUSDT | 1h | short_only | +17.8% | $+1,778 | +4.2% | 26.2% | 0.29 | 0.45 | 109 | 47.7% | 1.19 | +32.2% |
| `alpha_12185_ethusdt_5m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | ETHUSDT | 5m | long_short | +43.1% | $+4,307 | +27.4% | 47.1% | 0.77 | 1.19 | 491 | 47.5% | 1.14 | -37.3% |
| `alpha_12200_ethusdt_1h_gp_ema20_min2_max2_volr_6_2_0_3_ls` | ETHUSDT | 1h | long_short | +74.1% | $+7,411 | +14.9% | 23.7% | 0.92 | 1.89 | 129 | 45.7% | 1.63 | +32.2% |
| `alpha_12228_ethusdt_1h_gp_ema20_sub_tanh_ret_8_wic_0_35_so` | ETHUSDT | 1h | short_only | +5.6% | $+560 | +1.4% | 16.6% | 0.20 | 0.36 | 34 | 44.1% | 1.21 | +32.2% |
| `alpha_12263_nasdaq_15m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 15m | long_only | +1.4% | $+136 | +1.9% | 11.0% | 0.22 | 0.30 | 101 | 44.5% | 1.06 | +15.3% |
| `alpha_12272_nasdaq_30m_vwap_volume_dislocation_32_2_0_1_45_absor` | NASDAQ | 30m | short_only | +2.5% | $+254 | +3.5% | 2.3% | 0.96 | 1.30 | 54 | 57.4% | 1.37 | +15.1% |
| `alpha_12287_nasdaq_15m_overnight_gap_intraday_20_13_21_0_8_4_5_2` | NASDAQ | 15m | long_short | +8.8% | $+883 | +12.3% | 6.6% | 0.97 | 1.53 | 89 | 50.6% | 1.28 | +15.3% |
| `alpha_12316_gsr_4h_gsr_quantum_potential_well_vp_cvd_80_1_7_0_2` | GSR | 4h | long_short | +5.7% | $+459 | +1.4% | 11.1% | 0.37 | 0.55 | 83 | 61.5% | 1.26 | +15.1% |
| `alpha_12326_gsr_4h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | long_short | +3.5% | $+283 | +0.9% | 7.6% | 0.19 | 0.27 | 140 | 55.0% | 1.11 | +15.1% |
| `alpha_12338_gsr_1h_gsr_ou_halflife_ols_vt_pyr3_240_1_9_0_2_6_0_1` | GSR | 1h | long_short | +6.2% | $+494 | +1.5% | 2.1% | 0.90 | 1.61 | 284 | 38.4% | 1.73 | +14.3% |
| `alpha_12360_gsr_4h_gsr_ou_halflife_atr_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +8.6% | $+689 | +2.1% | 5.7% | 0.69 | 1.11 | 71 | 60.6% | 1.60 | +15.1% |
| `alpha_12366_gsr_1h_gsr_nuclear_decay_cascade_ols_vt_pyr3_240_48` | GSR | 1h | long_only | +1.2% | $+98 | +0.3% | 3.3% | 0.27 | 0.43 | 200 | 37.0% | 1.21 | +14.3% |
| `alpha_12380_gsr_4h_gsr_zscore_reversion_mv_36_1_6_0_1_0_0_0_hw40` | GSR | 4h | long_short | +0.0% | $+2 | +0.0% | 10.4% | 0.03 | 0.04 | 140 | 56.4% | 1.00 | +15.1% |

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

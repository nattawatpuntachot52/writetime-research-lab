# Alpha_mining — Alpha Mining Daily Summary (2026-12-26)

- **Generated (UTC):** `2026-12-27T17:02:04Z`
- **Models Tested Today:** `156` (`ETHUSDT`: 22, `GSR`: 48, `NASDAQ`: 36, `XAUUSD`: 50) | **Rounds:** `[1, 2, 3, 4, 5]` | **Cumulative Trials (`N_trials`):** `11208`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=11208` trials = `0.95172`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, Box Inventory Cap Max 1 oz XAU / 100 oz XAG, Cash Ref $1,000, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-26 — 156 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_9853_xauusd_4h_kalman_efficiency_trend_18_5_0_55_3_30_lo` | XAUUSD | 4h | long_only | +27.2% | $+2,718 | +4.9% | 24.8% | 0.46 | 0.66 | 91 | 41.8% | 1.45 | +99.0% |
| `alpha_9860_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f` | XAUUSD | 5m | long_short | -7.0% | $-696 | -4.8% | 10.8% | -1.08 | -1.37 | 242 | 51.2% | 0.79 | +8.3% |
| `alpha_9862_xauusd_15m_asia_range_breakout_0_7_20_1_2_so_eod20` | XAUUSD | 15m | short_only | -4.4% | $-438 | -1.8% | 21.8% | -0.23 | -0.36 | 333 | 40.5% | 0.94 | +54.1% |
| `alpha_9866_xauusd_30m_gp_ema20_min2_ema20_wick_4_0_3_ls_eod22` | XAUUSD | 30m | long_short | -28.2% | $-2,818 | -10.4% | 32.9% | -0.66 | -1.08 | 988 | 36.8% | 0.89 | +78.1% |
| `alpha_9871_xauusd_15m_comp_kalman_eff_vwap_volum_dip_in_lo` | XAUUSD | 15m | long_only | +0.6% | $+59 | +0.2% | 5.4% | 0.09 | 0.11 | 72 | 54.2% | 1.05 | +54.1% |
| `alpha_9874_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_short | +6.0% | $+595 | +2.4% | 6.1% | 0.47 | 0.74 | 313 | 48.2% | 1.12 | +54.1% |
| `alpha_9886_xauusd_5m_asia_range_breakout_0_7_20_1_8_so_eod20` | XAUUSD | 5m | short_only | +8.2% | $+823 | +5.5% | 10.5% | 0.56 | 0.93 | 252 | 42.1% | 1.14 | +8.3% |
| `alpha_9891_xauusd_1h_kalman_efficiency_trend_18_5_0_4_3_30_ls` | XAUUSD | 1h | long_short | -17.2% | $-1,722 | -4.6% | 35.9% | -0.16 | -0.23 | 458 | 34.5% | 0.94 | +100.6% |
| `alpha_9897_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_thrust` | XAUUSD | 4h | short_only | -2.1% | $-210 | -0.4% | 16.5% | -0.07 | -0.10 | 93 | 48.4% | 0.96 | +99.0% |
| `alpha_9898_xauusd_15m_asia_range_breakout_0_7_20_1_2_ls_eod20` | XAUUSD | 15m | long_short | -15.9% | $-1,586 | -6.8% | 27.1% | -0.67 | -0.94 | 615 | 42.0% | 0.88 | +54.1% |
| `alpha_9902_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | +12.1% | $+1,211 | +3.9% | 24.0% | 0.29 | 0.47 | 219 | 45.7% | 1.10 | -30.5% |
| `alpha_9904_ethusdt_15m_kalman_efficiency_trend_28_3_0_25_3_30_lo` | ETHUSDT | 15m | long_only | -29.2% | $-2,923 | -13.1% | 49.2% | -0.18 | -0.33 | 523 | 30.2% | 0.96 | -48.3% |
| `alpha_9925_ethusdt_15m_asia_range_breakout_0_7_20_1_8_so_eod20` | ETHUSDT | 15m | short_only | -7.3% | $-726 | -3.0% | 24.1% | -0.04 | -0.06 | 198 | 39.9% | 0.99 | -48.3% |
| `alpha_9932_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_lo` | ETHUSDT | 15m | long_only | -27.1% | $-2,712 | -12.1% | 45.9% | -0.20 | -0.38 | 396 | 29.6% | 0.95 | -48.3% |
| `alpha_9937_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5` | ETHUSDT | 5m | short_only | -15.2% | $-1,523 | -10.6% | 19.5% | -1.26 | -1.52 | 321 | 49.5% | 0.77 | -39.8% |
| `alpha_9949_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_s` | ETHUSDT | 5m | short_only | +1.0% | $+100 | +0.7% | 21.1% | 0.15 | 0.30 | 355 | 35.5% | 1.03 | -39.8% |
| `alpha_9951_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | ETHUSDT | 15m | long_only | -34.3% | $-3,427 | -15.7% | 42.8% | -0.99 | -1.37 | 273 | 46.1% | 0.77 | -48.3% |
| `alpha_9961_ethusdt_5m_session_gated_reversal_7_13_14_28_0_72_0_5` | ETHUSDT | 5m | short_only | -6.6% | $-658 | -4.5% | 13.9% | -0.57 | -0.69 | 315 | 44.8% | 0.88 | -39.8% |
| `alpha_9977_ethusdt_15m_asia_range_breakout_0_7_20_1_8_ls_eod20` | ETHUSDT | 15m | long_short | +41.2% | $+4,121 | +15.1% | 21.8% | 0.69 | 1.26 | 337 | 43.3% | 1.20 | -48.3% |
| `alpha_9990_nasdaq_5m_asymmetric_semivariance_60_0_32_momentum_so` | NASDAQ | 5m | short_only | -38.2% | $-3,822 | -48.8% | 41.5% | -4.27 | -5.74 | 411 | 23.4% | 0.52 | +15.6% |
| `alpha_9995_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_50` | NASDAQ | 15m | long_short | -5.9% | $-590 | -8.1% | 8.9% | -2.52 | -3.06 | 131 | 36.6% | 0.62 | +15.7% |
| `alpha_9997_nasdaq_5m_asia_range_breakout_0_7_20_1_8_lo_eod20` | NASDAQ | 5m | long_only | -3.3% | $-328 | -4.5% | 16.5% | -0.27 | -0.38 | 173 | 38.7% | 0.95 | +15.6% |
| `alpha_10007_nasdaq_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | NASDAQ | 15m | long_short | -19.1% | $-1,907 | -25.5% | 23.6% | -1.66 | -2.20 | 244 | 38.5% | 0.78 | +15.7% |
| `alpha_10017_nasdaq_30m_gp_ema20_min2_mul_volr_12_4_0_45_so_eod21` | NASDAQ | 30m | short_only | -2.3% | $-231 | -3.2% | 11.0% | -0.17 | -0.33 | 121 | 36.4% | 0.96 | +15.5% |
| `alpha_10019_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_5` | NASDAQ | 15m | long_short | -4.8% | $-477 | -6.6% | 8.0% | -1.92 | -2.35 | 127 | 45.7% | 0.68 | +15.7% |
| `alpha_10046_nasdaq_1h_gp_ema20_min2_add_ret_8_vsu_0_3_ls` | NASDAQ | 1h | long_short | -3.5% | $-354 | -4.9% | 11.1% | -0.18 | -0.30 | 85 | 35.3% | 0.93 | +15.5% |
| `alpha_10070_gsr_1h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 1h | short_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.13 | -1.22 | 168 | 46.4% | 0.44 | +13.2% |
| `alpha_10073_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -1.21 | -1.26 | 313 | 39.3% | 0.47 | +12.4% |
| `alpha_10076_gsr_4h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 4h | long_only | +26.9% | $+269 | +6.1% | 34.2% | 0.38 | 0.55 | 124 | 57.3% | 1.18 | +13.8% |
| `alpha_10080_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | short_only | -17.3% | $-173 | -4.7% | 57.4% | 0.06 | 0.09 | 66 | 40.9% | 0.87 | +13.8% |
| `alpha_10081_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0` | GSR | 30m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -0.75 | -1.04 | 173 | 34.7% | 0.32 | +12.4% |
| `alpha_10088_gsr_1d_donchian_breakout_vp_20_8_hw60_ls` | GSR | 1d | long_short | +88.8% | $+888 | +17.3% | 50.9% | 0.59 | 0.86 | 33 | 33.3% | 1.79 | +13.2% |
| `alpha_10098_gsr_30m_gp_ema20_min2_neg_volr_8_32_0_5_dn_so` | GSR | 30m | short_only | -2.4% | $-24 | -0.6% | 53.6% | 0.09 | 0.12 | 47 | 40.4% | 0.97 | +12.4% |
| `alpha_10103_gsr_30m_daily_anchored_vwap_ols_0_7_21_2_1_0_2_6_18` | GSR | 30m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.13 | -1.21 | 491 | 43.8% | 0.51 | +12.4% |
| `alpha_10104_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +78.5% | $+785 | +15.6% | 22.0% | 0.87 | 1.47 | 71 | 54.9% | 1.91 | +13.8% |
| `alpha_10114_gsr_1d_donchian_breakout_vp_35_14_hw60_ls` | GSR | 1d | long_short | +98.5% | $+985 | +18.7% | 48.5% | 0.63 | 0.90 | 23 | 47.8% | 2.15 | +13.2% |
| `alpha_10116_xauusd_4h_kalman_efficiency_trend_18_8_0_25_3_30_lo` | XAUUSD | 4h | long_only | +21.1% | $+2,112 | +3.9% | 24.3% | 0.34 | 0.47 | 115 | 40.9% | 1.26 | +99.0% |
| `alpha_10117_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | long_only | +3.3% | $+327 | +1.3% | 4.2% | 0.38 | 0.61 | 178 | 46.1% | 1.13 | +54.1% |
| `alpha_10124_xauusd_1h_kalman_efficiency_trend_18_5_0_55_3_30_ls` | XAUUSD | 1h | long_short | -19.2% | $-1,924 | -5.2% | 35.2% | -0.23 | -0.32 | 386 | 36.0% | 0.91 | +100.7% |
| `alpha_10129_xauusd_30m_gp_ema20_min2_eff_16_sub_re_0_45_so_eod21` | XAUUSD | 30m | short_only | -10.8% | $-1,078 | -3.7% | 19.8% | -0.28 | -0.46 | 672 | 40.2% | 0.94 | +78.1% |
| `alpha_10137_xauusd_15m_comp_daily_anch_prev_day_h_agree_so_eod21` | XAUUSD | 15m | short_only | -4.3% | $-433 | -1.8% | 4.9% | -0.71 | -1.05 | 147 | 40.1% | 0.76 | +54.1% |
| `alpha_10140_xauusd_1d_vwap_volume_dislocation_20_1_6_1_25_absorp` | XAUUSD | 1d | short_only | +6.1% | $+607 | +1.0% | 7.6% | 0.19 | 0.32 | 39 | 43.6% | 1.24 | +87.0% |
| `alpha_10141_xauusd_30m_gp_ema20_min2_ret_16_tanh_r_0_3_ls_eod22` | XAUUSD | 30m | long_short | -10.3% | $-1,025 | -3.5% | 25.8% | -0.13 | -0.22 | 1,219 | 37.7% | 0.98 | +78.1% |
| `alpha_10144_xauusd_30m_kalman_efficiency_trend_12_8_0_4_3_30_so` | XAUUSD | 30m | short_only | -26.8% | $-2,680 | -9.8% | 38.6% | -0.73 | -1.21 | 467 | 27.6% | 0.82 | +78.1% |
| `alpha_10145_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 5m | long_only | -3.1% | $-312 | -2.1% | 6.0% | -0.55 | -0.74 | 59 | 40.7% | 0.77 | +8.4% |
| `alpha_10149_xauusd_5m_asia_range_breakout_0_6_18_0_0_so_eod18` | XAUUSD | 5m | short_only | +16.7% | $+1,667 | +11.0% | 10.5% | 0.87 | 1.43 | 273 | 44.7% | 1.23 | +8.4% |
| `alpha_10190_ethusdt_15m_asia_range_breakout_0_6_18_0_8_lo_eod18` | ETHUSDT | 15m | long_only | +7.2% | $+717 | +2.9% | 5.9% | 0.48 | 1.56 | 53 | 37.7% | 1.57 | -48.3% |
| `alpha_10198_ethusdt_5m_intraday_orb_7_0_60_20_0_0_1_0_retest_1_l` | ETHUSDT | 5m | long_short | +23.4% | $+2,345 | +15.3% | 19.9% | 0.64 | 1.43 | 413 | 33.2% | 1.12 | -39.8% |
| `alpha_10201_ethusdt_1h_gp_ema20_min2_mul_volr_8_32_0_35_so` | ETHUSDT | 1h | short_only | +11.1% | $+1,109 | +2.7% | 39.7% | 0.26 | 0.39 | 229 | 40.6% | 1.10 | +27.4% |
| `alpha_10240_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | NASDAQ | 5m | long_short | -20.1% | $-2,008 | -26.8% | 26.7% | -2.29 | -4.01 | 250 | 27.6% | 0.71 | +15.6% |
| `alpha_10246_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0` | NASDAQ | 15m | long_short | -6.9% | $-692 | -9.5% | 9.8% | -2.86 | -3.44 | 133 | 33.8% | 0.55 | +15.7% |
| `alpha_10248_nasdaq_5m_asia_range_breakout_0_6_18_0_0_lo_eod18` | NASDAQ | 5m | long_only | -1.8% | $-185 | -2.6% | 14.0% | -0.14 | -0.19 | 178 | 42.7% | 0.97 | +15.6% |
| `alpha_10249_nasdaq_1h_gp_ema20_min2_sub_ret_16_fu_0_3_ls` | NASDAQ | 1h | long_short | +0.6% | $+58 | +0.8% | 10.6% | 0.13 | 0.22 | 72 | 40.3% | 1.03 | +15.5% |
| `alpha_10257_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | NASDAQ | 1h | short_only | -6.6% | $-657 | -9.0% | 7.9% | -1.81 | -2.05 | 39 | 33.3% | 0.47 | +15.5% |
| `alpha_10270_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_5` | NASDAQ | 15m | long_only | -0.4% | $-42 | -0.6% | 3.9% | -0.20 | -0.27 | 57 | 43.9% | 0.94 | +15.7% |
| `alpha_10277_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp` | NASDAQ | 1h | short_only | -5.8% | $-578 | -7.9% | 8.9% | -1.34 | -1.58 | 36 | 38.9% | 0.59 | +15.5% |
| `alpha_10278_nasdaq_5m_intraday_orb_7_0_30_19_0_0_0_0_breakout_1` | NASDAQ | 5m | long_only | -17.7% | $-1,772 | -23.7% | 26.6% | -2.38 | -4.37 | 233 | 22.8% | 0.69 | +15.6% |
| `alpha_10285_nasdaq_15m_gp_ema20_add_max2_ret_32_vo_0_3_ls` | NASDAQ | 15m | long_short | -9.3% | $-929 | -12.7% | 19.3% | -1.32 | -2.08 | 244 | 36.1% | 0.81 | +15.7% |
| `alpha_10286_nasdaq_30m_gp_sub_ema20_wick_4_min2_gt_0_45_so_eod21` | NASDAQ | 30m | short_only | -4.5% | $-451 | -6.2% | 6.6% | -1.89 | -2.32 | 36 | 25.0% | 0.46 | +15.5% |
| `alpha_10290_gsr_1h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 1h | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -1.29 | -1.44 | 302 | 42.4% | 0.57 | +13.2% |
| `alpha_10301_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0` | GSR | 30m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.18 | -1.31 | 234 | 38.5% | 0.37 | +12.4% |
| `alpha_10314_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | +61.2% | $+612 | +12.7% | 40.7% | 0.51 | 0.80 | 137 | 48.2% | 1.28 | +13.8% |
| `alpha_10317_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | long_only | -84.7% | $-847 | -37.6% | 94.5% | -0.54 | -0.76 | 224 | 40.6% | 0.46 | +12.4% |
| `alpha_10320_gsr_4h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 4h | long_short | +3.5% | $+35 | +0.9% | 65.1% | 0.28 | 0.43 | 252 | 53.2% | 1.01 | +13.8% |
| `alpha_10335_gsr_30m_session_gated_reversal_dn_7_20_8_24_0_76_0_5` | GSR | 30m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.26 | -1.28 | 121 | 38.0% | 0.31 | +12.4% |
| `alpha_10347_gsr_30m_session_gated_reversal_dn_7_20_12_28_0_72_0` | GSR | 30m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -0.28 | -0.56 | 128 | 36.7% | 0.34 | +12.4% |
| `alpha_10352_gsr_1h_damped_oscillator_reversion_dn_24_14_1_0_1_5` | GSR | 1h | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -0.67 | -0.82 | 167 | 50.3% | 0.38 | +13.2% |
| `alpha_10360_gsr_4h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | short_only | -26.4% | $-264 | -7.4% | 75.3% | 0.17 | 0.28 | 68 | 42.6% | 0.82 | +13.8% |
| `alpha_10366_gsr_4h_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 4h | long_only | -8.9% | $-89 | -2.3% | 58.4% | 0.12 | 0.17 | 124 | 58.1% | 0.95 | +13.8% |
| `alpha_10368_xauusd_4h_kalman_efficiency_trend_18_8_0_4_3_30_lo` | XAUUSD | 4h | long_only | +24.4% | $+2,441 | +4.5% | 23.3% | 0.39 | 0.54 | 105 | 37.1% | 1.34 | +99.0% |
| `alpha_10373_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_only | +7.5% | $+753 | +3.0% | 4.4% | 0.87 | 1.33 | 94 | 57.5% | 1.45 | +54.1% |
| `alpha_10374_xauusd_4h_comp_hurst_vari_impulse_ef_agree_so` | XAUUSD | 4h | short_only | -5.9% | $-589 | -1.2% | 11.7% | -0.26 | -0.43 | 129 | 35.7% | 0.85 | +99.0% |
| `alpha_10377_xauusd_15m_asia_range_breakout_0_7_20_1_8_ls_eod20` | XAUUSD | 15m | long_short | -2.5% | $-250 | -1.0% | 18.1% | -0.03 | -0.05 | 731 | 43.8% | 0.99 | +54.1% |
| `alpha_10381_xauusd_30m_gp_ema20_min2_ret_32_sub_re_0_35_so_eod20` | XAUUSD | 30m | short_only | -2.5% | $-251 | -0.8% | 21.2% | -0.00 | -0.00 | 530 | 37.9% | 1.00 | +78.1% |
| `alpha_10389_xauusd_15m_prev_day_hl_intraday_7_21_sweep_fade_24_2` | XAUUSD | 15m | short_only | +2.6% | $+262 | +1.1% | 10.5% | 0.24 | 0.35 | 344 | 50.3% | 1.06 | +54.1% |
| `alpha_10395_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | long_short | +20.0% | $+2,004 | +7.7% | 5.3% | 1.21 | 2.22 | 168 | 56.0% | 1.53 | +54.1% |
| `alpha_10396_xauusd_30m_kalman_efficiency_trend_18_3_0_4_3_30_ls` | XAUUSD | 30m | long_short | +9.6% | $+962 | +3.1% | 26.0% | 0.26 | 0.36 | 571 | 36.1% | 1.07 | +78.1% |
| `alpha_10401_xauusd_5m_asia_range_breakout_0_7_20_1_2_ls_eod20` | XAUUSD | 5m | long_short | -3.5% | $-348 | -2.4% | 13.7% | -0.16 | -0.22 | 357 | 43.1% | 0.97 | +8.4% |
| `alpha_10407_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 5m | short_only | +25.0% | $+2,501 | +16.3% | 9.9% | 1.26 | 2.23 | 150 | 52.0% | 1.42 | +8.4% |
| `alpha_10414_ethusdt_15m_prev_day_hl_intraday_0_22_sweep_fade_10` | ETHUSDT | 15m | long_only | -30.4% | $-3,036 | -13.7% | 39.9% | -0.83 | -1.03 | 331 | 48.3% | 0.81 | -47.4% |
| `alpha_10426_ethusdt_5m_asia_range_breakout_0_6_18_0_8_ls_eod18` | ETHUSDT | 5m | long_short | +0.3% | $+31 | +0.2% | 6.8% | 0.07 | 0.17 | 58 | 31.0% | 1.04 | -38.7% |
| `alpha_10436_ethusdt_15m_asia_range_breakout_0_6_18_1_2_lo_eod18` | ETHUSDT | 15m | long_only | -4.4% | $-440 | -1.8% | 18.6% | -0.15 | -0.24 | 113 | 40.7% | 0.93 | -47.4% |
| `alpha_10472_ethusdt_5m_comp_daily_anch_prev_day_h_agree_lo_eod21` | ETHUSDT | 5m | long_only | -4.0% | $-396 | -2.7% | 6.5% | -0.67 | -0.88 | 43 | 34.9% | 0.72 | -38.7% |
| `alpha_10484_ethusdt_5m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 5m | long_only | +8.4% | $+841 | +5.6% | 3.6% | 0.70 | 2.45 | 44 | 47.7% | 1.83 | -38.7% |
| `alpha_10510_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0` | NASDAQ | 15m | long_short | -5.2% | $-520 | -7.1% | 8.0% | -2.10 | -2.59 | 125 | 41.6% | 0.63 | +15.6% |
| `alpha_10512_nasdaq_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 5m | long_only | +10.0% | $+998 | +14.1% | 7.9% | 1.12 | 1.72 | 90 | 46.7% | 1.33 | +15.5% |
| `alpha_10525_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | short_only | -3.2% | $-317 | -4.4% | 7.7% | -0.53 | -0.80 | 102 | 44.1% | 0.88 | +15.4% |
| `alpha_10547_nasdaq_1h_gp_ema20_min2_min2_ret_8_vo_0_3_ls` | NASDAQ | 1h | long_short | -13.2% | $-1,319 | -17.8% | 15.4% | -0.88 | -1.39 | 74 | 37.8% | 0.73 | +15.4% |
| `alpha_10577_gsr_1h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48` | GSR | 1h | long_only | -44.8% | $-448 | -13.8% | 61.2% | -0.29 | -0.41 | 241 | 48.5% | 0.82 | +13.2% |
| `alpha_10583_gsr_1h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 1h | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -1.14 | -1.25 | 476 | 48.5% | 0.59 | +13.2% |
| `alpha_10593_gsr_30m_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 30m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.25 | -1.34 | 383 | 51.2% | 0.45 | +12.4% |
| `alpha_10601_gsr_4h_damped_oscillator_reversion_ols_24_14_1_0_1_5` | GSR | 4h | short_only | -23.3% | $-233 | -6.4% | 64.5% | 0.04 | 0.07 | 128 | 49.2% | 0.84 | +13.8% |
| `alpha_10611_gsr_4h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_120_hw` | GSR | 4h | short_only | -19.6% | $-196 | -5.3% | 72.6% | 0.12 | 0.19 | 46 | 54.4% | 0.84 | +13.8% |
| `alpha_10612_gsr_30m_daily_anchored_vwap_ols_0_7_21_2_1_0_2_6_18` | GSR | 30m | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -1.29 | -1.39 | 762 | 42.3% | 0.61 | +12.4% |
| `alpha_10616_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0` | GSR | 30m | short_only | +5.7% | $+57 | +1.4% | 43.0% | 0.17 | 0.26 | 209 | 45.5% | 1.05 | +12.4% |
| `alpha_10619_gsr_30m_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 30m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.14 | -1.27 | 372 | 50.5% | 0.45 | +12.4% |
| `alpha_10623_gsr_4h_gsr_ou_halflife_dn_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -0.90 | -0.93 | 52 | 55.8% | 0.50 | +13.8% |
| `alpha_10628_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0` | GSR | 30m | short_only | +12.9% | $+129 | +3.1% | 40.0% | 0.26 | 0.44 | 265 | 45.3% | 1.11 | +12.4% |
| `alpha_10630_xauusd_4h_kalman_efficiency_trend_18_8_0_55_3_30_lo` | XAUUSD | 4h | long_only | +29.2% | $+2,921 | +5.3% | 25.3% | 0.46 | 0.64 | 97 | 36.1% | 1.44 | +99.0% |
| `alpha_10640_xauusd_30m_asymmetric_semivariance_24_0_42_momentum` | XAUUSD | 30m | short_only | -38.6% | $-3,855 | -14.9% | 46.0% | -1.07 | -1.72 | 650 | 31.2% | 0.75 | +78.1% |
| `alpha_10645_xauusd_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | XAUUSD | 15m | long_short | +16.1% | $+1,608 | +6.2% | 19.5% | 0.51 | 0.76 | 785 | 45.9% | 1.09 | +54.1% |
| `alpha_10648_xauusd_4h_vwap_volume_dislocation_48_2_3_1_7_thrust` | XAUUSD | 4h | short_only | -0.4% | $-42 | -0.1% | 7.6% | -0.01 | -0.01 | 47 | 44.7% | 0.99 | +99.0% |
| `alpha_10649_xauusd_30m_gp_ema20_min2_sub_ret_32_wi_0_45_so_eod21` | XAUUSD | 30m | short_only | -0.1% | $-14 | -0.0% | 9.1% | 0.03 | 0.04 | 219 | 42.5% | 1.01 | +78.1% |
| `alpha_10653_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 5m | long_only | -4.9% | $-486 | -3.3% | 16.3% | -0.23 | -0.30 | 179 | 51.4% | 0.94 | +8.4% |
| `alpha_10655_xauusd_15m_comp_intraday_c_prev_day_h_agree_so_eod21` | XAUUSD | 15m | short_only | -11.4% | $-1,143 | -4.8% | 14.2% | -1.74 | -2.37 | 222 | 34.2% | 0.58 | +54.1% |
| `alpha_10659_xauusd_30m_gp_ema20_min2_max2_ret_8_wi_0_35_so_eod20` | XAUUSD | 30m | short_only | -24.6% | $-2,460 | -9.0% | 31.5% | -0.73 | -1.12 | 608 | 35.9% | 0.85 | +78.1% |
| `alpha_10664_xauusd_30m_comp_hurst_vari_vwap_volum_filter_lo` | XAUUSD | 30m | long_only | -0.1% | $-11 | -0.0% | 8.0% | 0.01 | 0.02 | 294 | 38.1% | 1.00 | +78.1% |
| `alpha_10667_xauusd_15m_gp_ema20_min2_sub_ret_8_wic_0_35_so_eod20` | XAUUSD | 15m | short_only | -20.4% | $-2,038 | -8.8% | 31.5% | -0.57 | -1.04 | 770 | 29.1% | 0.90 | +54.1% |
| `alpha_10676_ethusdt_30m_comp_daily_anch_intraday_s_filter_so_eod` | ETHUSDT | 30m | short_only | +37.0% | $+3,695 | +11.0% | 20.1% | 0.58 | 1.14 | 575 | 35.5% | 1.13 | -29.2% |
| `alpha_10680_ethusdt_15m_asia_range_breakout_0_6_18_0_0_ls_eod18` | ETHUSDT | 15m | long_short | +67.5% | $+6,750 | +23.3% | 31.9% | 0.72 | 1.14 | 824 | 46.1% | 1.12 | -47.4% |
| `alpha_10740_ethusdt_15m_asia_range_breakout_0_6_18_0_8_ls_eod18` | ETHUSDT | 15m | long_short | +3.8% | $+384 | +1.5% | 8.9% | 0.26 | 0.67 | 66 | 39.4% | 1.21 | -47.4% |
| `alpha_10751_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | short_only | -11.1% | $-1,111 | -15.0% | 13.2% | -1.67 | -2.32 | 90 | 33.3% | 0.67 | +15.4% |
| `alpha_10761_nasdaq_1h_gp_ema20_min2_eff_8_sub_vol_0_3_ls` | NASDAQ | 1h | long_short | -3.8% | $-382 | -5.2% | 11.3% | -0.26 | -0.43 | 78 | 41.0% | 0.92 | +15.4% |
| `alpha_10764_nasdaq_15m_asia_range_breakout_0_6_18_1_8_ls_eod18` | NASDAQ | 15m | long_short | -19.3% | $-1,935 | -25.7% | 23.9% | -1.70 | -2.24 | 238 | 38.2% | 0.77 | +15.6% |
| `alpha_10792_nasdaq_30m_gp_ema20_min2_min2_ret_4_wi_0_3_ls_eod22` | NASDAQ | 30m | long_short | -32.3% | $-3,225 | -41.7% | 33.7% | -2.40 | -3.59 | 334 | 26.9% | 0.71 | +15.4% |
| `alpha_10796_nasdaq_5m_intraday_orb_7_0_30_19_0_15_1_5_breakout_1` | NASDAQ | 5m | long_only | -15.7% | $-1,569 | -21.0% | 24.5% | -2.06 | -3.76 | 229 | 24.0% | 0.73 | +15.5% |
| `alpha_10801_nasdaq_1h_gp_ema20_min2_add_fundz_42_0_3_ls` | NASDAQ | 1h | long_short | -14.8% | $-1,479 | -19.9% | 17.4% | -1.62 | -2.37 | 60 | 40.0% | 0.62 | +15.4% |
| `alpha_10834_gsr_15m_gp_ema20_min2_ret_4_sub_ret_0_3_dn_lo_eod22` | GSR | 15m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.35 | -1.35 | 69 | 8.7% | 0.07 | -0.3% |
| `alpha_10835_gsr_4h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40` | GSR | 4h | long_only | +27.3% | $+273 | +6.2% | 58.8% | 0.35 | 0.52 | 72 | 66.7% | 1.18 | +13.8% |
| `alpha_10843_gsr_4h_damped_oscillator_reversion_ols_36_14_1_0_1_8` | GSR | 4h | long_only | +36.8% | $+368 | +8.2% | 41.7% | 0.43 | 0.63 | 117 | 61.5% | 1.24 | +13.8% |
| `alpha_10855_gsr_4h_gsr_ou_halflife_dn_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -0.33 | -0.49 | 95 | 52.6% | 0.65 | +13.8% |
| `alpha_10862_gsr_15m_gp_ema20_min2_sub_wick_4_re_0_35_ols_ls_eod2` | GSR | 15m | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -0.88 | -1.20 | 463 | 41.7% | 0.65 | -0.3% |
| `alpha_10864_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0` | GSR | 30m | short_only | +28.7% | $+287 | +6.5% | 28.7% | 0.45 | 0.76 | 209 | 49.3% | 1.30 | +12.4% |
| `alpha_10871_gsr_4h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_120_h` | GSR | 4h | short_only | -0.4% | $-4 | -0.1% | 61.4% | 0.21 | 0.33 | 46 | 45.6% | 1.00 | +13.8% |
| `alpha_10876_gsr_30m_daily_anchored_vwap_dn_0_7_21_2_1_0_2_6_18_m` | GSR | 30m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.02 | -1.16 | 186 | 39.8% | 0.31 | +12.4% |
| `alpha_10885_gsr_4h_gsr_ratio_trend_dn_8_32_16_0_18_0_0_hw32_lo` | GSR | 4h | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.09 | -1.19 | 56 | 28.6% | 0.49 | +13.8% |
| `alpha_10887_gsr_4h_gsr_ou_halflife_ols_48_1_9_0_2_2_0_45_0_hw48` | GSR | 4h | long_short | +21.9% | $+219 | +5.1% | 42.5% | 0.32 | 0.48 | 119 | 47.9% | 1.12 | +13.8% |
| `alpha_10889_xauusd_4h_kalman_efficiency_trend_28_3_0_25_3_30_lo` | XAUUSD | 4h | long_only | +36.4% | $+3,639 | +6.4% | 14.8% | 0.58 | 0.86 | 81 | 40.7% | 1.65 | +99.0% |
| `alpha_10894_xauusd_15m_asia_range_breakout_0_6_18_0_0_lo_eod18` | XAUUSD | 15m | long_only | -9.1% | $-911 | -3.8% | 15.7% | -0.36 | -0.46 | 481 | 46.6% | 0.93 | +54.1% |
| `alpha_10896_xauusd_30m_gp_ema20_min2_sub_ret_32_wi_0_35_so_eod20` | XAUUSD | 30m | short_only | +0.8% | $+82 | +0.3% | 13.3% | 0.08 | 0.14 | 410 | 38.5% | 1.02 | +78.1% |
| `alpha_10900_xauusd_15m_prev_day_hl_intraday_13_21_sweep_fade_10` | XAUUSD | 15m | short_only | +1.5% | $+147 | +0.6% | 8.3% | 0.19 | 0.28 | 216 | 50.0% | 1.06 | +54.1% |
| `alpha_10906_xauusd_5m_session_gated_reversal_13_20_8_22_0_78_0_5` | XAUUSD | 5m | long_only | -15.3% | $-1,530 | -10.6% | 18.7% | -1.71 | -1.98 | 531 | 43.5% | 0.70 | +8.4% |
| `alpha_10911_xauusd_30m_kalman_efficiency_trend_18_5_0_25_3_30_ls` | XAUUSD | 30m | long_short | -14.4% | $-1,442 | -5.0% | 33.2% | -0.14 | -0.21 | 818 | 32.9% | 0.97 | +78.1% |
| `alpha_10926_xauusd_30m_gp_ema20_min2_gt10_wick_4_w_0_35_so_eod20` | XAUUSD | 30m | short_only | -16.6% | $-1,657 | -5.8% | 17.9% | -1.98 | -2.32 | 139 | 36.7% | 0.43 | +78.1% |
| `alpha_10927_xauusd_30m_asymmetric_semivariance_36_0_32_momentum` | XAUUSD | 30m | short_only | -36.0% | $-3,596 | -13.8% | 45.6% | -0.91 | -1.48 | 526 | 30.2% | 0.77 | +78.1% |
| `alpha_10928_xauusd_15m_asia_range_breakout_0_6_18_0_8_ls_eod18` | XAUUSD | 15m | long_short | -4.4% | $-440 | -1.8% | 27.2% | -0.18 | -0.27 | 475 | 41.5% | 0.96 | +54.1% |
| `alpha_10929_xauusd_1h_kalman_efficiency_trend_28_3_0_25_3_30_ls` | XAUUSD | 1h | long_short | -5.1% | $-514 | -1.3% | 30.3% | 0.01 | 0.01 | 362 | 35.9% | 1.00 | +100.7% |
| `alpha_10936_ethusdt_30m_comp_kalman_eff_prev_day_h_agree_ls_eod2` | ETHUSDT | 30m | long_short | -6.7% | $-671 | -2.3% | 13.3% | -0.41 | -0.53 | 64 | 40.6% | 0.77 | -29.2% |
| `alpha_10994_ethusdt_15m_session_gated_reversal_7_13_14_28_0_72_0` | ETHUSDT | 15m | short_only | +6.8% | $+678 | +2.7% | 10.4% | 0.45 | 0.60 | 176 | 57.4% | 1.16 | -47.4% |
| `alpha_11012_nasdaq_15m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 15m | short_only | +4.3% | $+427 | +6.0% | 8.7% | 0.52 | 0.95 | 78 | 41.0% | 1.16 | +15.6% |
| `alpha_11021_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | long_only | -9.9% | $-994 | -13.5% | 13.4% | -2.54 | -3.42 | 109 | 31.2% | 0.56 | +15.4% |
| `alpha_11026_nasdaq_15m_asia_range_breakout_0_7_17_0_0_ls_eod17` | NASDAQ | 15m | long_short | -24.1% | $-2,410 | -31.7% | 29.4% | -2.30 | -2.88 | 232 | 38.4% | 0.69 | +15.6% |
| `alpha_11045_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus` | NASDAQ | 30m | long_only | -7.3% | $-727 | -9.9% | 12.6% | -1.23 | -1.98 | 99 | 30.3% | 0.74 | +15.4% |
| `alpha_11052_nasdaq_5m_asia_range_breakout_0_6_18_0_0_ls_eod18` | NASDAQ | 5m | long_short | -18.9% | $-1,889 | -25.1% | 23.0% | -1.59 | -2.14 | 249 | 39.4% | 0.79 | +15.5% |
| `alpha_11058_nasdaq_5m_intraday_orb_7_0_30_19_0_0_1_0_breakout_1` | NASDAQ | 5m | long_only | -18.0% | $-1,798 | -24.0% | 26.6% | -2.42 | -4.43 | 234 | 22.6% | 0.68 | +15.5% |
| `alpha_11059_nasdaq_1h_gp_ema20_min2_fundz_21_neg_0_3_ls` | NASDAQ | 1h | long_short | -17.3% | $-1,735 | -23.2% | 25.3% | -1.26 | -1.98 | 54 | 29.6% | 0.62 | +15.4% |
| `alpha_11060_nasdaq_15m_prev_day_hl_intraday_7_21_breakout_16_2_s` | NASDAQ | 15m | short_only | -9.4% | $-941 | -12.8% | 14.0% | -1.46 | -1.97 | 111 | 36.9% | 0.74 | +15.6% |
| `alpha_11069_nasdaq_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -9.2% | $-922 | -12.5% | 11.7% | -2.99 | -3.66 | 66 | 28.8% | 0.45 | +15.4% |
| `alpha_11091_gsr_4h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +65.0% | $+650 | +13.3% | 32.1% | 0.68 | 1.10 | 71 | 59.1% | 1.59 | +13.8% |
| `alpha_11103_gsr_1h_damped_oscillator_reversion_vp_24_14_1_0_1_5` | GSR | 1h | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.44 | -1.52 | 254 | 47.2% | 0.39 | +13.2% |
| `alpha_11111_gsr_4h_damped_oscillator_reversion_ols_36_14_1_0_1_8` | GSR | 4h | short_only | +12.5% | $+125 | +3.0% | 47.2% | 0.25 | 0.40 | 118 | 50.0% | 1.10 | +13.8% |
| `alpha_11120_gsr_30m_gsr_ou_halflife_vp_60_2_1_0_2_2_0_45_0_24_hw` | GSR | 30m | short_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.28 | -1.31 | 330 | 37.3% | 0.51 | +12.4% |
| `alpha_11139_gsr_1h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 1h | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | 0.02 | 0.04 | 399 | 52.6% | 0.56 | +13.2% |
| `alpha_11154_gsr_30m_gsr_ou_halflife_ols_60_2_1_0_2_2_0_45_0_24_h` | GSR | 30m | short_only | -48.7% | $-487 | -15.4% | 72.1% | -0.38 | -0.54 | 447 | 43.0% | 0.80 | +12.4% |
| `alpha_11168_gsr_15m_gsr_zscore_reversion_dn_36_1_8_0_2_16_12_20` | GSR | 15m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.81 | -1.83 | 153 | 43.1% | 0.29 | -0.3% |
| `alpha_11169_gsr_1h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 1h | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.10 | -1.19 | 257 | 51.8% | 0.44 | +13.2% |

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

- `alpha_10114_gsr_1d_donchian_breakout_vp_35_14_hw60_ls`: เหตุผล `TRADES_LT_30`
- `alpha_10088_gsr_1d_donchian_breakout_vp_20_8_hw60_ls`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_10835_gsr_4h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_10320_gsr_4h_damped_oscillator_reversion_ols_24_14_1_0_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_10871_gsr_4h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_120_h`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE`
- `alpha_10360_gsr_4h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE`
- `alpha_10611_gsr_4h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_120_hw`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE`
- `alpha_10366_gsr_4h_damped_oscillator_reversion_vp_24_14_1_0_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE`
- `alpha_10098_gsr_30m_gp_ema20_min2_neg_volr_8_32_0_5_dn_so`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE`
- `alpha_10080_gsr_4h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE`
- `alpha_10601_gsr_4h_damped_oscillator_reversion_ols_24_14_1_0_1_5`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE`
- `alpha_10649_xauusd_30m_gp_ema20_min2_sub_ret_32_wi_0_45_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_11139_gsr_1h_damped_oscillator_reversion_vp_36_14_1_0_1_8`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE`
- `alpha_10664_xauusd_30m_comp_hurst_vari_vwap_volum_filter_lo`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_10929_xauusd_1h_kalman_efficiency_trend_28_3_0_25_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_10381_xauusd_30m_gp_ema20_min2_ret_32_sub_re_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10648_xauusd_4h_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10377_xauusd_15m_asia_range_breakout_0_7_20_1_8_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9925_ethusdt_15m_asia_range_breakout_0_7_20_1_8_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9897_xauusd_4h_vwap_volume_dislocation_48_2_0_1_45_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10141_xauusd_30m_gp_ema20_min2_ret_16_tanh_r_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10248_nasdaq_5m_asia_range_breakout_0_6_18_0_0_lo_eod18`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10911_xauusd_30m_kalman_efficiency_trend_18_5_0_25_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10436_ethusdt_15m_asia_range_breakout_0_6_18_1_2_lo_eod18`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10401_xauusd_5m_asia_range_breakout_0_7_20_1_2_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9891_xauusd_1h_kalman_efficiency_trend_18_5_0_4_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10017_nasdaq_30m_gp_ema20_min2_mul_volr_12_4_0_45_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9904_ethusdt_15m_kalman_efficiency_trend_28_3_0_25_3_30_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10928_xauusd_15m_asia_range_breakout_0_6_18_0_8_ls_eod18`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10046_nasdaq_1h_gp_ema20_min2_add_ret_8_vsu_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10270_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_5`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9932_ethusdt_15m_kalman_efficiency_trend_28_3_0_4_3_30_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10653_xauusd_5m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9862_xauusd_15m_asia_range_breakout_0_7_20_1_2_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10124_xauusd_1h_kalman_efficiency_trend_18_5_0_55_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10374_xauusd_4h_comp_hurst_vari_impulse_ef_agree_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10761_nasdaq_1h_gp_ema20_min2_eff_8_sub_vol_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9997_nasdaq_5m_asia_range_breakout_0_7_20_1_8_lo_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10129_xauusd_30m_gp_ema20_min2_eff_16_sub_re_0_45_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10347_gsr_30m_session_gated_reversal_dn_7_20_12_28_0_72_0`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10577_gsr_1h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10855_gsr_4h_gsr_ou_halflife_dn_48_1_6_0_15_2_0_30_0_hw48`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10894_xauusd_15m_asia_range_breakout_0_6_18_0_0_lo_eod18`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11154_gsr_30m_gsr_ou_halflife_ols_60_2_1_0_2_2_0_45_0_24_h`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10936_ethusdt_30m_comp_kalman_eff_prev_day_h_agree_ls_eod2`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10525_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10317_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0`: เหตุผล `MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10145_xauusd_5m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9961_ethusdt_5m_session_gated_reversal_7_13_14_28_0_72_0_5`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10667_xauusd_15m_gp_ema20_min2_sub_ret_8_wic_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9866_xauusd_30m_gp_ema20_min2_ema20_wick_4_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9898_xauusd_15m_asia_range_breakout_0_7_20_1_2_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10352_gsr_1h_damped_oscillator_reversion_dn_24_14_1_0_1_5`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10472_ethusdt_5m_comp_daily_anch_prev_day_h_agree_lo_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10137_xauusd_15m_comp_daily_anch_prev_day_h_agree_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10144_xauusd_30m_kalman_efficiency_trend_12_8_0_4_3_30_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10659_xauusd_30m_gp_ema20_min2_max2_ret_8_wi_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10081_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10414_ethusdt_15m_prev_day_hl_intraday_0_22_sweep_fade_10`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10862_gsr_15m_gp_ema20_min2_sub_wick_4_re_0_35_ols_ls_eod2`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10547_nasdaq_1h_gp_ema20_min2_min2_ret_8_vo_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10623_gsr_4h_gsr_ou_halflife_dn_48_1_6_0_15_2_0_30_0_hw48`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10927_xauusd_30m_asymmetric_semivariance_36_0_32_momentum`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9951_ethusdt_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10876_gsr_30m_daily_anchored_vwap_dn_0_7_21_2_1_0_2_6_18_m`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10640_xauusd_30m_asymmetric_semivariance_24_0_42_momentum`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9860_xauusd_5m_overnight_gap_intraday_20_7_20_0_5_4_5_16_f`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10885_gsr_4h_gsr_ratio_trend_dn_8_32_16_0_18_0_0_hw32_lo`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11169_gsr_1h_damped_oscillator_reversion_vp_36_14_1_0_1_8`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10103_gsr_30m_daily_anchored_vwap_ols_0_7_21_2_1_0_2_6_18`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10070_gsr_1h_gsr_zscore_reversion_ols_36_1_6_0_1_0_0_0_hw4`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10619_gsr_30m_damped_oscillator_reversion_vp_36_14_1_0_1_8`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10583_gsr_1h_damped_oscillator_reversion_ols_24_14_1_0_1_5`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10301_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10073_gsr_30m_session_gated_reversal_ols_7_20_12_28_0_72_0`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11045_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10593_gsr_30m_damped_oscillator_reversion_vp_24_14_1_0_1_5`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9937_ethusdt_5m_session_gated_reversal_7_13_10_25_0_75_0_5`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10335_gsr_30m_session_gated_reversal_dn_7_20_8_24_0_76_0_5`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11059_nasdaq_1h_gp_ema20_min2_fundz_21_neg_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11120_gsr_30m_gsr_ou_halflife_vp_60_2_1_0_2_2_0_45_0_24_hw`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10290_gsr_1h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10612_gsr_30m_daily_anchored_vwap_ols_0_7_21_2_1_0_2_6_18`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10285_nasdaq_15m_gp_ema20_add_max2_ret_32_vo_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10277_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10834_gsr_15m_gp_ema20_min2_ret_4_sub_ret_0_3_dn_lo_eod22`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11103_gsr_1h_damped_oscillator_reversion_vp_24_14_1_0_1_5`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11060_nasdaq_15m_prev_day_hl_intraday_7_21_breakout_16_2_s`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11052_nasdaq_5m_asia_range_breakout_0_6_18_0_0_ls_eod18`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10801_nasdaq_1h_gp_ema20_min2_add_fundz_42_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10007_nasdaq_15m_asia_range_breakout_0_6_18_0_0_ls_eod18`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10751_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10764_nasdaq_15m_asia_range_breakout_0_6_18_1_8_ls_eod18`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10906_xauusd_5m_session_gated_reversal_13_20_8_22_0_78_0_5`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10655_xauusd_15m_comp_intraday_c_prev_day_h_agree_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11168_gsr_15m_gsr_zscore_reversion_dn_36_1_8_0_2_16_12_20`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10257_nasdaq_1h_vwap_volume_dislocation_72_2_0_1_45_absorp`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10286_nasdaq_30m_gp_sub_ema20_wick_4_min2_gt_0_45_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10019_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_5`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10926_xauusd_30m_gp_ema20_min2_gt10_wick_4_w_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10796_nasdaq_5m_intraday_orb_7_0_30_19_0_15_1_5_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10510_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10240_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11026_nasdaq_15m_asia_range_breakout_0_7_17_0_0_ls_eod17`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10278_nasdaq_5m_intraday_orb_7_0_30_19_0_0_0_0_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10792_nasdaq_30m_gp_ema20_min2_min2_ret_4_wi_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11058_nasdaq_5m_intraday_orb_7_0_30_19_0_0_1_0_breakout_1`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9995_nasdaq_15m_session_gated_reversal_7_13_8_22_0_78_0_50`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11021_nasdaq_30m_vwap_volume_dislocation_72_2_0_1_45_thrus`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_10246_nasdaq_15m_session_gated_reversal_7_13_10_25_0_75_0`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_11069_nasdaq_30m_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9990_nasdaq_5m_asymmetric_semivariance_60_0_32_momentum_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`

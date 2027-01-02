# Alpha_mining — Alpha Mining Daily Summary (2027-01-02)

- **Generated (UTC):** `2027-01-02T13:47:50Z`
- **Models Tested Today:** `91` (`ETHUSDT`: 25, `GSR`: 17, `NASDAQ`: 9, `XAUUSD`: 40) | **Rounds:** `[1, 2, 3, 4]` | **Cumulative Trials (`N_trials`):** `17898`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=17898` trials = `0.233373`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2027-01-02 — 91 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_16773_xauusd_30m_kalman_efficiency_trend_40_3_0_55_3_30_lo` | XAUUSD | 30m | long_only | +9.6% | $+962 | +3.1% | 22.7% | 0.30 | 0.39 | 126 | 49.2% | 1.19 | +73.8% |
| `alpha_16782_xauusd_5m_intraday_orb_0_0_60_18_0_0_1_0_breakout_1` | XAUUSD | 5m | long_only | +16.4% | $+1,636 | +10.8% | 9.9% | 0.94 | 1.92 | 402 | 36.3% | 1.18 | +7.1% |
| `alpha_16783_xauusd_15m_kalman_efficiency_trend_28_3_0_55_3_30_lo` | XAUUSD | 15m | long_only | +22.4% | $+2,244 | +8.6% | 14.5% | 0.85 | 1.59 | 328 | 34.5% | 1.26 | +48.2% |
| `alpha_16792_xauusd_5m_comp_daily_anch_session_ga_dip_in_lo_eod21` | XAUUSD | 5m | long_only | +11.1% | $+1,113 | +7.4% | 7.7% | 0.90 | 1.71 | 332 | 38.2% | 1.26 | +7.1% |
| `alpha_16795_xauusd_1h_kalman_efficiency_trend_28_5_0_55_3_30_ls` | XAUUSD | 1h | long_short | +8.8% | $+884 | +2.1% | 24.9% | 0.21 | 0.30 | 276 | 39.9% | 1.09 | +94.9% |
| `alpha_16796_xauusd_30m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 30m | short_only | +14.0% | $+1,403 | +4.5% | 6.5% | 0.68 | 1.06 | 75 | 60.0% | 1.46 | +73.8% |
| `alpha_16826_xauusd_5m_asia_range_breakout_0_6_18_1_8_ls_eod18` | XAUUSD | 5m | long_short | +30.5% | $+3,053 | +19.8% | 8.6% | 1.36 | 2.19 | 451 | 49.2% | 1.27 | +7.1% |
| `alpha_16831_xauusd_30m_kalman_efficiency_trend_40_5_0_25_3_30_lo` | XAUUSD | 30m | long_only | +5.3% | $+529 | +1.7% | 26.1% | 0.19 | 0.26 | 259 | 37.5% | 1.08 | +73.8% |
| `alpha_16835_xauusd_5m_gp_ema20_add_sub_ret_8_ret_0_5_lo` | XAUUSD | 5m | long_only | +1.7% | $+172 | +1.2% | 4.4% | 0.35 | 0.52 | 52 | 48.1% | 1.21 | +7.1% |
| `alpha_16839_xauusd_1h_kalman_efficiency_trend_28_8_0_25_3_30_ls` | XAUUSD | 1h | long_short | +34.8% | $+3,477 | +7.8% | 25.6% | 0.49 | 0.71 | 420 | 38.1% | 1.18 | +94.9% |
| `alpha_16853_ethusdt_1h_gp_ema20_add_min2_ret_32_vs_0_3_ls` | ETHUSDT | 1h | long_short | +10.8% | $+1,083 | +2.6% | 37.9% | 0.24 | 0.38 | 263 | 38.8% | 1.09 | +31.6% |
| `alpha_16858_ethusdt_30m_overnight_gap_intraday_20_13_21_0_3_4_5` | ETHUSDT | 30m | long_short | +1.5% | $+148 | +0.5% | 48.4% | 0.20 | 0.30 | 755 | 45.4% | 1.04 | -32.1% |
| `alpha_16860_ethusdt_15m_intraday_orb_7_0_60_20_0_0_1_0_retest_1` | ETHUSDT | 15m | short_only | +50.2% | $+5,021 | +18.0% | 31.7% | 0.80 | 1.56 | 484 | 39.9% | 1.17 | -54.1% |
| `alpha_16866_ethusdt_15m_asia_range_breakout_0_8_20_0_0_so_eod20` | ETHUSDT | 15m | short_only | +60.1% | $+6,014 | +21.1% | 27.4% | 0.78 | 1.22 | 451 | 46.3% | 1.18 | -54.1% |
| `alpha_16880_ethusdt_5m_asia_range_breakout_0_8_20_0_8_lo_eod20` | ETHUSDT | 5m | long_only | +7.4% | $+735 | +4.9% | 4.0% | 0.69 | 2.26 | 36 | 50.0% | 1.92 | -45.8% |
| `alpha_16912_ethusdt_30m_overnight_gap_intraday_20_13_21_0_5_4_5` | ETHUSDT | 30m | long_short | +13.7% | $+1,366 | +4.3% | 47.6% | 0.30 | 0.45 | 680 | 45.1% | 1.06 | -32.1% |
| `alpha_16927_nasdaq_30m_gp_ema20_add_max2_ret_32_re_0_5_lo` | NASDAQ | 30m | long_only | +9.4% | $+936 | +12.9% | 5.1% | 1.53 | 3.05 | 34 | 50.0% | 2.19 | +12.6% |
| `alpha_16938_nasdaq_30m_overnight_gap_intraday_20_13_21_0_8_4_5_2` | NASDAQ | 30m | long_only | +4.6% | $+461 | +6.3% | 5.1% | 0.86 | 1.37 | 37 | 59.5% | 1.38 | +12.6% |
| `alpha_16971_nasdaq_30m_gp_tanh_max2_ema20_volr_8_3_0_5_lo` | NASDAQ | 30m | long_only | +2.9% | $+286 | +3.9% | 4.8% | 0.47 | 0.76 | 53 | 47.2% | 1.20 | +12.6% |
| `alpha_16986_nasdaq_30m_overnight_gap_intraday_20_13_21_0_8_4_5_2` | NASDAQ | 30m | long_short | +12.4% | $+1,241 | +17.1% | 5.1% | 1.29 | 2.46 | 73 | 50.7% | 1.47 | +12.6% |
| `alpha_17001_xauusd_30m_kalman_efficiency_trend_40_5_0_4_3_30_lo` | XAUUSD | 30m | long_only | +9.8% | $+978 | +3.1% | 25.0% | 0.28 | 0.39 | 205 | 42.0% | 1.13 | +73.8% |
| `alpha_17007_xauusd_1d_gp_ema20_add_ema8_ret_32_ne_0_3_ls` | XAUUSD | 1d | long_short | +71.7% | $+7,169 | +9.4% | 19.1% | 0.82 | 1.22 | 30 | 63.3% | 2.36 | +81.3% |
| `alpha_17023_xauusd_1h_kalman_efficiency_trend_28_8_0_4_3_30_ls` | XAUUSD | 1h | long_short | +31.0% | $+3,104 | +7.0% | 25.2% | 0.47 | 0.68 | 357 | 38.1% | 1.19 | +94.9% |
| `alpha_17026_xauusd_5m_intraday_orb_0_0_60_18_0_0_0_0_retest_1_lo` | XAUUSD | 5m | long_only | +21.7% | $+2,167 | +14.2% | 10.4% | 1.13 | 2.17 | 399 | 39.6% | 1.22 | +7.1% |
| `alpha_17043_xauusd_15m_kalman_efficiency_trend_28_5_0_4_3_30_lo` | XAUUSD | 15m | long_only | +15.4% | $+1,538 | +6.0% | 23.5% | 0.51 | 0.91 | 478 | 33.7% | 1.12 | +48.2% |
| `alpha_17048_xauusd_30m_gp_ema20_min2_gt05_ret_32_s_0_5_lo_eod0` | XAUUSD | 30m | long_only | +14.8% | $+1,478 | +4.7% | 4.8% | 1.09 | 2.35 | 88 | 50.0% | 1.85 | +73.8% |
| `alpha_17049_xauusd_30m_gp_ema20_min2_gt05_volr_8_3_0_3_ls` | XAUUSD | 30m | long_short | +0.7% | $+69 | +0.2% | 7.0% | 0.07 | 0.10 | 42 | 52.4% | 1.06 | +73.8% |
| `alpha_17050_xauusd_5m_asia_range_breakout_0_7_17_0_0_ls_eod17` | XAUUSD | 5m | long_short | +7.4% | $+744 | +5.0% | 8.9% | 0.41 | 0.58 | 457 | 48.6% | 1.07 | +7.1% |
| `alpha_17055_xauusd_30m_kalman_efficiency_trend_40_5_0_55_3_30_lo` | XAUUSD | 30m | long_only | +2.5% | $+249 | +0.8% | 25.9% | 0.13 | 0.17 | 171 | 41.5% | 1.06 | +73.8% |
| `alpha_17067_xauusd_1h_kalman_efficiency_trend_28_8_0_55_3_30_ls` | XAUUSD | 1h | long_short | +5.6% | $+558 | +1.4% | 27.2% | 0.17 | 0.23 | 318 | 38.4% | 1.06 | +94.9% |
| `alpha_17081_ethusdt_1h_gp_ema20_max2_gt05_volr_8_3_0_3_ls` | ETHUSDT | 1h | long_short | +46.2% | $+4,618 | +10.0% | 32.5% | 0.54 | 0.79 | 89 | 57.3% | 1.38 | +31.6% |
| `alpha_17086_ethusdt_30m_overnight_gap_intraday_20_13_21_0_8_4_5` | ETHUSDT | 30m | long_short | +54.9% | $+5,493 | +15.7% | 44.0% | 0.61 | 0.96 | 566 | 45.4% | 1.14 | -32.1% |
| `alpha_17089_ethusdt_15m_gp_ema20_add_max2_ret_4_vol_0_35_so` | ETHUSDT | 15m | short_only | +6.9% | $+687 | +2.7% | 10.3% | 0.33 | 0.62 | 74 | 39.2% | 1.18 | -54.1% |
| `alpha_17092_ethusdt_15m_asia_range_breakout_0_8_20_1_2_ls_eod20` | ETHUSDT | 15m | long_short | +9.7% | $+966 | +3.8% | 16.5% | 0.39 | 0.77 | 121 | 43.8% | 1.19 | -54.1% |
| `alpha_17098_ethusdt_15m_overnight_gap_intraday_6_13_21_0_8_4_5_2` | ETHUSDT | 15m | long_short | +9.6% | $+965 | +3.8% | 36.3% | 0.28 | 0.42 | 497 | 48.1% | 1.06 | -54.1% |
| `alpha_17118_ethusdt_5m_asia_range_breakout_0_8_20_1_2_lo_eod20` | ETHUSDT | 5m | long_only | +9.2% | $+921 | +6.1% | 10.8% | 0.59 | 1.15 | 75 | 48.0% | 1.33 | -45.8% |
| `alpha_17134_ethusdt_30m_asia_range_breakout_0_7_17_1_2_ls_eod17` | ETHUSDT | 30m | long_short | +12.1% | $+1,213 | +3.9% | 14.4% | 0.38 | 0.70 | 168 | 44.0% | 1.18 | -32.1% |
| `alpha_17190_nasdaq_30m_overnight_gap_intraday_6_13_21_0_3_4_5_0` | NASDAQ | 30m | long_only | +9.2% | $+923 | +12.7% | 4.9% | 1.46 | 1.96 | 76 | 63.2% | 1.45 | +12.6% |
| `alpha_17247_gsr_1h_gsr_ou_halflife_ols_ddt_pyr3_240_1_9_0_2_6_0` | GSR | 1h | long_short | +5.9% | $+474 | +1.5% | 2.0% | 0.89 | 1.60 | 284 | 38.4% | 1.72 | +14.3% |
| `alpha_17253_gsr_4h_gsr_squeeze_breakout_dn_cvd_20_2_0_1_5_4_12_2` | GSR | 4h | long_short | +2.3% | $+183 | +0.6% | 2.8% | 0.27 | 0.51 | 45 | 37.8% | 1.30 | +15.1% |
| `alpha_17257_gsr_1h_gsr_nuclear_decay_cascade_atr_cvd_pyr3_240_48` | GSR | 1h | short_only | +2.5% | $+199 | +0.6% | 2.2% | 0.54 | 1.04 | 154 | 45.5% | 1.54 | +14.3% |
| `alpha_17267_gsr_4h_damped_oscillator_reversion_tls_24_14_1_0_1_5` | GSR | 4h | long_only | +1.7% | $+137 | +0.4% | 6.0% | 0.16 | 0.21 | 124 | 58.1% | 1.09 | +15.1% |
| `alpha_17279_gsr_1h_gsr_nuclear_decay_cascade_ols_ddt_pyr3_240_48` | GSR | 1h | long_only | +1.1% | $+88 | +0.3% | 3.1% | 0.26 | 0.41 | 200 | 37.0% | 1.20 | +14.3% |
| `alpha_17287_gsr_4h_gsr_ou_halflife_kf_72_1_6_0_15_2_0_30_0_hw72` | GSR | 4h | short_only | +2.3% | $+184 | +0.6% | 4.3% | 0.23 | 0.33 | 45 | 46.7% | 1.21 | +15.1% |
| `alpha_17302_xauusd_30m_kalman_efficiency_trend_40_8_0_25_3_30_lo` | XAUUSD | 30m | long_only | +0.4% | $+41 | +0.1% | 24.3% | 0.09 | 0.12 | 278 | 36.7% | 1.03 | +73.4% |
| `alpha_17310_xauusd_15m_kalman_efficiency_trend_28_5_0_55_3_30_lo` | XAUUSD | 15m | long_only | +18.6% | $+1,865 | +7.2% | 20.6% | 0.65 | 1.21 | 407 | 34.4% | 1.17 | +47.8% |
| `alpha_17314_xauusd_30m_comp_hurst_vari_vwap_volum_dip_in_lo` | XAUUSD | 30m | long_only | +1.8% | $+175 | +0.6% | 22.9% | 0.11 | 0.15 | 444 | 60.8% | 1.03 | +73.4% |
| `alpha_17321_xauusd_5m_comp_daily_anch_session_ga_dip_in_ls_eod21` | XAUUSD | 5m | long_short | +11.3% | $+1,129 | +7.5% | 10.5% | 0.76 | 1.28 | 587 | 40.5% | 1.15 | +6.8% |
| `alpha_17327_xauusd_5m_intraday_orb_0_0_60_18_0_0_1_0_breakout_1` | XAUUSD | 5m | long_short | +41.6% | $+4,164 | +26.5% | 11.3% | 1.63 | 3.58 | 517 | 35.2% | 1.29 | +6.8% |
| `alpha_17337_xauusd_5m_asia_range_breakout_0_7_17_0_8_ls_eod17` | XAUUSD | 5m | long_short | +1.4% | $+136 | +0.9% | 8.9% | 0.17 | 0.25 | 231 | 45.0% | 1.04 | +6.8% |
| `alpha_17341_xauusd_15m_asia_range_breakout_0_6_18_1_2_so_eod18` | XAUUSD | 15m | short_only | +3.7% | $+373 | +1.5% | 20.8% | 0.23 | 0.39 | 352 | 40.9% | 1.06 | +47.8% |
| `alpha_17345_xauusd_15m_overnight_gap_intraday_6_13_21_0_8_4_5_24` | XAUUSD | 15m | long_short | +0.4% | $+39 | +0.2% | 9.4% | 0.06 | 0.09 | 142 | 42.2% | 1.02 | +47.8% |
| `alpha_17356_xauusd_30m_kalman_efficiency_trend_40_8_0_4_3_30_lo` | XAUUSD | 30m | long_only | +6.7% | $+669 | +2.2% | 22.9% | 0.22 | 0.30 | 235 | 37.5% | 1.09 | +73.4% |
| `alpha_17362_xauusd_1h_gp_ema20_max2_add_ret_8_wic_0_5_lo` | XAUUSD | 1h | long_only | +7.1% | $+709 | +1.7% | 9.4% | 0.39 | 0.55 | 41 | 56.1% | 1.45 | +94.4% |
| `alpha_17375_ethusdt_30m_asia_range_breakout_0_7_17_1_8_ls_eod17` | ETHUSDT | 30m | long_short | +16.4% | $+1,644 | +5.2% | 24.0% | 0.35 | 0.61 | 403 | 41.9% | 1.09 | -32.1% |
| `alpha_17387_ethusdt_15m_asia_range_breakout_0_8_20_1_8_ls_eod20` | ETHUSDT | 15m | long_short | +39.5% | $+3,947 | +14.5% | 22.1% | 0.72 | 1.30 | 289 | 44.3% | 1.23 | -54.1% |
| `alpha_17396_ethusdt_30m_gp_ema20_min2_mul_volr_6_24_0_45_so` | ETHUSDT | 30m | short_only | +25.1% | $+2,512 | +7.7% | 38.8% | 0.39 | 0.66 | 345 | 41.5% | 1.12 | -32.1% |
| `alpha_17400_ethusdt_1h_gp_ema20_min2_max2_ret_32_v_0_35_so` | ETHUSDT | 1h | short_only | +11.3% | $+1,128 | +2.7% | 31.7% | 0.23 | 0.37 | 132 | 35.6% | 1.12 | +31.6% |
| `alpha_17401_ethusdt_15m_overnight_gap_intraday_6_13_21_0_3_4_5_0` | ETHUSDT | 15m | short_only | +54.7% | $+5,469 | +19.4% | 36.2% | 0.70 | 1.07 | 417 | 48.0% | 1.18 | -54.1% |
| `alpha_17409_ethusdt_5m_asia_range_breakout_0_8_20_1_8_lo_eod20` | ETHUSDT | 5m | long_only | +9.4% | $+942 | +6.3% | 17.2% | 0.42 | 0.70 | 150 | 43.3% | 1.14 | -45.8% |
| `alpha_17433_ethusdt_15m_overnight_gap_intraday_6_13_21_0_5_4_5_1` | ETHUSDT | 15m | short_only | +7.4% | $+736 | +2.9% | 30.7% | 0.24 | 0.34 | 349 | 51.6% | 1.06 | -54.1% |
| `alpha_17436_ethusdt_1h_gp_ema20_min2_sub_ret_32_vo_0_35_so` | ETHUSDT | 1h | short_only | +34.7% | $+3,469 | +7.7% | 33.4% | 0.40 | 0.62 | 120 | 40.0% | 1.24 | +31.6% |
| `alpha_17491_nasdaq_5m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 5m | short_only | +3.4% | $+336 | +4.6% | 8.8% | 0.41 | 0.75 | 90 | 42.2% | 1.12 | +12.7% |
| `alpha_17509_nasdaq_30m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 30m | long_only | +6.8% | $+683 | +9.4% | 5.1% | 1.28 | 1.76 | 44 | 59.1% | 1.52 | +12.6% |
| `alpha_17536_gsr_1h_gp_ema20_add_ret_32_sub_vsu_0_3_mv_lo` | GSR | 1h | long_only | +1.9% | $+148 | +0.5% | 4.9% | 0.19 | 0.28 | 126 | 46.0% | 1.12 | +14.3% |
| `alpha_17544_gsr_1h_gsr_ou_halflife_ols_ddt_pyr3_240_1_7_0_15_6_0` | GSR | 1h | long_only | +2.8% | $+222 | +0.7% | 3.2% | 0.47 | 0.78 | 199 | 36.2% | 1.47 | +14.3% |
| `alpha_17552_gsr_4h_damped_oscillator_reversion_tls_36_14_1_0_1_8` | GSR | 4h | long_only | +3.5% | $+281 | +0.9% | 7.1% | 0.27 | 0.37 | 117 | 61.5% | 1.18 | +15.1% |
| `alpha_17554_gsr_4h_gsr_macro_percentile_grid_kf_cvd_eq3_240_0_15` | GSR | 4h | short_only | +0.1% | $+7 | +0.0% | 4.1% | 0.02 | 0.03 | 49 | 59.2% | 1.02 | +15.1% |
| `alpha_17578_gsr_4h_gsr_modern_math_manifold_ols_20_96_1_4_0_25_0` | GSR | 4h | long_short | +5.9% | $+474 | +1.5% | 7.5% | 0.31 | 0.48 | 59 | 64.4% | 1.32 | +15.1% |
| `alpha_17580_gsr_1h_gsr_ou_halflife_kf_vt_pyr3_240_1_7_0_15_6_0_1` | GSR | 1h | long_only | +2.4% | $+195 | +0.6% | 3.1% | 0.41 | 0.71 | 199 | 35.2% | 1.34 | +14.3% |
| `alpha_17599_xauusd_30m_kalman_efficiency_trend_40_8_0_55_3_30_lo` | XAUUSD | 30m | long_only | +5.5% | $+547 | +1.8% | 25.7% | 0.19 | 0.26 | 200 | 39.5% | 1.09 | +73.4% |
| `alpha_17602_xauusd_5m_intraday_orb_0_0_60_18_0_15_1_5_retest_1_l` | XAUUSD | 5m | long_only | +21.0% | $+2,102 | +13.8% | 9.3% | 1.17 | 2.20 | 363 | 39.9% | 1.24 | +6.8% |
| `alpha_17607_xauusd_15m_kalman_efficiency_trend_28_8_0_4_3_30_lo` | XAUUSD | 15m | long_only | +11.6% | $+1,160 | +4.6% | 28.8% | 0.40 | 0.69 | 512 | 32.0% | 1.09 | +47.8% |
| `alpha_17609_xauusd_1h_asymmetric_semivariance_60_0_42_momentum_s` | XAUUSD | 1h | short_only | +1.1% | $+109 | +0.3% | 19.3% | 0.08 | 0.13 | 133 | 37.6% | 1.04 | +94.4% |
| `alpha_17614_xauusd_5m_overnight_gap_intraday_6_13_21_0_8_4_5_24` | XAUUSD | 5m | long_only | +1.2% | $+116 | +0.8% | 3.5% | 0.29 | 0.42 | 56 | 57.1% | 1.13 | +6.8% |
| `alpha_17623_xauusd_5m_gp_ema20_add_gt05_volr_8_32_0_5_lo` | XAUUSD | 5m | long_only | +0.1% | $+5 | +0.0% | 3.5% | 0.03 | 0.05 | 45 | 40.0% | 1.01 | +6.8% |
| `alpha_17639_xauusd_15m_kalman_efficiency_trend_28_8_0_55_3_30_lo` | XAUUSD | 15m | long_only | +23.3% | $+2,334 | +8.9% | 23.9% | 0.73 | 1.29 | 442 | 35.1% | 1.18 | +47.8% |
| `alpha_17650_xauusd_30m_asia_range_breakout_0_6_18_1_8_ls_eod18` | XAUUSD | 30m | long_short | +5.5% | $+554 | +1.8% | 25.0% | 0.21 | 0.33 | 875 | 43.7% | 1.04 | +73.4% |
| `alpha_17655_xauusd_30m_kalman_efficiency_trend_18_5_0_4_3_30_ls` | XAUUSD | 30m | long_short | +5.2% | $+521 | +1.7% | 28.9% | 0.18 | 0.27 | 658 | 35.6% | 1.04 | +73.4% |
| `alpha_17658_xauusd_5m_intraday_orb_0_0_60_18_0_0_1_0_retest_1_lo` | XAUUSD | 5m | long_only | +26.2% | $+2,621 | +17.1% | 8.6% | 1.45 | 3.01 | 385 | 39.5% | 1.29 | +6.8% |
| `alpha_17671_ethusdt_30m_asia_range_breakout_0_8_20_0_8_ls_eod20` | ETHUSDT | 30m | long_short | +0.0% | $+2 | +0.0% | 11.8% | 0.02 | 0.05 | 54 | 42.6% | 1.02 | -34.2% |
| `alpha_17709_ethusdt_15m_overnight_gap_intraday_6_13_21_0_8_4_5_2` | ETHUSDT | 15m | short_only | +26.7% | $+2,672 | +10.1% | 27.9% | 0.51 | 0.77 | 268 | 50.4% | 1.15 | -55.5% |
| `alpha_17711_ethusdt_5m_asia_range_breakout_1_8_21_1_2_ls_eod21` | ETHUSDT | 5m | long_short | +3.4% | $+343 | +2.3% | 15.4% | 0.22 | 0.47 | 109 | 35.8% | 1.10 | -47.5% |
| `alpha_17723_ethusdt_5m_asia_range_breakout_0_6_18_1_8_so_eod18` | ETHUSDT | 5m | short_only | +5.6% | $+558 | +3.7% | 19.8% | 0.28 | 0.50 | 155 | 39.4% | 1.09 | -47.5% |
| `alpha_17750_nasdaq_1h_gp_ema20_min2_ema20_wick_4_0_3_ls` | NASDAQ | 1h | long_short | +8.5% | $+854 | +11.7% | 10.7% | 0.67 | 1.08 | 73 | 52.0% | 1.25 | +11.6% |
| `alpha_17774_nasdaq_30m_gp_ema20_add_fundz_21_min2_0_5_lo` | NASDAQ | 30m | long_only | +3.5% | $+354 | +4.8% | 3.1% | 0.88 | 1.73 | 40 | 45.0% | 1.45 | +11.6% |
| `alpha_17842_gsr_1h_gsr_nuclear_decay_cascade_ols_ddt_pyr3_240_48` | GSR | 1h | short_only | +5.4% | $+432 | +1.3% | 1.7% | 0.94 | 2.23 | 154 | 46.1% | 2.27 | +14.3% |
| `alpha_17864_gsr_4h_gsr_ou_halflife_kf_72_1_6_0_15_2_0_30_0_hw72` | GSR | 4h | long_only | +8.4% | $+670 | +2.0% | 5.4% | 0.74 | 1.24 | 51 | 56.9% | 1.79 | +15.1% |
| `alpha_17872_gsr_4h_gsr_quantum_potential_well_vp_80_1_7_0_2_0_15` | GSR | 4h | long_short | +3.8% | $+300 | +0.9% | 13.6% | 0.21 | 0.29 | 83 | 61.5% | 1.13 | +15.1% |
| `alpha_17880_gsr_1h_gsr_ou_halflife_ols_ddt_pyr3_240_1_7_0_15_6_0` | GSR | 1h | short_only | +4.3% | $+347 | +1.1% | 1.8% | 0.75 | 1.66 | 171 | 42.7% | 1.83 | +14.3% |
| `alpha_17892_gsr_4h_gsr_nuclear_decay_cascade_mv_72_16_1_7_0_2_1` | GSR | 4h | long_only | +2.4% | $+192 | +0.6% | 5.6% | 0.30 | 0.45 | 45 | 53.3% | 1.25 | +15.1% |

## 2. Cumulative Top-9 Ranking Board (Full Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | Sharpe | Return | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo` | XAUUSD | 5m | 2.31 | +7.3% | 2.1% | 33 | 0.45 | `2026-12-16` |
| **#2** | `alpha_2537_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.84 | +13.3% | 4.3% | 35 | 0.00 | `2026-12-11` |
| **#3** | `alpha_14846_xauusd_5m_intraday_orb_0_0_60_18_0_0_0_0_breakout_1` | XAUUSD | 5m | 1.81 | +60.2% | 10.4% | 540 | 0.23 | `2026-12-31` |
| **#4** | `alpha_16153_xauusd_5m_intraday_orb_0_0_60_18_0_15_1_5_breakout_1` | XAUUSD | 5m | 1.77 | +56.3% | 9.2% | 527 | 0.22 | `2027-01-01` |
| **#5** | `alpha_2571_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.65 | +13.5% | 4.6% | 35 | 0.00 | `2026-12-11` |
| **#6** | `alpha_7145_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 4h | 1.64 | +9.5% | 3.3% | 84 | 0.00 | `2026-12-20` |
| **#7** | `alpha_335_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_lo` | NASDAQ | 30m | 1.64 | +7.0% | 5.2% | 47 | 0.00 | `2026-11-28` |
| **#8** | `alpha_17327_xauusd_5m_intraday_orb_0_0_60_18_0_0_1_0_breakout_1` | XAUUSD | 5m | 1.63 | +41.6% | 11.3% | 517 | 0.17 | `2027-01-02` |
| **#9** | `alpha_14101_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | 1.59 | +7.4% | 4.0% | 52 | 0.00 | `2026-12-30` |

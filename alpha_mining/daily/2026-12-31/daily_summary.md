# Alpha_mining — Alpha Mining Daily Summary (2026-12-31)

- **Generated (UTC):** `2026-12-31T21:52:32Z`
- **Models Tested Today:** `133` (`ETHUSDT`: 49, `GSR`: 27, `NASDAQ`: 14, `XAUUSD`: 43) | **Rounds:** `[1, 2, 3, 4, 5]` | **Cumulative Trials (`N_trials`):** `15420`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=15420` trials = `0.23242`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-31 — 133 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_13943_xauusd_4h_kalman_efficiency_trend_40_8_0_4_3_30_lo` | XAUUSD | 4h | long_only | +51.9% | $+5,194 | +8.7% | 22.5% | 0.69 | 0.97 | 60 | 40.0% | 1.99 | +91.9% |
| `alpha_13949_xauusd_1h_kalman_efficiency_trend_28_8_0_25_3_30_lo` | XAUUSD | 1h | long_only | +35.1% | $+3,506 | +7.8% | 20.2% | 0.59 | 0.82 | 221 | 42.1% | 1.31 | +93.5% |
| `alpha_13956_xauusd_5m_asia_range_breakout_0_6_18_1_8_so_eod18` | XAUUSD | 5m | short_only | +24.9% | $+2,486 | +16.2% | 10.1% | 1.41 | 2.66 | 254 | 45.3% | 1.40 | +6.4% |
| `alpha_13964_xauusd_15m_prev_day_hl_intraday_7_21_breakout_24_2_l` | XAUUSD | 15m | long_short | +20.5% | $+2,049 | +7.9% | 11.2% | 0.66 | 0.99 | 655 | 45.0% | 1.13 | +47.6% |
| `alpha_13975_xauusd_30m_kalman_efficiency_trend_18_8_0_25_3_30_lo` | XAUUSD | 30m | long_only | +38.8% | $+3,880 | +11.5% | 21.4% | 0.87 | 1.59 | 436 | 34.2% | 1.26 | +73.0% |
| `alpha_13991_xauusd_4h_kalman_efficiency_trend_40_8_0_25_3_30_ls` | XAUUSD | 4h | long_short | +32.1% | $+3,212 | +5.7% | 24.8% | 0.41 | 0.58 | 125 | 39.2% | 1.30 | +91.9% |
| `alpha_13996_xauusd_15m_prev_day_hl_intraday_13_21_breakout_10_1` | XAUUSD | 15m | long_short | +1.0% | $+104 | +0.4% | 9.9% | 0.09 | 0.14 | 537 | 44.1% | 1.02 | +47.6% |
| `alpha_14015_xauusd_1h_kalman_efficiency_trend_28_8_0_4_3_30_lo` | XAUUSD | 1h | long_only | +21.8% | $+2,176 | +5.1% | 20.0% | 0.43 | 0.58 | 194 | 40.2% | 1.23 | +93.5% |
| `alpha_14034_ethusdt_30m_asia_range_breakout_0_7_20_0_8_ls_eod20` | ETHUSDT | 30m | long_short | +2.3% | $+229 | +0.8% | 12.1% | 0.15 | 0.37 | 64 | 40.6% | 1.14 | -31.1% |
| `alpha_14035_ethusdt_1h_gp_ema20_sub_ret_32_max2_ef_0_3_ls` | ETHUSDT | 1h | long_short | +7.5% | $+747 | +1.8% | 27.1% | 0.19 | 0.30 | 175 | 50.3% | 1.09 | +28.8% |
| `alpha_14041_ethusdt_5m_gp_ema20_min2_max2_volr_8_3_0_5_lo` | ETHUSDT | 5m | long_only | +4.5% | $+449 | +3.0% | 12.1% | 0.35 | 0.55 | 54 | 42.6% | 1.18 | -41.1% |
| `alpha_14046_ethusdt_30m_intraday_cvd_imbalance_0_13_21_16_1_6_14` | ETHUSDT | 30m | long_short | +0.1% | $+12 | +0.0% | 40.4% | 0.19 | 0.31 | 1,384 | 38.5% | 1.03 | -31.1% |
| `alpha_14056_ethusdt_15m_asia_range_breakout_1_8_21_0_0_so_eod21` | ETHUSDT | 15m | short_only | +86.5% | $+8,654 | +28.8% | 24.4% | 0.92 | 1.46 | 478 | 46.9% | 1.22 | -51.7% |
| `alpha_14070_ethusdt_30m_asia_range_breakout_0_7_20_0_0_so_eod20` | ETHUSDT | 30m | short_only | +39.4% | $+3,941 | +11.7% | 35.4% | 0.51 | 0.80 | 554 | 45.9% | 1.12 | -31.1% |
| `alpha_14076_ethusdt_30m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 30m | long_short | +92.8% | $+9,279 | +24.4% | 42.8% | 0.75 | 1.15 | 728 | 49.2% | 1.14 | -31.1% |
| `alpha_14078_ethusdt_5m_asia_range_breakout_0_7_17_0_8_lo_eod17` | ETHUSDT | 5m | long_only | +6.3% | $+633 | +4.2% | 4.2% | 0.56 | 2.02 | 43 | 39.5% | 1.61 | -41.1% |
| `alpha_14080_ethusdt_30m_intraday_cvd_imbalance_0_7_21_24_1_8_18` | ETHUSDT | 30m | short_only | +47.3% | $+4,727 | +13.7% | 26.0% | 0.57 | 1.01 | 717 | 40.3% | 1.11 | -31.1% |
| `alpha_14098_ethusdt_15m_intraday_orb_7_0_60_20_0_0_1_0_breakout` | ETHUSDT | 15m | short_only | +56.1% | $+5,613 | +19.8% | 24.8% | 0.83 | 1.71 | 540 | 38.0% | 1.17 | -51.7% |
| `alpha_14101_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | long_only | +7.4% | $+744 | +10.3% | 4.0% | 1.59 | 2.33 | 52 | 61.5% | 1.58 | +14.8% |
| `alpha_14108_nasdaq_1h_gp_ema20_add_max2_ret_32_wi_0_3_ls` | NASDAQ | 1h | long_short | +3.5% | $+350 | +4.8% | 10.7% | 0.42 | 0.65 | 62 | 41.9% | 1.15 | +14.6% |
| `alpha_14143_nasdaq_5m_overnight_gap_intraday_6_13_21_0_3_4_5_0_f` | NASDAQ | 5m | long_only | +4.0% | $+396 | +5.4% | 7.1% | 0.67 | 0.80 | 87 | 69.0% | 1.18 | +14.7% |
| `alpha_14180_xauusd_4h_kalman_efficiency_trend_40_8_0_55_3_30_lo` | XAUUSD | 4h | long_only | +59.0% | $+5,903 | +9.7% | 16.4% | 0.78 | 1.11 | 51 | 45.1% | 2.34 | +91.9% |
| `alpha_14186_xauusd_1h_kalman_efficiency_trend_28_8_0_55_3_30_lo` | XAUUSD | 1h | long_only | +13.7% | $+1,371 | +3.3% | 22.5% | 0.31 | 0.42 | 174 | 42.0% | 1.17 | +93.5% |
| `alpha_14212_xauusd_30m_kalman_efficiency_trend_18_8_0_4_3_30_lo` | XAUUSD | 30m | long_only | +34.5% | $+3,453 | +10.4% | 24.1% | 0.71 | 1.03 | 369 | 35.2% | 1.26 | +73.0% |
| `alpha_14214_xauusd_30m_comp_heiken_ma_vwap_volum_dip_in_so` | XAUUSD | 30m | short_only | +1.8% | $+179 | +0.6% | 3.6% | 0.19 | 0.64 | 58 | 36.2% | 1.29 | +73.0% |
| `alpha_14220_xauusd_1h_vwap_volume_dislocation_20_2_0_1_45_absorp` | XAUUSD | 1h | long_only | +1.6% | $+161 | +0.4% | 15.7% | 0.12 | 0.16 | 136 | 69.1% | 1.07 | +93.5% |
| `alpha_14228_xauusd_4h_kalman_efficiency_trend_40_8_0_4_3_30_ls` | XAUUSD | 4h | long_short | +28.1% | $+2,810 | +5.1% | 25.2% | 0.38 | 0.54 | 113 | 36.3% | 1.30 | +91.9% |
| `alpha_14241_xauusd_5m_asia_range_breakout_0_7_17_0_0_so_eod17` | XAUUSD | 5m | short_only | +10.6% | $+1,056 | +7.0% | 8.2% | 0.65 | 0.99 | 251 | 44.6% | 1.17 | +6.4% |
| `alpha_14252_xauusd_1h_kalman_efficiency_trend_40_3_0_25_3_30_lo` | XAUUSD | 1h | long_only | +0.7% | $+73 | +0.2% | 25.7% | 0.08 | 0.10 | 159 | 42.8% | 1.04 | +93.5% |
| `alpha_14259_ethusdt_30m_gp_ema20_add_mul_ret_16_wic_0_35_so_eod2` | ETHUSDT | 30m | short_only | +10.9% | $+1,093 | +3.5% | 35.0% | 0.26 | 0.43 | 304 | 42.4% | 1.08 | -31.1% |
| `alpha_14265_ethusdt_30m_overnight_gap_intraday_20_7_20_0_5_4_5_1` | ETHUSDT | 30m | long_only | +14.5% | $+1,446 | +4.6% | 25.4% | 0.31 | 0.49 | 350 | 45.4% | 1.08 | -31.1% |
| `alpha_14271_ethusdt_30m_asia_range_breakout_0_7_20_1_2_ls_eod20` | ETHUSDT | 30m | long_short | +8.1% | $+810 | +2.6% | 23.5% | 0.24 | 0.45 | 179 | 43.6% | 1.11 | -31.1% |
| `alpha_14283_ethusdt_30m_intraday_cvd_imbalance_0_13_21_24_1_8_18` | ETHUSDT | 30m | long_short | +162.7% | $+16,269 | +37.8% | 31.8% | 1.05 | 1.92 | 1,111 | 42.2% | 1.18 | -31.1% |
| `alpha_14291_ethusdt_5m_asia_range_breakout_0_7_17_1_2_lo_eod17` | ETHUSDT | 5m | long_only | +4.1% | $+409 | +2.8% | 10.3% | 0.30 | 0.53 | 81 | 43.2% | 1.15 | -41.1% |
| `alpha_14299_ethusdt_15m_asia_range_breakout_1_8_21_0_8_lo_eod21` | ETHUSDT | 15m | long_only | +11.6% | $+1,158 | +4.6% | 4.9% | 0.57 | 2.48 | 52 | 42.3% | 2.01 | -51.7% |
| `alpha_14301_ethusdt_30m_overnight_gap_intraday_20_7_20_0_5_4_5_1` | ETHUSDT | 30m | long_short | +124.2% | $+12,416 | +30.8% | 25.6% | 1.08 | 1.73 | 626 | 50.3% | 1.22 | -31.1% |
| `alpha_14304_ethusdt_30m_gp_ema20_add_ret_32_sub_ret_0_5_lo` | ETHUSDT | 30m | long_only | +20.1% | $+2,006 | +6.3% | 30.6% | 0.37 | 0.66 | 143 | 35.0% | 1.18 | -31.1% |
| `alpha_14307_ethusdt_15m_gp_ema20_max2_min2_fundz_9_0_35_so_eod20` | ETHUSDT | 15m | short_only | +21.5% | $+2,154 | +8.2% | 18.1% | 0.62 | 1.11 | 167 | 42.5% | 1.24 | -51.7% |
| `alpha_14311_ethusdt_30m_prev_day_hl_intraday_0_22_sweep_fade_10` | ETHUSDT | 30m | long_only | +10.6% | $+1,063 | +3.4% | 35.8% | 0.27 | 0.36 | 388 | 58.0% | 1.07 | -31.1% |
| `alpha_14332_nasdaq_30m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | NASDAQ | 30m | long_only | +2.5% | $+254 | +3.5% | 4.6% | 0.54 | 0.76 | 40 | 57.5% | 1.19 | +14.6% |
| `alpha_14356_nasdaq_5m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 5m | long_only | +4.9% | $+485 | +6.7% | 4.1% | 1.43 | 2.04 | 62 | 61.3% | 1.48 | +14.7% |
| `alpha_14393_gsr_4h_gsr_vol_spread_divergence_kf_cvd_24_72_24_1_4` | GSR | 4h | long_short | +3.8% | $+301 | +0.9% | 2.3% | 0.58 | 0.91 | 53 | 54.7% | 1.58 | +15.1% |
| `alpha_14405_gsr_4h_gsr_zscore_reversion_tls_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | long_short | +1.8% | $+140 | +0.4% | 9.0% | 0.11 | 0.15 | 140 | 55.0% | 1.05 | +15.1% |
| `alpha_14417_gsr_1h_gsr_ou_halflife_vp_vt_pyr3_240_1_9_0_2_6_0_14` | GSR | 1h | long_short | +2.8% | $+226 | +0.7% | 2.5% | 0.41 | 0.62 | 284 | 35.9% | 1.25 | +14.3% |
| `alpha_14443_gsr_4h_gsr_squeeze_breakout_ols_cvd_20_2_0_1_5_4_12` | GSR | 4h | long_only | +2.5% | $+202 | +0.6% | 2.1% | 0.46 | 0.67 | 41 | 48.8% | 1.63 | +15.1% |
| `alpha_14447_gsr_1h_gsr_nuclear_decay_cascade_mv_vt_pyr3_240_48_1` | GSR | 1h | long_short | +4.4% | $+355 | +1.1% | 2.1% | 0.72 | 1.24 | 270 | 38.9% | 1.51 | +14.3% |
| `alpha_14479_xauusd_30m_kalman_efficiency_trend_18_8_0_55_3_30_lo` | XAUUSD | 30m | long_only | +29.0% | $+2,899 | +8.8% | 21.3% | 0.64 | 0.91 | 328 | 37.2% | 1.25 | +72.3% |
| `alpha_14493_xauusd_4h_kalman_efficiency_trend_40_8_0_55_3_30_ls` | XAUUSD | 4h | long_short | +25.5% | $+2,553 | +4.7% | 24.3% | 0.36 | 0.51 | 97 | 37.1% | 1.31 | +91.2% |
| `alpha_14499_xauusd_30m_asymmetric_semivariance_60_0_22_contraria` | XAUUSD | 30m | long_only | +2.9% | $+293 | +1.0% | 31.0% | 0.14 | 0.19 | 396 | 58.3% | 1.05 | +72.3% |
| `alpha_14504_xauusd_30m_gp_ema20_min2_mul_ret_8_vol_0_35_so_eod20` | XAUUSD | 30m | short_only | +19.2% | $+1,921 | +6.0% | 11.3% | 0.59 | 1.22 | 347 | 37.8% | 1.20 | +72.3% |
| `alpha_14506_xauusd_15m_asia_range_breakout_1_8_21_0_0_ls_eod21` | XAUUSD | 15m | long_short | +10.5% | $+1,046 | +4.1% | 14.3% | 0.38 | 0.60 | 779 | 45.1% | 1.07 | +47.1% |
| `alpha_14519_xauusd_30m_gp_ema20_min2_gt05_ret_32_s_0_3_ls` | XAUUSD | 30m | long_short | +14.2% | $+1,421 | +4.5% | 15.0% | 0.45 | 0.74 | 307 | 47.6% | 1.15 | +72.3% |
| `alpha_14533_xauusd_1d_gp_ema20_min2_max2_ret_8_wi_0_3_ls` | XAUUSD | 1d | long_short | +56.6% | $+5,657 | +7.8% | 31.8% | 0.57 | 0.81 | 31 | 41.9% | 2.01 | +80.8% |
| `alpha_14562_ethusdt_5m_gp_ema20_min2_mul_ret_16_vo_0_35_so_eod20` | ETHUSDT | 5m | short_only | +18.4% | $+1,839 | +12.1% | 13.9% | 0.86 | 1.47 | 138 | 47.8% | 1.32 | -41.1% |
| `alpha_14564_ethusdt_30m_asia_range_breakout_0_7_20_1_8_ls_eod20` | ETHUSDT | 30m | long_short | +59.3% | $+5,933 | +16.7% | 20.4% | 0.74 | 1.33 | 423 | 44.4% | 1.21 | -31.1% |
| `alpha_14565_ethusdt_1h_gp_ema20_min2_max2_volr_8_3_0_35_so` | ETHUSDT | 1h | short_only | +21.0% | $+2,100 | +4.9% | 35.9% | 0.31 | 0.47 | 117 | 41.0% | 1.17 | +28.8% |
| `alpha_14572_ethusdt_30m_intraday_cvd_imbalance_0_13_21_24_1_8_18` | ETHUSDT | 30m | long_only | +47.5% | $+4,754 | +13.8% | 30.5% | 0.64 | 1.26 | 506 | 42.9% | 1.16 | -31.1% |
| `alpha_14576_ethusdt_30m_overnight_gap_intraday_20_7_20_0_8_4_5_2` | ETHUSDT | 30m | long_short | +17.2% | $+1,721 | +5.4% | 42.9% | 0.32 | 0.48 | 485 | 49.3% | 1.07 | -31.1% |
| `alpha_14578_ethusdt_15m_asia_range_breakout_1_8_21_1_2_lo_eod21` | ETHUSDT | 15m | long_only | +24.9% | $+2,491 | +9.5% | 11.8% | 0.78 | 2.20 | 109 | 42.2% | 1.62 | -51.7% |
| `alpha_14604_ethusdt_30m_gp_ema20_min2_gt05_ret_32_m_0_35_so_eod2` | ETHUSDT | 30m | short_only | +22.1% | $+2,213 | +6.9% | 6.4% | 1.15 | 3.25 | 31 | 58.1% | 3.16 | -31.1% |
| `alpha_14606_ethusdt_5m_asia_range_breakout_1_8_21_0_8_ls_eod21` | ETHUSDT | 5m | long_short | +4.0% | $+397 | +2.7% | 7.9% | 0.27 | 1.02 | 55 | 32.7% | 1.26 | -41.1% |
| `alpha_14624_ethusdt_5m_intraday_orb_13_30_30_21_0_15_1_5_retest` | ETHUSDT | 5m | long_short | +22.9% | $+2,289 | +15.0% | 17.1% | 0.67 | 1.33 | 399 | 41.1% | 1.13 | -41.1% |
| `alpha_14634_nasdaq_15m_overnight_gap_intraday_6_13_21_0_3_4_5_0` | NASDAQ | 15m | long_only | +8.3% | $+831 | +11.5% | 7.7% | 0.99 | 1.42 | 85 | 50.6% | 1.30 | +14.8% |
| `alpha_14641_nasdaq_1h_gp_ema20_add_gt05_volr_8_32_0_3_ls` | NASDAQ | 1h | long_short | +9.9% | $+993 | +13.8% | 8.3% | 1.17 | 2.05 | 49 | 46.9% | 1.60 | +14.6% |
| `alpha_14649_nasdaq_30m_gp_ema20_min2_ema8_ret_32_n_0_45_so` | NASDAQ | 30m | short_only | +0.7% | $+66 | +0.9% | 8.3% | 0.13 | 0.23 | 72 | 38.9% | 1.04 | +14.6% |
| `alpha_14682_nasdaq_5m_overnight_gap_intraday_6_13_21_0_8_4_5_24` | NASDAQ | 5m | long_only | +4.1% | $+406 | +5.6% | 2.9% | 1.24 | 1.96 | 32 | 59.4% | 1.57 | +14.7% |
| `alpha_14735_gsr_1h_gsr_nuclear_decay_cascade_tls_vt_pyr3_240_48` | GSR | 1h | long_short | +5.2% | $+418 | +1.3% | 1.8% | 0.84 | 1.55 | 270 | 39.3% | 1.65 | +14.3% |
| `alpha_14739_gsr_1h_gsr_ou_halflife_atr_vt_pyr3_240_1_9_0_2_6_0_1` | GSR | 1h | long_short | +3.0% | $+238 | +0.7% | 2.6% | 0.43 | 0.66 | 284 | 36.3% | 1.26 | +14.3% |
| `alpha_14741_gsr_4h_damped_oscillator_reversion_mv_24_14_1_0_1_5` | GSR | 4h | long_only | +0.5% | $+36 | +0.1% | 6.6% | 0.05 | 0.07 | 124 | 56.5% | 1.02 | +15.1% |
| `alpha_14757_gsr_4h_gsr_ou_halflife_atr_48_1_9_0_2_2_0_45_0_hw48` | GSR | 4h | long_only | +3.5% | $+280 | +0.9% | 5.5% | 0.33 | 0.50 | 60 | 51.7% | 1.30 | +15.1% |
| `alpha_14773_gsr_1h_gsr_nuclear_decay_cascade_mv_vt_pyr3_240_48_1` | GSR | 1h | short_only | +4.5% | $+361 | +1.1% | 2.2% | 0.79 | 1.64 | 154 | 46.1% | 1.88 | +14.3% |
| `alpha_14781_gsr_4h_gsr_zscore_reversion_atr_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | long_only | +1.8% | $+142 | +0.4% | 11.3% | 0.12 | 0.17 | 72 | 65.3% | 1.09 | +15.1% |
| `alpha_14789_xauusd_1h_kalman_efficiency_trend_40_5_0_25_3_30_lo` | XAUUSD | 1h | long_only | +28.0% | $+2,797 | +6.4% | 22.1% | 0.52 | 0.71 | 176 | 43.2% | 1.31 | +92.7% |
| `alpha_14790_xauusd_15m_prev_day_hl_intraday_0_22_breakout_24_2_l` | XAUUSD | 15m | long_only | +8.3% | $+830 | +3.3% | 12.6% | 0.44 | 0.69 | 437 | 41.9% | 1.09 | +47.1% |
| `alpha_14798_xauusd_5m_intraday_orb_0_0_60_18_0_0_0_0_breakout_1` | XAUUSD | 5m | long_only | +12.1% | $+1,212 | +8.0% | 11.1% | 0.68 | 1.31 | 417 | 36.2% | 1.12 | +6.0% |
| `alpha_14811_xauusd_30m_kalman_efficiency_trend_28_3_0_25_3_30_lo` | XAUUSD | 30m | long_only | +10.9% | $+1,086 | +3.5% | 23.0% | 0.30 | 0.42 | 291 | 37.5% | 1.12 | +72.3% |
| `alpha_14822_xauusd_15m_asia_range_breakout_0_8_20_0_0_ls_eod20` | XAUUSD | 15m | long_short | +14.8% | $+1,478 | +5.8% | 13.2% | 0.54 | 0.85 | 747 | 45.1% | 1.10 | +47.1% |
| `alpha_14824_xauusd_5m_comp_daily_anch_session_ga_dip_in_so_eod21` | XAUUSD | 5m | short_only | +1.0% | $+96 | +0.6% | 6.3% | 0.14 | 0.22 | 253 | 43.9% | 1.04 | +6.0% |
| `alpha_14834_xauusd_15m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 15m | short_only | +2.6% | $+260 | +1.0% | 5.7% | 0.29 | 0.45 | 136 | 51.5% | 1.11 | +47.1% |
| `alpha_14842_xauusd_5m_overnight_gap_intraday_20_13_21_0_8_4_5_24` | XAUUSD | 5m | long_short | +5.2% | $+516 | +3.5% | 6.8% | 0.47 | 0.71 | 205 | 50.2% | 1.12 | +6.0% |
| `alpha_14846_xauusd_5m_intraday_orb_0_0_60_18_0_0_0_0_breakout_1` | XAUUSD | 5m | long_short | +60.2% | $+6,024 | +37.6% | 10.4% | 1.81 | 4.13 | 540 | 35.7% | 1.36 | +6.0% |
| `alpha_14847_xauusd_30m_kalman_efficiency_trend_28_3_0_4_3_30_lo` | XAUUSD | 30m | long_only | +16.8% | $+1,675 | +5.3% | 23.7% | 0.44 | 0.58 | 219 | 42.0% | 1.21 | +72.3% |
| `alpha_14849_ethusdt_30m_gp_ema20_add_max2_ret_32_vo_0_5_lo` | ETHUSDT | 30m | long_only | +70.9% | $+7,089 | +19.5% | 12.7% | 1.06 | 2.26 | 94 | 42.5% | 1.77 | -28.5% |
| `alpha_14851_ethusdt_4h_gp_sub_ema20_ret_8_add_gt05_0_45_so` | ETHUSDT | 4h | short_only | +131.3% | $+13,134 | +18.3% | 35.0% | 0.69 | 1.07 | 108 | 48.1% | 1.59 | -57.1% |
| `alpha_14860_ethusdt_30m_asia_range_breakout_0_6_18_0_0_ls_eod18` | ETHUSDT | 30m | long_short | +4.9% | $+493 | +1.6% | 49.8% | 0.24 | 0.36 | 979 | 46.1% | 1.04 | -28.5% |
| `alpha_14866_ethusdt_30m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 30m | short_only | +115.8% | $+11,576 | +29.1% | 20.8% | 1.16 | 1.90 | 327 | 51.7% | 1.36 | -28.5% |
| `alpha_14878_ethusdt_15m_asia_range_breakout_0_7_17_1_8_ls_eod17` | ETHUSDT | 15m | long_short | +29.8% | $+2,984 | +11.2% | 23.7% | 0.61 | 1.13 | 330 | 40.9% | 1.17 | -49.9% |
| `alpha_14883_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_absor` | ETHUSDT | 15m | long_only | +0.1% | $+5 | +0.0% | 11.1% | 0.04 | 0.06 | 89 | 55.1% | 1.02 | -49.9% |
| `alpha_14884_ethusdt_30m_overnight_gap_intraday_20_7_20_0_5_4_5_1` | ETHUSDT | 30m | short_only | +95.8% | $+9,584 | +25.0% | 12.9% | 1.40 | 2.23 | 276 | 56.5% | 1.46 | -28.5% |
| `alpha_14894_ethusdt_30m_asia_range_breakout_0_7_20_1_2_so_eod20` | ETHUSDT | 30m | short_only | +13.6% | $+1,365 | +4.3% | 11.5% | 0.41 | 0.88 | 87 | 41.4% | 1.31 | -28.5% |
| `alpha_14896_ethusdt_15m_gp_ema20_min2_gt10_ret_16_s_0_5_lo_eod0` | ETHUSDT | 15m | long_only | +5.7% | $+573 | +2.3% | 7.7% | 0.36 | 0.91 | 41 | 48.8% | 1.39 | -49.9% |
| `alpha_14898_ethusdt_5m_asia_range_breakout_0_8_20_0_0_ls_eod20` | ETHUSDT | 5m | long_short | +69.0% | $+6,900 | +42.6% | 35.3% | 1.06 | 1.75 | 489 | 47.0% | 1.18 | -38.9% |
| `alpha_14943_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | long_only | +6.5% | $+648 | +8.9% | 8.5% | 0.97 | 1.44 | 54 | 57.4% | 1.40 | +14.0% |
| `alpha_14955_nasdaq_5m_overnight_gap_intraday_6_13_21_0_3_4_5_0_d` | NASDAQ | 5m | long_only | +6.6% | $+663 | +9.1% | 9.4% | 0.79 | 1.12 | 93 | 49.5% | 1.22 | +13.9% |
| `alpha_15000_gsr_1h_gsr_nuclear_decay_cascade_tls_vt_pyr3_240_48` | GSR | 1h | long_only | +0.8% | $+60 | +0.2% | 3.7% | 0.17 | 0.25 | 200 | 37.0% | 1.12 | +14.3% |
| `alpha_15006_gsr_1h_gsr_ou_halflife_atr_vt_pyr3_240_1_7_0_15_6_0` | GSR | 1h | long_only | +1.5% | $+120 | +0.4% | 3.2% | 0.24 | 0.36 | 199 | 34.2% | 1.18 | +14.3% |
| `alpha_15012_gsr_4h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 4h | long_only | +1.4% | $+114 | +0.4% | 8.7% | 0.11 | 0.15 | 117 | 62.4% | 1.07 | +15.1% |
| `alpha_15020_gsr_4h_gsr_quantum_potential_well_mv_cvd_80_1_7_0_2` | GSR | 4h | short_only | +2.2% | $+175 | +0.5% | 4.0% | 0.23 | 0.38 | 41 | 56.1% | 1.22 | +15.1% |
| `alpha_15034_gsr_4h_gsr_ou_halflife_atr_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | +6.2% | $+494 | +1.5% | 7.0% | 0.37 | 0.53 | 137 | 54.0% | 1.20 | +15.1% |
| `alpha_15040_gsr_1h_gsr_nuclear_decay_cascade_tls_vt_pyr3_240_48` | GSR | 1h | short_only | +5.0% | $+401 | +1.2% | 2.0% | 0.86 | 1.90 | 154 | 45.5% | 2.05 | +14.3% |
| `alpha_15054_xauusd_1h_kalman_efficiency_trend_40_5_0_4_3_30_lo` | XAUUSD | 1h | long_only | +9.2% | $+919 | +2.2% | 22.9% | 0.24 | 0.31 | 145 | 42.8% | 1.14 | +92.7% |
| `alpha_15057_xauusd_5m_prev_day_hl_intraday_0_22_breakout_10_1_lo` | XAUUSD | 5m | long_only | +2.6% | $+255 | +1.7% | 4.2% | 0.52 | 0.83 | 232 | 43.5% | 1.12 | +6.0% |
| `alpha_15062_xauusd_1h_asymmetric_semivariance_36_0_22_momentum_l` | XAUUSD | 1h | long_only | +7.1% | $+706 | +1.7% | 30.9% | 0.19 | 0.28 | 465 | 38.5% | 1.06 | +92.7% |
| `alpha_15066_xauusd_30m_kalman_efficiency_trend_28_3_0_55_3_30_lo` | XAUUSD | 30m | long_only | +14.5% | $+1,453 | +4.6% | 19.1% | 0.40 | 0.53 | 170 | 44.1% | 1.23 | +72.3% |
| `alpha_15078_xauusd_30m_gp_ema20_add_max2_ret_8_wic_0_3_ls` | XAUUSD | 30m | long_short | +1.7% | $+170 | +0.6% | 24.5% | 0.12 | 0.17 | 545 | 39.5% | 1.03 | +72.3% |
| `alpha_15080_xauusd_30m_asymmetric_semivariance_60_0_32_contraria` | XAUUSD | 30m | long_only | +1.8% | $+182 | +0.6% | 32.0% | 0.12 | 0.15 | 272 | 58.8% | 1.04 | +72.3% |
| `alpha_15087_xauusd_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 15m | short_only | +11.9% | $+1,185 | +4.7% | 4.5% | 0.89 | 1.82 | 75 | 54.7% | 1.60 | +47.1% |
| `alpha_15088_xauusd_1h_vwap_volume_dislocation_20_2_3_1_7_absorpt` | XAUUSD | 1h | short_only | +3.5% | $+346 | +0.9% | 2.1% | 0.57 | 0.88 | 45 | 62.2% | 1.63 | +92.7% |
| `alpha_15092_xauusd_15m_kalman_efficiency_trend_18_3_0_4_3_30_lo` | XAUUSD | 15m | long_only | +8.1% | $+810 | +3.2% | 16.8% | 0.34 | 0.61 | 596 | 31.2% | 1.07 | +47.1% |
| `alpha_15101_xauusd_5m_asia_range_breakout_0_8_20_0_8_lo_eod20` | XAUUSD | 5m | long_only | +1.2% | $+119 | +0.8% | 7.3% | 0.17 | 0.24 | 139 | 46.8% | 1.06 | +6.0% |
| `alpha_15109_ethusdt_1h_gp_ema20_add_min2_ret_32_vs_0_3_ls` | ETHUSDT | 1h | long_short | +8.0% | $+804 | +2.0% | 39.6% | 0.22 | 0.35 | 268 | 38.1% | 1.08 | +33.6% |
| `alpha_15113_ethusdt_15m_vwap_volume_dislocation_20_2_3_1_7_absor` | ETHUSDT | 15m | long_only | +11.5% | $+1,147 | +4.5% | 9.0% | 0.62 | 0.87 | 89 | 65.2% | 1.34 | -49.9% |
| `alpha_15114_ethusdt_30m_asia_range_breakout_0_6_18_0_8_ls_eod18` | ETHUSDT | 30m | long_short | +4.4% | $+436 | +1.4% | 8.8% | 0.26 | 0.65 | 73 | 39.7% | 1.21 | -28.5% |
| `alpha_15120_ethusdt_30m_overnight_gap_intraday_20_7_20_0_8_4_5_2` | ETHUSDT | 30m | short_only | +54.1% | $+5,409 | +15.4% | 22.0% | 0.85 | 1.33 | 216 | 53.2% | 1.32 | -28.5% |
| `alpha_15136_ethusdt_15m_gp_ema20_sub_ema20_ret_16_m_0_35_so_eod2` | ETHUSDT | 15m | short_only | +19.7% | $+1,968 | +7.6% | 22.8% | 0.52 | 1.00 | 160 | 43.8% | 1.22 | -49.9% |
| `alpha_15146_ethusdt_5m_asia_range_breakout_0_7_17_1_8_lo_eod17` | ETHUSDT | 5m | long_only | +3.8% | $+384 | +2.6% | 20.8% | 0.23 | 0.39 | 162 | 42.6% | 1.07 | -38.9% |
| `alpha_15150_ethusdt_30m_gp_ema20_min2_ema20_ret_4_l_0_35_so_eod2` | ETHUSDT | 30m | short_only | +16.4% | $+1,644 | +5.2% | 35.9% | 0.34 | 0.61 | 222 | 37.8% | 1.12 | -28.5% |
| `alpha_15156_ethusdt_15m_intraday_orb_7_0_60_20_0_0_1_0_retest_1` | ETHUSDT | 15m | long_short | +72.7% | $+7,265 | +24.8% | 18.0% | 0.90 | 1.82 | 651 | 39.2% | 1.17 | -49.9% |
| `alpha_15171_ethusdt_30m_gp_ema20_min2_diff4_ret_32_0_45_so` | ETHUSDT | 30m | short_only | +27.2% | $+2,718 | +8.3% | 17.6% | 0.83 | 1.72 | 68 | 47.1% | 1.71 | -28.5% |
| `alpha_15180_ethusdt_15m_asia_range_breakout_0_8_20_0_0_ls_eod20` | ETHUSDT | 15m | long_short | +60.2% | $+6,016 | +21.1% | 42.8% | 0.66 | 1.06 | 794 | 46.1% | 1.11 | -49.9% |
| `alpha_15202_nasdaq_30m_gp_sub_ema20_ret_32_min2_gt_0_45_so` | NASDAQ | 30m | short_only | +5.2% | $+522 | +7.2% | 5.7% | 0.87 | 1.51 | 37 | 54.0% | 1.58 | +13.8% |
| `alpha_15222_nasdaq_1h_gp_ema20_min2_ret_16_sub_ef_0_3_ls` | NASDAQ | 1h | long_short | +16.9% | $+1,687 | +23.6% | 8.3% | 1.31 | 2.56 | 75 | 44.0% | 1.56 | +13.8% |
| `alpha_15250_nasdaq_30m_vwap_volume_dislocation_48_2_0_1_45_absor` | NASDAQ | 30m | long_only | +1.2% | $+119 | +1.6% | 7.9% | 0.28 | 0.47 | 68 | 41.2% | 1.08 | +13.8% |
| `alpha_15282_gsr_1h_gsr_nuclear_decay_cascade_atr_vt_pyr3_240_48` | GSR | 1h | long_short | +3.6% | $+291 | +0.9% | 2.4% | 0.59 | 0.96 | 270 | 37.8% | 1.39 | +14.3% |
| `alpha_15292_gsr_1h_gsr_ou_halflife_mv_vt_pyr3_240_1_7_0_15_6_0_1` | GSR | 1h | short_only | +3.3% | $+265 | +0.8% | 2.2% | 0.58 | 1.10 | 171 | 42.7% | 1.53 | +14.3% |
| `alpha_15302_gsr_4h_gsr_quantum_potential_well_atr_cvd_80_1_7_0_2` | GSR | 4h | short_only | +2.3% | $+180 | +0.6% | 3.8% | 0.24 | 0.39 | 41 | 53.7% | 1.23 | +15.1% |
| `alpha_15318_gsr_4h_gsr_ou_halflife_atr_48_1_9_0_2_2_0_45_0_hw48` | GSR | 4h | long_short | +1.1% | $+87 | +0.3% | 7.5% | 0.09 | 0.12 | 119 | 48.7% | 1.04 | +15.1% |
| `alpha_15330_gsr_4h_gsr_zscore_reversion_mv_36_1_6_0_1_0_0_0_hw40` | GSR | 4h | long_only | +4.8% | $+381 | +1.2% | 8.4% | 0.32 | 0.45 | 72 | 66.7% | 1.27 | +15.1% |
| `alpha_15346_gsr_4h_gsr_quantum_potential_well_ols_80_1_7_0_2_0_1` | GSR | 4h | short_only | +0.9% | $+68 | +0.2% | 5.3% | 0.08 | 0.12 | 41 | 51.2% | 1.06 | +15.1% |
| `alpha_15364_gsr_1h_gsr_nuclear_decay_cascade_atr_vt_pyr3_240_48` | GSR | 1h | short_only | +3.9% | $+309 | +1.0% | 2.2% | 0.72 | 1.37 | 154 | 45.5% | 1.72 | +14.3% |
| `alpha_15370_gsr_4h_gsr_squeeze_breakout_vp_cvd_20_2_0_1_5_4_12_2` | GSR | 4h | long_only | +3.2% | $+255 | +0.8% | 2.1% | 0.58 | 0.87 | 41 | 48.8% | 1.81 | +15.1% |
| `alpha_15402_gsr_1h_gsr_nuclear_decay_cascade_kf_vt_pyr3_240_48_1` | GSR | 1h | long_short | +5.7% | $+456 | +1.4% | 1.8% | 0.93 | 1.76 | 270 | 40.0% | 1.74 | +14.3% |
| `alpha_15418_gsr_1h_gsr_ou_halflife_tls_vt_pyr3_240_1_7_0_15_6_0` | GSR | 1h | short_only | +3.9% | $+313 | +1.0% | 2.0% | 0.67 | 1.37 | 171 | 42.1% | 1.67 | +14.3% |

## 2. Cumulative Top-9 Ranking Board (Full Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | Sharpe | Return | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo` | XAUUSD | 5m | 2.31 | +7.3% | 2.1% | 33 | 0.47 | `2026-12-16` |
| **#2** | `alpha_2537_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.84 | +13.3% | 4.3% | 35 | 0.00 | `2026-12-11` |
| **#3** | `alpha_14846_xauusd_5m_intraday_orb_0_0_60_18_0_0_0_0_breakout_1` | XAUUSD | 5m | 1.81 | +60.2% | 10.4% | 540 | 0.25 | `2026-12-31` |
| **#4** | `alpha_2571_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.65 | +13.5% | 4.6% | 35 | 0.00 | `2026-12-11` |
| **#5** | `alpha_7145_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 4h | 1.64 | +9.5% | 3.3% | 84 | 0.00 | `2026-12-20` |
| **#6** | `alpha_335_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_lo` | NASDAQ | 30m | 1.64 | +7.0% | 5.2% | 47 | 0.00 | `2026-11-28` |
| **#7** | `alpha_14101_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | 1.59 | +7.4% | 4.0% | 52 | 0.00 | `2026-12-31` |
| **#8** | `alpha_7400_xauusd_30m_gp_ema20_min2_add_ret_32_vo_0_5_lo` | XAUUSD | 30m | 1.49 | +17.7% | 2.7% | 38 | 0.06 | `2026-12-20` |
| **#9** | `alpha_14356_nasdaq_5m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 5m | 1.43 | +4.9% | 4.1% | 62 | 0.00 | `2026-12-31` |

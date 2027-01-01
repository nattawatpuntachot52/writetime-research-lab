# Alpha_mining — Alpha Mining Daily Summary (2026-12-30)

- **Generated (UTC):** `2027-01-01T03:58:30Z`
- **Models Tested Today:** `128` (`ETHUSDT`: 45, `GSR`: 28, `NASDAQ`: 8, `XAUUSD`: 47) | **Rounds:** `[1, 2, 3, 4, 5]` | **Cumulative Trials (`N_trials`):** `15547`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=15547` trials = `0.232535`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-30 — 128 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_12816_xauusd_4h_kalman_efficiency_trend_40_3_0_25_3_30_lo` | XAUUSD | 4h | long_only | +71.3% | $+7,134 | +11.4% | 15.3% | 0.93 | 1.41 | 58 | 46.5% | 2.44 | +96.3% |
| `alpha_12820_xauusd_1h_kalman_efficiency_trend_28_3_0_4_3_30_lo` | XAUUSD | 1h | long_only | +12.0% | $+1,198 | +2.9% | 24.5% | 0.29 | 0.38 | 153 | 40.5% | 1.18 | +96.7% |
| `alpha_12822_xauusd_4h_vwap_volume_dislocation_72_1_6_1_25_absorp` | XAUUSD | 4h | long_only | +4.3% | $+425 | +0.8% | 10.9% | 0.15 | 0.23 | 95 | 43.2% | 1.13 | +96.3% |
| `alpha_12825_xauusd_30m_comp_kalman_eff_prev_day_h_agree_so_eod21` | XAUUSD | 30m | short_only | +0.3% | $+32 | +0.1% | 2.0% | 0.09 | 0.13 | 37 | 48.6% | 1.08 | +76.6% |
| `alpha_12835_xauusd_30m_gp_ema20_min2_sub_ret_32_ef_0_45_so_eod21` | XAUUSD | 30m | short_only | +0.3% | $+33 | +0.1% | 5.9% | 0.05 | 0.06 | 117 | 48.7% | 1.02 | +76.6% |
| `alpha_12840_xauusd_30m_kalman_efficiency_trend_18_3_0_25_3_30_lo` | XAUUSD | 30m | long_only | +3.5% | $+351 | +1.2% | 25.4% | 0.15 | 0.21 | 408 | 34.6% | 1.05 | +76.6% |
| `alpha_12843_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | XAUUSD | 15m | short_only | +26.2% | $+2,622 | +9.9% | 13.9% | 0.99 | 1.70 | 199 | 52.3% | 1.37 | +50.0% |
| `alpha_12847_xauusd_15m_prev_day_hl_intraday_13_21_sweep_fade_16` | XAUUSD | 15m | short_only | +6.8% | $+680 | +2.7% | 7.4% | 0.66 | 0.96 | 253 | 54.5% | 1.21 | +50.0% |
| `alpha_12853_xauusd_5m_asia_range_breakout_0_6_18_1_2_so_eod18` | XAUUSD | 5m | short_only | +8.6% | $+857 | +5.7% | 14.9% | 0.64 | 1.07 | 222 | 43.7% | 1.17 | +7.4% |
| `alpha_12855_xauusd_30m_gp_ema20_min2_mul_ret_32_wi_0_3_ls_eod22` | XAUUSD | 30m | long_short | +2.0% | $+200 | +0.7% | 13.9% | 0.11 | 0.20 | 363 | 43.8% | 1.03 | +76.6% |
| `alpha_12856_ethusdt_30m_gp_ema20_min2_add_ret_32_wi_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +25.8% | $+2,575 | +7.9% | 10.5% | 0.69 | 1.55 | 82 | 51.2% | 1.50 | -30.7% |
| `alpha_12867_ethusdt_1h_gp_ema20_add_mul_eff_16_ret_0_35_so` | ETHUSDT | 1h | short_only | +45.2% | $+4,519 | +9.8% | 18.9% | 0.57 | 1.00 | 78 | 43.6% | 1.49 | +31.5% |
| `alpha_12870_ethusdt_15m_asia_range_breakout_0_7_17_1_2_lo_eod17` | ETHUSDT | 15m | long_only | +10.4% | $+1,040 | +4.1% | 10.9% | 0.48 | 0.92 | 97 | 45.4% | 1.30 | -49.8% |
| `alpha_12886_ethusdt_15m_intraday_orb_7_0_60_20_0_0_1_0_breakout` | ETHUSDT | 15m | long_short | +38.9% | $+3,887 | +14.3% | 23.0% | 0.60 | 1.22 | 694 | 36.5% | 1.10 | -49.8% |
| `alpha_12918_ethusdt_5m_intraday_orb_13_30_30_21_0_0_0_0_breakout` | ETHUSDT | 5m | long_short | +18.3% | $+1,830 | +12.1% | 31.1% | 0.50 | 0.96 | 530 | 40.2% | 1.08 | -38.1% |
| `alpha_12920_ethusdt_15m_asia_range_breakout_0_7_17_1_2_so_eod17` | ETHUSDT | 15m | short_only | +2.6% | $+259 | +1.0% | 10.7% | 0.17 | 0.31 | 62 | 38.7% | 1.11 | -49.8% |
| `alpha_12944_nasdaq_15m_overnight_gap_intraday_20_13_21_0_8_4_5_2` | NASDAQ | 15m | long_only | +4.7% | $+467 | +6.4% | 5.6% | 0.75 | 1.04 | 45 | 55.6% | 1.32 | +15.6% |
| `alpha_13017_xauusd_4h_kalman_efficiency_trend_40_3_0_4_3_30_lo` | XAUUSD | 4h | long_only | +65.0% | $+6,503 | +10.6% | 14.9% | 0.93 | 1.42 | 43 | 51.2% | 2.88 | +96.3% |
| `alpha_13021_xauusd_1h_kalman_efficiency_trend_28_3_0_55_3_30_lo` | XAUUSD | 1h | long_only | +7.1% | $+714 | +1.7% | 22.2% | 0.21 | 0.26 | 117 | 45.3% | 1.15 | +96.7% |
| `alpha_13033_xauusd_30m_asymmetric_semivariance_24_0_32_contraria` | XAUUSD | 30m | long_only | +10.7% | $+1,072 | +3.4% | 32.3% | 0.30 | 0.38 | 825 | 59.3% | 1.07 | +76.6% |
| `alpha_13036_xauusd_15m_asia_range_breakout_0_6_18_0_0_so_eod18` | XAUUSD | 15m | short_only | +14.8% | $+1,476 | +5.8% | 14.4% | 0.59 | 0.97 | 414 | 42.8% | 1.16 | +50.0% |
| `alpha_13039_xauusd_30m_kalman_efficiency_trend_18_3_0_4_3_30_lo` | XAUUSD | 30m | long_only | +19.0% | $+1,900 | +6.0% | 23.3% | 0.48 | 0.64 | 313 | 39.6% | 1.19 | +76.6% |
| `alpha_13057_xauusd_1h_kalman_efficiency_trend_28_3_0_4_3_30_ls` | XAUUSD | 1h | long_short | +9.0% | $+905 | +2.2% | 28.6% | 0.22 | 0.31 | 279 | 38.0% | 1.09 | +96.7% |
| `alpha_13060_xauusd_30m_gp_ema20_eff_32_0_35_so_eod20` | XAUUSD | 30m | short_only | +2.8% | $+283 | +0.9% | 8.0% | 0.20 | 0.35 | 91 | 44.0% | 1.12 | +76.6% |
| `alpha_13065_xauusd_4h_kalman_efficiency_trend_40_3_0_55_3_30_lo` | XAUUSD | 4h | long_only | +43.0% | $+4,301 | +7.4% | 12.7% | 0.73 | 1.11 | 34 | 50.0% | 2.74 | +96.3% |
| `alpha_13075_xauusd_4h_vwap_volume_dislocation_72_2_0_1_45_absorp` | XAUUSD | 4h | long_only | +9.2% | $+922 | +1.8% | 9.7% | 0.39 | 0.62 | 45 | 55.6% | 1.51 | +96.3% |
| `alpha_13085_xauusd_30m_kalman_efficiency_trend_18_3_0_55_3_30_lo` | XAUUSD | 30m | long_only | +13.7% | $+1,366 | +4.3% | 21.0% | 0.38 | 0.50 | 256 | 41.4% | 1.17 | +76.6% |
| `alpha_13086_ethusdt_30m_gp_ema20_min2_diff4_ret_16_0_45_so_eod21` | ETHUSDT | 30m | short_only | +25.9% | $+2,591 | +8.0% | 13.1% | 0.66 | 1.11 | 133 | 47.4% | 1.32 | -30.7% |
| `alpha_13096_ethusdt_5m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | ETHUSDT | 5m | long_only | +3.0% | $+297 | +2.0% | 41.5% | 0.22 | 0.35 | 255 | 43.5% | 1.06 | -38.1% |
| `alpha_13098_ethusdt_15m_intraday_orb_7_0_60_20_0_0_0_0_retest_1` | ETHUSDT | 15m | long_short | +32.4% | $+3,239 | +12.1% | 25.7% | 0.49 | 0.89 | 834 | 39.3% | 1.08 | -49.8% |
| `alpha_13104_ethusdt_15m_asia_range_breakout_0_7_17_1_2_ls_eod17` | ETHUSDT | 15m | long_short | +15.2% | $+1,517 | +5.9% | 14.1% | 0.53 | 1.02 | 137 | 43.8% | 1.27 | -49.8% |
| `alpha_13111_ethusdt_15m_gp_ema20_min2_gt05_volr_8_3_0_3_ls` | ETHUSDT | 15m | long_short | +14.7% | $+1,470 | +5.7% | 21.8% | 0.42 | 0.72 | 163 | 43.6% | 1.16 | -49.8% |
| `alpha_13112_ethusdt_5m_intraday_orb_13_30_30_21_0_15_1_5_breakou` | ETHUSDT | 5m | long_short | +32.2% | $+3,219 | +20.8% | 19.0% | 0.76 | 1.56 | 447 | 40.3% | 1.14 | -38.1% |
| `alpha_13114_ethusdt_15m_prev_day_hl_intraday_13_21_breakout_24_2` | ETHUSDT | 15m | long_only | +2.6% | $+258 | +1.0% | 19.0% | 0.16 | 0.28 | 303 | 42.6% | 1.04 | -49.8% |
| `alpha_13122_ethusdt_5m_asia_range_breakout_1_8_21_0_0_ls_eod21` | ETHUSDT | 5m | long_short | +70.3% | $+7,029 | +43.4% | 34.5% | 1.02 | 1.71 | 503 | 46.1% | 1.18 | -38.1% |
| `alpha_13132_ethusdt_15m_gp_ema20_min2_mul_eff_8_vol_0_35_so_eod2` | ETHUSDT | 15m | short_only | +6.7% | $+672 | +2.7% | 48.4% | 0.26 | 0.43 | 867 | 38.3% | 1.04 | -49.8% |
| `alpha_13138_ethusdt_15m_overnight_gap_intraday_20_13_21_0_8_4_5` | ETHUSDT | 15m | short_only | +38.2% | $+3,821 | +14.1% | 24.8% | 0.65 | 0.96 | 296 | 49.0% | 1.19 | -49.8% |
| `alpha_13226_gsr_1h_gsr_nuclear_decay_cascade_mv_cvd_pyr3_240_48` | GSR | 1h | short_only | +3.0% | $+241 | +0.7% | 2.2% | 0.63 | 1.28 | 154 | 46.1% | 1.68 | +14.3% |
| `alpha_13244_gsr_1h_gsr_ou_halflife_ols_vt_pyr3_240_1_7_0_15_6_0` | GSR | 1h | long_only | +3.1% | $+247 | +0.8% | 3.5% | 0.48 | 0.81 | 199 | 36.2% | 1.50 | +14.3% |
| `alpha_13254_gsr_4h_gsr_quantum_potential_well_ols_cvd_80_1_7_0_2` | GSR | 4h | short_only | +2.9% | $+230 | +0.7% | 4.2% | 0.30 | 0.49 | 41 | 51.2% | 1.31 | +15.1% |
| `alpha_13255_gsr_30m_gp_ema20_min2_mul_ret_8_vol_0_45_vp_ls_eod21` | GSR | 30m | long_short | +0.1% | $+8 | +0.0% | 0.8% | 0.06 | 0.09 | 40 | 45.0% | 1.06 | +14.2% |
| `alpha_13264_gsr_4h_gsr_coint_residual_kf_kalman_80_2_0_0_15_0_55` | GSR | 4h | long_only | +2.3% | $+183 | +0.6% | 4.4% | 0.23 | 0.33 | 36 | 72.2% | 1.29 | +15.1% |
| `alpha_13272_gsr_1h_gsr_nuclear_decay_cascade_mv_vt_pyr3_240_48_1` | GSR | 1h | long_only | +0.3% | $+21 | +0.1% | 4.0% | 0.06 | 0.09 | 200 | 36.0% | 1.04 | +14.3% |
| `alpha_13276_gsr_4h_gsr_squeeze_breakout_atr_cvd_20_2_0_1_5_4_12` | GSR | 4h | long_only | +3.0% | $+242 | +0.7% | 2.1% | 0.57 | 0.83 | 41 | 48.8% | 1.80 | +15.1% |
| `alpha_13290_xauusd_30m_comp_kalman_eff_intraday_s_filter_lo_eod2` | XAUUSD | 30m | long_only | +0.8% | $+81 | +0.3% | 11.3% | 0.08 | 0.25 | 366 | 36.9% | 1.04 | +73.7% |
| `alpha_13291_xauusd_4h_kalman_efficiency_trend_40_5_0_25_3_30_lo` | XAUUSD | 4h | long_only | +65.6% | $+6,563 | +10.6% | 20.1% | 0.82 | 1.18 | 62 | 50.0% | 2.27 | +93.1% |
| `alpha_13295_xauusd_1h_kalman_efficiency_trend_28_5_0_25_3_30_lo` | XAUUSD | 1h | long_only | +17.3% | $+1,731 | +4.1% | 22.3% | 0.36 | 0.49 | 221 | 39.8% | 1.18 | +93.5% |
| `alpha_13308_xauusd_5m_asia_range_breakout_0_6_18_0_0_ls_eod18` | XAUUSD | 5m | long_short | +20.0% | $+2,003 | +13.1% | 13.0% | 0.85 | 1.25 | 483 | 48.9% | 1.16 | +5.7% |
| `alpha_13315_xauusd_30m_kalman_efficiency_trend_18_5_0_25_3_30_lo` | XAUUSD | 30m | long_only | +14.7% | $+1,471 | +4.7% | 23.6% | 0.37 | 0.54 | 425 | 35.8% | 1.12 | +73.7% |
| `alpha_13329_xauusd_1h_gp_ema20_add_max2_ret_32_vo_0_5_lo` | XAUUSD | 1h | long_only | +45.5% | $+4,550 | +9.8% | 16.7% | 1.00 | 1.66 | 137 | 45.3% | 1.81 | +93.5% |
| `alpha_13333_xauusd_1h_kalman_efficiency_trend_28_3_0_55_3_30_ls` | XAUUSD | 1h | long_short | +1.2% | $+119 | +0.3% | 25.3% | 0.09 | 0.13 | 216 | 42.1% | 1.04 | +93.5% |
| `alpha_13339_xauusd_4h_kalman_efficiency_trend_40_5_0_4_3_30_lo` | XAUUSD | 4h | long_only | +62.6% | $+6,264 | +10.2% | 17.7% | 0.83 | 1.19 | 52 | 46.1% | 2.50 | +93.1% |
| `alpha_13356_xauusd_5m_asia_range_breakout_0_7_17_0_8_lo_eod17` | XAUUSD | 5m | long_only | +1.6% | $+162 | +1.1% | 5.9% | 0.23 | 0.33 | 143 | 49.6% | 1.08 | +5.7% |
| `alpha_13359_xauusd_30m_kalman_efficiency_trend_18_5_0_4_3_30_lo` | XAUUSD | 30m | long_only | +29.7% | $+2,969 | +9.0% | 25.5% | 0.65 | 0.93 | 346 | 39.6% | 1.25 | +73.7% |
| `alpha_13372_ethusdt_15m_intraday_orb_7_0_60_20_0_15_1_5_retest_1` | ETHUSDT | 15m | long_short | +16.8% | $+1,680 | +6.5% | 28.4% | 0.35 | 0.64 | 750 | 39.3% | 1.06 | -49.8% |
| `alpha_13386_ethusdt_5m_overnight_gap_intraday_20_13_21_0_8_4_5_2` | ETHUSDT | 5m | long_short | +8.5% | $+850 | +5.7% | 28.6% | 0.35 | 0.52 | 388 | 50.0% | 1.06 | -38.1% |
| `alpha_13388_ethusdt_15m_asia_range_breakout_0_7_17_1_8_lo_eod17` | ETHUSDT | 15m | long_only | +5.4% | $+539 | +2.2% | 21.7% | 0.21 | 0.38 | 213 | 41.3% | 1.07 | -49.8% |
| `alpha_13390_ethusdt_5m_intraday_orb_13_30_30_21_0_0_1_0_breakout` | ETHUSDT | 5m | long_short | +13.4% | $+1,335 | +8.9% | 23.4% | 0.46 | 0.98 | 351 | 37.9% | 1.09 | -38.1% |
| `alpha_13392_ethusdt_30m_gp_ema20_min2_eff_16_mul_fu_0_35_so_eod2` | ETHUSDT | 30m | short_only | +17.5% | $+1,747 | +5.5% | 46.1% | 0.32 | 0.57 | 715 | 39.6% | 1.07 | -30.7% |
| `alpha_13397_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_absor` | ETHUSDT | 30m | long_only | +11.4% | $+1,140 | +3.7% | 9.6% | 0.47 | 0.64 | 107 | 57.0% | 1.23 | -30.7% |
| `alpha_13404_ethusdt_30m_intraday_cvd_imbalance_0_7_21_24_1_8_18` | ETHUSDT | 30m | long_only | +29.2% | $+2,920 | +8.9% | 34.9% | 0.44 | 0.89 | 639 | 39.3% | 1.10 | -30.7% |
| `alpha_13418_ethusdt_5m_intraday_orb_7_0_30_19_0_0_1_0_breakout_1` | ETHUSDT | 5m | short_only | +4.5% | $+447 | +3.0% | 23.8% | 0.24 | 0.55 | 410 | 28.3% | 1.04 | -38.1% |
| `alpha_13436_ethusdt_15m_intraday_orb_7_0_60_20_0_0_0_0_breakout` | ETHUSDT | 15m | short_only | +7.8% | $+784 | +3.1% | 28.9% | 0.25 | 0.46 | 692 | 37.9% | 1.04 | -49.8% |
| `alpha_13448_nasdaq_15m_overnight_gap_intraday_6_13_21_0_3_4_5_0` | NASDAQ | 15m | long_only | +7.2% | $+715 | +9.9% | 6.5% | 1.16 | 1.46 | 78 | 69.2% | 1.35 | +15.6% |
| `alpha_13486_nasdaq_30m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | NASDAQ | 30m | long_short | +6.2% | $+617 | +8.5% | 9.8% | 0.57 | 0.84 | 127 | 49.6% | 1.13 | +15.4% |
| `alpha_13539_gsr_1h_gsr_nuclear_decay_cascade_vp_vt_pyr3_240_48_1` | GSR | 1h | long_short | +3.4% | $+273 | +0.8% | 2.3% | 0.55 | 0.89 | 270 | 37.8% | 1.36 | +14.3% |
| `alpha_13547_gsr_4h_damped_oscillator_reversion_mv_36_14_1_0_1_8` | GSR | 4h | long_short | +3.4% | $+269 | +0.8% | 9.0% | 0.19 | 0.26 | 235 | 56.2% | 1.09 | +15.1% |
| `alpha_13551_gsr_4h_gsr_quantum_potential_well_kf_cvd_80_1_7_0_2` | GSR | 4h | long_only | +3.2% | $+252 | +0.8% | 12.2% | 0.25 | 0.36 | 42 | 61.9% | 1.27 | +15.1% |
| `alpha_13575_gsr_4h_gsr_ou_halflife_tls_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | +7.1% | $+570 | +1.7% | 6.2% | 0.42 | 0.64 | 137 | 49.6% | 1.25 | +15.1% |
| `alpha_13589_gsr_4h_gsr_zscore_reversion_tls_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | long_only | +5.8% | $+461 | +1.4% | 7.6% | 0.39 | 0.56 | 72 | 66.7% | 1.35 | +15.1% |
| `alpha_13601_xauusd_4h_kalman_efficiency_trend_40_5_0_55_3_30_lo` | XAUUSD | 4h | long_only | +54.5% | $+5,453 | +9.1% | 17.1% | 0.77 | 1.10 | 44 | 45.5% | 2.58 | +93.1% |
| `alpha_13607_xauusd_1h_kalman_efficiency_trend_28_5_0_4_3_30_lo` | XAUUSD | 1h | long_only | +2.3% | $+232 | +0.6% | 24.2% | 0.11 | 0.15 | 183 | 38.8% | 1.05 | +93.5% |
| `alpha_13618_xauusd_5m_asia_range_breakout_0_6_18_0_8_ls_eod18` | XAUUSD | 5m | long_short | +15.2% | $+1,518 | +10.0% | 9.2% | 1.10 | 1.82 | 261 | 47.5% | 1.32 | +5.7% |
| `alpha_13627_xauusd_30m_gp_ema20_max2_ema20_wick_4_0_3_ls` | XAUUSD | 30m | long_short | +25.0% | $+2,497 | +7.7% | 20.0% | 0.53 | 0.73 | 390 | 41.0% | 1.20 | +73.7% |
| `alpha_13628_xauusd_15m_prev_day_hl_intraday_7_21_breakout_16_2_l` | XAUUSD | 15m | long_short | +1.3% | $+134 | +0.5% | 10.8% | 0.10 | 0.15 | 680 | 42.2% | 1.02 | +47.5% |
| `alpha_13635_xauusd_30m_kalman_efficiency_trend_18_5_0_55_3_30_lo` | XAUUSD | 30m | long_only | +26.3% | $+2,630 | +8.1% | 23.0% | 0.61 | 0.86 | 296 | 40.9% | 1.26 | +73.7% |
| `alpha_13651_xauusd_4h_kalman_efficiency_trend_40_8_0_25_3_30_lo` | XAUUSD | 4h | long_only | +71.3% | $+7,130 | +11.4% | 19.3% | 0.85 | 1.21 | 63 | 44.4% | 2.34 | +93.1% |
| `alpha_13670_xauusd_5m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | XAUUSD | 5m | long_short | +6.3% | $+630 | +4.2% | 13.4% | 0.36 | 0.53 | 376 | 49.2% | 1.07 | +5.7% |
| `alpha_13675_xauusd_1h_kalman_efficiency_trend_28_5_0_55_3_30_lo` | XAUUSD | 1h | long_only | +10.4% | $+1,038 | +2.5% | 22.7% | 0.26 | 0.34 | 152 | 44.1% | 1.15 | +93.5% |
| `alpha_13688_ethusdt_15m_intraday_orb_7_0_60_20_0_0_1_0_retest_1` | ETHUSDT | 15m | long_only | +1.0% | $+97 | +0.4% | 25.0% | 0.13 | 0.25 | 478 | 38.3% | 1.03 | -51.0% |
| `alpha_13695_ethusdt_1h_gp_ema20_min2_add_ret_32_wi_0_3_ls` | ETHUSDT | 1h | long_short | +109.5% | $+10,948 | +20.3% | 25.9% | 0.79 | 1.36 | 168 | 43.5% | 1.44 | +28.4% |
| `alpha_13704_ethusdt_30m_intraday_cvd_imbalance_0_7_21_24_1_8_18` | ETHUSDT | 30m | long_short | +90.0% | $+9,001 | +23.8% | 39.7% | 0.72 | 1.26 | 1,357 | 39.8% | 1.11 | -32.3% |
| `alpha_13710_ethusdt_15m_session_gated_reversal_7_13_14_28_0_72_0` | ETHUSDT | 15m | long_short | +16.2% | $+1,618 | +6.3% | 12.4% | 0.57 | 0.79 | 319 | 53.9% | 1.15 | -51.0% |
| `alpha_13712_ethusdt_5m_intraday_orb_13_30_30_21_0_0_1_0_breakout` | ETHUSDT | 5m | long_only | +8.9% | $+894 | +6.0% | 15.4% | 0.37 | 0.84 | 263 | 37.3% | 1.09 | -39.5% |
| `alpha_13723_ethusdt_1h_gp_sub_ema20_ret_4_min2_gt0_0_3_ls` | ETHUSDT | 1h | long_short | +29.7% | $+2,974 | +6.7% | 30.1% | 0.40 | 0.73 | 392 | 37.5% | 1.14 | +28.4% |
| `alpha_13732_ethusdt_15m_gp_ema20_min2_mul_ret_8_vol_0_45_so_eod2` | ETHUSDT | 15m | short_only | +22.5% | $+2,254 | +8.6% | 24.1% | 0.53 | 1.04 | 159 | 40.2% | 1.26 | -51.0% |
| `alpha_13742_ethusdt_5m_intraday_orb_13_30_30_21_0_0_0_0_retest_1` | ETHUSDT | 5m | long_only | +8.1% | $+809 | +5.4% | 16.9% | 0.35 | 0.61 | 333 | 42.0% | 1.07 | -39.5% |
| `alpha_13751_ethusdt_15m_gp_ema20_min2_ema8_ret_32_n_0_3_ls` | ETHUSDT | 15m | long_short | +17.7% | $+1,768 | +6.8% | 43.9% | 0.36 | 0.62 | 677 | 38.1% | 1.07 | -51.0% |
| `alpha_13756_ethusdt_15m_intraday_orb_7_0_60_20_0_15_1_5_breakout` | ETHUSDT | 15m | short_only | +31.2% | $+3,116 | +11.6% | 27.5% | 0.52 | 0.95 | 617 | 40.8% | 1.09 | -51.0% |
| `alpha_13803_nasdaq_30m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | NASDAQ | 30m | long_short | +10.7% | $+1,070 | +14.9% | 6.0% | 1.18 | 1.94 | 48 | 58.3% | 1.49 | +14.6% |
| `alpha_13831_nasdaq_30m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | NASDAQ | 30m | long_only | +9.4% | $+938 | +13.0% | 7.1% | 1.16 | 1.79 | 67 | 49.2% | 1.41 | +14.6% |
| `alpha_13838_gsr_4h_gsr_vol_spread_divergence_atr_cvd_24_72_24_1` | GSR | 4h | long_short | +1.5% | $+118 | +0.4% | 3.6% | 0.22 | 0.31 | 53 | 52.8% | 1.19 | +15.1% |
| `alpha_13842_gsr_4h_gsr_coint_residual_ols_kalman_60_1_8_0_2_0_55` | GSR | 4h | short_only | +0.4% | $+33 | +0.1% | 4.2% | 0.05 | 0.07 | 63 | 57.1% | 1.03 | +15.1% |
| `alpha_13858_gsr_4h_gsr_quantum_potential_well_vp_80_1_7_0_2_0_15` | GSR | 4h | long_only | +4.2% | $+332 | +1.0% | 13.6% | 0.28 | 0.39 | 42 | 66.7% | 1.29 | +15.1% |
| `alpha_13866_gsr_1h_gsr_ou_halflife_mv_vt_pyr3_240_1_7_0_15_6_0_1` | GSR | 1h | long_only | +1.9% | $+148 | +0.5% | 3.5% | 0.28 | 0.44 | 199 | 35.2% | 1.24 | +14.3% |
| `alpha_13872_gsr_4h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 4h | long_short | +1.8% | $+140 | +0.4% | 10.3% | 0.11 | 0.15 | 235 | 57.9% | 1.05 | +15.1% |
| `alpha_13878_gsr_4h_donchian_breakout_dn_20_8_hw60_lo` | GSR | 4h | long_only | +0.3% | $+25 | +0.1% | 15.0% | 0.04 | 0.07 | 80 | 41.2% | 1.01 | +15.1% |
| `alpha_13939_gsr_4h_gsr_ou_halflife_ols_cvd_zp4_48_1_6_0_15_2_0_3` | GSR | 4h | long_only | +5.3% | $+421 | +1.3% | 0.8% | 1.24 | 2.89 | 132 | 59.1% | 3.25 | +13.8% |
| `alpha_13940_gsr_4h_gsr_ou_halflife_ols_cvd_48_1_6_0_15_2_0_30_0` | GSR | 4h | long_only | +10.7% | $+855 | +2.6% | 2.1% | 1.26 | 2.49 | 55 | 61.8% | 2.83 | +13.8% |
| `alpha_13941_gsr_4h_gsr_nuclear_decay_cascade_ols_cvd_zp4_60_14_1` | GSR | 4h | long_short | +3.2% | $+259 | +0.8% | 0.7% | 1.01 | 2.21 | 168 | 49.4% | 2.04 | +13.8% |
| `alpha_13943_xauusd_4h_kalman_efficiency_trend_40_8_0_4_3_30_lo` | XAUUSD | 4h | long_only | +51.9% | $+5,193 | +8.7% | 22.5% | 0.69 | 0.97 | 60 | 40.0% | 1.99 | +93.1% |
| `alpha_13949_xauusd_1h_kalman_efficiency_trend_28_8_0_25_3_30_lo` | XAUUSD | 1h | long_only | +34.6% | $+3,464 | +7.7% | 20.2% | 0.59 | 0.82 | 222 | 41.9% | 1.31 | +93.5% |
| `alpha_13956_xauusd_5m_asia_range_breakout_0_6_18_1_8_so_eod18` | XAUUSD | 5m | short_only | +25.6% | $+2,557 | +16.6% | 10.2% | 1.44 | 2.73 | 255 | 45.5% | 1.41 | +5.7% |
| `alpha_13964_xauusd_15m_prev_day_hl_intraday_7_21_breakout_24_2_l` | XAUUSD | 15m | long_short | +20.0% | $+2,004 | +7.7% | 11.2% | 0.65 | 0.97 | 656 | 45.0% | 1.13 | +47.5% |
| `alpha_13975_xauusd_30m_kalman_efficiency_trend_18_8_0_25_3_30_lo` | XAUUSD | 30m | long_only | +39.0% | $+3,900 | +11.6% | 21.4% | 0.87 | 1.60 | 436 | 34.4% | 1.26 | +73.7% |
| `alpha_13991_xauusd_4h_kalman_efficiency_trend_40_8_0_25_3_30_ls` | XAUUSD | 4h | long_short | +32.1% | $+3,212 | +5.7% | 24.8% | 0.41 | 0.58 | 125 | 39.2% | 1.30 | +93.1% |
| `alpha_13996_xauusd_15m_prev_day_hl_intraday_13_21_breakout_10_1` | XAUUSD | 15m | long_short | +1.1% | $+109 | +0.4% | 9.9% | 0.09 | 0.15 | 538 | 44.2% | 1.02 | +47.5% |
| `alpha_14015_xauusd_1h_kalman_efficiency_trend_28_8_0_4_3_30_lo` | XAUUSD | 1h | long_only | +21.4% | $+2,138 | +5.0% | 20.0% | 0.42 | 0.58 | 195 | 40.0% | 1.23 | +93.5% |
| `alpha_14034_ethusdt_30m_asia_range_breakout_0_7_20_0_8_ls_eod20` | ETHUSDT | 30m | long_short | +2.3% | $+229 | +0.8% | 12.1% | 0.15 | 0.37 | 64 | 40.6% | 1.14 | -32.3% |
| `alpha_14035_ethusdt_1h_gp_ema20_sub_ret_32_max2_ef_0_3_ls` | ETHUSDT | 1h | long_short | +7.5% | $+747 | +1.8% | 27.1% | 0.19 | 0.30 | 175 | 50.3% | 1.09 | +28.4% |
| `alpha_14041_ethusdt_5m_gp_ema20_min2_max2_volr_8_3_0_5_lo` | ETHUSDT | 5m | long_only | +4.5% | $+449 | +3.0% | 12.1% | 0.35 | 0.55 | 54 | 42.6% | 1.18 | -39.5% |
| `alpha_14046_ethusdt_30m_intraday_cvd_imbalance_0_13_21_16_1_6_14` | ETHUSDT | 30m | long_short | +0.3% | $+29 | +0.1% | 40.4% | 0.19 | 0.31 | 1,385 | 38.6% | 1.03 | -32.3% |
| `alpha_14056_ethusdt_15m_asia_range_breakout_1_8_21_0_0_so_eod21` | ETHUSDT | 15m | short_only | +86.5% | $+8,654 | +28.8% | 24.4% | 0.92 | 1.46 | 478 | 46.9% | 1.22 | -51.0% |
| `alpha_14070_ethusdt_30m_asia_range_breakout_0_7_20_0_0_so_eod20` | ETHUSDT | 30m | short_only | +39.6% | $+3,956 | +11.7% | 35.4% | 0.51 | 0.80 | 555 | 46.0% | 1.12 | -32.3% |
| `alpha_14076_ethusdt_30m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 30m | long_short | +102.8% | $+10,280 | +26.5% | 42.8% | 0.79 | 1.22 | 729 | 49.2% | 1.15 | -32.3% |
| `alpha_14078_ethusdt_5m_asia_range_breakout_0_7_17_0_8_lo_eod17` | ETHUSDT | 5m | long_only | +6.3% | $+633 | +4.2% | 4.2% | 0.56 | 2.02 | 43 | 39.5% | 1.61 | -39.5% |
| `alpha_14080_ethusdt_30m_intraday_cvd_imbalance_0_7_21_24_1_8_18` | ETHUSDT | 30m | short_only | +47.1% | $+4,707 | +13.7% | 26.0% | 0.57 | 1.00 | 718 | 40.2% | 1.11 | -32.3% |
| `alpha_14098_ethusdt_15m_intraday_orb_7_0_60_20_0_0_1_0_breakout` | ETHUSDT | 15m | short_only | +54.8% | $+5,481 | +19.4% | 24.8% | 0.82 | 1.68 | 541 | 37.9% | 1.17 | -51.0% |
| `alpha_14101_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | long_only | +7.4% | $+744 | +10.3% | 4.0% | 1.59 | 2.33 | 52 | 61.5% | 1.58 | +14.8% |
| `alpha_14108_nasdaq_1h_gp_ema20_add_max2_ret_32_wi_0_3_ls` | NASDAQ | 1h | long_short | +3.5% | $+350 | +4.8% | 10.7% | 0.42 | 0.65 | 62 | 41.9% | 1.15 | +14.6% |
| `alpha_14143_nasdaq_5m_overnight_gap_intraday_6_13_21_0_3_4_5_0_f` | NASDAQ | 5m | long_only | +4.0% | $+396 | +5.4% | 7.1% | 0.67 | 0.80 | 87 | 69.0% | 1.18 | +14.7% |
| `alpha_14180_gsr_4h_gsr_vol_spread_divergence_ols_cvd_24_72_24_1` | GSR | 4h | long_short | +2.4% | $+190 | +0.6% | 3.0% | 0.34 | 0.51 | 53 | 54.7% | 1.36 | +15.1% |
| `alpha_14204_gsr_1h_gsr_ou_halflife_mv_vt_pyr3_240_1_7_0_15_6_0_1` | GSR | 1h | short_only | +3.3% | $+265 | +0.8% | 2.2% | 0.58 | 1.10 | 171 | 42.7% | 1.53 | +14.3% |
| `alpha_14212_gsr_4h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 4h | long_only | +1.4% | $+114 | +0.4% | 8.7% | 0.11 | 0.15 | 117 | 62.4% | 1.07 | +15.1% |
| `alpha_14234_gsr_4h_gsr_squeeze_breakout_tls_cvd_20_2_0_1_5_4_12` | GSR | 4h | long_only | +2.7% | $+216 | +0.7% | 2.1% | 0.49 | 0.72 | 41 | 48.8% | 1.67 | +15.1% |
| `alpha_14236_gsr_1h_gsr_nuclear_decay_cascade_mv_vt_pyr3_240_48_1` | GSR | 1h | short_only | +4.5% | $+361 | +1.1% | 2.2% | 0.79 | 1.64 | 154 | 46.1% | 1.88 | +14.3% |
| `alpha_14238_gsr_4h_gsr_ou_halflife_kf_48_2_2_0_0_2_0_60_0_hw48_l` | GSR | 4h | long_only | +5.0% | $+401 | +1.2% | 3.8% | 0.54 | 0.86 | 43 | 53.5% | 1.59 | +15.1% |
| `alpha_14249_gsr_30m_gp_add_ema20_neg_ret_4_min2_0_45_kf_ls_eod21` | GSR | 30m | long_short | +0.8% | $+65 | +0.2% | 2.6% | 0.14 | 0.22 | 203 | 46.3% | 1.06 | +14.2% |

## 2. Cumulative Top-9 Ranking Board (Full Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | Sharpe | Return | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo` | XAUUSD | 5m | 2.31 | +7.3% | 2.1% | 33 | 0.46 | `2026-12-16` |
| **#2** | `alpha_2537_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.84 | +13.3% | 4.3% | 35 | 0.00 | `2026-12-11` |
| **#3** | `alpha_14846_xauusd_5m_intraday_orb_0_0_60_18_0_0_0_0_breakout_1` | XAUUSD | 5m | 1.81 | +60.2% | 10.4% | 540 | 0.24 | `2026-12-31` |
| **#4** | `alpha_2571_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.65 | +13.5% | 4.6% | 35 | 0.00 | `2026-12-11` |
| **#5** | `alpha_7145_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 4h | 1.64 | +9.5% | 3.3% | 84 | 0.00 | `2026-12-20` |
| **#6** | `alpha_335_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_lo` | NASDAQ | 30m | 1.64 | +7.0% | 5.2% | 47 | 0.00 | `2026-11-28` |
| **#7** | `alpha_14101_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | 1.59 | +7.4% | 4.0% | 52 | 0.00 | `2026-12-30` |
| **#8** | `alpha_7400_xauusd_30m_gp_ema20_min2_add_ret_32_vo_0_5_lo` | XAUUSD | 30m | 1.49 | +17.7% | 2.7% | 38 | 0.06 | `2026-12-20` |
| **#9** | `alpha_13956_xauusd_5m_asia_range_breakout_0_6_18_1_8_so_eod18` | XAUUSD | 5m | 1.44 | +25.6% | 10.2% | 255 | 0.13 | `2026-12-30` |

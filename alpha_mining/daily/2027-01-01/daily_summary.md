# Alpha_mining — Alpha Mining Daily Summary (2027-01-01)

- **Generated (UTC):** `2027-01-01T22:15:32Z`
- **Models Tested Today:** `108` (`ETHUSDT`: 34, `GSR`: 24, `NASDAQ`: 12, `XAUUSD`: 38) | **Rounds:** `[1, 2, 3, 4, 5]` | **Cumulative Trials (`N_trials`):** `16771`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=16771` trials = `0.233575`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2027-01-01 — 108 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_14182_xauusd_30m_gp_ema20_sub_ret_32_zs24_vo_0_5_lo_eod0` | XAUUSD | 30m | long_only | +13.5% | $+1,354 | +4.3% | 11.2% | 0.50 | 0.77 | 732 | 46.0% | 1.11 | +70.7% |
| `alpha_14198_xauusd_5m_asia_range_breakout_0_6_18_1_2_ls_eod18` | XAUUSD | 5m | long_short | +13.0% | $+1,300 | +8.6% | 10.0% | 0.74 | 1.12 | 379 | 48.0% | 1.15 | +5.8% |
| `alpha_14296_ethusdt_30m_gp_ema20_max2_sub_ret_8_ret_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +47.9% | $+4,790 | +13.9% | 13.2% | 1.28 | 4.70 | 56 | 53.6% | 2.94 | -33.5% |
| `alpha_14297_ethusdt_1h_gp_ema20_add_gt05_volr_8_32_0_35_so` | ETHUSDT | 1h | short_only | +28.1% | $+2,809 | +6.4% | 18.1% | 0.44 | 0.79 | 79 | 46.8% | 1.33 | +33.2% |
| `alpha_15423_ethusdt_30m_intraday_cvd_imbalance_0_13_21_12_1_4_10` | ETHUSDT | 30m | short_only | +0.1% | $+14 | +0.0% | 38.5% | 0.15 | 0.27 | 942 | 35.6% | 1.03 | -33.5% |
| `alpha_14342_nasdaq_1h_gp_ema20_min2_gt05_ret_32_s_0_3_ls` | NASDAQ | 1h | long_short | +2.6% | $+260 | +3.6% | 9.7% | 0.30 | 0.48 | 85 | 44.7% | 1.09 | +13.8% |
| `alpha_14414_gsr_4h_gsr_vol_spread_divergence_tls_cvd_24_72_24_1` | GSR | 4h | long_short | +2.0% | $+160 | +0.5% | 3.3% | 0.29 | 0.42 | 53 | 54.7% | 1.29 | +15.1% |
| `alpha_14446_gsr_1h_gsr_ou_halflife_kf_cvd_pyr3_240_1_7_0_15_6_0` | GSR | 1h | long_only | +2.1% | $+170 | +0.5% | 2.3% | 0.45 | 0.80 | 199 | 35.2% | 1.41 | +14.3% |
| `alpha_15549_xauusd_1h_kalman_efficiency_trend_40_5_0_55_3_30_lo` | XAUUSD | 1h | long_only | +4.2% | $+424 | +1.0% | 22.3% | 0.15 | 0.19 | 125 | 44.0% | 1.09 | +95.4% |
| `alpha_15557_xauusd_15m_kalman_efficiency_trend_18_3_0_55_3_30_lo` | XAUUSD | 15m | long_only | +30.1% | $+3,009 | +11.3% | 14.2% | 1.08 | 2.04 | 465 | 35.5% | 1.28 | +49.2% |
| `alpha_15563_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt` | XAUUSD | 4h | long_short | +2.1% | $+214 | +0.4% | 8.4% | 0.15 | 0.26 | 48 | 45.8% | 1.15 | +93.8% |
| `alpha_15571_xauusd_30m_kalman_efficiency_trend_28_5_0_25_3_30_lo` | XAUUSD | 30m | long_only | +9.9% | $+991 | +3.2% | 24.9% | 0.28 | 0.39 | 317 | 36.9% | 1.11 | +73.1% |
| `alpha_15583_xauusd_1h_vwap_volume_dislocation_20_2_3_1_7_absorpt` | XAUUSD | 1h | short_only | +3.6% | $+362 | +0.9% | 2.9% | 0.51 | 0.72 | 45 | 62.2% | 1.51 | +95.4% |
| `alpha_15585_xauusd_15m_gp_ema20_min2_gt05_ret_32_m_0_3_ls` | XAUUSD | 15m | long_short | +3.7% | $+366 | +1.5% | 2.4% | 0.75 | 1.86 | 59 | 45.8% | 1.85 | +49.2% |
| `alpha_15593_xauusd_4h_vwap_volume_dislocation_72_2_3_1_7_absorpt` | XAUUSD | 4h | long_short | +11.1% | $+1,112 | +2.1% | 7.0% | 0.43 | 0.91 | 46 | 45.6% | 1.50 | +93.8% |
| `alpha_15597_xauusd_5m_comp_kalman_eff_vwap_volum_dip_in_lo` | XAUUSD | 5m | long_only | +0.2% | $+20 | +0.1% | 6.9% | 0.06 | 0.11 | 94 | 31.9% | 1.02 | +7.3% |
| `alpha_15598_xauusd_30m_gp_ema20_sub_sub_ret_32_wic_0_45_so_eod21` | XAUUSD | 30m | short_only | +18.4% | $+1,837 | +5.8% | 9.0% | 0.70 | 1.18 | 345 | 48.1% | 1.23 | +73.1% |
| `alpha_15603_xauusd_30m_kalman_efficiency_trend_28_5_0_4_3_30_lo` | XAUUSD | 30m | long_only | +10.3% | $+1,028 | +3.3% | 19.4% | 0.29 | 0.40 | 261 | 39.1% | 1.13 | +73.1% |
| `alpha_15610_ethusdt_30m_intraday_cvd_imbalance_7_7_20_24_1_8_18` | ETHUSDT | 30m | long_short | +173.9% | $+17,389 | +39.8% | 44.5% | 1.07 | 1.76 | 1,355 | 43.2% | 1.16 | -33.5% |
| `alpha_15617_ethusdt_30m_gp_sub_ema20_ret_4_min2_ltm_0_5_lo` | ETHUSDT | 30m | long_only | +35.9% | $+3,592 | +10.7% | 13.7% | 0.75 | 1.72 | 83 | 51.8% | 1.69 | -33.5% |
| `alpha_15624_ethusdt_15m_asia_range_breakout_0_8_20_0_8_lo_eod20` | ETHUSDT | 15m | long_only | +7.7% | $+773 | +3.1% | 3.9% | 0.64 | 1.69 | 42 | 54.8% | 1.88 | -50.7% |
| `alpha_15630_ethusdt_15m_intraday_orb_7_0_60_20_0_0_0_0_retest_1` | ETHUSDT | 15m | short_only | +29.0% | $+2,905 | +10.9% | 34.3% | 0.48 | 0.86 | 621 | 39.9% | 1.09 | -50.7% |
| `alpha_15652_ethusdt_30m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 30m | long_only | +8.8% | $+880 | +2.8% | 4.6% | 0.50 | 1.61 | 52 | 48.1% | 1.74 | -33.5% |
| `alpha_15653_ethusdt_1h_gp_ema20_min2_gt10_ret_16_r_0_3_ls` | ETHUSDT | 1h | long_short | +29.0% | $+2,901 | +6.6% | 46.3% | 0.36 | 0.54 | 375 | 41.1% | 1.12 | +33.2% |
| `alpha_15659_ethusdt_4h_gp_ema20_min2_max2_ret_8_wi_0_45_so` | ETHUSDT | 4h | short_only | +1.4% | $+143 | +0.3% | 49.1% | 0.13 | 0.19 | 62 | 41.9% | 1.10 | -57.5% |
| `alpha_15700_nasdaq_5m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 5m | long_short | +0.3% | $+34 | +0.5% | 9.8% | 0.10 | 0.13 | 127 | 51.2% | 1.02 | +13.9% |
| `alpha_15765_xauusd_1h_kalman_efficiency_trend_40_8_0_25_3_30_lo` | XAUUSD | 1h | long_only | +40.7% | $+4,071 | +8.9% | 21.7% | 0.67 | 0.92 | 176 | 44.9% | 1.42 | +95.4% |
| `alpha_15777_xauusd_30m_kalman_efficiency_trend_28_5_0_55_3_30_lo` | XAUUSD | 30m | long_only | +11.5% | $+1,155 | +3.7% | 21.6% | 0.33 | 0.45 | 222 | 39.6% | 1.16 | +73.1% |
| `alpha_15798_xauusd_30m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 30m | long_short | +14.0% | $+1,397 | +4.4% | 12.9% | 0.51 | 0.73 | 290 | 54.1% | 1.16 | +73.1% |
| `alpha_15805_xauusd_15m_kalman_efficiency_trend_18_5_0_55_3_30_lo` | XAUUSD | 15m | long_only | +0.7% | $+70 | +0.3% | 22.7% | 0.08 | 0.14 | 577 | 30.7% | 1.02 | +49.2% |
| `alpha_15823_xauusd_1h_kalman_efficiency_trend_40_8_0_4_3_30_lo` | XAUUSD | 1h | long_only | +24.5% | $+2,455 | +5.6% | 21.4% | 0.47 | 0.62 | 159 | 43.4% | 1.29 | +95.4% |
| `alpha_15843_xauusd_30m_kalman_efficiency_trend_28_8_0_25_3_30_lo` | XAUUSD | 30m | long_only | +5.2% | $+524 | +1.7% | 24.9% | 0.19 | 0.26 | 344 | 34.9% | 1.06 | +73.1% |
| `alpha_15850_ethusdt_30m_asia_range_breakout_0_6_18_1_8_ls_eod18` | ETHUSDT | 30m | long_short | +39.1% | $+3,910 | +11.6% | 30.5% | 0.56 | 0.98 | 475 | 44.4% | 1.14 | -33.5% |
| `alpha_15857_ethusdt_1h_gp_ema20_min2_max2_ret_32_v_0_3_ls` | ETHUSDT | 1h | long_short | +80.8% | $+8,083 | +16.0% | 23.6% | 0.96 | 1.83 | 122 | 45.9% | 1.70 | +33.2% |
| `alpha_15864_ethusdt_30m_session_gated_reversal_7_13_8_22_0_78_0` | ETHUSDT | 30m | long_short | +1.8% | $+176 | +0.6% | 11.7% | 0.11 | 0.15 | 230 | 56.1% | 1.04 | -33.5% |
| `alpha_15879_ethusdt_1h_gp_ema20_min2_ema20_ret_32_0_3_ls` | ETHUSDT | 1h | long_short | +11.7% | $+1,173 | +2.8% | 37.1% | 0.25 | 0.40 | 214 | 38.3% | 1.10 | +33.2% |
| `alpha_15896_ethusdt_30m_intraday_cvd_imbalance_7_7_20_24_1_8_18` | ETHUSDT | 30m | short_only | +184.9% | $+18,486 | +41.6% | 25.6% | 1.47 | 2.79 | 656 | 45.1% | 1.34 | -33.5% |
| `alpha_15899_ethusdt_1h_gp_ema20_min2_max2_ret_32_r_0_3_ls` | ETHUSDT | 1h | long_short | +56.2% | $+5,619 | +11.8% | 42.5% | 0.47 | 0.73 | 525 | 37.9% | 1.14 | +33.2% |
| `alpha_15902_ethusdt_30m_session_gated_reversal_7_13_8_22_0_78_0` | ETHUSDT | 30m | short_only | +4.4% | $+437 | +1.4% | 9.3% | 0.25 | 0.33 | 120 | 55.0% | 1.12 | -33.5% |
| `alpha_15904_ethusdt_15m_intraday_orb_7_0_30_19_0_0_1_0_breakout` | ETHUSDT | 15m | long_short | +18.8% | $+1,879 | +7.2% | 28.6% | 0.37 | 0.81 | 804 | 31.2% | 1.06 | -50.7% |
| `alpha_15917_ethusdt_30m_gp_ema20_sub_mul_ret_8_vsur_0_45_so` | ETHUSDT | 30m | short_only | +3.5% | $+353 | +1.2% | 36.8% | 0.16 | 0.26 | 159 | 43.4% | 1.07 | -33.5% |
| `alpha_15918_ethusdt_15m_gp_ema20_add_min2_ret_32_vs_0_45_so_eod2` | ETHUSDT | 15m | short_only | +14.6% | $+1,460 | +5.7% | 17.5% | 0.38 | 0.77 | 227 | 41.0% | 1.14 | -50.7% |
| `alpha_15937_nasdaq_30m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 30m | long_short | +13.6% | $+1,361 | +18.9% | 7.6% | 1.21 | 2.11 | 146 | 45.2% | 1.29 | +13.8% |
| `alpha_15955_nasdaq_15m_overnight_gap_intraday_6_13_21_0_3_4_5_0` | NASDAQ | 15m | long_short | +2.1% | $+207 | +2.8% | 11.3% | 0.26 | 0.38 | 160 | 44.4% | 1.05 | +14.0% |
| `alpha_16020_gsr_1h_gsr_ou_halflife_vp_ddt_pyr3_240_1_9_0_2_6_0_1` | GSR | 1h | long_short | +2.5% | $+201 | +0.6% | 2.4% | 0.38 | 0.58 | 284 | 35.9% | 1.23 | +14.3% |
| `alpha_16022_gsr_1h_gsr_nuclear_decay_cascade_atr_vt_pyr3_240_48` | GSR | 1h | long_only | +0.0% | $+2 | +0.0% | 4.2% | 0.01 | 0.01 | 200 | 34.0% | 1.00 | +14.3% |
| `alpha_16046_gsr_4h_gsr_quantum_potential_well_ols_80_1_7_0_2_0_1` | GSR | 4h | long_only | +9.8% | $+785 | +2.4% | 8.0% | 0.78 | 1.20 | 42 | 59.5% | 2.03 | +15.1% |
| `alpha_16062_gsr_1h_gsr_nuclear_decay_cascade_kf_vt_pyr3_240_48_1` | GSR | 1h | short_only | +5.7% | $+454 | +1.4% | 1.5% | 1.02 | 2.34 | 154 | 46.8% | 2.41 | +14.3% |
| `alpha_16064_gsr_1d_gsr_ou_halflife_dn_cvd_eq3_60_1_7_0_2_2_0_35` | GSR | 1d | long_only | +2.0% | $+160 | +0.5% | 4.1% | 0.26 | 0.42 | 32 | 59.4% | 1.35 | +14.5% |
| `alpha_16074_gsr_4h_gsr_zscore_reversion_kf_36_1_6_0_1_0_0_0_hw40` | GSR | 4h | long_only | +3.5% | $+277 | +0.9% | 9.7% | 0.23 | 0.33 | 72 | 63.9% | 1.20 | +15.1% |
| `alpha_16078_xauusd_1h_kalman_efficiency_trend_40_8_0_55_3_30_lo` | XAUUSD | 1h | long_only | +6.6% | $+661 | +1.6% | 22.8% | 0.19 | 0.24 | 144 | 43.1% | 1.11 | +95.4% |
| `alpha_16080_xauusd_4h_gp_ema20_min2_max2_ret_16_w_0_5_lo` | XAUUSD | 4h | long_only | +30.8% | $+3,078 | +5.5% | 20.7% | 0.55 | 0.77 | 38 | 50.0% | 2.00 | +93.8% |
| `alpha_16084_xauusd_1d_gp_ema20_add_eff_8_max2_ret_0_3_ls` | XAUUSD | 1d | long_short | +63.5% | $+6,350 | +8.5% | 15.2% | 0.68 | 0.96 | 30 | 50.0% | 2.87 | +81.0% |
| `alpha_16089_xauusd_30m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | XAUUSD | 30m | long_short | +13.3% | $+1,328 | +4.2% | 11.2% | 0.49 | 0.69 | 160 | 60.0% | 1.21 | +73.1% |
| `alpha_16090_xauusd_30m_kalman_efficiency_trend_28_8_0_4_3_30_lo` | XAUUSD | 30m | long_only | +9.9% | $+992 | +3.2% | 23.0% | 0.28 | 0.39 | 285 | 38.2% | 1.11 | +73.1% |
| `alpha_16099_xauusd_15m_prev_day_hl_intraday_0_22_breakout_24_2_l` | XAUUSD | 15m | long_short | +6.7% | $+669 | +2.7% | 15.6% | 0.26 | 0.40 | 780 | 41.9% | 1.04 | +49.2% |
| `alpha_16116_xauusd_15m_kalman_efficiency_trend_18_8_0_55_3_30_lo` | XAUUSD | 15m | long_only | +2.7% | $+275 | +1.1% | 29.6% | 0.15 | 0.26 | 627 | 30.0% | 1.03 | +49.2% |
| `alpha_16132_xauusd_30m_kalman_efficiency_trend_28_8_0_55_3_30_lo` | XAUUSD | 30m | long_only | +6.0% | $+601 | +2.0% | 21.5% | 0.21 | 0.28 | 251 | 39.0% | 1.09 | +73.1% |
| `alpha_16146_xauusd_1h_kalman_efficiency_trend_28_5_0_25_3_30_ls` | XAUUSD | 1h | long_short | +17.1% | $+1,713 | +4.0% | 28.7% | 0.31 | 0.45 | 411 | 37.7% | 1.11 | +95.4% |
| `alpha_16153_xauusd_5m_intraday_orb_0_0_60_18_0_15_1_5_breakout_1` | XAUUSD | 5m | long_short | +56.3% | $+5,627 | +35.2% | 9.2% | 1.77 | 3.96 | 527 | 38.3% | 1.34 | +7.3% |
| `alpha_16156_ethusdt_30m_asia_range_breakout_0_7_20_1_8_lo_eod20` | ETHUSDT | 30m | long_only | +3.5% | $+345 | +1.1% | 20.7% | 0.15 | 0.25 | 276 | 44.2% | 1.05 | -33.3% |
| `alpha_16161_ethusdt_30m_gp_ema20_min2_add_ret_32_vo_0_5_lo` | ETHUSDT | 30m | long_only | +14.8% | $+1,484 | +4.7% | 13.7% | 0.45 | 0.95 | 50 | 44.0% | 1.43 | -33.3% |
| `alpha_16178_ethusdt_15m_asia_range_breakout_0_8_20_1_2_lo_eod20` | ETHUSDT | 15m | long_only | +13.5% | $+1,347 | +5.3% | 8.5% | 0.65 | 1.39 | 90 | 50.0% | 1.46 | -50.6% |
| `alpha_16184_ethusdt_15m_intraday_orb_7_0_30_19_0_0_0_0_retest_1` | ETHUSDT | 15m | long_short | +3.7% | $+371 | +1.5% | 39.4% | 0.21 | 0.40 | 827 | 33.5% | 1.03 | -50.6% |
| `alpha_16208_ethusdt_5m_asia_range_breakout_0_8_20_1_8_ls_eod20` | ETHUSDT | 5m | long_short | +6.1% | $+609 | +4.1% | 23.9% | 0.29 | 0.49 | 203 | 42.4% | 1.07 | -42.3% |
| `alpha_16214_ethusdt_15m_intraday_orb_7_0_30_19_0_15_1_5_retest_1` | ETHUSDT | 15m | long_short | +50.8% | $+5,083 | +18.1% | 30.7% | 0.67 | 1.37 | 792 | 35.7% | 1.11 | -50.6% |
| `alpha_16223_ethusdt_30m_gp_ema20_max2_gt05_volr_8_3_0_5_lo` | ETHUSDT | 30m | long_only | +15.5% | $+1,552 | +4.9% | 31.7% | 0.38 | 0.63 | 71 | 45.1% | 1.22 | -33.3% |
| `alpha_16230_ethusdt_30m_intraday_cvd_imbalance_0_13_21_16_1_6_14` | ETHUSDT | 30m | short_only | +19.9% | $+1,994 | +6.2% | 33.8% | 0.35 | 0.62 | 748 | 38.9% | 1.07 | -33.3% |
| `alpha_16252_nasdaq_30m_overnight_gap_intraday_20_13_21_0_5_4_5_1` | NASDAQ | 30m | long_short | +14.0% | $+1,395 | +19.3% | 7.9% | 1.26 | 2.24 | 115 | 48.7% | 1.35 | +12.6% |
| `alpha_16265_nasdaq_1h_gp_ema20_sub_gt10_ret_16_su_0_3_ls` | NASDAQ | 1h | long_short | +0.9% | $+91 | +1.2% | 8.3% | 0.21 | 0.33 | 30 | 40.0% | 1.10 | +12.6% |
| `alpha_16290_nasdaq_5m_overnight_gap_intraday_6_13_21_0_8_4_5_24` | NASDAQ | 5m | long_short | +0.4% | $+44 | +0.6% | 7.1% | 0.13 | 0.18 | 60 | 50.0% | 1.04 | +12.7% |
| `alpha_16308_nasdaq_30m_gp_ema20_add_mul_ret_4_vsur_0_45_so_eod21` | NASDAQ | 30m | short_only | +1.8% | $+181 | +2.5% | 5.9% | 0.47 | 0.94 | 32 | 37.5% | 1.25 | +12.6% |
| `alpha_16339_gsr_1h_gsr_ou_halflife_vp_ddt_pyr3_240_1_7_0_15_6_0` | GSR | 1h | long_only | +1.0% | $+80 | +0.2% | 2.9% | 0.17 | 0.26 | 199 | 35.2% | 1.12 | +14.3% |
| `alpha_16341_gsr_1h_gsr_nuclear_decay_cascade_kf_vt_pyr3_240_48_1` | GSR | 1h | long_only | +0.7% | $+52 | +0.2% | 3.8% | 0.14 | 0.22 | 200 | 36.0% | 1.10 | +14.3% |
| `alpha_16369_gsr_1h_gsr_nuclear_decay_cascade_vp_ddt_pyr3_240_48` | GSR | 1h | long_short | +3.1% | $+252 | +0.8% | 2.2% | 0.53 | 0.85 | 270 | 37.8% | 1.34 | +14.3% |
| `alpha_16377_gsr_4h_gsr_quantum_potential_well_ols_80_1_7_0_2_0_1` | GSR | 4h | long_short | +10.7% | $+853 | +2.6% | 8.0% | 0.60 | 0.90 | 83 | 55.4% | 1.45 | +15.1% |
| `alpha_16391_gsr_1h_gsr_ou_halflife_atr_vt_pyr3_240_1_7_0_15_6_0` | GSR | 1h | short_only | +2.6% | $+205 | +0.6% | 2.3% | 0.47 | 0.83 | 171 | 42.1% | 1.39 | +14.3% |
| `alpha_16395_xauusd_30m_kalman_efficiency_trend_40_3_0_25_3_30_lo` | XAUUSD | 30m | long_only | +8.9% | $+887 | +2.9% | 24.1% | 0.27 | 0.36 | 225 | 40.4% | 1.12 | +73.1% |
| `alpha_16405_xauusd_15m_kalman_efficiency_trend_28_3_0_25_3_30_lo` | XAUUSD | 15m | long_only | +8.1% | $+807 | +3.2% | 27.4% | 0.31 | 0.56 | 539 | 31.5% | 1.07 | +49.2% |
| `alpha_16418_xauusd_30m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | XAUUSD | 30m | short_only | +10.2% | $+1,016 | +3.3% | 14.1% | 0.44 | 0.68 | 188 | 49.5% | 1.17 | +73.1% |
| `alpha_16419_xauusd_5m_gp_ema20_min2_max2_eff_32_v_0_5_lo` | XAUUSD | 5m | long_only | +10.5% | $+1,047 | +7.0% | 4.1% | 1.56 | 3.44 | 128 | 42.2% | 1.81 | +7.3% |
| `alpha_16426_xauusd_5m_intraday_orb_0_0_60_18_0_15_1_5_breakout_1` | XAUUSD | 5m | long_only | +12.8% | $+1,280 | +8.5% | 11.2% | 0.74 | 1.34 | 392 | 39.0% | 1.14 | +7.3% |
| `alpha_16435_xauusd_15m_kalman_efficiency_trend_28_3_0_4_3_30_lo` | XAUUSD | 15m | long_only | +16.4% | $+1,639 | +6.4% | 19.5% | 0.61 | 1.11 | 411 | 33.3% | 1.16 | +49.2% |
| `alpha_16438_xauusd_5m_asia_range_breakout_0_7_17_1_2_so_eod17` | XAUUSD | 5m | short_only | +4.2% | $+420 | +2.8% | 12.1% | 0.41 | 0.63 | 198 | 41.9% | 1.11 | +7.3% |
| `alpha_16440_xauusd_30m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | XAUUSD | 30m | short_only | +17.8% | $+1,777 | +5.6% | 7.5% | 0.83 | 1.40 | 127 | 55.1% | 1.43 | +73.1% |
| `alpha_16445_xauusd_30m_gp_ema20_add_max2_ret_32_vs_0_3_ls` | XAUUSD | 30m | long_short | +10.2% | $+1,025 | +3.3% | 25.6% | 0.28 | 0.42 | 782 | 45.8% | 1.06 | +73.1% |
| `alpha_16453_xauusd_30m_kalman_efficiency_trend_40_3_0_4_3_30_lo` | XAUUSD | 30m | long_only | +7.8% | $+780 | +2.5% | 22.0% | 0.25 | 0.33 | 167 | 46.7% | 1.13 | +73.1% |
| `alpha_16458_ethusdt_15m_asia_range_breakout_0_8_20_1_8_lo_eod20` | ETHUSDT | 15m | long_only | +27.1% | $+2,710 | +10.2% | 12.5% | 0.67 | 1.24 | 195 | 45.1% | 1.28 | -50.6% |
| `alpha_16466_ethusdt_15m_intraday_orb_7_0_30_19_0_0_1_0_retest_1` | ETHUSDT | 15m | long_short | +89.3% | $+8,928 | +29.6% | 22.6% | 1.00 | 2.19 | 734 | 33.9% | 1.18 | -50.6% |
| `alpha_16489_ethusdt_1h_gp_add_ema20_ret_4_min2_gt0_0_3_ls` | ETHUSDT | 1h | long_short | +19.7% | $+1,971 | +4.6% | 35.2% | 0.31 | 0.55 | 251 | 38.6% | 1.12 | +33.5% |
| `alpha_16514_ethusdt_15m_intraday_orb_7_0_60_20_0_15_1_5_retest_1` | ETHUSDT | 15m | short_only | +32.9% | $+3,289 | +12.2% | 32.4% | 0.56 | 1.01 | 534 | 41.2% | 1.11 | -50.6% |
| `alpha_16518_ethusdt_30m_asia_range_breakout_0_6_18_0_8_lo_eod18` | ETHUSDT | 30m | long_only | +7.2% | $+724 | +2.3% | 6.0% | 0.44 | 1.40 | 55 | 36.4% | 1.55 | -33.3% |
| `alpha_16531_ethusdt_1h_gp_sub_ema20_ema20_ret_16_m_0_3_ls` | ETHUSDT | 1h | long_short | +14.9% | $+1,487 | +3.5% | 38.9% | 0.26 | 0.41 | 192 | 44.3% | 1.11 | +33.5% |
| `alpha_16548_nasdaq_30m_overnight_gap_intraday_20_13_21_0_3_4_5_0` | NASDAQ | 30m | long_only | +6.0% | $+598 | +8.2% | 6.5% | 0.87 | 1.39 | 84 | 45.2% | 1.26 | +12.6% |
| `alpha_16586_nasdaq_30m_overnight_gap_intraday_20_13_21_0_5_4_5_1` | NASDAQ | 30m | long_only | +3.1% | $+306 | +4.2% | 8.1% | 0.49 | 0.79 | 62 | 46.8% | 1.16 | +12.6% |
| `alpha_16589_nasdaq_15m_vwap_volume_dislocation_20_2_0_1_45_absor` | NASDAQ | 15m | long_only | +2.9% | $+290 | +3.9% | 1.8% | 1.29 | 2.46 | 85 | 47.1% | 1.45 | +12.8% |
| `alpha_16590_nasdaq_5m_overnight_gap_intraday_6_13_21_0_3_4_5_0_d` | NASDAQ | 5m | long_short | +3.8% | $+375 | +5.1% | 11.9% | 0.39 | 0.59 | 177 | 46.3% | 1.07 | +12.7% |
| `alpha_16639_gsr_1h_gsr_ou_halflife_tls_vt_pyr3_240_1_9_0_2_6_0_1` | GSR | 1h | long_short | +5.0% | $+402 | +1.2% | 2.1% | 0.72 | 1.20 | 284 | 37.3% | 1.53 | +14.3% |
| `alpha_16653_gsr_4h_damped_oscillator_reversion_mv_36_14_1_0_1_8` | GSR | 4h | long_only | +2.6% | $+208 | +0.6% | 7.8% | 0.20 | 0.27 | 117 | 61.5% | 1.13 | +15.1% |
| `alpha_16665_gsr_1h_gsr_nuclear_decay_cascade_vp_ddt_pyr3_240_48` | GSR | 1h | short_only | +3.8% | $+301 | +0.9% | 2.3% | 0.70 | 1.34 | 154 | 45.5% | 1.70 | +14.3% |
| `alpha_16677_gsr_4h_gsr_ou_halflife_mv_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +9.1% | $+729 | +2.2% | 4.7% | 0.74 | 1.19 | 71 | 56.3% | 1.74 | +15.1% |
| `alpha_16689_gsr_1h_gsr_ou_halflife_vp_ddt_pyr3_240_1_7_0_15_6_0` | GSR | 1h | short_only | +2.4% | $+190 | +0.6% | 2.3% | 0.44 | 0.77 | 171 | 42.1% | 1.36 | +14.3% |
| `alpha_16715_gsr_1h_gsr_nuclear_decay_cascade_ols_ddt_pyr3_240_48` | GSR | 1h | long_short | +5.7% | $+459 | +1.4% | 1.5% | 0.96 | 1.86 | 270 | 40.4% | 1.80 | +14.3% |
| `alpha_16719_gsr_1h_gsr_ou_halflife_kf_vt_pyr3_240_1_9_0_2_6_0_14` | GSR | 1h | long_short | +5.7% | $+452 | +1.4% | 2.1% | 0.84 | 1.50 | 284 | 38.0% | 1.61 | +14.3% |
| `alpha_16721_gsr_4h_gsr_cross_leg_momentum_dn_cvd_24_48_1_2_0_15` | GSR | 4h | long_only | +0.1% | $+9 | +0.0% | 5.1% | 0.02 | 0.04 | 35 | 42.9% | 1.01 | +15.1% |
| `alpha_16723_gsr_4h_damped_oscillator_reversion_mv_36_14_1_0_1_8` | GSR | 4h | short_only | +0.8% | $+60 | +0.2% | 5.9% | 0.07 | 0.11 | 118 | 50.9% | 1.04 | +15.1% |
| `alpha_16749_gsr_4h_gsr_ou_halflife_kf_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | +3.5% | $+278 | +0.9% | 7.2% | 0.22 | 0.32 | 137 | 48.2% | 1.11 | +15.1% |
| `alpha_16767_gsr_1h_gsr_ou_halflife_kf_vt_pyr3_240_1_7_0_15_6_0_1` | GSR | 1h | short_only | +4.5% | $+363 | +1.1% | 1.5% | 0.80 | 1.69 | 171 | 43.3% | 1.88 | +14.3% |

## 2. Cumulative Top-9 Ranking Board (Full Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | Sharpe | Return | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo` | XAUUSD | 5m | 2.31 | +7.3% | 2.1% | 33 | 0.46 | `2026-12-16` |
| **#2** | `alpha_2537_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.84 | +13.3% | 4.3% | 35 | 0.00 | `2026-12-11` |
| **#3** | `alpha_14846_xauusd_5m_intraday_orb_0_0_60_18_0_0_0_0_breakout_1` | XAUUSD | 5m | 1.81 | +60.2% | 10.4% | 540 | 0.24 | `2026-12-31` |
| **#4** | `alpha_16153_xauusd_5m_intraday_orb_0_0_60_18_0_15_1_5_breakout_1` | XAUUSD | 5m | 1.77 | +56.3% | 9.2% | 527 | 0.23 | `2027-01-01` |
| **#5** | `alpha_2571_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.65 | +13.5% | 4.6% | 35 | 0.00 | `2026-12-11` |
| **#6** | `alpha_7145_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 4h | 1.64 | +9.5% | 3.3% | 84 | 0.00 | `2026-12-20` |
| **#7** | `alpha_335_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_lo` | NASDAQ | 30m | 1.64 | +7.0% | 5.2% | 47 | 0.00 | `2026-11-28` |
| **#8** | `alpha_14101_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | 1.59 | +7.4% | 4.0% | 52 | 0.00 | `2026-12-30` |
| **#9** | `alpha_16419_xauusd_5m_gp_ema20_min2_max2_eff_32_v_0_5_lo` | XAUUSD | 5m | 1.56 | +10.5% | 4.1% | 128 | 0.16 | `2027-01-01` |

# Alpha_mining — Alpha Mining Daily Summary (2026-12-28)

- **Generated (UTC):** `2026-12-29T15:26:25Z`
- **Models Tested Today:** `43` (`ETHUSDT`: 7, `GSR`: 25, `NASDAQ`: 1, `XAUUSD`: 10) | **Rounds:** `[1, 2, 3, 4, 5]` | **Cumulative Trials (`N_trials`):** `12814`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=12814` trials = `0.230425`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-28 — 43 โมเดล)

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
| `alpha_12654_nasdaq_1h_gp_ema20_min2_sub_ret_32_vo_0_3_ls` | NASDAQ | 1h | long_short | +3.1% | $+310 | +4.3% | 7.7% | 0.36 | 0.61 | 58 | 53.5% | 1.13 | +15.1% |
| `alpha_12655_gsr_4h_damped_oscillator_reversion_ols_36_14_1_0_1_8` | GSR | 4h | long_short | +6.2% | $+493 | +1.5% | 7.5% | 0.34 | 0.48 | 235 | 55.7% | 1.18 | +15.1% |
| `alpha_12656_gsr_4h_gsr_ou_halflife_mv_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_short | +6.5% | $+521 | +1.6% | 6.4% | 0.39 | 0.58 | 137 | 51.1% | 1.22 | +15.1% |
| `alpha_12657_xauusd_5m_asia_range_breakout_0_7_20_1_8_ls_eod20` | XAUUSD | 5m | long_short | +7.1% | $+708 | +4.7% | 10.0% | 0.41 | 0.60 | 443 | 46.3% | 1.07 | +7.6% |
| `alpha_12658_ethusdt_1h_gp_ema20_sub_ret_32_sub_ret_0_35_so` | ETHUSDT | 1h | short_only | +17.8% | $+1,778 | +4.2% | 26.2% | 0.29 | 0.45 | 109 | 47.7% | 1.19 | +32.2% |
| `alpha_12659_ethusdt_1h_gp_ema20_min2_max2_volr_6_2_0_3_ls` | ETHUSDT | 1h | long_short | +74.1% | $+7,411 | +14.9% | 23.7% | 0.92 | 1.89 | 129 | 45.7% | 1.63 | +32.2% |
| `alpha_12660_ethusdt_1h_gp_ema20_sub_tanh_ret_8_wic_0_35_so` | ETHUSDT | 1h | short_only | +5.6% | $+560 | +1.4% | 16.6% | 0.20 | 0.36 | 34 | 44.1% | 1.21 | +32.2% |
| `alpha_12661_gsr_4h_gsr_quantum_potential_well_vp_cvd_80_1_7_0_2` | GSR | 4h | long_short | +5.7% | $+459 | +1.4% | 11.1% | 0.37 | 0.55 | 83 | 61.5% | 1.26 | +15.1% |
| `alpha_12662_gsr_4h_gsr_ou_halflife_atr_48_1_6_0_15_2_0_30_0_hw48` | GSR | 4h | long_only | +8.6% | $+689 | +2.1% | 5.7% | 0.69 | 1.11 | 71 | 60.6% | 1.60 | +15.1% |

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

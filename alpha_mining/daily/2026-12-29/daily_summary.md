# Alpha_mining — Alpha Mining Daily Summary (2026-12-29)

- **Generated (UTC):** `2026-12-29T03:42:12Z`
- **Models Tested Today:** `49` (`ETHUSDT`: 13, `GSR`: 12, `NASDAQ`: 4, `XAUUSD`: 20) | **Rounds:** `[1, 2]` | **Cumulative Trials (`N_trials`):** `12098`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=12098` trials = `0.952136`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-29 — 49 โมเดล)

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

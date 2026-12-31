# Alpha_mining — Alpha Mining Daily Summary (2026-12-31)

- **Generated (UTC):** `2026-12-31T01:43:00Z`
- **Models Tested Today:** `46` (`ETHUSDT`: 20, `GSR`: 5, `NASDAQ`: 5, `XAUUSD`: 16) | **Rounds:** `[1, 2]` | **Cumulative Trials (`N_trials`):** `14471`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=14471` trials = `0.231457`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-31 — 46 โมเดล)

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

## 2. Cumulative Top-9 Ranking Board (Full Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | Sharpe | Return | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo` | XAUUSD | 5m | 2.31 | +7.3% | 2.1% | 33 | 0.47 | `2026-12-16` |
| **#2** | `alpha_2537_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.84 | +13.3% | 4.3% | 35 | 0.00 | `2026-12-11` |
| **#3** | `alpha_2571_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.65 | +13.5% | 4.6% | 35 | 0.00 | `2026-12-11` |
| **#4** | `alpha_7145_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 4h | 1.64 | +9.5% | 3.3% | 84 | 0.00 | `2026-12-20` |
| **#5** | `alpha_335_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_lo` | NASDAQ | 30m | 1.64 | +7.0% | 5.2% | 47 | 0.00 | `2026-11-28` |
| **#6** | `alpha_14101_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | 1.59 | +7.4% | 4.0% | 52 | 0.00 | `2026-12-31` |
| **#7** | `alpha_7400_xauusd_30m_gp_ema20_min2_add_ret_32_vo_0_5_lo` | XAUUSD | 30m | 1.49 | +17.7% | 2.7% | 38 | 0.06 | `2026-12-20` |
| **#8** | `alpha_14356_nasdaq_5m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 5m | 1.43 | +4.9% | 4.1% | 62 | 0.00 | `2026-12-31` |
| **#9** | `alpha_13956_xauusd_5m_asia_range_breakout_0_6_18_1_8_so_eod18` | XAUUSD | 5m | 1.41 | +24.9% | 10.1% | 254 | 0.12 | `2026-12-31` |

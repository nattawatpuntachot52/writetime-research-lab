# Alpha_mining — Alpha Mining Daily Summary (2027-01-01)

- **Generated (UTC):** `2027-01-01T01:54:51Z`
- **Models Tested Today:** `49` (`ETHUSDT`: 19, `GSR`: 6, `NASDAQ`: 6, `XAUUSD`: 18) | **Rounds:** `[1, 2]` | **Cumulative Trials (`N_trials`):** `14482`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=14482` trials = `0.231488`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2027-01-01 — 49 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_13943_xauusd_4h_kalman_efficiency_trend_40_8_0_4_3_30_lo` | XAUUSD | 4h | long_only | +51.9% | $+5,194 | +8.7% | 22.5% | 0.69 | 0.97 | 60 | 40.0% | 1.99 | +91.2% |
| `alpha_13949_xauusd_1h_kalman_efficiency_trend_28_8_0_25_3_30_lo` | XAUUSD | 1h | long_only | +33.8% | $+3,383 | +7.6% | 20.2% | 0.58 | 0.80 | 221 | 42.1% | 1.30 | +92.7% |
| `alpha_13956_xauusd_5m_asia_range_breakout_0_6_18_1_8_so_eod18` | XAUUSD | 5m | short_only | +26.0% | $+2,597 | +16.9% | 10.1% | 1.46 | 2.78 | 254 | 45.7% | 1.42 | +5.8% |
| `alpha_13964_xauusd_15m_prev_day_hl_intraday_7_21_breakout_24_2_l` | XAUUSD | 15m | long_short | +22.1% | $+2,213 | +8.5% | 11.2% | 0.71 | 1.05 | 654 | 45.3% | 1.14 | +47.1% |
| `alpha_13975_xauusd_30m_kalman_efficiency_trend_18_8_0_25_3_30_lo` | XAUUSD | 30m | long_only | +37.5% | $+3,755 | +11.2% | 21.4% | 0.84 | 1.55 | 436 | 34.2% | 1.25 | +70.7% |
| `alpha_13991_xauusd_4h_kalman_efficiency_trend_40_8_0_25_3_30_ls` | XAUUSD | 4h | long_short | +32.6% | $+3,261 | +5.8% | 24.8% | 0.41 | 0.58 | 125 | 39.2% | 1.31 | +91.2% |
| `alpha_13996_xauusd_15m_prev_day_hl_intraday_13_21_breakout_10_1` | XAUUSD | 15m | long_short | +1.1% | $+110 | +0.4% | 9.9% | 0.10 | 0.15 | 537 | 44.1% | 1.02 | +47.1% |
| `alpha_14015_xauusd_1h_kalman_efficiency_trend_28_8_0_4_3_30_lo` | XAUUSD | 1h | long_only | +20.8% | $+2,084 | +4.9% | 20.0% | 0.41 | 0.56 | 194 | 40.2% | 1.22 | +92.7% |
| `alpha_14034_ethusdt_30m_asia_range_breakout_0_7_20_0_8_ls_eod20` | ETHUSDT | 30m | long_short | +2.3% | $+229 | +0.8% | 12.1% | 0.15 | 0.37 | 64 | 40.6% | 1.14 | -33.5% |
| `alpha_14035_ethusdt_1h_gp_ema20_sub_ret_32_max2_ef_0_3_ls` | ETHUSDT | 1h | long_short | +7.3% | $+729 | +1.8% | 27.1% | 0.19 | 0.30 | 175 | 50.3% | 1.09 | +33.2% |
| `alpha_14041_ethusdt_5m_gp_ema20_min2_max2_volr_8_3_0_5_lo` | ETHUSDT | 5m | long_only | +4.5% | $+449 | +3.0% | 12.1% | 0.35 | 0.55 | 54 | 42.6% | 1.18 | -42.4% |
| `alpha_14056_ethusdt_15m_asia_range_breakout_1_8_21_0_0_so_eod21` | ETHUSDT | 15m | short_only | +86.5% | $+8,654 | +28.8% | 24.4% | 0.92 | 1.46 | 478 | 46.9% | 1.22 | -50.7% |
| `alpha_14070_ethusdt_30m_asia_range_breakout_0_7_20_0_0_so_eod20` | ETHUSDT | 30m | short_only | +39.4% | $+3,941 | +11.7% | 35.4% | 0.51 | 0.80 | 554 | 45.9% | 1.12 | -33.5% |
| `alpha_14076_ethusdt_30m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 30m | long_short | +92.5% | $+9,253 | +24.3% | 42.8% | 0.75 | 1.15 | 728 | 49.2% | 1.14 | -33.5% |
| `alpha_14078_ethusdt_5m_asia_range_breakout_0_7_17_0_8_lo_eod17` | ETHUSDT | 5m | long_only | +6.3% | $+633 | +4.2% | 4.2% | 0.56 | 2.02 | 43 | 39.5% | 1.61 | -42.4% |
| `alpha_14080_ethusdt_30m_intraday_cvd_imbalance_0_7_21_24_1_8_18` | ETHUSDT | 30m | short_only | +47.1% | $+4,713 | +13.7% | 26.0% | 0.57 | 1.01 | 718 | 40.2% | 1.11 | -33.5% |
| `alpha_14098_ethusdt_15m_intraday_orb_7_0_60_20_0_0_1_0_breakout` | ETHUSDT | 15m | short_only | +56.9% | $+5,685 | +20.1% | 24.8% | 0.84 | 1.72 | 540 | 38.1% | 1.17 | -50.7% |
| `alpha_14104_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | long_only | +7.4% | $+744 | +10.2% | 4.0% | 1.59 | 2.33 | 52 | 61.5% | 1.58 | +14.0% |
| `alpha_14111_nasdaq_1h_gp_ema20_add_max2_ret_32_wi_0_3_ls` | NASDAQ | 1h | long_short | +3.5% | $+350 | +4.8% | 10.7% | 0.42 | 0.65 | 62 | 41.9% | 1.15 | +13.8% |
| `alpha_14146_nasdaq_5m_overnight_gap_intraday_6_13_21_0_3_4_5_0_f` | NASDAQ | 5m | long_only | +4.0% | $+396 | +5.4% | 7.1% | 0.67 | 0.80 | 87 | 69.0% | 1.18 | +13.9% |
| `alpha_14182_xauusd_30m_gp_ema20_sub_ret_32_zs24_vo_0_5_lo_eod0` | XAUUSD | 30m | long_only | +13.5% | $+1,354 | +4.3% | 11.2% | 0.50 | 0.77 | 732 | 46.0% | 1.11 | +70.7% |
| `alpha_14183_xauusd_4h_kalman_efficiency_trend_40_8_0_55_3_30_lo` | XAUUSD | 4h | long_only | +59.0% | $+5,903 | +9.7% | 16.4% | 0.78 | 1.11 | 51 | 45.1% | 2.34 | +91.2% |
| `alpha_14189_xauusd_1h_kalman_efficiency_trend_28_8_0_55_3_30_lo` | XAUUSD | 1h | long_only | +12.5% | $+1,255 | +3.0% | 22.5% | 0.29 | 0.39 | 174 | 42.0% | 1.16 | +92.7% |
| `alpha_14198_xauusd_5m_asia_range_breakout_0_6_18_1_2_ls_eod18` | XAUUSD | 5m | long_short | +13.0% | $+1,300 | +8.6% | 10.0% | 0.74 | 1.12 | 379 | 48.0% | 1.15 | +5.8% |
| `alpha_14215_xauusd_30m_kalman_efficiency_trend_18_8_0_4_3_30_lo` | XAUUSD | 30m | long_only | +33.6% | $+3,358 | +10.1% | 24.1% | 0.70 | 1.01 | 369 | 35.2% | 1.26 | +70.7% |
| `alpha_14217_xauusd_30m_comp_heiken_ma_vwap_volum_dip_in_so` | XAUUSD | 30m | short_only | +1.8% | $+179 | +0.6% | 3.6% | 0.19 | 0.64 | 58 | 36.2% | 1.29 | +70.7% |
| `alpha_14223_xauusd_1h_vwap_volume_dislocation_20_2_0_1_45_absorp` | XAUUSD | 1h | long_only | +1.6% | $+161 | +0.4% | 15.7% | 0.12 | 0.16 | 136 | 69.1% | 1.07 | +92.7% |
| `alpha_14231_xauusd_4h_kalman_efficiency_trend_40_8_0_4_3_30_ls` | XAUUSD | 4h | long_short | +28.6% | $+2,858 | +5.2% | 25.2% | 0.38 | 0.54 | 113 | 36.3% | 1.30 | +91.2% |
| `alpha_14244_xauusd_5m_asia_range_breakout_0_7_17_0_0_so_eod17` | XAUUSD | 5m | short_only | +11.6% | $+1,156 | +7.7% | 8.2% | 0.71 | 1.07 | 251 | 45.0% | 1.19 | +5.8% |
| `alpha_14257_xauusd_1h_kalman_efficiency_trend_40_3_0_25_3_30_lo` | XAUUSD | 1h | long_only | +0.1% | $+8 | +0.0% | 25.7% | 0.07 | 0.09 | 159 | 42.8% | 1.03 | +92.7% |
| `alpha_14264_ethusdt_30m_overnight_gap_intraday_20_7_20_0_5_4_5_1` | ETHUSDT | 30m | long_only | +15.7% | $+1,573 | +5.0% | 25.4% | 0.33 | 0.52 | 350 | 45.7% | 1.09 | -33.5% |
| `alpha_14270_ethusdt_30m_asia_range_breakout_0_7_20_1_2_ls_eod20` | ETHUSDT | 30m | long_short | +3.3% | $+330 | +1.1% | 23.5% | 0.14 | 0.26 | 178 | 43.3% | 1.07 | -33.5% |
| `alpha_14282_ethusdt_30m_intraday_cvd_imbalance_0_13_21_24_1_8_18` | ETHUSDT | 30m | long_short | +155.2% | $+15,517 | +36.5% | 31.8% | 1.02 | 1.87 | 1,111 | 42.1% | 1.17 | -33.5% |
| `alpha_14290_ethusdt_5m_asia_range_breakout_0_7_17_1_2_lo_eod17` | ETHUSDT | 5m | long_only | +4.1% | $+409 | +2.8% | 10.3% | 0.30 | 0.53 | 81 | 43.2% | 1.15 | -42.4% |
| `alpha_14296_ethusdt_30m_gp_ema20_max2_sub_ret_8_ret_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +47.9% | $+4,790 | +13.9% | 13.2% | 1.28 | 4.70 | 56 | 53.6% | 2.94 | -33.5% |
| `alpha_14297_ethusdt_1h_gp_ema20_add_gt05_volr_8_32_0_35_so` | ETHUSDT | 1h | short_only | +28.1% | $+2,809 | +6.4% | 18.1% | 0.44 | 0.79 | 79 | 46.8% | 1.33 | +33.2% |
| `alpha_14300_ethusdt_30m_overnight_gap_intraday_20_7_20_0_5_4_5_1` | ETHUSDT | 30m | long_short | +126.6% | $+12,664 | +31.2% | 25.6% | 1.10 | 1.75 | 626 | 50.5% | 1.23 | -33.5% |
| `alpha_14304_ethusdt_30m_intraday_cvd_imbalance_0_13_21_12_1_4_10` | ETHUSDT | 30m | short_only | +0.1% | $+14 | +0.0% | 38.5% | 0.15 | 0.27 | 942 | 35.6% | 1.03 | -33.5% |
| `alpha_14310_ethusdt_30m_prev_day_hl_intraday_0_22_sweep_fade_10` | ETHUSDT | 30m | long_only | +10.6% | $+1,063 | +3.4% | 35.8% | 0.27 | 0.36 | 388 | 58.0% | 1.07 | -33.5% |
| `alpha_14332_ethusdt_30m_intraday_cvd_imbalance_0_13_21_24_1_8_18` | ETHUSDT | 30m | long_only | +43.5% | $+4,345 | +12.7% | 30.5% | 0.61 | 1.19 | 505 | 42.8% | 1.15 | -33.5% |
| `alpha_14342_nasdaq_1h_gp_ema20_min2_gt05_ret_32_s_0_3_ls` | NASDAQ | 1h | long_short | +2.6% | $+260 | +3.6% | 9.7% | 0.30 | 0.48 | 85 | 44.7% | 1.09 | +13.8% |
| `alpha_14377_nasdaq_5m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 5m | long_only | +4.9% | $+485 | +6.6% | 4.1% | 1.43 | 2.04 | 62 | 61.3% | 1.48 | +13.9% |
| `alpha_14401_nasdaq_30m_overnight_gap_intraday_20_7_20_0_5_4_5_16` | NASDAQ | 30m | long_only | +2.5% | $+254 | +3.5% | 4.6% | 0.54 | 0.76 | 40 | 57.5% | 1.19 | +13.8% |
| `alpha_14414_gsr_4h_gsr_vol_spread_divergence_tls_cvd_24_72_24_1` | GSR | 4h | long_short | +2.0% | $+160 | +0.5% | 3.3% | 0.29 | 0.42 | 53 | 54.7% | 1.29 | +15.1% |
| `alpha_14426_gsr_4h_gsr_zscore_reversion_tls_36_1_6_0_1_0_0_0_hw4` | GSR | 4h | long_short | +1.8% | $+140 | +0.4% | 9.0% | 0.11 | 0.15 | 140 | 55.0% | 1.05 | +15.1% |
| `alpha_14434_gsr_1h_gsr_nuclear_decay_cascade_tls_vt_pyr3_240_48` | GSR | 1h | long_only | +0.8% | $+60 | +0.2% | 3.7% | 0.17 | 0.25 | 200 | 37.0% | 1.12 | +14.3% |
| `alpha_14440_gsr_4h_damped_oscillator_reversion_mv_24_14_1_0_1_5` | GSR | 4h | long_only | +0.5% | $+36 | +0.1% | 6.6% | 0.05 | 0.07 | 124 | 56.5% | 1.02 | +15.1% |
| `alpha_14446_gsr_1h_gsr_ou_halflife_kf_cvd_pyr3_240_1_7_0_15_6_0` | GSR | 1h | long_only | +2.1% | $+170 | +0.5% | 2.3% | 0.45 | 0.80 | 199 | 35.2% | 1.41 | +14.3% |
| `alpha_14468_gsr_4h_gsr_squeeze_breakout_tls_cvd_20_2_0_1_5_4_12` | GSR | 4h | long_only | +2.7% | $+216 | +0.7% | 2.1% | 0.49 | 0.72 | 41 | 48.8% | 1.67 | +15.1% |

## 2. Cumulative Top-9 Ranking Board (Full Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | Sharpe | Return | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo` | XAUUSD | 5m | 2.31 | +7.3% | 2.1% | 33 | 0.47 | `2026-12-16` |
| **#2** | `alpha_2537_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.84 | +13.3% | 4.3% | 35 | 0.00 | `2026-12-11` |
| **#3** | `alpha_2571_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.65 | +13.5% | 4.6% | 35 | 0.00 | `2026-12-11` |
| **#4** | `alpha_7145_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 4h | 1.64 | +9.5% | 3.3% | 84 | 0.00 | `2026-12-20` |
| **#5** | `alpha_335_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_lo` | NASDAQ | 30m | 1.64 | +7.0% | 5.2% | 47 | 0.00 | `2026-11-28` |
| **#6** | `alpha_14104_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | 1.59 | +7.4% | 4.0% | 52 | 0.00 | `2027-01-01` |
| **#7** | `alpha_7400_xauusd_30m_gp_ema20_min2_add_ret_32_vo_0_5_lo` | XAUUSD | 30m | 1.49 | +17.7% | 2.7% | 38 | 0.06 | `2026-12-20` |
| **#8** | `alpha_13956_xauusd_5m_asia_range_breakout_0_6_18_1_8_so_eod18` | XAUUSD | 5m | 1.46 | +26.0% | 10.1% | 254 | 0.13 | `2027-01-01` |
| **#9** | `alpha_14377_nasdaq_5m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 5m | 1.43 | +4.9% | 4.1% | 62 | 0.00 | `2027-01-01` |

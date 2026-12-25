# Alpha_mining — Alpha Mining Daily Summary (2026-12-24)

- **Generated (UTC):** `2026-12-24T05:58:25Z`
- **Models Tested Today:** `39` (`ETHUSDT`: 10, `GSR`: 10, `NASDAQ`: 9, `XAUUSD`: 10) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `9621`
- **Top-9 Rule:** `OOS Sharpe DESC -> Max DD ASC` | **Hard Gates:** `no liquidation`, `trades >= 30`, `OOS profit > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=9621` trials = `0.952235`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (1.0x gross exposure, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-24 — 39 โมเดล)

| Model ID | Sym | TF | Dir | Return | CAGR | Max DD | Sharpe | IS Sh | OOS Sh | OOS Ret | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_9369_gsr_1h_gsr_zscore_reversion_ols_72_2_0_0_25_hw72_ls` | GSR | 1h | long_short | -10.0% | -5.1% | 19.0% | -0.64 | -0.95 | 0.39 | +1.2% | 159 | 50.3% | 0.80 | -2.1% |
| `alpha_9374_gsr_4h_gsr_ou_halflife_vp_60_1_8_0_2_2_0_35_0_hw60_ls` | GSR | 4h | long_short | +9.4% | +2.3% | 12.5% | 0.41 | 0.16 | 0.94 | +7.2% | 105 | 53.3% | 1.25 | +15.1% |
| `alpha_9375_gsr_4h_gsr_ou_halflife_ols_60_1_8_0_2_2_0_35_0_hw60_l` | GSR | 4h | long_short | +14.2% | +3.4% | 13.2% | 0.57 | 0.25 | 1.25 | +10.2% | 105 | 50.5% | 1.39 | +15.1% |
| `alpha_9395_gsr_1h_gsr_zscore_reversion_vp_96_1_8_0_0_hw96_lo` | GSR | 1h | long_only | +1.2% | +0.6% | 12.1% | 0.13 | -0.27 | 1.87 | +4.1% | 66 | 60.6% | 1.07 | -2.1% |
| `alpha_9396_gsr_1h_gsr_zscore_reversion_ols_96_1_8_0_0_hw96_lo` | GSR | 1h | long_only | +7.2% | +3.5% | 8.4% | 0.61 | 0.41 | 1.45 | +3.5% | 66 | 57.6% | 1.34 | -2.1% |
| `alpha_9404_gsr_1h_damped_oscillator_reversion_vp_36_14_1_0_1_5_1` | GSR | 1h | long_short | -20.8% | -11.0% | 28.3% | -1.53 | -2.25 | 1.02 | +3.1% | 469 | 56.5% | 0.71 | -2.1% |
| `alpha_9405_gsr_30m_session_gated_reversal_vp_7_20_10_25_0_75_0_5` | GSR | 30m | long_short | -10.3% | -5.3% | 16.2% | -1.20 | -1.79 | 1.07 | +1.7% | 292 | 48.3% | 0.72 | -2.2% |
| `alpha_9406_gsr_30m_session_gated_reversal_ols_7_20_10_25_0_75_0` | GSR | 30m | long_short | -8.6% | -4.4% | 15.7% | -1.00 | -1.64 | 1.41 | +2.4% | 292 | 47.3% | 0.76 | -2.2% |
| `alpha_9415_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0_5` | GSR | 30m | long_short | -12.5% | -6.5% | 18.3% | -1.51 | -2.17 | 0.64 | +1.2% | 384 | 43.8% | 0.70 | -2.2% |
| `alpha_9420_gsr_30m_daily_anchored_vwap_ols_0_7_21_1_7_0_2_6_18_m` | GSR | 30m | short_only | -6.5% | -3.3% | 12.1% | -0.58 | -0.76 | 0.14 | +0.2% | 409 | 48.2% | 0.86 | -2.2% |
| `alpha_9422_xauusd_4h_kalman_efficiency_trend_18_5_0_4_3_30_lo` | XAUUSD | 4h | long_only | +29.9% | +5.4% | 24.5% | 0.48 | 0.51 | 0.47 | +10.5% | 104 | 43.3% | 1.43 | +98.0% |
| `alpha_9430_xauusd_1h_kalman_efficiency_trend_18_3_0_25_3_30_ls` | XAUUSD | 1h | long_short | -12.5% | -3.3% | 33.5% | -0.09 | -0.42 | 0.33 | +6.5% | 512 | 32.8% | 0.96 | +99.7% |
| `alpha_9431_xauusd_15m_asia_range_breakout_0_7_20_0_8_ls_eod20` | XAUUSD | 15m | long_short | -19.0% | -8.2% | 25.5% | -1.12 | -1.83 | 0.57 | +2.9% | 444 | 39.0% | 0.77 | +52.8% |
| `alpha_9446_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 4h | short_only | -1.9% | -0.4% | 11.2% | -0.04 | -0.20 | 0.13 | +1.0% | 68 | 47.1% | 0.97 | +98.0% |
| `alpha_9450_xauusd_30m_kalman_efficiency_trend_12_5_0_55_3_30_so` | XAUUSD | 30m | short_only | -23.6% | -8.6% | 33.7% | -0.71 | -2.05 | 0.73 | +10.3% | 362 | 30.7% | 0.80 | +78.0% |
| `alpha_9451_xauusd_5m_comp_kalman_eff_prev_day_h_agree_so_eod21` | XAUUSD | 5m | short_only | -4.4% | -3.0% | 5.4% | -1.18 | -1.64 | 0.51 | +0.4% | 107 | 33.6% | 0.64 | +7.6% |
| `alpha_9456_xauusd_30m_asymmetric_semivariance_36_0_22_momentum_l` | XAUUSD | 30m | long_short | -11.8% | -4.1% | 49.2% | -0.09 | -1.44 | 1.73 | +50.8% | 1,468 | 31.5% | 0.98 | +78.0% |
| `alpha_9460_xauusd_1h_kalman_efficiency_trend_18_3_0_4_3_30_ls` | XAUUSD | 1h | long_short | -2.7% | -0.7% | 33.2% | 0.04 | -0.47 | 0.77 | +18.7% | 383 | 38.6% | 1.01 | +99.7% |
| `alpha_9461_xauusd_5m_asia_range_breakout_0_7_20_0_8_ls_eod20` | XAUUSD | 5m | long_short | +2.0% | +1.3% | 9.3% | 0.21 | -0.11 | 0.97 | +3.2% | 245 | 40.4% | 1.05 | +7.6% |
| `alpha_9462_xauusd_30m_comp_hurst_vari_vwap_volum_filter_ls` | XAUUSD | 30m | long_short | -2.6% | -0.9% | 11.1% | -0.12 | -1.04 | 1.00 | +7.2% | 520 | 36.0% | 0.97 | +78.0% |
| `alpha_9466_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -25.5% | -9.3% | 47.0% | -0.36 | -0.57 | 0.12 | +0.2% | 272 | 41.2% | 0.90 | -29.2% |
| `alpha_9473_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 15m | long_only | -4.4% | -1.8% | 43.0% | 0.14 | 0.09 | 0.33 | +3.9% | 393 | 47.3% | 1.03 | -49.4% |
| `alpha_9475_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_ls` | ETHUSDT | 5m | long_short | -5.5% | -3.8% | 35.8% | 0.07 | -0.00 | 0.26 | +1.5% | 517 | 33.5% | 1.01 | -35.7% |
| `alpha_9488_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | -24.3% | -6.7% | 36.7% | -0.44 | -0.88 | 0.13 | +0.8% | 122 | 52.5% | 0.78 | +26.6% |
| `alpha_9497_ethusdt_15m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 15m | long_only | +8.9% | +3.5% | 4.6% | 0.56 | 0.49 | 0.85 | +7.0% | 50 | 50.0% | 1.79 | -49.4% |
| `alpha_9500_ethusdt_4h_gp_ema20_add_fundz_21_max2_0_5_lo` | ETHUSDT | 4h | long_only | +11.6% | +2.2% | 35.7% | 0.21 | -0.04 | 0.77 | +25.9% | 67 | 44.8% | 1.18 | -61.7% |
| `alpha_9511_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_lo` | ETHUSDT | 5m | long_only | -10.9% | -7.5% | 33.0% | -0.11 | -0.34 | 0.50 | +4.6% | 404 | 34.4% | 0.98 | -35.7% |
| `alpha_9515_ethusdt_30m_gp_ema20_add_mul_fundz_42_r_0_35_so_eod20` | ETHUSDT | 30m | short_only | +10.3% | +3.3% | 23.1% | 0.30 | -0.39 | 1.75 | +26.5% | 202 | 49.0% | 1.11 | -29.2% |
| `alpha_9528_ethusdt_15m_kalman_efficiency_trend_18_5_0_55_3_30_lo` | ETHUSDT | 15m | long_only | +6.6% | +2.6% | 35.7% | 0.25 | 0.21 | 0.37 | +5.3% | 540 | 32.6% | 1.05 | -49.4% |
| `alpha_9541_ethusdt_15m_asia_range_breakout_0_7_20_0_8_ls_eod20` | ETHUSDT | 15m | long_short | -0.5% | -0.2% | 14.0% | 0.00 | -0.33 | 0.22 | +1.4% | 58 | 37.9% | 1.00 | -49.4% |
| `alpha_9545_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 30m | short_only | -10.0% | -13.8% | 14.0% | -1.92 | -3.38 | 1.19 | +2.0% | 65 | 33.9% | 0.57 | +13.9% |
| `alpha_9554_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l` | NASDAQ | 5m | long_only | -19.2% | -25.8% | 27.2% | -2.58 | -4.49 | 0.10 | +0.1% | 221 | 27.1% | 0.68 | +14.0% |
| `alpha_9556_nasdaq_30m_gp_ema20_min2_mul_volr_6_24_0_3_ls_eod22` | NASDAQ | 30m | long_short | -8.9% | -12.2% | 12.9% | -0.74 | -1.46 | 0.20 | +0.4% | 182 | 35.7% | 0.87 | +13.9% |
| `alpha_9563_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | -3.7% | -5.1% | 5.6% | -1.38 | -2.16 | 0.24 | +0.2% | 39 | 35.9% | 0.66 | +13.9% |
| `alpha_9581_nasdaq_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -9.0% | -12.4% | 17.3% | -1.85 | -4.82 | 1.80 | +3.7% | 69 | 33.3% | 0.60 | +13.9% |
| `alpha_9592_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_ls` | NASDAQ | 5m | long_short | -17.1% | -23.1% | 22.8% | -1.87 | -3.84 | 0.63 | +2.2% | 253 | 26.9% | 0.76 | +14.0% |
| `alpha_9593_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | -0.6% | -0.8% | 6.6% | -0.12 | -2.32 | 3.09 | +4.7% | 38 | 42.1% | 0.96 | +13.9% |
| `alpha_9617_nasdaq_1h_gp_ema20_min2_mul_volr_12_4_0_3_ls` | NASDAQ | 1h | long_short | +5.7% | +8.1% | 6.6% | 0.63 | 0.17 | 1.41 | +5.0% | 50 | 52.0% | 1.26 | +13.9% |
| `alpha_9620_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 15m | long_only | +11.1% | +15.8% | 7.8% | 1.26 | 1.92 | 0.22 | +0.5% | 83 | 47.0% | 1.39 | +14.1% |

## 2. Cumulative Top-9 Ranking Board (OOS Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | OOS Sharpe | OOS Ret | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_4824_nasdaq_15m_gp_ema20_min2_min2_fundz_9_0_3_ls` | NASDAQ | 15m | 4.26 | +9.6% | 26.1% | 218 | 0.00 | `2026-12-15` |
| **#2** | `alpha_5187_nasdaq_30m_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 30m | 4.02 | +9.1% | 20.8% | 195 | 0.00 | `2026-12-16` |
| **#3** | `alpha_5595_nasdaq_30m_liquidity_sweep_reversal_60_0_28_10_so` | NASDAQ | 30m | 4.01 | +9.2% | 21.2% | 163 | 0.00 | `2026-12-17` |
| **#4** | `alpha_3083_nasdaq_4h_liquidity_sweep_reversal_24_0_28_6_so` | NASDAQ | 4h | 3.92 | +11.8% | 13.5% | 40 | 0.00 | `2026-12-12` |
| **#5** | `alpha_8463_nasdaq_30m_vwap_volume_dislocation_20_2_3_1_7_thrust` | NASDAQ | 30m | 3.89 | +9.4% | 9.0% | 73 | 0.00 | `2026-12-22` |
| **#6** | `alpha_9105_nasdaq_1h_gp_ema20_min2_sub_fundz_9_v_0_35_so` | NASDAQ | 1h | 3.81 | +16.8% | 19.3% | 45 | 0.00 | `2026-12-23` |
| **#7** | `alpha_4317_nasdaq_1h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 1h | 3.55 | +7.7% | 12.9% | 94 | 0.00 | `2026-12-14` |
| **#8** | `alpha_1698_nasdaq_4h_liquidity_sweep_reversal_16_0_28_6_so` | NASDAQ | 4h | 3.49 | +11.1% | 13.5% | 51 | 0.00 | `2026-12-10` |
| **#9** | `alpha_4520_nasdaq_1h_liquidity_sweep_reversal_40_0_28_10_so` | NASDAQ | 1h | 3.46 | +12.0% | 18.4% | 107 | 0.00 | `2026-12-14` |

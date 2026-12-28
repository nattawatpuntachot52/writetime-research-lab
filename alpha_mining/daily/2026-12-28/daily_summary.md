# Alpha_mining — Alpha Mining Daily Summary (2026-12-28)

- **Generated (UTC):** `2026-12-28T01:02:54Z`
- **Models Tested Today:** `20` (`ETHUSDT`: 4, `GSR`: 7, `XAUUSD`: 9) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `11565`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=11565` trials = `0.951819`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-28 — 20 โมเดล)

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
| `alpha_11503_gsr_4h_gsr_vol_spread_divergence_vp_cvd_24_72_24_1_4` | GSR | 4h | long_short | +1.4% | $+111 | +0.3% | 3.7% | 0.20 | 0.28 | 53 | 54.7% | 1.18 | +15.1% |
| `alpha_11509_gsr_4h_gsr_coint_residual_ols_kalman_60_1_8_0_2_0_55` | GSR | 4h | short_only | +0.4% | $+33 | +0.1% | 4.2% | 0.05 | 0.07 | 63 | 57.1% | 1.03 | +15.1% |
| `alpha_11513_gsr_4h_gsr_zscore_reversion_mv_36_1_6_0_1_0_0_0_hw40` | GSR | 4h | long_short | +0.0% | $+2 | +0.0% | 10.4% | 0.03 | 0.04 | 140 | 56.4% | 1.00 | +15.1% |
| `alpha_11533_gsr_4h_gsr_nuclear_decay_cascade_kf_cvd_72_16_1_7_0` | GSR | 4h | short_only | +2.4% | $+191 | +0.6% | 3.1% | 0.41 | 0.77 | 41 | 39.0% | 1.44 | +15.1% |
| `alpha_11535_gsr_4h_damped_oscillator_reversion_vp_36_14_1_0_1_8` | GSR | 4h | long_only | +1.4% | $+114 | +0.4% | 8.7% | 0.11 | 0.15 | 117 | 62.4% | 1.07 | +15.1% |
| `alpha_11543_gsr_4h_gsr_quantum_potential_well_tls_cvd_80_1_7_0_2` | GSR | 4h | long_short | +9.1% | $+730 | +2.2% | 7.9% | 0.64 | 0.99 | 83 | 57.8% | 1.49 | +15.1% |
| `alpha_11562_gsr_30m_gp_ema20_min2_sub_eff_8_vol_0_35_atr_ls` | GSR | 30m | long_short | +0.5% | $+37 | +0.1% | 2.9% | 0.07 | 0.13 | 42 | 40.5% | 1.07 | +14.2% |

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

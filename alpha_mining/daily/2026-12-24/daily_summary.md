# Alpha_mining — Alpha Mining Daily Summary (2026-12-24)

- **Generated (UTC):** `2026-12-27T17:02:04Z`
- **Models Tested Today:** `39` (`ETHUSDT`: 10, `GSR`: 10, `NASDAQ`: 9, `XAUUSD`: 10) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `11208`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=11208` trials = `0.95172`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, Box Inventory Cap Max 1 oz XAU / 100 oz XAG, Cash Ref $1,000, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-24 — 39 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_9369_gsr_1h_gsr_zscore_reversion_ols_72_2_0_0_25_hw72_ls` | GSR | 1h | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -0.80 | -0.94 | 179 | 50.8% | 0.57 | +13.2% |
| `alpha_9374_gsr_4h_gsr_ou_halflife_vp_60_1_8_0_2_2_0_35_0_hw60_ls` | GSR | 4h | long_short | +71.6% | $+716 | +14.5% | 36.9% | 0.66 | 1.00 | 105 | 53.3% | 1.39 | +13.8% |
| `alpha_9375_gsr_4h_gsr_ou_halflife_ols_60_1_8_0_2_2_0_35_0_hw60_l` | GSR | 4h | long_short | +99.4% | $+994 | +18.9% | 39.1% | 0.84 | 1.32 | 105 | 50.5% | 1.65 | +13.8% |
| `alpha_9395_gsr_1h_gsr_zscore_reversion_vp_96_1_8_0_0_hw96_lo` | GSR | 1h | long_only | +12.0% | $+120 | +2.9% | 65.7% | 0.24 | 0.37 | 105 | 61.9% | 1.07 | +13.2% |
| `alpha_9396_gsr_1h_gsr_zscore_reversion_ols_96_1_8_0_0_hw96_lo` | GSR | 1h | long_only | +55.1% | $+551 | +11.6% | 37.6% | 0.63 | 1.03 | 105 | 60.0% | 1.37 | +13.2% |
| `alpha_9404_gsr_1h_damped_oscillator_reversion_vp_36_14_1_0_1_5_1` | GSR | 1h | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -1.14 | -1.28 | 341 | 51.3% | 0.52 | +13.2% |
| `alpha_9405_gsr_30m_session_gated_reversal_vp_7_20_10_25_0_75_0_5` | GSR | 30m | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -0.14 | -0.36 | 278 | 38.1% | 0.41 | +12.4% |
| `alpha_9406_gsr_30m_session_gated_reversal_ols_7_20_10_25_0_75_0` | GSR | 30m | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -1.15 | -1.21 | 299 | 39.8% | 0.43 | +12.4% |
| `alpha_9415_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0_5` | GSR | 30m | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -1.25 | -1.31 | 371 | 38.8% | 0.49 | +12.4% |
| `alpha_9420_gsr_30m_daily_anchored_vwap_ols_0_7_21_1_7_0_2_6_18_m` | GSR | 30m | short_only | -100.0% | $-1,000 | -100.0% | 100.0% | -0.81 | -0.90 | 566 | 40.8% | 0.59 | +12.4% |
| `alpha_9422_xauusd_4h_kalman_efficiency_trend_18_5_0_4_3_30_lo` | XAUUSD | 4h | long_only | +29.9% | $+2,990 | +5.4% | 24.5% | 0.48 | 0.67 | 104 | 43.3% | 1.43 | +98.0% |
| `alpha_9430_xauusd_1h_kalman_efficiency_trend_18_3_0_25_3_30_ls` | XAUUSD | 1h | long_short | -12.5% | $-1,255 | -3.3% | 33.5% | -0.09 | -0.13 | 512 | 32.8% | 0.96 | +99.7% |
| `alpha_9431_xauusd_15m_asia_range_breakout_0_7_20_0_8_ls_eod20` | XAUUSD | 15m | long_short | -19.0% | $-1,903 | -8.2% | 25.5% | -1.12 | -1.54 | 444 | 39.0% | 0.77 | +52.8% |
| `alpha_9446_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b` | XAUUSD | 4h | short_only | -1.9% | $-186 | -0.4% | 11.2% | -0.04 | -0.06 | 68 | 47.1% | 0.97 | +98.0% |
| `alpha_9450_xauusd_30m_kalman_efficiency_trend_12_5_0_55_3_30_so` | XAUUSD | 30m | short_only | -23.6% | $-2,360 | -8.6% | 33.7% | -0.71 | -1.15 | 362 | 30.7% | 0.80 | +78.0% |
| `alpha_9451_xauusd_5m_comp_kalman_eff_prev_day_h_agree_so_eod21` | XAUUSD | 5m | short_only | -4.4% | $-442 | -3.0% | 5.4% | -1.18 | -1.63 | 107 | 33.6% | 0.64 | +7.6% |
| `alpha_9456_xauusd_30m_asymmetric_semivariance_36_0_22_momentum_l` | XAUUSD | 30m | long_short | -11.8% | $-1,183 | -4.1% | 49.2% | -0.09 | -0.15 | 1,468 | 31.5% | 0.98 | +78.0% |
| `alpha_9460_xauusd_1h_kalman_efficiency_trend_18_3_0_4_3_30_ls` | XAUUSD | 1h | long_short | -2.7% | $-269 | -0.7% | 33.2% | 0.04 | 0.06 | 383 | 38.6% | 1.01 | +99.7% |
| `alpha_9461_xauusd_5m_asia_range_breakout_0_7_20_0_8_ls_eod20` | XAUUSD | 5m | long_short | +2.0% | $+196 | +1.3% | 9.3% | 0.21 | 0.34 | 245 | 40.4% | 1.05 | +7.6% |
| `alpha_9462_xauusd_30m_comp_hurst_vari_vwap_volum_filter_ls` | XAUUSD | 30m | long_short | -2.6% | $-257 | -0.9% | 11.1% | -0.12 | -0.20 | 520 | 36.0% | 0.97 | +78.0% |
| `alpha_9466_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -25.5% | $-2,548 | -9.3% | 47.0% | -0.36 | -0.58 | 272 | 41.2% | 0.90 | -29.2% |
| `alpha_9473_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0` | ETHUSDT | 15m | long_only | -4.4% | $-443 | -1.8% | 43.0% | 0.14 | 0.21 | 393 | 47.3% | 1.03 | -49.4% |
| `alpha_9475_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_ls` | ETHUSDT | 5m | long_short | -5.5% | $-552 | -3.8% | 35.8% | 0.07 | 0.13 | 517 | 33.5% | 1.01 | -35.7% |
| `alpha_9488_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt` | ETHUSDT | 1h | short_only | -24.3% | $-2,426 | -6.7% | 36.7% | -0.44 | -0.51 | 122 | 52.5% | 0.78 | +26.6% |
| `alpha_9497_ethusdt_15m_asia_range_breakout_0_7_20_0_8_lo_eod20` | ETHUSDT | 15m | long_only | +8.9% | $+889 | +3.5% | 4.6% | 0.56 | 1.85 | 50 | 50.0% | 1.79 | -49.4% |
| `alpha_9500_ethusdt_4h_gp_ema20_add_fundz_21_max2_0_5_lo` | ETHUSDT | 4h | long_only | +11.6% | $+1,158 | +2.2% | 35.7% | 0.21 | 0.32 | 67 | 44.8% | 1.18 | -61.7% |
| `alpha_9511_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_lo` | ETHUSDT | 5m | long_only | -10.9% | $-1,091 | -7.5% | 33.0% | -0.11 | -0.20 | 404 | 34.4% | 0.98 | -35.7% |
| `alpha_9515_ethusdt_30m_gp_ema20_add_mul_fundz_42_r_0_35_so_eod20` | ETHUSDT | 30m | short_only | +10.3% | $+1,028 | +3.3% | 23.1% | 0.30 | 0.45 | 202 | 49.0% | 1.11 | -29.2% |
| `alpha_9528_ethusdt_15m_kalman_efficiency_trend_18_5_0_55_3_30_lo` | ETHUSDT | 15m | long_only | +6.6% | $+664 | +2.6% | 35.7% | 0.25 | 0.49 | 540 | 32.6% | 1.05 | -49.4% |
| `alpha_9541_ethusdt_15m_asia_range_breakout_0_7_20_0_8_ls_eod20` | ETHUSDT | 15m | long_short | -0.5% | $-52 | -0.2% | 14.0% | 0.00 | 0.01 | 58 | 37.9% | 1.00 | -49.4% |
| `alpha_9545_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust` | NASDAQ | 30m | short_only | -10.0% | $-1,004 | -13.8% | 14.0% | -1.92 | -2.51 | 65 | 33.9% | 0.57 | +13.9% |
| `alpha_9554_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l` | NASDAQ | 5m | long_only | -19.2% | $-1,924 | -25.8% | 27.2% | -2.58 | -4.29 | 221 | 27.1% | 0.68 | +14.0% |
| `alpha_9556_nasdaq_30m_gp_ema20_min2_mul_volr_6_24_0_3_ls_eod22` | NASDAQ | 30m | long_short | -8.9% | $-891 | -12.2% | 12.9% | -0.74 | -1.20 | 182 | 35.7% | 0.87 | +13.9% |
| `alpha_9563_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | -3.7% | $-370 | -5.1% | 5.6% | -1.38 | -1.81 | 39 | 35.9% | 0.66 | +13.9% |
| `alpha_9581_nasdaq_30m_vwap_volume_dislocation_48_2_3_1_7_thrust` | NASDAQ | 30m | long_only | -9.0% | $-900 | -12.4% | 17.3% | -1.85 | -2.74 | 69 | 33.3% | 0.60 | +13.9% |
| `alpha_9592_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_ls` | NASDAQ | 5m | long_short | -17.1% | $-1,713 | -23.1% | 22.8% | -1.87 | -3.46 | 253 | 26.9% | 0.76 | +14.0% |
| `alpha_9593_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt` | NASDAQ | 1h | short_only | -0.6% | $-55 | -0.8% | 6.6% | -0.12 | -0.18 | 38 | 42.1% | 0.96 | +13.9% |
| `alpha_9617_nasdaq_1h_gp_ema20_min2_mul_volr_12_4_0_3_ls` | NASDAQ | 1h | long_short | +5.7% | $+572 | +8.1% | 6.6% | 0.63 | 0.96 | 50 | 52.0% | 1.26 | +13.9% |
| `alpha_9620_nasdaq_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | NASDAQ | 15m | long_only | +11.1% | $+1,108 | +15.8% | 7.8% | 1.26 | 1.97 | 83 | 47.0% | 1.39 | +14.1% |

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

### โมเดลวันนี้ที่ไม่ผ่าน Hard Gate

- `alpha_9395_gsr_1h_gsr_zscore_reversion_vp_96_1_8_0_0_hw96_lo`: เหตุผล `MAX_DD_EXCEEDS_50PCT`
- `alpha_9473_ethusdt_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9475_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_ls`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9460_xauusd_1h_kalman_efficiency_trend_18_3_0_4_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9541_ethusdt_15m_asia_range_breakout_0_7_20_0_8_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9446_xauusd_4h_vwap_volume_dislocation_32_2_3_1_7_thrust_b`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9430_xauusd_1h_kalman_efficiency_trend_18_3_0_25_3_30_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9456_xauusd_30m_asymmetric_semivariance_36_0_22_momentum_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9511_ethusdt_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9593_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9462_xauusd_30m_comp_hurst_vari_vwap_volum_filter_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9405_gsr_30m_session_gated_reversal_vp_7_20_10_25_0_75_0_5`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9466_ethusdt_30m_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9488_ethusdt_1h_vwap_volume_dislocation_48_2_3_1_7_absorpt`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9450_xauusd_30m_kalman_efficiency_trend_12_5_0_55_3_30_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9556_nasdaq_30m_gp_ema20_min2_mul_volr_6_24_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9369_gsr_1h_gsr_zscore_reversion_ols_72_2_0_0_25_hw72_ls`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9420_gsr_30m_daily_anchored_vwap_ols_0_7_21_1_7_0_2_6_18_m`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9431_xauusd_15m_asia_range_breakout_0_7_20_0_8_ls_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9404_gsr_1h_damped_oscillator_reversion_vp_36_14_1_0_1_5_1`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9406_gsr_30m_session_gated_reversal_ols_7_20_10_25_0_75_0`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9451_xauusd_5m_comp_kalman_eff_prev_day_h_agree_so_eod21`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9415_gsr_30m_session_gated_reversal_ols_7_20_8_24_0_76_0_5`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9563_nasdaq_1h_vwap_volume_dislocation_48_2_0_1_45_absorpt`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9581_nasdaq_30m_vwap_volume_dislocation_48_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9592_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_ls`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9545_nasdaq_30m_vwap_volume_dislocation_32_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9554_nasdaq_5m_intraday_orb_7_0_60_20_0_0_1_0_breakout_1_l`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`

# Alpha_mining — Alpha Mining Daily Summary (2026-12-25)

- **Generated (UTC):** `2026-12-27T17:02:04Z`
- **Models Tested Today:** `36` (`ETHUSDT`: 10, `GSR`: 10, `NASDAQ`: 6, `XAUUSD`: 10) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `11208`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=11208` trials = `0.95172`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, Box Inventory Cap Max 1 oz XAU / 100 oz XAG, Cash Ref $1,000, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-25 — 36 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_9625_xauusd_1h_kalman_efficiency_trend_18_3_0_55_3_30_ls` | XAUUSD | 1h | long_short | +3.2% | $+317 | +0.8% | 25.6% | 0.13 | 0.18 | 301 | 40.2% | 1.05 | +100.1% |
| `alpha_9628_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 15m | long_only | -2.3% | $-234 | -1.0% | 17.1% | -0.05 | -0.06 | 267 | 51.3% | 0.99 | +52.8% |
| `alpha_9631_xauusd_30m_asymmetric_semivariance_36_0_22_momentum_l` | XAUUSD | 30m | long_only | +38.7% | $+3,875 | +11.5% | 29.8% | 0.77 | 1.20 | 693 | 35.4% | 1.22 | +78.4% |
| `alpha_9633_xauusd_30m_kalman_efficiency_trend_12_8_0_25_3_30_so` | XAUUSD | 30m | short_only | -34.1% | $-3,410 | -12.9% | 45.0% | -0.90 | -1.48 | 550 | 25.8% | 0.79 | +78.4% |
| `alpha_9636_xauusd_30m_gp_ema20_min2_ema8_wick_4_r_0_3_ls_eod22` | XAUUSD | 30m | long_short | -15.4% | $-1,541 | -5.4% | 30.2% | -0.33 | -0.55 | 689 | 38.5% | 0.93 | +78.4% |
| `alpha_9638_xauusd_15m_asia_range_breakout_0_7_20_0_8_so_eod20` | XAUUSD | 15m | short_only | -16.3% | $-1,628 | -7.0% | 23.2% | -1.48 | -2.06 | 239 | 35.6% | 0.64 | +52.8% |
| `alpha_9647_xauusd_4h_kalman_efficiency_trend_40_5_0_55_3_30_ls` | XAUUSD | 4h | long_short | +33.7% | $+3,370 | +6.0% | 20.9% | 0.47 | 0.66 | 81 | 39.5% | 1.47 | +97.9% |
| `alpha_9649_xauusd_1h_comp_heiken_ma_donchian_b_filter_lo` | XAUUSD | 1h | long_only | +6.4% | $+642 | +1.6% | 22.6% | 0.18 | 0.25 | 452 | 34.1% | 1.06 | +100.1% |
| `alpha_9654_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d` | XAUUSD | 15m | long_short | +23.5% | $+2,351 | +9.0% | 16.2% | 0.67 | 1.01 | 465 | 51.6% | 1.15 | +52.8% |
| `alpha_9656_xauusd_5m_asia_range_breakout_0_7_20_1_2_so_eod20` | XAUUSD | 5m | short_only | +6.1% | $+610 | +4.1% | 13.4% | 0.51 | 0.83 | 214 | 41.1% | 1.13 | +7.4% |
| `alpha_9658_ethusdt_4h_gp_ema20_min2_max2_ret_8_vo_0_5_lo` | ETHUSDT | 4h | long_only | +133.7% | $+13,368 | +18.5% | 30.7% | 0.92 | 1.75 | 42 | 52.4% | 2.42 | -62.0% |
| `alpha_9667_ethusdt_15m_intraday_cvd_imbalance_0_13_21_16_1_6_14` | ETHUSDT | 15m | long_only | -5.9% | $-595 | -2.5% | 29.2% | 0.04 | 0.08 | 878 | 35.4% | 1.01 | -48.0% |
| `alpha_9668_ethusdt_1h_gp_ema20_min2_sub_ret_8_fun_0_3_ls` | ETHUSDT | 1h | long_short | -18.0% | $-1,798 | -4.8% | 48.0% | 0.09 | 0.14 | 499 | 45.9% | 1.02 | +25.3% |
| `alpha_9669_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | ETHUSDT | 5m | long_short | +50.5% | $+5,049 | +31.9% | 22.5% | 1.00 | 2.12 | 479 | 36.3% | 1.17 | -40.8% |
| `alpha_9679_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_16` | ETHUSDT | 15m | long_only | -36.5% | $-3,649 | -16.8% | 47.6% | -0.99 | -1.19 | 268 | 52.6% | 0.75 | -48.0% |
| `alpha_9691_ethusdt_15m_asia_range_breakout_0_7_20_1_2_lo_eod20` | ETHUSDT | 15m | long_only | +0.3% | $+25 | +0.1% | 15.5% | 0.06 | 0.10 | 106 | 47.2% | 1.03 | -48.0% |
| `alpha_9707_ethusdt_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_l` | ETHUSDT | 5m | long_only | +37.9% | $+3,787 | +24.3% | 23.0% | 0.91 | 1.97 | 360 | 38.1% | 1.18 | -40.8% |
| `alpha_9719_ethusdt_30m_gp_ema20_min2_sub_eff_16_wi_0_35_so_eod20` | ETHUSDT | 30m | short_only | +3.9% | $+393 | +1.3% | 17.9% | 0.18 | 0.29 | 43 | 46.5% | 1.12 | -30.7% |
| `alpha_9728_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust` | ETHUSDT | 30m | short_only | -3.4% | $-345 | -1.2% | 23.2% | -0.01 | -0.02 | 239 | 42.3% | 0.99 | -30.7% |
| `alpha_9729_ethusdt_30m_gp_ema20_min2_eff_8_tanh_vo_0_35_so_eod20` | ETHUSDT | 30m | short_only | +11.6% | $+1,157 | +3.7% | 39.8% | 0.29 | 0.45 | 776 | 44.2% | 1.05 | -30.7% |
| `alpha_9733_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust` | NASDAQ | 30m | short_only | -13.6% | $-1,358 | -18.4% | 15.8% | -1.65 | -2.49 | 195 | 34.4% | 0.74 | +15.3% |
| `alpha_9742_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_lo` | NASDAQ | 5m | long_only | -16.2% | $-1,619 | -21.8% | 24.5% | -1.99 | -3.54 | 212 | 28.3% | 0.72 | +15.4% |
| `alpha_9756_nasdaq_30m_gp_ema20_min2_ema20_ret_32_0_3_ls_eod22` | NASDAQ | 30m | long_short | -8.9% | $-887 | -12.1% | 16.4% | -0.77 | -1.26 | 170 | 35.3% | 0.85 | +15.3% |
| `alpha_9768_nasdaq_30m_gp_ema20_min2_fundz_42_neg_0_35_so_eod20` | NASDAQ | 30m | short_only | -23.7% | $-2,373 | -31.4% | 29.7% | -2.20 | -3.14 | 232 | 38.4% | 0.69 | +15.3% |
| `alpha_9776_nasdaq_15m_overnight_gap_intraday_20_7_20_0_8_4_5_24` | NASDAQ | 15m | long_short | +0.5% | $+50 | +0.7% | 4.2% | 0.17 | 0.22 | 56 | 51.8% | 1.05 | +15.5% |
| `alpha_9780_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_lo` | NASDAQ | 5m | long_only | -12.8% | $-1,277 | -17.3% | 22.3% | -1.56 | -2.82 | 202 | 30.2% | 0.77 | +15.4% |
| `alpha_9813_gsr_1d_gsr_ratio_trend_vp_10_40_20_0_2_0_0_hw60_ls` | GSR | 1d | long_short | +190.7% | $+1,907 | +30.6% | 57.2% | 0.81 | 1.12 | 25 | 48.0% | 3.76 | +13.2% |
| `alpha_9814_gsr_1d_gsr_ratio_trend_ols_10_40_20_0_2_0_0_hw60_ls` | GSR | 1d | long_short | +77.9% | $+779 | +15.5% | 52.7% | 0.56 | 0.76 | 25 | 52.0% | 2.45 | +13.2% |
| `alpha_9816_gsr_4h_gsr_ou_halflife_vp_48_1_6_0_15_2_0_30_0_hw48_l` | GSR | 4h | long_short | +46.7% | $+467 | +10.1% | 48.6% | 0.44 | 0.67 | 137 | 54.0% | 1.19 | +13.8% |
| `alpha_9822_gsr_1h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40` | GSR | 1h | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -1.01 | -1.16 | 257 | 53.7% | 0.52 | +13.2% |
| `alpha_9829_gsr_30m_session_gated_reversal_vp_7_20_8_24_0_76_0_50` | GSR | 30m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.30 | -1.38 | 199 | 36.2% | 0.32 | +12.4% |
| `alpha_9832_gsr_4h_hurst_variance_regime_dn_4_36_0_1_1_6_hw60_lo` | GSR | 4h | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -0.11 | -0.27 | 75 | 28.0% | 0.23 | +13.8% |
| `alpha_9836_gsr_1h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48` | GSR | 1h | long_only | -6.1% | $-61 | -1.6% | 27.3% | 0.02 | 0.03 | 241 | 43.1% | 0.97 | +13.2% |
| `alpha_9842_gsr_30m_session_gated_reversal_vp_7_20_8_24_0_76_0_50` | GSR | 30m | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -1.41 | -1.52 | 286 | 38.1% | 0.37 | +12.4% |
| `alpha_9846_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0_5` | GSR | 30m | long_short | -100.0% | $-1,000 | -100.0% | 100.0% | -0.78 | -1.03 | 303 | 37.3% | 0.46 | +12.4% |
| `alpha_9851_gsr_30m_daily_anchored_vwap_vp_0_7_21_2_1_0_2_6_18_me` | GSR | 30m | long_only | -100.0% | $-1,000 | -100.0% | 100.0% | -1.36 | -1.44 | 400 | 42.2% | 0.43 | +12.4% |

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

- `alpha_9813_gsr_1d_gsr_ratio_trend_vp_10_40_20_0_2_0_0_hw60_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_9814_gsr_1d_gsr_ratio_trend_ols_10_40_20_0_2_0_0_hw60_ls`: เหตุผล `TRADES_LT_30, MAX_DD_EXCEEDS_50PCT`
- `alpha_9668_ethusdt_1h_gp_ema20_min2_sub_ret_8_fun_0_3_ls`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9667_ethusdt_15m_intraday_cvd_imbalance_0_13_21_16_1_6_14`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9836_gsr_1h_gsr_ou_halflife_ols_48_1_6_0_15_2_0_30_0_hw48`: เหตุผล `RETURN_NOT_PROFITABLE`
- `alpha_9728_ethusdt_30m_vwap_volume_dislocation_72_2_3_1_7_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9628_xauusd_15m_overnight_gap_intraday_20_7_20_0_3_4_5_0_d`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9832_gsr_4h_hurst_variance_regime_dn_4_36_0_1_1_6_hw60_lo`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9636_xauusd_30m_gp_ema20_min2_ema8_wick_4_r_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9756_nasdaq_30m_gp_ema20_min2_ema20_ret_32_0_3_ls_eod22`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9846_gsr_30m_session_gated_reversal_vp_7_20_12_28_0_72_0_5`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9633_xauusd_30m_kalman_efficiency_trend_12_8_0_25_3_30_so`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9679_ethusdt_15m_prev_day_hl_intraday_13_21_sweep_fade_16`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9822_gsr_1h_gsr_zscore_reversion_vp_36_1_6_0_1_0_0_0_hw40`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9829_gsr_30m_session_gated_reversal_vp_7_20_8_24_0_76_0_50`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9851_gsr_30m_daily_anchored_vwap_vp_0_7_21_2_1_0_2_6_18_me`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9842_gsr_30m_session_gated_reversal_vp_7_20_8_24_0_76_0_50`: เหตุผล `LIQUIDATED, MAX_DD_EXCEEDS_50PCT, RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9638_xauusd_15m_asia_range_breakout_0_7_20_0_8_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9780_nasdaq_5m_intraday_orb_7_0_60_20_0_15_1_5_retest_1_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9733_nasdaq_30m_vwap_volume_dislocation_48_1_6_1_25_thrust`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9742_nasdaq_5m_intraday_orb_7_0_60_20_0_0_0_0_retest_1_lo`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`
- `alpha_9768_nasdaq_30m_gp_ema20_min2_fundz_42_neg_0_35_so_eod20`: เหตุผล `RETURN_NOT_PROFITABLE, SHARPE_LE_0`

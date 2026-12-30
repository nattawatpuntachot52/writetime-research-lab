# Alpha_mining — Alpha Mining Daily Summary (2026-12-30)

- **Generated (UTC):** `2026-12-30T00:37:11Z`
- **Models Tested Today:** `17` (`ETHUSDT`: 6, `NASDAQ`: 1, `XAUUSD`: 10) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `13015`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=13015` trials = `0.230674`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-30 — 17 โมเดล)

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

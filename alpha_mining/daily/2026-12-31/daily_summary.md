# Alpha_mining — Alpha Mining Daily Summary (2026-12-31)

- **Generated (UTC):** `2026-12-31T00:37:23Z`
- **Models Tested Today:** `21` (`ETHUSDT`: 10, `NASDAQ`: 3, `XAUUSD`: 8) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `14178`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=14178` trials = `0.231266`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-31 — 21 โมเดล)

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
| **#8** | `alpha_13956_xauusd_5m_asia_range_breakout_0_6_18_1_8_so_eod18` | XAUUSD | 5m | 1.41 | +24.9% | 10.1% | 254 | 0.12 | `2026-12-31` |
| **#9** | `alpha_8141_xauusd_30m_comp_asymmetric_vwap_volum_dip_in_lo` | XAUUSD | 30m | 1.40 | +16.4% | 3.1% | 90 | 0.05 | `2026-12-22` |

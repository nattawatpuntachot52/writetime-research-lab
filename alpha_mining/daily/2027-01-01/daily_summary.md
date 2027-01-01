# Alpha_mining — Alpha Mining Daily Summary (2027-01-01)

- **Generated (UTC):** `2027-01-01T03:58:30Z`
- **Models Tested Today:** `8` (`ETHUSDT`: 3, `GSR`: 2, `NASDAQ`: 1, `XAUUSD`: 2) | **Rounds:** `[1, 2]` | **Cumulative Trials (`N_trials`):** `15547`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=15547` trials = `0.232535`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2027-01-01 — 8 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_14182_xauusd_30m_gp_ema20_sub_ret_32_zs24_vo_0_5_lo_eod0` | XAUUSD | 30m | long_only | +13.5% | $+1,354 | +4.3% | 11.2% | 0.50 | 0.77 | 732 | 46.0% | 1.11 | +70.7% |
| `alpha_14198_xauusd_5m_asia_range_breakout_0_6_18_1_2_ls_eod18` | XAUUSD | 5m | long_short | +13.0% | $+1,300 | +8.6% | 10.0% | 0.74 | 1.12 | 379 | 48.0% | 1.15 | +5.8% |
| `alpha_14296_ethusdt_30m_gp_ema20_max2_sub_ret_8_ret_0_5_lo_eod0` | ETHUSDT | 30m | long_only | +47.9% | $+4,790 | +13.9% | 13.2% | 1.28 | 4.70 | 56 | 53.6% | 2.94 | -33.5% |
| `alpha_14297_ethusdt_1h_gp_ema20_add_gt05_volr_8_32_0_35_so` | ETHUSDT | 1h | short_only | +28.1% | $+2,809 | +6.4% | 18.1% | 0.44 | 0.79 | 79 | 46.8% | 1.33 | +33.2% |
| `alpha_15423_ethusdt_30m_intraday_cvd_imbalance_0_13_21_12_1_4_10` | ETHUSDT | 30m | short_only | +0.1% | $+14 | +0.0% | 38.5% | 0.15 | 0.27 | 942 | 35.6% | 1.03 | -33.5% |
| `alpha_14342_nasdaq_1h_gp_ema20_min2_gt05_ret_32_s_0_3_ls` | NASDAQ | 1h | long_short | +2.6% | $+260 | +3.6% | 9.7% | 0.30 | 0.48 | 85 | 44.7% | 1.09 | +13.8% |
| `alpha_14414_gsr_4h_gsr_vol_spread_divergence_tls_cvd_24_72_24_1` | GSR | 4h | long_short | +2.0% | $+160 | +0.5% | 3.3% | 0.29 | 0.42 | 53 | 54.7% | 1.29 | +15.1% |
| `alpha_14446_gsr_1h_gsr_ou_halflife_kf_cvd_pyr3_240_1_7_0_15_6_0` | GSR | 1h | long_only | +2.1% | $+170 | +0.5% | 2.3% | 0.45 | 0.80 | 199 | 35.2% | 1.41 | +14.3% |

## 2. Cumulative Top-9 Ranking Board (Full Sharpe สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Sym | TF | Sharpe | Return | Max DD | Trades | DSR≈ | Batch |
|---:|---|---|---|---:|---:|---:|---:|---:|---|
| **#1** | `alpha_5039_xauusd_5m_gp_ema20_min2_neg_ret_32_su_0_5_lo` | XAUUSD | 5m | 2.31 | +7.3% | 2.1% | 33 | 0.46 | `2026-12-16` |
| **#2** | `alpha_2537_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.84 | +13.3% | 4.3% | 35 | 0.00 | `2026-12-11` |
| **#3** | `alpha_14846_xauusd_5m_intraday_orb_0_0_60_18_0_0_0_0_breakout_1` | XAUUSD | 5m | 1.81 | +60.2% | 10.4% | 540 | 0.24 | `2026-12-31` |
| **#4** | `alpha_2571_nasdaq_4h_vwap_volume_dislocation_20_2_3_1_7_thrust_b` | NASDAQ | 4h | 1.65 | +13.5% | 4.6% | 35 | 0.00 | `2026-12-11` |
| **#5** | `alpha_7145_nasdaq_4h_comp_heiken_ma_ibs_revers_dip_in_lo` | NASDAQ | 4h | 1.64 | +9.5% | 3.3% | 84 | 0.00 | `2026-12-20` |
| **#6** | `alpha_335_nasdaq_30m_comp_kalman_eff_liquidity_dip_in_lo` | NASDAQ | 30m | 1.64 | +7.0% | 5.2% | 47 | 0.00 | `2026-11-28` |
| **#7** | `alpha_14101_nasdaq_15m_overnight_gap_intraday_6_13_21_0_5_4_5_16` | NASDAQ | 15m | 1.59 | +7.4% | 4.0% | 52 | 0.00 | `2026-12-30` |
| **#8** | `alpha_7400_xauusd_30m_gp_ema20_min2_add_ret_32_vo_0_5_lo` | XAUUSD | 30m | 1.49 | +17.7% | 2.7% | 38 | 0.06 | `2026-12-20` |
| **#9** | `alpha_13956_xauusd_5m_asia_range_breakout_0_6_18_1_8_so_eod18` | XAUUSD | 5m | 1.44 | +25.6% | 10.2% | 255 | 0.13 | `2026-12-30` |

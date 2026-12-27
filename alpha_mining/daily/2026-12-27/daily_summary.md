# Alpha_mining — Alpha Mining Daily Summary (2026-12-27)

- **Generated (UTC):** `2026-12-27T17:02:04Z`
- **Models Tested Today:** `33` (`GSR`: 33) | **Rounds:** `[1]` | **Cumulative Trials (`N_trials`):** `11208`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=11208` trials = `0.95172`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, Box Inventory Cap Max 1 oz XAU / 100 oz XAG, Cash Ref $1,000, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-27 — 33 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_11170_gsr_4h_gsr_ou_halflife_mv_60_1_8_0_2_2_0_35_0_hw60_l` | GSR | 4h | long_short | +80.8% | $+808 | +16.0% | 39.6% | 0.71 | 1.10 | 105 | 53.3% | 1.47 | +13.8% |
| `alpha_11171_gsr_4h_gsr_ou_halflife_tls_60_1_8_0_2_2_0_35_0_hw60` | GSR | 4h | long_short | +88.7% | $+887 | +17.2% | 40.3% | 0.76 | 1.19 | 105 | 52.4% | 1.55 | +13.8% |
| `alpha_11172_gsr_4h_gsr_ou_halflife_atr_60_1_8_0_2_2_0_35_0_hw60` | GSR | 4h | long_short | +82.6% | $+826 | +16.3% | 32.7% | 0.74 | 1.12 | 105 | 54.3% | 1.46 | +13.8% |
| `alpha_11173_gsr_4h_gsr_ou_halflife_kf_60_1_8_0_2_2_0_35_0_hw60_l` | GSR | 4h | long_short | +74.0% | $+740 | +14.9% | 33.9% | 0.68 | 1.03 | 105 | 50.5% | 1.44 | +13.8% |
| `alpha_11174_gsr_4h_gsr_ou_halflife_ols_vt_60_1_8_0_2_2_0_35_0_hw` | GSR | 4h | long_short | +91.4% | $+914 | +17.6% | 35.8% | 0.88 | 1.42 | 105 | 50.5% | 1.67 | +13.8% |
| `alpha_11175_gsr_4h_gsr_ou_halflife_ols_cvd_60_1_8_0_2_2_0_35_0_h` | GSR | 4h | long_short | +76.5% | $+765 | +15.3% | 29.3% | 0.90 | 1.49 | 105 | 50.5% | 1.68 | +13.8% |
| `alpha_11176_gsr_4h_gsr_ou_halflife_ols_ddt_60_1_8_0_2_2_0_35_0_h` | GSR | 4h | long_short | +48.7% | $+487 | +10.4% | 20.2% | 0.76 | 1.21 | 105 | 50.5% | 1.55 | +13.8% |
| `alpha_11177_gsr_4h_gsr_ou_halflife_atr_cvd_60_1_8_0_2_2_0_35_0_h` | GSR | 4h | long_short | +61.9% | $+619 | +12.8% | 27.9% | 0.74 | 1.16 | 105 | 54.3% | 1.49 | +13.8% |
| `alpha_11178_gsr_1h_gsr_zscore_reversion_kf_96_1_8_0_0_hw96_lo` | GSR | 1h | long_only | +39.8% | $+398 | +8.7% | 45.2% | 0.46 | 0.73 | 105 | 58.1% | 1.24 | +13.2% |
| `alpha_11179_gsr_1h_gsr_zscore_reversion_tls_96_1_8_0_0_hw96_lo` | GSR | 1h | long_only | +39.8% | $+398 | +8.8% | 47.0% | 0.47 | 0.75 | 105 | 60.0% | 1.26 | +13.2% |
| `alpha_11182_gsr_1h_gsr_zscore_reversion_ols_vt_96_1_8_0_0_hw96_s` | GSR | 1h | long_only | +30.2% | $+302 | +6.8% | 31.3% | 0.45 | 0.67 | 105 | 60.0% | 1.22 | +13.2% |
| `alpha_11183_gsr_4h_gsr_coint_residual_kf_cvd_ols_80_2_0_0_15_0_5` | GSR | 4h | long_short | +32.4% | $+324 | +7.3% | 28.5% | 0.47 | 0.66 | 78 | 62.8% | 1.35 | +13.8% |
| `alpha_11184_gsr_4h_gsr_coint_residual_ols_cvd_ols_80_2_0_0_15_0` | GSR | 4h | long_short | +24.4% | $+244 | +5.6% | 30.3% | 0.38 | 0.52 | 78 | 60.3% | 1.26 | +13.8% |
| `alpha_11185_gsr_4h_gsr_coint_residual_tls_cvd_ols_80_2_0_0_15_0` | GSR | 4h | long_short | +23.3% | $+233 | +5.4% | 30.7% | 0.37 | 0.50 | 78 | 59.0% | 1.24 | +13.8% |
| `alpha_11187_gsr_4h_gsr_regime_switch_ols_cvd_ols_80_1_9_0_2_0_55` | GSR | 4h | long_short | +29.3% | $+293 | +6.6% | 24.7% | 0.43 | 0.61 | 83 | 57.8% | 1.26 | +13.8% |
| `alpha_11188_gsr_4h_gsr_regime_switch_kf_cvd_ols_80_1_9_0_2_0_55` | GSR | 4h | long_short | +26.4% | $+264 | +6.0% | 25.6% | 0.40 | 0.57 | 83 | 59.0% | 1.25 | +13.8% |
| `alpha_11190_gsr_4h_gsr_vol_spread_divergence_kf_24_72_24_1_3_1_1` | GSR | 4h | long_short | +25.2% | $+252 | +5.8% | 20.2% | 0.43 | 0.66 | 62 | 56.5% | 1.30 | +13.8% |
| `alpha_11191_gsr_4h_gsr_vol_spread_divergence_kf_cvd_24_72_24_1_3` | GSR | 4h | long_short | +18.1% | $+181 | +4.2% | 15.2% | 0.39 | 0.61 | 62 | 56.5% | 1.27 | +13.8% |
| `alpha_11193_gsr_4h_gsr_ou_halflife_ols_eq3_60_1_8_0_2_2_0_35_0_h` | GSR | 4h | long_short | +60.9% | $+609 | +12.7% | 25.1% | 0.78 | 1.20 | 187 | 50.3% | 1.66 | +13.8% |
| `alpha_11194_gsr_4h_gsr_ou_halflife_ols_cvd_eq3_60_1_8_0_2_2_0_35` | GSR | 4h | long_short | +54.7% | $+547 | +11.5% | 15.4% | 0.97 | 1.71 | 187 | 50.3% | 1.85 | +13.8% |
| `alpha_11195_gsr_4h_gsr_ou_halflife_ols_vt_eq3_60_1_8_0_2_2_0_35` | GSR | 4h | long_short | +60.1% | $+601 | +12.5% | 19.6% | 0.91 | 1.51 | 187 | 50.3% | 1.76 | +13.8% |
| `alpha_11196_gsr_4h_gsr_ou_halflife_ols_pyr3_60_1_8_0_2_2_0_35_0` | GSR | 4h | long_short | +52.7% | $+527 | +11.2% | 23.7% | 0.75 | 1.15 | 187 | 50.3% | 1.70 | +13.8% |
| `alpha_11197_gsr_4h_gsr_ou_halflife_ols_cvd_pyr3_60_1_8_0_2_2_0_3` | GSR | 4h | long_short | +50.3% | $+503 | +10.7% | 12.1% | 1.00 | 1.85 | 187 | 50.3% | 1.99 | +13.8% |
| `alpha_11198_gsr_4h_gsr_ou_halflife_ols_g4tp_60_1_8_0_2_2_0_35_0` | GSR | 4h | long_short | +11.2% | $+112 | +2.7% | 17.2% | 0.28 | 0.46 | 330 | 48.2% | 1.13 | +13.8% |
| `alpha_11199_gsr_4h_gsr_ou_halflife_ols_cvd_g4tp_60_1_8_0_2_2_0_3` | GSR | 4h | long_short | +11.8% | $+118 | +2.8% | 11.2% | 0.39 | 0.67 | 330 | 48.2% | 1.20 | +13.8% |
| `alpha_11200_gsr_4h_gsr_ou_halflife_ols_eq3_48_1_6_0_15_2_0_30_0` | GSR | 4h | long_only | +53.2% | $+532 | +11.3% | 15.2% | 0.86 | 1.42 | 142 | 55.6% | 1.95 | +13.8% |
| `alpha_11201_gsr_4h_gsr_ou_halflife_ols_cvd_eq3_48_1_6_0_15_2_0_3` | GSR | 4h | long_only | +49.4% | $+494 | +10.6% | 11.2% | 1.07 | 1.95 | 142 | 55.6% | 2.21 | +13.8% |
| `alpha_11202_gsr_4h_gsr_ou_halflife_ols_pyr3_48_1_6_0_15_2_0_30_0` | GSR | 4h | long_only | +45.6% | $+456 | +9.9% | 13.9% | 0.84 | 1.38 | 142 | 55.6% | 1.95 | +13.8% |
| `alpha_11203_gsr_4h_gsr_ou_halflife_ols_g4tp_48_1_6_0_15_2_0_30_0` | GSR | 4h | long_only | +16.8% | $+168 | +4.0% | 17.7% | 0.46 | 0.69 | 274 | 55.5% | 1.30 | +13.8% |
| `alpha_11204_gsr_4h_gsr_ou_halflife_ols_cvd_48_1_6_0_15_2_0_30_0` | GSR | 4h | long_only | +69.7% | $+697 | +14.2% | 18.3% | 1.05 | 1.95 | 71 | 54.9% | 2.09 | +13.8% |
| `alpha_11205_gsr_1h_gsr_zscore_reversion_ols_cvd_eq3_96_1_8_0_0_h` | GSR | 1h | long_only | +14.2% | $+142 | +3.4% | 26.0% | 0.29 | 0.42 | 243 | 56.0% | 1.15 | +13.2% |
| `alpha_11207_gsr_4h_gsr_coint_residual_kf_cvd_eq3_ols_80_1_8_0_15` | GSR | 4h | long_short | +26.0% | $+260 | +6.0% | 27.6% | 0.47 | 0.66 | 183 | 61.2% | 1.34 | +13.8% |
| `alpha_11208_gsr_4h_gsr_coint_residual_ols_cvd_g4tp_ols_80_1_8_0` | GSR | 4h | long_short | +2.9% | $+29 | +0.7% | 12.2% | 0.13 | 0.20 | 317 | 56.1% | 1.07 | +13.8% |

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

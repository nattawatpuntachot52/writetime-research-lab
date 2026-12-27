# Alpha_mining — Alpha Mining Daily Summary (2026-12-27)

- **Generated (UTC):** `2026-12-27T17:45:33Z`
- **Models Tested Today:** `57` (`GSR`: 57) | **Rounds:** `[1, 2, 3]` | **Cumulative Trials (`N_trials`):** `11270`
- **Top-9 Rule:** `Full Sharpe DESC -> Max DD ASC` (Full Backtest — No IS/OOS) | **Hard Gates:** `no liquidation`, `trades >= 30`, `Total Return > 0`, `Sharpe > 0`, `Max DD <= 50%`
- **Multiple-testing:** expected max daily Sharpe under H0 for `N=11270` trials = `0.951067`; `DSR≈` is the probability a model beats that haircut.
- **Asset feeds:** XAUUSD uses `PAXGUSDT` spot proxy (2 bps/side); ETHUSDT uses Binance USD-M perp (5 bps/side); NASDAQ uses Binance USD-M `QQQUSDT` perp proxy (5 bps/side); GSR uses real Valetax MT5 `XAUUSD.vxc` + `XAGUSD.vxc` 2-leg pairs (4-year lookback, 1x Full-Cash $8,000 Gross Collateral + Box Cap Max 1 oz XAU / 100 oz XAG, Zero Leverage, per-bar spread + asymmetric overnight swap).

## 1. โมเดลที่ Mine วันนี้ (2026-12-27 — 57 โมเดล)

| Model ID | Sym | TF | Dir | Return | PnL ($) | CAGR | Max DD | Sharpe | Sortino | Trades | Win% | PF | B&H |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `alpha_11170_gsr_4h_gsr_ou_halflife_mv_60_1_8_0_2_2_0_35_0_hw60_l` | GSR | 4h | long_short | +10.1% | $+808 | +2.4% | 6.2% | 0.66 | 0.99 | 105 | 53.3% | 1.47 | +13.8% |
| `alpha_11171_gsr_4h_gsr_ou_halflife_tls_60_1_8_0_2_2_0_35_0_hw60` | GSR | 4h | long_short | +11.1% | $+887 | +2.7% | 5.9% | 0.73 | 1.10 | 105 | 52.4% | 1.55 | +13.8% |
| `alpha_11172_gsr_4h_gsr_ou_halflife_atr_60_1_8_0_2_2_0_35_0_hw60` | GSR | 4h | long_short | +10.3% | $+826 | +2.5% | 6.7% | 0.67 | 0.97 | 105 | 54.3% | 1.46 | +13.8% |
| `alpha_11173_gsr_4h_gsr_ou_halflife_kf_60_1_8_0_2_2_0_35_0_hw60_l` | GSR | 4h | long_short | +9.3% | $+740 | +2.2% | 6.2% | 0.61 | 0.90 | 105 | 50.5% | 1.44 | +13.8% |
| `alpha_11174_gsr_4h_gsr_ou_halflife_ols_vt_60_1_8_0_2_2_0_35_0_hw` | GSR | 4h | long_short | +11.4% | $+914 | +2.7% | 4.5% | 0.90 | 1.47 | 105 | 50.5% | 1.67 | +13.8% |
| `alpha_11175_gsr_4h_gsr_ou_halflife_ols_cvd_60_1_8_0_2_2_0_35_0_h` | GSR | 4h | long_short | +9.6% | $+765 | +2.3% | 3.7% | 0.90 | 1.51 | 105 | 50.5% | 1.68 | +13.8% |
| `alpha_11176_gsr_4h_gsr_ou_halflife_ols_ddt_60_1_8_0_2_2_0_35_0_h` | GSR | 4h | long_short | +10.5% | $+842 | +2.5% | 4.2% | 0.89 | 1.44 | 105 | 50.5% | 1.65 | +13.8% |
| `alpha_11177_gsr_4h_gsr_ou_halflife_atr_cvd_60_1_8_0_2_2_0_35_0_h` | GSR | 4h | long_short | +7.7% | $+619 | +1.9% | 3.7% | 0.73 | 1.14 | 105 | 54.3% | 1.49 | +13.8% |
| `alpha_11178_gsr_1h_gsr_zscore_reversion_kf_96_1_8_0_0_hw96_lo` | GSR | 1h | long_only | +5.0% | $+398 | +1.2% | 7.3% | 0.38 | 0.57 | 105 | 58.1% | 1.24 | +13.2% |
| `alpha_11179_gsr_1h_gsr_zscore_reversion_tls_96_1_8_0_0_hw96_lo` | GSR | 1h | long_only | +5.0% | $+398 | +1.2% | 7.4% | 0.39 | 0.60 | 105 | 60.0% | 1.26 | +13.2% |
| `alpha_11182_gsr_1h_gsr_zscore_reversion_ols_vt_96_1_8_0_0_hw96_s` | GSR | 1h | long_only | +3.8% | $+302 | +0.9% | 5.1% | 0.36 | 0.52 | 105 | 60.0% | 1.22 | +13.2% |
| `alpha_11183_gsr_4h_gsr_coint_residual_kf_cvd_ols_80_2_0_0_15_0_5` | GSR | 4h | long_short | +4.0% | $+324 | +1.0% | 4.2% | 0.42 | 0.59 | 78 | 62.8% | 1.35 | +13.8% |
| `alpha_11184_gsr_4h_gsr_coint_residual_ols_cvd_ols_80_2_0_0_15_0` | GSR | 4h | long_short | +3.1% | $+244 | +0.8% | 4.4% | 0.32 | 0.43 | 78 | 60.3% | 1.26 | +13.8% |
| `alpha_11185_gsr_4h_gsr_coint_residual_tls_cvd_ols_80_2_0_0_15_0` | GSR | 4h | long_short | +2.9% | $+233 | +0.7% | 4.5% | 0.30 | 0.40 | 78 | 59.0% | 1.24 | +13.8% |
| `alpha_11187_gsr_4h_gsr_regime_switch_ols_cvd_ols_80_1_9_0_2_0_55` | GSR | 4h | long_short | +3.7% | $+293 | +0.9% | 3.7% | 0.36 | 0.50 | 83 | 57.8% | 1.26 | +13.8% |
| `alpha_11188_gsr_4h_gsr_regime_switch_kf_cvd_ols_80_1_9_0_2_0_55` | GSR | 4h | long_short | +3.3% | $+264 | +0.8% | 3.5% | 0.34 | 0.48 | 83 | 59.0% | 1.25 | +13.8% |
| `alpha_11190_gsr_4h_gsr_vol_spread_divergence_kf_24_72_24_1_3_1_1` | GSR | 4h | long_short | +3.2% | $+252 | +0.8% | 2.6% | 0.38 | 0.58 | 62 | 56.5% | 1.30 | +13.8% |
| `alpha_11191_gsr_4h_gsr_vol_spread_divergence_kf_cvd_24_72_24_1_3` | GSR | 4h | long_short | +2.3% | $+181 | +0.6% | 2.4% | 0.34 | 0.52 | 62 | 56.5% | 1.27 | +13.8% |
| `alpha_11193_gsr_4h_gsr_ou_halflife_ols_eq3_60_1_8_0_2_2_0_35_0_h` | GSR | 4h | long_short | +7.6% | $+609 | +1.9% | 4.7% | 0.71 | 1.05 | 187 | 50.3% | 1.66 | +13.8% |
| `alpha_11194_gsr_4h_gsr_ou_halflife_ols_cvd_eq3_60_1_8_0_2_2_0_35` | GSR | 4h | long_short | +6.8% | $+547 | +1.7% | 2.1% | 0.96 | 1.68 | 187 | 50.3% | 1.85 | +13.8% |
| `alpha_11195_gsr_4h_gsr_ou_halflife_ols_vt_eq3_60_1_8_0_2_2_0_35` | GSR | 4h | long_short | +7.5% | $+601 | +1.8% | 2.8% | 0.90 | 1.48 | 187 | 50.3% | 1.76 | +13.8% |
| `alpha_11196_gsr_4h_gsr_ou_halflife_ols_pyr3_60_1_8_0_2_2_0_35_0` | GSR | 4h | long_short | +6.6% | $+527 | +1.6% | 4.3% | 0.68 | 0.99 | 187 | 50.3% | 1.70 | +13.8% |
| `alpha_11197_gsr_4h_gsr_ou_halflife_ols_cvd_pyr3_60_1_8_0_2_2_0_3` | GSR | 4h | long_short | +6.3% | $+503 | +1.5% | 1.8% | 0.99 | 1.80 | 187 | 50.3% | 1.99 | +13.8% |
| `alpha_11198_gsr_4h_gsr_ou_halflife_ols_g4tp_60_1_8_0_2_2_0_35_0` | GSR | 4h | long_short | +1.4% | $+112 | +0.3% | 2.3% | 0.25 | 0.41 | 330 | 48.2% | 1.13 | +13.8% |
| `alpha_11199_gsr_4h_gsr_ou_halflife_ols_cvd_g4tp_60_1_8_0_2_2_0_3` | GSR | 4h | long_short | +1.5% | $+118 | +0.4% | 1.4% | 0.38 | 0.65 | 330 | 48.2% | 1.20 | +13.8% |
| `alpha_11200_gsr_4h_gsr_ou_halflife_ols_eq3_48_1_6_0_15_2_0_30_0` | GSR | 4h | long_only | +6.7% | $+532 | +1.6% | 2.5% | 0.82 | 1.33 | 142 | 55.6% | 1.95 | +13.8% |
| `alpha_11201_gsr_4h_gsr_ou_halflife_ols_cvd_eq3_48_1_6_0_15_2_0_3` | GSR | 4h | long_only | +6.2% | $+494 | +1.5% | 1.7% | 1.04 | 1.88 | 142 | 55.6% | 2.21 | +13.8% |
| `alpha_11202_gsr_4h_gsr_ou_halflife_ols_pyr3_48_1_6_0_15_2_0_30_0` | GSR | 4h | long_only | +5.7% | $+456 | +1.4% | 2.2% | 0.81 | 1.31 | 142 | 55.6% | 1.95 | +13.8% |
| `alpha_11203_gsr_4h_gsr_ou_halflife_ols_g4tp_48_1_6_0_15_2_0_30_0` | GSR | 4h | long_only | +2.1% | $+168 | +0.5% | 2.3% | 0.46 | 0.69 | 274 | 55.5% | 1.30 | +13.8% |
| `alpha_11204_gsr_4h_gsr_ou_halflife_ols_cvd_48_1_6_0_15_2_0_30_0` | GSR | 4h | long_only | +8.7% | $+697 | +2.1% | 3.0% | 0.99 | 1.83 | 71 | 54.9% | 2.09 | +13.8% |
| `alpha_11205_gsr_1h_gsr_zscore_reversion_ols_cvd_eq3_96_1_8_0_0_h` | GSR | 1h | long_only | +1.8% | $+142 | +0.4% | 4.0% | 0.22 | 0.31 | 243 | 56.0% | 1.15 | +13.2% |
| `alpha_11207_gsr_4h_gsr_coint_residual_kf_cvd_eq3_ols_80_1_8_0_15` | GSR | 4h | long_short | +3.3% | $+260 | +0.8% | 4.2% | 0.42 | 0.59 | 183 | 61.2% | 1.34 | +13.8% |
| `alpha_11208_gsr_4h_gsr_coint_residual_ols_cvd_g4tp_ols_80_1_8_0` | GSR | 4h | long_short | +0.4% | $+29 | +0.1% | 1.5% | 0.11 | 0.16 | 317 | 56.1% | 1.07 | +13.8% |
| `alpha_11223_gsr_4h_gsr_nuclear_decay_cascade_ols_cvd_72_16_1_7_0` | GSR | 4h | long_short | +3.8% | $+307 | +0.9% | 3.4% | 0.43 | 0.73 | 86 | 45.4% | 1.29 | +13.8% |
| `alpha_11224_gsr_4h_gsr_nuclear_decay_cascade_ols_cvd_eq3_72_16_1` | GSR | 4h | long_short | +4.8% | $+381 | +1.2% | 2.7% | 0.72 | 1.35 | 167 | 45.5% | 1.59 | +13.8% |
| `alpha_11225_gsr_4h_gsr_nuclear_decay_cascade_ols_cvd_pyr3_60_14` | GSR | 4h | long_only | +1.6% | $+128 | +0.4% | 2.3% | 0.42 | 0.73 | 101 | 46.5% | 1.47 | +13.8% |
| `alpha_11228_gsr_4h_gsr_quantum_potential_well_ols_cvd_80_1_7_0_2` | GSR | 4h | long_short | +10.7% | $+853 | +2.6% | 6.8% | 0.76 | 1.21 | 83 | 55.4% | 1.62 | +13.8% |
| `alpha_11229_gsr_4h_gsr_quantum_potential_well_ols_cvd_eq3_80_1_7` | GSR | 4h | long_short | +8.0% | $+640 | +1.9% | 6.0% | 0.66 | 1.06 | 179 | 54.2% | 1.62 | +13.8% |
| `alpha_11230_gsr_4h_gsr_quantum_potential_well_ols_cvd_pyr3_72_1` | GSR | 4h | long_only | +3.5% | $+278 | +0.9% | 4.8% | 0.44 | 0.63 | 133 | 51.9% | 1.44 | +13.8% |
| `alpha_11233_gsr_4h_gsr_modern_math_manifold_ols_cvd_20_96_1_4_0` | GSR | 4h | long_short | +4.5% | $+363 | +1.1% | 6.3% | 0.29 | 0.44 | 59 | 64.4% | 1.35 | +13.8% |
| `alpha_11234_gsr_4h_gsr_modern_math_manifold_ols_cvd_eq3_20_96_1` | GSR | 4h | long_short | +2.3% | $+182 | +0.6% | 5.8% | 0.17 | 0.26 | 151 | 63.6% | 1.19 | +13.8% |
| `alpha_11235_gsr_4h_gsr_modern_math_manifold_ols_cvd_pyr3_18_84_1` | GSR | 4h | long_only | +7.5% | $+602 | +1.8% | 5.1% | 0.71 | 1.14 | 93 | 65.6% | 3.50 | +13.8% |
| `alpha_11236_gsr_4h_gsr_modern_math_manifold_kf_cvd_20_96_1_4_0_2` | GSR | 4h | long_short | +1.6% | $+128 | +0.4% | 11.4% | 0.10 | 0.16 | 62 | 56.5% | 1.10 | +13.8% |
| `alpha_11245_gsr_4h_gsr_coint_residual_atr_kalman_60_1_8_0_2_0_55` | GSR | 4h | short_only | +0.8% | $+66 | +0.2% | 4.5% | 0.09 | 0.11 | 63 | 52.4% | 1.05 | +13.8% |
| `alpha_11251_gsr_30m_gp_ema20_min2_mul_ret_8_wic_0_5_dn_so` | GSR | 30m | short_only | +7.7% | $+612 | +1.9% | 19.4% | 0.28 | 0.46 | 213 | 39.0% | 1.11 | +12.4% |
| `alpha_11259_gsr_4h_gsr_nuclear_decay_cascade_ols_cvd_eq3_60_14_1` | GSR | 4h | long_short | +5.6% | $+450 | +1.4% | 1.6% | 0.97 | 1.99 | 183 | 49.2% | 1.80 | +13.8% |
| `alpha_11260_gsr_4h_gsr_nuclear_decay_cascade_ols_cvd_48_12_1_6_0` | GSR | 4h | long_only | +6.8% | $+541 | +1.7% | 2.3% | 0.95 | 1.75 | 75 | 52.0% | 1.93 | +13.8% |
| `alpha_11261_gsr_4h_gsr_nuclear_decay_cascade_ols_cvd_pyr3_60_14` | GSR | 4h | long_short | +5.0% | $+396 | +1.2% | 1.5% | 0.92 | 1.89 | 190 | 47.9% | 1.90 | +13.8% |
| `alpha_11262_gsr_4h_gsr_modern_math_manifold_ols_cvd_18_84_1_3_0` | GSR | 4h | long_only | +6.2% | $+494 | +1.5% | 7.8% | 0.46 | 0.73 | 35 | 62.9% | 2.19 | +13.8% |
| `alpha_11263_gsr_4h_damped_oscillator_reversion_ols_cvd_48_14_1_0` | GSR | 4h | long_short | +8.1% | $+646 | +2.0% | 5.8% | 0.53 | 0.83 | 199 | 55.3% | 1.30 | +13.8% |
| `alpha_11264_gsr_4h_damped_oscillator_reversion_ols_cvd_48_14_1_0` | GSR | 4h | long_only | +5.6% | $+447 | +1.4% | 5.7% | 0.50 | 0.74 | 107 | 64.5% | 1.38 | +13.8% |
| `alpha_11265_gsr_1d_fluid_reynolds_breakout_vp_cvd_14_0_55_0_2_hw` | GSR | 1d | long_short | +5.0% | $+397 | +1.2% | 13.8% | 0.21 | 0.26 | 30 | 43.3% | 1.66 | +13.2% |
| `alpha_11266_gsr_1d_gsr_carry_regime_trend_vp_cvd_5_20_20_0_85_1` | GSR | 1d | long_short | +10.6% | $+849 | +2.6% | 15.7% | 0.35 | 0.43 | 31 | 45.2% | 2.21 | +13.2% |
| `alpha_11267_gsr_1d_donchian_breakout_ols_cvd_18_8_hw60_sw60_tv10` | GSR | 1d | long_short | +7.3% | $+583 | +1.8% | 9.9% | 0.31 | 0.39 | 37 | 35.1% | 1.80 | +13.2% |
| `alpha_11268_gsr_1d_donchian_breakout_vp_cvd_14_6_hw60_sw60_tv10` | GSR | 1d | long_short | +6.7% | $+538 | +1.6% | 12.4% | 0.24 | 0.31 | 49 | 28.6% | 1.47 | +13.2% |
| `alpha_11269_gsr_1d_gsr_ratio_trend_vp_cvd_5_20_14_0_18_0_0_hw45` | GSR | 1d | long_short | +6.0% | $+483 | +1.5% | 16.0% | 0.21 | 0.26 | 54 | 24.1% | 1.33 | +13.2% |
| `alpha_11270_gsr_4h_gsr_macro_percentile_grid_ols_cvd_pyr3_96_0_0` | GSR | 4h | long_short | +0.7% | $+54 | +0.2% | 9.3% | 0.08 | 0.11 | 117 | 65.0% | 1.06 | +13.8% |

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

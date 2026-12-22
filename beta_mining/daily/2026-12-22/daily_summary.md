# Alpha_mining — Beta Mining Daily Summary (2026-12-22)

- **Generated (UTC):** `2026-12-22T19:34:19Z`
- **Batch Models Tested Today:** `82` | **Cumulative Total Trials (`N_trials`):** `942`
- **Top-9 Ranking Rule:** `Net Realized Cashflow DESC -> Max MTM DD % ASC` | **Hard Gate:** `No Liquidation` & `Max DD <= 40%`

## 1. สรุปโมเดลที่ Mine วันนี้ (2026-12-22 — 82 โมเดล)

| Model ID | Signal | Spacing (Avg%) | Realized Cashflow | Wk+ % | Max DD (%) | CF / DD | MTM Return | Crash -46% DD | Trades (Win%) |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `beta_861_tf30m_choppiness_grid_28_54_logret_90_4_8_0_1_1_6_net_f` | Quanta A · 62db534c · `tf30m:choppiness_grid_28_54` | `logret_90_4.8_0.1_1.6` (0.36%) | +3597.58 (+35.98%) | 43.8% | 35.88% | 1.00x | -11.77% | 8.24% | 1,239 (100.0%) |
| `beta_862_tf30m_choppiness_grid_28_54_logret_90_4_8_0_1_1_6_net_f` | Quanta B · 62db534c · `tf30m:choppiness_grid_28_54` | `logret_90_4.8_0.1_1.6` (0.36%) | +3493.67 (+34.94%) | 45.1% | 35.52% | 0.98x | -12.09% | 7.87% | 1,277 (100.0%) |
| `beta_863_tf5m_vwap_z_90_0_8_0_5_ewma_logret_60_4_8_1_8_0_1_1_8_n` | `tf5m:vwap_z_90_-0.8_0.5` | `ewma_logret_60_4.8_1.8_0.1_1.8` (0.54%) | +1995.97 (+19.96%) | 100.0% | 15.00% | 1.33x | +0.67% | 3.46% | 5,268 (100.0%) |
| `beta_864_tf30m_rsi_trend_28_50_50_inv_convex_0_2_2_8_4_0_0_2_1_8` | `tf30m:rsi_trend_28_50_50` | `inv_convex_0.2_2.8_4.0_0.2_1.8` (0.31%) | +1730.58 (+17.31%) | 96.1% | 9.19% | 1.88x | +6.04% | 2.12% | 1,488 (100.0%) |
| `beta_865_tf15m_spring_hooke_60_0_7_0_5_fixed_1_2_net_fixed_3_0_s` | `tf15m:spring_hooke_60_-0.7_0.5` | `fixed_1.2` (1.20%) | +1279.65 (+12.80%) | 99.3% | 8.84% | 1.45x | +0.81% | 1.81% | 1,132 (100.0%) |
| `beta_866_tf30m_mtf_brake_10_30_8_atr_60_4_5_0_1_1_5_net_fixed_1` | `tf30m:mtf_brake_10_30_8` | `atr_60_4.5_0.1_1.5` (0.41%) | +1923.14 (+19.23%) | 100.0% | 14.19% | 1.36x | +0.85% | 2.77% | 3,344 (100.0%) |
| `beta_867_tf15m_ha_inv_step_0_1_3_0_1_6_0_1_1_5_net_decay_1_2_0_2` | `tf15m:ha` | `inv_step_0.1_3.0_1.6_0.1_1.5` (0.40%) | +3332.04 (+33.32%) | 73.9% | 29.77% | 1.12x | -7.20% | 12.03% | 3,194 (100.0%) |
| `beta_868_tf5m_hurst_vr_6_60_1_10_asym_vol_45_2_4_5_0_0_2_1_4_net` | `tf5m:hurst_vr_6_60_1.10` | `asym_vol_45_2.4_5.0_0.2_1.4` (0.28%) | +3577.93 (+35.78%) | 51.0% | 30.96% | 1.16x | -7.74% | 11.67% | 4,425 (100.0%) |
| `beta_869_tf30m_squeeze_pulse_20_2_0_1_5_logret_60_3_8_0_1_1_2_ne` | `tf30m:squeeze_pulse_20_2.0_1.5` | `logret_60_3.8_0.1_1.2` (0.37%) | +3825.20 (+38.25%) | 67.3% | 29.67% | 1.29x | -3.20% | 8.55% | 1,505 (100.0%) |
| `beta_870_tf15m_supertrend_10_3_parkinson_60_4_2_0_1_1_8_net_fixe` | `tf15m:supertrend_10_3` | `parkinson_60_4.2_0.1_1.8` (0.35%) | +1630.26 (+16.30%) | 100.0% | 13.24% | 1.23x | -0.71% | 1.65% | 2,078 (100.0%) |
| `beta_871_tf5m_ema_13_55_fixed_1_5_net_fixed_2_5_size_fixed_0_03` | `tf5m:ema_13_55` | `fixed_1.5` (1.50%) | +1538.28 (+15.38%) | 88.2% | 8.66% | 1.78x | +3.60% | 2.10% | 458 (100.0%) |
| `beta_872_tf15m_rsi_reversion_14_40_60_atr_45_3_2_0_1_1_2_net_dec` | `tf15m:rsi_reversion_14_40_60` | `atr_45_3.2_0.1_1.2` (0.37%) | +2957.54 (+29.58%) | 85.6% | 24.37% | 1.21x | -1.52% | 8.77% | 4,155 (100.0%) |
| `beta_873_tf5m_gp_0_05_0_10_tanh_diff4_eff_16_inv_convex_0_3_3_2` | `tf5m:gp_0.05_0.10_tanh-diff4-eff_16` | `inv_convex_0.3_3.2_4.5_0.3_2.0` (0.60%) | +2284.03 (+22.84%) | 100.0% | 16.38% | 1.39x | +1.35% | 5.10% | 4,236 (100.0%) |
| `beta_874_tf30m_thermo_grid_36_6_0_82_asym_vol_60_2_8_5_5_0_2_1_6` | `tf30m:thermo_grid_36_6_0.82` | `asym_vol_60_2.8_5.5_0.2_1.6` (0.29%) | +3995.80 (+39.96%) | 48.4% | 35.51% | 1.13x | -9.14% | 17.80% | 2,327 (100.0%) |
| `beta_875_tf5m_asym_skew_48_0_20_inv_step_0_2_3_5_2_0_0_1_2_0_net` | `tf5m:asym_skew_48_0.20` | `inv_step_0.2_3.5_2.0_0.1_2.0` (0.57%) | +3528.87 (+35.29%) | 44.4% | 38.31% | 0.92x | -15.59% | 16.02% | 1,434 (100.0%) |
| `beta_876_tf15m_kalman_er_30_0_55_ewma_logret_30_3_5_1_6_0_1_1_4` | `tf15m:kalman_er_30_0.55` | `ewma_logret_30_3.5_1.6_0.1_1.4` (0.39%) | +3270.91 (+32.71%) | 88.2% | 24.71% | 1.32x | -1.88% | 10.12% | 7,011 (100.0%) |
| `beta_877_tf15m_hawkes_flow_36_0_88_1_3_parkinson_45_3_5_0_1_1_4` | `tf15m:hawkes_flow_36_0.88_1.3` | `parkinson_45_3.5_0.1_1.4` (0.24%) | +2821.60 (+28.22%) | 98.7% | 20.86% | 1.35x | +0.50% | 5.14% | 4,294 (100.0%) |
| `beta_878_tf30m_amihud_abs_45_0_30_fixed_1_0_net_fixed_4_0_size_f` | `tf30m:amihud_abs_45_0.30` | `fixed_1.0` (1.00%) | +3836.31 (+38.36%) | 62.8% | 29.88% | 1.28x | -4.32% | 10.06% | 724 (100.0%) |
| `beta_879_tf5m_kinematic_brake_30_0_20_fixed_0_3_net_fixed_0_8_si` | `tf5m:kinematic_brake_30_0.20` | `fixed_0.3` (0.30%) | +3312.24 (+33.12%) | 44.4% | 20.36% | 1.63x | +5.48% | 4.83% | 628 (100.0%) |
| `beta_880_tf5m_reynolds_lam_30_0_45_fixed_0_2_net_fixed_0_5_size` | `tf5m:reynolds_lam_30_0.45` | `fixed_0.2` (0.20%) | +4204.49 (+42.04%) | 44.4% | 33.02% | 1.27x | -3.49% | 15.63% | 1,491 (100.0%) |
| `beta_881_tf30m_sweep_rev_45_fixed_2_0_net_fixed_5_0_size_fixed_0` | `tf30m:sweep_rev_45` | `fixed_2.0` (2.00%) | +464.37 (+4.64%) | 39.2% | 4.11% | 1.13x | -0.13% | 0.75% | 237 (100.0%) |
| `beta_882_tf15m_asym_skew_48_0_20_logret_60_3_8_0_1_1_2_net_fixed` | `tf15m:asym_skew_48_0.20` | `logret_60_3.8_0.1_1.2` (0.31%) | +3536.32 (+35.36%) | 88.2% | 21.31% | 1.66x | +4.46% | 5.97% | 2,509 (100.0%) |
| `beta_883_tf15m_spring_hooke_45_0_5_0_6_inv_step_0_2_3_5_2_0_0_1` | `tf15m:spring_hooke_45_-0.5_0.6` | `inv_step_0.2_3.5_2.0_0.1_2.0` (0.56%) | +3222.10 (+32.22%) | 86.9% | 22.91% | 1.41x | -2.11% | 4.88% | 2,517 (100.0%) |
| `beta_884_tf30m_rsi_reversion_14_40_60_ewma_logret_60_4_8_1_8_0_1` | `tf30m:rsi_reversion_14_40_60` | `ewma_logret_60_4.8_1.8_0.1_1.8` (0.67%) | +3139.52 (+31.40%) | 69.3% | 26.09% | 1.20x | -4.27% | 5.94% | 1,421 (100.0%) |
| `beta_885_tf5m_thermo_grid_48_6_0_78_asym_vol_45_2_4_5_0_0_2_1_4` | `tf5m:thermo_grid_48_6_0.78` | `asym_vol_45_2.4_5.0_0.2_1.4` (0.26%) | +4361.07 (+43.61%) | 37.2% | 36.67% | 1.19x | -8.18% | 17.64% | 3,298 (100.0%) |
| `beta_886_tf5m_sweep_rev_30_inv_convex_0_3_3_2_4_5_0_3_2_0_net_de` | `tf5m:sweep_rev_30` | `inv_convex_0.3_3.2_4.5_0.3_2.0` (0.51%) | +1855.53 (+18.56%) | 9.8% | 12.35% | 1.50x | +6.06% | 2.47% | 111 (100.0%) |
| `beta_887_tf30m_vwap_z_90_0_8_0_5_atr_45_3_2_0_1_1_2_net_fixed_1` | `tf30m:vwap_z_90_-0.8_0.5` | `atr_45_3.2_0.1_1.2` (0.43%) | +1444.79 (+14.45%) | 97.4% | 12.98% | 1.11x | -2.16% | 3.27% | 1,358 (100.0%) |
| `beta_888_tf15m_supertrend_10_3_parkinson_60_4_2_0_1_1_8_net_fixe` | `tf15m:supertrend_10_3` | `parkinson_60_4.2_0.1_1.8` (0.35%) | +3691.01 (+36.91%) | 55.6% | 36.82% | 1.00x | -12.82% | 6.59% | 1,082 (100.0%) |
| `beta_889_tf5m_hurst_vr_6_60_1_10_fixed_0_1_net_fixed_0_4_size_fi` | `tf5m:hurst_vr_6_60_1.10` | `fixed_0.1` (0.10%) | +2495.44 (+24.95%) | 18.3% | 50.32% | 0.50x | -35.84% | 27.14% | 2,423 (100.0%) |
| `beta_890_tf15m_mtf_brake_8_24_6_atr_60_4_5_0_1_1_5_net_decay_1_2` | `tf15m:mtf_brake_8_24_6` | `atr_60_4.5_0.1_1.5` (0.41%) | +2169.86 (+21.70%) | 100.0% | 14.63% | 1.48x | +1.74% | 2.81% | 4,287 (100.0%) |
| `beta_891_tf30m_rsi_trend_28_50_50_logret_90_4_8_0_1_1_6_net_fixe` | `tf30m:rsi_trend_28_50_50` | `logret_90_4.8_0.1_1.6` (0.36%) | +1993.69 (+19.94%) | 87.6% | 10.72% | 1.86x | +5.32% | 2.43% | 1,106 (100.0%) |
| `beta_892_tf5m_rsi_trend_28_50_50_parkinson_60_4_2_0_1_1_8_net_dy` | `tf5m:rsi_trend_28_50_50` | `parkinson_60_4.2_0.1_1.8` (0.27%) | +2404.30 (+24.04%) | 100.0% | 14.46% | 1.66x | +4.94% | 3.18% | 4,036 (100.0%) |
| `beta_893_tf30m_ema_13_55_ewma_logret_30_3_5_1_6_0_1_1_4_net_fixe` | `tf30m:ema_13_55` | `ewma_logret_30_3.5_1.6_0.1_1.4` (0.36%) | +1561.14 (+15.61%) | 98.0% | 10.59% | 1.47x | +2.96% | 1.71% | 1,399 (100.0%) |
| `beta_894_tf15m_vwap_z_90_0_8_0_5_fixed_1_0_net_fixed_3_0_size_us` | `tf15m:vwap_z_90_-0.8_0.5` | `fixed_1.0` (1.00%) | +1635.92 (+16.36%) | 96.7% | 10.84% | 1.51x | +1.06% | 3.00% | 1,128 (100.0%) |
| `beta_895_tf30m_spring_hooke_60_0_7_0_5_inv_convex_0_3_3_2_4_5_0` | `tf30m:spring_hooke_60_-0.7_0.5` | `inv_convex_0.3_3.2_4.5_0.3_2.0` (0.63%) | +2307.05 (+23.07%) | 98.7% | 15.18% | 1.52x | +1.82% | 3.09% | 1,844 (100.0%) |
| `beta_896_tf15m_mtf_brake_8_24_6_atr_45_3_2_0_1_1_2_net_decay_1_0` | `tf15m:mtf_brake_8_24_6` | `atr_45_3.2_0.1_1.2` (0.29%) | +1850.84 (+18.51%) | 100.0% | 15.21% | 1.22x | -1.27% | 3.29% | 6,093 (100.0%) |
| `beta_897_tf5m_thermo_grid_48_6_0_78_asym_vol_60_2_8_5_5_0_2_1_6` | `tf5m:thermo_grid_48_6_0.78` | `asym_vol_60_2.8_5.5_0.2_1.6` (0.27%) | +3171.12 (+31.71%) | 79.1% | 27.83% | 1.14x | -6.15% | 7.37% | 7,145 (100.0%) |
| `beta_898_tf30m_asym_skew_32_0_25_inv_step_0_2_3_5_2_0_0_1_2_0_ne` | `tf30m:asym_skew_32_0.25` | `inv_step_0.2_3.5_2.0_0.1_2.0` (0.55%) | +3324.78 (+33.25%) | 83.0% | 22.68% | 1.47x | +0.83% | 4.35% | 1,097 (100.0%) |
| `beta_899_tf15m_choppiness_grid_28_54_logret_60_3_8_0_1_1_2_net_f` | `tf15m:choppiness_grid_28_54` | `logret_60_3.8_0.1_1.2` (0.28%) | +3631.46 (+36.31%) | 41.8% | 37.84% | 0.96x | -14.68% | 15.52% | 2,662 (100.0%) |
| `beta_900_tf5m_gp_0_15_0_22_add_eff_16_wick_1_fixed_1_2_net_fixed` | `tf5m:gp_0.15_0.22_add-eff_16-wick_1` | `fixed_1.2` (1.20%) | +2829.63 (+28.30%) | 99.3% | 14.03% | 2.02x | +9.15% | 2.65% | 1,264 (100.0%) |
| `beta_901_tf5m_squeeze_pulse_30_2_0_1_4_asym_vol_45_2_4_5_0_0_2_1` | `tf5m:squeeze_pulse_30_2.0_1.4` | `asym_vol_45_2.4_5.0_0.2_1.4` (0.29%) | +3890.11 (+38.90%) | 57.5% | 31.45% | 1.24x | -5.66% | 10.64% | 3,134 (100.0%) |
| `beta_902_tf30m_supertrend_10_3_atr_60_4_5_0_1_1_5_net_fixed_1_2` | `tf30m:supertrend_10_3` | `atr_60_4.5_0.1_1.5` (0.56%) | +2914.56 (+29.15%) | 88.2% | 21.76% | 1.34x | +0.24% | 2.84% | 1,100 (100.0%) |
| `beta_903_tf15m_rsi_reversion_14_40_60_inv_convex_0_2_2_8_4_0_0_2` | `tf15m:rsi_reversion_14_40_60` | `inv_convex_0.2_2.8_4.0_0.2_1.8` (0.61%) | +2562.53 (+25.63%) | 86.3% | 25.84% | 0.99x | -8.35% | 14.20% | 3,417 (100.0%) |
| `beta_904_tf15m_hurst_vr_6_60_1_10_parkinson_45_3_5_0_1_1_4_net_d` | `tf15m:hurst_vr_6_60_1.10` | `parkinson_45_3.5_0.1_1.4` (0.27%) | +3077.58 (+30.78%) | 39.9% | 41.01% | 0.75x | -22.18% | 10.41% | 2,036 (100.0%) |
| `beta_905_tf30m_kalman_er_45_0_50_inv_step_0_1_3_0_1_6_0_1_1_5_ne` | `tf30m:kalman_er_45_0.50` | `inv_step_0.1_3.0_1.6_0.1_1.5` (0.41%) | +2873.38 (+28.73%) | 90.2% | 25.75% | 1.12x | -5.62% | 8.60% | 5,489 (100.0%) |
| `beta_906_tf5m_amihud_abs_30_0_35_ewma_logret_60_4_8_1_8_0_1_1_8` | `tf5m:amihud_abs_30_0.35` | `ewma_logret_60_4.8_1.8_0.1_1.8` (0.55%) | +2783.28 (+27.83%) | 87.6% | 21.41% | 1.30x | -2.29% | 7.64% | 9,540 (100.0%) |
| `beta_907_tf30m_reynolds_lam_30_0_45_logret_90_4_8_0_1_1_6_net_fi` | `tf30m:reynolds_lam_30_0.45` | `logret_90_4.8_0.1_1.6` (0.57%) | +2701.78 (+27.02%) | 51.6% | 20.19% | 1.34x | +4.11% | 6.36% | 683 (100.0%) |
| `beta_908_tf5m_hawkes_flow_24_0_85_1_4_fixed_0_8_net_fixed_1_5_si` | `tf5m:hawkes_flow_24_0.85_1.4` | `fixed_0.8` (0.80%) | +4181.37 (+41.81%) | 61.4% | 31.04% | 1.35x | -3.43% | 10.97% | 1,033 (100.0%) |
| `beta_909_tf15m_ha_fixed_2_0_net_fixed_4_0_size_fixed_0_01` | `tf15m:ha` | `fixed_2.0` (2.00%) | +589.03 (+5.89%) | 88.2% | 5.37% | 1.10x | -0.59% | 0.94% | 442 (100.0%) |
| `beta_910_tf30m_kinematic_brake_20_0_25_fixed_0_5_net_decay_1_5_0` | `tf30m:kinematic_brake_20_0.25` | `fixed_0.5` (0.50%) | +2892.60 (+28.93%) | 20.9% | 11.28% | 2.56x | +13.56% | 1.65% | 251 (100.0%) |
| `beta_911_tf15m_sweep_rev_45_fixed_0_1_net_fixed_0_6_size_prog_0` | `tf15m:sweep_rev_45` | `fixed_0.1` (0.10%) | +1410.92 (+14.11%) | 24.2% | 16.97% | 0.83x | +1.60% | 1.25% | 303 (100.0%) |
| `beta_912_tf5m_gp_0_05_0_10_tanh_eff_16_inv_convex_0_3_3_2_4_5_0` | `tf5m:gp_0.05_0.10_tanh-eff_16` | `inv_convex_0.3_3.2_4.5_0.3_2.0` (0.51%) | +1986.37 (+19.86%) | 100.0% | 14.77% | 1.34x | +1.17% | 3.42% | 2,994 (100.0%) |
| `beta_913_tf15m_mtf_brake_8_24_6_logret_60_3_8_0_1_1_2_net_fixed` | `tf15m:mtf_brake_8_24_6` | `logret_60_3.8_0.1_1.2` (0.26%) | +3397.48 (+33.97%) | 77.8% | 25.91% | 1.31x | -3.40% | 6.16% | 4,830 (100.0%) |
| `beta_914_tf30m_ema_13_55_inv_step_0_2_3_5_2_0_0_1_2_0_net_fixed` | `tf30m:ema_13_55` | `inv_step_0.2_3.5_2.0_0.1_2.0` (0.49%) | +2538.97 (+25.39%) | 80.4% | 16.84% | 1.51x | +3.47% | 2.94% | 820 (100.0%) |
| `beta_915_tf5m_spring_hooke_45_0_5_0_6_asym_vol_45_2_4_5_0_0_2_1` | `tf5m:spring_hooke_45_-0.5_0.6` | `asym_vol_45_2.4_5.0_0.2_1.4` (0.29%) | +3219.26 (+32.19%) | 52.3% | 33.99% | 0.95x | -13.77% | 21.37% | 4,098 (100.0%) |
| `beta_916_tf15m_rsi_reversion_14_40_60_ewma_logret_30_3_5_1_6_0_1` | `tf15m:rsi_reversion_14_40_60` | `ewma_logret_30_3.5_1.6_0.1_1.4` (0.42%) | +2784.95 (+27.85%) | 88.2% | 24.19% | 1.15x | -1.90% | 8.01% | 3,888 (100.0%) |
| `beta_917_tf30m_vwap_z_60_0_6_0_4_atr_60_4_5_0_1_1_5_net_fixed_1` | `tf30m:vwap_z_60_-0.6_0.4` | `atr_60_4.5_0.1_1.5` (0.55%) | +2584.53 (+25.85%) | 90.2% | 23.56% | 1.10x | -6.41% | 5.06% | 1,723 (100.0%) |
| `beta_918_tf5m_supertrend_14_4_fixed_0_2_net_fixed_0_5_size_fixed` | `tf5m:supertrend_14_4` | `fixed_0.2` (0.20%) | +3826.37 (+38.26%) | 30.7% | 39.94% | 0.96x | -16.18% | 12.18% | 1,438 (100.0%) |
| `beta_919_tf30m_ha_parkinson_60_4_2_0_1_1_8_net_fixed_2_0_size_fi` | `tf30m:ha` | `parkinson_60_4.2_0.1_1.8` (0.29%) | +4497.36 (+44.97%) | 33.3% | 39.44% | 1.14x | -11.15% | 23.98% | 1,077 (100.0%) |
| `beta_920_tf5m_rsi_trend_21_50_50_inv_convex_0_2_2_8_4_0_0_2_1_8` | `tf5m:rsi_trend_21_50_50` | `inv_convex_0.2_2.8_4.0_0.2_1.8` (0.52%) | +3182.64 (+31.83%) | 98.7% | 21.25% | 1.50x | +1.90% | 6.50% | 2,255 (100.0%) |
| `beta_921_tf5m_rsi_trend_21_50_50_inv_step_0_2_3_5_2_0_0_1_2_0_ne` | `tf5m:rsi_trend_21_50_50` | `inv_step_0.2_3.5_2.0_0.1_2.0` (0.39%) | +2038.87 (+20.39%) | 100.0% | 12.81% | 1.59x | +3.09% | 3.40% | 3,384 (100.0%) |
| `beta_922_tf30m_ema_20_50_inv_convex_0_2_2_8_4_0_0_2_1_8_net_fixe` | `tf30m:ema_20_50` | `inv_convex_0.2_2.8_4.0_0.2_1.8` (0.34%) | +1770.35 (+17.70%) | 97.4% | 12.32% | 1.44x | +5.97% | 3.03% | 1,273 (100.0%) |
| `beta_923_tf15m_hawkes_flow_36_0_88_1_3_fixed_1_5_net_fixed_3_0_s` | `tf15m:hawkes_flow_36_0.88_1.3` | `fixed_1.5` (1.50%) | +866.62 (+8.67%) | 90.8% | 5.96% | 1.45x | +1.75% | 0.97% | 513 (100.0%) |
| `beta_924_tf30m_mtf_brake_8_24_6_atr_60_4_5_0_1_1_5_net_fixed_1_2` | `tf30m:mtf_brake_8_24_6` | `atr_60_4.5_0.1_1.5` (0.41%) | +3018.76 (+30.19%) | 89.5% | 22.15% | 1.36x | +1.66% | 3.37% | 2,955 (100.0%) |
| `beta_925_tf15m_squeeze_pulse_30_2_0_1_4_ewma_logret_30_3_5_1_6_0` | `tf15m:squeeze_pulse_30_2.0_1.4` | `ewma_logret_30_3.5_1.6_0.1_1.4` (0.40%) | +3849.56 (+38.50%) | 88.9% | 20.11% | 1.91x | +6.97% | 5.34% | 2,444 (100.0%) |
| `beta_926_tf5m_gp_0_08_0_12_sub_wick_4_tanh_fundz_21_asym_vol_60` | `tf5m:gp_0.08_0.12_sub-wick_4-tanh-fundz_21` | `asym_vol_60_2.8_5.5_0.2_1.6` (0.27%) | +2933.15 (+29.33%) | 86.3% | 27.58% | 1.06x | -8.12% | 8.41% | 7,559 (100.0%) |
| `beta_927_tf30m_supertrend_14_4_logret_60_3_8_0_1_1_2_net_fixed_1` | `tf30m:supertrend_14_4` | `logret_60_3.8_0.1_1.2` (0.40%) | +2733.44 (+27.33%) | 89.5% | 15.48% | 1.77x | +13.70% | 3.61% | 1,062 (100.0%) |
| `beta_928_tf5m_asym_skew_48_0_20_parkinson_60_4_2_0_1_1_8_net_dyn` | `tf5m:asym_skew_48_0.20` | `parkinson_60_4.2_0.1_1.8` (0.31%) | +3361.02 (+33.61%) | 71.9% | 28.13% | 1.19x | -5.17% | 8.36% | 4,171 (100.0%) |
| `beta_929_tf15m_spring_hooke_45_0_5_0_6_fixed_2_0_net_fixed_4_0_s` | `tf15m:spring_hooke_45_-0.5_0.6` | `fixed_2.0` (2.00%) | +2188.02 (+21.88%) | 94.1% | 12.57% | 1.74x | +5.23% | 2.71% | 652 (100.0%) |
| `beta_930_tf30m_thermo_grid_36_6_0_82_ewma_logret_60_4_8_1_8_0_1` | `tf30m:thermo_grid_36_6_0.82` | `ewma_logret_60_4.8_1.8_0.1_1.8` (0.53%) | +2123.22 (+21.23%) | 100.0% | 17.20% | 1.23x | -1.04% | 4.65% | 2,152 (100.0%) |
| `beta_931_tf5m_hurst_vr_6_60_1_10_asym_vol_45_2_4_5_0_0_2_1_4_net` | `tf5m:hurst_vr_6_60_1.10` | `asym_vol_45_2.4_5.0_0.2_1.4` (0.28%) | +3601.16 (+36.01%) | 43.1% | 33.54% | 1.07x | -9.93% | 14.23% | 3,886 (100.0%) |
| `beta_932_tf15m_vwap_z_90_0_8_0_5_inv_step_0_1_3_0_1_6_0_1_1_5_ne` | `tf15m:vwap_z_90_-0.8_0.5` | `inv_step_0.1_3.0_1.6_0.1_1.5` (0.44%) | +2563.07 (+25.63%) | 98.7% | 20.84% | 1.23x | -3.87% | 4.00% | 2,417 (100.0%) |
| `beta_933_tf5m_amihud_abs_45_0_30_inv_convex_0_3_3_2_4_5_0_3_2_0` | `tf5m:amihud_abs_45_0.30` | `inv_convex_0.3_3.2_4.5_0.3_2.0` (0.65%) | +2324.38 (+23.24%) | 100.0% | 19.32% | 1.20x | -1.53% | 7.06% | 5,545 (100.0%) |
| `beta_934_tf30m_ha_atr_45_3_2_0_1_1_2_net_fixed_1_0_size_fixed_0` | `tf30m:ha` | `atr_45_3.2_0.1_1.2` (0.32%) | +4313.35 (+43.13%) | 34.0% | 39.39% | 1.10x | -12.49% | 20.97% | 1,365 (100.0%) |
| `beta_935_tf15m_sweep_rev_30_parkinson_45_3_5_0_1_1_4_net_decay_1` | `tf15m:sweep_rev_30` | `parkinson_45_3.5_0.1_1.4` (0.51%) | +2388.09 (+23.88%) | 20.3% | 18.92% | 1.26x | +5.25% | 3.30% | 227 (100.0%) |
| `beta_936_tf30m_kalman_er_45_0_50_logret_90_4_8_0_1_1_6_net_fixed` | `tf30m:kalman_er_45_0.50` | `logret_90_4.8_0.1_1.6` (0.39%) | +3083.04 (+30.83%) | 81.7% | 27.42% | 1.12x | -5.69% | 11.52% | 3,033 (100.0%) |
| `beta_937_tf5m_rsi_reversion_14_40_60_fixed_0_1_net_fixed_0_4_siz` | `tf5m:rsi_reversion_14_40_60` | `fixed_0.1` (0.10%) | +4091.34 (+40.91%) | 44.4% | 33.50% | 1.22x | -3.64% | 20.41% | 7,442 (100.0%) |
| `beta_938_tf15m_kinematic_brake_20_0_25_fixed_0_2_net_fixed_0_8_s` | `tf15m:kinematic_brake_20_0.25` | `fixed_0.2` (0.20%) | +3264.66 (+32.65%) | 28.1% | 18.29% | 1.79x | +12.35% | 4.92% | 423 (100.0%) |
| `beta_939_tf30m_choppiness_grid_28_54_fixed_0_8_net_fixed_3_0_siz` | `tf30m:choppiness_grid_28_54` | `fixed_0.8` (0.80%) | +1806.12 (+18.06%) | 93.5% | 11.13% | 1.62x | +4.22% | 1.57% | 1,152 (100.0%) |
| `beta_940_tf5m_reynolds_lam_30_0_45_fixed_0_6_net_fixed_1_2_size` | `tf5m:reynolds_lam_30_0.45` | `fixed_0.6` (0.60%) | +4486.42 (+44.86%) | 61.4% | 25.73% | 1.74x | +6.25% | 7.33% | 970 (100.0%) |
| `beta_941_tf15m_ema_20_50_ewma_logret_30_3_5_1_6_0_1_1_4_net_deca` | `tf15m:ema_20_50` | `ewma_logret_30_3.5_1.6_0.1_1.4` (0.34%) | +2637.63 (+26.38%) | 99.3% | 18.03% | 1.46x | +3.42% | 2.93% | 1,958 (100.0%) |
| `beta_942_tf30m_asym_skew_48_0_20_inv_step_0_2_3_5_2_0_0_1_2_0_ne` | `tf30m:asym_skew_48_0.20` | `inv_step_0.2_3.5_2.0_0.1_2.0` (0.63%) | +3775.74 (+37.76%) | 71.2% | 26.13% | 1.44x | +0.29% | 3.99% | 748 (100.0%) |

Quanta A ตัวอ้างอิง (p = 1.15) · Quanta B ตัวทดสอบ (p = 1.30) · ผลย้อนหลังเท่านั้น ยังรอการประเมินด้วยข้อมูลใหม่

## 2. Cumulative Top-9 Ranking Board (Cashflow สูงสุด → DD ต่ำสุด)

| Rank | Model ID | Trial # | Batch Date | Realized Cashflow | Max DD (%) | CF / DD | MTM Return | Liquidated? |
|---:|---|---:|---|---:|---:|---:|---:|---|
| **#1** | `beta_560_tf30m_rsi_trend_21_50_50_asym_vol_45_2_4_5_0_0_2_1_4_ne` | #560 | `2026-12-12` | **+4738.83** | 20.60% | 2.30x | +13.88% | NO |
| **#2** | `beta_119_pure_grid_fixed_1_0_net_fixed_5_0_size_usd_85` | #119 | `2026-11-29` | **+4085.99** | 22.28% | 1.83x | +8.36% | NO |
| **#3** | `beta_719_tf15m_asym_skew_32_0_25_fixed_0_1_net_fixed_0_6_size_us` | #719 | `2026-12-14` | **+4081.42** | 22.06% | 1.85x | +8.13% | NO |
| **#4** | `beta_228_tf5m_reynolds_lam_30_0_45_atr_45_3_2_0_1_1_2_net_dyn_si` | #228 | `2026-12-02` | **+4065.47** | 24.53% | 1.66x | +4.96% | NO |
| **#5** | `beta_357_tf30m_hawkes_flow_36_0_88_1_3_inv_step_0_2_3_5_2_0_0_1` | #357 | `2026-12-05` | **+4060.71** | 27.07% | 1.50x | +1.70% | NO |
| **#6** | `beta_118_pure_grid_fixed_1_0_net_fixed_4_0_size_usd_85` | #118 | `2026-11-29` | **+4015.63** | 22.61% | 1.78x | +7.21% | NO |
| **#7** | `beta_112_pure_grid_fixed_1_0_net_fixed_2_0_size_fixed_0_03` | #112 | `2026-11-29` | **+4013.81** | 26.91% | 1.49x | +0.47% | NO |
| **#8** | `beta_508_tf30m_ema_20_50_parkinson_60_4_2_0_1_1_8_net_fixed_2_0` | #508 | `2026-12-10` | **+4011.94** | 21.95% | 1.83x | +6.96% | NO |
| **#9** | `beta_355_tf5m_asym_skew_32_0_25_fixed_0_6_net_fixed_1_2_size_fix` | #355 | `2026-12-05` | **+4009.37** | 27.03% | 1.48x | +0.72% | NO |

### โมเดลที่ไม่ผ่าน Hard Gate (Disqualified)

- `beta_308_tf5m_squeeze_pulse_20_2_0_1_5_fixed_0_2_net_fixed_0_5_s`: Cashflow `+5264.86`, Max DD `32.54%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_801_tf15m_asym_skew_32_0_25_parkinson_45_3_5_0_1_1_4_net_de`: Cashflow `+4871.72`, Max DD `35.70%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_853_tf15m_reynolds_lam_45_0_40_parkinson_60_4_2_0_1_1_8_net`: Cashflow `+4606.02`, Max DD `31.90%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_643_tf5m_kalman_er_45_0_50_fixed_0_2_net_fixed_0_5_size_usd`: Cashflow `+4535.09`, Max DD `37.37%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_123_pure_grid_fixed_1_0_net_fixed_5_0_size_prog_0_015_0_055`: Cashflow `+4524.00`, Max DD `24.92%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_774_tf5m_reynolds_lam_30_0_45_fixed_0_2_net_fixed_0_5_size`: Cashflow `+4520.27`, Max DD `31.98%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_919_tf30m_ha_parkinson_60_4_2_0_1_1_8_net_fixed_2_0_size_fi`: Cashflow `+4497.36`, Max DD `39.44%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_940_tf5m_reynolds_lam_30_0_45_fixed_0_6_net_fixed_1_2_size`: Cashflow `+4486.42`, Max DD `25.73%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_578_tf15m_choppiness_grid_20_50_fixed_0_1_net_fixed_0_6_siz`: Cashflow `+4437.74`, Max DD `38.82%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_122_pure_grid_fixed_1_0_net_fixed_4_0_size_prog_0_015_0_055`: Cashflow `+4430.32`, Max DD `25.09%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_319_tf15m_reynolds_lam_30_0_45_atr_60_4_5_0_1_1_5_net_fixed`: Cashflow `+4375.96`, Max DD `24.81%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_348_tf30m_kalman_er_30_0_55_parkinson_45_3_5_0_1_1_4_net_fi`: Cashflow `+4375.38`, Max DD `37.67%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_250_tf5m_reynolds_lam_30_0_45_parkinson_60_4_2_0_1_1_8_net`: Cashflow `+4362.82`, Max DD `35.74%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_885_tf5m_thermo_grid_48_6_0_78_asym_vol_45_2_4_5_0_0_2_1_4`: Cashflow `+4361.07`, Max DD `36.67%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_350_tf5m_kinematic_brake_30_0_20_ewma_logret_60_4_8_1_8_0_1`: Cashflow `+4360.69`, Max DD `31.08%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_138_pure_grid_fixed_0_60_net_fixed_1_5_size_usd_85`: Cashflow `+4354.87`, Max DD `27.42%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_121_pure_grid_fixed_1_0_net_fixed_3_0_size_prog_0_015_0_055`: Cashflow `+4345.18`, Max DD `24.83%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_235_tf5m_squeeze_pulse_20_2_0_1_5_inv_step_0_1_3_0_1_6_0_1`: Cashflow `+4328.59`, Max DD `35.77%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_689_tf5m_kalman_er_30_0_55_fixed_0_2_net_fixed_0_5_size_fix`: Cashflow `+4323.02`, Max DD `39.24%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_934_tf30m_ha_atr_45_3_2_0_1_1_2_net_fixed_1_0_size_fixed_0`: Cashflow `+4313.35`, Max DD `39.39%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_136_pure_grid_fixed_0_80_net_fixed_3_0_size_usd_85`: Cashflow `+4313.21`, Max DD `24.65%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_720_tf5m_kalman_er_45_0_50_fixed_0_2_net_fixed_0_5_size_fix`: Cashflow `+4303.52`, Max DD `39.43%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_120_pure_grid_fixed_1_0_net_fixed_2_0_size_prog_0_015_0_055`: Cashflow `+4298.05`, Max DD `24.66%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_588_tf30m_thermo_grid_48_6_0_78_fixed_1_2_net_fixed_4_0_siz`: Cashflow `+4286.24`, Max DD `29.48%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_549_tf15m_kalman_er_30_0_55_ewma_logret_60_4_8_1_8_0_1_1_8`: Cashflow `+4249.38`, Max DD `38.67%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_367_tf15m_ema_20_50_atr_45_3_2_0_1_1_2_net_fixed_0_8_size_f`: Cashflow `+4235.75`, Max DD `37.64%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_225_tf5m_squeeze_pulse_20_2_0_1_5_logret_90_4_8_0_1_1_6_net`: Cashflow `+4228.81`, Max DD `26.71%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_159_kalman_er_45_0_50_fixed_0_60_net_fixed_1_5_size_usd_85`: Cashflow `+4214.49`, Max DD `27.28%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_880_tf5m_reynolds_lam_30_0_45_fixed_0_2_net_fixed_0_5_size`: Cashflow `+4204.49`, Max DD `33.02%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_385_tf30m_thermo_grid_36_6_0_82_ewma_logret_60_4_8_1_8_0_1`: Cashflow `+4199.94`, Max DD `36.87%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_297_tf15m_kinematic_brake_30_0_20_parkinson_45_3_5_0_1_1_4`: Cashflow `+4184.61`, Max DD `31.24%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_652_tf5m_asym_skew_48_0_20_fixed_0_3_net_fixed_0_8_size_fix`: Cashflow `+4183.04`, Max DD `39.16%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_908_tf5m_hawkes_flow_24_0_85_1_4_fixed_0_8_net_fixed_1_5_si`: Cashflow `+4181.37`, Max DD `31.04%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_855_tf15m_ha_fixed_0_5_net_fixed_1_5_size_prog_0_015_0_05`: Cashflow `+4172.56`, Max DD `27.85%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_141_kalman_er_30_0_55_fixed_0_60_net_fixed_1_5_size_usd_85`: Cashflow `+4170.19`, Max DD `27.89%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_252_tf30m_hawkes_flow_24_0_85_1_4_ewma_logret_30_3_5_1_6_0`: Cashflow `+4166.59`, Max DD `38.54%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_381_tf15m_asym_skew_32_0_25_logret_60_3_8_0_1_1_2_net_fixed`: Cashflow `+4160.80`, Max DD `27.09%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_804_tf5m_squeeze_pulse_20_2_0_1_5_fixed_0_1_net_fixed_0_4_s`: Cashflow `+4141.10`, Max DD `29.88%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_259_tf15m_reynolds_lam_30_0_45_logret_60_3_8_0_1_1_2_net_fi`: Cashflow `+4137.89`, Max DD `34.78%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_115_pure_grid_fixed_1_0_net_fixed_5_0_size_fixed_0_03`: Cashflow `+4136.48`, Max DD `27.08%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_526_tf15m_kinematic_brake_20_0_25_fixed_0_5_net_fixed_1_5_s`: Cashflow `+4134.88`, Max DD `22.69%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_133_kalman_er_30_0_55_fixed_0_80_net_fixed_2_5_size_usd_85`: Cashflow `+4105.77`, Max DD `24.98%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_232_tf30m_kalman_er_30_0_55_inv_step_0_1_3_0_1_6_0_1_1_5_ne`: Cashflow `+4103.95`, Max DD `40.52%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_937_tf5m_rsi_reversion_14_40_60_fixed_0_1_net_fixed_0_4_siz`: Cashflow `+4091.34`, Max DD `33.50%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_289_tf30m_thermo_grid_36_6_0_82_inv_step_0_2_3_5_2_0_0_1_2`: Cashflow `+4085.92`, Max DD `31.86%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_372_tf5m_rsi_reversion_14_40_60_fixed_0_6_net_fixed_1_2_siz`: Cashflow `+4085.48`, Max DD `26.01%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_216_tf30m_hawkes_flow_24_0_85_1_4_parkinson_60_4_2_0_1_1_8`: Cashflow `+4076.50`, Max DD `33.35%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_397_tf5m_ha_fixed_0_1_net_fixed_0_4_size_eqpct_0_50_0_01_0`: Cashflow `+4067.94`, Max DD `37.52%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_134_vwap_z_60_0_6_0_4_fixed_1_0_net_fixed_3_0_size_prog_0_0`: Cashflow `+4052.83`, Max DD `25.41%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_114_pure_grid_fixed_1_0_net_fixed_4_0_size_fixed_0_03`: Cashflow `+4048.15`, Max DD `27.64%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_571_tf5m_hawkes_flow_24_0_85_1_4_asym_vol_45_2_4_5_0_0_2_1`: Cashflow `+4031.78`, Max DD `39.45%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_113_pure_grid_fixed_1_0_net_fixed_3_0_size_fixed_0_03`: Cashflow `+4029.64`, Max DD `27.11%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_730_tf30m_squeeze_pulse_20_2_0_1_5_asym_vol_45_2_4_5_0_0_2`: Cashflow `+4019.33`, Max DD `31.41%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_661_tf5m_rsi_reversion_14_40_60_fixed_0_8_net_fixed_1_5_siz`: Cashflow `+4013.26`, Max DD `36.85%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_546_tf30m_thermo_grid_36_6_0_82_fixed_0_3_net_decay_1_0_0_2`: Cashflow `+4009.06`, Max DD `28.58%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_238_tf5m_kinematic_brake_30_0_20_atr_60_4_5_0_1_1_5_net_dyn`: Cashflow `+4005.13`, Max DD `32.30%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_607_tf5m_amihud_abs_45_0_30_fixed_0_3_net_fixed_0_8_size_us`: Cashflow `+3997.20`, Max DD `32.13%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_874_tf30m_thermo_grid_36_6_0_82_asym_vol_60_2_8_5_5_0_2_1_6`: Cashflow `+3995.80`, Max DD `35.51%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_847_tf5m_asym_skew_32_0_25_inv_convex_0_2_2_8_4_0_0_2_1_8_n`: Cashflow `+3995.37`, Max DD `34.55%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_635_tf5m_rsi_reversion_14_40_60_fixed_0_1_net_fixed_0_4_siz`: Cashflow `+3992.55`, Max DD `34.34%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_233_tf30m_thermo_grid_36_6_0_82_fixed_0_3_net_dyn_size_prog`: Cashflow `+3990.94`, Max DD `26.44%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_854_tf30m_kalman_er_30_0_55_fixed_0_8_net_fixed_3_0_size_pr`: Cashflow `+3984.75`, Max DD `25.73%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_331_tf15m_kalman_er_45_0_50_logret_60_3_8_0_1_1_2_net_fixed`: Cashflow `+3980.73`, Max DD `36.17%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_713_tf5m_choppiness_grid_20_50_inv_convex_0_2_2_8_4_0_0_2_1`: Cashflow `+3965.69`, Max DD `33.15%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_737_tf30m_ha_inv_step_0_2_3_5_2_0_0_1_2_0_net_fixed_2_5_siz`: Cashflow `+3964.19`, Max DD `37.91%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_798_tf15m_kalman_er_45_0_50_ewma_logret_30_3_5_1_6_0_1_1_4`: Cashflow `+3956.02`, Max DD `38.04%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_771_tf15m_kalman_er_30_0_55_parkinson_60_4_2_0_1_1_8_net_fi`: Cashflow `+3954.70`, Max DD `41.52%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_634_tf30m_thermo_grid_48_6_0_78_parkinson_60_4_2_0_1_1_8_ne`: Cashflow `+3945.37`, Max DD `38.43%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_625_tf15m_squeeze_pulse_30_2_0_1_4_atr_45_3_2_0_1_1_2_net_d`: Cashflow `+3944.90`, Max DD `30.85%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_144_vwap_z_60_0_6_0_4_fixed_0_60_net_fixed_1_5_size_usd_85`: Cashflow `+3941.89`, Max DD `28.16%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_795_tf30m_thermo_grid_36_6_0_82_parkinson_60_4_2_0_1_1_8_ne`: Cashflow `+3932.08`, Max DD `37.25%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_162_vwap_z_90_0_8_0_5_fixed_0_60_net_fixed_1_5_size_usd_85`: Cashflow `+3926.24`, Max DD `28.36%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_290_tf15m_reynolds_lam_30_0_45_ewma_logret_60_4_8_1_8_0_1_1`: Cashflow `+3913.68`, Max DD `22.54%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_477_tf5m_choppiness_grid_28_54_logret_90_4_8_0_1_1_6_net_dy`: Cashflow `+3909.96`, Max DD `35.98%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_626_tf15m_squeeze_pulse_30_2_0_1_4_atr_45_3_2_0_1_1_2_net_d`: Cashflow `+3904.38`, Max DD `29.78%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_685_tf15m_supertrend_10_3_atr_45_3_2_0_1_1_2_net_decay_1_0`: Cashflow `+3903.84`, Max DD `35.18%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_660_tf15m_thermo_grid_48_6_0_78_parkinson_45_3_5_0_1_1_4_ne`: Cashflow `+3902.40`, Max DD `42.75%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_323_tf15m_ema_20_50_parkinson_60_4_2_0_1_1_8_net_fixed_1_2`: Cashflow `+3898.93`, Max DD `38.62%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_711_tf30m_hawkes_flow_24_0_85_1_4_parkinson_60_4_2_0_1_1_8`: Cashflow `+3894.61`, Max DD `29.89%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_901_tf5m_squeeze_pulse_30_2_0_1_4_asym_vol_45_2_4_5_0_0_2_1`: Cashflow `+3890.11`, Max DD `31.45%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_318_tf5m_squeeze_pulse_20_2_0_1_5_parkinson_45_3_5_0_1_1_4`: Cashflow `+3877.85`, Max DD `27.19%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_333_tf30m_squeeze_pulse_20_2_0_1_5_fixed_0_8_net_fixed_3_0`: Cashflow `+3865.59`, Max DD `31.87%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_239_tf15m_reynolds_lam_30_0_45_fixed_0_4_net_fixed_1_5_size`: Cashflow `+3863.62`, Max DD `29.45%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_636_tf30m_ha_inv_step_0_2_3_5_2_0_0_1_2_0_net_fixed_2_5_siz`: Cashflow `+3857.83`, Max DD `28.77%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_830_tf15m_hawkes_flow_36_0_88_1_3_inv_step_0_1_3_0_1_6_0_1`: Cashflow `+3837.85`, Max DD `30.83%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_878_tf30m_amihud_abs_45_0_30_fixed_1_0_net_fixed_4_0_size_f`: Cashflow `+3836.31`, Max DD `29.88%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_663_tf15m_kalman_er_45_0_50_fixed_0_6_net_fixed_2_0_size_fi`: Cashflow `+3834.03`, Max DD `28.74%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_918_tf5m_supertrend_14_4_fixed_0_2_net_fixed_0_5_size_fixed`: Cashflow `+3826.37`, Max DD `39.94%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_869_tf30m_squeeze_pulse_20_2_0_1_5_logret_60_3_8_0_1_1_2_ne`: Cashflow `+3825.20`, Max DD `29.67%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_215_tf30m_squeeze_pulse_20_2_0_1_5_logret_60_3_8_0_1_1_2_ne`: Cashflow `+3815.86`, Max DD `39.23%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_856_tf5m_kinematic_brake_30_0_20_fixed_0_6_net_fixed_1_2_si`: Cashflow `+3799.81`, Max DD `29.45%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_476_tf15m_hawkes_flow_24_0_85_1_4_inv_step_0_1_3_0_1_6_0_1`: Cashflow `+3797.78`, Max DD `37.91%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_406_tf5m_amihud_abs_30_0_35_inv_convex_0_3_3_2_4_5_0_3_2_0`: Cashflow `+3790.89`, Max DD `31.71%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_462_tf30m_ha_parkinson_60_4_2_0_1_1_8_net_fixed_2_0_size_eq`: Cashflow `+3784.49`, Max DD `29.21%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_751_tf5m_hawkes_flow_24_0_85_1_4_logret_60_3_8_0_1_1_2_net`: Cashflow `+3782.76`, Max DD `37.30%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_343_tf5m_asym_skew_32_0_25_inv_step_0_2_3_5_2_0_0_1_2_0_net`: Cashflow `+3775.54`, Max DD `35.14%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_230_tf15m_vwap_z_90_0_8_0_5_parkinson_60_4_2_0_1_1_8_net_fi`: Cashflow `+3773.77`, Max DD `30.45%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_749_tf15m_gp_0_15_0_22_zs24_max2_sub_ret_16_wick_12_volr_8`: Cashflow `+3770.94`, Max DD `31.11%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_335_tf5m_ema_13_55_logret_90_4_8_0_1_1_6_net_dyn_size_fixed`: Cashflow `+3763.08`, Max DD `35.26%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_262_tf5m_hawkes_flow_24_0_85_1_4_fixed_0_1_net_fixed_0_4_si`: Cashflow `+3762.11`, Max DD `40.10%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_277_tf30m_reynolds_lam_30_0_45_fixed_0_5_net_fixed_2_0_size`: Cashflow `+3758.82`, Max DD `27.43%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_236_tf15m_hawkes_flow_24_0_85_1_4_parkinson_45_3_5_0_1_1_4`: Cashflow `+3757.79`, Max DD `38.17%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_213_tf5m_thermo_grid_36_6_0_82_fixed_0_1_net_fixed_0_4_size`: Cashflow `+3756.52`, Max DD `35.92%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_475_tf30m_thermo_grid_48_6_0_78_atr_45_3_2_0_1_1_2_net_fixe`: Cashflow `+3753.07`, Max DD `33.55%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_219_tf5m_kalman_er_45_0_50_fixed_0_3_net_fixed_0_8_size_fix`: Cashflow `+3752.52`, Max DD `44.54%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_587_tf30m_asym_skew_48_0_20_parkinson_45_3_5_0_1_1_4_net_fi`: Cashflow `+3749.47`, Max DD `26.36%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_408_tf5m_hawkes_flow_36_0_88_1_3_asym_vol_60_2_8_5_5_0_2_1`: Cashflow `+3746.75`, Max DD `40.46%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_735_tf30m_asym_skew_32_0_25_logret_90_4_8_0_1_1_6_net_fixed`: Cashflow `+3746.20`, Max DD `35.30%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_576_tf30m_kalman_er_30_0_55_logret_90_4_8_0_1_1_6_net_fixed`: Cashflow `+3743.31`, Max DD `34.07%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_770_tf30m_hawkes_flow_24_0_85_1_4_inv_step_0_2_3_5_2_0_0_1`: Cashflow `+3742.77`, Max DD `39.01%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_740_tf30m_kalman_er_30_0_55_parkinson_45_3_5_0_1_1_4_net_fi`: Cashflow `+3742.12`, Max DD `28.68%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_568_tf30m_amihud_abs_30_0_35_parkinson_60_4_2_0_1_1_8_net_f`: Cashflow `+3735.58`, Max DD `35.38%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_278_tf15m_kalman_er_30_0_55_logret_60_3_8_0_1_1_2_net_fixed`: Cashflow `+3729.61`, Max DD `27.90%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_274_tf15m_hawkes_flow_24_0_85_1_4_logret_90_4_8_0_1_1_6_net`: Cashflow `+3704.66`, Max DD `37.46%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_536_tf15m_kalman_er_45_0_50_atr_45_3_2_0_1_1_2_net_decay_1`: Cashflow `+3703.29`, Max DD `43.65%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_612_tf5m_amihud_abs_30_0_35_inv_convex_0_3_3_2_4_5_0_3_2_0`: Cashflow `+3694.11`, Max DD `30.43%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_224_tf30m_asym_skew_32_0_25_parkinson_45_3_5_0_1_1_4_net_fi`: Cashflow `+3693.43`, Max DD `37.82%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_888_tf15m_supertrend_10_3_parkinson_60_4_2_0_1_1_8_net_fixe`: Cashflow `+3691.01`, Max DD `36.82%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_299_tf15m_reynolds_lam_30_0_45_fixed_0_1_net_fixed_0_6_size`: Cashflow `+3687.61`, Max DD `29.47%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_616_tf15m_gp_0_15_0_22_sub_ret_8_mul_gt05_volr_8_32_neg_fun`: Cashflow `+3683.37`, Max DD `40.55%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_328_tf5m_asym_skew_32_0_25_ewma_logret_30_3_5_1_6_0_1_1_4_n`: Cashflow `+3681.29`, Max DD `33.47%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_161_kalman_er_45_0_50_atr_60_4_5_0_40_1_60_net_dyn_size_usd`: Cashflow `+3679.74`, Max DD `29.43%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_679_tf15m_hawkes_flow_36_0_88_1_3_parkinson_45_3_5_0_1_1_4`: Cashflow `+3677.54`, Max DD `33.80%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_288_tf5m_rsi_trend_21_50_50_fixed_0_1_net_fixed_0_4_size_fi`: Cashflow `+3674.84`, Max DD `46.68%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_650_tf30m_squeeze_pulse_30_2_0_1_4_logret_60_3_8_0_1_1_2_ne`: Cashflow `+3673.54`, Max DD `36.90%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_743_tf5m_reynolds_lam_45_0_40_fixed_0_2_net_fixed_0_5_size`: Cashflow `+3671.89`, Max DD `36.17%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_247_tf5m_thermo_grid_36_6_0_82_fixed_0_4_net_fixed_1_0_size`: Cashflow `+3671.34`, Max DD `34.16%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_779_tf5m_amihud_abs_45_0_30_inv_convex_0_3_3_2_4_5_0_3_2_0`: Cashflow `+3668.81`, Max DD `29.35%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_254_tf15m_kalman_er_45_0_50_ewma_logret_60_4_8_1_8_0_1_1_8`: Cashflow `+3666.61`, Max DD `27.48%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_599_tf15m_gp_0_15_0_22_add_ltm05_ret_4_wick_4_inv_step_0_2`: Cashflow `+3654.21`, Max DD `28.13%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_777_tf5m_thermo_grid_48_6_0_78_asym_vol_45_2_4_5_0_0_2_1_4`: Cashflow `+3636.74`, Max DD `33.44%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_899_tf15m_choppiness_grid_28_54_logret_60_3_8_0_1_1_2_net_f`: Cashflow `+3631.46`, Max DD `37.84%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_304_tf5m_kalman_er_45_0_50_ewma_logret_30_3_5_1_6_0_1_1_4_n`: Cashflow `+3627.96`, Max DD `36.10%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_140_pure_grid_atr_60_4_5_0_40_1_60_net_dyn_size_usd_85`: Cashflow `+3626.55`, Max DD `29.67%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_491_tf15m_squeeze_pulse_20_2_0_1_5_ewma_logret_30_3_5_1_6_0`: Cashflow `+3626.30`, Max DD `37.59%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_296_tf5m_hawkes_flow_24_0_85_1_4_logret_60_3_8_0_1_1_2_net`: Cashflow `+3624.60`, Max DD `26.83%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_520_tf5m_squeeze_pulse_20_2_0_1_5_asym_vol_45_2_4_5_0_0_2_1`: Cashflow `+3620.38`, Max DD `44.54%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_363_tf15m_asym_skew_48_0_20_atr_60_4_5_0_1_1_5_net_fixed_1`: Cashflow `+3616.84`, Max DD `30.31%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_844_tf15m_hawkes_flow_36_0_88_1_3_parkinson_45_3_5_0_1_1_4`: Cashflow `+3608.51`, Max DD `36.28%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_314_tf30m_rsi_reversion_14_40_60_fixed_1_0_net_fixed_4_0_si`: Cashflow `+3607.02`, Max DD `33.78%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_489_tf15m_thermo_grid_36_6_0_82_atr_45_3_2_0_1_1_2_net_deca`: Cashflow `+3605.43`, Max DD `40.43%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_815_tf5m_mtf_brake_10_30_8_fixed_0_2_net_fixed_0_5_size_fix`: Cashflow `+3601.97`, Max DD `42.56%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_781_tf30m_spring_hooke_60_0_7_0_5_parkinson_60_4_2_0_1_1_8`: Cashflow `+3601.25`, Max DD `30.16%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_931_tf5m_hurst_vr_6_60_1_10_asym_vol_45_2_4_5_0_0_2_1_4_net`: Cashflow `+3601.16`, Max DD `33.54%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_570_tf15m_rsi_reversion_14_40_60_inv_step_0_2_3_5_2_0_0_1_2`: Cashflow `+3600.44`, Max DD `28.98%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_861_tf30m_choppiness_grid_28_54_logret_90_4_8_0_1_1_6_net_f`: Cashflow `+3597.58`, Max DD `35.88%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_700_tf5m_vwap_z_60_0_6_0_4_logret_90_4_8_0_1_1_6_net_dyn_si`: Cashflow `+3594.36`, Max DD `35.27%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_710_tf5m_rsi_reversion_14_40_60_asym_vol_45_2_4_5_0_0_2_1_4`: Cashflow `+3585.59`, Max DD `30.96%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_330_tf30m_reynolds_lam_30_0_45_parkinson_45_3_5_0_1_1_4_net`: Cashflow `+3585.58`, Max DD `30.44%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_868_tf5m_hurst_vr_6_60_1_10_asym_vol_45_2_4_5_0_0_2_1_4_net`: Cashflow `+3577.93`, Max DD `30.96%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_143_kalman_er_30_0_55_atr_60_4_5_0_40_1_60_net_dyn_size_usd`: Cashflow `+3562.04`, Max DD `29.85%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_596_tf5m_asym_skew_32_0_25_asym_vol_60_2_8_5_5_0_2_1_6_net`: Cashflow `+3559.48`, Max DD `35.20%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_693_tf5m_thermo_grid_36_6_0_82_asym_vol_45_2_4_5_0_0_2_1_4`: Cashflow `+3555.97`, Max DD `33.94%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_276_tf5m_kinematic_brake_20_0_25_ewma_logret_60_4_8_1_8_0_1`: Cashflow `+3548.08`, Max DD `37.12%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_078_rsi_reversion_5_30_70`: Cashflow `+3547.03`, Max DD `32.54%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_387_tf5m_rsi_reversion_14_40_60_parkinson_45_3_5_0_1_1_4_ne`: Cashflow `+3538.25`, Max DD `40.53%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_586_tf5m_ha_inv_convex_0_3_3_2_4_5_0_3_2_0_net_decay_1_5_0`: Cashflow `+3537.41`, Max DD `33.31%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_386_tf15m_squeeze_pulse_20_2_0_1_5_atr_45_3_2_0_1_1_2_net_d`: Cashflow `+3536.04`, Max DD `32.69%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_366_tf5m_spring_hooke_45_0_5_0_6_fixed_0_2_net_fixed_0_5_si`: Cashflow `+3535.98`, Max DD `34.03%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_654_tf5m_mtf_brake_10_30_8_asym_vol_45_2_4_5_0_0_2_1_4_net`: Cashflow `+3533.33`, Max DD `28.64%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_808_tf15m_gp_0_15_0_22_add_fundz_21_ret_4_ewma_logret_30_3`: Cashflow `+3529.94`, Max DD `27.88%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_875_tf5m_asym_skew_48_0_20_inv_step_0_2_3_5_2_0_0_1_2_0_net`: Cashflow `+3528.87`, Max DD `38.31%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_695_tf15m_hurst_vr_4_48_1_15_inv_step_0_2_3_5_2_0_0_1_2_0_n`: Cashflow `+3527.00`, Max DD `29.92%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_698_tf30m_hawkes_flow_36_0_88_1_3_parkinson_60_4_2_0_1_1_8`: Cashflow `+3523.48`, Max DD `38.12%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_405_tf30m_choppiness_grid_20_50_inv_step_0_1_3_0_1_6_0_1_1`: Cashflow `+3507.00`, Max DD `36.68%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_535_tf5m_vwap_z_90_0_8_0_5_fixed_0_1_net_fixed_0_4_size_fix`: Cashflow `+3503.50`, Max DD `35.80%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_682_tf30m_thermo_grid_48_6_0_78_parkinson_60_4_2_0_1_1_8_ne`: Cashflow `+3497.91`, Max DD `38.70%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_848_tf30m_hurst_vr_4_48_1_15_asym_vol_60_2_8_5_5_0_2_1_6_ne`: Cashflow `+3494.06`, Max DD `38.18%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_862_tf30m_choppiness_grid_28_54_logret_90_4_8_0_1_1_6_net_f`: Cashflow `+3493.67`, Max DD `35.52%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_079_rsi_reversion_14_45_55`: Cashflow `+3491.53`, Max DD `32.39%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_265_tf30m_kalman_er_45_0_50_inv_step_0_1_3_0_1_6_0_1_1_5_ne`: Cashflow `+3491.29`, Max DD `36.71%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_243_tf30m_kalman_er_30_0_55_logret_90_4_8_0_1_1_6_net_fixed`: Cashflow `+3487.43`, Max DD `40.45%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_802_tf5m_amihud_abs_45_0_30_atr_45_3_2_0_1_1_2_net_dyn_size`: Cashflow `+3483.64`, Max DD `38.78%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_684_tf5m_rsi_reversion_14_40_60_logret_90_4_8_0_1_1_6_net_d`: Cashflow `+3481.30`, Max DD `36.15%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_258_tf30m_squeeze_pulse_20_2_0_1_5_ewma_logret_60_4_8_1_8_0`: Cashflow `+3480.68`, Max DD `37.27%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_547_tf5m_hurst_vr_4_48_1_15_asym_vol_45_2_4_5_0_0_2_1_4_net`: Cashflow `+3476.75`, Max DD `36.49%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_076_rsi_reversion_9_35_65`: Cashflow `+3469.95`, Max DD `31.28%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_639_tf30m_asym_skew_48_0_20_logret_90_4_8_0_1_1_6_net_fixed`: Cashflow `+3465.79`, Max DD `40.88%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_584_tf5m_spring_hooke_45_0_5_0_6_asym_vol_45_2_4_5_0_0_2_1`: Cashflow `+3462.33`, Max DD `35.87%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_356_tf15m_squeeze_pulse_20_2_0_1_5_atr_45_3_2_0_1_1_2_net_f`: Cashflow `+3462.04`, Max DD `33.12%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_516_tf15m_rsi_reversion_14_40_60_parkinson_60_4_2_0_1_1_8_n`: Cashflow `+3455.70`, Max DD `29.79%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_005_rsi_reversion_14_40_60`: Cashflow `+3454.95`, Max DD `32.10%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_485_tf5m_hurst_vr_4_48_1_15_asym_vol_45_2_4_5_0_0_2_1_4_net`: Cashflow `+3452.90`, Max DD `28.83%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_767_tf30m_squeeze_pulse_20_2_0_1_5_ewma_logret_60_4_8_1_8_0`: Cashflow `+3446.93`, Max DD `32.34%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_533_tf30m_asym_skew_48_0_20_logret_90_4_8_0_1_1_6_net_fixed`: Cashflow `+3436.82`, Max DD `32.18%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_519_tf15m_amihud_abs_30_0_35_logret_60_3_8_0_1_1_2_net_fixe`: Cashflow `+3436.39`, Max DD `40.87%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_354_tf5m_ha_fixed_0_2_net_fixed_0_5_size_fixed_0_05`: Cashflow `+3430.01`, Max DD `44.46%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_146_vwap_z_60_0_6_0_4_atr_60_4_5_0_40_1_60_net_dyn_size_usd`: Cashflow `+3421.10`, Max DD `29.79%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_732_tf15m_rsi_reversion_14_40_60_parkinson_60_4_2_0_1_1_8_n`: Cashflow `+3417.27`, Max DD `27.99%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_716_tf30m_squeeze_pulse_30_2_0_1_4_ewma_logret_60_4_8_1_8_0`: Cashflow `+3415.68`, Max DD `38.94%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_164_vwap_z_90_0_8_0_5_atr_60_4_5_0_40_1_60_net_dyn_size_usd`: Cashflow `+3412.12`, Max DD `29.49%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_409_tf15m_kalman_er_30_0_55_ewma_logret_60_4_8_1_8_0_1_1_8`: Cashflow `+3398.31`, Max DD `32.94%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_718_tf30m_reynolds_lam_30_0_45_parkinson_45_3_5_0_1_1_4_net`: Cashflow `+3396.54`, Max DD `40.10%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_746_tf5m_spring_hooke_60_0_7_0_5_asym_vol_45_2_4_5_0_0_2_1`: Cashflow `+3390.44`, Max DD `33.61%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_514_tf30m_choppiness_grid_20_50_logret_90_4_8_0_1_1_6_net_f`: Cashflow `+3384.51`, Max DD `29.31%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_617_tf5m_kalman_er_30_0_55_fixed_0_2_net_fixed_0_5_size_fix`: Cashflow `+3371.82`, Max DD `47.88%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_550_tf30m_mtf_brake_8_24_6_logret_90_4_8_0_1_1_6_net_fixed`: Cashflow `+3368.18`, Max DD `38.13%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_077_rsi_reversion_9_40_60`: Cashflow `+3367.71`, Max DD `33.91%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_653_tf15m_gp_0_15_0_22_mul_add_fundz_21_tanh_volr_8_32_volr`: Cashflow `+3363.63`, Max DD `35.01%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_667_tf15m_choppiness_grid_20_50_logret_60_3_8_0_1_1_2_net_f`: Cashflow `+3338.00`, Max DD `39.40%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_473_tf15m_hurst_vr_4_48_1_15_ewma_logret_30_3_5_1_6_0_1_1_4`: Cashflow `+3332.79`, Max DD `31.28%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_814_tf15m_squeeze_pulse_20_2_0_1_5_parkinson_60_4_2_0_1_1_8`: Cashflow `+3329.52`, Max DD `34.82%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_001_ha_1m`: Cashflow `+3319.32`, Max DD `30.20%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_137_kalman_er_45_0_50_atr_60_4_5_0_40_1_60_net_dyn_size_fix`: Cashflow `+3312.64`, Max DD `30.60%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_879_tf5m_kinematic_brake_30_0_20_fixed_0_3_net_fixed_0_8_si`: Cashflow `+3312.24`, Max DD `20.36%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_018_rsi_reversion_7_30_70`: Cashflow `+3312.00`, Max DD `31.08%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_267_tf5m_vwap_z_90_0_8_0_5_fixed_0_2_net_fixed_0_5_size_fix`: Cashflow `+3309.75`, Max DD `32.22%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_220_tf15m_kinematic_brake_20_0_25_logret_90_4_8_0_1_1_6_net`: Cashflow `+3309.18`, Max DD `20.93%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_389_tf5m_kalman_er_45_0_50_logret_90_4_8_0_1_1_6_net_dyn_si`: Cashflow `+3293.67`, Max DD `26.73%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_831_tf30m_rsi_reversion_14_40_60_atr_60_4_5_0_1_1_5_net_fix`: Cashflow `+3288.87`, Max DD `32.79%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_261_tf5m_spring_hooke_60_0_7_0_5_parkinson_45_3_5_0_1_1_4_n`: Cashflow `+3286.99`, Max DD `26.69%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_370_tf15m_kinematic_brake_20_0_25_parkinson_45_3_5_0_1_1_4`: Cashflow `+3272.72`, Max DD `25.08%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_938_tf15m_kinematic_brake_20_0_25_fixed_0_2_net_fixed_0_8_s`: Cashflow `+3264.66`, Max DD `18.29%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_604_tf30m_kalman_er_45_0_50_parkinson_45_3_5_0_1_1_4_net_fi`: Cashflow `+3262.64`, Max DD `46.44%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_603_tf15m_hurst_vr_6_60_1_10_ewma_logret_30_3_5_1_6_0_1_1_4`: Cashflow `+3256.29`, Max DD `40.37%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_300_tf5m_spring_hooke_45_0_5_0_6_logret_90_4_8_0_1_1_6_net`: Cashflow `+3252.39`, Max DD `27.23%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_552_tf5m_hawkes_flow_36_0_88_1_3_atr_45_3_2_0_1_1_2_net_dyn`: Cashflow `+3249.48`, Max DD `30.14%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_273_tf15m_squeeze_pulse_20_2_0_1_5_atr_45_3_2_0_1_1_2_net_f`: Cashflow `+3246.33`, Max DD `31.88%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_601_tf30m_choppiness_grid_28_54_atr_60_4_5_0_1_1_5_net_fixe`: Cashflow `+3241.53`, Max DD `35.81%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_504_tf30m_gp_0_05_0_10_sub_sub_ltm05_wick_12_gt05_fundz_9_r`: Cashflow `+3234.49`, Max DD `27.60%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_019_rsi_reversion_21_40_60`: Cashflow `+3233.99`, Max DD `29.96%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_548_tf30m_amihud_abs_30_0_35_inv_convex_0_2_2_8_4_0_0_2_1_8`: Cashflow `+3226.58`, Max DD `34.27%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_915_tf5m_spring_hooke_45_0_5_0_6_asym_vol_45_2_4_5_0_0_2_1`: Cashflow `+3219.26`, Max DD `33.99%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_378_tf5m_vwap_z_60_0_6_0_4_asym_vol_45_2_4_5_0_0_2_1_4_net`: Cashflow `+3214.29`, Max DD `28.30%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_858_tf5m_vwap_z_60_0_6_0_4_asym_vol_45_2_4_5_0_0_2_1_4_net`: Cashflow `+3212.22`, Max DD `33.02%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_666_tf5m_vwap_z_90_0_8_0_5_asym_vol_45_2_4_5_0_0_2_1_4_net`: Cashflow `+3196.85`, Max DD `32.44%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_221_tf30m_rsi_reversion_14_40_60_parkinson_45_3_5_0_1_1_4_n`: Cashflow `+3188.44`, Max DD `27.70%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_384_tf5m_ha_asym_vol_60_2_8_5_5_0_2_1_6_net_decay_1_2_0_25`: Cashflow `+3185.01`, Max DD `36.68%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_827_tf15m_thermo_grid_48_6_0_78_ewma_logret_30_3_5_1_6_0_1`: Cashflow `+3174.62`, Max DD `40.03%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_358_tf5m_thermo_grid_36_6_0_82_logret_60_3_8_0_1_1_2_net_dy`: Cashflow `+3173.38`, Max DD `39.33%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_407_tf15m_hurst_vr_4_48_1_15_atr_45_3_2_0_1_1_2_net_decay_1`: Cashflow `+3156.67`, Max DD `40.44%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_492_tf5m_kalman_er_45_0_50_parkinson_60_4_2_0_1_1_8_net_dyn`: Cashflow `+3153.18`, Max DD `45.77%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_884_tf30m_rsi_reversion_14_40_60_ewma_logret_60_4_8_1_8_0_1`: Cashflow `+3139.52`, Max DD `26.09%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_709_tf15m_amihud_abs_45_0_30_logret_60_3_8_0_1_1_2_net_fixe`: Cashflow `+3103.38`, Max DD `26.78%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_669_tf5m_spring_hooke_45_0_5_0_6_atr_60_4_5_0_35_1_40_net_d`: Cashflow `+3101.51`, Max DD `27.09%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_486_tf30m_choppiness_grid_28_54_parkinson_45_3_5_0_1_1_4_ne`: Cashflow `+3094.27`, Max DD `34.88%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_515_tf5m_ha_atr_60_4_5_0_1_1_5_net_dyn_size_prog_0_01_0_05`: Cashflow `+3090.33`, Max DD `27.14%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_534_tf15m_ha_parkinson_45_3_5_0_1_1_4_net_decay_1_2_0_25_24`: Cashflow `+3082.07`, Max DD `39.81%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_904_tf15m_hurst_vr_6_60_1_10_parkinson_45_3_5_0_1_1_4_net_d`: Cashflow `+3077.58`, Max DD `41.01%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_553_tf30m_reynolds_lam_30_0_45_parkinson_45_3_5_0_1_1_4_net`: Cashflow `+3042.87`, Max DD `23.70%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_738_tf15m_mtf_brake_8_24_6_asym_vol_60_2_8_5_5_0_2_1_6_net`: Cashflow `+3028.07`, Max DD `37.33%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_524_tf5m_hurst_vr_4_48_1_15_parkinson_45_3_5_0_1_1_4_net_dy`: Cashflow `+2975.32`, Max DD `35.74%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_829_tf30m_hurst_vr_6_60_1_10_asym_vol_60_2_8_5_5_0_2_1_6_ne`: Cashflow `+2964.87`, Max DD `34.03%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_736_tf15m_amihud_abs_45_0_30_ewma_logret_60_4_8_1_8_0_1_1_8`: Cashflow `+2962.55`, Max DD `30.11%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_834_tf15m_ha_fixed_0_1_net_fixed_0_6_size_fixed_0_05`: Cashflow `+2958.45`, Max DD `49.17%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_362_tf30m_reynolds_lam_30_0_45_inv_step_0_1_3_0_1_6_0_1_1_5`: Cashflow `+2898.41`, Max DD `31.83%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_332_tf5m_rsi_reversion_14_40_60_atr_45_3_2_0_1_1_2_net_dyn`: Cashflow `+2896.67`, Max DD `33.99%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_910_tf30m_kinematic_brake_20_0_25_fixed_0_5_net_decay_1_5_0`: Cashflow `+2892.60`, Max DD `11.28%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_839_tf5m_vwap_z_90_0_8_0_5_asym_vol_45_2_4_5_0_0_2_1_4_net`: Cashflow `+2846.80`, Max DD `31.48%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_412_tf30m_reynolds_lam_45_0_40_fixed_0_8_net_fixed_3_0_size`: Cashflow `+2779.23`, Max DD `19.10%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_496_tf30m_reynolds_lam_30_0_45_fixed_1_0_net_fixed_4_0_size`: Cashflow `+2696.25`, Max DD `17.41%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_688_tf15m_kinematic_brake_30_0_20_fixed_0_1_net_fixed_0_6_s`: Cashflow `+2678.57`, Max DD `15.00%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_574_tf15m_kinematic_brake_20_0_25_parkinson_45_3_5_0_1_1_4`: Cashflow `+2606.34`, Max DD `17.67%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_889_tf5m_hurst_vr_6_60_1_10_fixed_0_1_net_fixed_0_4_size_fi`: Cashflow `+2495.44`, Max DD `50.32%` — เหตุผล: `MAX_DD_EXCEEDS_40PCT, ACTIVE_TRADING_BELOW_70PCT`
- `beta_312_tf30m_reynolds_lam_45_0_40_logret_90_4_8_0_1_1_6_net_fi`: Cashflow `+2470.24`, Max DD `25.43%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_324_tf30m_sweep_rev_45_inv_step_0_2_3_5_2_0_0_1_2_0_net_fix`: Cashflow `+2452.28`, Max DD `29.80%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_935_tf15m_sweep_rev_30_parkinson_45_3_5_0_1_1_4_net_decay_1`: Cashflow `+2388.09`, Max DD `18.92%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_605_tf30m_reynolds_lam_45_0_40_logret_90_4_8_0_1_1_6_net_fi`: Cashflow `+2316.35`, Max DD `18.91%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_165_sweep_rev_45_fixed_0_60_net_fixed_1_5_size_usd_85`: Cashflow `+2246.66`, Max DD `10.52%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_775_tf15m_kinematic_brake_20_0_25_fixed_0_1_net_fixed_0_6_s`: Cashflow `+2233.65`, Max DD `14.40%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_690_tf30m_reynolds_lam_30_0_45_fixed_2_0_net_fixed_5_0_size`: Cashflow `+2186.72`, Max DD `14.56%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_147_sweep_rev_30_fixed_0_60_net_fixed_1_5_size_usd_85`: Cashflow `+2169.11`, Max DD `10.73%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_414_tf5m_sweep_rev_45_fixed_0_2_net_fixed_0_5_size_prog_0_0`: Cashflow `+2090.41`, Max DD `16.43%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_645_tf15m_sweep_rev_30_fixed_0_4_net_fixed_1_5_size_fixed_0`: Cashflow `+2045.45`, Max DD `18.52%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_167_sweep_rev_45_atr_60_4_5_0_40_1_60_net_dyn_size_usd_85`: Cashflow `+1971.82`, Max DD `8.92%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_691_tf5m_sweep_rev_30_fixed_0_6_net_fixed_1_2_size_usd_75_0`: Cashflow `+1922.68`, Max DD `10.48%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_495_tf15m_kinematic_brake_30_0_20_fixed_0_1_net_fixed_0_6_s`: Cashflow `+1896.35`, Max DD `12.30%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_149_sweep_rev_30_atr_60_4_5_0_40_1_60_net_dyn_size_usd_85`: Cashflow `+1867.51`, Max DD `8.69%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_886_tf5m_sweep_rev_30_inv_convex_0_3_3_2_4_5_0_3_2_0_net_de`: Cashflow `+1855.53`, Max DD `12.35%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_644_tf30m_kinematic_brake_20_0_25_fixed_1_0_net_fixed_4_0_s`: Cashflow `+1825.40`, Max DD `11.83%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_836_tf15m_kinematic_brake_30_0_20_fixed_0_4_net_fixed_1_5_s`: Cashflow `+1772.41`, Max DD `12.67%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_413_tf15m_kinematic_brake_20_0_25_fixed_1_0_net_fixed_3_0_s`: Cashflow `+1748.48`, Max DD `11.43%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_608_tf30m_kinematic_brake_20_0_25_fixed_0_5_net_decay_1_5_0`: Cashflow `+1736.01`, Max DD `6.76%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_662_tf30m_kinematic_brake_20_0_25_fixed_1_2_net_fixed_4_0_s`: Cashflow `+1726.23`, Max DD `8.48%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_260_tf30m_kinematic_brake_30_0_20_inv_step_0_2_3_5_2_0_0_1`: Cashflow `+1639.26`, Max DD `16.41%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_806_tf30m_kinematic_brake_30_0_20_fixed_1_0_net_fixed_4_0_s`: Cashflow `+1635.75`, Max DD `14.60%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_338_tf30m_sweep_rev_30_inv_step_0_2_3_5_2_0_0_1_2_0_net_fix`: Cashflow `+1625.64`, Max DD `15.47%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_857_tf15m_sweep_rev_45_logret_60_3_8_0_1_1_2_net_fixed_0_8`: Cashflow `+1518.92`, Max DD `13.24%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_298_tf30m_sweep_rev_45_inv_step_0_2_3_5_2_0_0_1_2_0_net_fix`: Cashflow `+1507.34`, Max DD `18.80%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_556_tf30m_kinematic_brake_20_0_25_fixed_2_0_net_fixed_5_0_s`: Cashflow `+1447.92`, Max DD `7.35%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_911_tf15m_sweep_rev_45_fixed_0_1_net_fixed_0_6_size_prog_0`: Cashflow `+1410.92`, Max DD `16.97%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_609_tf15m_sweep_rev_30_fixed_0_1_net_fixed_0_6_size_eqpct_0`: Cashflow `+1314.33`, Max DD `10.93%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_807_tf5m_sweep_rev_30_fixed_0_6_net_fixed_1_2_size_usddd_60`: Cashflow `+1288.96`, Max DD `7.42%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_837_tf5m_sweep_rev_30_fixed_0_3_net_fixed_0_8_size_usd_50_0`: Cashflow `+1284.97`, Max DD `6.93%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_391_tf30m_reynolds_lam_45_0_40_fixed_0_8_net_fixed_3_0_size`: Cashflow `+1264.69`, Max DD `11.69%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_722_tf5m_sweep_rev_30_inv_convex_0_3_3_2_4_5_0_3_2_0_net_de`: Cashflow `+1251.32`, Max DD `7.10%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_742_tf15m_kinematic_brake_30_0_20_fixed_2_0_net_fixed_4_0_s`: Cashflow `+1225.79`, Max DD `11.76%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_665_tf30m_sweep_rev_30_fixed_0_5_net_decay_1_5_0_30_36_size`: Cashflow `+1224.20`, Max DD `12.45%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_135_sweep_rev_30_fixed_0_75_net_fixed_2_0_size_fixed_0_02`: Cashflow `+1081.87`, Max DD `7.04%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_264_tf30m_sweep_rev_30_parkinson_60_4_2_0_1_1_8_net_fixed_2`: Cashflow `+1059.79`, Max DD `10.14%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_390_tf15m_kinematic_brake_20_0_25_fixed_2_0_net_fixed_4_0_s`: Cashflow `+1005.00`, Max DD `6.89%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_642_tf30m_reynolds_lam_45_0_40_fixed_2_0_net_fixed_5_0_size`: Cashflow `+1002.78`, Max DD `6.47%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_369_tf30m_sweep_rev_30_ewma_logret_30_3_5_1_6_0_1_1_4_net_f`: Cashflow `+930.07`, Max DD `7.56%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_352_tf30m_sweep_rev_45_fixed_1_2_net_fixed_4_0_size_eqpct_0`: Cashflow `+899.27`, Max DD `8.09%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_744_tf30m_sweep_rev_30_fixed_0_5_net_decay_1_5_0_30_36_size`: Cashflow `+887.16`, Max DD `7.73%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_528_tf30m_sweep_rev_45_fixed_2_0_net_fixed_5_0_size_eqpct_0`: Cashflow `+874.15`, Max DD `6.59%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_474_tf5m_sweep_rev_30_inv_convex_0_3_3_2_4_5_0_3_2_0_net_de`: Cashflow `+862.16`, Max DD `5.49%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_166_sweep_rev_45_fixed_0_50_net_fixed_1_0_size_fixed_0_015`: Cashflow `+837.39`, Max DD `5.42%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_148_sweep_rev_30_fixed_0_50_net_fixed_1_0_size_fixed_0_015`: Cashflow `+805.22`, Max DD `5.40%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_392_tf15m_sweep_rev_45_fixed_0_1_net_fixed_0_6_size_usddd_4`: Cashflow `+776.41`, Max DD `7.97%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_721_tf30m_kinematic_brake_30_0_20_fixed_2_0_net_fixed_5_0_s`: Cashflow `+720.32`, Max DD `6.28%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_757_tf5m_gp_0_15_0_22_add_ltm05_ret_8_volr_12_48_atr_45_3_2`: Cashflow `+710.44`, Max DD `29.69%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_497_tf5m_sweep_rev_45_fixed_0_3_net_fixed_0_8_size_fixed_0`: Cashflow `+708.05`, Max DD `7.71%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_756_tf5m_gp_0_15_0_22_add_ltm05_ret_8_volr_12_48_atr_45_3_2`: Cashflow `+703.68`, Max DD `31.00%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_557_tf15m_sweep_rev_30_fixed_0_1_net_fixed_0_6_size_fixed_0`: Cashflow `+689.11`, Max DD `7.02%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_281_tf15m_sweep_rev_30_parkinson_45_3_5_0_1_1_4_net_fixed_1`: Cashflow `+627.60`, Max DD `5.37%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_191_sweep_rev_30_fixed_0_40_net_fixed_1_0_size_usd_25_0_005`: Cashflow `+625.22`, Max DD `3.21%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_580_tf30m_sweep_rev_45_fixed_0_5_net_decay_1_5_0_30_36_size`: Cashflow `+616.48`, Max DD `5.72%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_192_sweep_rev_30_fixed_0_35_net_fixed_0_8_size_fixed_0_01`: Cashflow `+557.98`, Max DD `3.75%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_881_tf30m_sweep_rev_45_fixed_2_0_net_fixed_5_0_size_fixed_0`: Cashflow `+464.37`, Max DD `4.11%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`
- `beta_776_tf30m_sweep_rev_30_fixed_2_0_net_fixed_5_0_size_fixed_0`: Cashflow `+438.22`, Max DD `4.39%` — เหตุผล: `ACTIVE_TRADING_BELOW_70PCT`

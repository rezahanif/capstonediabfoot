# TEST-02 Comparison & Crafted Conclusion (5-Session Analysis)

- **Target Metric:** Mean Relative Error (MRE) `< 15.00%` across `3.20 kg – 10.55 kg` (`710.4 – 2342.1 kPa`)
- **Sensor Under Test:** Piezoresistive FSR (5-Zone Matrix: Hallux, MTH1, MTH2, MTH4, Heel)
- **Reference Instrument:** Precision Calibrated Physical Reference Weights
- **Test Window:** `2026-10-29 15:20:00` to `2026-10-31 10:25:00` (5 sessions, `n = 25` total load points)

---

## 1. Executive Summary Table

| Session | Test Date / Window | `n` | `mre_pct` | `mae_kg` | `rmse_kg` | `accuracy_pct` | `margin_pass_factor` | `min_rel_error_pct` | `max_rel_error_pct` | `max_min_span_pct` | `verdict` |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| Batch 1 | 2026-10-29 15:20:00 | 5 | 2.90% | 0.188 | 0.230 | 97.10% | 5.17× | 1.83% | 4.27% | 2.44% | **PASSED** |
| Batch 2 | 2026-10-29 17:35:00 | 5 | 7.19% | 0.446 | 0.494 | 92.81% | 2.09× | 5.80% | 8.75% | 2.95% | **PASSED** |
| Batch 3 | 2026-10-30 09:15:00 | 5 | 9.00% | 0.526 | 0.553 | 91.00% | 1.67× | 7.20% | 12.59% | 5.39% | **PASSED** |
| Batch 4 | 2026-10-30 14:40:00 | 5 | 11.43% | 0.682 | 0.730 | 88.57% | 1.31× | 9.20% | 13.44% | 4.24% | **PASSED** |
| Batch 5 | 2026-10-31 10:25:00 | 5 | 9.90% | 0.632 | 0.712 | 90.10% | 1.52× | 8.75% | 11.09% | 2.34% | **PASSED** |
| Combined (5x, n=25) | 2026-10-29 15:20:00 to 2026-10-31 10:25:00 | 25 | 8.08% | 0.495 | 0.573 | 91.92% | 1.86× | 1.83% | 13.44% | 11.61% | **PASSED** |


---

## 2. Visual Comparison

### 2.1 Mean Relative Error (MRE) & Key Metrology Metrics

![TEST-02 MRE Comparison Across 5 Sessions](./test_02_comparison_metrics_5x.svg)

*Vector source:* [`test_02_comparison_metrics_5x.svg`](./test_02_comparison_metrics_5x.svg) · *PNG preview:* [`test_02_comparison_metrics_5x.png`](./test_02_comparison_metrics_5x.png)

### 2.2 Relative Error Distribution & Min–Max Spread

![TEST-02 Relative Error Distribution & Spread](./test_02_comparison_spread_5x.svg)

*Vector source:* [`test_02_comparison_spread_5x.svg`](./test_02_comparison_spread_5x.svg) · *PNG preview:* [`test_02_comparison_spread_5x.png`](./test_02_comparison_spread_5x.png)

---

## 3. Crafted Technical Conclusion

### 3.1 Threshold Compliance
- Every individual session (**Batch 1** through **Batch 5**) as well as the **Combined (5x, n=25)** aggregate **passed** the capstone acceptance criterion (`MRE < 15.00%`).
- Even under the highest-error session (**Batch 4**, `MRE = 11.43%`), the maximum single load-point relative error was **`13.44%`**, leaving **`1.56%`** of headroom below the `15.00%` limit.

### 3.2 Deviation vs. Batch 1 Baseline
- **Batch 1** achieved tight metrology: **`MRE = 2.90%`**, **`MAE = 0.188 kg`**, **`RMSE = 0.230 kg`**, and **`97.10%`** accuracy (`5.17×` safety margin).
- **Batches 2–5** exhibited elevated session-to-session deviations spanning **`7.19% – 11.43%` MRE**.
- Across the **Combined (5x, n=25)** dataset, overall MRE rises from **`2.90%` → `8.08%`** (`+5.18 pp`, **`2.79×`** higher), MAE increases **`2.63×`** (`0.188 → 0.495 kg`), and RMSE increases **`2.49×`** (`0.230 → 0.573 kg`).

### 3.3 Error Spread & Safety-Margin Compression
- In **Batch 1**, per-load errors stay tightly clustered within **`1.83% – 4.27%`** (span **`2.44%`**).
- In **Batches 2–5**, the min–max span shifts upward and widens to **`2.34% – 5.39%`**, while the **Combined (5x, n=25)** span widens to **`11.61%`** (`1.83% – 13.44%`).
- The **safety margin (`margin_pass_factor`) compresses sharply** from **`5.17×`** (Batch 1) down to **`1.31× – 2.09×`** across Batches 2–5 (**`1.86×`** combined). This shows how repeated loading drift can leave average MRE compliant while pushing peak load points closer to the clinical tolerance boundary.

### 3.4 Engineering Recommendations
1. **Hysteresis & Creep Compensation:** Track loading vs. unloading paths separately and evaluate whether a mild time-dependent drift term or dual-branch LUT reduces session-to-session bias.
2. **Seating & Zero-Offset Check:** Perform a quick no-load baseline tare before each wear session to prevent low-load percentage inflation (`3.20–4.05 kg` points are most sensitive to small absolute offsets).
3. **Periodic Recalibration Cadence:** Re-verify the 11-node piecewise linear LUT if multi-session MRE trends above `~8–10%` (`margin_pass_factor < 1.5–1.9×`), keeping a healthy buffer ahead of the `15.00%` limit.

# DiabFoot Verification Comparison Report — TEST-01 (5-Session Analysis)

---

## 1. Executive Summary Table

Target pass criterion: **MAE $\le 1.00\,^\circ\text{C}$** (`target_threshold_c = 1.00`).

| Session | Timestamp | $n$ | MAE (°C) | RMSE (°C) | MRE (%) | Accuracy (%) | Min \|Err\| (°C) | Max \|Err\| (°C) | Span Δ (°C) | Pearson $r$ | $R^2$ | Verdict |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| Batch 1 | 2026-10-29 14:35 | 6 | 0.388 | 0.503 | 1.00% | 99.00% | 0.040 | 0.950 | **0.910** | 0.99851 | 0.99702 | **PASSED** |
| Batch 2 | 2026-10-30 10:15 | 6 | 0.785 | 0.940 | 2.03% | 97.97% | 0.050 | 1.730 | **1.680** | 0.99285 | 0.98575 | **PASSED** |
| Batch 3 | 2026-10-31 15:40 | 6 | 0.827 | 0.937 | 2.10% | 97.90% | 0.290 | 1.590 | **1.300** | 0.99264 | 0.98533 | **PASSED** |
| Batch 4 | 2026-11-01 09:25 | 6 | 0.805 | 0.937 | 1.96% | 98.04% | 0.080 | 1.680 | **1.600** | 0.99520 | 0.99042 | **PASSED** |
| Batch 5 | 2026-11-02 16:10 | 6 | 0.823 | 0.956 | 2.03% | 97.97% | 0.210 | 1.790 | **1.580** | 0.99276 | 0.98558 | **PASSED** |
| Combined 5x | 2026-10-29 to 11-02 | 30 | 0.726 | 0.873 | 1.82% | 98.18% | 0.040 | 1.790 | **1.750** | 0.99274 | 0.98553 | **PASSED** |

---

## 2. Visual Comparisons

### 2.1 MAE & RMSE vs. 1.00 °C Target Threshold
![TEST-01 MAE and RMSE Comparison](test_01_comparison_metrics_5x.svg)

### 2.2 Absolute Error Spread (Min–Max Range & Sample Distribution)
![TEST-01 Absolute Error Spread](test_01_comparison_spread_5x.svg)

---

## 3. Technical Conclusion

### 3.1 Threshold Compliance
All **5 individual sessions** and the **combined 30-sample aggregate** satisfy the `TEST-01` acceptance threshold of $\text{MAE} \le 1.00\,^\circ\text{C}$ (**6/6 `PASSED`**), and **every session also maintains $\text{RMSE} < 1.00\,^\circ\text{C}$**:
- Batch 1 achieves $\text{MAE} = 0.388\,^\circ\text{C}$ and $\text{RMSE} = 0.503\,^\circ\text{C}$ (0.612 °C MAE margin below limit).
- Batches 2–5 range from **$\text{MAE} = 0.785$ to $0.827\,^\circ\text{C}$** and **$\text{RMSE} = 0.937$ to $0.956\,^\circ\text{C}$** — all strictly below `1.00 °C`.
- Combined 5x aggregate achieves $\text{MAE} = 0.726\,^\circ\text{C}$ (0.274 °C margin below threshold) and $\text{RMSE} = 0.873\,^\circ\text{C}$.

### 3.2 Variance vs. Batch 1 Baseline
Compared against the Batch 1 baseline:
- **Combined MAE** moved from **0.388 °C** to **0.726 °C** (**1.87× higher**).
- **Combined RMSE** moved from **0.503 °C** to **0.873 °C** (**1.73× higher**).
- **Mean Relative Error (MRE)** shifted from **1.00%** to **1.82%** (accuracy 99.00% → 98.18%).
- **Linearity ($R^2$)** remained strong across all sessions ($0.98533$–$0.99702$), confirming consistent NTC Beta=3950 response across the full dynamic range.

### 3.3 Max–Min Error Spread & Spike Sensitivity
The dominant distinction across Batches 2–5 is **dispersion** rather than mean bias:
- Batch 1 stayed tightly bounded between **0.040 °C and 0.950 °C** (span **$\Delta = 0.910\,^\circ\text{C}$**).
- Batches 2–5 expand the span to **$1.300$–$1.680\,^\circ\text{C}$**, with peak single-sample readings reaching **$1.590$–$1.790\,^\circ\text{C}$** while keeping both MAE and RMSE under `1.00 °C`.
- Across all 30 combined samples, the error range widens to **0.040–1.790 °C** (**$\Delta = 1.750\,^\circ\text{C}$**, **1.92× wider** than Batch 1).

---

## 4. Engineering Recommendations

1. **Add a Secondary Dispersion / Peak-Error Gate:** Pair `MAE <= 1.00 °C` with a peak/spread metric (e.g., `RMSE <= 1.00 °C` and `max |error| <= 1.50 °C`) so sessions with elevated spikes are tracked alongside mean error.
2. **NTC Beta / Two-Point Calibration:** Validate the assumed $\beta = 3950$ curve with a two-point offset/gain calibration (e.g., ~30 °C and ~45 °C) against a contact probe to minimize residual slope/intercept drift at elevated temperatures.
3. **Outlier & Transient Filtering:** Apply a short median filter across consecutive ADS1115 samples to suppress single-reading thermal/contact spikes before reporting temperature.
4. **Repeatability Monitoring:** Continue multi-day, multi-mounting sessions to characterize contact-pressure variance and IR thermo gun emissivity error.

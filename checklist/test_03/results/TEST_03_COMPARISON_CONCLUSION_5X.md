# TEST-03: FSR Repeatability & CV% — 5-Session Comparison & Conclusion

## 1. Executive Summary Table

Reference load: **`2.15 kg` (`477.3 kPa`)** · Conversion: **`222.0 kPa/kg`** · Pass threshold: **`Sample CV <= 10.00%`**

| Session | Timestamp | n | Mean (kg) | SD Sample (kg) | SD Pop (kg) | CV Sample | CV Pop | Pass Margin | Min (kg) | Max (kg) | Max–Min Span (kg) | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Batch 1 | 2026-10-29 15:20 | 5 | 2.1300 | 0.1292 | 0.1156 | 6.07% | 5.43% | 1.65x | 1.98 | 2.30 | 0.32 | **PASSED** |
| Batch 2 | 2026-10-29 17:15 | 5 | 2.2440 | 0.2103 | 0.1881 | 9.37% | 8.38% | 1.07x | 1.94 | 2.44 | 0.50 | **PASSED** |
| Batch 3 | 2026-10-30 09:30 | 5 | 2.1920 | 0.2005 | 0.1794 | 9.15% | 8.18% | 1.09x | 1.92 | 2.43 | 0.51 | **PASSED** |
| Batch 4 | 2026-10-30 14:45 | 5 | 2.3200 | 0.2083 | 0.1863 | 8.98% | 8.03% | 1.11x | 1.96 | 2.46 | 0.50 | **PASSED** |
| Batch 5 | 2026-10-31 10:10 | 5 | 2.0380 | 0.1949 | 0.1743 | 9.56% | 8.55% | 1.05x | 1.84 | 2.29 | 0.45 | **PASSED** |
| Combined 5x | 2026-10-29 to 10-31 | 25 | 2.1848 | 0.2002 | 0.1962 | 9.16% | 8.98% | 1.09x | 1.84 | 2.46 | 0.62 | **PASSED** |

## 2. Visual Comparisons

### 2.1 Coefficient of Variation (CV%) vs. 10.00% Limit

![TEST-03 CV% Comparison Chart](./test_03_comparison_metrics_5x.svg)

*Direct file links:* [SVG](./test_03_comparison_metrics_5x.svg) · [PNG](./test_03_comparison_metrics_5x.png)

### 2.2 Measured Weight Spread (Min–Max Range & Individual Trials)

![TEST-03 Weight Spread Chart](./test_03_comparison_spread_5x.svg)

*Direct file links:* [SVG](./test_03_comparison_spread_5x.svg) · [PNG](./test_03_comparison_spread_5x.png)

## 3. Technical Conclusion

1. **Threshold Compliance (All Sessions `PASSED`):**
   Every session—Batch 1 (`6.07%`), Batches 2–5 (`8.98%–9.56%`), and Combined (5x, n=25) (`9.16%`)—remains strictly within the **`10.00%` target CV limit**.

2. **Dispersion Increase & Pass-Margin Compression:**
   Compared against Batch 1, later sessions show higher sample standard deviation, rising from **`0.1292 kg`** to **`0.1949–0.2103 kg`** (combined **`0.2002 kg`**, +54.9%). Consequently, the pass margin (`10.00% / CV_sample`) compresses from **`1.65x`** to **`1.05x–1.11x`** (combined **`1.09x`**). While still passing, a margin near `1.05x–1.11x` leaves limited headroom against temperature drift, placement variance, or foot-loading asymmetry.

3. **Wider Max–Min Weight Spread:**
   The peak-to-peak spread expands from **`0.32 kg`** (`1.98–2.30 kg`) in Batch 1 to **`0.45–0.51 kg`** in Batches 2–5, reaching **`0.62 kg`** (`1.84–2.46 kg`) across all 25 pooled readings. Tracking only `PASSED/FAILED` on CV% can mask nearly double the peak-to-peak scatter.

4. **Mean Bias Across Sessions:**
   Session means fluctuate around the `2.15 kg` reference load (from `2.0380 kg` in Batch 5 to `2.3200 kg` in Batch 4, pooled mean `2.1848 kg` / `485.03 kPa`). Because each session is evaluated independently, batch-to-batch offset should be tracked longitudinally across test dates to detect slow calibration drift.

## 4. Engineering Recommendations

- **Mechanical Fixture Repeatability:** Enforce a centered load-application puck or alignment jig during bench testing to minimize off-axis loading scatter across trials and sessions.
- **FSR Creep & Settling Time:** Standardize dwell time after weight placement (e.g., wait a fixed settling window before sampling) to reduce piezoresistive creep hysteresis between consecutive trials.
- **Multi-Trial Averaging & Outlier Monitoring:** Report both CV% and **max–min span** in automated test summaries; consider flagging any session with `CV > 8.0%` or `margin < 1.25x` as a *marginal pass* warranting recalibration.
- **Longitudinal Monitoring:** Continue logging multi-day bench acquisitions using the identical CSV schema so drift and repeatability trends can be tracked over time.

---
*Generated deterministically by pure-std Rust (`checklist/test_03/scripts/gen_comparison_report.rs`).*

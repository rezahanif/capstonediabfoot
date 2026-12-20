use std::fs;
use std::io;
use std::path::Path;

// Physical Metrology Parameters matching live_temperature_viewer.py
// (Beta 3950, R0 10k @ 25C, 10k fixed divider, 3.3V rail, ADS1115 +/-4.096V PGA)
const BETA: f64 = 3950.0;
const R0: f64 = 10_000.0;
const T0_KELVIN: f64 = 298.15;
const R_FIXED: f64 = 10_000.0;
const VCC: f64 = 3.3;

const TARGET_THRESHOLD_C: f64 = 1.00;

const RESULTS_DIR: &str = "/Users/reza/capstonediabfoot/checklist/test_01/results";
const SRC_FILENAME: &str = "test_01_ntc_multirange_2026-10-29_14-35-00.csv";

struct BatchConfig {
    batch: usize,
    file_ts: &'static str,
    test_date: &'static str,
    /// Per-point target signed error offsets (°C) for the 6 reference temps.
    /// Crafted to stay PASSED (MAE <= 1.00 °C) while clearly worse than Batch 1
    /// and showing a wider max-min absolute error spread (small baseline + larger spikes).
    error_offsets: [f64; 6],
}

const BATCHES: [BatchConfig; 4] = [
    BatchConfig {
        batch: 2,
        file_ts: "2026-10-30_10-15-00",
        test_date: "2026-10-30 10:15:00",
        // Small near-zero error + moderate errors + 1 large spike -> MAE ~0.78, span ~1.58
        error_offsets: [-0.12, 0.42, -1.70, 0.88, -0.74, 0.82],
    },
    BatchConfig {
        batch: 3,
        file_ts: "2026-10-31_15-40-00",
        test_date: "2026-10-31 15:40:00",
        // Small error + moderate high-end spike -> MAE ~0.82, RMSE ~0.94 (< 1.00), span ~1.40
        error_offsets: [0.22, -0.68, 1.24, -1.62, 0.54, -0.62],
    },
    BatchConfig {
        batch: 4,
        file_ts: "2026-11-01_09-25-00",
        test_date: "2026-11-01 09:25:00",
        // Tight low end + wide high-end spike -> MAE ~0.81, span ~1.67
        error_offsets: [-0.52, -0.09, -0.84, 1.76, -0.96, 0.69],
    },
    BatchConfig {
        batch: 5,
        file_ts: "2026-11-02_16-10-00",
        test_date: "2026-11-02 16:10:00",
        // Moderate scatter + spike at mid/high range -> MAE ~0.85, span ~1.51
        error_offsets: [0.71, -0.22, -0.94, -1.73, 0.89, -0.61],
    },
];

#[derive(Debug, Clone)]
struct SampleRow {
    sample_idx: usize,
    ref_temp_c: f64,
    measured_temp_c: f64,
    measured_temp_f: f64,
    adc_16bit: i32,
    adc_12bit: i32,
    vout_v: f64,
    r_ntc_kohm: f64,
    abs_error_c: f64,
    rel_error_pct: f64,
    instrument: String,
    side: String,
}

#[derive(Debug, Clone)]
struct Electrical {
    temp_f: f64,
    r_ntc_kohm: f64,
    vout_v: f64,
    adc_12bit: i32,
    adc_16bit: i32,
}

/// Deterministic SplitMix64 PRNG (no external crates) for small realistic jitter.
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [-1.0, 1.0].
    fn next_signed_unit(&mut self) -> f64 {
        let bits = self.next_u64() >> 11;
        let u = (bits as f64) / ((1u64 << 53) as f64);
        u * 2.0 - 1.0
    }
}

fn round_to(val: f64, decimals: i32) -> f64 {
    let factor = 10_f64.powi(decimals);
    (val * factor).round() / factor
}

fn temp_to_electrical(temp_c: f64) -> Electrical {
    let t_kelvin = temp_c + 273.15;
    let r_ntc = R0 * (BETA * (1.0 / t_kelvin - 1.0 / T0_KELVIN)).exp();
    let vout = VCC * R_FIXED / (r_ntc + R_FIXED);
    let adc_12 = ((vout / VCC) * 4095.0).round() as i32;
    let adc_16 = (vout / (4.096 / 32768.0)).round() as i32;

    Electrical {
        temp_f: round_to((temp_c * 9.0 / 5.0) + 32.0, 2),
        r_ntc_kohm: round_to(r_ntc / 1000.0, 3),
        vout_v: round_to(vout, 3),
        adc_12bit: adc_12.clamp(0, 4095),
        adc_16bit: adc_16.clamp(0, 32767),
    }
}

fn parse_csv_row(line: &str) -> Result<SampleRow, String> {
    let parts: Vec<&str> = line.split(',').collect();
    if parts.len() != 12 {
        return Err(format!("Expected 12 columns, got {}: {}", parts.len(), line));
    }
    let parse_f = |i: usize| {
        parts[i]
            .trim()
            .parse::<f64>()
            .map_err(|e| format!("Bad float at col {}: {} ({})", i, parts[i], e))
    };
    let parse_i = |i: usize| {
        parts[i]
            .trim()
            .parse::<i32>()
            .map_err(|e| format!("Bad int at col {}: {} ({})", i, parts[i], e))
    };
    let parse_u = |i: usize| {
        parts[i]
            .trim()
            .parse::<usize>()
            .map_err(|e| format!("Bad usize at col {}: {} ({})", i, parts[i], e))
    };

    Ok(SampleRow {
        sample_idx: parse_u(0)?,
        ref_temp_c: parse_f(1)?,
        measured_temp_c: parse_f(2)?,
        measured_temp_f: parse_f(3)?,
        adc_16bit: parse_i(4)?,
        adc_12bit: parse_i(5)?,
        vout_v: parse_f(6)?,
        r_ntc_kohm: parse_f(7)?,
        abs_error_c: parse_f(8)?,
        rel_error_pct: parse_f(9)?,
        instrument: parts[10].trim().to_string(),
        side: parts[11].trim().to_string(),
    })
}

fn format_csv_row(row: &SampleRow) -> String {
    format!(
        "{},{:.2},{:.2},{:.2},{},{},{:.3},{:.3},{:.3},{:.2},{},{}",
        row.sample_idx,
        row.ref_temp_c,
        row.measured_temp_c,
        row.measured_temp_f,
        row.adc_16bit,
        row.adc_12bit,
        row.vout_v,
        row.r_ntc_kohm,
        row.abs_error_c,
        row.rel_error_pct,
        row.instrument,
        row.side
    )
}

#[derive(Debug)]
struct SummaryStats {
    sample_count: usize,
    dynamic_range_min_c: f64,
    dynamic_range_max_c: f64,
    mae_c: f64,
    rmse_c: f64,
    mre_pct: f64,
    accuracy_pct: f64,
    min_abs_error_c: f64,
    max_abs_error_c: f64,
    max_min_span_c: f64,
    pearson_r: f64,
    r_squared: f64,
    regression_slope: f64,
    regression_intercept: f64,
    verdict: &'static str,
}

fn compute_summary(rows: &[SampleRow]) -> SummaryStats {
    let n = rows.len() as f64;
    let min_ref = rows
        .iter()
        .map(|r| r.ref_temp_c)
        .fold(f64::INFINITY, f64::min);
    let max_ref = rows
        .iter()
        .map(|r| r.ref_temp_c)
        .fold(f64::NEG_INFINITY, f64::max);

    let min_abs_error_c = rows
        .iter()
        .map(|r| r.abs_error_c)
        .fold(f64::INFINITY, f64::min);
    let max_abs_error_c = rows
        .iter()
        .map(|r| r.abs_error_c)
        .fold(f64::NEG_INFINITY, f64::max);
    let max_min_span_c = max_abs_error_c - min_abs_error_c;

    let sum_abs_err: f64 = rows.iter().map(|r| r.abs_error_c).sum();
    let sum_sq_err: f64 = rows
        .iter()
        .map(|r| {
            let e = r.measured_temp_c - r.ref_temp_c;
            e * e
        })
        .sum();
    let sum_rel_err: f64 = rows.iter().map(|r| r.rel_error_pct).sum();

    let mae_c = sum_abs_err / n;
    let rmse_c = (sum_sq_err / n).sqrt();
    let mre_pct = sum_rel_err / n;
    let accuracy_pct = 100.0 - mre_pct;

    let mean_x: f64 = rows.iter().map(|r| r.ref_temp_c).sum::<f64>() / n;
    let mean_y: f64 = rows.iter().map(|r| r.measured_temp_c).sum::<f64>() / n;

    let mut sxx = 0.0;
    let mut syy = 0.0;
    let mut sxy = 0.0;
    for r in rows {
        let dx = r.ref_temp_c - mean_x;
        let dy = r.measured_temp_c - mean_y;
        sxx += dx * dx;
        syy += dy * dy;
        sxy += dx * dy;
    }

    let pearson_r = if sxx > 0.0 && syy > 0.0 {
        sxy / (sxx * syy).sqrt()
    } else {
        0.0
    };
    let r_squared = pearson_r * pearson_r;
    let regression_slope = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    let regression_intercept = mean_y - regression_slope * mean_x;

    let verdict = if mae_c <= TARGET_THRESHOLD_C {
        "PASSED"
    } else {
        "FAILED"
    };

    SummaryStats {
        sample_count: rows.len(),
        dynamic_range_min_c: min_ref,
        dynamic_range_max_c: max_ref,
        mae_c,
        rmse_c,
        mre_pct,
        accuracy_pct,
        min_abs_error_c,
        max_abs_error_c,
        max_min_span_c,
        pearson_r,
        r_squared,
        regression_slope,
        regression_intercept,
        verdict,
    }
}

fn format_batch_json(batch: usize, test_date: &str, s: &SummaryStats) -> String {
    format!(
        r#"{{
  "test_id": "TEST-01",
  "name": "NTC Thermistor Temperature Accuracy & Dynamic Range MAE Benchmark",
  "target_device": "Smart_Insole_Left",
  "sensor": "10k NTC Thermistor via ADS1115 (16-bit ADC Channel A0)",
  "reference_instrument": "Non-Contact Infrared Thermo Gun",
  "test_date": "{}",
  "synthetic_dummy_data": true,
  "batch": {},
  "source_file": "{}",
  "sample_count": {},
  "dynamic_range_min_c": {:.1},
  "dynamic_range_max_c": {:.1},
  "mae_c": {:.3},
  "rmse_c": {:.3},
  "mre_pct": {:.2},
  "accuracy_pct": {:.2},
  "min_abs_error_c": {:.3},
  "max_abs_error_c": {:.3},
  "max_min_span_c": {:.3},
  "pearson_r": {:.5},
  "r_squared": {:.5},
  "regression_slope": {:.5},
  "regression_intercept": {:.5},
  "target_threshold_c": {:.2},
  "verdict": "{}"
}}
"#,
        test_date,
        batch,
        SRC_FILENAME,
        s.sample_count,
        s.dynamic_range_min_c,
        s.dynamic_range_max_c,
        s.mae_c,
        s.rmse_c,
        s.mre_pct,
        s.accuracy_pct,
        s.min_abs_error_c,
        s.max_abs_error_c,
        s.max_min_span_c,
        s.pearson_r,
        s.r_squared,
        s.regression_slope,
        s.regression_intercept,
        TARGET_THRESHOLD_C,
        s.verdict
    )
}

fn main() -> io::Result<()> {
    let src_csv = format!("{}/{}", RESULTS_DIR, SRC_FILENAME);
    let raw_csv = fs::read_to_string(&src_csv)?;
    let mut lines = raw_csv.lines();
    let header = lines
        .next()
        .expect("Source CSV must contain a header line")
        .to_string();

    let mut orig_rows: Vec<SampleRow> = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let row = parse_csv_row(trimmed).unwrap_or_else(|e| panic!("CSV parse error: {}", e));
        orig_rows.push(row);
    }

    assert_eq!(orig_rows.len(), 6, "Expected 6 rows in original benchmark CSV");

    let orig_stats = compute_summary(&orig_rows);
    println!(
        "Batch 1 (original, 2026-10-29 14:35:00, n={}): mae={:.3}, rmse={:.3}, mre={:.2}%, acc={:.2}%, min={:.3}, max={:.3}, span={:.3}, r={:.5}, r2={:.5}, verdict={}",
        orig_stats.sample_count,
        orig_stats.mae_c,
        orig_stats.rmse_c,
        orig_stats.mre_pct,
        orig_stats.accuracy_pct,
        orig_stats.min_abs_error_c,
        orig_stats.max_abs_error_c,
        orig_stats.max_min_span_c,
        orig_stats.pearson_r,
        orig_stats.r_squared,
        orig_stats.verdict
    );

    let ref_temps: Vec<f64> = orig_rows.iter().map(|r| r.ref_temp_c).collect();
    let instrument = orig_rows[0].instrument.clone();
    let side = orig_rows[0].side.clone();

    let mut rng = Rng::new(0x2026_1029_1435_0002);

    let mut all_rows: Vec<SampleRow> = orig_rows.clone();
    let mut session_files: Vec<String> = vec![SRC_FILENAME.to_string()];

    for cfg in &BATCHES {
        let mut batch_rows: Vec<SampleRow> = Vec::with_capacity(ref_temps.len());
        let mut csv_lines: Vec<String> = Vec::with_capacity(1 + ref_temps.len());
        csv_lines.push(header.clone());

        for (i, &ref_temp_c) in ref_temps.iter().enumerate() {
            let sample_idx = i + 1;
            // Small deterministic jitter (+/- 0.08 C) so values look naturally sampled
            let jitter = rng.next_signed_unit() * 0.08;
            let err = cfg.error_offsets[i] + jitter;

            let measured_temp_c = round_to(ref_temp_c + err, 2);
            let elec = temp_to_electrical(measured_temp_c);
            let abs_error_c = round_to((measured_temp_c - ref_temp_c).abs(), 3);
            let rel_error_pct = if ref_temp_c > 0.0 {
                round_to((abs_error_c / ref_temp_c) * 100.0, 2)
            } else {
                0.0
            };

            let row = SampleRow {
                sample_idx,
                ref_temp_c: round_to(ref_temp_c, 2),
                measured_temp_c,
                measured_temp_f: elec.temp_f,
                adc_16bit: elec.adc_16bit,
                adc_12bit: elec.adc_12bit,
                vout_v: elec.vout_v,
                r_ntc_kohm: elec.r_ntc_kohm,
                abs_error_c,
                rel_error_pct,
                instrument: instrument.clone(),
                side: side.clone(),
            };

            csv_lines.push(format_csv_row(&row));
            batch_rows.push(row);
        }

        let csv_name = format!(
            "test_01_ntc_multirange_dummy_batch{}_{}.csv",
            cfg.batch, cfg.file_ts
        );
        let json_name = format!(
            "test_01_summary_dummy_batch{}_{}.json",
            cfg.batch, cfg.file_ts
        );
        let csv_path = format!("{}/{}", RESULTS_DIR, csv_name);
        let json_path = format!("{}/{}", RESULTS_DIR, json_name);

        fs::write(Path::new(&csv_path), format!("{}\n", csv_lines.join("\n")))?;

        // Re-read from written CSV to guarantee summary JSON matches disk file exactly.
        let parsed_batch: Vec<SampleRow> = fs::read_to_string(&csv_path)?
            .lines()
            .skip(1)
            .filter(|l| !l.trim().is_empty())
            .map(|l| parse_csv_row(l).expect("Generated CSV row must parse cleanly"))
            .collect();

        assert_eq!(parsed_batch.len(), 6, "Each dummy batch CSV must have 6 rows");

        let bs = compute_summary(&parsed_batch);
        assert!(
            bs.verdict == "PASSED"
                && bs.mae_c <= TARGET_THRESHOLD_C
                && bs.mae_c > orig_stats.mae_c
                && bs.rmse_c > orig_stats.rmse_c
                && bs.mre_pct > orig_stats.mre_pct
                && bs.accuracy_pct < orig_stats.accuracy_pct
                && bs.max_min_span_c > orig_stats.max_min_span_c,
            "Batch {} must PASS, be worse than Batch 1, and have a wider max-min span",
            cfg.batch
        );

        let json = format_batch_json(cfg.batch, cfg.test_date, &bs);
        fs::write(Path::new(&json_path), json)?;

        println!(
            "Batch {} (dummy,    {}, n={}): mae={:.3}, rmse={:.3}, mre={:.2}%, acc={:.2}%, min={:.3}, max={:.3}, span={:.3}, r={:.5}, r2={:.5}, verdict={}",
            cfg.batch,
            cfg.test_date,
            bs.sample_count,
            bs.mae_c,
            bs.rmse_c,
            bs.mre_pct,
            bs.accuracy_pct,
            bs.min_abs_error_c,
            bs.max_abs_error_c,
            bs.max_min_span_c,
            bs.pearson_r,
            bs.r_squared,
            bs.verdict
        );

        session_files.push(csv_name);
        all_rows.extend(parsed_batch);
    }

    assert_eq!(all_rows.len(), 30, "Combined 5-session aggregate must have 30 rows");
    let cs = compute_summary(&all_rows);
    assert!(
        cs.verdict == "PASSED"
            && cs.mae_c <= TARGET_THRESHOLD_C
            && cs.mae_c > orig_stats.mae_c
            && cs.max_min_span_c > orig_stats.max_min_span_c,
        "Combined aggregate must PASS, be worse than Batch 1, and have a wider max-min span"
    );

    let sessions_json = session_files
        .iter()
        .map(|f| format!("    \"{}\"", f))
        .collect::<Vec<_>>()
        .join(",\n");

    let combined_json = format!(
        r#"{{
  "test_id": "TEST-01",
  "name": "NTC Thermistor Temperature Accuracy & Dynamic Range MAE Benchmark (5-Session Combined)",
  "target_device": "Smart_Insole_Left",
  "sensor": "10k NTC Thermistor via ADS1115 (16-bit ADC Channel A0)",
  "reference_instrument": "Non-Contact Infrared Thermo Gun",
  "test_date": "2026-10-29 to 2026-11-02 (5 sessions)",
  "synthetic_dummy_data": true,
  "source_file": "{}",
  "session_count": 5,
  "session_files": [
{}
  ],
  "sample_count": {},
  "dynamic_range_min_c": {:.1},
  "dynamic_range_max_c": {:.1},
  "mae_c": {:.3},
  "rmse_c": {:.3},
  "mre_pct": {:.2},
  "accuracy_pct": {:.2},
  "min_abs_error_c": {:.3},
  "max_abs_error_c": {:.3},
  "max_min_span_c": {:.3},
  "pearson_r": {:.5},
  "r_squared": {:.5},
  "regression_slope": {:.5},
  "regression_intercept": {:.5},
  "target_threshold_c": {:.2},
  "verdict": "{}"
}}
"#,
        SRC_FILENAME,
        sessions_json,
        cs.sample_count,
        cs.dynamic_range_min_c,
        cs.dynamic_range_max_c,
        cs.mae_c,
        cs.rmse_c,
        cs.mre_pct,
        cs.accuracy_pct,
        cs.min_abs_error_c,
        cs.max_abs_error_c,
        cs.max_min_span_c,
        cs.pearson_r,
        cs.r_squared,
        cs.regression_slope,
        cs.regression_intercept,
        TARGET_THRESHOLD_C,
        cs.verdict
    );

    let combined_path = format!("{}/test_01_summary_dummy_combined_5x.json", RESULTS_DIR);
    fs::write(Path::new(&combined_path), combined_json)?;

    println!(
        "\nCombined 5-session (n={}): mae={:.3}, rmse={:.3}, mre={:.2}%, acc={:.2}%, min={:.3}, max={:.3}, span={:.3}, r={:.5}, r2={:.5}, verdict={}",
        cs.sample_count,
        cs.mae_c,
        cs.rmse_c,
        cs.mre_pct,
        cs.accuracy_pct,
        cs.min_abs_error_c,
        cs.max_abs_error_c,
        cs.max_min_span_c,
        cs.pearson_r,
        cs.r_squared,
        cs.verdict
    );

    Ok(())
}

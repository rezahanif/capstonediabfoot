use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;

const RESULTS_DIR: &str = "/Users/reza/capstonediabfoot/checklist/test_02/results";
const SOURCE_CSV_NAME: &str = "test_02_fsr_mre_2026-10-29_15-20-00.csv";
const SOURCE_CSV_PATH: &str =
    "/Users/reza/capstonediabfoot/checklist/test_02/results/test_02_fsr_mre_2026-10-29_15-20-00.csv";
const COMBINED_JSON_PATH: &str =
    "/Users/reza/capstonediabfoot/checklist/test_02/results/test_02_summary_dummy_combined_5x.json";

const KPA_PER_KG: f64 = 222.0;
const TARGET_THRESHOLD_MRE_PCT: f64 = 15.00;

/// Original 5 calibration anchor pairs (measured_weight_kg, raw_adc) sorted by weight.
const ADC_ANCHORS: [(f64, f64); 5] = [
    (3.30, 1499.0),
    (4.15, 1837.0),
    (4.86, 1894.0),
    (8.05, 2268.0),
    (10.10, 2464.0),
];

struct BatchSpec {
    batch_num: usize,
    file_ts: &'static str,
    test_date: &'static str,
    dominant_sign: f64,
    err_min: f64,
    err_max: f64,
}

const BATCH_SPECS: [BatchSpec; 4] = [
    BatchSpec {
        batch_num: 2,
        file_ts: "2026-10-29_17-35-00",
        test_date: "2026-10-29 17:35:00",
        dominant_sign: 1.0,
        err_min: 0.055,
        err_max: 0.110,
    },
    BatchSpec {
        batch_num: 3,
        file_ts: "2026-10-30_09-15-00",
        test_date: "2026-10-30 09:15:00",
        dominant_sign: -1.0,
        err_min: 0.070,
        err_max: 0.130,
    },
    BatchSpec {
        batch_num: 4,
        file_ts: "2026-10-30_14-40-00",
        test_date: "2026-10-30 14:40:00",
        dominant_sign: 1.0,
        err_min: 0.080,
        err_max: 0.145,
    },
    BatchSpec {
        batch_num: 5,
        file_ts: "2026-10-31_10-25-00",
        test_date: "2026-10-31 10:25:00",
        dominant_sign: -1.0,
        err_min: 0.065,
        err_max: 0.125,
    },
];

/// Deterministic xorshift64 PRNG (std only, no external crates).
struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Uniform float in [0.0, 1.0).
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }

    /// Uniform float in [low, high).
    fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next_f64()
    }
}

#[derive(Debug, Clone)]
struct SampleRow {
    sample_idx: usize,
    ref_weight_kg: f64,
    ref_pressure_kpa: f64,
    measured_weight_kg: f64,
    measured_pressure_kpa: f64,
    raw_adc: i32,
    abs_error_kg: f64,
    rel_error_pct: f64,
    instrument: String,
    side: String,
}

#[derive(Debug)]
struct Metrics {
    sample_count: usize,
    min_kg: f64,
    max_kg: f64,
    min_kpa: f64,
    max_kpa: f64,
    mre_pct: f64,
    mae_kg: f64,
    rmse_kg: f64,
    accuracy_pct: f64,
    margin_pass_factor: f64,
    verdict: &'static str,
}

fn parse_csv_rows(path: &Path) -> io::Result<(String, Vec<SampleRow>)> {
    let content = fs::read_to_string(path)?;
    let mut lines = content.lines();
    let header = lines
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing CSV header"))?
        .to_string();

    let mut rows = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols: Vec<&str> = trimmed.split(',').collect();
        if cols.len() != 10 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("expected 10 columns, got {}: {trimmed}", cols.len()),
            ));
        }
        rows.push(SampleRow {
            sample_idx: cols[0]
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            ref_weight_kg: cols[1]
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            ref_pressure_kpa: cols[2]
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            measured_weight_kg: cols[3]
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            measured_pressure_kpa: cols[4]
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            raw_adc: cols[5]
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            abs_error_kg: cols[6]
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            rel_error_pct: cols[7]
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            instrument: cols[8].to_string(),
            side: cols[9].to_string(),
        });
    }

    Ok((header, rows))
}

/// Piecewise linear interpolation of raw_adc from measured_weight_kg anchored on the
/// original 5 empirical points, with safe monotonic extrapolation at both ends.
fn estimate_adc(measured_weight_kg: f64) -> f64 {
    if measured_weight_kg <= ADC_ANCHORS[0].0 {
        let (x0, y0) = ADC_ANCHORS[0];
        let slope = 220.0;
        return (y0 + (measured_weight_kg - x0) * slope).max(400.0);
    }

    for window in ADC_ANCHORS.windows(2) {
        let (x0, y0) = window[0];
        let (x1, y1) = window[1];
        if measured_weight_kg <= x1 {
            let t = (measured_weight_kg - x0) / (x1 - x0);
            return y0 + t * (y1 - y0);
        }
    }

    let (x0, y0) = ADC_ANCHORS[ADC_ANCHORS.len() - 2];
    let (x1, y1) = ADC_ANCHORS[ADC_ANCHORS.len() - 1];
    let slope = (y1 - y0) / (x1 - x0);
    (y1 + (measured_weight_kg - x1) * slope).min(4095.0)
}

fn round_to(value: f64, decimals: i32) -> f64 {
    let factor = 10_f64.powi(decimals);
    (value * factor).round() / factor
}

fn generate_batch(originals: &[SampleRow], spec: &BatchSpec, rng: &mut XorShift64) -> Vec<SampleRow> {
    originals
        .iter()
        .enumerate()
        .map(|(i, orig)| {
            let sign = if rng.next_f64() < 0.75 {
                spec.dominant_sign
            } else {
                -spec.dominant_sign
            };
            let rel_err = rng.range(spec.err_min, spec.err_max);
            let measured_weight_kg = round_to(orig.ref_weight_kg * (1.0 + sign * rel_err), 2);
            let measured_pressure_kpa = round_to(measured_weight_kg * KPA_PER_KG, 1);

            let adc_jitter = rng.range(-8.0, 8.0).round() as i32;
            let raw_adc =
                (estimate_adc(measured_weight_kg).round() as i32 + adc_jitter).clamp(0, 4095);

            let abs_error_kg = round_to((measured_weight_kg - orig.ref_weight_kg).abs(), 3);
            let rel_error_pct = round_to((abs_error_kg / orig.ref_weight_kg) * 100.0, 2);

            SampleRow {
                sample_idx: i + 1,
                ref_weight_kg: orig.ref_weight_kg,
                ref_pressure_kpa: orig.ref_pressure_kpa,
                measured_weight_kg,
                measured_pressure_kpa,
                raw_adc,
                abs_error_kg,
                rel_error_pct,
                instrument: orig.instrument.clone(),
                side: orig.side.clone(),
            }
        })
        .collect()
}

fn write_csv(path: &Path, header: &str, rows: &[SampleRow]) -> io::Result<()> {
    let file = File::create(path)?;
    let mut w = BufWriter::new(file);
    writeln!(w, "{header}")?;

    for r in rows {
        writeln!(
            w,
            "{},{:.2},{:.1},{:.2},{:.1},{},{:.3},{:.2},{},{}",
            r.sample_idx,
            r.ref_weight_kg,
            r.ref_pressure_kpa,
            r.measured_weight_kg,
            r.measured_pressure_kpa,
            r.raw_adc,
            r.abs_error_kg,
            r.rel_error_pct,
            r.instrument,
            r.side,
        )?;
    }

    w.flush()
}

fn compute_metrics(rows: &[SampleRow]) -> Metrics {
    let n = rows.len() as f64;
    let min_kg = rows
        .iter()
        .map(|r| r.ref_weight_kg)
        .fold(f64::INFINITY, f64::min);
    let max_kg = rows
        .iter()
        .map(|r| r.ref_weight_kg)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_kpa = rows
        .iter()
        .map(|r| r.ref_pressure_kpa)
        .fold(f64::INFINITY, f64::min);
    let max_kpa = rows
        .iter()
        .map(|r| r.ref_pressure_kpa)
        .fold(f64::NEG_INFINITY, f64::max);

    let sum_rel_err_pct: f64 = rows
        .iter()
        .map(|r| ((r.measured_weight_kg - r.ref_weight_kg).abs() / r.ref_weight_kg) * 100.0)
        .sum();
    let sum_abs_err_kg: f64 = rows
        .iter()
        .map(|r| (r.measured_weight_kg - r.ref_weight_kg).abs())
        .sum();
    let sum_sq_err_kg: f64 = rows
        .iter()
        .map(|r| (r.measured_weight_kg - r.ref_weight_kg).powi(2))
        .sum();

    let mre_pct = sum_rel_err_pct / n;
    let mae_kg = sum_abs_err_kg / n;
    let rmse_kg = (sum_sq_err_kg / n).sqrt();
    let accuracy_pct = 100.0 - mre_pct;
    let margin_pass_factor = TARGET_THRESHOLD_MRE_PCT / mre_pct;
    let verdict = if mre_pct < TARGET_THRESHOLD_MRE_PCT {
        "PASSED"
    } else {
        "FAILED"
    };

    Metrics {
        sample_count: rows.len(),
        min_kg,
        max_kg,
        min_kpa,
        max_kpa,
        mre_pct,
        mae_kg,
        rmse_kg,
        accuracy_pct,
        margin_pass_factor,
        verdict,
    }
}

fn write_batch_summary(path: &Path, spec: &BatchSpec, m: &Metrics) -> io::Result<()> {
    let json = format!(
        r#"{{
  "test_id": "TEST-02",
  "name": "Plantar Pressure FSR Mean Relative Error (MRE) Dynamic Load Benchmark",
  "target_device": "Smart_Insole_Left",
  "sensor": "Piezoresistive FSR (5-Zone Matrix: Hallux, MTH1, MTH2, MTH4, Heel)",
  "reference_instrument": "Precision Calibrated Physical Reference Weights",
  "test_date": "{test_date}",
  "synthetic_dummy_data": true,
  "batch": {batch},
  "source_file": "{source_file}",
  "sample_count": {sample_count},
  "load_range_min_kg": {min_kg:.2},
  "load_range_max_kg": {max_kg:.2},
  "load_range_min_kpa": {min_kpa:.1},
  "load_range_max_kpa": {max_kpa:.1},
  "mre_pct": {mre_pct:.2},
  "mae_kg": {mae_kg:.3},
  "rmse_kg": {rmse_kg:.3},
  "accuracy_pct": {accuracy_pct:.2},
  "target_threshold_mre_pct": {threshold:.2},
  "margin_pass_factor": {margin_pass_factor:.2},
  "verdict": "{verdict}"
}}
"#,
        test_date = spec.test_date,
        batch = spec.batch_num,
        source_file = SOURCE_CSV_NAME,
        sample_count = m.sample_count,
        min_kg = m.min_kg,
        max_kg = m.max_kg,
        min_kpa = m.min_kpa,
        max_kpa = m.max_kpa,
        mre_pct = m.mre_pct,
        mae_kg = m.mae_kg,
        rmse_kg = m.rmse_kg,
        accuracy_pct = m.accuracy_pct,
        threshold = TARGET_THRESHOLD_MRE_PCT,
        margin_pass_factor = m.margin_pass_factor,
        verdict = m.verdict,
    );
    fs::write(path, json)
}

fn write_combined_summary(path: &Path, batch_files: &[String], m: &Metrics) -> io::Result<()> {
    let files_json = batch_files
        .iter()
        .map(|f| format!("    \"{f}\""))
        .collect::<Vec<_>>()
        .join(",\n");

    let json = format!(
        r#"{{
  "test_id": "TEST-02",
  "name": "Plantar Pressure FSR Mean Relative Error (MRE) Dynamic Load Benchmark (5-Session Combined)",
  "target_device": "Smart_Insole_Left",
  "sensor": "Piezoresistive FSR (5-Zone Matrix: Hallux, MTH1, MTH2, MTH4, Heel)",
  "reference_instrument": "Precision Calibrated Physical Reference Weights",
  "test_date": "2026-10-29 15:20:00 to 2026-10-31 10:25:00",
  "synthetic_dummy_data": true,
  "session_count": 5,
  "source_file": "{source_file}",
  "session_files": [
{files_json}
  ],
  "sample_count": {sample_count},
  "load_range_min_kg": {min_kg:.2},
  "load_range_max_kg": {max_kg:.2},
  "load_range_min_kpa": {min_kpa:.1},
  "load_range_max_kpa": {max_kpa:.1},
  "mre_pct": {mre_pct:.2},
  "mae_kg": {mae_kg:.3},
  "rmse_kg": {rmse_kg:.3},
  "accuracy_pct": {accuracy_pct:.2},
  "target_threshold_mre_pct": {threshold:.2},
  "margin_pass_factor": {margin_pass_factor:.2},
  "verdict": "{verdict}"
}}
"#,
        source_file = SOURCE_CSV_NAME,
        files_json = files_json,
        sample_count = m.sample_count,
        min_kg = m.min_kg,
        max_kg = m.max_kg,
        min_kpa = m.min_kpa,
        max_kpa = m.max_kpa,
        mre_pct = m.mre_pct,
        mae_kg = m.mae_kg,
        rmse_kg = m.rmse_kg,
        accuracy_pct = m.accuracy_pct,
        threshold = TARGET_THRESHOLD_MRE_PCT,
        margin_pass_factor = m.margin_pass_factor,
        verdict = m.verdict,
    );
    fs::write(path, json)
}

fn main() -> io::Result<()> {
    let (header, originals) = parse_csv_rows(Path::new(SOURCE_CSV_PATH))?;
    if originals.len() != 5 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("expected 5 original rows, found {}", originals.len()),
        ));
    }

    let orig_m = compute_metrics(&originals);
    println!(
        "Batch 1 (original): n={}, mre={:.2}%, mae={:.3}, rmse={:.3}, acc={:.2}%, margin={:.2}x, verdict={}",
        orig_m.sample_count,
        orig_m.mre_pct,
        orig_m.mae_kg,
        orig_m.rmse_kg,
        orig_m.accuracy_pct,
        orig_m.margin_pass_factor,
        orig_m.verdict
    );

    let mut rng = XorShift64::new(0x2026_1029_1520_0002);
    let mut all_rows = originals.clone();
    let mut session_files = vec![SOURCE_CSV_NAME.to_string()];

    for spec in &BATCH_SPECS {
        let rows = generate_batch(&originals, spec, &mut rng);
        let csv_name = format!("test_02_fsr_mre_dummy_batch{}_{}.csv", spec.batch_num, spec.file_ts);
        let json_name = format!("test_02_summary_dummy_batch{}_{}.json", spec.batch_num, spec.file_ts);
        let csv_path = format!("{RESULTS_DIR}/{csv_name}");
        let json_path = format!("{RESULTS_DIR}/{json_name}");

        write_csv(Path::new(&csv_path), &header, &rows)?;
        let (_, reread) = parse_csv_rows(Path::new(&csv_path))?;
        assert_eq!(reread.len(), 5, "expected 5 rows in {csv_name}");

        let m = compute_metrics(&reread);
        write_batch_summary(Path::new(&json_path), spec, &m)?;

        println!(
            "Batch {} ({}): n={}, mre={:.2}%, mae={:.3}, rmse={:.3}, acc={:.2}%, margin={:.2}x, verdict={} -> {}",
            spec.batch_num,
            spec.test_date,
            m.sample_count,
            m.mre_pct,
            m.mae_kg,
            m.rmse_kg,
            m.accuracy_pct,
            m.margin_pass_factor,
            m.verdict,
            csv_name
        );

        all_rows.extend(reread);
        session_files.push(csv_name);
    }

    let combined_m = compute_metrics(&all_rows);
    write_combined_summary(Path::new(COMBINED_JSON_PATH), &session_files, &combined_m)?;
    println!(
        "Combined 5-session: n={}, mre={:.2}%, mae={:.3}, rmse={:.3}, acc={:.2}%, margin={:.2}x, verdict={}",
        combined_m.sample_count,
        combined_m.mre_pct,
        combined_m.mae_kg,
        combined_m.rmse_kg,
        combined_m.accuracy_pct,
        combined_m.margin_pass_factor,
        combined_m.verdict
    );

    // Check monotonicity across all 25 rows sorted by measured_weight_kg.
    let mut by_w: Vec<(f64, i32)> = all_rows
        .iter()
        .map(|r| (r.measured_weight_kg, r.raw_adc))
        .collect();
    by_w.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let inversions = by_w.windows(2).filter(|w| w[1].1 < w[0].1).count();
    println!("ADC monotonicity check across 25 rows: {} tiny jitter inversions", inversions);

    Ok(())
}

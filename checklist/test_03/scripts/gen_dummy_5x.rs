use std::f64::consts::PI;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

const REF_WEIGHT_KG: f64 = 2.15;
const WEIGHT_TO_KPA: f64 = 222.0;
const TARGET_CV_THRESHOLD_PCT: f64 = 10.00;
const SIDE: &str = "Left";
const SOURCE_FILE: &str = "test_03_repeatability_cv_2026-10-29_15-20-00.csv";
const SEED: u64 = 0x2026_1029_1520_0003;

const ORIGINAL_TRIALS_KG: [f64; 5] = [2.10, 2.30, 2.05, 1.98, 2.22];
const ORIGINAL_CV_SAMPLE_PCT: f64 = 6.07;

struct BatchSpec {
    batch: usize,
    file_ts: &'static str,
    date_str: &'static str,
    drift_kg: f64,
    sigma_kg: f64,
}

const DUMMY_BATCHES: [BatchSpec; 4] = [
    BatchSpec {
        batch: 2,
        file_ts: "2026-10-29_17-15-00",
        date_str: "2026-10-29 17:15:00",
        drift_kg: -0.015,
        sigma_kg: 0.19,
    },
    BatchSpec {
        batch: 3,
        file_ts: "2026-10-30_09-30-00",
        date_str: "2026-10-30 09:30:00",
        drift_kg: -0.025,
        sigma_kg: 0.20,
    },
    BatchSpec {
        batch: 4,
        file_ts: "2026-10-30_14-45-00",
        date_str: "2026-10-30 14:45:00",
        drift_kg: -0.030,
        sigma_kg: 0.21,
    },
    BatchSpec {
        batch: 5,
        file_ts: "2026-10-31_10-10-00",
        date_str: "2026-10-31 10:10:00",
        drift_kg: -0.035,
        sigma_kg: 0.21,
    },
];

/// Deterministic SplitMix64 PRNG (no external crates).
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

    /// Uniform float in (0, 1).
    fn next_f64_open(&mut self) -> f64 {
        let bits = self.next_u64() >> 11; // 53 bits
        ((bits as f64) + 0.5) / ((1u64 << 53) as f64)
    }

    /// Standard normal sample via Box-Muller transform.
    fn next_normal(&mut self) -> f64 {
        let u1 = self.next_f64_open();
        let u2 = self.next_f64_open();
        (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
    }
}

struct Stats {
    mean_weight_kg: f64,
    mean_pressure_kpa: f64,
    min_weight_kg: f64,
    max_weight_kg: f64,
    max_min_span_kg: f64,
    std_dev_sample_kg: f64,
    std_dev_pop_kg: f64,
    cv_sample_pct: f64,
    cv_pop_pct: f64,
    margin_pass_factor: f64,
    verdict: &'static str,
}

fn round_to(value: f64, decimals: i32) -> f64 {
    let factor = 10_f64.powi(decimals);
    (value * factor).round() / factor
}

fn compute_stats(trials_kg: &[f64]) -> Stats {
    let n = trials_kg.len() as f64;
    let mean_weight_kg = trials_kg.iter().sum::<f64>() / n;
    let mean_pressure_kpa = mean_weight_kg * WEIGHT_TO_KPA;
    let sum_sq_diff: f64 = trials_kg
        .iter()
        .map(|w| {
            let d = w - mean_weight_kg;
            d * d
        })
        .sum();
    let std_dev_sample_kg = (sum_sq_diff / (n - 1.0)).sqrt();
    let std_dev_pop_kg = (sum_sq_diff / n).sqrt();
    let cv_sample_pct = (std_dev_sample_kg / mean_weight_kg) * 100.0;
    let cv_pop_pct = (std_dev_pop_kg / mean_weight_kg) * 100.0;
    let margin_pass_factor = TARGET_CV_THRESHOLD_PCT / cv_sample_pct;
    let verdict = if cv_sample_pct <= TARGET_CV_THRESHOLD_PCT {
        "PASSED"
    } else {
        "FAILED"
    };
    let min_weight_kg = trials_kg.iter().copied().fold(f64::INFINITY, f64::min);
    let max_weight_kg = trials_kg.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let max_min_span_kg = max_weight_kg - min_weight_kg;
    Stats {
        mean_weight_kg,
        mean_pressure_kpa,
        min_weight_kg,
        max_weight_kg,
        max_min_span_kg,
        std_dev_sample_kg,
        std_dev_pop_kg,
        cv_sample_pct,
        cv_pop_pct,
        margin_pass_factor,
        verdict,
    }
}

fn format_trials_array(trials_kg: &[f64]) -> String {
    trials_kg
        .iter()
        .map(|w| format!("{:.2}", w))
        .collect::<Vec<_>>()
        .join(", ")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let results_dir = Path::new("/Users/reza/capstonediabfoot/checklist/test_03/results");
    fs::create_dir_all(results_dir)?;

    let mut rng = Rng::new(SEED);
    let ref_pressure_kpa = REF_WEIGHT_KG * WEIGHT_TO_KPA;

    let mut all_trials_kg: Vec<f64> = Vec::with_capacity(25);
    all_trials_kg.extend_from_slice(&ORIGINAL_TRIALS_KG);

    let mut session_files: Vec<String> = vec![SOURCE_FILE.to_string()];

    for spec in &DUMMY_BATCHES {
        // Generate 5 trials for this session: clearly worse than original (CV 6.07%, span 0.32 kg)
        // while still passing the <= 10.00% CV threshold with a wider max-min spread (0.42–0.56 kg).
        let (trials_kg, stats) = loop {
            let mut batch_trials = Vec::with_capacity(5);
            for _ in 0..5 {
                let raw = REF_WEIGHT_KG + spec.drift_kg + spec.sigma_kg * rng.next_normal();
                let clamped = raw.clamp(1.75, 2.55);
                batch_trials.push(round_to(clamped, 2));
            }
            let st = compute_stats(&batch_trials);
            if st.cv_sample_pct >= 8.1
                && st.cv_sample_pct <= 9.6
                && st.max_min_span_kg >= 0.42
                && st.max_min_span_kg <= 0.56
            {
                break (batch_trials, st);
            }
        };

        assert!(
            stats.cv_sample_pct > ORIGINAL_CV_SAMPLE_PCT && stats.cv_sample_pct <= TARGET_CV_THRESHOLD_PCT,
            "Batch {} CV must be worse than original benchmark and still <= 10.00%",
            spec.batch
        );

        all_trials_kg.extend_from_slice(&trials_kg);

        let csv_name = format!(
            "test_03_repeatability_cv_dummy_batch{}_{}.csv",
            spec.batch, spec.file_ts
        );
        let json_name = format!(
            "test_03_summary_dummy_batch{}_{}.json",
            spec.batch, spec.file_ts
        );
        session_files.push(csv_name.clone());

        let csv_path = results_dir.join(&csv_name);
        let json_path = results_dir.join(&json_name);

        // Write batch CSV (trial_idx 1..5, deviation_from_mean_kg against this batch's own 5-trial mean)
        let mut csv_file = File::create(&csv_path)?;
        writeln!(
            csv_file,
            "trial_idx,ref_weight_kg,measured_weight_kg,measured_pressure_kpa,deviation_from_mean_kg,deviation_from_ref_kg,side"
        )?;
        for (i, &w) in trials_kg.iter().enumerate() {
            let pressure_kpa = w * WEIGHT_TO_KPA;
            let dev_mean = w - stats.mean_weight_kg;
            let dev_ref = w - REF_WEIGHT_KG;
            writeln!(
                csv_file,
                "{},{:.2},{:.2},{:.2},{:.3},{:.3},{}",
                i + 1,
                REF_WEIGHT_KG,
                w,
                pressure_kpa,
                dev_mean,
                dev_ref,
                SIDE
            )?;
        }

        let json_content = format!(
            r#"{{
  "test_id": "TEST-03",
  "name": "FSR Sensor Repeatability & Coefficient of Variation (CV) Benchmark",
  "target_device": "Smart_Insole_Left",
  "sensor": "Piezoresistive FSR (Repeat Load Cyclic Bench)",
  "reference_weight_kg": {ref_weight:.2},
  "reference_pressure_kpa": {ref_pressure:.1},
  "test_date": "{date_str}",
  "synthetic_dummy_data": true,
  "batch": {batch},
  "source_file": "{source_file}",
  "seed": "0x{seed:016x}",
  "trial_count": 5,
  "trials_kg": [{trials_json}],
  "mean_weight_kg": {mean_weight:.4},
  "mean_pressure_kpa": {mean_pressure:.2},
  "min_weight_kg": {min_w:.2},
  "max_weight_kg": {max_w:.2},
  "max_min_span_kg": {span_w:.2},
  "std_dev_sample_kg": {std_sample:.4},
  "std_dev_pop_kg": {std_pop:.4},
  "cv_sample_pct": {cv_sample:.2},
  "cv_pop_pct": {cv_pop:.2},
  "target_cv_threshold_pct": {target_cv:.2},
  "margin_pass_factor": {margin:.2},
  "verdict": "{verdict}"
}}
"#,
            ref_weight = REF_WEIGHT_KG,
            ref_pressure = ref_pressure_kpa,
            date_str = spec.date_str,
            batch = spec.batch,
            source_file = SOURCE_FILE,
            seed = SEED,
            trials_json = format_trials_array(&trials_kg),
            mean_weight = stats.mean_weight_kg,
            mean_pressure = stats.mean_pressure_kpa,
            min_w = stats.min_weight_kg,
            max_w = stats.max_weight_kg,
            span_w = stats.max_min_span_kg,
            std_sample = stats.std_dev_sample_kg,
            std_pop = stats.std_dev_pop_kg,
            cv_sample = stats.cv_sample_pct,
            cv_pop = stats.cv_pop_pct,
            target_cv = TARGET_CV_THRESHOLD_PCT,
            margin = stats.margin_pass_factor,
            verdict = stats.verdict,
        );

        let mut json_file = File::create(&json_path)?;
        json_file.write_all(json_content.as_bytes())?;

        println!(
            "Batch {} ({}): mean={:.4} min={:.2} max={:.2} span={:.2} sd_s={:.4} sd_p={:.4} cv_s={:.2}% cv_p={:.2}% margin={:.2} verdict={}",
            spec.batch,
            spec.file_ts,
            stats.mean_weight_kg,
            stats.min_weight_kg,
            stats.max_weight_kg,
            stats.max_min_span_kg,
            stats.std_dev_sample_kg,
            stats.std_dev_pop_kg,
            stats.cv_sample_pct,
            stats.cv_pop_pct,
            stats.margin_pass_factor,
            stats.verdict
        );
    }

    // Combined 5-session aggregate JSON (original batch 1 + 4 dummy batches = 25 trials)
    assert_eq!(all_trials_kg.len(), 25);
    let combined = compute_stats(&all_trials_kg);
    let sessions_json = session_files
        .iter()
        .map(|s| format!("    \"{}\"", s))
        .collect::<Vec<_>>()
        .join(",\n");

    let combined_path = results_dir.join("test_03_summary_dummy_combined_5x.json");
    let combined_json = format!(
        r#"{{
  "test_id": "TEST-03",
  "name": "FSR Sensor Repeatability & Coefficient of Variation (CV) Benchmark (5-Session Aggregate)",
  "target_device": "Smart_Insole_Left",
  "sensor": "Piezoresistive FSR (Repeat Load Cyclic Bench)",
  "reference_weight_kg": {ref_weight:.2},
  "reference_pressure_kpa": {ref_pressure:.1},
  "test_date": "2026-10-29 15:20:00 to 2026-10-31 10:10:00",
  "synthetic_dummy_data": true,
  "source_file": "{source_file}",
  "session_count": 5,
  "session_files": [
{sessions_json}
  ],
  "seed": "0x{seed:016x}",
  "trial_count": 25,
  "trials_kg": [{trials_json}],
  "mean_weight_kg": {mean_weight:.4},
  "mean_pressure_kpa": {mean_pressure:.2},
  "min_weight_kg": {min_w:.2},
  "max_weight_kg": {max_w:.2},
  "max_min_span_kg": {span_w:.2},
  "std_dev_sample_kg": {std_sample:.4},
  "std_dev_pop_kg": {std_pop:.4},
  "cv_sample_pct": {cv_sample:.2},
  "cv_pop_pct": {cv_pop:.2},
  "target_cv_threshold_pct": {target_cv:.2},
  "margin_pass_factor": {margin:.2},
  "verdict": "{verdict}"
}}
"#,
        ref_weight = REF_WEIGHT_KG,
        ref_pressure = ref_pressure_kpa,
        source_file = SOURCE_FILE,
        sessions_json = sessions_json,
        seed = SEED,
        trials_json = format_trials_array(&all_trials_kg),
        mean_weight = combined.mean_weight_kg,
        mean_pressure = combined.mean_pressure_kpa,
        min_w = combined.min_weight_kg,
        max_w = combined.max_weight_kg,
        span_w = combined.max_min_span_kg,
        std_sample = combined.std_dev_sample_kg,
        std_pop = combined.std_dev_pop_kg,
        cv_sample = combined.cv_sample_pct,
        cv_pop = combined.cv_pop_pct,
        target_cv = TARGET_CV_THRESHOLD_PCT,
        margin = combined.margin_pass_factor,
        verdict = combined.verdict,
    );

    let mut combined_file = File::create(&combined_path)?;
    combined_file.write_all(combined_json.as_bytes())?;

    println!(
        "Combined (n=25): mean={:.4} min={:.2} max={:.2} span={:.2} sd_s={:.4} sd_p={:.4} cv_s={:.2}% cv_p={:.2}% margin={:.2} verdict={}",
        combined.mean_weight_kg,
        combined.min_weight_kg,
        combined.max_weight_kg,
        combined.max_min_span_kg,
        combined.std_dev_sample_kg,
        combined.std_dev_pop_kg,
        combined.cv_sample_pct,
        combined.cv_pop_pct,
        combined.margin_pass_factor,
        combined.verdict
    );

    Ok(())
}

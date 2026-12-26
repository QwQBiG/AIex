//! Interleave implementations in one process, with independent warm-up and batch sizes.

use std::time::{Duration, Instant};

use serde_json::json;

mod catalogs;
mod digests;
mod metadata;
mod signals;

// The historical catalog modules reference crate::files. Keep their hash helper
// identical to the current one so the catalog comparison isolates validation.
#[cfg(perf_history)]
#[allow(dead_code)]
#[path = "../../src/files.rs"]
mod files;

const ROUNDS: usize = 24;

fn main() {
    signals::run();
    digests::run();
    catalogs::run();
}

fn time_batch(run: &mut dyn FnMut(), iterations: u64) -> Duration {
    let start = Instant::now();
    for _ in 0..iterations {
        run();
    }
    start.elapsed()
}

fn calibrate(run: &mut dyn FnMut()) -> u64 {
    let mut iterations = 1;
    while time_batch(run, iterations) < Duration::from_millis(15) {
        iterations *= 2;
    }
    iterations
}

fn compare(name: &str, cases: &mut [(&str, &mut dyn FnMut())]) {
    let count = cases.len();
    let batches: Vec<_> = cases.iter_mut().map(|(_, run)| calibrate(*run)).collect();
    let mut samples: Vec<_> = (0..count).map(|_| Vec::with_capacity(ROUNDS)).collect();
    for round in 0..ROUNDS {
        // Rotate the starting case and alternate forward and reverse cycles.
        for offset in 0..count {
            let step = if (round / count).is_multiple_of(2) {
                offset
            } else {
                count - offset
            };
            let i = (round + step) % count;
            let elapsed = time_batch(cases[i].1, batches[i]);
            samples[i].push(elapsed.as_secs_f64() * 1e9 / batches[i] as f64);
        }
    }
    for (i, (case, _)) in cases.iter().enumerate() {
        let mut sorted = samples[i].clone();
        sorted.sort_unstable_by(f64::total_cmp);
        let median = (sorted[ROUNDS / 2 - 1] + sorted[ROUNDS / 2]) / 2.0;
        let result = json!({
            "name": name, "case": case, "iterations": batches[i],
            "median_ns": median, "samples_ns": samples[i],
        });
        println!("BENCH {result}");
    }
}

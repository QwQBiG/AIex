//! Summarize repeated native-probe runs without copying model output or logs.
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use ai_ex_model_catalog::{DirectoryVerification, PreparationStatus};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Run {
    schema_version: u16,
    status: String,
    worker_reaped: bool,
    models: Vec<DirectoryVerification>,
    startup_ms: u64,
    elapsed_ms: u64,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    status: String,
    elapsed_ms: u64,
    output: Option<Output>,
    cancellation_ms: Option<u64>,
}

#[derive(Deserialize)]
struct Output {
    #[serde(rename = "type")]
    kind: OutputKind,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum OutputKind {
    Transcript,
    Audio,
    Embedding,
}

impl Step {
    fn kind(&self) -> Option<OutputKind> {
        self.output.as_ref().map(|output| output.kind)
    }

    fn valid(&self, last: bool) -> bool {
        match (self.status.as_str(), self.kind(), self.cancellation_ms) {
            ("completed", Some(_), None) => true,
            ("cancelled", None, Some(ms)) => last && ms <= self.elapsed_ms,
            _ => false,
        }
    }
}

impl Run {
    fn valid(&self) -> bool {
        self.schema_version == 1
            && self.status == "passed"
            && self.worker_reaped
            && (1..=8).contains(&self.models.len())
            && self.models.iter().all(|model| {
                model.status == PreparationStatus::Ready
                    && model.issues.is_empty()
                    && (1..=256).contains(&model.model_id.len())
                    && (1..=256).contains(&model.revision.len())
            })
            && self.startup_ms <= self.elapsed_ms
            && (1..=16).contains(&self.steps.len())
            && self.steps.iter().enumerate().all(|(i, step)| {
                step.elapsed_ms <= self.elapsed_ms && step.valid(i + 1 == self.steps.len())
            })
    }
}

fn read_run(path: &Path) -> Result<Run, String> {
    // Reports can exceed the 1 MiB probe input limit due to transcripts or vectors.
    const MAX_BYTES: u64 = 16 * 1024 * 1024;
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| "cannot read report")?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("report exceeds 16 MiB".into());
    }
    serde_json::from_slice(&bytes).map_err(|_| "invalid native-probe report".into())
}

pub fn inspect(paths: &[OsString]) -> Result<(Value, bool), String> {
    if !(1..=128).contains(&paths.len()) {
        return Err("expected 1 to 128 native-probe reports".into());
    }
    let mut seen = HashSet::new();
    let mut runs = Vec::new();
    for (index, path) in paths.iter().enumerate() {
        let path = std::fs::canonicalize(path)
            .map_err(|_| format!("cannot resolve report {}", index + 1))?;
        if !seen.insert(path.clone()) {
            return Err(format!("duplicate report {}", index + 1));
        }
        let run = read_run(&path).map_err(|error| format!("report {}: {error}", index + 1))?;
        if !run.valid() {
            return Err(format!("incomplete or unsuccessful probe {}", index + 1));
        }
        runs.push(run);
    }
    summarize(&runs).map(|report| (report, true))
}

fn summarize(runs: &[Run]) -> Result<Value, String> {
    let first = runs.first().ok_or("missing probe report")?;
    for (index, run) in runs.iter().enumerate().skip(1) {
        if run.models != first.models
            || !run
                .steps
                .iter()
                .map(Step::kind)
                .eq(first.steps.iter().map(Step::kind))
        {
            return Err(format!(
                "models or step outputs differ in report {}",
                index + 1
            ));
        }
    }
    // Keep the first request separate from later requests even for the same
    // output type. The worker may only load a model when first used.
    let mut steps = Vec::new();
    for (index, step) in first.steps.iter().enumerate() {
        let mut summary = json!({
            "step": index + 1,
            "status": step.status,
            "output_type": step.kind(),
            "elapsed_ms": percentiles(runs.iter().map(|run| run.steps[index].elapsed_ms)),
        });
        if step.cancellation_ms.is_some() {
            summary["cancellation_ms"] = percentiles(
                runs.iter()
                    .filter_map(|run| run.steps[index].cancellation_ms),
            );
        }
        steps.push(summary);
    }
    Ok(json!({
        "schema_version": 1,
        "status": "passed",
        "runs": runs.len(),
        "startup_ms": percentiles(runs.iter().map(|run| run.startup_ms)),
        "elapsed_ms": percentiles(runs.iter().map(|run| run.elapsed_ms)),
        "steps": steps,
        "device_access_evaluated": false,
        "same_workload_verified": false,
    }))
}

// Nearest rank, including valid zero-duration samples at millisecond resolution.
fn percentiles(samples: impl Iterator<Item = u64>) -> Value {
    let mut values: Vec<_> = samples.collect();
    values.sort_unstable();
    let at = |p: usize| values[(values.len() * p).div_ceil(100) - 1];
    json!({"min": values[0], "p50": at(50), "p95": at(95), "max": at(100)})
}

#[cfg(test)]
#[path = "native_timings_tests.rs"]
mod tests;

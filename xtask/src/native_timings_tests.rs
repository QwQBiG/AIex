use super::*;

fn report(startup: u64) -> Value {
    json!({
        "schema_version": 1, "status": "passed", "worker_reaped": true,
        "models": [{"model_id":"private-id","revision":"1","status":"ready",
                    "verified_bytes":1000,"issues":[]}],
        "startup_ms": startup, "elapsed_ms": startup + 700,
        "stderr_tail": "private logs",
        "steps": [
            {"status":"completed","elapsed_ms":300,
             "output":{"type":"transcript","text":"private transcription"}},
            {"status":"completed","elapsed_ms":0,
             "output":{"type":"transcript","text":"private transcription"}},
            {"status":"cancelled","elapsed_ms":370,"cancellation_ms":20}
        ]
    })
}

#[test]
fn reads_probe_files_and_separates_first_request_repeats_and_cancellation() {
    let root = std::env::temp_dir().join(format!("计时 汇总 {}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let paths = [root.join("1.json"), root.join("2.json")].map(|path| path.into_os_string());
    std::fs::write(&paths[0], report(80).to_string()).unwrap();
    std::fs::write(&paths[1], report(40).to_string()).unwrap();
    let (result, passed) = inspect(&paths).unwrap();
    assert!(passed);
    assert_eq!(result["runs"], 2);
    assert_eq!(result["startup_ms"]["p50"], 40);
    assert_eq!(result["startup_ms"]["p95"], 80);
    assert_eq!(result["steps"][0]["elapsed_ms"]["min"], 300);
    assert_eq!(result["steps"][1]["elapsed_ms"]["min"], 0);
    assert_eq!(result["steps"][2]["elapsed_ms"]["p95"], 370);
    assert_eq!(result["steps"][2]["cancellation_ms"]["p95"], 20);
    assert!(!result.to_string().contains("private"));
    assert!(inspect(&[paths[0].clone(), paths[0].clone()]).is_err());
    let mut bad = report(10);
    bad["status"] = json!("failed");
    std::fs::write(&paths[1], bad.to_string()).unwrap();
    assert!(inspect(&paths).is_err());
    for path in paths {
        std::fs::remove_file(path).unwrap();
    }
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn refuses_to_pool_mismatched_revisions_steps_or_output_kinds() {
    let sample = || serde_json::from_value::<Run>(report(10)).unwrap();
    let mut other = sample();
    other.models[0].revision = "2".into();
    assert!(summarize(&[sample(), other]).is_err());
    let mut other = sample();
    other.steps.truncate(2);
    assert!(summarize(&[sample(), other]).is_err());
    let mut other = sample();
    other.steps[0].output.as_mut().unwrap().kind = OutputKind::Audio;
    assert!(summarize(&[sample(), other]).is_err());
}

#[test]
fn validates_cancellation_and_worker_exit_before_summarizing() {
    let mut run: Run = serde_json::from_value(report(10)).unwrap();
    run.worker_reaped = false;
    assert!(!run.valid());
    run.worker_reaped = true;
    run.steps[2].cancellation_ms = Some(371);
    assert!(!run.valid());
    run.steps[2].cancellation_ms = None;
    assert!(!run.valid());
}

#[test]
fn nearest_rank_preserves_true_extremes_at_maximum_sample_count() {
    let result = percentiles((0..128).rev());
    assert_eq!(result, json!({"min":0,"p50":63,"p95":121,"max":127}));
}

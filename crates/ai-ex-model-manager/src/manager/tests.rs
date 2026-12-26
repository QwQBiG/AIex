use std::fs;
use std::io::Write;
use std::time::Duration;

use ai_ex_model_catalog::{ArtifactKind, License, ModelManifest};

use super::*;
use crate::{ArtifactSource, DownloadLocation, RuntimeWorker};

mod network;
mod storage;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("native models 中文 {}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn store(&self) -> PathBuf {
        self.0.join("managed")
    }
    fn model_source(&self) -> PathBuf {
        let root = self.0.join("offline 模型");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("weights.bin"), b"native model fixture").unwrap();
        fs::write(root.join("LICENSE.txt"), b"synthetic fixture only").unwrap();
        root
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn artifact(path: &str, kind: ArtifactKind, content: &str) -> Artifact {
    Artifact {
        path: path.into(),
        kind,
        bytes: content.len() as u64,
        sha256: crate::files::hash_bytes(content.as_bytes()),
    }
}

fn sources(artifacts: &[Artifact], content: &[&str]) -> PackageSource {
    PackageSource::Files {
        files: artifacts
            .iter()
            .zip(content)
            .map(|(file, content)| ArtifactSource {
                path: file.path.clone(),
                location: DownloadLocation::Inline {
                    content: (*content).into(),
                },
            })
            .collect(),
    }
}

fn catalog() -> DistributionCatalog {
    let licenses = vec![License {
        id: "MIT".into(),
        source_url: "https://example.invalid/fixture/LICENSE".into(),
    }];
    let artifacts = vec![
        artifact("weights.bin", ArtifactKind::Model, "native model fixture"),
        artifact(
            "LICENSE.txt",
            ArtifactKind::License,
            "synthetic fixture only",
        ),
    ];
    let runtime_artifacts = vec![
        artifact(
            "bge/worker.exe",
            ArtifactKind::NativeRuntime,
            "not an executable",
        ),
        artifact("bge/ort.dll", ArtifactKind::NativeRuntime, "not a DLL"),
        artifact(
            "LICENSE.txt",
            ArtifactKind::License,
            "synthetic fixture only",
        ),
    ];
    DistributionCatalog {
        schema_version: 1,
        models: vec![ModelPackage {
            name: "测试模型".into(),
            source: sources(
                &artifacts,
                &["native model fixture", "synthetic fixture only"],
            ),
            manifest: ModelManifest {
                id: "bge-small-zh-v1.5".into(),
                revision: "fixed-model-1".into(),
                backend: ModelBackend::OnnxEmbedding,
                capabilities: vec![ModelCapability::Embedding],
                artifacts,
                licenses: licenses.clone(),
                runtimes: vec![RuntimeRequirement {
                    id: "native-cpu".into(),
                    revision: "fixed-runtime-1".into(),
                }],
            },
        }],
        runtimes: vec![RuntimePackage {
            name: "测试运行包".into(),
            source: sources(
                &runtime_artifacts,
                &["not an executable", "not a DLL", "synthetic fixture only"],
            ),
            manifest: RuntimeManifest {
                id: "native-cpu".into(),
                revision: "fixed-runtime-1".into(),
                protocol_version: 1,
                backends: vec![ModelBackend::OnnxEmbedding],
                artifacts: runtime_artifacts,
                licenses,
                workers: vec![RuntimeWorker {
                    backend: ModelBackend::OnnxEmbedding,
                    executable: "bge/worker.exe".into(),
                    runtime_library: Some("bge/ort.dll".into()),
                }],
                ollama_executable: None,
            },
        }],
    }
}

fn snapshot(manager: &ModelManager, id: &str) -> PackageSnapshot {
    manager
        .snapshot()
        .unwrap()
        .into_iter()
        .find(|package| package.id == id)
        .unwrap()
}

async fn completed(manager: &ModelManager, operation: Uuid) {
    let result = tokio::time::timeout(Duration::from_secs(5), manager.wait(operation))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        result.phase,
        OperationPhase::Completed,
        "{:?}",
        result.error
    );
}

fn runtime_sources(value: &mut DistributionCatalog) -> &mut Vec<ArtifactSource> {
    let PackageSource::Files { files } = &mut value.runtimes[0].source else {
        unreachable!()
    };
    files
}

#[tokio::test]
async fn reversed_sources_install_by_exact_artifact_path() {
    let fixture = Fixture::new();
    let mut value = catalog();
    runtime_sources(&mut value).reverse();
    let manager = ModelManager::open(fixture.store(), value).await.unwrap();
    completed(
        &manager,
        manager.start_download("native-cpu").await.unwrap(),
    )
    .await;
    let lease = manager.acquire("native-cpu").unwrap();
    for (path, content) in [
        ("bge/worker.exe", "not an executable"),
        ("bge/ort.dll", "not a DLL"),
        ("LICENSE.txt", "synthetic fixture only"),
    ] {
        assert_eq!(
            fs::read_to_string(lease.data_directory().join(path)).unwrap(),
            content
        );
    }
    drop(lease);
    manager.shutdown().await.unwrap();
}

#[test]
fn inline_digest_is_checked_in_both_source_orders() {
    for reverse in [false, true] {
        let mut value = catalog();
        let files = runtime_sources(&mut value);
        let DownloadLocation::Inline { content } = &mut files[0].location else {
            unreachable!()
        };
        content.make_ascii_uppercase();
        if reverse {
            files.reverse();
        }
        assert!(value.validate().is_err());
    }
}

#[test]
fn file_sources_must_cover_every_declared_path_exactly_once() {
    let mut missing = catalog();
    runtime_sources(&mut missing).truncate(2);
    assert!(missing.validate().is_err());

    let mut duplicate = catalog();
    let files = runtime_sources(&mut duplicate);
    files[2] = files[0].clone();
    assert!(duplicate.validate().is_err());

    for path in ["license.txt", "other.txt"] {
        let mut value = catalog();
        runtime_sources(&mut value)[2].path = path.into();
        assert!(value.validate().is_err(), "{path}");
    }
}

#[tokio::test]
async fn imported_model_waits_for_runtime_and_leases_protect_both() {
    let fixture = Fixture::new();
    let source = fixture.model_source();
    let catalog = catalog();
    let model = &catalog.models[0].manifest;
    let id = model.id.clone();
    let bytes: u64 = model.artifacts.iter().map(|file| file.bytes).sum();
    let manager = ModelManager::open(fixture.store(), catalog).await.unwrap();
    let check_state = |expected| {
        let package = snapshot(&manager, &id);
        assert_eq!(package.bytes, bytes);
        assert_eq!(package.state, expected);
        assert_eq!(manager.package_state(&id).unwrap(), expected);
    };
    assert!(manager.package_state("unknown").is_err());
    let operation = manager.start_import(&id, &source).await.unwrap();
    // The current-thread runtime has not yielded to the import task yet.
    assert!(manager.has_active_operations().unwrap());
    assert_eq!(manager.operation(operation).unwrap().total_bytes, bytes);
    check_state(PackageState::Downloading);
    completed(&manager, operation).await;
    assert!(!manager.has_active_operations().unwrap());
    check_state(PackageState::NotPrepared);
    assert!(snapshot(&manager, &id).installed);
    assert!(manager.acquire(&id).is_err());
    completed(
        &manager,
        manager.start_download("native-cpu").await.unwrap(),
    )
    .await;
    let lease = manager.acquire(&id).unwrap();
    check_state(PackageState::InUse);
    assert_eq!(snapshot(&manager, "native-cpu").state, PackageState::InUse);
    assert!(manager.remove("native-cpu").await.is_err());
    assert!(manager.remove(&id).await.is_err());
    assert!(lease.required_runtime("native-cpu").is_some());
    assert_eq!(
        fs::read(lease.data_directory().join("weights.bin")).unwrap(),
        b"native model fixture"
    );
    drop(lease);
    completed(&manager, manager.remove("native-cpu").await.unwrap()).await;
    check_state(PackageState::NotPrepared);
    assert!(snapshot(&manager, &id).installed);
    completed(
        &manager,
        manager.start_download("native-cpu").await.unwrap(),
    )
    .await;
    check_state(PackageState::Ready);
    manager.shutdown().await.unwrap();
}

#[test]
fn floating_download_segments_are_matched_exactly_without_regard_to_case() {
    for name in ["Latest", "mAIN", "MASTER", "hEaD"] {
        let url = format!("https://example.invalid/model/{name}/weights.bin");
        assert!(crate::catalog::validate_url(&url).is_err());
    }
    crate::catalog::validate_url("https://example.invalid/model/maintained/head.bin").unwrap();
}

#[test]
fn rejects_floating_inputs_unsafe_ids_and_incompatible_runtime() {
    let mut value = catalog();
    value.validate().unwrap();
    value.models[0].manifest.id = "..".into();
    assert!(value.validate().is_err());
    let mut value = catalog();
    value.runtimes[0].manifest.protocol_version = 2;
    assert!(value.validate().is_err());
    let mut value = catalog();
    value.models[0].manifest.runtimes[0].revision = "other".into();
    assert!(value.validate().is_err());
    let mut value = catalog();
    if let PackageSource::Files { files } = &mut value.models[0].source {
        files[0].location = DownloadLocation::Https {
            url: "https://huggingface.co/org/model/resolve/main/model.onnx".into(),
        };
    }
    assert!(value.validate().is_err());
    let mut json = serde_json::to_value(catalog()).unwrap();
    json["auto_execute"] = serde_json::json!(true);
    assert!(serde_json::from_value::<DistributionCatalog>(json).is_err());
}

#[test]
fn runtime_dll_isolation_uses_windows_case_comparison() {
    let mut value = catalog();
    let runtime = &mut value.runtimes[0];
    runtime.manifest.backends.push(ModelBackend::Qwen3TtsOnnx);
    runtime.manifest.workers.push(RuntimeWorker {
        backend: ModelBackend::Qwen3TtsOnnx,
        executable: "BGE/qwen.exe".into(),
        runtime_library: Some("bge/ort.dll".into()),
    });
    runtime.manifest.artifacts.push(artifact(
        "BGE/qwen.exe",
        ArtifactKind::NativeRuntime,
        "qwen fixture",
    ));
    if let PackageSource::Files { files } = &mut runtime.source {
        files.push(ArtifactSource {
            path: "BGE/qwen.exe".into(),
            location: DownloadLocation::Inline {
                content: "qwen fixture".into(),
            },
        });
    }
    assert!(
        value
            .validate()
            .unwrap_err()
            .message
            .contains("separate DLL directories")
    );
}

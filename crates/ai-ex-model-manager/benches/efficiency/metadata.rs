use std::borrow::Cow;
use std::hint::black_box;

use ai_ex_model_catalog::{ModelCapability, ModelManifest};
use ai_ex_model_manager::{DistributionCatalog, ModelManager, RuntimeManifest};
use serde::{Deserialize, Serialize};

#[path = "../../src/manager/manifest.rs"]
mod manifest;
use manifest::InstalledManifest;

#[cfg(perf_history)]
#[cfg_attr(
    test,
    expect(
        unused_imports,
        reason = "The pinned file imports its validator in unit tests omitted by this benchmark."
    )
)]
mod previous_path {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/bench-ordered/crates/ai-ex-model-catalog/src/path.rs"
    ));
}

// The previous cache check deserialized an owned record, cloned the catalog
// manifest and converted both records to JSON values before comparing them.
#[derive(Clone, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "manifest",
    rename_all = "snake_case",
    deny_unknown_fields
)]
enum PreviousRecord {
    Model(ModelManifest),
    Runtime(RuntimeManifest),
}

fn records(catalog: &DistributionCatalog) {
    let records: Vec<_> = catalog
        .models
        .iter()
        .map(|p| PreviousRecord::Model(p.manifest.clone()))
        .chain(
            catalog
                .runtimes
                .iter()
                .map(|p| PreviousRecord::Runtime(p.manifest.clone())),
        )
        .collect();
    let cached: Vec<_> = records
        .iter()
        .map(|old| {
            let expected = match old {
                PreviousRecord::Model(m) => InstalledManifest::Model(Cow::Borrowed(m)),
                PreviousRecord::Runtime(r) => InstalledManifest::Runtime(Cow::Borrowed(r)),
            };
            let bytes = serde_json::to_vec_pretty(old).unwrap();
            assert_eq!(bytes, serde_json::to_vec_pretty(&expected).unwrap());
            (old, expected, bytes)
        })
        .collect();
    super::compare(
        "installed_manifests",
        &mut [
            ("json", &mut || {
                for (old, _, bytes) in black_box(&cached) {
                    let actual: PreviousRecord = serde_json::from_slice(bytes).unwrap();
                    assert!(
                        serde_json::to_value(actual).unwrap()
                            == serde_json::to_value(PreviousRecord::clone(old)).unwrap()
                    );
                }
            }),
            ("typed", &mut || {
                for (_, expected, bytes) in black_box(&cached) {
                    assert!(expected.matches_bytes(bytes).unwrap());
                }
            }),
        ],
    );
}

fn status(catalog: &DistributionCatalog) {
    let id = &catalog
        .models
        .iter()
        .find(|p| p.manifest.capabilities.contains(&ModelCapability::Dialogue))
        .unwrap()
        .manifest
        .id;
    let root = std::env::temp_dir().join(format!("model-status-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&root).unwrap();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let manager = runtime
        .block_on(ModelManager::open(&root, catalog.clone()))
        .unwrap();
    // Both paths use the same empty store and the current cached byte totals.
    let snapshot = || {
        manager
            .snapshot()
            .unwrap()
            .iter()
            .find(|p| p.id == *id)
            .unwrap()
            .state
    };
    let direct = || manager.package_state(id).unwrap();
    assert_eq!(snapshot(), direct());
    super::compare(
        "dialogue_package_state",
        &mut [
            ("snapshot", &mut || {
                black_box(snapshot());
            }),
            ("direct", &mut || {
                black_box(direct());
            }),
        ],
    );
    drop(manager);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(perf_history)]
fn paths(catalog: &DistributionCatalog) {
    let paths: Vec<_> = catalog
        .models
        .iter()
        .flat_map(|p| &p.manifest.artifacts)
        .chain(catalog.runtimes.iter().flat_map(|p| &p.manifest.artifacts))
        .map(|artifact| artifact.path.as_str())
        .collect();
    super::compare(
        "artifact_paths",
        &mut [
            ("uppercase", &mut || {
                for path in black_box(&paths) {
                    previous_path::validate_relative_path(path).unwrap();
                }
            }),
            ("borrowed", &mut || {
                for path in black_box(&paths) {
                    ai_ex_model_catalog::validate_relative_path(path).unwrap();
                }
            }),
        ],
    );
}

pub(super) fn run(catalog: &DistributionCatalog) {
    records(catalog);
    status(catalog);
    #[cfg(perf_history)]
    paths(catalog);
}

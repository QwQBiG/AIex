use std::hint::black_box;

use ai_ex_model_manager::{DistributionCatalog, PackageSource};

#[cfg(perf_history)]
mod before {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/bench-before/crates/ai-ex-model-manager/src/catalog.rs"
    ));
}

#[cfg(perf_history)]
mod indexed {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/bench-indexed/crates/ai-ex-model-manager/src/catalog.rs"
    ));
}

#[cfg(perf_history)]
mod ordered {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/bench-ordered/crates/ai-ex-model-manager/src/catalog.rs"
    ));
}

pub(super) fn run() {
    let input = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../config/native-catalog.json"
    ))
    .expect("run from a checkout with the native catalog");
    let mut catalog: DistributionCatalog = serde_json::from_slice(&input).unwrap();
    super::metadata::run(&catalog);
    measure("catalog_shipped", &catalog);
    for model in &mut catalog.models {
        if let PackageSource::Files { files } = &mut model.source {
            files.reverse();
        }
    }
    measure("catalog_reversed", &catalog);
}

fn measure(name: &str, catalog: &DistributionCatalog) {
    let mut current = || black_box(catalog).validate().unwrap();
    #[cfg(perf_history)]
    {
        let bytes = serde_json::to_vec(catalog).unwrap();
        let old: before::DistributionCatalog = serde_json::from_slice(&bytes).unwrap();
        let previous: indexed::DistributionCatalog = serde_json::from_slice(&bytes).unwrap();
        let aligned: ordered::DistributionCatalog = serde_json::from_slice(&bytes).unwrap();
        super::compare(
            name,
            &mut [
                ("before", &mut || black_box(&old).validate().unwrap()),
                ("indexed", &mut || black_box(&previous).validate().unwrap()),
                ("ordered", &mut || black_box(&aligned).validate().unwrap()),
                ("current", &mut current),
            ],
        );
    }
    #[cfg(not(perf_history))]
    super::compare(name, &mut [("current", &mut current)]);
}

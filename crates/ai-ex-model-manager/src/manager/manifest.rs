use std::borrow::Cow;

use ai_ex_model_catalog::ModelManifest;
use serde::{Deserialize, Serialize};

use super::RuntimeManifest;

// Read an owned record from disk, but borrow the fixed catalog for writes and comparisons.
#[derive(PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "manifest",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub(super) enum InstalledManifest<'a> {
    Model(Cow<'a, ModelManifest>),
    Runtime(Cow<'a, RuntimeManifest>),
}

impl InstalledManifest<'_> {
    pub(super) fn matches_bytes(&self, bytes: &[u8]) -> serde_json::Result<bool> {
        let mut actual: Self = serde_json::from_slice(bytes)?;
        // The beta reuses alpha model files. Normalize only the in-memory record
        // so older applications can still reopen it. Runtimes must match exactly.
        if let (Self::Model(cached), Self::Model(expected)) = (&mut actual, self)
            && let ([old], [required]) = (
                cached.to_mut().runtimes.as_mut_slice(),
                expected.runtimes.as_slice(),
            )
            && old.id == "native-cpu"
            && required.id == old.id
            && old.revision == "0.9.0-alpha.1"
            && required.revision == "1.0.0-beta.1"
        {
            old.revision.clone_from(&required.revision);
        }
        Ok(actual == *self)
    }
}

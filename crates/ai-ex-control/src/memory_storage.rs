//! Content-free observation of the configured memory file and its volume.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The observation checks file metadata only, not contents or write access.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryStorageLocation {
    File,
    NotCreated,
    InvalidType,
    Unknown,
    Disabled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryStorageObservation {
    pub instance_id: Uuid,
    pub location: MemoryStorageLocation,
    /// A snapshot of bytes available to this process, if the query succeeded.
    pub available_bytes: Option<u64>,
}

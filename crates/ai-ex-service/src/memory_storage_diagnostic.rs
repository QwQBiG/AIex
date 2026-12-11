//! Read-only metadata and volume observation for the configured memory store.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ai_ex_control::{MemoryStorageLocation, MemoryStorageObservation};
use ai_ex_domain::AppError;
use tokio::sync::Semaphore;
use uuid::Uuid;

const CHECK_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Clone)]
pub(crate) struct MemoryStorageDiagnostic {
    path: Option<PathBuf>,
    permit: Arc<Semaphore>,
}

impl MemoryStorageDiagnostic {
    pub(crate) fn new(enabled: bool, path: PathBuf) -> Self {
        Self {
            path: enabled.then_some(path),
            permit: Arc::new(Semaphore::new(1)),
        }
    }

    pub(crate) async fn inspect(
        &self,
        instance_id: Uuid,
    ) -> Result<MemoryStorageObservation, AppError> {
        self.inspect_with(
            instance_id,
            ai_ex_platform_windows::available_disk_space,
            CHECK_TIMEOUT,
        )
        .await
    }

    async fn inspect_with<F>(
        &self,
        instance_id: Uuid,
        disk_space: F,
        timeout: Duration,
    ) -> Result<MemoryStorageObservation, AppError>
    where
        F: FnOnce(&Path) -> io::Result<u64> + Send + 'static,
    {
        if instance_id.is_nil() {
            return Err(AppError::invalid_transition("service instance unavailable"));
        }
        let unknown = || MemoryStorageObservation {
            instance_id,
            location: MemoryStorageLocation::Unknown,
            available_bytes: None,
        };
        let Some(path) = &self.path else {
            return Ok(MemoryStorageObservation {
                instance_id,
                location: MemoryStorageLocation::Disabled,
                available_bytes: None,
            });
        };
        let Ok(permit) = self.permit.clone().try_acquire_owned() else {
            return Ok(unknown());
        };
        let path = path.clone();
        let task = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            observe(instance_id, &path, disk_space)
        });
        Ok(match tokio::time::timeout(timeout, task).await {
            Ok(Ok(result)) => result,
            _ => unknown(),
        })
    }
}

fn observe(
    instance_id: Uuid,
    path: &Path,
    disk_space: impl FnOnce(&Path) -> io::Result<u64>,
) -> MemoryStorageObservation {
    let location = match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => MemoryStorageLocation::Unknown,
        Ok(metadata) if metadata.is_file() => MemoryStorageLocation::File,
        Ok(_) => MemoryStorageLocation::InvalidType,
        Err(error) if error.kind() == io::ErrorKind::NotFound => MemoryStorageLocation::NotCreated,
        Err(_) => MemoryStorageLocation::Unknown,
    };
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    MemoryStorageObservation {
        instance_id,
        location,
        available_bytes: disk_space(directory).ok(),
    }
}

#[cfg(test)]
#[path = "memory_storage_diagnostic_tests.rs"]
mod tests;

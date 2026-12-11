use super::*;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("memory-storage-check-{}", Uuid::new_v4()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let file = self.0.join("private-path-marker.jsonl");
        if file.exists() {
            std::fs::remove_file(file).unwrap();
        }
        std::fs::remove_dir(&self.0).unwrap();
    }
}

#[tokio::test]
async fn observes_file_metadata_and_space_without_reading_or_modifying_contents() {
    let fixture = Fixture::new();
    let path = fixture.0.join("private-path-marker.jsonl");
    let bytes = b"private-contents-marker";
    std::fs::write(&path, bytes).unwrap();
    let expected_directory = fixture.0.clone();
    let checker = MemoryStorageDiagnostic::new(true, path.clone());
    let report = checker
        .inspect_with(
            Uuid::new_v4(),
            move |directory| {
                assert_eq!(directory, expected_directory);
                Ok(12345)
            },
            Duration::from_secs(1),
        )
        .await
        .unwrap();
    assert_eq!(report.location, MemoryStorageLocation::File);
    assert_eq!(report.available_bytes, Some(12345));
    assert_eq!(std::fs::read(path).unwrap(), bytes);
    let serialized = serde_json::to_string(&report).unwrap();
    assert!(!serialized.contains("private"));
}

#[tokio::test]
async fn missing_invalid_disabled_and_failed_space_are_not_reported_as_ready() {
    let fixture = Fixture::new();
    let missing = fixture.0.join("missing.jsonl");
    let id = Uuid::new_v4();
    let checker = MemoryStorageDiagnostic::new(true, missing.clone());
    let report = checker
        .inspect_with(
            id,
            |_| Err(io::Error::other("private")),
            Duration::from_secs(1),
        )
        .await
        .unwrap();
    assert_eq!(report.location, MemoryStorageLocation::NotCreated);
    assert_eq!(report.available_bytes, None);
    assert!(!missing.exists());
    let checker = MemoryStorageDiagnostic::new(true, fixture.0.clone());
    let report = checker
        .inspect_with(id, |_| Ok(10), Duration::from_secs(1))
        .await
        .unwrap();
    assert_eq!(report.location, MemoryStorageLocation::InvalidType);
    let disabled = MemoryStorageDiagnostic::new(false, missing);
    let report = disabled
        .inspect_with(
            id,
            |_| panic!("disabled check must not query storage"),
            Duration::from_secs(1),
        )
        .await
        .unwrap();
    assert_eq!(report.location, MemoryStorageLocation::Disabled);
    assert_eq!(report.available_bytes, None);
    assert!(
        disabled
            .inspect_with(Uuid::nil(), |_| Ok(0), Duration::from_secs(1))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn timed_out_io_keeps_its_permit_until_the_worker_finishes() {
    let fixture = Fixture::new();
    let checker = MemoryStorageDiagnostic::new(true, fixture.0.join("memory.jsonl"));
    let (started_tx, started_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    let report = checker
        .inspect_with(
            Uuid::new_v4(),
            move |_| {
                started_tx.send(()).unwrap();
                release_rx.recv_timeout(Duration::from_secs(3)).unwrap();
                Ok(100)
            },
            Duration::from_millis(100),
        )
        .await
        .unwrap();
    started_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    assert_eq!(report.location, MemoryStorageLocation::Unknown);
    let busy = checker
        .inspect_with(
            Uuid::new_v4(),
            |_| panic!("busy check must not run"),
            Duration::from_secs(1),
        )
        .await
        .unwrap();
    assert_eq!(busy.location, MemoryStorageLocation::Unknown);
    release_tx.send(()).unwrap();
}

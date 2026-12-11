use super::*;

fn observation(instance_id: Uuid, location: MemoryStorageLocation) -> MemoryStorageObservation {
    MemoryStorageObservation {
        instance_id,
        location,
        available_bytes: Some(42),
    }
}

#[test]
fn only_explicit_requests_are_accepted_for_current_instance() {
    let mut panel = MemoryStoragePanel::default();
    let first = Uuid::new_v4();
    panel.synchronize(Some(first), true);
    assert!(panel.pending.is_none());
    let (id, _) = panel.begin().unwrap();
    assert!(panel.begin().is_none());
    panel.receive(id + 1, Ok(observation(first, MemoryStorageLocation::File)));
    assert!(panel.observation.is_none());
    panel.receive(id, Ok(observation(first, MemoryStorageLocation::File)));
    assert_eq!(
        panel.observation.as_ref().unwrap().location,
        MemoryStorageLocation::File
    );
}

#[test]
fn disconnect_or_new_service_discards_old_result_and_pending_request() {
    let mut panel = MemoryStoragePanel::default();
    let first = Uuid::new_v4();
    let second = Uuid::new_v4();
    panel.synchronize(Some(first), true);
    let (old_id, _) = panel.begin().unwrap();
    panel.synchronize(Some(first), false);
    panel.synchronize(Some(first), true);
    let (new_id, _) = panel.begin().unwrap();
    panel.receive(old_id, Ok(observation(first, MemoryStorageLocation::File)));
    assert_eq!(panel.pending, Some((new_id, first)));
    panel.synchronize(Some(second), true);
    panel.receive(new_id, Ok(observation(first, MemoryStorageLocation::File)));
    assert!(panel.observation.is_none());
    assert!(panel.pending.is_none());
    let (current_id, _) = panel.begin().unwrap();
    panel.receive(
        current_id,
        Ok(observation(first, MemoryStorageLocation::File)),
    );
    assert!(panel.observation.is_none());
    assert!(panel.unknown);
}

#[test]
fn failure_is_unknown_without_exposing_error_details() {
    let mut panel = MemoryStoragePanel::default();
    panel.synchronize(Some(Uuid::new_v4()), true);
    let (id, _) = panel.begin().unwrap();
    panel.receive(id, Err(()));
    assert!(panel.unknown);
    assert!(panel.observation.is_none());
    assert!(panel.begin().is_some());
}

use ai_ex_domain::{
    AppError, AutomationRequest, AutomationSnapshot, ComponentHealth, MemoryRequest,
    MemoryResponse, PersonaSnapshot, StageSnapshot,
};
use ai_ex_observability::{RuntimeSnapshot, RuntimeTiming, SequencedEvent};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlRequest {
    pub request_id: Uuid,
    pub token: String,
    pub command: ControlCommand,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ControlCommand {
    Submit {
        text: String,
    },
    Interrupt {
        reason: String,
    },
    Status,
    RuntimeTiming,
    SpeechSplit,
    CheckMemoryStorage {
        instance_id: Uuid,
    },
    MemoryInspectionContext,
    InspectMemoryBackup {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
        path: SensitivePath,
    },
    InspectLegacyMemoryBackup {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
        path: SensitivePath,
    },
    PrepareLegacyCandidate {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
        path: SensitivePath,
    },
    StartLegacyCandidate {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
        preview_id: Uuid,
        operation_id: Uuid,
        output_directory: SensitivePath,
        utc_offset: Option<i16>,
        embedding_space: Option<String>,
    },
    LegacyCandidateStatus {
        instance_id: Uuid,
        operation_id: Uuid,
    },
    PrepareMergeCandidate {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
        base_path: SensitivePath,
        incoming_path: SensitivePath,
    },
    StartMergeCandidate {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
        preview_id: Uuid,
        operation_id: Uuid,
        output_directory: SensitivePath,
    },
    MergeCandidateStatus {
        instance_id: Uuid,
        operation_id: Uuid,
    },
    PrepareRawMemoryBackup {
        instance_id: Uuid,
        operation_id: Uuid,
    },
    StartRawMemoryBackup {
        instance_id: Uuid,
        operation_id: Uuid,
        plan_id: Uuid,
    },
    RawMemoryBackupStatus {
        instance_id: Uuid,
        operation_id: Uuid,
    },
    SetSpeechSplit {
        instance_id: Uuid,
        expected_revision: u64,
        minimum: Option<usize>,
    },
    Persona,
    Memory {
        request: MemoryRequest,
    },
    Automation {
        request: AutomationRequest,
    },
    NativeDesktop {
        request: ai_ex_domain::NativeDesktopRequest,
    },
    DesktopRuntime {
        request: ai_ex_domain::DesktopRuntimeRequest,
    },
    Native {
        request: ai_ex_domain::NativeRequest,
    },
    SetPersona {
        profile: PersonaSnapshot,
    },
    Health,
    Stage,
    Events {
        after: u64,
        limit: usize,
    },
    EmergencyStop,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ControlPayload {
    Accepted,
    MemoryInspectionContext {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
    },
    MemoryBackupInspection {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
        summary: MemoryBackupInspection,
    },
    LegacyMemoryBackupInspection {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
        summary: LegacyMemoryBackupInspection,
    },
    LegacyCandidatePreview {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
        preview_id: Uuid,
        expires_in_seconds: u64,
        summary: LegacyMemoryBackupInspection,
    },
    LegacyCandidateStatus(LegacyCandidateStatus),
    MergeCandidatePreview {
        instance_id: Uuid,
        profile_id: String,
        persona_epoch: u64,
        preview_id: Option<Uuid>,
        expires_in_seconds: u64,
        result: MergeCandidatePreviewResult,
    },
    MergeCandidateStatus(LegacyCandidateStatus),
    RawMemoryBackupPlan {
        instance_id: Uuid,
        operation_id: Uuid,
        plan_id: Uuid,
        expires_in_seconds: u64,
        output: SensitivePath,
    },
    RawMemoryBackupStatus(RawMemoryBackupStatus),
    SpeechSplit {
        instance_id: Uuid,
        revision: u64,
        minimum: Option<usize>,
    },
    MemoryStorage(crate::MemoryStorageObservation),
    Snapshot(RuntimeSnapshot),
    RuntimeTiming(RuntimeTiming),
    Persona(PersonaSnapshot),
    Memory(Box<MemoryReply>),
    Automation(Box<AutomationSnapshot>),
    NativeDesktop(Box<ai_ex_domain::NativeDesktopReply>),
    DesktopRuntime(Box<ai_ex_domain::DesktopRuntimeReply>),
    Native(Box<ai_ex_domain::NativeReply>),
    Health(Vec<ComponentHealth>),
    Stage(StageSnapshot),
    Events(Vec<SequencedEvent>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryReply {
    pub response: MemoryResponse,
    pub snapshot: RuntimeSnapshot,
}

/// A path accepted over the local authenticated protocol, never included in Debug.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SensitivePath(String);

impl SensitivePath {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for SensitivePath {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("SensitivePath([redacted])")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryBackupInspection {
    pub memory_records: usize,
    pub entity_candidates: usize,
    pub source_associations: usize,
    pub inactive_source_associations: usize,
    pub embedded_records: usize,
    pub distinct_embedding_spaces: usize,
    pub matching_embeddings: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegacyMemoryBackupInspection {
    pub records: usize,
    pub local_timestamp_records: usize,
    pub unclassified_timestamp_records: usize,
    pub nonempty_embedding_records: usize,
    pub unclassified_embedding_records: usize,
    pub legacy_metadata_fields_present: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegacyCandidateStatus {
    pub instance_id: Uuid,
    pub operation_id: Uuid,
    pub profile_id: Option<String>,
    pub output: Option<SensitivePath>,
    pub state: LegacyCandidateState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum LegacyCandidateState {
    Running,
    Written { temporary_retained: bool },
    Rejected,
    CapacityReached,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawMemoryBackupStatus {
    pub instance_id: Uuid,
    pub operation_id: Uuid,
    pub output: Option<SensitivePath>,
    pub state: RawMemoryBackupState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum RawMemoryBackupState {
    Running,
    Written { temporary_retained: bool },
    CapacityReached,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryMergeSummary {
    pub base_memory_records: usize,
    pub incoming_memory_records: usize,
    pub entity_candidates: usize,
    pub source_associations: usize,
    pub inactive_source_associations: usize,
    pub distinct_embedding_spaces: usize,
    pub base_empty: bool,
    pub incoming_empty: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryMergeConflict {
    InvalidData,
    ProfileOrVersion,
    LimitExceeded,
    MemoryIdentityOverlap,
    EntityIdentityOverlap,
    SourceAssociationOverlap,
    UnstableSources,
    EmbeddingSpaceOverlap,
    EmbeddingDimensionsConflict,
    EmptyInputs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum MergeCandidatePreviewResult {
    Ready { summary: MemoryMergeSummary },
    Conflict { reason: MemoryMergeConflict },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ControlResponse {
    Success {
        request_id: Uuid,
        payload: ControlPayload,
    },
    Failure {
        request_id: Option<Uuid>,
        error: AppError,
    },
}

#[cfg(test)]
mod speech_split_tests {
    use super::*;

    #[test]
    fn speech_split_commands_and_replies_round_trip() {
        let instance_id = Uuid::new_v4();
        for command in [
            ControlCommand::SpeechSplit,
            ControlCommand::SetSpeechSplit {
                instance_id,
                expected_revision: 3,
                minimum: Some(10),
            },
        ] {
            let bytes = serde_json::to_vec(&command).unwrap();
            assert_eq!(
                serde_json::from_slice::<ControlCommand>(&bytes).unwrap(),
                command
            );
        }
        let payload = ControlPayload::SpeechSplit {
            instance_id,
            revision: 4,
            minimum: None,
        };
        let bytes = serde_json::to_vec(&payload).unwrap();
        assert_eq!(
            serde_json::from_slice::<ControlPayload>(&bytes).unwrap(),
            payload
        );
    }
}

#[cfg(test)]
mod memory_inspection_tests {
    use super::*;

    #[test]
    fn inspection_request_round_trips_without_debugging_the_path() {
        let command = ControlCommand::InspectMemoryBackup {
            instance_id: Uuid::new_v4(),
            profile_id: "synthetic".into(),
            persona_epoch: 7,
            path: SensitivePath::new("C:\\private-path-marker.jsonl"),
        };
        assert!(!format!("{command:?}").contains("private-path-marker"));
        let bytes = serde_json::to_vec(&command).unwrap();
        assert_eq!(
            serde_json::from_slice::<ControlCommand>(&bytes).unwrap(),
            command
        );
    }
}

#[cfg(test)]
mod memory_protocol_tests {
    use super::*;
    use ai_ex_domain::{MemoryEntry, MemoryKind, MemoryPage, MemorySource, TurnId};

    #[test]
    fn memory_commands_and_page_metadata_round_trip() {
        let id = Uuid::new_v4();
        for request in [
            MemoryRequest::List {
                profile_id: "partner".to_owned(),
                query: "茶".to_owned(),
                kind: Some(MemoryKind::Persona),
                offset: 12,
                limit: 12,
            },
            MemoryRequest::Remember {
                profile_id: "partner".to_owned(),
                text: "偏好".to_owned(),
            },
            MemoryRequest::Correct {
                profile_id: "partner".to_owned(),
                id,
                expected_revision: 3,
                text: "更正".to_owned(),
            },
            MemoryRequest::Forget {
                profile_id: "partner".to_owned(),
                id,
                expected_revision: 3,
            },
        ] {
            let command = ControlCommand::Memory { request };
            let json = serde_json::to_string(&command).unwrap();
            assert_eq!(
                serde_json::from_str::<ControlCommand>(&json).unwrap(),
                command
            );
        }
        let response = ControlPayload::Memory(Box::new(MemoryReply {
            response: MemoryResponse::Page(MemoryPage {
                profile_id: "partner".to_owned(),
                enabled: true,
                total: 20,
                offset: 12,
                truncated_ids: vec![id],
                knowledge: Default::default(),
                entries: vec![MemoryEntry {
                    id,
                    profile_id: "partner".to_owned(),
                    turn_id: TurnId::new(),
                    created_ms: 1,
                    updated_ms: Some(2),
                    kind: MemoryKind::Persona,
                    user_text: "新偏好".to_owned(),
                    assistant_text: String::new(),
                    source: MemorySource::UserCorrection,
                    revision: 3,
                }],
            }),
            snapshot: RuntimeSnapshot::default(),
        }));
        let json = serde_json::to_string(&response).unwrap();
        assert_eq!(
            serde_json::from_str::<ControlPayload>(&json).unwrap(),
            response
        );
        let response = ControlResponse::Success {
            request_id: Uuid::new_v4(),
            payload: response,
        };
        let json = serde_json::to_vec(&response).unwrap();
        assert_eq!(
            serde_json::from_slice::<ControlResponse>(&json).unwrap(),
            response
        );
        let mut wide = response.clone();
        if let ControlResponse::Success {
            payload: ControlPayload::Memory(reply),
            ..
        } = &mut wide
            && let MemoryResponse::Page(page) = &mut reply.response
        {
            page.entries[0].created_ms = u128::MAX;
            page.entries[0].updated_ms = Some(u128::MAX);
        }
        let json = serde_json::to_vec(&wide).unwrap();
        assert_eq!(
            serde_json::from_slice::<ControlResponse>(&json).unwrap(),
            wide
        );
        let page = serde_json::json!({ "profile_id": "default", "enabled": true,
            "total": 0, "offset": 0, "entries": [] });
        assert!(
            serde_json::from_value::<MemoryPage>(page)
                .unwrap()
                .truncated_ids
                .is_empty()
        );
    }
}

#[cfg(test)]
mod automation_protocol_tests {
    use super::*;
    use ai_ex_domain::{
        AutomationControlMode, AutomationSessionPhase, AutomationSessionSnapshot,
        AutomationStepOutcome,
    };

    #[test]
    fn automation_request_uses_existing_authenticated_correlated_envelope() {
        let request = ControlRequest {
            request_id: Uuid::from_u128(1),
            token: "synthetic-test-token".into(),
            command: ControlCommand::Automation {
                request: AutomationRequest::StartTemplate {
                    instance_id: Uuid::from_u128(2),
                    expected_revision: 4,
                    operation_id: Uuid::from_u128(3),
                    manifest: "fixture/replay.json".into(),
                },
            },
        };
        let bytes = serde_json::to_vec(&request).unwrap();
        assert_eq!(
            serde_json::from_slice::<ControlRequest>(&bytes).unwrap(),
            request
        );
        let value = serde_json::to_value(request).unwrap();
        assert_eq!(value["command"]["type"], "automation");
        assert_eq!(value["command"]["request"]["type"], "start_template");
        assert_eq!(value["command"]["request"]["expected_revision"], 4);
        assert_eq!(value["request_id"], Uuid::from_u128(1).to_string());
        assert_eq!(
            value["command"]["request"]["operation_id"],
            Uuid::from_u128(3).to_string()
        );
    }

    #[test]
    fn bounded_terminal_automation_snapshot_round_trips_as_a_typed_success() {
        let mut snapshot = AutomationSnapshot::new(Uuid::from_u128(1), true);
        snapshot.revision = 11;
        snapshot.projection_sequence = 24;
        let mut session =
            AutomationSessionSnapshot::loading(Uuid::from_u128(2), Uuid::from_u128(3));
        session.phase = AutomationSessionPhase::Finished;
        session.control_mode = AutomationControlMode::Stopped;
        session.latest_outcome = Some(AutomationStepOutcome::Stopped);
        snapshot.session = Some(session);
        snapshot.validate().unwrap();
        let response = ControlResponse::Success {
            request_id: Uuid::from_u128(4),
            payload: ControlPayload::Automation(Box::new(snapshot.clone())),
        };
        let bytes = serde_json::to_vec(&response).unwrap();
        assert_eq!(
            serde_json::from_slice::<ControlResponse>(&bytes).unwrap(),
            response
        );
        let value = serde_json::to_value(response).unwrap();
        assert_eq!(value["payload"]["type"], "automation");
        assert_eq!(value["payload"]["data"]["revision"], 11);
        assert_eq!(value["payload"]["data"]["projection_sequence"], 24);
        assert_eq!(
            value["payload"]["data"]["session"]["latest_outcome"],
            "stopped"
        );
        assert_eq!(
            serde_json::from_value::<AutomationSnapshot>(value["payload"]["data"].clone()).unwrap(),
            snapshot
        );
    }
}

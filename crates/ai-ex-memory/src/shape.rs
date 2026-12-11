//! Identify fields that the current typed records do not retain.

use serde_json::Value;

const MEMORY: &[&str] = &[
    "schema_version",
    "record_type",
    "id",
    "profile_id",
    "turn_id",
    "created_ms",
    "updated_ms",
    "kind",
    "user_text",
    "assistant_text",
    "source",
    "revision",
    "knowledge",
    "embedding",
    "legacy_metadata",
];
const KNOWLEDGE: &[&str] = &["entities", "media"];
const ENTITY: &[&str] = &["kind", "key", "name", "value", "confidence"];
const MEDIA: &[&str] = &[
    "modality",
    "tags",
    "audio_features",
    "visual_features",
    "metadata",
    "importance",
];
const EMBEDDING: &[&str] = &["space", "values"];
const ROW_CANDIDATE: &[&str] = &["schema_version", "record_type", "candidate"];
const ROW_SOURCE: &[&str] = &["schema_version", "record_type", "source"];
const CANDIDATE: &[&str] = &[
    "id",
    "profile_id",
    "subject",
    "entity",
    "first_mentioned_ms",
    "last_updated_ms",
    "legacy_record",
];
const SOURCE: &[&str] = &[
    "entity_id",
    "profile_id",
    "legacy_memory_id",
    "memory_id",
    "memory_revision",
    "status",
];
const SUBJECT: &[&str] = &["type"];
const THIRD_PARTY: &[&str] = &["type", "id", "name"];

fn extra(value: &Value, known: &[&str]) -> bool {
    value
        .as_object()
        .is_some_and(|object| object.keys().any(|key| !known.contains(&key.as_str())))
}

/// The caller must also validate each row with the typed parser.
/// Arbitrary JSON payloads remain opaque and are never inspected as schemas.
pub(super) fn has_unknown(value: &Value, kind: Option<&str>) -> bool {
    match kind {
        None | Some("memory") => {
            let knowledge = &value["knowledge"];
            extra(value, MEMORY)
                || extra(knowledge, KNOWLEDGE)
                || extra(&knowledge["media"], MEDIA)
                || extra(&value["embedding"], EMBEDDING)
                || knowledge["entities"]
                    .as_array()
                    .is_some_and(|entities| entities.iter().any(|entity| extra(entity, ENTITY)))
        }
        Some("entity_candidate") => {
            let candidate = &value["candidate"];
            let subject = &candidate["subject"];
            let subject_fields = if subject["type"] == "third_party" {
                THIRD_PARTY
            } else {
                SUBJECT
            };
            extra(value, ROW_CANDIDATE)
                || extra(candidate, CANDIDATE)
                || extra(&candidate["entity"], ENTITY)
                || extra(subject, subject_fields)
        }
        Some("entity_source") => extra(value, ROW_SOURCE) || extra(&value["source"], SOURCE),
        _ => false,
    }
}

use serde::Deserialize;

use super::provenance::{Provenance, SCHEMA_VERSION};
use super::*;

pub(super) struct Document {
    pub records: Vec<MemoryRecord>,
    pub provenance: Provenance,
    pub legacy: bool,
}

#[derive(Deserialize)]
struct Header {
    schema_version: Option<u32>,
    record_type: Option<String>,
}

#[derive(Deserialize)]
struct CandidateRow {
    candidate: CompatibleCandidate,
}

#[derive(Deserialize)]
struct SourceRow {
    source: CompatibleSource,
}

// These read-only views accept extension fields while retaining serde's checks
// for missing, malformed, or duplicated known fields. Original rows remain on disk.
#[derive(Deserialize)]
struct CompatibleCandidate {
    id: Uuid,
    profile_id: String,
    subject: CompatibleSubject,
    entity: Option<ai_ex_domain::MemoryEntity>,
    first_mentioned_ms: Option<u64>,
    last_updated_ms: Option<u64>,
    legacy_record: serde_json::Value,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum CompatibleSubject {
    SelfUser,
    ThirdParty { id: String, name: String },
    Unknown,
}

impl From<CompatibleCandidate> for ai_ex_domain::ImportedMemoryEntity {
    fn from(value: CompatibleCandidate) -> Self {
        let subject = match value.subject {
            CompatibleSubject::SelfUser => ai_ex_domain::MemoryEntitySubject::SelfUser,
            CompatibleSubject::ThirdParty { id, name } => {
                ai_ex_domain::MemoryEntitySubject::ThirdParty { id, name }
            }
            CompatibleSubject::Unknown => ai_ex_domain::MemoryEntitySubject::Unknown,
        };
        Self {
            id: value.id,
            profile_id: value.profile_id,
            subject,
            entity: value.entity,
            first_mentioned_ms: value.first_mentioned_ms,
            last_updated_ms: value.last_updated_ms,
            legacy_record: value.legacy_record,
        }
    }
}

#[derive(Deserialize)]
struct CompatibleSource {
    entity_id: Uuid,
    profile_id: String,
    legacy_memory_id: String,
    memory_id: Option<Uuid>,
    memory_revision: Option<u64>,
    status: ai_ex_domain::MemoryEntitySourceStatus,
}

impl From<CompatibleSource> for ai_ex_domain::MemoryEntitySource {
    fn from(value: CompatibleSource) -> Self {
        Self {
            entity_id: value.entity_id,
            profile_id: value.profile_id,
            legacy_memory_id: value.legacy_memory_id,
            memory_id: value.memory_id,
            memory_revision: value.memory_revision,
            status: value.status,
        }
    }
}

pub(super) async fn read(path: &Path) -> Result<Document, AppError> {
    let content = match tokio::fs::read_to_string(path).await {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(AppError::unavailable(error.to_string())),
    };
    parse(&content)
}

pub(super) fn parse(content: &str) -> Result<Document, AppError> {
    let mut document = Document {
        records: Vec::new(),
        provenance: Provenance::default(),
        legacy: false,
    };
    let mut ids = std::collections::BTreeSet::new();
    for (line_number, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let invalid = |error: String| {
            AppError::protocol(format!("invalid memory line {}: {error}", line_number + 1))
        };
        let header: Header = serde_json::from_str(line).map_err(|e| invalid(e.to_string()))?;
        let kind = header.record_type.as_deref();
        if kind.is_none() && header.schema_version.is_some() {
            return Err(invalid(
                "versioned memory record requires a record type".into(),
            ));
        }
        if kind.is_some() && header.schema_version != Some(SCHEMA_VERSION) {
            return Err(invalid("unsupported memory document version".into()));
        }
        let raw: serde_json::Value =
            serde_json::from_str(line).map_err(|e| invalid(e.to_string()))?;
        let unknown = shape::has_unknown(&raw, kind);
        match kind {
            None | Some("memory") => {
                document.legacy |= kind.is_none();
                let mut record: MemoryRecord =
                    serde_json::from_str(line).map_err(|e| invalid(e.to_string()))?;
                record.unknown_fields = unknown;
                let saved_entities = std::mem::take(&mut record.knowledge.entities);
                record.rebuild()?;
                record.saved_entities_changed =
                    !saved_entities.is_empty() && saved_entities != record.knowledge.entities;
                if !ids.insert((record.profile_id.clone(), record.id)) {
                    return Err(invalid("duplicate memory identity".into()));
                }
                document.records.push(record);
            }
            Some("entity_candidate") => {
                let row: CandidateRow =
                    serde_json::from_str(line).map_err(|e| invalid(e.to_string()))?;
                if unknown {
                    let count = document
                        .provenance
                        .unknown_rows
                        .entry(row.candidate.profile_id.clone())
                        .or_default();
                    *count = count.saturating_add(1);
                }
                document.provenance.candidates.push(row.candidate.into());
            }
            Some("entity_source") => {
                let row: SourceRow =
                    serde_json::from_str(line).map_err(|e| invalid(e.to_string()))?;
                if unknown {
                    let count = document
                        .provenance
                        .unknown_rows
                        .entry(row.source.profile_id.clone())
                        .or_default();
                    *count = count.saturating_add(1);
                }
                document.provenance.sources.push(row.source.into());
            }
            Some(_) => return Err(invalid("unknown memory document record type".into())),
        }
    }
    document.provenance.validate()?;
    // Stale or absent references remain visible as candidates, never as live evidence.
    document.provenance.reconcile(&[], &document.records);
    Ok(document)
}

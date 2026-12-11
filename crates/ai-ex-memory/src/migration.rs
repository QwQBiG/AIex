use serde::Serialize;

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MemoryMigrationReport {
    pub output_schema_version: u32,
    pub contains_legacy_records: bool,
    pub memory_records: usize,
    pub imported_entity_candidates: usize,
    pub source_associations: usize,
    pub inactive_source_associations: usize,
    pub changed_saved_entity_records: usize,
    pub unknown_field_rows: usize,
}

fn report(document: &document::Document) -> MemoryMigrationReport {
    MemoryMigrationReport {
        output_schema_version: provenance::SCHEMA_VERSION,
        contains_legacy_records: document.legacy,
        memory_records: document.records.len(),
        imported_entity_candidates: document.provenance.candidates.len(),
        source_associations: document.provenance.sources.len(),
        inactive_source_associations: document
            .provenance
            .sources
            .iter()
            .filter(|source| source.status != ai_ex_domain::MemoryEntitySourceStatus::Active)
            .count(),
        changed_saved_entity_records: document
            .records
            .iter()
            .filter(|record| record.saved_entities_changed)
            .count(),
        unknown_field_rows: document
            .records
            .iter()
            .filter(|record| record.unknown_fields)
            .count()
            + document.provenance.unknown_rows.values().sum::<usize>(),
    }
}

/// Inspect without writing or producing an upgraded document.
pub fn inspect_memory_jsonl(content: &str) -> Result<MemoryMigrationReport, AppError> {
    Ok(report(&document::parse(content)?))
}

/// Refuse output when reconstruction changes saved entities or drops unknown fields.
pub fn migrate_jsonl(content: &str) -> Result<(String, MemoryMigrationReport), AppError> {
    let document = document::parse(content)?;
    let report = report(&document);
    writer::check_rewrite(&document.records, &document.provenance)?;
    let output = provenance::serialize_document(&document.records, &document.provenance)?;
    Ok((output, report))
}

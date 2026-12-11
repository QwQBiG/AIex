use super::*;
use ai_ex_domain::MemoryRequest;
use serde_json::{Value, json};

fn memory(profile: &str, legacy: bool) -> Value {
    let mut row = json!({
        "id": Uuid::new_v4(), "profile_id": profile, "turn_id": TurnId::new(),
        "created_ms": 1, "user_text": "synthetic neutral text", "assistant_text": ""
    });
    if !legacy {
        row["schema_version"] = json!(2);
        row["record_type"] = json!("memory");
    }
    row
}

fn imported(profile: &str, id: Uuid) -> Value {
    json!({"schema_version":2, "record_type":"entity_candidate", "candidate":{
        "id":id, "profile_id":profile, "subject":{"type":"unknown"},
        "entity":{"kind":"fact", "key":"key", "name":"name", "value":"value", "confidence":800},
        "first_mentioned_ms":null, "last_updated_ms":null, "legacy_record":{}}})
}

fn source(profile: &str, id: Uuid) -> Value {
    json!({"schema_version":2, "record_type":"entity_source", "source":{
        "entity_id":id, "profile_id":profile, "legacy_memory_id":"legacy",
        "memory_id":null, "memory_revision":null, "status":"unresolved"}})
}

fn path() -> PathBuf {
    std::env::temp_dir().join(format!("memory-unknown-{}.jsonl", Uuid::new_v4()))
}

fn lines(rows: &[Value]) -> String {
    rows.iter().map(|row| format!("{row}\n")).collect()
}

#[test]
fn flags_each_typed_shape_without_interpreting_open_json() {
    let entity_id = Uuid::new_v4();
    let mut top = memory("default", false);
    top["extra"] = json!(1);
    let mut knowledge = memory("default", false);
    knowledge["knowledge"] = json!({"extra":true});
    let mut media = memory("default", false);
    media["knowledge"] = json!({"media":{"extra":true}});
    let mut embedding = memory("default", false);
    embedding["embedding"] = json!({"space":"space", "values":[1], "extra":true});
    let mut entity = memory("default", false);
    let entities = entities::extract_entities("My name is Alice");
    assert!(!entities.is_empty());
    entity["user_text"] = json!("My name is Alice");
    entity["knowledge"] = json!({"entities":entities});
    entity["knowledge"]["entities"][0]["extra"] = json!(true);
    let mut candidate_wrapper = imported("default", entity_id);
    candidate_wrapper["extra"] = json!(true);
    let mut candidate_entity = imported("default", entity_id);
    candidate_entity["candidate"]["entity"]["extra"] = json!(true);
    let mut source_wrapper = source("default", entity_id);
    source_wrapper["extra"] = json!(true);
    let mut subject = imported("default", entity_id);
    subject["candidate"]["subject"] =
        json!({"type":"third_party", "id":"p", "name":"n", "extra":true});
    assert!(shape::has_unknown(&subject, Some("entity_candidate")));
    for risky in [
        top,
        knowledge,
        media,
        embedding,
        entity,
        candidate_wrapper,
        candidate_entity,
    ] {
        let content = lines(&[risky]);
        assert_eq!(
            inspect_memory_jsonl(&content).unwrap().unknown_field_rows,
            1
        );
        assert_eq!(
            migrate_jsonl(&content).unwrap_err().message,
            ai_ex_domain::MEMORY_UNKNOWN_FIELDS
        );
    }
    let content = lines(&[imported("default", entity_id), source_wrapper]);
    assert_eq!(
        inspect_memory_jsonl(&content).unwrap().unknown_field_rows,
        1
    );
    assert!(migrate_jsonl(&content).is_err());
}

#[tokio::test]
async fn reads_extensions_in_candidate_subject_and_source_without_rewriting() {
    let path = path();
    let id = Uuid::new_v4();
    let mut candidate = imported("default", id);
    candidate["candidate"]["future_field"] = json!({"nested": true});
    candidate["candidate"]["subject"] =
        json!({"type":"third_party", "id":"person", "name":"person", "future_subject":true});
    let mut self_candidate = imported("default", Uuid::new_v4());
    self_candidate["candidate"]["subject"] = json!({"type":"self_user", "future_subject":true});
    let mut association = source("default", id);
    association["source"]["future_source"] = json!(42);
    let original = lines(&[candidate, self_candidate, association]);
    tokio::fs::write(&path, &original).await.unwrap();

    assert_eq!(
        inspect_memory_jsonl(&original).unwrap().unknown_field_rows,
        3
    );
    assert_eq!(
        migrate_jsonl(&original).unwrap_err().message,
        ai_ex_domain::MEMORY_UNKNOWN_FIELDS
    );
    let mut store = MemoryStore::open(&path).await.unwrap();
    let error = store
        .manage(MemoryRequest::Remember {
            profile_id: "default".into(),
            text: "synthetic note".into(),
        })
        .await
        .unwrap_err();
    assert_eq!(error.message, ai_ex_domain::MEMORY_UNKNOWN_FIELDS);
    let (copy, _) = store.backup_raw_copy(Uuid::new_v4()).await.unwrap();
    assert_eq!(tokio::fs::read_to_string(&copy).await.unwrap(), original);
    assert_eq!(tokio::fs::read_to_string(&path).await.unwrap(), original);
    drop(store);
    tokio::fs::remove_file(copy).await.unwrap();
    super::tests::remove_test_files(&path).await;
}

#[test]
fn extension_compatibility_keeps_known_fields_strict() {
    let id = Uuid::new_v4();
    let mut candidate = imported("default", id);
    candidate["candidate"]["future_field"] = json!(true);
    candidate["candidate"]["id"] = json!(123);
    assert!(inspect_memory_jsonl(&lines(&[candidate])).is_err());

    let mut association = source("default", id);
    association["source"]["future_source"] = json!(true);
    association["source"]["status"] = json!("invalid");
    assert!(inspect_memory_jsonl(&lines(&[imported("default", id), association])).is_err());

    let candidate = imported("default", id).to_string();
    let duplicate = candidate.replacen(
        "\"profile_id\":\"default\"",
        "\"profile_id\":\"default\",\"profile_id\":\"other\"",
        1,
    );
    assert_ne!(duplicate, candidate);
    assert!(inspect_memory_jsonl(&duplicate).is_err());
}

#[test]
fn old_defaults_and_open_payloads_do_not_trigger_the_guard() {
    let id = Uuid::new_v4();
    let mut old = memory("default", true);
    old.as_object_mut().unwrap().remove("profile_id");
    old["legacy_metadata"] = json!({"custom":{"nested":[{"private":true}]}});
    old["knowledge"] = json!({"media":{
        "modality":"multimodal", "metadata":{"arbitrary":{"field":1}},
        "audio_features":{"custom":{"unknown":true}},
        "visual_features":{"other":[{"unknown":true}]}
    }});
    let mut candidate = imported("default", id);
    candidate["candidate"]["legacy_record"] = json!({"arbitrary":{"nested":[1,2,3]}});
    let content = lines(&[old.clone(), candidate.clone(), source("default", id)]);
    let report = inspect_memory_jsonl(&content).unwrap();
    assert!(report.contains_legacy_records);
    assert_eq!(report.unknown_field_rows, 0);
    let (output, _) = migrate_jsonl(&content).unwrap();
    let values: Vec<Value> = output
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(values[0]["legacy_metadata"], old["legacy_metadata"]);
    assert_eq!(
        values[0]["knowledge"]["media"]["metadata"],
        old["knowledge"]["media"]["metadata"]
    );
    assert_eq!(
        values[0]["knowledge"]["media"]["audio_features"],
        old["knowledge"]["media"]["audio_features"]
    );
    assert_eq!(
        values[1]["candidate"]["legacy_record"],
        candidate["candidate"]["legacy_record"]
    );
}

#[tokio::test]
async fn lease_refresh_guards_other_profiles_and_allows_raw_copy_and_v2_append() {
    let path = path();
    let mut stale = MemoryStore::open(&path).await.unwrap();
    let id = Uuid::new_v4();
    let mut risky = imported("other", id);
    risky["extra"] = json!({"private":"value"});
    let original = lines(&[memory("default", false), risky, source("other", id)]);
    tokio::fs::write(&path, &original).await.unwrap();
    let error = stale
        .manage(MemoryRequest::Remember {
            profile_id: "default".into(),
            text: "new".into(),
        })
        .await
        .unwrap_err();
    assert_eq!(error.message, ai_ex_domain::MEMORY_UNKNOWN_FIELDS);
    assert!(!error.to_string().contains("private"));
    assert_eq!(tokio::fs::read_to_string(&path).await.unwrap(), original);

    let mut independent = MemoryStore::open(&path).await.unwrap();
    let (copy, _) = independent.backup_raw_copy(Uuid::new_v4()).await.unwrap();
    assert_eq!(tokio::fs::read_to_string(&copy).await.unwrap(), original);
    independent
        .remember_kind(
            MemoryKind::Conversation,
            TurnId::new(),
            "new".into(),
            "".into(),
        )
        .await
        .unwrap();
    assert!(
        tokio::fs::read_to_string(&path)
            .await
            .unwrap()
            .starts_with(&original)
    );
    drop(independent);
    drop(stale);
    tokio::fs::remove_file(copy).await.unwrap();
    super::tests::remove_test_files(&path).await;
}

#[tokio::test]
async fn scoped_exports_and_role_backups_only_block_affected_profiles() {
    let path = path();
    let safe = path.with_extension("safe.jsonl");
    let risky = path.with_extension("risky.jsonl");
    let id = Uuid::new_v4();
    let mut candidate = imported("other", id);
    candidate["candidate"]["entity"]["extra"] = json!(true);
    let original = lines(&[memory("default", false), candidate, source("other", id)]);
    tokio::fs::write(&path, &original).await.unwrap();
    let store = MemoryStore::open(&path).await.unwrap();
    assert_eq!(store.export_kind(None, &safe).await.unwrap(), 1);
    let backup = store
        .backup_snapshot("default", Uuid::new_v4())
        .await
        .unwrap();
    store.select_profile("other").await.unwrap();
    assert_eq!(
        store.export_kind(None, &risky).await.unwrap_err().message,
        ai_ex_domain::MEMORY_UNKNOWN_FIELDS
    );
    assert_eq!(
        store
            .backup_snapshot("other", Uuid::new_v4())
            .await
            .unwrap_err()
            .message,
        ai_ex_domain::MEMORY_UNKNOWN_FIELDS
    );
    assert!(!risky.exists());
    assert_eq!(tokio::fs::read_to_string(&path).await.unwrap(), original);
    drop(store);
    tokio::fs::remove_file(backup.path).await.unwrap();
    tokio::fs::remove_file(safe).await.unwrap();
    super::tests::remove_test_files(&path).await;
}

#[tokio::test]
async fn legacy_defaults_and_open_metadata_allow_normal_append_upgrade() {
    let path = path();
    let mut old = memory("default", true);
    old.as_object_mut().unwrap().remove("profile_id");
    old["legacy_metadata"] = json!({"arbitrary":{"nested":true}});
    tokio::fs::write(&path, lines(&[old.clone()]))
        .await
        .unwrap();
    let mut store = MemoryStore::open(&path).await.unwrap();
    store
        .remember_kind(
            MemoryKind::Conversation,
            TurnId::new(),
            "next".into(),
            "".into(),
        )
        .await
        .unwrap();
    let output = tokio::fs::read_to_string(&path).await.unwrap();
    let first: Value = serde_json::from_str(output.lines().next().unwrap()).unwrap();
    assert_eq!(first["legacy_metadata"], old["legacy_metadata"]);
    let backup = store.format_backup_path().await.unwrap();
    drop(store);
    tokio::fs::remove_file(backup).await.unwrap();
    super::tests::remove_test_files(&path).await;
}

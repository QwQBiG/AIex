use super::*;
use std::io::{Cursor, Write};

fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        writer
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(bytes).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn record(path: &str, bytes: &[u8]) -> Value {
    json!({"path":path,"bytes":bytes.len(),"sha256":hash_bytes(bytes),"source_url":null})
}

fn index() -> Value {
    json!({
        "schema_version":1, "project_commit":"a".repeat(40),
        "registry_archives":0, "native_archives":0, "archives":[],
        "project_archive":record(PROJECT,b"sample"),
        "build_materials":[record("build/Cargo.lock",b"current")]
    })
}

#[test]
fn rejects_unlisted_sources_wrong_commits_and_substituted_content() {
    let list = serde_json::to_vec(&index()).unwrap();
    let mut files = vec![
        (INDEX, list.as_slice()),
        (PROJECT, b"sample"),
        ("build/Cargo.lock", b"changed"),
    ];
    let mut archive = bounded_zip(zip(&files)).unwrap();
    assert!(verify_index(&mut archive, &"b".repeat(40)).is_err());
    let mut verified = verify_index(&mut archive, &"a".repeat(40)).unwrap();
    verified.project_archive.sha256.make_ascii_uppercase();
    assert_eq!(
        verified.project_archive.read(&mut archive, 6).unwrap(),
        b"sample"
    );
    assert!(verified.project_archive.read(&mut archive, 5).is_err());
    let error = verified.build_materials[0]
        .read(&mut archive, MIB)
        .unwrap_err();
    assert!(error.contains("digest mismatch"), "{error}");
    files.push(("build/run.sh", b"unexpected"));
    assert!(verify_index(&mut bounded_zip(zip(&files)).unwrap(), &"a".repeat(40)).is_err());
}

#[test]
fn build_materials_cannot_expose_private_project_paths() {
    for name in [
        "build/CONFIG.json",
        "build/Memory_DB/private-id",
        "build/assets/models/silero_vad.jit",
    ] {
        let mut list: Index = serde_json::from_value(index()).unwrap();
        list.build_materials[0].path = name.to_string();
        let mut build = bounded_zip(zip(&[("unused", b"x")])).unwrap();
        let mut project = bounded_zip(zip(&[("unused", b"x")])).unwrap();
        let error = check_materials(&mut build, &mut project, &list).unwrap_err();
        assert!(error.starts_with("project ZIP contains") && !error.contains("private-id"));
    }
}

#[test]
fn worker_inventory_matches_exact_locked_versions_and_checksums() {
    let lock = br#"
        [[package]]
        name = "worker"
        version = "1"
        [[package]]
        name = "sample"
        version = "2"
        source = "registry+https://github.com/rust-lang/crates.io-index"
        checksum = "DEAD"
    "#;
    let mut rust: RustSources = serde_json::from_value(json!({"crates":[{
        "name":"sample","version":"2","registry_checksum":"dead","source_url":"fixture"
    }]}))
    .unwrap();
    check_worker_lock(lock, &rust).unwrap();
    rust.crates[0].registry_checksum = "beef".into();
    assert!(check_worker_lock(lock, &rust).is_err());
    rust.crates[0].registry_checksum = "dead".into();
    rust.crates[0].version = "3".into();
    assert!(check_worker_lock(lock, &rust).is_err());
}

#[test]
fn duplicate_paths_cannot_disappear_from_the_zip_index() {
    let mut bytes = zip(&[("a.txt", b"A"), ("b.txt", b"B")]);
    for offset in 0..=bytes.len() - 5 {
        if &bytes[offset..offset + 5] == b"b.txt" {
            bytes[offset] = b'a';
        }
    }
    assert!(bounded_zip(bytes).is_err());
}

#[test]
fn independent_build_material_must_match_the_project_copy() {
    let mut build = bounded_zip(zip(&[("build/Cargo.lock", b"current")])).unwrap();
    let mut project = bounded_zip(zip(&[("Cargo.lock", b"earlier")])).unwrap();
    let list: Index = serde_json::from_value(index()).unwrap();
    let error = check_materials(&mut build, &mut project, &list).unwrap_err();
    assert!(error.contains("differs from the project"), "{error}");
    let mut project = bounded_zip(zip(&[("Cargo.lock", b"current")])).unwrap();
    let error = check_materials(&mut build, &mut project, &list).unwrap_err();
    assert!(error.contains("missing fixed toolchain recipes"), "{error}");
}

use super::*;
use flate2::{Compression, write::GzEncoder};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut output = GzEncoder::new(Vec::new(), Compression::fast());
    output.write_all(bytes).unwrap();
    output.finish().unwrap()
}

fn tar_files(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = tar::Builder::new(Vec::new());
    for (path, data) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        writer.append_data(&mut header, path, *data).unwrap();
    }
    writer.into_inner().unwrap()
}

fn source_zip() -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    writer.start_file("example.py", options).unwrap();
    writer.write_all(b"#!/usr/bin/python3\nexample").unwrap();
    writer.start_file("inner", options).unwrap();
    writer.write_all(b"PK\x03\x04").unwrap();
    writer
        .add_symlink("link.py", "../outside", options)
        .unwrap();
    writer.finish().unwrap().into_inner()
}

#[test]
fn source_evidence_is_separate_from_build_issues() {
    let mut inventory = Inventory::default();
    inspect("native/lib.zip", source_zip(), &mut inventory).unwrap();
    let path = format!("examples/{}.py", "a".repeat(140));
    let sources = tar_files(&[
        (&path, b"example"),
        ("tools/script", b"#!/usr/bin/env python3\n"),
        ("README.md", b"#!/usr/bin/python3"),
        ("samples/file.tar", b"nested"),
    ]);
    inspect("native/lib.tar.gz", gzip(&sources), &mut inventory).unwrap();
    let report = inventory.report();
    assert_eq!(report["archives"], 2);
    assert_eq!(report["files"], 6);
    assert_eq!(report["links"], 1);
    assert_eq!(report["python_files"], 3);
    assert_eq!(
        report["python_archives"],
        json!(["native/lib.zip", "native/lib.tar.gz"])
    );
    assert_eq!(report["nested_count"], 2);
    assert_eq!(report["nested_archives"][0]["path"], "inner");
    assert_eq!(report["issues"], json!([]));
}

#[test]
fn crate_checks_root_build_inputs_only() {
    let mut inventory = Inventory::default();
    let dev = tar_files(&[
        ("dev/Cargo.toml", b"[dev-dependencies]\npyo3='0.1'"),
        ("dev/examples/build.rs", b"synthetic fixture"),
        ("dev/tests/Cargo.toml", b"[dependencies]\npyo3='0.1'"),
    ]);
    inspect("rust/dev.crate", gzip(&dev), &mut inventory).unwrap();
    assert!(inventory.issues.is_empty());
    let lib = tar_files(&[
        (
            "lib/Cargo.toml",
            b"[target.'cfg(windows)'.build-dependencies]\napi={package='pyo3',version='0.1'}",
        ),
        (
            "lib/build.rs",
            br#"fn main() { std::process::Command::new("python3"); }"#,
        ),
    ]);
    inspect("rust/lib.crate", gzip(&lib), &mut inventory).unwrap();
    assert_eq!(inventory.issue_count, 2);
    assert_eq!(inventory.issues[0]["kind"], "cargo_binding");
    assert_eq!(inventory.issues[1]["kind"], "rust_command");
    assert!(inspect("rust/wrong.crate", gzip(&lib), &mut inventory).is_err());
    assert_eq!(inventory.archives, 2);
}

#[test]
fn custom_build_entry_is_checked_and_must_be_present() {
    let manifest = b"[package]\nbuild = 'build/main.rs'";
    let members: [(&str, &[u8]); 2] = [
        ("demo/Cargo.toml", manifest),
        (
            "demo/build/main.rs",
            br#"fn main() { std::process::Command::new("python3"); }"#,
        ),
    ];
    let mut inventory = Inventory::default();
    assert!(
        inspect(
            "demo.crate",
            gzip(&tar_files(&members[..1])),
            &mut inventory
        )
        .is_err()
    );
    inspect("demo.crate", gzip(&tar_files(&members)), &mut inventory).unwrap();
    assert_eq!(inventory.build_scripts, 1);
    assert_eq!(inventory.issues[0]["kind"], "rust_command");
    assert_eq!(inventory.issues[0]["path"], "demo.crate!/build/main.rs");
}

#[test]
fn nested_streams_and_jars_share_limits_and_leave_deeper_archives_open() {
    let gz = gzip(b"print('example')");
    let jar = source_zip();
    let tar = tar_files(&[("sample.py.gz", &gz), ("example.jar", &jar)]);
    let mut inventory = Inventory::default();
    inspect("lib.tar.gz", gzip(&tar), &mut inventory).unwrap();
    assert_eq!(inventory.nested_decoded, 2);
    assert_eq!(inventory.python_files, 2);
    assert_eq!(inventory.nested_count, 1);
    assert_eq!(inventory.nested_archives[0]["path"], "inner");
    let mut limited = Inventory {
        expanded_bytes: MAX_EXPANDED - tar.len() as u64,
        ..Inventory::default()
    };
    assert!(inspect("lib.tar.gz", gzip(&tar), &mut limited).is_err());
    assert_eq!(limited.archives, 0);
}

#[test]
fn unpinned_xz_vectors_and_truncated_nested_streams_do_not_pass() {
    let mut inventory = Inventory::default();
    let fake = tar_files(&[
        ("lzma-sys-0.1.20/Cargo.toml", b"[package]\nname='lzma-sys'"),
        ("lzma-sys-0.1.20/xz-5.2/tests/files/bad-empty.xz", b""),
    ]);
    assert!(inspect(nested::XZ_CRATE, gzip(&fake), &mut inventory).is_err());
    let mut truncated = gzip(b"payload");
    truncated.pop();
    let tar = tar_files(&[("sample.gz", &truncated)]);
    assert!(inspect("lib.tar.gz", gzip(&tar), &mut inventory).is_err());
    assert_eq!(inventory.report(), Inventory::default().report());
}

#[test]
fn corrupt_archives_do_not_publish_partial_counts() {
    let mut inventory = Inventory::default();
    let mut zip = source_zip();
    let offset = zip.windows(2).position(|w| w == b"#!").unwrap();
    zip[offset] ^= 1;
    assert!(inspect("bad.zip", zip, &mut inventory).is_err());
    let mut tar = tar_files(&[("script.py", b"pass")]);
    let mut truncated = gzip(&tar);
    truncated.pop();
    let mut trailing = gzip(&tar);
    trailing.push(0);
    tar.truncate(tar.len() - 512);
    for data in [
        truncated,
        trailing,
        gzip(&tar),
        source_zip(),
        gzip(b"not a tar"),
    ] {
        assert!(inspect("bad.tar.gz", data, &mut inventory).is_err());
    }
    assert_eq!(inventory.report(), Inventory::default().report());
}

#[test]
fn cumulative_limits_cover_metadata_and_payloads() {
    let mut inventory = Inventory {
        entries: MAX_ENTRIES - 1,
        ..Inventory::default()
    };
    assert!(inspect("lib.zip", source_zip(), &mut inventory).is_err());
    inventory.entries = 0;
    let tar = tar_files(&[("ok", b"1")]);
    inventory.expanded_bytes = MAX_EXPANDED - tar.len() as u64;
    inspect("lib.tar.gz", gzip(&tar), &mut inventory).unwrap();
    assert_eq!(inventory.expanded_bytes, MAX_EXPANDED);
    assert!(inspect("lib.zip", source_zip(), &mut inventory).is_err());
    assert_eq!(inventory.archives, 1);
}

#[test]
fn pax_paths_are_honored_but_oversized_metadata_is_rejected() {
    let archive = |name: &[u8]| {
        let mut writer = tar::Builder::new(Vec::new());
        writer.append_pax_extensions([("path", name)]).unwrap();
        let mut header = tar::Header::new_ustar();
        header.set_size(0);
        writer
            .append_data(&mut header, "short", io::empty())
            .unwrap();
        gzip(&writer.into_inner().unwrap())
    };
    let mut inventory = Inventory::default();
    inspect("lib.tar.gz", archive(b"source/example.py"), &mut inventory).unwrap();
    assert_eq!(inventory.python_files, 1);
    let oversized = archive(&vec![b'a'; MAX_METADATA as usize]);
    assert!(inspect("lib.tar.gz", oversized, &mut inventory).is_err());
    assert_eq!(inventory.archives, 1);
}

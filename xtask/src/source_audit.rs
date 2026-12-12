//! Inspect the corresponding sources without executing code or writing extracted files.

use super::{Input, NativeSources, RustSources, check_inventory, check_project_contents};
use crate::bundle_io::{Result, hash_bytes, regular_file};
use crate::catalog_build::FileRecord;
use crate::runtime_python_gate::project_source::{Budget, SourceZip, bounded_zip};
use crate::upstream_sources;
use ai_ex_model_catalog::{Artifact, ArtifactKind};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

#[cfg(test)]
#[path = "source_audit_tests.rs"]
mod tests;

pub(crate) const SOURCES: &str = "sources/corresponding-sources.zip";
const INDEX: &str = "source-inputs.json";
const PROJECT: &str = "project/source.zip";
const MIB: u64 = 1024 * 1024;

// These recipes accompany the pinned LLVM/MinGW runtime components. They are
// third-party notices and build material, never executed by the installer.
const RECIPES: [(&str, &str); 3] = [
    (
        "llvm-mingw-20240619-build-llvm.sh",
        "036fc56718948035add4f9ed3f93ba8f87b5a67a367663dd6f64fa6d095da0bd",
    ),
    (
        "llvm-mingw-20240619-build-mingw-w64.sh",
        "50bfa7581718e880df4a4f0ff1f9418ba5d4fb9bc4a8ae565885069575a56789",
    ),
    (
        "llvm-mingw-20240619-build-mingw-w64-libraries.sh",
        "38e85e3a48a75af286bd26748a928ff256db76cbb8123015bc74e85a136b75cc",
    ),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    schema_version: u16,
    project_commit: String,
    native_archives: usize,
    registry_archives: usize,
    project_archive: Record,
    archives: Vec<Record>,
    build_materials: Vec<Record>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    path: String,
    bytes: u64,
    sha256: String,
    source_url: Option<String>,
}

impl Record {
    fn as_input(&self) -> Input {
        Input {
            source: Default::default(),
            file: FileRecord {
                path: self.path.clone(),
                bytes: self.bytes,
                sha256: self.sha256.clone(),
            },
            source_url: self.source_url.clone(),
        }
    }

    fn read(&self, archive: &mut SourceZip, limit: u64) -> Result<Vec<u8>> {
        if self.bytes == 0 || self.bytes > limit {
            return Err(format!("invalid source size: {}", self.path));
        }
        let data = member(archive, &self.path, self.bytes)?;
        if data.len() as u64 != self.bytes || !hash_bytes(&data).eq_ignore_ascii_case(&self.sha256)
        {
            return Err(format!("source digest mismatch: {}", self.path));
        }
        Ok(data)
    }
}

fn member(archive: &mut SourceZip, name: &str, limit: u64) -> Result<Vec<u8>> {
    let entry = archive.by_name(name).map_err(|e| format!("{name}: {e}"))?;
    let size = entry.size();
    if !entry.is_file()
        || size > limit
        || entry
            .unix_mode()
            .is_some_and(|m| !matches!(m & 0o170000, 0 | 0o100000))
    {
        return Err(format!("invalid source member: {name}"));
    }
    let mut bytes = Vec::with_capacity(size as usize);
    entry
        .take(size + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 != size {
        return Err(format!("source member size changed: {name}"));
    }
    Ok(bytes)
}

fn verify_index(zip: &mut SourceZip, commit: &str) -> Result<Index> {
    let index: Index = serde_json::from_slice(&member(zip, INDEX, 2 * MIB)?)
        .map_err(|error| format!("invalid {INDEX}: {error}"))?;
    if index.schema_version != 1
        || index.project_commit != commit
        || index.project_archive.path != PROJECT
        || !super::project_reference(commit, index.project_archive.source_url.as_deref())
        || index.build_materials.len() > 64
        || index.archives.len() > 4096
        || zip.len() != index.archives.len() + index.build_materials.len() + 2
    {
        return Err("source inventory does not match the commit or ZIP entries".into());
    }
    for record in &index.build_materials {
        super::material_path(&record.path)?;
    }
    let mut names = HashSet::from([INDEX.to_uppercase(), PROJECT.to_uppercase()]);
    let mut remaining = 256 * MIB;
    for record in index.archives.iter().chain(&index.build_materials) {
        ai_ex_model_catalog::validate_relative_path(&record.path).map_err(|e| e.to_string())?;
        if !names.insert(record.path.to_uppercase()) {
            return Err("duplicate source inventory entry".into());
        }
        remaining = remaining
            .checked_sub(record.bytes)
            .ok_or("source inventory byte limit")?;
    }
    Ok(index)
}

fn check_materials(zip: &mut SourceZip, project: &mut SourceZip, index: &Index) -> Result<usize> {
    let mut pending: HashSet<_> = RECIPES.iter().map(|(name, _)| *name).collect();
    let mut references = 0;
    for record in &index.build_materials {
        let path = super::material_path(&record.path)?;
        let bytes = record.read(zip, 4 * MIB)?;
        if let Some((_, digest)) = RECIPES.iter().find(|(name, _)| *name == path) {
            if !record.sha256.eq_ignore_ascii_case(digest) || !pending.remove(path) {
                return Err(format!("unrecognized build recipe: {path}"));
            }
            // Preserve the optional toolchain configuration switches verbatim.
            references += std::str::from_utf8(&bytes)
                .map_err(|e| e.to_string())?
                .lines()
                .filter(|line| crate::python_gate::command_line(line))
                .count();
        } else if bytes != member(project, path, 4 * MIB)? {
            return Err(format!("build material differs from the project: {path}"));
        }
    }
    if !pending.is_empty() {
        return Err("missing fixed toolchain recipes".into());
    }
    Ok(references)
}

fn check_worker_lock(bytes: &[u8], rust: &RustSources) -> Result<()> {
    #[derive(Deserialize)]
    struct Lock {
        package: Vec<Package>,
    }
    #[derive(Deserialize)]
    struct Package {
        name: String,
        version: String,
        source: Option<String>,
        checksum: Option<String>,
    }
    let lock: Lock = toml::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?)
        .map_err(|_| "invalid worker lockfile")?;
    // The lock also covers other targets. Only the packaged registry crates
    // are required to be a subset, including each exact source checksum.
    let mut locked = HashSet::new();
    for package in lock.package {
        if package.source.as_deref()
            == Some("registry+https://github.com/rust-lang/crates.io-index")
        {
            let checksum = package.checksum.ok_or("missing registry checksum")?;
            locked.insert((package.name, package.version, checksum.to_ascii_lowercase()));
        }
    }
    for source in &rust.crates {
        if !locked.remove(&(
            source.name.clone(),
            source.version.clone(),
            source.registry_checksum.to_ascii_lowercase(),
        )) {
            return Err(format!(
                "worker source absent from lockfile: {} {}",
                source.name, source.version
            ));
        }
    }
    Ok(())
}

fn check_distribution(
    index: &Index,
    project: &mut SourceZip,
    runtime: Option<&[Artifact]>,
) -> Result<()> {
    let mut inventory = |name: &str| -> Result<Vec<u8>> {
        let bytes = member(
            project,
            &format!("docs/native-distribution/{name}"),
            4 * MIB,
        )?;
        if let Some(artifacts) = runtime {
            let expected = format!("distribution/{name}");
            let file = artifacts
                .iter()
                .find(|a| a.path == expected)
                .ok_or_else(|| format!("runtime lacks {expected}"))?;
            if file.kind != ArtifactKind::Configuration
                || file.bytes != bytes.len() as u64
                || !file.sha256.eq_ignore_ascii_case(&hash_bytes(&bytes))
            {
                return Err(format!("runtime inventory mismatch: {expected}"));
            }
        }
        Ok(bytes)
    };
    for name in super::DISTRIBUTION_FILES {
        if !matches!(name, "sources.json" | "rust-workers.json") {
            inventory(name)?;
        }
    }
    let native: NativeSources =
        serde_json::from_slice(&inventory("sources.json")?).map_err(|e| e.to_string())?;
    let rust_bytes = inventory("rust-workers.json")?;
    let rust: RustSources = serde_json::from_slice(&rust_bytes).map_err(|e| e.to_string())?;
    let manifest: Value = serde_json::from_slice(&rust_bytes).map_err(|e| e.to_string())?;
    let lock = member(project, "native-workers/Cargo.lock", 4 * MIB)?;
    if manifest["lockfile_sha256"] != hash_bytes(&lock) {
        return Err("worker lockfile does not match the archived inventory".into());
    }
    check_worker_lock(&lock, &rust)?;
    let archives: Vec<_> = index.archives.iter().map(Record::as_input).collect();
    let counts = check_inventory(&archives, &native, &rust)?;
    if counts != (index.native_archives, index.registry_archives) {
        return Err("source inventory counts are inconsistent".into());
    }
    // A self-consistent but substituted inventory is not a reviewed dependency set.
    let fixed_native = include_bytes!("../../docs/native-distribution/sources.json");
    let fixed_rust = include_bytes!("../../docs/native-distribution/rust-workers.json");
    check_inventory(
        &archives,
        &serde_json::from_slice(fixed_native).map_err(|e| e.to_string())?,
        &serde_json::from_slice(fixed_rust).map_err(|e| e.to_string())?,
    )?;
    Ok(())
}

pub(crate) fn check(
    path: &Path,
    commit: &str,
    runtime: Option<&[Artifact]>,
) -> Result<(Value, bool)> {
    let file = regular_file(path)?;
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    let mut budget = Budget::default();
    if !budget.take_source(size) {
        return Err("corresponding sources ZIP exceeds inspection budget".into());
    }
    let mut data = Vec::with_capacity(size as usize);
    file.take(size + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 != size {
        return Err("source ZIP size changed during inspection".into());
    }
    inspect(data, commit, &mut budget, runtime)
}

pub(crate) fn inspect(
    data: Vec<u8>,
    commit: &str,
    budget: &mut Budget,
    runtime: Option<&[Artifact]>,
) -> Result<(Value, bool)> {
    let mut zip = bounded_zip(data)?;
    budget.take_entries(zip.len())?;
    let index = verify_index(&mut zip, commit)?;
    if !budget.take_project(index.project_archive.bytes) {
        return Err("project source ZIP exceeds remaining inspection budget".into());
    }
    let mut project = bounded_zip(index.project_archive.read(&mut zip, 128 * MIB)?)?;
    if project.comment() != commit.as_bytes() {
        return Err("source archive does not contain the requested Git commit".into());
    }
    check_distribution(&index, &mut project, runtime)?;
    let references = check_materials(&mut zip, &mut project, &index)?;
    let python_files = project
        .file_names()
        .filter(|path| path.to_ascii_lowercase().ends_with(".py"))
        .count();
    let (project_report, project_ok) = match check_project_contents(&mut project, commit, budget) {
        Ok(result) => result,
        Err(error) => (json!({"status":"failed", "error":error}), false),
    };
    drop(project);
    let mut inventory = upstream_sources::Inventory::default();
    for record in &index.archives {
        let data = record.read(&mut zip, 64 * MIB)?;
        upstream_sources::inspect(&record.path, data, &mut inventory)
            .map_err(|error| format!("{}: {error}", record.path))?;
    }
    let upstream = inventory.report();
    let failed =
        project_report["status"] == "failed" || python_files > 0 || upstream["issue_count"] != 0;
    let passed = !failed && project_ok && upstream["nested_count"] == 0;
    let status = if failed {
        "failed"
    } else if passed {
        "passed_for_scope"
    } else {
        "incomplete"
    };
    Ok((
        json!({
            "archive": SOURCES, "status":status, "project_commit":commit,
            "project":project_report, "project_python_files":python_files,
            "build_materials":index.build_materials.len(),
            "pinned_toolchain_recipe_references":references,
            "verified_native_archives":index.native_archives,
            "verified_registry_archives":index.registry_archives,
            "upstream":upstream,
            "scope":"Fixed source archive bytes, project source gate, build inputs and upstream source inventory. Upstream examples and toolchain options are not active application dependencies.",
            "limitations":"No code was executed. Dynamic dependencies, a clean build and actual device behavior require separate verification."
        }),
        passed,
    ))
}

//! Inventory pinned upstream sources in memory. Only crate build inputs are
//! checked as dependencies. Upstream examples and tests remain source evidence.

use std::io::{self, Read};

use flate2::bufread::GzDecoder;
use serde_json::{Value, json};
use tar::EntryType;

use crate::python_gate;
use crate::runtime_python_gate::project_source::bounded_zip;

#[path = "upstream_nested.rs"]
mod nested;

#[cfg(test)]
#[path = "upstream_sources_tests.rs"]
mod tests;

type Result<T> = std::result::Result<T, String>;

const MAX_ENTRIES: usize = 400_000;
const MAX_EXPANDED: u64 = 2 * 1024 * 1024 * 1024;
const MAX_BUILD_TEXT: u64 = 2 * 1024 * 1024;
const MAX_METADATA: u64 = 64 * 1024;
const MAX_LIST: usize = 256;

#[derive(Default)]
pub(crate) struct Inventory {
    archives: usize,
    entries: usize,
    files: usize,
    build_scripts: usize,
    bytes: u64,
    expanded_bytes: u64,
    links: usize,
    python_files: usize,
    python_archive_count: usize,
    python_archives: Vec<String>,
    nested_count: usize,
    nested_decoded: usize,
    pinned_negative_vectors: usize,
    nested_archives: Vec<Value>,
    issue_count: usize,
    issues: Vec<Value>,
}

impl Inventory {
    pub(crate) fn report(&self) -> Value {
        json!({
            "archives": self.archives, "entries": self.entries, "files": self.files,
            "build_scripts_checked": self.build_scripts,
            "bytes": self.bytes, "expanded_bytes": self.expanded_bytes, "links": self.links,
            "python_files": self.python_files, "python_archive_count": self.python_archive_count,
            "python_archives": self.python_archives, "nested_count": self.nested_count,
            "nested_archives": self.nested_archives, "issue_count": self.issue_count,
            "nested_decoded": self.nested_decoded, "pinned_negative_vectors": self.pinned_negative_vectors,
            "issues": self.issues, "list_limit": MAX_LIST,
        })
    }

    fn commit(&mut self, path: &str, current: Self) {
        self.archives += 1;
        self.entries = current.entries;
        self.expanded_bytes = current.expanded_bytes;
        self.files += current.files;
        self.build_scripts += current.build_scripts;
        self.bytes += current.bytes;
        self.links += current.links;
        self.python_files += current.python_files;
        if current.python_files > 0 {
            self.python_archive_count += 1;
            if self.python_archives.len() < MAX_LIST {
                self.python_archives.push(path.to_string());
            }
        }
        self.nested_count += current.nested_count;
        self.nested_decoded += current.nested_decoded;
        self.pinned_negative_vectors += current.pinned_negative_vectors;
        self.nested_archives.extend(
            current
                .nested_archives
                .into_iter()
                .take(MAX_LIST - self.nested_archives.len()),
        );
        self.issue_count += current.issue_count;
        self.issues.extend(
            current
                .issues
                .into_iter()
                .take(MAX_LIST - self.issues.len()),
        );
    }
}

struct Scan<'a> {
    archive: &'a str,
    crate_root: Option<&'a str>,
    manifest: bool,
    build_script: Option<String>,
    build_required: bool,
    stats: Inventory,
    nested: nested::Pending,
}

pub(crate) fn inspect(path: &str, data: Vec<u8>, inventory: &mut Inventory) -> Result<()> {
    if path.len() > 4096 || data.len() > 192 * 1024 * 1024 {
        return Err("upstream source exceeds input limit".into());
    }
    // Carry only the cumulative budget counters across archives. Publish this
    // archive's observations once all headers, data and trailers have passed.
    let mut scan = Scan {
        archive: path,
        crate_root: path
            .rsplit('/')
            .next()
            .and_then(|name| name.strip_suffix(".crate")),
        manifest: false,
        build_script: Some("build.rs".into()),
        build_required: false,
        nested: nested::Pending::default(),
        stats: Inventory {
            entries: inventory.entries,
            expanded_bytes: inventory.expanded_bytes,
            ..Inventory::default()
        },
    };
    let data_digest = if path == nested::XZ_CRATE {
        crate::bundle_io::hash_bytes(&data)
    } else {
        String::new()
    };
    if path.ends_with(".zip") && data.starts_with(b"PK\x03\x04") {
        scan.zip(data)?;
    } else if (scan.crate_root.is_some() || path.ends_with(".tar.gz") || path.ends_with(".tgz"))
        && data.starts_with(b"\x1f\x8b")
    {
        scan.tar_gz(&data)?;
    } else {
        return Err("unsupported or mismatched upstream source format".into());
    }
    if scan.stats.files == 0 || (scan.crate_root.is_some() && !scan.manifest) {
        return Err("missing upstream source files or crate manifest".into());
    }
    if scan.build_required && scan.stats.build_scripts != 1 {
        return Err("declared crate build script was not inspected".into());
    }
    scan.inspect_nested(&data_digest)?;
    inventory.commit(path, scan.stats);
    Ok(())
}

fn read_error(error: impl std::fmt::Display) -> String {
    format!("cannot read upstream source: {error}")
}

enum Member {
    Regular,
    Directory,
    Link,
}

// Raw iteration lets us charge and cap each metadata record *before* the
// archive reader could allocate a long path or an extended header for us.
#[derive(Default)]
struct Extensions {
    path: Option<String>,
    pending: bool,
}

impl Extensions {
    fn set_path(&mut self, value: &[u8]) -> Result<()> {
        if self.path.is_some() || value.is_empty() || value.len() > 4096 {
            return Err("invalid or duplicate tar path override".into());
        }
        self.path = Some(std::str::from_utf8(value).map_err(read_error)?.to_string());
        Ok(())
    }

    fn read(&mut self, kind: EntryType, data: &[u8]) -> Result<()> {
        self.pending |= kind != EntryType::XGlobalHeader;
        if kind == EntryType::GNULongName {
            return self.set_path(data.strip_suffix(&[0]).unwrap_or(data));
        }
        if kind == EntryType::GNULongLink {
            return Ok(()); // Link targets are never resolved.
        }
        if !data.ends_with(b"\n")
            || data.starts_with(b"\n")
            || data.windows(2).any(|w| w == b"\n\n")
        {
            return Err("invalid PAX header".into());
        }
        for field in tar::PaxExtensions::new(data) {
            let field = field.map_err(read_error)?;
            match field.key().map_err(read_error)? {
                "path" if kind == EntryType::XHeader => self.set_path(field.value_bytes())?,
                "path" | "size" => return Err("unsupported tar path or size override".into()),
                key if key.starts_with("GNU.sparse.") => {
                    return Err("sparse tar entries unsupported".into());
                }
                _ => {}
            }
        }
        Ok(())
    }
}

impl Scan<'_> {
    fn tar_gz(&mut self, data: &[u8]) -> Result<()> {
        let start = self.stats.expanded_bytes;
        let limit = MAX_EXPANDED - start + 1;
        let mut archive = tar::Archive::new(GzDecoder::new(data).take(limit));
        let mut extensions = Extensions::default();
        for entry in archive.entries().map_err(read_error)?.raw(true) {
            let mut entry = entry.map_err(read_error)?;
            let size = entry.size();
            if size > MAX_EXPANDED {
                return Err("upstream tar entry too large".into());
            }
            self.charge(512 + size.next_multiple_of(512))?;
            let kind = entry.header().entry_type();
            let member = match kind {
                EntryType::Regular | EntryType::Continuous => Member::Regular,
                EntryType::Link | EntryType::Symlink => Member::Link,
                EntryType::Directory => Member::Directory,
                EntryType::GNULongName
                | EntryType::GNULongLink
                | EntryType::XHeader
                | EntryType::XGlobalHeader => {
                    if size > MAX_METADATA {
                        return Err("upstream tar metadata too large".into());
                    }
                    let mut record = vec![0; size as usize];
                    entry.read_exact(&mut record).map_err(read_error)?;
                    extensions.read(kind, &record)?;
                    continue;
                }
                _ => return Err("unsupported tar source member".into()),
            };
            let name = match extensions.path.take() {
                Some(path) => path,
                None => String::from_utf8(entry.path_bytes().into_owned()).map_err(read_error)?,
            };
            extensions.pending = false;
            self.member(&name, member, size, entry)?;
        }
        // tar accepts EOF without the mandatory two zero records and stops
        // after the first zero header. Drain through gzip's CRC and size check.
        let mut reader = archive.into_inner();
        let mut tail = [0; 8192];
        loop {
            let n = reader.read(&mut tail).map_err(read_error)?;
            if n == 0 {
                break;
            }
            if tail[..n].iter().any(|byte| *byte != 0) {
                return Err("nonzero data after tar end".into());
            }
        }
        let total = start + (limit - reader.limit());
        if extensions.pending
            || total > MAX_EXPANDED
            || total < self.stats.expanded_bytes + 1024
            || !(total - start).is_multiple_of(512)
            || !reader.into_inner().into_inner().is_empty()
        {
            return Err("incomplete, oversized or trailing upstream tar data".into());
        }
        self.stats.expanded_bytes = total;
        Ok(())
    }

    fn charge(&mut self, bytes: u64) -> Result<()> {
        if self.stats.entries >= MAX_ENTRIES || bytes > MAX_EXPANDED - self.stats.expanded_bytes {
            return Err("upstream entry or expansion budget exhausted".into());
        }
        self.stats.entries += 1;
        self.stats.expanded_bytes += bytes;
        Ok(())
    }

    fn zip(&mut self, data: Vec<u8>) -> Result<()> {
        let mut archive = bounded_zip(data)?;
        for index in 0..archive.len() {
            let mut file = archive.by_index(index).map_err(read_error)?;
            let size = file.size();
            self.charge(size)?;
            let path = std::str::from_utf8(file.name_raw())
                .map_err(read_error)?
                .to_owned();
            let kind = if file.is_symlink() {
                Member::Link
            } else if file.is_dir() {
                Member::Directory
            } else if matches!(file.unix_mode().unwrap_or(0) & 0o170000, 0 | 0o100000) {
                Member::Regular
            } else {
                return Err("unsupported ZIP source member".into());
            };
            self.member(&path, kind, size, &mut file)?;
        }
        Ok(())
    }

    fn member(&mut self, path: &str, kind: Member, size: u64, reader: impl Read) -> Result<()> {
        let path = path.strip_prefix("./").unwrap_or(path);
        if path.len() > 4096
            || path.starts_with('/')
            || path.contains(['\\', '\0'])
            || path.split('/').any(|segment| segment == "..")
        {
            return Err("invalid upstream member path".into());
        }
        let relative = if let Some(root) = self.crate_root {
            let (prefix, name) = path.split_once('/').ok_or("missing crate prefix")?;
            if prefix != root {
                return Err("inconsistent crate prefix".into());
            }
            Some(name)
        } else {
            None
        };
        // Reading one byte beyond the advertised size detects underreported
        // ZIP lengths and ensures that the ZIP decoder validates the CRC.
        let mut input = reader.take(size + 1);
        let mut prefix = [0u8; 512];
        let header = &mut prefix[..size.min(512) as usize];
        input.read_exact(header).map_err(read_error)?;
        let mut read = header.len() as u64;
        let nested = python_gate::archive_name(path) || python_gate::archive_signature(header);
        let mut captured = false;
        if let Some(name) =
            relative.filter(|n| *n == "Cargo.toml" || self.build_script.as_deref() == Some(*n))
        {
            if !matches!(kind, Member::Regular) || size > MAX_BUILD_TEXT {
                return Err("invalid or oversized crate build input".into());
            }
            let mut text = header.to_vec();
            read += input.read_to_end(&mut text).map_err(read_error)? as u64;
            self.build_input(name, std::str::from_utf8(&text).map_err(read_error)?)?;
        } else if nested
            && matches!(kind, Member::Regular)
            && self.nested.accepts(header, path, size)
        {
            let mut data = header.to_vec();
            read += input.read_to_end(&mut data).map_err(read_error)? as u64;
            self.nested.push(path, data);
            captured = true;
        } else {
            read += io::copy(&mut input, &mut io::sink()).map_err(read_error)?;
        }
        if read != size {
            return Err("upstream source length mismatch".into());
        }
        match kind {
            Member::Directory if size != 0 => return Err("non-empty directory entry".into()),
            Member::Directory => return Ok(()),
            Member::Link => {
                self.stats.links += 1;
                return Ok(());
            }
            Member::Regular => {}
        }
        self.stats.files += 1;
        self.stats.bytes += size;
        if python_gate::artifact_name(path) || python_gate::python_shebang_for_path(path, header) {
            self.stats.python_files += 1;
        }
        if nested && !captured {
            self.stats.nested_count += 1;
            if self.stats.nested_archives.len() < MAX_LIST {
                self.stats.nested_archives.push(json!({
                    "archive": self.archive, "path": path, "bytes": size,
                }));
            }
        }
        Ok(())
    }

    fn build_input(&mut self, name: &str, source: &str) -> Result<()> {
        let mut issues = Vec::new();
        let path = format!("{}!/{name}", self.archive);
        if name == "Cargo.toml" {
            if self.manifest {
                return Err("duplicate crate manifest".into());
            }
            self.manifest = true;
            let manifest: toml::Value =
                toml::from_str(source).map_err(|_| "cannot parse upstream crate manifest")?;
            if let Some(build) = manifest.get("package").and_then(|p| p.get("build")) {
                let path = match build {
                    toml::Value::Boolean(false) => None,
                    toml::Value::Boolean(true) => Some("build.rs"),
                    toml::Value::String(name) => Some(name.strip_prefix("./").unwrap_or(name)),
                    _ => return Err("invalid build script in crate manifest".into()),
                };
                if self.stats.build_scripts != 0 && self.build_script.as_deref() != path {
                    return Err("crate build script differs from manifest".into());
                }
                self.build_script = path.map(str::to_owned);
                self.build_required = path.is_some();
            }
            let mut check_dependencies = |table: &toml::Value| {
                for key in ["dependencies", "build-dependencies", "build_dependencies"] {
                    if let Some(deps) = table.get(key) {
                        python_gate::check_toml(deps, &mut issues, "");
                    }
                }
            };
            check_dependencies(&manifest);
            if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
                for target in targets.values() {
                    check_dependencies(target);
                }
            }
            if !issues.is_empty() {
                issues =
                    vec![json!({"kind": "cargo_binding", "path": path, "count": issues.len()})];
            }
        } else {
            if self.stats.build_scripts != 0 {
                return Err("duplicate crate build script".into());
            }
            self.stats.build_scripts += 1;
            python_gate::check_rust(source, &mut issues, &path)?;
        }
        self.stats.issue_count += issues.len();
        self.stats.issues.extend(issues);
        Ok(())
    }
}

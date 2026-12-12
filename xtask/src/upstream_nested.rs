//! Inspect one layer of upstream test data after the parent archive has
//! passed its trailer checks. Deeper or unsupported archives remain open.

use super::{MAX_EXPANDED, Member, Result, Scan, read_error};
use crate::bundle_io::hash_bytes;
use std::io::Read;

pub(super) const XZ_CRATE: &str = "rust/lzma-sys-0.1.20.crate";
const XZ_DIGEST: &str = "5fda04ab3764e6cde78b9974eec4f779acaba7c4e84b36eca3cf77c581b85d27";
const TEST_ROOT: &str = "lzma-sys-0.1.20/xz-5.2/tests/files/";
const NEGATIVE_DIGEST: &str = "f4775f714f013a574394398335a4c99ed5196b72db4539d0bb60cc452a544ee8";

#[derive(Default)]
pub(super) struct Pending {
    items: Vec<(String, Vec<u8>)>,
    size: u64,
    inspecting: bool,
}

fn zip_header(header: &[u8]) -> bool {
    header.starts_with(b"PK\x03\x04") || header.starts_with(b"PK\x05\x06")
}

impl Pending {
    pub(super) fn accepts(&self, header: &[u8], path: &str, size: u64) -> bool {
        !self.inspecting
            && self.items.len() < 128
            && self.size + size <= 16 * 1024 * 1024
            && ((size >= 22 && zip_header(header))
                || header.starts_with(b"\x1f\x8b")
                || header.starts_with(b"BZh")
                || path.ends_with(".xz"))
    }

    pub(super) fn push(&mut self, path: &str, bytes: Vec<u8>) {
        self.size += bytes.len() as u64;
        self.items.push((path.to_owned(), bytes));
    }
}

impl Scan<'_> {
    pub(super) fn inspect_nested(&mut self, digest: &str) -> Result<()> {
        self.crate_root = None;
        self.nested.inspecting = true;
        let pinned = self.archive == XZ_CRATE && digest == XZ_DIGEST;
        let mut negatives = Vec::new();
        let mut positives = 0;
        for (path, data) in std::mem::take(&mut self.nested.items) {
            if zip_header(&data) {
                self.zip(data)?;
            } else if data.starts_with(b"\x1f\x8b") {
                self.stream(&path, flate2::read::MultiGzDecoder::new(data.as_slice()))?;
            } else if data.starts_with(b"BZh") {
                self.stream(&path, bzip2::read::MultiBzDecoder::new(data.as_slice()))?;
            } else {
                // Only the pinned corpus may set an XZ dictionary size.
                let name = path
                    .strip_prefix(TEST_ROOT)
                    .filter(|_| pinned)
                    .ok_or_else(|| format!("unrecognized XZ input: {path}"))?;
                if name.starts_with("bad-") || name.starts_with("unsupported-") {
                    negatives.push(format!("{path}:{}\n", hash_bytes(&data)));
                    continue;
                }
                if !name.starts_with("good-") {
                    return Err(format!("unexpected XZ vector: {name}"));
                }
                self.stream(&path, lzma_rust2::XzReader::new(data.as_slice(), true))?;
                positives += 1;
            }
            self.stats.nested_decoded += 1;
        }
        if pinned {
            // XZ's tests/files/README specifies deliberately malformed and
            // unsupported inputs. Verify these as bytes, never as decoded data.
            negatives.sort_unstable();
            if positives != 21
                || negatives.len() != 42
                || hash_bytes(negatives.concat().as_bytes()) != NEGATIVE_DIGEST
            {
                return Err("XZ test corpus differs from the reviewed set".into());
            }
            self.stats.pinned_negative_vectors = negatives.len();
        }
        Ok(())
    }

    fn stream(&mut self, path: &str, reader: impl Read) -> Result<()> {
        let limit = (8 * 1024 * 1024).min(MAX_EXPANDED - self.stats.expanded_bytes);
        let mut output = Vec::new();
        reader
            .take(limit + 1)
            .read_to_end(&mut output)
            .map_err(|e| format!("{path}: {}", read_error(e)))?;
        let size = output.len() as u64;
        if size > limit {
            return Err("nested source stream exceeds expansion limit".into());
        }
        self.charge(size)?;
        let name = path.rsplit_once('.').map_or(path, |(base, _)| base);
        self.member(name, Member::Regular, size, output.as_slice())
    }
}

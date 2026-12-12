//! Explicit Windows cleanup. Preflight all five targets before marking any
//! object for deletion. The read-only inventory is never accepted as input.

use super::{Entry, GitStatus, Result, scan};
use ai_ex_platform_windows::available_disk_space;
use ai_ex_platform_windows::build_activity::{
    active_build_count, pin_cache_entry, remove_pinned_entry,
};
use serde_json::{Value, json};
use std::fs::File;
use std::path::{Path, PathBuf};

pub(super) fn require_idle() -> Result<()> {
    match active_build_count() {
        Ok(0) => Ok(()),
        Ok(_) => Err("Stop all Cargo, rustc and Clippy builds before cache cleanup.".into()),
        Err(error) => Err(format!("cannot check active builds: {error}")),
    }
}

pub(super) fn run(
    root: &Path,
    git_status: impl Fn(&str) -> Result<GitStatus>,
    mut require_idle: impl FnMut() -> Result<()>,
) -> Result<(Value, bool)> {
    require_idle()?;
    let before = available_disk_space(root).map_err(|error| error.to_string())?;
    let mut ancestors = Vec::new();
    let mut targets: Vec<Vec<(PathBuf, File)>> = Vec::new();
    let (mut report, passed) = scan(root, git_status, &mut |path, entry| {
        let handle = pin_cache_entry(path, entry != Entry::File, entry != Entry::Ancestor)
            .map_err(|error| format!("cannot secure {}: {error}", path.display()))?;
        if entry == Entry::Ancestor {
            ancestors.push(handle);
        } else {
            if entry == Entry::Target {
                targets.push(Vec::new());
            }
            targets
                .last_mut()
                .ok_or("cache entry outside registered target")?
                .push((path.to_owned(), handle));
        }
        Ok(())
    })?;
    if !passed {
        report["mode"] = json!("cleanup_refused");
        return Ok((report, false));
    }
    for target in targets {
        require_idle()?;
        // Preorder reversed: children are closed before their parent. An
        // unexpected new child makes directory deletion fail without touching it.
        for (path, handle) in target.into_iter().rev() {
            remove_pinned_entry(handle)
                .map_err(|error| format!("cleanup stopped at {}: {error}", path.display()))?;
        }
    }
    let after = available_disk_space(root).ok();
    report["mode"] = json!("cleaned");
    report["active_builds"] = json!(0);
    report["before_free_bytes"] = json!(before);
    report["after_free_bytes"] = json!(after);
    report["free_increase_bytes"] =
        json!(after.map(|bytes| i128::from(bytes) - i128::from(before)));
    report["limitations"] = json!(
        "targets are pre-cleanup counts; other processes may change disk space. A build or filesystem error during cleanup can leave some entries removed"
    );
    Ok((report, true))
}

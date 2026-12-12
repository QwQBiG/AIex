//! Shared development commands. The bootstrap binary needs no distribution stack.
#![forbid(unsafe_code)]

mod build_cache_inventory;
mod dev_plan;
mod dev_run;

use std::ffi::OsString;
use std::path::Path;

use serde_json::Value;

pub use dev_plan::{DEFAULT_JOBS, DEFAULT_MINIMUM_FREE_GIB};
pub use dev_run::Outcome;

pub fn preview(options: &[OsString]) -> Result<(Value, bool), String> {
    dev_plan::prepare(options).map(|(_, report)| (report, true))
}

pub fn develop(options: &[OsString]) -> Result<Outcome, String> {
    let (root, report) = dev_plan::prepare(options)?;
    dev_run::ensure_not_running_from_build_output(&root)?;
    dev_run::run(&root, &report)
}

/// Packaging only builds the named release executables, never the running tool.
pub fn build_portable(options: &[OsString]) -> Result<Outcome, String> {
    let (root, report) = dev_plan::prepare(options)?;
    dev_run::run(&root, &report)
}

pub fn cache_command(args: &[OsString]) -> Result<(Value, bool), String> {
    match args {
        [command, project, path]
            if command == "cache-inventory" && project == "--project" && !path.is_empty() =>
        {
            build_cache_inventory::inspect(Path::new(path))
        }
        [command, project, path, apply]
            if command == "cache-clean"
                && project == "--project"
                && !path.is_empty()
                && apply == "--apply" =>
        {
            build_cache_inventory::clean(Path::new(path))
        }
        _ => Err(
            "expected cache-inventory --project <root> or cache-clean --project <root> --apply"
                .into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_requires_an_explicit_trailing_apply() {
        for args in [
            &["cache-clean", "--project", "missing"][..],
            &["cache-clean", "--apply", "--project", "missing"],
            &["cache-inventory", "--project", "missing", "--apply"],
        ] {
            let options: Vec<_> = args.iter().map(OsString::from).collect();
            let error = cache_command(&options).unwrap_err();
            assert!(error.starts_with("expected cache-inventory"), "{error}");
        }
    }
}

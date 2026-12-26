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

/// Hash an archive or a worker library without loading the whole file into memory.
#[cfg(any(feature = "distribution", feature = "ci"))]
pub fn hash_reader(reader: &mut impl std::io::Read) -> Result<(u64, String), String> {
    use ring::digest::{Context, SHA256};

    let mut context = Context::new(&SHA256);
    let mut bytes = 0;
    let mut buffer = [0; 64 * 1024];
    loop {
        let count = reader
            .read(&mut buffer)
            .map_err(|error| error.to_string())?;
        if count == 0 {
            break;
        }
        context.update(&buffer[..count]);
        bytes += count as u64;
    }
    Ok((bytes, bases::Base16Lower::encode(context.finish().as_ref())))
}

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

    #[cfg(any(feature = "distribution", feature = "ci"))]
    #[test]
    fn streamed_hash_includes_the_final_partial_block() {
        let input = vec![0xa5; 64 * 1024 + 3];
        let (length, hex) = hash_reader(&mut input.as_slice()).unwrap();
        assert_eq!(length, input.len() as u64);
        assert_eq!(
            hex,
            "66ffc301fb48c9c55a83adcda8c80453476762bd2f183a9dda7568239984e505"
        );
    }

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

use super::*;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn fixture() -> PathBuf {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let root =
        std::env::temp_dir().join(format!("aiex-cache-inventory-{}-{id}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir_all(root.join(TARGETS[0])).unwrap();
    root
}

fn clean_fixture(root: &Path) {
    if root.join(TARGETS[0]).try_exists().unwrap() {
        fs::remove_dir(root.join(TARGETS[0])).unwrap();
    }
    fs::remove_dir(root.join("target/debug")).unwrap();
    fs::remove_dir(root.join("target")).unwrap();
    fs::remove_dir(root).unwrap();
}

fn ignored(_: &str) -> Result<GitStatus> {
    Ok(GitStatus {
        tracked: Vec::new(),
        ignored: true,
    })
}

#[test]
fn reports_clean_inventory_without_mutating_cache() {
    let root = fixture();
    fs::write(root.join(TARGETS[0]).join("query-cache.bin"), b"fixture").unwrap();
    let (report, passed) = inventory(&root, ignored).unwrap();
    assert!(passed);
    assert_eq!(report["targets"][0]["files"], 1);
    assert!(report["issues"].as_array().unwrap().is_empty());
    assert!(root.join(TARGETS[0]).join("query-cache.bin").is_file());
    fs::remove_file(root.join(TARGETS[0]).join("query-cache.bin")).unwrap();
    clean_fixture(&root);
}

#[test]
fn reports_only_fixed_targets_and_unexpected_files() {
    let root = fixture();
    let cache = root.join(TARGETS[0]);
    fs::write(cache.join("work-products.bin"), b"fixture").unwrap();
    fs::write(cache.join("private-model.wav"), b"fixture").unwrap();
    let (report, passed) = inventory(&root, ignored).unwrap();
    assert!(!passed);
    assert_eq!(report["mode"], "read_only");
    assert_eq!(report["targets"].as_array().unwrap().len(), 5);
    assert_eq!(report["targets"][0]["files"], 2);
    assert_eq!(report["targets"][0]["bytes"], 14);
    assert_eq!(report["targets"][1]["state"], "missing");
    assert!(report["issues"].as_array().unwrap().iter().any(|issue| {
        issue["kind"] == "unexpected_file"
            && issue["path"]
                .as_str()
                .unwrap()
                .ends_with("private-model.wav")
    }));
    assert!(cache.join("work-products.bin").is_file());
    assert!(cache.join("private-model.wav").is_file());
    fs::remove_file(cache.join("work-products.bin")).unwrap();
    fs::remove_file(cache.join("private-model.wav")).unwrap();
    clean_fixture(&root);
}

#[test]
fn refuses_tracked_or_not_ignored_targets() {
    let root = fixture();
    let (report, passed) = inventory(&root, |relative| {
        Ok(GitStatus {
            tracked: if relative == TARGETS[0] {
                vec!["target/debug/incremental/tracked.rs".into()]
            } else {
                Vec::new()
            },
            ignored: relative != TARGETS[0],
        })
    })
    .unwrap();
    assert!(!passed);
    let issues = report["issues"].as_array().unwrap();
    assert!(issues.iter().any(|issue| issue["kind"] == "tracked"));
    assert!(issues.iter().any(|issue| issue["kind"] == "not_ignored"));
    clean_fixture(&root);
}

#[cfg(windows)]
#[test]
fn reports_junction_without_visiting_its_target() {
    let root = fixture();
    let outside = root.join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("private.wav"), b"fixture").unwrap();
    let link = root
        .join("target")
        .join("debug")
        .join("incremental")
        .join("junction");
    let command = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join("cmd.exe");
    let output = Command::new(command)
        .args(["/d", "/c", "mklink", "/J"])
        .arg(&link)
        .arg(&outside)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let (report, passed) = inventory(&root, ignored).unwrap();
    assert!(!passed);
    assert_eq!(report["targets"][0]["files"], 0);
    assert!(
        report["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["kind"] == "link")
    );
    assert!(outside.join("private.wav").is_file());
    let (_, passed) = cleanup::run(&root, ignored, || Ok(())).unwrap();
    assert!(!passed);
    assert!(outside.join("private.wav").is_file());
    fs::remove_dir(&link).unwrap();
    fs::remove_file(outside.join("private.wav")).unwrap();
    fs::remove_dir(&outside).unwrap();
    clean_fixture(&root);
}

#[cfg(windows)]
#[test]
fn removes_only_pinned_incremental_files_and_empty_directories() {
    let root = fixture();
    let target = root.join(TARGETS[0]);
    let nested = target.join("crate-a").join("session");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("query-cache.bin"), b"cache").unwrap();
    fs::write(target.join("crate-a/session.lock"), b"").unwrap();
    let sibling = root.join("target/debug/unrelated.bin");
    fs::write(&sibling, b"keep").unwrap();
    let (report, passed) = cleanup::run(&root, ignored, || Ok(())).unwrap();
    assert!(passed);
    assert_eq!(report["mode"], "cleaned");
    assert_eq!(report["logical_cache_bytes"], 5);
    assert!(!target.try_exists().unwrap());
    assert_eq!(fs::read(&sibling).unwrap(), b"keep");
    fs::remove_file(sibling).unwrap();
    clean_fixture(&root);
}

#[cfg(windows)]
#[test]
fn unsafe_or_locked_later_target_blocks_all_removal() {
    use std::os::windows::fs::OpenOptionsExt;

    let root = fixture();
    let cache = root.join(TARGETS[0]).join("cache.bin");
    fs::write(&cache, b"keep").unwrap();
    let second = root.join(TARGETS[1]);
    fs::create_dir_all(&second).unwrap();
    let unexpected = second.join("private.wav");
    fs::write(&unexpected, b"private").unwrap();
    let (_, passed) = cleanup::run(&root, ignored, || Ok(())).unwrap();
    assert!(!passed);
    assert_eq!(fs::read(&cache).unwrap(), b"keep");
    assert_eq!(fs::read(&unexpected).unwrap(), b"private");
    fs::remove_file(unexpected).unwrap();

    let lock = second.join("in-use.lock");
    let lease = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(&lock)
        .unwrap();
    assert!(cleanup::run(&root, ignored, || Ok(())).is_err());
    assert_eq!(fs::read(&cache).unwrap(), b"keep");
    drop(lease);
    fs::remove_file(lock).unwrap();
    for directory in second.ancestors().take_while(|path| *path != root) {
        fs::remove_dir(directory).unwrap();
    }
    fs::remove_file(cache).unwrap();
    clean_fixture(&root);
}

#[cfg(windows)]
#[test]
fn refuses_new_build_or_unplanned_child_after_preflight() {
    let root = fixture();
    let target = root.join(TARGETS[0]);
    let mut calls = 0;
    let result = cleanup::run(&root, ignored, || {
        calls += 1;
        if calls > 1 {
            Err("busy".into())
        } else {
            Ok(())
        }
    });
    assert_eq!(result.unwrap_err(), "busy");
    assert!(target.is_dir());
    let new_file = target.join("new.bin");
    let mut calls = 0;
    let result = cleanup::run(&root, ignored, || {
        calls += 1;
        if calls == 2 {
            fs::write(&new_file, b"keep").unwrap();
        }
        Ok(())
    });
    assert!(result.is_err());
    assert_eq!(fs::read(&new_file).unwrap(), b"keep");
    fs::remove_file(new_file).unwrap();
    clean_fixture(&root);
}

#[cfg(unix)]
#[test]
fn reports_symlink_without_visiting_its_target() {
    use std::os::unix::fs::symlink;
    let root = fixture();
    let outside = root.join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("private.wav"), b"fixture").unwrap();
    let link = root.join(TARGETS[0]).join("link");
    symlink(&outside, &link).unwrap();
    let (report, passed) = inventory(&root, ignored).unwrap();
    assert!(!passed);
    assert_eq!(report["targets"][0]["files"], 0);
    assert!(
        report["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["kind"] == "link")
    );
    assert!(outside.join("private.wav").is_file());
    fs::remove_file(&link).unwrap();
    fs::remove_file(outside.join("private.wav")).unwrap();
    fs::remove_dir(&outside).unwrap();
    clean_fixture(&root);
}

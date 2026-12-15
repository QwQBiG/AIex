use super::container::{docker, image};
use super::{Command, Path, PathBuf, Value, append, env, fs, hash, run, temp};

fn json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn libraries(dir: &Path) {
    let metadata = json(Path::new("docs/native-distribution/runtime-files.json"));
    let mut runtimes = metadata["runtimes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|runtime| runtime["id"] == "sherpa-onnx" && runtime["version"] == "1.13.8");
    let files = runtimes.next().unwrap()["files"].as_array().unwrap();
    assert!(runtimes.next().is_none());
    assert_eq!(files.len(), 4);
    let root = PathBuf::from(env::var_os("SHERPA_ONNX_LIB_DIR").unwrap());
    for file in files {
        let name = file["path"].as_str().unwrap();
        let stem = name.strip_suffix(".dll").unwrap();
        assert!(
            !stem.is_empty()
                && stem
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        );
        let src = root.join(name);
        assert_eq!(
            hash(&src),
            file["sha256"].as_str().unwrap().to_ascii_lowercase()
        );
        fs::copy(src, dir.join(name)).unwrap();
    }
}

pub(super) fn workers() {
    for backend in ["sherpa", "bge", "qwen"] {
        let dir = temp(&format!("verify-{backend}"));
        fs::create_dir(&dir).unwrap();
        let exe = format!("ai-ex-native-{backend}-worker.exe");
        fs::copy(
            temp("portable-build/src/target/release").join(&exe),
            dir.join(&exe),
        )
        .unwrap();
        if backend == "sherpa" {
            libraries(&dir);
        }
        let result = docker()
            .arg("-v")
            .arg(format!(r"{}:C:\worker:ro", dir.display()))
            .arg(image())
            .arg(format!(r"C:\worker\{exe}"))
            .args(["--config", "relative.json"])
            .output()
            .unwrap();
        let message = format!(
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(result.status.code(), Some(1), "{backend}: {message}");
        assert!(
            message.contains("Configuration: worker config must be absolute"),
            "{backend}: {message}"
        );
    }
}

fn files(root: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
}

fn reports(root: &Path, found: &mut Vec<PathBuf>) {
    for path in files(root) {
        let kind = path.symlink_metadata().unwrap().file_type();
        if kind.is_dir() {
            reports(&path, found);
        } else if kind.is_file() && path.ends_with("verification.json") {
            found.push(path);
        }
    }
}

pub(super) fn package() {
    let out = temp("portable-output");
    let mut archives = files(&out).filter(|path| path.extension().is_some_and(|ext| ext == "zip"));
    let zip = archives.next().expect("Missing portable archive");
    assert!(archives.next().is_none());
    let name = zip.file_name().unwrap().to_str().unwrap();
    let digest = hash(&zip);
    let expected = fs::read_to_string(zip.with_extension("zip.sha256")).unwrap();
    assert!(
        expected
            .trim()
            .eq_ignore_ascii_case(&format!("{digest}  {name}"))
    );
    run(docker()
        .arg("-v")
        .arg(format!(r"{}:C:\out", out.display()))
        .arg(image())
        .args([
            r"C:\out\xtask.exe",
            "portable-verify",
            "--check-restart",
            "--archive",
        ])
        .arg(format!(r"C:\out\{name}"))
        .args(["--evidence-directory", r"C:\out"]));
    let mut found = Vec::new();
    reports(&out, &mut found);
    assert_eq!(found.len(), 1);
    let report = json(&found[0]);
    assert_eq!(report["ready"], true);
    assert_eq!(report["checksumVerified"], true);
    assert_eq!(report["sha256"], digest);
    assert_eq!(report["serviceRestart"]["syntheticNoteRestored"], true);
    let extracted = found[0]
        .parent()
        .unwrap()
        .join("中文目录 with spaces")
        .join(zip.file_stem().unwrap());
    run(Command::new(out.join("xtask.exe"))
        .args(["zero-python", "--project", ".", "--distribution"])
        .arg(extracted));
    append("GITHUB_ENV", &format!("PORTABLE_ZIP={}", zip.display()));
}

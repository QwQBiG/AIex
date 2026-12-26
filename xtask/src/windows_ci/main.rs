//! Hosted Windows checks. Only the inventory subcommand runs inside the build image.
mod container;
mod verify;

use serde_json::Value;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    match env::args().nth(1).as_deref() {
        Some("inventory") => container::inventory(),
        Some("inspect") => container::inspect(),
        Some("sherpa") => sherpa(),
        Some("snapshot") => snapshot(),
        Some("build") => container::build(),
        Some("workers") => verify::workers(),
        Some("package") => verify::package(),
        Some("plan") => {
            let json = output(Command::new("cargo").args([
                "dev-plan",
                "--workspace",
                "desktop",
                "--task",
                "verify",
                "--minimum-free-gib",
                "1",
            ]));
            let plan: Value = serde_json::from_str(&json).unwrap();
            assert_eq!(plan["workspace"], "desktop");
            assert_eq!(plan["commands"].as_array().unwrap().len(), 3);
        }
        Some("boundaries") => {
            let status = Command::new("target/debug/xtask.exe")
                .args(["architecture", "--probe-violation"])
                .status()
                .unwrap();
            assert_eq!(status.code(), Some(1), "Expected rejection");
        }
        _ => panic!("Unknown Windows CI step"),
    }
}

fn run(cmd: &mut Command) {
    assert!(cmd.status().unwrap().success(), "Failed: {cmd:?}");
}

fn output(cmd: &mut Command) -> String {
    let result = cmd.output().unwrap();
    assert!(
        result.status.success(),
        "{cmd:?}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap().trim().to_owned()
}

fn temp(name: &str) -> PathBuf {
    PathBuf::from(env::var_os("RUNNER_TEMP").unwrap()).join(name)
}

fn append(variable: &str, line: &str) {
    let mut file = OpenOptions::new()
        .append(true)
        .open(env::var_os(variable).unwrap())
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

fn hash(path: &Path) -> String {
    let mut file = fs::File::open(path).unwrap();
    xtask::hash_reader(&mut file).unwrap().1
}

fn extract(archive: &Path, root: &Path) {
    fs::create_dir_all(root).unwrap();
    run(Command::new("tar.exe")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(root));
}

fn sherpa() {
    let archive = temp("sherpa-1.13.8.tar.bz2");
    let url = "https://github.com/k2-fsa/sherpa-onnx/releases/download/v1.13.8/sherpa-onnx-v1.13.8-win-x64-shared-MT-Release-lib.tar.bz2";
    run(Command::new("curl.exe")
        .args(["-fLsS", "--retry", "3", url, "-o"])
        .arg(&archive));
    assert_eq!(
        hash(&archive),
        "b8eedf41bd6d3779218887b48367bb7a3ece5aaa7667f01f69ee823a12b0a9e7"
    );
    let root = temp("sherpa-1.13.8");
    extract(&archive, &root);
    let lib = root.join("sherpa-onnx-v1.13.8-win-x64-shared-MT-Release-lib/lib");
    assert!(lib.join("sherpa-onnx-c-api.dll").is_file());
    append(
        "GITHUB_ENV",
        &format!("SHERPA_ONNX_LIB_DIR={}", lib.display()),
    );
    append("GITHUB_PATH", lib.to_str().unwrap());
}

fn snapshot() {
    let root = temp("portable-build");
    let archive = temp("portable-source.zip");
    run(Command::new("git")
        .args(["archive", "--format=zip", "-o"])
        .arg(&archive)
        .arg("HEAD"));
    extract(&archive, &root.join("src"));
    for manifest in [
        "Cargo.toml",
        "crates/ai-ex-desktop/Cargo.toml",
        "native-workers/Cargo.toml",
    ] {
        run(Command::new("cargo")
            .env("CARGO_HOME", root.join("cargo"))
            .args([
                "fetch",
                "--locked",
                "--target",
                "x86_64-pc-windows-msvc",
                "--manifest-path",
                manifest,
            ]));
    }
}

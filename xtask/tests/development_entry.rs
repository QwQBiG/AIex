//! Exercise the Windows entry point without building any application or touching devices.
#![forbid(unsafe_code)]

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    use std::path::Path;
    if std::env::current_exe().unwrap().file_name() == Some("cargo.exe".as_ref()) {
        std::process::exit(windows::fake_cargo());
    }
    if std::env::current_exe().unwrap().file_name() == Some("pwsh.exe".as_ref()) {
        std::process::exit(windows::fake_bootstrap());
    }
    // A filtered cargo test invocation should not run an unrelated harness.
    if std::env::args()
        .skip(1)
        .any(|arg| !arg.starts_with('-') && !arg.contains("development_entry"))
    {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    windows::verify(root);
}

#[cfg(windows)]
mod windows {
    use serde_json::{Value, json};
    use std::env;
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn fixture() -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        // Hosted Windows runners may supply an 8.3 alias in TEMP. PowerShell
        // expands it for PSScriptRoot, so give both launchers the long spelling.
        let temp = env::temp_dir().canonicalize().unwrap();
        let path = temp.to_str().unwrap();
        let path = path
            .strip_prefix(r"\\?\")
            .filter(|path| path.as_bytes().get(1) == Some(&b':'))
            .unwrap_or(path);
        Path::new(path).join(format!("dev entry 中文 {}-{nonce}", std::process::id()))
    }

    pub(super) fn fake_bootstrap() -> i32 {
        let args = env::args().skip(1).collect::<Vec<_>>();
        assert_eq!(
            args,
            [
                "-NoProfile",
                "-File",
                r"tools\dev.ps1",
                "-Workspace",
                "desktop",
                "-Task",
                "build"
            ]
        );
        println!("guarded desktop build");
        if env::var_os("DEV_BOOT_FAIL").is_some() {
            37
        } else {
            0
        }
    }

    pub(super) fn fake_cargo() -> i32 {
        let root = PathBuf::from(env::var_os("DEV_FIXTURE_ROOT").expect("isolated test fixture"));
        assert_eq!(env::current_dir().unwrap(), root);
        let args: Vec<String> = env::args().skip(1).collect();
        if args[0] == "run" {
            let split = args.iter().position(|s| s == "--").unwrap();
            let bootstrap = &args[..split];
            for flag in [
                "--locked",
                "--offline",
                "--no-default-features",
                "devtools",
                "ai-ex-dev",
            ] {
                assert!(bootstrap.iter().any(|s| s == flag), "{flag}");
            }
            assert_eq!(args[split + 1], "dev");
            if env::var_os("DEV_BOOT_FAIL").is_some() {
                return 23;
            }
            return Command::new(env!("CARGO_BIN_EXE_ai-ex-dev"))
                .args(&args[split + 1..])
                .status()
                .unwrap()
                .code()
                .unwrap();
        }
        let target = PathBuf::from(env::var_os("CARGO_TARGET_DIR").unwrap());
        let mut log = OpenOptions::new()
            .append(true)
            .create(true)
            .open(root.join("calls"))
            .unwrap();
        let attempt = OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(target.join(".development.lock"))
            .unwrap_err();
        assert_eq!(attempt.raw_os_error(), Some(32));
        writeln!(
            log,
            "{}",
            json!({
                "target":target, "args":args, "jobs":env::var("CARGO_BUILD_JOBS").unwrap(),
                "incremental":env::var("CARGO_INCREMENTAL").unwrap()
            })
        )
        .unwrap();
        if env::var("DEV_FAIL_STEP").ok().as_ref() == args.first() {
            37
        } else {
            0
        }
    }

    struct Fixture {
        root: PathBuf,
        exe: PathBuf,
    }

    impl Fixture {
        fn check_desktop_fallback(&self, repository: &Path) {
            let launcher = self.root.join("AIex-Desktop.cmd");
            let pwsh = self.root.join("pwsh.exe");
            fs::copy(repository.join("AIex-Desktop.cmd"), &launcher).unwrap();
            fs::copy(&self.exe, &pwsh).unwrap();
            let system = PathBuf::from(env::var_os("SystemRoot").unwrap()).join("System32");
            // Neither a failed build nor success without an executable may launch a window.
            for fail in [false, true] {
                let mut cmd = Command::new(system.join("cmd.exe"));
                cmd.current_dir(&self.root)
                    .env("PATH", env::join_paths([&self.root, &system]).unwrap())
                    .args(["/d", "/c", "AIex-Desktop.cmd", "--preview"]);
                if fail {
                    cmd.env("DEV_BOOT_FAIL", "1");
                }
                let output = cmd.output().unwrap();
                let stdout = String::from_utf8_lossy(&output.stdout);
                assert_eq!(output.status.code(), Some(1), "{output:?}");
                assert!(stdout.contains("guarded desktop build"), "{output:?}");
                assert!(stdout.contains("Desktop build failed"), "{output:?}");
            }
            fs::remove_file(pwsh).unwrap();
            fs::remove_file(launcher).unwrap();
        }

        fn invoke(&self, args: &[&str], expected: i32, fail: Option<(&str, &str)>) -> String {
            let pwsh_path = env::split_paths(&env::var_os("PATH").unwrap())
                .filter(|dir| dir.is_absolute())
                .map(|dir| dir.join("pwsh.exe"))
                .find(|exe| exe.is_file())
                .expect("PowerShell 7 is required for the Windows wrapper test");
            let mut pwsh = Command::new(pwsh_path);
            pwsh.current_dir(self.root.join("tools"))
                .env("DEV_FIXTURE_ROOT", &self.root)
                .env("CARGO_TARGET_DIR", self.root.join("ignored"))
                .env("CARGO_BUILD_JOBS", "7")
                .env("CARGO_INCREMENTAL", "0")
                .env(
                    "PATH",
                    env::join_paths([
                        self.root.clone(),
                        PathBuf::from(env::var_os("SystemRoot").unwrap()).join("System32"),
                    ])
                    .unwrap(),
                )
                .args([
                    "-NoProfile",
                    "-File",
                    "dev.ps1",
                    "-Offline",
                    "-MinimumFreeGiB",
                    "1",
                ])
                .args(args);
            if let Some((name, value)) = fail {
                pwsh.env(name, value);
            }
            let output = pwsh.output().unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(expected), "{args:?}: {stderr}");
            if expected == 0 {
                String::from_utf8(output.stdout).unwrap()
            } else {
                stderr.into_owned()
            }
        }

        fn calls(&self) -> Vec<Value> {
            let path = self.root.join("calls");
            let text = fs::read_to_string(&path).unwrap();
            fs::remove_file(path).unwrap();
            text.lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect()
        }

        fn check(&self) {
            for workspace in ["core", "desktop", "native"] {
                let args = ["-Plan", "-Workspace", workspace, "-Task", "verify"];
                let json = self.invoke(&args, 0, None);
                let mut preview: Value = serde_json::from_str(&json).unwrap();
                let mut rust = xtask::preview(&[
                    "--project".into(),
                    self.root.as_os_str().to_owned(),
                    "--workspace".into(),
                    workspace.into(),
                    "--task".into(),
                    "verify".into(),
                    "--offline".into(),
                    "--minimum-free-gib".into(),
                    "1".into(),
                ])
                .unwrap()
                .0;
                preview.as_object_mut().unwrap().remove("free_bytes");
                rust.as_object_mut().unwrap().remove("free_bytes");
                assert_eq!(preview, rust);
            }
            assert!(
                self.invoke(&["-Task", "test", "-TestFilter", "--nocapture"], 1, None)
                    .contains("TestFilter")
            );
            assert!(!self.root.join("target").exists());
            assert!(!self.root.join("calls").exists());
            self.invoke(&[], 23, Some(("DEV_BOOT_FAIL", "1")));
            assert!(!self.root.join("calls").exists());
            self.invoke(&["-Task", "verify"], 37, Some(("DEV_FAIL_STEP", "test")));
            let calls = self.calls();
            assert_eq!(calls.len(), 2);
            assert_eq!(calls[0]["args"][0], "fmt");
            assert_eq!(calls[1]["args"][0], "test");
            assert_eq!(calls[1]["incremental"], "0");
            assert_eq!(calls[1]["jobs"], "1");

            let lock = self.root.join("target/.development.lock");
            let handle = OpenOptions::new()
                .read(true)
                .write(true)
                .share_mode(0)
                .open(&lock)
                .unwrap();
            self.invoke(&["-Plan"], 0, None);
            assert!(
                self.invoke(&["-Workspace", "native"], 1, Some(("DEV_BOOT_FAIL", "1")))
                    .contains("already in use")
            );
            self.invoke(
                &[
                    "-Workspace",
                    "desktop",
                    "-Task",
                    "test",
                    "-Jobs",
                    "3",
                    "-Release",
                    "-KeepIncremental",
                    "-Package",
                    "ai-ex-desktop",
                    "-TestFilter",
                    "中文 test filter",
                ],
                0,
                None,
            );
            drop(handle);
            let calls = self.calls();
            let desktop = self.root.join("crates/ai-ex-desktop/target");
            assert_eq!(calls.len(), 1);
            assert_eq!(Path::new(calls[0]["target"].as_str().unwrap()), desktop);
            assert_eq!(calls[0]["jobs"], "3");
            assert_eq!(calls[0]["incremental"], "1");
            let args = calls[0]["args"].as_array().unwrap();
            assert_eq!(args.last().unwrap(), "中文 test filter");
            assert!(
                args.contains(&json!("ai-ex-desktop")) && !args.contains(&json!("--workspace"))
            );
            assert!(args.contains(&json!("--offline")) && args.contains(&json!("--release")));
            fs::remove_file(lock).unwrap();
            fs::remove_file(desktop.join(".development.lock")).unwrap();
            for path in [
                "target",
                "crates/ai-ex-desktop/target",
                "crates/ai-ex-desktop",
                "crates",
            ] {
                fs::remove_dir(self.root.join(path)).unwrap();
            }
            fs::remove_file(&self.exe).unwrap();
            fs::remove_file(self.root.join("tools/dev.ps1")).unwrap();
            fs::remove_file(self.root.join("Cargo.toml")).unwrap();
            fs::remove_dir(self.root.join("tools")).unwrap();
            fs::remove_dir(&self.root).unwrap();
            println!("Development wrapper and simulated Cargo process passed");
        }
    }

    pub(super) fn verify(repository: &Path) {
        let root = fixture();
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("tools")).unwrap();
        fs::copy(repository.join("tools/dev.ps1"), root.join("tools/dev.ps1")).unwrap();
        fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
        let exe = root.join("cargo.exe");
        fs::copy(env::current_exe().unwrap(), &exe).unwrap();
        let test = Fixture { root, exe };
        test.check_desktop_fallback(repository);
        test.check();
    }
}

use super::{Command, Path, PathBuf, env, fs, output, run, temp};
use std::time::Duration;

pub(super) fn docker() -> Command {
    let mut cmd = Command::new("docker");
    cmd.args(["run", "--rm", "--isolation", "process", "--network", "none"]);
    cmd
}

pub(super) fn image() -> String {
    env::var("BASE_IMAGE").unwrap()
}

pub(super) fn inventory() {
    for key in [
        r"HKLM\SOFTWARE\Python\PythonCore",
        r"HKLM\SOFTWARE\WOW6432Node\Python\PythonCore",
        r"HKCU\SOFTWARE\Python\PythonCore",
    ] {
        let result = Command::new("reg.exe")
            .args(["query", key])
            .output()
            .unwrap();
        assert_eq!(
            result.status.code(),
            Some(1),
            "Unexpected registration: {key}"
        );
    }
    let shortcut = r"C:\Program Files\WindowsApps\Microsoft.DesktopAppInstaller_1.21.10121.0_x64__8wekyb3d8bbwe\AppInstallerPythonRedirector.exe";
    let scan = |root: &str| {
        let mut cmd = Command::new("where.exe");
        cmd.args(["/R", root, "*ython*.exe", "*ython*.dll"]);
        cmd
    };
    let paths = output(&mut scan(r"C:\"));
    assert!(
        paths.eq_ignore_ascii_case(shortcut),
        "Unexpected OS inventory: {paths}"
    );
    for mount in [
        "rust",
        "vc",
        "compiler-crt",
        "sdk-bin",
        "sdk-lib",
        "sdk-include",
        "job",
        "sherpa",
        "probe",
    ] {
        let root = format!(r"C:\{mount}");
        if Path::new(&root).try_exists().unwrap() {
            assert_eq!(
                scan(&root).output().unwrap().status.code(),
                Some(1),
                "Check {root}"
            );
        }
    }
}

fn probe(cmd: &mut Command) {
    run(cmd
        .arg("-v")
        .arg(format!(r"{}:C:\probe:ro", temp("probe").display()))
        .arg(image())
        .args([r"C:\probe\inventory.exe", "inventory"]));
}

pub(super) fn inspect() {
    let status = Command::new("sc.exe")
        .args(["start", "docker"])
        .status()
        .unwrap();
    assert!(status.success() || status.code() == Some(1056));
    for _ in 0..50 {
        if Command::new("docker")
            .args(["version", "--format", "{{.Server.Version}}"])
            .status()
            .unwrap()
            .success()
        {
            run(Command::new("docker").arg("pull").arg(image()));
            fs::create_dir(temp("probe")).unwrap();
            fs::copy(env::current_exe().unwrap(), temp("probe/inventory.exe")).unwrap();
            probe(&mut docker());
            return;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    panic!("Windows container engine unavailable");
}

fn versions(root: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<_> = fs::read_dir(root)
        .unwrap()
        .filter_map(|entry| {
            let dir = entry.unwrap();
            let version = dir
                .file_name()
                .to_str()?
                .split('.')
                .map(str::parse::<u32>)
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            Some((version, dir.path()))
        })
        .collect();
    dirs.sort_unstable();
    dirs.into_iter().rev().map(|(_, path)| path).collect()
}

fn options() -> Command {
    let programs = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap());
    let finder = programs.join(r"Microsoft Visual Studio\Installer\vswhere.exe");
    let vs = PathBuf::from(output(Command::new(finder).args([
        "-latest",
        "-products",
        "*",
        "-requires",
        "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
        "-property",
        "installationPath",
    ])));
    let version =
        fs::read_to_string(vs.join("VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt"))
            .unwrap();
    let vc = vs.join("VC/Tools/MSVC").join(version.trim());
    let kits = programs.join("Windows Kits/10");
    let sdk = versions(&kits.join("Lib"))
        .into_iter()
        .find(|path| path.join("um/x64/kernel32.lib").is_file())
        .expect("Missing Windows SDK");
    let name = sdk.file_name().unwrap();
    let crt = versions(&vs.join("VC/Redist/MSVC"))
        .into_iter()
        .filter_map(|path| fs::read_dir(path.join("x64")).ok())
        .flatten()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name.starts_with("Microsoft.VC") && name.ends_with(".CRT")
        })
        .expect("Missing compiler runtime");
    let mut cmd = docker();
    for (src, dest) in [
        (temp("portable-build"), "job"),
        (temp("portable-output"), "out"),
        (
            PathBuf::from(output(Command::new("rustc").args(["--print", "sysroot"]))),
            "rust:ro",
        ),
        (vc, "vc:ro"),
        (crt, "compiler-crt:ro"),
        (
            PathBuf::from(env::var_os("SHERPA_ONNX_LIB_DIR").unwrap()),
            "sherpa:ro",
        ),
        (kits.join("bin").join(name).join("x64"), "sdk-bin:ro"),
        (kits.join("Include").join(name), "sdk-include:ro"),
        (sdk, "sdk-lib:ro"),
    ] {
        assert!(src.is_dir(), "Missing {}", src.display());
        cmd.arg("-v").arg(format!(r"{}:C:\{dest}", src.display()));
    }
    cmd.args(["-w", r"C:\job\src"]);
    for setting in [
        r"CARGO_HOME=C:\job\cargo",
        "CARGO_NET_OFFLINE=true",
        "CARGO_BUILD_JOBS=4",
        "CARGO_INCREMENTAL=0",
        "VSCMD_ARG_TGT_ARCH=x64",
        "RUSTFLAGS=-C target-feature=+crt-static",
        "CC=cl.exe",
        "CXX=cl.exe",
        "AR=lib.exe",
        r"RC=C:\sdk-bin\rc.exe",
        r"SHERPA_ONNX_LIB_DIR=C:\sherpa",
        r"PATH=C:\rust\bin;C:\vc\bin\Hostx64\x64;C:\sdk-bin;C:\compiler-crt;C:\Windows\System32;C:\Windows",
        r"LIB=C:\vc\lib\x64;C:\sdk-lib\um\x64;C:\sdk-lib\ucrt\x64",
        r"INCLUDE=C:\vc\include;C:\sdk-include\um;C:\sdk-include\shared;C:\sdk-include\ucrt",
    ] {
        cmd.arg("-e").arg(setting);
    }
    cmd
}

pub(super) fn build() {
    fs::create_dir(temp("portable-output")).unwrap();
    probe(&mut options());
    let mut cmd = options();
    cmd.arg(image());
    run(cmd.args([
        r"C:\rust\bin\cargo.exe",
        "build",
        "--offline",
        "--locked",
        "-p",
        "xtask",
        "--bin",
        "xtask",
    ]));
    fs::copy(
        temp("portable-build/src/target/debug/xtask.exe"),
        temp("portable-output/xtask.exe"),
    )
    .unwrap();
    for args in [
        r"dev --project C:\job\src --workspace native --task build --release",
        r"portable-build --project C:\job\src --output C:\out",
    ] {
        run(options()
            .arg(image())
            .arg(r"C:\out\xtask.exe")
            .args(args.split_ascii_whitespace())
            .args(["--jobs", "4", "--minimum-free-gib", "2", "--offline"]));
    }
}

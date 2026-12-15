//! Small Windows launcher built under a dedicated Cargo profile.
#![forbid(unsafe_code)]

use std::ffi::OsString;

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let result = match args.as_slice() {
        [command, options @ ..] if command == "dev" => {
            xtask::develop(options).map(|outcome| outcome.exit_code)
        }
        [command, options @ ..] if command == "dev-plan" => report(xtask::preview(options)),
        [command, options @ ..] if command == "desktop" => desktop(options),
        _ => report(xtask::cache_command(&args)),
    };
    let code = result.unwrap_or_else(|message| {
        eprintln!("{message}");
        1
    });
    std::process::exit(code);
}

fn desktop(arguments: &[OsString]) -> Result<i32, String> {
    let mut options = vec![
        "--project".into(),
        ".".into(),
        "--workspace".into(),
        "desktop".into(),
        "--task".into(),
        "build".into(),
    ];
    let arguments = match arguments {
        [key, value, rest @ ..] if key == "--minimum-free-gib" => {
            options.extend([key.clone(), value.clone()]);
            rest
        }
        _ => arguments,
    };
    let build = xtask::develop(&options)?;
    if build.exit_code != 0 {
        return Ok(build.exit_code);
    }
    // Only run the binary produced by the guarded build, never a stale release.
    let executable = std::env::current_dir()
        .map_err(|error| error.to_string())?
        .join("crates/ai-ex-desktop/target/debug/ai-ex-desktop.exe");
    std::process::Command::new(&executable)
        .args(arguments)
        .status()
        .map(|status| status.code().unwrap_or(1))
        .map_err(|error| format!("Cannot launch {}: {error}", executable.display()))
}

fn report(result: Result<(serde_json::Value, bool), String>) -> Result<i32, String> {
    let (value, passed) = result?;
    println!("{value}");
    Ok(i32::from(!passed))
}

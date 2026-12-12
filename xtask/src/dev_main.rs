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
        _ => report(xtask::cache_command(&args)),
    };
    let code = result.unwrap_or_else(|message| {
        eprintln!("{message}");
        1
    });
    std::process::exit(code);
}

fn report(result: Result<(serde_json::Value, bool), String>) -> Result<i32, String> {
    let (value, passed) = result?;
    println!("{value}");
    Ok(i32::from(!passed))
}

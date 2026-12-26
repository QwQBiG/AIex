use ai_ex_domain::AppError;

/// Validate portable relative syntax using Windows filename rules on every host.
/// This does not access files or check whether their parents are links.
pub fn validate_relative_path(path: &str) -> Result<(), AppError> {
    if path.is_empty()
        || path.len() > 4_096
        || path.contains(['\\', ':', '<', '>', '"', '|', '?', '*'])
        || path.chars().any(char::is_control)
    {
        return Err(AppError::configuration("invalid relative resource path"));
    }
    for component in path.split('/') {
        if component.is_empty()
            || matches!(component, "." | "..")
            || component.ends_with(['.', ' '])
            || is_device_name(component)
        {
            return Err(AppError::configuration("invalid relative resource path"));
        }
    }
    Ok(())
}

fn is_device_name(component: &str) -> bool {
    let stem = component
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches(' ');
    match stem.len() {
        3 => ["CON", "PRN", "AUX", "NUL"]
            .iter()
            .any(|name| stem.eq_ignore_ascii_case(name)),
        // Windows also reserves the two-byte UTF-8 superscripts ¹, ² and ³.
        4 | 5 => stem.split_at_checked(3).is_some_and(|(prefix, suffix)| {
            (prefix.eq_ignore_ascii_case("COM") || prefix.eq_ignore_ascii_case("LPT"))
                && (matches!(suffix.as_bytes(), [b'1'..=b'9']) || matches!(suffix, "¹" | "²" | "³"))
        }),
        6 => stem.eq_ignore_ascii_case("CONIN$"),
        7 => stem.eq_ignore_ascii_case("CONOUT$"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::validate_relative_path;

    #[test]
    fn accepts_relative_wav_and_unicode_resources() {
        for path in [
            "reference.wav",
            "voices/人物 voice.wav",
            "模型/model.onnx",
            "x你.bin",
            "xy你.bin",
            "COM0",
            "lpt10",
            "COM⁴.bin",
            "LPT１",
        ] {
            validate_relative_path(path).unwrap();
        }
    }

    #[test]
    fn rejects_windows_escape_and_alias_paths_on_every_host() {
        for path in [
            "",
            "/model.onnx",
            "../model.onnx",
            "x/../model.onnx",
            "./model.onnx",
            "C:/model.onnx",
            "C:model.onnx",
            "//server/share/file",
            "x\\model.onnx",
            "x//model.onnx",
            "x/",
            "x/file:stream",
            "x/model.",
            "x/model ",
            "NUL",
            "con.json",
            "x/COM1.bin",
            "x/lpt9",
            "x/coM¹ .bin",
            "lpT²/voice.wav",
            "COM³",
            "conIn$.txt",
            "CoNoUt$",
            "x/a?b",
            "x/\0file",
            "x/\u{85}file",
        ] {
            assert!(validate_relative_path(path).is_err(), "accepted {path:?}");
        }
    }
}

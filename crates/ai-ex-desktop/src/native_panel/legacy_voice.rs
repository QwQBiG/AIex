use std::io::Read;
use std::path::Path;

use ai_ex_config::native::{
    LegacyReferenceCandidate, LegacyVoiceFields, VoiceLanguage, preview_legacy_file,
};
use eframe::egui;

use super::{DropTarget, NativePanel};

fn read_reference(path: &Path) -> Result<Option<LegacyReferenceCandidate>, &'static str> {
    const INVALID: &str = "无法读取旧配置，请核对文件格式、大小和配置项。";
    let path = std::path::absolute(path).map_err(|_| INVALID)?;
    let extension = path.extension().ok_or(INVALID)?;
    if !path.is_file() {
        return Err(INVALID);
    }
    if extension.eq_ignore_ascii_case("toml") {
        return preview_legacy_file(path)
            .map(|preview| preview.reference_candidate)
            .map_err(|_| INVALID);
    }
    if !extension.eq_ignore_ascii_case("json") {
        return Err("请选择旧版 JSON 或 TOML 配置。");
    }
    let mut bytes = Vec::new();
    std::fs::File::open(&path)
        .and_then(|file| {
            file.take(ai_ex_config::MAX_CONFIG_BYTES as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|_| INVALID)?;
    if bytes.len() > ai_ex_config::MAX_CONFIG_BYTES || !bytes.trim_ascii_start().starts_with(b"{") {
        return Err(INVALID);
    }
    let fields: LegacyVoiceFields = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
    Ok(fields.into_candidate(path.parent().ok_or(INVALID)?))
}

impl NativePanel {
    pub(super) fn legacy_voice_controls(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("从旧版 JSON / TOML 读取声音草稿", |ui| {
            ui.weak("只读取参考录音路径、对应文字和语言。相对路径以旧配置目录为准。");
            ui.add(
                egui::TextEdit::singleline(&mut self.legacy_voice_config)
                    .hint_text("旧版配置文件路径")
                    .desired_width(f32::INFINITY)
                    .char_limit(1024),
            );
            ui.horizontal_wrapped(|ui| {
                if ui.button("准备拖入旧配置").clicked() {
                    self.arm_drop(DropTarget::LegacyConfig);
                }
                if ui
                    .add_enabled(
                        !self.legacy_voice_config.trim().is_empty() && self.can_fill_reference(),
                        egui::Button::new("读取声音草稿"),
                    )
                    .clicked()
                {
                    self.status = self.fill_reference().into();
                }
            });
            if !self.reference_path.is_empty() || !self.reference_text.is_empty() {
                ui.weak("为保留当前草稿，重新读取前请先清空录音路径和文字。");
            }
        });
    }

    fn can_fill_reference(&self) -> bool {
        self.reference_path.is_empty()
            && self.reference_text.is_empty()
            && !self.has_pending()
            && self.voice_imports.is_empty()
            && self.completed_voice_import.is_none()
            && !self.waiting_for_drop()
            && !self.uncertain
    }

    fn fill_reference(&mut self) -> &'static str {
        if !self.can_fill_reference() {
            return "请先处理当前声音草稿或等待导入结果。";
        }
        let path = std::path::Path::new(self.legacy_voice_config.trim().trim_matches('"'));
        let candidate = match read_reference(path) {
            Ok(Some(candidate)) => candidate,
            Ok(None) => return "旧配置没有同时填写参考录音和对应文字。",
            Err(message) => return message,
        };
        let Some(source) = candidate.source.to_str() else {
            return "录音路径无法显示，请手动填写。";
        };
        if source.chars().count() > 1024 || candidate.transcript.chars().count() > 16_000 {
            return "录音路径或文字过长，请手动填写。";
        }
        self.cancel_drop();
        self.reference_path = source.into();
        self.reference_text = candidate.transcript;
        self.reference_needs_language = candidate.reference_language.is_none();
        self.reference_english = candidate.reference_language == Some(VoiceLanguage::En);
        self.legacy_voice_config.clear();
        "已填入草稿。请核对路径、文字和语言，再点击“导入并保存专属音色”。"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn legacy_json_voice_reads_only_draft_fields_and_rejects_ambiguous_input() {
        let root = std::env::temp_dir().join(format!("voice-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let file = root.join("旧 配置.JSON");
        let original = r#"{
            "ollama": {"model":"other"},
            "sovits_ref_audio_path":"录音目录/声音.wav",
            "sovits_prompt_text":"合成的示例文本",
            "sovits_prompt_lang":"zh",
            "unrelated_secret":"never-display"
        }"#;
        fs::write(&file, original).unwrap();
        let mut panel = NativePanel {
            legacy_voice_config: file.to_str().unwrap().into(),
            ..Default::default()
        };
        panel.arm_drop(DropTarget::LegacyConfig);
        assert!(!panel.can_fill_reference());
        panel.cancel_drop();
        let message = panel.fill_reference();
        assert!(!message.contains("never-display"));
        assert_eq!(panel.reference_text, "合成的示例文本");
        assert_eq!(
            Path::new(&panel.reference_path),
            root.join("录音目录/声音.wav")
        );
        assert!(!panel.reference_english && !panel.reference_needs_language);
        assert!(panel.pending.is_empty());
        assert_eq!(fs::read_to_string(&file).unwrap(), original);
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        for invalid in [
            r#"{"sovits_prompt_text":"a","sovits_prompt_text":"b"}"#,
            r#"["a.wav", "text", "en"]"#,
            r#"{"sovits_ref_audio_path":55}"#,
        ] {
            fs::write(&file, invalid).unwrap();
            assert!(read_reference(&file).is_err());
        }
        fs::write(&file, r#"{"sovits_ref_audio_path":"audio.wav"}"#).unwrap();
        assert!(read_reference(&file).unwrap().is_none());
        fs::write(
            &file,
            format!("{}{}", original, " ".repeat(ai_ex_config::MAX_CONFIG_BYTES)),
        )
        .unwrap();
        assert!(read_reference(&file).is_err());
        fs::remove_file(file).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn legacy_voice_only_fills_an_empty_draft_and_never_imports() {
        let root = std::env::temp_dir().join(format!("voice-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let file = root.join("旧 配置.toml");
        let mut legacy = ai_ex_config::AppConfig::default();
        legacy.tts.ref_audio_path = "未复制的声音.wav".into();
        legacy.tts.prompt_text = "private transcript".into();
        for language in ["zh", "en", "unknown"] {
            legacy.tts.prompt_lang = language.into();
            let original = legacy.to_toml().unwrap();
            fs::write(&file, &original).unwrap();
            let mut panel = NativePanel {
                legacy_voice_config: file.to_str().unwrap().into(),
                ..Default::default()
            };
            assert!(panel.fill_reference().contains("已填入草稿"));
            assert_eq!(panel.reference_text, legacy.tts.prompt_text);
            assert_eq!(panel.reference_english, language == "en");
            assert_eq!(panel.reference_needs_language, language == "unknown");
            assert_eq!(
                std::path::Path::new(&panel.reference_path),
                root.join("未复制的声音.wav")
            );
            assert!(panel.has_unsaved() && panel.pending.is_empty());
            assert_eq!(fs::read_to_string(&file).unwrap(), original);
            assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        }
        fs::remove_file(file).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn legacy_voice_failure_preserves_draft_and_redacts_paths() {
        let mut panel = NativePanel {
            legacy_voice_config: "never-created-private-config.toml".into(),
            reference_text: "保留原稿".into(),
            ..Default::default()
        };
        assert!(!panel.can_fill_reference());
        assert!(panel.fill_reference().contains("当前声音草稿"));
        assert_eq!(panel.reference_text, "保留原稿");
        panel.reference_text.clear();
        assert!(!panel.fill_reference().contains("private-config"));
        assert!(panel.reference_path.is_empty() && panel.pending.is_empty());
    }
}

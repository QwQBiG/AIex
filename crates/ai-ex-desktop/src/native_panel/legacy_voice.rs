use ai_ex_config::native::{VoiceLanguage, preview_legacy_file};
use eframe::egui;

use super::{DropTarget, NativePanel};

impl NativePanel {
    pub(super) fn legacy_voice_controls(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("从旧版 TOML 读取声音草稿", |ui| {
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
            && !self.uncertain
    }

    fn fill_reference(&mut self) -> &'static str {
        if !self.can_fill_reference() {
            return "请先处理当前声音草稿或等待导入结果。";
        }
        let path = std::path::Path::new(self.legacy_voice_config.trim().trim_matches('"'));
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("toml"))
            || !path.is_file()
        {
            return "请选择一个可读取的旧版 TOML 文件。";
        }
        let Ok(preview) = preview_legacy_file(path) else {
            return "无法读取旧配置，请核对文件格式和配置项。";
        };
        let Some(candidate) = preview.reference_candidate else {
            return "旧配置没有同时填写参考录音和对应文字。";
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

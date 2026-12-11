//! Explicit, content-free memory storage observation.

use ai_ex_control::{MemoryStorageLocation, MemoryStorageObservation};
use eframe::egui;
use uuid::Uuid;

#[derive(Default)]
pub struct MemoryStoragePanel {
    instance: Option<Uuid>,
    connected: bool,
    next_id: u64,
    pending: Option<(u64, Uuid)>,
    observation: Option<MemoryStorageObservation>,
    unknown: bool,
}

impl MemoryStoragePanel {
    pub fn synchronize(&mut self, instance: Option<Uuid>, connected: bool) {
        let connected = connected && instance.is_some_and(|id| !id.is_nil());
        if self.instance != instance || (self.connected && !connected) {
            self.pending = None;
            self.observation = None;
            self.unknown = false;
        }
        self.instance = instance;
        self.connected = connected;
    }

    fn begin(&mut self) -> Option<(u64, Uuid)> {
        if !self.connected || self.pending.is_some() {
            return None;
        }
        let instance = self.instance?;
        self.next_id = self.next_id.checked_add(1)?;
        self.pending = Some((self.next_id, instance));
        self.observation = None;
        self.unknown = false;
        self.pending
    }

    pub fn receive(&mut self, request_id: u64, result: Result<MemoryStorageObservation, ()>) {
        let Some((pending_id, instance)) = self.pending else {
            return;
        };
        if pending_id != request_id {
            return;
        }
        self.pending = None;
        match result {
            Ok(observation)
                if self.connected
                    && self.instance == Some(instance)
                    && observation.instance_id == instance =>
            {
                self.observation = Some(observation)
            }
            _ => self.unknown = true,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<(u64, Uuid)> {
        ui.separator();
        ui.strong("记忆存储检查");
        ui.weak("只检查文件状态和所在位置的剩余空间，不读取记忆内容。");
        let mut request = None;
        if ui
            .add_enabled(
                self.connected && self.pending.is_none(),
                egui::Button::new("检查记忆存储"),
            )
            .clicked()
        {
            request = self.begin();
        }
        if self.pending.is_some() {
            ui.label("正在检查…");
        } else if self.unknown {
            ui.label("检查结果：未知，请稍后重试。");
        } else if let Some(observation) = &self.observation {
            let label = match observation.location {
                MemoryStorageLocation::File => "文件状态：正常（已找到文件）",
                MemoryStorageLocation::NotCreated => "文件状态：未知（尚未找到文件）",
                MemoryStorageLocation::InvalidType => "文件状态：异常（目标不是普通文件）",
                MemoryStorageLocation::Unknown => "文件状态：未知",
                MemoryStorageLocation::Disabled => "记忆未启用",
            };
            ui.label(label);
            if observation.location != MemoryStorageLocation::Disabled {
                match observation.available_bytes {
                    Some(bytes) => {
                        ui.label(format!(
                            "当前位置可用空间：{:.1} MiB",
                            bytes as f64 / 1_048_576.0
                        ));
                    }
                    None => {
                        ui.label("当前位置可用空间：未知");
                    }
                }
                ui.weak("结果是检查时的快照，不能证明内容完整或文件可写。");
            }
        }
        request
    }
}

#[cfg(test)]
#[path = "memory_storage_panel_tests.rs"]
mod tests;

use ai_ex_domain::{NativePackageState as S, NativeRequest};
use eframe::egui;

use super::NativePanel;
use crate::ui::theme;

#[cfg(test)]
#[path = "text_entry_tests.rs"]
mod text_entry_tests;

impl NativePanel {
    pub(super) fn package_recovery(&self, ui: &mut egui::Ui) {
        if self.package_unconfirmed.is_empty() && self.retained_package_operations.is_empty() {
            return;
        }
        theme::card().show(ui, |ui| {
            if !self.package_unconfirmed.is_empty() {
                ui.strong("准备或取消操作结果尚未确认");
                ui.label("刷新只显示当时的状态，不能证明原请求不会稍后执行。不会自动重发。");
                for (request_id, request) in &self.package_unconfirmed {
                    let detail = match request {
                        NativeRequest::Download { package_id } => format!("下载：{package_id}"),
                        NativeRequest::Import { package_id, .. } => format!("导入：{package_id}"),
                        NativeRequest::Remove { package_id } => format!("移除：{package_id}"),
                        NativeRequest::Cancel { id } => format!("取消操作：{id}"),
                        _ => continue,
                    };
                    ui.push_id(("unknown_package", request_id), |ui| {
                        ui.add(egui::Label::new(detail).selectable(true));
                        if let NativeRequest::Import { path, .. } = request {
                            ui.collapsing("查看导入路径", |ui| {
                                ui.weak("路径仅在本地显示；查看不会读取或导入文件。");
                                ui.add(egui::Label::new(path).selectable(true));
                                if ui.button("复制导入路径").clicked() {
                                    ui.ctx().copy_text(path.clone());
                                }
                            });
                        }
                    });
                }
                ui.weak("请先记下编号和路径，退出本应用并确认原服务已停止，再重启并核对组件和声音。未保存的草稿仅保留在本次会话。");
            }
            if !self.retained_package_operations.is_empty() {
                ui.label("已知操作编号（无法确认是否属于未确认的请求）：");
                for (id, package) in &self.retained_package_operations {
                    let mut detail = if package.is_empty() {
                        format!("操作：{id}")
                    } else {
                        format!("{package}：{id}")
                    };
                    if let Some(phase) = self.retained_package_terminal.get(id) {
                        let observed = match phase {
                            ai_ex_domain::NativeOperationPhase::Completed => "曾观察到已完成",
                            ai_ex_domain::NativeOperationPhase::Cancelled => "曾观察到已取消",
                            ai_ex_domain::NativeOperationPhase::Failed => "曾观察到已失败",
                            _ => "曾观察到终态",
                        };
                        detail.push_str(" · ");
                        detail.push_str(observed);
                    }
                    ui.add(egui::Label::new(detail).selectable(true));
                }
            }
        });
    }

    pub(super) fn contents(
        &mut self,
        ui: &mut egui::Ui,
        profile_id: &str,
        requests: &mut Vec<NativeRequest>,
    ) {
        ui.add_space(12.0);
        let previous_step = self.step;
        ui.horizontal_wrapped(|ui| {
            for (index, title) in [
                "1 · 本地对话",
                "2 · 语音开关",
                "3 · 选择声音",
                "4 · 试听与保存",
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.step, index, *title);
            }
            if ui.small_button("刷新状态").clicked() {
                self.refresh = true;
            }
        });
        if self.step != previous_step {
            self.cancel_drop();
            self.close_download_confirmation();
        }
        if !self.status.is_empty() {
            egui::ScrollArea::vertical()
                .id_salt("native_status")
                .max_height(140.0)
                .show(ui, |ui| {
                    ui.add(egui::Label::new(&self.status).selectable(true));
                });
        }
        if matches!(self.unconfirmed, Some(NativeRequest::SaveSettings { .. })) {
            ui.weak(
                "如果原服务仍在处理，旧设置可能稍后才写入。请先停止原服务，再重新连接并核对设置。",
            );
            if ui.button("已确认原服务停止，重新核对").clicked()
                && self.confirm_old_service_stopped()
            {
                requests.push(NativeRequest::Settings);
            }
        }
        if let Some(state) = &self.state {
            if !state.configured {
                theme::card().show(ui, |ui| {
                    ui.strong("开始你的本地设置");
                    ui.label("模型与声音设置会保存在独立文件中。原有连接设置继续可用。");
                    if ui
                        .add_enabled(!self.has_pending(), theme::primary_button("创建本地设置"))
                        .clicked()
                    {
                        requests.push(NativeRequest::CreateDefaults);
                    }
                });
            } else {
                ui.weak(format!("设置：{}", state.configuration_path));
            }
        }
        ui.add_space(12.0);
        ui.push_id(("native_step", self.step), |ui| match self.step {
            0 => {
                ui.label("先准备运行组件和对话模型。下载后也可以在断网时使用。");
                self.text_chat_entry(ui);
                let selection = self.config.as_ref().and_then(|c| c.dialogue.as_ref());
                let runtime = selection
                    .map_or("native-cpu", |s| s.runtime_id.as_str())
                    .to_owned();
                let model = selection
                    .map_or("qwen3-4b", |s| s.model_id.as_str())
                    .to_owned();
                self.package(ui, &runtime, requests);
                self.package(ui, &model, requests);
                ui.collapsing("同时准备本地记忆检索", |ui| {
                    self.package(ui, "bge-small-zh-v1.5", requests)
                });
            }
            1 => {
                self.device_settings(ui, requests);
                ui.label("需要语音输入时准备识别模型：");
                self.package(ui, "whisper-small-int8", requests);
            }
            2 => self.voice_choices(ui, requests),
            _ => self.preview_and_bind(ui, profile_id, requests),
        });
        ui.add_space(12.0);
        let previous_step = self.step;
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.step > 0, egui::Button::new("上一步"))
                .clicked()
            {
                self.step -= 1;
            }
            if ui
                .add_enabled(self.step < 3, theme::primary_button("下一步"))
                .clicked()
            {
                self.step += 1;
            }
        });
        if self.step != previous_step {
            self.cancel_drop();
            self.close_download_confirmation();
        }
    }

    pub(super) fn text_chat_entry(&mut self, ui: &mut egui::Ui) {
        let selection = self.config.as_ref().and_then(|c| c.dialogue.as_ref());
        let reason = if self.state.is_none() {
            Some("正在读取本地设置。")
        } else if !self.state.as_ref().is_some_and(|state| state.configured) {
            Some("先创建本地设置。")
        } else if self.config.is_none() {
            Some("正在读取本地设置。")
        } else if self.uncertain {
            Some("操作结果待核对，请先刷新状态。")
        } else if self.has_pending() {
            Some("请等待当前操作完成。")
        } else if selection.is_none() {
            Some("当前设置未启用本地对话，请先调整本地设置。")
        } else if selection.is_some_and(|s| {
            self.packages.iter().any(|p| {
                p.id == s.model_id
                    && p.installed
                    && p.state == S::NotPrepared
                    && p.required_packages.contains(&s.runtime_id)
            }) && !self.ready(&s.runtime_id)
        }) {
            Some("对话模型已安装，请先准备运行组件，无需重新下载模型。")
        } else if !self.dialogue_ready() {
            Some("请先准备当前对话模型及其运行组件。")
        } else {
            None
        };
        ui.add_space(8.0);
        ui.label("本地对话准备好后即可进入，语音可在“2 · 语音开关”中调整。");
        if let Some(config) = &self.config {
            if config.devices.microphone_enabled || config.devices.playback_enabled {
                ui.weak("已保存的语音设置中有设备开启，进入聊天不会自动关闭。");
            } else {
                ui.weak("已保存的麦克风和对话声音开关均为关闭。");
            }
            if self.device_draft.is_some() || self.microphone_input_draft.is_some() {
                ui.weak("语音设置有未应用的修改，进入聊天不会自动保存。");
            }
            if self.voice_edit_dirty() {
                ui.weak("声音修改尚未保存，进入聊天后仍使用已保存的声音。");
            }
            if self.microphone_restart_required() {
                ui.weak("麦克风设置需要重启服务才能生效。");
            } else {
                ui.weak("当前服务使用的麦克风设置无法确认；如有修改请重启服务。");
            }
        }
        if let Some(reason) = reason {
            ui.weak(reason);
        }
        if ui
            .add_enabled(reason.is_none(), theme::primary_button("进入聊天"))
            .clicked()
        {
            self.open_chat = true;
        }
    }

    pub(super) fn package(
        &mut self,
        ui: &mut egui::Ui,
        id: &str,
        requests: &mut Vec<NativeRequest>,
    ) {
        let Some(package) = self
            .packages
            .iter()
            .find(|package| package.id == id)
            .cloned()
        else {
            ui.weak(format!("正在读取组件信息：{id}"));
            return;
        };
        let mut opened_confirmation = false;
        ui.push_id(("native_package", id), |ui| {
        theme::card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.strong(&package.name);
                ui.label(format!(
                    "文件合计 {:.1} MiB · {}",
                    package.bytes as f64 / 1_048_576.0,
                    if package.installed
                        && package.state == S::NotPrepared
                        && !package.required_packages.is_empty()
                    {
                        "已安装，等待运行组件"
                    } else {
                        label(package.state)
                    }
                ));
            });
            if !package.required_packages.is_empty() {
                ui.weak(format!(
                    "需要运行组件：{}",
                    package.required_packages.iter().map(|id| self.packages.iter()
                        .find(|item| item.id == *id).map_or(id.as_str(), |item| item.name.as_str()))
                        .collect::<Vec<_>>().join("、")
                ));
            }
            ui.collapsing("许可与来源", |ui| {
                ui.weak(format!("固定版本：{}", package.revision));
                for license in &package.licenses {
                    ui.hyperlink_to(&license.id, &license.source_url);
                }
            });
            if let Some(error) = &package.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            if let Some(id) = package.active_operation.or_else(|| {
                self.operations
                    .values()
                    .find(|operation| operation.package_id == package.id)
                    .map(|operation| operation.id)
            }) {
                if let Some(operation) = self.operations.get(&id) {
                    let progress = if operation.total_bytes == 0 {
                        0.0
                    } else {
                        operation.completed_bytes as f32 / operation.total_bytes as f32
                    };
                    ui.add(egui::ProgressBar::new(progress.clamp(0.0, 1.0)).show_percentage());
                } else {
                    ui.spinner();
                }
                if ui.add_enabled(!self.cancel_unconfirmed(id), egui::Button::new("取消准备")).clicked() {
                    requests.push(NativeRequest::Cancel { id });
                }
            } else {
                ui.add_enabled_ui(!self.uncertain && !self.has_pending(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .button(if package.installed {
                                "重新准备"
                            } else {
                                "下载准备"
                            })
                            .clicked()
                        {
                            self.close_download_confirmation();
                            self.download_confirmation = Some(package.id.clone());
                            self.request_storage_space(requests);
                            opened_confirmation = true;
                        }
                        if package.installed && ui.button("移除这项组件").clicked() {
                            self.remove_confirmation = Some(package.id.clone());
                        }
                    });
                    if ui.button("准备拖入此组件").clicked() {
                        self.arm_drop(super::DropTarget::Package(package.id.clone()));
                        ui.ctx().request_repaint();
                    }
                    let path = self.import_paths.entry(package.id.clone()).or_default();
                    ui.add(
                        egui::TextEdit::singleline(&mut *path)
                            .hint_text("离线目录或 ZIP 文件路径")
                            .desired_width(f32::INFINITY)
                            .char_limit(1024),
                    );
                    ui.weak("可手动填写路径；也可点击“准备拖入此组件”后拖放。需系统提供本地路径。");
                    if ui
                        .add_enabled(!path.trim().is_empty(), egui::Button::new("从本地导入"))
                        .clicked()
                    {
                        requests.push(NativeRequest::Import {
                            package_id: package.id.clone(),
                                path: path.trim().trim_matches('"').into(),
                        });
                    }
                });
            }
            if self.download_confirmation.as_deref() == Some(&package.id) {
                ui.separator();
                ui.label(format!(
                    "组件文件合计约 {:.1} MiB，下载与校验还需要临时空间。确认以上许可后，将从固定来源下载。",
                    package.bytes as f64 / 1_048_576.0
                ));
                if let Some(available) = self.storage_space.as_ref()
                    .filter(|space| space.package_id == package.id)
                    .and_then(|space| space.available_bytes)
                {
                    ui.label(format!("模型存储位置当前可用空间：{:.1} MiB", available as f64 / 1_048_576.0));
                    if available < package.bytes {
                        ui.colored_label(ui.visuals().warn_fg_color, "当前可用空间小于组件文件合计，可能无法完成准备。");
                    }
                } else {
                    ui.label("模型存储位置当前可用空间：未知。");
                }
                ui.weak("空间会随使用变化；下载、校验和替换还需要临时空间。即使可用空间大于文件合计，也不能保证准备成功。");
                let blocked = if self.uncertain {
                    Some("操作结果待核对，请先刷新状态；下载确认会保留。")
                } else if self.has_pending() {
                    Some("请等待当前操作完成后再确认下载。")
                } else if self.pending.len() >= 16 {
                    Some("请求较多，请稍等片刻再确认下载。")
                } else if package.active_operation.is_some()
                    || self.operations.values().any(|operation| operation.package_id == package.id)
                {
                    Some("这项组件正在准备，请等待结束后再确认下载。")
                } else {
                    None
                };
                if let Some(reason) = blocked {
                    ui.weak(reason);
                }
                ui.horizontal(|ui| {
                    if ui.button("重新查询空间").clicked() {
                        self.request_storage_space(requests);
                    }
                    if ui.add_enabled(blocked.is_none(), egui::Button::new("确认下载")).clicked() {
                        requests.push(NativeRequest::Download {
                            package_id: package.id.clone(),
                        });
                        self.close_download_confirmation();
                    }
                    if ui.button("暂不下载").clicked() {
                        self.close_download_confirmation();
                    }
                });
                if opened_confirmation {
                    ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                }
            }
            if self.remove_confirmation.as_deref() == Some(&package.id) {
                ui.label("移除后，使用这项组件的能力会暂时停止，可随时重新准备。");
                ui.horizontal(|ui| {
                    if ui.button("确认移除").clicked() {
                        requests.push(NativeRequest::Remove {
                            package_id: package.id.clone(),
                        });
                        self.remove_confirmation = None;
                    }
                    if ui.button("保留").clicked() {
                        self.remove_confirmation = None;
                    }
                });
            }
        });
        });
    }
}

fn label(state: S) -> &'static str {
    match state {
        S::NotPrepared => "未准备",
        S::Downloading => "下载中",
        S::Verifying => "校验中",
        S::Ready => "已就绪",
        S::InUse => "使用中",
        S::Error => "准备失败",
    }
}

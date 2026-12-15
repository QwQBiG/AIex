# AIex

[English](README.md) · [Windows 下载](https://github.com/QwQBiG/AIex/releases/tag/v0.10.0-alpha.1) · [使用手册](docs/DESKTOP_USER_GUIDE.md#简体中文) · [文档索引](docs/README.zh-CN.md)

在 Windows 上运行自己的数字伙伴。可以先离线试用内置立绘，准备好本地模型后再开始文字或语音对话。换立绘或调整构图时，角色的人格与记忆保持不变。载入场景时请先确认其中的角色。

![聊天界面和内置角色的离屏渲染](docs/assets/studio-chat.png)

## 第一次打开

当前预发布版为 [0.10.0-alpha.1](docs/releases/0.10.0-alpha.1.md#简体中文)。1.0 仍在开发中。

1. 下载 [Windows x64 便携包](https://github.com/QwQBiG/AIex/releases/download/v0.10.0-alpha.1/AIex-Windows-x64-0.10.0-alpha.1.zip) 和[校验文件](https://github.com/QwQBiG/AIex/releases/download/v0.10.0-alpha.1/AIex-Windows-x64-0.10.0-alpha.1.zip.sha256)。用 PowerShell 的 `Get-FileHash .\AIex-Windows-x64-0.10.0-alpha.1.zip -Algorithm SHA256` 计算 ZIP 的 SHA256，与校验文件中的第一列核对。不一致时请停止解压并重新下载。
2. 完整解压到可写目录，双击 `AIex.exe`。想先看看角色，可直接打开外形工作室，无需账号、模型或开发工具。
3. 选择 **准备本地伙伴 → 创建本地设置 → 本地对话**。查看大小、来源及许可，确认下载运行组件与对话模型，或从本地导入匹配的包。便携包不含模型权重。
4. 进入聊天，按 **Ctrl+Enter** 发送，**Enter** 换行。文字对话不需要开启麦克风或扬声器。准备完成后可以断网重启，验证本地对话。

已有 Ollama、KoboldCpp 或 DeepSeek 服务时，可选择 **连接模型并开始对话**。外部服务会收到发送给它的内容。详见[模型后端](docs/MODEL_BACKENDS.md#简体中文)。

## 按需开启

| 想做什么 | 从哪里开始 |
| --- | --- |
| 让角色说话 | 在语音开关中启用播放，准备中文声音，点击试听后保存到当前人物。语音输入另需识别模型和麦克风。[声音设置](docs/SPEECH_PRESENTATION.md#简体中文) |
| 让角色记住一件事 | 在连接设置中启用长期记忆，重启服务，在记忆页添加笔记、核对来源、更正或遗忘。[记忆工作台](docs/MEMORY_WORKSPACE.md#简体中文) |
| 使用自己的角色 | 导入 [PNG 或 JPEG](docs/APPEARANCE_PACKS.md#简体中文)，将角色、外形和构图保存成[场景](docs/SCENE_PACKS.md#简体中文)。也可连接 VTube Studio。 |
| 测试窗口操作 | 在专用测试窗口中手动绑定目标，先熟悉[单步操作与停止方式](docs/NATIVE_DESKTOP.md#简体中文)。[合成回放](docs/TEMPLATE_GAME.md#简体中文)不会向真实窗口发送输入。 |

![记忆工作台的离屏渲染](docs/assets/memory-workspace.png)

## 升级与隐私

关闭程序后备份完整的 `data/`，把新版本解压到独立目录。配置、控制令牌、记忆和参考录音都可能包含私人信息，请勿随问题报告上传。详见[便携版更新](docs/PORTABLE_WINDOWS.md#简体中文)和[安全说明](SECURITY.zh-CN.md)。

**从旧源码更新前**，先把根目录的 `config.json` 和 `memory_db/` 复制到仓库外。旧版本曾跟踪这些文件，切换版本时 Git 可能移除它们。迁移请使用副本，先[检查旧数据](tools/README.md#简体中文)，再决定是否导入。

## 从源码运行

桌面、服务、迁移器、模型工作进程、测试和打包工具均用 Rust 编写。Windows 验收由 `xtask` 中的 `windows-ci` 执行。语音和推理仍需相应的原生运行库。在 Windows 上准备 Rust 1.96 和对应的链接器，然后从仓库根目录运行以下命令。

```powershell
cargo dev --task build --package ai-ex-service --package ai-ex-migrate --package ai-ex-platform-windows
cargo desktop --preview
```

去掉 `--preview` 可进入欢迎页。构建默认使用一个作业，预留 30 GiB 空间。这个限制适用于开发构建。运行时请按向导中所选组件的大小预留磁盘空间。

[参与开发](CONTRIBUTING.zh-CN.md) · [架构与数据流](docs/ARCHITECTURE.md#简体中文) · [迁移验收清单](docs/LEGACY_CAPABILITY_MATRIX.tsv) · [版本记录](CHANGELOG.zh-CN.md) · [MIT 许可证](LICENSE)

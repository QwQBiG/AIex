# Portable app for Windows

[简体中文](#简体中文) · [All guides](README.md)

Download the [Windows x64 ZIP and checksum](../README.md#try-the-windows-x64-preview). Verify the hash, extract everything into a writable folder and double-click **`AIex.exe`**. Keep the other executables and the portable marker beside it. The app includes the character art. Model packages are separate.

### Choose a starting point

| Welcome screen | What to expect |
| --- | --- |
| 先体验外形 | Preview either portrait offline. Switch between close-up and full length, or import an image. |
| 准备本地伙伴 | Create local settings. Review licenses and sizes before downloading or importing a runtime and chat model. Allow time for the first model load. |
| 连接模型并开始对话 | Select an existing endpoint. Check the address, set any required credential and save. A reachable endpoint can still reject a request. |

Local setup manages its own Ollama instance. It uses `data/native-bootstrap.toml`, `data/native-v1.toml` and `native-memory.jsonl`. Existing connections use `data/ai-ex.local.toml`. Start with text, then add [speech](SPEECH_PRESENTATION.md) or [memory](MEMORY_WORKSPACE.md).

### Update or diagnose

1. Close both programs. Copy the entire `data/` folder to a private backup and keep the old application folder.
2. Extract the update separately. With both copies closed, transfer the settings and memories you need. Keep your personal settings when reviewing template changes.
3. Reopen the same profile and check a known note. To share a character, use export and keep your data folder private.
4. For startup issues run `.\AIex.exe --check-install` from the extracted directory. This checks the marker, settings and adjacent service without opening a window. Review `data/logs/service.log` for private text before sharing a short error excerpt.

For source builds, see [packaging and verification](../tools/README.md).

## 简体中文

[English](PORTABLE_WINDOWS.md) · [中文索引](README.zh-CN.md)

## Windows 便携版

完整解压 `AIex-Windows-x64-0.10.0-alpha.1.zip`，双击文件夹内的 **`AIex.exe`**。无需 Rust、Python 或 VTube Studio；请放在有写入权限的普通文件夹中。

## 第一次打开

- **先体验外形**：离线进入外形工作室，默认查看内置 OC“一号人物”，可切换人物、半身近景与全身立绘，也可导入自己的图片。无需账号或模型。
- **准备本地伙伴**：创建独立本地设置，查看大小与许可后确认下载运行组件及模型，也可从本地导入固定包。准备完成后可离线聊天，无需预先安装 Ollama。
- **连接模型并开始对话**：进入连接设置，选择已有的模型服务，填写信息，保留自动启动服务并保存。
- 已配置的本地模型可以直接选择 **开始对话**；需要修改时选择 **连接设置**。

预览底部可以直接开始对话或返回首页，外形与配色会沿用到聊天。主窗口顶部提供聊天、角色与外形、场景组合、记忆、设置与诊断；输入区支持 Enter 换行、Ctrl+Enter 或按钮发送。设置页可打开连接设置或返回首页，有未保存草稿时会先提示。

人物素材已包含在桌面 EXE 内，显示为浅色底圆角插画卡，不需要额外的素材目录。展开“外形与自定义图片”，在“内置立绘”中选择“01 · 一号人物”或“02 · 初始伙伴”；一号人物可选“半身近景”或“全身立绘”。舞台点缀不会改变服装，人物选择和构图不会修改人格或记忆；自己的透明 PNG 外形仍可导入。

选择一号人物后，向下展开“OC 素材册”，可查看正式立绘、表情参考与四张静态动作。这里记住你上次查看的素材，但不会把动作应用到人物舞台。六格表情板是完整参考图，不是动画帧。一号人物支持局部眨眼、说话帧与半身近景的细微呼吸；不同情绪的动态表现可切换到初始伙伴体验。

保存的一号人物场景会记录人物选择与构图；旧 v1 内置场景恢复初始伙伴。载入完整场景仍需预览并确认其中的角色与外形。

连接设置提供“启用长期记忆”，保存后重启服务生效，关闭不会删除原记录。在“记忆”页展开“记下一件事”可保存笔记，也可查看、更正或确认遗忘单条记录；实体视图可核对来源，媒体视图可管理描述、类型和标签。修改成功后清空当前上下文与聊天显示，聊天输入草稿保留。详细边界见[记忆工作台](MEMORY_WORKSPACE.md#简体中文)。

设置页的“合成模板回放”是可选功能，需要单独准备图片清单。它记录 dry-run 动作，支持聊天暂停、手动恢复和停止，不会控制真实游戏或发送键鼠。准备方式见[模板回放说明](TEMPLATE_GAME.md#简体中文)。

“专用窗口操作”是独立的真实 Windows 入口，默认无许可。由你运行 `ai-ex-platform-helper.exe` 打开专用画布，按[原生操作说明](NATIVE_DESKTOP.md#简体中文)授权精确程序路径，保存手动单步或视觉目标，再切回画布用快捷键执行。不要把合成回放配置当作真实许可。

运行设置独立保存主动输出、冷却、免打扰、静音时段、快捷键和字幕开关。快捷键默认不注册，每次重启后需显式应用；悬浮字幕只跟随实际播放。导出诊断创建新文件，不导出原始对话日志。

本地向导管理自己的 Ollama 实例及模型，首次下载和冷加载需等待。声音、识别和中文记忆检索按需准备；专属音色接受清晰 WAV 与对应文本，保存私人副本。模型缺失不影响外形及设置，下载需确认，试听需另点播放。完整操作见[本地向导验收](MANUAL_TEST_PLAN.md#简体中文)。

原有外部连接入口需要云端服务的个人密钥，或正在运行且已安装模型的 Ollama / KoboldCpp。云端密钥不会保存到配置文件；未设置对应环境变量时，下次启动会再次进入设置。连通性检查只证明地址可达，实际鉴权和回答以服务结果为准。

语音、麦克风、VTS、OBS、直播和自动化默认关闭。先按[界面体验清单](MANUAL_TEST_PLAN.md#简体中文)测试外形、文字和角色；以后再准备声音与转写服务。

## 程序与数据

```text
AIex-Windows-x64-0.10.0-alpha.1/
├── AIex.exe
├── ai-ex-service.exe
├── ai-ex-migrate.exe
├── ai-ex-platform-helper.exe
├── AIex.portable
├── 开始使用.txt
├── LICENSE.txt
├── THIRD-PARTY-LICENSES.txt
└── data/
    ├── ai-ex.local.toml
    ├── control.token       ← 首次保存设置后创建
    ├── memory.jsonl        ← 对话或保存笔记时按需创建
    └── logs/service.log    ← 启动后台服务后创建
```

保留整个文件夹，不要只复制桌面 EXE，也不要在压缩包内直接运行。程序根据自己的位置寻找配置，从快捷方式或其他工作目录启动也适用。默认控制端口为 17878。

本地向导另建 `data/native-bootstrap.toml`、`data/native-v1.toml`、控制令牌和 `native-memory.jsonl`，不覆盖原连接配置。默认 `data/native/` 下分别存放组件、私人声音和临时作业。本地控制端口由向导分配；运行组件 ZIP 及模型由应用确认后下载，不内置在轻量程序包中。

0.10 继续使用已发布且固定摘要的 0.9 CPU Runtime 与对应源码，已有组件无需重新下载。`desktop-runtime-v1.json` 位于当前服务配置旁，字幕的窗口样式另存在桌面偏好中；原生审计写入配置审计文件旁的 `*.native.jsonl`。

`ai-ex-migrate.exe` 用于显式旧数据导入，日常启动仍双击 `AIex.exe`。迁移前保留输入副本，使用新输出文件；参数和模式可通过 `ai-ex-migrate.exe --help` 查看，完整说明见[迁移工具](../tools/README.md#简体中文)。

配置和对话记忆位于 `data`，角色收藏、外形偏好和启动组合索引仍使用本机桌面设置。跨电脑请另外导出角色或场景包；移动后可能需要重新选择启动组合。此版本不保证整个桌面环境随文件夹迁移。

关闭聊天窗口或返回首页会停止它自己启动的服务；连接已经独立运行的服务时保留该服务。同一进程内可以复用刚填写的密钥；配置发生改变后不沿用旧密钥。缺少文件或配置不能解析时，会显示可复制信息的错误窗口，也可进入离线预览。

## 更新与反馈

关闭程序，把新版解压到新目录，保留旧目录作为备份。要沿用历史，可在两边程序都关闭后，将旧 `data` 中需要的配置与记忆迁移到新版；不要直接用分发默认配置覆盖个人设置。分享角色使用导出功能，避免分享整个 `data`。

反馈写明版本、操作步骤、预期和实际现象即可；必要时附 `data/logs/service.log` 中对应时段的错误。日志可能包含对话文本，分享前先检查。

## 维护者打包

在安装好 Rust 与 Windows 链接器的环境中执行 `cargo xtask portable-build --project . --output dist`。打包工具只打包指定的桌面、服务和分发模板，验证 x64 可执行文件及版本，生成 ZIP 与 SHA256；已存在的目标会拒绝覆盖。

Windows GNU 构建需使用匹配的导入库和链接器。本版使用 LLVM lld 完成最终链接；仅将系统 DLL 目录加入库搜索路径不能保证程序能启动。更换工具链后，必须重新通过实际 EXE 检查。已经单独完成 release 构建时，可使用 `--skip-build` 打包。

`AIex.exe --check-install` 是无窗口的安装检查，校验标记、配置和旁置服务，不访问模型或设备。它不替代实际图形界面、网络服务或音频测试。

## 验证开发版本

在 Actions 的 **Windows portable acceptance** 中选择目标提交。离线启动、重启恢复、校验和与源码检查均通过后，工作流保留 `windows-x64-preview-<提交哈希>` 七天。下载后先解开外层归档，再核对内层 ZIP 与同名 `.sha256` 文件。将内层 ZIP 解压到新目录，用独立的测试数据启动。

开发包的内部版本号可能与已发布预览版相同。反馈时请附上提交哈希和工作流链接。正式下载仍以 Releases 为准。

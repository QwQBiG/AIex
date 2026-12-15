# Character packs

[简体中文](#简体中文) · [All guides](README.md)

Use a pack to share a persona, stable profile ID, version, author and usage terms. For examples, open [小艾](../config/characters/companion.toml) or [阿星](../config/characters/host.toml). Import into a draft, review the identity and settings, then apply. Check which [memory profile](PERSONA_MEMORY.md) will be active.

To export, edit the draft, supply author and usage terms, and choose **导出当前草稿**. Use a new file in an existing parent directory, or select a folder to create `character.toml` inside it. Reopen the exported copy to check it before sharing.

Use an [appearance pack](APPEARANCE_PACKS.md) for art and a [scene](SCENE_PACKS.md) for a combination. Keep private memories and local settings out of shared files.

## 简体中文

[English](CHARACTER_PACKS.md) · [中文索引](README.zh-CN.md)

## 角色包

角色包保存人格设定、稳定档案 ID、版本、作者与使用条件，便于在不同场景和外形下复用。图片外形继续使用独立的 [外形包](APPEARANCE_PACKS.md#简体中文)，角色记忆按 [档案 ID](PERSONA_MEMORY.md#简体中文) 隔离。

## 使用已有角色

无需输入路径也可以从[角色收藏](CHARACTER_LIBRARY.md#简体中文)选择内置示例或自己收藏的设定，载入草稿后再预览应用。列表还支持新建、复制独立身份、版本保留、搜索和移出后撤销。

桌面进入“角色与外形 → 角色设定与收藏 → 角色包（导入 / 导出）”，输入文件路径，点击“导入为草稿”。可使用仓库提供的两个示例：

- `config/characters/companion.toml`：喜欢倾听的“小艾”，身份为 `aiex.companion`。
- `config/characters/host.toml`：轻快的主持人“阿星”，身份为 `aiex.host`。

导入只修改编辑草稿。检查名称、语气、提示词与档案 ID，再点击“预览并请求确认”；确认窗口展示编译后的完整提示词，点击“确认应用”才会请求服务切换。外形旁的名字和运行策略面板继续显示已确认的当前角色。

相同 ID 的编辑保留短期对话和长期记忆；不同 ID 切换到另一份记忆范围。导入相同 ID 的包会复用本机该角色的既有记忆。要创建独立角色，先为草稿填写新的 ID。回复进行中会拒绝应用，可在回复结束或手动打断后重试。

## 保存自己的角色

编辑角色后，在角色包区域填写作者、使用条件和一个新的目标文件路径，点击“导出当前草稿”。也可以填写已有文件夹，导出时在里面创建 `character.toml`。目标父目录必须已经存在。

导出保存点击当时的草稿，不要求先应用，也不会切换运行中的角色。已有文件一律拒绝覆盖，修改版请换一个文件名，并按需要增加角色版本。保存采用创建新文件和同步落盘；失败不会覆盖原文件。

文件只包含下面列出的字段，不附带模型地址、API 密钥、控制令牌、设备配置、图片文件或私人记忆。人格提示词和禁忌仍是你主动编辑的内容，分享前请检查其中是否写入了私人信息。

## 格式 v1

角色包当前是 UTF-8 TOML 文件，也支持含 `character.toml` 的文件夹。最小示例：

```toml
schema_version = 1
author = "你的名字"
license = "填写使用与分享条件"

[persona]
profile_id = "my.friend"
revision = 1
name = "我的伙伴"
system_prompt = "喜欢认真倾听，不编造共同经历。"
tone = "温暖、自然、简洁"
taboos = []
live_mode = "controlled"
```

`schema_version` 表示包协议版本，`persona.revision` 表示人格设定版本；二者不是同一个概念。`persona` 中的七个字段全部必需，作者和使用条件可省略。ID 按原字符串精确匹配，支持中文，不被用作文件路径。

清单不超过 64 KiB。版本、字段、人格边界和编译后的提示词均会检查；禁忌最多 64 条。未知字段会被拒绝，避免拼写错误或未支持的配置被悄悄忽略。读取和保存都在后台执行；无效导入保留现有草稿，读写期间暂停再次导入和编辑，避免延迟结果覆盖后续修改。

## 当前边界

- 导入/应用不改写服务启动配置。可将已应用的角色与外形设为[启动组合](SCENE_PACKS.md#简体中文)，由桌面在重开时恢复；未设置时仍使用 `[persona]` 中的初始角色。收藏列表与启动选择分别管理。
- 包不会自动启用输入源、改变模型或声音，也不运行脚本；`live_mode` 保留为人格字段，不能替代服务层的直播行为配置。
- 暂不支持压缩包、在线素材库、依赖下载和可视化节点编排。当前可独立选择角色包与图片外形包，再用桌面场景面板保存组合；声音与行为尚未加入场景包。
- 收藏拒绝同一身份、同一版本保存不同内容；应用到服务时仍未实现并发编辑的版本冲突检测、自动合并或降级迁移。

## 验证记录

2026-09-06：workspace 全 feature 185 项测试通过（1 项真实设备测试默认忽略），独立桌面 24 项通过，严格 Clippy、架构与 Rust 风格检查通过。新增测试覆盖清单往返、示例角色、格式边界、拒绝覆盖、后台失败保留、无窗口导入草稿、当前身份与草稿分离，以及应用期间的过时刷新响应。

真实桌面已验证启动、连接测试服务和展开角色包区域，未完成路径输入、导入、导出与确认应用的整段点击验收；这些保留为后续单独安排的实机检查，不以自动测试代替完成声明。

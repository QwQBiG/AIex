# Character identity and recall

[简体中文](#简体中文) · [All guides](README.md)

The stable `profile_id` identifies a character’s memory. Changing art, framing or scene does not create a new identity. Choose a new ID for an independent character. A live switch does not rewrite the service startup configuration.

- A saved note uses `user_note`. A correction uses `user_correction` and replaces the selected input and old reply. Automatic records remain unconfirmed.
- Normal context retrieval considers `conversation`, `persona` and `viewer`, subject to `memory_recall_limit`. Inspect raw `live_event` records separately.
- Check the source of an extracted candidate before treating it as a fact. A media description is distinct from the original attachment. Check the embedding space before rebuilding a semantic index.

See [memory controls and backup precautions](MEMORY_WORKSPACE.md) before changing an existing store.

## 简体中文

[English](PERSONA_MEMORY.md) · [中文索引](README.zh-CN.md)

## 人格与记忆

本文说明 0.8.0-alpha.1 的角色身份、分类记忆、确认笔记、实体候选与结构化媒体行为。界面使用见[记忆工作台](MEMORY_WORKSPACE.md#简体中文)；旧数据的显式迁移方式与剩余边界见[Rust 迁移记录](RUST_ONLY_MIGRATION.md#简体中文)。

人格位于 `[persona]`，与 `[model]` 分离。更换 DeepSeek、KoboldCpp 或 Ollama 不会改变角色名、语气、禁忌和直播模式；服务会把人格配置编译成会话系统提示词。

```toml
[persona]
profile_id = "default"
revision = 1
name = "AIex"
system_prompt = "你是一个友好的数字伙伴。"
tone = "warm, concise, and curious"
taboos = ["不要泄露密钥", "不要绕过急停"]
live_mode = "controlled"
```

`profile_id` 与 `revision` 组成角色档案版本；服务启动时加载初始版本，控制协议可在无活动回合时热切换。切换失败不会替换当前人格。

## 角色身份与经历隔离

`profile_id` 是记忆归属的稳定标识，按原字符串精确匹配。编辑名称、语气或版本时保留该 ID，短期对话和长期记忆继续使用；切换不同 ID 时，运行时先停止旧角色排队的声音，再切换记忆范围并清空短期上下文。切回原 ID 后可以召回它的持久记忆，但不会重新注入切换前的整段短期对话。

桌面“角色与外形”页的“角色设定与收藏”可编辑档案 ID 并应用，也支持[角色包](CHARACTER_PACKS.md#简体中文)的导入草稿与导出。运行中的切换不改写服务初始配置；可以在 `[persona]` 中设置默认角色，或将桌面当前角色与外形设为[启动组合](SCENE_PACKS.md#简体中文)，在重新打开时按同一档案 ID 恢复。[角色收藏](CHARACTER_LIBRARY.md#简体中文)支持选择已有身份或复制出独立身份；移出收藏不会删除对应的记忆。

每条新记忆写入 `profile_id`。召回、计数、分类导出和分类删除都限制在当前角色内；同一服务中共享存储的直播写入方也跟随当前角色，切换会等待已开始的读写完成。禁用记忆时仍可切换角色，但不会持久保存经历。外形选择不改变这个 ID。

旧文件中没有 `profile_id` 的记录只属于 `default`，不会自动归给新角色，也不会在读取时改写原文件。以前使用自定义档案 ID 的用户如需查看这批旧记录，可暂时使用 `default`；显式认领/迁移界面尚未实现。导出的记录保留身份标记，读取导出文件时需选择对应的角色范围。

隔离是同一存储文件内的逻辑分区，不是加密或独立文件权限。当前还没有按交互对象细分或跨角色显式共享。单条管理成功后会清空当前短期上下文与聊天显示，但不清除其他记录、角色设定或外部模型中可能存在的相同信息。

自动验证使用本地模拟模型和真实服务进程，检查角色往返切换时实际模型请求中的历史/召回隔离，以及相同角色重启后的持久记录。真实模型的长期人格表现和扬声器上的切换延迟仍由[整体验收流程](MANUAL_TEST_PLAN.md#简体中文)验证；重启后完整聊天显示和全部短期历史恢复尚未实现。

## 查看、更正和单条遗忘

主窗口新增“记忆”页，支持关键词与分类查找、分页、查看来源、明确记下笔记、更正和确认遗忘。在“设置与诊断 → 连接设置”勾选“启用长期记忆”，或在源码配置设置 `[memory] enabled = true`；保存后重启对应服务。关闭开关不会删除原记录。活动回合或播放期间界面提示等待或先打断，未连接时可以先写草稿。

新建笔记标为 `user_note`，更正后标为 `user_correction`；完成的对话与事件记录使用 `automatic`，界面明确显示“未经确认”。更正会替换该条原输入、清除该条旧回复，并转为 `persona` 分类。用户保存过不等于经过独立事实核验。

更正和遗忘要求角色 ID、记录 ID 与预期记录版本全部匹配；旧版本请求被拒绝后需刷新重新核对。记录版本独立于人格 `revision`。新建、更正和遗忘持久化成功后，下一轮从新的上下文与剩余记忆开始；聊天输入草稿保留。通信结果不明时不自动重试，先刷新核对是否已经写入。

超长记录会标为片段，更正时从空白输入重新写下完整事实，避免把传输片段当作全文覆盖保存。遗忘仍删除整条所选记录；相同信息在其他记录或人格提示中需要单独处理，这不是概念级全局遗忘。

## 实体候选、来源与更正

记忆存储从用户正文生成姓名、偏好和事实候选，保留在每条记录的 `knowledge.entities` 中。稳定键包括 `user.name`、`preference:coffee`、`fact:location`；活动、家庭和语言等多值类别加对象后缀。读取旧记录、重启、更正和遗忘后，候选及其来源关系按现存记录重建，不依赖独立的 Python 实体库。

提取规则只处理可识别的明确自述。助手回复不作为用户身份事实；旧备份只允许其显式 `user_input` 参与提取，没有该字段的事件、摘要不据此生成用户候选。自动媒体描述不提取个人实体；只有用户明确录入或更正的媒体正文才参与提取。每条正文最多生成 24 个候选，候选序列化总量最多 8192 字节。`confidence` 是 0–1000 的规则评分，不代表模型核验、统计概率或用户确认。

实体查询按稳定键聚合本角色的来源，返回每条来源的记录 ID、版本、来源类型、候选值和评分。当前候选先选择用户笔记或用户更正，再考虑更新时间；自动记录中的不同说法继续保留，需结合原文核对。更正只改变所选记录并重新提取候选；遗忘移除该记录及其贡献，其他记录里的相同或相反说法仍在。现有候选与证据查询不构成实体关系推理图谱。

## 多模态描述与结构化特征

`knowledge.media` 可记录 `text`、`audio`、`visual` 或 `multimodal`，以及 `tags`、`importance`、`audio_features`、`visual_features`、`metadata`。特征和元数据是可嵌套的 JSON 对象，文本描述与这些字段一起持久化；重新打开、分类导出或显式向量重建时保留。

媒体类型与特征必须一致：文本不带音画特征，声音只带音频对象，画面只带视觉对象。声画类型兼容旧模块的任意特征缺省组合，可同时提供、只提供一种或都不提供；空对象也表示明确提供了该种特征。媒体对象最多 8192 字节，最多 16 个标签，每个标签最多 64 个字符；重要程度使用 0–1000。普通旧文本记录没有媒体对象时视为 `text`、重要程度 0。

媒体查询支持正文子串、精确类型、标签 OR 和最低重要程度筛选，再按重要程度和更新时间排序。它不对特征中的图像或音频做推理，也不加载附件路径。桌面编辑只覆盖主动修改的描述字段，保留其余嵌套数据；主动更换媒体类型会移除不适用的特征。控制客户端应使用 `correct_media` 并传回完整媒体对象，见[控制协议](CONTROL_PROTOCOL.md#简体中文)。

旧多模态模块原本只维护内存对象，没有既有磁盘备份格式。Rust `--multimodal-memory` 接收显式提供的 dataclass JSON 数组，将原始快照保存在 `legacy_metadata`；它不是 Chroma 数据库读取器，也不能从旧 gzip 主记忆备份恢复原本未写入其中的媒体特征。格式与独立输出步骤见[迁移工具](../tools/README.md#显式多模态快照导入)。

## 本地记忆分类

`ai-ex-memory` 使用本地 JSONL 保存记录。启用召回后，相关片段会随对话上下文发送到所选模型；使用云模型时，这部分请求会离开本机。每条新记录包含 `kind` 字段：

| 分类 | 用途 | 默认行为 |
| --- | --- | --- |
| `conversation` | 普通对话上下文 | 运行时自动写入和检索 |
| `viewer` | 观众偏好、称呼和关系 | 由直播事件编排层显式写入 |
| `persona` | 长期设定与笔记 | 记忆页的新建和更正写入此类，来源另行标记 |
| `live_event` | 礼物、关注、直播场次等事件 | 由事件总线适配器显式写入 |

旧版本没有 `kind` 的 JSONL 记录会自动视为 `conversation`，无需迁移文件。

运行时上下文不会把所有分类无边界地塞给模型：默认上下文只检索 `conversation`、`persona` 和 `viewer`，排除 `live_event` 原始记录；每次仍受 `memory_recall_limit` 上限约束。这样可以保留观众关系，又避免直播事件日志无限扩大上下文。需要审计或回放时，再通过分类 API 单独检索 `live_event`。`MemoryPort::recall_for_context` 是核心的可替换边界，现已通过可选 Ollama embedding 接入语义召回，配置、向量空间、重建和回退规则见[迁移记录](RUST_ONLY_MIGRATION.md#4-可选语义召回与显式重建)。

对话召回优先选择当前角色的确认笔记，即使新问题没有复用相同关键词；多条笔记按更新时间等顺序排列，仍共同占用 `memory_recall_limit`，不会无限注入上下文。自动记录继续按相关性召回。旧记录缺少来源与记录版本时，按 `automatic` 和版本 `1` 读取，不会自动升级成确认事实。

分类记忆由 `MemoryStore` 提供以下管理能力：

- `recall_kind`：只检索指定分类，避免观众信息污染角色设定。
- `count`：查看单类或全部记录数量。
- `export_kind`：导出指定分类到新的独立 JSONL，写入后同步落盘；目标已存在时拒绝覆盖，包括原始记忆文件。再次导出请使用新的文件名。
- `clear_kind`：清除指定分类，保留其他分类。先向同目录的唯一临时文件写入并同步，再直接替换原文件；替换失败时保留原文件和内存记录，可解除文件占用后重试。不会覆盖已有的 `.jsonl.tmp` 文件。

上述行为已覆盖 Windows 文件占用、重复导出、清空最后一类和重新打开文件的回归测试。同一 JSONL 同时只允许一个独立写入方，由文件级写入锁阻止竞争修改；只读实例保留打开时快照，首次取得写入权时重新加载磁盘内容。突然断电和进程强杀恢复尚未验收。

平台无关事件总线提供 `project_memory` 投影：聊天/关注/订阅进入 `viewer`，礼物/付费支持同时产生观众关系和 `live_event` 记录，游戏观察和系统通知进入 `live_event`；审核事件和定时器默认不写入记忆。服务层可以把投影交给 `MemoryStore::remember_projection`，模型 Provider 不需要了解事件或存储格式。所有自动响应仍继续受权限、冷却和急停策略约束。

自动行为继续由 `SafetyGate` 统一拦截：聊天/语音可以自动，外部发言、礼物动作和游戏输入必须经过权限、审计、冷却和急停。

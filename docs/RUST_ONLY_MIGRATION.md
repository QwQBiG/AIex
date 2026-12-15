# Migrate settings, memories and media

[简体中文](#简体中文) · [All guides](README.md)

Start with [a complete backup](LEGACY_RETIREMENT.md). Stop writers and work on copies. Keep each conversion in a separate output file until you have verified the result.

| Input | What to check |
| --- | --- |
| Older JSON settings | Run the [read-only configuration check](../config_examples/README.md) and review unmapped fields before writing new settings. |
| Conversation backup | Inspect counts, profile IDs, source records and a representative sample. Keep the original archive. |
| Explicit media snapshot | Supply the exported JSON array to `--multimodal-memory`. Metadata cannot reconstruct media that was never saved. |
| Chroma collection | Use the [read-only snapshot bridge](CHROMA_BRIDGE.md), then import the snapshot offline. |
| Image templates | Keep source images separate and inspect the [synthetic replay](TEMPLATE_GAME.md) before using a converted profile. |

When changing embedding models, check the vector space and rebuild explicitly if needed. A file import alone does not establish that semantic recall works. Review the [memory editing precautions](MEMORY_WORKSPACE.md) before applying changes.

## 简体中文

[English](RUST_ONLY_MIGRATION.md) · [中文索引](README.zh-CN.md)

## 旧数据与功能迁移

本页说明旧配置、记忆、媒体与模板如何映射到 Rust 实现。当前入口见[工具指南](../tools/README.md#简体中文)，更新旧检出前先[备份数据](../SECURITY.zh-CN.md)。历史实现可以通过[旧文件索引](PYTHON_INVENTORY.tsv)回查。

## 配置与迁移步骤

### 1. 不连接外部服务的配置校验

```powershell
cargo run -p ai-ex-service --locked -- --config config/ai-ex.example.toml --validate-config
```

检查 TOML 与现有 AppConfig 约束，然后退出；不会初始化模型、读取控制令牌、打开记忆、启动后台连接或访问音频设备。它补齐开发/迁移时的离线检查；现有 `--check` 仍用于用户明确准备好的真实服务健康检查。配置读取与解析上限为 1 MiB，错误只报告位置，不回显原字段内容。

### 2. 旧记忆备份转为当前角色的 Rust 记忆

转换前可先检查一个旧 gzip 或 JSON 备份副本：

```powershell
.\ai-ex-migrate.exe --inspect-memory-backup --input '备份副本/memory_backup.json.gz'
```

此操作只读取指定文件，不写入文件或连接网络。结果只包含脱敏统计：记忆内容的哈希与数量是否匹配、旧备份外层字段是否存在，以及需要明确时区或向量空间的记录数量。哈希只覆盖 `memories`，不能认证来源；预检也不验证完整导入兼容性。真实旧备份尚未验收。

```powershell
cargo run -p ai-ex-migrate --locked -- --memory-backup `
  --input '备份路径/memory_backup.json.gz' `
  --output '新目录/imported-memory.jsonl' `
  --profile '明确选择的角色ID' --utc-offset-minutes 480
```

`--input`、`--output`、`--profile` 均必需。`480` 只是原备份按 UTC+8 本地时间写入时的示例；按原机器时间选择偏移。含 `Z` 或显式时区的时间不需要该选项；无时区的历史时间不猜测。目标必须是新文件，已有文件或并发创建的文件都拒绝覆盖。不直接覆盖正在使用的记忆库。

在备份副本上执行后，先核对角色 ID 与记录，再让**单独的测试配置**的 `[memory].path` 指向输出文件。Rust MemoryStore 可直接读取该 JSONL，并按角色召回；生产配置合并与桌面导入界面留待后续。合成端到端回归验证 gzip → CLI → JSONL → MemoryStore → 角色隔离 → 文本召回和重复导入拒绝覆盖。

支持旧 `memory_core.py::backup_memories` 的 schema 1.0 JSON/gzip 备份，检查 SHA256、数量、重复 ID、字段和时间。SHA256 按旧代码的 `json.dumps(memories, sort_keys=True, separators=(',', ':'))`：字段排序、紧凑分隔符、ASCII 转义（含 UTF-16 代理对），保留文件中数字的原始字面量，避免 `1e-05` 被改为 `1e-5`。独立固定测试备份使用 .NET SHA256 生成校验值；未执行原 Python 或读取用户备份，不能声称已验证每一份真实历史数据。

导入保留 UUID、正文和时间；`INTERACTION`/`SUMMARY` 转为 conversation，`EVENT` 转为 live_event。原 user_input/ai_response 存在时保留双方正文，否则保留完整 content。旧记录保持 Automatic 来源，不能当作用户确认事实。追加的语义记忆增量会保留非空向量到顶层 `embedding = {space, values}`，并把全部原 metadata 保留在 `legacy_metadata`；有向量时必须提供 `--embedding-space NAME`，不猜测模型身份。最多 8,192 维，拒绝非有限、全零或同一备份维度不一致的向量。空向量按无向量处理。原备份保持不变。工具仍不读取 Chroma SQLite/HNSW 库；独立实体集合与多模态模块没有包含在旧备份中，不能声称从这个备份恢复了它们。

压缩输入、解压正文和输出各上限 32 MiB；记录/数组元素上限 50,000；单条文本上限 128 KiB；嵌套上限 64。损坏/截断 gzip、重复 JSON 键、不支持的类型或未知时间拒绝导入。转换在独立阻塞工作线程执行，文件写完并同步后通过同目录硬链接发布；不支持硬链接的文件系统会报错并保留源数据，不能降级为覆盖写入。

### 3. 语音清洗与分句

Rust `SpeechCleanup` 接入当前 `clean_for_speech`，补齐原默认 Emoji、英文/中文括号舞台说明清理，保留中文标点并合并空白。提供原三项开关的 Rust API。嵌套括号完整清理；不闭合括号保留正文。同一分句中反引号数量为偶数时，成对包围的代码不朗读；数量为奇数时去掉标记并保留片段中的全部文字，因此代码也可能被朗读。原 Python 曾保留代码内容，两者行为并不完全相同。

开发分支的普通连接可在“连接设置 → 更多选项”设置是否省略表情、处理格式标记和省略括号内容；其启动配置保存在 `[audio.cleanup]`。本地伙伴使用独立的 `native-v1.toml`：默认沿用本地服务启动配置，也可在语音设置中显式保存独立覆盖；普通连接设置不会修改本地伙伴的配置。设置在对应服务重启后生效，试听与正式发声使用同一组规则；聊天正文保持原文，播放字幕继续显示清洗后的分句。旧配置迁移会保留 `ux` 中这三项开关，其他未映射的 `ux` 子字段仍会提示。实际声音和字幕效果尚待设备验收。

语音清洗以有限规则识别成对强调和行首引用，尽量保留标识符及算式中的符号；它不是完整的 Markdown 解析器，混合格式与算式时仍可能存在歧义。

流式分句继续使用原句号/叹号/问号/换行语义，改为只扫描追加后缀。UTF-8 分块、残句、清空和复用有对照回归；不改变消息身份、取消或播放时钟。

开发分支可在服务启动配置的 `[conversation]` 中设置 `soft_split_enabled = true`，让较长语句在中文逗号或顿号处提前分段；默认关闭，`soft_split_min_chars` 默认 10、允许 4 至 512。阈值按当前分段的 Unicode 字符数计算，不拆英文逗号；分段不会修改模型回复正文。软分段会避开尚未闭合的反引号和中英文括号，但仍是有限规则：引号内也可能分段，跨段的强调标记可能送入发声。原有句号、问叹号和换行边界不变。更改后需重启相应服务，实际首声延迟和停顿听感尚未通过设备验收。

### 4. 可选语义召回与显式重建

默认继续使用本地文本检索。需要语义召回时，在单独测试配置中显式增加（模型名称和空间标识按实际部署填写）：

```toml
[memory.embedding]
base_url = "http://127.0.0.1:11434"
model = "your-installed-embedding-model"
space = "your-model-version-and-encoding-v1"
timeout_seconds = 30
```

配置本身不会下载模型。正常服务仅在检索和记录时使用 Ollama `/api/embed`，`truncate=false`，避免服务静默截断文本。`--validate-config` 仍完全离线。`space` 是模型版本、编码方式与预处理共同确定的稳定标识；相同维度不代表相同空间。旧 MiniLM 向量不能因为都是 384 维就与其他模型混查；导入可保留原向量，再显式重建。

```powershell
cargo run -p ai-ex-service --locked -- --config '测试配置.toml' --reindex-memory
```

维护命令只处理 `persona.profile_id` 选中的当前角色，逐条请求配置的 embedding 服务；任意一条失败则整批不发布，原 JSONL 与当前内存记录保持原样。它在模型聊天、音频、控制服务等初始化前退出；不自动在启动时扫描重建，不处理其他角色，不增加记录修订号。此命令实际运行会调用配置的模型，本轮验收只使用本地 HTTP mock。

每个独立 MemoryStore 首次修改取得 `<memory.path>.lock` 的操作系统独占写入锁，持有至最后一个 clone 关闭；正在写入的服务会使其他实例的重建/修改明确失败。首次取得写入权后重新读取磁盘，避免先打开的陈旧快照覆盖新内容。只读实例是打开时的快照，不是跨进程实时订阅。锁文件保留，不要在服务运行时手动删除它。

写入新对话或用户记忆时保存向量；更正会清除旧 metadata 并重新生成对应向量，模型失败则保留新文本、清除旧向量；普通写入的向量请求额外限制两秒，避免必须完成的记忆持久化让停止/退出等待漫长模型超时；显式重建仍按配置的请求超时执行；遗忘/清空同时移除原文和派生向量。没有配置向量模型时，更正也会移除失效向量。列表和控制协议传输 MemoryEntry 与有界的 knowledge 附加信息；完整向量与旧 metadata 不发送到界面，整页仍受 48 KiB 预算约束；导出 JSONL 保留全部持久字段。

查询只比较空间与维度均匹配的向量。余弦相似度达到 0.45 的候选参与语义召回，混合分数为 `0.8*cosine + 0.2*(命中查询词项数/查询词项数)`；未达到阈值的向量不贡献语义分，原词法命中仍可召回。用户主动记录/更正继续优先，组内按最近更新排序；自动记录按相关分数、更新时间、记录顺序排序。聊天上下文继续排除 live_event。未配置/暂时不可用的模型使用旧词法排序，健康状态说明 lexical fallback；不会用随机/哈希向量伪装语义检索。

词项与归一化向量在读取/写入时缓存；查询只构造一次词项集合，并用有界堆选择 top-k。当前是精确扫描，适合先验证真实角色记忆量的性能，没有宣称具备 Chroma/HNSW 的大规模性能。本轮继续接入实体候选与来源关系、多模态持久化和查询，见下节。旧核心 importance/近期上下文排除已提供第 6 节的显式可选策略；内嵌 MiniLM 推理与直接读取 Chroma 存储文件尚未实现，不能通过删除旧代码退役。
### 5. 实体来源与多模态记忆

实体和媒体数据统一保存在当前角色的同一条 JSONL 记录中，复用已有写入锁、修订号和原子更正/遗忘。没有另建独立数据库。实体由用户原话本地提取；旧备份只从显式 `metadata.user_input` 提取，不从助手回复、摘要或自动采集的媒体描述推断用户事实；用户在桌面明确录入或更正的媒体笔记仍可形成有来源的候选。规则覆盖姓名、喜欢/不喜欢/中立偏好和主要英文事实类别，另支持明确中文姓名、年龄、住址、职业与兴趣。它们是有来源的候选，置信度来自规则，不代表独立核实。第三方人物不能混入用户本人属性；旧第三方实体的独立建模与旧实体集合迁移仍须补齐，不能据此删除旧模块。

稳定属性键把不同说法关联到各自原记录，保留冲突候选与来源。当前显示值优先采用用户主动记录/更正，其次按更新顺序；不把不同说法静默合并为一个确定事实。更正重新提取，遗忘同时移除该记录贡献的关系。每个候选都可在桌面“实体”视图打开原记录；同一来源最多 24 个候选，序列化上限 8192 字节，提取输入上限 128 KiB。

媒体记录保留 Text/Audio/Visual/Multimodal 类型、文本描述、音频/视觉特征的嵌套 JSON、标签、metadata 与 0–1000 重要程度。多模态允许旧接口产生的缺省特征组合。桌面可以添加和更正描述、类型、标签、重要程度，并按类型、任一标签、最低重要程度筛选；匹配记录按重要程度、最近修改和记录顺序排列。每条媒体附加信息上限 8192 字节、最多 16 个各 64 字符标签。常规编辑保留没有修改的特征和 metadata；主动更改模态会明确提示清除不适用的特征。

`observation_media` 复用旧模块的本地重要性启发式：文本长度、音频 entities/视觉 objects 数和模态系数；它不运行声音或图像识别。`remember_media`、`media_stats`、`clear_media` 提供角色范围内保存、统计和按模态清除。查询和实体证据复用有界控制协议；长正文只缩短界面预览，持久文件保持完整。实体关系展示与媒体管理已进入桌面；原始图像/音频附件采集、真实媒体模型以及实体图对模型上下文的进一步编排仍不是本轮实现。旧访问计数可供第 6 节的显式维护使用；不会自动递增或触发定时淘汰。旧核心近期排除和重要性排序已有可选策略，真实媒体模型和完整旧模块仍未全部迁移。

旧多模态模块没有持久化导出协议。新增工具接收显式导出的 dataclass JSON 数组，不能把它称为既有备份或 Chroma 数据库：

```powershell
cargo run -p ai-ex-migrate --locked -- --multimodal-memory `
  --input '副本/multimodal-snapshot.json' `
  --output '新目录/imported-media.jsonl' --profile '明确选择的角色ID'
```

每项字段为 `memory_id`、`modality`、`text_content`、`audio_features`、`visual_features`、`timestamp`（epoch 秒）、`importance_score`（0–1）、`access_count`、`tags`、`metadata`。已有 UUID 保留；旧 `mm_<16hex>_<epochsecs>` 标识稳定映射为 UUIDv8，原 ID 与完整快照另保存在 `legacy_metadata`。输入最多 32 MiB / 50,000 条；描述最多 4096 字符；超限或无效记录整批拒绝，源文件不变。新文件发布沿用拒绝覆盖与原子写入。该模式不接受 `--utc-offset-minutes` 或 `--embedding-space`，不猜测不存在的向量。更正按既有规则清除旧 `legacy_metadata`，原快照输入仍保留在原文件。

### 6. 旧召回策略与显式媒体维护

上批合成回归已验证这两个独立入口；默认 `hybrid` 保持已有 Rust 召回。要在独立测试配置中使用旧核心默认 L2 候选与排序合同，可设置：

```toml
[memory]
recall_policy = "legacy"
exclude_recent_turns = 3
```

`exclude_recent_turns` 支持 0–20，0 表示不排除。队列只记录本次会话新保存的自动记忆 ID，最多 20 条；切换角色或重启后清空。新增确认笔记不会清空自动记忆排除队列。它按 ID 排除当前上下文，不按文本删除重复内容，也不改变文件中的访问计数。

Legacy 模式只比较相同显式向量空间、相同维度的原始向量：先选距离最近的 `min(limit*3, 50)` 个候选，再排除近期 ID、要求 `1 - squared_l2_distance >= 0.45`，取够返回数量后才按重要度加近期分排序。确认笔记/更正沿用当前上下文入口的优先保留规则。没有编码器或编码失败时使用词法候选，仍保持相同阶段顺序；不生成伪向量。此模式复现旧默认 L2 距离，不推断其他 Chroma 索引的距离定义。近期加分按实际代码 `max(0, 0.1 - age_hours/168)`，在 **16.8 小时**后为零；旧“一周”注释不代表这个算式。

媒体重要度的音频和图像系数均为 1.1，多模态为 1.2。显式维护使用旧算式 `importance * (1 + access_count*0.1) * exp(-full_age/30_days)`，并限制在 0.1–1；30 天是指数时间常数。重复执行会对当前分数再次按完整年龄衰减；不会在读取时增加访问计数。持久重要度沿用千分制，结果四舍五入。

```powershell
# 仅预览；不申请写入租约，不创建锁文件或归档
cargo run -p ai-ex-service --locked -- --config '测试配置.toml' --maintain-media --media-capacity 1000

# 确认应用；发生变化时必须指定新归档文件
cargo run -p ai-ex-service --locked -- --config '测试配置.toml' --maintain-media `
  --media-capacity 1000 --apply-media-maintenance --archive-memory '新目录/affected-originals.jsonl'
```

维护只处理当前角色的 Automatic 媒体记录；UserNote、UserCorrection 和其他角色受保护。先按访问计数/年龄调整分数，再预览清理候选：年龄超过 30 天且调整分数低于 0.3，或可维护记录数超过容量的 90% 且分数低于 0.2。阈值在千分制舍入前判断。这不是严格容量上限，也没有后台自动淘汰。

应用前先在写入租约下重新读取记录，将**所有受影响的原记录**写入新 JSONL 并同步，再整体替换测试库；原正文、嵌套特征、元数据、向量和来源保留在归档。已有归档拒绝覆盖；替换失败保留归档与原库。归档只包含受影响原记录；完整回滚还需要事先保留整个测试库副本。维护在模型、控制服务和设备初始化前退出。

### 7. Chroma v2 桥接

当前源码提供显式只读分页导出与离线导入，入口及固定版本验证见 [Chroma 桥接说明](CHROMA_BRIDGE.md#简体中文)。实体集合保留原始归档；导入只转换主记忆，不恢复实体图。桥接不直接解析 SQLite/HNSW，也不启动 Python。2026-10-20 已通过迁移器 44 项测试（含新增 12 项协议测试、46 次 CLI 调用）和严格 Clippy；原生临时库目标已编译，但固定官方二进制下载遇到 TLS EOF、curl 超时和发布 API 超时，尚未执行。真实历史库未验证。

### 8. Rust 模板匹配与受控游戏回放

新增独立的 `--template-game MANIFEST.json`，完整清单与合成回放流程见 [模板游戏说明](TEMPLATE_GAME.md#简体中文)。入口在服务配置读取前分流，无需 `--config`；从明确指定的 PNG/JPEG 文件读取帧，沿用旧游戏 profile 与其 `templates/` 目录。模板宽高各 20–200 像素，灰度归一化匹配有显式工作预算；图像局部命中经过捕获原点、缩放和物理桌面范围映射为归一化指针坐标。

每步通过同一个 AutomationCoordinator 执行捕获、移动、点击及各自 permit/审计；支持单次点击、重复点击和只悬停。单次点击仅在点击成功且完成审计持久化后完成；移动失败、急停或审计缺失均停止，不自动重试可能已经执行的动作。帧数、指针动作数和输入内存分别受限，报告保留部分 receipts 与明确失败阶段，不含 RGBA。报告始终输出 stdout，指定文件时拒绝覆盖，文件持久化失败仍保留已输出的执行证据。

50 ms 默认间隔按离线时间戳筛选图片、时间和 geometry，不消费被跳过的帧，不提供实时 20 Hz 承诺。连续三次追踪未命中回退到用户固定搜索区域，十次未命中只报告 Lost，后续仍可重获。当前由 DryRunAutomationPort 消费合成/指定图片和记录动作；真实 Windows 捕获、键鼠 adapter 与 GUI 控制集成仍属必迁移核心，旧实现继续保留。

本次已确认自动化库 46 项测试通过，其中新增 12 项受控工作流集成回归；服务 CLI 与微基准结果以该说明中的后续验收记录为准，尚不声称真实游戏、设备或帧率验收完成。

受控反射 SDK 随后增加 `ReflexSession`、可克隆的 `ReflexControl` 与跨 await 的永久代次租约。派发前在授权审计返回后再次复核；暂停再恢复、两步之间的代次变化均清除旧追踪，保留总 misses 和消耗。已确认且完成审计成功的单次点击不会因迟到的暂停重复执行。直接取消已开始的 step future 会使 controller 失败，派发后保守计入一个可能已执行动作，禁止重试；不伪造完成回执。需要完整报告时用 stop 加等待自然返回。

该 SDK 检查点通过 80 项自动化测试、全部 feature 的 8 组模板 CLI 回归，以及 workspace 全部 target/feature 严格 Clippy 和格式检查；上一离线回放检查点的整 workspace 回归为 400 通过、2 忽略。

随后补充注入单调时间的 `ChatPausePolicy`：默认 30 秒、最小 5 秒，只能在宿主明确报告 Idle 时恢复自己拥有的暂停；Busy/Unknown 继续等待。重复聊天延长静默期；手动暂停（含已经暂停时再次暂停）、恢复、目标失效或 stop 撤销其所有权。原子条件恢复核对私有凭证、session、代次与模式，旧租约不会复活；报告与 Debug 不暴露凭证，禁用策略和丢弃策略均不自动恢复。没有后台计时器或真实聊天 hook。

聊天策略检查点的核心 workspace 全 feature 回归为 **463 通过、0 失败、2 忽略**（实际音频输出、固定原生 Chroma 临时库）；其中自动化包 109 项全部通过，比受控会话检查点新增 29 项。workspace 全 target/feature 严格 Clippy（`-D warnings`）和格式检查均通过；独立只读复核未发现实质问题。

服务现通过现有控制通道持有独立的合成模板会话，桌面设置页提供开始、暂停/保持暂停、恢复、停止与状态确认。加载复用同一有界 manifest/profile/PNG/JPEG 实现；合成端口采用独立 permit 范围，不必开启真实自动化策略，仍受全局急停约束。状态摘要带服务身份、会话、变更 revision 和进度序列；暂停/停止独立于慢聊天请求，超时只核对、不自动重发。

聊天占用在调度前同步登记，并由独立 admission/completion 任务持有至真正结束，覆盖排队和客户端取消。语音输出跟踪等待入队、合成与播放；语音输入从说话开始跨越 ASR 等待，转写后同步交接，空转写/失败/结束释放占用。加载期间的聊天保留原静默期限；手动暂停、停止及旧会话失效不能被后续完成覆盖。停止和关闭排空已开始的步骤，即使停止报错也等待已跟踪 owner。详细用户流程和边界见 [模板游戏说明](TEMPLATE_GAME.md#简体中文)。

当前动作仍全部为显式合成图片的 dry-run。新增可选战略观察 worker 与模板循环并行，只能建议同一目标的搜索区域，由宿主在完整步骤边界核验原票据并应用；聊天、手动控制、停止、替换、观察过期或 geometry 改变不能复活旧建议。原始匹配没有下采样；战略观察图片最长边为 640，返回仍用原图坐标。真实 Windows 捕获/键鼠、实际麦克风/扬声器、真实模型效果和任意战略 click/keypress/drag 动作仍未验收或未迁移；一次性视觉 CLI 继续独立。

## 模块设计与取舍

| 职责 | 实现边界与选择 |
| --- | --- |
| 身份/消息/错误 | domain/protocol；保留版本化类型、AppError 分类，无设备/GUI 依赖 |
| 会话与取消 | core 单一 actor；沿用有界意图/语音队列、背压与代次取消，不引入线程池并行争抢话轮 |
| 模型/语音/外形 | 既有 Ollama/KoboldCpp/DeepSeek、TTS、ASR、audio/capture、VTS/OBS adapter；通过端口隔离外部服务，推理实现可独立部署 |
| 持久数据 | memory 按角色隔离 JSONL；migrate 提供离线格式转换和显式只读 Chroma v2 导出，不自动确认事实 |
| 桌面 | desktop 只消费控制协议和投影；业务状态不复制到 GUI，保持已有角色/外形/场景流程 |
| 平台动作 | safety/automation/audit 保留 permit、急停、目标范围和审计；真实 Windows 捕获/键鼠 adapter 尚未迁移，默认保持关闭 |
| 开发工具 | Cargo 负责构建、测试和基准。Rust `xtask` 提供开发启动、便携打包和 Windows 验收命令。 |

迁移器使用 `ai-ex-memory` 处理已有记忆格式。导入、校验和回退的边界见[记忆工作台](MEMORY_WORKSPACE.md#简体中文)。

## 验收范围

[能力清单](LEGACY_CAPABILITY_MATRIX.tsv)按功能列出 Rust 入口、已验证的行为和待验收项目。使用[整体验收流程](MANUAL_TEST_PLAN.md#简体中文)核对配置迁移、记忆恢复及真实设备，迁移时只操作独立副本。

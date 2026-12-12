# 维护工具索引

原生模型验证、架构检查、令牌生成与打包使用 Rust `cargo xtask`。PowerShell 提供开发、打包等入口。旧诊断脚本可在提交 `9ff6f1a` 的 `tools/` 下查阅。系统职责见[架构说明](../docs/ARCHITECTURE.md)，旧功能迁移范围见[退役清单](../docs/LEGACY_RETIREMENT.md)。

## 主线工具

命令示例在仓库根目录的 PowerShell 7 中执行。

### 构建空间与缓存

日常使用 `./tools/dev.ps1 -Workspace core -Task check`，桌面将 `core` 换为 `desktop`，原生工作进程用 `native`。入口固定复用根 `target` 和 `crates/ai-ex-desktop/target`。`-Plan` 只查看命令和目标，`-Offline` 使用已有依赖，`-Task verify` 顺序执行格式、测试及严格 Clippy。

开发和打包默认只开一个编译作业，构建盘至少需要 30 GiB 可用空间。可用 `-Jobs` 和 `-MinimumFreeGiB` 单次调整。每个步骤启动前检查空间，执行中约每两秒复查。Windows 10 或 Windows Server 2016 及以上版本通过 Job 对象管理本次启动的 Cargo 及其编译子进程。空间不足或查询失败时，工具停止本次构建并取消后续步骤。检查间隔内的写入、其他卷上的缓存和临时文件仍会消耗空间。直接调用 Cargo 不执行这些空间检查。

频繁修改时用 `-Package ai-ex-core` 这类单包检查；`-Task test -Package ai-ex-service -TestFilter native_desktop` 只运行匹配测试。过滤器只允许用于 test，verify 保持完整验证。统一入口使用目标目录中的 `.development.lock` 持有进程锁，核心和原生互斥，桌面可以独立构建；任务结束或进程退出后锁释放，遗留空文件无需删除。裸 Cargo 仍使用 Cargo 自己的锁，不参与这个入口的互斥。

`-Plan` 可在没有 Cargo 的新检出目录预览命令，不创建构建目录。执行任务时，PowerShell 先检查项目盘符的空间，再让 Cargo 在独立的 `devtools` 配置下准备轻量 Rust 工具 `ai-ex-dev`。工具只需要 Windows 适配器和 JSON 库，随后检查目标目录所在卷，获取构建锁并执行任务。默认工具路径为 `target/devtools/ai-ex-dev.exe`。旧入口 `dev_rust_prototype.ps1` 仍可转发同样的参数。

项目的 dev/test 使用 `debug=1`，保留行号及模块调试信息，减少类型和变量调试信息。需要完整调试时，仅为该次进程设置 `CARGO_PROFILE_DEV_DEBUG=2` 或 `CARGO_PROFILE_TEST_DEBUG=2`。默认关闭增量编译，频繁修改时可显式加 `-KeepIncremental`。日常 check/build 仍尊重调用者显式设置的 `CARGO_INCREMENTAL`。工具链、目标和编译参数保持一致，有利于复用已编译依赖。本入口不改全局环境、链接器或 release 优化和断言策略。配置含义见 [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html#debug)。

`./tools/manage_build_cache.ps1` 默认只查看五个已登记的增量缓存目录。它直接运行本仓库已构建的 `ai-ex-dev.exe` 或 `target/debug/xtask.exe`，空间紧张时不会临时编译。首次使用可在空间充足时先执行一次 `./tools/dev.ps1 -Package ai-ex-domain`。

确认清单并停止所有编译后，加 `-Apply` 才会清理。Rust 工具先核对全部目录的仓库范围、忽略状态、链接、文件类型及锁，遇到源码、只读文件或活跃构建会拒绝。直接运行工具时用 `cache-clean --project . --apply`，通过 `cargo run` 启动会因存在活跃 Cargo 进程而拒绝。清理范围不含模型、`deps`、成品、报告或临时验证源码。不要整目录删除混放这些内容的 `target`。清理后首次编译会较慢。

普通用户从 `AIex.exe` 的“准备本地伙伴”完成模型准备，无需执行本页命令。原生控制、下载导入及声音向导已随 0.9 发布；实际操作见[整体验收流程](../docs/MANUAL_TEST_PLAN.md)。

| Rust 入口 | 作用与文档 |
| --- | --- |
| `cargo xtask native-verify` | 固定模型文件的大小、SHA256 与路径验证；见[文件验证](../docs/NATIVE_WORKERS.md#文件校验) |
| `cargo xtask native-probe` | 显式启动自有 worker、请求/取消/退出及文件音频检查；见[进程探针](../docs/NATIVE_WORKERS.md#stdio-探针)，不会打开音频设备 |
| `cargo xtask native-timings <报告.json> ...` | 只读汇总同一组[探针报告的耗时](#汇总文件推理耗时)，不启动模型 |
| `cargo xtask native-project-check <项目 ZIP> <40 位提交号>` | 只读核对项目归档的提交注释、必要源码、个人数据路径、旧依赖与未检查的内嵌归档 |
| `cargo xtask native-sources` | 复用项目归档检查，将原生源码、registry 源包、项目源码与必要构建材料归档 |
| `cargo xtask native-sources-check <对应源码 ZIP> <40 位提交号>` | 在内存中核对归档、依赖锁、构建材料及上游源包，单列未核查的嵌套内容 |
| `cargo xtask native-bundle` | 固定 worker、DLL、Ollama、许可和对应源码形成 Runtime ZIP 与独立 RuntimeManifest |
| `cargo xtask native-catalog` | 用实际 Runtime ZIP/Manifest 和固定模型材料生成分发目录，不使用假摘要或浮动输入 |
| `cargo xtask architecture` | 验证三个 Rust 工作区的内部依赖边界；`--probe-violation` 检查拒绝路径 |
| `cargo xtask cache-inventory --project .` | 只读检查五个构建缓存目录；不删除文件，也不保证检查后可安全清理 |
| `cargo xtask control-token --path <新文件>` | 创建控制令牌并拒绝覆盖；只有明确追加 `--force` 才轮换已有令牌 |
| `cargo xtask portable-inspect <便携包 ZIP>` | 只读检查历史版本目录结构和 ZIP 条目；完整运行验证仍使用下面的便携包验证器 |
| `cargo xtask portable-build --project . --output <目录>` | 检查输出冲突，按两个工作区 release 构建并打包；支持 `--offline`、`--skip-build`、`--jobs` 和 `--minimum-free-gib` |
| `cargo xtask portable-verify [--check-restart] --archive <便携包 ZIP> --evidence-directory <现有目录>` | 校验可信包、无窗口启动、错误路径与离线回放，可选验证服务重启和记忆恢复 |
| `cargo xtask zero-python-source --project .` | 单独检查 Git 跟踪路径、工作区内对应文件、Cargo 清单和锁文件、脚本与 Rust 中的显式启动命令 |
| `cargo xtask zero-python --project . --distribution <已解压的便携包目录>` | 检查跟踪文件、Cargo 绑定、明确启动命令、分发文件与 PE 静态导入，列出剩余问题与检查限制 |
| `cargo xtask zero-python-runtime --catalog <模型目录 JSON> --archive <运行组件 ZIP>` | 核对运行包摘要、脚本、PE 静态导入、工作进程与对应源码 |

参数、JSON 输入及打包顺序见[原生发行工具](../xtask/NATIVE_DISTRIBUTION.md)。原生源码和运行包静态检查只读取指定归档，不执行或落盘其中的文件。便携版打包与 `portable-verify` 会启动程序，只对可信构建使用。

`zero-python-source` 可在打包前独立执行。`passed_for_scope` 表示源码检查通过，未跟踪文件不在范围内。发布时还要用 `zero-python` 检查解压后的便携包，用 `zero-python-runtime` 检查原生运行包。静态检查无法覆盖动态加载、嵌入解释器、间接生成的命令或远端服务，仍须在未安装 Python 的 Windows 上验证构建与离线运行。

运行包检查要求 ZIP 与所给目录的大小和摘要一致。目录的来源仍需独立核实。标准路径 `sources/corresponding-sources.zip` 会按提交重新做 `native-sources-check`。`project_source_audits` 分开报告项目问题、第三方原始脚本数、构建入口检查和未能解码或核实的归档。其他来源不明的源码和嵌套归档分别列为 `uninspected_source_archives` 与 `uninspected_nested_archives`，都会阻止通过。

源码包共用 192 MiB 的附加读取、128 MiB 项目 ZIP、32 MiB 项目文本和 2 万条目预算。上游依赖另有累计 40 万条目和 2 GiB 解压量上限，逐个源包读取，只解码一层受支持的内嵌数据。每个源包最多暂存 128 个内嵌文件，合计 16 MiB。大于 8 MiB 的内嵌单流解压结果会被拒绝。具体格式与固定测试样本见[检查结果](../xtask/NATIVE_DISTRIBUTION.md#检查结果)。

```powershell
cargo xtask zero-python-runtime --catalog config/native-catalog.json --archive 'D:\Downloads\native-runtime.zip'
```

示例使用仓库当前的模型目录。它指向已发布的 0.9 运行包，其中附带旧版项目源码，无法通过 1.0 的检查。验证候选包时请同时替换目录和 ZIP。`failed` 表示存在问题，`incomplete` 表示仍有未检查的内容。

| 工具 | 用途与实际参数 |
| --- | --- |
| [check_architecture.ps1](check_architecture.ps1) | 读取核心工作区与独立桌面的 Cargo 元数据，校验内部依赖方向与包登记。无参数执行正常检查；`-ProbeViolation` 在内存中注入违规依赖，预期退出码为 1，不改写 Cargo 文件。 |
| [create_control_token.ps1](create_control_token.ps1) | 通过 dev 入口构建 Rust 工具，再生成随机控制令牌。`-Path` 指定文件，默认调用目录下的 `config/control.token`；目标存在时拒绝覆盖，只有明确轮换令牌才使用 `-Force`。 |
| [package_windows.ps1](package_windows.ps1) | 先构建 Rust 工具，再调用 `portable-build` 打包桌面、服务、迁移器与平台助手，检查版本并生成 ZIP/SHA256。支持 `-OutputDirectory`、`-SkipBuild`、`-Offline`、`-Jobs`、`-MinimumFreeGiB`；使用两套固定目标，已有输出拒绝覆盖。 |
| [test_development.ps1](test_development.ps1) | 仅编译轻量工具和 Rust 测试。用模拟 Cargo 验证目录复用、增量策略、单包筛选、构建互斥、低空间中止和启动脚本，支持 `-Offline`。旧入口 `test_dev_rust_prototype.ps1` 转发到此处，旧模拟编译器参数不再生效。 |
| [verify_windows_portable.ps1](verify_windows_portable.ps1) | 验证 ZIP 文件、版本、中文/空格路径与无窗口运行；兼容旧版布局，0.10 要求平台助手和专用画布入口在内的十文件包。`-ArchivePath` 必需；`-EvidenceDirectory` 指定证据父目录，默认 `target`。入口先通过 `dev.ps1` 构建 Rust 工具，每次创建独立子目录并输出 JSON。 |

架构检查使用离线、锁定依赖的 Cargo 元数据：

```powershell
pwsh -NoProfile -File tools/check_architecture.ps1
pwsh -NoProfile -File tools/check_architecture.ps1 -ProbeViolation
```

第二条是拒绝路径检查，应退出 1；不能把它当作应成功的常规命令。

独立管理服务需要令牌时，可指定写入位置：

```powershell
pwsh -NoProfile -File tools/create_control_token.ps1 -Path 'config/control.token'
```

令牌属于本机凭据，不应提交到仓库或放入分发包。便携版的首次设置会创建自己的令牌，日常使用无需预先执行本脚本。

打包示例：

```powershell
pwsh -NoProfile -File tools/package_windows.ps1
```

打包需要 Rust 与 Windows 链接器。`-SkipBuild` 仅适用于已完成 release 构建的程序，`-Offline` 要求依赖已在本机缓存。分发内容与安装检查边界见 [Windows 便携版](../docs/PORTABLE_WINDOWS.md)。

Windows 打包工具另查实际输出盘。便携版按目录和 ZIP 同时存在估算，创建 ZIP 前再查一次。原生运行包与对应源码包按清单中的未压缩大小估算，每处理约 32 MiB 复查剩余容量。以上检查额外预留估算量的 1/64 和 64 MiB。输入长度变化或空间不足会中止打包。检查不会锁定磁盘空间，其他程序仍可能同时写入。失败后可能留下部分文件，重试时请选择新的输出路径。

将 `$archivePath` 设为打包结果中的 ZIP 路径后，可单独验证已有包：

```powershell
pwsh -NoProfile -File tools/verify_windows_portable.ps1 -ArchivePath $archivePath
```

已有验证工具时可以直接运行下列命令，验证机无需安装 Cargo。去掉 `--check-restart` 可跳过合成记忆测试。

```powershell
.\target\debug\xtask.exe portable-verify --check-restart --archive $archivePath --evidence-directory $env:TEMP
```

工具从同目录的 `.zip.sha256` 校验文件名和摘要。缺少摘要时，报告的 `checksumVerified` 为 `false`。解压前核对可用空间，计入缺件测试副本并预留 64 MiB。单个文件上限为 256 MiB，便携包总解压上限为 512 MiB。模型及运行库单独分发。

工具在中文和空格目录中解压，启动前检查分发文件和 PE 导入。随后从其他工作目录用精简 PATH 验证安装、离线回放与缺少服务程序时的错误。重启测试在独立目录启动两次受管服务，只连接本机模拟的健康检查接口，核对实例已更换、两次正常退出和一条合成记忆完整恢复。证据目录保留解压副本和 `verification.json`。真实窗口、模型、设备和旧库副本仍按整体验收流程测试。

## 架构检查的回归入口

[test_architecture.ps1](test_architecture.ps1) 无参数，通过开发入口运行 `xtask` 的架构单元测试，验证正常登记和违规依赖等情况。它使用测试元数据与独立临时目录，不编辑当前 Cargo 清单；首次运行可能构建 `xtask` 及其 Rust 依赖。

```powershell
pwsh -NoProfile -File tools/test_architecture.ps1
```

架构规则及相应测试见 [architecture.rs](../xtask/src/architecture.rs)。

## 诊断工具迁移

| 原用途 | 当前入口与边界 |
| --- | --- |
| 组件诊断 | 桌面“导出脱敏诊断”只导出已记录的状态，缺失表示未知。需要主动检查时用 `ai-ex-service --config <配置.toml> --check`，可能访问已配置的服务或设备 |
| 旧配置校验 | 用 `ai-ex-migrate --input OLD.json --preview` 预览转换，再用 `ai-ex-service --config NEW.toml --validate-config` 离线检查已生成的新配置 |
| VTS 热键、表情和输入参数 | 连接 VTube Studio 后，在桌面选择“发现 VTS 人物热键”“核对 VTS 表情映射”“嘴部参数”或“声音参数”。切换模型后重新查询 |
| 对话与发声耗时 | “设置与诊断”中打开详细诊断，查看本轮首段文本与首次播放请求。实际听到声音和打断到静音的延迟需按[整体验收流程](../docs/MANUAL_TEST_PLAN.md)测量 |
| GPU 状态与调优 | 托管对话目前使用 CPU。旧脚本的固定耗时建议不能作为本版测量结果，GPU 加速和显存占用须在相应运行包上另测 |

### 汇总文件推理耗时

将同机、相同模型和输入的 [`native-probe` 输出](../docs/NATIVE_WORKERS.md#stdio-探针)分别保存为 UTF-8 JSON。原始文件可能含转写、路径及诊断日志，请留在本机。使用以下命令读取两次成功运行的报告。

```powershell
cargo xtask native-timings 'D:\NativeValidation\run-01.json' 'D:\NativeValidation\run-02.json'
```

每次接受 1 至 128 份报告，单份最多 16 MiB。进程未回收、重复路径、模型校验记录不同或步骤输出类型不一致时会拒绝汇总。工具无法确认机器和输入一致，也不连接设备。

输出按启动、总耗时、每个步骤及取消分别列出毫秒数的最小值、p50、p95 和最大值。百分位取排序后对应的最近秩，保留 0 毫秒样本。步骤按原顺序分开统计，便于比较首轮与后续轮次。取消耗时从发出取消请求算起，不包含预设等待。

## Rust 离线迁移与检查

新增 `ai-ex-service --validate-config` 离线验证和 `ai-ex-migrate --memory-backup` 旧备份文本/向量/元数据迁移与 `ai-ex-service --reindex-memory` 当前角色索引重建；使用步骤、格式与数据边界见[完全 Rust 化记录](../docs/RUST_ONLY_MIGRATION.md)。语句分块的 Release 对照基准在 `crates/ai-ex-text/benches/sentence_stream.rs`，记忆检索与启动缓存对照在 `crates/ai-ex-memory/benches/recall.rs`；均由 Cargo 执行，不需要 Python。

旧 JSON 配置可先执行 `ai-ex-migrate --input OLD.json --preview`，在终端检查转换后的 TOML 和未映射字段提示；预览不会写文件。结果可能包含个人配置，请勿直接分享。确认后以 `--output NEW.toml` 代替 `--preview`，迁移器只写新文件并拒绝覆盖。未映射字段只报告名称，不自动迁移，需要自行核对。

原生 BGE 重建使用 `ai-ex-service.exe --config <native-bootstrap.toml> --native-config <native-v1.toml> --reindex-memory`。先关闭使用这些文件的服务并备份记忆；只重建配置中当前人物的索引，不修改文本与来源。BGE 必须已准备，工具有界等待冷加载；失败不提交半套向量。日常写入仍保留两秒预算，冷启动或模型不可用时先保存文本并使用词法召回，需要时再显式重建。

便携包同时提供 `ai-ex-migrate.exe`。在解压目录运行迁移器即可导入数据，无需安装 Rust；迁移文档中的 `cargo run -p ai-ex-migrate --locked --` 可替换为 `.\ai-ex-migrate.exe`，保留后续参数，并明确选择输入、全新输出和角色 ID。

### 旧模板导出检查

`ai-ex-migrate.exe --inspect-legacy-templates --input <旧模板导出.json>` 只读取旧 `TemplateManager.export_templates` 生成的 JSON，对条目、重复 ID、未知顶层或条目字段、非零或无效坐标偏移进行计数。输入限制为 4 MiB、最多 10000 项；仅输出统计数字，不输出路径、名称、动作数据或未知字段内容。模板的 `data` 按不透明对象统计，源文件保持不变，不创建文件、不导入数据，也不会触发动作。

此检查不解析 `data` 内部的具体动作，不验证模板能否用于新版本，也不检测 JSON 重复键；异常条目和偏移有各自计数。未知字段和原始数据仍仅保留在源文件中，使用前请保留副本。它与[图片模板导入](../docs/TEMPLATE_GAME.md#将旧模板图片注册到独立副本)处理的格式不同，不代表游戏模板运行链或历史动态模板迁移已完成。

### 显式多模态快照导入

`ai-ex-migrate --multimodal-memory` 可将旧 `MultimodalMemory` dataclass 的显式 JSON 数组转换为独立 Rust JSONL，0.8 便携包已提供迁移器入口。旧模块没有磁盘导出接口；此模式需要已经准备好的快照，不会连接 Python、读取 Chroma，也不能从旧主记忆 gzip 备份找回其中未保存的媒体对象。

以下为合成示例，可保存到独立测试目录的 `multimodal-snapshot.json`。输入是一个普通 UTF-8 JSON 数组，不是逐行 JSON 或 gzip：

```json
[
  {
    "memory_id": "mm_0123456789abcdef_1791200000",
    "modality": "visual",
    "text_content": "旅行照片的说明。",
    "audio_features": null,
    "visual_features": {
      "description": "山边的湖泊",
      "objects": [{"name": "湖泊", "details": {"season": "autumn"}}]
    },
    "timestamp": 1791200000.125,
    "importance_score": 0.7,
    "access_count": 3,
    "tags": ["旅行"],
    "metadata": {"source": "manual-fixture"}
  }
]
```

在仓库根目录构建过迁移程序后，使用独立输入和未存在的输出路径：

```powershell
.\target\debug\ai-ex-migrate.exe --multimodal-memory --input .\test-data\multimodal-snapshot.json --output .\test-data\multimodal-import.jsonl --profile memory-import-test
```

工具不改写输入、不覆盖已有输出，也不自动合并正在使用的记忆文件。可用独立测试配置指向生成的 JSONL，并选择相同 `profile_id` 核对；不要把示例直接写入日常记忆路径。该模式与 `--memory-backup` 互斥，不接受 `--utc-offset-minutes` 或 `--embedding-space`。

| 输入字段 | 转换与校验 |
| --- | --- |
| `memory_id` | 必填；UUID 直接保留，旧 `mm_<16 位十六进制>_<整数秒>` ID 映射为稳定 UUID；重复 ID 拒绝 |
| `modality` | 必填，`text` / `audio` / `visual` / `multimodal`；特征对象的组合规则见[控制协议](../docs/CONTROL_PROTOCOL.md#记忆管理) |
| `text_content` | 最多 4096 个字符；文本类型须非空，其他类型缺少正文时使用对应观察占位描述 |
| `audio_features` / `visual_features` / `metadata` | 保留嵌套 JSON 对象；两种特征可用 `null` 表示缺省，元数据默认空对象 |
| `timestamp` | 必填，非负 epoch 秒数，可有小数；转换为毫秒，截去不足毫秒的部分，不接受本地日期字符串 |
| `importance_score` | 0–1，默认 0.5；四舍五入映射到 `importance` 的 0–1000 |
| `tags` | 默认空数组，最多 16 个非空标签，每个最多 64 个字符 |
| `access_count` | 非负整数，默认 0；作为原始快照数据保留，不代表 Rust 已实现访问频次更新或衰减 |

每条记录的 `knowledge.media` 保存可查询和编辑的媒体信息，完整原始快照另存到 `legacy_metadata`，包括原 ID、访问计数和时间；不会向原媒体 `metadata` 注入保留字段。导入来源统一为 `automatic`，不会因旧元数据而升级成确认笔记，也不从媒体描述提取用户姓名或偏好。

输入和输出分别最多 32 MiB，输入最多 50,000 条记录；每条媒体对象序列化最多 8192 字节。无效字段、重复 JSON 键、过深嵌套和超限数据会拒绝整个导入。原始图像、音频文件及其识别模型不在此格式或工具范围内。

### Chroma v2 快照桥接

`ai-ex-migrate --chroma-copy-export` 用固定的原生服务打开明确指定的旧库工作副本并导出快照；`--chroma-export` 也可从指定的只读 v2 API 导出。`--chroma-snapshot` 将支持的主记忆、独立实体候选和声明的来源关联转换为新 JSONL，并保留原始归档。原生 SQLite/HNSW 合成库的复制、导出和导入已验证，真实旧库仍需用户用关闭后的副本验收。详细操作和边界见 [Chroma 桥接说明](../docs/CHROMA_BRIDGE.md)；工具不会自动打开现用数据库。

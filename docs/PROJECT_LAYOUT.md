# Where to make a change

[简体中文](#简体中文) · [All guides](README.md)

| Task | Start here |
| --- | --- |
| Edit desktop screens, previews or artwork | [Desktop package](../crates/ai-ex-desktop) and [portrait assets](../crates/ai-ex-desktop/assets/oc-01/README.md) |
| Trace a request | [Service](../crates/ai-ex-service) → [core](../crates/ai-ex-core) → the relevant adapter in [crates](../crates) |
| Change shared types or provider events | [Domain](../crates/ai-ex-domain) and [protocol](../crates/ai-ex-protocol) |
| Change storage or read older data | [Memory](../crates/ai-ex-memory) and [migration](../crates/ai-ex-migrate) |
| Change a model process | [Worker workspace](../native-workers) and [verification](NATIVE_WORKERS.md) |
| Change a launcher, package or CI check | [xtask](../xtask) and [command guide](../tools/README.md) |

Use [examples](../config_examples/README.md) for synthetic tests. Keep local configuration, tokens, weights, recordings and build output outside version control. Use UTF-8 and the LF rules in [Git attributes](../.gitattributes).

## 简体中文

[English](PROJECT_LAYOUT.md) · [中文索引](README.zh-CN.md)

## 项目目录与维护入口

桌面、服务、模型适配器与迁移器的 Rust 源码位于 `crates/`。原生工作进程单独构建，工程命令集中在 `xtask/`。模块职责和数据流见[架构说明](ARCHITECTURE.md#简体中文)，使用入口见[项目 README](../README.zh-CN.md)。

## 主线目录

```text
Cargo.toml / Cargo.lock        核心 workspace 与固定依赖
xtask/                       开发构建、缓存维护、架构检查、模型验证、打包与分发检查
crates/
  ai-ex-domain/               领域类型与错误
  ai-ex-core/                 会话编排、端口与取消边界
  ai-ex-config/               配置与角色、外形、场景清单
  ai-ex-control/              本地控制协议与客户端
  ai-ex-ui-model/             与窗口无关的桌面状态投影
  ai-ex-memory/               JSONL、召回、实体/媒体来源与显式维护
  ai-ex-automation/           受控反射会话、模板搜索与合成动作端口
  ai-ex-vision/               视觉契约与可选观察模型适配
  ai-ex-migrate/              旧配置、备份与快照的显式迁移
  ai-ex-model-catalog/        固定模型清单与制品校验
  ai-ex-model-manager/        下载/导入事务、安装状态与模型/运行包租约
  ai-ex-inference/            受限 stdio 推理协议与进程监督
  ai-ex-native-models/        原生语音/识别/嵌入适配器与共享 worker pool
  ai-ex-platform-windows/     自有 Windows Job 进程树与平台 FFI
  ai-ex-service/              服务组合根与命令行入口
  ai-ex-desktop/              独立桌面 Cargo 包与锁文件
  ...                        模型、记忆、声音、舞台及其他适配器
native-workers/              独立锁文件；support、BGE、Sherpa、Qwen 四个包
config/                      Rust 配置样例、角色与场景示例
config_examples/             Rust 回放事件和旧版 JSON 配置样例
tools/                       Cargo 命令、缓存和迁移工具使用说明
docs/                        当前指南、协议、架构、版本和迁移记录
.github/workflows/rust.yml    核心、桌面、原生工作进程及工程入口检查
```

主工作区包含 36 包（含 `xtask`），独立桌面 1 包，`native-workers` 独立工作区 4 包；三个清单实际元数据合计 41 包。检查、测试和格式化分别覆盖这三个入口。桌面仍通过控制客户端连接服务，不直接依赖模型或设备适配器。

0.9 已将原生模型管理和推理接入服务与桌面，程序包与交付范围见[版本说明](releases/0.9.0-alpha.1.md#简体中文)。实际构建、推理和未测范围见[原生验证证据](NATIVE_M0_EVIDENCE.md#简体中文)，阶段安排见[迁移路线](NATIVE_MIGRATION.md#简体中文)。

按职责定位全部包的表格在[架构模块地图](ARCHITECTURE.md#2-模块地图)。构建与验证命令在[工具索引](../tools/README.md#简体中文)和[整体验收流程](MANUAL_TEST_PLAN.md#简体中文)，不用从历史报告拼接命令。

## 桌面内部

`crates/ai-ex-desktop/src/main.rs` 负责启动和页面入口，`launch` 拥有纯启动参数契约，`session` 装配本次连接和进程凭据。`app` 协调当前会话及已确认的人格、外形；`worker` 负责通信；`appearance` 负责外形；`preview` 负责离线预览；`setup` 负责连接配置；`ui/theme.rs` 提供各页面共用的视觉样式。

`app_reflex` 管理合成回放表单、服务确认与结果未知提示；会话和动作由服务持有。`worker` 为回放暂停、停止和状态查询保留独立有界通道，界面不直接依赖自动化执行器。

`native_onboarding` 创建独立本地启动配置并连接服务，`native_panel` 维护模型/设备/声音草稿和四步向导，`worker_native` 发送带请求 ID 的控制命令。连接断开后重新查询已确认状态，变更结果未知时不自动重发；下载、音频导入和模型加载由服务执行。

共享样式只依赖窗口绘制基础，不依赖聊天状态、模型或设备。欢迎页、设置页、预览和记忆面板直接使用共享 UI 模块。`ui/test_support.rs` 仅在测试时提供离屏绘制、控件定位和输入事件辅助，页面测试不依赖其他页面的测试模块。外形素材位于该包的 `assets/`，预览示例位于 `examples/`；调整渲染文件位置时需要同时检查示例和资源嵌入路径。

同一功能的实现与测试在对应 Rust 模块附近维护。部分桌面模块仍用 `#[path]` 将平铺文件组成子模块；目录整理应保持已有模块所有权和运行边界，不能只移动文件而遗漏示例、测试与文档引用。

## 服务与存储内部

`ai-ex-service/src/main.rs` 是组合根。当前源码的回放与观察按下列入口定位：

| 模块 | 维护范围 |
| --- | --- |
| `template_game` | 清单、图片、几何与独立 CLI 回放 |
| `template_host::TemplateHost` | 服务持有的合成会话、代次控制、聊天/语音占用与暂停仲裁 |
| `conversation_activity::ConversationActivity` | 排队和活动提交的占用登记及结算；客户端等待结束不代替任务结算 |
| `strategy_loop` | 可选慢速观察，只建议同一目标的搜索区域，由宿主核验后应用 |
| `native_runtime/` | 原生配置版本检查、异步组件操作、私人声音、托管对话与试听生命周期 |
| `native_ports` | 原生声音、转写和嵌入与现有会话端口的组合 |
| `native_desktop` | 独立的 Windows 窗口绑定、帧核对、许可与单步动作 |

`ai-ex-automation` 提供模板搜索、`ReflexSession` 和动作协调器。`StartTemplate` 使用 `DryRunAutomationPort` 合成回放。`StartNative` 通过 Windows 平台适配器执行受控单步操作，需单独在专用窗口验收。操作与预算合同见[模板回放](TEMPLATE_GAME.md#简体中文)。

`ai-ex-memory` 内部按记录/写入、召回/评分、实体/媒体查询和显式管理维护组织；具体入口见[记忆存储与检索职责](ARCHITECTURE.md#记忆存储与检索职责)。旧数据格式转换和 Chroma 快照桥接归 `ai-ex-migrate`，不由桌面直接访问旧数据库。迁移范围及验证检查点见[Rust 迁移记录](RUST_ONLY_MIGRATION.md#简体中文)。

## 文档与历史内容

| 位置 | 当前用途 |
| --- | --- |
| [docs/README.md](README.zh-CN.md) | 当前文档导航 |
| `docs/releases/` | 已发布版本的交付范围与验证记录；后续未发布改动不回写为旧版修复 |
| `docs/protocol/` | 协议样例与跨模块契约资料 |
| `crates/`、`native-workers/`、`xtask/` | Rust 实现和测试按包维护。旧版源码可在提交 `9ff6f1a` 下查阅 |
| `config_examples/*.json` | 旧配置参考；同目录的 JSONL 回放文件仍供 Rust 工具使用 |

旧功能和数据边界见[退役清单](LEGACY_RETIREMENT.md#简体中文)。源码退役不会迁移本机数据。检查 Git 跟踪的源码与启动命令时运行 `cargo xtask zero-python-source --project .`，发布前另按[工具索引](../tools/README.md#简体中文)检查实际便携包与运行包。

## 资源、私有数据与生成物

| 位置 | 边界 |
| --- | --- |
| `crates/ai-ex-desktop/assets/` | 当前程序内嵌人物素材，随桌面代码版本化 |
| `assets/`、`models/` | 旧路线与可选功能资源；是否使用由具体配置决定，不整体装入便携包 |
| `memory_db/`、根 `config.json`、`data/` | 本机专用，已加入忽略规则。从旧检出更新前先复制到仓库外，避免 Git 在切换版本时移除原先跟踪的文件 |
| `config/ai-ex.local.toml`、`config/control.token`、根 `token.json` | 本机配置与令牌，按现有忽略规则处理，不随角色或场景分享 |
| `native-v1.toml`、`native-bootstrap.toml` 及各自备份/令牌 | 本地准备的独立配置；便携模式位于 `data`，保留个人旧配置 |
| `native/packages/`、`native/voices/`、`native/jobs/` | 已校验组件、私人参考声音及临时作业，路径由原生配置解析；不进入人物/场景分享 |
| `config/native-catalog.json`、`docs/native-distribution/` | 当前固定组件目录，以及固定输入的来源、摘要与许可材料；生成顺序见[原生发行工具](../xtask/NATIVE_DISTRIBUTION.md#简体中文) |
| `target/`、`crates/ai-ex-desktop/target/`、`native-workers/target/` | 三个构建入口的生成目录，也可保存验证证据，不提交构建缓存 |
| `dist/` | Windows 便携包输出，打包工具仅装入明确列出的分发文件 |
| `logs/`、历史缓存 | 本机生成物，可能包含私人内容，分享诊断前先核对 |

根目录的历史资源并非全部被 Git 忽略。判断能否分享时以实际跟踪状态和内容为准，不能只凭目录名称。此次结构说明不改变已有数据、模型或旧资源的存放位置。

## 结构变更的检查范围

新增 Cargo 包需要明确所属 workspace、实际清单路径和允许依赖；同名包不能借不同本地路径绕过依赖边界。检查器同时核对 `crates/` 直接子目录里的包清单是否登记。

移动模块时保留存储键、协议版本和人物标识，检查所有模块声明、资源路径、示例及文档链接，再执行相关测试。界面代码的目录调整还需验证启动与关键操作；离屏结果不能替代真实设备验收。

Git 换行规则集中在根 `.gitattributes`：Rust、TOML、Markdown 等使用 LF。Rust 格式继续使用 `cargo fmt`。

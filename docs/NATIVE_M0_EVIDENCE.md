# Native validation evidence

[简体中文](#简体中文) · [All guides](README.md)

The initial Windows CPU file-based workflow passed on 31 October 2026. This page records the inputs, measurements and limits of that run, followed by later integration checks. Use the exact model and runtime versions when comparing timings.

Distinguish verified model files, worker requests, generated audio and actual hardware playback. An offline file test cannot establish microphone quality, interruption timing on a device or end-to-end setup on a different machine. Use [worker probes](NATIVE_WORKERS.md) to reproduce the file checks and the [manual test plan](MANUAL_TEST_PLAN.md) for device tests.

## 简体中文

[English](NATIVE_M0_EVIDENCE.md) · [中文索引](README.zh-CN.md)

## M0 原生验证证据

最新整理：2026-11-02。**M0 的 Windows CPU 原生文件链路已于 2026-10-31 通过**；0.9 已完成本机服务/桌面回归、正式运行组件的文件推理和便携包检查。控制/文件测试、产品推理和设备验收分别记录，不能互相替代。阶段门槛见[迁移路线](NATIVE_MIGRATION.md#简体中文)，最终交付见[0.9 版本说明](releases/0.9.0-alpha.1.md#简体中文)。下文保留 M0 的成功与此前失败记录。

## 0.9 发行验证（2026-11-02 整理）

下列测试使用合成文件、HTTP mock、私有测试目录或真实控制协议；没有打开扬声器、麦克风或桌面窗口，没有操作私人模型/记忆。测试存在重叠，不将数量相加。

| 范围 | 实际结果 | 不代表什么 |
| --- | --- | --- |
| `ai-ex-model-manager` | 16 项测试通过、严格 Clippy 全目标通过；覆盖下载/ZIP/目录导入、摘要错误、模拟空间不足、旧版本保留、运行依赖/租约、OS 锁、真实 junction、2 MiB 单文件内取消及重开锁 | 不证明公开模型服务器的完整下载、真实模型质量或干净环境安装 |
| 主工作区完整回归 | 696 项通过、0 失败、4 项默认忽略；全部目标/全部特性严格 Clippy 通过 | 默认忽略的设备、Chroma 和显式模型用例不计入通过数；其中服务 CPU 项另行执行如下 |
| 服务 `native_runtime::tests` | 7 项通过；涵盖缺模型、私人 WAV/CAS/人物绑定、坏配置保留、存储恢复、关闭和试听代次。服务控制另有迟到试听不打断新聊天的回归通过 | 合成 worker 不会产音频，不证明声卡或模型听感 |
| 服务 `native_setup` 默认进程用例 | 3 项通过、1 项默认忽略；真实 RPC、中文目录、播放关闭拒绝、声音私存、设置 CAS、Unicode 人物 ID、缺失原生配置拒绝、EOF 和重启；严格 Clippy 通过 | CPU 项另行提供固定输入并实际执行，不把默认忽略状态算作通过 |
| 服务真实 CPU 用例 | 显式执行 1 项通过；离线导入固定运行/对话/BGE 文件，完成中文对话、文字打断、记忆重建及关闭/重启恢复 | 未打开设备，不等同于物理音频打断或完整离线桌面验收 |
| 桌面及声音投影 | 完整回归 167 项通过、0 失败、6 项旧图片导出用例忽略；全部目标严格 Clippy 与 fmt 通过 | 是离屏/状态验证，包含声音导入、试听投影及点击代次；真实 GUI 和设备未测 |
| 原生工作区 | 支持库 4 项测试通过，3 类 worker 实际 release 构建通过；严格 Clippy、fmt 通过，锁文件保持一致 | 不把构建或本机检查当作干净环境验收 |
| 正式运行组件 | 561 个文件的大小/SHA 全部核对，内嵌 Sources 字节精确一致；3 EXE 与 8 DLL 导入闭合，Sherpa UTF-8 PE manifest 核对通过 | 安装器不执行或递归展开对应源码归档 |
| 正式便携包 | 8 个允许文件、中文/空格路径、不同工作目录、精简 PATH、三个程序版本、服务回放、不完整包拒绝均通过 | 无窗口安装检查与合成服务路径，真实 GUI 和设备仍未测 |
| 远端质量检查 | [SourceCommit 的 Windows CI](https://github.com/QwQBiG/AIex/actions/runs/41408395003)核心/桌面/原生三个 job 全部成功 | CI 不运行真实模型或设备 |
| 0.9 原生 Rust 分发输入 | 锁定 Windows GNU 元数据含 7 个自有包与 247 个 registry 包；全部归档 SHA 对照锁文件通过，470 份许可材料大小/摘要及 UTF-8 LF 通过；新增 16 份材料再次对照原归档字节 | 原归档和必要构建材料已进入正式 Sources/Runtime |
| 便携程序许可 | 服务全部特性、迁移器与桌面的实际依赖闭包含 317 个 registry 包、35 个自有包；590 份原始或固定提交材料核验通过，含字体及嵌套 notices | [许可文本](PORTABLE_THIRD_PARTY.txt)和[库存](PORTABLE_THIRD_PARTY.json)保持冻结，许可文本已随便携包交付 |
| 包登记 | 三份 `cargo metadata --no-deps --locked --offline` 均退出 0：36 + 1 + 4 = 41 包 | 不能代替架构允许依赖检查或运行验收 |

主工作区日志为 `target/final-workspace-09-r5.log`、`target/final-workspace-09-clippy-r5.log`；桌面及控制证据为 `target/native-setup-checks-20261101/evidence.json`。局部控制回归还保存在 `target/native-model-manager-20261101/`。这些用例结果与正式分发物的文件校验、实际模型复验分别记录，不相互替代。

服务 CPU 结果见 `target/native-service-cpu-20261101/run-04-result.json`：两次原始回答分别为“青鹭”和“晚安”，调用耗时 16,977 / 16,451 ms。文字打断确认 31 ms，确认后无旧轮次片段；该数值不是物理声音停止延迟。冷启动笔记先保留文本并使用既有两秒富化预算，随后显式原生 CLI 重建耗时 13,785 ms，核对同一记录的身份、文本、来源和 revision 不变，得到 512 维 BGE 固定空间向量，重启后仍保留。所有输入来自已校验本地文件，没有下载模型或打开设备。

正式运行包已在中文/空格组件及作业路径、精简 PATH 下完成 BGE → Kokoro → 私人 WAV 副本导入 → Qwen 参考克隆 → Whisper 文件链路，退出 0，无自有工作进程或临时 actor 目录残留，原模型清单字节和写入时间保持不变。BGE 三组向量均为固定空间的 512 维，重复/不同输入余弦分别为 `0.9999999859` / `0.3127497134`。两段音频均为非静音 24 kHz 单声道 PCM16，分别为 7.877 / 1.920 秒，克隆短句识别为“你好,我在这里。”，默认长句仍有漏字和繁简差异。

该正式探针记录 BGE 冷加载 17,371 ms、默认声音调用 31,681 ms、参考克隆调用 56,140 ms、两文件识别阶段 7,243 ms。验收使用 4 个逻辑处理器、低优先级并伴有后台编译，属于功能验证，不构成与旧运行包的性能比较；调用耗时不是首次可听发声指标。没有调用 Python、打开 GUI 或音频设备，也没有人工评估听感和声纹相似度。先前开发包结果仍保存在 `target/native-provider-20261101/utf8-verification.json`，正式探针与便携验证报告由发布流程保存。

正式 Runtime 为 206,546,614 B、SHA256 `035e49d14cd0851ff8c3035c5196a89ad5eb81df72847ef8aef4f9ec60a0ea36`；Sources 为 148,287,163 B、SHA256 `a42d05d404890f56e237a2dcbf7de847dda31169183ce9e19f6ca7171966b6bc`；便携包为 53,270,482 B、SHA256 `bf760bb8fec0f0bab2d281c1218d5622cae7de88447ebef0a9ca348273748b1a`。运行组件源码固定为 `d32feac5ef1c5b3eb7f47a3c547d4ba95c7aca74`，冻结快照保留构建时点的文案；最终状态以[版本说明](releases/0.9.0-alpha.1.md#简体中文)为准，发布后文档更新不改变运行组件或源码摘要。

0.9 Rust 分发库存与现有 13 个原生源码归档合计采用 260 条 Sources 输入，数量由实际清单计算。锁文件摘要 `97eedfd42e7b7135512c5d906c6e78db21824d8704b5909cdebf54c0917bdb23`，元数据、全部归档核对、许可原文及已有输出拒绝路径的结果在 `target/native-inventory-20261101/{metadata,summary,validation}.json`；旧 2026-10-31 的 238 包记录仍属于下面的 M0 历史。

| 最终验收项 | 当前状态 |
| --- | --- |
| 服务级真实 CPU 模型组合 | 通过上述显式文字/记忆/打断/重启用例；音频适配器另有文件链路结果，不外推到设备 |
| 中文/空格路径的原生链路 | 正式 Runtime 的完整文件推理及退出回收已通过，未使用真实设备 |
| 最终便携包、Runtime ZIP、对应源码及本地 SHA256 | 全部通过；公开下载文件按发布流程在上传后独立复核 |
| 真实扬声器、麦克风、听感、音色相似度及实际抢话 | not_run；由用户按[操作流程](MANUAL_TEST_PLAN.md#简体中文)触发 |
| GPU 包、未安装 Python 的干净 Windows、完整离线桌面重启 | not_run |

0.9 保留原来的 OC、角色/场景、记忆工作台和外部连接；不删除 125 个旧 Python 文件。0.10 / 1.0 仍未完成，0.9 大版本发布后暂停等待用户测试。

## 2026-10-31 原生工作进程验收

新增 `native-workers/` 独立 Rust 工作区，三个后端使用现有受限 stdio 协议与监督器；`cargo xtask native-probe` 先校验必要文件，再启动独立工作进程并核对实际退出。完整参数见[验证入口](NATIVE_WORKERS.md#简体中文)。使用文件音频，没有启动麦克风、扬声器、桌面窗口或键鼠。

| 后端 | 实际 Windows CPU 结果 | 范围 |
| --- | --- | --- |
| 原版 Qwen3 4B / Ollama 0.40.11 | 双轮分别输出「原生运行验证通过。」「第二轮完成。」；raw 路径与取消后重启也通过，无思考正文、无输出过滤 | 固定 GGUF、独立地址/模型目录、4 线程、CPU 显存占用 0 |
| BGE 工作进程 | 三次 512 维结果；重复余弦 `0.9999999859`，不同输入 `0.3127497134`；新监督器确认关闭退出 0、非强杀、无残留 | 固定 tokenizer、CLS、L2 与空间标识；不是召回质量评估 |
| Kokoro 工作进程 | 启动 19,394 ms，中文合成 3,823 ms；24 kHz 单声道 PCM16、81,116 样本；关闭退出 0 | 同版 `zf_079` / `sid=46`；音频结构实际检查 |
| Whisper 工作进程 | 启动 18,067 ms，两次解码 1,993 / 1,093 ms；分别识别默认声音与参考克隆文件，关闭退出 0 | 默认声音识别有添字/繁体转换；克隆短句为「你好,我在这里。」 |
| Qwen Base 工作进程 | 最终启动 30,900 ms、克隆 20,522 ms，峰值工作集 4,607,553,536 B；24 kHz 单声道 PCM16、42,240 样本；关闭退出 0 | 合成参考与匹配文本实际进入模型；听感和声纹相似度未人工验收 |

本地对话采用 `Qwen/Qwen3-4B-GGUF` 固定修订 `bc640142c66e1fdd12af0bd68f40445458f3869b`，`Qwen3-4B-Q4_K_M.gguf` 为 2,497,280,256 B、SHA256 `7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5`。原失败输入的元数据实际为 Thinking 2507 专用变体，不能通过 `think:false` 改成原版非思考模型；旧文件不作为默认输入。模型标识、模板、参数和 manifest 均固定，不依赖移动的短 tag。

对话的活跃流式请求已观察到正文及 200 ms 内 843.75 ms CPU 运算；取消并回收整个自有进程树耗时 609.726 ms，残留 0。Qwen 克隆在开始标记后观察 500 ms、CPU 增加 937.5 ms，再经一秒协作等待后回收，总计 1,218 ms，无 WAV/残留。Kokoro 与 Whisper 的新 stdio 终末取消分别为 1,041 / 1,056 ms（含一秒协作等待），均为预期强杀，无取消输出交付；这两项定时用例不单独宣称已证明原生计算活动。旧文件探针的计算中取消结果继续保留。

缺 DLL、大小/摘要错误在启动前拒绝；重新计算正确摘要的坏 ONNX 实际进入原生加载后失败，界限保持在自有工作进程。启动错误保留原错误类型和原因，并带实际退出状态、强制回收标记及最多 8 KiB 的 stderr。普通关闭非 0 和取消期间自然崩溃均不会报告成功，预期强杀单独记录。大帧发送与等待共用截止时间，发送超时后终止不完整 stdio 会话。

固定分发输入见[原生分发清单](native-distribution/README.md#简体中文)：Ollama 定义为官方固定版本的 32 文件 CPU 子集，逐文件大小/摘要、ZIP 条目与 28 个程序签名均核对；未下载的 GPU 内容不属于该输入，整 ZIP 校验字段仍为 `false`。Sherpa/ORT 的 DLL、13 个原生源码归档、38 份原生许可/notices 与 Rust 工作进程锁定依赖材料均归档。238 个 registry 源码包逐 SHA 对照锁文件，运行与构建依赖分开记录。项目 MIT 正文为根目录 `LICENSE`。这不替代 0.9 实际程序包的文件、源码与许可随包检查。

最新完整主工作区回归为 615 项通过、2 项忽略、退出 0；之后监督器针对发送/退出/诊断的回归为 inference 23 项、xtask 5 项通过，严格 Clippy 与 fmt 通过。原生支持库 4 项测试、三个 worker 实际构建及严格 Clippy 通过；架构检查 38 包、13 正反例通过。测试范围重叠，数量不能相加。桌面未改动，前轮 156 项通过、6 项忽略的结果不作为本轮 UI 验收。

详细输入、输出、SHA、命令与报告保留在忽略目录：

- `target/m0-ollama-20261031/evidence-20261031.json`：固定原版模型、双轮/重启及活跃取消。
- `target/m0-worker-validation-20261031/bge-final-result.json`：最终监督器的 BGE 请求及退出。
- `target/m0-worker-validation-20261031/sherpa/`：固定 bundle、Kokoro/Whisper 正常及取消 JSON。
- `target/m0-worker-validation-20261031/qwen/evidence-20261031.json`：克隆、资源、取消、坏模型及原文件后验。
- `target/m0-protocol-review-20261031/`：发送截止时间、异常退出及启动诊断的复现/修复证据。
- `target/m0-distribution-20261031/all-materials-validation.json`：许可材料、锁文件与链接校验。

后续进入 0.9 的模型管理和产品接入。首次准备向导、真实播放与抢话、角色声音切换、离线重启、用户设备及未安装 Python 的干净 Windows 验收仍未执行；不能由本节推断完成整个零 Python 路线。

## 2026-10-29 检查点（历史）

| 项目 | 实际结果 | 尚待验证 |
| --- | --- | --- |
| 核心 workspace | 最新 601 项通过、1 项忽略；测试退出 0 | 不替代原生模型、设备或干净环境验收 |
| 桌面独立清单 | 156 项通过、6 项忽略；测试退出 0 | 未启动真实窗口或音频设备 |
| 静态检查 | 核心全特性/全部目标与桌面全部目标的严格 Clippy 均退出 0；核心和桌面 fmt 通过 | 产品接入后重新验证 |
| 模型清单基础 | 15 项测试、严格 Clippy、fmt 通过；包含中文前端字典格式 | 下载/导入事务和产品状态管理 |
| 推理与音频基础 | 全特性 20 项测试和严格 Clippy 通过，包含标准 PCM16、取消、迟到结果、代次/空间核对及启动超时 | 真实模型工作进程接入、播放时钟和文件回收 |
| 架构检查 | 33 包正常检查退出 0；故意违规用例退出 1 | 新增产品连接后继续检查 |
| Sherpa | 9 个文件用例完成：中文合成/识别、计算终止、坏模型隔离及音频格式转换 | 产品接入、听感、完整许可及对应源码材料 |
| Qwen 参考音色 | 36 文件校验、6 模型加载、中文克隆、303 ms 计算终止及坏模型检查通过 | 产品接入、听感/声音相似度及完整分发材料 |
| BGE 嵌入 | 本页所列 Windows CPU 文件推理与两个失败路径通过 | 产品接入、原生计算打断、分发许可材料闭合 |
| 托管本地对话 | 私有 CPU 实例、固定 GGUF 摘要和进程回收通过；非思考预设失败 | 非思考输出、正式程序包完整校验、计算中取消及分发材料 |
| 干净环境与整体体验 | not_run | 未安装 Python 的构建/便携运行；向导、语音、抢话、记忆和重启 |

测试范围存在重叠，不能将表中数量相加作为总测试数。当前项目中的旧实现仍保留，不能据此声称整个项目已零 Python。

## BGE 实测组合

Windows，`rustc 1.96.0`，`x86_64-pc-windows-gnu`，局部 LLVM-MinGW 工具链；未修改系统 PATH，未调用 Python。探针使用 `ort =2.0.0-rc.12` 的显式动态加载与 `tokenizers =0.21.4`，CPU 4 线程、进程绑定 4 个逻辑处理器并降低优先级。没有读取麦克风、播放声音或操作桌面。

模型固定为 `Qdrant/bge-small-zh-v1.5` / `46fbe35fd4374a00fee7de77dfddaeb6dd6a2c59`。运行库为已经校验的 Sherpa 1.13.8 Windows 包中的 ONNX Runtime，复制到独立目录后逐文件复核摘要；DLL 的 `FileVersion` 实测为 **1.28.2**，构建信息含提交 `33ca962`。本次实际推理证明了此组合可运行，不能扩展为所有运行库版本的兼容结论。

| 实际输入 | 字节数 | SHA256 |
| --- | ---: | --- |
| `model_optimized.onnx` | 94,781,076 | `1294ea4b6331115a353d81f96b85e8c8d7fdcc284453d5b2fab5b016230aad38` |
| `tokenizer.json` | 439,125 | `48cea5d44424912a6fd1ea647bf4fe50b55ab8b1e5879c3275f80e339e8fae26` |
| `onnxruntime.dll` | 17,799,168 | `7f66f939a881baf4f46a2216496798edf4a1429878b646d12674aa62f27d8a25` |
| `onnxruntime_providers_shared.dll` | 104,960 | `551d0e1fe4c227d8542314ba718d52f4379e0c7bfe729a37c59833a884e27b4d` |

分词包含特殊标记、最多 512 token；输出取第一个 token 的 512 维向量并做 L2 归一化，不添加检索指令。空间标识为 `bge-small-zh-v1.5:46fbe35:tokenizer-48cea5d4:raw-cls512-l2-max512`，后续改变模型、分词或预处理时不能混查旧空间。

本次对两次相同中文和一次不同中文进行文件推理。全部向量有限、维数为 512；自身与重复输入的余弦相似度均为 `0.9999999859`，不同输入为 `0.3127497134`。这些用例证明加载、分词、推理和向量处理实际执行，不是检索质量评测。

| 用例 | 退出码 | 结果 |
| --- | ---: | --- |
| 正常推理 | 0 | 加载 16,398 ms；三次推理 12 / 10 / 7 ms；进程总计 18,405 ms；采样峰值工作集 186,777,600 B |
| 缺失运行库 | 1 | 在调用原生加载器前检查缺失文件，290 ms 退出 |
| 损坏模型 | 1 | 返回 `InvalidProtobuf`，13,761 ms 退出 |

这是一组后台实测样本，包含当前机器调度与文件加载开销，不是性能承诺。三个子进程均已退出；探针不会自动重试失败推理。

## 参考音色与默认声音实测

参考音色使用 `wavekat-tts =0.0.5`、`ort =2.0.0-rc.12`、独立 ORT 1.28.2 和固定 `wavekat/Qwen3-TTS-0.6B-Base-ONNX` / `177cd39e2ddab0d4d7ce5152a7abc2d382621158`。36 个必要文件共 3,843,480,557 字节均完成校验；相同数据文件通过已核对摘要的私有硬链接复用。

Windows CPU release 探针完整加载六个模型并退出成功，加载 26.802 秒，采样峰值工作集 4,606,644,224 字节。另一独立进程用 7.867 秒的 Kokoro 合成参考音频生成「你好，我在这里。」：加载 24.291 秒、合成 21.179 秒、进程总计 46.889 秒，退出 0；输出为 24 kHz 单声道、44,160 样本、1.84 秒。RMS 为 0.071385，峰值为 0.416536，输出 SHA256 为 `30ece21879054fa694380dd621f0b9c6d486d264f1c3fafe639d74b8d2c7df1e`。原始记录位于 `target/m0-qwen-20261029/clone-result.json`。

该结果证明了参考音频、对应文本、六模型加载和生成路径实际执行。声音相似程度和听感尚未人工验收；目前也不代表服务已接入该后端。冷加载时限需依据实测设置，并在后台准备，不能占用控制请求的同步等待时间。

默认声音使用固定 Kokoro v1.1 的中文女声 `zf_079`，对应同版 `sid=46`；映射依据[同版官方示例](https://k2-fsa.github.io/sherpa/onnx/tts/all/Chinese-English/kokoro-multi-lang-v1_1.html)，不能跨版本复用裸序号。已生成 24 kHz、7.867 秒中文 WAV，RMS 为 0.068527。Whisper small INT8 读取该文件并实际完成中文识别，加载 17.403 秒、解码 3.157 秒，退出 0；原始识别包含添字和漏字，未宣称逐字准确。

Kokoro 和 Whisper 的受控取消探针在计算标记之后观察到 CPU 运算，自有进程分别在 62.075 ms 和 45.896 ms 内终止并回收。损坏 Whisper 模型导致原生 C++ 异常，进程退出码为 `-529697949`，异常被限制在探针进程内；不能把它解释为后端会返回普通 Rust 错误。九个用例的结果与运行文件清单在 `target/m0-native-backends-20261026/sherpa-final-evidence-20261029.json`。

Qwen 取消用例在合成调用开始后观察 500 ms，CPU 时间增加 765.625 ms，再发出终止请求；进程在 303 ms 内结束，退出 `-1`，没有生成目标 WAV。损坏首个 ONNX 文件返回 Protobuf 错误，12.211 秒后退出 `2`。结果与固定输入摘要在 `target/m0-qwen-20261029/evidence-20261029.json`。这些记录验证自有进程终止，不替代服务接入后的代次、队列和真实播放时钟验收。

Qwen 的原始输出为 Extensible Float32 WAV，Sherpa 当前文件读取器要求标准 PCM16。文件探针转换后，Whisper 实际识别为「你好,我在这里。」；转换输出摘要为 `efade52e719a48db2f8cfd5770394758a96ddb81153f2406d25f0fa0090275c7`。`ai-ex-inference::encode_mono_pcm16_wav` 已提供标准单声道 PCM16 编码，测试使用 `hound` 实际生成/读取 Extensible Float32 并验证转换结果；真实工作进程仍须在回复音频前接入此合同。

## 本地对话的失败门槛

固定 Ollama `v0.40.11` 与 Qwen3 4B GGUF 已在独立目录验证 CPU 私有服务、模型摘要和进程回收，未连接用户已有 Ollama。CPU 程序文件来自固定官方资产的受限条目提取，各条目完成大小/CRC、本地 SHA 与签名核对；**1,586,356,606 字节完整程序包的官方 SHA 尚未验证**，该 CPU 子集不是正式分发输入。

本次非思考预设未通过：`think:false`、固定派生模板和 `raw` 提示三种受限请求均输出推理内容，并在长度限制处结束。原始提示的真实换行与回复已核对，不能将该结果视为已验证的正常非思考回答。LLM 计算中的取消仍为 `not_run`。固定输入、请求/回复和 `M0Gate=failed` 记录见 `target/m0-ollama-20261029/evidence-20261029.json`、`nothink-result.json`、`raw-result.json` 及对应回复文件。


## 许可与证据位置

模型的[固定版本说明](https://huggingface.co/Qdrant/bge-small-zh-v1.5/blob/46fbe35fd4374a00fee7de77dfddaeb6dd6a2c59/README.md)声明 MIT。`ort` 发布源码含 MIT/Apache-2.0 正文，`tokenizers` 发布源码含 Apache-2.0 正文。ONNX Runtime 上游使用 [MIT 许可证](https://github.com/microsoft/onnxruntime/blob/main/LICENSE)。**这些声明尚未构成完整分发清单**：仍需按实际运行库来源补齐固定版本的许可证、版权与第三方 notices；模型转换来源和分发文件也要闭合核对。

当前可重复执行的验证命令见[原生工作进程](NATIVE_WORKERS.md#简体中文)。

另行尝试的 ORT 1.24.4 官方包仅有未完成片段，未通过完整摘要校验、未解压或执行；相关下载已经停止。当前可行性记录只采用已实际运行的 1.28.2 组合。

Sherpa/Kokoro 还需核对 eSpeak 与词典数据的许可证，不能以模型的单份许可代替全部运行文件。原生库缺失或损坏也必须通过受控工作进程隔离和启动超时回收；文件校验通过不等同于原生加载一定成功。

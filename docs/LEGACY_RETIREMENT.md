# Update an older checkout

[简体中文](#简体中文) · [All guides](README.md)

Before switching revisions, stop the application and copy `config.json`, `memory_db/` and any personal recordings or model files outside the repository. Keep a separate copy of portable `data/`. Older commits tracked some local files, so a checkout can remove them.

Use the [historical inventory](PYTHON_INVENTORY.tsv) to find a retired path and its capability ID. Look up that ID in the [acceptance matrix](LEGACY_CAPABILITY_MATRIX.tsv) for the Rust entry point and limits. The historical baseline is available in commit `9ff6f1a`.

[Inspect copies](../tools/README.md) and write converted data to a new destination. Check profile identities, counts and representative notes before switching. For rollback, reopen the previous application with its untouched data copy.

## 简体中文

[English](LEGACY_RETIREMENT.md) · [中文索引](README.zh-CN.md)

## AIex 遗留 Python 退役清单

## 开发分支已移除的内容

历史基线共有 125 份 Python 文件。先前已移除未接入的 `models/offline_embedding.py`、`src/offline_config.py`、`src/network_config.py`。其余 122 份源码、测试和脚本连同 `requirements.txt` 已按 Git 跟踪清单退役，旧文件可在提交 `9ff6f1a` 中回查。清单不包含用户配置、数据库、录音、模型、令牌、缓存或历史报告。

[逐文件清单](PYTHON_INVENTORY.tsv)保留旧路径与分类。按 `capability_ids` 在[能力矩阵](LEGACY_CAPABILITY_MATRIX.tsv)查找现有 Rust 入口、验证范围及未测项目。一个入口可能覆盖多个旧模块，旧测试按行为归入对应能力。

| 旧职责 | 当前入口和边界 |
| --- | --- |
| 启动、配置、会话和对话 | 桌面和服务使用 Rust。旧 JSON 通过 `ai-ex-migrate` 预览和写入独立文件，未映射的字段需核对。 |
| 声音、采集、识别和抢话 | 服务调度原生工作进程，Kokoro 提供内置音色，Qwen Base 接受参考录音和文本。旧训练权重不直接导入。 |
| 人物、字幕、快捷键、直播和 VTS | 原生桌面、舞台与受控平台适配器处理。主动输出默认关闭，淘汰随机错点和伪造评论。 |
| 记忆、来源、实体、媒体和备份 | Rust 存储、显式迁移器与原生 Chroma 工作副本。使用真实嵌入或词法回退，移除哈希伪向量。 |
| 模板、视觉和输入 | 有界合成回放与真实窗口单步分开。原生操作经过许可和审计，未把合成结果计作实机验收。 |
| 旧调优分支与诊断 | 合并重复优化变体，改用实际事件耗时、组件状态、原生探针和离线统计。固定性能建议不作为实测报告。 |
| 工程与测试 | Cargo 分别管理核心、桌面和原生工作进程。Rust `xtask` 负责构建、缓存维护、架构、诊断、分发和源码检查。构建与预览命令见[维护指南](../tools/README.md#简体中文)。 |

## 回查与回退

查阅旧文件可用 `git show 9ff6f1a:src/config.py`。更早移除的三份文件可从 0.10 标签查阅。旧版程序应使用独立解压目录和对应版本的数据备份。Git 历史只用于恢复代码，不能恢复私人数据。保留 `config_examples/` 下的 JSON 和 JSONL，尤其是仍供 Rust 使用的回放文件。

## 发布前仍需完成

源码退役不代表全部旧行为已经实机验证。检查清单见[迁移路线](NATIVE_MIGRATION.md#简体中文)和[整体验收流程](MANUAL_TEST_PLAN.md#简体中文)。

1. 核心、桌面和原生工作进程的构建、测试、严格 Clippy、格式和架构检查。
2. 源码、便携包及固定运行包检查，核对分发许可、对应源码与未检查的上游归档。
3. 未安装 Python 的 Windows 环境构建与运行，验证模型准备、离线会话、重启与退出。
4. 实际设备、VTS、专用窗口、许可、持久审计和急停。用关闭后的真实旧库副本验收导入、来源、备份与回退。

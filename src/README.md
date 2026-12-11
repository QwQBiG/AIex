# 旧模块迁移索引

当前源码位于 [`crates/`](../crates/)。本目录只保留旧路径的迁移说明。查阅退役前实现可用 `git show 9ff6f1a:src/conversation.py`，无需切换当前分支。

## 当前入口

| 入口 | 用途 |
| --- | --- |
| [桌面入口](../crates/ai-ex-desktop/src/main.rs) | 原生桌面、离线人物预览与连接入口 |
| [服务入口](../crates/ai-ex-service/src/main.rs) | 运行时与模型、记忆、声音等组件的装配 |
| [旧配置迁移](../crates/ai-ex-migrate/src/main.rs) | 旧 JSON 配置迁移工具 |
| [对话与打断](../crates/ai-ex-core/src/runtime.rs) | 轮次管理、模型响应与取消 |
| [语音与全双工](full_duplex_engine/README.md) | 采集、识别、发声和耗时检查 |
| [记忆与检索](memory_core/README.md) | 记忆管理、旧备份与数据库副本迁移 |
| [维护工具](../tools/README.md) | 配置验证、诊断、构建和打包 |

日常使用见 [Windows 便携版](../docs/PORTABLE_WINDOWS.md)，当前验收见[整体验收流程](../docs/MANUAL_TEST_PLAN.md)。

## 保留与迁移边界

旧配置、记忆数据库、模型、令牌和参考音频不能因为主线改用 Rust 而直接删除。配置迁移不等于 ChromaDB 或多模态记忆迁移；旧数据是否已迁移，需要分别核验。

按[能力对照表](../docs/LEGACY_CAPABILITY_MATRIX.tsv)核对替代范围和未测项目。另见[架构说明](../docs/ARCHITECTURE.md)和[测试入口](../tests/README.md)。

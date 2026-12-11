# 旧记忆的 Rust 迁移入口

[记忆工作台](../../docs/MEMORY_WORKSPACE.md)通过服务访问当前角色的 JSONL。存储、检索和来源关联由 [`ai-ex-memory`](../../crates/ai-ex-memory/src/lib.rs) 管理。旧格式转换使用便携包中的 [`ai-ex-migrate.exe`](../../crates/ai-ex-migrate/src/main.rs)。

先关闭旧程序并备份原始数据。按手头的备份类型选择一个入口，指定新输出路径和独立测试角色。

| 输入 | 迁移方式 |
| --- | --- |
| 旧记忆备份 | 按[迁移说明](../../docs/RUST_ONLY_MIGRATION.md)使用 `--memory-backup`。检查时间、来源与向量空间 |
| Chroma 数据目录 | 按[副本导出步骤](../../docs/CHROMA_BRIDGE.md)使用 `--chroma-copy-export`，再用 `--chroma-snapshot` 导入快照。原生服务只打开工作副本 |
| 已导出的多模态 JSON 数组 | 使用 [`--multimodal-memory`](../../tools/README.md#显式多模态快照导入)。旧主记忆备份中未保存的媒体对象无法恢复 |

重启后核对记录数量、角色隔离、同名实体和来源。未知主体或缺失来源的候选仍需人工核对。切换嵌入模型时先备份，明确选择新向量空间并按[工具说明](../../tools/README.md#rust-离线迁移与检查)重建索引。

真实旧库副本需要单独验收。保留原始数据库、快照及配置，避免用新格式覆盖旧数据。提交 `9ff6f1a` 中的 `src/memory_core/` 仅供追溯旧实现，Git 无法恢复本机私人记忆。

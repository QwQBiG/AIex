# 文档索引

[English](README.md) · [中文首页](../README.zh-CN.md)

当前主线是 Rust 数字伙伴工作室。新用户从[项目 README](../README.zh-CN.md)开始，准备反馈时使用[整体验收流程](MANUAL_TEST_PLAN.md#简体中文)。

## 使用与验收

| 文档 | 内容 |
| --- | --- |
| [Windows 便携版](PORTABLE_WINDOWS.md#简体中文) | 解压双击、首次体验、数据位置与更新 |
| [整体验收流程](MANUAL_TEST_PLAN.md#简体中文) | 独立测试配置、操作顺序、预期结果、故障记录 |
| [当前版本：0.10 原生操作与记忆迁移](releases/0.10.0-alpha.1.md#简体中文) | 窗口单步、来源记忆、陪伴设置、程序包及实际验证范围 |
| [Windows 原生操作](NATIVE_DESKTOP.md#简体中文) | 专用画布、精确许可、手动/视觉单步、快捷键与停止合同 |
| [桌面使用](DESKTOP_USER_GUIDE.md#简体中文) | 首次设置、托管/独立服务、诊断与重连 |
| [记忆工作台](MEMORY_WORKSPACE.md#简体中文) | 确认笔记、实体候选与来源核对、媒体及标签筛选、更正与单条遗忘的数据边界 |
| [模型后端](MODEL_BACKENDS.md#简体中文) | 模型地址、凭据、配置与健康检查 |
| [声音与表达](SPEECH_PRESENTATION.md#简体中文) | 语音、字幕、口型、取消与已知限制 |
| [0.8 历史版本说明](releases/0.8.0-alpha.1.md#简体中文) | 语义与来源记忆、显式迁移维护、服务和桌面的合成回放；本版继续保留 |
| [模板回放](TEMPLATE_GAME.md#简体中文) | 合成清单、暂停/停止、聊天语音仲裁、可选区域观察与有界搜索 |

## 角色与自由组合

- [角色收藏](CHARACTER_LIBRARY.md#简体中文)：新建、独立复制、版本与来源。
- [角色包](CHARACTER_PACKS.md#简体中文)：人格清单、预览应用与分享。
- [图片外形包](APPEARANCE_PACKS.md#简体中文)：内置插画与自定义图片的区别、状态映射、素材校验与导入。
- [场景组合](SCENE_PACKS.md#简体中文)：角色与外形保存、资源携带和启动恢复。
- [人格与记忆](PERSONA_MEMORY.md#简体中文)：身份分区、分类记录、实体来源、结构化媒体与召回边界。

## 架构与扩展

- [项目目录](PROJECT_LAYOUT.md#简体中文)：主线源码、共享模块、历史参考、资源与生成物的归属。
- [当前架构](ARCHITECTURE.md#简体中文)：实际模块、状态所有权、依赖方向和扩展边界。
- [Rust 性能基准](PERFORMANCE.md#简体中文)记录请求通知、摘要编码和模型目录校验的实测结果与复现方法。
- [数字人演进路线](DIGITAL_HUMAN_ROADMAP.md#简体中文)：后续载体、行为、关系与组合能力。
- [本地控制协议](CONTROL_PROTOCOL.md#简体中文) · [插件协议](PLUGIN_PROTOCOL.md#简体中文)
- [Bilibili 连接](BILIBILI_CONNECTOR.md#简体中文) · [离线直播模拟](SIMULATED_LIVE.md#简体中文)
- [开发约定](../CONTRIBUTING.zh-CN.md) · [Rust 工具指南](../tools/README.md#简体中文)
- [进程探针](NATIVE_WORKERS.md#简体中文) · [事件协议](protocol/README.md#简体中文) · [发行输入](native-distribution/README.md#简体中文)

## 历史与迁移资料

- [原生模型与零 Python 迁移](NATIVE_MIGRATION.md#简体中文)：M0、0.9 模型接入、0.10 交付和待用户验收范围、1.0 总门禁与发布后停止规则。
- [原生验证证据](NATIVE_M0_EVIDENCE.md#简体中文)：保留 M0 历史及当前产品接入的真实结果，区分文件推理、控制测试和未测设备。
- [原生发行工具](../xtask/NATIVE_DISTRIBUTION.md#简体中文)：固定输入、对应源码归档、RuntimeManifest 与派生目录的生成顺序。
- [迁移工具与显式多模态快照](../tools/README.md#显式多模态快照导入)：独立输出、dataclass JSON 数组格式与数据限制。
- [Chroma 桥接](CHROMA_BRIDGE.md#简体中文)：显式只读快照、离线导入及原生库验收边界。
- [完全 Rust 化进展](RUST_ONLY_MIGRATION.md#简体中文)：离线校验、旧备份与向量迁移、可选语义召回、实体及多模态切片、原子重建、实测基准及剩余迁移合同。

[旧版迁移与回退](LEGACY_RETIREMENT.md#简体中文) · [能力验收清单](LEGACY_CAPABILITY_MATRIX.tsv) · [版本记录](../CHANGELOG.zh-CN.md)

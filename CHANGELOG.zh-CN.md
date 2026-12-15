# 版本记录

[English](CHANGELOG.md) · [中文首页](README.zh-CN.md)

## 开发中

- 源码开发入口改为 `cargo dev`、`cargo dev-plan` 和 `cargo desktop`，旧脚本参数的替代命令见[开发指南](tools/README.md#简体中文)。新构建的便携包可双击 `ai-ex-platform-helper.exe` 打开测试画布。
- 本地准备向导可以拖入模型包、目录或参考录音，核对路径后再导入。
- 源码开发与测试使用 Rust 工具链。旧检出更新前请先[备份本机配置和记忆](SECURITY.zh-CN.md)。

## [0.10.0-alpha.1](docs/releases/0.10.0-alpha.1.md#简体中文)

新增专用窗口单步操作、记忆来源迁移和陪伴设置。

## [0.9.0-alpha.1](docs/releases/0.9.0-alpha.1.md#简体中文)

提供 Windows CPU 本地模型准备、语音和记忆检索。

## [0.8.0-alpha.1](docs/releases/0.8.0-alpha.1.md#简体中文)

加入记忆工作台与合成模板回放。

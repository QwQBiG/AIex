# 开发约定

[English](CONTRIBUTING.md) · [中文首页](README.zh-CN.md)

## 提交改动前

从[目录说明](docs/PROJECT_LAYOUT.md#简体中文)确认模块归属。先描述一个真实使用场景，再为改动补充最小回归测试。请用临时目录和合成数据复现问题，避免把用户配置、记忆或声音带入测试。

在 Windows 上使用 Rust 1.96 和对应链接器。桌面和原生工作进程各有独立清单。按改动范围选择验证命令。

```powershell
cargo dev --workspace core --task verify
cargo dev --workspace desktop --task verify
cargo dev --workspace native --task verify
cargo xtask zero-python-source --project .
cargo xtask architecture
```

原生工作进程的运行库准备见[构建说明](docs/NATIVE_WORKERS.md#简体中文)。将 `cargo dev` 换成 `cargo dev-plan` 可预览命令。完整检查使用锁定依赖，默认单任务编译。Rust、Markdown 和配置文件使用 LF，文本使用 UTF-8。

PR 中说明改动影响、已运行的测试与未验证的设备。修改存储或协议时，写明旧版本如何读取、迁移和回退。用户可见的改动请更新[版本记录](CHANGELOG.zh-CN.md)。

## Rust 格式

Rust 代码使用 `cargo fmt` 默认格式；独立桌面包通过其 Cargo 清单单独格式化。

## 架构边界

- `ai-ex-domain`：无 I/O 的领域类型与事件。
- `ai-ex-core`：状态机、业务编排和端口定义。
- 适配器分别位于 `ai-ex-ollama`、`ai-ex-deepseek`、`ai-ex-koboldcpp`、`ai-ex-vts`、`ai-ex-audio` 等实际包中。
- `ai-ex-service`：组合根和进程入口。
- `ai-ex-desktop`：独立桌面客户端，通过本地控制协议调用服务，不直接依赖模型、设备或会话运行时。

新功能不得直接耦合 UI、音频设备和网络调用；先定义核心端口，再在适配器实现。

当前分层、数据流和扩展方式见[架构说明](docs/ARCHITECTURE.md#简体中文)。架构检查覆盖核心包和独立桌面包。

## 文档

首页、索引和仓库指南默认使用英文，同步更新同目录下的 `.zh-CN.md`。专题页先写英文，保留“简体中文”章节与原有标题。操作步骤请保留实际界面文字，检查两种语言中的命令、版本与链接。

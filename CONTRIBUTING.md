# 开发约定

## 提交改动前

从[目录说明](docs/PROJECT_LAYOUT.md)确认模块归属。先描述一个真实使用场景，再为改动补充最小回归测试。请用临时目录和合成数据复现问题，避免把用户配置、记忆或声音带入测试。

在 Windows 上使用 PowerShell 7 和 Rust 1.96。桌面和原生工作进程各有独立清单。按改动范围选择验证命令。

```powershell
./tools/dev.ps1 -Workspace core -Task verify
./tools/dev.ps1 -Workspace desktop -Task verify
./tools/dev.ps1 -Workspace native -Task verify
cargo xtask zero-python-source --project .
./tools/check_architecture.ps1
```

原生工作进程的运行库准备见[构建说明](docs/NATIVE_WORKERS.md)。构建前可加 `-Plan` 查看命令。完整检查使用锁定依赖，默认单任务编译。Windows 启动脚本使用 CRLF，Rust、Markdown 和配置文件使用 LF，文本使用 UTF-8。

PR 中说明改动影响、已运行的测试与未验证的设备。修改存储或协议时，写明旧版本如何读取、迁移和回退。用户可见的改动请更新[版本记录](CHANGELOG.md)。

## Rust 格式

Rust 代码使用 `cargo fmt` 默认格式；独立桌面包通过其 Cargo 清单单独格式化。

## 架构边界

- `ai-ex-domain`：无 I/O 的领域类型与事件。
- `ai-ex-core`：状态机、业务编排和端口定义。
- 适配器分别位于 `ai-ex-ollama`、`ai-ex-deepseek`、`ai-ex-koboldcpp`、`ai-ex-vts`、`ai-ex-audio` 等实际包中。
- `ai-ex-service`：组合根和进程入口。
- `ai-ex-desktop`：独立桌面客户端，通过本地控制协议调用服务，不直接依赖模型、设备或会话运行时。

新功能不得直接耦合 UI、音频设备和网络调用；先定义核心端口，再在适配器实现。

当前分层、数据流和扩展方式见[架构说明](docs/ARCHITECTURE.md)。架构检查覆盖核心包和独立桌面包。

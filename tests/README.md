# Rust 测试入口

当前测试由 Cargo 执行，分布在 [`crates/`](../crates/)、[`native-workers/`](../native-workers/) 与 [`xtask/`](../xtask/)。历史测试可在提交 `9ff6f1a` 的 `tests/` 下查阅。

## 当前 Rust 验证

自动检查以 [Rust CI](../.github/workflows/rust.yml) 为准。核心工作区、桌面和原生工作进程各有独立清单。先运行受影响的包，完整验证时依次运行各工作区。原生工作进程需要按 CI 的固定版本和摘要准备 Sherpa 库并配置 `SHERPA_ONNX_LIB_DIR` 及 DLL 搜索路径。

在仓库根目录的 PowerShell 中用以下命令执行检查。

```powershell
./tools/dev.ps1 -Workspace core -Task verify -Jobs 1
./tools/dev.ps1 -Workspace desktop -Task verify -Jobs 1
./tools/dev.ps1 -Workspace native -Task verify -Jobs 1
cargo xtask architecture
cargo xtask zero-python-source --project .
```

测试分布在各 crate 的源码测试模块和集成测试目录，例如[运行时取消测试](../crates/ai-ex-core/src/runtime_cancellation_tests.rs)、[记忆管理测试](../crates/ai-ex-memory/src/management_tests.rs)、[服务生命周期集成测试](../crates/ai-ex-service/tests/lifecycle.rs)与[桌面源码](../crates/ai-ex-desktop/src/)。架构检查与其独立回归入口见[工具索引](../tools/README.md)。

自动检查不能替代真实模型、窗口、音频设备与外部服务的实际验收。整包启动、人物与场景、对话、记忆及可选设备的操作步骤见[整体验收流程](../docs/MANUAL_TEST_PLAN.md)；没有准备对应服务或设备的项目应记录为“未测”。

`zero-python-source` 只检查 Git 跟踪文件、依赖和启动命令。发布时还需分别检查解压后的便携包与原生运行包，入口见[工具索引](../tools/README.md)。未安装 Python 的 Windows 构建和离线运行需要单独验证。

# Configuration and replay examples

[简体中文](#简体中文) · [All guides](../docs/README.md)

Use the [desktop TOML template](../config/ai-ex.desktop.example.toml) for current settings. The two JSONL files supply stage and automation [replays](../docs/DESKTOP_USER_GUIDE.md). The JSON samples exercise older configuration formats.

Run this read-only check from the repository root. It checks a subset of fields.

```text
cargo run --locked -p ai-ex-migrate -- --check-legacy-config --input config_examples/basic_config.json
```

[Back up](../SECURITY.md) before converting personal data. Keep private settings outside this directory.

## 简体中文

[English](README.md) · [中文索引](../docs/README.zh-CN.md)

## 配置与回放样例

当前桌面使用 [TOML 配置](../config/ai-ex.desktop.example.toml)。这里保留两类独立测试输入。

- `stage-replay.jsonl` 和 `automation-replay.jsonl` 供 Rust 服务回放，命令见[桌面使用指南](../docs/DESKTOP_USER_GUIDE.md#简体中文)。
- 三个 JSON 文件用于检查旧配置兼容性。可在仓库根目录执行下方命令，只读检查部分字段。

```powershell
cargo run --locked -p ai-ex-migrate -- --check-legacy-config --input config_examples/basic_config.json
```

转换真实配置前先[备份](../SECURITY.zh-CN.md)。请勿将个人配置复制进样例目录。

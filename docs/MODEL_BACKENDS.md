# Model connections

[简体中文](#简体中文) · [All guides](README.md)

For the managed local runtime, use **准备本地伙伴** in the [desktop setup wizard](DESKTOP_USER_GUIDE.md). For an existing server, choose **连接模型并开始对话**. Review the destination before sending anything private.

| Backend | What to configure | First check |
| --- | --- | --- |
| Ollama | Select `model.backend = "ollama"` and set the server and installed model in `[ollama]`. | Confirm the selected model is available on that server. |
| KoboldCpp | Set `koboldcpp.base_url` to the running server, typically `http://127.0.0.1:5001`. | Load the model and check the port and `/api/v1/model`. |
| DeepSeek | Set `DEEPSEEK_API_KEY` in the environment that starts the service. Keep it out of files and logs. | For 401 or 403 check the credential. For 404 check the base URL. Use `https://api.deepseek.com` without the completion path. |

## Check a source configuration

From the repository root, run only the line for your chosen provider. A connectivity check alone cannot prove a prompt will succeed.

```text
cargo run -p ai-ex-service -- --config "config/ai-ex.deepseek.toml" --check
cargo run -p ai-ex-service -- --config "config/ai-ex.koboldcpp.toml" --check
```

Once the check succeeds, replace `--check` with `--prompt "Hello"` to test a short reply. Only the selected backend is checked. DeepSeek sends answer text to speech and captions. Internal reasoning stays out of both.

## 简体中文

[English](MODEL_BACKENDS.md) · [中文索引](README.zh-CN.md)

## AIex 模型后端操作手册

由本地向导管理模型时，选择“准备本地伙伴”。连接已有服务时，选择“连接模型并开始对话”。发送前确认目标地址和内容。服务按配置选择后端，只检查选中的服务。

## DeepSeek V4

官方 API 地址是 `https://api.deepseek.com`，当前 V4 API 型号为 `deepseek-v4-flash` 和 `deepseek-v4-pro`。默认测试配置使用 Flash 的非 thinking 模式，速度和成本更适合先验收链路。

在启动服务的环境中设置 `DEEPSEEK_API_KEY`，避免将密钥写入命令历史或配置。

密钥不会写入 TOML、Git 或日志。使用仓库配置进行健康检查和一次对话：

```powershell
cargo run -p ai-ex-service -- --config "config/ai-ex.deepseek.toml" --check
cargo run -p ai-ex-service -- --config "config/ai-ex.deepseek.toml" --prompt "你好，请用一句话确认 DeepSeek 已接入。"
```

切换 Pro 或 thinking 模式，修改 `config/ai-ex.deepseek.toml`：

```toml
model = "deepseek-v4-pro"
thinking = true
reasoning_effort = "high"
```

`reasoning_content` 只用于内部推理，不会进入角色台词、TTS 或字幕；服务只转发 `delta.content`。

## KoboldCpp

启动 KoboldCpp，并确认它监听 `http://127.0.0.1:5001`。然后执行：

```powershell
cargo run -p ai-ex-service -- --config "config/ai-ex.koboldcpp.toml" --check
cargo run -p ai-ex-service -- --config "config/ai-ex.koboldcpp.toml" --prompt "你好，请用一句话确认 KoboldCpp 已接入。"
```

如果 KoboldCpp 使用其他端口，只修改配置中的 `koboldcpp.base_url`。服务使用 `/api/v1/model` 做健康检查，使用 `/api/v1/generate` 做 SSE 流式生成。

## Ollama 兼容

Ollama 适配仍然保留。使用原来的 `model.backend = "ollama"` 和 `[ollama]` 配置即可；没有安装 Ollama 不会影响 DeepSeek 或 KoboldCpp 配置的解析和构建。只要选择 Ollama，`--check` 才会检查 Ollama。

## 排错顺序

1. 先运行 `--check`，确认是配置错误、密钥错误还是外部服务未启动。
2. DeepSeek 返回 HTTP 401/403 时，检查当前 PowerShell 会话的 `DEEPSEEK_API_KEY`。
3. DeepSeek 返回 HTTP 404 时，检查 `base_url` 是否为 `https://api.deepseek.com`，不要把 `/chat/completions` 写进配置。
4. KoboldCpp unavailable 时，确认端口、模型已加载，并在浏览器或 `Invoke-WebRequest` 中确认服务可达。
5. 流式响应只显示文本增量；thinking 的内部内容不显示是设计行为。

官方参考：

- https://api-docs.deepseek.com/quick_start/pricing/
- https://api-docs.deepseek.com/api/create-chat-completion/
- https://api-docs.deepseek.com/api/list-models

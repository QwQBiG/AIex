# Bilibili live events

[简体中文](#简体中文) · [All guides](README.md)

Run the [offline simulator](SIMULATED_LIVE.md) first. For a real connection, enable **接收 Bilibili 直播事件** during setup, enter the room ID and supply the name of the environment variable holding the cookie. Set its value in the environment that starts the service. Keep the value out of configuration files, screenshots and logs.

The connector handles WebSocket setup, packet boundaries, message mapping and reconnection. It emits normalized events for the core. Receiving events is disabled by default. Check the room, environment and connection state before investigating event filters.

## 简体中文

[English](BILIBILI_CONNECTOR.md) · [中文索引](README.zh-CN.md)

## Bilibili 连接器（Phase 4）

`ai-ex-bilibili` 只负责 WebSocket 连接、握手、数据包边界解析、平台消息映射和断线重连；输出统一的 `LiveEventEnvelope`，不把 Bilibili 字段带进核心状态机。

当前连接器：

- 默认连接 `wss://broadcastlv.chat.bilibili.com:443/sub`，房间号由 `BilibiliSettings` 提供。
- 支持 `DANMU_MSG`、`SEND_GIFT`、`INTERACT_WORD`（关注）、`SUPER_CHAT_MESSAGE`、开播/下播通知的边界映射。
- 读取 Cookie 只通过显式环境变量名配置；不把 Cookie 写入配置文件或日志。
- 连接中断后按 `reconnect_delay_ms` 重连；连接保持期间每 30 秒发送协议心跳；平台输入异常只返回连接器错误。 连接器同时暴露共享健康状态，服务会投影“连接中/已连接/断线重连/失败”到桌面诊断。
- WebSocket 数据包采用大端长度/操作码解析；握手使用协议版本 2，版本 2 的 zlib 压缩包会在边界解压并递归解析内部数据包；单个输入或解压包超过 8 MiB 会拒绝，版本 3 Brotli 在未启用编解码器时明确报错，避免把未解压数据误当作 JSON。礼物优先使用平台 `tid` 作为事件 ID，避免同类礼物被错误去重。模拟连接器和 JSONL 回放始终可用。

无真实账号时运行完整模拟路径：

```powershell
cargo run -p ai-ex-simulator -- --input config/simulated-live.jsonl --speed 20
```

真实连接器的账号权限、Cookie 生命周期和平台协议属于部署边界；生产接入前仍应在目标账号和网络环境补充真实连接契约测试；当前代码已用本地 fake WebSocket 覆盖握手、事件接收、断线重连和重复事件 ID，再由 EventBus 验证重复投递被丢弃，同时覆盖 zlib、嵌套包、包大小上限和限流边界。Brotli 需要显式启用编解码器后再开放。
## 服务端接入（可视化向导或配置文件）

桌面首次设置窗口可以勾选“接收 Bilibili 直播事件”，填写房间号和 Cookie 环境变量名。向导只保存环境变量名，不保存 Cookie 内容；默认仍为关闭状态。

开发者或部署脚本可以在本机配置中启用：

~~~toml
[bilibili]
enabled = true
room_id = 123456
endpoint = "wss://broadcastlv.chat.bilibili.com:443/sub"
cookie_env = "BILIBILI_COOKIE"
reconnect_delay_ms = 2000
auto_react = false
response_mode = "suggest"
reaction_cooldown_ms = 5000
~~~

然后启动服务：

~~~powershell
$env:BILIBILI_COOKIE = "你的 Cookie"
cargo run -p ai-ex-service -- --config "config/ai-ex.local.toml"
~~~

连接器在服务后台运行，收到的弹幕、关注、礼物和醒目留言先经过统一事件总线，再投影到 memory.path。默认 `response_mode = "suggest"`，只在桌面开发者日志和终端显示“建议反应”；`automatic` 才允许自动提交到本地 Runtime，`confirm` 保留为必须人工确认的扩展模式；旧配置 `auto_react = true` 仍兼容为 `automatic`。开启后也只调用现有 Runtime 生成角色语音/表情反应，不会向 Bilibili 自动发言。reaction_cooldown_ms 用于限制自动反应频率，急停状态会阻止新反应。连接器断线或平台不可用时，核心对话和桌面控制不会被拖垮；真实账号网络连接需要在目标机器上单独验证。

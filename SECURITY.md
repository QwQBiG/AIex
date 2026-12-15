# 安全与隐私

- 本地模式首次下载需要联网。使用外部模型、直播连接或角色服务时，先确认目标地址和会发送的内容。
- 控制令牌只供本机客户端使用。请勿公开令牌、完整配置、数据库、参考录音、未经检查的日志或截图。若凭据曾公开，先撤销并重新生成。取消跟踪文件不会清除旧提交。
- 更新前退出桌面和服务，把便携目录下的 `data/` 备份到独立位置。旧源码用户另存根目录的 `config.json` 与 `memory_db/`。仅对副本操作，确认迁移结果后再切换。
- 窗口输入只在自己控制的专用测试窗口中验证。先阅读[绑定和停止说明](docs/NATIVE_DESKTOP.md)。

## 报告问题

普通故障请提供版本、最短复现步骤、期望行为和已脱敏的错误信息。涉及凭据、隐私或安全漏洞时，请使用仓库 Security 页可用的私密报告渠道。若未开放，可在公开 Issue 中仅请求维护者提供私密联系方式。

Keep credentials, recordings and memory private. For sensitive reports, use private reporting when available or ask for a private contact without posting sensitive details.

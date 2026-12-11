# 全双工语音的 Rust 入口

在桌面“准备本地伙伴”中先准备声音并试听。需要语音输入时，再准备 Whisper，启用麦克风并应用设置。服务重启后，先检查中文转写，再试着在回复中途说话，确认旧回复没有补播。操作步骤见[整体验收流程](../../docs/MANUAL_TEST_PLAN.md)。

| 环节 | 当前实现 |
| --- | --- |
| 麦克风采集与语音检测 | [采集适配器](../../crates/ai-ex-capture/src/lib.rs)、[语音检测](../../crates/ai-ex-duplex/src/vad.rs) |
| 输入协调和打断 | [全双工控制器](../../crates/ai-ex-duplex/src/controller.rs)、[会话运行时](../../crates/ai-ex-core/src/runtime.rs) |
| 转写与合成 | [原生模型适配器](../../crates/ai-ex-native-models/src/lib.rs)、[服务接入](../../crates/ai-ex-service/src/native_ports.rs) |
| 播放、口型与字幕 | [音频队列](../../crates/ai-ex-audio/src/lib.rs)、[语音表现说明](../../docs/SPEECH_PRESENTATION.md) |

“正在接收或识别语音”只显示输入活动，无法提供逐字转写。用 [`native-probe`](../../docs/NATIVE_WORKERS.md) 测试文件推理，用 [`native-timings`](../../tools/README.md) 汇总同机多次报告。两者都不打开音频设备。听到首段声音的时间、回声和打断后的残留播放需要另做实机验收。

旧接口与示例保存在提交 `9ff6f1a` 的 `src/full_duplex_engine/`。旧文档中的性能指标不能用作当前版本的实测结果。

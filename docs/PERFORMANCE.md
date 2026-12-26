# Rust performance measurements

[简体中文](#简体中文) · [All guides](README.md)

## Model metadata and status

The [Windows x64 run at `6e8c261`](https://github.com/QwQBiG/AIex/actions/runs/51909376426) compared three operations in the same process. Each row measures a separate part of the application. Disk access, file hashing, model loading and inference are outside the timed sections.

| Operation | Baseline | Updated | Time saved |
| --- | ---: | ---: | ---: |
| Parse and compare six installed manifests | 2.222 ms | 0.317 ms | 85.7% |
| Look up one dialogue model's state | 1,236 ns | 30 ns | 97.5% |
| Check 991 relative paths | 227.75 µs | 120.90 µs | 46.9% |

The [metadata benchmark](../crates/ai-ex-model-manager/benches/efficiency/metadata.rs) checks that both implementations write identical manifest bytes. It then compares the previous JSON tree conversion with direct comparison of parsed records. The manager still checks file sizes and hashes on disk.

The status case uses the same empty store and cached package sizes for both paths. It compares building a full snapshot and finding one entry with querying that entry directly. The path case measures the Windows filename rules across 3,967 components, comparing uppercase string allocation with direct ASCII case comparisons.

## Request signals and digests

In the [Windows x64 run](https://github.com/QwQBiG/AIex/actions/runs/51897456406) at `d71a52c` with Rust 1.96.0, switching from Tokio watch channels to Asyncband latches saved 25.1% with task scheduling included. Across the three passes the saving ranged from 22.8% to 26.0%. These timings cover coordination, so they cannot predict model response times.

| Two listeners | Watch | Latch | Time saved |
| --- | ---: | ---: | ---: |
| Direct notification | 410 ns | 85 ns | 79.3% |
| Notification with Tokio tasks | 1.646 µs | 1.232 µs | 25.1% |
| Request completion model | 523 ns | 143 ns | 72.7% |
| Active cancellation and cleanup model | 785 ns | 211 ns | 73.1% |

FastLabs bases reduced the cost of encoding a 32-byte digest. That saving stays roughly constant as the input grows. For 1 MiB, hashing dominates and the difference is under 1%.

| Operation | Per-byte formatting | bases, owned output | Time saved |
| --- | ---: | ---: | ---: |
| Hex only | 2,668 ns | 46 ns | 98.3% |
| SHA-256 + hex, 64 B | 2,960 ns | 193 ns | 93.5% |
| SHA-256 + hex, 64 KiB | 44.12 µs | 41.42 µs | 6.1% |
| SHA-256 + hex, 1 MiB | 664.82 µs | 662.10 µs | 0.4% |

For hex alone, writing to a preallocated string took 635 ns. Encoding into a 64-byte stack buffer took 8.5 ns when the caller could borrow the result.

### Catalog validation

| Model sources | Original `1a78d1b` | Indexed `54a8e8f` | Direct matching `1dce3e2` | URL comparison `d71a52c` |
| --- | ---: | ---: | ---: | ---: |
| Shipped order | 2.062 ms | 2.037 ms | 1.854 ms | 1.665 ms |
| Reversed | 2.058 ms | 2.025 ms | 1.970 ms | 1.789 ms |

All 430 shipped file sources follow manifest order. Checking exact pairs skips the index in this case. For other orders, removing each match from an index rejects duplicate and undeclared sources. Comparing URL segments directly avoids temporary lowercase strings. Together these changes saved 18.3% in shipped order and 11.7% in reverse order relative to `54a8e8f`.

### What the timings cover

- [Signals](../crates/ai-ex-model-manager/benches/efficiency/signals.rs) use two listeners. The task case includes spawning, synchronizing and joining two tasks on one Tokio thread. The other cases poll futures directly. Completion and cancellation model the state transitions and cleanup signal. They omit queueing, registry access, worker I/O and inference.
- [Digest cases](../crates/ai-ex-model-manager/benches/efficiency/digests.rs) check identical lowercase output before timing. Both the original per-byte formatter and `bases::Base16Lower::encode` return a `String`. The separate stack case returns a borrowed string. Hashing uses the same in-memory input and SHA-256 implementation for all encoders.
- [Catalog cases](../crates/ai-ex-model-manager/benches/efficiency/catalogs.rs) time validation after parsing. All four validators share the current hash helper. The fixture contains 417 HTTPS and 13 inline sources across five models, plus a runtime archive with 561 artifacts. The reverse case changes source order within each model while keeping manifest order fixed. No downloads or disk reads are timed.

## Reproduce the comparison

Run [Rust efficiency benchmarks](../.github/workflows/efficiency.yml) from the Actions tab for a historical comparison. It checks out three pinned validators, builds one optimized binary with two Cargo jobs and runs it three times on the same Windows runner. Each `BENCH` log line includes the batch size and all 24 timings in nanoseconds per operation.

For local comparisons of signals, digests, manifests and status, use a checkout with `config/native-catalog.json` and run this from the repository root. This also measures the current catalog validator. The historical path and catalog comparisons run in the workflow.

```console
cargo bench --locked -p ai-ex-model-manager --bench efficiency -j 1
```

The [harness](../crates/ai-ex-model-manager/benches/efficiency/main.rs) warms each case until a batch takes at least 15 ms. It rotates the starting case and reverses the order on alternate cycles. Each pass reports the median of 24 batch averages. The tables use the median of the three pass medians. Time saved is `1 − new / old` using unrounded times.

## 简体中文

[English](#rust-performance-measurements) · [文档索引](README.zh-CN.md)

### 模型清单和状态查询

[Windows x64 基准记录](https://github.com/QwQBiG/AIex/actions/runs/51909376426)对应提交 `6e8c261`。每行在同一进程中对照两种实现，计时不含磁盘读取、文件哈希、模型加载和推理。

| 操作 | 优化前 | 优化后 | 耗时减少 |
| --- | ---: | ---: | ---: |
| 解析和比对六份已安装清单 | 2.222 ms | 0.317 ms | 85.7% |
| 查询一个对话模型的状态 | 1,236 ns | 30 ns | 97.5% |
| 检查 991 条相对路径 | 227.75 µs | 120.90 µs | 46.9% |

[清单基准](../crates/ai-ex-model-manager/benches/efficiency/metadata.rs)先确认新旧实现写出的清单逐字节一致，再对比转成 JSON 树后比较和直接比较解析结果的耗时。管理器仍会核对磁盘上的文件大小和哈希值。

状态测试使用同一个空模型库，两种方案都复用已缓存的包大小。旧路径先生成所有包的快照再查找目标，新路径直接查询一个包。路径测试覆盖 3,967 个路径段，比较了 Windows 文件名检查中逐段生成大写字符串与直接忽略 ASCII 大小写进行匹配的开销。

### 请求通知与摘要编码

[Windows x64 基准记录](https://github.com/QwQBiG/AIex/actions/runs/51897456406)使用 Rust 1.96.0 和提交 `d71a52c`。计入任务调度后，Asyncband 的 Latch 相比 Tokio watch 通道节省 25.1% 的耗时，三次分别节省 22.8%、24.8% 和 26.0%。这里只测了协调开销，无法据此推算模型响应时间。

| 两个监听者 | Watch | Latch | 耗时减少 |
| --- | ---: | ---: | ---: |
| 直接通知 | 410 ns | 85 ns | 79.3% |
| 包含 Tokio 任务调度 | 1.646 µs | 1.232 µs | 25.1% |
| 模拟请求完成 | 523 ns | 143 ns | 72.7% |
| 模拟执行中取消与清理确认 | 785 ns | 211 ns | 73.1% |

FastLabs 的 bases 降低了 32 字节摘要转十六进制的开销。输入越大，这一步在总耗时中的占比越低。处理 1 MiB 数据时，大部分时间都在计算哈希，两种方案相差不到 1%。

| 操作 | 逐字节格式化 | bases 返回字符串 | 耗时减少 |
| --- | ---: | ---: | ---: |
| 仅编码 | 2,668 ns | 46 ns | 98.3% |
| SHA-256 加编码，64 B | 2,960 ns | 193 ns | 93.5% |
| SHA-256 加编码，64 KiB | 44.12 µs | 41.42 µs | 6.1% |
| SHA-256 加编码，1 MiB | 664.82 µs | 662.10 µs | 0.4% |

只测编码时，预分配字符串后逐字节写入耗时 635 ns。允许借用结果时，直接写入 64 字节栈缓冲区耗时 8.5 ns。

### 模型目录校验

| 文件来源顺序 | 原始版本 `1a78d1b` | 建立索引 `54a8e8f` | 同序直接匹配 `1dce3e2` | 再优化 URL 比较 `d71a52c` |
| --- | ---: | ---: | ---: | ---: |
| 随仓库发布的顺序 | 2.062 ms | 2.037 ms | 1.854 ms | 1.665 ms |
| 反序 | 2.058 ms | 2.025 ms | 1.970 ms | 1.789 ms |

随仓库发布的 430 个文件来源全部与清单同序，可以直接逐项核对。乱序时建立索引，每匹配一条就移除对应条目，因此仍能拒绝重复和未声明的来源。URL 路径段直接进行忽略 ASCII 大小写的比较，省去了临时小写字符串。两项优化合计比 `54a8e8f` 同序省时 18.3%，反序省时 11.7%。

### 测量范围

- [通知测试](../crates/ai-ex-model-manager/benches/efficiency/signals.rs)使用两个监听者。任务组在单线程 Tokio 上创建、同步并等待两个任务结束，其余组直接轮询。完成和取消用例模拟请求状态变化及清理确认，未计入排队、注册表访问、工作进程通信或推理。
- [摘要测试](../crates/ai-ex-model-manager/benches/efficiency/digests.rs)先核对小写十六进制输出。原有逐字节格式化和 `bases::Base16Lower::encode` 都返回 `String`，栈缓冲区方案返回借用的字符串。各组使用相同的内存数据和 SHA-256 实现。
- [目录测试](../crates/ai-ex-model-manager/benches/efficiency/catalogs.rs)从解析完成后开始计时，四个版本共用当前摘要函数。五个模型共有 417 项 HTTPS 来源和 13 项内联来源，另有一个含 561 个文件的运行时归档。反序组只颠倒每个模型的文件来源顺序，清单顺序保持不变。计时不含下载和磁盘读取。

### 复现方法

在仓库的 Actions 页面运行 [Rust efficiency benchmarks](../.github/workflows/efficiency.yml)，可以对比三个历史版本和当前版本的目录校验逻辑。远端最多使用两个 Cargo 编译任务，生成一个优化版程序，在同一台 Windows 主机上运行三次。每行 `BENCH` 日志都保留了每批迭代次数和 24 轮的单次操作平均耗时，单位为纳秒。

本地可在包含 `config/native-catalog.json` 的仓库根目录执行 `cargo bench --locked -p ai-ex-model-manager --bench efficiency -j 1`，比较通知、摘要编码、清单比对和状态查询，并测量当前目录校验逻辑。路径和目录校验的历史版本对照由远端工作流运行。

[基准程序](../crates/ai-ex-model-manager/benches/efficiency/main.rs)先为各项预热，直到每批耗时至少达到 15 毫秒。每轮轮换起始项，每个周期反转执行顺序。每次运行取 24 轮平均耗时的中位数，再取三次运行结果的中位数。节省比例用四舍五入前的数值按 `1 − 新耗时 / 旧耗时` 计算。

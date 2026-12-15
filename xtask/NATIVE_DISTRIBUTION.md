# Build a native distribution

[简体中文](#简体中文) · [All guides](../docs/README.md)

Use new output paths throughout. The tools inspect explicitly supplied files. They check sizes and SHA256 digests without downloading models or executing nested source archives.

1. Pin the source revision, lockfiles, worker code and [distribution inputs](../docs/native-distribution/README.md). Use the full 40-character commit ID.
2. Export a project ZIP with the exclusions in the [build sequence](#构建顺序). Run `cargo xtask native-project-check <project.zip> <commit>`. Regenerate the ZIP from the reviewed revision before release. The commit comment alone cannot establish file identity.
3. Run `cargo xtask native-sources --spec <sources.json> --output <sources.zip>` and `cargo xtask native-sources-check <sources.zip> <commit>`. Stop on failure.
4. Build the three workers from that revision. Record the source bundle size and digest in `corresponding_sources`. Use `native-bundle` to create the runtime ZIP and manifest.
5. Use `native-catalog` to derive a candidate catalog. In a separate location run `cargo xtask zero-python-runtime --catalog <catalog.json> --archive <runtime.zip>`. Both `failed` and `incomplete` block publication.

Replace all angle-bracket placeholders with actual paths or values before running the commands.

## 简体中文

[English](NATIVE_DISTRIBUTION.md) · [中文索引](../docs/README.zh-CN.md)

## 原生发行工具

所有入口使用 `cargo xtask`，输出必须是尚不存在的新路径。工具只读取显式输入，按大小与 SHA256 核对文件；不扫描个人目录、不下载模型、不执行嵌套源码归档。

## 构建顺序

1. 完成源码、两份锁文件、原生 worker、发行工具和固定许可材料，提交为 `SourceCommit`。该提交必须包含 `xtask`、`native-workers` 及 `docs/native-distribution`。
2. 从这个 40 位提交生成并检查项目源码 ZIP。在运行以下命令前，设置 `$sourceCommit` 和新的输出路径 `$projectArchive`。

   ```powershell
   if (Test-Path -LiteralPath $projectArchive) { throw 'Choose a new archive path' }
   git archive --format=zip --output="$projectArchive" "$sourceCommit" -- . ':(exclude)config/native-catalog.json' ':(exclude)config.json' ':(exclude)memory_db' ':(exclude)assets/models/silero_vad.jit'
   if ($LASTEXITCODE) { throw 'Project export failed' }
   cargo xtask native-project-check "$projectArchive" "$sourceCommit"
   if ($LASTEXITCODE) { throw 'Project archive check failed' }
   ```

   `.gitattributes` 默认从 Git 导出中排除根配置、旧记忆目录和旧语音模型。服务编译所需的 `config/native-catalog.json` 只在生成这份对应源码时排除。检查会核对提交注释、必要源码和锁文件，拒绝上述私人路径、旧模型、Python 文件与绑定、明确启动命令及未核查的嵌套归档。工具只读分析 ZIP，不执行归档内容。提交注释不能证明整个文件树与提交完全相同，发布时应从审核过的提交重新生成归档。原始配置、记忆和 Git 历史保持不变。
3. 按下文准备 Sources 输入。`$sourcesSpec` 指向输入 JSON，`$sourcesArchive` 指向新的输出路径。检查通过才能继续打包。

   ```powershell
   cargo xtask native-sources --spec "$sourcesSpec" --output "$sourcesArchive"
   if ($LASTEXITCODE) { throw 'Source bundle creation failed' }
   cargo xtask native-sources-check "$sourcesArchive" "$sourceCommit"
   if ($LASTEXITCODE) { throw 'Corresponding source check failed' }
   ```
4. 以同一源码构建三类原生 worker。准备运行文件输入，将上一步源码 ZIP 的大小和 SHA256 写入 `corresponding_sources`，执行 `cargo xtask native-bundle --spec <bundle-input.json> --output <new-runtime.zip> --manifest <new-runtime.json>`。
5. 用 `cargo xtask native-catalog --distribution docs/native-distribution --runtime-manifest <new-runtime.json> --runtime-zip <new-runtime.zip> --output <new-catalog.json>` 生成候选目录。在独立位置执行 `cargo xtask zero-python-runtime --catalog <new-catalog.json> --archive <new-runtime.zip>`。`failed` 或 `incomplete` 都不能发布。
6. 核对候选目录、许可、下载地址和摘要后再将新目录用于服务和桌面构建，完成验收并形成发行提交。除该派生目录和发行材料外，发布源码应与 `SourceCommit` 一致。当前生成器面向 `1.0.0-beta.1`。在新版资源实际可下载前，仓库中的应用继续使用原先发布的 `0.9.0-alpha.1` 运行包。

RuntimeManifest、Runtime ZIP 与生成的模型目录属于 Sources ZIP 之外的派生产物。不得把最终目录再次放进源码 ZIP 或构建材料：目录引用 Runtime SHA，而 Runtime 包含源码 ZIP，这会形成相互依赖。此流程固定输入及对应源码关系，不承诺 ZIP 位级可重复。

## Sources 输入

JSON 的顶层字段为：

- `schema_version`：`1`。
- `distribution_directory`：包含固定 `sources.json`、`rust-workers.json` 等材料的目录。
- `project_commit`：40 位提交。
- `project_archive`：项目 Git ZIP 的文件记录，ZIP 内源码从仓库根目录开始，不能带额外前缀。
- `archives`：覆盖固定 `sources.json` 和 `rust-workers.json` 的完整记录列表，数量由这两份清单的实际条目决定；每个原生源码归档及 registry `.crate` 仍分别核对来源、摘要和必要大小。依赖升级后必须同步更新完整输入列表，不能只修改数量。
- `build_materials`：明确的构建文件记录，最多 64 条。必须保留 Ollama 对应的三份 `llvm-mingw-20240619-build-*.sh` 脚本，目的路径是 `build/<原文件名>`。其他项目材料可以按原相对位置放在 `build/` 下。

每条记录包含 `source`（本机文件路径）、`path`（ZIP 内相对路径）、`bytes`、`sha256`、`source_url`（没有独立上游地址时为 `null`）。原生归档的目的路径在 `native/` 下，registry 归档为 `rust/<crate>-<version>.crate`。项目归档路径固定为 `project/source.zip`，如填写来源，使用 `https://github.com/QwQBiG/AIex/tree/<40 位提交>`。

工具保留归档原字节，附加 `source-inputs.json`，只记录目的路径、摘要和来源，不把本机输入路径写入发行内容。现有输出、缺失输入、摘要错误、重复目的路径、缺失源码、提交注释不匹配、固定文档不同或误含生成目录都会失败。

## 检查结果

`native-sources-check` 核对 ZIP 条目、`source-inputs.json`、提交、项目源码、构建材料和两份固定依赖清单。Rust 依赖还要按名称、版本和校验值匹配 `native-workers/Cargo.lock`。该锁文件还包含其他平台的依赖。单独附带的项目构建材料必须与项目归档逐字节相同，三份 LLVM/MinGW 脚本按固定摘要检查。

- `project_python_files` 统计项目里的 `.py`。项目检查还会拦截绑定和直接启动解释器的命令。
- `upstream.python_files` 单独记录第三方原始源码中的脚本和相关文件。保留上游示例和测试，安装器不展开或执行这些文件。工具检查 crate 的普通依赖、构建依赖和声明的 Rust 构建入口，命中项会记入 `issue_count` 并阻止通过。
- `nested_decoded` 统计已解码的内层文件。`pinned_negative_vectors` 单独统计 `lzma-sys 0.1.20` 中 37 个损坏样本和 5 个不支持的 XZ 样本。它们按所属 crate 和整组路径与摘要核对，不计作成功解码。`nested_count` 为尚未核查的数量，非零时不能通过。

`passed_for_scope` 仅表示静态检查范围内通过。仍需独立核实源码来源、许可证、干净环境构建、动态加载及真实运行结果。

## Runtime 输入增量

原有显式 worker、DLL、Ollama 和许可材料字段保持兼容。正式包增加可选的 `corresponding_sources` 对象，包含 `source`（已完成的 Sources ZIP 路径）、`bytes`、`sha256`；后两者均使用该文件的实际计算结果。

源码 ZIP 进入 `sources/corresponding-sources.zip`，在 RuntimeManifest 中声明为 `SourceArchive`。安装器只保存这个文件。提供了对应源码时，`native-bundle` 在写入前要求 `source_tree_dirty` 为 `false`，重做源码检查，并比对归档与运行包中的 7 份分发材料。`zero-python-runtime` 还把 `build-inputs.json` 中的版本和各工作进程的文件记录与运行清单逐个核对。开发包可省略对应源码，1.0 候选运行包缺少该项会被发行检查拒绝。

# Contributing

[简体中文](CONTRIBUTING.zh-CN.md) · [Documentation](docs/README.md)

## Before opening a pull request

Start with a real use case and find the owning crate in the [project layout](docs/PROJECT_LAYOUT.md). Add a focused regression test using a temporary directory and synthetic data. Keep personal settings, memories and recordings out of fixtures.

Use Rust 1.96 and the matching Windows linker. The desktop and native workers have separate manifests. Run the checks that cover your change from the repository root.

```powershell
cargo dev --workspace core --task verify
cargo dev --workspace desktop --task verify
cargo dev --workspace native --task verify
cargo xtask zero-python-source --project .
cargo xtask architecture
```

See [native workers](docs/NATIVE_WORKERS.md) for runtime setup. Substitute `cargo dev-plan` for `cargo dev` to preview commands. Verification uses locked dependencies and defaults to one job. Use UTF-8 and LF for Rust, Markdown and configuration files. Run `cargo fmt` for the affected workspace, including the separate desktop manifest when relevant.

Describe the impact, checks you ran and devices left untested. For storage or protocol changes, explain how older versions read the data, how to migrate and how to roll back. Record user-visible changes in the [changelog](CHANGELOG.md).

## Dependency boundaries

- `ai-ex-domain` owns types and events without I/O.
- `ai-ex-core` owns state machines, orchestration and ports.
- Provider and device crates implement those ports, including `ai-ex-ollama`, `ai-ex-deepseek`, `ai-ex-koboldcpp`, `ai-ex-vts` and `ai-ex-audio`.
- `ai-ex-service` selects implementations and starts the service.
- `ai-ex-desktop` uses the local control protocol. Keep model, device and session runtimes outside the UI.

Define a core port before adding an adapter. The [architecture checks](docs/ARCHITECTURE.md) cover the core and desktop packages.

## Documentation

Update the default English page and its sibling `.zh-CN.md` together for the home page, index and repository guides. Topic pages start in English and keep the 简体中文 section and existing headings. Preserve actual interface labels. Check commands, versions and links in both languages.

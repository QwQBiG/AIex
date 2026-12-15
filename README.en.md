# AIex

[中文](README.md) · [Windows release](https://github.com/QwQBiG/AIex/releases/tag/v0.10.0-alpha.1) · [Documentation in Chinese](docs/README.md)

A Windows desktop companion with local chat, voice and editable memory. Preview a built-in character offline, bring your own artwork or connect VTube Studio. Changing the portrait preserves the character’s persona and memories.

![Chat and character preview rendered offscreen](docs/assets/studio-chat.png)

## Try the Windows x64 preview

The current pre-release is **0.10.0-alpha.1**. Version 1.0 is under development.

1. Download the ZIP and its SHA256 file from the release page. Compare the first field in the checksum file with the output of `Get-FileHash` for the ZIP.
2. Extract the entire ZIP into a writable folder and launch `AIex.exe`. Explore the built-in artwork without a model or account.
3. Select **准备本地伙伴** (local setup), then **创建本地设置** (create settings). Under **本地对话**, review sizes and licenses before downloading the runtime and chat model. You can also import matching packages. Model weights are distributed separately.
4. Press **Ctrl+Enter** to send a message. **Enter** adds a line break. Once prepared, restart offline to test local chat.

Microphone and playback start disabled. To add speech, enable playback, prepare a voice, preview it and save it to the current character. Microphone input also requires a recognition model. External providers receive the content sent to them.

## Keep your data

Close the app and back up the entire `data/` folder before updating. Extract the new release separately. Keep voice samples, memory, settings and tokens private. See [security guidance](SECURITY.md).

Before updating an older source checkout, copy `config.json` and `memory_db/` outside the repository. Switching revisions may remove formerly tracked files. Use copies for migration.

## Build on Windows

Use PowerShell 7, Rust 1.96 and a matching Windows linker. The launcher uses one build job and reserves 30 GiB of free space by default.

```powershell
./tools/dev.ps1 -Workspace core -Task build -Package ai-ex-service,ai-ex-migrate,ai-ex-platform-windows
./tools/dev.ps1 -Workspace desktop -Task build
& .\crates\ai-ex-desktop\target\debug\ai-ex-desktop.exe --preview
```

Omit `--preview` to open setup. See the [contributor guide](CONTRIBUTING.md), [acceptance matrix](docs/LEGACY_CAPABILITY_MATRIX.tsv) and [MIT license](LICENSE).

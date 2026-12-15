# AIex

[简体中文](README.zh-CN.md) · [Windows release](https://github.com/QwQBiG/AIex/releases/tag/v0.10.0-alpha.1) · [Desktop guide](docs/DESKTOP_USER_GUIDE.md) · [All guides](docs/README.md)

A Windows desktop companion with local chat, optional voice and editable memory. Try a built-in portrait offline, import your own artwork or connect VTube Studio. Changing the portrait or framing keeps the character’s identity and memories. When loading a scene, review its character before applying it.

![Chat with a built-in character, rendered offscreen](docs/assets/studio-chat.png)

## Try the Windows x64 preview

[0.10.0-alpha.1](docs/releases/0.10.0-alpha.1.md) is a pre-release. The interface uses Chinese labels. The steps below include the labels you will see on screen.

1. Download the [portable ZIP](https://github.com/QwQBiG/AIex/releases/download/v0.10.0-alpha.1/AIex-Windows-x64-0.10.0-alpha.1.zip) and its [SHA256 checksum](https://github.com/QwQBiG/AIex/releases/download/v0.10.0-alpha.1/AIex-Windows-x64-0.10.0-alpha.1.zip.sha256). In PowerShell, run `Get-FileHash .\AIex-Windows-x64-0.10.0-alpha.1.zip -Algorithm SHA256` in the download folder. Compare the hash with the first field in the checksum file. If they differ, stop and download again.
2. Extract the entire archive to a writable folder and open **`AIex.exe`**. Choose **先体验外形** to explore the artwork offline without an account, model or development tools.
3. For local chat, choose **准备本地伙伴** (local setup) → **创建本地设置** (create settings) → **本地对话** (local chat). Review the sizes, sources and licenses. Download the runtime and model or import matching packages. The ZIP contains no model weights.
4. Press **Ctrl+Enter** to send a message. **Enter** adds a line break. Once setup finishes, restart offline and try another message. Text chat works with playback and the microphone off.

Already running Ollama or KoboldCpp? Choose **连接模型并开始对话** (connect a model). This also supports DeepSeek. External providers receive the content you send them. See [model connections](docs/MODEL_BACKENDS.md).

## Make it your own

| Goal | First step |
| --- | --- |
| Hear a reply | Enable playback, prepare a Chinese voice, preview it and save it to the current character. Input also needs a microphone and recognition model. [Voice guide](docs/SPEECH_PRESENTATION.md) |
| Remember a detail | Enable long-term memory in connection settings, restart the service and add a note. Check its source, correct it or forget it in the [memory workspace](docs/MEMORY_WORKSPACE.md). |
| Use your own art | Import a [PNG or JPEG](docs/APPEARANCE_PACKS.md). Save the character, portrait and framing as a [scene](docs/SCENE_PACKS.md). |
| Try window actions | Start with [synthetic replay](docs/TEMPLATE_GAME.md), which sends no real input. Read the [binding and stop controls](docs/NATIVE_DESKTOP.md) before testing a real step on the dedicated canvas. |

![Memory workspace with note controls, rendered offscreen](docs/assets/memory-workspace.png)

## Keep your data

Close the desktop and service. Back up the entire `data/` folder and extract the next version separately. Keep settings, control tokens, memories and voice samples out of issue reports. See [portable updates](docs/PORTABLE_WINDOWS.md) and [security](SECURITY.md).

**Before updating an old checkout**, copy `config.json` and `memory_db/` outside the repository. Git may remove previously tracked files when switching revisions. [Inspect copies](tools/README.md) before importing anything.

## Build on Windows

The desktop, service, migration tools, model workers, tests and packaging tools use Rust. The `windows-ci` binary in `xtask` runs Windows acceptance checks. Speech and inference use native runtimes.

Install Rust 1.96 and a matching Windows linker. From the repository root, run

```powershell
cargo dev --task build --package ai-ex-service --package ai-ex-migrate --package ai-ex-platform-windows
cargo desktop --preview
```

Omit `--preview` to open setup. Development builds use one job and reserve 30 GiB by default. For the portable app, use the sizes shown by the setup wizard.

[Contributing](CONTRIBUTING.md) · [Architecture](docs/ARCHITECTURE.md) · [Migration matrix](docs/LEGACY_CAPABILITY_MATRIX.tsv) · [Changelog](CHANGELOG.md) · [MIT license](LICENSE)

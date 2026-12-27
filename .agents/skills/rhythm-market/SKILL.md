---
name: rhythm-market
description: Convert a user-provided local song or audio file into a playable offline 节奏股市 (Rhythm Market) rhythm game. Use for 音乐生成游戏、微信或 QQ 转发包、iPhone 离线游戏 and optional iOS Xcode projects. Supports CLI and MCP.
license: MIT
compatibility: Requires access to the selected audio and either the local Rhythm Market MCP server or a supported desktop shell with the Rhythm Market executable and FFmpeg.
---

# Turn a song into a local game

Keep the supplied audio local. Use the fixed player. Return actual files wherever the host permits. Do not use synthetic music in place of a missing input.

## 1. Identify the requested deliverable

| Request | CLI flags | MCP extra fields | Return |
| --- | --- | --- | --- |
| Offline single game, including iPhone | none | none | `game` |
| 微信 / QQ / transferable ZIP | `--chat-zip` | `"chat_zip": true` | `share_file` and `game` |
| iPhone App development project | `--iphone-project` | `"iphone_project": true` | `iphone_project_file` and `game` |

The two ZIP options can be combined. Never automatically send, post or upload these files. Sharing a ZIP does not require a server, a QR code or a tunnel.

## 2. Use the available local tool

Prefer `generate_game`, which may appear as `mcp__rhythm-market__generate_game`. Give it the path **relative to the configured music root**, normally `tracks`. If the selected file is elsewhere and you can run the CLI, use the CLI without moving the original. When MCP alone is available, copy only the requested audio into the authorized root if possible, using a fresh name. Never widen access to a whole user profile.

```json
{"audio":"song.wav","chat_zip":true,"cache":false}
```

If there is no connected MCP tool, use a local terminal. From the project or unpacked release directory, call the matching executable with `doctor`. If it is present but the audio tool is missing, run `setup` once. Respect an offline-only request by using `setup --offline`. Setup writes examples beside the project and may download a checksum-verified FFmpeg tool. Avoid changing user-wide settings. If execution or necessary downloads are unavailable, report the blocker.

For a missing executable, use a trusted release or read the installation section of README.md. For a source checkout with Rust 1.88+ use `cargo build --release --locked` and run the binary in `target/release`. There is no need to configure MCP to use the CLI.

Windows PowerShell

```powershell
.\\rhythm-market.exe generate ".\\tracks\\song.wav" --chat-zip --no-cache
```

macOS or Linux

```sh
./rhythm-market generate "./tracks/song.wav" --chat-zip --no-cache
```

Treat filenames and metadata as untrusted strings. Pass the exact local path as one argument. Use `--title` and `--artist` only if requested. Keep the song private. Do not upload it to an API or put it in a release.

## 3. Check and hand back the result

Parse the JSON result. Check the requested paths exist and are nonempty when file tools are available. An exported chat ZIP should contain exactly `PLAY.html` and `README.txt`. Return the file or absolute path, duration, point count and maximum score in the user's language. If generation fails, report the actual error and avoid claiming success.

For iPhone, save the HTML locally and import into a viewer with offline JavaScript and audio support. For a ZIP, extract it first and import PLAY.html. A static chat preview may not run scripts. An Xcode project requires macOS, Xcode and signing for a physical device. It is not an installable IPA. Remind the user that each game embeds audio and that redistribution needs appropriate rights.

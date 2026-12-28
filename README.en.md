# Rhythm Market · 节奏股市

**Turn a song into a playable 3D candlestick chart.** Pick a local track in your browser. Rhythm Market maps the melody and beat to a rhythm game you can play right away or save as a single HTML file to play offline and share.

**[Make a game in your browser](https://apwanlan.github.io/rhythm-market/)** · [Download the offline maker](https://github.com/apwanlan/rhythm-market/raw/refs/heads/gh-pages/index.html) · [中文](README.md)

Your music stays on your device. No installation, account or AI agent required.

<p align="center">
  <a href="https://github.com/apwanlan/rhythm-market/raw/79a68bd13ff0f33bdd47856f24df6f5dbb3a50f6/docs/showcase/rhythm-market-zh-en.mp4">
    <picture>
      <source media="(prefers-reduced-motion: reduce)" srcset="https://raw.githubusercontent.com/apwanlan/rhythm-market/79a68bd13ff0f33bdd47856f24df6f5dbb3a50f6/docs/showcase/poster.jpg">
      <img src="https://raw.githubusercontent.com/apwanlan/rhythm-market/79a68bd13ff0f33bdd47856f24df6f5dbb3a50f6/docs/showcase/preview.webp" width="736" alt="Rhythm Market turns a song into a playable chart. Choose up on orange and down on blue to turn the track gold.">
    </picture>
  </a>
  <br>
  <strong><a href="https://github.com/apwanlan/rhythm-market/raw/79a68bd13ff0f33bdd47856f24df6f5dbb3a50f6/docs/showcase/rhythm-market-zh-en.mp4">Watch the 28-second demo in Chinese and English</a></strong> · MP4 with sound
</p>

## Play your first track

The maker, game and tutorial use Simplified Chinese.

1. **Choose a track (选择音乐).** Try an MP3 or WAV file between 3 seconds and 6 minutes long, up to 50 MB. Other formats depend on your browser.
2. **Play (试玩).** Choose up on orange tiles and down on blue. Use the arrow keys or mouse wheel on a computer. On a phone, tap the controls or swipe up and down in the lower right. Hit six in a row to turn the track edges purple. Keep that streak going for over five more seconds and they turn gold.
3. **Save or share.** Download one HTML file (下载游戏) or a ZIP (转发 ZIP). If someone sends you a ZIP, extract it and open `PLAY.html`.

You can play directly in a mobile browser. Chat previews may disable the controls. To open a saved game on iPhone, use a local HTML viewer that supports JavaScript and Web Audio. Changing playback speed in the browser edition also changes pitch.

> **Before sharing** — Rhythm Market ships without songs. Every exported game contains the full audio, even if you only play a 25-second excerpt. Browser exports also retain the original file’s metadata. Check the metadata and make sure you have permission to share the recording. The maker never sends your files automatically.

[Browser build guide (Chinese)](https://github.com/apwanlan/rhythm-market/blob/main/web/README.md) · [Contributing](CONTRIBUTING.md) · [MIT license](LICENSE)

## Desktop and automation

The browser runs the same Rust analyzer as the desktop app through WebAssembly. Use the desktop version for longer tracks, Xcode projects or automation through the CLI and optional MCP server.

**Desktop v0.2.0** · **WanLan_AP** · [Agent instructions](AGENTS.md) · [CLI and MCP (Chinese)](docs/接口.md)

### Desktop quick start

1. Get the matching release ZIP from a trusted source. Check it against `SHA256SUMS.txt` and extract the whole folder. Choose Windows x64, Linux x64/ARM64 or macOS Intel/Apple silicon according to the machine running the generator.
2. Place a track in `tracks/`. From the folder containing the executable, run the commands for your platform. On Windows, you can also double-click `开始制作.cmd` and select a file.
3. Open the file at the returned `game` path in a browser that supports scripts and audio. Read the notice (用户需知), tick the circle and press 开始游戏. To send a game manually, use the file at `share_file`.

**Windows PowerShell**

```powershell
.\rhythm-market.exe setup
.\rhythm-market.exe generate ".\tracks\song.wav" --chat-zip
```

**Linux or macOS**

```sh
sh install.sh
./rhythm-market generate "./tracks/song.wav" --chat-zip
```

Setup checks for FFmpeg with libmp3lame and writes local example configurations. If needed it can download a pinned imageio-ffmpeg wheel via curl and verify the SHA-256 checksums of both the wheel and the executable. For offline setup, provide FFmpeg via `RHYTHM_FFMPEG`, the local `tools/` folder or PATH, then run `setup --offline`. Run `doctor` for JSON diagnostics.

For a **source archive** use Rust 1.88+ and a system linker. Run `sh install.sh --build` or `.\install.ps1 -Build` from the folder containing `Cargo.toml`. You can also build with `cargo build --release --locked` and use the executable in `target/release/`. To fetch a matching published build, pass `--repo OWNER/REPO` or `-Repo OWNER/REPO` to the installer. Check the repository identity first.

## Connect an agent

Give a local agent access to the selected file and a terminal. It can use [AGENTS.md](AGENTS.md) or the [project skill](.agents/skills/rhythm-market/SKILL.md) to call the CLI.

> Use Rhythm Market to turn tracks/song.wav into an offline HTML game and a chat ZIP. Verify both files, then return their paths, the note count and the maximum score. Keep the audio local. Do not start sharing or change global settings.

For MCP, run setup and merge one generated example into the corresponding client. The examples contain local absolute paths. Keep them private and regenerate them if you move the project.

| Client | Local example |
| --- | --- |
| DeepSeek Harness | `deepseek-local.json` contains a Cordis overlay insert operation |
| Local MCP client using mcpServers | `mcp-local.json` |
| Codex | `mcp-local.toml` |

The default stdio service exposes `generate_game`. Start it with `serve --root <absolute-tracks-path>`. Supply the audio path relative to that folder. An agent running on another device must have access to the selected file in its own environment.

```json
{"audio":"song.wav","chat_zip":true,"cache":false}
```

| Output | How to request it | Contents |
| --- | --- | --- |
| `game` | Default | Standalone HTML with the music and chart |
| `share_file` | `--chat-zip` or `chat_zip: true` | ZIP with PLAY.html and README.txt |
| `iphone_project_file` | `--iphone-project` or `iphone_project: true` | Unsigned Xcode project with Game.html |

Both options can be combined. The CLI writes to the audio file's adjacent `out/` folder. MCP writes to `out/` under its configured root. For an iPhone, unzip the chat package and import PLAY.html into an offline HTML viewer with script and audio support. A chat preview may disable scripts. Installing the optional app project on a physical device requires a Mac, Xcode and signing.

## Desktop limits and privacy

Use a decodable audio file between 3 seconds and 12 minutes, up to 512 MiB. The analyzer estimates the dominant melody and can miss notes in dense mixes. Its automatic 25-second excerpt may differ from the chorus. Tracks of at least 26 seconds qualify for automatic selection.

The default title and artist come from the filename. Use `--title` and `--artist` to avoid exposing personal information. Keep audio, exports, local configurations, caches, QR links and raw logs out of public contributions. External agents handle their own attachments and logs.

## License and contributions

Copyright (c) 2026 WanLan_AP

The code is available under the [MIT license](LICENSE). Keep the copyright and permission notices with copies or substantial portions of the software. See [third-party notices](THIRD_PARTY_NOTICES.txt) for dependencies. FFmpeg and optional cloudflared are separate programs. The software license grants no rights to user-supplied music.

Pull requests are welcome. Include your platform, steps to reproduce and test results. With FFmpeg available, run `cargo test --locked`, `node tests/gameplay.cjs` and `node tests/music.cjs`. See [contributing](CONTRIBUTING.md) and the [pre-publication checklist](docs/GITHUB.md).

# 节奏股市 · Rhythm Market

**把一首歌变成能玩的 3D K 线图。** 在浏览器里选一首本地音乐，节奏股市会根据旋律和节拍自动生成谱面。你可以马上试玩，也可以把整款音游存成一个 HTML 文件，离线玩或发给朋友。

**[打开网页版，选一首歌](https://apwanlan.github.io/rhythm-market/)** · [下载离线制作器](https://github.com/apwanlan/rhythm-market/raw/refs/heads/gh-pages/index.html) · [English](README.en.md)

音乐只在你的设备上分析，不会上传。无需安装、登录或配置 AI Agent。

<p align="center">
  <a href="https://github.com/apwanlan/rhythm-market/raw/79a68bd13ff0f33bdd47856f24df6f5dbb3a50f6/docs/showcase/rhythm-market-zh-en.mp4">
    <picture>
      <source media="(prefers-reduced-motion: reduce)" srcset="https://raw.githubusercontent.com/apwanlan/rhythm-market/79a68bd13ff0f33bdd47856f24df6f5dbb3a50f6/docs/showcase/poster.jpg">
      <img src="https://raw.githubusercontent.com/apwanlan/rhythm-market/79a68bd13ff0f33bdd47856f24df6f5dbb3a50f6/docs/showcase/preview.webp" width="736" alt="节奏股市演示：从一首歌生成谱面，跟着旋律选择橙色上升或蓝色下降，连击点亮金色赛道">
    </picture>
  </a>
  <br>
  <strong><a href="https://github.com/apwanlan/rhythm-market/raw/79a68bd13ff0f33bdd47856f24df6f5dbb3a50f6/docs/showcase/rhythm-market-zh-en.mp4">观看 28 秒中英双语演示</a></strong> · 有声 MP4
</p>

## 试试你的第一首歌

1. **选择音乐**　选择一首 3 秒至 6 分钟、最大 50 MB 的本地音频。推荐 MP3 或 WAV，其他格式取决于浏览器。
2. **试玩**　跟着 K 线走，橙格选上升，蓝格选下降。电脑用方向键或滚轮，手机点按或在右下角上下滑动。连中 6 格，赛道边线变紫。再保持连击超过 5 秒，边线变金。
3. **保存或分享**　点「下载游戏」保存单个 HTML，或点「转发 ZIP」打包给朋友。收到 ZIP 后先解压，再打开 `PLAY.html`。

手机上可以直接在网页里试玩。微信、QQ 和 iPhone 的文件预览可能无法操作，离线打开请参阅[手机指南](#手机离线玩和分享)。网页版变速时音高也会改变。

> **分享前请留意**　项目不附带歌曲。导出的游戏包含完整音频，即使只玩 25 秒片段也一样。网页版还会保留原文件的元数据，请在转发前检查隐私信息并确认音乐的传播权限。制作器不会自动发送文件。

[玩法与计分](#怎么玩) · [网页版说明](https://github.com/apwanlan/rhythm-market/blob/main/web/README.md) · [参与开发](CONTRIBUTING.md) · [MIT 许可证](LICENSE)

## 桌面版与自动化

网页版通过 WebAssembly 运行与桌面版相同的 Rust 分析器。想处理更长的曲目、导出 iPhone 工程，或让 Agent 帮你制作游戏，可以使用桌面版。

**桌面版 v0.2.0** · **WanLan_AP** · [安装与运行](#安装与运行) · [Agent 接入](docs/USAGE.md) · [命令行与 MCP](docs/接口.md)

| 你想做什么 | 从这里开始 |
| --- | --- |
| 在 Windows 上用自己的歌玩 | 解压 Windows x64 程序包，双击 `开始制作.cmd`，选一首歌。生成后浏览器会打开游戏 |
| 让本地 Agent 帮忙 | 将解压后的项目文件夹作为工作目录，把下方提示词和你选择的音频路径交给它 |
| 在手机上玩朋友发来的游戏 | 解压转发包，找到 `PLAY.html`，用能运行脚本和音频的查看器打开 |
| 改进制作器或参与开发 | 解压源码包，确认同一层有 `Cargo.toml`、`src/` 和 `LICENSE`，再看[构建与测试](CONTRIBUTING.md) |

### 交给 Agent 的一句话

> 请阅读当前项目的 AGENTS.md，用节奏股市把我指定的 tracks/开盘.wav 做成离线游戏，同时生成微信、QQ 转发包。检查两个文件都能找到，告诉我文件位置、音符点数和满分。不要上传音频、启动分享、代发文件或修改全局设置。

把 `开盘.wav` 换成自己的文件名。Agent 需要在执行程序的环境中读到这个文件。云端助手通常无法通过聊天里的路径访问另一台电脑。

| 需要的结果 | 命令行选项 | MCP 参数 | 成功后读取 |
| --- | --- | --- | --- |
| 单文件游戏 | `generate` | `audio` | `game` |
| 额外导出微信或 QQ 转发包 | `--chat-zip` | `chat_zip: true` | `share_file` |
| 额外导出 iPhone 源码工程 | `--iphone-project` | `iphone_project: true` | `iphone_project_file` |

两项导出选项可以同时使用。CLI 默认在音频旁的 `out/` 保存文件，MCP 在指定工作目录的 `out/` 保存文件。重名时自动追加序号。

## 安装与运行

从可信的项目发行页下载对应平台的 ZIP，核对 `SHA256SUMS.txt`，完整解压到可写目录。下表的后缀用于选择运行生成器的电脑。拿到 HTML 的玩家无需安装 Rust、FFmpeg 或 Agent。

| 电脑 | 程序包后缀 |
| --- | --- |
| Windows 10 / 11，Intel 或 AMD 64 位 | `windows-x64.zip` |
| Linux，x86-64 或 ARM64 | `linux-x64.zip` 或 `linux-arm64.zip` |
| Mac，Apple 芯片或 Intel | `macos-arm64.zip` 或 `macos-x64.zip` |

### 使用程序包

把有权使用的音频放到 `tracks/`。以下命令在解压后能看到可执行文件的目录中运行。示例生成 HTML 和转发包。

**Windows PowerShell**

```powershell
.\rhythm-market.exe setup
.\rhythm-market.exe generate ".\tracks\开盘.wav" --chat-zip
```

**macOS 或 Linux**

```sh
sh install.sh
./rhythm-market generate "./tracks/开盘.wav" --chat-zip
```

`setup` 检查带 libmp3lame 编码器的 FFmpeg，缺少时可通过 curl 从 PyPI 下载固定版本并核对软件包及程序的 SHA-256。首次使用 Windows 桌面入口也可能下载该工具。已备好 FFmpeg 时可运行 `setup --offline` 禁止下载。运行 `doctor` 可查看当前环境。正常生成和游玩可以离线完成。

### 使用源码包

需要 Rust 1.88 或以上版本及系统链接器。在包含 `Cargo.toml` 的目录里，Windows PowerShell 执行 `.\install.ps1 -Build`，macOS 和 Linux 执行 `sh install.sh --build`。首次构建通常需要联网获取依赖。构建和初始化完成后，运行上方对应平台的生成命令即可。

也可直接执行 `cargo build --release --locked`，程序生成在 `target/release/`。安装脚本的离线参数和指定发行版下载方式见[安装说明](docs/USAGE.md)。

### Windows 桌面入口

双击 `rhythm-market.exe` 可输入 1 至 5 选择功能。也可以双击下列脚本，或将相应文件拖到脚本上。Windows 程序未签名，请核对来源。

| 入口 | 操作和结果 |
| --- | --- |
| `开始制作.cmd` | 选一首音乐并打开生成的游戏 |
| `连接Agent.cmd` | 在本机生成三份客户端配置示例，按需选一份合并 |
| `局域网扫码.cmd` | 选择游戏 HTML，确认分享权限后输入 Y 并回车 |
| `微信QQ离线包.cmd` | 选择音乐，生成 HTML 和 ZIP，并尝试在资源管理器中选中 ZIP |
| `导出iPhone工程.cmd` | 选择音乐，生成 HTML 和可用 Xcode 打开的工程 ZIP |

## 接入 Agent

只用一次时，可以让有终端权限的助手按 [AGENTS.md](AGENTS.md) 或 [SKILL.md](.agents/skills/rhythm-market/SKILL.md) 调用 CLI。需要长期接入时，可使用 MCP。

1. 把音乐放在专用的 `tracks/` 目录。运行一次 `setup`，在 Windows 上也可双击 `连接Agent.cmd`。
2. 选择下表中适用的一项，合并到客户端原有配置，保留其他设置。示例包含本机绝对路径，移动目录后需要重新生成。脚本不会自动修改客户端。
3. 重载客户端，确认工具列表有 `generate_game`。如果根目录是 `tracks/`，只需传入相对路径 `开盘.wav`。

| 客户端 | 本机示例 | 用法 |
| --- | --- | --- |
| DeepSeek Harness | `deepseek-local.json` | 参考 [Cordis 配置说明](docs/USAGE.md) 合并一条服务记录 |
| 本地 Codex | `mcp-local.toml` | 将对应服务表合并到用户目录下的 `.codex/config.toml`，参见 [MCP 配置](https://developers.openai.com/codex/mcp/) |
| 支持 `mcpServers` 的客户端 | `mcp-local.json` | 合并 `rhythm-market` 条目，长曲建议至少预留 240 秒 |

例如，下面的参数会生成 HTML 和转发包，跳过谱面缓存。

```json
{"audio":"开盘.wav","chat_zip":true,"cache":false}
```

默认服务只提供制作工具。已有游戏无需转换。升级后请更新指向新程序的配置，避免重复注册。可以复用已有曲库，或用 `serve --root` 指定专用目录。详见[工具参数和权限](docs/接口.md)。

## 怎么玩

阅读首页的“用户需知”，手动勾选圆圈后点击“开始游戏”。重开文件时需要再次勾选。第一次可以跟着教学练习一次上升和下降，再选一级、0.5 倍速看演示。教学可以跳过，也能从“玩法说明”重练。

盯住屏障底边的白线。进入橙格时选上升，进入蓝格时选下降。可以提前选好并保持，也可以在格内选对。白球所在竖线用红色表示上升，绿色表示下降。

| 方向 | 键盘 | 滚轮 | 手机 |
| --- | --- | --- | --- |
| 橙格上升 | W、A、↑、← | 向上 | 点上升，或在右下角向上滑 |
| 蓝格下降 | S、D、↓、→ | 向下 | 点下降，或在右下角向下滑 |

键盘按住保持，松开回到空挡。滚轮和触屏保持上次选择。空格或 Esc 可暂停。

- **判定**　白格自由通过，不加分也不断连。高差不超过全曲音域 1/10 的非白格自动通过。其余格内最多变向一次。从空挡首次选择算一次，重复同方向和松键不计。第二次变向或离开时仍未选对，记为 MISS。
- **计分**　RIGHT 加 1 分，从第 6 连起每格 PERFECT 加 2 分。MISS 不扣分，会断连。满分由本局的计分格数决定。
- **难度**　一级可选 0.25、0.5、1 倍速。二级固定 1.5 倍速。三级原速，前方灰格过线显色，旋律过线后点亮，只显示得分。
- **评星**　一级和二级按得分占满分的比例评星。50% 及以下为零星，超过 50% 至 60% 为一星，超过 60% 至 90% 为二星，超过 90% 为三星。恰好 90% 是二星。

## 手机离线玩和分享

### 发送游戏文件

转发包只含 `PLAY.html` 和中文打开说明 `README.txt`。确认音乐传播权限后，可手动将 ZIP 发给朋友。接收方完整解压后打开 `PLAY.html`。也可以单独给对方生成的 HTML。两种方式都无需附带原音频、插件或缓存，制作电脑关机后也能玩。

微信、QQ 或系统预览可能禁用脚本。如果画面无法点击，请先保存文件，退出预览，再用支持 JavaScript 和音频的浏览器或本地查看器打开。请遵守聊天平台的附件规则，只打开可信来源的游戏。

### iPhone

1. 把 HTML 保存到“文件”里的“我的 iPhone”。收到 ZIP 时先解压，找到 `PLAY.html`。
2. 在能运行本地 JavaScript 和音频的离线 HTML 查看器中导入该文件。可参考 [Sitecase](https://apps.apple.com/cn/app/id6762896369) 这类查看器，实际播放情况取决于版本和系统设置。
3. 勾选用户需知，进入教学并选择全曲或片段。轻点启动播放。切回前台后轻点“继续游戏”。若系统回收整个进程，需要重新开始。

如需独立 App，选择桌面入口第 5 项，或加上 `--iphone-project`。工程 ZIP 内含 `Game.html`、Swift 外壳、图标和说明。请在 Mac 上用 Xcode 打开 `RhythmMarket.xcodeproj`，选择开发团队并设置唯一的 Bundle Identifier，编译签名后再安装。工程面向 iOS 16 及以上，ZIP 无法直接安装到手机。

### 同一 Wi-Fi 扫码

电脑开启“局域网扫码”，手机扫码后在浏览器打开。默认有效 10 分钟。在此期间保持电脑唤醒、窗口打开，按 Ctrl+C 可提前停止。已保存的副本仍可继续使用。局域网使用 HTTP，请在可信网络中使用，避免公开二维码。

遇到连接失败，检查设备是否能互访，以及防火墙是否允许该程序在专用网络接收连接。校园网或访客网络可能隔离设备，可以尝试个人热点。多个网络接口时参见 [`--ip` 参数](docs/接口.md)。可选的异地分享会使用第三方服务，默认关闭。

## 桌面版支持范围与隐私

- 可读取 MP3、WAV、M4A、AAC、FLAC、Ogg、Opus、AIF、AIFF 和 WebM 中可解码的音轨。单文件 3 秒至 12 分钟，最大 512 MiB。接近静音或没有明显音高变化时，可能无法生成谱面。
- 对 26 秒及以上的曲目，程序会另选音高变化较密集的 25 秒。该片段可能与真实副歌不同，可用 `--clip-start` 指定起点。即使选择片段游玩，导出的游戏也含完整音轨。
- 分析器优先考虑居中的谐波旋律，并利用伴奏和节奏信息。它不单独分离人声。复杂和声、强鼓点和说唱可能引起误判。
- 默认从“歌手 - 曲名”形式的文件名推断显示信息。如果文件名带真名或其他隐私，请在导出前用 `--title` 和 `--artist` 指定适合展示的内容。外部 Agent 对附件、命令和日志的处理取决于其配置。
- 本地 `.rhythm-cache/` 保存分析结果，`.rhythm-sessions/` 暂存二维码页。不要把本地配置、日志、音乐、导出的游戏、二维码或缓存放进公开源码。

## 开源与贡献

Copyright (c) 2026 WanLan_AP

本项目代码采用 [MIT 许可证](LICENSE)。分发软件副本或其实质性部分时，请保留版权和许可声明。完整条款和免责声明见许可证原文，游戏中也可在“用户需知”查看。第三方库的许可见[第三方声明](THIRD_PARTY_NOTICES.txt)。FFmpeg 和可选的 cloudflared 为独立程序。音乐和其他素材的授权需另行确认。

欢迎基于主分支提交 Pull Request。请附复现步骤、测试平台和结果，避免上传个人音频或本机配置。参阅[贡献指南](CONTRIBUTING.md)和[公开前检查清单](docs/GITHUB.md)。

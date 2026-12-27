# 开发与贡献

如果你使用预编译的 Windows 包，开发时还需要下载单独的 Rust 源码包。代码与引擎的许可见 LICENSE。欢迎基于 main 创建分支，用 Pull Request 提交改进。请附复现方法、测试平台和结果，避免提交个人音乐、谱面、游戏、扫码链接或客户端配置。

## 构建与本地测试

安装 Rust 1.88 或以上版本及平台链接工具。集成测试需要 PATH 中可用的 FFmpeg 和 libmp3lame 编码器，浏览器引擎测试需要 Node.js 18 或更高版本。无须 Python 和 npm 依赖。

```sh
cargo build --release --locked
cargo test --release --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
node tests/gameplay.cjs
node tests/music.cjs
```

在项目根目录运行。Windows 开发者可用 MSVC 工具链。构建完成后，Rust 可执行文件已经内嵌所有游戏模板。修改 assets 后需要重新构建，之前生成的 HTML 保持原样。

## 模块说明

| 路径 | 用途 |
| --- | --- |
| src/analysis/features.rs | 短时频谱、居中声部与全混音、谐波打分 |
| src/analysis/melody.rs | Viterbi 主旋律、重音分割、重复音、调音与八度修正 |
| src/analysis/rhythm.rs | 自相关估速与墙面节拍脉冲 |
| src/game.rs | FFmpeg 子进程、缓存、片段选择、转码、单文件导出 |
| src/mcp.rs | MCP stdio 请求、可见工具和工作目录限制 |
| src/packet.rs、assets/packet-guide.txt | 仅将内存中的 HTML 与打开说明写入离线 ZIP，防止打入无关文件 |
| src/share.rs | 局域网 HTTP、二维码、会话到期与可选公网隧道 |
| src/desktop.rs | Windows 文件对话框、浏览器和 Agent 配置 |
| src/setup.rs、src/ffmpeg-pins.json | 系统检查、可选的本机 FFmpeg 安装和校验 |
| assets/engine.js | 时间、地格、连击、评分和难度 |
| assets/market.js、scene.js | 透视投影、K 线和屏障 |
| src/iphone.rs、ios/ | 将游戏嵌入固定的 iOS 工程，导出时只写入清单中的文件 |
| assets/local-music.js、tests/music.cjs | 离线音轨加载、首击播放、超时与恢复测试 |
| assets/play.js、index.html、style.css | 输入、播放、用户需知、新手教学和菜单 |
| assets/verdict.js、finale.js | 判定反馈和满分礼花 |
| tests/pipeline.rs、tests/gameplay.cjs | 临时测试信号、缓存与导出、浏览器玩法回归 |

修改谱面格式或分析逻辑后请检查缓存兼容性。改变语义时更新 src/game.rs 的 ANALYZER。默认服务只公开 generate_game，勿在默认配置中打开分享。

## 设备测试

在装有 Xcode 的 Mac 上用一首自己有权使用的短音频运行 `generate 音频路径 --iphone-project`，解压后在工程目录执行以下命令，或在 Xcode 中选 iPhone 模拟器并点击 Run。仓库的 ios 目录是模板，只有生成的工程带 Game.html。真机签名和离线测试参见导出 ZIP 内的 README.md。

```sh
xcodebuild -project RhythmMarket.xcodeproj -scheme RhythmMarket -destination 'generic/platform=iOS Simulator' CODE_SIGNING_ALLOWED=NO build
```

本地媒体单元测试模拟了播放器的事件，无法验证设备声音、系统中断或查看器的媒体策略。请额外使用飞行模式验证冷启动、锁屏、横竖屏、安全区、音画同步与继续游戏。

## 验收建议

1. 选取自己有权使用的音乐，加 `--no-cache` 重新生成。先用 `node tests/gameplay.cjs "生成的HTML路径"` 验证玩法，再核对生成摘要和曲目。
2. 比较两个构建版本时，固定原始文件、曲名、创作者、FFmpeg 版本和片段起点。先比 notes、beats、gameConfig，再比整份 HTML。不同编码器版本可能导致音频字节不同。浮点运算也可能使接近阈值的音符略有差别。
3. 进入游戏确认未勾选时无法开始，阅读条款不会自动打勾，教学可以重练。手机横屏、竖屏和电脑各检查一次。
4. 第一段从 0 到 400 毫秒、第二段从 400 到 600 毫秒时，第一格应覆盖 100 到 450 毫秒。每个手动格最多一次变向，第六连起加 2 分。恰好 90% 是二星，三级没有星级。
5. 测试分享时用本机地址 `--ip 127.0.0.1`。检查只有选定文件可访问，停止后二维码消失、源文件保留。真实外网测试须单独确认授权。

发布前检查文件清单并更新第三方许可声明。打包源文件时只收录源码、模板、入口脚本、测试、文档与空的 tracks、tools 目录，不收录生成的游戏或音乐。

## 仓库与打包

详见 [GitHub 交接说明](docs/GITHUB.md)。提交新增文件前更新 scripts/sources.txt，使用 Python 3.9+ 执行 `python3 scripts/package.py check`。发布包仅含代码、工具和说明。

# 构建与测试 · Build and test

[在线制作](https://apwanlan.github.io/rhythm-market/) · [中文](../README.md) · [English](../README.en.md)

## 直接使用

电脑上打开 `dist/web/RhythmMarket-Offline-Maker.html` 即可。下载的 HTML 内嵌 WebAssembly、工作线程、游戏模板和许可声明。生成的每款游戏另存为一个 HTML，不依赖制作器。

Open `dist/web/RhythmMarket-Offline-Maker.html` to use the prebuilt maker. Both editions embed the analyzer and game template. Each exported game works independently.

## 源码 · Source

| 路径 | 作用 |
| --- | --- |
| `src/analysis/` | Rust 旋律和节拍分析，提取精选片段 / Melody, beats and clip selection |
| `web/analyzer.rs`、`web/worker.js` | 每首歌独立的 WebAssembly 实例 / One Wasm worker per song |
| `web/index.html.in`、`web/main.js`、`web/style.css` | 选歌、试听与导出 / Maker UI and export |
| `web/transport.js`、`assets/` | Web Audio、Canvas 游戏场景、判定与计分 / Playback, rendering and scoring |
| `dist/web/` | 线上首页和单文件离线版 / Website and standalone download |

## 重新构建 · Rebuild

准备 Rust 1.88、Python 3.11+ 和 Node.js 18+。第一次安装依赖需联网。以下命令在仓库根目录运行。
Use Rust 1.88, Python 3.11+ and Node.js 18+. Run these commands at the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --manifest-path web/Cargo.toml --check
cargo clippy --manifest-path web/Cargo.toml --locked --target wasm32-unknown-unknown -- -D warnings
cargo test --manifest-path web/Cargo.toml --locked
python3 web/build.py
node tests/web.cjs
node tests/gameplay.cjs
node tests/standalone.cjs
python3 scripts/package.py
```

构建脚本将网站和离线文件写入 `dist/web/`，打包脚本将可下载的 HTML、ZIP 与 SHA256SUMS.txt 写入 `release/`。两个版本的分析和游戏脚本必须一致。静音测试和校准信号不依赖真实歌曲。手工验收时先下载离线制作器，断网后选曲、试玩、另存游戏，在新窗口播放并暂停恢复。

The build writes both editions into `dist/web/`. Packaging creates HTML, ZIP and SHA-256 checksums under `release/`. Tests use generated calibration signals. For a browser check, download the maker, disconnect, choose a track, preview, save, and reopen the game in a new window.

## 发布 · Publishing

把 `dist/web/` 的内容一起部署到 `gh-pages` 根目录。保留已有的 `demo/` 目录。更新演示时，将 `docs/demo.html` 放在 `demo/index.html`，同目录使用 `media/showcase` 分支下的 `docs/showcase/poster.jpg` 与 `docs/showcase/rhythm-market-zh-en.mp4`。向主分支提交代码不会自动发布新版本。

Deploy the contents of `dist/web/` together at the root of `gh-pages`. Keep the demo folder. The player uses `docs/demo.html` as `demo/index.html` and shares a directory with the poster and video from the media branch. A push to main runs checks only. A maintainer can run the workflow manually on main with the draft option to prepare an unpublished release for review.

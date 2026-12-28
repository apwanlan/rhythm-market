# 节奏股市网页版

[在线制作](https://apwanlan.github.io/rhythm-market/) · [返回项目](../README.md)

浏览器通过 Web Audio 把用户指定的音乐解码为 16 kHz 采样，工作线程用 WebAssembly 运行和桌面端相同的 Rust 旋律、节拍和片段分析算法。不同解码器可能在采样点、起始静音和时长上存在少量差异。此页面不需要 Agent、FFmpeg、服务器计算或 API 密钥。

## 使用

1. 选取一首自己有权使用的本地音乐，推荐 MP3 或 WAV。浏览器版本支持 3 秒至 6 分钟、最大 50 MB 的单声道或立体声音频。M4A、FLAC 等格式能否打开取决于当前浏览器的解码器。
2. 生成后可以改歌名和艺人，点击“试玩”进入包含教学的原版游戏。变速通过 Web Audio 实现，音高会随速度变化。25 秒精选片段和全曲使用同一份原始音频。
3. “下载游戏”保存单个 HTML。“转发 ZIP”保存无压缩的 PLAY.html 和 README.txt。只有设备支持分享该文件类型时才提供系统分享。请先解压再打开。iPhone 文件预览可能禁用脚本，离线游玩需要支持本地 HTML、JavaScript 和 Web Audio 的查看器。

生成的 HTML 包含完整原文件及其元数据。修改歌名只影响游戏展示和导出文件名。分享前请核对封面、标签、隐私与传播权限。网页不提供托管用户游戏或上传歌曲的接口。浏览器访问托管站点时，站点服务方会收到页面访问请求。

## 构建和检验

以下命令在仓库根目录执行。需要 Rust 1.88 或更高版本、Python 3.9+ 和 Node.js 18+。初次安装目标和 Rust 依赖时需要联网。

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --manifest-path web/Cargo.toml --check
cargo clippy --manifest-path web/Cargo.toml --locked --target wasm32-unknown-unknown -- -D warnings
python3 web/build.py
node tests/web.cjs
node tests/gameplay.cjs
node tests/music.cjs
```

构建脚本将播放器模板、授权声明、图片、脚本、样式和 Wasm 一起写入 `dist/web/index.html`。用浏览器打开这一个文件即可离线制作。源码与桌面版共用 `src/analysis/` 和 `assets/`。网页在 `web/transport.js` 中为原音频提供 2.5 秒准备时间、暂停、变速和片段播放。生成后的游戏只需浏览器运行，不再依赖 Wasm 分析器。

`node tests/web.cjs` 只在内存生成校准信号，检查静音提示、分析进度、片段范围及完整计分。验收浏览器时再检查选择、取消、改名、试玩、暂停恢复、HTML 与 ZIP 导出，并在断网后用新窗口播放保存的文件。不要把任何试验音乐和成品游戏提交到仓库。

## 维护

主分支存放源码。Pages 从 `gh-pages` 分支根目录发布。修改分析器、页面或游戏模板后重新构建、测试，再将 `dist/web/index.html` 和空的 `.nojekyll` 作为该分支的发布内容，以普通提交更新。主分支的提交不会自动覆盖线上制作器。更新 Rust 依赖后同步核对锁文件和第三方许可。

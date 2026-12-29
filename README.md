# 节奏股市 · Rhythm Market

**把一首歌变成能玩的 3D K 线图。** 旋律上扬，选上升。旋律下落，选下降。跟着你熟悉的歌，看看能连对多少次。

**[在线制作](https://apwanlan.github.io/rhythm-market/)**　·　**[下载离线制作器](https://github.com/apwanlan/rhythm-market/raw/refs/heads/main/dist/web/RhythmMarket-Offline-Maker.html)**　·　[最新版本](https://github.com/apwanlan/rhythm-market/releases/latest)　·　[English](README.en.md)

<p align="center">
  <a href="https://apwanlan.github.io/rhythm-market/demo/">
    <picture>
      <source media="(prefers-reduced-motion: reduce)" srcset="https://raw.githubusercontent.com/apwanlan/rhythm-market/e895133541cbea0d967d2cc03454d151bac1c702/docs/showcase/poster.jpg">
      <img src="https://raw.githubusercontent.com/apwanlan/rhythm-market/e895133541cbea0d967d2cc03454d151bac1c702/docs/showcase/preview.webp" width="800" alt="节奏股市演示。拖入音乐生成谱面，在橙蓝格上选择升降，连击点亮赛道，然后导出独立游戏。">
    </picture>
  </a>
  <br>
  <a href="https://apwanlan.github.io/rhythm-market/demo/"><strong>▶ 观看 32 秒中英双语演示</strong></a>　·　<a href="https://apwanlan.github.io/rhythm-market/demo/rhythm-market-zh-en.mp4">MP4</a>
</p>

## 做出第一关

1. **选一首歌。** 在浏览器里打开制作器，拖入自己有权使用的音频。电脑也能先下载离线制作器，用 Chrome 或 Edge 双击打开。无需安装、登录或配置密钥。
2. **直接试玩。** 浏览器在本机识别旋律和节拍，自动生成谱面。点击「试玩」，阅读并勾选用户需知，跟着教学走一遍。可先看演示，也可选择全曲或可用的 25 秒片段。
3. **保存游戏。** 点「下载游戏」另存一个独立 HTML。保留制作器，下一首歌还能用。点「转发 ZIP」可打包游戏和指南，收到后解压并打开 `PLAY.html`。

| 想做什么 | 打开哪个文件 |
| --- | --- |
| 断网制作更多关卡 | `RhythmMarket-Offline-Maker.html`，离线制作器约 2.8 MB |
| 玩已生成的关卡 | 下载的单曲 HTML，或转发包里的 `PLAY.html` |

推荐 MP3 或 WAV，单声道或立体声，时长 3 秒至 6 分钟，文件最大 50 MB。其他格式取决于浏览器。iPhone 建议用 Safari 打开[制作网站](https://apwanlan.github.io/rhythm-market/)。聊天窗口和系统文件预览可能禁用脚本，离线运行需要支持 JavaScript 与 Web Audio 的本地 HTML 查看器。

## 看屏障下方的白线

白线扫过橙格选上升，扫过蓝格选下降，白格自由通过。手机可点按或在右下角上下滑动。电脑可按住方向键或使用滚轮。

| 方向 | 键盘 | 滚轮与滑动 |
| --- | --- | --- |
| 🟠 上升 | W、A、↑、← | 向上 |
| 🔵 下降 | S、D、↓、→ | 向下 |

每个手动判定格最多变向一次。正确通过得 1 分，连续第 6 次起每次得 2 分。失误中断连击，不扣分。一级可调速，二级固定 1.5 倍速，三级过线才揭晓，只公布分数。浏览器变速时音高也会变化。

## 音乐与隐私

识别和导出都在本机完成。网站会收到正常的页面访问请求，制作器不会上传歌曲。**导出的游戏包含完整原音频和元数据**，即使只玩选段也是如此。分享前请检查封面、标签及传播权限。项目不附带曲库。自动生成的谱面可能与原曲有差异。画面含闪光效果。

## 开发与贡献

Rust 音频分析器编译成 WebAssembly，在独立工作线程中运行。播放器用 Canvas 绘制赛道，Web Audio 控制播放。在线和离线制作器共用一套分析、判定和渲染逻辑。

- [从源码构建与测试](web/README.md) · [贡献指南](CONTRIBUTING.md) · [v0.3.0 更新说明](docs/RELEASE.md)
- 需要早期桌面工具的用户可以继续下载 [v0.2.0 历史版本](https://github.com/apwanlan/rhythm-market/releases/tag/v0.2.0)。

© 2026 WanLan_AP · [MIT](LICENSE) · [第三方许可](THIRD_PARTY_NOTICES.txt)

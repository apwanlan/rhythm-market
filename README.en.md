# Rhythm Market · 节奏股市

**Turn a song into a playable 3D candlestick chart.** Follow the melody up or down and see how long you can keep a streak going.

**[Create online](https://apwanlan.github.io/rhythm-market/)**　·　**[Download the offline maker](https://github.com/apwanlan/rhythm-market/raw/refs/heads/main/dist/web/RhythmMarket-Offline-Maker.html)**　·　[Latest release](https://github.com/apwanlan/rhythm-market/releases/latest)　·　[简体中文](README.md)

<p align="center">
  <a href="https://apwanlan.github.io/rhythm-market/demo/">
    <picture>
      <source media="(prefers-reduced-motion: reduce)" srcset="https://raw.githubusercontent.com/apwanlan/rhythm-market/e895133541cbea0d967d2cc03454d151bac1c702/docs/showcase/poster.jpg">
      <img src="https://raw.githubusercontent.com/apwanlan/rhythm-market/e895133541cbea0d967d2cc03454d151bac1c702/docs/showcase/preview.webp" width="800" alt="Drop in a track, follow the orange and blue tiles, build a streak and export a playable game.">
    </picture>
  </a>
  <br>
  <a href="https://apwanlan.github.io/rhythm-market/demo/"><strong>▶ Watch the 32-second demo in English and Chinese</strong></a>　·　<a href="https://apwanlan.github.io/rhythm-market/demo/rhythm-market-zh-en.mp4">MP4</a>
</p>

## Make your first level

1. **Choose a track.** Drop audio you have permission to use into the website, or open the downloaded maker in Chrome or Edge. No installation, account or API key is required.
2. **Try it.** Your browser detects the beat and melody locally. Select **试玩**, read the terms, check the circle and start the tutorial. Watch a demo or play the full track. A 25-second excerpt is available for longer songs.
3. **Save your game.** Select **下载游戏** to save a standalone HTML file. Keep the maker to create more games. **转发 ZIP** packages the game and a guide. Recipients can extract it and open `PLAY.html`.

| To… | Open… |
| --- | --- |
| Make more levels offline | `RhythmMarket-Offline-Maker.html`, about 2.8 MB |
| Play a level | The exported song HTML or the unzipped `PLAY.html` |

MP3 and WAV work best. Use mono or stereo files from 3 seconds to 6 minutes long, up to 50 MB. Other formats depend on your browser. On iPhone, use the [web app](https://apwanlan.github.io/rhythm-market/) in Safari. Chat and file previews may block interaction. For offline use you need a local HTML viewer that runs JavaScript and Web Audio.

## Watch the white line at the gate

Choose up on orange tiles and down on blue. White tiles let you pass freely. On a phone, tap the controls or swipe vertically in the lower-right corner. On a computer, hold a key or use the scroll wheel.

| Direction | Keys | Wheel or swipe |
| --- | --- | --- |
| 🟠 Up | W, A, ↑, ← | Up |
| 🔵 Down | S, D, ↓, → | Down |

Change direction at most once per manual tile. Each hit earns one point. From the sixth consecutive hit, each earns two. A miss resets the streak without deducting points. Level one has adjustable speed. Level two runs at 1.5×. Level three reveals each note at the gate and shows your score without stars. Speed changes also affect pitch.

## Music and privacy

Analysis and export happen on your device. The host receives normal page requests. The maker never uploads your track. **Every exported game contains the full original audio and its metadata**, even if you play an excerpt. Check tags, artwork and distribution rights before sharing. No songs are bundled. Generated charts are approximations. The game contains flashing visuals.

## Contribute

The Rust analyzer runs as WebAssembly in a worker. Canvas draws the track and Web Audio handles playback. Both editions share the same analysis, scoring and rendering code.

- [Build and test](web/README.md) · [Contributing](CONTRIBUTING.md) · [Release notes](docs/RELEASE.md)
- Previous desktop tools remain available in [v0.2.0](https://github.com/apwanlan/rhythm-market/releases/tag/v0.2.0).

© 2026 WanLan_AP · [MIT](LICENSE) · [Third-party licenses](THIRD_PARTY_NOTICES.txt)

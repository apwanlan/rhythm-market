# 参与开发 · Contributing

欢迎提 Issue 和 Pull Request。请从最新的 `main` 开分支。一次提交聚焦一个问题，说明变化、复现步骤、测试平台和结果。涉及游戏判定时请附边界测试，涉及界面时请检查手机和电脑尺寸。

1. 先读[构建与测试说明](web/README.md)。播放器由两种制作方式共用。修改源文件后重新构建并提交对应的 `dist/web/`，不要手工改产物。
2. 使用内存生成的校准信号写测试。不要提交个人音乐、导出的游戏、用户配置文件、密钥或安装缓存。
3. 保持断网可用。不要添加上传原音频的服务、远程脚本或分析追踪。修改第三方依赖时核对许可及锁文件。
4. 在 Pull Request 里说明是否需要同步部署网站。提交前运行构建命令与所有测试。

Please branch from the latest `main`. Describe the change, reproduction steps, platforms and test results. Include boundary tests for scoring changes and check phone and desktop layouts for interface changes.

Follow the [build instructions](web/README.md). Regenerate both files under `dist/web/` from source. Keep the maker usable offline, and leave personal audio, generated games, credentials and caches out of commits. Check dependency notices before submitting. Please mention whether the static site must be updated.

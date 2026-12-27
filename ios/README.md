# 节奏股市 · iPhone 单机工程

作者 WanLan_AP。适用于 iOS 16 或更新的 iPhone。每个导出工程对应一首歌。游戏从 App 内的 Game.html 加载关卡、音频、场景和规则。安装完成后可断网游玩。

## 只想先玩

把 Game.html 单独存到“我的 iPhone”，用支持本地脚本和音频的 HTML 查看器导入即可。无需编译。如果只看到静态预览，请退出预览再从查看器内导入。

## 在自己的 iPhone 上安装 App 测试

这个 ZIP 含 Xcode 源码，尚未编译和签名。请在 Mac 上完整解压，用支持手机所装 iOS 版本的 Xcode 打开 RhythmMarket.xcodeproj，保持文件位置不变。

1. 在 Xcode 设置中登录自己的 Apple 账户。选中左侧项目，再选中 RhythmMarket 目标。
2. 在 Signing & Capabilities 中开启 Automatically manage signing，选择自己的 Team。将 Bundle Identifier 改为自己的唯一标识。要在同一台手机保留多个游戏，请给它们设置不同的标识。
3. 连接并信任自己的 iPhone。按系统指引启用开发者模式，选中该设备并点击 Run。也可先选 iPhone 模拟器测试。
4. 在设备上进入游戏，阅读并勾选“用户需知”。在教学后手动开始播放。锁屏或切到别的 App 时应暂停，回来手动继续。若系统回收了进程，再次启动会从首页开始。

个人开发签名有有效期。分享工程不会自动给他人安装。向其他人分发成品需另行满足 Apple 的签名和分发要求。项目不会代为登录、签名、上传或发布。

## 上机检查

先检查横竖屏的安全区和音量，再开飞行模式，完全退出后重新进入游戏。测试全曲、可用时的精选片段、不同倍速、暂停恢复、滑动操作、结算和再来一次。

## 许可

MIT 代码许可见 LICENSE。音乐和用户素材的权利不包含在代码许可内。Game.html 自带音频，传给他人前请确认有权分享。只导入自己生成或信任的文件。

- [Apple 真机运行和签名说明](https://developer.apple.com/documentation/xcode/running-your-app-on-simulated-or-physical-devices)
- [Apple 会员资格和分发说明](https://developer.apple.com/cn/help/account/membership/programs-overview/)

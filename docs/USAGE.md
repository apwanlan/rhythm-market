# 让 Agent 调用节奏股市

## 一次性制作

只要 Agent 能读所选音频、运行本地程序、把结果文件交还给你，就可以直接调用命令行。首次使用时给它可信的项目地址。只有网页搜索能力的对话助手无法直接运行程序。若 Agent 运行在云端，电脑上的文件路径对它通常不可见。

可以复制下面这段给 Agent，把尖括号内的音频文件换成实际文件名。

> 从我指定的 GitHub 仓库 https://github.com/apwanlan/rhythm-market 获取 Rhythm Market。只使用这个仓库的发行版或锁定依赖的源码。读取项目 AGENTS.md，选择适合当前操作系统和处理器的版本。使用我提供的 <音频文件> 生成完整的离线游戏和微信、QQ 转发包。核对结果后给我 HTML 和 ZIP。不上传音乐，不启动分享服务，不代发，不更改全局设置。

第一次下载需要网络。项目目录内执行安装脚本会准备本地工具和配置示例。音乐放在 tracks 是管理建议，CLI 也可以传所选文件的完整路径。如果需要保留作品，请将完整的 HTML 复制到持久目录。默认生成位置为音乐所在目录下的 out。

| 环境 | 解压对应发行包后 | 从已有源码编译 | 从源码目录获取发行版 |
| --- | --- | --- | --- |
| Windows PowerShell | `.\rhythm-market.exe setup` | `.\install.ps1 -Build` | `.\install.ps1 -Repo apwanlan/rhythm-market` |
| Linux、macOS | `sh install.sh` | `sh install.sh --build` | `sh install.sh --repo apwanlan/rhythm-market` |

上表使用本项目的正式仓库名 `apwanlan/rhythm-market`。也可直接从[正式发行页](https://github.com/apwanlan/rhythm-market/releases/latest)下载对应平台的 ZIP。下载方式要求仓库已发布相同版本的 ZIP 与 SHA256SUMS.txt。Windows 脚本使用 PowerShell，Unix 脚本使用 curl、unzip 和 sha256sum 或 shasum。平台限制脚本时可直接使用已解压的可信发行包。源码构建需要 Rust 1.88+ 和相应链接器。如果已有与项目版本匹配的根目录程序，安装脚本会优先复用。更新时请解压到新目录。

在没有网络的电脑上，可预先准备含 libmp3lame 的 FFmpeg，然后使用 `setup --offline`。解析顺序依次为 RHYTHM_FFMPEG 指定的本机文件、程序旁的 tools、系统 PATH。使用源码安装脚本时，Windows 的离线开关是 `-Offline`，Unix 为 `--offline`。离线编译还要求本地已有 Cargo 依赖。

## DeepSeek Harness

1. 让 Harness 将包含 Cargo.toml 或已解压程序的目录作为项目根。项目入口在 `.agents/skills/rhythm-market/SKILL.md`。若客户端没有启用 Skills，可让它直接读取 AGENTS.md 后通过终端调用。
2. 若希望持续通过 MCP 使用，在该目录执行 `setup`。打开 `deepseek-local.json` 查看本机生成的 Cordis 配置片段。它包含一条 insert 操作，里面的配置指向本机程序和 tracks 的绝对路径。
3. 支持 Cordis overlay 的版本可将这条 insert 操作合并到所用 overlay。若编辑已有插件列表，只添加 insert 数组中的插件对象。先检查是否已有同名条目，升级时替换现有条目。不要用示例文件覆盖整个配置。完成后重载客户端。
4. 核对工具列表中的 `mcp__rhythm-market__generate_game`。在 tracks 放入有权使用的音频，试着说“用节奏股市把开盘.wav 做成离线版，再给我可转发的 ZIP”。

可以先用命令行，免去 MCP 配置。上面的接入方式依据 [DeepSeek Harness 项目 Skills 目录](https://deepseek-harness.github.io/deepseek-harness/reference/subsystems/skills.html) 和 [第三方 MCP 服务示例](https://deepseek-harness.github.io/deepseek-harness/en/guide/mcp-memory)。客户端版本、执行权限和配置位置可能不同。

## 其他 Agent

| 接口 | 使用方式 |
| --- | --- |
| MCP stdio | 对支持 mcpServers 的本地客户端，将 mcp-local.json 中的 rhythm-market 条目合并进现有配置 |
| Codex 本地配置 | 合并 mcp-local.toml 里的服务条目，重载客户端 |
| WorkBuddy 等支持终端的环境 | 直接运行 CLI 即可。使用 MCP 前请核对客户端版本是否支持本地 stdio |
| 仅支持远程 HTTP 的客户端 | 不能直接启动本机程序。可在有执行权限的环境使用 CLI |

配置文件只包含示例，插件不会自动登入、修改客户端或把音频传给第三方。外部 Agent 如何处理聊天附件、命令和日志由相应平台决定。若只希望音频留在本机，请在本机执行，向 Agent 提供可读的本地路径。切换设备或移动程序后重新生成配置。

## 常见问题

- `doctor` 输出 ok 为 false 时，检查 FFmpeg 能否执行以及是否含 libmp3lame。正常的安装脚本可下载受支持平台的固定版本，校验安装包和其中的程序后放进 tools。
- 运行 `serve` 后终端一直等待是正常的。它供 MCP 客户端使用，手动做游戏请执行 `generate`。
- 手机出现静态预览时，先保存并退出预览，再用支持本地脚本和音频的 HTML 查看器导入。ZIP 请先解压。iOS App 的源码工程需要 Xcode 编译签名。
- 游戏含音频，分发时请确认授权。命令行和 MCP 的参数、输出字段与默认边界见[完整接口](接口.md)。

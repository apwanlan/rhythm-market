# 公开前检查与仓库交接

## 只检查本地文件

先确认当前目录包含 `Cargo.toml`、`README.md`、`LICENSE`、`.agents/`、`.github/` 和 `src/`。如果拿到的是程序包，请单独解压源码包。请把下面这段交给本地 Agent。

> 请只读检查当前节奏股市源码包，包括隐藏目录。对照 scripts/sources.txt，逐项报告密码或令牌、个人隐私、本机绝对路径、临时文件、测试残留和不应公开的内容。核对 README、MIT 许可证、作者 WanLan_AP 和第三方声明。报告只写相对路径、问题类型和建议，遮盖敏感值。仅检查，不修改文件、不执行任何 Git 操作、不访问远端、不上传。报告后停止。

检查时可以在源码根目录运行以下本地命令。它核对清单中列出的文件、版本和部分敏感内容，不会检查清单以外的文件。请另行比对目录实际内容，包括隐藏文件。

```sh
python3 scripts/package.py check
```

| 检查项 | 需要区分的内容 |
| --- | --- |
| 密码和令牌 | 工作流中的运行时变量与真实凭证。不要在报告里复制凭证 |
| 隐私和本机路径 | 作者署名、第三方声明和测试示例可以人工核对。留意安装后写出的三份本机配置、音频文件名、诊断日志和截图 |
| 临时文件 | 检查本地缓存、会话二维码、编辑器备份、构建目录和系统隐藏文件 |
| 测试文件 | 保留 `tests/` 与 `scripts/smoke.py` 中的回归测试。排除运行时产生的媒体、日志和导出文件 |
| 音频和游戏 | `assets/index.html` 和 `assets/share.html` 是引擎模板。生成的 HTML、聊天 ZIP 和导出的 Xcode 工程含音乐，请与源码分开 |
| 许可证 | 核对 `LICENSE` 与 `assets/engine-license.txt` 内容一致，检查 `Cargo.toml` 的作者与许可字段。更新依赖时逐平台核对实际构建依赖和第三方声明 |

仅收到检查请求时，完成上面的报告就停下。后面的仓库与发行操作需由项目所有者另行指定。

## 获得授权后再交接源码

把纯源码包解压到单独的工作目录。项目根目录应直接包含 Cargo.toml、README.md、LICENSE、AGENTS.md、.github、.agents 和 src。把以下文字交给 Harness，补上你自己的仓库地址和可见性。

> 请在这个项目根目录阅读 AGENTS.md 和 docs/GITHUB.md。目标 GitHub 仓库是 <OWNER/REPO>，可见性为 <公开或私有>。先检查目标、登录账户、分支和已有提交。仅提交 scripts/sources.txt 中的源码和项目文件，保留 MIT 许可和作者 WanLan_AP。执行检查和测试，报告结果。新空仓库用 main，有历史的仓库从现有主分支开新分支并提交 PR。不要强推，不要改动已有无关文件。不得提交音频、生成的游戏、本机配置、密钥或软件压缩包。完成后返回仓库链接、提交号和 CI 状态。此次仅提交源码，不打版本标签或发布 Release。

作者署名和 GitHub 登录名可以不同。用实际仓库地址替换 OWNER/REPO。用户若只要求提交到现有仓库，保持它的可见性不变。如果没有指定目标，先确认目标。登录和权限由本人在 GitHub 官方客户端或网页完成，不要把令牌发进聊天或写入仓库。

## 已授权提交时的检查

1. 检查当前目录、Git 工作树和远端。不要把下载目录或外层文件夹初始化成仓库。对于已有仓库，先确认远端已有分支和改动，保留其原始历史。检查所有配置、工作流和源码差异。
2. 首次导入干净的新仓库时，可按下面的命令从清单精确暂存。已有项目请先对比同名文件、上游修改和现有工作流。检查没有安装包或用户生成内容，并且暂存范围只有此次获准的文件。
3. 运行校验命令。若修改了项目文件名，请同步更新 scripts/sources.txt。已有仓库可能有额外的贡献指南和 CI，请人工核对差异并保留必要文件，不要为满足清单检查删除其他人的内容。

```sh
python3 scripts/package.py check
git add --pathspec-from-file=scripts/sources.txt
git diff --cached --stat
git diff --cached --check
python3 scripts/package.py check --tracked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
node tests/gameplay.cjs
node tests/music.cjs
```

第一次提交前，先确保所在位置是正确的 Git 仓库。Windows 的 Python 命令也可以换成 py -3。测试需要安装带 libmp3lame 的 FFmpeg。上传工作流需要对应的 GitHub 权限。若当前账户无权推送，保留本地工作并说明原因。

## 启用用户下载

普通推送和 PR 会触发构建测试，GitHub Actions 产物在相应运行页面。平台配额、可用运行环境和权限取决于仓库设置。对外发布需单独授权。有两种方式，请选一种。

- **由 CI 构建**　确认 main 上的代码及版本号，测试通过后，根据作者授权，在指定提交上创建并推送 v0.2.0 标签。工作流预期在 Windows x64、Linux x64 / ARM64 和 macOS Intel / Apple silicon 上分别构建与测试。全部通过后创建 Release 草稿。检查六个 ZIP 与 SHA256SUMS.txt，再按作者要求发布。
- **使用已备好的软件包**　如需要手动组装，先核对版本、来源、校验和及测试范围。Release 资源应分别附上五个系统的 ZIP、Source.zip 与 SHA256SUMS.txt。不要把嵌套的汇总压缩包当作单一发布资源，不要将这些包提交到 main。若已有同名发布草稿，先核对内容再操作，避免重复发布或混用两次构建的校验文件。

GitHub 自动生成的 Source code 压缩包仅供源码下载。预编译 ZIP 要作为独立的 Release 资源。公开源码后，可以把仓库链接交给 Agent 直接编译。只有匹配的 Release 正式上线后，其他人才能使用安装脚本的仓库下载选项。

建议仓库名为 rhythm-market。项目简介可用 “Generate offline rhythm games from local audio with Rust, MCP and AI agents.” 推荐主题包括 rust、rhythm-game、mcp-server、audio-analysis、agent-skills、offline-first。

## 参考

- [GitHub Releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases)
- [GitHub 托管运行环境](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
- [DeepSeek Harness 配置](https://deepseek-harness.github.io/deepseek-harness/en/guide/mcp-memory)

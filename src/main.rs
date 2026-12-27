mod analysis;
mod desktop;
mod game;
mod iphone;
mod mcp;
mod packet;
mod setup;
mod share;
use anyhow::{ensure, Context, Result};
use clap::{Parser, Subcommand};
use serde_json::json;
use share::{Mode, Options};
use std::{
    io::{self, Write},
    net::Ipv4Addr,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};
#[derive(Parser)]
#[command(
    name = "rhythm-market",
    version,
    about = "节奏股市 · 离线音游生成器 · WanLan_AP"
)]
struct Cli {
    #[command(subcommand)]
    action: Action,
}
#[derive(Subcommand)]
enum Action {
    /// 导入音乐，生成单个离线 HTML
    Generate {
        audio: PathBuf,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        artist: Option<String>,
        #[arg(long)]
        clip_start: Option<f64>,
        #[arg(long)]
        no_cache: bool,
        /// 另外生成可作为微信或 QQ 文件附件发送的离线 ZIP
        #[arg(long)]
        chat_zip: bool,
        /// 额外生成 iPhone 单机 Xcode 工程 ZIP，真机安装需在 Mac 上签名
        #[arg(long)]
        iphone_project: bool,
        #[arg(long)]
        open: bool,
    },
    /// 启动 MCP stdio 服务，默认仅允许生成
    Serve {
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        enable_sharing: bool,
        #[arg(long)]
        enable_remote: bool,
    },
    /// 主动分享一份游戏，Ctrl+C 停止
    Share {
        game: PathBuf,
        #[arg(long, value_enum, default_value = "lan")]
        mode: Mode,
        #[arg(long)]
        email: Option<String>,
        #[arg(long, default_value_t = 10)]
        minutes: u32,
        #[arg(long)]
        ip: Option<Ipv4Addr>,
        #[arg(long)]
        open: bool,
    },
    /// Print the local version, FFmpeg path and MP3 encoder status as JSON
    Doctor,
    /// Prepare a local tools directory and agent config examples, without changing global settings
    Setup {
        /// Folder for tracks and generated config examples
        #[arg(long, default_value = ".")]
        dir: PathBuf,
        /// Never download FFmpeg
        #[arg(long)]
        offline: bool,
    },
    /// 生成通用、Codex 和 DeepSeek Harness 的本机 MCP 配置示例
    Config {
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
    #[command(hide = true)]
    Launch {
        #[arg(value_enum)]
        which: Launch,
        file: Option<PathBuf>,
    },
}
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum Launch {
    Make,
    Pack,
    Iphone,
    Lan,
    Config,
}

fn generate(mut req: game::Request, open: bool, human: bool) -> Result<()> {
    req.audio = dunce::canonicalize(&req.audio).context("找不到音频文件。")?;
    let root = req.audio.parent().context("找不到音频目录。")?.to_owned();
    let result = game::generate(&root, req)?;
    if human {
        let d = serde_json::to_value(&result)?;
        println!(
            "完成！共 {} 个音符点，满分 {} 分。\n{}\n{}",
            d["points"],
            d["max_score"],
            result.game.display(),
            d["notice"].as_str().unwrap_or_default()
        );
        if let Some(ios) = &result.iphone {
            println!(
                "\n{}\n{}",
                ios.iphone_project_file.display(),
                ios.iphone_build_tip
            );
            #[cfg(windows)]
            if let Err(err) = desktop::reveal_packet(&ios.iphone_project_file) {
                eprintln!("请从上面的路径取出工程，未能打开资源管理器。{err}");
            }
        }
        if let Some(packet) = &result.attachment {
            println!("\n请将下面这个 ZIP 文件发给朋友（{:.2} MiB）\n{}\n接收后先解压，再打开 PLAY.html。游戏尚未发送。", packet.share_bytes as f64/1048576.,packet.share_file.display());
            #[cfg(windows)]
            if let Err(err) = desktop::reveal_packet(&packet.share_file) {
                eprintln!("请从上面的路径取出 ZIP，未能打开资源管理器。{err}");
            }
        }
    } else {
        println!("{}", serde_json::to_string(&result)?)
    }
    if open {
        desktop::open(&result.game)?
    }
    Ok(())
}
fn share_file(mut options: Options, ip: Option<Ipv4Addr>, open: bool, human: bool) -> Result<()> {
    options.game = dunce::canonicalize(&options.game).context("找不到游戏文件。")?;
    let dir = options.game.parent().context("找不到游戏目录。")?;
    let picked = options.mode == Mode::Lan;
    let root = if picked {
        dir
    } else {
        ensure!(
            dir.file_name().is_some_and(|v| v == "out"),
            "请选择 out 中的游戏。"
        );
        dir.parent().context("找不到游戏工作区。")?
    }
    .to_owned();
    let stop = Arc::new(AtomicBool::new(false));
    let cancel = stop.clone();
    ctrlc::set_handler(move || cancel.store(true, Ordering::Release))?;
    let session = share::Session::start(&root, options, ip, picked)?;
    let info = session.summary();
    if human {
        println!(
            "{}\n请保持窗口开启，随时按 Ctrl+C 停止。\n二维码页面保存在 {}",
            info["url"].as_str().unwrap_or(""),
            session.page.display()
        );
    } else {
        println!("{info}")
    }
    io::stdout().flush()?;
    if open {
        if let Err(e) = desktop::open(&session.page) {
            eprintln!("{e}")
        }
    }
    while !stop.load(Ordering::Acquire) && !session.closed() {
        std::thread::sleep(Duration::from_millis(100))
    }
    drop(session);
    if human {
        println!("分享已停止。")
    }
    Ok(())
}
fn input() -> Result<String> {
    io::stdout().flush()?;
    let mut s = String::new();
    io::stdin().read_line(&mut s)?;
    Ok(s.trim().to_string())
}
fn launch(which: Launch, file: Option<PathBuf>) -> Result<()> {
    if which == Launch::Config {
        desktop::install_if_missing()?;
        return desktop::config(&std::env::current_dir()?);
    }
    let lan = which == Launch::Lan;
    let file = match file.filter(|p| !p.as_os_str().is_empty()) {
        Some(f) => f,
        None => match desktop::pick(lan)? {
            Some(f) => f,
            None => return Ok(()),
        },
    };
    if lan {
        println!("将在可信局域网分享完整游戏 10 分钟。拿到链接的人可以保存游戏和音乐。");
        print!("确认有权分享并开始？输入 Y 回车，其他输入取消。 ");
        if !input()?.eq_ignore_ascii_case("y") {
            return Ok(());
        }
        share_file(
            Options {
                game: file,
                minutes: 10,
                mode: Mode::Lan,
                email: None,
            },
            None,
            true,
            true,
        )
    } else {
        desktop::install_if_missing()?;
        println!("正在分析本地音频和生成游戏，请稍候…");
        generate(
            game::Request {
                audio: file,
                title: None,
                artist: None,
                clip_start: None,
                cache: true,
                chat_zip: which == Launch::Pack,
                iphone_project: which == Launch::Iphone,
            },
            which == Launch::Make,
            true,
        )
    }
}
fn run(action: Action) -> Result<()> {
    match action {
        Action::Generate {
            audio,
            title,
            artist,
            clip_start,
            no_cache,
            chat_zip,
            iphone_project,
            open,
        } => generate(
            game::Request {
                audio,
                title,
                artist,
                clip_start,
                cache: !no_cache,
                chat_zip,
                iphone_project,
            },
            open,
            false,
        ),
        Action::Serve {
            root,
            enable_sharing,
            enable_remote,
        } => mcp::serve(&root, enable_sharing, enable_remote),
        Action::Share {
            game,
            mode,
            email,
            minutes,
            ip,
            open,
        } => share_file(
            Options {
                game,
                mode,
                minutes,
                email,
            },
            ip,
            open,
            false,
        ),
        Action::Doctor => {
            let info = setup::doctor();
            println!("{info}");
            ensure!(
                info["ok"] == true,
                "FFmpeg missing or lacks libmp3lame. Run setup."
            );
            Ok(())
        }
        Action::Setup { dir, offline } => {
            setup::prepare(offline)?;
            let files = desktop::write_configs(&dir)?;
            println!(
                "{}",
                json!({"ok":true,"runtime":setup::doctor(),"local":files,"sharing":false})
            );
            Ok(())
        }
        Action::Config { dir } => desktop::config(&dir),
        Action::Launch { which, file } => launch(which, file),
    }
}
fn main() -> std::process::ExitCode {
    let menu = cfg!(windows) && std::env::args_os().len() == 1;
    let action = if menu {
        println!("节奏股市  ·  WanLan_AP\n\n  1　开始制作\n  2　连接 Agent\n  3　局域网扫码\n  4　微信 / QQ 离线包\n  5　iPhone 单机工程（需 Mac 编译签名）\n\n输入序号并回车，其他输入退出。");
        let which = match input().as_deref() {
            Ok("1") => Launch::Make,
            Ok("2") => Launch::Config,
            Ok("3") => Launch::Lan,
            Ok("4") => Launch::Pack,
            Ok("5") => Launch::Iphone,
            _ => return std::process::ExitCode::SUCCESS,
        };
        Action::Launch { which, file: None }
    } else {
        Cli::parse().action
    };
    let human = matches!(action, Action::Launch { .. });
    let code = match run(action) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            if human {
                eprintln!("未完成，{e:#}")
            } else {
                eprintln!("{}", json!({"error":format!("{e:#}")}))
            }
            std::process::ExitCode::FAILURE
        }
    };
    if menu {
        println!("按回车退出。");
        let _ = input();
    }
    code
}

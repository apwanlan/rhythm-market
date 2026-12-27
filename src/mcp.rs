//! MCP stdio, JSON-RPC 2.0. One request at a time; stdout contains protocol
//! records only. Only expose capabilities actually enabled by the launcher.
use crate::{
    game::{self, Request},
    share::{Mode, Options, Session},
};
use anyhow::{bail, ensure, Result};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::{self, BufRead, Read, Write},
    path::{Component, Path, PathBuf},
    time::SystemTime,
};
const PROTOCOLS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const LIMIT: usize = 1024 * 1024;
fn tools(share: bool, remote: bool) -> Value {
    let mut tools = vec![json!({
        "name":"generate_game",
        "description":"将用户提供的本地音频制作成节奏股市离线游戏。audio 为相对工作目录的文件名，如 song.mp3。用户要 iPhone 离线玩时交付 game 指向的单文件 HTML，并说明 iphone_tip。明确要 iPhone App 源码工程时追加 iphone_project=true，交付 iphone_project_file 并说明 iphone_build_tip。要微信、QQ 转发压缩包时传 chat_zip=true，返回 share_file 的 ZIP 和解压导入方法。只制作，不发送或上传。请提醒游戏含音乐。",
        "inputSchema":{"type":"object","required":["audio"],"additionalProperties":false,"properties":{
            "audio":{"type":"string","minLength":1,"description":"工作目录中的音乐文件"},
            "title":{"type":["string","null"]},"artist":{"type":["string","null"]},
            "clip_start":{"type":["number","null"],"description":"25 秒片段起点，单位为秒"},
            "iphone_project":{"type":"boolean","default":false,"description":"额外生成自带此游戏的 iPhone Xcode 工程 ZIP，未编译、未签名。无需在线托管。"},
            "chat_zip":{"type":"boolean","default":false,"description":"额外导出适合微信、QQ 手动转发的 ZIP，返回 share_file。不会开启网络服务。"},
            "cache":{"type":"boolean","default":true}}},
        "outputSchema":{"type":"object","additionalProperties":true}
    })];
    if share {
        let modes = if remote {
            vec!["lan", "private", "remote"]
        } else {
            vec!["lan"]
        };
        tools.push(json!({"name":"share_game",
            "description":"只在用户明确要求并确认有权传播音频时调用。只能分享本次会话生成的游戏，接收者能保留音乐。lan 是局域网，private 和 remote 经过第三方公网隧道。一次只能开一场。",
            "inputSchema":{"type":"object","required":["game"],"additionalProperties":false,"properties":{
                "game":{"type":"string"},"mode":{"type":"string","enum":modes,"default":"lan"},
                "minutes":{"type":"integer","minimum":1,"maximum":120,"default":10},
                "email":{"type":["string","null"]}}},
            "outputSchema":{"type":"object","additionalProperties":true}
        }));
        tools.push(
            json!({"name":"stop_share","description":"关闭当前分享并删除临时二维码页面。",
            "inputSchema":{"type":"object","properties":{},"additionalProperties":false},
            "outputSchema":{"type":"object","additionalProperties":true}}),
        );
    }
    json!({"tools":tools})
}
// Reject alternate roots before the OS sees a path (including UNC paths on Windows).
// Canonical paths are checked again to catch symlinks inside the workspace.
fn allowed_path(root: &Path, path: &Path) -> bool {
    let relative = path.strip_prefix(root).unwrap_or(path);
    !relative.as_os_str().is_empty()
        && relative
            .components()
            .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}

fn stamp(path: &Path) -> Result<(u64, SystemTime)> {
    let data = path.metadata()?;
    Ok((data.len(), data.modified()?))
}
struct Server {
    root: PathBuf,
    share: bool,
    remote: bool,
    games: HashMap<PathBuf, (u64, SystemTime)>,
    session: Option<Session>,
}
impl Server {
    fn call(&mut self, name: &str, args: Value) -> Result<Value> {
        match name {
            "generate_game" => {
                let request: Request = serde_json::from_value(args)?;
                ensure!(
                    allowed_path(&self.root, &request.audio),
                    "请传入相对工作目录的音频路径。"
                );
                let exported = game::generate(&self.root, request)?;
                if self.share {
                    self.games
                        .insert(exported.game.clone(), stamp(&exported.game)?);
                }
                Ok(serde_json::to_value(exported)?)
            }
            "share_game" if self.share => {
                let mut options: Options = serde_json::from_value(args)?;
                ensure!(
                    options.mode == Mode::Lan || self.remote,
                    "当前服务仅允许局域网分享。"
                );
                ensure!(
                    allowed_path(&self.root, &options.game),
                    "只能分享当前工作区的游戏。"
                );
                let file = dunce::canonicalize(self.root.join(&options.game))?;
                ensure!(
                    self.games.contains_key(&file) && self.games[&file] == stamp(&file)?,
                    "只能分享本次会话内生成且未经更改的游戏。"
                );
                ensure!(
                    self.session.as_ref().is_none_or(Session::closed),
                    "请先用 stop_share 停止当前分享。"
                );
                options.game = file;
                let active = Session::start(&self.root, options, None, false)?;
                let msg = active.summary();
                self.session = Some(active);
                Ok(msg)
            }
            "stop_share" if self.share => {
                self.session.take();
                Ok(json!({"sharing":"已关闭"}))
            }
            _ => bail!("未知工具，或未启用该功能。"),
        }
    }
    fn handle(&mut self, req: Value) -> Option<Value> {
        let id = req.get("id").cloned()?;
        let params = &req["params"];
        let error = |code: i64, message: &str| json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}});
        if req["jsonrpc"] != "2.0" {
            return Some(error(-32600, "Invalid Request"));
        }
        let result = match req["method"].as_str()? {
            "initialize" => {
                let asked = params["protocolVersion"].as_str().unwrap_or("");
                json!({
                    "protocolVersion":if PROTOCOLS.contains(&asked){asked}else{PROTOCOLS[0]},
                    "serverInfo":{"name":"rhythm-market","version":game::VERSION},
                    "capabilities":{"tools":{"listChanged":false}},
                    "instructions":"使用用户提供的工作目录内音频创建节奏股市离线游戏。未经明确授权，不得开启分享。"
                })
            }
            "ping" => json!({}),
            "tools/list" => tools(self.share, self.remote),
            "tools/call" => {
                let Some(name) = params["name"].as_str() else {
                    return Some(error(-32602, "Missing tool name"));
                };
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                match self.call(name, args) {
                    Ok(data) => {
                        json!({"content":[{"type":"text","text":data.to_string()}],"structuredContent":data,"isError":false})
                    }
                    Err(e) => {
                        json!({"content":[{"type":"text","text":format!("{e:#}")}],"isError":true})
                    }
                }
            }
            _ => return Some(error(-32601, "Method not found")),
        };
        Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }
}
pub fn serve(root: &Path, enable_sharing: bool, remote: bool) -> Result<()> {
    let root = dunce::canonicalize(root)?;
    ensure!(root.is_dir(), "工作目录不存在。");
    let mut server = Server {
        root,
        share: enable_sharing || remote,
        remote,
        games: HashMap::new(),
        session: None,
    };
    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    let mut record = Vec::new();
    loop {
        record.clear();
        if (&mut stdin)
            .take(LIMIT as u64 + 1)
            .read_until(b'\n', &mut record)?
            == 0
        {
            break;
        }
        ensure!(record.len() <= LIMIT, "单次工具请求过长，请只提供文件名。");
        if record.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let response = match serde_json::from_slice::<Value>(&record) {
            Ok(request) => server.handle(request),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(message) = response {
            serde_json::to_writer(&mut stdout, &message)?;
            writeln!(stdout)?;
            stdout.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tools_are_opt_in() {
        let defaults = tools(false, false);
        assert_eq!(defaults["tools"].as_array().unwrap().len(), 1);
        assert_eq!(defaults["tools"][0]["name"], "generate_game");
        let lan = tools(true, false);
        assert_eq!(
            lan["tools"][1]["inputSchema"]["properties"]["mode"]["enum"],
            json!(["lan"])
        );
        assert_eq!(lan["tools"][2]["name"], "stop_share");
    }
    #[test]
    fn local_paths() {
        let dir = tempfile::tempdir().unwrap();
        assert!(allowed_path(dir.path(), Path::new("demo.wav")));
        assert!(allowed_path(dir.path(), &dir.path().join("demo.wav")));
        assert!(!allowed_path(dir.path(), Path::new("../song.wav")));
        assert!(!allowed_path(
            dir.path(),
            &dir.path().parent().unwrap().join("secret.wav")
        ));
    }
}

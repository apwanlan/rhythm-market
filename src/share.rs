//! A temporary, single-game HTTP listener. Remote tunnels always require explicit
//! opt-in. Never fall back to a public tunnel after a private session fails.
use crate::game::safe_dir;
use anyhow::{bail, ensure, Context, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use qrcode::{Color, EcLevel, QrCode};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

fn ten() -> u32 {
    10
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Lan,
    Private,
    Remote,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub game: PathBuf,
    #[serde(default)]
    pub mode: Mode,
    #[serde(default = "ten")]
    pub minutes: u32,
    pub email: Option<String>,
}
fn local_ip(ip: Option<Ipv4Addr>) -> Result<Ipv4Addr> {
    let address = match ip {
        Some(v) => v,
        None => {
            let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
            socket
                .connect(("192.0.2.1", 9))
                .context("请连接可信 Wi-Fi 或用 --ip 指定本机局域网地址。")?;
            match socket.local_addr()? {
                SocketAddr::V4(addr) => *addr.ip(),
                _ => bail!("找不到局域网 IPv4 地址。"),
            }
        }
    };
    ensure!(
        address.is_private() || address.is_loopback(),
        "请指定本机私有局域网地址。"
    );
    Ok(address)
}
fn random(n: usize) -> Result<Vec<u8>> {
    let mut data = vec![0; n];
    getrandom::fill(&mut data).map_err(|_| anyhow::anyhow!("系统随机数不可用，已取消分享。"))?;
    Ok(data)
}
fn qr_svg(url: &str) -> Result<String> {
    use std::fmt::Write;
    let code = QrCode::with_error_correction_level(url.as_bytes(), EcLevel::M)?;
    let n = code.width();
    let size = n + 8;
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" shape-rendering="crispEdges"><rect width="100%" height="100%" fill="#fff"/><path d=""##
    );
    for y in 0..n {
        for x in 0..n {
            if code[(x, y)] == Color::Dark {
                write!(out, "M{} {}h1v1h-1z", x + 4, y + 4)?
            }
        }
    }
    out.push_str(r##"" fill="#000"/></svg>"##);
    Ok(out)
}
fn card(url: &str, mode: Mode, minutes: u32) -> Result<String> {
    let (title, info) = match mode {
        Mode::Lan => ("局域网扫码", "请连接可相互访问的同一局域网。"),
        Mode::Private => ("邮箱验证分享", "仅指定邮箱验证通过后可访问。"),
        Mode::Remote => ("临时链接分享", "任何拿到链接的人都能打开，请勿公开转发。"),
    };
    Ok(include_str!("../assets/share.html")
        .replace("{label}", title)
        .replace("{info}", info)
        .replace("{minutes}", &minutes.to_string())
        .replace("{url}", url)
        .replace("{qr}", &qr_svg(url)?))
}

struct Tunnel(Child);
impl Drop for Tunnel {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn valid_mail(s: &str) -> bool {
    let Some((user, domain)) = s.split_once('@') else {
        return false;
    };
    !user.is_empty()
        && user
            .bytes()
            .all(|v| v.is_ascii_alphanumeric() || b"._+-".contains(&v))
        && domain
            .split('.')
            .all(|s| !s.is_empty() && s.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'-'))
        && domain
            .rsplit_once('.')
            .is_some_and(|(_, tld)| tld.len() >= 2 && tld.bytes().all(|v| v.is_ascii_alphabetic()))
}
fn cloud_version(s: &str) -> bool {
    s.split_whitespace().any(|v| {
        let nums = v
            .split('.')
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>();
        nums.is_ok_and(|n| n.len() == 3 && n.as_slice() >= [2026, 9, 2].as_slice())
    })
}
fn read_host(stream: impl Read + Send + 'static, tx: mpsc::Sender<String>) {
    thread::spawn(move || {
        for line in BufReader::new(stream).lines().map_while(Result::ok) {
            for rest in line.match_indices("https://").map(|(i, _)| &line[i + 8..]) {
                if let Some((name, after)) = rest.split_once(".trycloudflare.com") {
                    if !name.is_empty()
                        && name
                            .bytes()
                            .all(|v| v.is_ascii_lowercase() || v.is_ascii_digit() || v == b'-')
                        && after
                            .chars()
                            .next()
                            .is_none_or(|v| v.is_whitespace() || matches!(v, '/' | '|' | '\x1b'))
                    {
                        let _ = tx.send(format!("https://{name}.trycloudflare.com"));
                    }
                }
            }
        }
    });
}
fn tunnel(port: u16, email: Option<&str>) -> Result<(Tunnel, String)> {
    let mut command = Command::new("cloudflared");
    command.args(["tunnel", "--url", &format!("http://127.0.0.1:{port}")]);
    if let Some(mail) = email {
        ensure!(valid_mail(mail), "私密分享请指定一个完整、有效的邮箱。");
        let version = Command::new("cloudflared")
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .context("请先安装 cloudflared。")?;
        let output = String::from_utf8_lossy(&version.stdout).to_string()
            + &String::from_utf8_lossy(&version.stderr);
        ensure!(
            version.status.success() && cloud_version(&output),
            "邮箱验证需要 cloudflared 2026.9.2 或更高版本，已取消分享。"
        );
        command.args(["--allowed-mail", mail]);
    }
    let mut tunnel = Tunnel(
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("异地分享必须单独安装 cloudflared，普通生成与局域网分享无需安装。")?,
    );
    let (tx, rx) = mpsc::channel();
    read_host(tunnel.0.stdout.take().unwrap(), tx.clone());
    read_host(tunnel.0.stderr.take().unwrap(), tx);
    let address = rx
        .recv_timeout(Duration::from_secs(35))
        .context("临时隧道未就绪，已停止。不会回退到公开分享。")?;
    ensure!(tunnel.0.try_wait()?.is_none(), "临时隧道已停止。");
    Ok((tunnel, address))
}

fn respond(mut socket: TcpStream, endpoint: &str, body: &[u8]) -> std::io::Result<()> {
    socket.set_read_timeout(Some(Duration::from_secs(5)))?;
    socket.set_write_timeout(Some(Duration::from_secs(20)))?;
    let mut header = Vec::with_capacity(1024);
    let mut buf = [0; 2048];
    while header.len() < 16384 {
        let n = socket.read(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        header.extend_from_slice(&buf[..n]);
        if header.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    let line = std::str::from_utf8(&header)
        .unwrap_or("")
        .lines()
        .next()
        .unwrap_or("");
    let mut words = line.split_ascii_whitespace();
    let method = words.next().unwrap_or("");
    if words.next() != Some(endpoint) || !matches!(method, "GET" | "HEAD") {
        return socket.write_all(
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
    }
    write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store, private\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nX-Frame-Options: DENY\r\nConnection: close\r\n\r\n",body.len())?;
    if method == "GET" {
        socket.write_all(body)?
    }
    Ok(())
}
pub struct Session {
    pub page: PathBuf,
    url: String,
    mode: Mode,
    until: Instant,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}
impl Session {
    /// A manual LAN selection may live in Downloads. Agent exports and any
    /// explicitly authorized tunnel must always live under root/out.
    pub fn start(root: &Path, opts: Options, ip: Option<Ipv4Addr>, picked: bool) -> Result<Self> {
        let root = dunce::canonicalize(root)?;
        let path = dunce::canonicalize(root.join(opts.game))?;
        let mode = opts.mode;
        let folder = if picked && mode == Mode::Lan {
            root.clone()
        } else {
            safe_dir(&root, "out")?
        };
        ensure!(
            path.parent() == Some(folder.as_path())
                && path.is_file()
                && path
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("html")),
            "请选择当前工作区内的游戏。"
        );
        ensure!(
            (1..=120).contains(&opts.minutes),
            "分享时长须为 1 至 120 分钟。"
        );
        ensure!(
            (mode == Mode::Private) == opts.email.is_some(),
            "只有 private 模式可以指定邮箱，并且必须指定邮箱。"
        );
        ensure!(path.metadata()?.len() <= 48 * 1024 * 1024, "文件尺寸过大。");
        let content = fs::read_to_string(&path)?;
        ensure!(
            ["id=\"gameConfig\"", "id=\"trackFull\"", "id=\"consent\""]
                .iter()
                .all(|v| content.contains(v)),
            "请选择本插件生成的游戏。"
        );
        let body = Arc::new(content.into_bytes());
        let endpoint = format!("/play/{}", URL_SAFE_NO_PAD.encode(random(24)?));
        let addr = if mode == Mode::Lan {
            local_ip(ip)?
        } else {
            Ipv4Addr::LOCALHOST
        };
        let listener =
            TcpListener::bind((addr, 0)).context("分享端口打开失败，请检查本机网络地址。")?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let (mut child, origin) = if mode == Mode::Lan {
            (None, format!("http://{addr}:{port}"))
        } else {
            let (proc, url) = tunnel(port, opts.email.as_deref())?;
            (Some(proc), url)
        };
        let url = origin + &endpoint;
        let page = safe_dir(&root, ".rhythm-sessions")?
            .join(format!("扫码-{}.html", URL_SAFE_NO_PAD.encode(random(9)?)));
        let html = card(&url, mode, opts.minutes)?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&page)?;
        if let Err(e) = file.write_all(html.as_bytes()) {
            drop(file);
            let _ = fs::remove_file(&page);
            return Err(e.into());
        }
        drop(file);
        let copy = page.clone();
        let until = Instant::now() + Duration::from_secs(u64::from(opts.minutes) * 60);
        let stop = Arc::new(AtomicBool::new(false));
        let done = stop.clone();
        let thread = thread::spawn(move || {
            while !done.load(Ordering::Acquire) && Instant::now() < until {
                if child
                    .as_mut()
                    .is_some_and(|p| !matches!(p.0.try_wait(), Ok(None)))
                {
                    break;
                }
                match listener.accept() {
                    Ok((stream, _)) => {
                        if Arc::strong_count(&body) > 24 {
                            continue;
                        }
                        let data = body.clone();
                        let target = endpoint.clone();
                        let ended = done.clone();
                        thread::spawn(move || {
                            if !ended.load(Ordering::Acquire) {
                                let _ = respond(stream, &target, &data);
                            }
                        });
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(35))
                    }
                    Err(_) => break,
                }
            }
            drop(listener);
            drop(child);
            let _ = fs::remove_file(copy);
            done.store(true, Ordering::Release);
        });
        Ok(Self {
            page,
            url,
            mode,
            until,
            stop,
            thread: Some(thread),
        })
    }
    pub fn closed(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }
    pub fn summary(&self) -> Value {
        json!({"mode":self.mode.as_str(),"url":self.url,"qr_page":self.page,
            "remaining_seconds":self.until.saturating_duration_since(Instant::now()).as_secs_f64().round() as u64,
            "notice":"保持服务端运行。链接停止后，已经收到的内容仍可能被保存。"})
    }
}
impl Mode {
    fn as_str(self) -> &'static str {
        match self {
            Mode::Lan => "lan",
            Mode::Private => "private",
            Mode::Remote => "remote",
        }
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_public_addresses() {
        assert!(local_ip(Some(Ipv4Addr::UNSPECIFIED)).is_err());
        assert!(local_ip(Some("198.51.100.2".parse().unwrap())).is_err());
        assert!(local_ip(Some(Ipv4Addr::LOCALHOST)).is_ok());
    }
    #[test]
    fn remote_guards() {
        assert!(!valid_mail("invalid"));
        assert!(valid_mail("test@example.com"));
        assert!(cloud_version("cloudflared version 2026.9.2 (release)"));
        assert!(!cloud_version("cloudflared version 2026.9.1"));
    }
}

#[cfg(test)]
mod local_tests {
    use super::*;
    #[test]
    fn only_selected_game_and_cleanup() {
        let dir = tempfile::tempdir().unwrap();
        let game = dir.path().join("下载.html");
        let data = r#"<b id="gameConfig"></b><b id="trackFull"></b><b id="consent"></b>"#;
        fs::write(&game, data).unwrap();
        let opts = || Options {
            game: game.clone(),
            mode: Mode::Lan,
            minutes: 1,
            email: None,
        };
        assert!(Session::start(dir.path(), opts(), Some(Ipv4Addr::LOCALHOST), false).is_err());
        let session = Session::start(dir.path(), opts(), Some(Ipv4Addr::LOCALHOST), true).unwrap();
        let (host, path) = session
            .url
            .strip_prefix("http://")
            .unwrap()
            .split_once('/')
            .unwrap();
        let request = |method: &str, route: &str| {
            let mut sock = TcpStream::connect(host).unwrap();
            sock.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            write!(sock, "{method} /{route} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
            let mut result = String::new();
            sock.read_to_string(&mut result).unwrap();
            result
        };
        assert!(request("GET", path).ends_with(data));
        assert!(!request("HEAD", path).contains(data));
        assert!(request("GET", "").starts_with("HTTP/1.1 404"));
        let page = session.page.clone();
        assert!(fs::read_to_string(&page).unwrap().contains("<svg"));
        drop(session);
        assert!(!page.exists() && game.exists());
    }
}

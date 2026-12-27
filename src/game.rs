//! Same chart format, rendering template and lead-in for CLI and MCP exports.
use crate::analysis::{self, Chart, MAX_SECONDS};
use anyhow::{bail, ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
// iPhone playback fixes change the player only, not the analysis cache.
const PLAYER_VERSION: &str = VERSION;
const LEAD: f64 = 2.5;
const CLIP: f64 = 25.0;
const ANALYZER: &str = "rm-0.1.0-1";
fn yes() -> bool {
    true
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub audio: PathBuf,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub clip_start: Option<f64>,
    #[serde(default = "yes")]
    pub cache: bool,
    #[serde(default)]
    pub chat_zip: bool,
    #[serde(default)]
    pub iphone_project: bool,
}
#[derive(Serialize)]
pub struct Report {
    pub game: PathBuf,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<crate::packet::Attachment>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub iphone: Option<crate::iphone::Project>,
    title: String,
    artist: String,
    seconds: f64,
    estimated_bpm: Option<f64>,
    points: usize,
    scored_tiles: usize,
    manual_tiles: usize,
    max_score: usize,
    clip_start: Option<f64>,
    cached: bool,
    bytes: usize,
    sharing: &'static str,
    iphone_tip: &'static str,
    notice: &'static str,
}

pub fn safe_dir(root: &Path, name: &str) -> Result<PathBuf> {
    let dir = root.join(name);
    match fs::create_dir(&dir) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(e.into()),
        _ => (),
    }
    ensure!(
        dir.is_dir() && !dir.is_symlink() && dunce::canonicalize(&dir)? == dir,
        "输出文件夹不能指向工作目录以外。"
    );
    Ok(dir)
}
fn demuxer(path: &Path) -> Result<&'static str> {
    Ok(
        match path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "mp3" => "mp3",
            "wav" => "wav",
            "flac" => "flac",
            "m4a" => "mov",
            "aac" => "aac",
            "ogg" | "opus" => "ogg",
            "aif" | "aiff" => "aiff",
            "webm" => "matroska",
            _ => {
                bail!("请传入音频文件，支持 MP3、WAV、M4A、AAC、FLAC、Ogg、Opus、AIF、AIFF、WebM。")
            }
        },
    )
}
pub(crate) fn ffmpeg() -> PathBuf {
    let name = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    if let Some(path) = std::env::var_os("RHYTHM_FFMPEG") {
        return path.into();
    }
    if let Ok(exe) = std::env::current_exe() {
        let next = exe.with_file_name("tools").join(name);
        if next.is_file() {
            return next;
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let file = dir.join(name);
            if dir.is_absolute() && file.is_file() {
                return file;
            }
        }
    }
    name.into()
}
enum Export {
    Decode,
    Full,
    Clip(f64),
}
fn transcode(src: &Path, dest: &Path, mode: Export) -> Result<()> {
    let mut cmd = Command::new(ffmpeg());
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-n",
        "-protocol_whitelist",
        "file,pipe",
        "-f",
        demuxer(src)?,
        "-i",
    ])
    .arg(src)
    .args([
        "-vn",
        "-sn",
        "-dn",
        "-map_metadata",
        "-1",
        "-map_chapters",
        "-1",
        "-ac",
        "2",
    ]);
    if matches!(mode, Export::Decode) {
        cmd.args([
            "-map",
            "0:a:0",
            "-t",
            &(MAX_SECONDS + 1).to_string(),
            "-ar",
            &analysis::RATE.to_string(),
            "-f",
            "f32le",
        ]);
    } else {
        let trim = if let Export::Clip(t) = mode {
            format!(",atrim=start={t}:duration=25,asetpts=N/SR/TB")
        } else {
            String::new()
        };
        let fmt = "aformat=sample_fmts=fltp:sample_rates=44100:channel_layouts=stereo";
        let graph=format!("[0:a:0]asetpts=N/SR/TB{trim},{fmt}[music];anullsrc=channel_layout=stereo:sample_rate=44100:duration={LEAD},aformat=sample_fmts=fltp[silence];[silence][music]concat=n=2:v=0:a=1[game]");
        cmd.args([
            "-filter_complex",
            &graph,
            "-map",
            "[game]",
            "-t",
            &(MAX_SECONDS as f64 + LEAD).to_string(),
            "-ar",
            "44100",
            "-c:a",
            "libmp3lame",
            "-b:a",
            "160k",
            "-write_xing",
            "1",
            "-id3v2_version",
            "0",
            "-write_id3v1",
            "0",
        ]);
    }
    let log = dest.with_extension("log");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .arg(dest)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(File::create(&log)?)
        .spawn()
        .context(
            "无法启动 FFmpeg。请安装带 libmp3lame 的 FFmpeg，或把它放在程序旁的 tools 文件夹。",
        )?;
    let start = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        if start.elapsed() > Duration::from_secs(180) {
            let _ = child.kill();
            let _ = child.wait();
            bail!("音频处理超时，请确认原文件能播放。")
        }
        std::thread::sleep(Duration::from_millis(15));
    };
    if !status.success() || !dest.is_file() || dest.metadata()?.len() == 0 {
        let mut message = Vec::new();
        File::open(log)?.take(4096).read_to_end(&mut message)?;
        if String::from_utf8_lossy(&message).contains("libmp3lame") {
            bail!("FFmpeg 缺少 libmp3lame 编码器。")
        }
        bail!("无法读取音频，请检查文件是否损坏、受保护或与扩展名不符。")
    }
    Ok(())
}
fn analyze(src: &Path, tmp: &Path, root: &Path, cache: bool) -> Result<(Chart, bool)> {
    let cached = if cache {
        let mut digest = Sha256::new();
        digest.update(ANALYZER);
        let mut f = File::open(src)?;
        let mut buf = vec![0; 131072];
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            digest.update(&buf[..n]);
        }
        let path = safe_dir(root, ".rhythm-cache")?.join(format!("{:x}.json", digest.finalize()));
        if !path.is_symlink() && path.is_file() && path.metadata()?.len() < 3_000_000 {
            if let Ok(chart) = serde_json::from_slice::<Chart>(&fs::read(&path)?) {
                if chart.valid() {
                    return Ok((chart, true));
                }
            }
        }
        Some(path)
    } else {
        None
    };
    let raw = tmp.join("audio.pcm");
    transcode(src, &raw, Export::Decode)?;
    let data = analysis::analyze(&fs::read(raw)?)?;
    if let Some(key) = cached {
        let mut buf = tempfile::NamedTempFile::new_in(key.parent().unwrap())?;
        serde_json::to_writer(&mut buf, &data)?;
        buf.persist(key)?;
    }
    Ok((data, false))
}
fn preview(chart: &Chart, specified: Option<f64>) -> Result<(Option<f64>, f64)> {
    let events: Vec<_> = chart
        .notes
        .windows(2)
        .filter(|w| w[1].1 != w[0].1)
        .map(|w| w[1].0 as f64 / 100.)
        .collect();
    ensure!(
        !events.is_empty(),
        "没有可计分的音高变化，请换一首旋律较清晰的音乐。"
    );
    let start = if let Some(s) = specified {
        let t = format!("{s:.2}").parse::<f64>()?;
        ensure!(
            t >= 0. && t <= chart.duration - CLIP,
            "片段起点超出范围，请预留完整的 25 秒。"
        );
        Some(t)
    } else if chart.duration >= CLIP + 1. {
        let mut best = (0, 0.);
        for k in 0..=((chart.duration - CLIP + 0.00099) * 2.) as usize {
            let t = k as f64 * 0.5;
            let count =
                events.partition_point(|&v| v < t + CLIP) - events.partition_point(|&v| v < t);
            if count > best.0 {
                best = (count, t)
            }
        }
        Some(best.1)
    } else {
        None
    };
    let lo = start.unwrap_or(0.);
    let end = start.map(|v| v + CLIP).unwrap_or(chart.duration);
    let hits = &events[events.partition_point(|&v| v < lo)..events.partition_point(|&v| v < end)];
    ensure!(!hits.is_empty(), "这个片段没有音高变化，请调整片段起点。");
    let mut densest = (0, 0.);
    for (i, &t) in hits.iter().enumerate() {
        let count = hits.partition_point(|&v| v < t + 2.8) - i;
        if count > densest.0 {
            densest = (count, t)
        }
    }
    Ok((start, densest.1))
}
fn clean(text: &str, limit: usize) -> String {
    let mut s = String::new();
    let mut last = false;
    for c in text.chars() {
        if matches!(c,'\u{0}'..='\u{1f}'|'\u{7f}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}') {
            if !last {
                s.push(' ')
            }
            last = true;
        } else {
            s.push(c);
            last = false
        }
    }
    s.trim().chars().take(limit).collect()
}
fn tags(src: &Path, req: &Request) -> (String, String) {
    let stem = src.file_stem().unwrap_or_default().to_string_lossy();
    let name = stem.trim();
    let (who, what) = name.split_once(" - ").unwrap_or(("", name));
    let mut title = clean(
        req.title
            .as_deref()
            .filter(|v| !v.is_empty())
            .unwrap_or(if what.is_empty() { name } else { what }),
        100,
    );
    if title.is_empty() {
        title = "未命名曲目".into()
    }
    (title, clean(req.artist.as_deref().unwrap_or(who), 60))
}
fn escape(x: &str) -> String {
    x.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}
fn as_script(s: &impl Serialize) -> Result<String> {
    use std::fmt::Write;
    let mut text = String::new();
    for c in serde_json::to_string(s)?.chars() {
        if c.is_ascii() && !matches!(c, '<' | '>' | '&' | '\u{7f}') {
            text.push(c)
        } else {
            for code in c.encode_utf16(&mut [0; 2]) {
                write!(text, "\\u{code:04x}")?
            }
        }
    }
    Ok(text)
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Config<'a> {
    title: &'a str,
    artist: &'a str,
    duration: f64,
    lead: f64,
    clip_start: Option<f64>,
    preview: f64,
    version: &'a str,
}
fn render(data: &Chart, cfg: &Config, full: &Path, clip: Option<&Path>) -> Result<String> {
    let scripts = [
        include_str!("../assets/engine.js"),
        include_str!("../assets/market.js"),
        include_str!("../assets/scene.js"),
        include_str!("../assets/verdict.js"),
        include_str!("../assets/finale.js"),
        include_str!("../assets/local-music.js"),
        include_str!("../assets/play.js"),
    ]
    .map(|v| format!("<script>\n{v}\n</script>"))
    .join("\n");
    let css = include_str!("../assets/style.css").replace(
        "__COVER__",
        &format!(
            "data:image/png;base64,{}",
            STANDARD.encode(include_bytes!("../assets/splash.png"))
        ),
    );
    let markup = include_str!("../assets/index.html").replace(
        "market.svg",
        &format!(
            "data:image/svg+xml;base64,{}",
            STANDARD.encode(include_bytes!("../assets/market.svg"))
        ),
    );
    // Scan the template only once. Neither user metadata nor injected scripts
    // are interpreted as tokens, even if a title literally contains __FULL__.
    let mut out = String::new();
    let mut tail = markup.as_str();
    while let Some((prefix, rest)) = tail.split_once("__") {
        out.push_str(prefix);
        let (name, more) = rest.split_once("__").context("游戏模板缺少标记。")?;
        match name {
            "CSS" => out.push_str(&css),
            "NAME" => out.push_str(&escape(cfg.title)),
            "ARTIST" => out.push_str(&escape(cfg.artist)),
            "LICENSE" => out.push_str(&escape(include_str!("../assets/engine-license.txt"))),
            "NOTES" => out.push_str(&as_script(&data.notes)?),
            "BEATS" => out.push_str(&as_script(&data.beats)?),
            "CONFIG" => out.push_str(&as_script(cfg)?),
            "SCRIPTS" => out.push_str(&scripts),
            "FULL" => STANDARD.encode_string(fs::read(full)?, &mut out),
            "CLIP" => {
                if let Some(file) = clip {
                    STANDARD.encode_string(fs::read(file)?, &mut out)
                }
            }
            _ => bail!("游戏模板含未知标记 {name}。"),
        }
        tail = more;
    }
    out.push_str(tail);
    Ok(out)
}
fn save(dir: &Path, title: &str, doc: &str) -> Result<PathBuf> {
    let clean = title.replace(['<', '>', ':', '"', '/', '\\', '|', '?', '*'], "_");
    let slug: String = clean.trim_matches([' ', '.']).chars().take(44).collect();
    let slug = if slug.is_empty() { "音游" } else { &slug };
    for i in 1..10000 {
        let extra = if i == 1 {
            String::new()
        } else {
            format!("-{i}")
        };
        let file = dir.join(format!("节奏股市-{slug}{extra}.html"));
        match OpenOptions::new().write(true).create_new(true).open(&file) {
            Ok(mut output) => {
                if let Err(e) = output
                    .write_all(doc.as_bytes())
                    .and_then(|_| output.flush())
                {
                    drop(output);
                    let _ = fs::remove_file(file);
                    return Err(e.into());
                }
                return Ok(file);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    bail!("同名游戏过多，请清理输出文件夹。")
}
pub fn generate(root: &Path, req: Request) -> Result<Report> {
    let root = dunce::canonicalize(root).context("找不到工作目录。")?;
    let src = dunce::canonicalize(root.join(&req.audio)).context("找不到工作目录中的音频文件。")?;
    ensure!(
        src.starts_with(&root) && src.is_file(),
        "只能读取指定工作目录内的音乐。"
    );
    demuxer(&src)?;
    let original = src.metadata()?;
    ensure!(
        original.len() <= 512 * 1024 * 1024,
        "文件过大，请使用不超过 512 MiB 的本地音频。"
    );
    let (title, artist) = tags(&src, &req);
    let tmp = tempfile::Builder::new()
        .prefix("rhythm-market-")
        .tempdir()?;
    let (chart, cached) = analyze(&src, tmp.path(), &root, req.cache)?;
    let (clip_start, preview) = preview(&chart, req.clip_start)?;
    let cfg = Config {
        title: &title,
        artist: &artist,
        duration: chart.duration,
        lead: LEAD,
        clip_start,
        preview,
        version: PLAYER_VERSION,
    };
    let full = tmp.path().join("full.mp3");
    transcode(&src, &full, Export::Full)?;
    let sample = if let Some(t) = clip_start {
        let clip = tmp.path().join("clip.mp3");
        transcode(&src, &clip, Export::Clip(t))?;
        Some(clip)
    } else {
        None
    };
    let now = src.metadata()?;
    ensure!(
        original.len() == now.len() && original.modified()? == now.modified()?,
        "处理期间源文件被更改，请重试。"
    );
    let doc = render(&chart, &cfg, &full, sample.as_deref())?;
    let game = save(&safe_dir(&root, "out")?, &title, &doc)?;
    let attachment = if req.chat_zip {
        Some(
            crate::packet::export(&game, &title, &doc)
                .with_context(|| format!("游戏已保存在 {}，但 ZIP 导出失败。", game.display()))?,
        )
    } else {
        None
    };
    let iphone = if req.iphone_project {
        Some(crate::iphone::export(&game, &doc).with_context(|| {
            format!("游戏已保存在 {}，但 iPhone 工程导出失败。", game.display())
        })?)
    } else {
        None
    };
    let mut keys = chart.notes.iter().map(|x| x.1);
    let span = keys.clone().max().unwrap() - keys.by_ref().min().unwrap();
    let steps = chart.notes.windows(2).map(|w| (w[0].1 - w[1].1).abs());
    let scored_tiles = steps.clone().filter(|&x| x > 0).count();
    let manual_tiles = steps.filter(|&x| 10 * x > span).count();
    Ok(Report {
        game,
        attachment,
        iphone,
        title,
        artist,
        seconds: (chart.duration * 1000.).round_ties_even() / 1000.,
        estimated_bpm: chart.bpm,
        points: chart.notes.len(),
        scored_tiles,
        manual_tiles,
        max_score: 2 * scored_tiles - scored_tiles.min(5),
        clip_start,
        cached,
        bytes: doc.len(),
        sharing: "未开启",
        iphone_tip: "把 game 指向的 HTML 存到“我的 iPhone”，在能离线运行 JavaScript 和音频的本地 HTML 查看器里导入。ZIP 请先解压再导入 PLAY.html。无需开电脑或连网。",
        notice: "离线文件内含音乐，请在转发前确认已获相应授权。",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_boundaries() {
        let mut c = Chart {
            notes: vec![(0, 60), (200, 62), (300, 64)],
            beats: vec![],
            bpm: None,
            duration: 30.,
        };
        assert_eq!(preview(&c, None).unwrap(), (Some(0.), 2.));
        assert!(preview(&c, Some(5.1)).is_err());
        assert!(preview(&c, Some(4.)).is_err());
        c.duration = 8.;
        assert_eq!(preview(&c, None).unwrap(), (None, 2.));
    }
    #[test]
    fn script_escaping_and_utf16() {
        let text = "星🌟 <b></script> & __FULL__";
        let output = as_script(&text).unwrap();
        assert!(output.is_ascii() && !output.contains('<'));
        assert_eq!(serde_json::from_str::<String>(&output).unwrap(), text);
    }
    #[test]
    fn never_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let a = save(dir.path(), "a/b", "first").unwrap();
        let b = save(dir.path(), "a/b", "again").unwrap();
        assert_ne!(a, b);
        assert_eq!(fs::read_to_string(&a).unwrap(), "first");
        assert_eq!(a.parent(), Some(dir.path()));
    }
    #[test]
    fn directory_outside_workspace_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        assert!(safe_dir(dir.path(), "..").is_err());
    }
}

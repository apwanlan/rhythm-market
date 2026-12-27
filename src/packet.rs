//! The attachment is built from the in-memory game and a static, UTF-8 guide.
//! Never walk a directory, include source files, contact a service, or send a message.
use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::{
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

#[derive(Debug, Serialize)]
pub struct Attachment {
    pub share_file: PathBuf,
    pub share_bytes: u64,
    pub send_tip: &'static str,
}

fn guide(title: &str) -> String {
    format!(
        "\u{feff}节奏股市  /  《{title}》\n离线游戏  ·  WanLan_AP\n\n{}",
        include_str!("../assets/packet-guide.txt")
    )
    .replace('\n', "\r\n")
}

pub fn export(game: &Path, title: &str, html: &str) -> Result<Attachment> {
    let readme = guide(title);
    let (share_file, share_bytes) = archive(
        game,
        "离线游戏",
        &[
            ("PLAY.html", html.as_bytes()),
            ("README.txt", readme.as_bytes()),
        ],
    )?;
    Ok(Attachment{
        share_file,share_bytes,
        send_tip:"将 share_file 的 ZIP 作为文件发给朋友。解压后用支持脚本和音频的浏览器或本地 HTML 查看器导入 PLAY.html。游戏含音乐，请确认有权转发。"
    })
}

/// Each caller supplies a fixed allowlist. Never enumerate neighbouring files.
pub(crate) fn archive(game: &Path, label: &str, files: &[(&str, &[u8])]) -> Result<(PathBuf, u64)> {
    let dir = game.parent().context("找不到游戏目录。")?;
    let name = game
        .file_stem()
        .and_then(|s| s.to_str())
        .context("游戏文件名无效。")?;
    let mut tmp = NamedTempFile::new_in(dir)?;
    {
        let mut zip = ZipWriter::new(tmp.as_file_mut());
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .unix_permissions(0o644);
        // Constant ASCII paths keep filenames legible with older ZIP clients.
        for &(file, data) in files {
            zip.start_file(file, options)?;
            zip.write_all(data)?;
        }
        zip.finish()?.flush()?;
    }
    let bytes = tmp.as_file().metadata()?.len();
    for i in 1..10000 {
        let suffix = if i == 1 {
            String::new()
        } else {
            format!("-{i}")
        };
        let target = dir.join(format!("{name}-{label}{suffix}.zip"));
        match tmp.persist_noclobber(&target) {
            Ok(_) => return Ok((target, bytes)),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => tmp = e.file,
            Err(e) => return Err(e.error.into()),
        }
    }
    bail!("重名压缩包过多，请清理输出目录。")
}

//! Local-only setup. Only explicit setup and desktop first use may fetch a pinned tool.
//! No music path or user-supplied URL reaches the downloader.
use crate::game;
use anyhow::{bail, ensure, Context, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, Read, Seek},
    path::Path,
    process::Command,
};
use tempfile::NamedTempFile;

#[derive(Deserialize)]
struct Pin {
    url: String,
    sha256: String,
    entry: String,
    binary_sha256: String,
    size: u64,
}
fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
fn pins() -> Result<BTreeMap<String, Pin>> {
    Ok(serde_json::from_str(include_str!("ffmpeg-pins.json"))?)
}
fn encoder(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    Command::new(path)
        .args(["-hide_banner", "-nostdin", "-encoders"])
        .output()
        .is_ok_and(|out| {
            out.status.success()
                && String::from_utf8_lossy(&out.stdout)
                    .split_whitespace()
                    .any(|x| x == "libmp3lame")
        })
}
pub fn doctor() -> Value {
    let path = game::ffmpeg();
    let ready = encoder(&path);
    json!({"ok":ready,"version":game::VERSION,"platform":platform(),"ffmpeg":path,
           "libmp3lame":ready,"network_required":false})
}

fn matches_digest(file: &mut File, expected: &str) -> Result<bool> {
    file.rewind()?;
    let mut h = Sha256::new();
    io::copy(file, &mut h)?;
    Ok(format!("{:x}", h.finalize()) == expected)
}
fn install(mut wheel: File, dir: &Path, pin: &Pin) -> Result<()> {
    ensure!(
        matches_digest(&mut wheel, &pin.sha256)?,
        "FFmpeg archive verification failed"
    );
    wheel.rewind()?;
    let mut archive = zip::ZipArchive::new(wheel)?;
    let item = archive.by_name(&pin.entry)?;
    ensure!(
        item.is_file() && item.size() == pin.size,
        "FFmpeg size mismatch"
    );
    let mut temp = NamedTempFile::new_in(dir)?;
    let count = io::copy(&mut item.take(pin.size + 1), &mut temp)?;
    ensure!(
        count == pin.size && matches_digest(temp.as_file_mut(), &pin.binary_sha256)?,
        "FFmpeg executable verification failed"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temp.as_file()
            .set_permissions(std::fs::Permissions::from_mode(0o755))?;
    }
    let dest = dir.join(if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    });
    temp.persist_noclobber(dest)?;
    Ok(())
}
pub fn prepare(offline: bool) -> Result<()> {
    let current = game::ffmpeg();
    if encoder(&current) {
        return Ok(());
    }
    if std::env::var_os("RHYTHM_FFMPEG").is_some() {
        bail!("RHYTHM_FFMPEG must point to a working FFmpeg with libmp3lame.");
    }
    ensure!(
        !offline,
        "Offline mode: provide FFmpeg with libmp3lame in PATH or tools/."
    );
    let all = pins()?;
    let pin = all
        .get(&platform())
        .context("No automatic FFmpeg package for this platform. Set RHYTHM_FFMPEG.")?;
    let exe = dunce::canonicalize(std::env::current_exe()?)?;
    let dir = game::safe_dir(exe.parent().context("No executable directory")?, "tools")?;
    let name = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    ensure!(
        !dir.join(name).try_exists()?,
        "The existing tools/{name} is unusable. Check it manually."
    );
    let tmp = tempfile::tempdir_in(&dir)?;
    let whl = tmp.path().join("tool.whl");
    let curl = if cfg!(windows) { "curl.exe" } else { "curl" };
    eprintln!(
        "Downloading pinned FFmpeg from PyPI for {}. No audio is sent.",
        platform()
    );
    let ok = Command::new(curl)
        .args([
            "-q",
            "--fail",
            "--show-error",
            "--silent",
            "--proto",
            "=https",
            "--connect-timeout",
            "20",
            "--max-time",
            "240",
            "--retry",
            "1",
            "--max-filesize",
            "50000000",
            "--output",
        ])
        .arg(&whl)
        .arg(&pin.url)
        .status()
        .context("Install curl or provide FFmpeg locally")?;
    ensure!(
        ok.success(),
        "FFmpeg download failed. Supply FFmpeg with libmp3lame in PATH or tools/."
    );
    install(File::open(whl)?, &dir, pin)?;
    ensure!(
        encoder(&game::ffmpeg()),
        "FFmpeg installed but not runnable. Check OS compatibility and permissions."
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pins_match_platforms_and_only_trusted_packages() {
        let all = pins().unwrap();
        assert_eq!(all.len(), 5);
        for pin in all.values() {
            assert!(pin
                .url
                .starts_with("https://files.pythonhosted.org/packages/"));
            assert!(
                pin.url.ends_with(".whl")
                    && pin.entry.starts_with("imageio_ffmpeg/binaries/ffmpeg-")
            );
            assert_eq!(pin.sha256.len(), 64);
            assert_eq!(pin.binary_sha256.len(), 64);
            assert!(pin.size < 200_000_000);
        }
    }
    #[test]
    fn rejects_unverified_archive_before_install() {
        let d = tempfile::tempdir().unwrap();
        let p = pins().unwrap();
        assert!(install(
            tempfile::tempfile().unwrap(),
            d.path(),
            p.get("linux-x86_64").unwrap()
        )
        .is_err());
        assert!(std::fs::read_dir(d.path()).unwrap().next().is_none());
    }
}

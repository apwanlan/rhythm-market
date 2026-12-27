//! Build a self-contained, unsigned Xcode project. The game is never uploaded.
//! All project paths and sources are fixed. User metadata stays inside Game.html.
use crate::packet::archive;
use anyhow::Result;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize)]
pub struct Project {
    pub iphone_project_file: PathBuf,
    pub iphone_project_bytes: u64,
    pub iphone_build_tip: &'static str,
}

pub fn export(game: &Path, html: &str) -> Result<Project> {
    let id = format!("{:x}", Sha256::digest(html.as_bytes()));
    let build = include_str!("../ios/RhythmMarket.xcodeproj/project.pbxproj")
        .replace("__GAMEID__", &id[..12]);
    let files: &[(&str, &[u8])] = &[
        ("RhythmMarket/Game.html", html.as_bytes()),
        (
            "RhythmMarket/RhythmMarket.xcodeproj/project.pbxproj",
            build.as_bytes(),
        ),
        (
            "RhythmMarket/RhythmMarket.swift",
            include_bytes!("../ios/RhythmMarket.swift"),
        ),
        (
            "RhythmMarket/Assets.xcassets/Contents.json",
            include_bytes!("../ios/Assets.xcassets/Contents.json"),
        ),
        (
            "RhythmMarket/Assets.xcassets/AppIcon.appiconset/Contents.json",
            include_bytes!("../ios/Assets.xcassets/AppIcon.appiconset/Contents.json"),
        ),
        (
            "RhythmMarket/Assets.xcassets/AppIcon.appiconset/AppIcon.png",
            include_bytes!("../ios/Assets.xcassets/AppIcon.appiconset/AppIcon.png"),
        ),
        ("RhythmMarket/LICENSE", include_bytes!("../LICENSE")),
        ("RhythmMarket/README.md", include_bytes!("../ios/README.md")),
    ];
    let (iphone_project_file, iphone_project_bytes) = archive(game, "iPhone工程", files)?;
    Ok(Project {
        iphone_project_file,
        iphone_project_bytes,
        iphone_build_tip:"这是未签名的 Xcode 源码工程。解压后在 Mac 上打开 RhythmMarket.xcodeproj，配置签名并编译到 iPhone。只想离线玩时导入单独的 HTML 即可。",
    })
}

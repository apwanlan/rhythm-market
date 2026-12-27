//! Integrated test with an artificial two-frequency calibration signal.
//! Requires FFmpeg. Temporary files are deleted at the end.
use serde_json::Value;
use std::{fs, path::Path, process::Command};
const APP: &str = env!("CARGO_BIN_EXE_rhythm-market");
fn signal(path: &Path) {
    let rate = 16000u32;
    let size = rate * 6 * 2;
    let mut file = Vec::new();
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(36 + size).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes());
    file.extend_from_slice(&[1, 0, 1, 0]);
    file.extend_from_slice(&rate.to_le_bytes());
    file.extend_from_slice(&(rate * 2).to_le_bytes());
    file.extend_from_slice(&[2, 0, 16, 0]);
    file.extend_from_slice(b"data");
    file.extend_from_slice(&size.to_le_bytes());
    let mut phase = 0.0;
    for i in 0..size / 2 {
        let f = if i / 6400 % 2 == 0 { 300.0 } else { 520.0 };
        phase += std::f64::consts::TAU * f / rate as f64;
        file.extend_from_slice(&((phase.sin() * 16000.) as i16).to_le_bytes());
    }
    fs::write(path, file).unwrap();
}
#[test]
fn generate_then_hit_cache() {
    let temp = tempfile::tempdir().unwrap();
    let src = temp.path().join("信号 验证.wav");
    signal(&src);
    let run = || {
        let proc = Command::new(APP)
            .arg("generate")
            .arg(&src)
            .args(["--title", "测试 </script> & __FULL__"])
            .output()
            .unwrap();
        assert!(
            proc.status.success(),
            "{}",
            String::from_utf8_lossy(&proc.stderr)
        );
        serde_json::from_slice::<Value>(&proc.stdout).unwrap()
    };
    let first = run();
    let second = run();
    assert_eq!(first["cached"], false);
    assert_eq!(second["cached"], true);
    assert_eq!(first["sharing"], "未开启");
    assert!(first.get("share_file").is_none());
    assert!(first.get("iphone_project_file").is_none());
    assert!(first["manual_tiles"].as_u64().unwrap() > 0);
    assert!(first["clip_start"].is_null());
    assert_ne!(first["game"], second["game"]);
    let doc = fs::read_to_string(first["game"].as_str().unwrap()).unwrap();
    assert_eq!(
        doc,
        fs::read_to_string(second["game"].as_str().unwrap()).unwrap()
    );
    for mark in [
        "id=\"enter\" type=\"button\" disabled",
        "用户需知",
        "WanLan_AP",
        "MIT License",
        "新手教学",
        "id=\"trackClip\"></script>",
    ] {
        assert!(doc.contains(mark), "missing {mark}");
    }
    assert!(!doc.contains("测试 </script>"));
}

#[test]
fn attachment_only_includes_the_game_and_instructions() {
    use std::io::Read;
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("测试 音频.wav");
    signal(&source);
    let output = folder.path().join("out");
    fs::create_dir(&output).unwrap();
    let other = output.join("节奏股市-测试 音频-离线游戏.zip");
    fs::write(&other, b"must not overwrite").unwrap();
    fs::write(output.join("unrelated-file.txt"), b"unrelated").unwrap();
    let res = Command::new(APP)
        .arg("generate")
        .arg(&source)
        .arg("--chat-zip")
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "{}",
        String::from_utf8_lossy(&res.stderr)
    );
    let data: Value = serde_json::from_slice(&res.stdout).unwrap();
    let file = Path::new(data["share_file"].as_str().unwrap());
    assert_ne!(file, other);
    assert_eq!(fs::read(&other).unwrap(), b"must not overwrite");
    assert_eq!(data["share_bytes"], file.metadata().unwrap().len());
    assert_eq!(data["sharing"], "未开启");
    assert!(!folder.path().join(".rhythm-sessions").exists());
    let mut zip = zip::ZipArchive::new(fs::File::open(file).unwrap()).unwrap();
    assert_eq!(zip.len(), 2);
    let mut game = Vec::new();
    zip.by_name("PLAY.html")
        .unwrap()
        .read_to_end(&mut game)
        .unwrap();
    assert_eq!(game, fs::read(data["game"].as_str().unwrap()).unwrap());
    let mut guide = String::new();
    zip.by_name("README.txt")
        .unwrap()
        .read_to_string(&mut guide)
        .unwrap();
    assert!(guide.contains("PLAY.html") && guide.contains("测试 音频") && guide.contains("解压"));
    assert!(!guide.contains(&*folder.path().to_string_lossy()));
}

#[test]
fn iphone_export_is_a_separate_offline_build_project() {
    use std::io::Read;
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("演示.wav");
    signal(&source);
    fs::write(temp.path().join("private.txt"), b"private").unwrap();
    let res = Command::new(APP)
        .arg("generate")
        .arg(&source)
        .args([
            "--title",
            "演示 __GAMEID__",
            "--iphone-project",
            "--chat-zip",
            "--no-cache",
        ])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "{}",
        String::from_utf8_lossy(&res.stderr)
    );
    let data: Value = serde_json::from_slice(&res.stdout).unwrap();
    assert_eq!(data["sharing"], "未开启");
    assert!(data["iphone_tip"].as_str().unwrap().contains("我的 iPhone"));
    assert!(data["iphone_build_tip"]
        .as_str()
        .unwrap()
        .contains("未签名"));
    let app = Path::new(data["iphone_project_file"].as_str().unwrap());
    assert_ne!(data["iphone_project_file"], data["share_file"]);
    assert_eq!(data["iphone_project_bytes"], app.metadata().unwrap().len());
    let mut zip = zip::ZipArchive::new(fs::File::open(app).unwrap()).unwrap();
    assert_eq!(zip.len(), 8);
    assert!(zip
        .file_names()
        .all(|s| s.starts_with("RhythmMarket/") && !s.contains("..") && !s.ends_with(".wav")));
    let mut game = Vec::new();
    zip.by_name("RhythmMarket/Game.html")
        .unwrap()
        .read_to_end(&mut game)
        .unwrap();
    assert_eq!(game, fs::read(data["game"].as_str().unwrap()).unwrap());
    let mut pbx = String::new();
    zip.by_name("RhythmMarket/RhythmMarket.xcodeproj/project.pbxproj")
        .unwrap()
        .read_to_string(&mut pbx)
        .unwrap();
    assert!(!pbx.contains("__GAMEID__") && !pbx.contains("演示"));
    assert!(
        pbx.contains("Game.html in Resources") && pbx.contains("RhythmMarket.swift in Sources")
    );
    let mut swift = String::new();
    zip.by_name("RhythmMarket/RhythmMarket.swift")
        .unwrap()
        .read_to_string(&mut swift)
        .unwrap();
    assert!(swift.contains("loadFileURL(file, allowingReadAccessTo: file)"));
    assert!(!temp.path().join(".rhythm-sessions").exists());
}

use std::{fs, process::Command};
const APP: &str = env!("CARGO_BIN_EXE_rhythm-market");

#[test]
fn configuration_is_scoped_to_tracks_and_matches_dsh() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("音乐 space");
    fs::create_dir(&dir).unwrap();
    let cfg = Command::new(APP)
        .args(["config", "--dir"])
        .arg(&dir)
        .output()
        .unwrap();
    assert!(cfg.status.success());
    let read = |name: &str| {
        serde_json::from_slice::<serde_json::Value>(&fs::read(dir.join(name)).unwrap()).unwrap()
    };
    let dsh = read("deepseek-local.json");
    let row = &dsh[0]["insert"][0];
    let generic = read("mcp-local.json");
    let standard = &generic["mcpServers"]["rhythm-market"];
    assert_eq!(row["name"], "@deepseek-ai/dsh-mcp-client");
    assert_eq!(row["config"]["transport"], "stdio");
    assert_eq!(row["config"]["command"], standard["command"]);
    assert_eq!(row["config"]["args"], standard["args"]);
    assert_eq!(row["config"]["args"].as_array().unwrap().len(), 3);
    assert_eq!(
        row["config"]["args"][2],
        dunce::canonicalize(dir.join("tracks"))
            .unwrap()
            .to_str()
            .unwrap()
    );
    assert!(!dir.join(".dsh").exists());
}
#[test]
fn offline_does_not_install_or_touch_configs_when_dependency_is_missing() {
    let d = tempfile::tempdir().unwrap();
    let x = Command::new(APP)
        .env("RHYTHM_FFMPEG", d.path().join("missing-tool"))
        .args(["setup", "--offline", "--dir"])
        .arg(d.path())
        .output()
        .unwrap();
    assert!(!x.status.success());
    assert!(fs::read_dir(d.path()).unwrap().next().is_none());
}

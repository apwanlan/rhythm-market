use anyhow::{ensure, Context, Result};
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub fn write_configs(dir: &Path) -> Result<serde_json::Value> {
    let dir = dunce::canonicalize(dir)?;
    let root = crate::game::safe_dir(&dir, "tracks")?;
    let cmd = dunce::canonicalize(std::env::current_exe()?)?;
    let args = json!(["serve", "--root", root]);
    let data = json!({"mcpServers":{"rhythm-market":{"command":cmd,"args":args}}});
    let toml = format!(
        "[mcp_servers.rhythm_market]\ncommand = {}\nargs = {args}\ntool_timeout_sec = 240\n",
        serde_json::to_string(&cmd)?
    );
    let overlay = json!([{"insert":[{"id":"mcp-rhythm-market","name":"@deepseek-ai/dsh-mcp-client",
        "config":{"serverName":"rhythm-market","transport":"stdio","command":cmd,
        "args":args,"env":{},"cwd":dir,"toolCallTimeoutMs":240000}}]}]);
    let mut paths = Vec::new();
    for (name, value) in [
        (
            "deepseek-local.json",
            serde_json::to_string_pretty(&overlay)? + "\n",
        ),
        (
            "mcp-local.json",
            serde_json::to_string_pretty(&data)? + "\n",
        ),
        ("mcp-local.toml", toml),
    ] {
        let path = dir.join(name);
        ensure!(!path.is_symlink(), "不能写入符号链接。");
        let mut output = tempfile::NamedTempFile::new_in(&dir)?;
        std::io::Write::write_all(&mut output, value.as_bytes())?;
        output.persist(&path)?;
        paths.push(path);
    }
    Ok(json!({"tracks":root,"generated":paths,"client_changed":false}))
}
pub fn config(dir: &Path) -> Result<()> {
    let info = write_configs(dir)?;
    println!(
        "已生成本机示例文件，未修改客户端。\n{}",
        serde_json::to_string_pretty(&info)?
    );
    Ok(())
}

pub fn install_if_missing() -> Result<()> {
    crate::setup::prepare(false)
}
#[cfg(windows)]
pub fn open(file: &Path) -> Result<()> {
    use std::{
        os::windows::ffi::OsStrExt,
        ptr::{null, null_mut},
    };
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let path: Vec<_> = file.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: path is NUL-terminated and valid for the synchronous call.
    // We only open local HTML that the game or its QR renderer wrote.
    let rc = unsafe {
        ShellExecuteW(
            null_mut(),
            null(),
            path.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    ensure!(
        rc as usize > 32,
        "无法自动打开页面，请用浏览器手动打开 {}。",
        file.display()
    );
    Ok(())
}
#[cfg(not(windows))]
pub fn open(file: &Path) -> Result<()> {
    let cmd = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(cmd)
        .arg(file)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .spawn()
        .context("请用浏览器手动打开生成的文件。")?;
    Ok(())
}
#[cfg(windows)]
pub fn pick(share: bool) -> Result<Option<PathBuf>> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let filter = if share {
        "节奏股市游戏\0*.html\0\0"
    } else {
        "音乐\0*.mp3;*.wav;*.m4a;*.flac;*.aac;*.ogg;*.opus;*.webm;*.aif;*.aiff\0\0"
    };
    let title = if share {
        "选择节奏股市游戏文件\0"
    } else {
        "选择一首有权使用的音乐\0"
    };
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let title: Vec<u16> = title.encode_utf16().collect();
    let mut buffer = vec![0u16; 32768];
    let mut info = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFile: buffer.as_mut_ptr(),
        nMaxFile: buffer.len() as u32,
        lpstrTitle: title.as_ptr(),
        lpstrFilter: filter.as_ptr(),
        nFilterIndex: 1,
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    // SAFETY: all UTF-16 inputs and the writable file buffer outlive the dialog.
    if unsafe { GetOpenFileNameW(&mut info) } == 0 {
        // SAFETY: consult the error code immediately on this same thread.
        let err = unsafe { CommDlgExtendedError() };
        ensure!(err == 0, "文件选择窗口错误 {err}。");
        return Ok(None);
    }
    let n = buffer
        .iter()
        .position(|v| *v == 0)
        .context("文件名过长。")?;
    Ok(Some(PathBuf::from(OsString::from_wide(&buffer[..n]))))
}
#[cfg(not(windows))]
pub fn pick(_share: bool) -> Result<Option<PathBuf>> {
    anyhow::bail!("请在命令行传入文件路径。")
}

/// Windows interactive export only. Highlight the finished ZIP in Explorer;
/// never open a chat client or choose a recipient.
#[cfg(windows)]
pub fn reveal_packet(file: &Path) -> Result<()> {
    use std::os::windows::process::CommandExt;
    let windows = PathBuf::from(std::env::var_os("SystemRoot").context("无法定位 Windows 目录。")?);
    // Explorer expects /select,<path> with quotes around just the path.
    let local = file.to_str().context("文件路径不可显示。")?;
    ensure!(
        file.is_absolute() && !local.contains('"') && file.extension().is_some_and(|s| s == "zip"),
        "无效的压缩包路径。"
    );
    Command::new(windows.join("explorer.exe"))
        .raw_arg(format!(r#"/select,"{local}""#))
        .spawn()?;
    Ok(())
}

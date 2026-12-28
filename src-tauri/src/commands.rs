use crate::{
    afk,
    model::*,
    state::{
        claude_config_path, codex_config_path, cursor_config_path, lock, persist, publish,
        request_quit, snapshot, start_verification, stop_watcher, watcher_is_running, Host,
        Snapshot,
    },
    storage, verification, windows,
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::Ordering,
    thread,
};
use tauri::{Manager, PhysicalPosition};

const OPENCODE_PLUGIN_SRC: &str = include_str!("../../integrations/opencode/nekoafk.js");
const SHARED_CORE_SRC: &str = include_str!("../../integrations/shared/bridge-core.mjs");
const CLAUDE_BRIDGE_SRC: &str = include_str!("../../integrations/claudecode/nekoafk-claude.mjs");
const ANTIGRAVITY_BRIDGE_SRC: &str =
    include_str!("../../integrations/antigravity/nekoafk-antigravity.mjs");
const CURSOR_BRIDGE_SRC: &str = include_str!("../../integrations/cursor/nekoafk-cursor.mjs");
const CODEX_BRIDGE_SRC: &str = include_str!("../../integrations/codex/nekoafk-codex.mjs");

#[derive(Serialize)]
pub struct WatcherStatus {
    pub running: bool,
    pub script_path: String,
}

fn ensure_safe_dir(path: &Path) -> Result<(), String> {
    if path.exists() {
        let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
        if storage::is_reparse_or_symlink(&meta) || !meta.file_type().is_dir() {
            return Err("Refusing to write through a symlink or non-directory path".into());
        }
    } else {
        fs::create_dir_all(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn write_safe_file(path: &Path, contents: &str) -> Result<(), String> {
    if path.exists() {
        let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
        if storage::is_reparse_or_symlink(&meta) || !meta.file_type().is_file() {
            return Err("Refusing to overwrite a symlink or non-regular file".into());
        }
    }
    fs::write(path, contents).map_err(|e| e.to_string())
}

fn materialize_bundled_bridges(data_dir: &Path) -> Result<PathBuf, String> {
    let base = data_dir.join("bridges");
    let shared = base.join("shared");
    let claude = base.join("claudecode");
    let antigravity = base.join("antigravity");
    let cursor = base.join("cursor");
    let codex = base.join("codex");
    for d in [&base, &shared, &claude, &antigravity, &cursor, &codex] {
        ensure_safe_dir(d)?;
    }
    write_safe_file(&shared.join("bridge-core.mjs"), SHARED_CORE_SRC)?;
    write_safe_file(&claude.join("nekoafk-claude.mjs"), CLAUDE_BRIDGE_SRC)?;
    write_safe_file(
        &antigravity.join("nekoafk-antigravity.mjs"),
        ANTIGRAVITY_BRIDGE_SRC,
    )?;
    write_safe_file(&cursor.join("nekoafk-cursor.mjs"), CURSOR_BRIDGE_SRC)?;
    write_safe_file(&codex.join("nekoafk-codex.mjs"), CODEX_BRIDGE_SRC)?;
    Ok(base)
}

pub fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn send_windows_toast(title: &str, body: &str) {
    #[cfg(windows)]
    {
        let title_esc = xml_escape(&sanitize_text(title, 80));
        let body_esc = xml_escape(&sanitize_text(body, 140));
        let script = format!(
            r#"
[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
[Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null
$xml = New-Object Windows.Data.Xml.Dom.XmlDocument
$xml.LoadXml('<toast><visual><binding template="ToastGeneric"><text>{title_esc}</text><text>{body_esc}</text></binding></visual></toast>')
$toast = [Windows.UI.Notifications.ToastNotification]::new($xml)
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier("NekoAFK").Show($toast)
"#
        );
        thread::spawn(move || {
            let mut command = Command::new("powershell.exe");
            verification::hidden(&mut command);
            let _ = command
                .args(["-NoProfile", "-NonInteractive", "-Command", &script])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        });
    }
    #[cfg(not(windows))]
    {
        let _ = (title, body);
    }
}

#[tauri::command]
pub fn get_snapshot(host: tauri::State<Host>) -> Snapshot {
    snapshot(&host)
}

#[tauri::command]
pub fn desktop_diagnostics(app: tauri::AppHandle) -> serde_json::Value {
    let windows: Vec<_> = ["neko", "telemetry", "settings", "hud"]
        .iter()
        .filter_map(|label| app.get_webview_window(label))
        .map(|w| {
            #[cfg(windows)]
            let native_handle = w.hwnd().ok().map(|h| h.0 as usize);
            #[cfg(not(windows))]
            let native_handle: Option<usize> = None;
            serde_json::json!({
                "label": w.label(),
                "visible": w.is_visible().ok(),
                "decorated": w.is_decorated().ok(),
                "always_on_top": w.is_always_on_top().ok(),
                "resizable": w.is_resizable().ok(),
                "position": w.outer_position().ok(),
                "size": w.outer_size().ok(),
                "inner_size": w.inner_size().ok(),
                "scale_factor": w.scale_factor().ok(),
                "native_handle": native_handle
            })
        })
        .collect();
    let monitors = app
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| {
            serde_json::json!({
                "name": m.name(),
                "position": m.position(),
                "size": m.size(),
                "scale_factor": m.scale_factor(),
                "work_area": m.work_area()
            })
        })
        .collect::<Vec<_>>();
    serde_json::json!({
        "windows": windows,
        "monitors": monitors,
        "tray_available": app.tray_by_id("neko-tray").is_some()
    })
}

#[tauri::command]
pub fn save_settings(app: tauri::AppHandle, settings: Settings) -> Result<(), String> {
    settings.validate()?;
    let old = {
        let host = app.state::<Host>();
        let mut h = lock(&host.inner);
        if h.running.is_some() {
            return Err(
                "Wait for verification to finish, or cancel it before changing settings".into(),
            );
        }
        let old = h.config.settings.clone();
        if old.autostart_enabled != settings.autostart_enabled {
            afk::set_autostart(settings.autostart_enabled)?;
        }
        h.config.settings = settings.clone();
        h.config.store_current_workspace_profile();
        if let Err(e) = storage::save(&host.dir, &h.config) {
            let _ = afk::set_autostart(old.autostart_enabled);
            h.config.settings = old;
            return Err(e);
        }
        old
    };
    let result = windows::apply(&app, old.scale != settings.scale);
    publish(&app);
    result
}

/// Targeted character switch so clicking a companion card never overwrites
/// or fails on unrelated unsaved form fields in Settings.
#[tauri::command]
pub fn set_character(app: tauri::AppHandle, character: String) -> Result<(), String> {
    if !["cat", "robot", "kuro"].contains(&character.as_str()) {
        return Err("Choose the Nova robot, Neko cat, or Kuro anime companion".into());
    }
    {
        let host = app.state::<Host>();
        let mut h = lock(&host.inner);
        let prev = h.config.settings.character.clone();
        h.config.settings.character = character;
        if let Err(e) = storage::save(&host.dir, &h.config) {
            h.config.settings.character = prev;
            return Err(e);
        }
    }
    publish(&app);
    Ok(())
}

#[tauri::command]
pub fn set_workspace(app: tauri::AppHandle, workspace: String) -> Result<bool, String> {
    let trimmed = sanitize_text(workspace.trim(), 4096);
    if !trimmed.is_empty() && !Path::new(&trimmed).is_dir() {
        return Err("Workspace folder does not exist".into());
    }
    let loaded_profile = {
        let host = app.state::<Host>();
        let mut h = lock(&host.inner);
        if h.running.is_some() {
            return Err(
                "Wait for verification to finish, or cancel it before switching workspace".into(),
            );
        }
        h.config.store_current_workspace_profile();
        let prev = h.config.clone();
        h.config.settings.workspace = trimmed.clone();
        let loaded = h.config.load_workspace_profile(&trimmed);
        if let Err(e) = storage::save(&host.dir, &h.config) {
            h.config = prev;
            return Err(e);
        }
        loaded
    };
    publish(&app);
    Ok(loaded_profile)
}

#[tauri::command]
pub fn complete_onboarding(app: tauri::AppHandle) -> Result<(), String> {
    {
        let host = app.state::<Host>();
        let mut h = lock(&host.inner);
        h.config.settings.onboarding_completed = true;
        storage::save(&host.dir, &h.config)?;
    }
    publish(&app);
    Ok(())
}

#[tauri::command]
pub fn detect_verification_presets(workspace: String) -> Vec<verification::VerifyPreset> {
    let trimmed = workspace.trim();
    if trimmed.is_empty() {
        return vec![];
    }
    verification::detect_presets(Path::new(trimmed))
}

#[tauri::command]
pub fn select_session(app: tauri::AppHandle, key: String) -> Result<(), String> {
    {
        let host = app.state::<Host>();
        let mut h = lock(&host.inner);
        if !h.engine.sessions.contains_key(&key) {
            return Err("Session no longer available".into());
        }
        h.engine.selected = Some(key);
    }
    publish(&app);
    Ok(())
}

#[tauri::command]
pub fn start_window_drag(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    client_x: f64,
    client_y: f64,
) -> Result<(), String> {
    if !client_x.is_finite() || !client_y.is_finite() {
        return Err("Invalid drag position".into());
    }
    if !matches!(window.label(), "neko" | "telemetry") {
        return Err("This window has a native title bar".into());
    }
    if window.label() == "telemetry" {
        let host = app.state::<Host>();
        let mut h = lock(&host.inner);
        h.config.settings.attached = false;
        h.dirty = true;
    }
    #[cfg(windows)]
    let result = app
        .run_on_main_thread(move || unsafe {
            use windows_sys::Win32::UI::{
                Input::KeyboardAndMouse::{GetAsyncKeyState, ReleaseCapture, VK_LBUTTON},
                WindowsAndMessaging::*,
            };
            if let Ok(hwnd) = window.hwnd() {
                let mut point = std::mem::zeroed();
                if GetCursorPos(&mut point) == 0 {
                    return;
                }
                if let (Ok(client), Ok(origin), Ok(scale), Ok(size)) = (
                    window.inner_position(),
                    window.outer_position(),
                    window.scale_factor(),
                    window.inner_size(),
                ) {
                    if client_x < 0.
                        || client_y < 0.
                        || client_x * scale > size.width as f64
                        || client_y * scale > size.height as f64
                    {
                        return;
                    }
                    let down_x = client.x + (client_x * scale).round() as i32;
                    let down_y = client.y + (client_y * scale).round() as i32;
                    let delta_x = point.x - down_x;
                    let delta_y = point.y - down_y;
                    if delta_x != 0 || delta_y != 0 {
                        let _ = window.set_position(PhysicalPosition::new(
                            origin.x + delta_x,
                            origin.y + delta_y,
                        ));
                    }
                }
                if GetAsyncKeyState(VK_LBUTTON as i32) >= 0 {
                    return;
                }
                ReleaseCapture();
                SendMessageW(
                    hwnd.0 as _,
                    WM_SYSCOMMAND,
                    (SC_MOVE | HTCAPTION) as usize,
                    windows::pack_drag_position(point.x, point.y),
                );
                PostMessageW(hwnd.0 as _, WM_LBUTTONUP, 0, 0);
            }
        })
        .map_err(|e| e.to_string());
    #[cfg(not(windows))]
    let result = window.start_dragging().map_err(|e| e.to_string());
    publish(&app);
    result
}

#[tauri::command]
pub fn window_action(app: tauri::AppHandle, action: String) -> Result<(), String> {
    if action == "settings" {
        let w = app
            .get_webview_window("settings")
            .ok_or("Settings window missing")?;
        if w.is_minimized().unwrap_or(false) {
            w.unminimize().map_err(|e| e.to_string())?;
        }
        windows::recover(&app, "settings");
        w.show().map_err(|e| e.to_string())?;
        windows::refresh_pin(&app);
        w.set_focus().map_err(|e| e.to_string())?;
        windows::raise_settings(&app)?;
        return Ok(());
    }
    if action == "focus-workspace" {
        let ws = {
            let host = app.state::<Host>();
            let h = lock(&host.inner);
            h.engine
                .selected
                .as_ref()
                .and_then(|k| h.engine.sessions.get(k))
                .map(|s| s.workspace.clone())
                .unwrap_or_else(|| h.config.settings.workspace.clone())
        };
        if !windows::focus_workspace_window(&app, &ws) {
            return Err("No matching IDE or terminal window found for this workspace.".into());
        }
        return Ok(());
    }
    {
        let host = app.state::<Host>();
        let mut h = lock(&host.inner);
        let s = &mut h.config.settings;
        match action.as_str() {
            "toggle-neko" => s.neko_visible = !s.neko_visible,
            "toggle-dock" => s.dock_visible = !s.dock_visible,
            "show-dock" => {
                s.dock_visible = true;
                s.dock_collapsed = false;
            }
            "toggle-hud" => s.hud_enabled = !s.hud_enabled,
            "hide-hud" => s.hud_enabled = false,
            "toggle-hud-collapse" => s.hud_collapsed = !s.hud_collapsed,
            "hide-neko" => s.neko_visible = false,
            "hide-dock" => s.dock_visible = false,
            "toggle-attach" => s.attached = !s.attached,
            "detach" => s.attached = false,
            "toggle-top" => s.always_on_top = !s.always_on_top,
            "toggle-click-through" => s.click_through = !s.click_through,
            "toggle-motion" => s.reduced_motion = !s.reduced_motion,
            "toggle-pin" => s.dock_pinned = !s.dock_pinned,
            "toggle-collapse" => s.dock_collapsed = !s.dock_collapsed,
            "toggle-notifications" => s.notifications_enabled = !s.notifications_enabled,
            "scale-up" => s.scale = (s.scale + 0.1).min(2.),
            "scale-down" => s.scale = (s.scale - 0.1).max(0.5),
            "recover" => {
                s.neko_visible = true;
                s.dock_visible = true;
                s.click_through = false;
            }
            _ => return Err("Unknown window action".into()),
        }
        h.dirty = true;
    }
    windows::apply(&app, matches!(action.as_str(), "scale-up" | "scale-down"))?;
    if action == "show-dock" {
        if let Some(w) = app.get_webview_window("telemetry") {
            let _ = w.set_focus();
        }
    }
    persist(&app.state::<Host>())?;
    publish(&app);
    Ok(())
}

#[tauri::command]
pub fn install_bridge(app: tauri::AppHandle) -> Result<String, String> {
    let workspace = lock(&app.state::<Host>().inner)
        .config
        .settings
        .workspace
        .clone();
    if workspace.is_empty() || !PathBuf::from(&workspace).is_dir() {
        return Err("Save an existing workspace folder first".into());
    }
    let root = PathBuf::from(&workspace);
    let opencode_dir = root.join(".opencode");
    let dir = opencode_dir.join("plugins");
    ensure_safe_dir(&opencode_dir)?;
    ensure_safe_dir(&dir)?;

    let canon_root = fs::canonicalize(&root).map_err(|e| e.to_string())?;
    let canon_dir = fs::canonicalize(&dir).map_err(|e| e.to_string())?;
    if !canon_dir.starts_with(&canon_root) {
        return Err("Refusing to install bridge outside the configured workspace".into());
    }

    let file = dir.join("nekoafk.js");
    if file.exists() {
        let meta = fs::symlink_metadata(&file).map_err(|e| e.to_string())?;
        if storage::is_reparse_or_symlink(&meta) || !meta.file_type().is_file() {
            return Err("Refusing to overwrite symlinked nekoafk.js".into());
        }
        if fs::read_to_string(&file).map_err(|e| e.to_string())? != OPENCODE_PLUGIN_SRC {
            fs::copy(&file, dir.join(format!("nekoafk.js.backup-{}", now())))
                .map_err(|e| e.to_string())?;
        }
    }
    fs::write(&file, OPENCODE_PLUGIN_SRC).map_err(|e| e.to_string())?;
    publish(&app);
    Ok(file.to_string_lossy().into())
}

pub fn merge_claude_hooks(
    existing: Option<&str>,
    hook_cmd: &str,
    uninstall: bool,
) -> Result<String, String> {
    let mut root: serde_json::Value = match existing {
        Some(raw) if !raw.trim().is_empty() => serde_json::from_str(raw)
            .map_err(|_| "Existing ~/.claude/settings.json is invalid JSON".to_string())?,
        _ => serde_json::json!({}),
    };
    let obj = root
        .as_object_mut()
        .ok_or("Existing ~/.claude/settings.json must be a JSON object")?;
    let hooks_val = obj.entry("hooks").or_insert_with(|| serde_json::json!({}));
    let hooks = hooks_val
        .as_object_mut()
        .ok_or("Existing hooks field in ~/.claude/settings.json must be an object")?;

    let events = [
        "SessionStart",
        "SessionEnd",
        "UserPromptSubmit",
        "PreToolUse",
        "PostToolUse",
        "PostToolUseFailure",
        "PermissionRequest",
        "Notification",
        "Stop",
        "SubagentStop",
    ];
    for event in events {
        if let Some(arr) = hooks.get_mut(event).and_then(|v| v.as_array_mut()) {
            arr.retain(|entry| !entry.to_string().contains("nekoafk-claude.mjs"));
            if arr.is_empty() {
                hooks.remove(event);
            }
        }
    }
    if !uninstall {
        let entry = serde_json::json!({
            "hooks": [{
                "type": "command",
                "command": hook_cmd
            }]
        });
        for event in events {
            let arr = hooks
                .entry(event)
                .or_insert_with(|| serde_json::json!([]))
                .as_array_mut()
                .ok_or("Claude hook event entry must be an array")?;
            arr.push(entry.clone());
        }
    }
    serde_json::to_string_pretty(&root).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn install_claude_hooks(
    app: tauri::AppHandle,
    uninstall: Option<bool>,
) -> Result<String, String> {
    let do_uninstall = uninstall.unwrap_or(false);
    let data_dir = app.state::<Host>().dir.clone();
    let bridges = materialize_bundled_bridges(&data_dir)?;
    let script_path = bridges.join("claudecode").join("nekoafk-claude.mjs");
    let config_path =
        claude_config_path().ok_or("Could not locate user home directory for ~/.claude")?;
    let claude_dir = config_path
        .parent()
        .ok_or("Invalid Claude configuration path")?;
    ensure_safe_dir(claude_dir)?;
    if config_path.exists() {
        let meta = fs::symlink_metadata(&config_path).map_err(|e| e.to_string())?;
        if storage::is_reparse_or_symlink(&meta) || !meta.file_type().is_file() {
            return Err("Refusing to modify symlinked Claude settings.json".into());
        }
    }
    let existing = fs::read_to_string(&config_path).ok();
    let hook_cmd = format!("node \"{}\" --hook", script_path.to_string_lossy());
    let updated = merge_claude_hooks(existing.as_deref(), &hook_cmd, do_uninstall)?;
    if existing.as_deref().is_some_and(|e| e != updated) {
        let backup = claude_dir.join(format!("settings.json.nekoafk-backup-{}", now()));
        let _ = fs::write(backup, existing.unwrap());
    }
    let tmp = claude_dir.join(format!("settings.{}.tmp", uuid::Uuid::new_v4()));
    fs::write(&tmp, updated).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &config_path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })?;
    publish(&app);
    Ok(if do_uninstall {
        "NekoAFK hooks removed from Claude Code settings.".into()
    } else {
        format!(
            "Claude Code hooks installed in {}",
            config_path.to_string_lossy()
        )
    })
}

#[tauri::command]
pub fn antigravity_watcher(app: tauri::AppHandle, action: String) -> Result<WatcherStatus, String> {
    let host = app.state::<Host>();
    let data_dir = host.dir.clone();
    let bridges = materialize_bundled_bridges(&data_dir)?;
    let script_path = bridges.join("antigravity").join("nekoafk-antigravity.mjs");
    let script_str = script_path.to_string_lossy().to_string();

    let running = {
        let mut h = lock(&host.inner);
        match action.as_str() {
            "status" => watcher_is_running(&mut h),
            "stop" => {
                stop_watcher(&mut h);
                false
            }
            "start" => {
                if watcher_is_running(&mut h) {
                    true
                } else {
                    let workspace = h.config.settings.workspace.clone();
                    let mut cmd = Command::new("node");
                    verification::hidden(&mut cmd);
                    cmd.arg(&script_path);
                    if !workspace.is_empty() && Path::new(&workspace).is_dir() {
                        cmd.arg(&workspace);
                    }
                    cmd.env("NEKOAFK_DATA_DIR", &data_dir)
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null());
                    let child = cmd
                        .spawn()
                        .map_err(|_| "Could not start Node.js. Ensure Node.js 18+ is on PATH.")?;
                    h.watcher = Some(child);
                    true
                }
            }
            _ => return Err("Unknown watcher action".into()),
        }
    };
    publish(&app);
    Ok(WatcherStatus {
        running,
        script_path: script_str,
    })
}

#[tauri::command]
pub fn open_data_folder(host: tauri::State<Host>) -> Result<(), String> {
    let mut command = Command::new("explorer.exe");
    verification::hidden(&mut command);
    command
        .arg(&host.dir)
        .spawn()
        .map_err(|_| "Could not open the local data folder".to_string())?;
    Ok(())
}

#[tauri::command]
pub fn pick_workspace_folder() -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        let script = r#"
Add-Type -AssemblyName System.Windows.Forms
$owner = New-Object System.Windows.Forms.Form
$owner.TopMost = $true
$owner.StartPosition = 'Manual'
$owner.Location = New-Object System.Drawing.Point(-32000, -32000)
$owner.ShowInTaskbar = $false
$owner.Width = 1; $owner.Height = 1
$dialog = New-Object System.Windows.Forms.FolderBrowserDialog
$dialog.AutoUpgradeEnabled = $true
$dialog.Description = "Select project workspace folder for NekoAFK"
$result = $dialog.ShowDialog($owner)
$owner.Dispose()
if ($result -eq [System.Windows.Forms.DialogResult]::OK) {
    [Console]::OutputEncoding = [System.Text.Encoding]::UTF8
    [Console]::WriteLine($dialog.SelectedPath)
}
"#;
        let mut command = Command::new("powershell.exe");
        verification::hidden(&mut command);
        command.args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script]);
        let output = command.output().map_err(|e| e.to_string())?;
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !path.is_empty() && Path::new(&path).is_dir() {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }
    #[cfg(not(windows))]
    {
        Ok(None)
    }
}

#[tauri::command]
pub fn run_verification(app: tauri::AppHandle) -> Result<(), String> {
    let key = lock(&app.state::<Host>().inner)
        .engine
        .selected
        .clone()
        .ok_or("No observed session selected")?;
    start_verification(app, key)
}

#[tauri::command]
pub fn cancel_verification(host: tauri::State<Host>) {
    if let Some(r) = &lock(&host.inner).running {
        r.cancel.store(true, Ordering::SeqCst);
    }
}

#[tauri::command]
pub fn get_verification_log(host: tauri::State<Host>) -> Result<String, String> {
    verification::read_log_tail(&host.dir.join("verification.log"), 128 * 1024)
}

pub fn merge_cursor_hooks(
    existing: Option<&str>,
    script_path: &str,
    uninstall: bool,
) -> Result<String, String> {
    let mut root: serde_json::Value = match existing {
        Some(raw) if !raw.trim().is_empty() => serde_json::from_str(raw)
            .map_err(|_| "Existing ~/.cursor/hooks.json is invalid JSON".to_string())?,
        _ => serde_json::json!({ "version": 1, "hooks": {} }),
    };
    let obj = root
        .as_object_mut()
        .ok_or("Existing ~/.cursor/hooks.json must be a JSON object")?;
    obj.entry("version").or_insert(serde_json::json!(1));
    let hooks = obj
        .entry("hooks")
        .or_insert_with(|| serde_json::json!({}))
        .as_object_mut()
        .ok_or("Existing hooks field in ~/.cursor/hooks.json must be an object")?;

    let events = [
        "afterFileEdit",
        "beforeShellExecution",
        "afterShellExecution",
        "beforeSubmitPrompt",
        "stop",
    ];
    for event in events {
        if let Some(arr) = hooks.get_mut(event).and_then(|v| v.as_array_mut()) {
            arr.retain(|entry| !entry.to_string().contains("nekoafk-cursor.mjs"));
            if arr.is_empty() {
                hooks.remove(event);
            }
        }
    }
    if !uninstall {
        for event in events {
            let cmd = format!("node \"{script_path}\" --hook {event}");
            let arr = hooks
                .entry(event)
                .or_insert_with(|| serde_json::json!([]))
                .as_array_mut()
                .ok_or("Cursor hook event entry must be an array")?;
            arr.push(serde_json::json!({ "command": cmd }));
        }
    }
    serde_json::to_string_pretty(&root).map_err(|e| e.to_string())
}

pub fn merge_codex_hooks(
    existing: Option<&str>,
    hook_cmd: &str,
    uninstall: bool,
) -> Result<String, String> {
    let mut root: serde_json::Value = match existing {
        Some(raw) if !raw.trim().is_empty() => serde_json::from_str(raw)
            .map_err(|_| "Existing ~/.codex/hooks.json is invalid JSON".to_string())?,
        _ => serde_json::json!({ "hooks": {} }),
    };
    let obj = root
        .as_object_mut()
        .ok_or("Existing ~/.codex/hooks.json must be a JSON object")?;
    let hooks = obj
        .entry("hooks")
        .or_insert_with(|| serde_json::json!({}))
        .as_object_mut()
        .ok_or("Existing hooks field in ~/.codex/hooks.json must be an object")?;

    let events = [
        "SessionStart",
        "UserPromptSubmit",
        "PermissionRequest",
        "PreToolUse",
        "Stop",
    ];
    for event in events {
        if let Some(arr) = hooks.get_mut(event).and_then(|v| v.as_array_mut()) {
            arr.retain(|entry| !entry.to_string().contains("nekoafk-codex.mjs"));
            if arr.is_empty() {
                hooks.remove(event);
            }
        }
    }
    if !uninstall {
        let entry = serde_json::json!({
            "hooks": [{
                "type": "command",
                "command": hook_cmd,
                "timeout": 10
            }]
        });
        for event in events {
            let arr = hooks
                .entry(event)
                .or_insert_with(|| serde_json::json!([]))
                .as_array_mut()
                .ok_or("Codex hook event entry must be an array")?;
            arr.push(entry.clone());
        }
    }
    serde_json::to_string_pretty(&root).map_err(|e| e.to_string())
}

fn write_hook_config_safely(
    config_path: &Path,
    label: &str,
    merge: impl FnOnce(Option<&str>) -> Result<String, String>,
) -> Result<(), String> {
    let parent = config_path
        .parent()
        .ok_or_else(|| format!("Invalid {label} configuration path"))?;
    ensure_safe_dir(parent)?;
    if config_path.exists() {
        let meta = fs::symlink_metadata(config_path).map_err(|e| e.to_string())?;
        if storage::is_reparse_or_symlink(&meta) || !meta.file_type().is_file() {
            return Err(format!("Refusing to modify symlinked {label} config"));
        }
    }
    let existing = fs::read_to_string(config_path).ok();
    let updated = merge(existing.as_deref())?;
    if existing.as_deref().is_some_and(|e| e != updated) {
        let backup = parent.join(format!(
            "{}.nekoafk-backup-{}",
            config_path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy(),
            now()
        ));
        let _ = fs::write(backup, existing.unwrap());
    }
    let tmp = parent.join(format!("nekoafk.{}.tmp", uuid::Uuid::new_v4()));
    fs::write(&tmp, updated).map_err(|e| e.to_string())?;
    fs::rename(&tmp, config_path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })?;
    Ok(())
}

#[tauri::command]
pub fn install_cursor_hooks(
    app: tauri::AppHandle,
    uninstall: Option<bool>,
) -> Result<String, String> {
    let do_uninstall = uninstall.unwrap_or(false);
    let data_dir = app.state::<Host>().dir.clone();
    let bridges = materialize_bundled_bridges(&data_dir)?;
    let script_path = bridges.join("cursor").join("nekoafk-cursor.mjs");
    let config_path =
        cursor_config_path().ok_or("Could not locate user home directory for ~/.cursor")?;
    let script_str = script_path.to_string_lossy().to_string();
    write_hook_config_safely(&config_path, "Cursor", |existing| {
        merge_cursor_hooks(existing, &script_str, do_uninstall)
    })?;
    publish(&app);
    Ok(if do_uninstall {
        "NekoAFK hooks removed from Cursor hooks.json.".into()
    } else {
        format!(
            "Cursor hooks installed in {}",
            config_path.to_string_lossy()
        )
    })
}

#[tauri::command]
pub fn install_codex_hooks(
    app: tauri::AppHandle,
    uninstall: Option<bool>,
) -> Result<String, String> {
    let do_uninstall = uninstall.unwrap_or(false);
    let data_dir = app.state::<Host>().dir.clone();
    let bridges = materialize_bundled_bridges(&data_dir)?;
    let script_path = bridges.join("codex").join("nekoafk-codex.mjs");
    let config_path =
        codex_config_path().ok_or("Could not locate user home directory for ~/.codex")?;
    let hook_cmd = format!("node \"{}\" --hook", script_path.to_string_lossy());
    write_hook_config_safely(&config_path, "Codex", |existing| {
        merge_codex_hooks(existing, &hook_cmd, do_uninstall)
    })?;
    publish(&app);
    Ok(if do_uninstall {
        "NekoAFK hooks removed from Codex hooks.json.".into()
    } else {
        format!(
            "Codex hooks installed in {}. Run /hooks once in Codex CLI to trust them.",
            config_path.to_string_lossy()
        )
    })
}

#[tauri::command]
pub fn test_afk_webhook(url: String) -> Result<String, String> {
    afk::send_webhook_blocking(
        &url,
        "NekoAFK Test Ping",
        "Remote AFK alerts are connected. Only sanitized status updates are ever sent.",
    )?;
    Ok("Test ping sent successfully.".into())
}

#[tauri::command]
pub fn focus_workspace_window(app: tauri::AppHandle) -> Result<(), String> {
    window_action(app, "focus-workspace".into())
}

#[tauri::command]
pub fn quit_app(app: tauri::AppHandle, window: tauri::WebviewWindow) {
    request_quit(app, window.label());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merge_claude_hooks_preserves_user_entries_and_uninstalls_cleanly() {
        let existing = r#"{"permissions":{"allow":[]},"hooks":{"PreToolUse":[{"hooks":[{"type":"command","command":"echo user"}]}]}}"#;
        let merged = merge_claude_hooks(
            existing.into(),
            "node \"C:\\x\\nekoafk-claude.mjs\" --hook",
            false,
        )
        .unwrap();
        assert!(merged.contains("echo user"));
        assert!(merged.contains("nekoafk-claude.mjs"));
        let merged_twice = merge_claude_hooks(
            Some(&merged),
            "node \"C:\\x\\nekoafk-claude.mjs\" --hook",
            false,
        )
        .unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&merged_twice).unwrap();
        assert_eq!(parsed["hooks"]["PreToolUse"].as_array().unwrap().len(), 2);
        let removed = merge_claude_hooks(Some(&merged_twice), "", true).unwrap();
        assert!(removed.contains("echo user"));
        assert!(!removed.contains("nekoafk-claude.mjs"));
    }
    #[test]
    fn xml_escape_sanitizes_toast_content() {
        assert_eq!(
            xml_escape("<script>&\"'"),
            "&lt;script&gt;&amp;&quot;&apos;"
        );
    }
    #[test]
    fn merge_cursor_and_codex_hooks_preserve_existing_entries() {
        let existing_cursor = r#"{"version":1,"hooks":{"stop":[{"command":"echo mine"}]}}"#;
        let mc =
            merge_cursor_hooks(Some(existing_cursor), "C:\\b\\nekoafk-cursor.mjs", false).unwrap();
        assert!(mc.contains("echo mine"));
        assert!(mc.contains("nekoafk-cursor.mjs"));
        let rc = merge_cursor_hooks(Some(&mc), "", true).unwrap();
        assert!(rc.contains("echo mine"));
        assert!(!rc.contains("nekoafk-cursor.mjs"));

        let existing_codex =
            r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"echo codex"}]}]}}"#;
        let mx = merge_codex_hooks(
            Some(existing_codex),
            "node \"C:\\b\\nekoafk-codex.mjs\" --hook",
            false,
        )
        .unwrap();
        assert!(mx.contains("echo codex"));
        assert!(mx.contains("nekoafk-codex.mjs"));
        let rx = merge_codex_hooks(Some(&mx), "", true).unwrap();
        assert!(rx.contains("echo codex"));
        assert!(!rx.contains("nekoafk-codex.mjs"));
    }
}

use crate::{model::*, progress, storage, verification};
use serde::Serialize;
use std::{
    path::PathBuf,
    process::Child,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard,
    },
    thread,
};
use tauri::{Emitter, Manager};

pub struct Running {
    pub token: String,
    pub cancel: Arc<AtomicBool>,
}

pub struct Inner {
    pub config: Config,
    pub engine: Engine,
    pub notice: Option<String>,
    pub running: Option<Running>,
    pub dirty: bool,
    pub fullscreen: bool,
    pub watcher: Option<Child>,
    pub last_toast_at: u64,
    pub last_webhook_at: u64,
}

pub struct Host {
    pub inner: Mutex<Inner>,
    pub published: Mutex<Option<String>>,
    pub dir: PathBuf,
}

/// Recover cleanly from a poisoned mutex instead of turning a single panic into
/// an infinite panic loop in the poller or UI commands.
pub fn lock<'a, T>(mutex: &'a Mutex<T>) -> MutexGuard<'a, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Clone, Serialize)]
pub struct Snapshot {
    pub settings: Settings,
    pub engine: Engine,
    pub connected: bool,
    pub selected_connected: bool,
    pub selected_state: String,
    pub data_dir: String,
    pub notice: Option<String>,
    pub verification_running: bool,
    pub bridge_installed: bool,
    pub claude_hooks_installed: bool,
    pub cursor_hooks_installed: bool,
    pub codex_hooks_installed: bool,
    pub watcher_running: bool,
    pub desktop_paused: bool,
    pub progress: progress::Progress,
}

fn home_config_path(env_override: &str, folder: &str, filename: &str) -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(env_override) {
        return Some(PathBuf::from(dir).join(filename));
    }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(home).join(folder).join(filename))
}

pub fn claude_config_path() -> Option<PathBuf> {
    home_config_path("NEKOAFK_CLAUDE_CONFIG_DIR", ".claude", "settings.json")
}

pub fn cursor_config_path() -> Option<PathBuf> {
    home_config_path("NEKOAFK_CURSOR_CONFIG_DIR", ".cursor", "hooks.json")
}

pub fn codex_config_path() -> Option<PathBuf> {
    home_config_path("NEKOAFK_CODEX_CONFIG_DIR", ".codex", "hooks.json")
}

fn config_contains(path: Option<PathBuf>, marker: &str) -> bool {
    path.and_then(|p| std::fs::read_to_string(p).ok())
        .is_some_and(|raw| raw.contains(marker))
}

pub fn claude_hooks_installed() -> bool {
    config_contains(claude_config_path(), "nekoafk-claude.mjs")
}

pub fn cursor_hooks_installed() -> bool {
    config_contains(cursor_config_path(), "nekoafk-cursor.mjs")
}

pub fn codex_hooks_installed() -> bool {
    config_contains(codex_config_path(), "nekoafk-codex.mjs")
}

pub fn watcher_is_running(h: &mut Inner) -> bool {
    if let Some(child) = h.watcher.as_mut() {
        match child.try_wait() {
            Ok(None) => return true,
            _ => {
                h.watcher = None;
            }
        }
    }
    false
}

pub fn stop_watcher(h: &mut Inner) {
    if let Some(mut child) = h.watcher.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

pub fn snapshot(host: &Host) -> Snapshot {
    let mut h = lock(&host.inner);
    let watcher_running = watcher_is_running(&mut h);
    let at = now();
    let connected = h.engine.connected(at);
    let selected = h
        .engine
        .selected
        .as_ref()
        .and_then(|key| h.engine.sessions.get(key));
    let selected_connected = selected.map_or(connected, |s| {
        h.engine
            .sources
            .get(&s.source)
            .is_some_and(|t| at.saturating_sub(*t) < 45_000)
    });
    let state = selected
        .map_or(if connected { "idle" } else { "disconnected" }, |s| {
            s.display_state(selected_connected, at)
        })
        .to_string();
    Snapshot {
        progress: progress::derive(selected, selected_connected, &state),
        settings: h.config.settings.clone(),
        engine: h.engine.clone(),
        connected,
        selected_connected,
        selected_state: state,
        data_dir: host.dir.to_string_lossy().into(),
        notice: h.notice.clone(),
        verification_running: h.running.is_some(),
        bridge_installed: !h.config.settings.workspace.is_empty()
            && PathBuf::from(&h.config.settings.workspace)
                .join(".opencode/plugins/nekoafk.js")
                .is_file(),
        claude_hooks_installed: claude_hooks_installed(),
        cursor_hooks_installed: cursor_hooks_installed(),
        codex_hooks_installed: codex_hooks_installed(),
        watcher_running,
        desktop_paused: h.fullscreen,
    }
}

pub fn publish(app: &tauri::AppHandle) {
    let host = app.state::<Host>();
    let mut published = lock(&host.published);
    let value = snapshot(&host);
    if let Ok(signature) = serde_json::to_string(&value) {
        if published.as_ref() == Some(&signature) {
            return;
        }
        if app.emit("neko:snapshot", value).is_ok() {
            *published = Some(signature);
        }
    }
}

pub fn persist(host: &Host) -> Result<(), String> {
    let mut h = lock(&host.inner);
    storage::save(&host.dir, &h.config)?;
    h.dirty = false;
    Ok(())
}

pub fn finish_running_check(
    h: &mut Inner,
    token: &str,
    key: &str,
    revision: u64,
    outcome: verification::Outcome,
) {
    let Some(running) = h.running.as_ref().filter(|r| r.token == token) else {
        return;
    };
    let outcome = outcome.with_cancellation(running.cancel.load(Ordering::SeqCst));
    h.running = None;
    if let Some(s) = h.engine.sessions.get_mut(key) {
        s.finish_check_outcome(
            outcome.passed,
            outcome.inconclusive,
            revision,
            outcome.detail,
            now(),
        );
    }
}

pub fn start_verification(app: tauri::AppHandle, key: String) -> Result<(), String> {
    let token = uuid::Uuid::new_v4().to_string();
    let cancel = Arc::new(AtomicBool::new(false));
    let (settings, revision, log_path) = {
        let host = app.state::<Host>();
        let mut h = lock(&host.inner);
        if h.running.is_some() {
            return Err("A local verification check is already running".into());
        }
        let settings = h.config.settings.clone();
        settings.validate()?;
        if settings.verify_program.trim().is_empty() {
            return Err("Configure a local verification executable in settings".into());
        }
        let session = h
            .engine
            .sessions
            .get_mut(&key)
            .ok_or("Select an observed session first")?;
        let agent = adapter_display_name(&session.adapter);
        if !storage::same_workspace(&settings.workspace, &session.workspace) {
            return Err("Selected session does not match the configured workspace".into());
        }
        if !session.permissions.is_empty() {
            return Err(format!(
                "Answer the pending permission request in {agent} first"
            ));
        }
        if !session.operations.is_empty() {
            return Err(format!(
                "Wait for the observed {agent} tools to finish before verifying"
            ));
        }
        session.verification = "running".into();
        let revision = session.revision;
        h.running = Some(Running {
            token: token.clone(),
            cancel: cancel.clone(),
        });
        (settings, revision, host.dir.join("verification.log"))
    };
    publish(&app);
    thread::spawn(move || {
        let outcome = verification::run(&settings, &log_path, cancel);
        {
            let host = app.state::<Host>();
            let mut h = lock(&host.inner);
            finish_running_check(&mut h, &token, &key, revision, outcome);
        }
        publish(&app);
    });
    Ok(())
}

pub fn request_quit(app: tauri::AppHandle, origin: &str) {
    app.state::<Arc<crate::diagnostics::Diagnostics>>()
        .record("quit_requested", serde_json::json!({ "origin": origin }));
    {
        let host = app.state::<Host>();
        let mut h = lock(&host.inner);
        if let Some(r) = &h.running {
            r.cancel.store(true, Ordering::SeqCst);
        }
        stop_watcher(&mut h);
    }
    let _ = persist(&app.state::<Host>());
    thread::spawn(move || {
        while lock(&app.state::<Host>().inner).running.is_some() {
            thread::sleep(std::time::Duration::from_millis(100));
        }
        app.exit(0);
    });
}

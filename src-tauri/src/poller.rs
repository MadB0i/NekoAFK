use crate::{
    afk,
    commands::send_windows_toast,
    model::{adapter_display_name, now, Evidence},
    state::{lock, publish, start_verification, Host},
    storage, windows,
};
use std::{fs, io::Read, thread, time::Duration};
use tauri::Manager;

const MAX_EVENT_BYTES: u64 = 16_384;
const TOAST_COOLDOWN_MS: u64 = 5_000;
const WEBHOOK_COOLDOWN_MS: u64 = 15_000;

/// Accept only queue files matching `<digits>-<digits>-<id>.json` so unrelated
/// files dropped into the queue folder are neither read nor deleted.
pub fn is_queue_filename(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".json") else {
        return false;
    };
    let mut parts = stem.splitn(3, '-');
    let (Some(ts), Some(seq), Some(source)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !ts.is_empty()
        && ts.bytes().all(|b| b.is_ascii_digit())
        && !seq.is_empty()
        && seq.bytes().all(|b| b.is_ascii_digit())
        && !source.is_empty()
        && source
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn read_bounded_event(path: &std::path::Path) -> Option<Evidence> {
    let meta = fs::symlink_metadata(path).ok()?;
    if storage::is_reparse_or_symlink(&meta) || !meta.file_type().is_file() {
        return None;
    }
    if meta.len() > MAX_EVENT_BYTES {
        return None;
    }
    let file = fs::File::open(path).ok()?;
    let mut buf = Vec::with_capacity(meta.len().min(MAX_EVENT_BYTES) as usize);
    file.take(MAX_EVENT_BYTES + 1).read_to_end(&mut buf).ok()?;
    if buf.len() as u64 > MAX_EVENT_BYTES {
        return None;
    }
    serde_json::from_slice::<Evidence>(&buf).ok()
}

pub fn poll(app: tauri::AppHandle) {
    thread::spawn(move || loop {
        let app_clone = app.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            poll_cycle(&app_clone);
        }));
        if let Err(e) = result {
            eprintln!("NekoAFK: Spool poller recovered from panic: {:?}", e);
            thread::sleep(Duration::from_millis(1000));
        }
    });
}

fn poll_cycle(app: &tauri::AppHandle) {
    let mut last_state = String::new();
    loop {
        thread::sleep(Duration::from_millis(500));
        let host = app.state::<Host>();
        let fullscreen = windows::foreground_fullscreen(app);
        let changed = {
            let mut h = lock(&host.inner);
            let changed = h.fullscreen != fullscreen;
            h.fullscreen = fullscreen;
            changed
        };
        if changed {
            windows::refresh_pin(app);
        }
        let dir = host.dir.join("bridge/queue");
        let mut auto = vec![];
        if let Ok(files) = fs::read_dir(&dir) {
            let mut files: Vec<_> = files
                .flatten()
                .filter(|e| e.file_name().to_str().is_some_and(is_queue_filename))
                .collect();
            files.sort_by_key(|e| e.file_name());
            for file in files.into_iter().take(200) {
                let path = file.path();
                if let Some(evidence) = read_bounded_event(&path) {
                    let mut h = lock(&host.inner);
                    if let Some(key) = h.engine.ingest(evidence, now()) {
                        if h.config.settings.auto_verify {
                            auto.push(key);
                        }
                    }
                }
                if fs::symlink_metadata(&path)
                    .is_ok_and(|m| !storage::is_reparse_or_symlink(&m) && m.file_type().is_file())
                {
                    let _ = fs::remove_file(&path);
                }
            }
        }
        let (toast_payload, webhook_payload) = {
            let mut h = lock(&host.inner);
            if h.dirty {
                match storage::save(&host.dir, &h.config) {
                    Ok(()) => h.dirty = false,
                    Err(_) => {
                        h.notice =
                            Some("Settings could not be saved. Check the local data folder.".into())
                    }
                }
            }
            let at = now();
            let connected = h.engine.connected(at);
            let selected = h
                .engine
                .selected
                .as_ref()
                .and_then(|k| h.engine.sessions.get(k));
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
            let mut toast = None;
            let mut webhook = None;
            if state != last_state {
                let agent = selected.map_or("Agent", |s| adapter_display_name(&s.adapter));
                let message = match state.as_str() {
                    "permission" => Some((
                        "NekoAFK — Permission needed".to_string(),
                        format!("{agent} is waiting for your approval."),
                    )),
                    "failed" if last_state != "disconnected" && !last_state.is_empty() => Some((
                        "NekoAFK — Attention needed".to_string(),
                        format!("{agent} observed a failure or failed check."),
                    )),
                    "verified" => Some((
                        "NekoAFK — Locally verified".to_string(),
                        "Your configured local check passed.".to_string(),
                    )),
                    _ => None,
                };
                if let Some((title, body)) = message {
                    if h.config.settings.notifications_enabled
                        && !h.fullscreen
                        && at.saturating_sub(h.last_toast_at) >= TOAST_COOLDOWN_MS
                    {
                        h.last_toast_at = at;
                        toast = Some((title.clone(), body.clone()));
                    }
                    if h.config.settings.webhook_enabled
                        && !h.config.settings.webhook_url.trim().is_empty()
                        && at.saturating_sub(h.last_webhook_at) >= WEBHOOK_COOLDOWN_MS
                    {
                        h.last_webhook_at = at;
                        webhook = Some((h.config.settings.webhook_url.clone(), title, body));
                    }
                }
                last_state = state;
            }
            (toast, webhook)
        };
        if let Some((title, body)) = toast_payload {
            send_windows_toast(&title, &body);
        }
        if let Some((url, title, body)) = webhook_payload {
            afk::send_webhook_async(url, title, body);
        }
        for key in auto {
            let _ = start_verification(app.clone(), key);
        }
        publish(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queue_filename_filter_accepts_only_valid_event_names() {
        assert!(is_queue_filename("1735400000000-00000001-abc-123.json"));
        assert!(is_queue_filename("1735400000000-0-claude_abc123.json"));
        assert!(!is_queue_filename("notes.json"));
        assert!(!is_queue_filename("settings.json"));
        assert!(!is_queue_filename("123-4-bad.json.tmp"));
        assert!(!is_queue_filename("123-4-../evil.json"));
    }
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod afk;
mod commands;
mod diagnostics;
mod hud_geometry;
mod model;
mod poller;
mod progress;
mod state;
mod storage;
mod verification;
mod windows;

use model::*;
use state::{lock, request_quit, stop_watcher, Host, Inner};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Listener, Manager, PhysicalPosition, WindowEvent,
};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(d) = app.try_state::<Arc<diagnostics::Diagnostics>>() {
                d.record("second_instance", serde_json::json!({}));
            }
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                let _ = commands::window_action(handle, "settings".into());
            });
        }))
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::desktop_diagnostics,
            commands::save_settings,
            commands::set_character,
            commands::set_workspace,
            commands::complete_onboarding,
            commands::detect_verification_presets,
            commands::select_session,
            commands::window_action,
            commands::start_window_drag,
            commands::install_bridge,
            commands::install_claude_hooks,
            commands::install_cursor_hooks,
            commands::install_codex_hooks,
            commands::antigravity_watcher,
            commands::test_afk_webhook,
            commands::run_verification,
            commands::cancel_verification,
            commands::get_verification_log,
            commands::open_data_folder,
            commands::pick_workspace_folder,
            commands::focus_workspace_window,
            commands::quit_app
        ])
        .setup(|app| {
            let dir = std::env::var_os("NEKOAFK_DATA_DIR")
                .map(PathBuf::from)
                .unwrap_or(app.path().app_local_data_dir()?);
            fs::create_dir_all(dir.join("bridge/queue"))?;
            let diagnostics = diagnostics::Diagnostics::start(dir.join("diagnostics"));
            app.manage(diagnostics.clone());
            let panic_diagnostics = diagnostics.clone();
            let previous_hook = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                // Strictly redact file paths, payloads, and panic messages to prevent
                // leaking private workspace data into local lifecycle diagnostics.
                panic_diagnostics.record(
                    "rust_panic",
                    serde_json::json!({
                        "line": info.location().map(|l| l.line()),
                        "has_location": info.location().is_some(),
                    }),
                );
                previous_hook(info);
            }));
            let js_diagnostics = diagnostics.clone();
            app.listen("neko:runtime-fault", move |event| {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(event.payload()) {
                    js_diagnostics.js_fault(
                        value["surface"].as_str().unwrap_or(""),
                        value["kind"].as_str().unwrap_or(""),
                    );
                }
            });
            let (config, notice) = storage::load(&dir);
            app.manage(Host {
                published: Mutex::new(None),
                inner: Mutex::new(Inner {
                    config: config.clone(),
                    engine: Engine::default(),
                    notice,
                    running: None,
                    dirty: false,
                    fullscreen: false,
                    watcher: None,
                    last_toast_at: 0,
                    last_webhook_at: 0,
                }),
                dir,
            });
            let monitors = app.available_monitors()?;
            for mut window_config in app.config().app.windows.clone() {
                if let Some(p) = config
                    .placements
                    .get(&window_config.label)
                    .filter(|p| p.width > 0 && p.height > 0)
                {
                    let factor = monitors
                        .iter()
                        .find(|m| {
                            let pos = m.position();
                            let size = m.size();
                            p.x >= pos.x
                                && p.y >= pos.y
                                && (p.x as i64) < pos.x as i64 + size.width as i64
                                && (p.y as i64) < pos.y as i64 + size.height as i64
                        })
                        .or(monitors.first())
                        .map_or(1., |m| m.scale_factor());
                    window_config.width = (p.width.min(2000) as f64 / factor)
                        .max(window_config.min_width.unwrap_or(1.))
                        .min(window_config.max_width.unwrap_or(2000.));
                    window_config.height = (p.height.min(1600) as f64 / factor)
                        .max(window_config.min_height.unwrap_or(1.))
                        .min(window_config.max_height.unwrap_or(1600.));
                }
                let window =
                    tauri::WebviewWindowBuilder::from_config(app.handle(), &window_config)?
                        .build()?;
                #[cfg(windows)]
                if diagnostics::attach(&window, diagnostics.clone()).is_err() {
                    diagnostics.record(
                        "webview_dispatch_failed",
                        serde_json::json!({ "surface": window.label() }),
                    );
                }
            }
            for (label, p) in &config.placements {
                if let Some(w) = app.get_webview_window(label) {
                    if p.width > 0 && p.height > 0 {
                        let _ = w.set_position(PhysicalPosition::new(p.x, p.y));
                    }
                }
            }
            if !config.placements.contains_key("settings") {
                if let Some(w) = app.get_webview_window("settings") {
                    let _ = w.center();
                }
            }
            if !config.placements.contains_key("neko") {
                if let Some(w) = app.get_webview_window("neko") {
                    if let (Ok(Some(m)), Ok(size)) = (w.primary_monitor(), w.outer_size()) {
                        let a = m.work_area();
                        let margin = (24. * m.scale_factor()) as i32;
                        let _ = w.set_position(PhysicalPosition::new(
                            a.position.x + a.size.width as i32 - size.width as i32 - margin,
                            a.position.y + a.size.height as i32 - size.height as i32 - margin,
                        ));
                    }
                }
            }
            let items: Vec<MenuItem<_>> = [
                ("recover", "Show companion and dock"),
                ("focus-workspace", "Focus workspace IDE"),
                ("toggle-neko", "Show / hide companion"),
                ("toggle-dock", "Show / hide telemetry"),
                ("toggle-hud", "Show / hide progress HUD"),
                ("toggle-notifications", "Toggle AFK notifications"),
                ("toggle-top", "Toggle always on top"),
                ("toggle-click-through", "Toggle companion click-through"),
                ("settings", "Settings"),
                ("quit", "Quit NekoAFK"),
            ]
            .iter()
            .map(|(id, label)| MenuItem::with_id(app, *id, *label, true, None::<&str>))
            .collect::<Result<_, _>>()?;
            let refs: Vec<&dyn tauri::menu::IsMenuItem<_>> = items
                .iter()
                .map(|i| i as &dyn tauri::menu::IsMenuItem<_>)
                .collect();
            let menu = Menu::with_items(app, &refs)?;
            TrayIconBuilder::with_id("neko-tray")
                .icon(
                    app.default_window_icon()
                        .ok_or("Application icon missing")?
                        .clone(),
                )
                .tooltip("NekoAFK")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    if event.id.as_ref() == "quit" {
                        request_quit(app.clone(), "tray");
                    } else {
                        let _ = commands::window_action(app.clone(), event.id.as_ref().into());
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if matches!(
                        event,
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        }
                    ) {
                        let _ =
                            commands::window_action(tray.app_handle().clone(), "recover".into());
                    }
                })
                .build(app)?;
            windows::apply(app.handle(), !config.placements.contains_key("neko"))?;
            let open_settings = {
                let host = app.state::<Host>();
                let h = lock(&host.inner);
                h.notice.is_some() || !h.config.settings.onboarding_completed
            };
            if open_settings {
                let _ = commands::window_action(app.handle().clone(), "settings".into());
            }
            poller::poll(app.handle().clone());
            Ok(())
        })
        .on_window_event(|w, event| {
            let app = w.app_handle();
            let label = w.label();
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    if let Some(d) = app.try_state::<Arc<diagnostics::Diagnostics>>() {
                        d.record(
                            "window_close_to_hide",
                            serde_json::json!({ "surface": label }),
                        );
                    }
                    api.prevent_close();
                    if label == "settings" {
                        let _ = w.hide();
                        windows::refresh_pin(app);
                    } else {
                        let _ = commands::window_action(
                            app.clone(),
                            if label == "neko" {
                                "hide-neko"
                            } else if label == "hud" {
                                "hide-hud"
                            } else {
                                "hide-dock"
                            }
                            .into(),
                        );
                    }
                }
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                    if label == "hud" {
                        return;
                    }
                    if label == "neko" {
                        windows::follow_hud(app);
                    }
                    if !w.is_visible().unwrap_or(false) || w.is_minimized().unwrap_or(false) {
                        return;
                    }
                    if let (Ok(p), Ok(size)) = (w.outer_position(), w.inner_size()) {
                        if size.width == 0 || size.height == 0 {
                            return;
                        }
                        if let Some(host) = app.try_state::<Host>() {
                            let mut h = lock(&host.inner);
                            h.config.placements.insert(
                                label.into(),
                                Placement {
                                    x: p.x,
                                    y: p.y,
                                    width: size.width,
                                    height: size.height,
                                },
                            );
                            h.dirty = true;
                        }
                    }
                    if label == "neko" {
                        windows::follow(app);
                    } else if label == "telemetry" {
                        windows::follow_hud(app);
                    }
                }
                WindowEvent::ScaleFactorChanged { .. } => {
                    if label == "neko" {
                        windows::follow(app);
                    } else if label == "hud" {
                        windows::follow_hud(app);
                    }
                }
                WindowEvent::Focused(focused) if label == "settings" => {
                    windows::refresh_pin(app);
                    if *focused {
                        let _ = windows::raise_settings(app);
                    }
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("NekoAFK could not start")
        .run(|app, event| match event {
            tauri::RunEvent::ExitRequested { code, .. } => {
                if let Some(d) = app.try_state::<Arc<diagnostics::Diagnostics>>() {
                    d.record("host_exit_requested", serde_json::json!({ "code": code }));
                }
            }
            tauri::RunEvent::Exit => {
                if let Some(host) = app.try_state::<Host>() {
                    stop_watcher(&mut lock(&host.inner));
                }
                if let Some(d) = app.try_state::<Arc<diagnostics::Diagnostics>>() {
                    d.exited();
                }
            }
            _ => {}
        });
}

#[cfg(test)]
mod startup_tests {
    #[test]
    fn accepted_cancellation_wins_publication_and_results_stay_bound_to_the_checked_session() {
        use super::*;
        use std::sync::atomic::AtomicBool;
        for cancelled in [false, true] {
            let at = now();
            let mut engine = Engine::default();
            for id in ["checked", "selected"] {
                engine.ingest(
                    serde_json::from_value(serde_json::json!({
                        "version": 1, "adapter": "opencode", "id": id, "source": "source",
                        "timestamp": at, "workspace": "D:/workspace", "session": id, "kind": "claimed"
                    }))
                    .unwrap(),
                    at,
                );
            }
            let checked = engine
                .sessions
                .values()
                .find(|s| s.id == "checked")
                .unwrap()
                .key
                .clone();
            let selected = engine
                .sessions
                .values()
                .find(|s| s.id == "selected")
                .unwrap()
                .key
                .clone();
            let revision = engine.sessions[&checked].revision;
            engine.selected = Some(selected.clone());
            let mut h = Inner {
                config: Config::default(),
                engine,
                notice: None,
                running: Some(state::Running {
                    token: "current".into(),
                    cancel: Arc::new(AtomicBool::new(cancelled)),
                }),
                dirty: false,
                fullscreen: false,
                watcher: None,
                last_toast_at: 0,
                last_webhook_at: 0,
            };
            let success = || verification::Outcome {
                passed: true,
                inconclusive: false,
                detail: "Computed success".into(),
            };
            state::finish_running_check(&mut h, "stale", &checked, revision, success());
            assert!(h.running.is_some());
            state::finish_running_check(&mut h, "current", &checked, revision, success());
            assert!(h.running.is_none());
            assert_eq!(
                h.engine.sessions[&checked].state,
                if cancelled {
                    "inconclusive"
                } else {
                    "verified"
                }
            );
            assert_eq!(h.engine.sessions[&selected].verification, "not_run");
            assert_eq!(h.engine.selected, Some(selected));
        }
    }
    #[test]
    fn pending_permission_does_not_hide_selected_source_disconnection() {
        use super::*;
        let at = now();
        let mut engine = Engine::default();
        for (source, session, kind) in [
            ("offline", "waiting", "permission"),
            ("online", "working", "active"),
        ] {
            let evidence = serde_json::from_value(serde_json::json!({
                "version": 1, "adapter": "opencode", "id": session, "source": source,
                "timestamp": at, "workspace": "D:/workspace", "session": session, "kind": kind, "request": "question"
            }))
            .unwrap();
            engine.ingest(evidence, at);
        }
        engine.sources.insert("offline".into(), at - 45_001);
        let host = Host {
            inner: Mutex::new(Inner {
                config: Config::default(),
                engine,
                notice: None,
                running: None,
                dirty: false,
                fullscreen: false,
                watcher: None,
                last_toast_at: 0,
                last_webhook_at: 0,
            }),
            published: Mutex::new(None),
            dir: PathBuf::new(),
        };
        let snap = state::snapshot(&host);
        assert!(snap.connected);
        assert!(!snap.selected_connected);
        assert_eq!(snap.selected_state, "permission");
    }
    #[test]
    #[cfg(windows)]
    fn native_drag_coordinates_preserve_signed_monitor_positions() {
        for (x, y) in [(-1500, 700), (1000, -900), (0, 0), (30000, 30000)] {
            let packed = crate::windows::pack_drag_position(x, y) as u32;
            assert_eq!(packed as u16 as i16 as i32, x);
            assert_eq!((packed >> 16) as u16 as i16 as i32, y);
        }
    }
    #[test]
    fn configured_webviews_wait_for_managed_command_state() {
        let config: tauri::Config =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(config.app.windows.len(), 4);
        for label in ["neko", "telemetry", "settings", "hud"] {
            assert!(config.app.windows.iter().any(|w| w.label == label));
        }
        assert!(
            config.app.windows.iter().all(|w| !w.create),
            "Automatic webviews load before setup registers Host; create them after manage()"
        );
    }
}

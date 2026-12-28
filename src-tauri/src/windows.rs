use crate::{
    hud_geometry,
    model::Placement,
    state::{lock, Host},
};
use tauri::{Manager, PhysicalPosition, PhysicalSize};

pub fn apply_theme(app: &tauri::AppHandle, color_scheme: &str) {
    let theme = match color_scheme {
        "dark" => Some(tauri::Theme::Dark),
        "light" => Some(tauri::Theme::Light),
        _ => None,
    };
    for label in ["settings", "telemetry", "hud", "neko"] {
        if let Some(w) = app.get_webview_window(label) {
            let _ = w.set_theme(theme);
        }
    }
}

fn is_dark_active(window: &tauri::WebviewWindow, color_scheme: &str) -> bool {
    match color_scheme {
        "dark" => true,
        "light" => false,
        _ => matches!(window.theme(), Ok(tauri::Theme::Dark)),
    }
}

pub fn follow(app: &tauri::AppHandle) {
    follow_dock(app);
    follow_hud(app);
}

pub fn follow_hud(app: &tauri::AppHandle) {
    let (Some(cat), Some(hud)) = (
        app.get_webview_window("neko"),
        app.get_webview_window("hud"),
    ) else {
        return;
    };
    let host = app.state::<Host>();
    let (s, fullscreen) = {
        let h = lock(&host.inner);
        (h.config.settings.clone(), h.fullscreen)
    };
    let settings_active = app
        .get_webview_window("settings")
        .is_some_and(|w| w.is_visible().unwrap_or(false));
    let visible = s.hud_enabled
        && s.neko_visible
        && !fullscreen
        && !settings_active
        && !cat.is_minimized().unwrap_or(false);
    if let (Ok(p), Ok(size), Ok(Some(m))) = (
        cat.outer_position(),
        cat.outer_size(),
        cat.current_monitor(),
    ) {
        let factor = m.scale_factor();
        let height = if s.hud_collapsed { 72. } else { 136. };
        let target = PhysicalSize::new(
            (248. * factor).round() as u32,
            (height * factor).round() as u32,
        );
        if hud.inner_size().ok() != Some(target) {
            let _ = hud.set_size(target);
        }
        let area = m.work_area();
        let cat_rect = Placement {
            x: p.x,
            y: p.y,
            width: size.width,
            height: size.height,
        };
        let area_rect = Placement {
            x: area.position.x,
            y: area.position.y,
            width: area.size.width,
            height: area.size.height,
        };
        let dock = app
            .get_webview_window("telemetry")
            .filter(|w| w.is_visible().unwrap_or(false))
            .and_then(|w| Some((w.outer_position().ok()?, w.outer_size().ok()?)))
            .map(|(p, s)| Placement {
                x: p.x,
                y: p.y,
                width: s.width,
                height: s.height,
            });
        let (x, y) = hud_geometry::position(
            &cat_rect,
            target.width,
            target.height,
            &area_rect,
            dock.as_ref(),
            (12. * factor).round() as i32,
        );
        let position = PhysicalPosition::new(x, y);
        if hud.outer_position().ok() != Some(position) {
            let _ = hud.set_position(position);
        }
    }
    let _ = hud.set_ignore_cursor_events(s.click_through);
    let pinned = s.always_on_top && !fullscreen && !settings_active;
    if hud.is_always_on_top().ok() != Some(pinned) {
        let _ = hud.set_always_on_top(pinned);
    }
    if hud.is_visible().ok() != Some(visible) {
        let _ = if visible { hud.show() } else { hud.hide() };
    }
}

pub fn follow_dock(app: &tauri::AppHandle) {
    if !lock(&app.state::<Host>().inner).config.settings.attached {
        return;
    }
    let Some(neko) = app.get_webview_window("neko") else {
        return;
    };
    let Some(dock) = app.get_webview_window("telemetry") else {
        return;
    };
    if let (Ok(p), Ok(n), Ok(d), Ok(Some(m))) = (
        neko.outer_position(),
        neko.outer_size(),
        dock.outer_size(),
        neko.current_monitor(),
    ) {
        let area = m.work_area();
        let gap = (12. * m.scale_factor()) as i32;
        let left = p.x - d.width as i32 - gap;
        let x = if left >= area.position.x {
            left
        } else {
            p.x + n.width as i32 + gap
        };
        let x = x.clamp(
            area.position.x,
            (area.position.x + area.size.width as i32 - d.width as i32).max(area.position.x),
        );
        let y = (p.y + n.height as i32 - d.height as i32).clamp(
            area.position.y,
            (area.position.y + area.size.height as i32 - d.height as i32).max(area.position.y),
        );
        if dock.outer_position().ok() != Some(PhysicalPosition::new(x, y)) {
            let _ = dock.set_position(PhysicalPosition::new(x, y));
        }
    }
}

pub fn recover(app: &tauri::AppHandle, label: &str) {
    let Some(w) = app.get_webview_window(label) else {
        return;
    };
    if let (Ok(p), Ok(size), Ok(monitors)) =
        (w.outer_position(), w.outer_size(), w.available_monitors())
    {
        let fits = monitors.iter().any(|m| {
            let a = m.work_area();
            p.x >= a.position.x
                && p.y >= a.position.y
                && p.x as i64 + size.width as i64 <= a.position.x as i64 + a.size.width as i64
                && p.y as i64 + size.height as i64 <= a.position.y as i64 + a.size.height as i64
        });
        if !fits {
            if let Some(m) = monitors.iter().min_by_key(|m| {
                let a = m.work_area();
                let cx = p.x as i64 + size.width as i64 / 2;
                let cy = p.y as i64 + size.height as i64 / 2;
                let dx = cx - (a.position.x as i64 + a.size.width as i64 / 2);
                let dy = cy - (a.position.y as i64 + a.size.height as i64 / 2);
                dx * dx + dy * dy
            }) {
                let a = m.work_area();
                let width = size.width.min(a.size.width);
                let height = size.height.min(a.size.height);
                let inner = w.inner_size().unwrap_or(size);
                let _ = w.set_size(PhysicalSize::new(
                    width.saturating_sub(size.width.saturating_sub(inner.width)),
                    height.saturating_sub(size.height.saturating_sub(inner.height)),
                ));
                let _ = w.set_position(PhysicalPosition::new(
                    p.x.clamp(a.position.x, a.position.x + (a.size.width - width) as i32),
                    p.y.clamp(a.position.y, a.position.y + (a.size.height - height) as i32),
                ));
            }
        }
    }
}

pub fn refresh_pin(app: &tauri::AppHandle) {
    let Some(host) = app.try_state::<Host>() else {
        return;
    };
    let (s, fullscreen) = {
        let h = lock(&host.inner);
        (h.config.settings.clone(), h.fullscreen)
    };
    let settings_active = app
        .get_webview_window("settings")
        .is_some_and(|w| w.is_visible().unwrap_or(false));
    let mut changed = false;
    for (label, pinned) in [
        ("neko", s.always_on_top),
        ("telemetry", s.dock_pinned),
        ("hud", s.always_on_top),
    ] {
        if let Some(w) = app.get_webview_window(label) {
            let desired = pinned && !settings_active && !fullscreen;
            if w.is_always_on_top().ok() != Some(desired) {
                let _ = w.set_always_on_top(desired);
                changed = true;
            }
        }
    }
    if settings_active && changed {
        if let Some(w) = app.get_webview_window("settings") {
            let _ = w.set_focus();
        }
    }
    follow_hud(app);
}

pub fn foreground_fullscreen(app: &tauri::AppHandle) -> bool {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetAncestor, GetClassNameW, GetForegroundWindow, GetWindowRect, IsIconic, GA_ROOT,
        };
        let foreground = GetAncestor(GetForegroundWindow(), GA_ROOT);
        if foreground.is_null() || IsIconic(foreground) != 0 {
            return false;
        }
        if ["neko", "telemetry", "settings", "hud"]
            .iter()
            .filter_map(|l| app.get_webview_window(l))
            .any(|w| w.hwnd().is_ok_and(|h| std::ptr::eq(h.0, foreground)))
        {
            return false;
        }
        let mut class = [0u16; 128];
        let n = GetClassNameW(foreground, class.as_mut_ptr(), class.len() as i32);
        if [
            "Progman",
            "WorkerW",
            "Shell_TrayWnd",
            "Shell_SecondaryTrayWnd",
        ]
        .contains(&String::from_utf16_lossy(&class[..n.max(0) as usize]).as_str())
        {
            return false;
        }
        let mut rect = std::mem::zeroed();
        if GetWindowRect(foreground, &mut rect) == 0 {
            return false;
        }
        app.available_monitors()
            .unwrap_or_default()
            .iter()
            .any(|m| {
                let p = m.position();
                let s = m.size();
                (rect.left - p.x).abs() <= 2
                    && (rect.top - p.y).abs() <= 2
                    && (rect.right as i64 - p.x as i64 - s.width as i64).abs() <= 2
                    && (rect.bottom as i64 - p.y as i64 - s.height as i64).abs() <= 2
            })
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        false
    }
}

pub fn raise_settings(app: &tauri::AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        let app_handle = app.clone();
        app.run_on_main_thread(move || {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                SetWindowPos, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
            };
            if let Some(w) = app_handle.get_webview_window("settings") {
                if w.is_visible().unwrap_or(false) {
                    if let Ok(hwnd) = w.hwnd() {
                        unsafe {
                            SetWindowPos(
                                hwnd.0 as _,
                                HWND_TOP,
                                0,
                                0,
                                0,
                                0,
                                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
                            );
                        }
                    }
                }
            }
        })
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn apply(app: &tauri::AppHandle, resize: bool) -> Result<(), String> {
    let (s, fullscreen) = {
        let host = app.state::<Host>();
        let h = lock(&host.inner);
        (h.config.settings.clone(), h.fullscreen)
    };
    apply_theme(app, &s.color_scheme);
    let settings_active = app
        .get_webview_window("settings")
        .is_some_and(|w| w.is_visible().unwrap_or(false));
    for (label, visible) in [("neko", s.neko_visible), ("telemetry", s.dock_visible)] {
        let w = app
            .get_webview_window(label)
            .ok_or("Native window missing")?;
        let pinned = !settings_active
            && !fullscreen
            && if label == "neko" {
                s.always_on_top
            } else {
                s.dock_pinned
            };
        if w.is_always_on_top().ok() != Some(pinned) {
            w.set_always_on_top(pinned).map_err(|e| e.to_string())?;
        }
        if label == "neko" && resize {
            w.set_size(tauri::LogicalSize::new(240. * s.scale, 240. * s.scale))
                .map_err(|e| e.to_string())?;
        }
        if label == "neko" {
            w.set_ignore_cursor_events(s.click_through)
                .map_err(|e| e.to_string())?;
            let dark = is_dark_active(&w, &s.color_scheme);
            let bg = if s.transparent {
                tauri::window::Color(0, 0, 0, 0)
            } else if dark {
                tauri::window::Color(28, 27, 24, 255)
            } else {
                tauri::window::Color(248, 247, 244, 255)
            };
            w.set_background_color(Some(bg))
                .map_err(|e| e.to_string())?;
        }
        if label == "telemetry" {
            let factor = w.scale_factor().map_err(|e| e.to_string())?;
            let size = w.inner_size().map_err(|e| e.to_string())?;
            let height = size.height as f64 / factor;
            if s.dock_collapsed && height > 113. || !s.dock_collapsed && height < 300. {
                w.set_size(tauri::LogicalSize::new(
                    size.width as f64 / factor,
                    if s.dock_collapsed { 112. } else { 540. },
                ))
                .map_err(|e| e.to_string())?;
            }
        }
        if visible && w.is_minimized().unwrap_or(false) {
            w.unminimize().map_err(|e| e.to_string())?;
        }
        recover(app, label);
        if w.is_visible().unwrap_or(false) != visible {
            if visible { w.show() } else { w.hide() }.map_err(|e| e.to_string())?;
        }
    }
    follow(app);
    Ok(())
}

#[cfg(windows)]
pub fn pack_drag_position(x: i32, y: i32) -> isize {
    ((x as u16 as u32) | ((y as u16 as u32) << 16)) as isize
}

/// Attempt to bring an IDE or terminal window matching the workspace folder name
/// to the foreground without spawning external commands.
pub fn focus_workspace_window(app: &tauri::AppHandle, workspace: &str) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{HWND, LPARAM};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetWindowTextLengthW, GetWindowTextW, IsIconic, IsWindowVisible,
            SetForegroundWindow, ShowWindow, SW_RESTORE,
        };
        let needle = workspace
            .rsplit(['/', '\\'])
            .find(|v| !v.is_empty())
            .unwrap_or("")
            .to_ascii_lowercase();
        if needle.is_empty() {
            return false;
        }
        let own: Vec<isize> = ["neko", "telemetry", "settings", "hud"]
            .iter()
            .filter_map(|l| app.get_webview_window(l))
            .filter_map(|w| w.hwnd().ok().map(|h| h.0 as isize))
            .collect();
        struct Search {
            needle: String,
            own: Vec<isize>,
            found: HWND,
        }
        unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> i32 {
            let state = &mut *(lparam as *mut Search);
            if state.own.contains(&(hwnd as isize)) || IsWindowVisible(hwnd) == 0 {
                return 1;
            }
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 || len > 512 {
                return 1;
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if copied <= 0 {
                return 1;
            }
            let title = String::from_utf16_lossy(&buf[..copied as usize]).to_ascii_lowercase();
            if title.contains(&state.needle) {
                state.found = hwnd;
                return 0;
            }
            1
        }
        let mut search = Search {
            needle,
            own,
            found: std::ptr::null_mut(),
        };
        unsafe {
            EnumWindows(Some(callback), &mut search as *mut _ as LPARAM);
            if !search.found.is_null() {
                if IsIconic(search.found) != 0 {
                    ShowWindow(search.found, SW_RESTORE);
                }
                return SetForegroundWindow(search.found) != 0;
            }
        }
        false
    }
    #[cfg(not(windows))]
    {
        let _ = (app, workspace);
        false
    }
}

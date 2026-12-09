use crate::config::{save_config, save_config_async, PlaybackBookmark, ShortcutAction};
use crate::player_js;
use crate::state::{build_snapshot, format_time, AppState, EpisodeListState, PendingRestore};
use serde::Deserialize;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

pub const PLAYER_LABEL: &str = "player";
pub const CONTROL_LABEL: &str = "control";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerPlaybackInfo {
    pub url: String,
    pub title: String,
    pub has_video: bool,
    #[serde(default)]
    pub is_playing: bool,
    pub current_time: f64,
    pub duration: f64,
    pub volume: f64,
    pub muted: bool,
    #[serde(default)]
    pub web_fullscreen: bool,
    #[serde(default)]
    pub danmaku_enabled: bool,
    #[serde(default)]
    pub episodes: Option<EpisodeListState>,
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn persist_and_sync(app: &AppHandle, cfg: crate::config::AppConfig) {
    save_config_async(app, cfg.clone());
    crate::github_sync::stage_sync_snapshot(app, &cfg);
}

pub fn get_player(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(PLAYER_LABEL)
}

pub fn get_control(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(CONTROL_LABEL)
}

pub fn emit_state(app: &AppHandle) {
    let state = app.state::<AppState>();
    let snapshot = {
        let mut guard = state.0.lock().unwrap();
        guard.last_ui_emit_ms = now_unix_ms();
        build_snapshot(&guard)
    };
    let _ = app.emit_to(CONTROL_LABEL, "state-updated", snapshot);
}

pub fn eval_player(app: &AppHandle, js: &str) {
    if let Some(player) = get_player(app) {
        let _ = player.eval(js);
    }
}

pub fn show_player_osd(app: &AppHandle, msg: &str) {
    let script = player_js::show_osd_script(msg);
    eval_player(app, &script);
}

pub fn sync_player_drag_mode(app: &AppHandle) {
    let can_drag = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        !guard.config.decorations && !guard.click_through && !guard.fullscreen
    };
    let script = player_js::set_borderless_drag_script(can_drag);
    eval_player(app, &script);
}

#[cfg(target_os = "windows")]
pub async fn eval_player_json<T: for<'de> Deserialize<'de>>(
    app: &AppHandle,
    script: &str,
) -> Option<T> {
    use webview2_com::ExecuteScriptCompletedHandler;
    use windows::core::HSTRING;

    let player = get_player(app)?;
    let (tx, rx) = tokio::sync::oneshot::channel::<String>();
    let js = HSTRING::from(script);

    let schedule_res = player.with_webview(move |wv| unsafe {
        let Ok(core) = wv.controller().CoreWebView2() else {
            return;
        };
        let mut tx_opt = Some(tx);
        let handler = ExecuteScriptCompletedHandler::create(Box::new(move |_err, res| {
            if let Some(sender) = tx_opt.take() {
                let _ = sender.send(res);
            }
            Ok(())
        }));
        let _ = core.ExecuteScript(&js, &handler);
    });

    if schedule_res.is_err() {
        return None;
    }

    let raw_json = tokio::time::timeout(Duration::from_millis(450), rx)
        .await
        .ok()?
        .ok()?;
    serde_json::from_str::<T>(&raw_json).ok()
}

#[cfg(not(target_os = "windows"))]
pub async fn eval_player_json<T: for<'de> Deserialize<'de>>(
    _app: &AppHandle,
    _script: &str,
) -> Option<T> {
    None
}

pub async fn query_player_playback_info(app: &AppHandle) -> Option<PlayerPlaybackInfo> {
    eval_player_json::<PlayerPlaybackInfo>(app, player_js::query_playback_info_script()).await
}

#[cfg(target_os = "windows")]
pub fn apply_windows_opacity(window: &WebviewWindow, opacity: f64, click_through: bool) {
    use windows::Win32::Foundation::{COLORREF, HWND};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongW, SetLayeredWindowAttributes, SetWindowLongW, GWL_EXSTYLE, LWA_ALPHA,
        WS_EX_LAYERED,
    };

    let Ok(raw_hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(raw_hwnd.0);
    let clamped = opacity.clamp(0.0, 1.0);
    let alpha = (clamped * 255.0).round() as u8;

    unsafe {
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        if clamped < 0.999 || click_through {
            let new_style = ex_style | (WS_EX_LAYERED.0 as i32);
            if new_style != ex_style {
                SetWindowLongW(hwnd, GWL_EXSTYLE, new_style);
            }
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA);
        } else {
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
            let new_style = ex_style & !(WS_EX_LAYERED.0 as i32);
            if new_style != ex_style {
                SetWindowLongW(hwnd, GWL_EXSTYLE, new_style);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_windows_opacity(_window: &WebviewWindow, _opacity: f64, _click_through: bool) {}

/// Disable Windows 11 DWM border & default corner frame so transparent CSS-rounded windows
/// have zero gray/white outer frame artifacts.
#[cfg(target_os = "windows")]
pub fn disable_windows_dwm_border(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    };
    if let Ok(raw_hwnd) = window.hwnd() {
        let hwnd = HWND(raw_hwnd.0);
        unsafe {
            let color_none = DWMWA_COLOR_NONE;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                &color_none as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );
            let corner = DWMWCP_DONOTROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner as *const _ as *const _,
                std::mem::size_of_val(&corner) as u32,
            );
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn disable_windows_dwm_border(_window: &WebviewWindow) {}

#[cfg(target_os = "windows")]
pub fn restore_windows_dwm_border(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT,
    };
    if let Ok(raw_hwnd) = window.hwnd() {
        let hwnd = HWND(raw_hwnd.0);
        unsafe {
            let color_default = DWMWA_COLOR_DEFAULT;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                &color_default as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );
            let corner = DWMWCP_DEFAULT;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner as *const _ as *const _,
                std::mem::size_of_val(&corner) as u32,
            );
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn restore_windows_dwm_border(_window: &WebviewWindow) {}

#[cfg(target_os = "windows")]
pub fn apply_windows_borderless_transparency(window: &WebviewWindow, enabled: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Controller2, COREWEBVIEW2_COLOR,
    };
    use windows::core::Interface;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmEnableBlurBehindWindow, DWM_BB_BLURREGION, DWM_BB_ENABLE, DWM_BLURBEHIND,
    };
    use windows::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject};

    if enabled {
        if let Ok(raw_hwnd) = window.hwnd() {
            let hwnd = HWND(raw_hwnd.0);
            unsafe {
                let region = CreateRectRgn(0, 0, -1, -1);
                let bb = DWM_BLURBEHIND {
                    dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
                    fEnable: true.into(),
                    hRgnBlur: region,
                    fTransitionOnMaximized: false.into(),
                };
                let _ = DwmEnableBlurBehindWindow(hwnd, &bb);
                let _ = DeleteObject(region.into());
            }
        }
    }

    let _ = window.with_webview(move |wv| unsafe {
        if let Ok(ctrl2) = wv.controller().cast::<ICoreWebView2Controller2>() {
            let color = if enabled {
                COREWEBVIEW2_COLOR {
                    R: 0,
                    G: 0,
                    B: 0,
                    A: 0,
                }
            } else {
                COREWEBVIEW2_COLOR {
                    R: 15,
                    G: 15,
                    B: 20,
                    A: 255,
                }
            };
            let _ = ctrl2.SetDefaultBackgroundColor(color);
        }
    });
}

#[cfg(not(target_os = "windows"))]
pub fn apply_windows_borderless_transparency(_window: &WebviewWindow, _enabled: bool) {}

#[cfg(target_os = "windows")]
pub fn clear_layered_alpha_for_per_pixel_composition(
    window: &WebviewWindow,
    click_through: bool,
) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetLayeredWindowAttributes, GetWindowLongW, SetWindowLongW, GWL_EXSTYLE,
        LAYERED_WINDOW_ATTRIBUTES_FLAGS, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };

    let Ok(raw_hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(raw_hwnd.0);
    unsafe {
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        let layered_bit = WS_EX_LAYERED.0 as i32;
        let transparent_bit = WS_EX_TRANSPARENT.0 as i32;

        if click_through {
            // SetLayeredWindowAttributes(LWA_ALPHA) disables DWM per-pixel alpha compositing.
            // If LWA is active, toggle WS_EX_LAYERED off and back on (without calling
            // SetLayeredWindowAttributes) so DirectComposition per-pixel alpha and
            // click-through (WS_EX_LAYERED | WS_EX_TRANSPARENT) both work together.
            let mut flags = LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
            let has_lwa = (ex_style & layered_bit) != 0
                && GetLayeredWindowAttributes(hwnd, None, None, Some(&mut flags)).is_ok();
            if has_lwa {
                let without_layered = (ex_style & !layered_bit) | transparent_bit;
                SetWindowLongW(hwnd, GWL_EXSTYLE, without_layered);
                SetWindowLongW(hwnd, GWL_EXSTYLE, without_layered | layered_bit);
            } else {
                let desired = ex_style | layered_bit | transparent_bit;
                if desired != ex_style {
                    SetWindowLongW(hwnd, GWL_EXSTYLE, desired);
                }
            }
        } else {
            let desired = ex_style & !(layered_bit | transparent_bit);
            if desired != ex_style {
                SetWindowLongW(hwnd, GWL_EXSTYLE, desired);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn clear_layered_alpha_for_per_pixel_composition(
    _window: &WebviewWindow,
    _click_through: bool,
) {
}

#[cfg(target_os = "windows")]
pub fn clear_windows_region(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::SetWindowRgn;

    if let Ok(raw_hwnd) = window.hwnd() {
        unsafe {
            let _ = SetWindowRgn(HWND(raw_hwnd.0), None, true);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn clear_windows_region(_window: &WebviewWindow) {}

pub fn apply_player_borderless_effects(app: &AppHandle) {
    let (decorations, fullscreen, radius, feather, opacity, click_through) = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        (
            guard.config.decorations,
            guard.fullscreen,
            guard.config.borderless_radius,
            guard.config.borderless_feather,
            guard.config.opacity,
            guard.click_through,
        )
    };
    let is_borderless = !decorations && !fullscreen;
    let effective_radius = if is_borderless { radius } else { 0 };
    let effective_feather = if is_borderless { feather } else { 0 };
    let borderless_transparent = effective_radius > 0 || effective_feather > 0;

    if let Some(player) = get_player(app) {
        if borderless_transparent {
            // Keep per-pixel alpha compositing active for both normal and click-through modes.
            // Never call SetLayeredWindowAttributes(LWA_ALPHA) here; apply opacity via CSS instead.
            clear_layered_alpha_for_per_pixel_composition(&player, click_through);
            clear_windows_region(&player);
            apply_windows_borderless_transparency(&player, true);
        } else {
            apply_windows_borderless_transparency(&player, false);
            apply_windows_opacity(&player, opacity, click_through);
            clear_windows_region(&player);
        }
    }

    if borderless_transparent {
        eval_player(
            app,
            &player_js::set_borderless_style_script(effective_radius, effective_feather, opacity),
        );
    } else {
        eval_player(app, &player_js::set_borderless_style_script(0, 0, 1.0));
    }
}

/// Ensure the control panel stays above the player window (even when player is fullscreen/topmost)
/// without stealing keyboard/mouse focus unless explicitly activated.
pub fn raise_control_above_player(app: &AppHandle) {
    let Some(control) = get_control(app) else {
        return;
    };
    if !control.is_visible().unwrap_or(false) {
        return;
    }
    let _ = control.set_always_on_top(true);
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        };
        if let Ok(raw_hwnd) = control.hwnd() {
            unsafe {
                let _ = SetWindowPos(
                    HWND(raw_hwnd.0),
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }
}

pub fn set_always_on_top(app: &AppHandle, enabled: bool) -> Result<(), String> {
    if let Some(player) = get_player(app) {
        player
            .set_always_on_top(enabled)
            .map_err(|e| format!("设置置顶失败: {e}"))?;
    }
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.config.always_on_top = enabled;
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    show_player_osd(
        app,
        if enabled {
            "📌 窗口置顶: 已开启"
        } else {
            "📌 窗口置顶: 已关闭"
        },
    );
    raise_control_above_player(app);
    emit_state(app);
    Ok(())
}

pub fn set_click_through(app: &AppHandle, enabled: bool) -> Result<(), String> {
    if let Some(player) = get_player(app) {
        player
            .set_ignore_cursor_events(enabled)
            .map_err(|e| format!("设置鼠标穿透失败: {e}"))?;
    }

    let toggle_key = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.click_through = enabled;
        guard
            .config
            .shortcuts
            .get(&ShortcutAction::ToggleClickThrough)
            .and_then(|list| list.first())
            .cloned()
            .unwrap_or_default()
    };

    let msg = if enabled {
        if toggle_key.is_empty() {
            "🖱 鼠标穿透: 已开启 (可在托盘或控制台恢复)".to_string()
        } else {
            format!("🖱 鼠标穿透: 已开启 (按 {toggle_key} 恢复)")
        }
    } else {
        "🖱 鼠标穿透: 已关闭".to_string()
    };
    show_player_osd(app, &msg);
    sync_player_drag_mode(app);
    apply_player_borderless_effects(app);
    emit_state(app);
    Ok(())
}

pub fn set_decorations(app: &AppHandle, enabled: bool) -> Result<(), String> {
    if let Some(player) = get_player(app) {
        player
            .set_decorations(enabled)
            .map_err(|e| format!("切换边框模式失败: {e}"))?;
        let _ = player.set_shadow(enabled);
        if enabled {
            restore_windows_dwm_border(&player);
        } else {
            disable_windows_dwm_border(&player);
        }
    }
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.config.decorations = enabled;
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    show_player_osd(
        app,
        if enabled {
            "🪟 窗口边框: 已显示"
        } else {
            "🪟 无边框模式: 已开启 (可拖动窗口)"
        },
    );
    sync_player_drag_mode(app);
    apply_player_borderless_effects(app);
    emit_state(app);
    Ok(())
}

pub fn set_borderless_radius(app: &AppHandle, radius: u32) -> Result<(), String> {
    let clamped = radius.min(64);
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        if guard.config.borderless_radius == clamped {
            return Ok(());
        }
        guard.config.borderless_radius = clamped;
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    apply_player_borderless_effects(app);
    emit_state(app);
    Ok(())
}

pub fn set_borderless_feather(app: &AppHandle, feather: u32) -> Result<(), String> {
    let clamped = feather.min(80);
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        if guard.config.borderless_feather == clamped {
            return Ok(());
        }
        guard.config.borderless_feather = clamped;
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    apply_player_borderless_effects(app);
    emit_state(app);
    Ok(())
}

pub fn set_fullscreen(app: &AppHandle, enabled: bool) -> Result<(), String> {
    if enabled {
        let _ = set_player_visible(app, true);
    }

    if let Some(player) = get_player(app) {
        player
            .set_fullscreen(enabled)
            .map_err(|e| format!("切换全屏失败: {e}"))?;
    }

    {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.fullscreen = enabled;
    }

    if enabled {
        raise_control_above_player(app);
        let app_clone = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(150)).await;
            eval_player(&app_clone, &player_js::ensure_web_fullscreen_script());
            show_player_osd(&app_clone, "⛶ 全屏播放: 已开启");
            raise_control_above_player(&app_clone);
        });
    } else {
        show_player_osd(app, "⛶ 全屏播放: 已退出");
        raise_control_above_player(app);
    }

    sync_player_drag_mode(app);
    apply_player_borderless_effects(app);
    emit_state(app);
    Ok(())
}

pub fn set_opacity(app: &AppHandle, opacity: f64) -> Result<(), String> {
    let clamped = opacity.clamp(0.0, 1.0);
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.config.opacity = clamped;
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    apply_player_borderless_effects(app);
    emit_state(app);
    Ok(())
}

pub fn set_player_visible(app: &AppHandle, visible: bool) -> Result<(), String> {
    if let Some(player) = get_player(app) {
        if visible {
            player.show().map_err(|e| format!("显示播放器失败: {e}"))?;
            let _ = player.unminimize();
        } else {
            player.hide().map_err(|e| format!("隐藏播放器失败: {e}"))?;
        }
    }
    let state = app.state::<AppState>();
    {
        let mut guard = state.0.lock().unwrap();
        guard.player_visible = visible;
    }
    raise_control_above_player(app);
    emit_state(app);
    Ok(())
}

pub fn toggle_control_window(app: &AppHandle) {
    if let Some(control) = get_control(app) {
        let is_visible = control.is_visible().unwrap_or(false);
        if is_visible {
            let _ = control.hide();
        } else {
            let _ = control.show();
            let _ = control.unminimize();
            raise_control_above_player(app);
            let _ = control.set_focus();
        }
    }
}

pub fn show_control_window(app: &AppHandle) {
    if let Some(control) = get_control(app) {
        let _ = control.show();
        let _ = control.unminimize();
        raise_control_above_player(app);
        let _ = control.set_focus();
    }
}

pub fn navigate_player(app: &AppHandle, raw_url: &str) -> Result<String, String> {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return Err("URL 不能为空".to_string());
    }
    let normalized = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let parsed: tauri::Url = normalized
        .parse()
        .map_err(|e| format!("无效的 URL: {e}"))?;

    if let Some(player) = get_player(app) {
        player
            .navigate(parsed.clone())
            .map_err(|e| format!("导航失败: {e}"))?;
    }
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.current_url = parsed.to_string();
        guard.config.last_url = parsed.to_string();
        guard.config.last_position = 0.0;
        guard.pending_restore = None;
        guard.player_page_loaded = false;
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    emit_state(app);
    Ok(parsed.to_string())
}

pub fn clamp_position_to_monitors(
    window: &WebviewWindow,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> Option<(i32, i32)> {
    let monitors = window.available_monitors().ok()?;
    let w = width as i32;
    let h = height as i32;

    for mon in &monitors {
        let area = mon.work_area();
        let left = area.position.x;
        let top = area.position.y;
        let right = left + area.size.width as i32;
        let bottom = top + area.size.height as i32;

        let overlap_x = (x + w).min(right) - x.max(left);
        let overlap_y = (y + h).min(bottom) - y.max(top);
        if overlap_x >= 80 && overlap_y >= 80 {
            return Some((x, y));
        }
    }

    let fallback = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())
        .or_else(|| monitors.into_iter().next())?;
    let area = fallback.work_area();
    let min_x = area.position.x;
    let min_y = area.position.y;
    let max_x = (area.position.x + area.size.width as i32 - w).max(min_x);
    let max_y = (area.position.y + area.size.height as i32 - h).max(min_y);
    Some((x.clamp(min_x, max_x), y.clamp(min_y, max_y)))
}

pub fn set_player_size(app: &AppHandle, width: f64, height: f64) -> Result<(), String> {
    let player = get_player(app).ok_or_else(|| "播放器窗口不存在".to_string())?;
    if player.is_fullscreen().unwrap_or(false) {
        let _ = set_fullscreen(app, false);
    }
    player
        .set_size(tauri::LogicalSize::new(width, height))
        .map_err(|e| format!("调整窗口大小失败: {e}"))?;
    sync_player_bounds_to_state(app);
    let cfg_copy = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    emit_state(app);
    Ok(())
}

pub fn snap_player_corner(app: &AppHandle, corner: &str) -> Result<(), String> {
    let player = get_player(app).ok_or_else(|| "播放器窗口不存在".to_string())?;
    if player.is_fullscreen().unwrap_or(false) {
        let _ = set_fullscreen(app, false);
    }
    let monitor = player
        .current_monitor()
        .map_err(|e| format!("获取显示器信息失败: {e}"))?
        .ok_or_else(|| "未找到当前显示器".to_string())?;

    let area = monitor.work_area();
    let outer = player
        .outer_size()
        .map_err(|e| format!("获取窗口尺寸失败: {e}"))?;

    let margin = 16i32;
    let min_x = area.position.x + margin;
    let min_y = area.position.y + margin;
    let max_x = (area.position.x + area.size.width as i32 - outer.width as i32 - margin).max(min_x);
    let max_y = (area.position.y + area.size.height as i32 - outer.height as i32 - margin).max(min_y);

    let (x, y) = match corner {
        "top_left" => (min_x, min_y),
        "top_right" => (max_x, min_y),
        "bottom_left" => (min_x, max_y),
        "bottom_right" => (max_x, max_y),
        _ => return Err(format!("未知角落参数: {corner}")),
    };

    player
        .set_position(tauri::PhysicalPosition::new(x, y))
        .map_err(|e| format!("移动窗口位置失败: {e}"))?;
    sync_player_bounds_to_state(app);
    let cfg_copy = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    emit_state(app);
    Ok(())
}

pub fn sync_player_bounds_to_state(app: &AppHandle) -> bool {
    let Some(player) = get_player(app) else {
        return false;
    };
    if player.is_fullscreen().unwrap_or(false) || player.is_minimized().unwrap_or(false) {
        return false;
    }
    if let (Ok(pos), Ok(size)) = (player.outer_position(), player.inner_size()) {
        if size.width >= 200 && size.height >= 120 && pos.x > -10_000 && pos.y > -10_000 {
            let state = app.state::<AppState>();
            let mut guard = state.0.lock().unwrap();
            let changed = guard.config.player_x != Some(pos.x)
                || guard.config.player_y != Some(pos.y)
                || guard.config.player_width != Some(size.width)
                || guard.config.player_height != Some(size.height);
            guard.config.player_x = Some(pos.x);
            guard.config.player_y = Some(pos.y);
            guard.config.player_width = Some(size.width);
            guard.config.player_height = Some(size.height);
            return changed;
        }
    }
    false
}

pub fn sync_control_bounds_to_state(app: &AppHandle) -> bool {
    let Some(control) = get_control(app) else {
        return false;
    };
    if control.is_minimized().unwrap_or(false) {
        return false;
    }
    if let (Ok(pos), Ok(size)) = (control.outer_position(), control.inner_size()) {
        if size.width >= 400 && size.height >= 400 && pos.x > -10_000 && pos.y > -10_000 {
            let state = app.state::<AppState>();
            let mut guard = state.0.lock().unwrap();
            let changed = guard.config.control_x != Some(pos.x)
                || guard.config.control_y != Some(pos.y)
                || guard.config.control_width != Some(size.width)
                || guard.config.control_height != Some(size.height);
            guard.config.control_x = Some(pos.x);
            guard.config.control_y = Some(pos.y);
            guard.config.control_width = Some(size.width);
            guard.config.control_height = Some(size.height);
            return changed;
        }
    }
    false
}

pub fn schedule_debounced_bounds_sync(app: &AppHandle) {
    let now_ms = now_unix_ms();
    let save_gen = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        if guard.exiting
            || guard.startup_pull_pending
            || guard.pending_restore.as_ref().is_some_and(|p| now_ms < p.expires_at_ms)
            || now_ms < guard.restore_guard_until_ms
        {
            return;
        }
        guard.bounds_save_gen = guard.bounds_save_gen.wrapping_add(1);
        guard.bounds_save_gen
    };

    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(600)).await;
        let now_ms = now_unix_ms();
        let cfg_opt = {
            let state = app_clone.state::<AppState>();
            let guard = state.0.lock().unwrap();
            if guard.exiting
                || guard.bounds_save_gen != save_gen
                || guard.startup_pull_pending
                || guard.pending_restore.as_ref().is_some_and(|p| now_ms < p.expires_at_ms)
                || now_ms < guard.restore_guard_until_ms
            {
                None
            } else {
                Some(guard.config.clone())
            }
        };
        if let Some(cfg) = cfg_opt {
            persist_and_sync(&app_clone, cfg);
        }
    });
}

pub fn urls_match_for_restore(a: &str, b: &str) -> bool {
    let clean = |s: &str| -> String {
        let no_hash = s.split('#').next().unwrap_or(s);
        if let Ok(parsed) = tauri::Url::parse(no_hash) {
            let p_param = parsed
                .query_pairs()
                .find(|(k, _)| k == "p")
                .map(|(_, v)| v.to_string())
                .unwrap_or_default();
            format!(
                "{}://{}{}|p={}",
                parsed.scheme(),
                parsed.host_str().unwrap_or_default(),
                parsed.path().trim_end_matches('/'),
                p_param
            )
        } else {
            no_hash.trim_end_matches('/').to_string()
        }
    };
    clean(a) == clean(b)
}

pub fn apply_pending_restore_if_matching(app: &AppHandle, loaded_url: &str) {
    let now_ms = now_unix_ms();
    let pending = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        if let Some(p) = &guard.pending_restore {
            if urls_match_for_restore(&p.url, loaded_url) {
                guard.restore_guard_until_ms = now_ms + 2200;
                guard.pending_restore.take()
            } else {
                None
            }
        } else {
            None
        }
    };

    if let Some(restore) = pending {
        let script = player_js::restore_playback_script(
            restore.position,
            restore.volume,
            restore.muted,
            &restore.toast,
        );
        eval_player(app, &script);
    }
}

/// Handles real-time lightweight playback & SPA-URL events pushed from the player WebView.
pub fn handle_player_sync_message(app: &AppHandle, info: PlayerPlaybackInfo) {
    let now_ms = now_unix_ms();
    let now_secs = now_unix_secs();

    let (should_emit, disk_cfg, episode_sync_cfg) = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();

        guard.last_sync_ms = now_ms;

        // Ignore persistent state updates while initial cloud pull or page restore is settling,
        // while allowing non-persistent UI state (episodes/playback state) once the target URL matches.
        if guard.startup_pull_pending {
            return;
        }
        let in_restore_guard = if let Some(ref p) = guard.pending_restore {
            if now_ms < p.expires_at_ms {
                true
            } else {
                guard.pending_restore = None;
                false
            }
        } else {
            false
        } || now_ms < guard.restore_guard_until_ms;

        if in_restore_guard {
            let url_matches = !info.url.is_empty()
                && info.url != "about:blank"
                && (urls_match_for_restore(&guard.current_url, &info.url)
                    || urls_match_for_restore(&guard.config.last_url, &info.url));
            if url_matches {
                let mut ui_changed = false;
                if guard.is_playing != info.is_playing {
                    guard.is_playing = info.is_playing;
                    ui_changed = true;
                }
                if guard.web_fullscreen != info.web_fullscreen {
                    guard.web_fullscreen = info.web_fullscreen;
                    ui_changed = true;
                }
                if guard.danmaku_enabled != info.danmaku_enabled {
                    guard.danmaku_enabled = info.danmaku_enabled;
                    ui_changed = true;
                }
                if let Some(ep) = info.episodes {
                    if guard.episodes != ep {
                        guard.episodes = ep;
                        ui_changed = true;
                    }
                }
                if ui_changed {
                    drop(guard);
                    emit_state(app);
                }
            }
            return;
        }

        let mut url_changed = false;
        let mut episode_changed = false;
        let mut config_changed = false;
        if !info.url.is_empty() && info.url != "about:blank" {
            if guard.current_url != info.url {
                url_changed = true;
            }
            if guard.config.last_url != info.url {
                guard.config.last_url = info.url.clone();
                config_changed = true;
                episode_changed = true;
            }
            guard.current_url = info.url.clone();
        }
        if !info.title.is_empty() && guard.config.last_title != info.title {
            guard.config.last_title = info.title.clone();
            config_changed = true;
            episode_changed = true;
        }
        let mut status_changed = false;
        if guard.is_playing != info.is_playing {
            guard.is_playing = info.is_playing;
            status_changed = true;
        }
        if guard.web_fullscreen != info.web_fullscreen {
            guard.web_fullscreen = info.web_fullscreen;
            status_changed = true;
        }
        if guard.danmaku_enabled != info.danmaku_enabled {
            guard.danmaku_enabled = info.danmaku_enabled;
            status_changed = true;
        }
        if let Some(ep) = info.episodes.clone() {
            if guard.episodes != ep {
                guard.episodes = ep;
                status_changed = true;
            }
        }

        if info.has_video {
            let new_pos = info.current_time.max(0.0);
            let new_dur = info.duration.max(0.0);
            let new_vol = info.volume.clamp(0.0, 1.0);
            if guard.config.muted != info.muted {
                status_changed = true;
                config_changed = true;
            }
            if (guard.config.last_position - new_pos).abs() >= 0.5
                || (guard.config.last_duration - new_dur).abs() >= 0.5
                || (guard.config.volume - new_vol).abs() >= 0.01
            {
                config_changed = true;
            }
            guard.config.last_position = new_pos;
            guard.config.last_duration = new_dur;
            guard.config.volume = new_vol;
            guard.config.muted = info.muted;
        }

        let mut bound_updated = false;
        if let Some(bound_id) = guard.config.bound_bookmark_id.clone() {
            if let Some(bm) = guard.config.bookmarks.iter_mut().find(|b| b.id == bound_id) {
                let mut bm_changed = false;
                if !info.url.is_empty() && info.url != "about:blank" && bm.url != info.url {
                    bm.url = info.url;
                    bm_changed = true;
                    episode_changed = true;
                }
                let clean_title = info.title.trim();
                if !clean_title.is_empty() {
                    if bm.video_title != clean_title {
                        bm.video_title = clean_title.to_string();
                        bm_changed = true;
                        episode_changed = true;
                    }
                    if !bm.custom_label && bm.label != clean_title {
                        bm.label = clean_title.to_string();
                        bm_changed = true;
                        episode_changed = true;
                    }
                }
                if info.has_video {
                    let new_pos = info.current_time.max(0.0);
                    let new_dur = info.duration.max(0.0);
                    let new_vol = info.volume.clamp(0.0, 1.0);
                    if (bm.position - new_pos).abs() >= 0.5
                        || (bm.duration - new_dur).abs() >= 0.5
                        || (bm.volume - new_vol).abs() >= 0.01
                        || bm.muted != info.muted
                    {
                        bm_changed = true;
                    }
                    bm.position = new_pos;
                    bm.duration = new_dur;
                    bm.volume = new_vol;
                    bm.muted = info.muted;
                }
                if bm_changed {
                    bm.updated_at = now_secs;
                    bound_updated = true;
                    config_changed = true;
                }
            } else {
                guard.config.bound_bookmark_id = None;
                config_changed = true;
                episode_changed = true;
            }
        }

        let save_interval = if bound_updated { 5 } else { 8 };
        let disk_cfg = if config_changed
            && (url_changed || now_secs >= guard.last_disk_save_secs + save_interval)
        {
            guard.last_disk_save_secs = now_secs;
            Some(guard.config.clone())
        } else {
            None
        };

        let episode_sync_cfg = if episode_changed {
            Some(guard.config.clone())
        } else {
            None
        };

        let should_emit = url_changed
            || status_changed
            || ((bound_updated || (info.has_video && config_changed))
                && now_ms >= guard.last_ui_emit_ms + 700);
        (should_emit, disk_cfg, episode_sync_cfg)
    };

    if let Some(cfg) = disk_cfg {
        save_config_async(app, cfg);
    }
    if let Some(ep_cfg) = episode_sync_cfg {
        crate::github_sync::stage_sync_snapshot(app, &ep_cfg);
    }
    if should_emit {
        emit_state(app);
    }
}

pub async fn capture_and_persist_last_state(app: &AppHandle, force_disk_save: bool) {
    let player_bounds_changed = sync_player_bounds_to_state(app);
    let control_bounds_changed = sync_control_bounds_to_state(app);
    let bounds_changed = player_bounds_changed || control_bounds_changed;
    let info = query_player_playback_info(app).await;
    let now_ms = now_unix_ms();

    let (cfg_to_save, changed, should_stage_sync) = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        let before_json = serde_json::to_string(&guard.config).ok();
        let mut ep_changed = false;
        let guarded = guard.startup_pull_pending
            || guard
                .pending_restore
                .as_ref()
                .is_some_and(|p| now_ms < p.expires_at_ms)
            || now_ms < guard.restore_guard_until_ms;

        if !guarded {
            if let Some(info) = info {
                if !info.url.is_empty() && info.url != "about:blank" {
                    if guard.config.last_url != info.url {
                        ep_changed = true;
                    }
                    guard.current_url = info.url.clone();
                    guard.config.last_url = info.url.clone();
                }
                if !info.title.is_empty() {
                    if guard.config.last_title != info.title {
                        ep_changed = true;
                    }
                    guard.config.last_title = info.title.clone();
                }
                if info.has_video {
                    guard.config.last_position = info.current_time.max(0.0);
                    guard.config.last_duration = info.duration.max(0.0);
                    guard.config.volume = info.volume.clamp(0.0, 1.0);
                    guard.config.muted = info.muted;
                }

                if let Some(bound_id) = guard.config.bound_bookmark_id.clone() {
                    if let Some(bm) = guard.config.bookmarks.iter_mut().find(|b| b.id == bound_id) {
                        let mut bm_changed = false;
                        if !info.url.is_empty() && info.url != "about:blank" && bm.url != info.url {
                            bm.url = info.url;
                            bm_changed = true;
                            ep_changed = true;
                        }
                        let clean_title = info.title.trim();
                        if !clean_title.is_empty() {
                            if bm.video_title != clean_title {
                                bm.video_title = clean_title.to_string();
                                bm_changed = true;
                                ep_changed = true;
                            }
                            if !bm.custom_label && bm.label != clean_title {
                                bm.label = clean_title.to_string();
                                bm_changed = true;
                                ep_changed = true;
                            }
                        }
                        if info.has_video {
                            let new_pos = info.current_time.max(0.0);
                            let new_dur = info.duration.max(0.0);
                            let new_vol = info.volume.clamp(0.0, 1.0);
                            if (bm.position - new_pos).abs() >= 0.5
                                || (bm.duration - new_dur).abs() >= 0.5
                                || (bm.volume - new_vol).abs() >= 0.01
                                || bm.muted != info.muted
                            {
                                bm_changed = true;
                            }
                            bm.position = new_pos;
                            bm.duration = new_dur;
                            bm.volume = new_vol;
                            bm.muted = info.muted;
                        }
                        if bm_changed {
                            bm.updated_at = now_unix_secs();
                        }
                    }
                }
            }
        }

        let after_json = serde_json::to_string(&guard.config).ok();
        let changed = before_json != after_json || bounds_changed;
        let stage = !guarded && (ep_changed || bounds_changed);
        (guard.config.clone(), changed, stage)
    };

    if changed || force_disk_save {
        let _ = save_config(app, &cfg_to_save);
    }
    if should_stage_sync {
        crate::github_sync::stage_sync_snapshot(app, &cfg_to_save);
    }
}

pub async fn save_current_progress_bookmark(
    app: &AppHandle,
    custom_label: Option<String>,
) -> Result<(), String> {
    let now_ms = now_unix_ms();

    // Use already-pushed live sync state if fresh (< 2.5s) to make saving instantaneous;
    // otherwise query the WebView once with a short 450ms timeout.
    let cached = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        if now_ms.saturating_sub(guard.last_sync_ms) < 2500 {
            Some((
                guard.current_url.clone(),
                guard.config.last_title.clone(),
                guard.config.last_position,
                guard.config.last_duration,
                guard.config.volume,
                guard.config.muted,
            ))
        } else {
            None
        }
    };

    let (url, title, position, duration, volume, muted) = if let Some(c) = cached {
        c
    } else {
        let info = query_player_playback_info(app).await;
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        match info {
            Some(i) => (
                if i.url.is_empty() {
                    guard.current_url.clone()
                } else {
                    i.url
                },
                i.title,
                if i.has_video {
                    i.current_time.max(0.0)
                } else {
                    0.0
                },
                if i.has_video {
                    i.duration.max(0.0)
                } else {
                    0.0
                },
                if i.has_video {
                    i.volume.clamp(0.0, 1.0)
                } else {
                    guard.config.volume
                },
                if i.has_video {
                    i.muted
                } else {
                    guard.config.muted
                },
            ),
            None => (
                guard.current_url.clone(),
                guard.config.last_title.clone(),
                guard.config.last_position,
                guard.config.last_duration,
                guard.config.volume,
                guard.config.muted,
            ),
        }
    };

    let trimmed_custom = custom_label.unwrap_or_default().trim().to_string();
    let has_custom = !trimmed_custom.is_empty();
    let final_label = if has_custom {
        trimmed_custom
    } else if !title.trim().is_empty() {
        title.trim().to_string()
    } else {
        url.clone()
    };

    let now = now_unix_secs();
    let bookmark = PlaybackBookmark {
        id: format!("bm_{now_ms}_{}", (position * 10.0) as u64),
        label: final_label,
        video_title: title.trim().to_string(),
        custom_label: has_custom,
        url: url.clone(),
        position,
        duration,
        volume,
        muted,
        updated_at: now,
    };

    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.config.last_url = url;
        guard.config.last_position = position;
        guard.config.last_duration = duration;
        guard.config.volume = volume;
        guard.config.muted = muted;
        guard.config.bookmarks.insert(0, bookmark);
        guard.config.clone()
    };

    persist_and_sync(app, cfg_copy);
    show_player_osd(app, &format!("🔖 已保存进度 {}", format_time(position)));
    emit_state(app);
    Ok(())
}

/// Jump to a bookmark either as a one-off jump (`bind = false`, which clears any active binding)
/// or as a live-tracked bound bookmark (`bind = true`, which auto-writes back URL & progress changes).
pub fn jump_to_bookmark(app: &AppHandle, bookmark_id: &str, bind: bool) -> Result<(), String> {
    let now_ms = now_unix_ms();

    let (bookmark, same_page, cfg_copy) = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        let Some(bm) = guard
            .config
            .bookmarks
            .iter()
            .find(|b| b.id == bookmark_id)
            .cloned()
        else {
            return Err("未找到该播放进度书签".to_string());
        };

        let same_page = urls_match_for_restore(&guard.current_url, &bm.url);
        guard.config.bound_bookmark_id = if bind {
            Some(bookmark_id.to_string())
        } else {
            None
        };
        guard.restore_guard_until_ms = now_ms + if same_page { 1800 } else { 5000 };

        let toast = if bind {
            format!("🔗 已绑定并跳转: {} ({})", bm.label, format_time(bm.position))
        } else {
            format!("🔖 跳转至 {} ({})", bm.label, format_time(bm.position))
        };

        if !same_page {
            guard.current_url = bm.url.clone();
            guard.config.last_url = bm.url.clone();
            guard.config.last_position = bm.position;
            guard.config.last_duration = bm.duration;
            guard.config.volume = bm.volume;
            guard.config.muted = bm.muted;
            guard.player_page_loaded = false;
            guard.pending_restore = Some(PendingRestore {
                url: bm.url.clone(),
                position: bm.position,
                volume: bm.volume,
                muted: bm.muted,
                toast,
                expires_at_ms: now_ms + 20_000,
            });
        } else {
            guard.pending_restore = None;
        }

        (bm, same_page, guard.config.clone())
    };

    let _ = set_player_visible(app, true);
    persist_and_sync(app, cfg_copy);

    if same_page {
        let toast = if bind {
            format!(
                "🔗 已绑定跟踪: {} ({})",
                bookmark.label,
                format_time(bookmark.position)
            )
        } else {
            format!(
                "🔖 跳转至 {} ({})",
                bookmark.label,
                format_time(bookmark.position)
            )
        };
        let script = player_js::restore_playback_script(
            bookmark.position,
            bookmark.volume,
            bookmark.muted,
            &toast,
        );
        eval_player(app, &script);
    } else {
        let parsed: tauri::Url = bookmark
            .url
            .parse()
            .map_err(|e| format!("书签 URL 无效: {e}"))?;
        if let Some(player) = get_player(app) {
            player
                .navigate(parsed)
                .map_err(|e| format!("打开书签失败: {e}"))?;
        }
    }

    emit_state(app);
    Ok(())
}

pub fn unbind_bookmark(app: &AppHandle) -> Result<(), String> {
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.config.bound_bookmark_id = None;
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    show_player_osd(app, "🔓 已解除书签实时绑定");
    emit_state(app);
    Ok(())
}

pub async fn update_bookmark_progress(app: &AppHandle, bookmark_id: &str) -> Result<(), String> {
    let now_ms = now_unix_ms();
    let cached = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        if now_ms.saturating_sub(guard.last_sync_ms) < 2500 {
            Some(PlayerPlaybackInfo {
                url: guard.current_url.clone(),
                title: guard.config.last_title.clone(),
                has_video: true,
                is_playing: guard.is_playing,
                current_time: guard.config.last_position,
                duration: guard.config.last_duration,
                volume: guard.config.volume,
                muted: guard.config.muted,
                web_fullscreen: guard.web_fullscreen,
                danmaku_enabled: guard.danmaku_enabled,
                episodes: None,
            })
        } else {
            None
        }
    };

    let info = match cached {
        Some(c) => c,
        None => query_player_playback_info(app)
            .await
            .ok_or_else(|| "无法读取当前播放器状态".to_string())?,
    };

    let pos_text = format_time(info.current_time);
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        let Some(bm) = guard
            .config
            .bookmarks
            .iter_mut()
            .find(|b| b.id == bookmark_id)
        else {
            return Err("未找到该书签".to_string());
        };
        if !info.url.is_empty() {
            bm.url = info.url;
        }
        let clean_title = info.title.trim();
        if !clean_title.is_empty() {
            bm.video_title = clean_title.to_string();
            if !bm.custom_label {
                bm.label = clean_title.to_string();
            }
        }
        if info.has_video {
            bm.position = info.current_time.max(0.0);
            bm.duration = info.duration.max(0.0);
            bm.volume = info.volume.clamp(0.0, 1.0);
            bm.muted = info.muted;
        }
        bm.updated_at = now_unix_secs();
        guard.config.clone()
    };

    persist_and_sync(app, cfg_copy);
    show_player_osd(app, &format!("🔖 已更新书签进度 {pos_text}"));
    emit_state(app);
    Ok(())
}

pub fn rename_bookmark(app: &AppHandle, bookmark_id: &str, label: &str) -> Result<(), String> {
    let trimmed = label.trim();
    if trimmed.is_empty() {
        return Err("书签名称不能为空".to_string());
    }
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        let Some(bm) = guard
            .config
            .bookmarks
            .iter_mut()
            .find(|b| b.id == bookmark_id)
        else {
            return Err("未找到该书签".to_string());
        };
        bm.label = trimmed.to_string();
        bm.custom_label = true;
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    emit_state(app);
    Ok(())
}

pub fn delete_bookmark(app: &AppHandle, bookmark_id: &str) -> Result<(), String> {
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.config.bookmarks.retain(|b| b.id != bookmark_id);
        if guard.config.bound_bookmark_id.as_deref() == Some(bookmark_id) {
            guard.config.bound_bookmark_id = None;
        }
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    emit_state(app);
    Ok(())
}

pub fn set_language(app: &AppHandle, language: &str) -> Result<(), String> {
    if !matches!(language, "zh" | "en" | "ja" | "ko") {
        return Err(format!("不支持的语言: {language}"));
    }
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.config.language = language.to_string();
        guard.config.clone()
    };
    persist_and_sync(app, cfg_copy);
    emit_state(app);
    Ok(())
}

pub fn get_settings_json_string(app: &AppHandle) -> Result<String, String> {
    sync_player_bounds_to_state(app);
    sync_control_bounds_to_state(app);
    let cfg = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        guard.config.clone()
    };
    serde_json::to_string_pretty(&cfg).map_err(|e| format!("序列化设置失败: {e}"))
}

#[cfg(target_os = "windows")]
pub async fn import_all_settings_json(app: &AppHandle) -> Result<Option<String>, String> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OPENFILENAMEW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST,
    };

    let owner_hwnd_raw = get_control(app)
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .unwrap_or(0);

    let chosen_path = tokio::task::spawn_blocking(move || -> Option<String> {
        let mut file_buf: Vec<u16> = vec![0; 1024];
        let filter: Vec<u16> = "JSON Files (*.json)\0*.json\0All Files (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
        let def_ext: Vec<u16> = "json\0".encode_utf16().collect();
        let title: Vec<u16> = "Import Settings (JSON)\0".encode_utf16().collect();

        unsafe {
            let mut ofn: OPENFILENAMEW = std::mem::zeroed();
            ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
            ofn.hwndOwner = HWND(owner_hwnd_raw as *mut _);
            ofn.lpstrFilter = PCWSTR(filter.as_ptr());
            ofn.nFilterIndex = 1;
            ofn.lpstrFile = PWSTR(file_buf.as_mut_ptr());
            ofn.nMaxFile = file_buf.len() as u32;
            ofn.lpstrDefExt = PCWSTR(def_ext.as_ptr());
            ofn.lpstrTitle = PCWSTR(title.as_ptr());
            ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

            if GetOpenFileNameW(&mut ofn).as_bool() {
                let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
                Some(String::from_utf16_lossy(&file_buf[..end]))
            } else {
                None
            }
        }
    })
    .await
    .map_err(|e| format!("打开文件选择对话框失败: {e}"))?;

    let Some(path) = chosen_path else {
        return Ok(None);
    };
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("读取导入文件失败: {e}"))?;
    let mut cfg = serde_json::from_str::<crate::config::AppConfig>(&raw)
        .map_err(|e| format!("JSON 格式无效: {e}"))?;
    cfg.ensure_all_actions();
    crate::github_sync::apply_cloud_config_silently(app, cfg);
    let applied_cfg = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        guard.config.clone()
    };
    crate::github_sync::stage_sync_snapshot(app, &applied_cfg);
    Ok(Some(path))
}

#[cfg(not(target_os = "windows"))]
pub async fn import_all_settings_json(_app: &AppHandle) -> Result<Option<String>, String> {
    Err("当前平台暂不支持原生打开文件对话框".to_string())
}

#[cfg(target_os = "windows")]
pub async fn export_all_settings_json(app: &AppHandle) -> Result<Option<String>, String> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Controls::Dialogs::{
        GetSaveFileNameW, OPENFILENAMEW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
    };

    let json = get_settings_json_string(app)?;
    let owner_hwnd_raw = get_control(app)
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .unwrap_or(0);

    let chosen_path = tokio::task::spawn_blocking(move || -> Option<String> {
        let mut file_buf: Vec<u16> = "game-video-player-settings.json"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        file_buf.resize(1024, 0);

        let filter: Vec<u16> = "JSON Files (*.json)\0*.json\0All Files (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
        let def_ext: Vec<u16> = "json\0".encode_utf16().collect();
        let title: Vec<u16> = "Export Settings (JSON)\0".encode_utf16().collect();

        unsafe {
            let mut ofn: OPENFILENAMEW = std::mem::zeroed();
            ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
            ofn.hwndOwner = HWND(owner_hwnd_raw as *mut _);
            ofn.lpstrFilter = PCWSTR(filter.as_ptr());
            ofn.nFilterIndex = 1;
            ofn.lpstrFile = PWSTR(file_buf.as_mut_ptr());
            ofn.nMaxFile = file_buf.len() as u32;
            ofn.lpstrDefExt = PCWSTR(def_ext.as_ptr());
            ofn.lpstrTitle = PCWSTR(title.as_ptr());
            ofn.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

            if GetSaveFileNameW(&mut ofn).as_bool() {
                let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
                Some(String::from_utf16_lossy(&file_buf[..end]))
            } else {
                None
            }
        }
    })
    .await
    .map_err(|e| format!("打开保存对话框失败: {e}"))?;

    let Some(path) = chosen_path else {
        return Ok(None);
    };
    std::fs::write(&path, json).map_err(|e| format!("写入导出文件失败: {e}"))?;
    Ok(Some(path))
}

#[cfg(not(target_os = "windows"))]
pub async fn export_all_settings_json(_app: &AppHandle) -> Result<Option<String>, String> {
    Err("当前平台暂不支持原生保存对话框".to_string())
}

pub fn execute_action(app: &AppHandle, action: ShortcutAction) {
    match action {
        ShortcutAction::TogglePlayPause => {
            eval_player(app, &player_js::toggle_play_pause_script());
        }
        ShortcutAction::SeekBackward => {
            eval_player(app, &player_js::seek_script(-5.0));
        }
        ShortcutAction::SeekForward => {
            eval_player(app, &player_js::seek_script(5.0));
        }
        ShortcutAction::VolumeUp => {
            eval_player(app, &player_js::adjust_volume_script(0.10));
        }
        ShortcutAction::VolumeDown => {
            eval_player(app, &player_js::adjust_volume_script(-0.10));
        }
        ShortcutAction::ToggleMute => {
            eval_player(app, &player_js::toggle_mute_script());
        }
        ShortcutAction::ToggleClickThrough => {
            let current = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                guard.click_through
            };
            let _ = set_click_through(app, !current);
        }
        ShortcutAction::ToggleAlwaysOnTop => {
            let current = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                guard.config.always_on_top
            };
            let _ = set_always_on_top(app, !current);
        }
        ShortcutAction::ToggleDecorations => {
            let current = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                guard.config.decorations
            };
            let _ = set_decorations(app, !current);
        }
        ShortcutAction::ToggleFullscreen => {
            let current = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                guard.fullscreen
            };
            let _ = set_fullscreen(app, !current);
        }
        ShortcutAction::ToggleWebFullscreen => {
            eval_player(app, &player_js::toggle_web_fullscreen_script());
        }
        ShortcutAction::ToggleDanmaku => {
            eval_player(app, &player_js::toggle_danmaku_script());
        }
        ShortcutAction::TogglePlayerVisibility => {
            let current = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                guard.player_visible
            };
            let _ = set_player_visible(app, !current);
        }
        ShortcutAction::ToggleControlWindow => {
            toggle_control_window(app);
        }
    }
}

pub fn select_episode(app: &AppHandle, index: usize) -> Result<(), String> {
    if get_player(app).is_none() {
        return Err("播放器窗口未打开".to_string());
    }
    eval_player(app, &player_js::select_episode_script(index));
    Ok(())
}

pub fn step_episode(app: &AppHandle, delta: isize) -> Result<(), String> {
    if get_player(app).is_none() {
        return Err("播放器窗口未打开".to_string());
    }
    eval_player(app, &player_js::step_episode_script(delta));
    Ok(())
}

pub fn seek_to_position(app: &AppHandle, position: f64) -> Result<(), String> {
    if get_player(app).is_none() {
        return Err("播放器窗口未打开".to_string());
    }
    let clamped = if position.is_finite() && position >= 0.0 {
        position
    } else {
        0.0
    };
    {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        let dur = guard.config.last_duration;
        let final_pos = if dur > 0.0 { clamped.min(dur) } else { clamped };
        guard.config.last_position = final_pos;
        if let Some(bound_id) = guard.config.bound_bookmark_id.clone() {
            if let Some(bm) = guard.config.bookmarks.iter_mut().find(|b| b.id == bound_id) {
                bm.position = final_pos;
            }
        }
    }
    eval_player(app, &player_js::seek_to_script(clamped));
    emit_state(app);
    Ok(())
}

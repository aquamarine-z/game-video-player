mod config;
mod github_sync;
mod player_js;
mod shortcuts;
mod state;
mod window_ops;

use config::{default_shortcuts_map, load_config, ShortcutAction};
use state::{build_snapshot, shortcut_map_from_entries, AppState, AppStateSnapshot, EpisodeListState};
use std::fs;
use std::time::Duration;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use window_ops::{
    apply_pending_restore_if_matching, apply_player_borderless_effects,
    capture_and_persist_last_state, clamp_position_to_monitors, delete_bookmark,
    disable_windows_dwm_border, emit_state, execute_action, export_all_settings_json,
    get_settings_json_string, handle_player_sync_message, import_all_settings_json,
    jump_to_bookmark, navigate_player, now_unix_ms, raise_control_above_player, rename_bookmark,
    save_current_progress_bookmark, schedule_debounced_bounds_sync, seek_to_position,
    select_episode, set_always_on_top, set_borderless_feather, set_borderless_radius,
    set_click_through, set_decorations, set_fullscreen, set_language, set_opacity, set_player_size,
    set_player_visible, show_control_window, snap_player_corner, step_episode,
    sync_control_bounds_to_state, sync_player_bounds_to_state, sync_player_drag_mode,
    unbind_bookmark, update_bookmark_progress, PlayerPlaybackInfo, CONTROL_LABEL, PLAYER_LABEL,
};

#[tauri::command]
fn get_app_state(state: tauri::State<'_, AppState>) -> AppStateSnapshot {
    let guard = state.0.lock().unwrap();
    build_snapshot(&guard)
}

#[tauri::command]
fn cmd_set_always_on_top(app: AppHandle, enabled: bool) -> Result<(), String> {
    set_always_on_top(&app, enabled)
}

#[tauri::command]
fn cmd_set_click_through(app: AppHandle, enabled: bool) -> Result<(), String> {
    set_click_through(&app, enabled)
}

#[tauri::command]
fn cmd_set_decorations(app: AppHandle, enabled: bool) -> Result<(), String> {
    set_decorations(&app, enabled)
}

#[tauri::command]
fn cmd_set_borderless_radius(app: AppHandle, radius: u32) -> Result<(), String> {
    set_borderless_radius(&app, radius)
}

#[tauri::command]
fn cmd_set_borderless_feather(app: AppHandle, feather: u32) -> Result<(), String> {
    set_borderless_feather(&app, feather)
}

#[tauri::command]
fn cmd_set_fullscreen(app: AppHandle, enabled: bool) -> Result<(), String> {
    set_fullscreen(&app, enabled)
}

#[tauri::command]
fn cmd_set_opacity(app: AppHandle, opacity: f64) -> Result<(), String> {
    set_opacity(&app, opacity)
}

#[tauri::command]
fn cmd_set_player_visible(app: AppHandle, visible: bool) -> Result<(), String> {
    set_player_visible(&app, visible)
}

#[tauri::command]
fn cmd_navigate_player(app: AppHandle, url: String) -> Result<String, String> {
    navigate_player(&app, &url)
}

#[tauri::command]
fn cmd_set_player_size(app: AppHandle, width: f64, height: f64) -> Result<(), String> {
    set_player_size(&app, width, height)
}

#[tauri::command]
fn cmd_snap_player_corner(app: AppHandle, corner: String) -> Result<(), String> {
    snap_player_corner(&app, &corner)
}

#[tauri::command]
fn cmd_trigger_action(app: AppHandle, action: ShortcutAction) {
    execute_action(&app, action);
}

#[tauri::command]
fn cmd_select_episode(app: AppHandle, index: usize) -> Result<(), String> {
    select_episode(&app, index)
}

#[tauri::command]
fn cmd_prev_episode(app: AppHandle) -> Result<(), String> {
    step_episode(&app, -1)
}

#[tauri::command]
fn cmd_next_episode(app: AppHandle) -> Result<(), String> {
    step_episode(&app, 1)
}

#[tauri::command]
fn cmd_seek_to(app: AppHandle, position: f64) -> Result<(), String> {
    seek_to_position(&app, position)
}

#[tauri::command]
async fn cmd_save_bookmark(
    app: AppHandle,
    label: Option<String>,
) -> Result<AppStateSnapshot, String> {
    save_current_progress_bookmark(&app, label).await?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn cmd_jump_bookmark(app: AppHandle, id: String) -> Result<AppStateSnapshot, String> {
    jump_to_bookmark(&app, &id, false)?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn cmd_bind_bookmark(app: AppHandle, id: String) -> Result<AppStateSnapshot, String> {
    jump_to_bookmark(&app, &id, true)?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn cmd_unbind_bookmark(app: AppHandle) -> Result<AppStateSnapshot, String> {
    unbind_bookmark(&app)?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn cmd_update_bookmark(app: AppHandle, id: String) -> Result<AppStateSnapshot, String> {
    update_bookmark_progress(&app, &id).await?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn cmd_rename_bookmark(
    app: AppHandle,
    id: String,
    label: String,
) -> Result<AppStateSnapshot, String> {
    rename_bookmark(&app, &id, &label)?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn cmd_delete_bookmark(app: AppHandle, id: String) -> Result<AppStateSnapshot, String> {
    delete_bookmark(&app, &id)?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[derive(serde::Deserialize)]
struct ShortcutUpdateInput {
    action: ShortcutAction,
    shortcuts: Vec<String>,
}

#[tauri::command]
fn cmd_update_shortcuts(
    app: AppHandle,
    shortcuts: Vec<ShortcutUpdateInput>,
) -> Result<AppStateSnapshot, String> {
    let pairs: Vec<(ShortcutAction, Vec<String>)> = shortcuts
        .into_iter()
        .map(|item| (item.action, item.shortcuts))
        .collect();
    let map = shortcut_map_from_entries(&pairs);
    shortcuts::apply_shortcuts(&app, map, true)?;

    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn cmd_start_hotkey_recording(app: AppHandle, action: ShortcutAction) {
    shortcuts::start_recording(&app, action);
}

#[tauri::command]
fn cmd_stop_hotkey_recording(app: AppHandle) {
    shortcuts::stop_recording(&app);
}

#[tauri::command]
fn cmd_set_language(app: AppHandle, language: String) -> Result<(), String> {
    set_language(&app, &language)
}

#[tauri::command]
async fn cmd_export_settings_json(app: AppHandle) -> Result<Option<String>, String> {
    export_all_settings_json(&app).await
}

#[tauri::command]
async fn cmd_import_settings_json(app: AppHandle) -> Result<Option<String>, String> {
    import_all_settings_json(&app).await
}

#[tauri::command]
fn cmd_get_settings_json(app: AppHandle) -> Result<String, String> {
    get_settings_json_string(&app)
}

#[tauri::command]
async fn cmd_github_login(app: AppHandle, token: String) -> Result<AppStateSnapshot, String> {
    github_sync::github_login(&app, token).await?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn cmd_github_resolve_first_sync(
    app: AppHandle,
    strategy: String,
) -> Result<AppStateSnapshot, String> {
    github_sync::github_resolve_first_sync(&app, &strategy).await?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn cmd_github_pull_now(app: AppHandle) -> Result<AppStateSnapshot, String> {
    github_sync::github_pull_silently(&app, true).await?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn cmd_github_upload_now(app: AppHandle) -> Result<AppStateSnapshot, String> {
    github_sync::github_upload_now(&app).await?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn cmd_github_logout(app: AppHandle) -> Result<AppStateSnapshot, String> {
    github_sync::github_logout(&app)?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn cmd_github_open_auth_window(app: AppHandle) -> Result<(), String> {
    // WebviewWindowBuilder::build() must never run inside a synchronous Tauri command on the
    // WebView2 WebMessageReceived / main UI thread (it causes COM/event-loop reentrancy deadlocks).
    tokio::task::spawn_blocking(move || github_sync::open_github_auth_window(&app))
        .await
        .map_err(|e| format!("打开授权窗口失败: {e}"))?
}

#[tauri::command]
async fn cmd_github_start_device_flow(
    app: AppHandle,
    client_id: Option<String>,
) -> Result<AppStateSnapshot, String> {
    github_sync::start_device_flow(&app, client_id).await?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn cmd_github_cancel_device_flow(app: AppHandle) -> AppStateSnapshot {
    github_sync::cancel_device_flow(&app);
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    build_snapshot(&guard)
}

#[tauri::command]
async fn cmd_github_login_gh_cli(app: AppHandle) -> Result<AppStateSnapshot, String> {
    github_sync::github_login_from_gh_cli(&app).await?;
    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn cmd_open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("仅支持打开 http/https 链接".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", trimmed])
            .spawn()
            .map_err(|e| format!("打开浏览器失败: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn cmd_reset_shortcuts(app: AppHandle) -> Result<AppStateSnapshot, String> {
    let defaults = default_shortcuts_map();
    shortcuts::apply_shortcuts(&app, defaults, true)?;

    let state = app.state::<AppState>();
    let guard = state.0.lock().unwrap();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn cmd_quit_app(app: AppHandle) {
    graceful_exit(&app).await;
}

async fn graceful_exit(app: &AppHandle) {
    {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        if guard.exiting {
            return;
        }
        guard.exiting = true;
    }
    capture_and_persist_last_state(app, true).await;
    app.exit(0);
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let show_control = MenuItemBuilder::with_id("tray_show_control", "打开控制台").build(app)?;
    let toggle_click_through =
        MenuItemBuilder::with_id("tray_toggle_click_through", "切换鼠标穿透").build(app)?;
    let toggle_top = MenuItemBuilder::with_id("tray_toggle_top", "切换窗口置顶").build(app)?;
    let toggle_fullscreen =
        MenuItemBuilder::with_id("tray_toggle_fullscreen", "切换全屏播放").build(app)?;
    let toggle_player =
        MenuItemBuilder::with_id("tray_toggle_player", "显示 / 隐藏播放器").build(app)?;
    let quit = MenuItemBuilder::with_id("tray_quit", "退出程序").build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[
            &show_control,
            &toggle_click_through,
            &toggle_top,
            &toggle_fullscreen,
            &toggle_player,
            &quit,
        ])
        .build()?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("Game Video Player - 置顶视频播放器")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray_show_control" => show_control_window(app),
            "tray_toggle_click_through" => execute_action(app, ShortcutAction::ToggleClickThrough),
            "tray_toggle_top" => execute_action(app, ShortcutAction::ToggleAlwaysOnTop),
            "tray_toggle_fullscreen" => execute_action(app, ShortcutAction::ToggleFullscreen),
            "tray_toggle_player" => execute_action(app, ShortcutAction::TogglePlayerVisibility),
            "tray_quit" => {
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    graceful_exit(&handle).await;
                });
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_control_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

fn create_player_window(app: &AppHandle) -> tauri::Result<()> {
    let (
        last_url,
        always_on_top,
        decorations,
        saved_x,
        saved_y,
        saved_w,
        saved_h,
    ) = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        (
            guard.config.last_url.clone(),
            guard.config.always_on_top,
            guard.config.decorations,
            guard.config.player_x,
            guard.config.player_y,
            guard.config.player_width,
            guard.config.player_height,
        )
    };

    let url: tauri::Url = last_url
        .parse()
        .unwrap_or_else(|_| config::DEFAULT_BILIBILI_URL.parse().unwrap());

    let app_for_nav = app.clone();
    let app_for_url = app.clone();
    let app_for_load = app.clone();

    let mut builder = WebviewWindowBuilder::new(app, PLAYER_LABEL, WebviewUrl::External(url))
        .title("Bilibili 浮窗播放器")
        .min_inner_size(320.0, 200.0)
        .always_on_top(always_on_top)
        .decorations(decorations)
        .shadow(decorations)
        .transparent(true)
        .incognito(false)
        .initialization_script(player_js::PLAYER_INIT_SCRIPT)
        .on_new_window(move |target_url, _features| {
            if let Some(pw) = app_for_nav.get_webview_window(PLAYER_LABEL) {
                let _ = pw.navigate(target_url);
            }
            NewWindowResponse::Deny
        })
        .on_navigation(move |nav_url| {
            let url_str = nav_url.to_string();
            if url_str != "about:blank" {
                let now_ms = now_unix_ms();
                let state = app_for_url.state::<AppState>();
                let should_emit = {
                    let mut guard = state.0.lock().unwrap();
                    let guarded = guard.startup_pull_pending
                        || guard
                            .pending_restore
                            .as_ref()
                            .is_some_and(|p| now_ms < p.expires_at_ms)
                        || now_ms < guard.restore_guard_until_ms;
                    if !guarded {
                        guard.current_url = url_str.clone();
                        guard.config.last_url = url_str;
                        guard.player_page_loaded = false;
                        true
                    } else {
                        false
                    }
                };
                if should_emit {
                    emit_state(&app_for_url);
                }
            }
            true
        })
        .on_page_load(move |_window, payload| match payload.event() {
            PageLoadEvent::Started => {
                let state = app_for_load.state::<AppState>();
                let mut guard = state.0.lock().unwrap();
                guard.player_page_loaded = false;
            }
            PageLoadEvent::Finished => {
                {
                    let state = app_for_load.state::<AppState>();
                    let mut guard = state.0.lock().unwrap();
                    guard.player_page_loaded = true;
                }
                sync_player_drag_mode(&app_for_load);
                apply_player_borderless_effects(&app_for_load);
                apply_pending_restore_if_matching(&app_for_load, payload.url().as_str());
            }
        });

    // Dedicated persistent profile directory so cookies & Bilibili login persist reliably across launches.
    if let Ok(local_data) = app.path().app_local_data_dir() {
        let profile_dir = local_data.join("player_profile");
        let _ = fs::create_dir_all(&profile_dir);
        builder = builder.data_directory(profile_dir);
    }

    builder = builder.inner_size(960.0, 580.0);

    let player = builder.build()?;

    if let (Some(w), Some(h)) = (saved_w, saved_h) {
        if w >= 320 && h >= 200 {
            let _ = player.set_size(tauri::PhysicalSize::new(w, h));
        }
    }

    if let (Some(x), Some(y)) = (saved_x, saved_y) {
        if let Some((cx, cy)) = clamp_position_to_monitors(
            &player,
            x,
            y,
            saved_w.unwrap_or(960),
            saved_h.unwrap_or(580),
        ) {
            let _ = player.set_position(tauri::PhysicalPosition::new(cx, cy));
        }
    }

    if !decorations {
        disable_windows_dwm_border(&player);
    }
    attach_player_message_handler(&player, app);
    apply_player_borderless_effects(app);
    Ok(())
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlayerSyncPayload {
    #[serde(rename = "type")]
    msg_type: String,
    url: String,
    title: String,
    has_video: bool,
    #[serde(default)]
    is_playing: bool,
    current_time: f64,
    duration: f64,
    volume: f64,
    muted: bool,
    #[serde(default)]
    web_fullscreen: bool,
    #[serde(default)]
    danmaku_enabled: bool,
    #[serde(default)]
    episodes: Option<EpisodeListState>,
}

#[cfg(target_os = "windows")]
fn attach_player_message_handler(player: &tauri::WebviewWindow, app: &AppHandle) {
    use webview2_com::{take_pwstr, WebMessageReceivedEventHandler};
    use windows::core::PWSTR;

    let app_handle = app.clone();
    let player_handle = player.clone();
    let _ = player.with_webview(move |wv| unsafe {
        let Ok(core) = wv.controller().CoreWebView2() else {
            return;
        };
        let mut token = std::mem::zeroed();
        let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else {
                return Ok(());
            };
            let mut raw = PWSTR::null();
            if args.TryGetWebMessageAsString(&mut raw).is_ok() {
                let msg = take_pwstr(raw);
                if msg == "__GVP_START_DRAG__" {
                    let can_drag = {
                        let state = app_handle.state::<AppState>();
                        let guard = state.0.lock().unwrap();
                        !guard.config.decorations && !guard.click_through && !guard.fullscreen
                    };
                    if can_drag {
                        let _ = player_handle.start_dragging();
                    }
                } else if msg.starts_with('{') {
                    if let Ok(payload) = serde_json::from_str::<PlayerSyncPayload>(&msg) {
                        if payload.msg_type == "__GVP_SYNC__" {
                            let app_clone = app_handle.clone();
                            let info = PlayerPlaybackInfo {
                                url: payload.url,
                                title: payload.title,
                                has_video: payload.has_video,
                                is_playing: payload.is_playing,
                                current_time: payload.current_time,
                                duration: payload.duration,
                                volume: payload.volume,
                                muted: payload.muted,
                                web_fullscreen: payload.web_fullscreen,
                                danmaku_enabled: payload.danmaku_enabled,
                                episodes: payload.episodes,
                            };
                            tauri::async_runtime::spawn(async move {
                                handle_player_sync_message(&app_clone, info);
                            });
                        }
                    }
                }
            }
            Ok(())
        }));
        let _ = core.add_WebMessageReceived(&handler, &mut token);
    });
}

#[cfg(not(target_os = "windows"))]
fn attach_player_message_handler(_player: &tauri::WebviewWindow, _app: &AppHandle) {}

fn spawn_periodic_state_saver(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(15)).await;
            let (exiting, stale_sync) = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                let now_ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                (guard.exiting, now_ms.saturating_sub(guard.last_sync_ms) > 15_000)
            };
            if exiting {
                break;
            }
            if stale_sync {
                capture_and_persist_last_state(&app, false).await;
            } else {
                sync_player_bounds_to_state(&app);
            }
        }
    });
}

#[cfg(target_os = "windows")]
struct SingleInstanceGuard {
    _mutex: isize,
    event: isize,
}

#[cfg(target_os = "windows")]
fn acquire_single_instance() -> Option<SingleInstanceGuard> {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::{
        CreateEventW, CreateMutexW, OpenEventW, SetEvent, EVENT_MODIFY_STATE,
    };

    unsafe {
        let Ok(mutex) = CreateMutexW(None, false, w!("Local\\GameVideoPlayer_SingleInstance_v1"))
        else {
            return None;
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(existing_event) = OpenEventW(
                EVENT_MODIFY_STATE,
                false,
                w!("Local\\GameVideoPlayer_WakeupEvent_v1"),
            ) {
                let _ = SetEvent(existing_event);
            }
            return None;
        }
        let event = CreateEventW(
            None,
            false,
            false,
            w!("Local\\GameVideoPlayer_WakeupEvent_v1"),
        )
        .map(|h| h.0 as isize)
        .unwrap_or(0);

        Some(SingleInstanceGuard {
            _mutex: mutex.0 as isize,
            event,
        })
    }
}

#[cfg(target_os = "windows")]
fn spawn_single_instance_wakeup_listener(app: AppHandle, event_raw: isize) {
    if event_raw == 0 {
        return;
    }
    std::thread::spawn(move || {
        use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
        use windows::Win32::System::Threading::WaitForSingleObject;
        let event_handle = HANDLE(event_raw as *mut _);
        loop {
            let res = unsafe { WaitForSingleObject(event_handle, 400) };
            let exiting = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                guard.exiting
            };
            if exiting {
                break;
            }
            if res == WAIT_OBJECT_0 {
                let app_clone = app.clone();
                let _ = app.run_on_main_thread(move || {
                    show_control_window(&app_clone);
                });
            }
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "windows")]
    let Some(instance_guard) = acquire_single_instance() else {
        return;
    };

    #[cfg(target_os = "windows")]
    let wakeup_event = instance_guard.event;

    tauri::Builder::default()
        .setup(move |app| {
            let handle = app.handle().clone();
            let loaded_config = load_config(&handle);
            let control_bounds = (
                loaded_config.control_x,
                loaded_config.control_y,
                loaded_config.control_width,
                loaded_config.control_height,
            );
            let loaded_sync = github_sync::load_sync_config(&handle);
            app.manage(AppState::new(loaded_config, loaded_sync));

            if let Some(control) = handle.get_webview_window(CONTROL_LABEL) {
                disable_windows_dwm_border(&control);
                if let (Some(w), Some(h)) = (control_bounds.2, control_bounds.3) {
                    if w >= 540 && h >= 580 {
                        let _ = control.set_size(tauri::PhysicalSize::new(w, h));
                    }
                }
                if let (Some(x), Some(y)) = (control_bounds.0, control_bounds.1) {
                    if let Some((cx, cy)) = clamp_position_to_monitors(
                        &control,
                        x,
                        y,
                        control_bounds.2.unwrap_or(600),
                        control_bounds.3.unwrap_or(780),
                    ) {
                        let _ = control.set_position(tauri::PhysicalPosition::new(cx, cy));
                    }
                }
            }

            create_player_window(&handle)?;
            raise_control_above_player(&handle);
            setup_tray(&handle)?;
            shortcuts::init_shortcuts_best_effort(&handle);
            shortcuts::spawn_input_monitor(handle.clone());
            spawn_periodic_state_saver(handle.clone());
            github_sync::spawn_startup_github_pull(handle.clone());
            github_sync::spawn_half_hour_sync_scheduler(handle.clone());
            #[cfg(target_os = "windows")]
            spawn_single_instance_wakeup_listener(handle, wakeup_event);

            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::Moved(_) | WindowEvent::Resized(_) if window.label() == PLAYER_LABEL => {
                if sync_player_bounds_to_state(window.app_handle()) {
                    schedule_debounced_bounds_sync(window.app_handle());
                }
                if matches!(event, WindowEvent::Resized(_)) {
                    let app = window.app_handle();
                    let refresh_rgn = {
                        let state = app.state::<AppState>();
                        let guard = state.0.lock().unwrap();
                        guard.click_through
                            && !guard.config.decorations
                            && !guard.fullscreen
                            && guard.config.borderless_radius > 0
                    };
                    if refresh_rgn {
                        apply_player_borderless_effects(app);
                    }
                }
            }
            WindowEvent::Moved(_) | WindowEvent::Resized(_) if window.label() == CONTROL_LABEL => {
                if sync_control_bounds_to_state(window.app_handle()) {
                    schedule_debounced_bounds_sync(window.app_handle());
                }
            }
            WindowEvent::Focused(true) if window.label() == PLAYER_LABEL => {
                raise_control_above_player(window.app_handle());
            }
            WindowEvent::CloseRequested { api, .. } => match window.label() {
                CONTROL_LABEL | PLAYER_LABEL => {
                    let app = window.app_handle().clone();
                    let already_exiting = {
                        let state = app.state::<AppState>();
                        let guard = state.0.lock().unwrap();
                        guard.exiting
                    };
                    if !already_exiting {
                        api.prevent_close();
                        tauri::async_runtime::spawn(async move {
                            graceful_exit(&app).await;
                        });
                    }
                }
                _ => {}
            },
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_app_state,
            cmd_set_always_on_top,
            cmd_set_click_through,
            cmd_set_decorations,
            cmd_set_borderless_radius,
            cmd_set_borderless_feather,
            cmd_set_fullscreen,
            cmd_set_opacity,
            cmd_set_player_visible,
            cmd_navigate_player,
            cmd_set_player_size,
            cmd_snap_player_corner,
            cmd_trigger_action,
            cmd_select_episode,
            cmd_prev_episode,
            cmd_next_episode,
            cmd_seek_to,
            cmd_save_bookmark,
            cmd_jump_bookmark,
            cmd_bind_bookmark,
            cmd_unbind_bookmark,
            cmd_update_bookmark,
            cmd_rename_bookmark,
            cmd_delete_bookmark,
            cmd_update_shortcuts,
            cmd_start_hotkey_recording,
            cmd_stop_hotkey_recording,
            cmd_reset_shortcuts,
            cmd_set_language,
            cmd_export_settings_json,
            cmd_import_settings_json,
            cmd_get_settings_json,
            cmd_github_login,
            cmd_github_resolve_first_sync,
            cmd_github_pull_now,
            cmd_github_upload_now,
            cmd_github_logout,
            cmd_github_open_auth_window,
            cmd_github_start_device_flow,
            cmd_github_cancel_device_flow,
            cmd_github_login_gh_cli,
            cmd_open_external_url,
            cmd_quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

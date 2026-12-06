use crate::config::{save_config_async, AppConfig};
use crate::player_js;
use crate::shortcuts;
use crate::state::{format_time, AppState, EpisodeListState, PendingRestore};
use crate::window_ops::{
    apply_player_borderless_effects, clamp_position_to_monitors,
    disable_windows_dwm_border, emit_state, eval_player, get_control, get_player, now_unix_ms,
    restore_windows_dwm_border, show_control_window, sync_control_bounds_to_state,
    sync_player_bounds_to_state, sync_player_drag_mode, urls_match_for_restore,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

pub const SYNC_REPO_NAME: &str = "aqua-settings-sync";
pub const SYNC_FILE_PATH: &str = "game-viedo-player/settings.json";
pub const DEFAULT_GITHUB_OAUTH_CLIENT_ID: &str = "Ov23liOaxFUwgsJDlgyN";
const HALF_HOUR_SECS: u64 = 1800;

static DEVICE_FLOW_GEN: AtomicU64 = AtomicU64::new(0);
static UPLOAD_MUTEX: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DeviceFlowState {
    pub active: bool,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GithubSyncConfig {
    pub token: String,
    pub username: String,
    pub avatar_url: String,
    pub logged_in: bool,
    pub first_sync_completed: bool,
    pub default_branch: String,
    pub last_synced_sha: Option<String>,
    pub last_synced_at: u64,
    pub last_synced_json: String,
    pub has_pending_changes: bool,
    pub oauth_client_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudConfigSummary {
    pub bookmark_count: usize,
    pub last_title: String,
    pub language: String,
    pub sha: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct GithubSyncStatus {
    pub logged_in: bool,
    pub username: String,
    pub avatar_url: String,
    pub first_sync_completed: bool,
    pub pending_first_choice: bool,
    pub cloud_summary: Option<CloudConfigSummary>,
    pub local_summary: Option<CloudConfigSummary>,
    pub syncing: bool,
    pub last_synced_at: u64,
    pub next_sync_at: u64,
    pub has_pending_changes: bool,
    pub last_error: Option<String>,
    pub repo_not_private_warning: bool,
    pub oauth_client_id: String,
    pub device_flow: Option<DeviceFlowState>,
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn sync_config_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("github_sync.json"))
}

fn pending_sync_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("pending_sync.json"))
}

fn next_half_hour_unix_secs(now: u64) -> u64 {
    ((now / HALF_HOUR_SECS) + 1) * HALF_HOUR_SECS
}

fn write_pending_sync_json(app: &AppHandle, json: &str) {
    let Some(path) = pending_sync_path(app) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, json);
}

fn read_pending_sync_json(app: &AppHandle) -> Option<String> {
    let path = pending_sync_path(app)?;
    fs::read_to_string(path).ok().filter(|s| !s.trim().is_empty())
}

pub fn load_sync_config(app: &AppHandle) -> GithubSyncConfig {
    let Some(path) = sync_config_path(app) else {
        return GithubSyncConfig::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return GithubSyncConfig::default();
    };
    serde_json::from_str::<GithubSyncConfig>(&raw).unwrap_or_default()
}

pub fn save_sync_config(app: &AppHandle, cfg: &GithubSyncConfig) -> Result<(), String> {
    let path = sync_config_path(app).ok_or_else(|| "无法获取配置目录".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
    }
    let json =
        serde_json::to_string_pretty(cfg).map_err(|e| format!("序列化同步配置失败: {e}"))?;
    fs::write(path, json).map_err(|e| format!("写入同步配置失败: {e}"))?;
    Ok(())
}

pub fn build_sync_status(
    cfg: &GithubSyncConfig,
    local_cfg: &AppConfig,
    pending_first_choice: bool,
    cloud_summary: Option<CloudConfigSummary>,
    syncing: bool,
    last_error: Option<String>,
    repo_not_private_warning: bool,
    device_flow: Option<DeviceFlowState>,
) -> GithubSyncStatus {
    let client_id = if cfg.oauth_client_id.trim().is_empty() {
        DEFAULT_GITHUB_OAUTH_CLIENT_ID.to_string()
    } else {
        cfg.oauth_client_id.clone()
    };
    let local_summary = Some(CloudConfigSummary {
        bookmark_count: local_cfg.bookmarks.len(),
        last_title: local_cfg.last_title.clone(),
        language: local_cfg.language.clone(),
        sha: String::new(),
    });
    GithubSyncStatus {
        logged_in: cfg.logged_in,
        username: cfg.username.clone(),
        avatar_url: cfg.avatar_url.clone(),
        first_sync_completed: cfg.first_sync_completed,
        pending_first_choice,
        cloud_summary,
        local_summary,
        syncing,
        last_synced_at: cfg.last_synced_at,
        next_sync_at: next_half_hour_unix_secs(now_unix_secs()),
        has_pending_changes: cfg.has_pending_changes,
        last_error,
        repo_not_private_warning,
        oauth_client_id: client_id,
        device_flow,
    }
}

// --- Pure-Rust Base64 Encoder/Decoder ---

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_TABLE[((n >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_TABLE[(n & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut vals = Vec::with_capacity(input.len());
    for &b in input.as_bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            vals.push(255u8);
            continue;
        }
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err("无效的 Base64 字符".to_string()),
        };
        vals.push(v);
    }
    if vals.len() % 4 != 0 {
        return Err("Base64 长度无效".to_string());
    }
    let mut out = Vec::with_capacity((vals.len() / 4) * 3);
    for chunk in vals.chunks_exact(4) {
        if chunk[0] >= 64 || chunk[1] >= 64 {
            return Err("Base64 块无效".to_string());
        }
        let b0 = chunk[0] as u32;
        let b1 = chunk[1] as u32;
        let pad2 = chunk[2] == 255;
        let pad3 = chunk[3] == 255;
        let b2 = if pad2 { 0 } else { chunk[2] as u32 };
        let b3 = if pad3 { 0 } else { chunk[3] as u32 };
        let n = (b0 << 18) | (b1 << 12) | (b2 << 6) | b3;
        out.push(((n >> 16) & 0xFF) as u8);
        if !pad2 {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if !pad3 {
            out.push((n & 0xFF) as u8);
        }
    }
    Ok(out)
}

// --- Windows WinHTTP GitHub API Client ---

#[cfg(target_os = "windows")]
struct WinHttpHandle(*mut core::ffi::c_void);

#[cfg(target_os = "windows")]
impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = windows::Win32::Networking::WinHttp::WinHttpCloseHandle(self.0);
            }
        }
    }
}

#[cfg(target_os = "windows")]
async fn winhttp_https_request(
    host_name: &str,
    method: &str,
    path: &str,
    headers_str: String,
    body: Option<String>,
) -> Result<(u16, String), String> {
    use windows::core::HSTRING;
    use windows::Win32::Networking::WinHttp::{
        WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData,
        WinHttpReceiveResponse, WinHttpSendRequest, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };

    let host_owned = host_name.to_string();
    let method_owned = method.to_string();
    let path_owned = path.to_string();

    tokio::task::spawn_blocking(move || unsafe {
        let ua = HSTRING::from("GameVideoPlayer/0.1");
        let h_session = WinHttpOpen(
            &ua,
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            None,
            None,
            0,
        );
        if h_session.is_null() {
            return Err("初始化 WinHTTP 会话失败".to_string());
        }
        let _session_guard = WinHttpHandle(h_session);

        let host = HSTRING::from(host_owned.as_str());
        let h_connect = WinHttpConnect(h_session, &host, 443, 0);
        if h_connect.is_null() {
            return Err(format!("连接 {host_owned} 失败"));
        }
        let _connect_guard = WinHttpHandle(h_connect);

        let verb = HSTRING::from(method_owned);
        let obj = HSTRING::from(path_owned);
        let h_request = WinHttpOpenRequest(
            h_connect,
            &verb,
            &obj,
            None,
            None,
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if h_request.is_null() {
            return Err("创建 HTTP 请求失败".to_string());
        }
        let _request_guard = WinHttpHandle(h_request);

        let headers_utf16: Vec<u16> = headers_str.encode_utf16().collect();

        let body_bytes = body.map(|s| s.into_bytes()).unwrap_or_default();
        let body_len = body_bytes.len() as u32;
        let body_ptr = if body_bytes.is_empty() {
            None
        } else {
            Some(body_bytes.as_ptr() as *const core::ffi::c_void)
        };

        WinHttpSendRequest(
            h_request,
            Some(&headers_utf16),
            body_ptr,
            body_len,
            body_len,
            0,
        )
        .map_err(|e| format!("发送 GitHub 请求失败: {e}"))?;

        WinHttpReceiveResponse(h_request, std::ptr::null_mut())
            .map_err(|e| format!("接收 GitHub 响应失败: {e}"))?;

        let mut status_code: u32 = 0;
        let mut status_len: u32 = std::mem::size_of::<u32>() as u32;
        let mut header_idx: u32 = 0;
        WinHttpQueryHeaders(
            h_request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            None,
            Some(&mut status_code as *mut u32 as *mut core::ffi::c_void),
            &mut status_len,
            &mut header_idx,
        )
        .map_err(|e| format!("读取 HTTP 状态码失败: {e}"))?;

        let mut response_bytes = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut bytes_read: u32 = 0;
            WinHttpReadData(
                h_request,
                buf.as_mut_ptr() as *mut core::ffi::c_void,
                buf.len() as u32,
                &mut bytes_read,
            )
            .map_err(|e| format!("读取 GitHub 响应体失败: {e}"))?;
            if bytes_read == 0 {
                break;
            }
            response_bytes.extend_from_slice(&buf[..bytes_read as usize]);
        }

        let response_text = String::from_utf8_lossy(&response_bytes).to_string();
        Ok((status_code as u16, response_text))
    })
    .await
    .map_err(|e| format!("网络任务异常: {e}"))?
}

#[cfg(target_os = "windows")]
async fn github_api_request(
    method: &str,
    path: &str,
    token: &str,
    body: Option<String>,
) -> Result<(u16, String), String> {
    let headers_str = format!(
        "Authorization: Bearer {token}\r\nAccept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\nContent-Type: application/json; charset=utf-8\r\n"
    );
    winhttp_https_request("api.github.com", method, path, headers_str, body).await
}

#[cfg(target_os = "windows")]
async fn github_web_post_form(path: &str, form_body: String) -> Result<(u16, String), String> {
    let headers_str =
        "Accept: application/json\r\nContent-Type: application/x-www-form-urlencoded\r\n"
            .to_string();
    winhttp_https_request("github.com", "POST", path, headers_str, Some(form_body)).await
}

#[cfg(not(target_os = "windows"))]
async fn github_api_request(
    _method: &str,
    _path: &str,
    _token: &str,
    _body: Option<String>,
) -> Result<(u16, String), String> {
    Err("当前平台暂不支持 WinHTTP".to_string())
}

#[cfg(not(target_os = "windows"))]
async fn github_web_post_form(_path: &str, _form_body: String) -> Result<(u16, String), String> {
    Err("当前平台暂不支持 WinHTTP".to_string())
}

#[derive(Deserialize)]
struct GhUserResp {
    login: String,
    #[serde(default)]
    avatar_url: String,
}

#[derive(Deserialize)]
struct GhRepoResp {
    private: bool,
    #[serde(default = "default_main")]
    default_branch: String,
}

fn default_main() -> String {
    "main".to_string()
}

#[derive(Deserialize)]
struct GhContentResp {
    sha: String,
    content: String,
}

#[derive(Serialize)]
struct GhCreateRepoReq<'a> {
    name: &'a str,
    private: bool,
    auto_init: bool,
    description: &'a str,
}

#[derive(Serialize)]
struct GhPutContentReq<'a> {
    message: &'a str,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    sha: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    branch: Option<&'a str>,
}

#[derive(Deserialize)]
struct GhPutContentResp {
    content: GhPutFileMeta,
}

#[derive(Deserialize)]
struct GhPutFileMeta {
    sha: String,
}

#[derive(Deserialize)]
struct GhErrorResp {
    #[serde(default)]
    message: String,
}

fn extract_gh_error(status: u16, body: &str) -> String {
    if let Ok(parsed) = serde_json::from_str::<GhErrorResp>(body) {
        if !parsed.message.is_empty() {
            return format!("GitHub API ({status}): {}", parsed.message);
        }
    }
    format!("GitHub API 返回状态码 {status}")
}

fn set_sync_ui_state(
    app: &AppHandle,
    syncing: bool,
    last_error: Option<String>,
    repo_not_private_warning: bool,
    pending_first_choice: Option<bool>,
    cloud_summary: Option<Option<CloudConfigSummary>>,
) {
    {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.github_syncing = syncing;
        guard.github_last_error = last_error;
        guard.github_repo_not_private = repo_not_private_warning;
        if let Some(p) = pending_first_choice {
            guard.github_pending_first_choice = p;
        }
        if let Some(cs) = cloud_summary {
            guard.github_cloud_summary = cs;
        }
    }
    emit_state(app);
}

async fn ensure_private_sync_repo(token: &str, owner: &str) -> Result<(bool, String), String> {
    let repo_path = format!("/repos/{owner}/{SYNC_REPO_NAME}");
    let (status, body) = github_api_request("GET", &repo_path, token, None).await?;

    if status == 200 {
        let repo = serde_json::from_str::<GhRepoResp>(&body)
            .map_err(|e| format!("解析仓库信息失败: {e}"))?;
        if !repo.private {
            return Ok((false, repo.default_branch));
        }
        return Ok((true, repo.default_branch));
    }

    if status == 404 {
        let req = GhCreateRepoReq {
            name: SYNC_REPO_NAME,
            private: true,
            auto_init: true,
            description: "Aqua Settings Sync Private Repository",
        };
        let payload = serde_json::to_string(&req).map_err(|e| e.to_string())?;
        let (c_status, c_body) =
            github_api_request("POST", "/user/repos", token, Some(payload)).await?;
        if c_status != 201 && c_status != 200 {
            return Err(format!(
                "创建私有仓库 {SYNC_REPO_NAME} 失败: {}",
                extract_gh_error(c_status, &c_body)
            ));
        }
        let created = serde_json::from_str::<GhRepoResp>(&c_body)
            .map_err(|e| format!("解析新建仓库信息失败: {e}"))?;
        if !created.private {
            return Ok((false, created.default_branch));
        }
        tokio::time::sleep(Duration::from_millis(650)).await;
        return Ok((true, created.default_branch));
    }

    Err(extract_gh_error(status, &body))
}

async fn fetch_cloud_settings(
    token: &str,
    owner: &str,
) -> Result<Option<(String, AppConfig)>, String> {
    let path = format!("/repos/{owner}/{SYNC_REPO_NAME}/contents/{SYNC_FILE_PATH}");
    let (status, body) = github_api_request("GET", &path, token, None).await?;
    if status == 404 {
        return Ok(None);
    }
    if status != 200 {
        return Err(extract_gh_error(status, &body));
    }
    let resp = serde_json::from_str::<GhContentResp>(&body)
        .map_err(|e| format!("解析云端文件内容失败: {e}"))?;
    let raw_bytes = base64_decode(&resp.content)?;
    let raw_str =
        String::from_utf8(raw_bytes).map_err(|e| format!("云端配置 UTF-8 解码失败: {e}"))?;
    let mut cfg = serde_json::from_str::<AppConfig>(&raw_str)
        .map_err(|e| format!("云端 settings.json 格式无效: {e}"))?;
    cfg.ensure_all_actions();
    Ok(Some((resp.sha, cfg)))
}

async fn put_cloud_settings_json(
    token: &str,
    owner: &str,
    branch: &str,
    json: &str,
    existing_sha: Option<&str>,
) -> Result<String, String> {
    let encoded = base64_encode(json.as_bytes());
    let path = format!("/repos/{owner}/{SYNC_REPO_NAME}/contents/{SYNC_FILE_PATH}");

    let req = GhPutContentReq {
        message: "chore: sync game-viedo-player settings",
        content: encoded,
        sha: existing_sha,
        branch: if branch.is_empty() { None } else { Some(branch) },
    };
    let body = serde_json::to_string(&req).map_err(|e| e.to_string())?;
    let (status, resp_body) = github_api_request("PUT", &path, token, Some(body)).await?;

    if status == 200 || status == 201 {
        let parsed = serde_json::from_str::<GhPutContentResp>(&resp_body)
            .map_err(|e| format!("解析上传响应失败: {e}"))?;
        return Ok(parsed.content.sha);
    }

    // Retry once on 409 SHA conflict by fetching latest cloud SHA
    if status == 409 || status == 422 {
        let latest_sha = match fetch_cloud_settings(token, owner).await? {
            Some((sha, _)) => Some(sha),
            None => None,
        };
        let retry_req = GhPutContentReq {
            message: "chore: sync game-viedo-player settings",
            content: base64_encode(json.as_bytes()),
            sha: latest_sha.as_deref(),
            branch: if branch.is_empty() { None } else { Some(branch) },
        };
        let retry_body = serde_json::to_string(&retry_req).map_err(|e| e.to_string())?;
        let (r_status, r_resp) =
            github_api_request("PUT", &path, token, Some(retry_body)).await?;
        if r_status == 200 || r_status == 201 {
            let parsed = serde_json::from_str::<GhPutContentResp>(&r_resp)
                .map_err(|e| format!("解析上传响应失败: {e}"))?;
            return Ok(parsed.content.sha);
        }
        return Err(extract_gh_error(r_status, &r_resp));
    }

    Err(extract_gh_error(status, &resp_body))
}

/// Apply downloaded cloud config silently to local state, window flags, bounds,
/// borderless styling, shortcuts, and disk, then update the player WebView cleanly
/// with sync guards so the old page cannot overwrite cloud state before reloading.
pub fn apply_cloud_config_silently(app: &AppHandle, cloud_cfg: AppConfig) {
    let now_ms = now_unix_ms();
    let (
        always_on_top,
        decorations,
        _opacity,
        shortcuts_map,
        player_x,
        player_y,
        player_w,
        player_h,
        control_x,
        control_y,
        control_w,
        control_h,
        target_url,
        restore_pos,
        restore_vol,
        restore_muted,
        same_page,
        was_loaded,
        cfg_copy,
    ) = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        let prev_url = guard.current_url.clone();
        let was_loaded = guard.player_page_loaded;

        let mut merged = cloud_cfg;
        merged.ensure_all_actions();

        let target_url = merged.last_url.clone();
        let same_page = urls_match_for_restore(&prev_url, &target_url);

        guard.config = merged.clone();
        guard.current_url = target_url.clone();
        if !same_page {
            guard.episodes = EpisodeListState::default();
            guard.player_page_loaded = false;
        }

        guard.restore_guard_until_ms =
            now_ms + if same_page && was_loaded { 3000 } else { 8000 };

        if !same_page || !was_loaded {
            let toast = if merged.last_position > 1.5 {
                format!("☁️ 已同步云端进度 {}", format_time(merged.last_position))
            } else {
                "☁️ 已同步云端页面与设置".to_string()
            };
            guard.pending_restore = Some(PendingRestore {
                url: target_url.clone(),
                position: merged.last_position,
                volume: merged.volume,
                muted: merged.muted,
                toast,
                expires_at_ms: now_ms + 20_000,
            });
        } else {
            guard.pending_restore = None;
        }

        (
            merged.always_on_top,
            merged.decorations,
            merged.opacity,
            merged.shortcuts.clone(),
            merged.player_x,
            merged.player_y,
            merged.player_width,
            merged.player_height,
            merged.control_x,
            merged.control_y,
            merged.control_width,
            merged.control_height,
            target_url,
            merged.last_position,
            merged.volume,
            merged.muted,
            same_page,
            was_loaded,
            merged,
        )
    };

    // Immediately suppress JS sync on the old page before navigation/restore begins.
    eval_player(
        app,
        "(() => { window.__GVP_SUPPRESS_SYNC_UNTIL__ = Date.now() + 8000; })();",
    );

    if let Some(player) = get_player(app) {
        let _ = player.set_always_on_top(always_on_top);
        let _ = player.set_decorations(decorations);
        let _ = player.set_shadow(decorations);
        if decorations {
            restore_windows_dwm_border(&player);
        } else {
            disable_windows_dwm_border(&player);
        }

        if !player.is_fullscreen().unwrap_or(false) {
            if let (Some(w), Some(h)) = (player_w, player_h) {
                if w >= 320 && h >= 200 {
                    let _ = player.set_size(tauri::PhysicalSize::new(w, h));
                }
            }
            if let (Some(x), Some(y)) = (player_x, player_y) {
                if let Some((cx, cy)) = clamp_position_to_monitors(
                    &player,
                    x,
                    y,
                    player_w.unwrap_or(960),
                    player_h.unwrap_or(580),
                ) {
                    let _ = player.set_position(tauri::PhysicalPosition::new(cx, cy));
                }
            }
        }

        sync_player_drag_mode(app);
        apply_player_borderless_effects(app);

        if !same_page {
            if let Ok(parsed) = target_url.parse::<tauri::Url>() {
                let _ = player.navigate(parsed);
            }
        } else if was_loaded {
            let toast = if restore_pos > 1.5 {
                format!("☁️ 已同步云端进度 {}", format_time(restore_pos))
            } else {
                "☁️ 已同步云端设置".to_string()
            };
            let script = player_js::restore_playback_script(
                restore_pos,
                restore_vol,
                restore_muted,
                &toast,
            );
            eval_player(app, &script);
        }
    }

    if let Some(control) = get_control(app) {
        if let (Some(w), Some(h)) = (control_w, control_h) {
            if w >= 540 && h >= 580 {
                let _ = control.set_size(tauri::PhysicalSize::new(w, h));
            }
        }
        if let (Some(x), Some(y)) = (control_x, control_y) {
            if let Some((cx, cy)) = clamp_position_to_monitors(
                &control,
                x,
                y,
                control_w.unwrap_or(600),
                control_h.unwrap_or(780),
            ) {
                let _ = control.set_position(tauri::PhysicalPosition::new(cx, cy));
            }
        }
    }

    let _ = shortcuts::apply_shortcuts(app, shortcuts_map, false);
    save_config_async(app, cfg_copy);
    emit_state(app);
}

pub async fn github_login(app: &AppHandle, raw_token: String) -> Result<(), String> {
    let token = raw_token.trim().to_string();
    if token.is_empty() {
        return Err("请输入 GitHub Access Token".to_string());
    }

    set_sync_ui_state(app, true, None, false, None, None);

    // 1. Fetch authenticated user
    let (u_status, u_body) = match github_api_request("GET", "/user", &token, None).await {
        Ok(res) => res,
        Err(err) => {
            set_sync_ui_state(app, false, Some(err.clone()), false, None, None);
            return Err(err);
        }
    };

    if u_status != 200 {
        let msg = if u_status == 401 {
            "GitHub Token 无效或权限不足，请检查后重试".to_string()
        } else {
            extract_gh_error(u_status, &u_body)
        };
        set_sync_ui_state(app, false, Some(msg.clone()), false, None, None);
        return Err(msg);
    }

    let user = serde_json::from_str::<GhUserResp>(&u_body)
        .map_err(|e| format!("解析 GitHub 用户信息失败: {e}"))?;

    // 2. Check or create private repo `aqua-settings-sync`
    let (is_private, default_branch) = match ensure_private_sync_repo(&token, &user.login).await {
        Ok(res) => res,
        Err(err) => {
            set_sync_ui_state(app, false, Some(err.clone()), false, None, None);
            return Err(err);
        }
    };

    if !is_private {
        let warn = format!(
            "检测到仓库 {}/{} 为公开仓库！为防止隐私与配置泄露，登录已中止。请先在 GitHub 手动删除该仓库或将其转为 Private 私有仓库后再登录。",
            user.login, SYNC_REPO_NAME
        );
        set_sync_ui_state(app, false, Some(warn.clone()), true, Some(false), Some(None));
        return Err(warn);
    }

    // 3. Inspect `game-viedo-player/settings.json`
    let existing_cloud = match fetch_cloud_settings(&token, &user.login).await {
        Ok(res) => res,
        Err(err) => {
            set_sync_ui_state(app, false, Some(err.clone()), false, None, None);
            return Err(err);
        }
    };

    if let Some((sha, cloud_cfg)) = existing_cloud {
        let summary = CloudConfigSummary {
            bookmark_count: cloud_cfg.bookmarks.len(),
            last_title: cloud_cfg.last_title.clone(),
            language: cloud_cfg.language.clone(),
            sha: sha.clone(),
        };
        let preserved_client_id = {
            let state = app.state::<AppState>();
            let guard = state.0.lock().unwrap();
            guard.github_sync.oauth_client_id.clone()
        };

        let sync_cfg = GithubSyncConfig {
            token,
            username: user.login,
            avatar_url: user.avatar_url,
            logged_in: true,
            first_sync_completed: false,
            default_branch,
            last_synced_sha: Some(sha),
            last_synced_at: 0,
            last_synced_json: String::new(),
            has_pending_changes: false,
            oauth_client_id: preserved_client_id,
        };
        save_sync_config(app, &sync_cfg)?;

        {
            let state = app.state::<AppState>();
            let mut guard = state.0.lock().unwrap();
            guard.github_sync = sync_cfg;
        }
        set_sync_ui_state(app, false, None, false, Some(true), Some(Some(summary)));
        return Ok(());
    }

    // Cloud file does not exist yet: create `game-viedo-player/settings.json` with local config
    sync_player_bounds_to_state(app);
    sync_control_bounds_to_state(app);
    let (local_cfg, preserved_client_id) = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        (guard.config.clone(), guard.github_sync.oauth_client_id.clone())
    };
    let local_json =
        serde_json::to_string_pretty(&local_cfg).map_err(|e| format!("序列化本地配置失败: {e}"))?;

    let new_sha =
        match put_cloud_settings_json(&token, &user.login, &default_branch, &local_json, None)
            .await
        {
            Ok(sha) => sha,
            Err(err) => {
                set_sync_ui_state(app, false, Some(err.clone()), false, None, None);
                return Err(err);
            }
        };

    write_pending_sync_json(app, &local_json);
    let sync_cfg = GithubSyncConfig {
        token,
        username: user.login,
        avatar_url: user.avatar_url,
        logged_in: true,
        first_sync_completed: true,
        default_branch,
        last_synced_sha: Some(new_sha),
        last_synced_at: now_unix_secs(),
        last_synced_json: local_json,
        has_pending_changes: false,
        oauth_client_id: preserved_client_id,
    };
    save_sync_config(app, &sync_cfg)?;
    {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.github_sync = sync_cfg;
    }
    set_sync_ui_state(app, false, None, false, Some(false), Some(None));
    Ok(())
}

pub async fn github_resolve_first_sync(app: &AppHandle, strategy: &str) -> Result<(), String> {
    let (token, username, branch, existing_sha) = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        if !guard.github_sync.logged_in {
            return Err("尚未登录 GitHub".to_string());
        }
        (
            guard.github_sync.token.clone(),
            guard.github_sync.username.clone(),
            guard.github_sync.default_branch.clone(),
            guard.github_sync.last_synced_sha.clone(),
        )
    };

    set_sync_ui_state(app, true, None, false, None, None);

    match strategy {
        "use_cloud" => {
            let fetched = match fetch_cloud_settings(&token, &username).await {
                Ok(Some(res)) => res,
                Ok(None) => {
                    let msg = "云端配置文件不存在".to_string();
                    set_sync_ui_state(app, false, Some(msg.clone()), false, None, None);
                    return Err(msg);
                }
                Err(err) => {
                    set_sync_ui_state(app, false, Some(err.clone()), false, None, None);
                    return Err(err);
                }
            };
            let (sha, cloud_cfg) = fetched;
            apply_cloud_config_silently(app, cloud_cfg);
            let applied_json = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                serde_json::to_string_pretty(&guard.config).unwrap_or_default()
            };
            write_pending_sync_json(app, &applied_json);

            let updated_sync = {
                let state = app.state::<AppState>();
                let mut guard = state.0.lock().unwrap();
                guard.github_sync.first_sync_completed = true;
                guard.github_sync.last_synced_sha = Some(sha);
                guard.github_sync.last_synced_at = now_unix_secs();
                guard.github_sync.last_synced_json = applied_json;
                guard.github_sync.has_pending_changes = false;
                guard.github_sync.clone()
            };
            save_sync_config(app, &updated_sync)?;
            set_sync_ui_state(app, false, None, false, Some(false), Some(None));
            Ok(())
        }
        "use_local" => {
            sync_player_bounds_to_state(app);
            sync_control_bounds_to_state(app);
            let local_cfg = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                guard.config.clone()
            };
            let local_json = serde_json::to_string_pretty(&local_cfg)
                .map_err(|e| format!("序列化本地配置失败: {e}"))?;
            let new_sha = match put_cloud_settings_json(
                &token,
                &username,
                &branch,
                &local_json,
                existing_sha.as_deref(),
            )
            .await
            {
                Ok(s) => s,
                Err(err) => {
                    set_sync_ui_state(app, false, Some(err.clone()), false, None, None);
                    return Err(err);
                }
            };
            write_pending_sync_json(app, &local_json);

            let updated_sync = {
                let state = app.state::<AppState>();
                let mut guard = state.0.lock().unwrap();
                guard.github_sync.first_sync_completed = true;
                guard.github_sync.last_synced_sha = Some(new_sha);
                guard.github_sync.last_synced_at = now_unix_secs();
                guard.github_sync.last_synced_json = local_json;
                guard.github_sync.has_pending_changes = false;
                guard.github_sync.clone()
            };
            save_sync_config(app, &updated_sync)?;
            set_sync_ui_state(app, false, None, false, Some(false), Some(None));
            Ok(())
        }
        _ => {
            set_sync_ui_state(app, false, None, false, None, None);
            Err(format!("未知同步策略: {strategy}"))
        }
    }
}

pub async fn github_pull_silently(app: &AppHandle, force: bool) -> Result<bool, String> {
    let _sync_guard = UPLOAD_MUTEX.lock().await;

    let (logged_in, first_done, token, username, last_sha, has_pending) = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        (
            guard.github_sync.logged_in,
            guard.github_sync.first_sync_completed,
            guard.github_sync.token.clone(),
            guard.github_sync.username.clone(),
            guard.github_sync.last_synced_sha.clone(),
            guard.github_sync.has_pending_changes,
        )
    };

    if !logged_in || token.is_empty() || username.is_empty() {
        return Ok(false);
    }

    if force {
        set_sync_ui_state(app, true, None, false, None, None);
    }

    let (is_private, _) = match ensure_private_sync_repo(&token, &username).await {
        Ok(res) => res,
        Err(err) => {
            set_sync_ui_state(app, false, Some(err.clone()), false, None, None);
            return Err(err);
        }
    };

    if !is_private {
        let warn = format!(
            "警告：仓库 {}/{} 不是私有仓库！已暂停云端同步，请手动转为 Private 或删除。",
            username, SYNC_REPO_NAME
        );
        set_sync_ui_state(app, false, Some(warn.clone()), true, None, None);
        return Err(warn);
    }

    let fetched = match fetch_cloud_settings(&token, &username).await {
        Ok(res) => res,
        Err(err) => {
            set_sync_ui_state(app, false, Some(err.clone()), false, None, None);
            return Err(err);
        }
    };

    let Some((sha, mut cloud_cfg)) = fetched else {
        set_sync_ui_state(app, false, None, false, None, None);
        return Ok(false);
    };

    // Unresolved login choice or both local pending edits & newer cloud SHA -> open choice modal
    if !first_done || (!force && has_pending && last_sha.as_deref() != Some(sha.as_str())) {
        let summary = CloudConfigSummary {
            bookmark_count: cloud_cfg.bookmarks.len(),
            last_title: cloud_cfg.last_title.clone(),
            language: cloud_cfg.language.clone(),
            sha: sha.clone(),
        };
        {
            let state = app.state::<AppState>();
            let mut guard = state.0.lock().unwrap();
            guard.github_sync.last_synced_sha = Some(sha);
        }
        set_sync_ui_state(app, false, None, false, Some(true), Some(Some(summary)));
        return Ok(false);
    }

    let changed = force || last_sha.as_deref() != Some(sha.as_str());
    let pulled_json = if changed {
        apply_cloud_config_silently(app, cloud_cfg);
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        serde_json::to_string_pretty(&guard.config).ok()
    } else {
        cloud_cfg.ensure_all_actions();
        serde_json::to_string_pretty(&cloud_cfg).ok()
    };

    if changed {
        if let Some(ref j) = pulled_json {
            write_pending_sync_json(app, j);
        }
    }

    let updated_sync = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.github_sync.last_synced_sha = Some(sha);
        guard.github_sync.last_synced_at = now_unix_secs();
        if changed {
            guard.github_sync.has_pending_changes = false;
        }
        if changed || guard.github_sync.last_synced_json.is_empty() {
            if let Some(j) = pulled_json {
                guard.github_sync.last_synced_json = j;
            }
        }
        guard.github_sync.clone()
    };
    let _ = save_sync_config(app, &updated_sync);
    set_sync_ui_state(app, false, None, false, None, None);
    Ok(changed)
}

async fn github_upload_internal(
    app: &AppHandle,
    force: bool,
    show_ui_busy: bool,
    use_staged_file: bool,
) -> Result<(), String> {
    let _upload_guard = UPLOAD_MUTEX.lock().await;

    if !use_staged_file {
        sync_player_bounds_to_state(app);
        sync_control_bounds_to_state(app);
    }

    let (
        logged_in,
        first_done,
        token,
        username,
        branch,
        existing_sha,
        last_synced_json,
        has_pending,
        local_cfg,
    ) = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        (
            guard.github_sync.logged_in,
            guard.github_sync.first_sync_completed,
            guard.github_sync.token.clone(),
            guard.github_sync.username.clone(),
            guard.github_sync.default_branch.clone(),
            guard.github_sync.last_synced_sha.clone(),
            guard.github_sync.last_synced_json.clone(),
            guard.github_sync.has_pending_changes,
            guard.config.clone(),
        )
    };

    if !logged_in || !first_done || token.is_empty() || username.is_empty() {
        return Ok(());
    }

    let current_json = if use_staged_file {
        if !has_pending {
            return Ok(());
        }
        match read_pending_sync_json(app) {
            Some(j) => j,
            None => serde_json::to_string_pretty(&local_cfg)
                .map_err(|e| format!("序列化本地配置失败: {e}"))?,
        }
    } else {
        let j = serde_json::to_string_pretty(&local_cfg)
            .map_err(|e| format!("序列化本地配置失败: {e}"))?;
        write_pending_sync_json(app, &j);
        j
    };

    if !force && !last_synced_json.is_empty() && last_synced_json == current_json {
        let updated_sync = {
            let state = app.state::<AppState>();
            let mut guard = state.0.lock().unwrap();
            guard.github_sync.has_pending_changes = false;
            guard.github_sync.clone()
        };
        let _ = save_sync_config(app, &updated_sync);
        emit_state(app);
        return Ok(());
    }

    if show_ui_busy {
        set_sync_ui_state(app, true, None, false, None, None);
    }

    let (is_private, actual_branch) = match ensure_private_sync_repo(&token, &username).await {
        Ok(res) => res,
        Err(err) => {
            if show_ui_busy {
                set_sync_ui_state(app, false, Some(err.clone()), false, None, None);
            }
            return Err(err);
        }
    };

    if !is_private {
        let warn = format!(
            "警告：仓库 {}/{} 不是私有仓库！已停止上传，请手动转为 Private 或删除。",
            username, SYNC_REPO_NAME
        );
        set_sync_ui_state(app, false, Some(warn.clone()), true, None, None);
        return Err(warn);
    }

    let target_branch = if actual_branch.is_empty() {
        branch
    } else {
        actual_branch
    };

    let new_sha = match put_cloud_settings_json(
        &token,
        &username,
        &target_branch,
        &current_json,
        existing_sha.as_deref(),
    )
    .await
    {
        Ok(sha) => sha,
        Err(err) => {
            if show_ui_busy {
                set_sync_ui_state(app, false, Some(err.clone()), false, None, None);
            }
            return Err(err);
        }
    };

    let updated_sync = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.github_sync.default_branch = target_branch;
        guard.github_sync.last_synced_sha = Some(new_sha);
        guard.github_sync.last_synced_at = now_unix_secs();
        guard.github_sync.last_synced_json = current_json;
        guard.github_sync.has_pending_changes = false;
        guard.github_sync.clone()
    };
    let _ = save_sync_config(app, &updated_sync);
    set_sync_ui_state(app, false, None, false, None, None);
    Ok(())
}

pub async fn github_upload_now(app: &AppHandle) -> Result<(), String> {
    github_upload_internal(app, true, true, false).await
}

/// Writes discrete setting/bookmark/shortcut/episode changes into one unified local staging file
/// (`pending_sync.json`) so they accumulate and upload together at `:00` / `:30` (or on manual sync).
pub fn stage_sync_snapshot(app: &AppHandle, cfg: &AppConfig) {
    let Ok(json) = serde_json::to_string_pretty(cfg) else {
        return;
    };
    let (should_write, sync_to_save) = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        if !guard.github_sync.logged_in || !guard.github_sync.first_sync_completed {
            return;
        }
        let dirty = guard.github_sync.last_synced_json.is_empty()
            || guard.github_sync.last_synced_json != json;
        let changed_flag = guard.github_sync.has_pending_changes != dirty;
        guard.github_sync.has_pending_changes = dirty;
        (true, if changed_flag { Some(guard.github_sync.clone()) } else { None })
    };

    if should_write {
        let app_clone = app.clone();
        tauri::async_runtime::spawn(async move {
            let _ = tokio::task::spawn_blocking(move || {
                write_pending_sync_json(&app_clone, &json);
                if let Some(sc) = sync_to_save {
                    let _ = save_sync_config(&app_clone, &sc);
                }
            })
            .await;
        });
    }
    emit_state(app);
}

pub fn spawn_half_hour_sync_scheduler(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            let now = now_unix_secs();
            let rem = now % HALF_HOUR_SECS;
            let wait_secs = (HALF_HOUR_SECS - rem).max(1);
            tokio::time::sleep(Duration::from_secs(wait_secs)).await;

            let exiting = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                guard.exiting
            };
            if exiting {
                break;
            }
            let _ = github_upload_internal(&app, false, false, true).await;
            emit_state(&app);
        }
    });
}

pub fn spawn_startup_github_pull(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(700)).await;
        let _ = github_pull_silently(&app, false).await;
        {
            let state = app.state::<AppState>();
            let mut guard = state.0.lock().unwrap();
            guard.startup_pull_pending = false;
        }
        crate::window_ops::eval_player(
            &app,
            "if (window.__gvpEmitSyncNow) window.__gvpEmitSyncNow();",
        );
    });
}

pub fn github_logout(app: &AppHandle) -> Result<(), String> {
    DEVICE_FLOW_GEN.fetch_add(1, Ordering::SeqCst);
    let preserved_client_id = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        guard.github_sync.oauth_client_id.clone()
    };
    let cleared = GithubSyncConfig {
        oauth_client_id: preserved_client_id,
        ..Default::default()
    };
    save_sync_config(app, &cleared)?;
    if let Some(p) = pending_sync_path(app) {
        let _ = fs::remove_file(p);
    }
    {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.github_sync = cleared;
        guard.github_pending_first_choice = false;
        guard.github_cloud_summary = None;
        guard.github_syncing = false;
        guard.github_last_error = None;
        guard.github_repo_not_private = false;
        guard.github_device_flow = None;
    }
    emit_state(app);
    Ok(())
}

#[derive(Deserialize)]
struct GhDeviceCodeResp {
    device_code: Option<String>,
    user_code: Option<String>,
    verification_uri: Option<String>,
    expires_in: Option<u64>,
    interval: Option<u64>,
    error: Option<String>,
    error_description: Option<String>,
}

#[derive(Deserialize)]
struct GhDeviceTokenResp {
    access_token: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

fn open_default_browser_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn();
    }
}

pub async fn start_device_flow(
    app: &AppHandle,
    client_id_input: Option<String>,
) -> Result<DeviceFlowState, String> {
    let client_id = {
        let from_arg = client_id_input
            .as_deref()
            .map(str::trim)
            .unwrap_or_default()
            .to_string();
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        let effective = if !from_arg.is_empty() {
            from_arg
        } else if !guard.github_sync.oauth_client_id.trim().is_empty() {
            guard.github_sync.oauth_client_id.trim().to_string()
        } else {
            DEFAULT_GITHUB_OAUTH_CLIENT_ID.to_string()
        };
        guard.github_sync.oauth_client_id = effective.clone();
        guard.github_last_error = None;
        effective
    };

    let form = format!("client_id={client_id}&scope=repo");
    let (status, resp_body) = github_web_post_form("/login/device/code", form).await?;
    let parsed = serde_json::from_str::<GhDeviceCodeResp>(&resp_body)
        .map_err(|e| format!("解析 GitHub Device Flow 响应失败 ({status}): {e}"))?;

    if let Some(err) = parsed.error {
        let desc = parsed.error_description.unwrap_or_default();
        let msg = if err == "device_flow_disabled" || desc.to_lowercase().contains("device flow") {
            "请先在 GitHub OAuth App 的 General 页面底部勾选「Enable Device Flow」并保存后再试。".to_string()
        } else {
            format!("GitHub Device Flow 请求失败 ({err}): {desc}")
        };
        set_sync_ui_state(app, false, Some(msg.clone()), false, None, None);
        return Err(msg);
    }

    let device_code = parsed
        .device_code
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "GitHub 未返回 device_code，请确认 Client ID 是否正确".to_string())?;
    let user_code = parsed
        .user_code
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "GitHub 未返回 user_code".to_string())?;
    let verification_uri = parsed
        .verification_uri
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "https://github.com/login/device".to_string());
    let expires_in = parsed.expires_in.unwrap_or(900).clamp(60, 1800);
    let mut poll_interval = parsed.interval.unwrap_or(5).max(5);
    let expires_at = now_unix_secs() + expires_in;

    let df_state = DeviceFlowState {
        active: true,
        user_code: user_code.clone(),
        verification_uri: verification_uri.clone(),
        expires_at,
    };

    {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        let cfg_clone = guard.github_sync.clone();
        let _ = save_sync_config(app, &cfg_clone);
        guard.github_device_flow = Some(df_state.clone());
        guard.github_last_error = None;
    }
    emit_state(app);

    open_default_browser_url(&verification_uri);

    let flow_gen = DEVICE_FLOW_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(poll_interval)).await;
            if DEVICE_FLOW_GEN.load(Ordering::SeqCst) != flow_gen {
                break;
            }
            let (exiting, expired) = {
                let state = app_clone.state::<AppState>();
                let guard = state.0.lock().unwrap();
                (guard.exiting, now_unix_secs() >= expires_at)
            };
            if exiting {
                break;
            }
            if expired {
                let state = app_clone.state::<AppState>();
                let mut guard = state.0.lock().unwrap();
                guard.github_device_flow = None;
                guard.github_last_error = Some("授权验证码已过期，请重新点击主浏览器一键授权".to_string());
                drop(guard);
                emit_state(&app_clone);
                break;
            }

            let poll_form = format!(
                "client_id={client_id}&device_code={device_code}&grant_type=urn:ietf:params:oauth:grant-type:device_code"
            );
            let Ok((_, poll_body)) =
                github_web_post_form("/login/oauth/access_token", poll_form).await
            else {
                continue;
            };
            let Ok(tok_resp) = serde_json::from_str::<GhDeviceTokenResp>(&poll_body) else {
                continue;
            };

            if let Some(access_token) = tok_resp.access_token.filter(|t| !t.is_empty()) {
                {
                    let state = app_clone.state::<AppState>();
                    let mut guard = state.0.lock().unwrap();
                    guard.github_device_flow = None;
                }
                emit_state(&app_clone);
                let _ = github_login(&app_clone, access_token).await;
                let app_ui = app_clone.clone();
                let _ = app_clone.run_on_main_thread(move || {
                    show_control_window(&app_ui);
                });
                break;
            }

            match tok_resp.error.as_deref() {
                Some("authorization_pending") | None => continue,
                Some("slow_down") => {
                    poll_interval += 5;
                    continue;
                }
                Some("expired_token") => {
                    let state = app_clone.state::<AppState>();
                    let mut guard = state.0.lock().unwrap();
                    guard.github_device_flow = None;
                    guard.github_last_error = Some("授权验证码已过期，请重新点击一键授权".to_string());
                    drop(guard);
                    emit_state(&app_clone);
                    break;
                }
                Some("access_denied") => {
                    let state = app_clone.state::<AppState>();
                    let mut guard = state.0.lock().unwrap();
                    guard.github_device_flow = None;
                    guard.github_last_error = Some("您在浏览器取消了本次 GitHub 授权".to_string());
                    drop(guard);
                    emit_state(&app_clone);
                    break;
                }
                Some(other) => {
                    let desc = tok_resp.error_description.unwrap_or_default();
                    let state = app_clone.state::<AppState>();
                    let mut guard = state.0.lock().unwrap();
                    guard.github_device_flow = None;
                    guard.github_last_error = Some(format!("授权失败 ({other}): {desc}"));
                    drop(guard);
                    emit_state(&app_clone);
                    break;
                }
            }
        }
    });

    Ok(df_state)
}

pub fn cancel_device_flow(app: &AppHandle) {
    DEVICE_FLOW_GEN.fetch_add(1, Ordering::SeqCst);
    {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.github_device_flow = None;
    }
    emit_state(app);
}

pub const GITHUB_AUTH_LABEL: &str = "github_auth";

const GH_AUTH_CAPTURE_SCRIPT: &str = r#"
(function() {
  if (window.__GVP_GH_AUTH_INIT__) return;
  window.__GVP_GH_AUTH_INIT__ = true;

  const showHintBanner = () => {
    try {
      if (document.getElementById('__gvp_gh_hint__')) return;
      const root = document.body || document.documentElement;
      if (!root) return;
      const el = document.createElement('div');
      el.id = '__gvp_gh_hint__';
      el.textContent = '✨ 登录并在页面底部点击绿色「Generate token」按钮后，将自动完成授权并关闭此窗口';
      Object.assign(el.style, {
        position: 'fixed',
        bottom: '16px',
        left: '50%',
        transform: 'translateX(-50%)',
        zIndex: '2147483647',
        padding: '8px 16px',
        borderRadius: '999px',
        background: 'rgba(17, 24, 39, 0.92)',
        color: '#f8fafc',
        border: '1px solid rgba(56, 189, 248, 0.55)',
        fontSize: '12.5px',
        fontWeight: '600',
        fontFamily: 'system-ui, -apple-system, "Segoe UI", sans-serif',
        boxShadow: '0 8px 24px rgba(0, 0, 0, 0.45)',
        pointerEvents: 'none',
        whiteSpace: 'nowrap',
      });
      root.appendChild(el);
    } catch (_) {}
  };

  const tryCaptureToken = () => {
    if (window.__GVP_GH_SENT__) return;
    if (window.location.pathname === '/settings/tokens/new') {
      showHintBanner();
      return;
    }
    if (!window.location.pathname.startsWith('/settings/tokens')) return;

    const candidates = [
      document.getElementById('new-oauth-token'),
      document.querySelector('clipboard-copy[value^="ghp_"], clipboard-copy[value^="github_pat_"]'),
      document.querySelector('[data-clipboard-text^="ghp_"], [data-clipboard-text^="github_pat_"]'),
      document.querySelector('input[value^="ghp_"], input[value^="github_pat_"]'),
    ];
    for (const el of candidates) {
      if (!el) continue;
      const raw = (
        el.getAttribute('value') ||
        el.getAttribute('data-clipboard-text') ||
        el.value ||
        el.textContent ||
        ''
      ).trim();
      if (/^(ghp_|github_pat_)[A-Za-z0-9_]{20,}$/.test(raw)) {
        window.__GVP_GH_SENT__ = true;
        try {
          if (window.chrome && window.chrome.webview) {
            window.chrome.webview.postMessage(JSON.stringify({
              type: '__GVP_GH_TOKEN__',
              token: raw
            }));
          }
        } catch (_) {}
        return;
      }
    }
  };

  setInterval(tryCaptureToken, 350);
  if (document.readyState !== 'loading') {
    tryCaptureToken();
  } else {
    document.addEventListener('DOMContentLoaded', tryCaptureToken);
  }
})();
"#;

#[derive(Deserialize)]
struct GhAuthTokenMsg {
    #[serde(rename = "type")]
    msg_type: String,
    token: String,
}

pub fn open_github_auth_window(app: &AppHandle) -> Result<(), String> {
    use tauri::{WebviewUrl, WebviewWindowBuilder};

    if let Some(existing) = app.get_webview_window(GITHUB_AUTH_LABEL) {
        let _ = existing.show();
        let _ = existing.unminimize();
        let _ = existing.set_focus();
        return Ok(());
    }

    let unique_note = format!("aqua-settings-sync-{}", now_unix_secs());
    let auth_url: tauri::Url = format!(
        "https://github.com/settings/tokens/new?description={unique_note}&scopes=repo"
    )
    .parse()
    .map_err(|e| format!("构造授权地址失败: {e}"))?;

    let mut builder = WebviewWindowBuilder::new(
        app,
        GITHUB_AUTH_LABEL,
        WebviewUrl::External(auth_url),
    )
    .title("GitHub 一键授权登录")
    .inner_size(860.0, 740.0)
    .min_inner_size(640.0, 520.0)
    .center()
    .always_on_top(true)
    .incognito(false)
    .initialization_script(GH_AUTH_CAPTURE_SCRIPT);

    if let Ok(local_data) = app.path().app_local_data_dir() {
        let auth_dir = local_data.join("github_auth_profile");
        let _ = fs::create_dir_all(&auth_dir);
        builder = builder.data_directory(auth_dir);
    }

    let auth_win = builder
        .build()
        .map_err(|e| format!("打开 GitHub 授权窗口失败: {e}"))?;

    attach_github_auth_handler(&auth_win, app);
    Ok(())
}

#[cfg(target_os = "windows")]
fn attach_github_auth_handler(auth_win: &tauri::WebviewWindow, app: &AppHandle) {
    use webview2_com::{take_pwstr, WebMessageReceivedEventHandler};
    use windows::core::PWSTR;

    let app_handle = app.clone();
    let win_handle = auth_win.clone();
    let _ = auth_win.with_webview(move |wv| unsafe {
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
                if msg.starts_with('{') {
                    if let Ok(parsed) = serde_json::from_str::<GhAuthTokenMsg>(&msg) {
                        if parsed.msg_type == "__GVP_GH_TOKEN__" && !parsed.token.is_empty() {
                            let app_clone = app_handle.clone();
                            let win_close = win_handle.clone();
                            let tok = parsed.token;
                            tauri::async_runtime::spawn(async move {
                                let app_close = app_clone.clone();
                                let _ = app_close.run_on_main_thread(move || {
                                    let _ = win_close.close();
                                });
                                let _ = github_login(&app_clone, tok).await;
                                let app_ui = app_clone.clone();
                                let _ = app_clone.run_on_main_thread(move || {
                                    show_control_window(&app_ui);
                                });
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
fn attach_github_auth_handler(_auth_win: &tauri::WebviewWindow, _app: &AppHandle) {}

pub async fn github_login_from_gh_cli(app: &AppHandle) -> Result<(), String> {
    let token = tokio::task::spawn_blocking(|| -> Result<String, String> {
        let mut cmd = std::process::Command::new("gh");
        cmd.args(["auth", "token"]);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let output = cmd
            .output()
            .map_err(|_| "未检测到本机 GitHub CLI (gh)，请使用一键授权窗口登录".to_string())?;
        if !output.status.success() {
            return Err("本机 GitHub CLI 尚未登录，请使用一键授权窗口登录".to_string());
        }
        let tok = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if tok.is_empty() {
            return Err("未能从 GitHub CLI 读取到有效 Token".to_string());
        }
        Ok(tok)
    })
    .await
    .map_err(|e| format!("调用 GitHub CLI 失败: {e}"))??;

    github_login(app, token).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_roundtrip_utf8_json() {
        let src = r#"{"language":"zh","title":"无限暖暖3.0 🎮","opacity":0.85}"#;
        let enc = base64_encode(src.as_bytes());
        let with_newlines = format!("{}\n{}", &enc[..12], &enc[12..]);
        let dec = base64_decode(&with_newlines).expect("decode should succeed");
        assert_eq!(String::from_utf8(dec).unwrap(), src);
    }
}

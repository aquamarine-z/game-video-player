use crate::config::{AppConfig, PlaybackBookmark, ShortcutAction};
use crate::github_sync::{
    build_sync_status, CloudConfigSummary, DeviceFlowState, GithubSyncConfig, GithubSyncStatus,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize)]
pub struct ShortcutEntry {
    pub action: ShortcutAction,
    pub label: String,
    pub shortcuts: Vec<String>,
    pub default_shortcut: String,
}

#[derive(Debug, Clone)]
pub struct PendingRestore {
    pub url: String,
    pub position: f64,
    pub volume: f64,
    pub muted: bool,
    pub toast: String,
    pub expires_at_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GamepadButton {
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
    Start,
    Back,
    L3,
    R3,
    LB,
    RB,
    LT,
    RT,
    A,
    B,
    X,
    Y,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingChord {
    Keyboard(BTreeSet<u16>),
    Gamepad(BTreeSet<GamepadButton>),
}

#[derive(Debug, Clone)]
pub struct CompiledBinding {
    pub action: ShortcutAction,
    pub raw: String,
    pub chord: BindingChord,
}

#[derive(Debug, Default)]
pub struct RecordingState {
    pub active: bool,
    pub target_action: Option<ShortcutAction>,
    pub peak_vks: BTreeSet<u16>,
    pub peak_gp: BTreeSet<GamepadButton>,
    pub last_preview: String,
    pub saw_any_press: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct EpisodeItem {
    pub index: usize,
    pub title: String,
    #[serde(default)]
    pub duration: String,
    #[serde(default)]
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct EpisodeListState {
    #[serde(default)]
    pub site: String,
    #[serde(default)]
    pub has_episodes: bool,
    #[serde(default)]
    pub current_index: isize,
    #[serde(default)]
    pub items: Vec<EpisodeItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppStateSnapshot {
    pub language: String,
    pub home_url: String,
    pub current_url: String,
    pub last_title: String,
    pub last_position: f64,
    pub last_duration: f64,
    pub volume: f64,
    pub muted: bool,
    pub is_playing: bool,
    pub web_fullscreen: bool,
    pub danmaku_enabled: bool,
    pub always_on_top: bool,
    pub click_through: bool,
    pub decorations: bool,
    pub borderless_radius: u32,
    pub borderless_feather: u32,
    pub fullscreen: bool,
    pub opacity: f64,
    pub player_visible: bool,
    pub bound_bookmark_id: Option<String>,
    pub shortcuts: Vec<ShortcutEntry>,
    pub bookmarks: Vec<PlaybackBookmark>,
    pub github_sync: GithubSyncStatus,
    pub episodes: EpisodeListState,
}

pub struct RuntimeState {
    pub config: AppConfig,
    pub github_sync: GithubSyncConfig,
    pub github_pending_first_choice: bool,
    pub github_cloud_summary: Option<CloudConfigSummary>,
    pub github_syncing: bool,
    pub github_last_error: Option<String>,
    pub github_repo_not_private: bool,
    pub github_device_flow: Option<DeviceFlowState>,
    pub click_through: bool,
    pub player_visible: bool,
    pub fullscreen: bool,
    pub is_playing: bool,
    pub web_fullscreen: bool,
    pub danmaku_enabled: bool,
    pub episodes: EpisodeListState,
    pub current_url: String,
    pub compiled_bindings: Vec<CompiledBinding>,
    pub recording: RecordingState,
    pub pending_restore: Option<PendingRestore>,
    pub restore_guard_until_ms: u64,
    pub last_sync_ms: u64,
    pub last_disk_save_secs: u64,
    pub last_ui_emit_ms: u64,
    pub player_page_loaded: bool,
    pub startup_pull_pending: bool,
    pub bounds_save_gen: u64,
    pub exiting: bool,
}

pub struct AppState(pub Mutex<RuntimeState>);

impl AppState {
    pub fn new(config: AppConfig, github_sync: GithubSyncConfig) -> Self {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let startup_pull_pending = github_sync.logged_in && github_sync.first_sync_completed;
        let current_url = config.last_url.clone();
        let pending_restore = if config.last_position > 1.5 || config.volume < 0.99 || config.muted {
            Some(PendingRestore {
                url: config.last_url.clone(),
                position: config.last_position,
                volume: config.volume,
                muted: config.muted,
                toast: if config.last_position > 1.5 {
                    format!("🔖 已恢复上次播放进度 {}", format_time(config.last_position))
                } else {
                    String::new()
                },
                expires_at_ms: now_ms + 20_000,
            })
        } else {
            None
        };

        Self(Mutex::new(RuntimeState {
            config,
            github_sync,
            github_pending_first_choice: false,
            github_cloud_summary: None,
            github_syncing: false,
            github_last_error: None,
            github_repo_not_private: false,
            github_device_flow: None,
            click_through: false,
            player_visible: true,
            fullscreen: false,
            is_playing: false,
            web_fullscreen: false,
            danmaku_enabled: false,
            episodes: EpisodeListState::default(),
            current_url,
            compiled_bindings: Vec::new(),
            recording: RecordingState::default(),
            pending_restore,
            restore_guard_until_ms: 0,
            last_sync_ms: 0,
            last_disk_save_secs: 0,
            last_ui_emit_ms: 0,
            player_page_loaded: false,
            startup_pull_pending,
            bounds_save_gen: 0,
            exiting: false,
        }))
    }
}

pub fn format_time(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return "00:00".to_string();
    }
    let total = seconds.floor() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

pub fn build_snapshot(runtime: &RuntimeState) -> AppStateSnapshot {
    let shortcuts = ShortcutAction::all()
        .iter()
        .map(|&action| {
            let shortcuts = runtime
                .config
                .shortcuts
                .get(&action)
                .cloned()
                .unwrap_or_default();
            ShortcutEntry {
                action,
                label: action.label().to_string(),
                shortcuts,
                default_shortcut: action.default_shortcut().to_string(),
            }
        })
        .collect();

    AppStateSnapshot {
        language: runtime.config.language.clone(),
        home_url: runtime.config.home_url.clone(),
        current_url: runtime.current_url.clone(),
        last_title: runtime.config.last_title.clone(),
        last_position: runtime.config.last_position,
        last_duration: runtime.config.last_duration,
        volume: runtime.config.volume,
        muted: runtime.config.muted,
        is_playing: runtime.is_playing,
        web_fullscreen: runtime.web_fullscreen,
        danmaku_enabled: runtime.danmaku_enabled,
        always_on_top: runtime.config.always_on_top,
        click_through: runtime.click_through,
        decorations: runtime.config.decorations,
        borderless_radius: runtime.config.borderless_radius,
        borderless_feather: runtime.config.borderless_feather,
        fullscreen: runtime.fullscreen,
        opacity: runtime.config.opacity,
        player_visible: runtime.player_visible,
        bound_bookmark_id: runtime.config.bound_bookmark_id.clone(),
        shortcuts,
        bookmarks: runtime.config.bookmarks.clone(),
        github_sync: build_sync_status(
            &runtime.github_sync,
            &runtime.config,
            runtime.github_pending_first_choice,
            runtime.github_cloud_summary.clone(),
            runtime.github_syncing,
            runtime.github_last_error.clone(),
            runtime.github_repo_not_private,
            runtime.github_device_flow.clone(),
        ),
        episodes: runtime.episodes.clone(),
    }
}

pub fn shortcut_map_from_entries(
    entries: &[(ShortcutAction, Vec<String>)],
) -> BTreeMap<ShortcutAction, Vec<String>> {
    let mut map = BTreeMap::new();
    for &action in ShortcutAction::all() {
        map.insert(action, Vec::new());
    }
    for (action, keys) in entries {
        let mut deduped = Vec::new();
        let mut seen = HashMap::new();
        for k in keys {
            let t = k.trim().to_string();
            if !t.is_empty() && !seen.contains_key(&t) {
                seen.insert(t.clone(), ());
                deduped.push(t);
            }
        }
        map.insert(*action, deduped);
    }
    map
}

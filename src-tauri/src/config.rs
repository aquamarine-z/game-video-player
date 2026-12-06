use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

pub const DEFAULT_BILIBILI_URL: &str = "https://www.bilibili.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutAction {
    TogglePlayPause,
    SeekBackward,
    SeekForward,
    VolumeUp,
    VolumeDown,
    ToggleMute,
    ToggleClickThrough,
    ToggleAlwaysOnTop,
    ToggleDecorations,
    ToggleFullscreen,
    ToggleWebFullscreen,
    ToggleDanmaku,
    TogglePlayerVisibility,
    ToggleControlWindow,
}

impl ShortcutAction {
    pub fn all() -> &'static [ShortcutAction] {
        &[
            ShortcutAction::TogglePlayPause,
            ShortcutAction::SeekBackward,
            ShortcutAction::SeekForward,
            ShortcutAction::VolumeUp,
            ShortcutAction::VolumeDown,
            ShortcutAction::ToggleMute,
            ShortcutAction::ToggleClickThrough,
            ShortcutAction::ToggleAlwaysOnTop,
            ShortcutAction::ToggleDecorations,
            ShortcutAction::ToggleFullscreen,
            ShortcutAction::ToggleWebFullscreen,
            ShortcutAction::ToggleDanmaku,
            ShortcutAction::TogglePlayerVisibility,
            ShortcutAction::ToggleControlWindow,
        ]
    }

    pub fn default_shortcut(self) -> &'static str {
        match self {
            ShortcutAction::TogglePlayPause => "Ctrl+Alt+Space",
            ShortcutAction::SeekBackward => "Ctrl+Alt+Left",
            ShortcutAction::SeekForward => "Ctrl+Alt+Right",
            ShortcutAction::VolumeUp => "Ctrl+Alt+Up",
            ShortcutAction::VolumeDown => "Ctrl+Alt+Down",
            ShortcutAction::ToggleMute => "Ctrl+Alt+M",
            ShortcutAction::ToggleClickThrough => "Ctrl+Alt+P",
            ShortcutAction::ToggleAlwaysOnTop => "Ctrl+Alt+T",
            ShortcutAction::ToggleDecorations => "Ctrl+Alt+B",
            ShortcutAction::ToggleFullscreen => "Ctrl+Alt+Enter",
            ShortcutAction::ToggleWebFullscreen => "Ctrl+Alt+F",
            ShortcutAction::ToggleDanmaku => "Ctrl+Alt+D",
            ShortcutAction::TogglePlayerVisibility => "Ctrl+Alt+H",
            ShortcutAction::ToggleControlWindow => "Ctrl+Alt+S",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ShortcutAction::TogglePlayPause => "播放 / 暂停",
            ShortcutAction::SeekBackward => "快退 5 秒",
            ShortcutAction::SeekForward => "快进 5 秒",
            ShortcutAction::VolumeUp => "音量 +10%",
            ShortcutAction::VolumeDown => "音量 -10%",
            ShortcutAction::ToggleMute => "静音切换",
            ShortcutAction::ToggleClickThrough => "鼠标穿透开关",
            ShortcutAction::ToggleAlwaysOnTop => "置顶在顶部开关",
            ShortcutAction::ToggleDecorations => "无边框模式开关",
            ShortcutAction::ToggleFullscreen => "全屏播放开关",
            ShortcutAction::ToggleWebFullscreen => "网页全屏开关",
            ShortcutAction::ToggleDanmaku => "弹幕开关",
            ShortcutAction::TogglePlayerVisibility => "显示 / 隐藏播放器",
            ShortcutAction::ToggleControlWindow => "显示 / 隐藏控制台",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackBookmark {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub video_title: String,
    #[serde(default)]
    pub custom_label: bool,
    pub url: String,
    pub position: f64,
    pub duration: f64,
    pub volume: f64,
    pub muted: bool,
    pub updated_at: u64,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum StringOrVec {
    One(String),
    Many(Vec<String>),
}

fn deserialize_shortcuts_compat<'de, D>(
    deserializer: D,
) -> Result<BTreeMap<ShortcutAction, Vec<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    struct MapVisitor;
    impl<'de> Visitor<'de> for MapVisitor {
        type Value = BTreeMap<ShortcutAction, Vec<String>>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a map of ShortcutAction to string or string array")
        }

        fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
        where
            M: MapAccess<'de>,
        {
            let mut map = BTreeMap::new();
            while let Some((key, val)) = access.next_entry::<ShortcutAction, StringOrVec>()? {
                let vec = match val {
                    StringOrVec::One(s) => {
                        let t = s.trim().to_string();
                        if t.is_empty() {
                            Vec::new()
                        } else {
                            vec![t]
                        }
                    }
                    StringOrVec::Many(v) => v
                        .into_iter()
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect(),
                };
                map.insert(key, vec);
            }
            Ok(map)
        }
    }

    deserializer.deserialize_map(MapVisitor).map_err(de::Error::custom)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub language: String,
    pub home_url: String,
    pub last_url: String,
    pub last_title: String,
    pub last_position: f64,
    pub last_duration: f64,
    pub volume: f64,
    pub muted: bool,
    pub always_on_top: bool,
    pub decorations: bool,
    pub borderless_radius: u32,
    pub borderless_feather: u32,
    pub opacity: f64,
    pub player_x: Option<i32>,
    pub player_y: Option<i32>,
    pub player_width: Option<u32>,
    pub player_height: Option<u32>,
    pub control_x: Option<i32>,
    pub control_y: Option<i32>,
    pub control_width: Option<u32>,
    pub control_height: Option<u32>,
    pub bound_bookmark_id: Option<String>,
    #[serde(deserialize_with = "deserialize_shortcuts_compat")]
    pub shortcuts: BTreeMap<ShortcutAction, Vec<String>>,
    pub bookmarks: Vec<PlaybackBookmark>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: "zh".to_string(),
            home_url: DEFAULT_BILIBILI_URL.to_string(),
            last_url: DEFAULT_BILIBILI_URL.to_string(),
            last_title: String::new(),
            last_position: 0.0,
            last_duration: 0.0,
            volume: 1.0,
            muted: false,
            always_on_top: true,
            decorations: true,
            borderless_radius: 0,
            borderless_feather: 0,
            opacity: 1.0,
            player_x: None,
            player_y: None,
            player_width: None,
            player_height: None,
            control_x: None,
            control_y: None,
            control_width: None,
            control_height: None,
            bound_bookmark_id: None,
            shortcuts: default_shortcuts_map(),
            bookmarks: Vec::new(),
        }
    }
}

pub fn default_shortcuts_map() -> BTreeMap<ShortcutAction, Vec<String>> {
    let mut map = BTreeMap::new();
    for &action in ShortcutAction::all() {
        map.insert(action, vec![action.default_shortcut().to_string()]);
    }
    map
}

impl AppConfig {
    /// Ensure any newly added ShortcutAction keys exist and values are bounded.
    pub fn ensure_all_actions(&mut self) {
        for &action in ShortcutAction::all() {
            self.shortcuts
                .entry(action)
                .or_insert_with(|| vec![action.default_shortcut().to_string()]);
        }
        if !matches!(self.language.as_str(), "zh" | "en" | "ja" | "ko") {
            self.language = "zh".to_string();
        }
        self.opacity = self.opacity.clamp(0.0, 1.0);
        self.volume = self.volume.clamp(0.0, 1.0);
        self.borderless_radius = self.borderless_radius.min(64);
        self.borderless_feather = self.borderless_feather.min(80);
        if self.home_url.trim().is_empty() {
            self.home_url = DEFAULT_BILIBILI_URL.to_string();
        }
        if self.last_url.trim().is_empty() {
            self.last_url = self.home_url.clone();
        }
        if !self.last_position.is_finite() || self.last_position < 0.0 {
            self.last_position = 0.0;
        }
        if !self.last_duration.is_finite() || self.last_duration < 0.0 {
            self.last_duration = 0.0;
        }
        if let Some(bound_id) = &self.bound_bookmark_id {
            if !self.bookmarks.iter().any(|b| &b.id == bound_id) {
                self.bound_bookmark_id = None;
            }
        }
    }
}

static CONFIG_WRITE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn config_file_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("config.json"))
}

pub fn load_config(app: &AppHandle) -> AppConfig {
    let Some(path) = config_file_path(app) else {
        return AppConfig::default();
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return AppConfig::default();
    };
    let mut cfg = serde_json::from_str::<AppConfig>(&raw).unwrap_or_default();
    cfg.ensure_all_actions();
    cfg
}

pub fn save_config(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_file_path(app).ok_or_else(|| "无法获取配置目录".to_string())?;
    let json =
        serde_json::to_string_pretty(config).map_err(|e| format!("序列化配置失败: {e}"))?;
    let _guard = CONFIG_WRITE_LOCK.lock().unwrap();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
    }
    fs::write(&path, json).map_err(|e| format!("写入配置文件失败: {e}"))?;
    Ok(())
}

pub fn save_config_async(app: &AppHandle, config: AppConfig) {
    let Some(path) = config_file_path(app) else {
        return;
    };
    let Ok(json) = serde_json::to_string_pretty(&config) else {
        return;
    };
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = CONFIG_WRITE_LOCK.lock().unwrap();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&path, json);
    });
}

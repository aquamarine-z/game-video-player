export type ShortcutAction =
  | "toggle_play_pause"
  | "seek_backward"
  | "seek_forward"
  | "volume_up"
  | "volume_down"
  | "toggle_mute"
  | "toggle_click_through"
  | "toggle_always_on_top"
  | "toggle_decorations"
  | "toggle_fullscreen"
  | "toggle_web_fullscreen"
  | "toggle_danmaku"
  | "toggle_player_visibility"
  | "toggle_control_window";

export interface ShortcutEntry {
  action: ShortcutAction;
  label: string;
  shortcuts: string[];
  default_shortcut: string;
}

export interface PlaybackBookmark {
  id: string;
  label: string;
  video_title?: string;
  custom_label?: boolean;
  url: string;
  position: number;
  duration: number;
  volume: number;
  muted: boolean;
  updated_at: number;
}

export interface CloudConfigSummary {
  bookmark_count: number;
  last_title: string;
  language: string;
  sha: string;
}

export interface DeviceFlowState {
  active: boolean;
  user_code: string;
  verification_uri: string;
  expires_at: number;
}

export interface GithubSyncStatus {
  logged_in: boolean;
  username: string;
  avatar_url: string;
  first_sync_completed: boolean;
  pending_first_choice: boolean;
  cloud_summary: CloudConfigSummary | null;
  local_summary: CloudConfigSummary | null;
  syncing: boolean;
  last_synced_at: number;
  next_sync_at: number;
  has_pending_changes: boolean;
  last_error: string | null;
  repo_not_private_warning: boolean;
  oauth_client_id: string;
  device_flow: DeviceFlowState | null;
}

export interface EpisodeItem {
  index: number;
  title: string;
  duration: string;
  active: boolean;
}

export interface EpisodeListState {
  site: string;
  hasEpisodes: boolean;
  currentIndex: number;
  items: EpisodeItem[];
}

export interface AppStateSnapshot {
  language: "zh" | "en" | "ja" | "ko";
  home_url: string;
  current_url: string;
  last_title: string;
  last_position: number;
  last_duration: number;
  volume: number;
  muted: boolean;
  is_playing: boolean;
  web_fullscreen: boolean;
  danmaku_enabled: boolean;
  always_on_top: boolean;
  click_through: boolean;
  decorations: boolean;
  borderless_radius: number;
  borderless_feather: number;
  fullscreen: boolean;
  opacity: number;
  player_visible: boolean;
  bound_bookmark_id: string | null;
  shortcuts: ShortcutEntry[];
  bookmarks: PlaybackBookmark[];
  github_sync: GithubSyncStatus;
  episodes: EpisodeListState;
}

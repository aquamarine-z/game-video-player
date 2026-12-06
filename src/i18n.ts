import type { ShortcutAction } from "./types";

export type LangCode = "zh" | "en" | "ja" | "ko";

export interface I18nStrings {
  loading: string;
  hideBtn: string;
  pillThru: string;
  pillFull: string;
  pillTop: string;
  tabControl: string;
  tabBookmarks: string;
  tabHotkeys: string;
  tabSettings: string;
  boundBannerPrefix: string;
  boundBannerSub: string;
  viewBtn: string;
  unbindBtn: string;
  urlHeader: string;
  urlPlaceholder: string;
  goBtn: string;
  siteHome: string;
  siteLive: string;
  siteAnime: string;
  screenFullTitle: string;
  screenFullExit: string;
  screenFullSub: string;
  winFullTitle: string;
  winFullSub: string;
  stateOn: string;
  stateActive: string;
  stateToggle: string;
  rowClickThru: string;
  rowAlwaysTop: string;
  rowFrameless: string;
  borderlessRadiusTitle: string;
  borderlessFeatherTitle: string;
  borderlessNeedFramelessHint: string;
  rowShowPlayer: string;
  hotkeyLabelPrefix: string;
  opacityTitle: string;
  cornerTL: string;
  cornerTR: string;
  cornerBL: string;
  cornerBR: string;
  bmSaveHeader: string;
  bmNotePlaceholder: string;
  bmSaveBtn: string;
  bmSavingBtn: string;
  bmLastMemory: string;
  bmEmptyTitle: string;
  bmEmptySub: string;
  bmBoundTag: string;
  bmVolLabel: string;
  bmMutedLabel: string;
  bmJumpBtn: string;
  bmBindBtn: string;
  bmUnbindBtn: string;
  hkHeader: string;
  hkRowSub: string;
  hkHint: string;
  hkReset: string;
  hkCancel: string;
  hkSave: string;
  hkSaving: string;
  hkAdd: string;
  hkCancelRec: string;
  hkNoBind: string;
  hkRecWaiting: string;
  hkRecPressing: string;
  hkRecRelease: string;
  setLangTitle: string;
  setLangSub: string;
  setExportTitle: string;
  setExportSub: string;
  setExportBtn: string;
  setImportBtn: string;
  setCopyBtn: string;
  setInstanceTitle: string;
  setInstanceSub: string;
  msgSavedHotkeys: string;
  msgCanceledHotkeys: string;
  msgResetHotkeys: string;
  msgSavedBookmark: string;
  msgUpdatedBookmark: string;
  msgExportedOk: string;
  msgImportedOk: string;
  msgCopiedJson: string;
  msgLangChanged: string;
  syncRowTitle: string;
  syncRowUnlogged: string;
  syncRowPending: string;
  syncRowSynced: string;
  syncBackBtn: string;
  syncPageTitle: string;
  syncTokenHint: string;
  syncGenTokenBtn: string;
  syncGhCliBtn: string;
  syncDeviceWait: string;
  syncDeviceReopen: string;
  syncDeviceCancel: string;
  syncDeviceCopied: string;
  syncDeviceCopyBtn: string;
  syncClientIdLabel: string;
  syncTokenPlaceholder: string;
  syncLoginBtn: string;
  syncLoggingIn: string;
  syncPublicWarnTitle: string;
  syncPublicWarnSub: string;
  syncOpenReposBtn: string;
  syncFirstTitle: string;
  syncFirstSub: string;
  syncModalCloudLabel: string;
  syncModalLocalLabel: string;
  syncUseCloudBtn: string;
  syncUseLocalBtn: string;
  syncPendingLabel: string;
  syncCleanLabel: string;
  syncNextAt: string;
  syncPullBtn: string;
  syncUploadBtn: string;
  syncLogoutBtn: string;
  syncRepoLabel: string;
  syncLastTime: string;
  syncAutoHint: string;
  epTitle: string;
  epPrev: string;
  epNext: string;
  epListBtn: string;
  msgSyncPulled: string;
  msgSyncUploaded: string;
  msgSyncLoggedOut: string;
  actions: Record<ShortcutAction, string>;
}

const zh: I18nStrings = {
  loading: "正在唤醒控制台...",
  hideBtn: "隐藏",
  pillThru: "穿透中",
  pillFull: "全屏",
  pillTop: "置顶",
  tabControl: "控制中心",
  tabBookmarks: "进度书签",
  tabHotkeys: "快捷键",
  tabSettings: "设置",
  boundBannerPrefix: "实时绑定：",
  boundBannerSub: "自动回写跳转与进度",
  viewBtn: "查看",
  unbindBtn: "解绑",
  urlHeader: "视频地址（自动保持 Cookie）",
  urlPlaceholder: "输入 B 站链接或网址...",
  goBtn: "前往",
  siteHome: "B站首页",
  siteLive: "B站直播",
  siteAnime: "番剧",
  screenFullTitle: "一键全屏播放",
  screenFullExit: "退出全屏播放",
  screenFullSub: "屏幕全屏并铺满视频",
  winFullTitle: "窗口全屏播放",
  winFullSub: "浮窗内视频铺满窗口",
  stateOn: "开启",
  stateActive: "全屏中",
  stateToggle: "切换",
  rowClickThru: "鼠标穿透（不吸收点击）",
  rowAlwaysTop: "窗口置顶在顶部",
  rowFrameless: "无边框浮窗模式",
  borderlessRadiusTitle: "无边框窗口圆角（0 ~ 48 px）",
  borderlessFeatherTitle: "边缘羽化透明（0 ~ 64 px）",
  borderlessNeedFramelessHint: "开启无边框后生效",
  rowShowPlayer: "显示播放器窗口",
  hotkeyLabelPrefix: "快捷键",
  opacityTitle: "浮窗不透明度（0% ~ 100%）",
  cornerTL: "左上",
  cornerTR: "右上",
  cornerBL: "左下",
  cornerBR: "右下",
  bmSaveHeader: "保存当前播放进度",
  bmNotePlaceholder: "可选备注，留空用标题...",
  bmSaveBtn: "保存进度",
  bmSavingBtn: "保存中...",
  bmLastMemory: "上次记忆：",
  bmEmptyTitle: "暂无播放进度书签",
  bmEmptySub: "点击上方“保存进度”即可记录当前地址、秒数与音量。",
  bmBoundTag: "绑定中",
  bmVolLabel: "音量",
  bmMutedLabel: "静音",
  bmJumpBtn: "普通跳转",
  bmBindBtn: "绑定",
  bmUnbindBtn: "解绑",
  hkHeader: "全局快捷键 & 手柄组合",
  hkRowSub: "自定义键盘多键与手柄组合键",
  hkHint: "支持多绑定：点添加后按下键盘多键或手柄组合，松开确认",
  hkReset: "恢复默认",
  hkCancel: "取消保存",
  hkSave: "保存",
  hkSaving: "保存中",
  hkAdd: "添加",
  hkCancelRec: "取消录制",
  hkNoBind: "未绑定",
  hkRecWaiting: "请按下键盘或手柄组合键...",
  hkRecPressing: "正在按下：",
  hkRecRelease: "（松开完成）",
  setLangTitle: "界面语言 (I18N)",
  setLangSub: "支持中 / 英 / 日 / 韩四语切换",
  setExportTitle: "配置备份导出与导入",
  setExportSub: "将全部设置（含窗口大小、圆角羽化）、快捷键与书签导出或导入 JSON",
  setExportBtn: "导出全部设置",
  setImportBtn: "导入 JSON",
  setCopyBtn: "复制 JSON",
  setInstanceTitle: "单实例托盘驻留",
  setInstanceSub: "重复启动将自动呼出已有控制台",
  msgSavedHotkeys: "快捷键已保存并生效",
  msgCanceledHotkeys: "已取消未保存修改",
  msgResetHotkeys: "已恢复默认快捷键",
  msgSavedBookmark: "已保存当前播放进度",
  msgUpdatedBookmark: "已更新书签进度",
  msgExportedOk: "全部设置已导出：",
  msgImportedOk: "已导入并应用全部设置：",
  msgCopiedJson: "设置 JSON 已复制",
  msgLangChanged: "语言已切换为简体中文",
  syncRowTitle: "GitHub 云端同步",
  syncRowUnlogged: "未登录",
  syncRowPending: "待选策略",
  syncRowSynced: "已开启同步",
  syncBackBtn: "设置",
  syncPageTitle: "GitHub 配置同步",
  syncTokenHint: "用本机主浏览器授权，不生成多余 PAT 令牌",
  syncGenTokenBtn: "主浏览器一键授权 GitHub",
  syncGhCliBtn: "本机 gh 一键登录",
  syncDeviceWait: "已在浏览器打开授权页，粘贴下方验证码并点确认",
  syncDeviceReopen: "重新打开",
  syncDeviceCancel: "取消授权",
  syncDeviceCopied: "已复制验证码：",
  syncDeviceCopyBtn: "复制验证码",
  syncClientIdLabel: "OAuth Client ID",
  syncTokenPlaceholder: "或粘贴已有 ghp_... 令牌",
  syncLoginBtn: "登录并检测仓库",
  syncLoggingIn: "检测中...",
  syncPublicWarnTitle: "仓库 aqua-settings-sync 非私有",
  syncPublicWarnSub: "请先在 GitHub 手动删除或转为 Private 私有后再登录",
  syncOpenReposBtn: "前往 GitHub 管理仓库",
  syncFirstTitle: "选择配置同步方式",
  syncFirstSub: "检测到云端已存在配置，请选择保留本地或云端同步",
  syncModalCloudLabel: "云端配置",
  syncModalLocalLabel: "本机配置",
  syncUseCloudBtn: "云端同步本地",
  syncUseLocalBtn: "保留本地覆盖云端",
  syncPendingLabel: "待同步改动",
  syncCleanLabel: "与云端一致",
  syncNextAt: "下次同步 ",
  syncPullBtn: "立即拉取",
  syncUploadBtn: "立即上传",
  syncLogoutBtn: "退出登录",
  syncRepoLabel: "私有仓库：aqua-settings-sync / game-viedo-player",
  syncLastTime: "最近同步：",
  syncAutoHint: "改动暂存统一文件，整点/:30自动或手动同步",
  epTitle: "视频选集",
  epPrev: "上一集",
  epNext: "下一集",
  epListBtn: "选集列表",
  msgSyncPulled: "已拉取并更新云端配置",
  msgSyncUploaded: "已上传最新配置到云端",
  msgSyncLoggedOut: "已退出 GitHub 同步",
  actions: {
    toggle_play_pause: "播放 / 暂停",
    seek_backward: "快退 5 秒",
    seek_forward: "快进 5 秒",
    volume_up: "音量 +10%",
    volume_down: "音量 -10%",
    toggle_mute: "静音切换",
    toggle_click_through: "鼠标穿透开关",
    toggle_always_on_top: "置顶在顶部开关",
    toggle_decorations: "无边框模式开关",
    toggle_fullscreen: "全屏播放开关",
    toggle_web_fullscreen: "窗口全屏开关",
    toggle_danmaku: "弹幕开关",
    toggle_player_visibility: "显示/隐藏播放器",
    toggle_control_window: "显示/隐藏控制台",
  },
};

const en: I18nStrings = {
  loading: "Waking panel...",
  hideBtn: "Hide",
  pillThru: "Thru",
  pillFull: "Full",
  pillTop: "Top",
  tabControl: "Controls",
  tabBookmarks: "Marks",
  tabHotkeys: "Hotkeys",
  tabSettings: "Settings",
  boundBannerPrefix: "Live Sync: ",
  boundBannerSub: "Auto-saves URL & time",
  viewBtn: "View",
  unbindBtn: "Unbind",
  urlHeader: "Video URL (Keeps Cookie)",
  urlPlaceholder: "Enter Bilibili or web URL...",
  goBtn: "Go",
  siteHome: "Bili Home",
  siteLive: "Bili Live",
  siteAnime: "Anime",
  screenFullTitle: "Screen Fullscreen",
  screenFullExit: "Exit Fullscreen",
  screenFullSub: "Fill monitor & video",
  winFullTitle: "Window Fullscreen",
  winFullSub: "Fill video in window",
  stateOn: "On",
  stateActive: "Active",
  stateToggle: "Toggle",
  rowClickThru: "Click-Through Mode",
  rowAlwaysTop: "Always On Top",
  rowFrameless: "Frameless Overlay",
  borderlessRadiusTitle: "Corner Radius (0 ~ 48 px)",
  borderlessFeatherTitle: "Edge Feathering (0 ~ 64 px)",
  borderlessNeedFramelessHint: "Active when frameless",
  rowShowPlayer: "Show Player Win",
  hotkeyLabelPrefix: "Key",
  opacityTitle: "Opacity (0% ~ 100%)",
  cornerTL: "TL",
  cornerTR: "TR",
  cornerBL: "BL",
  cornerBR: "BR",
  bmSaveHeader: "Save Play Progress",
  bmNotePlaceholder: "Note (blank uses title)...",
  bmSaveBtn: "Save Pos",
  bmSavingBtn: "Saving...",
  bmLastMemory: "Last: ",
  bmEmptyTitle: "No Saved Progress",
  bmEmptySub: "Click Save Pos above to store URL, time and volume.",
  bmBoundTag: "Bound",
  bmVolLabel: "Vol",
  bmMutedLabel: "Muted",
  bmJumpBtn: "Jump",
  bmBindBtn: "Bind",
  bmUnbindBtn: "Unbind",
  hkHeader: "Global Keys & Gamepad",
  hkRowSub: "Multi-key & gamepad shortcuts",
  hkHint: "Multi-bind: Click Add, press keys or pad combo, release to set",
  hkReset: "Reset",
  hkCancel: "Cancel",
  hkSave: "Save",
  hkSaving: "Saving",
  hkAdd: "Add",
  hkCancelRec: "Stop",
  hkNoBind: "Unbound",
  hkRecWaiting: "Press keyboard or pad combo...",
  hkRecPressing: "Held: ",
  hkRecRelease: " (release)",
  setLangTitle: "Language (I18N)",
  setLangSub: "Switch CN / EN / JP / KR",
  setExportTitle: "Export & Import Settings",
  setExportSub: "Export or import all settings (incl. window size), hotkeys & marks as JSON",
  setExportBtn: "Export JSON",
  setImportBtn: "Import JSON",
  setCopyBtn: "Copy JSON",
  setInstanceTitle: "Single Instance",
  setInstanceSub: "Relaunch brings up existing tray panel",
  msgSavedHotkeys: "Hotkeys saved & active",
  msgCanceledHotkeys: "Canceled unsaved edits",
  msgResetHotkeys: "Restored default keys",
  msgSavedBookmark: "Saved play progress",
  msgUpdatedBookmark: "Updated bookmark pos",
  msgExportedOk: "Exported to: ",
  msgImportedOk: "Imported & applied: ",
  msgCopiedJson: "Settings JSON copied",
  msgLangChanged: "Language set to English",
  syncRowTitle: "GitHub Cloud Sync",
  syncRowUnlogged: "Offline",
  syncRowPending: "Choose",
  syncRowSynced: "Synced",
  syncBackBtn: "Settings",
  syncPageTitle: "GitHub Config Sync",
  syncTokenHint: "Authorize in your main browser (no extra PATs)",
  syncGenTokenBtn: "Sign in via Main Browser",
  syncGhCliBtn: "Use Local gh CLI",
  syncDeviceWait: "Browser opened. Paste code below and authorize",
  syncDeviceReopen: "Reopen",
  syncDeviceCancel: "Cancel",
  syncDeviceCopied: "Code copied: ",
  syncDeviceCopyBtn: "Copy Code",
  syncClientIdLabel: "OAuth Client ID",
  syncTokenPlaceholder: "Or paste ghp_... token",
  syncLoginBtn: "Sign In & Check Repo",
  syncLoggingIn: "Checking...",
  syncPublicWarnTitle: "Repo aqua-settings-sync is Public",
  syncPublicWarnSub: "Delete or make it Private on GitHub first",
  syncOpenReposBtn: "Manage GitHub Repos",
  syncFirstTitle: "Choose Sync Strategy",
  syncFirstSub: "Cloud config exists; keep local or pull cloud?",
  syncModalCloudLabel: "Cloud Config",
  syncModalLocalLabel: "Local Config",
  syncUseCloudBtn: "Cloud to Local",
  syncUseLocalBtn: "Local to Cloud",
  syncPendingLabel: "Pending Edits",
  syncCleanLabel: "Up to Date",
  syncNextAt: "Next sync ",
  syncPullBtn: "Pull Now",
  syncUploadBtn: "Push Now",
  syncLogoutBtn: "Sign Out",
  syncRepoLabel: "Private: aqua-settings-sync / game-viedo-player",
  syncLastTime: "Synced: ",
  syncAutoHint: "Edits batched locally; auto-syncs at :00/:30",
  epTitle: "Episodes",
  epPrev: "Prev Ep",
  epNext: "Next Ep",
  epListBtn: "Ep List",
  msgSyncPulled: "Pulled cloud settings",
  msgSyncUploaded: "Uploaded settings to cloud",
  msgSyncLoggedOut: "Signed out of GitHub",
  actions: {
    toggle_play_pause: "Play / Pause",
    seek_backward: "Back 5s",
    seek_forward: "Skip 5s",
    volume_up: "Vol +10%",
    volume_down: "Vol -10%",
    toggle_mute: "Mute Toggle",
    toggle_click_through: "Click-Thru Key",
    toggle_always_on_top: "Pin Top Key",
    toggle_decorations: "Frameless Key",
    toggle_fullscreen: "Fullscreen Key",
    toggle_web_fullscreen: "Win Full Key",
    toggle_danmaku: "Danmaku Key",
    toggle_player_visibility: "Show/Hide Win",
    toggle_control_window: "Show/Hide Panel",
  },
};

const ja: I18nStrings = {
  loading: "操作盤を起動中...",
  hideBtn: "隠す",
  pillThru: "透過中",
  pillFull: "全画面",
  pillTop: "最前面",
  tabControl: "操作盤",
  tabBookmarks: "しおり",
  tabHotkeys: "キー設定",
  tabSettings: "設定",
  boundBannerPrefix: "同期中：",
  boundBannerSub: "URLと位置を自動保存",
  viewBtn: "表示",
  unbindBtn: "解除",
  urlHeader: "動画URL（Cookie保持）",
  urlPlaceholder: "BilibiliやURLを入力...",
  goBtn: "開く",
  siteHome: "ホーム",
  siteLive: "生放送",
  siteAnime: "アニメ",
  screenFullTitle: "画面全画面再生",
  screenFullExit: "全画面を解除",
  screenFullSub: "モニタ全体に動画を拡大",
  winFullTitle: "窓内全画面再生",
  winFullSub: "浮遊窓内に動画を最大化",
  stateOn: "開始",
  stateActive: "全画面",
  stateToggle: "切替",
  rowClickThru: "マウス透過（クリック通過）",
  rowAlwaysTop: "最前面に固定表示",
  rowFrameless: "枠なし浮遊モード",
  borderlessRadiusTitle: "ウィンドウ角丸（0 ~ 48 px）",
  borderlessFeatherTitle: "エッジフェザー透過（0 ~ 64 px）",
  borderlessNeedFramelessHint: "枠なしモードで有効",
  rowShowPlayer: "再生窓を表示する",
  hotkeyLabelPrefix: "キー",
  opacityTitle: "不透明度（0% ~ 100%）",
  cornerTL: "左上",
  cornerTR: "右上",
  cornerBL: "左下",
  cornerBR: "右下",
  bmSaveHeader: "再生位置を保存",
  bmNotePlaceholder: "メモ（空欄でタイトル）...",
  bmSaveBtn: "位置保存",
  bmSavingBtn: "保存中...",
  bmLastMemory: "前回記録：",
  bmEmptyTitle: "保存済みの位置なし",
  bmEmptySub: "上の位置保存でURL・秒数・音量を記録できます。",
  bmBoundTag: "同期中",
  bmVolLabel: "音量",
  bmMutedLabel: "消音",
  bmJumpBtn: "通常移動",
  bmBindBtn: "同期",
  bmUnbindBtn: "解除",
  hkHeader: "ショートカット & パッド",
  hkRowSub: "複数キー・パッド組合せ設定",
  hkHint: "複数登録可：追加後にキーやパッド同時押し、離して確定",
  hkReset: "初期化",
  hkCancel: "取消",
  hkSave: "保存",
  hkSaving: "保存中",
  hkAdd: "追加",
  hkCancelRec: "中止",
  hkNoBind: "未設定",
  hkRecWaiting: "キーまたはパッドを押してください...",
  hkRecPressing: "入力中：",
  hkRecRelease: "（離して確定）",
  setLangTitle: "表示言語 (I18N)",
  setLangSub: "中・英・日・韓の4言語に対応",
  setExportTitle: "設定データの書き出し・読み込み",
  setExportSub: "全設定（窓サイズ含む）・キー・しおりをJSON出力/取込",
  setExportBtn: "JSON 書き出し",
  setImportBtn: "JSON 読み込み",
  setCopyBtn: "JSON コピー",
  setInstanceTitle: "単一起動とトレイ常駐",
  setInstanceSub: "再起動時は既存ウィンドウを表示",
  msgSavedHotkeys: "キー設定を保存しました",
  msgCanceledHotkeys: "未保存の変更を取消",
  msgResetHotkeys: "初期キーに戻しました",
  msgSavedBookmark: "再生位置を保存しました",
  msgUpdatedBookmark: "しおりを更新しました",
  msgExportedOk: "書き出し完了：",
  msgImportedOk: "読み込み適用完了：",
  msgCopiedJson: "JSONをコピーしました",
  msgLangChanged: "日本語に切り替えました",
  syncRowTitle: "GitHub 同期設定",
  syncRowUnlogged: "未接続",
  syncRowPending: "要選択",
  syncRowSynced: "同期中",
  syncBackBtn: "設定",
  syncPageTitle: "GitHub 設定同期",
  syncTokenHint: "既定ブラウザで承認（不要な PAT は増えません）",
  syncGenTokenBtn: "既定ブラウザでワンクリック認証",
  syncGhCliBtn: "ローカル gh で認証",
  syncDeviceWait: "ブラウザで開きました。下のコードを入力して承認",
  syncDeviceReopen: "再度開く",
  syncDeviceCancel: "キャンセル",
  syncDeviceCopied: "コピー済み：",
  syncDeviceCopyBtn: "コードコピー",
  syncClientIdLabel: "OAuth Client ID",
  syncTokenPlaceholder: "既存の ghp_... を入力",
  syncLoginBtn: "接続してリポ確認",
  syncLoggingIn: "確認中...",
  syncPublicWarnTitle: "aqua-settings-sync が公開状態です",
  syncPublicWarnSub: "GitHub で削除または非公開(Private)にしてください",
  syncOpenReposBtn: "GitHub リポ管理へ",
  syncFirstTitle: "同期方式を選択",
  syncFirstSub: "クラウドを反映するかローカルで上書きするか選択",
  syncModalCloudLabel: "クラウド設定",
  syncModalLocalLabel: "ローカル設定",
  syncUseCloudBtn: "クラウド優先",
  syncUseLocalBtn: "ローカル上書",
  syncPendingLabel: "未送信の変更",
  syncCleanLabel: "同期済み",
  syncNextAt: "次回同期 ",
  syncPullBtn: "今すぐ取得",
  syncUploadBtn: "今すぐ送信",
  syncLogoutBtn: "接続解除",
  syncRepoLabel: "非公開：aqua-settings-sync / game-viedo-player",
  syncLastTime: "最終同期：",
  syncAutoHint: "変更を統合保存し毎時00/30分または手動で同期",
  epTitle: "動画選集",
  epPrev: "前の話",
  epNext: "次の話",
  epListBtn: "選集一覧",
  msgSyncPulled: "クラウド設定を取得しました",
  msgSyncUploaded: "設定をクラウドに送信しました",
  msgSyncLoggedOut: "GitHub 同期を解除しました",
  actions: {
    toggle_play_pause: "再生 / 停止",
    seek_backward: "5秒戻し",
    seek_forward: "5秒送り",
    volume_up: "音量 +10%",
    volume_down: "音量 -10%",
    toggle_mute: "消音切替",
    toggle_click_through: "透過切替キー",
    toggle_always_on_top: "最前面切替",
    toggle_decorations: "枠なし切替",
    toggle_fullscreen: "全画面切替",
    toggle_web_fullscreen: "窓全画面切替",
    toggle_danmaku: "弾幕切替",
    toggle_player_visibility: "再生窓表示",
    toggle_control_window: "操作盤表示",
  },
};

const ko: I18nStrings = {
  loading: "제어창 여는 중...",
  hideBtn: "숨김",
  pillThru: "투과중",
  pillFull: "전체",
  pillTop: "고정",
  tabControl: "제어센터",
  tabBookmarks: "북마크",
  tabHotkeys: "단축키",
  tabSettings: "설정",
  boundBannerPrefix: "실시간 연동: ",
  boundBannerSub: "URL과 재생위치 자동 저장",
  viewBtn: "보기",
  unbindBtn: "해제",
  urlHeader: "영상 주소 (쿠키 자동 유지)",
  urlPlaceholder: "Bilibili 또는 URL 입력...",
  goBtn: "이동",
  siteHome: "Bili 홈",
  siteLive: "Bili 생방",
  siteAnime: "애니",
  screenFullTitle: "전체 화면 재생",
  screenFullExit: "전체 화면 해제",
  screenFullSub: "모니터 전체에 영상 채움",
  winFullTitle: "창 전체 재생",
  winFullSub: "플로팅 창에 영상 채움",
  stateOn: "켜기",
  stateActive: "전체중",
  stateToggle: "전환",
  rowClickThru: "마우스 투과 (클릭 통과)",
  rowAlwaysTop: "항상 위에 고정",
  rowFrameless: "테두리 없는 창 모드",
  borderlessRadiusTitle: "창 모서리 둥글기 (0 ~ 48 px)",
  borderlessFeatherTitle: "가장자리 페더 투명 (0 ~ 64 px)",
  borderlessNeedFramelessHint: "테두리 없음에서 적용",
  rowShowPlayer: "플레이어 창 표시",
  hotkeyLabelPrefix: "단축키",
  opacityTitle: "창 불투명도 (0% ~ 100%)",
  cornerTL: "좌상",
  cornerTR: "우상",
  cornerBL: "좌하",
  cornerBR: "우하",
  bmSaveHeader: "현재 재생 위치 저장",
  bmNotePlaceholder: "메모(비우면 영상 제목)...",
  bmSaveBtn: "위치 저장",
  bmSavingBtn: "저장 중...",
  bmLastMemory: "최근 기록: ",
  bmEmptyTitle: "저장된 북마크 없음",
  bmEmptySub: "위 위치 저장을 누르면 주소, 시간, 음량이 저장됩니다.",
  bmBoundTag: "연동중",
  bmVolLabel: "음량",
  bmMutedLabel: "음소거",
  bmJumpBtn: "일반 이동",
  bmBindBtn: "연동",
  bmUnbindBtn: "해제",
  hkHeader: "전역 단축키 & 패드 조합",
  hkRowSub: "다중 키보드·패드 단축키 설정",
  hkHint: "다중 등록: 추가 클릭 후 키/패드 동시 입력, 떼면 확정",
  hkReset: "초기화",
  hkCancel: "취소",
  hkSave: "저장",
  hkSaving: "저장중",
  hkAdd: "추가",
  hkCancelRec: "중지",
  hkNoBind: "미지정",
  hkRecWaiting: "키보드 또는 패드 조합 입력...",
  hkRecPressing: "입력 중: ",
  hkRecRelease: " (떼면 확정)",
  setLangTitle: "표시 언어 (I18N)",
  setLangSub: "중/영/일/한 4개 언어 전환",
  setExportTitle: "설정 백업 내보내기 및 가져오기",
  setExportSub: "전체 설정(창 크기 포함)·단축키·북마크를 JSON 저장/불러오기",
  setExportBtn: "JSON 내보내기",
  setImportBtn: "JSON 가져오기",
  setCopyBtn: "JSON 복사",
  setInstanceTitle: "단일 실행 · 트레이",
  setInstanceSub: "재실행 시 기존 창을 트레이에서 열기",
  msgSavedHotkeys: "단축키 저장 및 적용 완료",
  msgCanceledHotkeys: "미저장 변경 취소됨",
  msgResetHotkeys: "기본 단축키로 복원됨",
  msgSavedBookmark: "현재 재생 위치 저장됨",
  msgUpdatedBookmark: "북마크 위치 갱신됨",
  msgExportedOk: "내보내기 완료: ",
  msgImportedOk: "가져와 적용됨: ",
  msgCopiedJson: "설정 JSON 복사됨",
  msgLangChanged: "한국어로 변경되었습니다",
  syncRowTitle: "GitHub 클라우드 동기화",
  syncRowUnlogged: "미연결",
  syncRowPending: "선택필요",
  syncRowSynced: "동기화중",
  syncBackBtn: "설정",
  syncPageTitle: "GitHub 설정 동기화",
  syncTokenHint: "기본 브라우저로 인증 (불필요한 PAT 미생성)",
  syncGenTokenBtn: "기본 브라우저로 GitHub 인증",
  syncGhCliBtn: "로컬 gh CLI 로그인",
  syncDeviceWait: "브라우저가 열렸습니다. 아래 코드 입력 후 승인하세요",
  syncDeviceReopen: "다시 열기",
  syncDeviceCancel: "취소",
  syncDeviceCopied: "코드 복사됨: ",
  syncDeviceCopyBtn: "코드 복사",
  syncClientIdLabel: "OAuth Client ID",
  syncTokenPlaceholder: "기존 ghp_... 토큰 입력",
  syncLoginBtn: "로그인 및 저장소 확인",
  syncLoggingIn: "확인 중...",
  syncPublicWarnTitle: "aqua-settings-sync가 공개됨",
  syncPublicWarnSub: "GitHub에서 삭제하거나 비공개(Private)로 전환하세요",
  syncOpenReposBtn: "GitHub 저장소 관리",
  syncFirstTitle: "동기화 방식 선택",
  syncFirstSub: "클라우드를 적용할지 로컬로 덮어쓸지 선택하세요",
  syncModalCloudLabel: "클라우드 설정",
  syncModalLocalLabel: "로컬 설정",
  syncUseCloudBtn: "클라우드 적용",
  syncUseLocalBtn: "로컬 덮어쓰기",
  syncPendingLabel: "대기 중 변경",
  syncCleanLabel: "최신 상태",
  syncNextAt: "다음 동기화 ",
  syncPullBtn: "지금 받기",
  syncUploadBtn: "지금 올리기",
  syncLogoutBtn: "로그아웃",
  syncRepoLabel: "비공개: aqua-settings-sync / game-viedo-player",
  syncLastTime: "최근 동기화: ",
  syncAutoHint: "변경사항 통합 저장 후 매시 00/30분·수동 동기화",
  epTitle: "회차 목록",
  epPrev: "이전 화",
  epNext: "다음 화",
  epListBtn: "회차 선택",
  msgSyncPulled: "클라우드 설정 반영됨",
  msgSyncUploaded: "클라우드 업로드 완료",
  msgSyncLoggedOut: "GitHub 로그아웃 완료",
  actions: {
    toggle_play_pause: "재생 / 정지",
    seek_backward: "5초 뒤로",
    seek_forward: "5초 앞으로",
    volume_up: "음량 +10%",
    volume_down: "음량 -10%",
    toggle_mute: "음소거 전환",
    toggle_click_through: "마우스 투과",
    toggle_always_on_top: "항상 위 전환",
    toggle_decorations: "테두리 없음",
    toggle_fullscreen: "전체 화면",
    toggle_web_fullscreen: "창 전체 전환",
    toggle_danmaku: "탄막 전환",
    toggle_player_visibility: "창 표시/숨김",
    toggle_control_window: "제어창 전환",
  },
};

export const I18N_MAP: Record<LangCode, I18nStrings> = { zh, en, ja, ko };

export const LANG_OPTIONS: { code: LangCode; label: string }[] = [
  { code: "zh", label: "中文" },
  { code: "en", label: "English" },
  { code: "ja", label: "日本語" },
  { code: "ko", label: "한국어" },
];

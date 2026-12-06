import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  AlertTriangle,
  ArrowLeft,
  Bookmark,
  BookmarkPlus,
  Check,
  ChevronRight,
  Cloud,
  CloudDownload,
  CloudUpload,
  Copy,
  Download,
  Edit3,
  ExternalLink,
  Eye,
  EyeOff,
  Frame,
  Gamepad2,
  Globe,
  Keyboard,
  Languages,
  Link2,
  Link2Off,
  ListVideo,
  LogOut,
  Maximize,
  Maximize2,
  MessageSquare,
  Minimize2,
  MousePointerClick,
  Pin,
  Play,
  Plus,
  RefreshCw,
  RotateCcw,
  RotateCw,
  Settings,
  ShieldCheck,
  SkipBack,
  SkipForward,
  Sliders,
  Sparkles,
  Sun,
  Trash2,
  Upload,
  Volume1,
  Volume2,
  VolumeX,
  X,
} from "lucide-react";
import { I18N_MAP, LANG_OPTIONS, type LangCode } from "./i18n";
import type { AppStateSnapshot, PlaybackBookmark, ShortcutAction } from "./types";

type TabId = "control" | "bookmarks" | "settings";

function formatDuration(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "00:00";
  const total = Math.floor(seconds);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const pad = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${pad(h)}:${pad(m)}:${pad(s)}` : `${pad(m)}:${pad(s)}`;
}

function formatShortcutBadge(raw: string): { isGamepad: boolean; text: string } {
  if (raw.startsWith("Gamepad:")) {
    return { isGamepad: true, text: raw.slice("Gamepad:".length) };
  }
  return { isGamepad: false, text: raw };
}

function ApplePlayIcon() {
  return (
    <svg
      width="16"
      height="16"
      viewBox="0 0 24 24"
      fill="currentColor"
      style={{ display: "block" }}
      aria-hidden="true"
    >
      <path d="M8.4 6.15c0-.96 1.05-1.56 1.88-1.06l9.4 5.85c.78.48.78 1.64 0 2.12l-9.4 5.85c-.83.5-1.88-.1-1.88-1.06V6.15Z" />
    </svg>
  );
}

function ApplePauseIcon() {
  return (
    <svg
      width="16"
      height="16"
      viewBox="0 0 24 24"
      fill="currentColor"
      style={{ display: "block" }}
      aria-hidden="true"
    >
      <rect x="6.5" y="5" width="3.8" height="14" rx="1.4" />
      <rect x="13.7" y="5" width="3.8" height="14" rx="1.4" />
    </svg>
  );
}

function formatSavedAt(unixSecs: number): string {
  if (!unixSecs) return "";
  const d = new Date(unixSecs * 1000);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(
    d.getMinutes()
  )}`;
}

function formatClockTime(unixSecs: number): string {
  if (!unixSecs) return "";
  const d = new Date(unixSecs * 1000);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

export default function App() {
  const [activeTab, setActiveTab] = useState<TabId>("control");
  const [state, setState] = useState<AppStateSnapshot | null>(null);
  const [urlInput, setUrlInput] = useState("https://www.bilibili.com");
  const [bookmarkNote, setBookmarkNote] = useState("");
  const [editingBookmarkId, setEditingBookmarkId] = useState<string | null>(null);
  const [editingLabel, setEditingLabel] = useState("");
  const [draftShortcuts, setDraftShortcuts] = useState<Record<string, string[]>>({});
  const [recordingAction, setRecordingAction] = useState<ShortcutAction | null>(null);
  const [recordingPreview, setRecordingPreview] = useState("");
  const [statusBanner, setStatusBanner] = useState<{
    id: number;
    type: "ok" | "err";
    text: string;
  } | null>(null);
  const [savingShortcuts, setSavingShortcuts] = useState(false);
  const [busyBookmark, setBusyBookmark] = useState(false);
  const [exportingJson, setExportingJson] = useState(false);
  const [importingJson, setImportingJson] = useState(false);
  const [settingsSubPage, setSettingsSubPage] = useState<"main" | "sync" | "shortcuts">("main");
  const [githubTokenInput, setGithubTokenInput] = useState("");
  const [clientIdInput, setClientIdInput] = useState("Ov23liOaxFUwgsJDlgyN");
  const [startingDeviceFlow, setStartingDeviceFlow] = useState(false);
  const [scrubPos, setScrubPos] = useState<number | null>(null);
  const scrubClearTimerRef = useRef<number | null>(null);
  const [episodesMounted, setEpisodesMounted] = useState(false);
  const [episodesOpen, setEpisodesOpen] = useState(false);
  const episodesScrollRef = useRef<HTMLDivElement | null>(null);
  const activeEpisodeRef = useRef<HTMLButtonElement | null>(null);
  const isDirtyShortcutsRef = useRef(false);

  const lang: LangCode = state?.language ?? "zh";
  const t = I18N_MAP[lang] ?? I18N_MAP.zh;

  const showNotice = (type: "ok" | "err", text: string) => {
    setStatusBanner({ id: Date.now() + Math.random(), type, text });
  };

  useEffect(() => {
    if (!statusBanner) return;
    const delay = statusBanner.type === "err" ? 5500 : 2600;
    const timer = window.setTimeout(() => {
      setStatusBanner((prev) => (prev?.id === statusBanner.id ? null : prev));
    }, delay);
    return () => window.clearTimeout(timer);
  }, [statusBanner]);

  const openEpisodesPopover = () => {
    setEpisodesMounted(true);
    window.requestAnimationFrame(() => {
      window.requestAnimationFrame(() => setEpisodesOpen(true));
    });
  };

  const closeEpisodesPopover = () => {
    setEpisodesOpen(false);
  };

  const toggleEpisodesPopover = () => {
    if (episodesOpen) {
      closeEpisodesPopover();
    } else {
      openEpisodesPopover();
    }
  };

  useEffect(() => {
    if (!episodesMounted || episodesOpen) return;
    const timer = window.setTimeout(() => setEpisodesMounted(false), 230);
    return () => window.clearTimeout(timer);
  }, [episodesMounted, episodesOpen]);

  useLayoutEffect(() => {
    if (!episodesMounted) return;
    const container = episodesScrollRef.current;
    const activeEl = activeEpisodeRef.current;
    if (container && activeEl) {
      const targetTop =
        activeEl.offsetTop - container.clientHeight / 2 + activeEl.offsetHeight / 2;
      container.scrollTop = Math.max(0, targetTop);
    }
  }, [episodesMounted]);

  useEffect(() => {
    if (!episodesOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") closeEpisodesPopover();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [episodesOpen]);

  useEffect(() => {
    if (!episodesOpen) return;
    const container = episodesScrollRef.current;
    const activeEl = activeEpisodeRef.current;
    if (container && activeEl) {
      const targetTop =
        activeEl.offsetTop - container.clientHeight / 2 + activeEl.offsetHeight / 2;
      container.scrollTop = Math.max(0, targetTop);
    }
  }, [state?.episodes?.currentIndex, episodesOpen]);

  useEffect(() => {
    if (!state?.episodes?.hasEpisodes && (episodesOpen || episodesMounted)) {
      setEpisodesOpen(false);
    }
  }, [state?.episodes?.hasEpisodes, episodesOpen, episodesMounted]);

  const syncFromSnapshot = (snap: AppStateSnapshot, resetDraft = false) => {
    setState(snap);
    setUrlInput(snap.current_url);
    if (resetDraft) {
      const map: Record<string, string[]> = {};
      for (const item of snap.shortcuts) {
        map[item.action] = [...item.shortcuts];
      }
      setDraftShortcuts(map);
    }
  };

  useEffect(() => {
    let mounted = true;
    invoke<AppStateSnapshot>("get_app_state")
      .then((snap) => {
        if (!mounted) return;
        syncFromSnapshot(snap, true);
      })
      .catch((err) => showNotice("err", String(err)));

    const unlistenState = listen<AppStateSnapshot>("state-updated", (event) => {
      syncFromSnapshot(event.payload, !isDirtyShortcutsRef.current);
    });

    const unlistenPreview = listen<{ action: ShortcutAction; preview: string }>(
      "hotkey-recording-preview",
      (event) => {
        setRecordingAction(event.payload.action);
        setRecordingPreview(event.payload.preview);
      }
    );

    const unlistenDone = listen<{
      action: ShortcutAction;
      shortcut: string;
      cancelled: boolean;
    }>("hotkey-recording-done", (event) => {
      const { action, shortcut, cancelled } = event.payload;
      setRecordingAction(null);
      setRecordingPreview("");
      if (!cancelled && shortcut) {
        setDraftShortcuts((prev) => {
          const existing = prev[action] ?? [];
          if (existing.includes(shortcut)) return prev;
          return {
            ...prev,
            [action]: [...existing, shortcut],
          };
        });
      }
    });

    return () => {
      mounted = false;
      unlistenState.then((fn) => fn());
      unlistenPreview.then((fn) => fn());
      unlistenDone.then((fn) => fn());
    };
  }, []);

  const hasUnsavedShortcuts = useMemo(() => {
    if (!state) return false;
    return state.shortcuts.some((item) => {
      const draft = draftShortcuts[item.action] ?? [];
      if (draft.length !== item.shortcuts.length) return true;
      return draft.some((val, idx) => val !== item.shortcuts[idx]);
    });
  }, [state, draftShortcuts]);

  useEffect(() => {
    isDirtyShortcutsRef.current = hasUnsavedShortcuts || !!recordingAction;
  }, [hasUnsavedShortcuts, recordingAction]);

  const handleNavigate = async (targetUrl?: string) => {
    const url = (targetUrl ?? urlInput).trim();
    if (!url) return;
    try {
      const finalUrl = await invoke<string>("cmd_navigate_player", { url });
      setUrlInput(finalUrl);
      showNotice("ok", `已打开: ${finalUrl}`);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleOpacityChange = async (opacity: number) => {
    const clamped = Math.max(0, Math.min(1, opacity));
    setState((prev) => (prev ? { ...prev, opacity: clamped } : prev));
    try {
      await invoke("cmd_set_opacity", { opacity: clamped });
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const updateOpacityFromPointer = (clientX: number, rect: DOMRect) => {
    const ratio = (clientX - rect.left) / rect.width;
    const pct = Math.round(Math.max(0, Math.min(1, ratio)) * 100);
    handleOpacityChange(pct / 100);
  };

  const handleBorderlessRadiusChange = async (radius: number) => {
    const clamped = Math.max(0, Math.min(48, Math.round(radius)));
    setState((prev) => (prev ? { ...prev, borderless_radius: clamped } : prev));
    try {
      await invoke("cmd_set_borderless_radius", { radius: clamped });
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const updateRadiusFromPointer = (clientX: number, rect: DOMRect) => {
    const ratio = (clientX - rect.left) / rect.width;
    const val = Math.round(Math.max(0, Math.min(1, ratio)) * 48);
    handleBorderlessRadiusChange(val);
  };

  const handleBorderlessFeatherChange = async (feather: number) => {
    const clamped = Math.max(0, Math.min(64, Math.round(feather)));
    setState((prev) => (prev ? { ...prev, borderless_feather: clamped } : prev));
    try {
      await invoke("cmd_set_borderless_feather", { feather: clamped });
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const updateFeatherFromPointer = (clientX: number, rect: DOMRect) => {
    const ratio = (clientX - rect.left) / rect.width;
    const val = Math.round(Math.max(0, Math.min(1, ratio)) * 64);
    handleBorderlessFeatherChange(val);
  };

  const handleTrigger = async (action: ShortcutAction) => {
    try {
      await invoke("cmd_trigger_action", { action });
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleSaveBookmark = async () => {
    setBusyBookmark(true);
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_save_bookmark", {
        label: bookmarkNote.trim() || null,
      });
      syncFromSnapshot(updated, false);
      setBookmarkNote("");
      showNotice("ok", t.msgSavedBookmark);
    } catch (err) {
      showNotice("err", String(err));
    } finally {
      setBusyBookmark(false);
    }
  };

  const handleJumpBookmark = async (bm: PlaybackBookmark) => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_jump_bookmark", { id: bm.id });
      syncFromSnapshot(updated, false);
      showNotice("ok", `普通跳转至「${bm.label}」(${formatDuration(bm.position)})`);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleBindBookmark = async (bm: PlaybackBookmark) => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_bind_bookmark", { id: bm.id });
      syncFromSnapshot(updated, false);
      showNotice("ok", `已绑定并实时同步「${bm.label}」`);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleUnbindBookmark = async () => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_unbind_bookmark");
      syncFromSnapshot(updated, false);
      showNotice("ok", "已解除书签实时绑定");
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handlePrevEpisode = async () => {
    try {
      await invoke("cmd_prev_episode");
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleNextEpisode = async () => {
    try {
      await invoke("cmd_next_episode");
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleSelectEpisode = async (index: number) => {
    try {
      await invoke("cmd_select_episode", { index });
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const commitSeekPosition = async (position: number) => {
    try {
      await invoke("cmd_seek_to", { position });
    } catch (err) {
      showNotice("err", String(err));
    } finally {
      if (scrubClearTimerRef.current) {
        window.clearTimeout(scrubClearTimerRef.current);
      }
      scrubClearTimerRef.current = window.setTimeout(() => {
        setScrubPos(null);
      }, 280);
    }
  };

  const handleUpdateBookmark = async (id: string) => {
    setBusyBookmark(true);
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_update_bookmark", { id });
      syncFromSnapshot(updated, false);
      showNotice("ok", t.msgUpdatedBookmark);
    } catch (err) {
      showNotice("err", String(err));
    } finally {
      setBusyBookmark(false);
    }
  };

  const handleConfirmRename = async (id: string) => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_rename_bookmark", {
        id,
        label: editingLabel,
      });
      syncFromSnapshot(updated, false);
      setEditingBookmarkId(null);
      setEditingLabel("");
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleDeleteBookmark = async (id: string) => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_delete_bookmark", { id });
      syncFromSnapshot(updated, false);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleSaveShortcuts = async () => {
    if (!state) return;
    setSavingShortcuts(true);
    try {
      const payload = state.shortcuts.map((item) => ({
        action: item.action,
        shortcuts: (draftShortcuts[item.action] ?? []).map((s) => s.trim()).filter(Boolean),
      }));
      const updated = await invoke<AppStateSnapshot>("cmd_update_shortcuts", {
        shortcuts: payload,
      });
      syncFromSnapshot(updated, true);
      showNotice("ok", t.msgSavedHotkeys);
    } catch (err) {
      showNotice("err", String(err));
    } finally {
      setSavingShortcuts(false);
    }
  };

  const handleResetShortcuts = async () => {
    setSavingShortcuts(true);
    try {
      await invoke("cmd_stop_hotkey_recording");
      const updated = await invoke<AppStateSnapshot>("cmd_reset_shortcuts");
      syncFromSnapshot(updated, true);
      setRecordingAction(null);
      setRecordingPreview("");
      showNotice("ok", t.msgResetHotkeys);
    } catch (err) {
      showNotice("err", String(err));
    } finally {
      setSavingShortcuts(false);
    }
  };

  const handleToggleRecording = async (action: ShortcutAction) => {
    if (recordingAction === action) {
      setRecordingAction(null);
      setRecordingPreview("");
      await invoke("cmd_stop_hotkey_recording").catch(() => {});
    } else {
      setRecordingAction(action);
      setRecordingPreview("");
      await invoke("cmd_start_hotkey_recording", { action }).catch(() => {});
    }
  };

  const handleRemoveShortcutBinding = (action: ShortcutAction, index: number) => {
    setDraftShortcuts((prev) => {
      const current = prev[action] ?? [];
      return {
        ...prev,
        [action]: current.filter((_, idx) => idx !== index),
      };
    });
  };

  const handleCancelShortcutEdits = async () => {
    if (!state) return;
    await invoke("cmd_stop_hotkey_recording").catch(() => {});
    setRecordingAction(null);
    setRecordingPreview("");
    const map: Record<string, string[]> = {};
    for (const item of state.shortcuts) {
      map[item.action] = [...item.shortcuts];
    }
    setDraftShortcuts(map);
    showNotice("ok", t.msgCanceledHotkeys);
  };

  const handleSetLanguage = async (nextLang: LangCode) => {
    try {
      await invoke("cmd_set_language", { language: nextLang });
      setState((prev) => (prev ? { ...prev, language: nextLang } : prev));
      showNotice("ok", I18N_MAP[nextLang].msgLangChanged);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleExportSettingsJson = async () => {
    setExportingJson(true);
    try {
      const savedPath = await invoke<string | null>("cmd_export_settings_json");
      if (savedPath) {
        showNotice("ok", `${t.msgExportedOk}${savedPath}`);
      }
    } catch (err) {
      showNotice("err", String(err));
    } finally {
      setExportingJson(false);
    }
  };

  const handleImportSettingsJson = async () => {
    setImportingJson(true);
    try {
      const loadedPath = await invoke<string | null>("cmd_import_settings_json");
      if (loadedPath) {
        const snap = await invoke<AppStateSnapshot>("get_app_state");
        syncFromSnapshot(snap, true);
        showNotice("ok", `${t.msgImportedOk}${loadedPath}`);
      }
    } catch (err) {
      showNotice("err", String(err));
    } finally {
      setImportingJson(false);
    }
  };

  const handleCopySettingsJson = async () => {
    try {
      const json = await invoke<string>("cmd_get_settings_json");
      await navigator.clipboard.writeText(json);
      showNotice("ok", t.msgCopiedJson);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleOpenExternal = async (url: string) => {
    try {
      await invoke("cmd_open_external_url", { url });
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleStartDeviceFlow = async () => {
    setStartingDeviceFlow(true);
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_github_start_device_flow", {
        clientId: clientIdInput.trim() || null,
      });
      syncFromSnapshot(updated, false);
      const code = updated.github_sync.device_flow?.user_code;
      if (code) {
        try {
          await navigator.clipboard.writeText(code);
          showNotice("ok", `${t.syncDeviceCopied}${code}`);
        } catch {
          showNotice("ok", code);
        }
      }
    } catch (err) {
      showNotice("err", String(err));
    } finally {
      setStartingDeviceFlow(false);
    }
  };

  const handleCancelDeviceFlow = async () => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_github_cancel_device_flow");
      syncFromSnapshot(updated, false);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleCopyDeviceCode = async (code: string) => {
    try {
      await navigator.clipboard.writeText(code);
      showNotice("ok", `${t.syncDeviceCopied}${code}`);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleGithubCliLogin = async () => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_github_login_gh_cli");
      syncFromSnapshot(updated, !isDirtyShortcutsRef.current);
      if (!updated.github_sync.pending_first_choice) {
        showNotice("ok", t.msgSyncUploaded);
      }
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleGithubLogin = async () => {
    if (!githubTokenInput.trim()) return;
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_github_login", {
        token: githubTokenInput,
      });
      syncFromSnapshot(updated, !isDirtyShortcutsRef.current);
      setGithubTokenInput("");
      if (!updated.github_sync.pending_first_choice) {
        showNotice("ok", t.msgSyncUploaded);
      }
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleResolveFirstSync = async (strategy: "use_cloud" | "use_local") => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_github_resolve_first_sync", {
        strategy,
      });
      syncFromSnapshot(updated, true);
      showNotice("ok", strategy === "use_cloud" ? t.msgSyncPulled : t.msgSyncUploaded);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleGithubPullNow = async () => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_github_pull_now");
      syncFromSnapshot(updated, !isDirtyShortcutsRef.current);
      showNotice("ok", t.msgSyncPulled);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleGithubUploadNow = async () => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_github_upload_now");
      syncFromSnapshot(updated, false);
      showNotice("ok", t.msgSyncUploaded);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const handleGithubLogout = async () => {
    try {
      const updated = await invoke<AppStateSnapshot>("cmd_github_logout");
      syncFromSnapshot(updated, false);
      showNotice("ok", t.msgSyncLoggedOut);
    } catch (err) {
      showNotice("err", String(err));
    }
  };

  const shortcutFor = (action: ShortcutAction) => {
    const list = state?.shortcuts.find((s) => s.action === action)?.shortcuts ?? [];
    return list.length > 0 ? list.join(" / ") : t.hkNoBind;
  };

  const boundBookmark = useMemo(
    () =>
      state?.bound_bookmark_id
        ? state.bookmarks.find((b) => b.id === state.bound_bookmark_id) ?? null
        : null,
    [state]
  );

  const quickSites = [
    { label: t.siteHome, url: "https://www.bilibili.com" },
    { label: t.siteLive, url: "https://live.bilibili.com" },
    { label: t.siteAnime, url: "https://www.bilibili.com/anime" },
  ];

  const appWindow = getCurrentWindow();

  if (!state) {
    return (
      <div className="window-shell">
        <div className="loading-screen">{t.loading}</div>
      </div>
    );
  }

  return (
    <div className="window-shell">
      <div className="aurora-bg" aria-hidden="true" />

      {/* Cupertino iOS 27 Frameless Titlebar */}
      <header className="cupertino-titlebar">
        <div className="traffic-lights">
          <button
            type="button"
            className="traffic-dot close"
            title="关闭并退出程序（自动保存记录）"
            onClick={() => invoke("cmd_quit_app")}
          >
            <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
              <path
                d="M3.8 3.8L8.2 8.2M8.2 3.8L3.8 8.2"
                stroke="currentColor"
                strokeWidth="1.35"
                strokeLinecap="round"
              />
            </svg>
          </button>
          <button
            type="button"
            className="traffic-dot minimize"
            title="最小化"
            onClick={() => appWindow.minimize()}
          >
            <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
              <path
                d="M3.1 6H8.9"
                stroke="currentColor"
                strokeWidth="1.4"
                strokeLinecap="round"
              />
            </svg>
          </button>
          <button
            type="button"
            className="traffic-dot zoom"
            title={t.screenFullTitle}
            onClick={() =>
              invoke("cmd_set_fullscreen", { enabled: !state.fullscreen }).catch((err) =>
                showNotice("err", String(err))
              )
            }
          >
            <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
              <polygon points="4.3,3.1 8.9,3.1 8.9,7.7" fill="currentColor" />
              <polygon points="3.1,4.3 3.1,8.9 7.7,8.9" fill="currentColor" />
            </svg>
          </button>
        </div>

        <div className="titlebar-drag" data-tauri-drag-region>
          <span className="titlebar-name" data-tauri-drag-region>
            Game Video Player
          </span>
          <div className="titlebar-pills" data-tauri-drag-region>
            {state.click_through && <span className="status-pill pink">{t.pillThru}</span>}
            {state.fullscreen && <span className="status-pill blue">{t.pillFull}</span>}
            {state.always_on_top && !state.fullscreen && (
              <span className="status-pill glass">{t.pillTop}</span>
            )}
          </div>
        </div>

        <button
          type="button"
          className="hide-pill"
          title={`${t.hideBtn} (${shortcutFor("toggle_control_window")})`}
          onClick={() => appWindow.hide()}
        >
          <EyeOff size={13} />
          <span>{t.hideBtn}</span>
        </button>
      </header>

      {/* Cupertino Segmented Control */}
      <div className="segmented-wrap">
        <div className="segmented-control" role="tablist">
          <button
            type="button"
            role="tab"
            aria-selected={activeTab === "control"}
            className={`seg-btn ${activeTab === "control" ? "active" : ""}`}
            onClick={() => setActiveTab("control")}
          >
            <Sliders size={13} />
            <span>{t.tabControl}</span>
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={activeTab === "bookmarks"}
            className={`seg-btn ${activeTab === "bookmarks" ? "active" : ""}`}
            onClick={() => setActiveTab("bookmarks")}
          >
            <Bookmark size={13} />
            <span>{t.tabBookmarks}</span>
            {state.bookmarks.length > 0 && (
              <span className="seg-badge">{state.bookmarks.length}</span>
            )}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={activeTab === "settings"}
            className={`seg-btn ${activeTab === "settings" ? "active" : ""}`}
            onClick={() => {
              if (activeTab === "settings") {
                setSettingsSubPage("main");
              } else {
                setActiveTab("settings");
              }
            }}
          >
            <Settings size={13} />
            <span>{t.tabSettings}</span>
          </button>
        </div>
      </div>

      {/* Main Scrollable Content */}
      <main className="scroll-content">
        {activeTab === "control" && (
          <>
            {/* URL Bar */}
            <section className="glass-card">
              <div className="section-head">
                <Globe size={15} className="accent-blue" />
                <span>{t.urlHeader}</span>
              </div>
              <form
                className="cupertino-search"
                onSubmit={(e) => {
                  e.preventDefault();
                  handleNavigate();
                }}
              >
                <input
                  type="text"
                  value={urlInput}
                  onChange={(e) => setUrlInput(e.target.value)}
                  placeholder={t.urlPlaceholder}
                />
                <button type="submit" className="ios-btn-primary">
                  {t.goBtn}
                </button>
              </form>
              <div className="chip-row">
                {quickSites.map((site) => (
                  <button
                    key={site.url}
                    type="button"
                    className="ios-chip"
                    onClick={() => handleNavigate(site.url)}
                  >
                    {site.label}
                  </button>
                ))}
              </div>
            </section>

            {/* One-Click Fullscreen & Window Fullscreen Hero Cards */}
            <button
              type="button"
              className={`fullscreen-hero ${state.fullscreen ? "active" : ""}`}
              onClick={() =>
                invoke("cmd_set_fullscreen", { enabled: !state.fullscreen }).catch((err) =>
                  showNotice("err", String(err))
                )
              }
            >
              <div className="hero-left">
                <div className="hero-icon blue">
                  {state.fullscreen ? <Minimize2 size={17} /> : <Maximize size={17} />}
                </div>
                <div>
                  <div className="hero-title">
                    {state.fullscreen ? t.screenFullExit : t.screenFullTitle}
                  </div>
                  <div className="hero-sub">
                    {t.screenFullSub} · {t.hotkeyLabelPrefix} {shortcutFor("toggle_fullscreen")}
                  </div>
                </div>
              </div>
              <span className={`hero-state ${state.fullscreen ? "on" : ""}`}>
                {state.fullscreen ? t.stateActive : t.stateOn}
              </span>
            </button>

            <button
              type="button"
              className={`fullscreen-hero web-full ${state.web_fullscreen ? "active-blue" : ""}`}
              onClick={() => handleTrigger("toggle_web_fullscreen")}
            >
              <div className="hero-left">
                <div className="hero-icon pink">
                  <Maximize2 size={17} />
                </div>
                <div>
                  <div className="hero-title">{t.winFullTitle}</div>
                  <div className="hero-sub">
                    {t.winFullSub} · {t.hotkeyLabelPrefix} {shortcutFor("toggle_web_fullscreen")}
                  </div>
                </div>
              </div>
              <span className={`hero-state ${state.web_fullscreen ? "on-blue" : ""}`}>
                {state.web_fullscreen ? t.stateActive : t.stateToggle}
              </span>
            </button>

            {/* Cupertino Grouped Toggles */}
            <section className="glass-card grouped-list">
              <div
                className="ios-row clickable"
                onClick={() =>
                  invoke("cmd_set_click_through", { enabled: !state.click_through }).catch(
                    (err) => showNotice("err", String(err))
                  )
                }
              >
                <div className="row-left">
                  <div className="icon-box pink">
                    <MousePointerClick size={16} />
                  </div>
                  <div>
                    <div className="row-title">{t.rowClickThru}</div>
                    <div className="row-sub">
                      {t.hotkeyLabelPrefix} {shortcutFor("toggle_click_through")}
                    </div>
                  </div>
                </div>
                <span className={`ios-switch pink ${state.click_through ? "on" : ""}`}>
                  <span className="ios-thumb" />
                </span>
              </div>

              <div
                className="ios-row clickable"
                onClick={() =>
                  invoke("cmd_set_always_on_top", { enabled: !state.always_on_top }).catch(
                    (err) => showNotice("err", String(err))
                  )
                }
              >
                <div className="row-left">
                  <div className="icon-box blue">
                    <Pin size={16} />
                  </div>
                  <div>
                    <div className="row-title">{t.rowAlwaysTop}</div>
                    <div className="row-sub">
                      {t.hotkeyLabelPrefix} {shortcutFor("toggle_always_on_top")}
                    </div>
                  </div>
                </div>
                <span className={`ios-switch blue ${state.always_on_top ? "on" : ""}`}>
                  <span className="ios-thumb" />
                </span>
              </div>

              <div
                className="ios-row clickable"
                onClick={() =>
                  invoke("cmd_set_decorations", { enabled: !state.decorations }).catch(
                    (err) => showNotice("err", String(err))
                  )
                }
              >
                <div className="row-left">
                  <div className="icon-box indigo">
                    <Frame size={16} />
                  </div>
                  <div>
                    <div className="row-title">{t.rowFrameless}</div>
                    <div className="row-sub">
                      {t.hotkeyLabelPrefix} {shortcutFor("toggle_decorations")}
                    </div>
                  </div>
                </div>
                <span className={`ios-switch blue ${!state.decorations ? "on" : ""}`}>
                  <span className="ios-thumb" />
                </span>
              </div>

              <div className={`borderless-subpanel ${state.decorations ? "is-inactive" : ""}`}>
                <div className="borderless-control-block">
                  <div className="slider-head">
                    <span className="borderless-label-row">
                      <span>{t.borderlessRadiusTitle}</span>
                      {state.decorations && (
                        <span className="borderless-inactive-hint">
                          {t.borderlessNeedFramelessHint}
                        </span>
                      )}
                    </span>
                    <strong>{state.borderless_radius}px</strong>
                  </div>
                  <div
                    className="apple-pill-slider compact"
                    role="slider"
                    aria-label={t.borderlessRadiusTitle}
                    aria-valuemin={0}
                    aria-valuemax={48}
                    aria-valuenow={state.borderless_radius}
                    onPointerDown={(e) => {
                      e.currentTarget.setPointerCapture(e.pointerId);
                      updateRadiusFromPointer(
                        e.clientX,
                        e.currentTarget.getBoundingClientRect()
                      );
                    }}
                    onPointerMove={(e) => {
                      if (e.buttons !== 1) return;
                      updateRadiusFromPointer(
                        e.clientX,
                        e.currentTarget.getBoundingClientRect()
                      );
                    }}
                  >
                    <div
                      className="apple-pill-fill"
                      style={{ width: `${Math.round((state.borderless_radius / 48) * 100)}%` }}
                    />
                    <span className="apple-pill-icon">
                      <Frame size={13} />
                    </span>
                    <span className="apple-pill-value">{state.borderless_radius}px</span>
                  </div>
                  <div className="chip-row">
                    {[0, 8, 12, 20, 32, 48].map((px) => (
                      <button
                        key={px}
                        type="button"
                        className={`ios-chip ${state.borderless_radius === px ? "active-blue" : ""}`}
                        onClick={() => handleBorderlessRadiusChange(px)}
                      >
                        {px}px
                      </button>
                    ))}
                  </div>
                </div>

                <div className="borderless-control-block">
                  <div className="slider-head">
                    <span>{t.borderlessFeatherTitle}</span>
                    <strong>{state.borderless_feather}px</strong>
                  </div>
                  <div
                    className="apple-pill-slider compact"
                    role="slider"
                    aria-label={t.borderlessFeatherTitle}
                    aria-valuemin={0}
                    aria-valuemax={64}
                    aria-valuenow={state.borderless_feather}
                    onPointerDown={(e) => {
                      e.currentTarget.setPointerCapture(e.pointerId);
                      updateFeatherFromPointer(
                        e.clientX,
                        e.currentTarget.getBoundingClientRect()
                      );
                    }}
                    onPointerMove={(e) => {
                      if (e.buttons !== 1) return;
                      updateFeatherFromPointer(
                        e.clientX,
                        e.currentTarget.getBoundingClientRect()
                      );
                    }}
                  >
                    <div
                      className="apple-pill-fill"
                      style={{ width: `${Math.round((state.borderless_feather / 64) * 100)}%` }}
                    />
                    <span className="apple-pill-icon">
                      <Sparkles size={13} />
                    </span>
                    <span className="apple-pill-value">{state.borderless_feather}px</span>
                  </div>
                  <div className="chip-row">
                    {[0, 8, 12, 20, 24, 40, 64].map((px) => (
                      <button
                        key={px}
                        type="button"
                        className={`ios-chip ${state.borderless_feather === px ? "active-blue" : ""}`}
                        onClick={() => handleBorderlessFeatherChange(px)}
                      >
                        {px}px
                      </button>
                    ))}
                  </div>
                </div>
              </div>

              <div
                className="ios-row clickable"
                onClick={() =>
                  invoke("cmd_set_player_visible", { visible: !state.player_visible }).catch(
                    (err) => showNotice("err", String(err))
                  )
                }
              >
                <div className="row-left">
                  <div className="icon-box green">
                    <Eye size={16} />
                  </div>
                  <div>
                    <div className="row-title">{t.rowShowPlayer}</div>
                    <div className="row-sub">
                      {t.hotkeyLabelPrefix} {shortcutFor("toggle_player_visibility")}
                    </div>
                  </div>
                </div>
                <span className={`ios-switch green ${state.player_visible ? "on" : ""}`}>
                  <span className="ios-thumb" />
                </span>
              </div>
            </section>

            {/* Opacity & Quick Position */}
            <section className="glass-card">
              <div className="slider-head">
                <span>{t.opacityTitle}</span>
                <strong>{Math.round(state.opacity * 100)}%</strong>
              </div>
              <div
                className="apple-pill-slider"
                role="slider"
                aria-label={t.opacityTitle}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={Math.round(state.opacity * 100)}
                onPointerDown={(e) => {
                  e.currentTarget.setPointerCapture(e.pointerId);
                  updateOpacityFromPointer(
                    e.clientX,
                    e.currentTarget.getBoundingClientRect()
                  );
                }}
                onPointerMove={(e) => {
                  if (e.buttons !== 1) return;
                  updateOpacityFromPointer(
                    e.clientX,
                    e.currentTarget.getBoundingClientRect()
                  );
                }}
              >
                <div
                  className="apple-pill-fill"
                  style={{ width: `${Math.round(state.opacity * 100)}%` }}
                />
                <span className="apple-pill-icon">
                  <Sun size={14} />
                </span>
                <span className="apple-pill-value">
                  {Math.round(state.opacity * 100)}%
                </span>
              </div>
              <div className="chip-row">
                {[0, 30, 60, 85, 100].map((pct) => (
                  <button
                    key={pct}
                    type="button"
                    className={`ios-chip ${Math.round(state.opacity * 100) === pct ? "active-blue" : ""}`}
                    onClick={() => handleOpacityChange(pct / 100)}
                  >
                    {pct}%
                  </button>
                ))}
              </div>
              <div className="chip-row">
                {[
                  { label: "480×270", w: 480, h: 270 },
                  { label: "560×315", w: 560, h: 315 },
                  { label: "640×360", w: 640, h: 360 },
                  { label: "960×540", w: 960, h: 540 },
                ].map((sz) => (
                  <button
                    key={sz.label}
                    type="button"
                    className="ios-chip"
                    onClick={() =>
                      invoke("cmd_set_player_size", { width: sz.w, height: sz.h }).catch(
                        (err) => showNotice("err", String(err))
                      )
                    }
                  >
                    {sz.label}
                  </button>
                ))}
                <span className="chip-divider" />
                {[
                  { label: t.cornerTL, corner: "top_left" },
                  { label: t.cornerTR, corner: "top_right" },
                  { label: t.cornerBL, corner: "bottom_left" },
                  { label: t.cornerBR, corner: "bottom_right" },
                ].map((pos) => (
                  <button
                    key={pos.corner}
                    type="button"
                    className="ios-chip"
                    onClick={() =>
                      invoke("cmd_snap_player_corner", { corner: pos.corner }).catch((err) =>
                        showNotice("err", String(err))
                      )
                    }
                  >
                    {pos.label}
                  </button>
                ))}
              </div>
            </section>
          </>
        )}

        {activeTab === "bookmarks" && (
          <>
            {/* Save Current Progress Card */}
            <section className="glass-card">
              <div className="section-head">
                <BookmarkPlus size={15} className="accent-pink" />
                <span>{t.bmSaveHeader}</span>
              </div>
              <div className="cupertino-search">
                <input
                  type="text"
                  value={bookmarkNote}
                  onChange={(e) => setBookmarkNote(e.target.value)}
                  placeholder={t.bmNotePlaceholder}
                />
                <button
                  type="button"
                  className="ios-btn-primary pink"
                  disabled={busyBookmark}
                  onClick={handleSaveBookmark}
                >
                  <BookmarkPlus size={14} />
                  <span>{busyBookmark ? t.bmSavingBtn : t.bmSaveBtn}</span>
                </button>
              </div>
              {state.last_title && (
                <div className="last-memory">
                  <span>
                    {t.bmLastMemory}
                    {state.last_title}（{formatDuration(state.last_position)}
                    {state.last_duration > 0
                      ? ` / ${formatDuration(state.last_duration)}`
                      : ""}
                    ）
                  </span>
                </div>
              )}
            </section>

            {/* Saved Bookmarks List */}
            {state.bookmarks.length === 0 ? (
              <div className="empty-state glass-card">
                <Bookmark size={28} />
                <div className="empty-title">{t.bmEmptyTitle}</div>
                <div className="empty-sub">{t.bmEmptySub}</div>
              </div>
            ) : (
              <div className="bookmark-list">
                {state.bookmarks.map((bm) => {
                  const pct =
                    bm.duration > 0
                      ? Math.min(100, Math.round((bm.position / bm.duration) * 100))
                      : 0;
                  const isEditing = editingBookmarkId === bm.id;
                  const isBound = state.bound_bookmark_id === bm.id;

                  return (
                    <div
                      key={bm.id}
                      className={`glass-card bookmark-card ${isBound ? "bound-active" : ""}`}
                    >
                      <div className="bm-top">
                        {isEditing ? (
                          <form
                            className="bm-rename-form"
                            onSubmit={(e) => {
                              e.preventDefault();
                              handleConfirmRename(bm.id);
                            }}
                          >
                            <input
                              type="text"
                              value={editingLabel}
                              onChange={(e) => setEditingLabel(e.target.value)}
                              autoFocus
                            />
                            <button type="submit" className="ios-icon-btn ok">
                              <Check size={14} />
                            </button>
                            <button
                              type="button"
                              className="ios-icon-btn"
                              onClick={() => setEditingBookmarkId(null)}
                            >
                              <X size={14} />
                            </button>
                          </form>
                        ) : (
                          <div className="bm-title" title={bm.label}>
                            {isBound && <span className="bm-bound-tag">{t.bmBoundTag}</span>}
                            {bm.label}
                          </div>
                        )}
                        <span className="bm-time-pill">
                          {formatDuration(bm.position)}
                          {bm.duration > 0 ? ` / ${formatDuration(bm.duration)}` : ""}
                        </span>
                      </div>

                      {bm.video_title && (
                        <div className="bm-subtitle" title={bm.video_title}>
                          {bm.video_title}
                        </div>
                      )}

                      <div className="bm-url" title={bm.url}>
                        {bm.url}
                      </div>

                      {bm.duration > 0 && (
                        <div className="bm-progress-track">
                          <div className="bm-progress-fill" style={{ width: `${pct}%` }} />
                        </div>
                      )}

                      <div className="bm-footer">
                        <span className="bm-meta">
                          {t.bmVolLabel}{" "}
                          {bm.muted ? t.bmMutedLabel : `${Math.round(bm.volume * 100)}%`} ·{" "}
                          {formatSavedAt(bm.updated_at)}
                        </span>
                        <div className="bm-actions">
                          <button
                            type="button"
                            className="ios-btn-primary small"
                            onClick={() => handleJumpBookmark(bm)}
                          >
                            <Play size={12} />
                            <span>{t.bmJumpBtn}</span>
                          </button>
                          <button
                            type="button"
                            className={`ios-btn-bind ${isBound ? "active" : ""}`}
                            onClick={() =>
                              isBound ? handleUnbindBookmark() : handleBindBookmark(bm)
                            }
                          >
                            {isBound ? <Link2Off size={12} /> : <Link2 size={12} />}
                            <span>{isBound ? t.bmUnbindBtn : t.bmBindBtn}</span>
                          </button>
                          <button
                            type="button"
                            className="ios-icon-btn"
                            disabled={busyBookmark}
                            onClick={() => handleUpdateBookmark(bm.id)}
                          >
                            <RefreshCw size={13} />
                          </button>
                          <button
                            type="button"
                            className="ios-icon-btn"
                            onClick={() => {
                              setEditingBookmarkId(bm.id);
                              setEditingLabel(bm.label);
                            }}
                          >
                            <Edit3 size={13} />
                          </button>
                          <button
                            type="button"
                            className="ios-icon-btn danger"
                            onClick={() => handleDeleteBookmark(bm.id)}
                          >
                            <Trash2 size={13} />
                          </button>
                        </div>
                      </div>
                    </div>
                  );
                })}
              </div>
            )}
          </>
        )}

        {activeTab === "settings" && settingsSubPage === "shortcuts" && (
          <>
            <div className="subpage-nav">
              <button
                type="button"
                className="back-pill"
                onClick={() => {
                  if (recordingAction) {
                    setRecordingAction(null);
                    setRecordingPreview("");
                    invoke("cmd_stop_hotkey_recording").catch(() => {});
                  }
                  setSettingsSubPage("main");
                }}
              >
                <ArrowLeft size={14} />
                <span>{t.syncBackBtn}</span>
              </button>
              <span className="subpage-title">{t.hkHeader}</span>
            </div>

            <section className="glass-card">
              <div className="shortcut-header">
                <div>
                  <div className="section-head">
                    <Keyboard size={15} className="accent-blue" />
                    <span>{t.hkHeader}</span>
                  </div>
                  <div className="shortcut-hint">{t.hkHint}</div>
                </div>
                <div className="shortcut-header-btns">
                  <button
                    type="button"
                    className="ios-chip"
                    disabled={savingShortcuts}
                    onClick={handleResetShortcuts}
                  >
                    {t.hkReset}
                  </button>
                  <button
                    type="button"
                    className="ios-chip"
                    disabled={(!hasUnsavedShortcuts && !recordingAction) || savingShortcuts}
                    onClick={handleCancelShortcutEdits}
                  >
                    {t.hkCancel}
                  </button>
                  <button
                    type="button"
                    className="ios-btn-primary"
                    disabled={!hasUnsavedShortcuts || savingShortcuts}
                    onClick={handleSaveShortcuts}
                  >
                    <Check size={13} />
                    <span>{savingShortcuts ? t.hkSaving : t.hkSave}</span>
                  </button>
                </div>
              </div>

              <div className="shortcut-list">
                {state.shortcuts.map((item) => {
                  const isRecording = recordingAction === item.action;
                  const bindings = draftShortcuts[item.action] ?? [];
                  const isModified =
                    bindings.length !== item.shortcuts.length ||
                    bindings.some((v, idx) => v !== item.shortcuts[idx]);

                  return (
                    <div key={item.action} className="shortcut-row-multi">
                      <div className="shortcut-row-top">
                        <span className="shortcut-name">
                          {t.actions[item.action] || item.label}
                          {isModified && <span className="modified-dot" />}
                        </span>
                        <button
                          type="button"
                          className={`add-binding-btn ${isRecording ? "recording" : ""}`}
                          onClick={() => handleToggleRecording(item.action)}
                        >
                          {isRecording ? (
                            <>
                              <X size={11} />
                              <span>{t.hkCancelRec}</span>
                            </>
                          ) : (
                            <>
                              <Plus size={12} />
                              <span>{t.hkAdd}</span>
                            </>
                          )}
                        </button>
                      </div>

                      {isRecording && (
                        <div className="recording-live-bar">
                          <span className="rec-dot" />
                          <span>
                            {recordingPreview
                              ? `${t.hkRecPressing}${
                                  formatShortcutBadge(recordingPreview).isGamepad
                                    ? `🎮 ${formatShortcutBadge(recordingPreview).text}`
                                    : recordingPreview
                                }${t.hkRecRelease}`
                              : t.hkRecWaiting}
                          </span>
                        </div>
                      )}

                      <div className="binding-pills-wrap">
                        {bindings.length === 0 ? (
                          <span className="no-binding-hint">{t.hkNoBind}</span>
                        ) : (
                          bindings.map((raw, idx) => {
                            const badge = formatShortcutBadge(raw);
                            return (
                              <span
                                key={`${raw}_${idx}`}
                                className={`binding-pill ${
                                  badge.isGamepad ? "gamepad" : "keyboard"
                                }`}
                              >
                                {badge.isGamepad && <Gamepad2 size={12} />}
                                <span>{badge.text}</span>
                                <button
                                  type="button"
                                  className="pill-remove"
                                  onClick={() =>
                                    handleRemoveShortcutBinding(item.action, idx)
                                  }
                                >
                                  <X size={11} />
                                </button>
                              </span>
                            );
                          })
                        )}
                      </div>
                    </div>
                  );
                })}
              </div>
            </section>
          </>
        )}

        {activeTab === "settings" && settingsSubPage === "main" && (
          <>
            <button
              type="button"
              className="fullscreen-hero"
              onClick={() => setSettingsSubPage("sync")}
            >
              <div className="hero-left">
                <div className="hero-icon blue">
                  <Cloud size={17} />
                </div>
                <div>
                  <div className="hero-title">{t.syncRowTitle}</div>
                  <div className="hero-sub">
                    {state.github_sync.logged_in
                      ? `@${state.github_sync.username} · ${
                          state.github_sync.pending_first_choice
                            ? t.syncRowPending
                            : t.syncRowSynced
                        }`
                      : t.syncRowUnlogged}
                  </div>
                </div>
              </div>
              <span className="sync-chevron">
                <span
                  className={`hero-state ${
                    state.github_sync.logged_in && state.github_sync.first_sync_completed
                      ? "on"
                      : ""
                  }`}
                >
                  {state.github_sync.logged_in
                    ? state.github_sync.pending_first_choice
                      ? t.syncRowPending
                      : t.syncRowSynced
                    : t.syncRowUnlogged}
                </span>
                <ChevronRight size={16} />
              </span>
            </button>

            <button
              type="button"
              className="fullscreen-hero"
              onClick={() => setSettingsSubPage("shortcuts")}
            >
              <div className="hero-left">
                <div className="hero-icon pink">
                  <Keyboard size={17} />
                </div>
                <div>
                  <div className="hero-title">{t.hkHeader}</div>
                  <div className="hero-sub">{t.hkRowSub}</div>
                </div>
              </div>
              <span className="sync-chevron">
                <span className="hero-state">
                  {state.shortcuts.reduce((acc, s) => acc + s.shortcuts.length, 0)}
                </span>
                <ChevronRight size={16} />
              </span>
            </button>

            <section className="glass-card">
              <div className="section-head">
                <Languages size={15} className="accent-blue" />
                <span>{t.setLangTitle}</span>
              </div>
              <div className="shortcut-hint">{t.setLangSub}</div>
              <div className="lang-grid">
                {LANG_OPTIONS.map((opt) => (
                  <button
                    key={opt.code}
                    type="button"
                    className={`lang-pill ${lang === opt.code ? "active" : ""}`}
                    onClick={() => handleSetLanguage(opt.code)}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </section>

            <section className="glass-card">
              <div className="section-head">
                <Download size={15} className="accent-pink" />
                <span>{t.setExportTitle}</span>
              </div>
              <div className="shortcut-hint">{t.setExportSub}</div>
              <div className="settings-actions">
                <button
                  type="button"
                  className="ios-btn-primary"
                  disabled={exportingJson || importingJson}
                  onClick={handleExportSettingsJson}
                >
                  <Download size={14} />
                  <span>{t.setExportBtn}</span>
                </button>
                <button
                  type="button"
                  className="ios-btn-primary pink"
                  disabled={exportingJson || importingJson}
                  onClick={handleImportSettingsJson}
                >
                  <Upload size={14} />
                  <span>{t.setImportBtn}</span>
                </button>
                <button
                  type="button"
                  className="ios-chip"
                  onClick={handleCopySettingsJson}
                >
                  <Copy size={13} />
                  <span>{t.setCopyBtn}</span>
                </button>
              </div>
            </section>

            <section className="glass-card">
              <div className="section-head">
                <ShieldCheck size={15} className="accent-blue" />
                <span>{t.setInstanceTitle}</span>
              </div>
              <div className="shortcut-hint">{t.setInstanceSub}</div>
            </section>
          </>
        )}

        {activeTab === "settings" && settingsSubPage === "sync" && (
          <>
            <div className="subpage-nav">
              <button
                type="button"
                className="back-pill"
                onClick={() => setSettingsSubPage("main")}
              >
                <ArrowLeft size={14} />
                <span>{t.syncBackBtn}</span>
              </button>
              <span className="subpage-title">{t.syncPageTitle}</span>
            </div>

            {state.github_sync.repo_not_private_warning && (
              <section className="glass-card warn-card">
                <div className="section-head warn-text">
                  <AlertTriangle size={15} />
                  <span>{t.syncPublicWarnTitle}</span>
                </div>
                <div className="shortcut-hint">{t.syncPublicWarnSub}</div>
                <div className="settings-actions">
                  <button
                    type="button"
                    className="ios-btn-primary pink"
                    onClick={() =>
                      handleOpenExternal("https://github.com/settings/repositories")
                    }
                  >
                    <ExternalLink size={13} />
                    <span>{t.syncOpenReposBtn}</span>
                  </button>
                </div>
              </section>
            )}

            {!state.github_sync.logged_in && (
              <section className="glass-card">
                <div className="section-head">
                  <Cloud size={15} className="accent-blue" />
                  <span>{t.syncPageTitle}</span>
                </div>
                <div className="shortcut-hint">{t.syncTokenHint}</div>

                {state.github_sync.device_flow?.active ? (
                  <div className="device-flow-box">
                    <div className="device-flow-hint">
                      <span className="device-pulse" />
                      <span>{t.syncDeviceWait}</span>
                    </div>
                    <div className="device-code-row">
                      <code className="device-code-badge">
                        {state.github_sync.device_flow.user_code}
                      </code>
                      <button
                        type="button"
                        className="ios-chip device-copy-btn"
                        onClick={() =>
                          handleCopyDeviceCode(state.github_sync.device_flow!.user_code)
                        }
                      >
                        <Copy size={12} />
                        <span>{t.syncDeviceCopyBtn}</span>
                      </button>
                    </div>
                    <div className="settings-actions">
                      <button
                        type="button"
                        className="ios-btn-primary"
                        onClick={() =>
                          handleOpenExternal(state.github_sync.device_flow!.verification_uri)
                        }
                      >
                        <ExternalLink size={13} />
                        <span>{t.syncDeviceReopen}</span>
                      </button>
                      <button
                        type="button"
                        className="ios-chip unbind"
                        onClick={handleCancelDeviceFlow}
                      >
                        <X size={12} />
                        <span>{t.syncDeviceCancel}</span>
                      </button>
                    </div>
                  </div>
                ) : (
                  <div className="settings-actions">
                    <button
                      type="button"
                      className="ios-btn-primary"
                      disabled={state.github_sync.syncing || startingDeviceFlow}
                      onClick={handleStartDeviceFlow}
                    >
                      <Globe size={14} />
                      <span>{t.syncGenTokenBtn}</span>
                    </button>
                    <button
                      type="button"
                      className="ios-chip"
                      disabled={state.github_sync.syncing || startingDeviceFlow}
                      onClick={handleGithubCliLogin}
                    >
                      <span>{t.syncGhCliBtn}</span>
                    </button>
                  </div>
                )}

                <div className="client-id-row">
                  <span className="client-id-label">{t.syncClientIdLabel}</span>
                  <input
                    type="text"
                    className="client-id-input"
                    value={clientIdInput}
                    onChange={(e) => setClientIdInput(e.target.value)}
                    placeholder="Ov23li..."
                  />
                </div>

                <form
                  className="cupertino-search"
                  onSubmit={(e) => {
                    e.preventDefault();
                    handleGithubLogin();
                  }}
                >
                  <input
                    type="password"
                    value={githubTokenInput}
                    onChange={(e) => setGithubTokenInput(e.target.value)}
                    placeholder={t.syncTokenPlaceholder}
                  />
                  <button
                    type="submit"
                    className="ios-chip"
                    disabled={state.github_sync.syncing || !githubTokenInput.trim()}
                  >
                    {state.github_sync.syncing ? t.syncLoggingIn : t.syncLoginBtn}
                  </button>
                </form>
                {state.github_sync.last_error && (
                  <div className="sync-error-box">{state.github_sync.last_error}</div>
                )}
              </section>
            )}

            {state.github_sync.logged_in && (
              <section className="glass-card">
                <div className="sync-profile-row">
                  <div className="sync-user-left">
                    {state.github_sync.avatar_url ? (
                      <img
                        src={state.github_sync.avatar_url}
                        alt={state.github_sync.username}
                        className="sync-avatar"
                      />
                    ) : (
                      <div className="hero-icon blue">
                        <Cloud size={17} />
                      </div>
                    )}
                    <div>
                      <div className="hero-title">@{state.github_sync.username}</div>
                      <div className="hero-sub">{t.syncRepoLabel}</div>
                    </div>
                  </div>
                  <button
                    type="button"
                    className="ios-chip unbind"
                    onClick={handleGithubLogout}
                  >
                    <LogOut size={12} />
                    <span>{t.syncLogoutBtn}</span>
                  </button>
                </div>

                <div className="last-memory sync-status-meta">
                  <span
                    className={`sync-badge-pill ${
                      state.github_sync.has_pending_changes ? "pending" : "clean"
                    }`}
                  >
                    {state.github_sync.has_pending_changes ? t.syncPendingLabel : t.syncCleanLabel}
                  </span>
                  <span>
                    {t.syncAutoHint}
                    {state.github_sync.next_sync_at > 0
                      ? ` · ${t.syncNextAt}${formatClockTime(state.github_sync.next_sync_at)}`
                      : ""}
                    {state.github_sync.last_synced_at > 0
                      ? ` · ${t.syncLastTime}${formatSavedAt(
                          state.github_sync.last_synced_at
                        )}`
                      : ""}
                  </span>
                </div>

                {state.github_sync.last_error && (
                  <div className="sync-error-box">{state.github_sync.last_error}</div>
                )}

                <div className="settings-actions">
                  <button
                    type="button"
                    className="ios-btn-primary"
                    disabled={state.github_sync.syncing}
                    onClick={handleGithubPullNow}
                  >
                    <CloudDownload size={14} />
                    <span>{t.syncPullBtn}</span>
                  </button>
                  <button
                    type="button"
                    className="ios-btn-primary pink"
                    disabled={state.github_sync.syncing}
                    onClick={handleGithubUploadNow}
                  >
                    <CloudUpload size={14} />
                    <span>{t.syncUploadBtn}</span>
                  </button>
                </div>
              </section>
            )}
          </>
        )}
      </main>

      {/* Apple Music-style Compact Live-Bound Bookmark Mini-Bar */}
      {boundBookmark && (
        <div className="bound-minibar">
          <button
            type="button"
            className="bound-minibar-main"
            title={`${t.boundBannerPrefix}${boundBookmark.label} · ${t.boundBannerSub}`}
            onClick={() => setActiveTab("bookmarks")}
          >
            <span className="bound-pulse" />
            <span className="bound-minibar-title">{boundBookmark.label}</span>
            <span className="bound-minibar-time">
              {formatDuration(boundBookmark.position)}
              {boundBookmark.duration > 0
                ? ` / ${formatDuration(boundBookmark.duration)}`
                : ""}
            </span>
          </button>
          <div className="bound-actions">
            <button
              type="button"
              className="ios-chip bound-mini-chip"
              onClick={() => setActiveTab("bookmarks")}
            >
              {t.viewBtn}
            </button>
            <button
              type="button"
              className="ios-chip unbind bound-mini-chip"
              onClick={handleUnbindBookmark}
            >
              {t.unbindBtn}
            </button>
          </div>
        </div>
      )}

      {/* Persistent 2-Row Symmetrical Cupertino Mini Playback Dock */}
      <footer className="playback-dock">
        {/* Top Row: Playback (Left) + Centered Progress Bar (Middle) + Episode Controls/Reserved Slot (Right) */}
        <div className="dock-row-playback">
          <div className="dock-transport-group">
            <button
              type="button"
              className="dock-btn"
              title={`快退 5s (${shortcutFor("seek_backward")})`}
              onClick={() => handleTrigger("seek_backward")}
            >
              <RotateCcw size={15} />
            </button>
            <button
              type="button"
              className={`dock-btn play-circle ${state.is_playing ? "playing" : ""}`}
              title={`${state.is_playing ? "暂停" : "播放"} (${shortcutFor("toggle_play_pause")})`}
              onClick={() => handleTrigger("toggle_play_pause")}
            >
              {state.is_playing ? <ApplePauseIcon /> : <ApplePlayIcon />}
            </button>
            <button
              type="button"
              className="dock-btn"
              title={`快进 5s (${shortcutFor("seek_forward")})`}
              onClick={() => handleTrigger("seek_forward")}
            >
              <RotateCw size={15} />
            </button>
          </div>

          {(() => {
            const dur = state.last_duration > 0 ? state.last_duration : 0;
            const cur = scrubPos ?? state.last_position;
            const clampedCur = dur > 0 ? Math.min(dur, Math.max(0, cur)) : 0;
            const pct = dur > 0 ? Math.min(100, Math.max(0, (clampedCur / dur) * 100)) : 0;
            return (
              <div className="dock-scrubber-wrap">
                <span className="dock-time">{formatDuration(clampedCur)}</span>
                <input
                  type="range"
                  className="dock-scrubber"
                  min={0}
                  max={dur > 0 ? dur : 1}
                  step={0.5}
                  disabled={dur <= 0}
                  value={clampedCur}
                  style={{ "--scrub-pct": `${pct}%` } as React.CSSProperties}
                  aria-label="播放进度"
                  onChange={(e) => setScrubPos(Number(e.target.value))}
                  onMouseUp={(e) =>
                    commitSeekPosition(Number((e.target as HTMLInputElement).value))
                  }
                  onTouchEnd={(e) =>
                    commitSeekPosition(Number((e.target as HTMLInputElement).value))
                  }
                  onKeyUp={(e) => {
                    if (
                      e.key === "ArrowLeft" ||
                      e.key === "ArrowRight" ||
                      e.key === "Home" ||
                      e.key === "End"
                    ) {
                      commitSeekPosition(Number((e.target as HTMLInputElement).value));
                    }
                  }}
                />
                <span className="dock-time">{formatDuration(dur)}</span>
              </div>
            );
          })()}

          {(() => {
            const hasEp = Boolean(
              state.episodes?.hasEpisodes && state.episodes.items.length > 1
            );
            return (
              <div
                className={`dock-episode-group ${hasEp ? "" : "is-empty"}`}
                aria-hidden={!hasEp}
              >
                <button
                  type="button"
                  className="dock-btn"
                  tabIndex={hasEp ? 0 : -1}
                  disabled={!hasEp || state.episodes.currentIndex <= 0}
                  title={t.epPrev}
                  onClick={handlePrevEpisode}
                >
                  <SkipBack size={14} />
                </button>
                <button
                  type="button"
                  className={`dock-btn ${episodesOpen && hasEp ? "active-blue" : ""}`}
                  tabIndex={hasEp ? 0 : -1}
                  disabled={!hasEp}
                  title={
                    hasEp
                      ? `${t.epListBtn} (${
                          state.episodes.currentIndex >= 0 ? state.episodes.currentIndex + 1 : 1
                        }/${state.episodes.items.length})`
                      : t.epListBtn
                  }
                  onClick={toggleEpisodesPopover}
                >
                  <ListVideo size={14} />
                </button>
                <button
                  type="button"
                  className="dock-btn"
                  tabIndex={hasEp ? 0 : -1}
                  disabled={
                    !hasEp ||
                    (state.episodes.currentIndex >= 0 &&
                      state.episodes.currentIndex >= state.episodes.items.length - 1)
                  }
                  title={t.epNext}
                  onClick={handleNextEpisode}
                >
                  <SkipForward size={14} />
                </button>
              </div>
            );
          })()}
        </div>

        {/* Bottom Row: Audio (Left) + Display Modes (Right) */}
        <div className="dock-row-tools">
          <div className="dock-tools-group">
            <button
              type="button"
              className="dock-btn dock-btn-sm"
              title={`音量 -10% (${shortcutFor("volume_down")})`}
              onClick={() => handleTrigger("volume_down")}
            >
              <Volume1 size={14} />
            </button>
            <button
              type="button"
              className="dock-btn dock-btn-sm"
              title={`音量 +10% (${shortcutFor("volume_up")})`}
              onClick={() => handleTrigger("volume_up")}
            >
              <Volume2 size={14} />
            </button>
            <button
              type="button"
              className={`dock-btn dock-btn-sm ${state.muted ? "active-pink" : ""}`}
              title={`静音 (${shortcutFor("toggle_mute")})`}
              onClick={() => handleTrigger("toggle_mute")}
            >
              <VolumeX size={14} />
            </button>
            <span className="dock-vol-pill">
              {state.muted ? "MUTE" : `${Math.round(state.volume * 100)}%`}
            </span>
          </div>

          <div className="dock-tools-group">
            <button
              type="button"
              className={`dock-btn dock-btn-sm ${state.web_fullscreen ? "active-blue" : ""}`}
              title={`窗口全屏播放 (${shortcutFor("toggle_web_fullscreen")})`}
              onClick={() => handleTrigger("toggle_web_fullscreen")}
            >
              <Maximize2 size={13} />
            </button>
            <button
              type="button"
              className={`dock-btn dock-btn-sm ${state.danmaku_enabled ? "active-blue" : ""}`}
              title={`弹幕开关 (${shortcutFor("toggle_danmaku")})`}
              onClick={() => handleTrigger("toggle_danmaku")}
            >
              <MessageSquare size={13} />
            </button>
            <button
              type="button"
              className={`dock-btn dock-btn-sm ${state.fullscreen ? "active-blue" : ""}`}
              title={`一键全屏播放 (${shortcutFor("toggle_fullscreen")})`}
              onClick={() =>
                invoke("cmd_set_fullscreen", { enabled: !state.fullscreen }).catch((err) =>
                  showNotice("err", String(err))
                )
              }
            >
              <Maximize size={13} />
            </button>
          </div>
        </div>
      </footer>

      {/* Animated Cupertino Episode Picker Popover */}
      {episodesMounted && state.episodes?.hasEpisodes && state.episodes.items.length > 1 && (
        <>
          <div
            className={`episodes-backdrop ${episodesOpen ? "open" : ""}`}
            onClick={closeEpisodesPopover}
          />
          <section
            className={`episodes-popover ${episodesOpen ? "open" : ""} ${
              boundBookmark ? "above-bound" : ""
            }`}
            aria-label={t.epTitle}
          >
            <div className="episodes-pop-head">
              <div className="episodes-pop-title">
                <ListVideo size={14} className="accent-blue" />
                <span>{t.epTitle}</span>
                <span className="episodes-count-pill">
                  {state.episodes.currentIndex >= 0 ? state.episodes.currentIndex + 1 : 1} /{" "}
                  {state.episodes.items.length}
                </span>
                {state.episodes.site && (
                  <span className="episodes-site-pill">{state.episodes.site}</span>
                )}
              </div>
              <button
                type="button"
                className="episodes-close-btn"
                onClick={closeEpisodesPopover}
                aria-label="关闭选集"
              >
                <X size={13} />
              </button>
            </div>

            <div className="episodes-scroll" ref={episodesScrollRef}>
              {state.episodes.items.map((ep) => {
                const activeIdx =
                  state.episodes.currentIndex >= 0
                    ? state.episodes.currentIndex
                    : state.episodes.items.findIndex((x) => x.active);
                const isActive = activeIdx >= 0 ? ep.index === activeIdx : ep.active;
                return (
                  <button
                    key={ep.index}
                    ref={isActive ? activeEpisodeRef : undefined}
                    type="button"
                    className={`episode-row ${isActive ? "active" : ""}`}
                    title={ep.title}
                    onClick={() => handleSelectEpisode(ep.index)}
                  >
                    <span className="episode-idx">
                      {isActive ? (
                        <span
                          className={`ep-eq ${state.is_playing ? "playing" : ""}`}
                          aria-hidden="true"
                        >
                          <i />
                          <i />
                          <i />
                        </span>
                      ) : (
                        ep.index + 1
                      )}
                    </span>
                    <span className="episode-title">{ep.title}</span>
                    {ep.duration && <span className="episode-dur">{ep.duration}</span>}
                  </button>
                );
              })}
            </div>
          </section>
        </>
      )}

      {/* Global Modal Dialog for Cloud vs Local Sync Choice on Login / Conflict */}
      {state.github_sync.logged_in && state.github_sync.pending_first_choice && (
        <div className="sync-modal-backdrop" role="dialog" aria-modal="true">
          <div className="sync-choice-modal">
            <div className="sync-modal-head">
              <div className="hero-icon blue">
                <Cloud size={17} />
              </div>
              <div>
                <div className="sync-modal-title">{t.syncFirstTitle}</div>
                <div className="sync-modal-sub">
                  @{state.github_sync.username} · {t.syncFirstSub}
                </div>
              </div>
            </div>

            <div className="sync-compare-grid">
              {state.github_sync.cloud_summary && (
                <div className="sync-compare-box cloud">
                  <div className="sync-compare-label">
                    <CloudDownload size={12} />
                    <span>{t.syncModalCloudLabel}</span>
                  </div>
                  <div className="sync-compare-stat">
                    {t.tabBookmarks}: {state.github_sync.cloud_summary.bookmark_count} ·{" "}
                    {state.github_sync.cloud_summary.language.toUpperCase()}
                  </div>
                  <div
                    className="sync-compare-ep"
                    title={state.github_sync.cloud_summary.last_title}
                  >
                    {state.github_sync.cloud_summary.last_title || "—"}
                  </div>
                </div>
              )}

              {state.github_sync.local_summary && (
                <div className="sync-compare-box local">
                  <div className="sync-compare-label">
                    <CloudUpload size={12} />
                    <span>{t.syncModalLocalLabel}</span>
                  </div>
                  <div className="sync-compare-stat">
                    {t.tabBookmarks}: {state.github_sync.local_summary.bookmark_count} ·{" "}
                    {state.github_sync.local_summary.language.toUpperCase()}
                  </div>
                  <div
                    className="sync-compare-ep"
                    title={state.github_sync.local_summary.last_title}
                  >
                    {state.github_sync.local_summary.last_title || "—"}
                  </div>
                </div>
              )}
            </div>

            <div className="sync-modal-actions">
              <button
                type="button"
                className="ios-btn-primary"
                disabled={state.github_sync.syncing}
                onClick={() => handleResolveFirstSync("use_cloud")}
              >
                <CloudDownload size={14} />
                <span>{t.syncUseCloudBtn}</span>
              </button>
              <button
                type="button"
                className="ios-btn-primary pink"
                disabled={state.github_sync.syncing}
                onClick={() => handleResolveFirstSync("use_local")}
              >
                <CloudUpload size={14} />
                <span>{t.syncUseLocalBtn}</span>
              </button>
            </div>
          </div>
        </div>
      )}

      {statusBanner && (
        <div
          key={statusBanner.id}
          className={`glass-toast ${statusBanner.type} ${boundBookmark ? "above-bound" : ""}`}
        >
          <span className="glass-toast-text">{statusBanner.text}</span>
          <button type="button" onClick={() => setStatusBanner(null)} aria-label="关闭提示">
            <X size={12} />
          </button>
        </div>
      )}
    </div>
  );
}

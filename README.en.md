# Game Video Player

[中文](./README.md) | **English** | [日本語](./README.ja.md) | [한국어](./README.ko.md)

A lightweight Windows always-on-top floating video overlay player built with **Tauri v2 + Rust + React + TypeScript + WebView2**. Watch video tutorials, streams, or multi-part playlists over fullscreen or borderless applications without alt-tabbing, controlled effortlessly via global multi-key hotkeys or XInput gamepad combos.

---

## Key Features

- **Always-on-Top Overlay & Click-Through**
  - Toggle **Click-Through** (`Ctrl+Alt+P`) so mouse clicks pass cleanly through the floating video window to whatever application is underneath.
  - Smooth **0% – 100%** layered opacity (`0%` keeps audio playing while visually hiding the window).
  - Borderless dragging anywhere on the player window (or `Alt + Drag`), with native link/image drag suppression.

- **Frosted Liquid Glass Control Panel**
  - Dual-window architecture (frameless Control Panel + Player WebView) with single-instance tray wakeup and clean state persistence on exit.
  - Persistent mini playback dock with live status highlights for play/pause, mute, web fullscreen, danmaku, and OS fullscreen.
  - **Dynamic Episode Selector (Bilibili)**: Automatically detects multi-part videos, collections, and series to reveal Prev Episode, Next Episode, and an animated Episode Picker drawer (auto-hidden on single-video or home pages; designed with an extensible site adapter registry).

- **Arbitrary Multi-Key & Gamepad Hotkeys**
  - Native Win32 `GetAsyncKeyState` + `XInputGetState` input monitor works globally even when another fullscreen window has focus.
  - Bind multiple shortcuts per action using any simultaneous keyboard chord or gamepad button combo (e.g., `LB + RB + A`).

- **Persistent Sessions & Live-Synced Bookmarks**
  - Isolated WebView2 profile keeps your Bilibili login cookies and automatically restores your last URL, position, volume, and window geometry on launch.
  - Save multiple playback bookmarks with **Normal Jump** or **Live-Sync Binding** (tracks SPA episode changes and progress automatically).

- **4-Language UI & Private GitHub Cloud Sync**
  - Switch cleanly between **简体中文 / English / 日本語 / 한국어**.
  - Export full configuration as JSON or sync bookmarks, shortcuts, window settings, and episode changes via a private GitHub repository (`aqua-settings-sync`) using **OAuth Device Flow** (authorizes in your default browser without creating extra PAT tokens; batches edits into a unified staging file synced at `:00` / `:30` or manually, with a local-vs-cloud choice dialog on login).

---

## Default Global Hotkeys

| Action | Default Shortcut |
| --- | --- |
| Play / Pause | `Ctrl+Alt+Space` |
| Seek Backward 5s | `Ctrl+Alt+Left` |
| Seek Forward 5s | `Ctrl+Alt+Right` |
| Volume +10% | `Ctrl+Alt+Up` |
| Volume -10% | `Ctrl+Alt+Down` |
| Toggle Mute | `Ctrl+Alt+M` |
| Click-Through | `Ctrl+Alt+P` |
| Always On Top | `Ctrl+Alt+T` |
| Borderless Mode | `Ctrl+Alt+B` |
| OS Fullscreen | `Ctrl+Alt+Enter` |
| Web Fullscreen | `Ctrl+Alt+F` |
| Danmaku Toggle | `Ctrl+Alt+D` |
| Show / Hide Player | `Ctrl+Alt+H` |
| Show / Hide Control | `Ctrl+Alt+S` |

---

## Download & Build

Download the latest Windows installers (current `v0.1.2`) from [Releases](../../releases):
- `Game Video Player_0.1.2_x64-setup.exe` (NSIS installer)
- `Game Video Player_0.1.2_x64_en-US.msi` (MSI installer)

Or build locally from source on Windows 10/11 (Node.js, `pnpm`, Rust toolchain, WebView2):

```bash
pnpm install
pnpm tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```

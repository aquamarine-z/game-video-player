# Game Video Player

**中文** | [English](./README.en.md) | [日本語](./README.ja.md) | [한국어](./README.ko.md)

基于 **Tauri v2 + Rust + React + TypeScript + WebView2** 构建的 Windows 桌面置顶浮窗视频播放器，适用于全屏或无边框窗口运行期间悬浮叠加观看 B 站视频教程、实况与多选集内容，无需切屏即可通过全局键盘组合键或手柄直接控制播放。

---

## 核心特性

- **真正全局置顶与鼠标穿透**
  - 支持始终置顶（Always On Top）与一键开启「鼠标穿透」（`Ctrl+Alt+P`），开启后点击完全穿透到底层窗口，不抢焦点、不中断前排窗口操作。
  - 支持 **0% ~ 100%** 无级不透明度调节；设为 `0%` 时实现「纯听声不遮挡画面」。
  - 无边框浮窗模式下可直接拖拽画面任意空白处移动位置（支持按住 `Alt` 强制拖拽），并屏蔽 HTML5 链接/封面误拖。

- **独立液态玻璃控制面板（Windows 11 / Cupertino 风格）**
  - 采用无边框半透明控制窗口（Control）+ 独立视频浮窗（Player）双窗协同，任一窗口关闭时自动保存状态并完整退出进程；支持关闭到系统托盘及单实例唤醒。
  - 底部常驻迷你播放控制栏：精确同步播放/暂停、进度快进快退、音量/静音、网页全屏、弹幕开关与一键全屏激活态高亮。
  - **动态分集/选集切换（B 站适配）**：检测到多 P / 合集 / 番剧页面时自动显示「上一集」「下一集」「选集列表」按钮与平滑弹出面板（普通首页或单集页面自动隐藏），预留多站点适配器接口。

- **任意多键组合全局热键 + 手柄快捷键**
  - 原生 Win32 `GetAsyncKeyState` + `XInputGetState` 全局输入引擎，在前台其他全屏应用或系统桌面下均可生效。
  - 每个操作支持**绑定多个快捷键**，录制时支持同时按下任意多个键盘按键（不限于 Ctrl/Alt/Shift）或任意手柄按键组合（`LB + RB + A`、`LT + DPadRight` 等）。

- **独立登录态记忆、进度书签与实时绑定同步**
  - 内置持久化 WebView2 配置目录，B 站账号登录 Cookie 跨重启保留；自动记忆上次退出时的网址、窗口位置、大小、音量与播放进度。
  - **进度书签系统**：支持保存多个视频节点并对比当前进度，提供「普通跳转」与「实时绑定同步」（观看时自动追随 SPA 切 P 与最新播放时间，底部迷你状态条实时显示）。

- **多语言界面（I18N）与 GitHub 私有仓库云同步**
  - 内置 **简体中文 / English / 日本語 / 한국어** 四语切换，界面文案等宽对齐。
  - 支持导出全量 `settings.json` 配置文件。
  - 支持连接 GitHub 私有仓库（`aqua-settings-sync`）同步书签、快捷键、窗口设置与当前剧集：采用 OAuth App Device Flow（调起本机主浏览器授权，不堆积多余 PAT 令牌）；本地改动统一写入暂存配置文件，于每小时整点（`:00`）与半点（`:30`）自动批量同步，也支持随时手动拉取/上传，并在登录或冲突时弹窗选择保留本地或云端配置。

---

## 默认全局快捷键

| 功能 | 默认快捷键 | 说明 |
| --- | --- | --- |
| 播放 / 暂停 | `Ctrl+Alt+Space` | 控制当前视频播放状态 |
| 快退 5 秒 | `Ctrl+Alt+Left` | 后退 5 秒 |
| 快进 5 秒 | `Ctrl+Alt+Right` | 前进 5 秒 |
| 音量 +10% | `Ctrl+Alt+Up` | 提高音量并取消静音 |
| 音量 -10% | `Ctrl+Alt+Down` | 降低音量 |
| 静音切换 | `Ctrl+Alt+M` | 静音 / 恢复音量 |
| 鼠标穿透开关 | `Ctrl+Alt+P` | 切换鼠标穿透模式 |
| 窗口置顶开关 | `Ctrl+Alt+T` | 切换播放器始终置顶 |
| 无边框模式开关 | `Ctrl+Alt+B` | 切换边框与标题栏显示 |
| 一键全屏播放 | `Ctrl+Alt+Enter` | 切换全屏并自动铺满画面 |
| 网页全屏开关 | `Ctrl+Alt+F` | 切换 B 站网页全屏 |
| 弹幕开关 | `Ctrl+Alt+D` | 切换 B 站弹幕显示 |
| 显示 / 隐藏播放器 | `Ctrl+Alt+H` | 临时隐藏或显示浮窗 |
| 显示 / 隐藏控制台 | `Ctrl+Alt+S` | 呼出或收起控制面板 |

> 所有快捷键均可在 **设置 → 全局快捷键** 中自由增删多组键盘或手柄组合。

---

## 安装与使用

### 1. 直接下载安装包
前往本仓库的 [Releases](../../releases) 页面下载最新版（当前 `v0.1.2`）安装包：
- `Game Video Player_0.1.2_x64-setup.exe`（NSIS 安装包，推荐）
- `Game Video Player_0.1.2_x64_en-US.msi`（Windows Installer 包）

### 2. 本地从源码构建

**环境要求**
- Windows 10 / 11（内置 Microsoft Edge WebView2 Runtime）
- Node.js + `pnpm`
- Rust 工具链（`cargo` / MSVC Build Tools）

```bash
# 安装前端依赖
pnpm install

# 开发模式运行
pnpm tauri dev

# 运行 Rust 单元测试
cargo test --manifest-path src-tauri/Cargo.toml

# 构建 Release 安装包
pnpm tauri build
```

构建产物位于 `src-tauri/target/release/` 及 `src-tauri/target/release/bundle/`。

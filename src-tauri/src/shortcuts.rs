use crate::config::{save_config_async, ShortcutAction};
use crate::state::{
    AppState, BindingChord, CompiledBinding, GamepadButton, RecordingState,
};
use crate::window_ops::{emit_state, execute_action, CONTROL_LABEL};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const VK_BACK: u16 = 0x08;
const VK_TAB: u16 = 0x09;
const VK_RETURN: u16 = 0x0D;
const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12; // Alt
const VK_PAUSE: u16 = 0x13;
const VK_CAPITAL: u16 = 0x14;
const VK_ESCAPE: u16 = 0x1B;
const VK_SPACE: u16 = 0x20;
const VK_PRIOR: u16 = 0x21; // PageUp
const VK_NEXT: u16 = 0x22; // PageDown
const VK_END: u16 = 0x23;
const VK_HOME: u16 = 0x24;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_SNAPSHOT: u16 = 0x2C; // PrintScreen
const VK_INSERT: u16 = 0x2D;
const VK_DELETE: u16 = 0x2E;
const VK_LWIN: u16 = 0x5B;
const VK_RWIN: u16 = 0x5C;
const VK_NUMPAD0: u16 = 0x60;
const VK_MULTIPLY: u16 = 0x6A;
const VK_ADD: u16 = 0x6B;
const VK_SUBTRACT: u16 = 0x6D;
const VK_DECIMAL: u16 = 0x6E;
const VK_DIVIDE: u16 = 0x6F;
const VK_F1: u16 = 0x70;
const VK_F24: u16 = 0x87;
const VK_VOLUME_MUTE: u16 = 0xAD;
const VK_VOLUME_DOWN: u16 = 0xAE;
const VK_VOLUME_UP: u16 = 0xAF;
const VK_MEDIA_NEXT_TRACK: u16 = 0xB0;
const VK_MEDIA_PREV_TRACK: u16 = 0xB1;
const VK_MEDIA_STOP: u16 = 0xB2;
const VK_MEDIA_PLAY_PAUSE: u16 = 0xB3;
const VK_OEM_1: u16 = 0xBA; // ;:
const VK_OEM_PLUS: u16 = 0xBB; // =+
const VK_OEM_COMMA: u16 = 0xBC; // ,<
const VK_OEM_MINUS: u16 = 0xBD; // -_
const VK_OEM_PERIOD: u16 = 0xBE; // .>
const VK_OEM_2: u16 = 0xBF; // /?
const VK_OEM_3: u16 = 0xC0; // `~
const VK_OEM_4: u16 = 0xDB; // [{
const VK_OEM_5: u16 = 0xDC; // \|
const VK_OEM_6: u16 = 0xDD; // ]}
const VK_OEM_7: u16 = 0xDE; // '"

const MODIFIER_VKS: [u16; 4] = [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN];

fn is_modifier_vk(vk: u16) -> bool {
    MODIFIER_VKS.contains(&vk)
}

fn vk_to_name(vk: u16) -> Option<String> {
    let name = match vk {
        VK_CONTROL => "Ctrl",
        VK_MENU => "Alt",
        VK_SHIFT => "Shift",
        VK_LWIN | VK_RWIN => "Super",
        VK_SPACE => "Space",
        VK_RETURN => "Enter",
        VK_TAB => "Tab",
        VK_BACK => "Backspace",
        VK_DELETE => "Delete",
        VK_INSERT => "Insert",
        VK_HOME => "Home",
        VK_END => "End",
        VK_PRIOR => "PageUp",
        VK_NEXT => "PageDown",
        VK_UP => "Up",
        VK_DOWN => "Down",
        VK_LEFT => "Left",
        VK_RIGHT => "Right",
        VK_ESCAPE => "Esc",
        VK_CAPITAL => "CapsLock",
        VK_PAUSE => "Pause",
        VK_SNAPSHOT => "PrintScreen",
        VK_OEM_3 => "Backquote",
        VK_OEM_MINUS => "Minus",
        VK_OEM_PLUS => "Equal",
        VK_OEM_4 => "BracketLeft",
        VK_OEM_6 => "BracketRight",
        VK_OEM_5 => "Backslash",
        VK_OEM_1 => "Semicolon",
        VK_OEM_7 => "Quote",
        VK_OEM_COMMA => "Comma",
        VK_OEM_PERIOD => "Period",
        VK_OEM_2 => "Slash",
        VK_MULTIPLY => "NumpadMultiply",
        VK_ADD => "NumpadAdd",
        VK_SUBTRACT => "NumpadSubtract",
        VK_DECIMAL => "NumpadDecimal",
        VK_DIVIDE => "NumpadDivide",
        VK_MEDIA_PLAY_PAUSE => "MediaPlayPause",
        VK_MEDIA_STOP => "MediaStop",
        VK_MEDIA_NEXT_TRACK => "MediaNext",
        VK_MEDIA_PREV_TRACK => "MediaPrev",
        VK_VOLUME_MUTE => "VolumeMute",
        VK_VOLUME_UP => "VolumeUp",
        VK_VOLUME_DOWN => "VolumeDown",
        0x41..=0x5A => return Some((vk as u8 as char).to_string()),
        0x30..=0x39 => return Some((vk as u8 as char).to_string()),
        vk if (VK_NUMPAD0..=0x69).contains(&vk) => {
            return Some(format!("Numpad{}", vk - VK_NUMPAD0));
        }
        vk if (VK_F1..=VK_F24).contains(&vk) => {
            return Some(format!("F{}", vk - VK_F1 + 1));
        }
        _ => return None,
    };
    Some(name.to_string())
}

fn name_to_vk(token: &str) -> Option<u16> {
    let lower = token.trim().to_ascii_lowercase();
    let vk = match lower.as_str() {
        "ctrl" | "control" => VK_CONTROL,
        "alt" | "menu" => VK_MENU,
        "shift" => VK_SHIFT,
        "super" | "win" | "meta" | "command" | "cmd" => VK_LWIN,
        "space" => VK_SPACE,
        "enter" | "return" | "numpadenter" => VK_RETURN,
        "tab" => VK_TAB,
        "backspace" => VK_BACK,
        "delete" | "del" => VK_DELETE,
        "insert" | "ins" => VK_INSERT,
        "home" => VK_HOME,
        "end" => VK_END,
        "pageup" | "pgup" => VK_PRIOR,
        "pagedown" | "pgdn" => VK_NEXT,
        "up" | "arrowup" => VK_UP,
        "down" | "arrowdown" => VK_DOWN,
        "left" | "arrowleft" => VK_LEFT,
        "right" | "arrowright" => VK_RIGHT,
        "esc" | "escape" => VK_ESCAPE,
        "capslock" => VK_CAPITAL,
        "pause" => VK_PAUSE,
        "printscreen" => VK_SNAPSHOT,
        "backquote" | "`" => VK_OEM_3,
        "minus" | "-" => VK_OEM_MINUS,
        "equal" | "=" => VK_OEM_PLUS,
        "bracketleft" | "[" => VK_OEM_4,
        "bracketright" | "]" => VK_OEM_6,
        "backslash" | "\\" => VK_OEM_5,
        "semicolon" | ";" => VK_OEM_1,
        "quote" | "'" => VK_OEM_7,
        "comma" | "," => VK_OEM_COMMA,
        "period" | "." => VK_OEM_PERIOD,
        "slash" | "/" => VK_OEM_2,
        "numpadmultiply" => VK_MULTIPLY,
        "numpadadd" => VK_ADD,
        "numpadsubtract" => VK_SUBTRACT,
        "numpaddecimal" => VK_DECIMAL,
        "numpaddivide" => VK_DIVIDE,
        "mediaplaypause" => VK_MEDIA_PLAY_PAUSE,
        "mediastop" => VK_MEDIA_STOP,
        "medianext" | "mediatracknext" => VK_MEDIA_NEXT_TRACK,
        "mediaprev" | "mediatrackprevious" => VK_MEDIA_PREV_TRACK,
        "volumemute" => VK_VOLUME_MUTE,
        "volumeup" => VK_VOLUME_UP,
        "volumedown" => VK_VOLUME_DOWN,
        _ => {
            if lower.len() == 1 {
                let b = lower.as_bytes()[0];
                if b.is_ascii_lowercase() {
                    return Some((b - b'a' + 0x41) as u16);
                }
                if b.is_ascii_digit() {
                    return Some(b as u16);
                }
            }
            if let Some(rest) = lower.strip_prefix("numpad") {
                if rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit() {
                    return Some(VK_NUMPAD0 + (rest.as_bytes()[0] - b'0') as u16);
                }
            }
            if let Some(rest) = lower.strip_prefix('f') {
                if let Ok(n) = rest.parse::<u16>() {
                    if (1..=24).contains(&n) {
                        return Some(VK_F1 + n - 1);
                    }
                }
            }
            return None;
        }
    };
    Some(vk)
}

fn gamepad_button_to_name(btn: GamepadButton) -> &'static str {
    match btn {
        GamepadButton::LT => "LT",
        GamepadButton::RT => "RT",
        GamepadButton::LB => "LB",
        GamepadButton::RB => "RB",
        GamepadButton::Back => "Back",
        GamepadButton::Start => "Start",
        GamepadButton::L3 => "L3",
        GamepadButton::R3 => "R3",
        GamepadButton::DPadUp => "DPadUp",
        GamepadButton::DPadDown => "DPadDown",
        GamepadButton::DPadLeft => "DPadLeft",
        GamepadButton::DPadRight => "DPadRight",
        GamepadButton::A => "A",
        GamepadButton::B => "B",
        GamepadButton::X => "X",
        GamepadButton::Y => "Y",
    }
}

fn name_to_gamepad_button(token: &str) -> Option<GamepadButton> {
    match token.trim().to_ascii_lowercase().as_str() {
        "lt" => Some(GamepadButton::LT),
        "rt" => Some(GamepadButton::RT),
        "lb" | "l1" => Some(GamepadButton::LB),
        "rb" | "r1" => Some(GamepadButton::RB),
        "back" | "select" | "view" => Some(GamepadButton::Back),
        "start" | "menu" => Some(GamepadButton::Start),
        "l3" | "ls" => Some(GamepadButton::L3),
        "r3" | "rs" => Some(GamepadButton::R3),
        "dpadup" | "up" => Some(GamepadButton::DPadUp),
        "dpaddown" | "down" => Some(GamepadButton::DPadDown),
        "dpadleft" | "left" => Some(GamepadButton::DPadLeft),
        "dpadright" | "right" => Some(GamepadButton::DPadRight),
        "a" | "cross" => Some(GamepadButton::A),
        "b" | "circle" => Some(GamepadButton::B),
        "x" | "square" => Some(GamepadButton::X),
        "y" | "triangle" => Some(GamepadButton::Y),
        _ => None,
    }
}

pub fn format_vk_chord(vks: &BTreeSet<u16>) -> String {
    let mut parts: Vec<String> = Vec::new();
    for &mod_vk in &MODIFIER_VKS {
        if vks.contains(&mod_vk) {
            if let Some(name) = vk_to_name(mod_vk) {
                parts.push(name);
            }
        }
    }
    let mut non_mods: Vec<String> = vks
        .iter()
        .filter(|vk| !is_modifier_vk(**vk))
        .filter_map(|&vk| vk_to_name(vk))
        .collect();
    non_mods.sort();
    parts.extend(non_mods);
    parts.join("+")
}

pub fn format_gamepad_chord(btns: &BTreeSet<GamepadButton>) -> String {
    let parts: Vec<&'static str> = btns.iter().map(|&b| gamepad_button_to_name(b)).collect();
    format!("Gamepad:{}", parts.join("+"))
}

pub fn parse_binding(raw: &str) -> Result<(String, BindingChord), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("快捷键不能为空".to_string());
    }

    if let Some(gp_part) = trimmed
        .strip_prefix("Gamepad:")
        .or_else(|| trimmed.strip_prefix("gamepad:"))
    {
        let mut set = BTreeSet::new();
        for tok in gp_part.split('+') {
            let tok = tok.trim();
            if tok.is_empty() {
                continue;
            }
            let btn = name_to_gamepad_button(tok)
                .ok_or_else(|| format!("未知手柄按键: {tok}"))?;
            set.insert(btn);
        }
        if set.is_empty() {
            return Err("手柄快捷键至少需要一个按键".to_string());
        }
        let canonical = format_gamepad_chord(&set);
        return Ok((canonical, BindingChord::Gamepad(set)));
    }

    let mut set = BTreeSet::new();
    for tok in trimmed.split('+') {
        let tok = tok.trim();
        if tok.is_empty() {
            continue;
        }
        let vk = name_to_vk(tok).ok_or_else(|| format!("不支持的按键: {tok}"))?;
        set.insert(vk);
    }
    if set.is_empty() {
        return Err("快捷键不能为空".to_string());
    }
    let canonical = format_vk_chord(&set);
    Ok((canonical, BindingChord::Keyboard(set)))
}

pub fn compile_shortcuts(
    map: &BTreeMap<ShortcutAction, Vec<String>>,
) -> Result<(BTreeMap<ShortcutAction, Vec<String>>, Vec<CompiledBinding>), String> {
    let mut normalized_map: BTreeMap<ShortcutAction, Vec<String>> = BTreeMap::new();
    let mut compiled: Vec<CompiledBinding> = Vec::new();
    let mut seen_global: HashMap<String, ShortcutAction> = HashMap::new();

    for &action in ShortcutAction::all() {
        let list = map.get(&action).cloned().unwrap_or_default();
        let mut clean_list = Vec::new();

        for raw in list {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            let (canonical, chord) = parse_binding(trimmed)
                .map_err(|e| format!("快捷键「{}」({}) 格式无效: {e}", action.label(), trimmed))?;

            if let Some(prev_action) = seen_global.get(&canonical) {
                if *prev_action == action {
                    continue; // silently deduplicate within same action
                }
                return Err(format!(
                    "快捷键「{canonical}」冲突：同时被「{}」和「{}」使用",
                    prev_action.label(),
                    action.label()
                ));
            }
            seen_global.insert(canonical.clone(), action);
            clean_list.push(canonical.clone());
            compiled.push(CompiledBinding {
                action,
                raw: canonical,
                chord,
            });
        }

        normalized_map.insert(action, clean_list);
    }

    Ok((normalized_map, compiled))
}

pub fn apply_shortcuts(
    app: &AppHandle,
    desired: BTreeMap<ShortcutAction, Vec<String>>,
    persist: bool,
) -> Result<(), String> {
    let (normalized, compiled) = compile_shortcuts(&desired)?;
    let cfg_copy = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().unwrap();
        guard.config.shortcuts = normalized;
        guard.compiled_bindings = compiled;
        guard.config.clone()
    };

    if persist {
        save_config_async(app, cfg_copy.clone());
        crate::github_sync::stage_sync_snapshot(app, &cfg_copy);
    }
    emit_state(app);
    Ok(())
}

pub fn init_shortcuts_best_effort(app: &AppHandle) {
    let desired = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().unwrap();
        guard.config.shortcuts.clone()
    };

    let mut compiled = Vec::new();
    for (action, list) in desired {
        for raw in list {
            if let Ok((canonical, chord)) = parse_binding(&raw) {
                compiled.push(CompiledBinding {
                    action,
                    raw: canonical,
                    chord,
                });
            }
        }
    }

    let state = app.state::<AppState>();
    let mut guard = state.0.lock().unwrap();
    guard.compiled_bindings = compiled;
}

pub fn start_recording(app: &AppHandle, action: ShortcutAction) {
    let state = app.state::<AppState>();
    let mut guard = state.0.lock().unwrap();
    guard.recording = RecordingState {
        active: true,
        target_action: Some(action),
        peak_vks: BTreeSet::new(),
        peak_gp: BTreeSet::new(),
        last_preview: String::new(),
        saw_any_press: false,
    };
}

pub fn stop_recording(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut guard = state.0.lock().unwrap();
    guard.recording = RecordingState::default();
}

#[derive(Clone, Serialize)]
struct RecordingPreviewPayload {
    action: ShortcutAction,
    preview: String,
}

#[derive(Clone, Serialize)]
struct RecordingDonePayload {
    action: ShortcutAction,
    shortcut: String,
    cancelled: bool,
}

fn monitored_vks() -> &'static [u16] {
    &[
        VK_CONTROL,
        VK_MENU,
        VK_SHIFT,
        VK_LWIN,
        VK_SPACE,
        VK_RETURN,
        VK_TAB,
        VK_BACK,
        VK_DELETE,
        VK_INSERT,
        VK_HOME,
        VK_END,
        VK_PRIOR,
        VK_NEXT,
        VK_UP,
        VK_DOWN,
        VK_LEFT,
        VK_RIGHT,
        VK_ESCAPE,
        VK_CAPITAL,
        VK_PAUSE,
        VK_SNAPSHOT,
        VK_OEM_1,
        VK_OEM_PLUS,
        VK_OEM_COMMA,
        VK_OEM_MINUS,
        VK_OEM_PERIOD,
        VK_OEM_2,
        VK_OEM_3,
        VK_OEM_4,
        VK_OEM_5,
        VK_OEM_6,
        VK_OEM_7,
        VK_MULTIPLY,
        VK_ADD,
        VK_SUBTRACT,
        VK_DECIMAL,
        VK_DIVIDE,
        VK_VOLUME_MUTE,
        VK_VOLUME_DOWN,
        VK_VOLUME_UP,
        VK_MEDIA_NEXT_TRACK,
        VK_MEDIA_PREV_TRACK,
        VK_MEDIA_STOP,
        VK_MEDIA_PLAY_PAUSE,
        // Digits 0..9
        0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39,
        // Letters A..Z
        0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4A, 0x4B, 0x4C, 0x4D,
        0x4E, 0x4F, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A,
        // Numpad 0..9
        0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69,
        // F1..F24
        0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x7B,
        0x7C, 0x7D, 0x7E, 0x7F, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87,
    ]
}

#[cfg(target_os = "windows")]
fn sample_keyboard_vks() -> BTreeSet<u16> {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    let mut down = BTreeSet::new();
    unsafe {
        for &vk in monitored_vks() {
            if (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 {
                down.insert(vk);
            }
        }
        if (GetAsyncKeyState(VK_RWIN as i32) as u16 & 0x8000) != 0 {
            down.insert(VK_LWIN);
        }
    }
    down
}

#[cfg(not(target_os = "windows"))]
fn sample_keyboard_vks() -> BTreeSet<u16> {
    BTreeSet::new()
}

#[cfg(target_os = "windows")]
fn sample_gamepad_buttons() -> BTreeSet<GamepadButton> {
    use windows::Win32::UI::Input::XboxController::{
        XInputGetState, XINPUT_GAMEPAD_A, XINPUT_GAMEPAD_B, XINPUT_GAMEPAD_BACK,
        XINPUT_GAMEPAD_DPAD_DOWN, XINPUT_GAMEPAD_DPAD_LEFT, XINPUT_GAMEPAD_DPAD_RIGHT,
        XINPUT_GAMEPAD_DPAD_UP, XINPUT_GAMEPAD_LEFT_SHOULDER, XINPUT_GAMEPAD_LEFT_THUMB,
        XINPUT_GAMEPAD_RIGHT_SHOULDER, XINPUT_GAMEPAD_RIGHT_THUMB, XINPUT_GAMEPAD_START,
        XINPUT_GAMEPAD_X, XINPUT_GAMEPAD_Y, XINPUT_STATE,
    };

    let mut down = BTreeSet::new();
    unsafe {
        for user_idx in 0..4u32 {
            let mut state = XINPUT_STATE::default();
            if XInputGetState(user_idx, &mut state) == 0 {
                let b = state.Gamepad.wButtons.0;
                if (b & XINPUT_GAMEPAD_DPAD_UP.0) != 0 {
                    down.insert(GamepadButton::DPadUp);
                }
                if (b & XINPUT_GAMEPAD_DPAD_DOWN.0) != 0 {
                    down.insert(GamepadButton::DPadDown);
                }
                if (b & XINPUT_GAMEPAD_DPAD_LEFT.0) != 0 {
                    down.insert(GamepadButton::DPadLeft);
                }
                if (b & XINPUT_GAMEPAD_DPAD_RIGHT.0) != 0 {
                    down.insert(GamepadButton::DPadRight);
                }
                if (b & XINPUT_GAMEPAD_START.0) != 0 {
                    down.insert(GamepadButton::Start);
                }
                if (b & XINPUT_GAMEPAD_BACK.0) != 0 {
                    down.insert(GamepadButton::Back);
                }
                if (b & XINPUT_GAMEPAD_LEFT_THUMB.0) != 0 {
                    down.insert(GamepadButton::L3);
                }
                if (b & XINPUT_GAMEPAD_RIGHT_THUMB.0) != 0 {
                    down.insert(GamepadButton::R3);
                }
                if (b & XINPUT_GAMEPAD_LEFT_SHOULDER.0) != 0 {
                    down.insert(GamepadButton::LB);
                }
                if (b & XINPUT_GAMEPAD_RIGHT_SHOULDER.0) != 0 {
                    down.insert(GamepadButton::RB);
                }
                if (b & XINPUT_GAMEPAD_A.0) != 0 {
                    down.insert(GamepadButton::A);
                }
                if (b & XINPUT_GAMEPAD_B.0) != 0 {
                    down.insert(GamepadButton::B);
                }
                if (b & XINPUT_GAMEPAD_X.0) != 0 {
                    down.insert(GamepadButton::X);
                }
                if (b & XINPUT_GAMEPAD_Y.0) != 0 {
                    down.insert(GamepadButton::Y);
                }
                if state.Gamepad.bLeftTrigger > 128 {
                    down.insert(GamepadButton::LT);
                }
                if state.Gamepad.bRightTrigger > 128 {
                    down.insert(GamepadButton::RT);
                }
            }
        }
    }
    down
}

#[cfg(not(target_os = "windows"))]
fn sample_gamepad_buttons() -> BTreeSet<GamepadButton> {
    BTreeSet::new()
}

fn evaluate_chord_matches(
    bindings: &[CompiledBinding],
    down_vks: &BTreeSet<u16>,
    down_gp: &BTreeSet<GamepadButton>,
    active_bindings: &mut HashSet<String>,
) -> Vec<ShortcutAction> {
    // 1. Release bindings whose keys are no longer all held down
    active_bindings.retain(|raw| {
        bindings.iter().any(|b| {
            &b.raw == raw
                && match &b.chord {
                    BindingChord::Keyboard(keys) => keys.is_subset(down_vks),
                    BindingChord::Gamepad(btns) => btns.is_subset(down_gp),
                }
        })
    });

    // 2. Gather all bindings currently satisfied
    let down_mods: BTreeSet<u16> = down_vks
        .iter()
        .copied()
        .filter(|vk| is_modifier_vk(*vk))
        .collect();

    let satisfied: Vec<&CompiledBinding> = bindings
        .iter()
        .filter(|b| match &b.chord {
            BindingChord::Keyboard(keys) => {
                keys.is_subset(down_vks) && down_mods.is_subset(keys)
            }
            BindingChord::Gamepad(btns) => btns.is_subset(down_gp),
        })
        .collect();

    // 3. Fire newly satisfied bindings that are NOT strict subsets of another satisfied binding
    let mut triggered_actions = Vec::new();
    for cand in &satisfied {
        if active_bindings.contains(&cand.raw) {
            continue;
        }
        let is_strict_subset = satisfied.iter().any(|other| match (&cand.chord, &other.chord) {
            (BindingChord::Keyboard(a), BindingChord::Keyboard(b)) => {
                a.len() < b.len() && a.is_subset(b)
            }
            (BindingChord::Gamepad(a), BindingChord::Gamepad(b)) => {
                a.len() < b.len() && a.is_subset(b)
            }
            _ => false,
        });
        if is_strict_subset {
            continue;
        }
        active_bindings.insert(cand.raw.clone());
        triggered_actions.push(cand.action);
    }

    triggered_actions
}

pub fn spawn_input_monitor(app: AppHandle) {
    std::thread::spawn(move || {
        let mut active_bindings: HashSet<String> = HashSet::new();

        loop {
            std::thread::sleep(Duration::from_millis(20));

            let down_vks = sample_keyboard_vks();
            let down_gp = sample_gamepad_buttons();

            let (exiting, is_recording, bindings_snapshot) = {
                let state = app.state::<AppState>();
                let guard = state.0.lock().unwrap();
                (
                    guard.exiting,
                    guard.recording.active,
                    if guard.recording.active {
                        Vec::new()
                    } else {
                        guard.compiled_bindings.clone()
                    },
                )
            };

            if exiting {
                break;
            }

            if is_recording {
                active_bindings.clear();
                let mut preview_to_emit: Option<(ShortcutAction, String)> = None;
                let mut done_to_emit: Option<RecordingDonePayload> = None;

                {
                    let state = app.state::<AppState>();
                    let mut guard = state.0.lock().unwrap();
                    if guard.recording.active {
                        let target_action = guard.recording.target_action;

                        if !down_gp.is_empty() {
                            guard.recording.saw_any_press = true;
                            guard.recording.peak_gp.extend(down_gp.iter().copied());
                            guard.recording.peak_vks.clear();
                            let preview = format_gamepad_chord(&guard.recording.peak_gp);
                            if preview != guard.recording.last_preview {
                                guard.recording.last_preview = preview.clone();
                                if let Some(act) = target_action {
                                    preview_to_emit = Some((act, preview));
                                }
                            }
                        } else if !down_vks.is_empty() && guard.recording.peak_gp.is_empty() {
                            guard.recording.saw_any_press = true;
                            guard.recording.peak_vks.extend(down_vks.iter().copied());
                            let preview = format_vk_chord(&guard.recording.peak_vks);
                            if preview != guard.recording.last_preview {
                                guard.recording.last_preview = preview.clone();
                                if let Some(act) = target_action {
                                    preview_to_emit = Some((act, preview));
                                }
                            }
                        } else if guard.recording.saw_any_press
                            && down_vks.is_empty()
                            && down_gp.is_empty()
                        {
                            if let Some(act) = target_action {
                                if !guard.recording.peak_gp.is_empty() {
                                    let final_str =
                                        format_gamepad_chord(&guard.recording.peak_gp);
                                    done_to_emit = Some(RecordingDonePayload {
                                        action: act,
                                        shortcut: final_str,
                                        cancelled: false,
                                    });
                                } else if !guard.recording.peak_vks.is_empty() {
                                    let is_esc_only = guard.recording.peak_vks.len() == 1
                                        && guard.recording.peak_vks.contains(&VK_ESCAPE);
                                    let final_str = if is_esc_only {
                                        String::new()
                                    } else {
                                        format_vk_chord(&guard.recording.peak_vks)
                                    };
                                    done_to_emit = Some(RecordingDonePayload {
                                        action: act,
                                        shortcut: final_str,
                                        cancelled: is_esc_only,
                                    });
                                }
                            }
                            guard.recording = RecordingState::default();
                        }
                    }
                }

                if let Some((action, preview)) = preview_to_emit {
                    let _ = app.emit_to(
                        CONTROL_LABEL,
                        "hotkey-recording-preview",
                        RecordingPreviewPayload { action, preview },
                    );
                }
                if let Some(done) = done_to_emit {
                    let _ = app.emit_to(CONTROL_LABEL, "hotkey-recording-done", done);
                }
                continue;
            }

            let actions = evaluate_chord_matches(
                &bindings_snapshot,
                &down_vks,
                &down_gp,
                &mut active_bindings,
            );

            for act in actions {
                let app_clone = app.clone();
                let _ = app.run_on_main_thread(move || {
                    execute_action(&app_clone, act);
                });
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::default_shortcuts_map;

    #[test]
    fn default_shortcuts_compile_and_are_unique() {
        let defaults = default_shortcuts_map();
        let (normalized, compiled) = compile_shortcuts(&defaults).expect("defaults should compile");
        assert_eq!(normalized.len(), ShortcutAction::all().len());
        assert_eq!(compiled.len(), ShortcutAction::all().len());
    }

    #[test]
    fn arbitrary_multi_key_and_gamepad_chords_parse() {
        let mut map = BTreeMap::new();
        map.insert(
            ShortcutAction::TogglePlayPause,
            vec![
                "J+K".to_string(),
                "Ctrl+Shift+F1+F2".to_string(),
                "Gamepad:LB+A".to_string(),
                "Gamepad:LT+RT+Start".to_string(),
            ],
        );
        let (norm, compiled) = compile_shortcuts(&map).expect("multi chords should compile");
        assert_eq!(norm[&ShortcutAction::TogglePlayPause].len(), 4);
        assert_eq!(compiled.len(), 4);
    }

    #[test]
    fn chord_matcher_prefers_superset_and_supports_gamepad_combos() {
        let mut map = BTreeMap::new();
        map.insert(
            ShortcutAction::TogglePlayPause,
            vec!["Ctrl+Alt+Space".to_string(), "Gamepad:LB+A".to_string()],
        );
        map.insert(
            ShortcutAction::ToggleMute,
            vec!["Ctrl+Space".to_string(), "Gamepad:A".to_string()],
        );
        let (_, compiled) = compile_shortcuts(&map).unwrap();
        let mut active = HashSet::new();

        // Pressing Ctrl+Alt+Space must only trigger TogglePlayPause, not ToggleMute
        let vks: BTreeSet<u16> = [VK_CONTROL, VK_MENU, VK_SPACE].into_iter().collect();
        let gp = BTreeSet::new();
        let acts = evaluate_chord_matches(&compiled, &vks, &gp, &mut active);
        assert_eq!(acts, vec![ShortcutAction::TogglePlayPause]);

        // Holding down shouldn't re-trigger
        let acts2 = evaluate_chord_matches(&compiled, &vks, &gp, &mut active);
        assert!(acts2.is_empty());

        // Gamepad LB+A must only trigger TogglePlayPause, not Gamepad:A
        let empty_vks = BTreeSet::new();
        let gp_combo: BTreeSet<GamepadButton> =
            [GamepadButton::LB, GamepadButton::A].into_iter().collect();
        let acts3 = evaluate_chord_matches(&compiled, &empty_vks, &gp_combo, &mut active);
        assert_eq!(acts3, vec![ShortcutAction::TogglePlayPause]);
    }
}

// Global hotkey registration using the global-hotkey crate.

use anyhow::{bail, Result};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

pub struct HotkeyManager {
    manager: GlobalHotKeyManager,
    hotkey_id: u32,
    pub toggle_requested: Arc<AtomicBool>,
}

impl HotkeyManager {
    pub fn new(hotkey_str: &str) -> Result<Self> {
        let manager = GlobalHotKeyManager::new()
            .map_err(|e| anyhow::anyhow!("Failed to create hotkey manager: {:?}", e))?;

        let hotkey = parse_hotkey(hotkey_str)?;
        let hotkey_id = hotkey.id();

        manager
            .register(hotkey)
            .map_err(|e| anyhow::anyhow!("Failed to register hotkey {:?}: {:?}", hotkey_str, e))?;

        let toggle_requested = Arc::new(AtomicBool::new(false));
        let flag = toggle_requested.clone();

        // The global-hotkey crate posts events to a channel; we poll it
        // in the update loop rather than a dedicated thread to avoid
        // synchronisation overhead.
        let _ = hotkey_id; // used below in the closure
        std::thread::spawn(move || {
            let receiver = GlobalHotKeyEvent::receiver();
            loop {
                if let Ok(event) = receiver.recv() {
                    if event.id == hotkey_id {
                        flag.store(true, Ordering::Relaxed);
                    }
                }
            }
        });

        Ok(Self {
            manager,
            hotkey_id,
            toggle_requested,
        })
    }

    /// Returns true if the global hotkey was pressed since last call.
    pub fn consume_toggle(&self) -> bool {
        self.toggle_requested
            .compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
    }

    pub fn unregister_all(&self) {
        // Global hotkeys are automatically unregistered when the manager drops,
        // but explicit cleanup is polite.
        let _ = self.manager.unregister_all();
    }
}

impl Drop for HotkeyManager {
    fn drop(&mut self) {
        self.unregister_all();
    }
}

// ── Hotkey string parsing ─────────────────────────────────────────────────────

/// Parse a hotkey string like "ctrl+space" or "alt+f1" into a HotKey.
pub fn parse_hotkey(s: &str) -> Result<HotKey> {
    let lower = s.to_lowercase();
    let parts: Vec<&str> = lower.split('+').map(|p| p.trim()).collect();

    if parts.is_empty() {
        bail!("Empty hotkey string");
    }

    let key_str = parts.last().unwrap();
    let modifier_parts = &parts[..parts.len() - 1];

    let mut mods = Modifiers::empty();
    for m in modifier_parts {
        match *m {
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "alt" => mods |= Modifiers::ALT,
            "shift" => mods |= Modifiers::SHIFT,
            "super" | "win" | "meta" => mods |= Modifiers::SUPER,
            other => bail!("Unknown modifier: {}", other),
        }
    }

    let code = parse_key_code(key_str)?;
    Ok(HotKey::new(Some(mods), code))
}

fn parse_key_code(s: &str) -> Result<Code> {
    let code = match s {
        "space" => Code::Space,
        "enter" | "return" => Code::Enter,
        "escape" | "esc" => Code::Escape,
        "tab" => Code::Tab,
        "backspace" => Code::Backspace,
        "delete" => Code::Delete,
        "insert" => Code::Insert,
        "home" => Code::Home,
        "end" => Code::End,
        "pageup" => Code::PageUp,
        "pagedown" => Code::PageDown,
        "arrowup" | "up" => Code::ArrowUp,
        "arrowdown" | "down" => Code::ArrowDown,
        "arrowleft" | "left" => Code::ArrowLeft,
        "arrowright" | "right" => Code::ArrowRight,
        "f1" => Code::F1,
        "f2" => Code::F2,
        "f3" => Code::F3,
        "f4" => Code::F4,
        "f5" => Code::F5,
        "f6" => Code::F6,
        "f7" => Code::F7,
        "f8" => Code::F8,
        "f9" => Code::F9,
        "f10" => Code::F10,
        "f11" => Code::F11,
        "f12" => Code::F12,
        "a" => Code::KeyA,
        "b" => Code::KeyB,
        "c" => Code::KeyC,
        "d" => Code::KeyD,
        "e" => Code::KeyE,
        "f" => Code::KeyF,
        "g" => Code::KeyG,
        "h" => Code::KeyH,
        "i" => Code::KeyI,
        "j" => Code::KeyJ,
        "k" => Code::KeyK,
        "l" => Code::KeyL,
        "m" => Code::KeyM,
        "n" => Code::KeyN,
        "o" => Code::KeyO,
        "p" => Code::KeyP,
        "q" => Code::KeyQ,
        "r" => Code::KeyR,
        "s" => Code::KeyS,
        "t" => Code::KeyT,
        "u" => Code::KeyU,
        "v" => Code::KeyV,
        "w" => Code::KeyW,
        "x" => Code::KeyX,
        "y" => Code::KeyY,
        "z" => Code::KeyZ,
        "0" => Code::Digit0,
        "1" => Code::Digit1,
        "2" => Code::Digit2,
        "3" => Code::Digit3,
        "4" => Code::Digit4,
        "5" => Code::Digit5,
        "6" => Code::Digit6,
        "7" => Code::Digit7,
        "8" => Code::Digit8,
        "9" => Code::Digit9,
        other => bail!("Unknown key: {}", other),
    };
    Ok(code)
}

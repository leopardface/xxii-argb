use super::Config;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager,
};
use std::collections::HashMap;
pub(super) struct Hotkeys {
    manager: GlobalHotKeyManager,
    pub(super) mapping: HashMap<u32, String>,
    current: Vec<HotKey>,
}
impl Hotkeys {
    pub(super) fn new() -> Option<Self> {
        GlobalHotKeyManager::new().ok().map(|manager| Self {
            manager,
            mapping: HashMap::new(),
            current: Vec::new(),
        })
    }
    pub(super) fn refresh(&mut self, cfg: &Config) {
        for item in &self.current {
            let _ = self.manager.unregister(*item);
        }
        self.current.clear();
        self.mapping.clear();
        for entry in &cfg.shortcuts {
            if let Some(hotkey) = parse_shortcut(&entry.keys) {
                if self.manager.register(hotkey).is_ok() {
                    self.mapping.insert(hotkey.id(), entry.action.clone());
                    self.current.push(hotkey);
                }
            }
        }
    }
}
fn parse_shortcut(source: &str) -> Option<HotKey> {
    let mut modifiers = Modifiers::empty();
    let mut code = None;
    for segment in source.split('+') {
        let token = segment.trim().to_ascii_lowercase();
        match token.as_str() {
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "alt" => modifiers |= Modifiers::ALT,
            "shift" => modifiers |= Modifiers::SHIFT,
            "win" | "super" => modifiers |= Modifiers::SUPER,
            "up" | "arrowup" => code = Some(Code::ArrowUp),
            "down" | "arrowdown" => code = Some(Code::ArrowDown),
            "left" | "arrowleft" => code = Some(Code::ArrowLeft),
            "right" | "arrowright" => code = Some(Code::ArrowRight),
            "0" => code = Some(Code::Digit0),
            "1" => code = Some(Code::Digit1),
            "2" => code = Some(Code::Digit2),
            "3" => code = Some(Code::Digit3),
            "4" => code = Some(Code::Digit4),
            "5" => code = Some(Code::Digit5),
            "6" => code = Some(Code::Digit6),
            "7" => code = Some(Code::Digit7),
            "8" => code = Some(Code::Digit8),
            "9" => code = Some(Code::Digit9),
            "a" => code = Some(Code::KeyA),
            "b" => code = Some(Code::KeyB),
            "c" => code = Some(Code::KeyC),
            "d" => code = Some(Code::KeyD),
            "e" => code = Some(Code::KeyE),
            "f" => code = Some(Code::KeyF),
            "g" => code = Some(Code::KeyG),
            "h" => code = Some(Code::KeyH),
            "i" => code = Some(Code::KeyI),
            "j" => code = Some(Code::KeyJ),
            "k" => code = Some(Code::KeyK),
            "l" => code = Some(Code::KeyL),
            "m" => code = Some(Code::KeyM),
            "n" => code = Some(Code::KeyN),
            "o" => code = Some(Code::KeyO),
            "p" => code = Some(Code::KeyP),
            "q" => code = Some(Code::KeyQ),
            "r" => code = Some(Code::KeyR),
            "s" => code = Some(Code::KeyS),
            "t" => code = Some(Code::KeyT),
            "u" => code = Some(Code::KeyU),
            "v" => code = Some(Code::KeyV),
            "w" => code = Some(Code::KeyW),
            "x" => code = Some(Code::KeyX),
            "y" => code = Some(Code::KeyY),
            "z" => code = Some(Code::KeyZ),
            _ => return None,
        }
    }
    Some(HotKey::new(
        if modifiers.is_empty() {
            None
        } else {
            Some(modifiers)
        },
        code?,
    ))
}

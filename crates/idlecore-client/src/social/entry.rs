use bevy::input::keyboard::KeyboardInput;
use bevy::input::ButtonState;
use bevy::prelude::*;
use idlecore_core::social as so;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Say,
    Friend,
    Rename,
    Erase,
}

impl Field {
    fn limit(self) -> usize {
        match self {
            Field::Say => so::CHAT_LETTERS,
            _ => 20,
        }
    }

    fn takes(self, c: char) -> bool {
        match self {
            Field::Say => !c.is_control(),
            _ => c.is_alphanumeric() || c == '_',
        }
    }
}

#[derive(Resource, Default, Debug)]
pub struct TextEntry {
    pub field: Option<Field>,
    pub buffer: String,
    pub sent: Option<(Field, String)>,
    pub switch: bool,
    pub held: bool,
}

impl TextEntry {
    pub fn editing(&self) -> bool {
        self.field.is_some() || self.held
    }

    pub fn writing(&self) -> bool {
        self.field.is_some()
    }

    pub fn is(&self, field: Field) -> bool {
        self.field == Some(field)
    }

    pub fn open(&mut self, field: Field) {
        self.field = Some(field);
        self.buffer.clear();
    }

    pub fn close(&mut self) {
        self.field = None;
        self.buffer.clear();
    }

    pub fn push(&mut self, c: char) {
        if let Some(f) = self.field.filter(|f| f.takes(c)) {
            if self.buffer.chars().count() < f.limit() {
                self.buffer.push(c);
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn put(&mut self, text: &str) {
        self.buffer.clear();
        text.chars().for_each(|c| self.push(c));
    }

    pub fn submit(&mut self) {
        let Some(field) = self.field else { return };
        let text = self.buffer.trim().to_string();
        self.close();
        if !text.is_empty() {
            self.sent = Some((field, text));
        }
    }

    fn key(&mut self, code: KeyCode, text: Option<&str>) {
        match code {
            KeyCode::Enter | KeyCode::NumpadEnter => self.submit(),
            KeyCode::Escape => self.close(),
            KeyCode::Backspace => {
                self.buffer.pop();
            }
            KeyCode::Tab => self.switch = self.is(Field::Say),
            _ => text.unwrap_or_default().chars().for_each(|c| self.push(c)),
        }
    }
}

pub fn typing(mut keys: MessageReader<KeyboardInput>, pad: Res<crate::pad::Pad>, mut entry: ResMut<TextEntry>) {
    if !entry.writing() {
        keys.clear();
        return;
    }
    if pad.back {
        entry.close();
    }
    for e in keys.read().filter(|e| e.state == ButtonState::Pressed) {
        entry.key(e.key_code, e.text.as_deref());
    }
}

#[cfg(target_arch = "wasm32")]
pub mod web {
    use super::*;
    use crate::net::login::wasm_login::{build_input, Bridge};
    use std::sync::{Arc, Mutex};
    use web_sys::HtmlInputElement;

    const ID: &str = "idlebot-text-input";

    #[derive(Default)]
    pub struct State {
        bridge: Arc<Mutex<Bridge>>,
        shown: Option<Field>,
        seen: String,
    }

    fn input() -> Option<HtmlInputElement> {
        use wasm_bindgen::JsCast;
        web_sys::window()?.document()?.get_element_by_id(ID)?.dyn_into().ok()
    }

    fn show(on: bool) {
        let Some(el) = input() else { return };
        let style = el.style();
        let _ = style.set_property("display", if on { "block" } else { "none" });
        if on {
            let _ = el.focus();
        } else {
            let _ = el.blur();
        }
    }

    pub fn phone_keyboard(mut entry: ResMut<TextEntry>, mut s: Local<State>) {
        if !crate::touch::is_touch_device() {
            return;
        }
        if s.shown != entry.field {
            s.shown = entry.field;
            if entry.writing() && input().is_none() {
                if let Some(el) = build_input(ID, s.bridge.clone()) {
                    let style = el.style();
                    for (k, v) in [("top", "8px"), ("transform", "translate(-50%, 0)"), ("width", "60%"), ("opacity", "1"), ("pointer-events", "auto")] {
                        let _ = style.set_property(k, v);
                    }
                }
            }
            if let Some(el) = input() {
                el.set_value("");
            }
            *s.bridge.lock().unwrap() = Bridge::default();
            s.seen.clear();
            show(entry.writing());
        }
        if !entry.writing() {
            return;
        }
        let (value, submit) = {
            let mut b = s.bridge.lock().unwrap();
            (b.value.clone(), std::mem::take(&mut b.submit))
        };
        if value != s.seen {
            entry.put(&value);
            s.seen = value;
        }
        if submit {
            entry.submit();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(e: &mut TextEntry, text: &str) {
        for c in text.chars() {
            e.key(KeyCode::KeyA, Some(&c.to_string()));
        }
    }

    #[test]
    fn enter_sends_and_escape_forgets() {
        let mut e = TextEntry::default();
        e.open(Field::Say);
        write(&mut e, "oi gente!");
        e.key(KeyCode::Enter, Some("\r"));
        assert_eq!(e.sent.take(), Some((Field::Say, "oi gente!".into())));
        assert!(!e.editing());
        e.open(Field::Say);
        write(&mut e, "ops");
        e.key(KeyCode::Escape, None);
        assert!(!e.editing() && e.sent.is_none() && e.buffer.is_empty());
        e.open(Field::Say);
        e.key(KeyCode::Enter, None);
        assert!(!e.editing() && e.sent.is_none());
    }

    #[test]
    fn names_refuse_spaces_and_everything_has_a_limit() {
        let mut e = TextEntry::default();
        e.open(Field::Rename);
        write(&mut e, "Ana Maria_1!");
        assert_eq!(e.buffer, "AnaMaria_1");
        write(&mut e, &"x".repeat(50));
        assert_eq!(e.buffer.chars().count(), 20);
        e.open(Field::Say);
        write(&mut e, &"é".repeat(500));
        assert_eq!(e.buffer.chars().count(), so::CHAT_LETTERS);
    }

    #[test]
    fn tab_only_switches_the_chat() {
        let mut e = TextEntry::default();
        e.open(Field::Friend);
        e.key(KeyCode::Tab, None);
        assert!(!e.switch);
        e.open(Field::Say);
        e.key(KeyCode::Tab, None);
        assert!(e.switch && e.editing());
    }
}

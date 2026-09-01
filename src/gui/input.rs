use eframe::egui::{self, Event, Key as EK, Modifiers};

use crate::keys::{self, *};

pub fn translate(ev: &Event, mods: Modifiers) -> Option<Key> {
    match ev {
        Event::Text(t) => {
            let mut chars = t.chars();
            let c = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            if mods.alt {
                Some(META | keys::upcase_prefixed(keys::from_char(c)))
            } else {
                Some(keys::from_char(c))
            }
        }
        Event::Key { key, pressed: true, modifiers, .. } => key_event(*key, *modifiers),
        _ => None,
    }
}

pub fn text_events(ev: &Event) -> Vec<Key> {
    match ev {
        Event::Text(t) if t.chars().count() > 1 => t.chars().map(keys::from_char).collect(),
        Event::Paste(t) => t.chars().map(keys::from_char).collect(),
        _ => Vec::new(),
    }
}

fn key_event(key: EK, m: Modifiers) -> Option<Key> {
    let meta = if m.alt { META } else { 0 };
    let special = match key {
        EK::Escape => Some(ESC),
        EK::Enter => Some(RET),
        EK::Tab => Some(TAB),
        EK::Backspace => Some(DEL),
        EK::Delete => Some(KEY_REMOVE),
        EK::Insert => Some(KEY_INSERT),
        EK::Home => Some(KEY_HOME),
        EK::End => Some(KEY_END),
        EK::PageUp => Some(KEY_PGUP),
        EK::PageDown => Some(KEY_PGDN),
        EK::ArrowUp => Some(KEY_UP),
        EK::ArrowDown => Some(KEY_DOWN),
        EK::ArrowLeft => Some(KEY_LEFT),
        EK::ArrowRight => Some(KEY_RIGHT),
        _ => None,
    };
    if let Some(k) = special {
        return Some(meta | k);
    }
    if !m.ctrl {
        return None;
    }
    let c = match key {
        EK::Space => '@',
        EK::OpenBracket => '[',
        EK::CloseBracket => ']',
        EK::Backslash => '\\',
        EK::Minus => '_',
        k => {
            let name = k.name();
            let mut it = name.chars();
            match (it.next(), it.next()) {
                (Some(c), None) if c.is_ascii_alphabetic() => c.to_ascii_uppercase(),
                _ => return None,
            }
        }
    };
    Some(meta | CONTROL | c as Key)
}

pub fn frame_keys(ctx: &egui::Context) -> Vec<Key> {
    ctx.input(|i| {
        let mut out = Vec::new();
        for ev in &i.events {
            match translate(ev, i.modifiers) {
                Some(k) => out.push(k),
                None => out.extend(text_events(ev)),
            }
        }
        out
    })
}

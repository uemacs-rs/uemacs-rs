pub type Key = u32;

pub const CONTROL: Key = 0x1000_0000;
pub const META: Key = 0x2000_0000;
pub const CTLX: Key = 0x4000_0000;
pub const SPEC: Key = 0x8000_0000;

const FLAGS: Key = CONTROL | META | CTLX | SPEC;

pub const ESC: Key = CONTROL | '[' as Key;
pub const RET: Key = CONTROL | 'M' as Key;
pub const TAB: Key = CONTROL | 'I' as Key;
pub const DEL: Key = 0x7f;

pub const KEY_UP: Key = SPEC | 'A' as Key;
pub const KEY_DOWN: Key = SPEC | 'B' as Key;
pub const KEY_RIGHT: Key = SPEC | 'C' as Key;
pub const KEY_LEFT: Key = SPEC | 'D' as Key;
pub const KEY_FIND: Key = SPEC | '1' as Key;
pub const KEY_INSERT: Key = SPEC | '2' as Key;
pub const KEY_REMOVE: Key = SPEC | '3' as Key;
pub const KEY_SELECT: Key = SPEC | '4' as Key;
pub const KEY_PGUP: Key = SPEC | '5' as Key;
pub const KEY_PGDN: Key = SPEC | '6' as Key;
pub const KEY_HOME: Key = SPEC | 'H' as Key;
pub const KEY_END: Key = SPEC | 'F' as Key;

pub fn from_char(c: char) -> Key {
    let c = c as Key;
    if c < 0x20 {
        CONTROL | (c + '@' as Key)
    } else {
        c
    }
}

pub fn self_inserting(k: Key) -> Option<char> {
    to_char(k).filter(|&c| (' '..='~').contains(&c) || c >= '\u{a0}')
}

pub fn to_char(k: Key) -> Option<char> {
    if k & FLAGS != 0 || k == DEL {
        return None;
    }
    char::from_u32(k)
}

pub fn upcase_prefixed(k: Key) -> Key {
    let base = k & !FLAGS;
    if (base as u8 as Key) == base && (base as u8).is_ascii_lowercase() {
        (k & FLAGS) | (base - 0x20)
    } else {
        k
    }
}

pub fn name(k: Key) -> String {
    let mut s = String::new();
    if k & META != 0 {
        s.push_str("M-");
    }
    if k & CTLX != 0 {
        s.push_str("^X");
    }
    if k & SPEC != 0 {
        s.push_str("FN");
    }
    if k & CONTROL != 0 {
        s.push('^');
    }
    s.push(char::from_u32(k & !FLAGS).unwrap_or('?'));
    s
}

pub fn label(k: Key) -> String {
    let mut s = name(k);
    match s.pop() {
        Some(' ') => s.push_str("SPC"),
        Some('\x7f') => s.push_str("DEL"),
        Some(c) => s.push(c),
        None => {}
    }
    s
}

pub fn parse(desc: &str) -> Result<Vec<Key>, String> {
    desc.split_whitespace().map(parse_one).collect()
}

fn parse_one(tok: &str) -> Result<Key, String> {
    let mut flags = 0;
    let mut rest = tok;
    while rest.len() > 2 {
        if let Some(r) = rest.strip_prefix("C-") {
            flags |= CONTROL;
            rest = r;
        } else if let Some(r) = rest.strip_prefix("M-") {
            flags |= META;
            rest = r;
        } else {
            break;
        }
    }
    let named = match rest {
        "ESC" => Some(ESC),
        "RET" => Some(RET),
        "TAB" => Some(TAB),
        "DEL" => Some(DEL),
        "SPC" => Some(' ' as Key),
        "<up>" => Some(KEY_UP),
        "<down>" => Some(KEY_DOWN),
        "<left>" => Some(KEY_LEFT),
        "<right>" => Some(KEY_RIGHT),
        "<prior>" => Some(KEY_PGUP),
        "<next>" => Some(KEY_PGDN),
        "<home>" => Some(KEY_HOME),
        "<end>" => Some(KEY_END),
        "<delete>" => Some(KEY_REMOVE),
        _ => None,
    };
    if let Some(k) = named {
        return Ok(flags | k);
    }
    let mut chars = rest.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return Err(format!("bad key: {tok}"));
    };
    let mut base = c as Key;
    if flags & CONTROL != 0 {
        base = c.to_ascii_uppercase() as Key;
    }
    Ok(flags | base)
}

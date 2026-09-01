use crate::bindings::{Command, KeyMap};
use crate::buffer::{Buffer, Pos};
use crate::keys::{self, Key, CONTROL, CTLX, ESC, META};

const CTLX_CHAR: Key = CONTROL | 'X' as Key;
use crate::prompt::Prompt;

#[derive(Default, Clone, Copy, Debug)]
pub struct Flags {
    pub kill: bool,
    pub vertical: bool,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum Prefix {
    #[default]
    None,
    Meta,
    Ctlx,
    Quote,
}

pub struct Editor {
    pub buffers: Vec<Buffer>,
    pub cur: usize,
    pub keymap: KeyMap,
    pub kill: String,
    pub rows: usize,
    pub cols: usize,
    pub message: String,
    pub quit: bool,
    pub prompt: Option<Prompt>,
    pub search_pat: String,
    pub replace_pat: String,
    pub fill_column: i64,
    pub tab_width: usize,
    pub(crate) goal: usize,
    pub(crate) last: Flags,
    pub(crate) this: Flags,
    prefix: Prefix,
    pub(crate) arg: Option<crate::arg::Arg>,
    describing: bool,
    pub(crate) locks: crate::lock::Locks,
}

impl Default for Editor { fn default() -> Self { Editor::new() } }

impl Editor {
    pub fn new() -> Editor {
        Editor {
            buffers: vec![Buffer::new("main")],
            cur: 0,
            keymap: KeyMap::default(),
            kill: String::new(),
            rows: 24,
            cols: 80,
            message: String::new(),
            quit: false,
            prompt: None,
            search_pat: String::new(),
            replace_pat: String::new(),
            fill_column: 72,
            tab_width: 8,
            goal: 0,
            last: Flags::default(),
            this: Flags::default(),
            prefix: Prefix::None,
            arg: None,
            describing: false,
            locks: Default::default(),
        }
    }

    pub fn buf(&self) -> &Buffer {
        &self.buffers[self.cur]
    }

    pub fn buf_mut(&mut self) -> &mut Buffer {
        &mut self.buffers[self.cur]
    }

    pub fn dot(&self) -> Pos {
        self.buf().dot
    }

    pub fn set_dot(&mut self, p: Pos) {
        let p = self.buf().clamp(p);
        self.buf_mut().dot = p;
    }

    pub fn window_rows(&self) -> usize {
        self.rows.saturating_sub(2).max(1)
    }

    pub fn msg(&mut self, s: impl Into<String>) {
        self.message = s.into();
    }

    pub fn keys(&mut self, desc: &str) {
        for k in keys::parse(desc).expect("bad key description") {
            self.handle_key(k);
        }
    }

    pub fn type_text(&mut self, s: &str) {
        for c in s.chars() {
            self.handle_key(keys::from_char(c));
        }
    }

    pub fn handle_key(&mut self, k: Key) {
        if self.prompt.is_some() {
            self.prompt_key(k);
            return;
        }
        if self.prefix == Prefix::None && self.arg.is_none() && !self.describing {
            self.message.clear();
        }
        let k = match std::mem::take(&mut self.prefix) {
            Prefix::Quote => return self.quoted_insert(k),
            Prefix::Meta | Prefix::Ctlx if k == ESC => return self.prefix = Prefix::Meta,
            Prefix::Meta => META | keys::upcase_prefixed(k),
            Prefix::Ctlx => CTLX | keys::upcase_prefixed(k),
            Prefix::None if k & (META | CTLX) != 0 => keys::upcase_prefixed(k),
            Prefix::None => k,
        };
        match k {
            ESC => return self.prefix = Prefix::Meta,
            CTLX_CHAR => return self.prefix = Prefix::Ctlx,
            _ => {}
        }
        if self.describing {
            self.describing = false;
            let what = self.keymap.lookup(k).map_or("Not Bound", |c| c.name());
            return self.message.push_str(&format!("{} {}", keys::name(k), what));
        }
        if self.collect_arg(k) {
            return;
        }
        let cmd = self.keymap.lookup(k);
        if cmd == Some(Command::QuoteCharacter) {
            return self.prefix = Prefix::Quote;
        }
        let (f, n) = self.take_arg();
        self.this = Flags::default();
        match cmd {
            Some(c) => {
                self.execute(c, f, n);
            }
            None => match keys::self_inserting(k) {
                Some(c) => {
                    self.self_insert(c, n);
                }
                None => self.msg("(Key not bound)"),
            },
        }
        self.last = self.this;
    }

    pub(crate) fn describe_key(&mut self) {
        self.describing = true;
        self.msg(": describe-key ");
    }

    fn quoted_insert(&mut self, k: Key) {
        let c = if k & CONTROL != 0 {
            char::from_u32((k & 0xff) ^ 0x40)
        } else {
            keys::to_char(k).or(char::from_u32(k & 0xff))
        };
        let (_, n) = self.take_arg();
        if let Some(c) = c {
            self.self_insert(c, n);
        }
        self.last = Flags::default();
    }

    pub fn find_buffer(&self, name: &str) -> Option<usize> {
        self.buffers.iter().position(|b| b.name == name)
    }
}

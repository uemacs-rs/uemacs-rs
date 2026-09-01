use crate::editor::Editor;
use crate::keys::{self, Key, CONTROL, DEL, ESC, RET};
use crate::replace::Query;

const CTRL_G: Key = CONTROL | 'G' as Key;
const CTRL_H: Key = CONTROL | 'H' as Key;
const CTRL_J: Key = CONTROL | 'J' as Key;
const CTRL_Q: Key = CONTROL | 'Q' as Key;
const CTRL_U: Key = CONTROL | 'U' as Key;

#[derive(Clone, Debug)]
pub enum YesNo {
    Exit,
    ReadFile(String),
    KillBuffer(usize),
    InUseFind(String),
    InUseRead(String),
}

#[derive(Clone, Debug)]
pub enum PromptKind {
    Search { reverse: bool },
    Replace { query: bool },
    ReplaceWith { query: bool },
    GotoLine,
    FindFile,
    ReadFile,
    InsertFile,
    WriteFile,
    ChangeFileName,
    SelectBuffer,
    KillBuffer,
    NameBuffer,
    NamedCommand,
    YesNo(YesNo),
    Query(Query),
}

#[derive(Clone, Debug)]
pub struct Prompt {
    pub text: String,
    pub input: String,
    pub kind: PromptKind,
    pub f: bool,
    pub n: i64,
    quote: bool,
}

impl Prompt {
    pub fn display(&self) -> String {
        let mut s = self.text.clone();
        for c in self.input.chars() {
            match c {
                '\n' => s.push_str("<NL>"),
                c if (c as u32) < 0x20 => {
                    s.push('^');
                    s.push(char::from_u32(c as u32 ^ 0x40).unwrap());
                }
                c => s.push(c),
            }
        }
        s
    }

    fn ends_with_meta(&self) -> bool {
        matches!(self.kind, PromptKind::Search { .. } | PromptKind::Replace { .. } | PromptKind::ReplaceWith { .. })
    }

    fn is_single_key(&self) -> bool {
        matches!(self.kind, PromptKind::YesNo(_) | PromptKind::Query(_))
    }
}

impl Editor {
    pub(crate) fn ask(&mut self, text: impl Into<String>, kind: PromptKind, f: bool, n: i64) {
        self.prompt = Some(Prompt { text: text.into(), input: String::new(), kind, f, n, quote: false });
    }

    pub(crate) fn ask_yesno(&mut self, question: &str, what: YesNo) {
        self.ask(format!("{question} (y/n)? "), PromptKind::YesNo(what), false, 1);
    }

    pub(crate) fn pattern_prompt(word: &str, old: &str) -> String {
        let shown = crate::replace::expand(old);
        format!("{word} ({shown})<Meta>: ")
    }

    pub(crate) fn prompt_key(&mut self, k: Key) {
        let Some(p) = self.prompt.as_mut() else { return };
        if p.is_single_key() {
            let p = self.prompt.take().unwrap();
            return self.prompt_single_key(p, k);
        }
        if p.quote {
            p.quote = false;
            let c = if k & CONTROL != 0 { char::from_u32((k & 0xff) ^ 0x40) } else { keys::to_char(k) };
            p.input.extend(c);
            return;
        }
        let done = if p.ends_with_meta() { k == ESC } else { k == RET || k == CTRL_J };
        if done {
            let p = self.prompt.take().unwrap();
            self.message.clear();
            return self.prompt_done(p.kind, p.input, p.f, p.n);
        }
        match k {
            CTRL_G => {
                self.prompt = None;
                self.msg("(Aborted)");
            }
            DEL | CTRL_H => {
                p.input.pop();
            }
            CTRL_U => p.input.clear(),
            CTRL_Q => p.quote = true,
            RET | CTRL_J => p.input.push('\n'),
            k => p.input.extend(keys::to_char(k)),
        }
    }

    fn prompt_single_key(&mut self, p: Prompt, k: Key) {
        if let PromptKind::Query(q) = p.kind {
            return self.query_key(q, k);
        }
        let PromptKind::YesNo(what) = p.kind.clone() else { unreachable!() };
        match keys::to_char(k).map(|c| c.to_ascii_lowercase()) {
            Some('y') => {
                self.message.clear();
                self.yes(what);
            }
            Some('n') => {
                self.message.clear();
                self.no(what);
            }
            _ if k == CTRL_G => {
                self.msg("(Aborted)");
                self.no(what);
            }
            _ => self.prompt = Some(p),
        }
    }

    fn yes(&mut self, what: YesNo) {
        match what {
            YesNo::Exit => self.quit = true,
            YesNo::ReadFile(path) => self.read_file_now(&path),
            YesNo::KillBuffer(i) => self.kill_buffer_now(i),
            YesNo::InUseFind(path) => self.open_buffer(&path, true),
            YesNo::InUseRead(path) => self.read_file_unlocked(&path),
        }
    }

    fn no(&mut self, what: YesNo) {
        match what {
            YesNo::InUseFind(path) => self.open_buffer(&path, false),
            YesNo::InUseRead(_) => self.buf_mut().filename = None,
            _ => {}
        }
    }

    fn prompt_done(&mut self, kind: PromptKind, input: String, f: bool, n: i64) {
        use PromptKind::*;
        match kind {
            Search { reverse } => self.search_done(reverse, input, n),
            Replace { query } => self.replace_from(query, input, f, n),
            ReplaceWith { query } => self.replace_with(query, input, f, n),
            _ if input.is_empty() => {}
            GotoLine => match input.trim().parse::<i64>() {
                Ok(line) => {
                    self.goto_line(line);
                }
                Err(_) => self.msg("(Bogus goto argument)"),
            },
            FindFile => self.find_file(&input),
            ReadFile => self.read_file(&input),
            InsertFile => self.insert_file(&input),
            WriteFile => self.write_file(&input),
            ChangeFileName => self.buf_mut().filename = Some(input.into()),
            SelectBuffer => self.select_buffer(&input),
            KillBuffer => self.kill_buffer(&input),
            NameBuffer => self.name_buffer(&input),
            NamedCommand => match crate::command::Command::from_name(input.trim()) {
                Some(c) => {
                    self.execute(c, f, n);
                }
                None => self.msg("[No such function]"),
            },
            YesNo(_) | Query(_) => unreachable!(),
        }
    }
}

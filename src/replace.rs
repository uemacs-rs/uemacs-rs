use crate::buffer::Pos;
use crate::editor::Editor;
use crate::keys::{self, Key, CONTROL};
use crate::prompt::PromptKind;

const HELP: &str = "(Y)es, (N)o, (!)Do rest, (U)ndo last, (^G)Abort, (.)Abort back, (?)Help: ";

#[derive(Clone, Debug)]
pub struct Query {
    asking: bool,
    limit: Option<i64>,
    origin: Pos,
    nummatch: i64,
    numsub: i64,
    last: Option<(Pos, String)>,
    nlflag: bool,
    nlrepl: bool,
}

pub(crate) fn expand(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\n' => out.push_str("<NL>"),
            c if (c as u32) < 0x20 => {
                out.push('^');
                out.push(char::from_u32(c as u32 ^ 0x40).unwrap());
            }
            c => out.push(c),
        }
    }
    out
}

impl Editor {
    pub(crate) fn replace_cmd(&mut self, query: bool, f: bool, n: i64) -> bool {
        if f && n < 0 {
            return false;
        }
        let word = if query { "Query replace" } else { "Replace" };
        let text = Self::pattern_prompt(word, &self.search_pat);
        self.ask(text, PromptKind::Replace { query }, f, n);
        true
    }

    pub(crate) fn replace_from(&mut self, query: bool, input: String, f: bool, n: i64) {
        if !input.is_empty() {
            self.search_pat = input;
        } else if self.search_pat.is_empty() {
            return;
        }
        let text = Self::pattern_prompt("with", &self.replace_pat);
        self.ask(text, PromptKind::ReplaceWith { query }, f, n);
    }

    pub(crate) fn replace_with(&mut self, query: bool, input: String, f: bool, n: i64) {
        if !input.is_empty() {
            self.replace_pat = input;
        }
        let q = Query {
            asking: query,
            limit: f.then_some(n),
            origin: self.dot(),
            nummatch: 0,
            numsub: 0,
            last: None,
            nlflag: self.search_pat.ends_with('\n'),
            nlrepl: false,
        };
        self.replace_loop(q);
    }

    fn replace_loop(&mut self, mut q: Query) {
        let pat: Vec<char> = self.search_pat.chars().collect();
        while q.limit.is_none_or(|n| n > q.nummatch) && !(q.nlflag && q.nlrepl) {
            let Some((s, _)) = self.find_forward(self.dot(), &pat) else { break };
            self.buf_mut().dot = s;
            q.nummatch += 1;
            q.nlrepl = s.line + 1 >= self.buf().nlines();
            if q.asking {
                let text = format!("Replace '{}' with '{}'? ", expand(&self.search_pat), expand(&self.replace_pat));
                return self.ask(text, PromptKind::Query(q), false, 1);
            }
            self.replace_here(&mut q);
        }
        self.msg(format!("{} substitutions", q.numsub));
    }

    fn replace_here(&mut self, q: &mut Query) {
        let pat: Vec<char> = self.search_pat.chars().collect();
        let d = self.dot();
        let Some(e) = self.match_end(d, &pat) else { return };
        let old = self.buf_mut().delete(d, e);
        let rep = self.replace_pat.clone();
        let end = self.buf_mut().insert(d, &rep);
        self.buf_mut().dot = end;
        if q.asking {
            q.last = Some((end, old));
        }
        q.numsub += 1;
    }

    pub(crate) fn query_key(&mut self, mut q: Query, k: Key) {
        let ask = |e: &mut Editor, q: Query, text: String| e.ask(text, PromptKind::Query(q), false, 1);
        match keys::to_char(k) {
            Some('y' | 'Y' | ' ') => {
                self.replace_here(&mut q);
                self.replace_loop(q);
            }
            Some('n' | 'N') => {
                self.forw_char(1);
                self.replace_loop(q);
            }
            Some('!') => {
                q.asking = false;
                self.replace_here(&mut q);
                self.replace_loop(q);
            }
            Some('u' | 'U') => {
                let text = format!("Replace '{}' with '{}'? ", expand(&self.search_pat), expand(&self.replace_pat));
                let Some((end, old)) = q.last.take() else { return ask(self, q, text) };
                let start = self.back_from(end, self.replace_pat.chars().count());
                self.buf_mut().delete(start, end);
                self.buf_mut().insert(start, &old);
                self.buf_mut().dot = start;
                q.numsub -= 1;
                ask(self, q, text);
            }
            Some('.') => {
                self.set_dot(q.origin);
                self.msg("Aborted!");
            }
            _ if k == CONTROL | 'G' as Key => self.msg("Aborted!"),
            _ => ask(self, q, HELP.to_string()),
        }
    }

    fn back_from(&self, mut p: Pos, n: usize) -> Pos {
        for _ in 0..n {
            p = self.buf().prev_pos(p).unwrap_or(p);
        }
        p
    }
}

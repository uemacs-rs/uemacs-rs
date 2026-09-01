use crate::buffer::Pos;
use crate::editor::Editor;
use crate::prompt::PromptKind;

fn eq_fold(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

impl Editor {
    pub(crate) fn search_cmd(&mut self, reverse: bool, n: i64) {
        let (reverse, n) = if n < 0 { (!reverse, -n) } else { (reverse, n) };
        let word = if reverse { "Reverse search" } else { "Search" };
        let text = Self::pattern_prompt(word, &self.search_pat);
        self.ask(text, PromptKind::Search { reverse }, false, n);
    }

    pub(crate) fn search_done(&mut self, reverse: bool, input: String, n: i64) {
        if !input.is_empty() {
            self.search_pat = input;
        } else if self.search_pat.is_empty() {
            return;
        }
        self.search_again(reverse, n);
    }

    pub(crate) fn hunt(&mut self, reverse: bool, n: i64) {
        let (reverse, n) = if n < 0 { (!reverse, -n) } else { (reverse, n) };
        if self.search_pat.is_empty() {
            return self.msg("No pattern set");
        }
        self.search_again(reverse, n);
    }

    fn search_again(&mut self, reverse: bool, n: i64) {
        for _ in 0..n.max(1) {
            let pat: Vec<char> = self.search_pat.chars().collect();
            let found = if reverse { self.find_backward(self.dot(), &pat) } else { self.find_forward(self.dot(), &pat) };
            match found {
                Some((s, e)) => self.buf_mut().dot = if reverse { s } else { e },
                None => return self.msg("Not found"),
            }
        }
    }

    pub(crate) fn match_end(&self, mut p: Pos, pat: &[char]) -> Option<Pos> {
        for &pc in pat {
            let c = self.buf().char_or_nl(p)?;
            if !eq_fold(c, pc) {
                return None;
            }
            p = self.buf().next_pos(p)?;
        }
        Some(p)
    }

    pub(crate) fn find_forward(&self, from: Pos, pat: &[char]) -> Option<(Pos, Pos)> {
        let mut p = from;
        loop {
            if let Some(e) = self.match_end(p, pat) {
                return Some((p, e));
            }
            p = self.buf().next_pos(p)?;
        }
    }

    pub(crate) fn find_backward(&self, from: Pos, pat: &[char]) -> Option<(Pos, Pos)> {
        let mut p = from;
        loop {
            p = self.buf().prev_pos(p)?;
            if let Some(e) = self.match_end(p, pat) {
                return Some((p, e));
            }
        }
    }
}

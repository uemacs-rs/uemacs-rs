use crate::buffer::Pos;
use crate::editor::Editor;

impl Editor {
    pub(crate) fn insert(&mut self, s: &str) {
        let d = self.dot();
        let p = self.buf_mut().insert(d, s);
        self.buf_mut().dot = p;
    }

    pub(crate) fn self_insert(&mut self, c: char, n: i64) -> bool {
        if n < 0 {
            return false;
        }
        self.insert(&c.to_string().repeat(n as usize));
        true
    }

    pub(crate) fn newline(&mut self, n: i64) -> bool {
        if n < 0 {
            return false;
        }
        self.insert(&"\n".repeat(n as usize));
        true
    }

    pub(crate) fn newline_and_indent(&mut self, n: i64) -> bool {
        for _ in 0..n.max(0) {
            let indent: String = self.buf().lines.get(self.dot().line)
                .map(|l| l.iter().take_while(|c| **c == ' ' || **c == '\t').collect())
                .unwrap_or_default();
            self.insert(&format!("\n{indent}"));
        }
        n >= 0
    }

    pub(crate) fn insert_behind(&mut self, s: &str) {
        let d = self.dot();
        self.insert(s);
        self.buf_mut().dot = d;
    }

    fn pos_after(&self, mut p: Pos, n: i64) -> (Pos, bool) {
        for _ in 0..n.abs() {
            let next = if n > 0 { self.buf().next_pos(p) } else { self.buf().prev_pos(p) };
            match next {
                Some(q) => p = q,
                None => return (p, false),
            }
        }
        (p, true)
    }

    pub(crate) fn delete_chars(&mut self, f: bool, n: i64) -> bool {
        let d = self.dot();
        let (to, ok) = self.pos_after(d, n);
        let text = self.buf_mut().delete(d, to);
        self.buf_mut().dot = d.min(to);
        if f {
            self.start_kill();
            if n > 0 {
                self.kill.push_str(&text);
            } else {
                self.kill.insert_str(0, &text);
            }
        }
        ok
    }

    fn start_kill(&mut self) {
        if !self.last.kill {
            self.kill.clear();
        }
        self.this.kill = true;
    }

    pub(crate) fn kill_to(&mut self, to: Pos) {
        self.start_kill();
        let d = self.dot();
        let text = self.buf_mut().delete(d, to);
        if to >= d {
            self.kill.push_str(&text);
        } else {
            self.kill.insert_str(0, &text);
        }
        self.buf_mut().dot = d.min(to);
    }

    pub(crate) fn kill_line(&mut self, f: bool, n: i64) -> bool {
        let d = self.dot();
        let to = if !f {
            let len = self.buf().line_len(d.line);
            if d.col < len { Pos::new(d.line, len) } else { self.buf().next_pos(d).unwrap_or(d) }
        } else if n == 0 {
            Pos::new(d.line, 0)
        } else if n > 0 {
            self.buf().clamp(Pos::new(d.line + n as usize, 0))
        } else {
            self.msg("neg kill");
            return false;
        };
        self.kill_to(to);
        true
    }

    pub(crate) fn region(&mut self) -> Option<(Pos, Pos)> {
        match self.buf().mark {
            Some(m) => {
                let (m, d) = (self.buf().clamp(m), self.dot());
                Some((m.min(d), m.max(d)))
            }
            None => {
                self.msg("No mark set in this window");
                None
            }
        }
    }

    pub(crate) fn kill_region(&mut self) -> bool {
        let Some((s, e)) = self.region() else { return false };
        self.buf_mut().dot = s;
        self.kill_to(e);
        true
    }

    pub(crate) fn copy_region(&mut self) -> bool {
        let Some((s, e)) = self.region() else { return false };
        self.start_kill();
        let text = self.buf().get_text(s, e);
        self.kill.push_str(&text);
        self.msg("(region copied)");
        true
    }

    pub(crate) fn yank(&mut self, n: i64) -> bool {
        if n < 0 {
            return false;
        }
        let text = self.kill.repeat(n as usize);
        self.insert(&text);
        true
    }

    pub(crate) fn delete_next_word(&mut self, n: i64) -> bool {
        if n < 0 {
            return false;
        }
        let start = self.dot();
        let mut ok = true;
        while ok && !self.in_word() {
            ok = self.forw_char(1);
        }
        for i in 0..n.max(1) {
            while ok && self.buf().char_at(self.dot()).is_none() {
                ok = self.forw_char(1);
            }
            while ok && self.in_word() {
                ok = self.forw_char(1);
            }
            if n == 0 {
                break;
            }
            if i + 1 < n {
                while ok && !self.in_word() {
                    ok = self.forw_char(1);
                }
            }
        }
        if n != 0 {
            while ok && matches!(self.buf().char_at(self.dot()), Some(' ' | '\t') | None) {
                ok = self.forw_char(1);
            }
        }
        let end = self.dot();
        self.buf_mut().dot = start;
        self.kill_to(end);
        true
    }

    pub(crate) fn delete_prev_word(&mut self, n: i64) -> bool {
        let start = self.dot();
        let ok = self.prev_word(n);
        let to = self.dot();
        self.buf_mut().dot = start;
        self.kill_to(to);
        ok
    }

    pub(crate) fn transpose(&mut self) -> bool {
        let d = self.dot();
        let Some(line) = self.buf_mut().lines.get_mut(d.line) else { return false };
        let mut o = d.col;
        if o == line.len() {
            o = o.wrapping_sub(1);
        }
        if o == 0 || o == usize::MAX {
            return false;
        }
        line.swap(o - 1, o);
        self.buf_mut().changed = true;
        true
    }
}

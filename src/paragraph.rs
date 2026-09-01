use crate::buffer::Pos;
use crate::editor::Editor;

impl Editor {
    fn is_para_break(&self, line: usize) -> bool {
        match self.buf().lines.get(line) {
            None => true,
            Some(l) => l.first().is_none_or(|&c| c == ' ' || c == '\t' || !c.is_alphanumeric()),
        }
    }

    pub(crate) fn next_paragraph(&mut self, n: i64) -> bool {
        if n < 0 {
            return self.prev_paragraph(-n);
        }
        for _ in 0..n {
            let mut ok = self.forw_char(1);
            while ok && !self.in_word() {
                ok = self.forw_char(1);
            }
            let mut line = self.dot().line + ok as usize;
            while line < self.buf().nlines() && !self.is_para_break(line) {
                line += 1;
            }
            self.buf_mut().dot = Pos::new(line, 0);
            ok = self.back_char(1);
            while ok && !self.in_word() {
                ok = self.back_char(1);
            }
            self.goto_eol();
        }
        true
    }

    pub(crate) fn prev_paragraph(&mut self, n: i64) -> bool {
        if n < 0 {
            return self.next_paragraph(-n);
        }
        for _ in 0..n {
            let mut ok = self.back_char(1);
            while ok && !self.in_word() {
                ok = self.back_char(1);
            }
            let mut line = self.dot().line;
            while line > 0 && !self.is_para_break(line) {
                line -= 1;
            }
            self.buf_mut().dot = Pos::new(line, 0);
            ok = true;
            while ok && !self.in_word() {
                ok = self.forw_char(1);
            }
        }
        true
    }

    pub(crate) fn goto_fence(&mut self) -> bool {
        let start = self.dot();
        let Some(open) = self.buf().char_at(start) else { return false };
        let (close, forward) = match open {
            '(' => (')', true),
            '[' => (']', true),
            '{' => ('}', true),
            ')' => ('(', false),
            ']' => ('[', false),
            '}' => ('{', false),
            _ => return false,
        };
        let mut depth = 0;
        let mut p = start;
        loop {
            let next = if forward { self.buf().next_pos(p) } else { self.buf().prev_pos(p) };
            let Some(q) = next else { return false };
            p = q;
            match self.buf().char_at(p) {
                Some(c) if c == open => depth += 1,
                Some(c) if c == close && depth == 0 => break,
                Some(c) if c == close => depth -= 1,
                _ => {}
            }
        }
        self.buf_mut().dot = p;
        true
    }
}

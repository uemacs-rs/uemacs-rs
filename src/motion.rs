use crate::buffer::Pos;
use crate::editor::Editor;

impl Editor {
    pub(crate) fn forw_char(&mut self, n: i64) -> bool {
        if n < 0 {
            return self.back_char(-n);
        }
        for _ in 0..n {
            match self.buf().next_pos(self.dot()) {
                Some(p) => self.buf_mut().dot = p,
                None => return false,
            }
        }
        true
    }

    pub(crate) fn back_char(&mut self, n: i64) -> bool {
        if n < 0 {
            return self.forw_char(-n);
        }
        for _ in 0..n {
            match self.buf().prev_pos(self.dot()) {
                Some(p) => self.buf_mut().dot = p,
                None => return false,
            }
        }
        true
    }

    pub(crate) fn goto_bol(&mut self) {
        self.buf_mut().dot.col = 0;
    }

    pub(crate) fn goto_eol(&mut self) {
        let d = self.dot();
        self.buf_mut().dot.col = self.buf().line_len(d.line);
    }

    pub fn screen_col(&self, p: Pos) -> usize {
        let line = self.buf().lines.get(p.line).map_or(&[][..], |l| &l[..p.col.min(l.len())]);
        line.iter().fold(0, |col, &c| col + self.char_width(c, col))
    }

    pub(crate) fn char_width(&self, c: char, col: usize) -> usize {
        match c {
            '\t' => self.tab_width - col % self.tab_width,
            c if (c as u32) < 0x20 || c == '\x7f' => 2,
            _ => 1,
        }
    }

    pub(crate) fn col_for_goal(&self, line: usize, goal: usize) -> usize {
        let Some(l) = self.buf().lines.get(line) else { return 0 };
        let mut col = 0;
        for (i, &c) in l.iter().enumerate() {
            col += self.char_width(c, col);
            if col > goal {
                return i;
            }
        }
        l.len()
    }

    pub(crate) fn forw_line(&mut self, n: i64) -> bool {
        if !self.last.vertical {
            self.goal = self.screen_col(self.dot());
        }
        self.this.vertical = true;
        let d = self.dot();
        let target = (d.line as i64 + n).clamp(0, self.buf().nlines() as i64) as usize;
        let col = self.col_for_goal(target, self.goal);
        self.buf_mut().dot = Pos::new(target, col);
        target as i64 == d.line as i64 + n
    }

    pub(crate) fn goto_bob(&mut self) {
        self.buf_mut().dot = Pos::default();
    }

    pub(crate) fn goto_eob(&mut self) {
        let end = self.buf().end();
        self.buf_mut().dot = end;
    }

    pub(crate) fn goto_line(&mut self, n: i64) -> bool {
        if n < 1 {
            return false;
        }
        self.set_dot(Pos::new(n as usize - 1, 0));
        true
    }

    pub(crate) fn in_word(&self) -> bool {
        self.buf().char_at(self.dot()).is_some_and(|c| c.is_alphanumeric())
    }

    pub(crate) fn next_word(&mut self, n: i64) -> bool {
        if n < 0 {
            return self.prev_word(-n);
        }
        for _ in 0..n {
            while self.in_word() {
                if !self.forw_char(1) {
                    return false;
                }
            }
            while !self.in_word() {
                if !self.forw_char(1) {
                    return false;
                }
            }
        }
        true
    }

    pub(crate) fn prev_word(&mut self, n: i64) -> bool {
        if n < 0 {
            return self.next_word(-n);
        }
        if !self.back_char(1) {
            return false;
        }
        for _ in 0..n {
            while !self.in_word() {
                if !self.back_char(1) {
                    return false;
                }
            }
            while self.in_word() {
                if !self.back_char(1) {
                    return self.dot() == Pos::default();
                }
            }
        }
        self.forw_char(1)
    }

    pub(crate) fn next_page(&mut self, f: bool, n: i64) -> bool {
        if f && n < 0 {
            return self.prev_page(f, -n);
        }
        let h = self.window_rows();
        let lines = if f { n as usize * h } else { (h / 3 * 2).max(1) };
        let top = (self.buf().top + lines).min(self.buf().nlines());
        self.buf_mut().top = top;
        self.buf_mut().dot = Pos::new(top, 0);
        true
    }

    pub(crate) fn prev_page(&mut self, f: bool, n: i64) -> bool {
        if f && n < 0 {
            return self.next_page(f, -n);
        }
        let h = self.window_rows();
        let lines = if f { n as usize * h } else { (h / 3 * 2).max(1) };
        let top = self.buf().top;
        let new_top = top.saturating_sub(lines);
        self.buf_mut().top = new_top;
        self.buf_mut().dot = Pos::new(new_top, 0);
        top != 0
    }
}

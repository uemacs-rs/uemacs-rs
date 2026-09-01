use crate::buffer::Pos;
use crate::editor::Editor;

pub const PROGRAM_NAME_LONG: &str = "uEmacs/rs";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub rows: Vec<String>,
    pub modeline: usize,
    pub cursor: (usize, usize),
}

impl Editor {
    pub fn render(&mut self) -> Screen {
        let h = self.window_rows();
        let cols = self.cols.max(2);
        let dot = self.dot();
        let top = self.reframe();

        let mut rows = Vec::with_capacity(self.rows);
        let mut cursor = (0, 0);
        for r in 0..h {
            let line = top + r;
            let shift = if line == dot.line { self.hscroll(dot, cols) } else { 0 };
            if line == dot.line {
                let col = self.screen_col(dot) - shift + (shift > 0) as usize;
                cursor = (r, col.min(cols - 1));
            }
            rows.push(self.render_line(line, shift, cols));
        }
        rows.push(self.modeline(cols));
        let modeline = rows.len() - 1;

        let msg = match &self.prompt {
            Some(p) => p.display(),
            None => self.message.clone(),
        };
        let msg: String = msg.chars().take(cols).collect();
        if self.prompt.is_some() {
            cursor = (modeline + 1, msg.chars().count().min(cols - 1));
        }
        rows.push(msg);
        Screen { rows, modeline, cursor }
    }

    pub fn reframe(&mut self) -> usize {
        let (h, dot, top) = (self.window_rows(), self.dot(), self.buf().top);
        if dot.line < top || dot.line >= top + h {
            self.buf_mut().top = dot.line.saturating_sub(h / 2);
        }
        self.buf().top
    }

    pub fn scroll(&mut self, n: i64) {
        let h = self.window_rows();
        let max_top = self.buf().nlines().saturating_sub(1) as i64;
        let top = (self.buf().top as i64 + n).clamp(0, max_top.max(0)) as usize;
        self.buf_mut().top = top;
        let d = self.dot();
        if d.line < top {
            self.set_dot(Pos::new(top, 0));
        } else if d.line >= top + h {
            self.set_dot(Pos::new(top + h - 1, 0));
        }
    }

    pub fn display_line(&self, line: usize) -> String {
        self.render_line(line, 0, usize::MAX)
    }

    pub fn pos_at(&self, line: usize, screen_col: usize) -> Pos {
        if line >= self.buf().nlines() {
            return self.buf().end();
        }
        Pos::new(line, self.col_for_goal(line, screen_col))
    }

    fn hscroll(&self, dot: Pos, cols: usize) -> usize {
        let col = self.screen_col(dot);
        if col < cols - 1 {
            return 0;
        }
        let page = (cols / 2).max(1);
        (col - (cols - 1)) / page * page + page
    }

    fn render_line(&self, line: usize, shift: usize, cols: usize) -> String {
        let Some(chars) = self.buf().lines.get(line) else { return String::new() };
        let mut cells = Vec::new();
        for &c in chars {
            let col = cells.len();
            match c {
                '\t' => cells.extend(std::iter::repeat_n(' ', self.char_width(c, col))),
                c if (c as u32) < 0x20 || c == '\x7f' => {
                    cells.push('^');
                    cells.push(char::from_u32(c as u32 ^ 0x40).unwrap());
                }
                c => cells.push(c),
            }
        }
        let mut visible: Vec<char> = cells.iter().skip(shift).copied().collect();
        if shift > 0 {
            visible.insert(0, '$');
        }
        if visible.len() > cols {
            visible.truncate(cols - 1);
            visible.push('$');
        }
        visible.into_iter().collect()
    }

    fn modeline(&self, cols: usize) -> String {
        let b = self.buf();
        let lchar = '-';
        let mut s = String::new();
        s.push(lchar);
        s.push(if b.changed { '*' } else { lchar });
        s.push_str(&format!(" {PROGRAM_NAME_LONG} {VERSION}: {} () ", b.name));
        if let Some(f) = &b.filename {
            let f = f.display().to_string();
            if f != b.name {
                s.push_str(&f);
                s.push(' ');
            }
        }
        let mut chars: Vec<char> = s.chars().take(cols).collect();
        chars.resize(cols, lchar);

        let h = self.window_rows();
        let n = b.nlines();
        let shows_top = b.top == 0;
        let shows_bot = b.top + h > n;
        let pos = match (shows_top, shows_bot) {
            (true, true) if n == 0 => " Emp ".to_string(),
            (true, true) => " All ".to_string(),
            (true, false) => " Top ".to_string(),
            (false, true) => " Bot ".to_string(),
            (false, false) => format!(" {:2}% ", (100 * b.top / n).min(99)),
        };
        let at = cols.saturating_sub(7);
        for (i, c) in pos.chars().chain([lchar, lchar]).enumerate() {
            if let Some(cell) = chars.get_mut(at + i) {
                *cell = c;
            }
        }
        chars.into_iter().collect()
    }
}

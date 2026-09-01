use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pos {
    pub line: usize,
    pub col: usize,
}

impl Pos {
    pub fn new(line: usize, col: usize) -> Pos {
        Pos { line, col }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Buffer {
    pub name: String,
    pub filename: Option<PathBuf>,
    pub lines: Vec<Vec<char>>,
    pub dot: Pos,
    pub mark: Option<Pos>,
    pub changed: bool,
    pub top: usize,
}

impl Buffer {
    pub fn new(name: &str) -> Buffer {
        Buffer { name: name.to_string(), ..Default::default() }
    }

    pub fn from_text(name: &str, text: &str) -> Buffer {
        let mut b = Buffer::new(name);
        b.set_text(text);
        b
    }

    pub fn set_text(&mut self, text: &str) {
        self.lines = split_lines(text);
        self.dot = Pos::default();
        self.mark = None;
        self.top = 0;
    }

    pub fn text(&self) -> String {
        let mut s = String::new();
        for l in &self.lines {
            s.extend(l.iter());
            s.push('\n');
        }
        s
    }

    pub fn read_file(&mut self, path: &Path) -> io::Result<bool> {
        self.filename = Some(path.to_path_buf());
        self.changed = false;
        match fs::read(path) {
            Ok(bytes) => {
                self.set_text(&String::from_utf8_lossy(&bytes));
                Ok(true)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                self.set_text("");
                Ok(false)
            }
            Err(e) => Err(e),
        }
    }

    pub fn write_file(&mut self, path: &Path) -> io::Result<usize> {
        fs::write(path, self.text())?;
        self.changed = false;
        Ok(self.lines.len())
    }

    pub fn nlines(&self) -> usize {
        self.lines.len()
    }

    pub fn line_len(&self, line: usize) -> usize {
        self.lines.get(line).map_or(0, |l| l.len())
    }

    pub fn char_at(&self, p: Pos) -> Option<char> {
        self.lines.get(p.line).and_then(|l| l.get(p.col).copied())
    }

    pub fn is_eob(&self, p: Pos) -> bool {
        p.line >= self.lines.len()
    }

    pub fn end(&self) -> Pos {
        Pos::new(self.lines.len(), 0)
    }

    pub fn next_pos(&self, p: Pos) -> Option<Pos> {
        if self.is_eob(p) {
            None
        } else if p.col < self.line_len(p.line) {
            Some(Pos::new(p.line, p.col + 1))
        } else {
            Some(Pos::new(p.line + 1, 0))
        }
    }

    pub fn prev_pos(&self, p: Pos) -> Option<Pos> {
        if p.col > 0 {
            Some(Pos::new(p.line, p.col - 1))
        } else if p.line > 0 {
            Some(Pos::new(p.line - 1, self.line_len(p.line - 1)))
        } else {
            None
        }
    }

    pub fn char_or_nl(&self, p: Pos) -> Option<char> {
        if self.is_eob(p) {
            None
        } else {
            Some(self.char_at(p).unwrap_or('\n'))
        }
    }

    pub fn insert(&mut self, p: Pos, text: &str) -> Pos {
        let mut p = p;
        for (i, piece) in text.split('\n').enumerate() {
            if i > 0 {
                p = self.split_line(p);
            }
            if !piece.is_empty() {
                if self.is_eob(p) {
                    self.lines.push(Vec::new());
                    p = Pos::new(self.lines.len() - 1, 0);
                }
                let line = &mut self.lines[p.line];
                let chars: Vec<char> = piece.chars().collect();
                let n = chars.len();
                line.splice(p.col..p.col, chars);
                p.col += n;
            }
        }
        self.changed = true;
        p
    }

    fn split_line(&mut self, p: Pos) -> Pos {
        if self.is_eob(p) {
            self.lines.push(Vec::new());
            return self.end();
        }
        let tail = self.lines[p.line].split_off(p.col);
        self.lines.insert(p.line + 1, tail);
        Pos::new(p.line + 1, 0)
    }

    pub fn get_text(&self, a: Pos, b: Pos) -> String {
        let (s, e) = if a <= b { (a, b) } else { (b, a) };
        let mut out = String::new();
        let mut p = s;
        while p < e {
            match self.char_or_nl(p) {
                Some(c) => out.push(c),
                None => break,
            }
            p = self.next_pos(p).unwrap();
        }
        out
    }

    pub fn delete(&mut self, a: Pos, b: Pos) -> String {
        let (s, e) = if a <= b { (a, b) } else { (b, a) };
        let e = if self.is_eob(e) { self.end() } else { e };
        if s >= e {
            return String::new();
        }
        let text = self.get_text(s, e);
        let prefix: Vec<char> = self.lines[s.line][..s.col].to_vec();
        if self.is_eob(e) {
            self.lines.truncate(s.line);
            if !prefix.is_empty() {
                self.lines.push(prefix);
            }
        } else {
            let mut joined = prefix;
            joined.extend_from_slice(&self.lines[e.line][e.col..]);
            self.lines.splice(s.line..=e.line, [joined]);
        }
        self.changed = true;
        text
    }

    pub fn clamp(&self, p: Pos) -> Pos {
        if self.is_eob(p) {
            self.end()
        } else {
            Pos::new(p.line, p.col.min(self.line_len(p.line)))
        }
    }
}

fn split_lines(text: &str) -> Vec<Vec<char>> {
    if text.is_empty() {
        return Vec::new();
    }
    let body = text.strip_suffix('\n').unwrap_or(text);
    body.split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).chars().collect())
        .collect()
}

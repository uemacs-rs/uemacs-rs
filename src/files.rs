use std::path::{Path, PathBuf};

use crate::buffer::{Buffer, Pos};
use crate::editor::Editor;
use crate::lock::Lock;
use crate::prompt::YesNo;

fn plural(n: usize, what: &str) -> String {
    if n == 1 { format!("1 {what}") } else { format!("{n} {what}s") }
}

impl Editor {
    fn make_buffer_name(&self, path: &Path) -> String {
        let base = path.file_name().map_or("main".into(), |s| s.to_string_lossy().into_owned());
        let mut name = base.clone();
        let mut i = 0;
        while self.find_buffer(&name).is_some() {
            i += 1;
            name = format!("{base}{i}");
        }
        name
    }

    pub fn find_file(&mut self, path: &str) {
        let p = PathBuf::from(path);
        if let Some(i) = self.buffers.iter().position(|b| b.filename.as_deref() == Some(&p)) {
            self.cur = i;
            return self.msg("(Old buffer)");
        }
        if self.locks.check(&p) == Lock::Busy {
            return self.ask_yesno("File in use, override", YesNo::InUseFind(path.into()));
        }
        self.open_buffer(path, true);
    }

    pub(crate) fn open_buffer(&mut self, path: &str, read: bool) {
        let pristine = self.buffers.len() == 1 && !self.buf().changed && self.buf().filename.is_none() && self.buf().lines.is_empty();
        if pristine {
            self.buffers.clear();
        }
        let name = self.make_buffer_name(Path::new(path));
        self.buffers.push(Buffer::new(&name));
        self.cur = self.buffers.len() - 1;
        if read {
            self.read_file_now(path);
        }
    }

    pub(crate) fn read_file(&mut self, path: &str) {
        if self.locks.check(Path::new(path)) == Lock::Busy {
            return self.ask_yesno("File in use, override", YesNo::InUseRead(path.into()));
        }
        self.read_file_unlocked(path);
    }

    pub(crate) fn read_file_unlocked(&mut self, path: &str) {
        if self.buf().changed {
            return self.ask_yesno("Discard changes", YesNo::ReadFile(path.into()));
        }
        self.read_file_now(path);
    }

    pub(crate) fn read_file_now(&mut self, path: &str) {
        match self.buf_mut().read_file(Path::new(path)) {
            Ok(true) => {
                let n = self.buf().nlines();
                self.msg(format!("(Read {})", plural(n, "line")));
            }
            Ok(false) => self.msg("(New file)"),
            Err(e) => self.msg(format!("Cannot open {path}: {e}")),
        }
    }

    pub(crate) fn insert_file(&mut self, path: &str) {
        self.buf_mut().changed = true;
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return self.msg("(No such file)"),
            Err(e) => return self.msg(format!("Cannot open {path}: {e}")),
        };
        let new = Buffer::from_text("", &String::from_utf8_lossy(&bytes)).lines;
        let n = new.len();
        let at = self.dot().line.min(self.buf().nlines());
        let b = self.buf_mut();
        b.lines.splice(at..at, new);
        b.mark = Some(Pos::new(at, 0));
        b.dot = Pos::new(at + n, 0);
        self.msg(format!("(Inserted {n} line{})", if n > 1 { "s" } else { "" }));
    }

    pub(crate) fn save_file(&mut self) -> bool {
        if !self.buf().changed {
            return true;
        }
        match self.buf().filename.clone() {
            Some(path) => self.write_to(&path),
            None => {
                self.msg("No file name");
                false
            }
        }
    }

    pub(crate) fn write_file(&mut self, path: &str) {
        let path = PathBuf::from(path);
        self.buf_mut().filename = Some(path.clone());
        self.write_to(&path);
    }

    fn write_to(&mut self, path: &Path) -> bool {
        match self.buf_mut().write_file(path) {
            Ok(n) => {
                self.msg(format!("(Wrote {})", plural(n, "line")));
                true
            }
            Err(e) => {
                self.msg(format!("Cannot write {}: {e}", path.display()));
                false
            }
        }
    }

    pub(crate) fn select_buffer(&mut self, name: &str) {
        self.cur = match self.find_buffer(name) {
            Some(i) => i,
            None => {
                self.buffers.push(Buffer::new(name));
                self.buffers.len() - 1
            }
        };
    }

    pub(crate) fn next_buffer(&mut self, n: i64) {
        let len = self.buffers.len() as i64;
        self.cur = (self.cur as i64 + n).rem_euclid(len) as usize;
    }

    pub(crate) fn kill_buffer(&mut self, name: &str) {
        let Some(i) = self.find_buffer(name) else { return };
        if i == self.cur {
            return self.msg("Buffer is being displayed");
        }
        if self.buffers[i].changed {
            return self.ask_yesno("Discard changes", YesNo::KillBuffer(i));
        }
        self.kill_buffer_now(i);
    }

    pub(crate) fn kill_buffer_now(&mut self, i: usize) {
        self.buffers.remove(i);
        if self.cur > i {
            self.cur -= 1;
        }
    }

    pub(crate) fn name_buffer(&mut self, name: &str) {
        if self.find_buffer(name).is_some() {
            return self.msg("That name's been used.");
        }
        self.buf_mut().name = name.into();
    }

    pub(crate) fn exit(&mut self) {
        if self.buffers.iter().any(|b| b.changed) {
            return self.ask_yesno("Modified buffers exist. Leave anyway", YesNo::Exit);
        }
        self.quit = true;
    }

    pub(crate) fn quick_exit(&mut self) {
        let here = self.cur;
        for i in 0..self.buffers.len() {
            if self.buffers[i].changed {
                self.cur = i;
                if !self.save_file() {
                    return;
                }
            }
        }
        self.cur = here;
        self.quit = true;
    }

    pub fn execute_file(&mut self, path: &Path) -> bool {
        self.msg(format!("[{}: startup files not implemented yet]", path.display()));
        false
    }

    pub(crate) fn buffer_position(&mut self) {
        let b = self.buf();
        let d = b.dot;
        let total: usize = b.lines.iter().map(|l| l.len() + 1).sum();
        let before: usize = b.lines[..d.line.min(b.nlines())].iter().map(|l| l.len() + 1).sum::<usize>() + d.col;
        let c = b.char_or_nl(d).map_or(0, |c| c as u32);
        let ratio = (100 * before).checked_div(total).unwrap_or(0);
        let (col, ecol) = (self.screen_col(d), self.screen_col(crate::buffer::Pos::new(d.line, usize::MAX)));
        self.msg(format!(
            "Line {}/{} Col {}/{} Char {}/{} ({}%) char = 0x{:x}",
            d.line + 1, b.nlines() + 1, col, ecol, before, total, ratio, c
        ));
    }

    pub(crate) fn count_words(&mut self) -> bool {
        let Some((s, e)) = self.region() else { return false };
        let text = self.buf().get_text(s, e);
        let words = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).count();
        let chars = text.chars().count();
        let lines = text.matches('\n').count() + 1;
        let avg = (chars * 100).checked_div(words).unwrap_or(0);
        self.msg(format!("Words {} Chars {} Lines {} Avg chars/word {}.{:02}", words, chars, lines, avg / 100, avg % 100));
        true
    }
}

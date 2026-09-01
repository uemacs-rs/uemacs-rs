use crate::buffer::Pos;
use crate::editor::Editor;

impl Editor {
    pub(crate) fn case_word(&mut self, n: i64, how: Case) -> bool {
        for _ in 0..n.max(0) {
            while !self.in_word() {
                if !self.forw_char(1) {
                    return false;
                }
            }
            let mut first = true;
            while self.in_word() {
                let d = self.dot();
                let upper = how == Case::Upper || (how == Case::Capitalize && first);
                self.set_char_case(d, upper);
                first = false;
                self.forw_char(1);
            }
        }
        true
    }

    pub(crate) fn case_region(&mut self, upper: bool) -> bool {
        let Some((s, e)) = self.region() else { return false };
        let mut p = s;
        while p < e {
            self.set_char_case(p, upper);
            p = self.buf().next_pos(p).unwrap();
        }
        true
    }

    fn set_char_case(&mut self, p: Pos, upper: bool) {
        let b = self.buf_mut();
        if let Some(c) = b.lines.get_mut(p.line).and_then(|l| l.get_mut(p.col)) {
            let new = if upper { c.to_uppercase().next() } else { c.to_lowercase().next() };
            if let Some(new) = new.filter(|n| n != c) {
                *c = new;
                b.changed = true;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Case {
    Upper,
    Lower,
    Capitalize,
}

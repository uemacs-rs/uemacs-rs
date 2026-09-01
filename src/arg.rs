use crate::editor::Editor;
use crate::keys::{self, Key, CONTROL, META};

pub const REPEAT: Key = CONTROL | 'U' as Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arg {
    Meta { n: i32, minus: bool },
    Repeat { n: i32, mflag: i8 },
}

impl Arg {
    pub fn value(self) -> i64 {
        match self {
            Arg::Meta { n, minus } => (if minus { n.wrapping_neg() } else { n }) as i64,
            Arg::Repeat { n, mflag: -1 } => -(if n == 0 { 1 } else { n } as i64),
            Arg::Repeat { n, .. } => n as i64,
        }
    }

    fn message(self) -> String {
        match self {
            Arg::Meta { n: 0, minus: true } => "Arg:".into(),
            Arg::Meta { n, minus } => format!("Arg: {}", if minus { n.wrapping_neg() } else { n }),
            Arg::Repeat { n, mflag } if mflag >= 0 => format!("Arg: {n}"),
            Arg::Repeat { n: 0, .. } => "Arg: -1".into(),
            Arg::Repeat { n, .. } => format!("Arg: {}", n.wrapping_neg()),
        }
    }
}

fn digit(k: Key) -> Option<i32> {
    keys::to_char(k).and_then(|c| c.to_digit(10)).map(|d| d as i32)
}

impl Editor {
    pub(crate) fn collect_arg(&mut self, k: Key) -> bool {
        let dash = k == '-' as Key;
        let next = match self.arg {
            None => {
                let base = k & !META;
                if k & META != 0 && (digit(base).is_some() || base == '-' as Key) {
                    self.arg = Some(Arg::Meta { n: 0, minus: false });
                    return self.collect_arg(base);
                }
                if k != REPEAT {
                    return false;
                }
                Arg::Repeat { n: 4, mflag: 0 }
            }
            Some(Arg::Meta { n, minus }) => match digit(k) {
                Some(d) => Arg::Meta { n: n.wrapping_mul(10).wrapping_add(d), minus },
                None if dash && !minus && n == 0 => Arg::Meta { n, minus: true },
                None if k == REPEAT => Arg::Repeat { n: 4, mflag: 0 },
                None => return false,
            },
            Some(Arg::Repeat { n, mflag }) => {
                if k == REPEAT {
                    Arg::Repeat { n: n.wrapping_mul(4), mflag }
                } else if dash {
                    if mflag != 0 {
                        return false;
                    }
                    Arg::Repeat { n: 0, mflag: -1 }
                } else if let Some(d) = digit(k) {
                    let (n, mflag) = if mflag == 0 { (0, 1) } else { (n, mflag) };
                    Arg::Repeat { n: n.wrapping_mul(10).wrapping_add(d), mflag }
                } else {
                    return false;
                }
            }
        };
        self.arg = Some(next);
        self.msg(next.message());
        true
    }

    pub(crate) fn take_arg(&mut self) -> (bool, i64) {
        self.arg.take().map_or((false, 1), |a| (true, a.value()))
    }
}

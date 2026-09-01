use std::fs::{File, TryLockError};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    Ours,
    Busy,
}

#[derive(Default, Debug)]
pub struct Locks {
    held: Vec<(u64, u64, File)>,
}

impl Locks {
    pub fn check(&mut self, path: &Path) -> Lock {
        let Ok(file) = File::open(path) else { return Lock::Ours };
        let Ok(meta) = file.metadata() else { return Lock::Ours };
        let key = (meta.dev(), meta.ino());
        if self.held.iter().any(|(d, i, _)| (*d, *i) == key) {
            return Lock::Ours;
        }
        match file.try_lock() {
            Ok(()) => {
                self.held.push((key.0, key.1, file));
                Lock::Ours
            }
            Err(TryLockError::WouldBlock) => Lock::Busy,
            Err(TryLockError::Error(_)) => Lock::Ours,
        }
    }

    pub fn len(&self) -> usize {
        self.held.len()
    }

    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }
}

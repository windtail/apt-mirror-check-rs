use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct BadAction {
    delete: bool,
    had_error: AtomicBool,
}

impl BadAction {
    pub fn new(delete: bool) -> Self {
        Self {
            delete,
            had_error: AtomicBool::new(false),
        }
    }

    pub fn on_error(&self) {
        self.had_error.store(true, Ordering::Relaxed);
    }

    pub fn has_errors(&self) -> bool {
        self.had_error.load(Ordering::Relaxed)
    }

    /// print the error message (may delete the file first)
    pub fn on_bad_file(&self, path: &Path) {
        self.on_error();
        if self.delete {
            match std::fs::remove_file(path) {
                Ok(_) => {
                    println!("[DELETED] {}", path.display());
                }
                Err(_) => {
                    println!("[BAD] {}", path.display());
                    log::error!(path:?; "Failed to delete file");
                }
            }
        } else {
            println!("[BAD] {}", path.display())
        }
    }
}

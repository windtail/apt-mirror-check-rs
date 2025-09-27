use crate::repository::check_repository;
use std::path::Path;

pub fn check_site(site_dir: &Path, delete: bool) {
    match site_dir.read_dir() {
        Ok(reader) => {
            for entry in reader {
                if let Ok(entry) = entry
                    && let Ok(file_type) = entry.file_type()
                {
                    if file_type.is_symlink() {
                        // debian: stable -> buster
                        continue;
                    }
                    if file_type.is_dir() {
                        check_repository(&entry.path(), delete);
                    }
                }
            }
        }
        Err(e) => {
            println!("[ERROR] while reading {}: {}", site_dir.display(), e)
        }
    }
}

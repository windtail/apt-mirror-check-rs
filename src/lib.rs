use crate::site::check_site;
use regex::Regex;
use std::env::current_dir;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

mod file_attr;
mod packages;
mod release;
mod repository;
mod site;

/// check mirror
///
/// # Arguments
///
/// * `base_dir`: base directory of apt-mirror where mirror/skel/var lives
pub fn check_mirror<P>(base_dir: P, delete: bool)
where
    P: AsRef<Path>,
{
    let base_dir = base_dir.as_ref();
    let mirror_dir = base_dir.join("mirror");

    match mirror_dir.read_dir() {
        Ok(reader) => {
            for entry in reader {
                if let Ok(entry) = entry
                    && let Ok(file_type) = entry.file_type()
                {
                    if file_type.is_dir() {
                        check_site(&entry.path(), delete);
                    }
                }
            }
        }
        Err(e) => {
            println!("[ERROR] while reading {}: {}", mirror_dir.display(), e)
        }
    }
}

fn find_base_dir_in_apt_mirror_config() -> Option<PathBuf> {
    if let Ok(file) = File::open("/etc/apt/mirror.list") {
        let re = Regex::new(r"set\s+base_path\s+([\w/-]+)").unwrap();

        let reader = BufReader::new(file);

        for line_result in reader.lines() {
            if let Ok(line) = line_result {
                if let Some(m) = re.captures(&line) {
                    return Some(PathBuf::from(m.get(1).unwrap().as_str()));
                }
            }
        }
    }

    None
}

/// user specified -> /etc/apt/mirror.list -> current dir
fn guess_base_dir(base_dir: Option<PathBuf>) -> PathBuf {
    if let Some(base_dir) = base_dir {
        base_dir
    } else if let Some(base_dir) = find_base_dir_in_apt_mirror_config() {
        base_dir
    } else {
        current_dir().unwrap() // ignore rare case
    }
}

pub fn check_mirror_guessed(base_dir: Option<PathBuf>, delete: bool) {
    check_mirror(guess_base_dir(base_dir), delete);
}

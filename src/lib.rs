use crate::bad_action::BadAction;
use crate::distribution::{check_distribution};
use regex::Regex;
use std::env::current_dir;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

mod bad_action;
mod distribution;
mod file_attr;
mod packages;
mod release;

pub mod log_config;

pub fn check_repository(repository_dir: &Path, delete: bool) -> bool {
    log::info!(repository_dir:?, delete; "start checking repository");

    let bad_action = BadAction::new(delete);

    let dists_dir = repository_dir.join("dists");
    if dists_dir.is_dir() {
        // normal repo
        let mut checked = 0usize;
        match dists_dir.read_dir() {
            Ok(reader) => {
                for entry in reader {
                    let entry = match entry {
                        Ok(entry) => entry,
                        Err(err) => {
                            log::error!(dists_dir:?, err:err; "failed to read dists entry");
                            bad_action.on_error();
                            continue;
                        }
                    };
                    let file_type = match entry.file_type() {
                        Ok(file_type) => file_type,
                        Err(err) => {
                            log::error!(path:?=entry.path(), err:err; "failed to read dists entry type");
                            bad_action.on_error();
                            continue;
                        }
                    };
                    if file_type.is_dir() && !file_type.is_symlink() {
                        checked += 1;
                        check_distribution(repository_dir, &entry.path(), &bad_action);
                    } else if file_type.is_symlink() && entry.path().is_dir() {
                        log::error!(path:?=entry.path(); "symlinked distribution directories are not supported");
                        bad_action.on_error();
                    }
                }
            }
            Err(err) => {
                log::error!(dists_dir:?, err:err; "failed to read dists directory");
                bad_action.on_error();
            }
        }
        if checked == 0 {
            log::error!(dists_dir:?; "no distribution directories found");
            bad_action.on_error();
        }
    } else {
        // flat repo, layout files like a distribution
        check_distribution(repository_dir, repository_dir, &bad_action);
    }

    !bad_action.has_errors()
}

fn check_site(site_dir: &Path, delete: bool) -> bool {
    log::info!(site_dir:?, delete; "start checking site");

    // subdirectories of site may not be a repository
    // for example https://mirrors.tsinghua.edu.cn/raspbian/raspbian/
    //
    // NOTE: flat repository is not supported, please use check_repository directly

    let mut ok = true;
    let mut found = 0usize;
    for entry in WalkDir::new(site_dir).follow_links(true) {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                log::error!(site_dir:?, err:err; "failed to walk site directory");
                ok = false;
                continue;
            }
        };
        if entry.file_type().is_dir() && entry.file_name().to_str() == Some("dists")
            && let Some(parent) = entry.path().parent()
        {
            found += 1;
            ok &= check_repository(parent, delete);
        }
    }
    if found == 0 {
        log::error!(site_dir:?; "no repository found in site");
        ok = false;
    }
    ok
}

/// check mirror
///
/// # Arguments
///
/// * `base_dir`: base directory of apt-mirror where mirror/skel/var lives
pub fn check_mirror<P>(base_dir: P, delete: bool) -> bool
where
    P: AsRef<Path>,
{
    let base_dir = base_dir.as_ref();
    let mirror_dir = base_dir.join("mirror");

    log::info!(base_dir:?, delete; "start checking mirror");

    match mirror_dir.read_dir() {
        Ok(reader) => {
            let mut ok = true;
            let mut site_count = 0usize;
            for entry in reader {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(err) => {
                        log::error!(mirror_dir:?, err:err; "failed to read mirror entry");
                        ok = false;
                        continue;
                    }
                };
                let file_type = match entry.file_type() {
                    Ok(file_type) => file_type,
                    Err(err) => {
                        log::error!(path:?=entry.path(), err:err; "failed to read mirror entry type");
                        ok = false;
                        continue;
                    }
                };
                if file_type.is_dir() {
                    site_count += 1;
                    ok &= check_site(&entry.path(), delete);
                }
            }
            if site_count == 0 {
                log::error!(mirror_dir:?; "no site directories found");
                ok = false;
            }
            ok
        }
        Err(e) => {
            log::error!(mirror_dir:?, e:err; "mirror directory error, maybe wrong base_dir specified");
            false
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
        log::info!(base_dir:?; "use user specified base_dir");
        base_dir
    } else if let Some(base_dir) = find_base_dir_in_apt_mirror_config() {
        log::info!(base_dir:?; "use base_dir from /etc/apt/mirror.list");
        base_dir
    } else {
        let base_dir = current_dir().unwrap(); // ignore rare case
        log::info!(base_dir:?; "use current directory as base_dir");
        base_dir
    }
}

pub fn check_mirror_guessed(base_dir: Option<PathBuf>, delete: bool) -> bool {
    check_mirror(guess_base_dir(base_dir), delete)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn make_repo(release_entries: &str) -> tempfile::TempDir {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path().join("pool")).unwrap();
        let dist = dir.path().join("dists").join("stable");
        fs::create_dir_all(&dist).unwrap();
        fs::write(
            dist.join("Release"),
            format!("Origin: Test\nMD5Sum:\n{release_entries}"),
        )
        .unwrap();
        dir
    }

    #[test]
    fn test_check_repository_passes_for_valid_repo() {
        let repo = make_repo("");
        assert!(check_repository(repo.path(), false));
    }

    #[test]
    fn test_check_repository_passes_without_pool_dir() {
        let dir = tempdir().unwrap();
        let dist = dir.path().join("dists").join("stable");
        fs::create_dir_all(&dist).unwrap();
        fs::write(dist.join("Release"), "Origin: Test\nMD5Sum:\n").unwrap();
        assert!(check_repository(dir.path(), false));
    }

    #[test]
    fn test_check_repository_fails_when_release_missing() {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path().join("pool")).unwrap();
        fs::create_dir_all(dir.path().join("dists").join("stable")).unwrap();
        assert!(!check_repository(dir.path(), false));
    }

    #[test]
    fn test_check_repository_fails_when_file_hash_mismatch() {
        let repo = make_repo(" 00000000000000000000000000000000 3 foo\n");
        fs::write(
            repo.path().join("dists").join("stable").join("foo"),
            "abc",
        )
        .unwrap();
        assert!(!check_repository(repo.path(), false));
    }

    #[test]
    fn test_check_repository_fails_when_dists_is_empty() {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path().join("pool")).unwrap();
        fs::create_dir_all(dir.path().join("dists")).unwrap();
        assert!(!check_repository(dir.path(), false));
    }

    #[test]
    fn test_check_repository_fails_when_packages_bz2_unsupported() {
        let repo = make_repo("");
        let dist = repo.path().join("dists").join("stable");
        let packages_dir = dist.join("main").join("binary-amd64");
        fs::create_dir_all(&packages_dir).unwrap();
        let packages = packages_dir.join("Packages.bz2");
        fs::write(&packages, b"data").unwrap();
        let hash = hex::encode(md5::compute(b"data").0);
        fs::write(
            dist.join("Release"),
            format!("MD5Sum:\n {hash} 4 main/binary-amd64/Packages.bz2\n"),
        )
        .unwrap();
        assert!(!check_repository(repo.path(), false));
    }

    #[test]
    fn test_check_repository_fails_when_distribution_is_symlink() {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path().join("pool")).unwrap();
        fs::create_dir_all(dir.path().join("dists")).unwrap();
        let external = make_repo("");
        std::os::unix::fs::symlink(
            external.path().join("dists").join("stable"),
            dir.path().join("dists").join("stable"),
        )
        .unwrap();
        assert!(!check_repository(dir.path(), false));
    }

    #[test]
    fn test_check_repository_fails_when_release_meta_file_missing() {
        let repo = make_repo(" 00000000000000000000000000000000 3 foo\n");
        assert!(!check_repository(repo.path(), false));
    }

    #[test]
    fn test_check_repository_deletes_unparsable_release_when_delete() {
        let repo = make_repo("");
        let release = repo.path().join("dists").join("stable").join("Release");
        fs::write(&release, [0xff, 0xfe]).unwrap();
        assert!(!check_repository(repo.path(), true));
        assert!(!release.exists());
    }

    #[test]
    fn test_check_repository_deletes_unparsable_packages_when_delete() {
        let repo = make_repo("");
        let dist = repo.path().join("dists").join("stable");
        let packages_dir = dist.join("main").join("binary-amd64");
        fs::create_dir_all(&packages_dir).unwrap();
        let packages = packages_dir.join("Packages");
        let content = [0xffu8, 0xfe];
        fs::write(&packages, content).unwrap();
        let hash = hex::encode(md5::compute(content).0);
        fs::write(
            dist.join("Release"),
            format!("MD5Sum:\n {hash} 2 main/binary-amd64/Packages\n"),
        )
        .unwrap();
        assert!(!check_repository(repo.path(), true));
        assert!(!packages.exists());
    }

    #[test]
    fn test_check_site_fails_when_no_repository_found() {
        let dir = tempdir().unwrap();
        assert!(!check_site(dir.path(), false));
    }

    #[test]
    fn test_check_site_follows_dists_symlink() {
        let site = tempdir().unwrap();
        let repo = site.path().join("ubuntu");
        fs::create_dir_all(repo.join("pool")).unwrap();
        let external = make_repo("");
        std::os::unix::fs::symlink(
            external.path().join("dists"),
            repo.join("dists"),
        )
        .unwrap();
        assert!(check_site(site.path(), false));
    }

    #[test]
    fn test_check_mirror_fails_when_no_sites() {
        let base = tempdir().unwrap();
        fs::create_dir_all(base.path().join("mirror")).unwrap();
        assert!(!check_mirror(base.path(), false));
    }
}

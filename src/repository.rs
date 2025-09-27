use crate::packages::PackageError;
use crate::{file_attr, packages, release};
use rayon::prelude::*;
use std::collections::HashMap;
use std::iter::zip;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("Failed to parse Release file: {0}")]
    Release(#[from] release::ReleaseError),

    #[error("Failed to parse Packages file: {0}")]
    Package(#[from] packages::PackageError),

    #[error("Missing Release and InRelease for repository {0}")]
    MissingRelease(PathBuf),
}

/// Packages and sub Release files' attrs is store in top-level Release files
fn get_repository_meta_attrs(
    path: &Path,
) -> Result<Vec<file_attr::RelativeFileAttr>, RepositoryError> {
    let release_path = path.join("Release");
    if release_path.exists() {
        return Ok(release::parse_release_file(release_path)?);
    } else {
        let inrelease_path = path.join("InRelease");
        if inrelease_path.exists() {
            return Ok(release::parse_inrelease_file(inrelease_path)?);
        }
    }

    Err(RepositoryError::MissingRelease(path.to_path_buf()))
}

struct BadProcessor {
    delete: bool,
}

impl BadProcessor {
    fn exec(&self, path: &Path) {
        if self.delete {
            match std::fs::remove_file(path) {
                Ok(_) => {
                    println!("[DELETED] {}", path.display());
                }
                Err(_) => {
                    println!("[ERROR] while deleting {}", path.display())
                }
            }
        } else {
            println!("[BAD] {}", path.display())
        }
    }
}

#[derive(Default)]
struct Packages {
    none: Option<PathBuf>,
    gz: Option<PathBuf>,
    xz: Option<PathBuf>,
}

impl Packages {
    fn check(&self, repository_path: &Path, bad_processor: &BadProcessor) {
        self.none
            .iter()
            .chain(self.gz.iter())
            .chain(self.xz.iter())
            .take(1) // Packages -> Packages.gz -> Packages.xz
            .for_each(|path| match packages::parse_packages_file(path) {
                Ok(attrs) => {
                    attrs
                        .into_iter()
                        .map(|attr| attr.into_absolute(repository_path))
                        .into_iter()
                        .for_each(|attr| {
                            if !attr.check() {
                                bad_processor.exec(&attr.path);
                            }
                        });
                }
                Err(err) => match err {
                    PackageError::Io(e) => {
                        println!("[ERROR] {}: {}", path.display(), e)
                    }
                    PackageError::Size(line) => {
                        println!("[BUG] parse error: {}, {}", path.display(), line);
                    }
                },
            });
    }
}

pub fn check_repository(repository_path: &Path, delete: bool) {
    let bad_processor = BadProcessor { delete };

    let meta_attrs: Vec<_> = match get_repository_meta_attrs(repository_path) {
        Ok(meta_attrs) => meta_attrs
            .into_iter()
            .map(|attr| attr.into_absolute(repository_path))
            .collect(),
        Err(err) => {
            println!("[ERROR] fail to read Release/InRelease file in {}: {}", repository_path.display(), err);
            return;
        }
    };

    let meta_check_results: Vec<_> = meta_attrs.par_iter().map(|attr| attr.check()).collect();

    let mut packages = HashMap::new();
    for (ok, attr) in zip(meta_check_results, meta_attrs) {
        if !ok {
            // print the error message (may delete the file first)
            bad_processor.exec(&attr.path)
        } else {
            // collect correct Packages
            if let Some(stem) = attr.path.file_stem()
                && stem == "Packages"
            {
                // Packages/Packages.gz/Packages.xz
                let key = attr.path.parent().unwrap().to_path_buf();
                match attr.path.extension() {
                    None => {
                        packages.entry(key).and_modify(|p: &mut Packages| {
                            p.none = Some(attr.path);
                        });
                    }
                    Some(ext) => match ext.to_string_lossy().as_ref() {
                        "gz" => {
                            packages.entry(key).and_modify(|p: &mut Packages| {
                                p.gz = Some(attr.path);
                            });
                        }
                        "xz" => {
                            packages.entry(key).and_modify(|p: &mut Packages| {
                                p.xz = Some(attr.path);
                            });
                        }
                        _ => {
                            println!(
                                "[BUG] unknown Packages file extension: {}",
                                attr.path.display()
                            );
                        }
                    },
                }
            }
        }
    }

    // check every 'Packages' file
    packages.par_iter().for_each(|(_, packages)| {
        packages.check(repository_path, &bad_processor);
    });
}

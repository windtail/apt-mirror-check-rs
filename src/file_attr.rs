use std::path::{PathBuf, Path};
use derive_builder::Builder;
use relative_path::RelativePathBuf;
use sha2::Digest;

pub struct FileAttr {
    pub path: PathBuf,
    size: Option<usize>,
    md5sum: Option<String>,
    sha256sum: Option<String>,
    sha512sum: Option<String>,
}

impl FileAttr {
    pub fn check(&self) -> bool {
        if !self.path.exists() {
            return true; // file not download yet, will be downloaded, skip
        }

        if let Some(size) = self.size {
            if let Ok(metadata)  = self.path.metadata() {
                if metadata.is_file() {
                    if metadata.len() != size as u64 {
                        return false; // file size mismatch! early return
                    }
                }
            }
        }

        if let Some(md5sum) = &self.md5sum {
            if let Ok(mut file) = std::fs::File::open(&self.path) {
                let mut hasher = md5::Context::new();
                if let Ok(_) = std::io::copy(&mut file, &mut hasher) {
                    let md5 = hasher.finalize();
                    if hex::encode(md5.to_vec()).eq(md5sum) {
                        return true;
                    }
                }
            }
            return false;
        }

        if let Some(sha256sum) = &self.sha256sum {
            if let Ok(mut file) = std::fs::File::open(&self.path) {
                let mut hasher = sha2::Sha256::new();
                if let Ok(_) = std::io::copy(&mut file, &mut hasher) {
                    let sha256 = hasher.finalize();
                    if hex::encode(sha256).eq(sha256sum) {
                        return true;
                    }
                }
            }
        }

        if let Some(sha512sum) = &self.sha512sum {
            if let Ok(mut file) = std::fs::File::open(&self.path) {
                let mut hasher = sha2::Sha512::new();
                if let Ok(_) = std::io::copy(&mut file, &mut hasher) {
                    let sha512 = hasher.finalize();
                    if hex::encode(sha512).eq(sha512sum) {
                        return true;
                    }
                }
            }
        }

        // no checksum found
        return true;
    }
}

#[derive(Default, Debug, Builder)]
#[builder(setter(into), default)]
pub struct RelativeFileAttr {
    pub path: RelativePathBuf,
    pub size: Option<usize>,
    pub md5sum: Option<String>,
    pub sha256sum: Option<String>,
    pub sha512sum: Option<String>,
}

impl RelativeFileAttr {
    pub fn into_absolute<P>(self, base_dir: P) -> FileAttr
    where
        P: AsRef<Path>
    {
        FileAttr {
            path: self.path.to_path(base_dir),
            size: self.size,
            md5sum: self.md5sum,
            sha256sum: self.sha256sum,
            sha512sum: self.sha512sum,
        }
    }
}

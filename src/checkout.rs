//! A local identity for separating browser history across working trees.
//! The digest is a namespace, never a credential or an access check.
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io,
    path::Path,
};

pub fn identity(root: &Path) -> io::Result<String> {
    let mut hash = DefaultHasher::new();
    root.hash(&mut hash);
    for path in [root.to_path_buf(), root.join(".git")] {
        let meta = fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            (meta.dev(), meta.ino(), meta.created().ok()).hash(&mut hash);
        }
        #[cfg(not(unix))]
        meta.created()?.hash(&mut hash);
    }
    Ok(format!("{:016x}", hash.finish()))
}

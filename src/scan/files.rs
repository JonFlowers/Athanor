use std::{
    collections::BTreeSet,
    fs::File,
    io,
    path::{Component, Path},
    process::Command,
};

fn git(root: &Path, args: &[&str]) -> io::Result<Vec<u8>> {
    let mut command = Command::new("git");
    for var in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_PREFIX",
        "GIT_OBJECT_DIRECTORY",
    ] {
        command.env_remove(var);
    }
    let out = command
        .current_dir(root)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(["-c", "core.fsmonitor=false"])
        .args(args)
        .output()
        .map_err(|e| io::Error::other(format!("cannot run Git in this directory: {e}")))?;
    // Git can report skipped directories on stderr and still exit successfully.
    if !out.status.success() || !out.stderr.is_empty() {
        return Err(io::Error::other(format!(
            "git {} failed: {}",
            args[0],
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}

pub(super) fn check_worktree(root: &Path) -> io::Result<()> {
    if git(
        root,
        &["rev-parse", "--is-inside-work-tree", "--show-prefix"],
    )? != b"true\n\n"
    {
        return Err(io::Error::other("expected the root of a Git working tree"));
    }
    Ok(())
}

#[cfg(unix)]
pub(super) fn gitlinks(root: &Path) -> io::Result<Vec<std::path::PathBuf>> {
    check_worktree(root)?;
    let listing = git(root, &["ls-files", "--stage", "-z"])?;
    let mut modules = Vec::new();
    for entry in listing
        .split(|b| *b == 0)
        .filter(|r| r.starts_with(b"160000 "))
    {
        let (_, path) = std::str::from_utf8(entry)
            .ok()
            .and_then(|s| s.split_once('\t'))
            .ok_or(io::ErrorKind::InvalidData)?;
        modules.push(root.join(path));
    }
    Ok(modules)
}

pub(super) fn candidates(root: &Path) -> io::Result<BTreeSet<String>> {
    check_worktree(root)?;
    // -t distinguishes untracked paths (including tabs) from staged entries.
    let listing = git(
        root,
        &[
            "ls-files",
            "-z",
            "-t",
            "--stage",
            "--others",
            "--exclude-standard",
        ],
    )?;
    let listing = std::str::from_utf8(&listing)
        .map_err(|_| io::Error::other("Git path cannot be represented as UTF-8"))?;
    let mut paths = BTreeSet::new();
    let mut modules = BTreeSet::new();
    for record in listing.split_terminator('\0') {
        let name = if let Some(name) = record.strip_prefix("? ") {
            name
        } else {
            let (info, name) = record
                .split_once('\t')
                .ok_or_else(|| io::Error::other("invalid Git file listing"))?;
            if info.split_whitespace().nth(1) == Some("160000") {
                modules.insert(Path::new(name));
                continue;
            }
            name
        };
        if !name
            .as_bytes()
            .last_chunk::<3>()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(b".md"))
        {
            continue;
        }
        let path = Path::new(name);
        if path
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(io::Error::other("expected a relative Git path"));
        }
        paths.insert(name.to_owned());
    }
    paths.retain(|name| !Path::new(name).ancestors().any(|p| modules.contains(p)));
    Ok(paths)
}

pub(super) fn open(root: &Path, path: &str) -> io::Result<Option<File>> {
    match regular(root, Path::new(path)) {
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        result => result,
    }
}

#[cfg(unix)]
fn regular(root: &Path, path: &Path) -> io::Result<Option<File>> {
    use rustix::fs::{AtFlags, FileType, Mode, OFlags, openat, statat};
    let mut dir = File::open(root)?;
    let mut parts = path.iter().peekable();
    while let Some(part) = parts.next() {
        let last = parts.peek().is_none();
        let stat = statat(&dir, part, AtFlags::SYMLINK_NOFOLLOW)?;
        let expected = if last {
            FileType::RegularFile
        } else {
            FileType::Directory
        };
        if FileType::from_raw_mode(stat.st_mode) != expected {
            return Ok(None);
        }
        // Anchor each lookup to its parent, even if the entry changes after stat.
        let flags = OFlags::RDONLY
            | OFlags::NOFOLLOW
            | OFlags::CLOEXEC
            | if last {
                OFlags::NONBLOCK
            } else {
                OFlags::DIRECTORY
            };
        let next = File::from(openat(&dir, part, flags, Mode::empty())?);
        if last {
            return Ok(next.metadata()?.is_file().then_some(next));
        }
        dir = next;
    }
    Ok(None)
}

#[cfg(not(unix))]
fn regular(root: &Path, path: &Path) -> io::Result<Option<File>> {
    let mut current = root.to_owned();
    for part in path {
        current.push(part);
        let metadata = current.symlink_metadata()?;
        if metadata.is_symlink() {
            return Ok(None);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return Ok(None);
            }
        }
        if !metadata.is_file() && !metadata.is_dir() {
            return Ok(None);
        }
    }
    if current.is_file() {
        File::open(current).map(Some)
    } else {
        Ok(None)
    }
}

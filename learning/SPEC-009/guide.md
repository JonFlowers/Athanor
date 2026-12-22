# Lesson SPEC-009 · Checkout identity and fallible metadata

Allow 10 minutes. Run `cargo run --locked -- serve . --history`. Open Activity. Expect a baseline on first use. Refresh to see a second sample. Without a selected completion status the dashboard deliberately avoids a throughput number.

## Trace a sample

[serve](../../src/serve.rs) resolves a canonical root and calls [checkout::identity](../../src/checkout.rs). The function borrows a Path. Joining a child name returns an owned PathBuf. The caller can keep using the original path after the new value drops.

```rust
use std::path::Path;
use std::io;
fn marker(root: &Path) -> io::Result<bool> {
    let child = root.join(".git");
    let meta = std::fs::symlink_metadata(child)?;
    Ok(meta.is_file() || meta.is_dir())
}
assert!(marker(Path::new(".")).unwrap());
```

Run the example from the repository root. A Git worktree can have a file pointing to its Git directory. Checking only for a directory would exclude linked worktrees.

The question mark propagates an I/O error. In identity the Unix branch uses device and inode numbers and adds creation time when available. On other targets creation time is required. Rust compiles only the selected cfg branch. A Linux test cannot establish Windows behaviour.

The hasher returns a compact namespace. It offers no authentication or secrecy. [Service::project](../../src/agents.rs) checks identity before and after scanning. The browser receives the key and [recordActivity](../../src/dashboard/activity.js) writes a minimal sample only after a successful inventory. On the first browser run the Activity renderer accessed entries before the project view had initialised them. Moving sampling after renderSnapshot fixed the ordering. The Rust borrow checker cannot catch that browser error.

## Questions

1. Who owns the joined path?
2. Why can a missing file produce an error instead of false?
3. Does an unchanged sample count as a completion?
4. Would you accept a change that stores the entire project response for convenience?

<details><summary>Answers</summary>

1. The function owns child and moves it into symlink_metadata.
2. The question mark propagates the filesystem error. A failed check cannot establish identity.
3. No. A matching transition needs an earlier sample with a different status.
4. No. This would persist unnecessary private fields and exhaust the browser quota sooner.

</details>

Revisit [Path and PathBuf](https://doc.rust-lang.org/std/path/index.html), [conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html) and [I/O errors](https://doc.rust-lang.org/std/io/type.Result.html). Run `rustdoc --edition 2024 --test learning/SPEC-009/guide.md`.

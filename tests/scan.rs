#![forbid(unsafe_code)]
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

struct Repo(PathBuf);
impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl Repo {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "scan test {}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let repo = Self(root);
        repo.git(&["init", "-q"]);
        repo
    }
    fn git(&self, args: &[&str]) {
        let result = Command::new("git")
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
    }
    fn put(&self, path: &str, data: impl AsRef<[u8]>) {
        let file = self.0.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, data).unwrap();
    }
    fn run(&self, args: &[&str], exit: i32, usage_or_fatal: bool) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_athanor"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(exit), "{out:?}");
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(!err.contains("panicked"));
        assert_eq!(err.is_empty(), !usage_or_fatal, "{err}");
        if usage_or_fatal {
            assert!(out.stdout.is_empty());
            if exit == 2 {
                assert!(err.contains("athanor scan"));
            }
        }
        String::from_utf8(out.stdout).unwrap()
    }
    fn scan(&self, exit: i32) -> Value {
        let raw = self.run(&["scan", "."], exit, false);
        assert!(raw.ends_with('\n') && raw.lines().count() == 1);
        serde_json::from_str(&raw).unwrap()
    }
}
fn doc(id: &str) -> String {
    format!("---\nathanor:\n  version: 1\n  id: '{id}'\n  type: task\n  title: Example\n---\n")
}
#[test]
fn a1_spec_and_move() {
    let r = Repo::new();
    let spec = include_str!("../specs/SPEC-004.md");
    let path = "specs/SPEC-004.md";
    let moved = "a b/.hidden/Test.MD";
    r.put(path, spec);
    let expected = "{\"artefacts\":[{\"id\":\"SPEC-004\",\"type\":\"specification\",\"title\":\"Discover workflow artefacts\",\"status\":\"draft\",\"path\":\"specs/SPEC-004.md\"}],\"diagnostics\":[]}\n";
    assert_eq!(r.run(&["scan", "."], 0, false), expected);
    fs::create_dir_all(r.0.join("a b/.hidden")).unwrap();
    fs::rename(r.0.join(path), r.0.join(moved)).unwrap();
    assert_eq!(
        r.run(&["scan", "."], 0, false),
        expected.replace(path, moved)
    );
    assert_eq!(fs::read_to_string(r.0.join(moved)).unwrap(), spec);
}
#[test]
fn a2_no_opt_in() {
    let r = Repo::new();
    r.put("plain.md", "text\n```yaml\nathanor:\n```");
    r.put("doc.md", "---\nother: [\n---\nathanor:\n");
    r.put("alt.md", "---\nother:\n  athanor: true\n---");
    r.put("file.yaml", doc("x"));
    assert_eq!(
        r.run(&["scan", "."], 0, false),
        "{\"artefacts\":[],\"diagnostics\":[]}\n"
    );
}
#[test]
fn a3_large_body() {
    let r = Repo::new();
    let mut input="\u{feff}---\nother: ignored\nathanor:\n  version: 1\n  id: ' x '\n  type: idea\n  title: ' Café \"α\" '\n  agents: [{private: secret}]\n---\n".replace('\n',"\r\n").into_bytes();
    input.resize(3_000_000, 255);
    r.put("test.md", input);
    assert_eq!(
        r.scan(0),
        json!({"artefacts":[{"id":"x","title":"Café \"α\"","type":"idea","path":"test.md","status":null}],"diagnostics":[]})
    );
}
#[test]
fn a4_partial() {
    let r = Repo::new();
    let original = doc("ok");
    r.put("valid.md", &original);
    let cases = [
        ("id: 'ok'", "", "invalid_field", "id"),
        ("title: Example", "title: ' '", "invalid_field", "title"),
        ("type: task", "type: true", "invalid_field", "type"),
        ("type: task", "type: [", "invalid_header", ""),
        (
            "type: task",
            "type: task\n  type: task",
            "invalid_header",
            "",
        ),
        ("Example\n---", "Example", "invalid_header", ""),
        ("version: 1", "version: 2", "unsupported_version", "version"),
        ("version: 1", "version: '1'", "invalid_field", "version"),
        (
            "type: task",
            "type: task\n  status: null",
            "invalid_field",
            "status",
        ),
    ];
    for (i, (from, to, _, _)) in cases.iter().enumerate() {
        r.put(&format!("{i}.md"), original.replace(from, to));
    }
    r.put("bad.md", b"---\nathanor:\n  id: \xff\n---\n");
    let result = r.scan(1);
    assert_eq!(result["artefacts"].as_array().unwrap().len(), 1);
    assert_eq!(result["artefacts"][0]["id"], "ok");
    let d = result["diagnostics"].as_array().unwrap();
    assert_eq!(d.len(), cases.len() + 1);
    for (i, (_, _, code, key)) in cases.iter().enumerate() {
        assert_eq!(d[i]["path"], format!("{i}.md"));
        assert_eq!(d[i]["code"], *code);
        assert!(d[i]["message"].as_str().unwrap().contains(key));
    }
    assert_eq!(d[cases.len()]["code"], "invalid_header");
}
#[test]
fn a5_duplicates() {
    let r = Repo::new();
    for (name, id) in [("z.md", " x "), ("a.md", "x"), ("b.md", "X")] {
        r.put(name, doc(id));
    }
    let v = r.scan(1);
    assert_eq!(v["artefacts"].as_array().unwrap().len(), 1);
    assert_eq!(v["artefacts"][0]["id"], "X");
    let d = v["diagnostics"].as_array().unwrap();
    assert_eq!(d.len(), 2);
    for (item, name) in d.iter().zip(["a.md", "z.md"]) {
        assert_eq!(item["path"], name);
        assert_eq!(item["code"], "duplicate_id");
        assert!(item["message"].as_str().unwrap().contains('x'));
    }
}
#[test]
fn a6_working_tree() {
    let r = Repo::new();
    r.put("tracked.md", doc("old"));
    r.put("deleted.md", doc("removed"));
    r.git(&["add", "."]);
    r.put(".gitignore", "tracked.md\nignored.md\n");
    r.put("tracked.md", doc("edited"));
    r.put("ignored.md", doc("ignored"));
    r.put("new.md", doc("new"));
    fs::remove_file(r.0.join("deleted.md")).unwrap();
    r.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        "160000,1111111111111111111111111111111111111111,nested/module",
    ]);
    r.put("nested/module/internal.md", doc("hidden"));
    let v = r.scan(0);
    assert_eq!(v["artefacts"].as_array().unwrap().len(), 2);
    assert_eq!(v["artefacts"][0]["id"], "edited");
    assert_eq!(v["artefacts"][1]["id"], "new");
}
#[cfg(unix)]
#[test]
fn a6_escape() {
    use std::os::unix::fs::symlink;
    let r = Repo::new();
    let outside = Repo::new();
    r.put("dir/doc.md", doc("inside"));
    r.git(&["add", "."]);
    fs::rename(r.0.join("dir"), r.0.join(".git/saved")).unwrap();
    outside.put("doc.md", doc("escaped"));
    symlink(&outside.0, r.0.join("dir")).unwrap();
    symlink(outside.0.join("doc.md"), r.0.join("link.md")).unwrap();
    assert_eq!(r.scan(0), json!({"artefacts":[],"diagnostics":[]}));
}
#[test]
fn a7_repeatable() {
    let a = Repo::new();
    let b = Repo::new();
    let files = [
        ("z.md", doc("a")),
        ("a.md", doc("z")),
        ("bad.md", doc(" ").replace("Example", "''")),
    ];
    for (name, value) in &files {
        a.put(name, value);
    }
    for (name, value) in files.iter().rev() {
        b.put(name, value);
    }
    let result = a.run(&["scan", "."], 1, false);
    assert_eq!(result, b.run(&["scan", "."], 1, false));
    assert_eq!(result, a.run(&["scan", "."], 1, false));
    let v = a.scan(1);
    assert_eq!(v["artefacts"][0]["id"], "a");
    assert_eq!(v["diagnostics"].as_array().unwrap().len(), 1);
    let msg = v["diagnostics"][0]["message"].as_str().unwrap();
    assert!(msg.contains("id") && !msg.contains("title"));
}
#[test]
fn a8_errors() {
    let r = Repo::new();
    for args in [vec!["scan"], vec!["scan", ""], vec!["scan", ".", "x"]] {
        r.run(&args, 2, true);
    }
    r.put("sub/test.md", "hi");
    for path in ["sub/test.md", "sub", "missing"] {
        r.run(&["scan", path], 1, true);
    }
    fs::rename(r.0.join(".git"), r.0.join("unused")).unwrap();
    r.run(&["scan", "."], 1, true);
}
#[cfg(unix)]
#[test]
fn a8_unreadable() {
    use std::os::unix::fs::PermissionsExt;
    let r = Repo::new();
    r.put("locked.md", doc("x"));
    let path = r.0.join("locked.md");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::File::open(path).is_err() {
        assert_eq!(r.scan(1)["diagnostics"][0]["code"], "read_error");
    }
}
#[test]
fn a9_boundary() {
    let r = Repo::new();
    let mut header = doc("x")
        .trim_end_matches("---\n")
        .trim_start_matches("---\n")
        .to_string();
    header.push('#');
    header.push_str(&"x".repeat(1_048_575 - header.len()));
    r.put("exact.md", format!("---\n{header}\n---\r\nbody"));
    r.put("over.md", format!("---\n{header}x\n---\n"));
    let v = r.scan(1);
    assert_eq!(v["artefacts"][0]["path"], "exact.md");
    assert_eq!(v["diagnostics"][0]["path"], "over.md");
    assert_eq!(v["diagnostics"][0]["code"], "invalid_header");
}

#[test]
fn a6_linked_worktree() {
    let parent = Repo::new();
    let root = Repo::new();
    root.put("note.md", doc("original"));
    root.git(&["add", "."]);
    root.git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.org",
        "-c",
        "commit.gpgSign=false",
        "commit",
        "-qm",
        "initial",
    ]);
    let linked = parent.0.join("linked");
    root.git(&["worktree", "add", "--detach", linked.to_str().unwrap()]);
    fs::write(linked.join("note.md"), doc("changed")).unwrap();
    let result = parent.run(&["scan", "linked"], 0, false);
    let v: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(v["artefacts"][0]["id"], "changed");
}

#[cfg(unix)]
#[test]
fn a8_unrepresentable_path() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let repo = Repo::new();
    repo.put("ok.md", doc("ok"));
    fs::write(repo.0.join(OsStr::from_bytes(b"bad\xff.md")), doc("bad")).unwrap();
    repo.run(&["scan", "."], 1, true);
}

#[test]
fn a4_scalar_styles_and_other_metadata() {
    let r = Repo::new();
    r.put(
        "plain.md",
        doc("x").replace("type: task", "type: task\n  status: NULL"),
    );
    r.put(
        "quoted.md",
        doc("y").replace("type: task", "type: task\n  status: 'NULL'"),
    );
    r.put(
        "other.md",
        doc("z").replace(
            "athanor:",
            "site: &page {title: !!str 12}\ncopy: *page\nathanor:",
        ),
    );
    let v = r.scan(1);
    assert_eq!(v["diagnostics"].as_array().unwrap().len(), 1);
    assert_eq!(v["diagnostics"][0]["path"], "plain.md");
    assert_eq!(v["diagnostics"][0]["code"], "invalid_field");
    assert_eq!(v["artefacts"][0]["status"], "NULL");
    assert_eq!(v["artefacts"][1]["id"], "z");
}

#[cfg(unix)]
#[test]
fn a8_enumeration_warning() {
    use std::os::unix::fs::PermissionsExt;
    let r = Repo::new();
    r.put("dir/untracked.md", doc("hidden"));
    let path = r.0.join("dir");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read_dir(&path).is_err() {
        let out = Command::new(env!("CARGO_BIN_EXE_athanor"))
            .current_dir(&r.0)
            .args(["scan", "."])
            .output()
            .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty() && !out.stderr.is_empty());
    }
}

#[test]
fn a4_bounded_aliases() {
    let r = Repo::new();
    let mut prefix = String::from("x0: &a0 [value]\n");
    for n in 1..150 {
        prefix.push_str(&format!("x{n}: &a{n} [*a{}]\n", n - 1));
    }
    r.put(
        "chain.md",
        doc("deep").replace("athanor:", &format!("{prefix}athanor:")),
    );
    let large = "x".repeat(100_000);
    let refs = "*a, ".repeat(50);
    r.put(
        "expansion.md",
        doc("large").replace("athanor:", &format!("a: &a {large}\nb: [{refs}]\nathanor:")),
    );
    let v = r.scan(1);
    assert_eq!(v["diagnostics"].as_array().unwrap().len(), 2);
    assert!(v["artefacts"].as_array().unwrap().is_empty());
}

#[test]
fn a4_non_string_status() {
    let r = Repo::new();
    for (i, status) in [
        "!!int nope",
        "!!int \"42\"",
        "0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
    ]
    .iter()
    .enumerate()
    {
        r.put(
            &format!("{i}.md"),
            doc(&format!("x{i}")).replace("type: task", &format!("type: task\n  status: {status}")),
        );
    }
    let v = r.scan(1);
    assert_eq!(v["diagnostics"].as_array().unwrap().len(), 3);
    for d in v["diagnostics"].as_array().unwrap() {
        assert_eq!(d["code"], "invalid_field");
        assert!(d["message"].as_str().unwrap().contains("status"));
    }
}

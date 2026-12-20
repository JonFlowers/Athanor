#![forbid(unsafe_code)]
// Independent process-level observations. Run with --nocapture for per-case evidence.
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

const SAMPLE: &str = "id: SPEC-002\ntitle: List specifications\nrequirements:\n  - Display each specification ID and title\nacceptance_criteria:\n  - An empty directory produces an empty list\n";
const LIMIT: usize = 1_048_576;
const KEYS: [&str; 4] = ["id", "title", "requirements", "acceptance_criteria"];

fn document(key: &str, value: &str) -> String {
    let mut doc = String::new();
    for (k, v) in KEYS
        .into_iter()
        .zip(["SPEC-002", "Example", "[text]", "[text]"])
    {
        if k == key && value.is_empty() {
            continue;
        }
        doc.push_str(&format!("{k}: {}\n", if k == key { value } else { v }));
    }
    doc
}

struct Trial {
    dir: PathBuf,
    errors: Vec<String>,
}
impl Drop for Trial {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}
impl Trial {
    fn new() -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "athanor-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self {
            dir,
            errors: vec![],
        }
    }
    fn check(&mut self, id: &str, assertion: &str, ok: bool) {
        if !ok {
            self.errors.push(format!("{id}.{assertion}"));
        }
    }
    fn run(&mut self, id: &str, args: &[&Path], status: i32, stdout: &str) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_athanor"))
            .current_dir(&self.dir)
            .args(args)
            .output()
            .unwrap();
        self.observe(id, out, status, stdout)
    }
    fn observe(
        &mut self,
        id: &str,
        out: std::process::Output,
        status: i32,
        stdout: &str,
    ) -> String {
        let err = String::from_utf8_lossy(&out.stderr);
        eprintln!(
            "{id} exit={:?} stdout={:?} stderr={err:?}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout)
        );
        self.check(id, "exit", out.status.code() == Some(status));
        self.check(id, "stdout", out.stdout == stdout.as_bytes());
        self.check(
            id,
            "stderr",
            if status == 0 {
                err.is_empty()
            } else {
                err.ends_with('\n') && !err.trim().is_empty()
            },
        );
        self.check(
            id,
            "panic",
            !err.contains("panicked at") && !err.contains("stack backtrace"),
        );
        err.into_owned()
    }
    fn path(&mut self, id: &str, path: &Path, valid_id: Option<&str>) -> String {
        let (code, expected) = match valid_id {
            Some(s) => (0, format!("Valid {s}\n")),
            None => (1, String::new()),
        };
        self.run(
            id,
            &[Path::new("spec"), Path::new("validate"), path],
            code,
            &expected,
        )
    }
    fn input(&mut self, id: &str, data: impl AsRef<[u8]>, valid_id: Option<&str>) -> String {
        let p = self.dir.join("input.yaml");
        fs::write(&p, &data).unwrap();
        let err = self.path(id, Path::new("input.yaml"), valid_id);
        self.check(
            id,
            "bytes",
            fs::read(p).as_deref().ok() == Some(data.as_ref()),
        );
        err
    }
    fn invalid(&mut self, id: &str, doc: &str, key: &str) {
        let err = self.input(id, doc, None);
        self.check(
            id,
            "key",
            err.split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|s| s == key),
        );
    }
    fn rule(&mut self, id: &str, doc: &str, words: &[&str]) {
        let err = self.input(id, doc, None).to_lowercase();
        self.check(id, "rule", words.iter().any(|s| err.contains(s)));
    }
    fn finish(self) {
        assert!(
            self.errors.is_empty(),
            "Failed assertions: {:?}",
            self.errors
        );
    }
}

#[test]
fn a1_valid() {
    let mut t = Trial::new();
    let packaged = fs::read_to_string("examples/valid.yaml").unwrap();
    assert_eq!(packaged.replace("\r\n", "\n"), SAMPLE);
    t.input("A1.packaged", packaged, Some("SPEC-002"));
    t.input("A1.example", SAMPLE, Some("SPEC-002"));
    for id in ["SPEC-000", "SPEC-999"] {
        t.input(&format!("A1.{id}"), document("id", id), Some(id));
    }
    for (name, value) in [
        ("numeric", "\"42\""),
        ("quoted-null", "\"NULL\""),
        ("yes", "yes"),
        ("block", "|-\n  Text"),
    ] {
        t.input(
            &format!("A1.{name}"),
            document("title", value),
            Some("SPEC-002"),
        );
    }
    t.input("A1.flow","# comment\n{title: Text, requirements: [x, x], acceptance_criteria: ['42'], id: SPEC-123}\n",Some("SPEC-123"));
    let bom = format!("\u{feff}{SAMPLE}");
    t.input("A1.bom", &bom, Some("SPEC-002"));
    let mut padded = format!("{bom}#").into_bytes();
    padded.resize(LIMIT, b'x');
    t.input("A1.limit", padded, Some("SPEC-002"));
    t.finish();
}

#[test]
fn a2_fields() {
    let mut t = Trial::new();
    for key in KEYS {
        t.invalid(&format!("A2.omit.{key}"), &document(key, ""), key);
    }
    t.invalid("A2.spaces", include_str!("fixtures/blank.yaml"), "title");
    for (i, v) in [
        "42",
        "true",
        "null",
        "NULL",
        "~",
        "0x2a",
        "0o52",
        "1e3",
        ".inf",
        "[]",
        "{}",
        "''",
        "'\u{2003}'",
        "\"\\t\"",
    ]
    .iter()
    .enumerate()
    {
        t.invalid(&format!("A2.title.{i}"), &document("title", v), "title");
    }
    for (i, v) in [
        "42",
        "null",
        "false",
        "[]",
        "SPEC-01",
        "SPEC-0000",
        "spec-002",
        "SPEC-０１２",
        "OTHER-002",
        "' SPEC-002'",
        "'SPEC-002 '",
        "SPEC-00x",
    ]
    .iter()
    .enumerate()
    {
        t.invalid(&format!("A2.id.{i}"), &document("id", v), "id");
    }
    t.finish();
}

#[test]
fn a3_lists() {
    let mut t = Trial::new();
    for key in &KEYS[2..] {
        let mixed = if *key == "requirements" {
            include_str!("fixtures/mixed.yaml").to_owned()
        } else {
            document(key, "[text, 42]")
        };
        t.invalid(&format!("A3.{key}.number"), &mixed, key);
        for (i, v) in [
            "[]",
            "text",
            "{}",
            "null",
            "[text, true]",
            "[text, null]",
            "[text, []]",
            "[text, {}]",
            "['']",
            "['   ']",
            "[\"\\t\"]",
            "['\u{2003}']",
        ]
        .iter()
        .enumerate()
        {
            t.invalid(&format!("A3.{key}.{i}"), &document(key, v), key);
        }
    }
    t.finish();
}

#[test]
fn a4_yaml() {
    let mut t = Trial::new();
    let unknown = t.input("A4.unknown", include_str!("fixtures/unknown.yaml"), None);
    t.check(
        "A4.unknown",
        "reason",
        unknown.contains("extra")
            && ["unknown", "unexpected", "unrecogn", "not allowed"]
                .iter()
                .any(|w| unknown.to_lowercase().contains(w)),
    );
    let dup = t.input(
        "A4.duplicate",
        format!("{SAMPLE}\"ti\\u0074le\": Again\n"),
        None,
    );
    t.check(
        "A4.duplicate",
        "reason",
        dup.contains("title") && dup.to_lowercase().contains("duplicat"),
    );
    let syntax = t.input("A4.syntax", "title: [unclosed\n", None);
    t.check(
        "A4.syntax",
        "location",
        syntax.contains("YAML") && syntax.chars().any(|c| c.is_ascii_digit()),
    );
    t.rule("A4.empty", "", &["empty", "document", "mapping"]);
    t.rule(
        "A4.multiple",
        &format!("{SAMPLE}---\n{SAMPLE}"),
        &["document"],
    );
    t.rule("A4.root", "[text]", &["mapping", "map", "root"]);
    t.rule("A4.key", &format!("{SAMPLE}42: text\n"), &["key", "string"]);
    t.rule("A4.tag", &document("title", "!!str Example"), &["tag"]);
    t.rule(
        "A4.anchor",
        &document("title", "&name Example"),
        &["anchor"],
    );
    t.rule(
        "A4.alias",
        &document("title", "*name"),
        &["alias", "anchor"],
    );
    t.rule(
        "A4.merge",
        &format!("{SAMPLE}<<: {{title: merged}}\n"),
        &["<<", "merge"],
    );
    for n in [32, 33] {
        let doc = document(
            "requirements",
            &format!("{}text{}", "[".repeat(n - 1), "]".repeat(n - 1)),
        );
        if n == 32 {
            t.invalid("A4.depth32", &doc, "requirements");
        } else {
            t.rule("A4.depth33", &doc, &["depth", "nesting", "nested"]);
        }
    }
    t.finish();
}

#[test]
fn a5_files() {
    let mut t = Trial::new();
    let mut file_error = |id: &str, name: &str, causes: &[&str]| {
        let err = t.path(id, Path::new(name), None);
        t.check(id, "path", err.contains(name));
        t.check(
            id,
            "cause",
            causes.iter().any(|c| err.to_lowercase().contains(c)),
        );
    };
    file_error(
        "A5.missing",
        "absent.yaml",
        &["not found", "no such file", "cannot find", "does not exist"],
    );
    file_error(
        "A5.directory",
        ".",
        &["directory", "regular file", "folder"],
    );
    assert!(!t.dir.join("absent.yaml").exists());
    for (id, data, causes) in [
        ("A5.encoding", vec![0xff], &["utf-8", "utf8"][..]),
        (
            "A5.large",
            vec![b'x'; LIMIT + 1],
            &["too large", "exceed", "limit", "too big"][..],
        ),
    ] {
        let err = t.input(id, data, None);
        t.check(id, "path", err.contains("input.yaml"));
        t.check(
            id,
            "cause",
            causes.iter().any(|c| err.to_lowercase().contains(c)),
        );
    }
    t.finish();
}

#[cfg(unix)]
#[test]
fn a5_permission() {
    use std::os::unix::{
        fs::{MetadataExt, PermissionsExt},
        process::CommandExt,
    };

    let mut t = Trial::new();
    let p = t.dir.join("private.yaml");
    fs::write(&p, SAMPLE).unwrap();

    // Root can bypass mode 000. Give the child a traversable directory and
    // a copy of the binary even when the checkout is private to root.
    let binary = env!("CARGO_BIN_EXE_athanor");
    let root_owned = fs::metadata(&p).unwrap().uid() == 0;
    let mut cli = if root_owned {
        let copy = t.dir.join("athanor");
        fs::copy(binary, &copy).unwrap();
        fs::set_permissions(&copy, fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&t.dir, fs::Permissions::from_mode(0o711)).unwrap();
        let mut command = Command::new(copy);
        command.gid(65534).uid(65534);
        command
    } else {
        Command::new(binary)
    };
    cli.current_dir(&t.dir)
        .args(["spec", "validate", "private.yaml"]);

    // Prove the same child can read this exact path before removing access.
    fs::set_permissions(&p, fs::Permissions::from_mode(0o644)).unwrap();
    t.observe("A5.readable", cli.output().unwrap(), 0, "Valid SPEC-002\n");
    fs::set_permissions(&p, fs::Permissions::from_mode(0o000)).unwrap();
    if !root_owned {
        assert_eq!(
            fs::read(&p).unwrap_err().kind(),
            std::io::ErrorKind::PermissionDenied
        );
    }
    let err = t.observe("A5.permission", cli.output().unwrap(), 1, "");
    t.check("A5.permission", "path", err.contains("private.yaml"));
    t.check(
        "A5.permission",
        "cause",
        err.to_lowercase().contains("denied"),
    );
    fs::set_permissions(&p, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read(p).unwrap(), SAMPLE.as_bytes());
    t.finish();
}

#[test]
fn a6_usage() {
    let mut t = Trial::new();
    for (id, args) in [
        ("omitted", &["spec", "validate"][..]),
        ("empty", &["spec", "validate", ""]),
        ("none", &[]),
        ("subcommand", &["spec"]),
        ("wrong", &["Spec", "validate", "missing"]),
        ("case", &["spec", "Validate", "missing"]),
        ("extra", &["spec", "validate", "missing", "extra"]),
    ] {
        let id = format!("A6.{id}");
        let paths = args.iter().map(Path::new).collect::<Vec<_>>();
        let err = t.run(&id, &paths, 2, "");
        t.check(
            &id,
            "usage",
            err.contains("Usage: athanor spec validate <path>"),
        );
    }
    t.finish();
}

#[test]
fn a7_paths() {
    let mut t = Trial::new();
    fs::create_dir(t.dir.join("with spaces")).unwrap();
    let mut paths = vec![
        ("A7.spaced", PathBuf::from("with spaces/example.yaml")),
        ("A7.relative", PathBuf::from("relative.yaml")),
        ("A7.absolute", t.dir.join("absolute.yaml")),
        ("A7.dash", PathBuf::from("-example.yaml")),
        ("A7.literal", PathBuf::from("-")),
    ];
    #[cfg(unix)]
    {
        use std::os::unix::{ffi::OsStringExt, fs::symlink};
        paths.push((
            "A7.native",
            std::ffi::OsString::from_vec(vec![b'a', 0xff]).into(),
        ));
        fs::write(t.dir.join("target.yaml"), SAMPLE).unwrap();
        symlink("target.yaml", t.dir.join("link.yaml")).unwrap();
        paths.push(("A7.symlink", PathBuf::from("link.yaml")));
    }
    for (id, path) in paths {
        let file = t.dir.join(&path);
        fs::write(&file, SAMPLE).unwrap();
        t.path(id, &path, Some("SPEC-002"));
        t.check(
            id,
            "bytes",
            fs::read(&file).as_deref().ok() == Some(SAMPLE.as_bytes()),
        );
    }
    t.finish();
}

#[test]
fn a4_directives_and_lines() {
    let mut t = Trial::new();
    t.input(
        "A4.version12",
        format!("%YAML 1.2\n---\n{SAMPLE}"),
        Some("SPEC-002"),
    );
    let err = t.input("A4.version20", format!("%YAML 2.0\n---\n{SAMPLE}"), None);
    t.check(
        "A4.version20",
        "location",
        err.contains("YAML") && err.contains("line 1"),
    );
    for (id, newline) in [("A4.lf", "\n"), ("A4.cr", "\r"), ("A4.crlf", "\r\n")] {
        let err = t.input(id, format!("id: SPEC-002{newline}title: x\0y"), None);
        t.check(
            id,
            "location",
            err.contains("YAML") && err.contains("line 2"),
        );
    }
    t.finish();
}

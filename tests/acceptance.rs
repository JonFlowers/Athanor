#![forbid(unsafe_code)]
// Independent process-level observations. Run with --nocapture for per-case evidence.
mod support;
#[cfg(unix)]
use std::process::Command;
use std::{
    fs,
    path::{Path, PathBuf},
};
use support::Cli;

const SAMPLE: &str = include_str!("../examples/valid.yaml");
const EXAMPLE: &str =
    "{given: My directory is empty, when: I list specs, then: I see an empty list}";
const LIMIT: usize = 1_048_576;
const KEYS: [&str; 6] = [
    "id",
    "title",
    "user_story",
    "constraints",
    "out_of_scope",
    "examples",
];

fn document(key: &str, value: &str) -> String {
    let mut doc = String::new();
    let examples = format!("[{EXAMPLE}]");
    for (k, v) in KEYS.into_iter().zip([
        "SPEC-002",
        "Example",
        "I want to list specs",
        "[text]",
        "[text]",
        &examples,
    ]) {
        if k == key && value.is_empty() {
            continue;
        }
        doc.push_str(&format!("{k}: {}\n", if k == key { value } else { v }));
    }
    doc
}

#[test]
fn prints_the_spec_id_when_validation_succeeds() {
    let cli = Cli::new();
    cli.input("A1.packaged", SAMPLE, Some("SPEC-002"));
}

#[test]
fn validates_its_own_specification() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("specs/SPEC-001.yaml");
    Cli::new().path("SPEC-001", &path, Some("SPEC-001"));
}

#[test]
fn accepts_valid_id_boundaries_and_yaml_variations() {
    let cli = Cli::new();
    for id in ["SPEC-000", "SPEC-999"] {
        cli.input(&format!("A1.{id}"), document("id", id), Some(id));
    }
    for (name, value) in [
        ("numeric", "\"42\""),
        ("quoted-null", "\"NULL\""),
        ("yes", "yes"),
        ("block", "|-\n  Text"),
    ] {
        cli.input(
            &format!("A1.{name}"),
            document("title", value),
            Some("SPEC-002"),
        );
    }
    let flow = format!(
        "# comment\n{{title: Text, user_story: List specs, constraints: [x, x], out_of_scope: ['42'], examples: [{EXAMPLE}], id: SPEC-123}}"
    );
    cli.input("A1.flow", flow, Some("SPEC-123"));
    let bom = format!("\u{feff}{SAMPLE}");
    cli.input("A1.bom", &bom, Some("SPEC-002"));
    let mut padded = format!("{bom}#").into_bytes();
    padded.resize(LIMIT, b'x');
    cli.input("A1.limit", padded, Some("SPEC-002"));
}

#[test]
fn identifies_blank_titles_invalid_ids_and_missing_fields() {
    let cli = Cli::new();
    for key in KEYS {
        cli.invalid(&format!("A2.omit.{key}"), &document(key, ""), key);
    }
    cli.invalid("A2.spaces", include_str!("fixtures/blank.yaml"), "title");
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
        for field in ["title", "user_story"] {
            cli.invalid(&format!("A2.{field}.{i}"), &document(field, v), field);
        }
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
        cli.invalid(&format!("A2.id.{i}"), &document("id", v), "id");
    }
}

#[test]
fn rejects_empty_or_invalid_constraints_and_scope_lists() {
    let cli = Cli::new();
    for key in &["constraints", "out_of_scope"] {
        let mixed = if *key == "constraints" {
            include_str!("fixtures/mixed.yaml").to_owned()
        } else {
            document(key, "[text, 42]")
        };
        cli.invalid(&format!("A3.{key}.number"), &mixed, key);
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
            cli.invalid(&format!("A3.{key}.{i}"), &document(key, v), key);
        }
    }
}

#[test]
fn reports_duplicate_titles_and_other_yaml_errors() {
    let cli = Cli::new();
    let unknown = cli.input("A4.unknown", include_str!("fixtures/unknown.yaml"), None);
    assert!(
        unknown.contains("extra")
            && ["unknown", "unexpected", "unrecogn", "not allowed"]
                .iter()
                .any(|w| unknown.to_lowercase().contains(w)),
        "A4.unknown reason"
    );
    let dup = cli.input(
        "A4.duplicate",
        format!("{SAMPLE}\"ti\\u0074le\": Again\n"),
        None,
    );
    assert!(
        dup.contains("title") && dup.to_lowercase().contains("duplicat"),
        "A4.duplicate reason"
    );
    let syntax = cli.input("A4.syntax", "title: [unclosed\n", None);
    assert!(
        syntax.contains("YAML") && syntax.chars().any(|c| c.is_ascii_digit()),
        "A4.syntax location"
    );
    cli.rule("A4.empty", "", &["empty", "document", "mapping"]);
    cli.rule(
        "A4.multiple",
        &format!("{SAMPLE}---\n{SAMPLE}"),
        &["document"],
    );
    cli.rule("A4.root", "[text]", &["mapping", "map", "root"]);
    cli.rule("A4.key", &format!("{SAMPLE}42: text\n"), &["key", "string"]);
    cli.rule("A4.tag", &document("title", "!!str Example"), &["tag"]);
    cli.rule(
        "A4.anchor",
        &document("title", "&name Example"),
        &["anchor"],
    );
    cli.rule(
        "A4.alias",
        &document("title", "*name"),
        &["alias", "anchor"],
    );
    cli.rule(
        "A4.merge",
        &format!("{SAMPLE}<<: {{title: merged}}\n"),
        &["<<", "merge"],
    );
    for n in [32, 33] {
        let doc = document(
            "constraints",
            &format!("{}text{}", "[".repeat(n - 1), "]".repeat(n - 1)),
        );
        if n == 32 {
            cli.invalid("A4.depth32", &doc, "constraints");
        } else {
            cli.rule("A4.depth33", &doc, &["depth", "nesting", "nested"]);
        }
    }
}

#[test]
fn names_the_file_and_explains_why_it_cannot_be_read() {
    let cli = Cli::new();
    let file_error = |id: &str, name: &str, causes: &[&str]| {
        let err = cli.path(id, Path::new(name), None);
        assert!(err.contains(name), "{id} path");
        assert!(
            causes.iter().any(|c| err.to_lowercase().contains(c)),
            "{id} cause"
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
    assert!(!cli.dir.join("absent.yaml").exists());
    for (id, data, causes) in [
        ("A5.encoding", vec![0xff], &["utf-8", "utf8"][..]),
        (
            "A5.large",
            vec![b'x'; LIMIT + 1],
            &["too large", "exceed", "limit", "too big"][..],
        ),
    ] {
        let err = cli.input(id, data, None);
        assert!(err.contains("input.yaml"), "{id} path");
        assert!(
            causes.iter().any(|c| err.to_lowercase().contains(c)),
            "{id} cause"
        );
    }
}

#[cfg(unix)]
#[test]
fn reports_permission_denied_for_an_unreadable_spec() {
    use std::os::unix::{
        fs::{MetadataExt, PermissionsExt},
        process::CommandExt,
    };

    let cli = Cli::new();
    let p = cli.dir.join("private.yaml");
    fs::write(&p, SAMPLE).unwrap();

    // Root can bypass mode 000. Give the child a traversable directory and
    // a copy of the binary even when the checkout is private to root.
    let binary = env!("CARGO_BIN_EXE_athanor");
    let root_owned = fs::metadata(&p).unwrap().uid() == 0;
    let mut child = if root_owned {
        let copy = cli.dir.join("athanor");
        fs::copy(binary, &copy).unwrap();
        fs::set_permissions(&copy, fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&cli.dir, fs::Permissions::from_mode(0o711)).unwrap();
        let mut command = Command::new(copy);
        command.gid(65534).uid(65534);
        command
    } else {
        Command::new(binary)
    };
    child
        .current_dir(&cli.dir)
        .args(["spec", "validate", "private.yaml"]);

    // Prove the same child can read this exact path before removing access.
    fs::set_permissions(&p, fs::Permissions::from_mode(0o644)).unwrap();
    cli.observe(
        "A5.readable",
        child.output().unwrap(),
        0,
        "Valid SPEC-002\n",
    );
    fs::set_permissions(&p, fs::Permissions::from_mode(0o000)).unwrap();
    if !root_owned {
        assert_eq!(
            fs::read(&p).unwrap_err().kind(),
            std::io::ErrorKind::PermissionDenied
        );
    }
    let err = cli.observe("A5.permission", child.output().unwrap(), 1, "");
    assert!(err.contains("private.yaml"), "A5.permission path");
    assert!(err.to_lowercase().contains("denied"), "A5.permission cause");
    fs::set_permissions(&p, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read(p).unwrap(), SAMPLE.as_bytes());
}

#[test]
fn shows_usage_when_the_path_is_missing_or_arguments_are_invalid() {
    let cli = Cli::new();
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
        let err = cli.run(&id, &paths, 2, "");
        assert!(
            err.contains("Usage: athanor spec validate <path>"),
            "{id} usage"
        );
    }
}

#[test]
fn validates_paths_with_spaces_without_changing_the_file() {
    let cli = Cli::new();
    fs::create_dir(cli.dir.join("with spaces")).unwrap();
    let mut paths = vec![
        ("A7.spaced", PathBuf::from("with spaces/example.yaml")),
        ("A7.relative", PathBuf::from("relative.yaml")),
        ("A7.absolute", cli.dir.join("absolute.yaml")),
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
        fs::write(cli.dir.join("target.yaml"), SAMPLE).unwrap();
        symlink("target.yaml", cli.dir.join("link.yaml")).unwrap();
        paths.push(("A7.symlink", PathBuf::from("link.yaml")));
    }
    for (id, path) in paths {
        let file = cli.dir.join(&path);
        fs::write(&file, SAMPLE).unwrap();
        cli.path(id, &path, Some("SPEC-002"));
        assert!(
            fs::read(&file).as_deref().ok() == Some(SAMPLE.as_bytes()),
            "{id} bytes"
        );
    }
}

#[test]
fn checks_yaml_versions_and_reports_line_numbers() {
    let cli = Cli::new();
    cli.input(
        "A4.version12",
        format!("%YAML 1.2\n---\n{SAMPLE}"),
        Some("SPEC-002"),
    );
    let err = cli.input("A4.version20", format!("%YAML 2.0\n---\n{SAMPLE}"), None);
    assert!(
        err.contains("YAML") && err.contains("line 1"),
        "A4.version20 location"
    );
    for (id, newline) in [("A4.lf", "\n"), ("A4.cr", "\r"), ("A4.crlf", "\r\n")] {
        let err = cli.input(id, format!("id: SPEC-002{newline}title: x\0y"), None);
        assert!(
            err.contains("YAML") && err.contains("line 2"),
            "{id} location"
        );
    }
}

fn with_examples(value: &str) -> String {
    document("examples", value)
}

#[test]
fn rejects_a_spec_without_examples() {
    let error = Cli::new().input("A8.missing", with_examples(""), None);
    assert!(error.contains("examples is required"), "{error}");
}

#[test]
fn rejects_retired_spec_fields() {
    let cli = Cli::new();
    for field in ["requirements", "acceptance_criteria"] {
        cli.invalid(field, &format!("{SAMPLE}{field}: [text]\n"), field);
    }
}

#[test]
fn identifies_the_missing_then_in_the_second_example() {
    let second = "{given: I have one spec, when: I list specs}";
    let spec = with_examples(&format!("[{EXAMPLE}, {second}]"));
    let error = Cli::new().input("A8.incomplete", spec, None);
    assert!(error.contains("examples[2].then is required"), "{error}");
}

#[test]
fn requires_a_non_empty_list_of_example_mappings() {
    let cli = Cli::new();
    for value in [
        "[]",
        "null",
        "text",
        EXAMPLE,
        "[text]",
        "[[]]",
        "[{}]",
        "[{42: text}]",
    ] {
        cli.invalid(value, &with_examples(value), "examples");
    }
}

#[test]
fn requires_non_blank_text_for_each_example_step() {
    let cli = Cli::new();
    for step in ["given", "when", "then"] {
        for value in [
            "null",
            "true",
            "42",
            "''",
            "'  '",
            r#""\u2003""#,
            "[]",
            "{}",
        ] {
            let second = match step {
                "given" => format!("{{given: {value}, when: I list specs, then: I see one title}}"),
                "when" => {
                    format!("{{given: I have one spec, when: {value}, then: I see one title}}")
                }
                _ => format!("{{given: I have one spec, when: I list specs, then: {value}}}"),
            };
            let spec = with_examples(&format!("[{EXAMPLE}, {second}]"));
            let error = cli.input(&format!("{step}: {value}"), spec, None);
            assert!(error.contains(&format!("examples[2].{step}")), "{error}");
        }
    }
}

#[test]
fn rejects_unknown_or_duplicate_example_steps() {
    let cli = Cli::new();
    for (key, reason) in [("also", "unknown"), (r#""th\u0065n""#, "duplicate")] {
        let item = EXAMPLE.trim_end_matches('}');
        let spec = with_examples(&format!("[{item}, {key}: more}}]"));
        let error = cli.input(key, spec, None);
        assert!(
            error.contains("examples[1]") && error.contains(reason),
            "{error}"
        );
    }
}

#[test]
fn accepts_multiple_examples_with_reordered_steps() {
    let second = "{then: '42', given: My only spec is titled 42, when: I list titles}";
    let spec = with_examples(&format!("[{EXAMPLE}, {second}]"));
    Cli::new().input("A9.listing", spec, Some("SPEC-002"));
}

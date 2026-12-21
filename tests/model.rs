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
        let path = std::env::temp_dir().join(format!(
            "model test {}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        assert!(
            Command::new("git")
                .current_dir(&path)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        Self(path)
    }
    fn put(&self, path: &str, header: &str) {
        let file = self.0.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            file,
            format!("---\nathanor: {{version: 1, {header}}}\n---\nprivate body\n"),
        )
        .unwrap();
    }
    fn item(&self, id: &str, extra: &str) {
        self.put(
            &format!("{id}.md"),
            &format!("id: '{id}', type: custom, title: Work{extra}"),
        );
    }
    fn run(&self, args: &[&str], exit: i32) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_athanor"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(exit), "{out:?}");
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(!err.contains("panicked"));
        if exit == 2 || args == ["model", "missing"] {
            assert!(out.stdout.is_empty() && !err.is_empty());
            if exit == 2 {
                assert!(err.contains("athanor model <root>"));
            }
        } else {
            assert!(err.is_empty());
            assert!(out.stdout.ends_with(b"\n"));
        }
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(!text.contains("private"));
        text
    }
    fn model(&self, exit: i32) -> Value {
        let text = self.run(&["model", "."], exit);
        assert_eq!(text.lines().count(), 1);
        serde_json::from_str(&text).unwrap()
    }
}
#[test]
fn a1_empty_and_isolated() {
    let r = Repo::new();
    assert_eq!(
        r.run(&["model", "."], 0),
        "{\"artefacts\":[],\"relationships\":[],\"diagnostics\":[],\"relationship_diagnostics\":[]}\n"
    );
    r.item("X", ", agents: [private]");
    let m = r.model(0);
    assert_eq!(m["artefacts"][0]["type"], "custom");
    for name in ["relationships", "diagnostics", "relationship_diagnostics"] {
        assert_eq!(m[name], json!([]));
    }
}
#[test]
fn a2_contract() {
    let r = Repo::new();
    r.put("i.md", "id: A, type: intent, title: Deliver");
    r.put(
        "t.md",
        "id: B, type: task, title: Send, parent: A, depends_on: [C]",
    );
    let original = fs::read(r.0.join("t.md")).unwrap();
    let expected = r#"{"artefacts":[{"id":"A","type":"intent","title":"Deliver","status":null,"path":"i.md"},{"id":"B","type":"task","title":"Send","status":null,"path":"t.md"}],"relationships":[{"source":"B","kind":"parent","target":"A"}],"diagnostics":[],"relationship_diagnostics":[{"source":"B","kind":"depends_on","target":"C","code":"unresolved_reference","index":null}]}"#;
    assert_eq!(r.run(&["model", "."], 1), format!("{expected}\n"));
    assert_eq!(original, fs::read(r.0.join("t.md")).unwrap());
}
#[test]
fn a3_forward_links() {
    let r = Repo::new();
    r.put("a/tasks.md","id: T, type: task, title: Send, status: ready, parent: S, depends_on: [D], relates_to: [R]");
    r.put(
        "b/spec.md",
        "id: S, type: specification, title: Delivery, parent: I",
    );
    r.put("z/i.md", "id: I, type: intent, title: Deliver");
    r.put("c/d.md", "id: D, type: task, title: Store");
    r.put("d/r.md", "id: R, type: review, title: Check");
    let v = r.model(0);
    assert_eq!(
        v["relationships"],
        json!([
 {"source":"S","kind":"parent","target":"I"},
 {"source":"T","kind":"depends_on","target":"D"},
 {"source":"T","kind":"parent","target":"S"},
 {"source":"T","kind":"relates_to","target":"R"}])
    );
    assert_eq!(v["artefacts"][4]["status"], "ready");
}
#[test]
fn a4_stability() {
    let a = Repo::new();
    let b = Repo::new();
    a.item("A", ", depends_on: [C, B]");
    a.item("B", "");
    a.item("C", "");
    b.item("C", "");
    b.item("B", "");
    b.item("A", ", depends_on: [B, C]");
    let expected = a.run(&["model", "."], 0);
    assert_eq!(expected, b.run(&["model", "."], 0));
    fs::rename(b.0.join("C.md"), b.0.join("new path.MD")).unwrap();
    assert_eq!(
        expected.replace("C.md", "new path.MD"),
        b.run(&["model", "."], 0)
    );
}
#[test]
fn a5_normalise() {
    let r = Repo::new();
    r.item(
        "A",
        ", parent: ' B ', depends_on: [b, ' B ', B, b], relates_to: []",
    );
    r.item("B", ", depends_on: []");
    let m = r.model(1);
    assert_eq!(
        m["relationships"],
        json!([{"source":"A","kind":"depends_on","target":"B"},{"source":"A","kind":"parent","target":"B"}])
    );
    assert_eq!(
        m["relationship_diagnostics"],
        json!([{"source":"A","kind":"depends_on","target":"b","code":"unresolved_reference","index":null}])
    );
}
#[test]
fn a6_bad_shapes() {
    let r = Repo::new();
    r.item(
        "A",
        ", parent: null, depends_on: private, relates_to: [' ', B, 42]",
    );
    r.item("B", "");
    let m = r.model(1);
    assert_eq!(
        m["relationships"],
        json!([{"source":"A","kind":"relates_to","target":"B"}])
    );
    let expected:Vec<_>=[("depends_on",None),("parent",None),("relates_to",Some(0)),("relates_to",Some(2))].into_iter().map(|(kind,index)|json!({"source":"A","kind":kind,"target":null,"code":"invalid_relationship","index":index})).collect();
    assert_eq!(m["relationship_diagnostics"], json!(expected));
    assert_eq!(m["artefacts"].as_array().unwrap().len(), 2);
}
#[test]
fn a7_excluded_sources() {
    let r = Repo::new();
    r.item("A", ", depends_on: [B, C, D]");
    r.item("B", ", parent: A");
    r.put(
        "other.md",
        "id: B, type: task, title: Second, parent: missing",
    );
    r.put("bad.md", "id: C, title: Broken, parent: A");
    let v = r.model(1);
    let scan: Value = serde_json::from_str(&r.run(&["scan", "."], 1)).unwrap();
    assert_eq!(v["diagnostics"], scan["diagnostics"]);
    assert_eq!(v["artefacts"], scan["artefacts"]);
    assert_eq!(v["diagnostics"].as_array().unwrap().len(), 3);
    assert_eq!(v["relationships"], json!([]));
    let ds = v["relationship_diagnostics"].as_array().unwrap();
    assert_eq!(ds.len(), 3);
    for (d, target) in ds.iter().zip(["B", "C", "D"]) {
        assert_eq!(d["target"], target);
        assert_eq!(d["code"], "unresolved_reference");
    }
}
#[test]
fn a8_self() {
    let r = Repo::new();
    r.item("A", ", parent: A, depends_on: [A,A], relates_to: [A,' A ']");
    let m = r.model(1);
    assert_eq!(m["relationships"], json!([]));
    let ds = m["relationship_diagnostics"].as_array().unwrap();
    assert_eq!(ds.len(), 3);
    for (d, k) in ds.iter().zip(["depends_on", "parent", "relates_to"]) {
        assert_eq!(d["code"], "self_reference");
        assert_eq!(d["kind"], k);
    }
}
#[test]
fn a9_cycles() {
    let r = Repo::new();
    r.item("A", ", parent: B, depends_on: [B,C]");
    r.item("B", ", parent: C, depends_on: [A]");
    r.item("C", ", parent: A, depends_on: [B, E]");
    r.item("D", ", depends_on: [A]");
    r.item("E", "");
    let v = r.model(1);
    assert_eq!(v["relationships"].as_array().unwrap().len(), 9);
    let d = v["relationship_diagnostics"].as_array().unwrap();
    let expected = [
        ("A", "depends_on", "B"),
        ("A", "depends_on", "C"),
        ("A", "parent", "B"),
        ("B", "depends_on", "A"),
        ("B", "parent", "C"),
        ("C", "depends_on", "B"),
        ("C", "parent", "A"),
    ];
    assert_eq!(d.len(), expected.len());
    for (item, (source, kind, target)) in d.iter().zip(expected) {
        let code = if kind == "parent" {
            "parent_cycle"
        } else {
            "dependency_cycle"
        };
        assert_eq!(
            item,
            &json!({"source":source,"kind":kind,"target":target,"code":code,"index":null})
        );
    }
}
#[test]
fn a10_long_chain_and_mixed_loops() {
    let r = Repo::new();
    r.item("T0000", ", parent: T0001, relates_to: [T0001]");
    r.item(
        "T0001",
        ", parent: T0002, depends_on: [T0000], relates_to: [T0000]",
    );
    for n in 2..1999 {
        r.item(&format!("T{n:04}"), &format!(", parent: T{:04}", n + 1));
    }
    r.item("T1999", "");
    let v = r.model(0);
    assert_eq!(v["relationships"].as_array().unwrap().len(), 2002);
    assert_eq!(v["relationship_diagnostics"], json!([]));
}
#[test]
fn a11_arguments() {
    let r = Repo::new();
    for args in [
        vec!["model"],
        vec!["model", ""],
        vec!["model", ".", "extra"],
    ] {
        r.run(&args, 2);
    }
    r.run(&["model", "missing"], 1);
}
#[test]
fn a12_scan_unchanged() {
    let r = Repo::new();
    r.item("A", "");
    let scan = r.run(&["scan", "."], 0);
    r.item("A", ", parent: [], relates_to: private");
    assert_eq!(r.run(&["scan", "."], 0), scan);
    assert_eq!(
        r.model(1)["relationship_diagnostics"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

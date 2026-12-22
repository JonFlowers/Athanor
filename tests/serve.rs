#![forbid(unsafe_code)]
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
const CLI: &str = env!("CARGO_BIN_EXE_athanor");
const MODEL: &str = "X-Athanor-Request: model\r\n";

struct Checkout(PathBuf);
impl Checkout {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "serve test {}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let repo = Self(path);
        repo.git(&["init", "-q"]);
        repo
    }
    fn git(&self, args: &[&str]) {
        assert!(
            Command::new("git")
                .current_dir(&self.0)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
}
impl Drop for Checkout {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
struct Server {
    child: Child,
    host: String,
}
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Server {
    fn start(path: &Path, assigned: bool) -> Self {
        Self::with_options(path, assigned, &[])
    }
    fn with_options(path: &Path, assigned: bool, options: &[&str]) -> Self {
        let mut cmd = Command::new(CLI);
        cmd.arg("serve").arg(path).args(options);
        if assigned {
            cmd.args(["--port", "0"]);
        }
        let mut server = Self {
            child: cmd.stdout(Stdio::piped()).spawn().unwrap(),
            host: String::new(),
        };
        let stdout = server.child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(BufReader::new(stdout).lines().next());
        });
        let line = rx
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
            .expect("no readiness URL")
            .unwrap();
        assert!(
            line.starts_with("http://127.0.0.1:") && line.ends_with('/'),
            "{line}"
        );
        server.host = line[7..line.len() - 1].into();
        if !assigned {
            assert_eq!(server.host, "127.0.0.1:4173");
        }
        server
    }
    fn request(
        &self,
        method: &str,
        path: &str,
        host: &str,
        headers: &str,
        expected: u16,
    ) -> (String, String) {
        let mut socket = TcpStream::connect(&self.host).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(
            socket,
            "{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n{headers}\r\n"
        )
        .unwrap();
        let mut response = String::new();
        socket.read_to_string(&mut response).unwrap();
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        assert_eq!(
            head.split_whitespace().nth(1).unwrap(),
            expected.to_string(),
            "{head}"
        );
        let head = head.to_lowercase();
        assert!(head.contains("cross-origin-resource-policy: same-origin"));
        assert!(!head.contains("access-control-allow-origin"));
        (head, body.into())
    }
    fn get(&self, path: &str, code: u16) -> (String, String) {
        self.request("GET", path, &self.host, MODEL, code)
    }
}

#[test]
fn a1_linked_worktree_and_assets() {
    let repo = Checkout::new();
    repo.git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.org",
        "-c",
        "commit.gpgSign=false",
        "commit",
        "-qm",
        "initial",
        "--allow-empty",
    ]);
    let linked = repo.0.join("linked checkout");
    repo.git(&[
        "worktree",
        "add",
        "-q",
        "--detach",
        linked.to_str().unwrap(),
    ]);
    let s = Server::start(&linked, true);
    let (head, page) = s.get("/", 200);
    assert!(head.contains("content-security-policy:") && head.contains("frame-ancestors 'none'"));
    assert!(page.contains("dashboard.js") && page.contains("dashboard.css"));
    for path in ["/dashboard.js", "/dashboard.css"] {
        assert!(!s.get(path, 200).1.is_empty());
    }
    s.get("/api/model", 200);
}
#[test]
#[ignore = "requires exclusive use of default port 4173"]
fn a1_default_port() {
    let repo = Checkout::new();
    Server::start(&repo.0, false).get("/", 200);
}
#[test]
fn a2_arguments() {
    let repo = Checkout::new();
    let occupied = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = occupied.local_addr().unwrap().port().to_string();
    for (args, code) in [
        (vec![], 2),
        (vec![""], 2),
        (vec!["missing"], 1),
        (vec!["--bad"], 2),
        (vec![".", "extra"], 2),
        (vec![".", "--agents", "--agents"], 2),
        (vec![".", "--github", "bad/repo/host"], 2),
        (vec![".", "--github", "x/y", "--github", "a/b"], 2),
        (vec![".", "--codex-socket"], 2),
        (vec![".", "--codex-socket", "relative"], 2),
        (vec![".", "--codex-socket", "ws://localhost"], 2),
        (vec![".", "--agents", "--codex-socket", "/a"], 2),
        (vec![".", "--port"], 2),
        (vec![".", "--port", "65536"], 2),
        (vec![".", "--port", "+1"], 2),
        (vec![".", "--bad", "1234"], 2),
        (vec![".", "--port", &port], 1),
    ] {
        let out = Command::new(CLI)
            .current_dir(&repo.0)
            .arg("serve")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        assert!(out.stdout.is_empty() && !out.stderr.is_empty());
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(!err.contains("panicked"));
        if code == 2 {
            assert!(err.contains("athanor serve"));
        }
    }
}
#[test]
fn a3_a8_fresh_partial_and_recovery() {
    let repo = Checkout::new();
    let file = repo.0.join("one.md");
    fs::write(&file, "---\nathanor: {}\n---\n").unwrap();
    let s = Server::start(&repo.0, true);
    for (header, exit) in [
        ("{}", 1),
        ("{version: 1, id: A, title: Alpha, type: custom}", 0),
        (
            "{version: 1, id: B, title: Beta, type: custom, parent: A}",
            1,
        ),
    ] {
        let input = format!("---\nathanor: {header}\n---\nPRIVATE_BODY");
        fs::write(&file, &input).unwrap();
        let cli = Command::new(CLI)
            .arg("model")
            .arg(&repo.0)
            .output()
            .unwrap();
        assert_eq!(cli.status.code(), Some(exit));
        let (head, body) = s.get("/api/model", 200);
        assert!(head.contains("application/json") && head.contains("cache-control: no-store"));
        assert_eq!(body.trim(), String::from_utf8(cli.stdout).unwrap().trim());
        assert!(!body.contains("PRIVATE_BODY"));
        assert_eq!(fs::read_to_string(&file).unwrap(), input);
    }
    let git = repo.0.join(".git");
    let saved = repo.0.join("saved");
    fs::rename(&git, &saved).unwrap();
    let (_, body) = s.get("/api/model", 503);
    assert!(serde_json::from_str::<serde_json::Value>(&body).unwrap()["error"].is_string());
    assert!(!body.contains(repo.0.to_str().unwrap()) && !body.contains("fatal:"));
    fs::rename(saved, git).unwrap();
    s.get("/api/model", 200);
}
#[test]
fn a10_restricted_routes() {
    let repo = Checkout::new();
    let s = Server::start(&repo.0, true);
    for path in [
        "/.git/config",
        "/../README.md",
        "/api/model?root=/",
        "/?file=anything",
    ] {
        s.get(path, 404);
    }
    for method in ["POST", "PUT", "OPTIONS", "DELETE", "HEAD"] {
        s.request(method, "/api/model", &s.host, MODEL, 405);
    }
    for header in [
        "",
        "X-Athanor-Request: invalid\r\n",
        "Sec-Fetch-Site: cross-site\r\n",
        "X-Athanor-Request: model\r\nOrigin: https://example.org\r\n",
        "X-Athanor-Request: model\r\nHost: example.org\r\n",
    ] {
        s.request("GET", "/api/model", &s.host, header, 403);
    }
    s.request("GET", "/", "example.org", "", 403);
    s.request(
        "GET",
        "/api/model",
        &s.host,
        &format!("{MODEL}Origin: http://{}\r\n", s.host),
        200,
    );
}

#[test]
fn assignments_and_snapshot_isolation() {
    let repo = Checkout::new();
    let plain = Server::start(&repo.0, true);
    let s = Server::with_options(&repo.0, true, &["--agents"]);
    for path in ["/api/project", "/api/agents"] {
        plain.get(path, 404);
        s.request("GET", path, &s.host, "", 403);
        s.request(
            "GET",
            path,
            &s.host,
            &format!("{MODEL}Origin: https://example.org\r\n"),
            403,
        );
        s.request("POST", path, &s.host, MODEL, 405);
    }
    let file = repo.0.join("task.md");
    fs::write(
        &file,
        r#"---
athanor:
  version: 1
  id: T
  type: task
  title: Test
  agents:
    - INVALID
    - {provider: other}
    - {provider: codex, thread_id: ' PRIVATE ', role: ' Review '}
    - {provider: codex, thread_id: PRIVATE, role: duplicate}
    - {provider: codex, thread_id: other, role: 2}
---
"#,
    )
    .unwrap();
    let project = || {
        let (head, body) = s.get("/api/project", 200);
        assert!(head.contains("no-store"));
        assert!(!body.contains("PRIVATE") && !body.contains("INVALID"));
        serde_json::from_str::<serde_json::Value>(&body).unwrap()
    };
    let first = project();
    assert_eq!(
        first["model"],
        serde_json::from_str::<serde_json::Value>(&s.get("/api/model", 200).1).unwrap()
    );
    assert_eq!(
        first["assignments"],
        serde_json::json!([{"source":"T","role":"Review","provider":"codex"}])
    );
    assert_eq!(first["polling_enabled"], false);
    assert_eq!(first["assignment_diagnostics"][0]["index"], 0);
    assert_eq!(first["assignment_diagnostics"][1]["index"], 4);
    let header = format!(
        "{MODEL}X-Athanor-Snapshot: {}\r\n",
        first["snapshot"].as_str().unwrap()
    );
    fs::remove_file(file).unwrap();
    assert_eq!(project()["assignments"], serde_json::json!([]));
    let (_, body) = s.request("GET", "/api/agents", &s.host, &header, 200);
    assert!(body.contains("Review") && body.contains("unavailable") && !body.contains("PRIVATE"));
    for _ in 0..15 {
        project();
    }
    s.request("GET", "/api/agents", &s.host, &header, 409);
}

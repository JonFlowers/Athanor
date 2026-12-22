use crate::{agents::Service, scan};
use std::{
    ffi::OsString,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::ExitCode,
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

enum Agents {
    Disabled,
    Declared,
    Socket(PathBuf),
}
struct Options {
    port: u16,
    mode: Agents,
    repo: Option<String>,
    history: bool,
    projects: Vec<(String, PathBuf)>,
}
fn options(args: &[OsString]) -> Option<(&Path, Options)> {
    let mut repo = None;
    let mut history = false;
    let mut projects: Vec<(String, PathBuf)> = Vec::new();
    let (root, mut rest) = args.split_first()?;
    let mut port = None;
    let mut mode = Agents::Disabled;
    while let Some((flag, tail)) = rest.split_first() {
        rest = tail;
        match flag.to_str()? {
            "--port" if port.is_none() => {
                let (value, tail) = rest.split_first()?;
                let digits = value.to_str()?;
                if !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                port = Some(digits.parse().ok()?);
                rest = tail;
            }
            "--project" if projects.len() < 15 => {
                let (value, tail) = rest.split_first()?;
                let (name, path) = value.to_str()?.split_once('=')?;
                let name = name.trim();
                if name.is_empty()
                    || path.is_empty()
                    || name.len() > 80
                    || name.contains(['/', '\\'])
                    || name.chars().any(char::is_control)
                    || name.eq_ignore_ascii_case("Main")
                    || projects.iter().any(|(n, _)| n.eq_ignore_ascii_case(name))
                {
                    return None;
                }
                projects.push((name.to_owned(), path.into()));
                rest = tail;
            }
            "--history" if !history => history = true,
            "--github" if repo.is_none() => {
                let (value, tail) = rest.split_first()?;
                let value = value.to_str()?;
                if !crate::delivery::valid_repo(value) {
                    return None;
                }
                repo = Some(value.to_owned());
                rest = tail;
            }
            "--agents" if matches!(mode, Agents::Disabled) => mode = Agents::Declared,
            "--codex-socket" if matches!(mode, Agents::Disabled) => {
                let (value, tail) = rest.split_first()?;
                let path = PathBuf::from(value);
                if !path.is_absolute() {
                    return None;
                }
                mode = Agents::Socket(path);
                rest = tail;
            }
            _ => return None,
        }
    }
    if root.is_empty() || root.as_encoded_bytes().starts_with(b"-") {
        return None;
    }
    Some((
        Path::new(root),
        Options {
            port: port.unwrap_or(4173),
            mode,
            history,
            projects,
            repo,
        },
    ))
}

pub fn run(args: &[OsString]) -> ExitCode {
    let Some((root, options)) = options(args) else {
        let _ = writeln!(
            io::stderr(),
            "Usage: athanor serve <root> [--port <number>] [--project NAME=PATH] [--history] [--github OWNER/REPO] [--agents | --codex-socket <absolute-path>]"
        );
        return ExitCode::from(2);
    };
    match serve(root, options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(io::stderr(), "Cannot serve {}: {e}", root.display());
            ExitCode::FAILURE
        }
    }
}

struct Project {
    name: String,
    root: PathBuf,
    key: String,
    service: Option<Arc<Service>>,
    pinned: bool,
}

impl Project {
    fn unchanged(&self) -> bool {
        !self.pinned || crate::checkout::identity(&self.root).is_ok_and(|key| key == self.key)
    }
}

fn register(root: &Path, options: Options) -> io::Result<Vec<Arc<Project>>> {
    let Options {
        projects,
        mode,
        history,
        repo,
        ..
    } = options;
    let portfolio = !projects.is_empty();
    let assignments = !matches!(mode, Agents::Disabled);
    let mut registered: Vec<Arc<Project>> = Vec::new();
    let all = std::iter::once(("Main".to_owned(), root.to_path_buf())).chain(projects);
    for (index, (name, path)) in all.enumerate() {
        let root = path.canonicalize()?;
        let pinned = portfolio || history;
        let key = if pinned {
            crate::checkout::identity(&root)?
        } else {
            String::new()
        };
        // A parent Git index can still track files inside a nested checkout.
        // Never allow the parent service to query those references as its own.
        if portfolio
            && registered
                .iter()
                .any(|p| p.root.starts_with(&root) || root.starts_with(&p.root) || p.key == key)
        {
            return Err(io::Error::other(
                "Project roots must be distinct and non-overlapping",
            ));
        }
        scan::check_root(&root)?;
        let service = if !assignments && repo.is_none() && !history && !portfolio {
            None
        } else {
            let socket = match &mode {
                Agents::Socket(p) if index == 0 => Some(p.clone()),
                _ => None,
            };
            let mut service = Service::new(&root, socket);
            service.assignments = assignments;
            if index == 0 {
                service.repo = repo.clone()
            }
            if history {
                service.history = Some(key.clone())
            }
            Some(Arc::new(service))
        };
        registered.push(Arc::new(Project {
            name,
            root,
            key,
            service,
            pinned,
        }));
    }
    Ok(registered)
}

fn serve(root: &Path, options: Options) -> io::Result<()> {
    let port = options.port;
    let projects = register(root, options)?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    let authority = listener.local_addr()?.to_string();
    // Bound concurrent connections, including speculative browser connections.
    // Workers wait for sockets until the sender drops, also on startup failure.
    let (sender, incoming) = mpsc::sync_channel::<TcpStream>(4);
    let incoming = Mutex::new(incoming);
    thread::scope(|scope| {
        let queue = sender;
        for _ in 0..4 {
            thread::Builder::new().spawn_scoped(scope, || {
                loop {
                    let connection = incoming.lock().unwrap_or_else(|e| e.into_inner()).recv();
                    let Ok(mut stream) = connection else { break };
                    // A disconnected client must not stop the other workers.
                    let _ = handle(&mut stream, &authority, &projects);
                }
            })?;
        }
        {
            let mut stdout = io::stdout().lock();
            writeln!(stdout, "http://{authority}/")?;
            stdout.flush()?;
        }
        for connection in listener.incoming() {
            match connection {
                Ok(stream) => queue
                    .send(stream)
                    .map_err(|_| io::Error::other("HTTP workers stopped"))?,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    })
}

const TIMEOUT: Duration = Duration::from_secs(5);
fn handle(stream: &mut TcpStream, authority: &str, projects: &[Arc<Project>]) -> io::Result<()> {
    stream.set_write_timeout(Some(TIMEOUT))?;
    let start = Instant::now();
    let mut buf = [0; 16384];
    let mut len = 0;
    loop {
        if len == buf.len() {
            return error(stream, "431 Request Header Fields Too Large");
        }
        let remaining = TIMEOUT.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Ok(());
        }
        stream.set_read_timeout(Some(remaining))?;
        let n = stream.read(&mut buf[len..])?;
        if n == 0 {
            return Ok(());
        }
        len += n;
        let mut headers = [httparse::EMPTY_HEADER; 64];
        let mut req = httparse::Request::new(&mut headers);
        match req.parse(&buf[..len]) {
            Ok(httparse::Status::Partial) => continue,
            Ok(httparse::Status::Complete(_)) => {
                return route(stream, authority, projects, &req);
            }
            Err(_) => return error(stream, "400 Bad Request"),
        }
    }
}

fn route(
    stream: &mut TcpStream,
    authority: &str,
    projects: &[Arc<Project>],
    req: &httparse::Request<'_, '_>,
) -> io::Result<()> {
    let matches_header = |name: &str, expected: &str, required: bool| {
        let mut values = req
            .headers
            .iter()
            .filter(|h| h.name.eq_ignore_ascii_case(name));
        match values.next() {
            Some(h) => h.value == expected.as_bytes() && values.next().is_none(),
            None => !required,
        }
    };
    let origin = if authority == "127.0.0.1:80" {
        "http://127.0.0.1".to_owned()
    } else {
        format!("http://{authority}")
    };
    if !(matches_header("Host", authority, true)
        || (authority == "127.0.0.1:80" && matches_header("Host", "127.0.0.1", true)))
        || !matches_header("Origin", &origin, false)
    {
        return error(stream, "403 Forbidden");
    }
    if req.method != Some("GET") {
        return error(stream, "405 Method Not Allowed");
    }
    let portfolio = projects.len() > 1;
    if req.path == Some("/api/portfolio") && portfolio {
        if !matches_header("X-Athanor-Request", "model", true) {
            return error(stream, "403 Forbidden");
        }
        let items = projects
            .iter()
            .map(|p| serde_json::json!({"name":p.name,"key":p.key}))
            .collect::<Vec<_>>();
        return respond(
            stream,
            "200 OK",
            "application/json",
            serde_json::json!({"projects":items}).to_string().as_bytes(),
        );
    }
    // Select only pre-registered checkouts. User input never becomes a path.
    let page_key = req.path.and_then(|p| p.strip_prefix("/project/"));
    let header = req
        .headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case("X-Athanor-Project"));
    let project = if page_key.is_some() || header.is_some() {
        let key = page_key.or_else(|| header.and_then(|h| std::str::from_utf8(h.value).ok()));
        let Some(p) = projects.iter().find(|p| {
            portfolio
                && Some(p.key.as_str()) == key
                && matches_header("X-Athanor-Project", &p.key, false)
        }) else {
            return error(stream, "404 Not Found");
        };
        p
    } else {
        &projects[0]
    };
    let root = &project.root;
    let agents = project.service.as_ref();
    match req.path {
        Some(path) if (path == "/" || page_key.is_some()) && agents.is_some() => {
            let mut attrs = String::from("<body data-project");
            if agents.unwrap().assignments {
                attrs.push_str(" data-agents")
            }
            if portfolio {
                attrs.push_str(" data-portfolio")
            }
            attrs.push('>');
            respond(
                stream,
                "200 OK",
                "text/html; charset=utf-8",
                include_str!("dashboard/index.html")
                    .replace("<body>", &attrs)
                    .as_bytes(),
            )
        }
        Some("/") => respond(
            stream,
            "200 OK",
            "text/html; charset=utf-8",
            include_bytes!("dashboard/index.html"),
        ),
        Some("/dashboard.css") => respond(
            stream,
            "200 OK",
            "text/css; charset=utf-8",
            include_bytes!("dashboard/dashboard.css"),
        ),
        Some("/dashboard.js") => respond(
            stream,
            "200 OK",
            "text/javascript; charset=utf-8",
            concat!(
                include_str!("dashboard/portfolio.js"),
                "\n",
                include_str!("dashboard/activity.js"),
                "\n",
                include_str!("dashboard/delivery.js"),
                "\n",
                include_str!("dashboard/dashboard.js")
            )
            .as_bytes(),
        ),
        Some("/api/agents" | "/api/delivery") if agents.is_some() => {
            let delivery = req.path == Some("/api/delivery");
            if (!delivery && !agents.unwrap().assignments)
                || (delivery && agents.unwrap().repo.is_none())
            {
                return error(stream, "404 Not Found");
            }
            if !matches_header("X-Athanor-Request", "model", true) {
                return error(stream, "403 Forbidden");
            }
            let Some(key) = req
                .headers
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case("X-Athanor-Snapshot"))
                .and_then(|h| std::str::from_utf8(h.value).ok())
                .filter(|k| matches_header("X-Athanor-Snapshot", k, true))
            else {
                return error(stream, "409 Conflict");
            };
            // Keep the HTTP workers available for Browse even during a slow poll.
            let service = agents.unwrap();
            if Arc::strong_count(service) > 16 {
                return error(stream, "503 Service Unavailable");
            }
            if !project.unchanged() {
                return error(stream, "503 Service Unavailable");
            }
            let selected = Arc::clone(project);
            let service = Arc::clone(service);
            let mut socket = stream.try_clone()?;
            let key = key.to_owned();
            thread::Builder::new().spawn(move || {
                let result = if delivery {
                    service.delivery(&key)
                } else {
                    service.agents(&key)
                };
                if !selected.unchanged() {
                    let _ = error(&mut socket, "503 Service Unavailable");
                    return;
                }
                let _ = match result {
                    Some(body) => respond(&mut socket, "200 OK", "application/json", &body),
                    None => error(&mut socket, "409 Conflict"),
                };
            })?;
            Ok(())
        }
        Some("/api/model") | Some("/api/project")
            if req.path == Some("/api/model") || agents.is_some() =>
        {
            if !matches_header("X-Athanor-Request", "model", true) {
                return error(stream, "403 Forbidden");
            }
            if !project.unchanged() {
                return error(stream, "503 Service Unavailable");
            }
            let result = match (req.path, agents) {
                (Some("/api/project"), Some(service)) => service.project(root),
                _ => scan::model_bytes(root),
            };
            if !project.unchanged() {
                return error(stream, "503 Service Unavailable");
            }
            match result {
                Ok(body) => respond(stream, "200 OK", "application/json", &body),
                Err(e) => {
                    let _ = writeln!(io::stderr(), "Model refresh failed: {e}");
                    respond(
                        stream,
                        "503 Service Unavailable",
                        "application/json",
                        br#"{"error":"Project model unavailable"}"#,
                    )
                }
            }
        }
        _ => error(stream, "404 Not Found"),
    }
}

fn error(stream: &mut TcpStream, status: &str) -> io::Result<()> {
    respond(stream, status, "text/plain", b"")
}
fn respond(stream: &mut TcpStream, status: &str, mime: &str, body: &[u8]) -> io::Result<()> {
    let allow = if status.starts_with("405") {
        "Allow: GET\r\n"
    } else {
        ""
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n\
        Cache-Control: no-store\r\nConnection: close\r\n{allow}\
        X-Content-Type-Options: nosniff\r\nCross-Origin-Resource-Policy: same-origin\r\n\
        Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}

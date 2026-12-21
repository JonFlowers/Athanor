use crate::scan;
use std::{
    ffi::OsString,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::Path,
    process::ExitCode,
    sync::{Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

fn options(args: &[OsString]) -> Option<(&Path, u16)> {
    let (root, port) = match args {
        [root] => (root, 4173),
        [root, flag, value] if flag == "--port" => {
            let digits = value.to_str()?;
            if !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            (root, digits.parse().ok()?)
        }
        _ => return None,
    };
    if root.is_empty() || root.as_encoded_bytes().starts_with(b"-") {
        return None;
    }
    Some((Path::new(root), port))
}

pub fn run(args: &[OsString]) -> ExitCode {
    let Some((root, port)) = options(args) else {
        let _ = writeln!(
            io::stderr(),
            "Usage: athanor serve <root> [--port <number>]"
        );
        return ExitCode::from(2);
    };
    match serve(root, port) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(io::stderr(), "Cannot serve {}: {e}", root.display());
            ExitCode::FAILURE
        }
    }
}

fn serve(root: &Path, port: u16) -> io::Result<()> {
    let root = root.canonicalize()?;
    scan::check_root(&root)?;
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
                    let _ = handle(&mut stream, &authority, &root);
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
fn handle(stream: &mut TcpStream, authority: &str, root: &Path) -> io::Result<()> {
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
            Ok(httparse::Status::Complete(_)) => return route(stream, authority, root, &req),
            Err(_) => return error(stream, "400 Bad Request"),
        }
    }
}

fn route(
    stream: &mut TcpStream,
    authority: &str,
    root: &Path,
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
    match req.path {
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
            include_bytes!("dashboard/dashboard.js"),
        ),
        Some("/api/model") => {
            if !matches_header("X-Athanor-Request", "model", true) {
                return error(stream, "403 Forbidden");
            }
            match scan::model_bytes(root) {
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

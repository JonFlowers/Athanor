use super::{AgentSource, Failure, Observation, Thread};
use rustix::net::{self, AddressFamily, SocketAddrUnix, SocketType};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs,
    io::{self, Read, Write},
    os::unix::{
        fs::{FileTypeExt, MetadataExt},
        net::UnixStream,
    },
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, client::client_with_config, protocol::WebSocketConfig};

pub(super) struct Codex {
    root: PathBuf,
    path: PathBuf,
    original: Option<fs::File>,
}

fn identity(meta: &fs::Metadata) -> (u64, u64) {
    (meta.dev(), meta.ino())
}

impl Codex {
    pub fn new(root: &Path, path: PathBuf) -> Self {
        Self {
            root: root.into(),
            path,
            original: fs::File::open(root).ok(),
        }
    }
    fn unchanged(&self) -> bool {
        let Some(original) = self.original.as_ref().and_then(|f| f.metadata().ok()) else {
            return false;
        };
        self.root
            .symlink_metadata()
            .is_ok_and(|m| m.is_dir() && identity(&m) == identity(&original))
            && self
                .root
                .join(".git")
                .symlink_metadata()
                .is_ok_and(|m| m.is_dir() || m.is_file())
    }
}

struct Checkout {
    root: (u64, u64),
    modules: HashSet<(u64, u64)>,
}
impl Checkout {
    fn load(root: &Path) -> io::Result<Self> {
        let mut modules = HashSet::new();
        for path in crate::scan::gitlinks(root)? {
            match path.metadata() {
                Ok(meta) => {
                    modules.insert(identity(&meta));
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => return Err(e),
            }
        }
        Ok(Self {
            root: identity(&root.metadata()?),
            modules,
        })
    }
}

fn private(path: &Path) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let owner = rustix::process::geteuid().as_raw();
    let parent = fs::symlink_metadata(dir)?;
    let file = fs::symlink_metadata(path)?;
    if parent.uid() != owner
        || parent.mode() & 0o7777 != 0o700
        || !parent.is_dir()
        || !file.file_type().is_socket()
        || file.uid() != owner
        || path.ancestors().any(|p| p.is_symlink())
        || path.canonicalize()? != path
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

// Recompute the remaining budget for every underlying read and write,
// including handshake fragments and unsolicited frames.
struct Timed(UnixStream, Instant);
impl Timed {
    fn remaining(&self) -> io::Result<Duration> {
        self.1
            .checked_duration_since(Instant::now())
            .filter(|t| !t.is_zero())
            .ok_or(io::ErrorKind::TimedOut.into())
    }
}
impl Read for Timed {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.set_read_timeout(Some(self.remaining()?))?;
        self.0.read(buf)
    }
}
impl Write for Timed {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.set_write_timeout(Some(self.remaining()?))?;
        self.0.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

fn connect(path: &Path, deadline: Instant) -> io::Result<Timed> {
    private(path)?;
    let socket = UnixStream::from(net::socket(AddressFamily::UNIX, SocketType::STREAM, None)?);
    socket.set_nonblocking(true)?;
    net::connect(&socket, &SocketAddrUnix::new(path)?)?;
    socket.set_nonblocking(false)?;
    private(path)?;
    Ok(Timed(socket, deadline))
}

struct Client {
    ws: WebSocket<Timed>,
    id: u64,
}
impl Client {
    fn send(&mut self, value: Value) -> Result<(), Failure> {
        self.ws
            .send(Message::text(value.to_string()))
            .map_err(|_| Failure::Unavailable)
    }
    fn call(&mut self, method: &str, params: Value) -> Result<Value, Failure> {
        self.id += 1;
        self.send(json!({"method":method,"params":params,"id":self.id}))?;
        for _ in 0..64 {
            let msg = self.ws.read().map_err(|_| Failure::Unavailable)?;
            let Message::Text(text) = msg else { continue };
            let mut response: Value = serde_json::from_str(&text).map_err(|_| Failure::Protocol)?;
            if response.get("method").is_some() || response["id"] != self.id {
                continue;
            }
            if !response["result"].is_object() || response.get("error").is_some() {
                return Err(Failure::Protocol);
            }
            return Ok(response["result"].take());
        }
        Err(Failure::Protocol)
    }
}

// The project scan already checked the Git root. Walk upwards from the
// resolved directory to reject inner worktrees without invoking foreign Git.
fn belongs(checkout: &Checkout, path: &Path) -> bool {
    if !path.is_absolute() {
        return false;
    }
    let Ok(dir) = path.canonicalize() else {
        return false;
    };
    if !dir.is_dir() {
        return false;
    }

    for p in dir.ancestors() {
        let Ok(info) = p.metadata() else { return false };
        if checkout.modules.contains(&identity(&info)) {
            return false;
        }
        if identity(&info) == checkout.root {
            return true;
        }
        if p.file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case(".git"))
            || !matches!(fs::symlink_metadata(p.join(".git")), Err(e) if e.kind()==io::ErrorKind::NotFound)
        {
            return false;
        }
    }
    false
}

fn classify(status: &Value) -> (&'static str, Vec<&'static str>) {
    let mut reasons = vec![];
    let activity = match status["type"].as_str() {
        Some("active") => {
            let Some(flags) = status["activeFlags"].as_array() else {
                return ("unknown", reasons);
            };
            for (flag, reason) in [
                ("waitingOnApproval", "approval"),
                ("waitingOnUserInput", "input"),
            ] {
                if flags.iter().any(|f| f == flag) {
                    reasons.push(reason);
                }
            }
            if !reasons.is_empty() {
                "waiting"
            } else if flags.is_empty() {
                "working"
            } else {
                "unknown"
            }
        }
        Some("idle") => "idle",
        Some("systemError") => "error",
        _ => "unknown",
    };
    (activity, reasons)
}

fn read_thread(
    client: &mut Client,
    checkout: &Checkout,
    id: &str,
) -> Result<Option<Thread>, Failure> {
    let result = client.call("thread/read", json!({"threadId":id,"includeTurns":false}))?;
    let thread = &result["thread"];
    if thread["id"] != id {
        return Err(Failure::Protocol);
    }
    let cwd = thread["cwd"].as_str().ok_or(Failure::Protocol)?;
    if !belongs(checkout, Path::new(cwd)) {
        return Ok(None);
    }
    let (activity, reasons) = classify(&thread["status"]);
    let field = |key: &str| {
        thread[key]
            .as_str()
            .filter(|s| s.len() <= 512)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
    };
    Ok(Some(Thread {
        id: id.to_owned(),
        activity,
        reasons,
        nickname: field("agentNickname"),
        model: field("model"),
        updated_at: thread["updatedAt"].as_i64(),
    }))
}

impl AgentSource for Codex {
    fn observe(&self) -> Result<Observation, Failure> {
        // Reserve time to return partial results before the service deadline.
        let deadline = Instant::now() + Duration::from_millis(4800);
        if !self.unchanged() {
            return Err(Failure::Unavailable);
        }
        let checkout = Checkout::load(&self.root).map_err(|_| Failure::Unavailable)?;
        let stream = connect(&self.path, deadline).map_err(|_| Failure::Unavailable)?;
        let limits = WebSocketConfig::default()
            .max_message_size(Some(1024 * 1024))
            .max_frame_size(Some(1024 * 1024));
        let (ws, _) = client_with_config("ws://localhost/", stream, Some(limits))
            .map_err(|_| Failure::Unavailable)?;
        let mut client = Client { ws, id: 0 };
        client.call(
            "initialize",
            json!({"clientInfo":{"name":"athanor","version":env!("CARGO_PKG_VERSION")}}),
        )?;
        client.send(json!({"method":"initialized"}))?;
        let mut threads = vec![];
        let mut ids = HashSet::new();
        let mut cursors = HashSet::new();
        let mut cursor = Value::Null;
        let mut truncated = true;
        let mut failed = false;
        'pages: for _ in 0..32 {
            let Ok(page) = client.call("thread/loaded/list", json!({"cursor":cursor,"limit":100}))
            else {
                break;
            };
            let Some(data) = page["data"].as_array() else {
                break;
            };
            for entry in data {
                let Some(id) = entry.as_str().filter(|s| !s.is_empty() && s.len() <= 512) else {
                    failed = true;
                    continue;
                };
                if Instant::now() >= deadline || ids.len() >= 1024 {
                    break 'pages;
                }
                if !ids.insert(id.to_owned()) {
                    continue;
                }
                match read_thread(&mut client, &checkout, id) {
                    Ok(Some(thread)) => threads.push(thread),
                    Ok(None) => (),
                    Err(Failure::Protocol) => failed = true,
                    Err(Failure::Unavailable) => break 'pages,
                }
            }
            match page.get("nextCursor") {
                None | Some(Value::Null) => {
                    truncated = false;
                    break;
                }
                Some(Value::String(next))
                    if !next.is_empty() && next.len() <= 4096 && cursors.insert(next.clone()) =>
                {
                    cursor = json!(next)
                }
                _ => break,
            }
        }
        if !self.unchanged() {
            return Err(Failure::Unavailable);
        }
        let partial = truncated || failed;
        if partial && threads.is_empty() {
            return Err(Failure::Unavailable);
        }
        let order = ["waiting", "working", "error", "unknown", "idle"];
        threads.sort_by(|a, b| {
            let rank = |t: &Thread| order.iter().position(|&s| s == t.activity);
            rank(a).cmp(&rank(b)).then(a.id.cmp(&b.id))
        });
        Ok(Observation { threads, partial })
    }
}

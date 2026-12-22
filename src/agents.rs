//! Join independent repository snapshots to a shared, read-only observation.
#[cfg(unix)]
mod socket;

use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::{HashSet, VecDeque},
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock, Weak, mpsc},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use yaml_rust2::Yaml;

#[derive(Default)]
pub struct Declarations {
    pub github: crate::delivery::References,
    links: Vec<(String, Value)>,
    problems: Vec<Value>,
}

impl Declarations {
    pub fn add(&mut self, source: &str, agents: &Yaml) {
        let Some(items) = agents.as_vec() else {
            self.problems
                .push(json!({"source":source,"code":"invalid_agents","index":null}));
            return;
        };
        let mut seen = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let text = |key: &str| item[key].as_str().map(str::trim).filter(|s| !s.is_empty());
            let provider = item["provider"].as_str();
            if provider.is_some_and(|s| !s.trim().is_empty() && s != "codex") {
                continue;
            }
            let role = text("role");
            let code = if provider != Some("codex") {
                "invalid_provider"
            } else if text("thread_id").is_none() {
                "invalid_thread_id"
            } else if !item["role"].is_badvalue() && role.is_none() {
                "invalid_role"
            } else {
                if let Some(id) = text("thread_id")
                    && seen.insert(id)
                {
                    let mut link = json!({"source":source,"provider":"codex"});
                    if let Some(role) = role {
                        link["role"] = json!(role);
                    }
                    self.links.push((id.to_owned(), link));
                }
                continue;
            };
            self.problems
                .push(json!({"source":source,"index":index,"code":code}));
        }
    }

    fn view(&self, snapshot: &str, threads: &[Thread]) -> Value {
        let verified: HashSet<_> = threads.iter().map(|t| &t.id).collect();
        let links: Vec<_> = self
            .links
            .iter()
            .map(|(id, link)| {
                let mut row = link.clone();
                if verified.contains(id) {
                    row["thread_id"] = json!(id);
                }
                row
            })
            .collect();
        json!({"snapshot":snapshot,"assignments":links,"assignment_diagnostics":self.problems})
    }
}

#[derive(Serialize)]
struct Thread {
    id: String,
    activity: &'static str,
    reasons: Vec<&'static str>,
    nickname: Option<String>,
    model: Option<String>,
    updated_at: Option<i64>,
}

struct Observation {
    threads: Vec<Thread>,
    partial: bool,
}
#[derive(Debug)]
enum Failure {
    Unavailable,
    #[cfg(unix)]
    Protocol,
}
trait AgentSource: Sync + Send {
    fn observe(&self) -> Result<Observation, Failure>;
}

struct Offline;
impl AgentSource for Offline {
    fn observe(&self) -> Result<Observation, Failure> {
        Err(Failure::Unavailable)
    }
}

pub(crate) fn now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

type Reading = Result<Observation, Failure>;
type Poll = OnceLock<(Reading, u128)>;

pub struct Service {
    pub history: Option<String>,
    pub assignments: bool,
    pub repo: Option<String>,
    worker: mpsc::SyncSender<mpsc::Sender<Reading>>,
    enabled: bool,
    snapshots: Mutex<VecDeque<(String, Arc<Declarations>)>>,
    current: Mutex<Weak<Poll>>,
}

impl Service {
    pub fn new(_root: &Path, _path: Option<PathBuf>) -> Self {
        #[cfg(unix)]
        if let Some(path) = _path {
            return Self::with_source(Box::new(socket::Codex::new(_root, path)), true);
        }
        Self::with_source(Box::new(Offline), false)
    }

    fn with_source(source: Box<dyn AgentSource>, enabled: bool) -> Self {
        // One bounded worker also covers operations that have no socket
        // timeout, such as filesystem metadata and Git. A stalled source
        // cannot create an unbounded queue of new observations.
        let (worker, requests) = mpsc::sync_channel::<mpsc::Sender<Reading>>(1);
        let _worker = std::thread::Builder::new()
            .name("agent-source".into())
            .spawn(move || {
                for reply in requests {
                    let _ = reply.send(source.observe());
                }
            });
        Self {
            history: None,
            assignments: true,
            repo: None,
            worker,
            enabled,
            snapshots: Mutex::default(),
            current: Mutex::default(),
        }
    }

    fn check_history(&self, root: &Path) -> io::Result<()> {
        if let Some(key) = &self.history
            && *key != crate::checkout::identity(root)?
        {
            return Err(io::Error::other("checkout changed"));
        }
        Ok(())
    }

    pub fn project(&self, root: &Path) -> io::Result<Vec<u8>> {
        self.check_history(root)?;
        let (model, declared) = crate::scan::project(root)?;
        self.check_history(root)?;
        let key =
            std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), now()).to_string();
        let mut body = if self.assignments {
            declared.view(&key, &[])
        } else {
            json!({"snapshot":key})
        };
        body["history"] = json!(self.history);
        body["github"] = json!(self.repo);
        body["model"] = model;
        body["polling_enabled"] = json!(self.enabled);
        let mut list = self.snapshots.lock().unwrap_or_else(|e| e.into_inner());
        if list.len() == 16 {
            list.pop_front();
        }
        list.push_back((key, Arc::new(declared)));
        drop(list);
        Ok(serde_json::to_vec(&body)?)
    }

    fn observe(&self) -> Reading {
        let (reply, result) = mpsc::channel();
        self.worker
            .try_send(reply)
            .map_err(|_| Failure::Unavailable)?;
        result
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| Failure::Unavailable)?
    }

    fn snapshot(&self, key: &str) -> Option<Arc<Declarations>> {
        Some(
            self.snapshots
                .lock()
                .ok()?
                .iter()
                .find(|(id, _)| id == key)?
                .1
                .clone(),
        )
    }
    pub fn delivery(&self, key: &str) -> Option<Vec<u8>> {
        Some(
            self.snapshot(key)?
                .github
                .evidence(self.repo.as_ref()?, key),
        )
    }
    pub fn agents(&self, key: &str) -> Option<Vec<u8>> {
        let declarations = self.snapshot(key)?;
        // Only overlapping calls own the same cell. Never reuse a previous
        // result on Retry, or hold a snapshot lock across socket I/O.
        let poll = {
            let mut weak = self.current.lock().ok()?;
            match weak.upgrade() {
                Some(p) if p.get().is_none() => p,
                _ => {
                    let p = Arc::new(Poll::new());
                    *weak = Arc::downgrade(&p);
                    p
                }
            }
        };
        let (reading, stamp) = poll.get_or_init(|| (self.observe(), now()));
        let (threads, coverage, observed) = match reading {
            Ok(batch) => (
                batch.threads.as_slice(),
                if batch.partial { "partial" } else { "complete" },
                Some(stamp),
            ),
            Err(_) => (&[][..], "unavailable", None),
        };
        let mut body = declarations.view(key, threads);
        body["coverage"] = json!(coverage);
        body["observed_at"] = json!(observed);
        body["threads"] = json!(threads);
        serde_json::to_vec(&body).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake;
    impl AgentSource for Fake {
        fn observe(&self) -> Result<Observation, Failure> {
            Ok(Observation {
                threads: vec![],
                partial: false,
            })
        }
    }

    #[test]
    fn empty_observation_and_missing_source_are_distinct() {
        for (source, expected) in [
            (Box::new(Fake) as Box<dyn AgentSource>, "complete"),
            (Box::new(Offline), "unavailable"),
        ] {
            let service = Service::with_source(source, true);
            service
                .snapshots
                .lock()
                .unwrap()
                .push_back(("test".into(), Arc::default()));
            let body: Value = serde_json::from_slice(&service.agents("test").unwrap()).unwrap();
            assert_eq!(body["coverage"], expected);
            assert_eq!(body["observed_at"].is_null(), expected == "unavailable");
        }
    }
}

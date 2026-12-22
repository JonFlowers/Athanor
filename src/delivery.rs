//! Fetch repository-scoped evidence in a single bounded, read-only operation.
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::Read,
    process::{Command, Stdio},
    sync::{OnceLock, mpsc},
    thread,
    time::Duration,
};
use yaml_rust2::Yaml;

pub fn valid_repo(value: &str) -> bool {
    let Some((owner, name)) = value.split_once('/') else {
        return false;
    };
    [owner, name].iter().all(|part| {
        !part.is_empty()
            && part.len() <= 100
            && !matches!(*part, "." | "..")
            && part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
    }) && owner
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

#[derive(Default)]
pub struct References {
    by_number: BTreeMap<i32, Vec<String>>,
    invalid: Vec<String>,
    evidence: OnceLock<Vec<u8>>,
}

impl References {
    pub fn add(&mut self, source: &str, field: &Yaml) {
        if field.as_hash().is_some() && field["pull_request"].is_badvalue() {
            return;
        }
        match field["pull_request"]
            .as_i64()
            .and_then(|n| i32::try_from(n).ok())
            .filter(|n| *n > 0)
        {
            Some(n) => self.by_number.entry(n).or_default().push(source.into()),
            None => self.invalid.push(source.into()),
        }
    }

    pub fn evidence(&self, repo: &str, key: &str) -> Vec<u8> {
        self.evidence.get_or_init(|| self.fetch(repo, key)).clone()
    }

    fn fetch(&self, repo: &str, key: &str) -> Vec<u8> {
        let mut query = String::from(
            "query($owner:String!,$repo:String!){repository(owner:$owner,name:$repo){nameWithOwner ",
        );
        for n in self.by_number.keys().take(12) {
            query.push_str(&format!("p{n}:pullRequest(number:{n})"));
            query.push_str(FIELDS);
        }
        query.push_str("}}");
        let result = if self.by_number.is_empty() {
            None
        } else {
            request(repo, &query)
        };
        let repository = result
            .as_ref()
            .map(|r| &r["data"]["repository"])
            .filter(|r| {
                r["nameWithOwner"]
                    .as_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case(repo))
            });
        let mut complete = 0;
        let mut available = 0;
        let mut pulls = Vec::new();
        for (i, (number, sources)) in self.by_number.iter().enumerate() {
            let row = repository
                .filter(|_| i < 12)
                .and_then(|r| summarise(*number, &r[format!("p{number}")]));
            let mut view = if let Some(row) = row {
                available += 1;
                if row["partial"] == false {
                    complete += 1;
                }
                row
            } else {
                json!({"state":"UNAVAILABLE"})
            };
            view["number"] = json!(number);
            view["sources"] = json!(sources);
            pulls.push(view);
        }
        let coverage = if complete == pulls.len() {
            "complete"
        } else if available == 0 {
            "unavailable"
        } else {
            "partial"
        };
        let checked = (available > 0).then(crate::agents::now);
        json!({"snapshot":key,"repo":repo,"coverage":coverage,"observed_at":checked,"pulls":pulls,"invalid":self.invalid}).to_string().into_bytes()
    }
}

const FIELDS: &str = r#"{number state isDraft headRefName baseRefName headRefOid
 reviews(first:30){totalCount nodes{state commit{oid}}}
 commits(last:1){nodes{commit{oid statusCheckRollup{contexts(first:30){totalCount nodes{
 __typename ... on CheckRun{status conclusion} ... on StatusContext{state}
 }}}}}}} "#;

fn request(repo: &str, query: &str) -> Option<Value> {
    let (owner, name) = repo.split_once('/')?;
    // Resolve only from the operator's absolute PATH entries. In particular,
    // do not allow a Windows checkout's gh.exe to shadow the installed CLI.
    let executable = std::env::split_paths(&std::env::var_os("PATH")?)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(if cfg!(windows) { "gh.exe" } else { "gh" }))
        .find(|path| path.is_file())?;
    let mut child = Command::new(executable)
        .args([
            "api",
            "graphql",
            "--hostname",
            "github.com",
            "-f",
            &format!("owner={owner}"),
            "-f",
            &format!("repo={name}"),
            "-f",
            &format!("query={query}"),
        ])
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let pipe = child.stdout.take()?;
    let (tx, rx) = mpsc::channel();
    const LIMIT: u64 = 2 * 1024 * 1024;
    let reader = thread::Builder::new().spawn(move || {
        let mut buf = Vec::new();
        if pipe.take(LIMIT + 1).read_to_end(&mut buf).is_ok() && buf.len() <= LIMIT as usize {
            let _ = tx.send(buf);
        }
    });
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    let bytes = rx.recv_timeout(Duration::from_secs(10)).ok();
    while reader.is_ok() && bytes.is_some() && std::time::Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => {
                let data: Value = serde_json::from_slice(bytes.as_ref()?).ok()?;
                return data.get("errors").is_none().then_some(data);
            }
            Ok(Some(_)) => return None,
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(_) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

fn page(data: &Value) -> Option<(&[Value], bool)> {
    let nodes = data["nodes"].as_array()?;
    let total = data["totalCount"].as_u64()?;
    Some((nodes, nodes.len() as u64 != total))
}

fn count(map: &mut BTreeMap<String, usize>, value: &Value) -> Option<()> {
    let label = value.as_str()?;
    if label.is_empty() || !label.bytes().all(|b| b.is_ascii_uppercase() || b == b'_') {
        return None;
    }
    *map.entry(label.into()).or_default() += 1;
    Some(())
}

fn summarise(n: i32, pr: &Value) -> Option<Value> {
    let head = pr["headRefOid"].as_str()?;
    let commit = &pr["commits"]["nodes"][0]["commit"];
    if pr["number"] != n
        || head.len() != 40
        || !head.bytes().all(|b| b.is_ascii_hexdigit())
        || commit["oid"] != head
    {
        return None;
    }
    let state = match pr["state"].as_str()? {
        "OPEN" if pr["isDraft"].as_bool()? => "DRAFT",
        state @ ("OPEN" | "MERGED" | "CLOSED") => state,
        _ => return None,
    };
    let (events, mut partial) = page(&pr["reviews"])?;
    let mut reviews = BTreeMap::new();
    let mut earlier = 0;
    for review in events {
        match review["commit"]["oid"].as_str() {
            Some(rev) if rev == head => count(&mut reviews, &review["state"])?,
            Some(_) => earlier += 1,
            None => partial = true,
        }
    }
    let mut checks = BTreeMap::new();
    let rollup = commit.get("statusCheckRollup")?;
    if !rollup.is_null() {
        let (nodes, more) = page(&rollup["contexts"])?;
        partial |= more;
        for node in nodes {
            let result = match node["__typename"].as_str()? {
                "CheckRun" if node["status"] == "COMPLETED" => &node["conclusion"],
                "CheckRun" => &node["status"],
                "StatusContext" => &node["state"],
                _ => {
                    partial = true;
                    continue;
                }
            };
            count(&mut checks, result)?;
        }
    }
    let branch = pr["headRefName"].as_str()?;
    let base = pr["baseRefName"].as_str()?;
    Some(
        json!({"state":state,"head":head,"branch":branch,"base":base,"partial":partial,"reviews":reviews,"earlier":earlier,"checks":checks}),
    )
}

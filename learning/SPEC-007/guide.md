# Lesson SPEC-007 · Distinguishing absence from failure

Allow 15–20 minutes. Explore the [Codex integration](../../specs/SPEC-007.md) without connecting to a live account. Follow the existing model from the checkout to the dashboard before considering the new data source.

## Start with the existing dashboard

Run `cargo run --locked --quiet -- model .`. If SPEC-004 through SPEC-007 are the only annotated documents, expect four artefacts, three dependencies and two empty diagnostic arrays. This is the A12 baseline. It says nothing about agent activity.

In [src/scan.rs](../../src/scan.rs), model_bytes builds a local inventory and serialises a view of it. This fragment shows the ownership boundary.

```text
let output = inventory(root, Mode::Model)?;
Ok(serde_json::to_vec(&model::resolve(&output))?)
```

The inventory owns the strings that the model borrows. The question mark returns early on an error. On success the returned byte vector owns the encoded response. The inventory can then drop. The [HTTP handler](../../src/serve.rs) sends 503 if this operation fails. With two sources, returning early from the entire dashboard on a Codex failure would hide usable project data.

## Represent observations explicitly

The [feasibility report](../../improvement/experiments/milestone-0.md) records an empty thread list from one local server and a forbidden response from a Cloud endpoint. Both observations could produce zero rows on screen. Only one supports a numeric count within its scope.

In milestone 4a, imagine the Windows desktop app is working on a known task. A separate CLI server responds successfully with an empty list. Its answer describes only the threads loaded on that server. Until you verify access to the Desktop session, pass Err(()) to the example below. Reserve Ok((0, true)) for a complete observation of the intended source with no matching threads.

Run `rustdoc --edition 2024 --test learning/SPEC-007/guide.md`. This simplified example models the decision about whether to show a current count. The full dashboard retains timestamps and thread records too.

```rust
#[derive(Debug, PartialEq)]
enum Reading {
    Complete(usize),
    Partial,
    Unavailable,
    Stale(usize),
}

fn observe(previous: Option<usize>, poll: Result<(usize, bool), ()>) -> Reading {
    match poll {
        Ok((count, true)) => Reading::Complete(count),
        Ok((1.., false)) => Reading::Partial,
        Ok((0, false)) | Err(()) => match previous {
            Some(count) => Reading::Stale(count),
            None => Reading::Unavailable,
        },
    }
}

fn current(reading: &Reading) -> Option<usize> {
    match reading {
        Reading::Complete(count) => Some(*count),
        Reading::Partial | Reading::Unavailable | Reading::Stale(_) => None,
    }
}

assert_eq!(current(&observe(None, Ok((0, true)))), Some(0));
assert_eq!(observe(None, Err(())), Reading::Unavailable);
assert_eq!(current(&observe(None, Ok((2, false)))), None);
assert_eq!(observe(None, Ok((0, false))), Reading::Unavailable);
assert_eq!(observe(Some(3), Ok((0, false))), Reading::Stale(3));
let lost = observe(Some(3), Err(()));
assert_eq!(lost, Reading::Stale(3));
assert_eq!(current(&lost), None);
assert_eq!(current(&observe(Some(3), Ok((1, true)))), Some(1));
```

Only pass a previous count from the same project snapshot. Reset it to None after a snapshot change. The range 1.. matches any positive count. An incomplete poll with zero verified rows follows the failure path.

Result describes one attempt. Ok carries a pair containing the count and whether coverage was complete. The empty tuple in Err stands in for an error detail here. In production a typed error can distinguish a timeout from an incompatible response without exposing the raw payload.

Reading is an enum. Each variant names a possible state and can hold its own data. Stale carries a previous count for historical context. The current function borrows Reading so the caller can keep it for the next refresh. Matching through a reference gives count as a reference too. The asterisk reads its value, which is inexpensive to copy because usize implements Copy.

An exhaustive match makes the compiler flag a missing case when a variant is added. A6 and A7 verify that real failures and timestamps select the correct variant. Revisit how a shared observation can be joined to two different project snapshots in A8.

## Inject a source instead of opening a socket in the dashboard

A trait describes behaviour a caller can rely on. Here the dashboard asks for a count while the source decides how to obtain it. This teaching example leaves coverage and timestamps to the previous exercise. The production implementation returns verified records for matching against assignments.

```rust
#[derive(Debug, PartialEq)]
enum SourceError { Unavailable }

trait AgentSource {
    fn count(&self) -> Result<usize, SourceError>;
}

struct Offline;
impl AgentSource for Offline {
    fn count(&self) -> Result<usize, SourceError> {
        Err(SourceError::Unavailable)
    }
}

struct Fake(usize);
impl AgentSource for Fake {
    fn count(&self) -> Result<usize, SourceError> {
        Ok(self.0)
    }
}

fn summary(source: &dyn AgentSource, role: &str) -> String {
    match source.count() {
        Ok(n) => format!("{role} · {n} observed on this server"),
        Err(SourceError::Unavailable) => format!("{role} · Activity unavailable"),
    }
}

assert_eq!(summary(&Offline, "Review"), "Review · Activity unavailable");
assert_eq!(summary(&Fake(0), "Review"), "Review · 0 observed on this server");
```

Each impl supplies the method for one type. The borrowed trait object `&dyn AgentSource` lets Rust select the implementation at runtime. Passing the source into summary is dependency injection. The caller can choose Offline on Windows or supply a fake during a Linux test. The role comes from the repository and survives either result.

Try adding an assertion for Fake(2). A passing test demonstrates how the dashboard interprets a response. A14 still needs a Mac to establish that the selected server sees Desktop threads.

## Trace a real refresh

Run `cargo run --locked --quiet -- serve . --agents` and select Agents. With no declared roles, expect an empty assignment list and unavailable activity. Follow one request through four files.

1. [scan::project](../../src/scan.rs) resolves the model and gathers declarations from unique artefacts in the same inventory. The optional YAML value is owned because the YAML loader goes out of scope after parsing.
2. [Service::project](../../src/agents.rs) stores declarations in an Arc so another request can borrow their contents after releasing the snapshot lock. The browser gets a handle and redacted roles. The Offline source requires no socket.
3. When a socket is configured, Service::agents calls observe through a boxed trait object. The [Unix client](../../src/agents/socket.rs) checks the endpoint and checkout. A shared OnceLock lets concurrent callers wait for one result. Each caller still joins that result to its own snapshot.
4. [pollAgents](../../src/dashboard/dashboard.js) discards a late response after a project change. The browser knows which earlier observations belong to its current project, so it can display a stale reading after a failed request.

Run `cargo test --locked empty_observation_and_missing_source_are_distinct` to see how the Rust fake replaces the Unix source. The fake proves the service can distinguish absence from failure. The separate [CLI smoke test](../../tests/codex_smoke.py) checks interoperability with a real server.

## Check your understanding

1. What does Some(0) tell a dashboard user?
2. Why retain a previous count when current returns None?
3. Why can the caller keep using lost after calling current?
4. Can a complete poll of an unrelated server establish Desktop activity?
5. Why does summary accept role separately from the source?

<details><summary>Answers and reasoning</summary>

1. A complete poll found zero matching threads in the selected scope. Other servers might have activity.
2. A stale view can explain the last successful observation while withholding a current total.
3. The function borrows the enum. Ownership stays with the caller.
4. No. That server may have answered correctly while the Desktop thread remains invisible. Show Unavailable or mark an earlier result stale.
5. The role is declared independently of connectivity. A13 checks that it remains visible when observation fails.

</details>

Further reading covers [traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [enums](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html), [match](https://doc.rust-lang.org/book/ch06-02-match.html) and [Result](https://doc.rust-lang.org/std/result/).

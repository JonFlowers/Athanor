# Athanor

Athanor turns workflow artefacts in a local Git checkout into a read-only dashboard. It also validates individual YAML specifications. No command grants permission to execute work. See the [dashboard roadmap](ROADMAP.md) for milestone contracts and verification boundaries.

## Open the project dashboard

With [Rust](CLOUD.md) and Git installed, run this from the repository root in Bash or PowerShell.

```sh
cargo run --locked --quiet -- serve .
```

Open the printed URL on the same computer. The default is `http://127.0.0.1:4173/`. Use `serve . --port 0` to choose an available port or pass a specific port. Keep the process running and press Ctrl+C to stop it. The binary includes the page, styles and JavaScript. No Node installation, database or internet connection is needed to use the built dashboard.

- **Browse** by ID, title or relative path, then narrow the results by type and status. Counts at the top cover the whole checkout.
- Select an ID and follow prerequisites, dependants, parents, children or citations. Press Escape to return to the original row.
- **Needs attention** includes excluded documents and link problems. Valid artefacts remain accessible when the inventory is partial.
- **Refresh** reads local edits. A failed refresh leaves the previous snapshot visible with its original timestamp and a stale warning.

Use a trusted checkout on a trusted computer. The server listens only on IPv4 loopback and checks the Host and Origin headers. It has no login. Other processes on that computer can request the model. Forwarded Codespaces hosts and remote access are unsupported. By default the page reads the same metadata as `athanor model`. It does not display document bodies or query Codex or GitHub.

See [SPEC-006](specs/SPEC-006.md) and the [Rust walkthrough](learning/SPEC-006/guide.md). Run `bash scripts/check.sh` for project checks. With port 4173 free, `cargo test --locked --test serve -- --include-ignored` also exercises the fixed port. For browser checks, run `cargo build --locked` followed by `python3 tests/dashboard.py` with Python Playwright and Chromium installed. The test uses disposable repositories and a headless browser at 1280 and 375 CSS pixels.

## Show agent assignments

Run `cargo run --locked --quiet -- serve . --agents` on Windows, macOS or Linux. Add this optional field under `athanor` in an existing Markdown header. Replace the sample ID with the exact thread ID. Treat IDs in committed documents as visible to everyone with repository access.

```yaml
  agents:
    - provider: codex
      thread_id: "01950000-0000-7000-8000-000000000001"
      role: review
```

Open **Agents** or select an artefact. Declared roles remain visible without Codex. **Unverified** means the assignment has no matching observation. **Unavailable** means there is no current activity reading. Neither changes task status.

On macOS or Linux, use the following command instead to observe a running Codex app server. Replace the example with the actual canonical path to its WebSocket Unix socket. The socket and its private directory (mode 0700) must belong to you. Athanor rejects symlinks, including aliases created by the CLI. Only use a trusted endpoint. Local processes can read observed thread IDs, nicknames, model and update times from this unauthenticated dashboard.

```sh
cargo run --locked --quiet -- serve . --codex-socket /absolute/path/to/agents.sock
```

The dashboard checks the selected server every 15 seconds while visible. Select a thread ID to copy it. Only loaded threads in this working tree appear. **Waiting only** shows requests for approval or input. Resolve them in Codex. Partial and stale results suppress totals. Refresh rereads documents and Retry checks activity for the displayed snapshot.

The Linux CLI smoke test observed an idle thread. **Mac Desktop connectivity remains unverified.** A separate server may show zero threads while Desktop is busy. Windows live monitoring is deferred. See [SPEC-007](specs/SPEC-007.md), the [Windows investigation](improvement/experiments/milestone-4a.md) and the [Rust guide](learning/SPEC-007/guide.md).

After `cargo build --locked`, run `python3 -B tests/agents.py` on Unix with Python Playwright, Chromium and websockets 16. The optional `python3 -B tests/codex_smoke.py` needs the Codex CLI. It starts an isolated temporary server and creates one ephemeral thread without a model turn.

## Inspect GitHub delivery

With an authenticated GitHub CLI on PATH, run `cargo run --locked -- serve . --github JonFlowers/Athanor`. Supply the repository that corresponds to the checkout. Add `github: {pull_request: 11}` under `athanor` to associate a document with a PR in that repository. No document can select a remote. Use trusted checkouts and a trusted PATH. The server shares results with local processes. Add `--agents` to enable the assignments view. Add `--codex-socket` for live agent polling.

Open Delivery or select a linked artefact. Review counts describe events, including repeated reviews by the same person. Earlier events do not count towards the current head. Check counts include legacy commit statuses. Neither count establishes merge readiness. Refresh creates a new project snapshot and checks GitHub again. Each snapshot requests the lowest 12 distinct numbers and up to 30 review events and check contexts per PR. Partial results show the limits. A missing CLI, denied request, mixed revision or timeout leaves evidence unavailable.

See [SPEC-008](specs/SPEC-008.md) and the [Rust lesson](learning/SPEC-008/guide.md). Run `python3 -B tests/delivery.py` after building, with the same dependencies as the agent tests. It uses a fake CLI.

## Track activity over time

Run `cargo run --locked -- serve . --history` and open Activity. The first complete inventory is a baseline. Refresh after editing your documents. Select a completion status to count observed transitions into it, including repeat entries. Pick an intervention status to see how long items have been observed waiting. A type filter restricts the calculation to the type at the time of each event. Missing status is distinct from a literal status named “No status”.

This option saves up to 100 complete observations (timestamps, IDs, types and statuses) in local storage for the current checkout and browser origin. Use the same browser and port to resume. Other applications served on that origin can read the saved records. Use a trusted computer and choose **Clear history** before giving up the port. No collection occurs without the flag. A changed checkout identity or Rust hash implementation can start a new history. A failed read or document diagnostic skips the sample. Work between samples is unknown.

See [SPEC-009](specs/SPEC-009.md) and the [Rust lesson](learning/SPEC-009/guide.md). Run `python3 -B tests/activity.py` using the dashboard test dependencies.

## Observe multiple projects

Run this from the primary checkout, replacing the example path with another local Git working tree. Quote a whole argument containing spaces. Repeat `--project` for up to 15 additional projects.

```sh
cargo run --locked -- serve . --project "Relay=../Relay" --agents --history
```

Portfolio opens with Main and one card per named project. Refresh checks all projects. Each card shows declared status counts, issues and the last successful check for that request. A failed card has its own Retry. Follow a name to browse a project or return via Portfolio. History samples are recorded only on opening or refreshing a project with history enabled. Identical artefact IDs in different working trees remain separate.

All projects share one unauthenticated loopback server. Register only trusted checkouts. Nested project roots are rejected because a parent Git index could track files belonging to another project. The server checks root and Git marker identity before serving data. After replacing a checkout restart the server and reopen the portfolio. GitHub and live Codex options apply only to Main. Additional projects can show declared assignments with `--agents` or when Main has a socket configured.

See [SPEC-010](specs/SPEC-010.md) and the [Rust lesson](learning/SPEC-010/guide.md). Run `python3 -B tests/portfolio.py` with the same dependencies as the agent browser tests.

## Scan a checkout

With Git on PATH and [Rust installed](CLOUD.md), run this from the Git working tree root in Bash or PowerShell.

```sh
cargo run --locked --quiet -- scan .
```

The scanner reads local edits and new files visible to Git. It skips ignored untracked paths, links and submodules. Run it on a trusted local checkout. Each Markdown document can opt in anywhere in the tree. For example, start a file with the following header and write any body after it.

```yaml
---
athanor:
  version: 1
  id: TASK-033
  type: task
  title: Implement email delivery
  status: in_progress
---
```

Only status is optional among these five fields. Quote strings that look like YAML numbers, booleans or nulls. The header between delimiters may contain up to 1 MiB. To limit resource use, the scanner rejects YAML beyond 128 nested collections or an expansion budget of 4,194,304 units (one per node plus scalar bytes, including alias copies).

The command prints one JSON object with artefacts sorted by ID and diagnostics sorted by path. Exit 0 means success. Exit 1 with JSON means some documents failed and valid entries are still available. Exit 1 with empty stdout means the scan failed, for example because Git could not enumerate the tree completely. Exit 2 indicates incorrect usage. Git warnings on stderr are treated conservatively as enumeration failures.

Read [SPEC-004](specs/SPEC-004.md) for the contract and [the Rust lesson](learning/SPEC-004/guide.md) for slices, Option and buffered reading. Run the lesson examples with `rustdoc --edition 2024 --test learning/SPEC-004/guide.md`.

## Connect workflow artefacts

Run `cargo run --locked --quiet -- model .` from a checkout root. This adds relationships and relationship diagnostics to the inventory. The original `scan` command continues to ignore relationship fields.

Add any of these optional fields inside an existing `athanor` mapping. Each reference names an artefact ID in the same checkout, including its exact case.

```yaml
  parent: SPEC-012
  depends_on: [TASK-029]
  relates_to: [REVIEW-008]
```

A link points from the declaring document to its target. For example, [SPEC-005](specs/SPEC-005.md) declares a dependency on [SPEC-004](specs/SPEC-004.md). The model emits this entry in `relationships`.

```json
{"source":"SPEC-005","kind":"depends_on","target":"SPEC-004"}
```

The model reports malformed links, self-references and unavailable targets in `relationship_diagnostics` while preserving valid links. Cyclic parent or dependency links stay visible with a diagnostic for each affected edge. A relationship never changes an artefact's status or grants approval.

The same exit codes apply as for scan. On exit 1 with JSON, check both diagnostic arrays. See the [Rust walkthrough](learning/SPEC-005/guide.md) for how the model resolves links and identifies cycles.

## Validate a specification

With [Rust installed](CLOUD.md), run these commands from the repository root.

### Bash

```bash
cargo build --locked
./target/debug/athanor spec validate examples/valid.yaml
./target/debug/athanor spec validate examples/blank-title.yaml
echo "$?"
```

### PowerShell

```powershell
cargo build --locked
.\target\debug\athanor.exe spec validate examples/valid.yaml
.\target\debug\athanor.exe spec validate examples/blank-title.yaml
$LASTEXITCODE
```

The first file prints `Valid SPEC-002` and exits 0. The second reports a problem with `title` on stderr and exits 1. Incorrect invocation exits 2. Failures leave stdout empty.

Use a UTF-8 YAML mapping with `id`, `title`, `requirements` and `acceptance_criteria`. IDs use `SPEC-` and three ASCII digits. Both lists must contain non-blank strings. Quote text that YAML would interpret as a number, boolean or null. The [command contract](specs/reviews/SPEC-001-r2.md) specifies the 1 MiB input and 32-level nesting limits.

Run `bash scripts/check.sh` for local verification. Read the [Rust walkthrough](learning/SPEC-001/guide.md) after reviewing the behaviour. Jonathan owns requirements, architecture and merge decisions. Agents write the implementation, tests and teaching material.

## What we want to learn

Can one engineering director delegate delivery while maintaining quality and learning Rust? For each feature record human interventions, failed checks, rework, review findings and time or cost where measurable. Distinguish unavailable data from zero. Track learning separately through explanations and review exercises.

## Earlier software factory proposal (historical)

1. Bootstrap with Codex Cloud, this brief, a testable spec and a human decision. Build only SPEC-001 first.
2. Add spec creation and listing. Design approval records tied to exact spec revisions. A status field alone must never authorise execution.
3. Run a mock agent in an isolated workspace, enforce scope and budgets, then add a real agent adapter. Keep policy, credentials and protected evaluation outside the agent's write access.
4. Add automated checks, bounded retries, independent PR review, human merge decisions and audit history. Test the harness by deliberately proposing a change to a protected test and verifying rejection.
5. Automate teaching and optional knowledge checks. Keep personal answers local. Track exposure separately from demonstrated understanding.
6. Trial Athanor on Relay, a separate Rust communications platform with simulated providers. First flow accepts an email, persists it, queues delivery and reports status. Later test retries, tenant isolation and idempotency under concurrency.

These are roadmap ideas. Do not implement future milestones or create Relay in the first task.


## Coordination site

The [coordination workspace](apps/coordination/README.md) lives under `apps/coordination/`, with its own Node dependencies and checks. Develop and review it in this repository alongside the Rust CLI. See [SPEC-002](specs/SPEC-002.md) for the migration scope and [the walkthrough](learning/SPEC-002/guide.md) for source, runtime and data boundaries. GitHub pushes do not automatically deploy the live Site.

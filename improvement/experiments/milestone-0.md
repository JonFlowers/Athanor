# Milestone 0 · What can Athanor observe?

Jonathan requested the feasibility investigation in conversation. Scope covers GitHub reads and Codex visibility. No product implementation, execution approval or change to the existing validator draft is implied. SPEC-000 is a filing label for the [research lesson](../../learning/SPEC-000/guide.md).

**Decision.** Proceed with repository discovery. Plan local agent monitoring around an explicitly selected, already running Codex server. Show its coverage. Cloud task support remains conditional on a successful authenticated probe in an environment that permits the endpoint.

## Evidence

Snapshot of JonFlowers/Athanor at b0c2506 on Linux with codex-cli 0.172.0-alpha.2. PR observations can change. Tests used read operations against the real services. The local control experiment created empty threads in disposable homes and sent no model turns.

| Question | Observation | Dashboard implication |
| --- | --- | --- |
| Can we discover files without a directory convention? | GitHub's recursive Git tree returned 12 blobs and truncated=false. Local Git listed 12 tracked files. The GitHub Contents blob SHA for specs/SPEC-001.md matched local Git at the same revision. | Pin discovery to a commit. Traverse subtrees if truncated. Fetch candidates by blob SHA and cache unchanged blobs. |
| Can we distinguish open, closed and merged? | PR #7 was open, non-draft and unmerged. PR #4 was closed and unmerged. | Read the merge field separately. |
| Can we obtain reviews and checks? | PR #7 returned an empty reviews array and zero check runs at head 10db543. PR #6 also returned no reviews. | Display no recorded reviews or check runs. Positive results, legacy statuses and required check policy remain untested. |
| Does an independent server see this workspace's work? | No default daemon socket. A fresh stdio server returned zero loaded threads and empty default-source lists for the checkout and workspace paths. Its normal SQLite state required writable access. | Empty results describe this server and query only. Never label the whole project idle from them. |
| Can two clients see one thread? | Two direct WebSocket clients on one private Unix socket both listed and read the same ephemeral thread as idle. The CLI proxy attempt timed out. | Direct shared-server observation worked for idle state. Windows transport and active transitions remain unverified. |
| Does sharing CODEX_HOME suffice? | Two independent stdio servers shared a disposable home. Only the creator listed the new thread as loaded. The other returned JSON-RPC error -32600 on read. Repeated with ephemeral disabled before any turn, with the same result. | A separate server can miss live sessions. Persisted history after a turn remains untested. |
| Can we list Cloud tasks? | Login reported ChatGPT authentication. The sandbox request failed to send. A retry returned HTTP 403, Domain forbidden. No task payload or task ID was obtained. | Report unavailable. Cloud status lookups, pagination and task-to-thread relationships remain unverified. |

## Reproduce the reads

From the checkout with an authenticated GitHub CLI, run in Bash. Use the full returned PR head SHA for checks. The sample reads one page per endpoint. Follow pagination in production. A failed request invalidates its result.

```bash
repo=repos/JonFlowers/Athanor
rev=$(git rev-parse b0c2506)
gh api "$repo/git/trees/$rev?recursive=1" --jq '[.truncated,([.tree[]|select(.type=="blob")]|length)]'
gh api "$repo/contents/specs/SPEC-001.md?ref=$rev" --jq .sha
git rev-parse "$rev:specs/SPEC-001.md"
gh api "$repo/pulls/4" --jq '[.state,.merged]'
gh api "$repo/pulls/7" --jq '[.state,.draft,.merged,.head.sha]'
gh api "$repo/pulls/7/reviews" --jq 'map([.state,.commit_id])'
head_sha=$(gh api "$repo/pulls/7" --jq .head.sha)
gh api "$repo/commits/$head_sha/check-runs" --jq .total_count
```

Run the Codex commands in a scratch directory. This CLI can create error.log. Keep any Cloud output private.

```bash
codex --version
codex app-server generate-json-schema --out schema
codex app-server daemon version
codex cloud list --json --limit 1
```

### Local control experiment

1. Use a disposable CODEX_HOME and a private user-owned directory with mode 0700. Start `codex app-server --listen unix://<absolute-socket-path>`. Open two WebSocket clients over that socket.
2. On each, send `initialize` with `{"clientInfo":{"name":"probe","version":"0.1"}}`, await the matching response ID, then send the `initialized` notification.
3. Only in the disposable fixture, client A sends `thread/start` with `{"ephemeral":true,"sandbox":"read-only"}` and a temporary working directory. Retain result.thread.id. Leave the thread idle.
4. Both clients call `thread/loaded/list` with empty parameters, then `thread/read` with the ID as threadId and includeTurns=false. Compare membership and result.thread.status.type. Close both clients and stop the test server.
5. Repeat with separate `codex app-server` processes using newline-delimited JSON over stdio and the same temporary home. Also test ephemeral=false. Never start threads in the dashboard.

## Proposed integration contract

- Keep artefact state, execution state and GitHub evidence independent. Join by repository plus artefact ID, with optional multiple explicit Codex thread or Cloud task references. Keep their ID spaces separate. A PR number is scoped to its repository.
- For local status, use the CLI's generated v2 schemas. Initialise a trusted connection and page through loaded IDs. Treat IDs in repository metadata as untrusted hints. Require verified repository membership or a trusted local association before linking, counting or displaying a thread. A foreign ID must reveal neither existence nor status. Discard previews, prompts and local paths from displayed data. Use explicit source kinds for subagents because thread/list defaults to interactive sources.
- The schema defines idle, active, systemError and notLoaded. Active flags include waitingOnApproval and waitingOnUserInput. Only idle was observed directly. Treat notLoaded as unknown activity. Preserve unfamiliar values. Names, roles, parent IDs, model and usage are optional until validated.
- Record source, scope, last successful refresh and error per feed. On failure mark prior observations stale. Without prior evidence show unavailable. Count only fresh, linked active threads and flag incomplete coverage. Never sum Cloud tasks and local threads as distinct agents without verified identities.
- Allow only observational methods in the adapter. The socket can carry privileged commands. Keep it private and never accept socket addresses or executable commands from repository metadata.

## Remaining verification before promising live coverage

1. Observe an authorised real turn through a shared server. Compare active, waiting, idle, child thread and disconnect behaviour against the owning client. Verify notification delivery and polling recovery. Test worktrees and another machine separately.
2. On a network permitting Cloud access, inspect a known task via list and status. Verify IDs, environment scope, JSON fields and pagination. Do not infer individual agent counts from task counts.
3. Check a PR with actual reviews and successful and failing checks. Push no changes for this experiment. Verify stale evidence against a changed head and distinguish denied access from empty results.

The first repository scanner can proceed independently of these checks. The seven tracked Markdown files at b0c2506 contain no top-level athanor: key. Use a separate annotated fixture for the first positive scan and keep the unchanged checkout as an empty-result test. No Rust application or Cargo manifest exists at this revision.

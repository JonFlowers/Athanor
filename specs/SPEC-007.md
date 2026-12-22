---
athanor:
  version: 1
  id: SPEC-007
  type: specification
  title: Show local Codex activity against work
  status: approved
  depends_on: [SPEC-006]
  github:
    pull_request: 11
---

# SPEC-007 · Show local Codex activity against work

Milestone 4 · Revision 3 · Approved for implementation by Jonathan

As a project owner I want to see which Codex threads are working on a task, which are waiting for me and when the dashboard last confirmed their state. A finished turn leaves the declared task status unchanged.

## Milestone 4b · Scope

The [Windows investigation](../improvement/experiments/milestone-4a.md) found no usable connection to the running Desktop server. This revision covers portable assignments and a macOS-first Unix socket client. Windows live monitoring is deferred. Jonathan approved revision 3 separately after the investigation. Native Mac verification remains open.

**Working assumption** — Codex for Mac may expose its running app server through a private Unix socket. This has yet to be demonstrated. Development can proceed against simulated responses and a shared Linux CLI server. Only the native Mac check below can establish Desktop compatibility. Describe live data as coming from the selected Codex server and limit counts to this checkout.

## First walkthrough

On macOS, Linux or Windows, show assignments from repository metadata alone.

```sh
athanor serve . --agents
```

Open **Agents** to see declared roles grouped by artefact and follow a link to the task. Activity reads **Unavailable**. No Codex installation is required. To add observations on macOS or Linux, supply the private socket of the server already running the agents. Replace the illustrative path with a verified local endpoint.

```sh
athanor serve . --codex-socket /absolute/path/to/agents.sock
```

Open **Agents**. Find an unassigned thread for this checkout and copy its full ID. Add the optional agents list to any artefact's existing frontmatter. Use the actual thread ID in place of this example. Refresh the dashboard.

```yaml
---
athanor:
  version: 1
  id: TASK-033
  type: task
  title: Implement email delivery
  status: in_progress
  agents:
    - provider: codex
      thread_id: "01950000-0000-7000-8000-000000000001"
      role: implementation
---
```

A possible Agents view for a checkout with two observed threads follows. These are illustrative observations.

```text
Local Codex · This checkout only · Checked 10:42:15
1 working    1 waiting    0 idle    0 errors    0 unknown

Agent           Assignment                      Activity
Atlas           TASK-033 · implementation       Working
Thread …a72f    Unassigned                      Waiting for input
```

Select TASK-033 to see its relationships and assigned agents. Follow an agent back to the Agents view. Resolve the input request in Codex. On the next observation the activity changes, while TASK-033 remains in_progress.

## Scope and trust

[Milestone 0](../improvement/experiments/milestone-0.md) observed the same idle thread from two clients of one server. A second server using the same Codex home missed it. The installed codex-cli 0.172.0-alpha.2 exposes the relevant protocol. Its interactive agents command has no documented JSON output. The Cloud list probe was denied by network policy.

- Extend [serve](SPEC-006.md) with either `--agents` or `--codex-socket <absolute-path>` in either order with `--port`. The socket option enables Agents too. Reject both options together, repetitions, missing or relative paths, URLs and unexpected arguments with usage and exit 2. On Windows a valid native absolute path selects the unavailable source without filesystem access. Ordinary serve remains disconnected.
- Inject an `AgentSource` Rust trait into the observation service. Its read-only operation returns verified checkout observations with complete or partial coverage, or a typed failure. Provide a Unix client for macOS and Linux, an unavailable implementation for assignments alone and unsupported platforms, and a deterministic fake for tests. Keep assignments, expiry, snapshots and rendering independent of transport. The source never receives declared thread IDs.
- Use WebSocket framing over the operator-selected Unix socket. Require a socket owned by the current user in a private user-owned directory (0700), reject symlink components and recheck on reconnect. Fail closed if ownership or privacy cannot be verified. No discovery, process launch, credential lookup or outbound network access. The browser and repository cannot supply an endpoint.
- Use the Codex app-server protocol. Allow only initialize, initialized, thread/loaded/list and thread/read with includeTurns=false. Page through nextCursor until exhausted. Deduplicate IDs, match response IDs, ignore notifications and never respond to approval requests or initiate a turn. Never request a thread by a repository-supplied ID.
- Filter the observation locally. Admit only loaded threads whose returned ID matches the requested ID and whose absolute captured cwd resolves to the canonical checkout root or a subdirectory with that same Git working tree root. Reject nested repositories, submodules, unrelated worktrees, prefix lookalikes, symlink escapes and unverifiable paths. Compare canonical directory identities, including case variants on case-insensitive Mac volumes. Avoid running Git in foreign directories. Discard excluded records before serialisation, logging or counting. Do not reveal whether a particular unobserved ID exists elsewhere.
- The local dashboard has no authentication. Opting in makes verified thread IDs and allowed metadata readable by other local processes. Use a trusted machine. Never forward socket paths, working directories, thread titles, previews, prompts, turns, credentials, raw protocol errors or server payloads to the browser or logs. Render all values as text. Provide no proxy or control endpoint.

## Assignments

Use optional version 1 `athanor.agents` on any uniquely discovered artefact. Accept a sequence of mappings with provider exactly `codex`, a non-blank string thread_id and an optional non-blank string role. Trim ID and role, match IDs case-sensitively and ignore unrelated keys. Role describes the assignment. A nickname, role or matching branch cannot establish identity.

- Resolve only against verified observations. Many threads may share one artefact and one thread may serve several artefacts. Keep the first valid association per artefact and thread. Count each observed thread once, including unassigned threads. No implicit inheritance from a parent thread.
- Missing or empty lists mean no assignments. Ignore other providers. Report malformed fields and entries against the source ID with a zero-based item index when applicable. Retain valid siblings. Excluded and duplicate artefacts supply no links. Never echo malformed values.
- For an unobserved reference display **Unverified** alongside the artefact and optional declared role. Suppress its raw ID. Avoid guessing idle, complete or failed. Mark agent observations and declared workflow status separately. Keep the four project counts and both existing diagnostic arrays unchanged.

## Dashboard and refresh

- Keep scan, model, spec validate and GET /api/model byte-compatible. Without opt-in keep the existing dashboard and expose no agent data. With opt-in add an Agents tab, a count of fresh waiting threads on that tab, and a separate Agents section in artefact detail. Provide a waiting filter. Show all verified threads, including Unassigned. Order waiting first, then working, errors, unknown and idle, with thread ID as the tie-breaker. Retain Browse filters during navigation. Support keyboard navigation, 375 and 1280 CSS pixels.
- Each row shows nickname or shortened ID, full ID available for copying, assigned artefacts and roles, activity, and configured model and last thread update if available. Never infer elapsed work or cost from timestamps. Show source scope and last successful observation time separately from the repository refresh time.
- With either opt-in, load the project via GET /api/project. Include a boolean `polling_enabled` that is true only for a configured Unix source, independent of connection success. Include declared assignments (artefact ID, provider and optional role only) and their diagnostics so they remain visible even if the agent request fails. On success return the exact existing model under model plus an opaque snapshot identifier under snapshot. Keep the full assignment list with thread IDs only in server memory. Refresh the project on opening and manual Refresh. Retain the previous project and snapshot on failure, mark both stale and suppress current agent counts until the project recovers.
- GET /api/agents requires that identifier in X-Athanor-Snapshot. Join the retained assignment list with fresh verified observations. Return coverage, observed_at, threads, assignments and assignment diagnostics. Echo the snapshot identifier. Apply a result only while it matches the displayed snapshot. Keep at most 16 project snapshots in creation order. Unknown or evicted identifiers return 409 and prompt a project refresh. Never accept IDs to look up individual threads from the browser. Server restart invalidates prior identifiers. When a successful project refresh changes the snapshot, replace previous declarations immediately and remove previous observations. If the first agent poll for that snapshot fails, show Unavailable until new observations arrive. Never carry stale assignments across snapshots.
- Both routes inherit the loopback, Host, Origin, required X-Athanor-Request header with value model, GET-only, no-store and fixed-route restrictions of /api/model. Return 404 on both without opt-in. No persistent cache or repository writes.
- When polling_enabled is false, render Unavailable from the project response without calling /api/agents or offering Retry. A direct agent request still returns unavailable coverage. For a configured Unix source refresh agents on opening, manual Refresh, Retry and every 15 seconds while visible. A visible tab returning from the background immediately checks freshness. Coalesce overlapping observations across clients, joining each result to the requesting snapshot separately. Use a five-second end-to-end deadline and bounded messages and pagination. A complete page listing with failed individual reads or a truncated listing is partial when some verified rows survive. If no rows survive such a failure, use the failure states below. Keep browsing responsive throughout. Expire partial rows after 30 seconds as well.
- For active threads, an explicit waiting reason takes precedence over any unfamiliar flags. Distinguish a successful empty observation from any failure.

| Codex evidence | Display |
| --- | --- |
| active with waitingOnApproval or waitingOnUserInput | Waiting for approval or input. Show both reasons if present and count once |
| active with empty activeFlags | Working |
| idle | Idle |
| systemError | Error |
| notLoaded or unfamiliar status or flag | Unknown, never silently idle |
| Successful complete poll with no verified threads | Zero observed on the selected server for this checkout. Make no claim about other servers or Desktop |
| Incomplete poll | Mark partial, show verified observations only and suppress complete totals |
| Failed first poll | Unavailable, retain declarations, no activity totals, offer Retry for a configured Unix source |
| Failure after success or last success more than 30 seconds old | Mark prior observations stale, preserve timestamp and suppress current totals. Retry automatically when visible |
| Recovery | Replace prior observations, remove vanished threads and clear warnings on complete success |

## Native Mac verification

Record macOS, Desktop and CLI versions. Use a disposable checkout and a known Desktop-created thread. Confirm the socket is a supported local interface for that installation. A daemon version response or shared history alone is insufficient. If no safe interface exists, record Desktop as unverified and retain assignments.

Compare the same thread in Desktop and Athanor during an operator-driven idle → working → idle transition. Check approval and input waits separately when encountered. Check another checkout is excluded and observe disconnection and recovery across an operator-led restart. Report only sanitised findings. Never change settings, start a turn, approve requests or read private session files. Mark unobserved behaviours unverified.

## Acceptance cases

Write process and browser acceptance tests before product code. Use a disposable fake server recording all methods, synthetic payloads and a controllable clock. Never depend on personal sessions or paid model turns for automated tests.

| Case | Exercise | Expected outcome |
| --- | --- | --- |
| A1 | Ordinary serve, both flags together, malformed arguments, unsafe, absent or incompatible socket | No implicit access. Usage errors exit 2. Connection failures preserve Browse and declarations |
| A2 | Multiple pages, duplicate IDs, notifications and out-of-order replies | One observation per ID, allowlisted calls only, no turn history requested |
| A3 | Working, both wait flags, idle, error, notLoaded and new states | Correct labels, ordering and counts. No double counting or task mutation |
| A4 | Several assignments, repeated links, unknown providers, invalid item zero and duplicate artefact IDs | Exact associations, valid siblings retained, indexed diagnostics and unassigned rows |
| A5 | Missing, foreign, prefix-similar, nested, alternate worktree and escaped paths, case variants on Mac | Only equivalent local directories match. Excluded references look alike. No foreign activity in output, counts or logs |
| A6 | Complete empty response, timeout, disconnect, malformed response, repeated cursor and failed read | Zero, unavailable, partial and stale remain distinct. No infinite wait |
| A7 | Background tab, overlapping refreshes, expiry and recovery | Polling pauses while hidden, stale totals suppressed, recovery removes vanished threads |
| A8 | Edit assignments, move and delete documents during a poll, two browsers with different snapshots, successful project refresh followed by failed agent poll | No mismatched links or stale assignments after a snapshot change. Old handles expire safely. Existing model remains consistent |
| A9 | Hostile metadata, sentinel secrets, unexpected server request and forbidden HTTP requests | Inert text, no leaked fields or endpoint overrides, no write or approval operations |
| A10 | Browse → detail → Agents → task, waiting filter and retry at both widths | Correct navigation, retained filters, accessible controls and no page overflow |
| A11 | Linux smoke test with a disposable real CLI server and a second client holding an idle test thread | Observe the same idle thread through the socket. Record separately from simulations and Mac evidence |
| A12 | Previous Rust, HTTP and browser suites and exact model comparisons | Existing commands and default dashboard unchanged |
| A13 | Assignments only on all platforms, unsupported Windows transport and failed initial agent request | Roles and task links remain usable. No raw unverified IDs, invented status or activity totals. No polling or Retry offline, no socket attempts on Windows. A failed initial Unix poll offers Retry |
| A14 | Native Mac verification above | Require a matching live transition before claiming Desktop support. Record any gaps independently of Linux acceptance |

Cloud tasks, cross-machine collection, WSL, cost estimates, agent controls and GitHub delivery evidence remain separate work. See the [Rust lesson](../learning/SPEC-007/guide.md).

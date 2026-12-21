---
athanor:
  version: 1
  id: SPEC-006
  type: specification
  title: Browse the project dashboard
  status: draft
  depends_on: [SPEC-005]
---

# SPEC-006 · Browse the project dashboard

Milestone 3 · Revision 1 · Draft for Jonathan's review

As a project owner, I want to open a local checkout, find work by its declared status, follow links to supporting artefacts and see which records need attention. I should be able to do this without entering the same information twice.

## First walkthrough

Run `athanor serve .` from this checkout. Open the printed URL. With SPEC-004 through SPEC-006 as the only annotated documents, the first screen should resemble this wireframe. Counts come directly from the model.

```text
Athanor   /   Project dashboard                       Refreshed 10:42   [Refresh]

3 artefacts     2 relationships     0 document issues     0 link issues

[Browse]  [Needs attention]         [Search ID, title or path] [Type ▾] [Status ▾]

ID         Title                              Type             Status
SPEC-004   Discover workflow artefacts         specification    draft
SPEC-005   Connect workflow artefacts by ID     specification    draft
SPEC-006   Browse the project dashboard        specification    draft
```

Open SPEC-005. Follow its prerequisite to SPEC-004, then return using the incoming link. The same view shows SPEC-006 as dependent on SPEC-005. These are declarations in the checkout. A draft label conveys no approval decision.

## Interaction contract

- **Overview.** Use four counts from the four [SPEC-005](SPEC-005.md) arrays. Counts always cover the whole snapshot. Show last successful local refresh time and a refresh button. With either diagnostic array populated, mark the inventory as partial and offer a direct route to Needs attention.
- **Browse.** Preserve model order. Combine case-insensitive literal substring search across ID, title and path with exact type and status filters using AND. Derive choices from every artefact in the snapshot. Give null status a distinct “No status” choice even if a literal status has that name. Display visible and total counts. Clear filters in one action.
- **Detail.** Selecting an ID reveals its title, type, declared status, repository-relative path and direct links. Show outgoing parent, prerequisites and citations separately from incoming children, dependants and citations. Use IDs and titles as navigation controls. Highlight cyclic edges and show link problems for this source. Follow links across filters without changing the result list. Closing restores focus to the opening control. Never infer blocked, complete or approved from relationships.
- **Needs attention.** List every document problem with its path, code and message, including excluded files. List every relationship problem with source, kind, code, target and zero-based item index where present. Preserve zero. Link to surviving sources. Never require an excluded document to have a detail view. Browse filters do not hide problems.
- **Empty and failed states.** Distinguish a clean checkout with no opted-in documents (show a small header example), no search matches (offer Clear), no issues, and an unavailable model (offer Retry). With zero surviving artefacts and at least one diagnostic, lead with the issues.
- **Refresh.** Load once on opening. Manual refresh requests a new snapshot and prevents overlapping requests. Replace the whole view atomically, preserving valid filters and selection by ID. Clear vanished filter values and close a vanished selection with an explanation. On failure retain the last good view and its timestamp with a visible stale warning. Retry clears the warning only on success.
- **Access.** Use labelled native controls, visible focus, keyboard navigation, Escape to close detail and text alongside colour indicators. At 375 CSS pixels use stacked rows and full-width details. At 1280 pixels keep the list and selected detail visible together. Wrap long IDs and paths without page-wide horizontal scrolling.

## CLI and HTTP contract

- Accept `athanor serve <root> [--port <number>]`. Default to 4173. Allow decimal 0 for an OS-assigned port and 1–65535 for an explicit port. Bind only to 127.0.0.1. Print the actual URL as one flushed stdout line, for example `http://127.0.0.1:4173/`. Remain in the foreground until interrupted. Do not launch a browser.
- Validate the Git working tree root before announcing readiness. Accept partial inventories. Missing, empty or extra arguments and invalid port syntax give usage on stderr and exit 2. Fatal startup errors including an invalid root or occupied port give actionable stderr and exit 1. Both leave stdout empty.
- Serve embedded HTML, CSS and JavaScript at fixed routes. GET /api/model rescans the startup root and returns the same four arrays as the CLI in application/json with Cache-Control: no-store. Both clean and partial results return 200. A fatal rescan returns 503 with a generic JSON error and no paths or raw command output. Log the underlying failure locally. Keep the server available for retry.
- Accept only GET on known routes. Return 405 for other methods and 404 for unknown paths. Reject attempts to select another checkout or file through query parameters. No arbitrary file endpoint, writes, remote assets, telemetry or cross-origin access. Validate the Host authority against the bound loopback address and port, reject foreign Origin headers and disable framing. Require the dashboard fetch to send `X-Athanor-Request: model` on /api/model even when Origin is absent. Return 403 for a missing or incorrect header or foreign authority or origin. Do not enable CORS. Set `Cross-Origin-Resource-Policy: same-origin` on responses. Treat all model strings as untrusted text. Use a restrictive same-origin content security policy. No Markdown body rendering.
- First target is a local browser on the same machine. Document the loopback limitation. Support for forwarded Codespaces hosts requires separate validation of the proxy trust boundary.

## Architecture decision for review

[PR #6](https://github.com/JonFlowers/Athanor/pull/6) at b0cf6e9 was assessed by source inspection. Its overview counts, searchable work list and detail drawer suit this workflow. Its React Home component loads and saves editable state through /api/workspace. The route relies on a hosted identity header and a workspaces table. Its fixed Queued, Active, Blocked, Review and Done states would lose custom workflow information.

Reuse those interaction ideas. Leave the hosted site and its records untouched. Serve embedded assets from the Rust binary with a small HTTP library such as tiny_http and native browser JavaScript. Share the scanner and model builder in-process. Serialise while the owning inventory is alive and return owned JSON bytes. Avoid shelling out to Athanor, duplicating the parser or maintaining another database. No Node installation for users. Revisit the HTTP library if its maintenance or request limits are unsuitable.

Codex activity, GitHub status, editing, authorisation, remote deployment, history and automatic polling are later decisions. Omit unavailable metrics entirely in this increment.

## Acceptance cases

Write process-level HTTP tests and browser scenarios against disposable repositories before implementation. Exercise the built binary on an assigned port. Record browser, viewport and observed outcomes. Preserve existing test expectations.

| Case | Exercise | Expected observation |
| --- | --- | --- |
| A1 | Start with default and assigned ports, a root containing spaces and a linked worktree | Correct loopback URL, reachable page and assets, no browser launch |
| A2 | Invalid root, missing root, empty root, unknown flag, port 65536, occupied port | Specified streams and exit codes, no false readiness |
| A3 | Compare GET /api/model with the required header against CLI JSON for clean and partial fixtures | Both return 200, no-store and equivalent ordered data. Counts equal array lengths |
| A4 | Custom types and statuses, null status, literal “No status”, mixed-case search and combined filters | Exact matching rows in model order, accurate counts and working Clear |
| A5 | Select a task and follow all three kinds in both directions, including filtered-out targets | Correct neighbours, path and declared status. No invented transitive links |
| A6 | Duplicate IDs, missing target, malformed item at index 0 and dependency cycle | All issues visible, source navigation works, cyclic edges retained and marked |
| A7 | Empty checkout, all invalid files, clean issues list and unmatched query | Distinct states and appropriate actions |
| A8 | Edit, move and delete files between refreshes, then make enumeration fail and recover | Selection and filters reconcile, stale timestamp preserved on error, retry restores freshness |
| A9 | Initial fetch failure, slow request and repeated refresh clicks | No fabricated zero counts, one request at a time and usable retry |
| A10 | Markup and script-like titles, unusual IDs, private body text, unknown paths, foreign Host or Origin, a cross-site GET lacking both Origin and the required header, query overrides and write methods | Inert text, no body leakage or cross-origin data, rejected requests, unchanged checkout |
| A11 | Keyboard-only navigation, Escape, long paths and both viewport widths | Focus returns, details reachable, no horizontal page overflow |
| A12 | Run project checks and compare scan, model and validator outputs on prior fixtures | All existing CLI contracts preserved |

See the [Rust lesson](../learning/SPEC-006/guide.md) for the ownership decision behind the proposed response.

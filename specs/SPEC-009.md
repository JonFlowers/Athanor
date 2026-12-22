---
athanor:
  version: 1
  id: SPEC-009
  type: specification
  title: Understand activity and intervention
  depends_on: [SPEC-008]
  github:
    pull_request: 13
---

# Milestone 6 · Activity and insights

Revision 1 approved under Jonathan’s delegated authority after independent agent review. Track changes across refreshes without assuming a particular task type or workflow vocabulary.

- Enable browser-local history only with `serve ROOT --history`. Never write to the checkout. Use a stable opaque checkout key scoped to the browser origin. Explain retention and provide Clear history for this checkout only. Store at most 100 successful project snapshots containing times, artefact IDs, types and declared status. Exclude bodies, roles, credentials and thread metadata. Handle denied storage, malformed history and quota failures visibly. Never sample a failed project refresh. Ordinary serve ignores saved data.
- Show a chronological change log with additions, removals and transitions by stable ID. A path change alone creates no event. Initial inventory is a baseline. Support a type filter and operator-selected completion status, preserving arbitrary declared vocabulary. Count observed entries into that status between retained snapshots, excluding additions and removals. Count repeat entries explicitly. Show the time window and observed time in the current state, including unchanged samples. Explain lower bounds and gaps between observations.
- Support an independently selected intervention status for work waiting for a decision. List matching current records with observed delay, longest first, and link to details. Distinguish missing choices and insufficient history from measured zero. Make no claim about actual human actions, exact cycle times or hidden work. Keep stale project warnings visible and preserve data across navigation. Combine with earlier options.

- Skip inventories with document diagnostics to prevent false removals. Flag the gap and show only the last complete sample until recovery. Test invalid documents and recovery. Key history by canonical path and checkout identity as defined for the portfolio.

## Acceptance

1. With a controlled clock, replay baseline, unchanged samples, status changes, reopenings, new and deleted IDs, missing status and type filtering. Check counts and elapsed time.
2. Confirm persistence across reloads, bounded eviction, checkout isolation, clear, denied storage, no default collection and no new sample on refresh failure.
3. Exercise navigation and the narrow layout in Chromium. Existing API and dashboard tests still pass.

See the [Rust lesson](../learning/SPEC-009/guide.md).

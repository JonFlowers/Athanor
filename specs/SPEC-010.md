---
athanor:
  version: 1
  id: SPEC-010
  type: specification
  title: Observe several Git checkouts together
  depends_on: [SPEC-009]
  github:
    pull_request: 14
---

# Milestone 7 · Portfolio dashboard

Revision 1 approved under Jonathan’s delegated authority after independent agent review. Compare repositories from one local dashboard without merging their identities.

- `serve ROOT --project NAME=PATH` adds a checkout. Allow up to 15 additional unique names and non-overlapping canonical working tree roots. The primary project is called Main. Validate all at startup. Only command-line arguments can select filesystem paths. Display labels and opaque handles, never absolute paths.
- Provide a Portfolio view on opening and Refresh showing each project's label, artefact count, declared status breakdown, issue count and freshness. Keep failures independent and offer retry. Never replace unavailable data with zeros. Selecting a project opens its own Browse, filters, relationships and details. Allow return to the portfolio and refresh without restarting.
- Preserve default single-project behaviour. Support assignment declarations and optional activity history per project. Explicit GitHub and live Codex sources belong only to Main. Never send extra projects' references to the primary sources. Label this limitation. Keep API access under the existing loopback, Origin, Host, method and request header rules. Unknown handles cannot cause reads. Avoid cross-project state on switching, refresh, late responses, duplicate artefact IDs or checkout replacement.

- Pin canonical root and Git marker identities at startup using device and inode on Unix, creation times on Windows and available creation times for history isolation. Reject replacement before and after a read, including snapshot requests. Test replacement at the same path and a fresh server with independent history.

## Acceptance

1. Reject invalid roots, aliases, duplicate labels and malformed flags. Exercise two checkouts with identical IDs and distinct statuses, diagnostics and links.
2. Verify secure routing, no secondary live lookups, independent failure and recovery, project-local history and switching during a slow response.
3. Exercise the portfolio and navigation at both browser widths. Recheck single-project behaviour and document the command.

See the [Rust lesson](../learning/SPEC-010/guide.md).

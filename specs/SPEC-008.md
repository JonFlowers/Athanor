---
athanor:
  version: 1
  id: SPEC-008
  type: specification
  title: See GitHub delivery evidence
  depends_on: [SPEC-007]
  github:
    pull_request: 11
---

# Milestone 5 · GitHub delivery evidence

Revision 1 approved under Jonathan’s delegated authority after independent agent review. As a project owner I want to compare a declared status with evidence from GitHub without changing the repository. The example above links to the preceding integration PR for demonstration only. Replace it with this feature's own PR when published.

- Accept optional version 1 `athanor.github.pull_request` as a positive integer on any unique artefact. A malformed mapping or number gives a separate diagnostic. Ignore unrelated keys such as issue. Deduplicate network reads by number. Preserve scan, model, original counts, agent associations and default serve behaviour.
- Only `serve ROOT --github OWNER/REPO` enables reads. Combine with port and agent options. Reject repeated flags and unsafe repository names with exit 2. Use the operator's authenticated GitHub CLI on github.com. Neither documents nor browser select accounts, hosts, executables, endpoints or arbitrary lookups. Use fixed read-only arguments, no shell, no credential storage, no interactive prompts. Trust the local installation and selected checkout. Bound time, output and requests. Surface incomplete coverage explicitly.
- On opening and manual Refresh, show a Delivery view and linked artefact details with PR number, state including drafts and closed versus merged, source and target branches, head revision, review events by state at this revision versus earlier reviews, and head check results including legacy statuses. Identify unavailable or incomplete data separately from empty lists. Avoid mergeability claims. Link directly to GitHub using the validated repository and number. Render data as text. Never forward comments, credentials, log text or raw errors.
- Load separately from the project over a fixed read-only loopback route with the SPEC-007 header and snapshot protections. Join only to that snapshot. Discard late responses. Keep Browse usable if GitHub stalls. Display a check time on success. Clear prior evidence on a new snapshot. On project refresh failure mark existing evidence stale. Offer manual recovery.

- Use one GitHub GraphQL request per snapshot with at most 12 unique PRs, the first 30 reviews and check contexts per PR, a 2 MiB response limit and a 10 second process deadline. Mark omitted pages and PRs incomplete. Reject mixed head revisions. Test each boundary.

## Acceptance

1. Test invalid arguments, no opt-in, duplicates, invalid fields and model compatibility. No new raw metadata in default output.
2. Exercise a fake CLI with open, draft, merged, closed, mixed reviews and checks, empty, partial, failed and hostile payloads. Verify argument scope, request bounds and redaction. Test missing snapshot, bad Origin and forbidden methods.
3. In Chromium check Delivery → task, refresh and failure at 375 and 1280 pixels. Exercise a real known PR separately and report gaps.

See the [Rust lesson](../learning/SPEC-008/guide.md).

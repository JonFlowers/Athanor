# Athanor · Start here for the next session

**Current mandate — documentation only.** Prepare SPEC-002 and MACH-002 through MACH-004 for Jonathan’s review. He asked for these documents before implementation. The earlier approval and publication instructions covered SPEC-001. They do not authorise a new feature, workflow, environment change, push, PR or merge.

## Establish the baseline

1. Read [AGENTS.md](AGENTS.md), the [roadmap](ROADMAP.md), [README](README.md), [principles](PRINCIPLES.md) and [cloud guide](CLOUD.md). Check the [quality register](machinery/qualities.yaml), [experiment](improvement/experiments/EXP-001.md) and [learning template](learning/TEMPLATE.md) before revising the machinery.
2. Check Git status, remote main, branches and open PRs. Preserve unrelated changes and untracked drafts. At this handover, [PR #1](https://github.com/JonFlowers/Athanor/pull/1) delivered the foundations and [PR #2](https://github.com/JonFlowers/Athanor/pull/2) merged at [9ee7f57](https://github.com/JonFlowers/Athanor/commit/9ee7f571dcd44e0bf8c6b630b89b9ff2e30c1eee).
3. Use the four drafts below as the starting point. Compare any separate planning-session output before editing. No independent output from that session was verified at handover. While the documentation PR is open, use its branch `codex/roadmap-handover` to read these files. After merge, use current main.

These read-only checks work from the repository root with Git. Use GitHub or its connector for PR status if the GitHub CLI is absent.

```bash
git status --short --branch
git rev-parse HEAD
git ls-remote --heads origin
```

## Next work allocation

Use up to four independent workers initially, each owning only its assigned draft. Confirm workspace isolation or distinct file ownership first. If delegation is unavailable, disclose it. A separate read-only reviewer should reconcile the four documents before the orchestrator presents decisions.

| Owner and draft | What to settle before requesting approval |
| --- | --- |
| Product · [SPEC-002.yaml](specs/SPEC-002.yaml) | Define directory selection, sorting, title whitespace, duplicate IDs, error ordering and no partial output. Confirm A1–A7 validation remains unchanged. The old Markdown specs are outside the YAML listing. |
| Platform · [MACH-002.md](specs/MACH-002.md) | Describe advisory GitHub Actions running the existing local checks, least privilege, retained failure evidence and manual review. Keep the stronger enforcement design deferred. |
| Environment · [MACH-003.md](specs/MACH-003.md) | Cover the reported missing gh in Codespaces, Git fallback, Rust disappearing between cloud sessions, locked dependencies and two independent cold starts. Separate Codex and Codespaces setup. |
| Quality · [MACH-004.md](specs/MACH-004.md) | Extend independent binary acceptance and mutation planning to listing. Challenge duplicate IDs, invalid files, unstable ordering, missing assertions and partial output. Preserve the existing validator controls. |

Once the draft is present, run the existing validator from the repository root.

```bash
cargo run --locked --quiet -- spec validate specs/SPEC-002.yaml
```

Expected output is `Valid SPEC-002`. This checks the structure of the draft. The list command has not been built. The existing `examples/valid.yaml` also uses SPEC-002 and remains a separate test fixture.

**Return to Jonathan** with the four draft revisions, unresolved decisions, dependencies and verification evidence. Record the exact revision and scope of any subsequent approval. Only then plan independent tests before implementation. Keep publication and merge decisions separate.

## What the previous team learned

- The delivered contract is [SPEC-001 revision 2](specs/reviews/SPEC-001-r2.md). Local checks on merged main passed. Before merge, the revised permission suite exercised 106 CLI cases on regular and root-run Linux and detected six deliberate faults. Those observations do not establish Windows support, fresh-session readiness or a protected EXP-001 pass. First external use and timed decision are unmeasured.
- Run [scripts/check.sh](scripts/check.sh) for the existing build and tests. Prefer an unprivileged user. The root test requires an executable temporary directory and permission to change the child’s identity. The [parser probe](specs/reviews/cycle-3/parser.md) explains why scalar style matters. Read the [Rust lesson](learning/SPEC-001/guide.md) for the current crate and dependency structure.
- Jonathan accepted unavailable GitHub branch enforcement as a constraint. Keep the repository private and retain his manual merge authority. Do not pursue upgrades. An hourly agent-managed Copilot watch was configured. Past requests lacked confirmation. Check for a real review of the exact commit and avoid repeat requests. Independent review still matters.
- Jonathan is the engineering director, product owner and Rust learner. Agents handle technical delivery. Use UK English, lead with observable behaviour and explain Rust foundations alongside real changes. Keep study optional.

## Refresh before handing off

Record the current main SHA and PR state, approved revisions and source of approval, work completed, outstanding drafts and their location, exact checks and results, unresolved risks, next owner and next human decision. Mark stale evidence when the candidate changes. Update the roadmap only when direction or phase status changes. Keep private answers and credentials out of both documents.

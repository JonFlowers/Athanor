# Athanor dashboard roadmap

Athanor observes engineering work from local Git checkouts. Each milestone builds on the previous one. Every integration is read-only. Credentials, project creation, automated decisions and orchestration stay outside the dashboard.

| Milestone | What you can do | Contract and evidence |
| --- | --- | --- |
| 0 · Investigation | Check which observations GitHub and Codex support | [Experiments](improvement/experiments/milestone-0.md) |
| 1 · Discovery | Scan Markdown with versioned frontmatter anywhere in a working tree | [SPEC-004](specs/SPEC-004.md) · [#8](https://github.com/JonFlowers/Athanor/pull/8) |
| 2 · Model | Trace relationships and diagnose broken links and cycles | [SPEC-005](specs/SPEC-005.md) · [#9](https://github.com/JonFlowers/Athanor/pull/9) |
| 3 · Dashboard | Browse the local project and inspect work | [SPEC-006](specs/SPEC-006.md) · [#10](https://github.com/JonFlowers/Athanor/pull/10) |
| 4 · Codex | Show assignments and poll an explicitly selected local server | [SPEC-007](specs/SPEC-007.md) · [#11](https://github.com/JonFlowers/Athanor/pull/11) · [Transport evidence](improvement/experiments/milestone-4a.md) |
| 5 · GitHub | Compare declared work with PRs, branches, review events and checks | [SPEC-008](specs/SPEC-008.md) · [#12](https://github.com/JonFlowers/Athanor/pull/12) |
| 6 · Activity | Measure observed transitions and delays in this browser | [SPEC-009](specs/SPEC-009.md) · [#13](https://github.com/JonFlowers/Athanor/pull/13) |
| 7 · Portfolio | Compare multiple working trees and open isolated project dashboards | [SPEC-010](specs/SPEC-010.md) · [#14](https://github.com/JonFlowers/Athanor/pull/14) |

## Verification boundaries

The Linux smoke test observed an idle thread on a deliberately shared CLI server. Active and waiting states use simulated protocol evidence. Mac Desktop compatibility still requires the native test in SPEC-007. The tested Windows Desktop installation did not expose a usable connection. Cloud task monitoring remains conditional on verified access.

Delivery uses the GitHub CLI and explicit PR numbers. A real read distinguished open and merged PRs. Mixed checks and review states were exercised with fixtures. Browser history measures what was seen at refresh time and cannot reconstruct unobserved changes. Portfolio isolates checkouts, with external evidence restricted to Main.

See the [command guide](README.md) for opt-in flags, trust boundaries and verification commands.

# Athanor

See [Cloud setup](CLOUD.md) for the first session.
A Rust CLI for running a spec-driven AI software factory. Agents write all code, tests and teaching material. Jonathan owns requirements, architecture decisions and approvals. He has engineering leadership and distributed systems experience and is learning Rust.

## First Codex session

Read AGENTS.md and specs/SPEC-001.md. Check Git, rustc, Cargo, rustfmt and Clippy availability. Report anything missing and suggest the smallest cloud setup fix. Inspect existing files and preserve unrelated work. Present the expected CLI output, ambiguities, test plan and proposed dependencies. Ask Jonathan to approve SPEC-001 or revise it. No implementation until approval. If approved, carry the task through verification, review and the lesson. Leave the diff for Jonathan to review.

## What we want to learn

Can one engineering director delegate delivery while maintaining quality and learning Rust? For each feature record human interventions, failed checks, rework, review findings and time or cost where measurable. Distinguish unavailable data from zero. Track learning separately through explanations and review exercises.

## Proposed sequence

1. Bootstrap with Codex Cloud, this brief, a testable spec and a human decision. Build only SPEC-001 first.
2. Add spec creation and listing. Design approval records tied to exact spec revisions. A status field alone must never authorise execution.
3. Run a mock agent in an isolated workspace, enforce scope and budgets, then add a real agent adapter. Keep policy, credentials and protected evaluation outside the agent's write access.
4. Add automated checks, bounded retries, independent PR review, human merge decisions and audit history. Test the harness by deliberately proposing a change to a protected test and verifying rejection.
5. Automate teaching and optional knowledge checks. Keep personal answers local. Track exposure separately from demonstrated understanding.
6. Trial Athanor on Relay, a separate Rust communications platform with simulated providers. First flow accepts an email, persists it, queues delivery and reports status. Later test retries, tenant isolation and idempotency under concurrency.

These are roadmap ideas. Do not implement future milestones or create Relay in the first task.

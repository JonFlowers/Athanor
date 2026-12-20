# Athanor

Athanor is an experimental Rust software factory. Its first command checks a local YAML specification before work begins. A valid document grants no permission to execute a task.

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

## Proposed sequence

1. Bootstrap with Codex Cloud, this brief, a testable spec and a human decision. Build only SPEC-001 first.
2. Add spec creation and listing. Design approval records tied to exact spec revisions. A status field alone must never authorise execution.
3. Run a mock agent in an isolated workspace, enforce scope and budgets, then add a real agent adapter. Keep policy, credentials and protected evaluation outside the agent's write access.
4. Add automated checks, bounded retries, independent PR review, human merge decisions and audit history. Test the harness by deliberately proposing a change to a protected test and verifying rejection.
5. Automate teaching and optional knowledge checks. Keep personal answers local. Track exposure separately from demonstrated understanding.
6. Trial Athanor on Relay, a separate Rust communications platform with simulated providers. First flow accepts an email, persists it, queues delivery and reports status. Later test retries, tenant isolation and idempotency under concurrency.

These are roadmap ideas. Do not implement future milestones or create Relay in the first task.


## Coordination site

The [coordination workspace](apps/coordination/README.md) lives under `apps/coordination/`, with its own Node dependencies and checks. Develop and review it in this repository alongside the Rust CLI. See [SPEC-002](specs/SPEC-002.md) for the migration scope and [the walkthrough](learning/SPEC-002/guide.md) for source, runtime and data boundaries. GitHub pushes do not automatically deploy the live Site.

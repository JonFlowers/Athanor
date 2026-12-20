# MACH-002 — Advisory pull request checks

Draft for Jonathan’s approval · Platform

## Decisions

- Run `bash scripts/check.sh` on pull requests to `main` when opened, reopened or updated. Record the PR head, base and tested merge commit separately.
- Jonathan retains manual merge authority. Before merging, confirm approved scope, independent review and a successful current run. Investigate missing, skipped, cancelled, stale or failed checks. After head or base changes, test a fresh merge commit and verify both parents. Re-running the old job can test a stale merge.
- Private branch enforcement is unavailable and deferred. Copilot automation attempts remain unconfirmed. Check existing requests and workflow history before considering further action. Do not submit duplicates.

## Dependencies and safeguards

Use `pull_request` on an ephemeral, unprivileged Linux runner with contents read permission only. Disable persisted checkout credentials. Exclude repository secrets and write grants. Pin external actions to reviewed commit SHAs. Follow MACH-003 for Rust, locked dependencies and the Unix permission test. Record any network isolation gap.

## Evidence and risks

Retain the run link, attempt, revisions, tool versions, exit status, named test results and sanitised failure logs. Distinguish provisioning errors from check failures. Demonstrate a clean pass and a disposable failing assertion that turns the job red.

At `9ee7f57`, the script checks formatting, Clippy, locked tests, named acceptance cases and valid and invalid CLI examples. A PR can change its own checks. Inspect workflow, script and test changes independently. Green status alone cannot establish MACH-004 coverage, EXP-001 success or approval.

## Rust learning

Trace a blank title from a Rust `Result` to exit code 1, stderr and empty stdout. Explain how an integration test observes all three.

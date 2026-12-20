# MACH-004 — Independent CLI acceptance

Draft for Jonathan’s approval. No trial results claimed.

## Decisions and dependencies

Approve the exact SPEC-002 revision, acceptance matrix and fault set together before implementation. An independent evaluator freezes fixtures and expected bytes outside implementer write access. Require rejection of both a changed expectation and a stale report. Without protection, label the exercise a rehearsal. Advisory CI cannot establish independence.

## Binary checks

Run `athanor spec list <directory>` in fresh local fixtures. Repeat with reversed file creation order. Capture exit status and raw streams. Every success requires exit 0 and empty stderr. Every failure requires empty stdout, a diagnostic on stderr and no panic.

| Case | Fixture and observation |
| --- | --- |
| L1 | Empty directory yields zero bytes. |
| L2 | z.yaml holds SPEC-003 titled First, a.yml SPEC-012 titled Last. Expect `SPEC-003\tFirst\nSPEC-012\tLast\n` using tab and LF bytes. |
| L3 | Under a spaced path, retain z.yaml and its exact line. Ignore Markdown including SPEC-001.md, uppercase extensions, nested YAML and symlinks. Use invalid decoys. |
| L4 | Use decoded title `  One\t\n  Two  `, then separately `One\u2003Two`. Expect `SPEC-003\tOne Two\n`. |
| L5 | Mix valid files with malformed YAML, invalid fields, invalid UTF-8 or unreadable YAML separately. Require exit 1, path and cause. |
| L6 | Duplicate an ID across extensions. Require exit 1, ID and both paths. |
| L7 | Missing directory, denied directory, enumeration failure or regular file yields exit 1, path and cause. Verify file and directory denial as an unprivileged user. Use a controlled filesystem fault for enumeration or mark unverified. |
| L8 | Missing, empty or extra argument yields exit 2 and usage. |
| L9 | Compare tree and input bytes throughout. Reject network and agent attempts in isolation, including denied attempts. Retain validator regressions. |

## Challenge and evidence

Retain every SPEC-001 r2 A1–A7 variant, EXP-001 F1–F6 and QLT-001–008 with Windows advisory. Separately seed filename sorting, malformed-file skipping, duplicate acceptance and writing a line before reporting malformed input against L2, L5, L6 and L5 respectively. Require passing clean runs before and after disposable single-fault builds. Record intended assertion failures. Surviving faults fail the evaluation. Unrelated failures, build errors, timeouts and missing observations are inconclusive.

Bind logs to approval, suite, policy, candidate, tools and independent review. Reverify changes. EXP-001 remains proposed, validator-only and cannot establish production readiness or general speed gains.

## Rust learning

Trace `Command::output`, byte comparisons and how collecting results before printing prevents partial output.

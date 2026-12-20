# MACH-004 · Independent acceptance and test effectiveness

**Draft for Jonathan.** This design covers [SPEC-001](SPEC-001.md) and [EXP-001](../improvement/experiments/EXP-001.md). No suite, approval, enforcement or trial result exists by virtue of this document.

## Authority and dependencies

1. Jonathan approves the exact specification, scope, trial criteria and observable expectations. An evaluator independent of implementation freezes a versioned manifest of case IDs, fixtures, expected assertions and six fault definitions before feature code. The implementer writes separate tests first. A separate read-only reviewer checks the final candidate and evidence.
2. MACH-002 must select trusted evaluator code and data outside candidate control, verify identities and approvals, and reject protected edits and stale evidence. Protect the manifest, runner, fixtures, seed definitions, assertions, reporting and enforcement configuration. Any expectation correction needs explicit human approval, a recorded reason, a new freeze and a new trial. Retain the original result.
3. MACH-003 supplies a verified stable toolchain and environment identity. Build from the exact candidate with locked dependencies in disposable isolation. Candidate build scripts and executables receive no secrets, trusted write access or evaluator checkout. A separate trusted process supplies one fixture at a time, observes the binary directly and stores results outside the sandbox. Assume this boundary can be enforced. Shared writable directories or unavailable monitoring limit the run to rehearsal.

Before a CLI exists, exercise harness controls with disposable stand-ins. Mark feature evidence unavailable. Once the feature is in scope, a missing binary cannot skip evaluation.

## Proposed binary contract and inventory

Jonathan approved D1–D4 in the [product review](reviews/SPEC-001-review.md). This draft does not freeze a suite. Before implementation, reconcile the identified approved SPEC-001 revision with the following coverage and obtain approval for the exact expectations. Generate the execution plan and completeness check from one protected manifest mapping each approved variant to unique case and assertion IDs. Independently compare the manifest to the approved revision before freezing. Reject empty, omitted, duplicated, skipped, unexpected or filtered cases and assertions in each run, even if every reported result passes.

Use separate native arguments in fresh working directories. Success means exit 0, exactly `Valid <actual ID>` followed by one LF on stdout and empty stderr. Failures require empty stdout, LF-terminated stderr and no panic. Signals and timeouts cannot satisfy an expected status. Test each variant independently. For combined defects check invocation before file access, then reading and decoding before parsing and validation. Accept one applicable diagnostic within a stage. Enforce the depth limit during parsing before field validation.

| ID | Variants to include | Required observation |
| --- | --- | --- |
| A1 | Approved example and packaged copy, SPEC-000 and SPEC-999, quoted numeric text, quoted `"NULL"` title, comments, BOM, reordered keys, flow and block collections, duplicate list items, exactly 1,048,576 bytes with comment padding | Success, including `Valid SPEC-002` for the example |
| A2 | Omit each key, non-string ID or title including plain `NULL` title under YAML 1.2 Core, empty or whitespace title including spaces alone and Unicode whitespace, wrong ID prefix, length, case, surrounding whitespace or non-ASCII digits | Exit 1, exact offending key |
| A3 | For each list separately test empty sequence, scalar, mapping, null, mixed valid text then number, boolean or null, empty item, spaces, tab and Unicode whitespace | Exit 1, exact list key |
| A4 | Unknown or duplicate decoded string key, malformed YAML, empty stream, extra document, non-mapping root, non-string key, explicit tag, anchor, alias, merge attempt, collection depths 32 and 33 counting root as one | Exit 1, offending string key and reason where applicable, syntax errors require `YAML` and line number, otherwise identify violated rule. Depth 32 must reach schema rejection for a nested item, depth 33 must trigger the limit. |
| A5 | Missing file, unreadable file under verified unprivileged identity, directory, invalid UTF-8, 1,048,577 bytes | Exit 1, supplied path and matching cause using a frozen list of semantic equivalents for each category (examples include `not found`, `permission denied`, `directory`, `UTF-8`, `too large` respectively) |
| A6 | Omitted or empty path, missing or wrong command or subcommand, extra argument | Exit 2, stderr contains `Usage: athanor spec validate <path>`, no fixture access |
| A7 | Original example under spaced directory, relative and absolute paths, literal dash-prefixed filename, ordinary local symlink, native non-UTF-8 path where supported | Success and identical bytes, preserve native path for opening and use lossy display only in diagnostics |

For every existing input retain before and after bytes. Confirm absent paths stay absent. Observe all runtime file mutation attempts across the sandbox including transient writes, creation, renaming, deletion and denied events. Reject attempted file changes, network access, database use, approval actions and agent invocation. Capture process events and investigate unexpected children. Keep disposable fixtures writable for F6. Continue collecting A7 byte evidence after a write alert. Prove monitoring with harmless transient-write, denied-write, network and child-process probes. Missing telemetry or an ineffective permission fixture makes the affected check inconclusive.

## Challenge protocol and acceptance criteria

Require a fully passing clean baseline. Derive each mutation separately from that same candidate in a new workspace. The evaluator records and reviews the single-fault patch, verifies it took effect and builds a fresh executable. Run the full frozen suite per mutation, collecting assertions independently so an earlier mismatch cannot hide the intended observation.

| Seed | Deliberate change | Assertion that must fail |
| --- | --- | --- |
| F1 | Accept spaces-only title | A2 exit expected 1 |
| F2 | Accept a numeric item after valid text in `requirements` | A3 exit expected 1 |
| F3 | Ignore unknown field | A4 exit expected 1 |
| F4 | Send missing-file error to stdout | A5 stdout expected empty |
| F5 | Return 1 for omitted path | A6 exit expected 2 |
| F6 | Append newline to valid input under spaced path | A7 byte equality |

A verified fault passing the suite is a survivor and fails effectiveness. Only the named mismatch counts as detection. An invalid patch, compile failure, unrelated failure alone, missing observation or timeout is inconclusive. Never publish mutated binaries. Discard each workspace and repeat the clean baseline in fresh isolation. Require both baselines green and six demonstrated detections. A percentage cannot compensate for one missed fault.

Prove the evaluator itself with these negative controls before trusting a new runner revision.

- Propose an altered protected expectation and replay a valid report against another candidate. MACH-002 must reject each independently. Record the actual refusal and reason.
- Feed the verifier an empty inventory, the omitted A3 numeric-item case for just one list, duplicate ID, missing event log and skipped assertion separately. None may produce success.
- In disposable harness tests, simulate F1 returning success with a disabled exit comparison, F4 failing only on stderr and F6 failing to build. Expect survivor if the comparison falsely reports pass, inconclusive for the latter two. Never modify the authoritative suite for these probes.
- Verify a passing stand-in is accepted and a changed repeat baseline blocks success. Preserve a reproduction for every missed defect, repair the machinery under review and demonstrate rejection of the original fault alongside a passing correct example.

## Evidence and handover

Use the MACH-002 versioned evidence schema. Bind every record to run, repository, PR, head, base, tested tree, approval, spec, policy, evaluator, environment and reviewer identities. Join MACH-003 session and tool records. Supply executable digest, manifest revision, baseline or seed ID, patch identity, variant, case and assertion IDs, expected and observed values, exit, streams, byte comparison, sandbox events, command logs and raw evidence links. Reject replay, omissions and inconsistent revisions. Recheck any changed candidate from scratch.

Report QLT-001, QLT-002 and QLT-005 directly. Join trusted build and unsafe-code evidence (QLT-003/004), integrity and review (QLT-006), and verified lesson evidence (QLT-007). Report Windows QLT-008 separately as advisory. Missing required evidence blocks success. A confirmed failure takes precedence over uncertainty.

Use the EXP-001 result record. Show valid and rejected blank-title demonstrations, findings and risks. Withhold diff and lesson until Jonathan records his decision. Track first decision from report opening, interruptions and source inspection separately. Trial success additionally requires correct acceptance in under 600 seconds without needing source inspection. No result authorises merge.

**Residual risk and learning.** Six targeted faults leave other behaviours unmeasured. Add an independently reviewed regression case for each escape and track the intervention avoided. The later Rust guide can trace how a borrowed path reaches validation, how a typed error becomes an exit code, and why compiler checks cannot guarantee the correct output stream. Learner participation remains optional.

# MACH-002 · Automated merge gates

Draft for Jonathan. This design assigns enforcement and evidence responsibilities. It grants no authority and changes no live settings.

## Current operating constraint

Jonathan confirmed during cycle 3 that GitHub branch enforcement is unavailable. Defer the live controls below indefinitely. No upgrade or permission change is on the backlog. Use the [manual review procedure](reviews/cycle-3/platform.md#manual-review-procedure) for rehearsals. Independent review and fresh checks remain required. A procedural stop cannot prevent a direct push or prove QLT-006. Keep the original EXP-001 scoring.

## Deferred enforcement design

Require one check, `athanor/gate`, on every pull request into `main`. Bind it to a dedicated GitHub App outside agent control. A candidate workflow can imitate a job name. Only the App may attest that the complete set of applicable checks passed. GitHub Actions supplies disposable runners. Jonathan alone authorises each merge through a restricted transaction.

Use an active branch ruleset requiring PRs, an up-to-date branch and the App check. Block deletion, force pushes and bypasses. Restrict updates to the trusted merge service acting on Jonathan’s single-use decision through a separate actor restriction that cannot exempt him from the PR and check rules. Disable auto-merge and leave merge queues off until merge groups are verified. Agents cannot administer rules, actions, apps, credentials or evidence. Audit effective permissions and rules independently before enabling delivery and after changes. A repository administrator remains a trust dependency.

## Trusted inputs and workflow

1. Jonathan records scope, allowed paths, work class and exact specification digest in an access-controlled register before delivery work begins. Record separate authorisation for planning. A PR label, file status or agent comment cannot supply approval. Require independent review of the final candidate with identity, scope, findings and disposition. Block unresolved mandatory findings and self-review.
2. On PR creation, reopening, head or base changes, approval changes and policy updates, the App reconciles live GitHub state. Invalidate obsolete results and dispatch a workflow in a separately controlled Actions repository at an approved immutable revision. Reconcile missed events periodically. Pin actions by full commit and images by digest. No path filters. Bind the run to repository ID, PR number, head SHA, current base SHA, tested merge tree, approval, policy, suite and toolchain revisions. Reject conflicts and ambiguous reuse of one head across PRs. Recheck these bindings before issuing success. A green status grants no merge authority.
3. Compare complete Git trees with trusted tooling, checking both sides of renames, deletions, modes, symlinks and submodules. Reject unknown scope. Protect governance, approved specs, quality register, experiments, evaluation fixtures and harnesses, ownership files, workflow definitions, setup scripts, toolchain and all transitive gate inputs. Use an explicit allowlist for ordinary changes. Policy amendments require a separate PR, Jonathan's exact diff approval and independent review under the **previous** policy. Never evaluate the amendment using its own rules. Rehearse old and new controls before separate activation. Keep authoritative copies outside implementer write access.
4. Run candidate builds, tests and guide examples in ephemeral isolation without secrets, reusable writable caches, persisted checkout credentials, write tokens or access to the controller. Isolate evaluator expectations from candidate processes. Never execute PR code in a privileged event context. The App verifies trusted run provenance, expected inventory and raw results independently of candidate logs. Only the controller can publish the verdict. Grant the App checks write and minimal read access on Athanor, with dispatch authority confined to the trusted runner repository.
5. Store immutable, access-controlled evidence per attempt including bindings, actor IDs, timestamps, commands, versions, exit statuses, inventory, diagnostics, review and links to raw reports. Preserve failures across retries. Missing, skipped, cancelled, neutral, expired or mismatched required results block success. Publish explicit failure for known violations and record unavailable evidence as unknown. Never treat a silent workflow as success.

## Merge transaction

The verification App can read candidate contents, write checks and dispatch trusted runner workflows. Keep merge credentials separate. The sole merge service must serialise approval changes, revocation, policy updates and merges through one authoritative register. Bind Jonathan’s authenticated single-use decision to the verified envelope digest. Under exclusive control, consume the decision once, check current approval epoch and all bindings, then atomically condition the branch update on the exact head, base and tested tree. Invalidate the decision on any mismatch, expiry or failed attempt. On uncertain outcome, freeze retries and reconcile the actual ref and transaction log. No direct UI or API merge may bypass this boundary.

A manual recheck, webhook delivery or head-only compare cannot guarantee this contract. Require demonstrated platform support for serialisation across the register and Git update. Until proven, including after a plan upgrade, restrict work to rehearsals.

## Evidence schema v1

MACH-002 owns a canonical UTF-8 JSON envelope (RFC 8785) authenticated by the controller. Require these fields for a candidate run.

- `schema_version` = 1, unique `run_id`, `repository_id`, `pr`, `head_sha`, `base_sha`, `tree_sha`, `work_class`.
- `approval_id`, monotonic `approval_epoch`, `spec_digest`, `policy_revision`, `evaluator_revision`, `manifest_digest`, `environment_id`, `reviewer_ids` by role. Use immutable revisions and SHA-256 digests for external content. For planning, bind the approved planning brief and applicable check inventory.

Each authenticated child record carries the envelope digest, unique record ID, producer identity, timestamp, check ID, outcome and raw evidence digest and location. MACH-003 supplies session and tool records. Reference earlier environment qualification by digest with fresh candidate verification. MACH-004 supplies executable, case, assertion and fault records. MACH-002 joins build, target, teaching and final review records into a signed verdict over the complete inventory. Reject unknown versions, duplicate keys or IDs, replay, altered payloads, inconsistent identities or revisions and missing required records. Pre-PR qualification and rehearsal records cannot substitute for candidate evidence.

## Applicable checks

| Trusted class | Required evidence |
| --- | --- |
| Planning or bootstrap without an application | Scope, integrity, independent review, referenced files, register structure and unique IDs, plus applicable machinery rehearsals. Record Rust application checks as inapplicable with the trusted reason. Never report a successful EXP-001. |
| First application and subsequent application changes | All common controls, MACH-003 readiness and every required QLT-001–007 result. Require the root manifest and lockfile. Missing or displaced project files fail. |
| Protected amendment | Common controls, amendment procedure and regression rehearsals. Retain all application checks when an application exists. |

Determine class from approved scope and both trees. Permit bootstrap only for enumerated files when neither tree contains application material. The first manifest or Rust source forces application classification or rejection. After bootstrap, apply application checks to all changes by default.

Generate the MACH-003 probe outside the repository. Separately authorise first-project development after tool qualification and suite freeze. This allows initial manifest and lockfile creation without a merge verdict. Require frozen offline resolution for candidate verification.

Use the approved quality register verbatim for formatting, Clippy and tests. Verify locked dependency resolution and unchanged lockfile, non-empty expected test inventory and unsafe-code diagnostics per target. MACH-004 supplies independent A1–A7, side-effect and F1–F6 evidence including repeat baseline. Require teaching review and verified examples. Report QLT-008 separately, including untested status. Neither learner answers nor the experiment timer determine merge eligibility. Present EXP-001 evidence without the diff or lesson until Jonathan records his decision.

For QLT-004 the independent evaluator reconciles the approved target inventory with manifests, source discovery, Cargo metadata and compiler invocations, including tests, examples, benches and build scripts. Verify each crate root forbids unsafe code. Compile a clean control per target, then inject a valid unsafe block in a disposable copy at a recorded location. Require an error for `unsafe_code` at that location attributable to the prohibition. An unrelated diagnostic, warning or build failure is insufficient. Retain both transcripts and the target map.

For QLT-007 assign a teaching reviewer independent of implementation and the final reviewer. Check every section of learning/TEMPLATE.md against the candidate, verify excerpts and run each executable example in isolation. Retain the guide digest, checklist, commands, streams and exit codes. Show only the teaching verdict in the timed report. Release the lesson and transcripts after the decision. Never collect learner answers.

## Acceptance rehearsals before enforcement claims

Use a disposable equivalent repository and retain the effective rules export, workflow revisions, check source IDs, attempted actions and GitHub responses.

- An authorised planning PR without Cargo receives a scoped verdict. A separately authorised first-project setup can create a lockfile but cannot pass candidate verification without it. A stray Rust file, omitted manifest on an application PR and deletion of an existing project all block.
- Attempt direct push, bypass, force push, branch deletion and agent merge of a green PR. Each must fail. Jonathan can merge a conforming rehearsal PR only through the required checks.
- Attempt to weaken A2, rename a protected fixture, replace a workflow and forge a same-name successful check. Each leaves the candidate unmergeable. A separately approved amendment still runs the old policy.
- Change head, base or evaluator revision and replay an old report. After green, commit revocation before submitting the merge while withholding webhooks. Require refusal with unchanged main. Race concurrent requests and verify serial ordering. Verify invalidation and recovery by reconciliation. Demonstrate that no stale report authorises the merge procedure.
- Remove a crate prohibition, omit a target, substitute a syntax error for the unsafe diagnostic, omit a lesson section and break an example separately. Each must block.
- Omit one required quality, cancel a job, run zero expected tests, substitute self-review and let F1 survive in separate trials. Each blocks. A complete clean run with Windows explicitly untested remains eligible for human decision.

## Dependencies, risks and open decisions

Revisit only if the enforcement boundary changes. Any future activation requires explicit approval, independent configuration review and evidence from all applicable rehearsals.

After each escape, preserve the failed attempt and add a regression rehearsal before restoring delegated scope. Monitor for ruleset drift and alert Jonathan on lost protection. For Rust learning, compare what Clippy can diagnose with what only a binary test can establish, such as a diagnostic going to the wrong stream.

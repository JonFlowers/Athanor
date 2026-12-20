# MACH-003 · Reproducible cloud readiness

**Draft for Jonathan.** Design only. No installation, configuration change or fresh-session trial has been authorised by this document.

## Failure and scope

Rust worked in one cloud session and was missing later. The cause is unknown. A cached home directory, a missing setup hook and a shell-specific PATH can each hide this failure. At main b0c2506, `scripts/setup.sh` requires rustup and installs floating stable. The devcontainer runs it on creation. Codex Cloud has separate setup and maintenance settings. A successful interactive check proves only that session's state.

## Proposed contract

1. **Select a stable release.** Use one reviewed exact stable version in `rust-toolchain.toml` with the minimal profile, rustfmt and Clippy. Resolve the same file in setup, Codespaces and CI. Pin controllable images by digest and record provider-managed image identifiers, host target, Git, rustup and linker versions. Requalify changes. Unidentified images limit reproducibility. The goal is consistent tools and locked dependencies, with no claim of byte-identical binaries.
2. **Provision outside the task.** Configure Codex setup and maintenance where supported and Codespaces post-create to run `bash scripts/setup.sh` from a trusted revision. Require Git, Bash, a working native linker and rustup on the image. If rustup is absent, report the image prerequisite and propose an approved Rust-capable image. Make the proxy path available to the actual task user across shells. Provision the pinned tools idempotently. Restrict downloads to approved distribution and registry sources during setup. Use no secrets. Never execute candidate setup scripts with trusted privileges.
3. **Verify separately.** A protected preflight runs at each task start from the checkout in a fresh non-interactive process under the task identity. Disable network and implicit installation. Check executable resolution, active toolchain, host and components against the approved selection. Run `git --version`, `rustc -Vv`, `cargo -V`, `cargo fmt --version` and `cargo clippy --version`. Generate the fixture outside the candidate tree with no inherited candidate Cargo configuration or build artefacts. In disposable storage with a space in its path, use the same pinned toolchain to format-check, lint with warnings denied, build, run and test a trusted dependency-free fixture offline. Require exact expected output and one known passing test. Discard fixture state. A proxy on PATH or a successful setup alone cannot satisfy this check.
4. **Separate tooling qualification from application verification.** MACH-002 selects the class from trusted approval and both trees. The preflight cannot downgrade it. Deny network during the validator run.

   | Stage | Preconditions and result |
   | --- | --- |
   | Planning without a crate | No application material in either tree. Report application checks as inapplicable. The external probe cannot introduce Rust files into the candidate. |
   | Authorised first-project development | After Codex qualification, independent suite freeze and explicit implementation authority, allow tests first and creation of the initial manifest and lockfile. Limit registry access to approved dependency resolution. This yields no candidate verdict. |
   | First and subsequent application candidates | Demand root Cargo.toml and Cargo.lock. Run `cargo fetch --locked` in isolated provisioning and `cargo metadata --frozen` offline. Require unchanged lockfile bytes. Missing, stale or incomplete inputs block verification. Never regenerate the lockfile during evaluation. |

5. **Fail closed.** Emit a non-zero status with failing stage, expected and observed state and smallest repair. Preserve failed evidence. Reprovision through the approved hook and rerun from a new process. Missing evidence blocks readiness. Planning can continue with an explicit limitation.

## Acceptance and evidence

| ID | Independent rehearsal | Required observation |
| --- | --- | --- |
| E1 | Start two separately provisioned Codex sessions at one revision without inherited user state or writable caches. Repeat in Codespaces before claiming parity. | Distinct provider session records show automatic setup and matching pinned tools. Both offline probes pass without manual shell repair. Two shells on one host cannot establish this. |
| E2 | Repeat setup, then resume a cached environment through maintenance if available. | No tracked changes, same tool versions and a fresh passing task probe. Record unavailable hooks explicitly. |
| E3 | In disposable copies separately hide rustup during setup, remove Rust from task PATH after setup, remove Clippy, select a wrong compiler and break linking. | Each fails at the intended check. Restore the approved configuration and repeat E1 after fixing the regression. |
| E4 | Rehearse planning with an unchanged tree after the probe, authorised first-project creation without a prior lock, complete locked CLI verification, removal of either project file, stale lock and missing cached dependency offline. | Only the complete locked CLI qualifies for candidate readiness. Planning and first-project creation receive distinct scoped results. No fallback to bootstrap, implicit fetch or lock rewrite. |
| E5 | Replay a successful record against another candidate or altered pin. | Trusted consumer rejects both and requires fresh evidence. |

Use the versioned MACH-002 evidence schema. Attach session and tool records to its run, repository, PR, head, base, tested tree, approval, policy, evaluator, environment and reviewer identities. Mark non-PR qualification explicitly with its source revision. It can establish a prerequisite only. Each candidate requires fresh probe results under its own bindings. E5 must also reject missing records, inconsistent revisions and cross-run substitution.

Retain sanitised command logs, expected and actual results, exit codes, timestamps, session and cache provenance, provider configuration revision, image, resolved tool paths and versions, candidate, approved scope, policy and probe revisions, toolchain and lockfile digests where applicable. Keep records outside the implementer's write access. Record missing data as unknown. Repeat E1 after image, hook, pin or material environment changes. Add a regression case for every newly observed failure.

## Dependencies and decisions

MACH-002 should protect the pins, setup and verifier and run the probe independently in CI. CI success cannot attest to Codex provisioning. MACH-004 needs isolated, verified build environments. QLT-003 still requires the candidate commands and test inventory. QLT-006 requires trusted provenance. Windows remains advisory under QLT-008.

Assume the provider exposes session identity and a way to start clean. If unavailable, label E1 unverified. Shared caches risk contamination and upstream outages can block provisioning. Keep candidate writes isolated from trusted caches. Require Codex qualification for cloud implementation and report Codespaces parity separately. Seek explicit approval for concrete pin, image, network or configuration changes before applying them.

**Rust learning opportunity.** Compare the compiler selected by rustup with the dependency versions selected by Cargo.lock. Why can the same lockfile still produce a different Clippy result after a stable update?

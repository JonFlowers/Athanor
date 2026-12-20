# MACH-003 — Repeatable cloud sessions

Draft for Jonathan’s approval. No provisioning authorised.

## Decisions proposed

- Pin stable Rust 1.100.1 with matching Cargo, rustfmt and Clippy across both environments, subject to confirming release availability. Review upgrades explicitly.
- Keep `gh` optional. If absent in Codespaces, use `git status --short --branch`, `git rev-parse HEAD` and `git diff` locally. When authorised and connected, compare against `git ls-remote origin refs/heads/main`. Git alone cannot establish PR approval or check status.

## Evidence and dependencies

At 9ee7f57, CLOUD.md records moving stable. The Codespaces devcontainer runs `bash scripts/setup.sh` on creation. Codex Cloud needs separate operator-managed setup and maintenance. Neither environment can rely on the other’s cache.

Prefer a prebuilt image with Git, Bash, rustup and a native linker. During authorised provisioning, require committed Cargo.toml and Cargo.lock, then run `cargo fetch --locked` as the task user. Never regenerate the lockfile to recover.

## Acceptance and risks

Run two independent cold starts per environment at the same SHA. Record fresh session identifiers, task identity, PATH, tool versions, Git fallback results and sanitised logs. Verify exact versions using CLOUD.md. Export RUSTUP_TOOLCHAIN for the verified toolchain so the script uses it too. With network disabled and CARGO_NET_OFFLINE=true, run frozen metadata, `bash scripts/check.sh`, a frozen build and the lockfile diff against HEAD. Require unchanged lockfile, passing Unix permission tests and both CLI probes.

A warm cache or privileged user can mask failures. Preserve the first error and repeat from a fresh session after authorised correction.

## Rust learning

Explain how a compiler pin, `--locked` and `--frozen` each affect reproducibility.

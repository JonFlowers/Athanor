# Athanor in the cloud

## Provision the environment

Use a clean Linux checkout of the exact candidate with Git, Bash, rustup and a native linker. Keep secrets out of build and test processes. Codex Cloud and Codespaces have separate filesystems and setup hooks. The Codespaces devcontainer invokes `bash scripts/setup.sh` on creation. Codex setup and maintenance must be configured separately by an authorised operator.

The current setup script and `rust-toolchain.toml` follow moving stable. A successful setup alone cannot guarantee Rust 1.100.1 in the next task. Prefer an image with the exact toolchain already installed. If absent, an authorised provisioning step can run the following command once per clean image, with access to the Rust distribution service.

```bash
rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy
```

## Check each fresh session

Run the following blocks in order in one Bash session at the repository root. The first checks the actual task user's tools. It accepts the installed stable alias only when it resolves to the exact release. Otherwise it requires the numbered installation. No default override is needed.

```bash
set -eu
git --version
rustup toolchain list
toolchain=1.100.1
if rustup run stable rustc -V | grep -q '^rustc 1\.100\.1 '; then
    toolchain=stable
fi
rustup run "$toolchain" rustc -Vv
rustup run "$toolchain" rustc -V | grep '^rustc 1\.100\.1 '
rustup run "$toolchain" cargo -V | grep '^cargo 1\.100\.1 '
rustup run "$toolchain" cargo fmt --version
rustup run "$toolchain" cargo clippy --version
```

If a check fails, retain the error and check the task user's PATH, toolchain and setup logs. Correct the approved image or provisioning hook and repeat in a new session. Record the candidate revision and tool versions. Two independent cold starts are needed to demonstrate repeatability.

## Fetch and verify the validator

Prefer an unprivileged runner. On Unix, the A5 permission test checks that the CLI can read a valid file, then removes access and expects a permission diagnostic. When running as root, the test launches a copy of the binary under UID and GID 65534. The runner must allow that identity change and provide an executable temporary directory with traversable parents. If the container restricts either, run the suite as an ordinary user. The test remains mandatory on Unix.

Use the candidate's committed manifest and lockfile. A checkout missing either is incomplete for application verification. Never regenerate the lockfile to make a check pass. Fetch dependencies during provisioning with access to `index.crates.io` and `static.crates.io` if needed.

```bash
test -f Cargo.toml
test -f Cargo.lock
rustup run "$toolchain" cargo fetch --locked
```

Use the populated Cargo cache under the same task identity. Run in an isolated environment with network access disabled. Cargo offline mode only controls Cargo's own dependency access.

```bash
export CARGO_NET_OFFLINE=true
rustup run "$toolchain" cargo metadata --frozen --format-version 1 > /dev/null
rustup run "$toolchain" cargo fmt --check
rustup run "$toolchain" cargo clippy --locked --all-targets -- -D warnings
rustup run "$toolchain" cargo test --locked
rustup run "$toolchain" cargo build --frozen
git diff --exit-code HEAD -- Cargo.lock
./target/debug/athanor spec validate examples/valid.yaml
```

The last command should exit 0, print `Valid SPEC-002` on one line and leave stderr empty. The path assumes Cargo's default target directory. Record test names and results alongside the demonstration. A local run cannot establish independent evaluation or merge approval. See [README](README.md) for the CLI demonstration and [the Rust guide](learning/SPEC-001/guide.md) for optional study after the delivery decision.

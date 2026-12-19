# Athanor in the cloud

## Set up once

1. Create a private GitHub repository named athanor. Commit the contents of the Athanor folder at the repository root. Include .devcontainer and .gitignore. Check that README.md and .devcontainer/devcontainer.json are visible at the top level and under .devcontainer respectively.
2. In the repository choose Code → Codespaces → Create codespace on main. Start with the smallest available machine. The container runs scripts/setup.sh. In its terminal check rustc --version and cargo clippy --version. There is no Cargo project until the first feature is approved and implemented.
3. In [Codex Cloud](https://chatgpt.com/codex), connect GitHub and select this repository. In the cloud environment use the default image and set the setup command to `bash scripts/setup.sh`. Use the same command for maintenance when available. The Codespaces configuration applies only to Codespaces. Both environments need rustup and access to the Rust distribution servers during setup.
4. Send the prompt below. For the first implementation Cargo must resolve new dependencies. If needed, allow limited agent access to index.crates.io and static.crates.io for crates.io dependencies. Keep secrets out of the environment. Commit Cargo.lock with the CLI so subsequent setups can fetch the locked dependencies. Revisit network access after bootstrap.

## First task

> Read README.md, AGENTS.md, specs/SPEC-001.md and learning/TEMPLATE.md. Check the Rust tools, explain what the first command will do, propose dependencies and a test plan, and identify any unclear requirements. Stop for my approval of SPEC-001 before editing. Once approved, write the tests and implementation, run all checks, review the diff and produce learning/SPEC-001/guide.md. Show me the evidence and leave the merge decision to me.

## Review a lesson

Codex Cloud and Codespaces have separate filesystems. Once you have reviewed the Codex diff, open a pull request from Codex. In a clean Codespace for this repository, check out the PR using its number (replace 12 below). Inspect the diff before running code.

```bash
gh pr checkout 12
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo run --locked -- spec validate examples/valid.yaml
```

Expect `Valid SPEC-002`. Read learning/SPEC-001/guide.md beside the implementation. Try changing a copy of the example to contain an empty title. Predict the exit status and inspect it with `echo $?` immediately after the command.

Stop the Codespace when finished to conserve compute. Stored environments can still use storage quota. Save work to Git before deleting an environment. Repository instructions are guidance. Independent CI, protected tests and enforced approvals remain future work.

# Working agreement

- Agents own implementation, tests, documentation and Rust lessons. Never ask Jonathan to write code. Use UK English in explanations.
- Start from an approved spec. Record explicit human approval and scope in the work summary. Never infer approval from a file or approve your own work. Revisit changed requirements with Jonathan.
- For each feature, write acceptance tests from the spec before implementation. Keep test expectations stable. Report any necessary correction explicitly. Never weaken checks, edit governance or expand scope to make a run pass.
- Use stable Rust, a small Cargo project and minimal justified dependencies. Prefer idiomatic ownership and helpful typed errors. Forbid unsafe code in first-party crates. Avoid panics on user input. Use portable paths and commands that work in Linux Bash and remain portable to Windows.
- Run cargo fmt --check, cargo clippy --all-targets -- -D warnings and cargo test. Report actual results and unresolved checks. Exercise the built CLI with valid and invalid inputs.
- Review the final diff for correctness, scope and missing tests. Request a separate read-only review and teaching pass when available. Identify self-review clearly if independent review is unavailable. Fix issues and recheck before handover.
- Every substantive change includes learning/SPEC-NNN/guide.md using learning/TEMPLATE.md. Refresh it after code changes. Completing a lesson is optional for the learner.
- Finish with behaviour, changed files, demo commands, test evidence, residual risks, guide link and one question for the learner. Leave merge approval to Jonathan. Do not publish, push, change machine settings or install system tools without permission.
- These instructions guide behaviour. They do not technically enforce isolation, policy or branch protection. Label enforcement gaps honestly.

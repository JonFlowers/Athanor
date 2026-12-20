# SPEC-001 · Product and architecture review

> Historical review. Jonathan subsequently approved D1–D4. See [revision 2](SPEC-001-r2.md) for the delivered contract.

Draft for Jonathan. Reviewed [SPEC-001](../SPEC-001.md) against main b0c2506, EXP-001 and QLT-001–008. The original remains unchanged. This proposal grants no implementation authority.

## Decisions awaiting Jonathan

| Decision | Gap and consequence | Proposed choice |
| --- | --- | --- |
| D1 · Invocation | Extra arguments, flags and paths starting with a dash could behave differently across CLI libraries. | Match the exact argument shape below. Treat the path literally. |
| D2 · Data model | YAML coercion, duplicate keys and multiple documents can hide invalid requirements. “Blank” and the ID range need boundaries. | Use the restricted YAML profile below, Unicode whitespace and the entire three-digit range. |
| D3 · Diagnostics | “Useful” is subjective. Exact OS messages vary. Several errors can coexist. | Require stable diagnostic components, allow detail, report one actionable error. |
| D4 · Resource limits | A large or deeply nested input could exhaust memory before validation. | For this local trial cap input at 1 MiB and collection nesting at 32 levels. Reject excess as input errors. Revisit with real files or before handling untrusted repositories. |

Record the choices in an identified revision and approve that revision and its scope before freezing expectations. A changed public contract needs a fresh decision.

## Proposed revision

Retain the story, example, scope, README demonstrations and teaching obligations. Replace the command rules and acceptance table with the following.

Run `athanor spec validate <path>` locally. Require three arguments after the executable, with the first two matching exactly and a non-empty final argument. No option parsing or stdin mode. Resolve relative paths from the working directory and accept absolute paths. A quoted path containing spaces is one argument. Read one local regular file, following ordinary local symlinks. The trial assumes a local filesystem and stable inputs. Remote mounts, devices and concurrent replacement are outside the trial.

Validate at most 1,048,576 bytes including an optional leading UTF-8 BOM. Decode strictly as UTF-8. Accept one YAML 1.2 Core schema document with a mapping at its root. Accept comments, flow or block collections and arbitrary key order. Count the root collection as level one. Reject duplicate decoded keys, non-string keys, explicit tags, anchors, aliases and extra documents. No merge expansion. Require exactly these case-sensitive keys.

- `id` is a string matching the entire literal `SPEC-` followed by three ASCII digits, including 000 and 999. Never trim it.
- `title` is a non-blank string.
- `requirements` and `acceptance_criteria` are each non-empty sequences of non-blank strings. Duplicate items are allowed. No semantic scoring or cross-reference checks.

A blank string is empty after Rust `str::trim` removes Unicode whitespace. Test decoded values. Quoted `"42"` is text, plain `42` is numeric, and plain `true` and `null` are invalid as strings. Never coerce values.

On success exit 0 with exactly `Valid <id>` and one LF on stdout, empty stderr. On failure leave stdout empty, emit a diagnostic on stderr ending in LF and never panic. Check invocation before opening files, then read and decode, parse and validate. One applicable diagnostic suffices for multiple defects. Diagnostics may add context. No file writes, network, database, approvals or agent invocation. Success only confirms structure.

| ID | Exercise each variant through the binary | Required observation |
| --- | --- | --- |
| A1 | Original example in examples/valid.yaml, alternate IDs at both boundaries, quoted numeric text, comments, BOM, reordered keys, exactly 1 MiB with comment padding | Success with actual ID, including `Valid SPEC-002` for the example |
| A2 | Omit each key separately, non-string ID or title, empty or whitespace title, wrong ID prefix, length, case, surrounding whitespace or non-ASCII digits | Exit 1, exact offending key in stderr |
| A3 | For each list separately exercise empty sequence, scalar, mapping, null, non-string item after valid text, empty item, spaces, tab and Unicode whitespace | Exit 1, exact list key in stderr |
| A4 | Unknown or duplicate string key, malformed YAML, empty stream, extra document, non-mapping root, non-string key, forbidden YAML features, nesting above cap | Exit 1, name offending string key and reason where applicable. For syntax errors require `YAML` and a line number. For remaining cases identify the violated rule. |
| A5 | Missing file, unreadable file, directory, invalid UTF-8, 1 MiB plus one byte | Exit 1, supplied path and corresponding cause such as `not found`, `permission denied`, `directory`, `UTF-8` or `too large` |
| A6 | Omitted or empty path, missing or wrong command or subcommand, extra argument | Exit 2, stderr contains `Usage: athanor spec validate <path>` |
| A7 | Original valid input under a directory containing spaces, relative and absolute paths, literal dash-prefixed filename | Same success as A1, identical input bytes afterwards |

For example, a title of three spaces yields exit 1, empty stdout and a possible stderr line of `title must not be blank`. For native paths that cannot be displayed as UTF-8, use a lossy display only in diagnostics. Preserve native bytes or code units for opening the file.

## Architecture, dependencies and risks

Prefer one safe, stable Rust Cargo package. Separate argument handling with `args_os` and `PathBuf`, bounded file reading, pure validation and rendering of typed errors to streams and exit codes. Read at most the cap plus one byte to detect overflow. Keep OS errors as sources. Attach field names before reporting conversion failures. This keeps CLI behaviour testable without coupling it to parser wording.

Evaluate `yaml-rust2` as a single direct parser dependency after approval. Verify event-level key, scalar style, tag and depth handling plus Core scalar resolution before choosing it. A map built too early can discard duplicates. A parser that silently coerces values or only checks depth after allocation fails the design. Report gaps before adding dependencies or changing the profile. Review maintenance, licence and transitive dependencies and commit Cargo.lock. Standard library argument handling, file access and process tests should suffice. No parser compatibility has been demonstrated yet.

## Verification and improvements

- MACH-003 supplies reproducible tooling. MACH-004 should freeze independent cases for every approved row and EXP-001 F1–F6 before implementation. Keep the original fault assertions intact. Use an unprivileged process for permission denial and a writable isolated fixture for F6.
- MACH-002 should require fresh evidence against the approved revision. Record per-case streams, status, input bytes and sandbox events. Observe writes beyond the input file if the broader no-write rule is adopted. Treat absent observations as unknown. Keep the PowerShell comparison advisory under QLT-008.
- Add a machine-checked inventory linking each approved variant to a protected case and its assertion. Challenge it by dropping one list's non-string case. The inventory must reject that omission even if all remaining tests pass.
- For the optional lesson trace ownership of a path and byte buffer, the lifetime of a borrowed UTF-8 slice and how `Result` carries a field error to exit 1. Contrast compiler checks with the binary test that proves stdout stayed empty. Use verified code and examples after implementation.

# SPEC-001 · Validate a specification · Revision 2

Candidate incorporating Jonathan’s decisions D1–D4 on invocation, data model, diagnostics and resource limits. Approval of this exact revision and scope remains separate from those decisions. This Markdown document defines the feature. YAML files are inputs to the command.

## User story

Before an agent acts on a feature, I want to catch missing or malformed requirements locally. Validation alone grants no permission to execute a task.

## Command and example

    athanor spec validate <path>

Read one UTF-8 YAML file without modifying it. Accept this example and include it as examples/valid.yaml in the implementation.

    id: SPEC-002
    title: List specifications
    requirements:
      - Display each specification ID and title
    acceptance_criteria:
      - An empty directory produces an empty list

## Invocation and input contract

Run `athanor spec validate <path>` locally. Require three arguments after the executable, with the first two matching exactly and a non-empty final argument. No option parsing or stdin mode. Resolve relative paths from the working directory and accept absolute paths. A quoted path containing spaces is one argument. Read one local regular file, following ordinary local symlinks. The trial assumes a local filesystem and stable inputs. Remote mounts, devices and concurrent replacement are outside the trial.

Validate at most 1,048,576 bytes including an optional leading UTF-8 BOM. Decode strictly as UTF-8. Accept one YAML 1.2 Core schema document with a mapping at its root. Accept comments, flow or block collections and arbitrary key order. Limit collection nesting to 32 levels, counting the root as level one. During parsing reject level 33 with a nesting limit diagnostic before field validation. Reject duplicate decoded keys, non-string keys, explicit tags, anchors, aliases and extra documents. No merge expansion. Require exactly these case-sensitive keys.

- `id` is a string matching the entire literal `SPEC-` followed by three ASCII digits, including 000 and 999. Never trim it.
- `title` is a non-blank string.
- `requirements` and `acceptance_criteria` are each non-empty sequences of non-blank strings. Duplicate items are allowed. No semantic scoring or cross-reference checks.

A blank string is empty after Rust `str::trim` removes Unicode whitespace. Test decoded values. Quoted `"42"` is text, plain `42` is numeric, and plain `true` and `null` are invalid as strings. Never coerce values.

On success exit 0 with exactly `Valid <id>` and one LF on stdout, empty stderr. On failure leave stdout empty, emit a diagnostic on stderr ending in LF and never panic. Check invocation before opening files, then read and decode, parse and validate. One applicable diagnostic suffices for multiple defects. Diagnostics may add context. No file writes, network, database, approvals or agent invocation. Success only confirms structure.

## Acceptance tests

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

## Evidence

Check behaviour through the binary. Include fixture-based negative tests and map each acceptance ID to test evidence.

## Scope

No network at runtime, no database, no approval command, no agent invocation. Include a short README demo for Bash and PowerShell. Teach the path from command-line input to validation result, including borrowing, ownership, deserialisation and error propagation where used.

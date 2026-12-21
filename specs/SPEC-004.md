---
athanor:
  version: 1
  id: SPEC-004
  type: specification
  title: Discover workflow artefacts
  status: draft
---

# SPEC-004 · Discover workflow artefacts

Revision 1 · Milestone 1 · Draft for Jonathan's approval

As a project owner, I want a repeatable inventory of workflow documents in my Git checkout so a dashboard can describe the work without imposing a directory layout, naming pattern, workflow or document body.

## Proposed command

Run `athanor scan <root>` at any local Git working tree root, including a linked worktree. Use current file contents, including edits and new non-ignored files. Include tracked files even if an ignore rule matches. Skip deleted paths, Git internals, submodules, symlinks (including directory links) and special files. Never read through a link outside the tree. Consider regular files with a case-insensitive .md extension at any depth, including hidden directories. No network, repository writes or execution of document instructions.

## Version 1

This specification's own header is a valid example. Accept an optional UTF-8 BOM and LF or CRLF. The first line must be exactly `---` and the next such line ends the YAML header. Ignore everything after it. Bound the header between delimiters to 1 MiB, independent of body size.

- Opt in with a literal, unindented `athanor:` key in the header. Ignore files without this marker, including prose examples and other tools' frontmatter. With the marker present, diagnose missing closing delimiters, oversized or invalid UTF-8 headers, malformed YAML, duplicate keys and unsupported versions. Inspect at most the header limit plus delimiter lookahead. Markers beyond that limit are out of scope.
- Require a mapping under that key with integer version 1 and non-blank string id, type and title. Optional status follows the same string rule. Trim surrounding whitespace. Compare IDs case-sensitively after trimming. Accept arbitrary types and statuses.
- Ignore other keys, including future relationship and agent metadata. Never include them, the body or raw YAML in output. IDs and statuses confer no authority.

## Output

Write one compact UTF-8 JSON object followed by a newline. For a checkout containing only this document at its current path, expect the following line.

```json
{"artefacts":[{"id":"SPEC-004","type":"specification","title":"Discover workflow artefacts","status":"draft","path":"specs/SPEC-004.md"}],"diagnostics":[]}
```

Always include status, using null when absent. Use root-relative paths with forward slashes. Sort artefacts by ID and diagnostics by path then code in ascending UTF-8 byte order. Preserve the field order shown. No timestamps or machine-specific prefixes.

Emit one diagnostic per invalid document. Check readability, header syntax and structure, then fields in order version, id, type, title, status. Report the first failure. Each diagnostic contains path, code and a short message, in that order. Identify affected fields or duplicate IDs where relevant. Use codes invalid_header, unsupported_version, invalid_field, duplicate_id or read_error. Exclude invalid documents. For duplicate IDs among otherwise valid documents, exclude every conflicting document and report each path. Continue collecting unrelated valid entries.

| Exit | Meaning | Streams |
| --- | --- | --- |
| 0 | Complete inventory, possibly empty | JSON on stdout, empty stderr |
| 1 | Recoverable document diagnostics | Partial inventory and diagnostics in JSON, empty stderr |
| 1 | Invalid root, failed enumeration or unrepresentable path | Empty stdout, actionable error on stderr |
| 2 | Missing, empty or extra scan argument | Empty stdout, scan usage on stderr |

## Acceptance cases

Write binary-level tests first in disposable repositories. Check streams and exit codes, unchanged inputs and absence of panics.

| ID | Exercise | Expected observation |
| --- | --- | --- |
| A1 | Scan this spec alone, then move it to a nested directory with spaces and a .MD suffix | Exact example above, then only path changes |
| A2 | Ordinary Markdown, unrelated frontmatter, fenced examples and standalone YAML | Exit 0 with both arrays empty |
| A3 | Custom type, missing status, other keys, BOM, CRLF and a multi-megabyte body | One entry with null status and no body or extra keys |
| A4 | Mix a valid file with missing, blank or wrongly typed fields, broken YAML, duplicate keys, unclosed header, invalid UTF-8 header and version 2 | Exit 1, valid entry retained, each bad path diagnosed |
| A5 | Two equal trimmed IDs plus one differently cased ID | Two duplicate diagnostics, only the distinct ID retained |
| A6 | Tracked edits, ignored tracked and untracked files, new visible file, deleted file, symlink escape and nested submodule, and a tracked directory replaced by an external symlink with a same-named child | Include only eligible working files, never the external target |
| A7 | Change creation order and repeat scans at different absolute roots, including one file with blank title and id | Byte-identical JSON for equivalent trees, only id diagnosed for that file |
| A8 | Missing argument, extra argument, empty argument, file as root, non-repository and unreadable candidate | Correct usage, fatal or recoverable outcome per table |
| A9 | Headers at the byte limit and one byte over with early markers | First accepted, second diagnosed |
| A10 | Run the existing SPEC-001 suite and CLI examples | Validator behaviour preserved |

## Implementation proposal after approval

Use Git's NUL-delimited file listing for ignore semantics, the existing yaml-rust2 dependency for YAML and serde_json for correct escaping. Keep scanner parsing separate from the strict SPEC-001 schema. Document Git as a scan dependency. Revisit the contract before expanding scope.

Relationship resolution belongs to Milestone 2. Remote GitHub access, Codex observations, dashboard rendering and approval enforcement are separate work. See the [feasibility report](../improvement/experiments/milestone-0.md) and [lesson](../learning/SPEC-004/guide.md).

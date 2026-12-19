# SPEC-001 · Validate a specification

Draft for Jonathan's review. This Markdown document defines the feature. YAML files are the inputs to the resulting command.

## User story

Before an agent acts on a feature, I want to catch missing or malformed requirements locally. Validation alone grants no permission to execute a task.

## Proposed command

    athanor spec validate <path>

Read one UTF-8 YAML file without modifying it. Accept this example and include it as examples/valid.yaml in the implementation.

    id: SPEC-002
    title: List specifications
    requirements:
      - Display each specification ID and title
    acceptance_criteria:
      - An empty directory produces an empty list

## Acceptance tests

| ID | Input | Expected result |
| --- | --- | --- |
| A1 | Valid example | Exit 0, stdout contains exactly one line "Valid SPEC-002", empty stderr |
| A2 | Missing field, blank title or ID outside SPEC- plus three ASCII digits | Exit 1, stderr identifies the field |
| A3 | Empty list, non-list, non-string or whitespace-only list item in either list | Exit 1, stderr identifies the field |
| A4 | Malformed YAML or unknown field | Exit 1, useful parse or field diagnostic on stderr |
| A5 | Missing file or invalid UTF-8 | Exit 1, stderr identifies path and cause |
| A6 | Missing path argument | Exit 2, usage on stderr |
| A7 | Valid file under a directory containing spaces | Same as A1, file unchanged |

All four fields are required. ID and title must be strings. All failures leave stdout empty and never display a panic. Check behaviour through the binary. Include fixture-based negative tests and map each acceptance ID to test evidence.

## Scope

No network at runtime, no database, no approval command, no agent invocation. Include a short README demo for Bash and PowerShell. Teach the path from command-line input to validation result, including borrowing, ownership, deserialisation and error propagation where used.

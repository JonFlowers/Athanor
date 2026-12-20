# SPEC-001 · Validate a specification

Generated from [SPEC-001.yaml](SPEC-001.yaml) · [Acceptance tests](../tests/acceptance.rs)

## User story

Before an agent acts on a feature, I want to catch missing or malformed requirements.

## Examples

### The validator accepts its own specification

- **Given** I have the validator spec in specs/SPEC-001.yaml
- **When** I run athanor spec validate specs/SPEC-001.yaml
- **Then** I see Valid SPEC-001 and the command succeeds

### A valid spec prints its ID

- **Given** I saved the listing spec as examples/valid.yaml
- **When** I run athanor spec validate examples/valid.yaml
- **Then** I see Valid SPEC-002 and the command succeeds

### A blank title is flagged

- **Given** I left the title blank in examples/blank-title.yaml
- **When** I validate the file
- **Then** The error tells me to fill in the title

### An empty constraints list is rejected

- **Given** I saved a spec with an empty constraints list
- **When** I validate the file
- **Then** The error identifies constraints

### A duplicate title is reported

- **Given** I accidentally entered the title twice
- **When** I validate the file
- **Then** The error identifies the duplicate title

### A missing file is named in the error

- **Given** I mistyped the filename as absent.yaml
- **When** I run athanor spec validate absent.yaml
- **Then** The error names absent.yaml and says it cannot be found

### Omitting the path shows how to use the command

- **Given** I have a spec ready to check
- **When** I run athanor spec validate without a path
- **Then** I see the command usage and get exit code 2

### A path with spaces works and the file stays unchanged

- **Given** I saved the listing spec in a folder called with spaces
- **When** I run athanor spec validate "with spaces/example.yaml"
- **Then** I see Valid SPEC-002 and the file stays unchanged

### A spec without examples is rejected

- **Given** I saved my spec without any examples
- **When** I validate my spec
- **Then** I see an error saying the spec needs examples

### The second example is missing its expected outcome

- **Given** My second example has no expected outcome
- **When** I validate my spec
- **Then** The error identifies the missing then step in the second example

### Two complete examples are accepted

- **Given** I described listing both an empty directory and one containing a spec
- **When** I validate the listing spec
- **Then** I see Valid SPEC-002

## Constraints

### Files and YAML

- Read one local regular file without changing it. Accept absolute and relative paths, symlinks and dash-prefixed filenames.
- Preserve native paths when opening files. Use replacement characters only for display.
- Accept up to 1 MiB of UTF-8 including an optional leading byte order mark.
- Require one YAML 1.2 Core document with a mapping at the root. Allow comments, block or flow style and any key order.
- Count the root as level one. Reject nesting beyond 32 levels before checking fields.
- Reject duplicate decoded keys, non-string keys, explicit tags, anchors, aliases and merge keys.

### Required fields

- Require exactly id, title, user_story, examples, constraints and out_of_scope. Match case exactly.
- Require SPEC- followed by exactly three ASCII digits for id, with no surrounding whitespace.
- Require text for title and user_story.
- Require at least one example with exactly three text fields per item, given, when and then.
- Require constraints and out_of_scope to be non-empty lists of text. Allow repeated items.
- Reject text that is blank after trimming Unicode whitespace. Never convert numbers, booleans or null to text.

### Command results

- Require exactly spec validate and one non-empty path. For invalid arguments, exit 2 and print Usage: athanor spec validate &lt;path&gt; before opening any file.
- On success, exit 0 and print only Valid &lt;id&gt; followed by LF on stdout. Leave stderr empty.
- For file or validation errors, exit 1. Identify the path and cause, YAML syntax error and line number, or offending field and reason.
- Number examples from one when reporting errors, as in examples[2].then.
- On failure, leave stdout empty and end the diagnostic on stderr with LF. One diagnostic is enough. Never panic.

## Out of scope

- Options, standard input, remote files, devices and concurrent file replacement.
- Network access, database access and file writes.
- Assessing example quality, checking cross-references, executing steps, granting approvals or invoking agents.

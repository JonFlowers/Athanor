# Spec writing guide

## Structure

- Write one UTF-8 YAML file per spec, such as [SPEC-001](SPEC-001.yaml).
- Start from [a complete sample](../examples/valid.yaml). Include exactly these six fields in any order.
- Use the order below for readability. Keep list items short.

## Required fields

- `id` — Use `SPEC-` and three ASCII digits.
- `title` — Name the feature.
- `user_story` — State the user’s goal and why it matters.
- `examples` — Give at least one scenario. Each scenario serves as an acceptance criterion.
- `constraints` — List at least one shared rule or limit.
- `out_of_scope` — List at least one exclusion.

## Updating older specs

- Express the user’s goal in `user_story` and move shared requirements into `constraints`.
- Turn acceptance criteria into examples and list exclusions under `out_of_scope`.
- Remove the old `requirements` and `acceptance_criteria` keys.
- Validate the whole file with `athanor spec validate <path>`.

## Writing examples

- Give each scenario a short title that describes the outcome.
- Write from the user’s perspective. Use real filenames, commands and messages where useful.
- **Given** describes the starting situation.
- **When** names one action.
- **Then** states an outcome someone can check.

```yaml
examples:
  # A valid spec prints its ID
  # Test: prints_the_spec_id_when_validation_succeeds
  - given: I saved the listing spec as examples/valid.yaml
    when: I run athanor spec validate examples/valid.yaml
    then: I see Valid SPEC-002 and the command succeeds
```

## Linking examples to tests

- Name the automated acceptance test in the second comment. Keep the test and scenario in sync by hand.
- Keep technical edge cases in the test suite. Avoid repeating scenarios in an acceptance table.
- Give each example exactly three non-blank text fields. Quote values such as `"42"` and `"true"`.
- The validator checks the format and never executes the steps. The tests exercise the application separately.

## Markdown for readers

- Read [SPEC-001.md](SPEC-001.md) or edit its source, [SPEC-001.yaml](SPEC-001.yaml).
- Keep the title and test comments together above each example. Indent constraint bullets and group headings by two spaces.
- Run `cargo run --locked --example render_spec -- --write` from the repository root to refresh the page.
- Run `bash scripts/check.sh` to check that the Markdown matches the YAML.

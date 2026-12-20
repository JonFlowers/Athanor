#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --quiet --example render_spec

# Check the acceptance target separately so unit tests cannot fill gaps.
cargo test --locked --test acceptance -- --format pretty --color never | tee "$tmp/tests"
cases=(
    validates_its_own_specification
    rejects_retired_spec_fields
    prints_the_spec_id_when_validation_succeeds
    accepts_valid_id_boundaries_and_yaml_variations
    identifies_blank_titles_invalid_ids_and_missing_fields
    rejects_empty_or_invalid_constraints_and_scope_lists
    reports_duplicate_titles_and_other_yaml_errors
    checks_yaml_versions_and_reports_line_numbers
    names_the_file_and_explains_why_it_cannot_be_read
    shows_usage_when_the_path_is_missing_or_arguments_are_invalid
    validates_paths_with_spaces_without_changing_the_file
    rejects_a_spec_without_examples
    identifies_the_missing_then_in_the_second_example
    requires_a_non_empty_list_of_example_mappings
    requires_non_blank_text_for_each_example_step
    rejects_unknown_or_duplicate_example_steps
    accepts_multiple_examples_with_reordered_steps
)
case "$OSTYPE" in
    msys*|cygwin*) ;;
    *) cases+=(reports_permission_denied_for_an_unreadable_spec) ;;
esac
for name in "${cases[@]}"; do
    grep -Fxq "test $name ... ok" "$tmp/tests" || {
        echo "Missing passing integration test for $name" >&2
        exit 1
    }
done

cargo build --locked --bin athanor
cli="${CARGO_TARGET_DIR:-target}/debug/athanor"
mkdir "$tmp/path with spaces"
valid="$tmp/path with spaces/valid.yaml"
cp examples/valid.yaml "$valid"
printf 'Valid SPEC-002\n' > "$tmp/expected"
"$cli" spec validate "$valid" > "$tmp/out" 2> "$tmp/err"
cmp "$tmp/expected" "$tmp/out"
cmp examples/valid.yaml "$valid"
[[ ! -s "$tmp/err" ]]
cat "$tmp/out"

sed 's/^title:.*/title: "   "/' "$valid" > "$tmp/invalid.yaml"
status=0
"$cli" spec validate "$tmp/invalid.yaml" > "$tmp/out" 2> "$tmp/err" || status=$?
cat "$tmp/err" >&2
[[ $status == 1 && ! -s "$tmp/out" ]]
grep -wq title "$tmp/err"
printf 'Blank title rejected with exit 1 and empty stdout.\n'

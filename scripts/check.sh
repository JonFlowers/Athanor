#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked

# Check the acceptance target separately so unit tests cannot fill gaps.
cargo test --locked --test acceptance -- --format pretty --color never | tee "$tmp/tests"
cases=(a1_valid a2_fields a3_lists a4_yaml a4_directives_and_lines a5_files a6_usage a7_paths)
case "$OSTYPE" in
    msys*|cygwin*) ;;
    *) cases+=(a5_permission) ;;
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

# SPEC-001 · Who owns the input?

Allow 10–15 minutes. Start with one trip through the executable, then follow the values that made the result possible.

## Predict the result

Run from the repository root in Bash.

```bash
cargo build --locked
./target/debug/athanor spec validate examples/valid.yaml
echo "$?"
```

A1 expects `Valid SPEC-002` on stdout, nothing on stderr and status 0. The ID comes from the YAML file. SPEC-001 is the feature that implements validation.

```bash
./target/debug/athanor spec validate examples/blank-title.yaml
echo "$?"
```

A2 expects status 1 and a diagnostic naming `title` on stderr. A script reading stdout sees no success line. Check the status immediately because each shell command replaces it.

## Follow the values

### 1. Borrow a path

In [main.rs](../../src/main.rs), `env::args_os()` preserves operating-system strings. The local vector `args` owns those strings. Matching its slice borrows three values. This expression is a fragment of the successful argument match.

```rust
Path::new(name)
```

The resulting `&Path` is a view into the name. It works without allocating a second filename or requiring UTF-8. A function returning a path after dropping its own argument vector would need a different design, such as returning an owned `PathBuf`. Here the vector lives until `main` exits. Only diagnostics use the potentially lossy display form.

### 2. Move the bytes, then borrow the text

`read_input` reads at most 1,048,577 bytes. The last byte distinguishes a complete 1 MiB file from an oversized one. A limit of exactly 1 MiB could silently accept a valid prefix.

The fragment `String::from_utf8(bytes)` takes ownership of the byte vector. On success the new string reuses its allocation. There is no separate copy of the YAML required by this conversion. Back in `main`, this statement borrows a slice of that string.

```rust
let document = input.strip_prefix('\u{feff}').unwrap_or(&input);
```

The optional byte order mark counts towards the file size. The slice skips it for parsing. If it is absent, `unwrap_or` uses the entire input. The string remains alive throughout validation and releases its storage when it goes out of scope.

### 3. Return errors as values

The fragment `fs::metadata(path)?` extracts successful metadata or returns an I/O error early from `read_input`. Its caller adds the supplied path. File errors and validation failures both become status 1. An invalid invocation takes an earlier route to status 2 without opening a file.

[The YAML module](../../src/yaml.rs) interprets parser events instead of first deserialising the file into a generic map. During the [parser probe](../../specs/reviews/cycle-3/parser.md), the high-level loader turned both plain `NULL` and quoted `"NULL"` into strings. The former is null in the Core schema and cannot be a title. Reading scalar style lets the validator distinguish them. An owned ID can be returned independently of the parser's lifetime. The success arm writes it to stdout and drops it at the end of the arm.

## What deserves a test?

The compiler checks that the path and text borrows remain valid. It cannot prove that the diagnostic went to the intended stream or that exactly three ASCII digits followed the prefix. The [acceptance tests](../../tests/acceptance.rs) start a separate process to observe status, output and file bytes. Compare `a2_fields` with `a7_paths` to see why a successful parse alone is insufficient.

## Check your understanding

1. Which local value owns the storage behind `document`?
2. Why can the filename contain non-UTF-8 bytes on Unix while the contents cannot?
3. Where does an I/O error become exit status 1?
4. Review question — a patch replaces the bounded read with a read of the whole file followed by a length check. What guarantee would be lost?

<details>
<summary>Answers and rationale</summary>

1. The string `input` owns the bytes. The slice only borrows them.
2. The OS supplies native arguments and the path preserves them. The input contract independently requires UTF-8 text.
3. The error arm of the `read_input` match in `main` selects `ExitCode::FAILURE`. The question mark only propagates the error.
4. The patch could allocate memory for the entire file before rejecting it. The existing read caps the bytes consumed even when a file is much larger than the limit.

</details>

Concepts introduced include ownership transfer, borrowed slices and error propagation. Revisit the lifetime of the path when considering a function that returns it. The Rust book covers [ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html), [borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html) and [recoverable errors](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html). Study is optional. Understanding has not been assessed.

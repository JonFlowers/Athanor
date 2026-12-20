# SPEC-001 · From Cargo to a running Rust program

Allow 10–15 minutes. By the end you should be able to explain how Athanor becomes an executable, why one dependency brings in four more packages and who owns the file contents during validation.

## Start with one command

From the repository root, try this in Bash or PowerShell. The [cloud setup guide](../../CLOUD.md) covers installation and the [README](../../README.md) includes Windows examples.

```bash
cargo run --locked --quiet -- spec validate examples/valid.yaml
```

Expected stdout for acceptance criterion A1 is one line.

```text
Valid SPEC-002
```

Read the command from left to right. `cargo run` builds the program if necessary and launches it. `--locked` requires the existing dependency resolution. `--quiet` suppresses Cargo’s routine progress messages. The standalone `--` separates Cargo’s options from the three arguments Athanor receives. The ID comes from [the input file](../../examples/valid.yaml). SPEC-001 names the feature that validates it.

## 1. Which tools just ran?

Imagine moving this checkout to a fresh machine. Before investigating a build failure, establish which tools the shell actually found.

```bash
rustup show active-toolchain
rustc --version
cargo --version
```

In the Linux session used for this lesson, the active toolchain was `stable-x86_64-unknown-linux-gnu`. Both Rust and Cargo reported `1.100.1`. The first part names the release channel and the remainder identifies the host platform. Your versions may differ.

| Tool | Job in this project |
| --- | --- |
| `rustup` | Selects an installed Rust toolchain for the current directory. It also manages tools such as rustfmt and Clippy. |
| Cargo | Reads the project manifest, resolves and fetches packages, then invokes the compiler in dependency order. It also runs tests and programs. |
| `rustc` | Checks types and borrowing, generates machine code and invokes a linker to produce the executable. |
| rustfmt | Checks the layout of Rust source through `cargo fmt --check`. |
| Clippy | Analyses code for likely mistakes and unidiomatic patterns. Athanor treats its warnings as build failures during verification. |

[Athanor’s toolchain settings](../../rust-toolchain.toml) select `stable`, a minimal installation profile and the rustfmt and Clippy components. **Stable is a moving channel.** A fresh machine can pick up a newer compiler even when the source and dependency versions match. That explains why the setup guide checks the tool versions separately.

## 2. Read the project like Cargo

Open [Cargo.toml](../../Cargo.toml). This manifest describes what we intend to build. Here is the relevant excerpt.

```toml
[package]
name = "athanor"
version = "0.1.0"
edition = "2024"

[dependencies]
yaml-rust2 = { version = "=0.13.2", default-features = false }
```

Four numbers matter when reviewing this build.

| Value | What it identifies | Where it comes from |
| --- | --- | --- |
| `0.1.0` | Athanor’s own release | Package version |
| `2024` | Language rules for our source, including syntax and name resolution | Package edition |
| `0.13.2` | The external YAML parser release | Dependency requirement |
| `1.100.1` | The compiler release used in this session | Active Rust toolchain |

A compiler can support several editions. That lets Athanor use the 2024 edition while a dependency still uses an earlier edition.

| Rust term | Where to find it in Athanor |
| --- | --- |
| **Package** | The project described by one `Cargo.toml`. A package can produce several build targets. |
| **Target** | Something Cargo can build, such as the `athanor` executable or the `acceptance` integration test. |
| **Crate** | A unit compiled by Rust. [src/main.rs](../../src/main.rs) is the root of our binary crate. [tests/acceptance.rs](../../tests/acceptance.rs) compiles as a separate test crate. |
| **Module** | A namespace inside a crate. The declaration `mod yaml;` in `main.rs` brings [src/yaml.rs](../../src/yaml.rs) into the binary crate. |

Follow the names in the source. In `yaml::validate(document)`, `yaml` refers to our module. Inside that module, `use yaml_rust2::{ ... }` imports names from the external library. Cargo package names can contain hyphens, while Rust identifiers use underscores here. The `std` in `std::fs` refers to Rust’s standard library, supplied with the toolchain. This is why file reading needs no extra entry in the manifest.

## 3. Why do we ship a lockfile for one dependency?

Predict how many packages Cargo will list, then run this command.

```bash
cargo tree --locked
```

Here is the result with the local directory omitted.

```text
athanor v0.1.0
└── yaml-rust2 v0.13.2
    ├── arraydeque v0.5.1
    └── hashlink v0.12.3
        └── hashbrown v0.17.2
            └── foldhash v0.2.0
```

Athanor directly requests **yaml-rust2** to parse YAML. Its scanner uses **arraydeque** to buffer characters. Its mapping implementation uses **hashlink** to preserve insertion order. That package uses **hashbrown** for hash tables, which in turn uses **foldhash** for hashing. Those four are *transitive dependencies*. The tree describes what gets built. Our validator reads parser events, so a package’s presence here does not prove every feature of that package runs on every input.

The leading `=` in `"=0.13.2"` requires exactly that parser release. Setting `default-features = false` disables its optional encoding support. Athanor already checks UTF-8 itself. The parser’s own dependency requirements may still allow several versions. [Cargo.lock](../../Cargo.lock) records the exact selection and registry checksums so another build can use the same packages. Cargo fails a locked build if it needs to rewrite that selection.

**What if the machine is offline?** A locked build can still download missing packages. After `cargo fetch --locked` fills the local cache, `cargo build --frozen` asks Cargo to build offline with the lockfile unchanged. A fresh machine with an empty cache needs those package sources first. Cargo’s offline setting does not restrict network access by the resulting executable.

**A review exercise.** Suppose a dependency alert mentions `foldhash`. Which direct dependency brings it in? Ask Cargo to show the chain in reverse.

```bash
cargo tree --locked -i foldhash
```

Follow the output from `foldhash` back to `athanor`. This tells you where to investigate an update. Assessing whether the affected code actually executes is a separate question.

## 4. Build once and run twice

`cargo check --locked` is a quick way to ask the compiler for errors without producing a runnable binary. `cargo build --locked` goes through linking. The default development build lives under `target/debug`. Adding `--release` selects the optimised profile and places the executable under `target/release`. Cargo can reuse unchanged build outputs.

Run the following in Bash. Once built, the executable can validate files directly without launching Cargo.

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

## 5. Follow the values

### Borrow a path

In [main.rs](../../src/main.rs), `env::args_os()` preserves operating-system strings. The local vector `args` owns those strings. Matching its slice borrows three values. This expression is a fragment of the successful argument match.

```rust
Path::new(name)
```

The resulting `&Path` is a view into the name. It works without allocating a second filename or requiring UTF-8. A function returning a path after dropping its own argument vector would need a different design, such as returning an owned `PathBuf`. Here the vector lives until `main` exits. Only diagnostics use the potentially lossy display form.

### Move the bytes, then borrow the text

`read_input` reads at most 1,048,577 bytes. The last byte distinguishes a complete 1 MiB file from an oversized one. A limit of exactly 1 MiB could silently accept a valid prefix.

The fragment `String::from_utf8(bytes)` takes ownership of the byte vector. On success the new string reuses its allocation. There is no separate copy of the YAML required by this conversion. Back in `main`, this statement borrows a slice of that string.

```rust
let document = input.strip_prefix('\u{feff}').unwrap_or(&input);
```

The optional byte order mark counts towards the file size. The slice skips it for parsing. If it is absent, `unwrap_or` uses the entire input. The string remains alive throughout validation and releases its storage when it goes out of scope.

### Return errors as values

The fragment `fs::metadata(path)?` extracts successful metadata or returns an I/O error early from `read_input`. Its caller adds the supplied path. File errors and validation failures both become status 1. An invalid invocation takes an earlier route to status 2 without opening a file.

[The YAML module](../../src/yaml.rs) interprets parser events instead of first deserialising the file into a generic map. During the [parser probe](../../specs/reviews/cycle-3/parser.md), the high-level loader turned both plain `NULL` and quoted `"NULL"` into strings. The former is null in the Core schema and cannot be a title. Reading scalar style lets the validator distinguish them. An owned ID can be returned independently of the parser's lifetime. The success arm writes it to stdout and drops it at the end of the arm.

### Validate the specification itself

- Run `cargo test --locked --test acceptance validates_its_own_specification`.
- The test passes the path to [SPEC-001](../../specs/SPEC-001.yaml) directly to the CLI and expects `Valid SPEC-001`.
- The old test extracted YAML fragments from Markdown. That hid a mismatch between the document and the parser. Running the whole file exposed the error `unknown field "user_story"`.
- In `yaml::validate`, the pattern `"title" | "user_story"` gives both fields the same text check. The final loop checks that each required key appeared.

### Follow an incomplete example through the CLI

Run `cargo test --locked --test acceptance identifies_the_missing_then_in_the_second_example -- --nocapture`.
The test passes when the CLI rejects the second example with exit 1 and
`examples[2].then is required` on stderr. See the missing outcome scenario in
[SPEC-001](../../specs/SPEC-001.yaml).

In [the acceptance test](../../tests/acceptance.rs), `with_examples` builds a
complete spec. [Cli::input](../../tests/support/mod.rs) writes it to a temporary
file, runs the binary and checks that the bytes survive unchanged. Rust's
`assert_eq!` reports a failure immediately if the exit code differs.

In [check_example](../../src/yaml.rs), each call owns a fresh
[`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html).
Inserting a decoded key moves its string into the set. The set drops when the
call returns. Why start fresh? Otherwise the first example's `then` could
hide a missing outcome in the second, or its `given` could make the next
one look like a duplicate. The test checks the position as well as the key.

## 6. What deserves a test?

Run one integration test first, then the project checks.

```bash
cargo test --locked --test acceptance identifies_blank_titles_invalid_ids_and_missing_fields -- --exact
bash scripts/check.sh
```

Here `--test acceptance` chooses the integration test target. Cargo passes `--exact` to the test runner after the separator. Expect one selected test to pass. That one Rust test launches the CLI repeatedly with different invalid documents. The [check script](../../scripts/check.sh) also checks formatting, runs Clippy, runs the full suite, verifies the expected acceptance tests ran and exercises the built binary.


The compiler checks that the path and text borrows remain valid. It cannot prove that the diagnostic went to the intended stream or that exactly three ASCII digits followed the prefix. The [acceptance tests](../../tests/acceptance.rs) start a separate process to observe status, output and file bytes. Compare `identifies_blank_titles_invalid_ids_and_missing_fields` with `validates_paths_with_spaces_without_changing_the_file` to see why a successful parse alone is insufficient.

## Check your understanding

1. Two machines use the same lockfile. Why might Clippy report different warnings?
2. Which item is a module in our binary crate, `yaml` or `yaml_rust2`?
3. Why can a change to `Cargo.lock` deserve review even when the parser version stays fixed?

<details>
<summary>Toolchain and package answers</summary>

1. The stable channel can resolve to different toolchain releases. Clippy’s lints evolve with those releases.
2. `yaml` is the local module declared in `main.rs`. The external parser library is `yaml_rust2`.
3. Transitive packages can change within the ranges their dependants allow. Check the lockfile diff and use the dependency tree to find the affected chain.

</details>

### Follow the request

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

Revisit [Cargo’s package layout](https://doc.rust-lang.org/cargo/guide/project-layout.html), [dependency specifications](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) and [Rust editions](https://doc.rust-lang.org/edition-guide/editions/index.html) when reviewing the next package change. Revisit the lifetime of the path when considering a function that returns it. The Rust book covers [ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html), [borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html) and [recoverable errors](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html). Study is optional. Understanding has not been assessed.

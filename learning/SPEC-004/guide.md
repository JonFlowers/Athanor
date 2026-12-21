# Lesson SPEC-004 · Slices, Option and buffered reading

Allow 10–15 minutes. Follow one file through the scanner and predict what happens when a header is missing, malformed or followed by several megabytes of prose.

## Start with a real request

From the repository root run `cargo run --locked --quiet -- scan .`. With [SPEC-004](../../specs/SPEC-004.md) as the only annotated file, expect this A1 result.

```json
{"artefacts":[{"id":"SPEC-004","type":"specification","title":"Discover workflow artefacts","status":"draft","path":"specs/SPEC-004.md"}],"diagnostics":[]}
```

[main](../../src/main.rs) borrows the root path from the command arguments. [inventory](../../src/scan.rs) asks [files](../../src/scan/files.rs) for Git paths and opens each eligible file. The file moves into [header::read](../../src/scan/header.rs). Follow the first two lines of SPEC-004 through that function.

Run the three standalone Rust examples together with `rustdoc --edition 2024 --test learning/SPEC-004/guide.md`. The assertions check the predictions. Excerpts labelled as fragments rely on surrounding scanner code.

## 1. Slices borrow part of a value

A `Vec<u8>` owns a growable sequence of bytes. A `&[u8]` is a shared reference to a contiguous slice of those bytes. Think of the reference as a starting address and a length. Creating a slice copies no document bytes. Similarly, a `String` owns UTF-8 text and a `&str` borrows UTF-8 text.

```rust
let bytes = b"---\nathanor:\n".to_vec();
let first: &[u8] = &bytes[..4];
let second: &[u8] = &bytes[4..];
assert_eq!(first, b"---\n");
assert_eq!(second, b"athanor:\n");
assert_eq!(&bytes[4..11], b"athanor");
assert_eq!(std::str::from_utf8(second).unwrap(), "athanor:\n");
```

Ranges include the starting index and exclude the ending index. Omitting an end means “to the end”. The prefix `b` makes a byte string literal. The scanner starts with bytes because an unrelated document can contain invalid UTF-8. It decodes the opted-in header separately.

**Try predicting a boundary.** In `"Café"`, the final letter takes two UTF-8 bytes. The text has five bytes. `"Café".get(..4)` returns `None` because byte four lies inside that letter. Direct indexing with `[..4]` would panic. A byte slice may end there, but it would fail UTF-8 validation.

The compiler prevents a borrowed slice from outliving its owner. It also prevents growing the vector while a slice will still be used, because growth could move the storage. Once the last use of that slice has passed, the next loop iteration can append more bytes.

## 2. Option models a value that may be absent

`Option<T>` is an enum with two variants. `Some(value)` carries a value of type `T`. `None` carries nothing. For `Option<&[u8]>`, a successful result is itself a borrowed slice.

```rust
fn without_bom(bytes: &[u8]) -> &[u8] {
    match bytes.strip_prefix(b"\xef\xbb\xbf") {
        Some(rest) => rest,
        None => bytes,
    }
}
assert_eq!(without_bom(b"\xef\xbb\xbf---\n"), b"---\n");
assert_eq!(without_bom(b"---\n"), b"---\n");
assert_eq!(b"athanor:".strip_prefix(b"athanor:"), Some(&b""[..]));
assert_eq!(b"title:".strip_prefix(b"athanor:"), None);
assert_eq!("Café".get(..4), None);
```

The three prefix bytes encode the optional UTF-8 byte order mark (BOM). Both arms borrow the existing bytes. An empty remainder still means the prefix matched. The compiler requires a match to cover every variant.

The scanner uses an equivalent shorthand in this fragment.

```text
let first = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
```

`unwrap_or` supplies a fallback when the result is absent. A plain `unwrap()` would panic on ordinary files without a BOM. The scanner also uses `Option<String>` for status. Missing status becomes JSON null. An explicitly supplied blank or non-string status is a validation error.

## 3. Buffered reading separates physical reads from logical lines

`Read` is a trait, a set of operations a type promises to provide. A file implements it. `BufReader` wraps a reader and fetches chunks into its own buffer, so reading successive short lines can reuse one underlying read. `BufRead` provides operations such as `read_until`. A line can span many buffer refills.

```rust
use std::io::{self, BufRead, BufReader, Read};

fn main() -> io::Result<()> {
    let input = &b"---\nathanor:\nbody"[..];
    let mut reader = BufReader::with_capacity(3, input);
    let mut bytes = Vec::new();
    assert_eq!(reader.read_until(b'\n', &mut bytes)?, 4);
    let start = bytes.len();
    assert_eq!(reader.read_until(b'\n', &mut bytes)?, 9);
    assert_eq!(&bytes[start..], b"athanor:\n");
    assert_eq!(bytes.len(), 13);

    let mut limited = reader.take(2);
    bytes.clear();
    assert_eq!(limited.read_until(b'\n', &mut bytes)?, 2);
    assert_eq!(bytes, b"bo");
    assert_eq!(limited.read_until(b'\n', &mut bytes)?, 0);
    Ok(())
}
```

The internal buffer holds three bytes. The destination vector grows to thirteen because `read_until` **appends** through the delimiter, including the newline. The return value counts newly appended bytes. `&mut bytes` grants exclusive access during the call. The `?` operator returns early on an I/O error and otherwise gives us the count.

The two-byte limit makes the last read return zero even though the source had more data. Buffer capacity controls chunk size. `take` controls how many bytes the caller can consume. Without a bound, one enormous line could grow the destination vector to the size of the whole file.

## 4. Trace the scanner

The first read uses `reader.by_ref().take(8)` so it can borrow the reader temporarily, then reuse it. Eight bytes accommodate the BOM, three dashes and CRLF. After recognising the opening line, `bytes.clear()` resets the length while retaining capacity.

This fragment from [header::read](../../src/scan/header.rs) captures just the line that was appended.

```text
let start = bytes.len();
let count = bounded.read_until(b'\n', &mut bytes)?;
let line = &bytes[start..];
```

The header budget is 1 MiB plus five bytes of lookahead for `---\r\n`. On the closing delimiter, `truncate(start)` removes that line. The reader may have prefetched some body bytes. They never enter the YAML parser. A3 checks a large body and A9 checks the exact limit.

The return type `io::Result<Option<Header>>` answers two questions in order. Did reading succeed? If so, did this file opt in?

| Outcome | Meaning | Inventory behaviour |
| --- | --- | --- |
| `Err(error)` | Reading failed | Report read_error |
| `Ok(None)` | No recognised header or marker | Skip the file |
| `Ok(Some(Header::Invalid))` | Opted in, missing delimiter or too large | Report invalid_header |
| `Ok(Some(Header::Complete(bytes)))` | Header bytes available | Parse and validate fields |

Returning a complete header moves the vector out of the function. The reader and file are dropped. The parser borrows that vector, then creates owned strings for the inventory. This lets the scanner release the header before opening the next file.

**Review finding.** Git can exit successfully after warning that it skipped an unreadable directory. The scanner now treats Git diagnostics as a failed enumeration. Rust checks that a match covers the possible outcomes. The A8 regression test checks that we classified this particular outcome correctly.

## Check your understanding

1. If the vector held 18 bytes before a read and 25 afterwards, what does `&bytes[18..]` borrow?
2. How does `Some(&[])` differ from `None` when checking a prefix?
3. Can a three-byte buffer read a nine-byte line?
4. In review, would you accept replacing the bounded reader with a 1 MiB buffer and an unrestricted call to `read_until`?

<details><summary>Answers and reasoning</summary>

1. Seven newly appended bytes, still owned by the vector.
2. The prefix matched exactly in the first case. It was absent in the second.
3. Yes. The reader can refill and append several times in a single call.
4. No. Repeated refills could append an arbitrarily long line. A9 requires a limit on consumed header bytes.

</details>

Revisit the distinction between owning a parsed field and borrowing its source when linking artefacts in Milestone 2. Further reading covers [slices](https://doc.rust-lang.org/book/ch04-03-slices.html), [Option](https://doc.rust-lang.org/std/option/), [BufReader](https://doc.rust-lang.org/std/io/struct.BufReader.html) and [BufRead](https://doc.rust-lang.org/std/io/trait.BufRead.html).

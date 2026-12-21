# Lesson SPEC-006 · Who owns a dashboard response?

Allow 10–15 minutes. Follow the [project model](../../src/scan/model.rs) through a real [dashboard](../../specs/SPEC-006.md) refresh. Practise using a Rust trait, borrowing a writer and returning an owned buffer.

## Start at the CLI

Run `cargo run --locked --quiet -- model .`. With just SPEC-004 through SPEC-006 annotated, expect three artefacts, two dependency edges and two empty diagnostic arrays. Next run `cargo run --locked --quiet -- serve . --port 0`. Open the printed address locally. Expect 3, 2, 0 and 0 in the four summary cards. Select SPEC-005 to see its prerequisite and dependant. Press Ctrl+C in the terminal to stop the server. [A3](../../tests/serve.rs) compares the API and CLI on clean and partial fixtures.

In [print_inventory](../../src/scan.rs), these two lines show the important handover.

```text
let model = model::resolve(&output);
serde_json::to_writer(&mut stdout, &model)?;
```

The local variable output owns the inventory and its strings. resolve borrows it. The resulting Model holds slices and links that still refer to the inventory. The writer borrows the model long enough to encode its contents. After the match arm completes, the model drops. The inventory can then drop safely at function exit.

## Change the destination

Rust's Write trait describes operations shared by a terminal, a file and a growable byte vector. A function accepting a writer can send the same bytes to any of them. Run `rustdoc --edition 2024 --test learning/SPEC-006/guide.md` to check this simplified example. It demonstrates ownership using plain text. Production JSON needs serde_json for correct encoding.

```rust
use std::io::{self, Write};

fn describe(mut destination: impl Write, title: &str) -> io::Result<()> {
    write!(destination, "Selected {title}")?;
    Ok(())
}

fn response() -> io::Result<Vec<u8>> {
    let title = String::from("SPEC-005");
    let mut bytes = Vec::new();
    describe(&mut bytes, &title)?;
    Ok(bytes)
}

let body = response().unwrap();
assert_eq!(body, b"Selected SPEC-005");
```

The function takes ownership of a mutable reference to bytes for the duration of the call. The vector itself stays in response. The question mark returns a write error to the caller. On success, Ok moves the vector out of response. Its contents survive after title drops. The unwrap in this small test makes an unexpected failure visible.

## Follow one refresh

1. [load](../../src/dashboard/dashboard.js) disables Refresh and requests the fixed /api/model route with the X-Athanor-Request header. It cannot choose another checkout.
2. [handle and route](../../src/serve.rs) read a bounded request, parse its headers with httparse and check the method, authority and origin before calling scan::model_bytes. Each worker borrows the same root path. Scoped threads let the compiler check that the path lives until the workers exit.
3. [model_bytes](../../src/scan.rs) creates a fresh inventory. This fragment is the bridge between borrowed project data and an owned response.

```text
let output = inventory(root, Mode::Model)?;
Ok(serde_json::to_vec(&model::resolve(&output))?)
```

The temporary model borrows strings from output. The serialiser writes their JSON representation into a new Vec<u8>. When the function returns, output can drop safely. The handler owns the resulting vector and lends a byte slice to respond. The connection writes the response and the handler releases the vector.

The embedded HTML, CSS and JavaScript follow another path. include_bytes! puts each file in the executable at compile time. The server borrows those bytes on every request. A source change to these assets needs a rebuild. A document edit needs only Refresh.

For the dashboard, a complete owned buffer lets the handler choose an HTTP status before sending headers. Streaming directly can reduce peak memory, but a failure after sending a success status leaves the browser with a partial response. Revisit that trade-off if inventories become very large.

Rust prevents returning a model that borrows a local inventory after that inventory drops. It cannot ensure an HTTP handler labels stale data accurately. A8 and A9 test what users see on failure and recovery.

## A review finding

A literal status of “No status” is valid metadata. A missing status produces JSON null. Review identified that the initial label for the literal could itself match another project's custom value. The page now keeps the underlying JSON value separate from the label and disambiguates reserved choices. [The browser test](../../tests/dashboard.py) exercises both kinds of value together. Rust can preserve that distinction on the wire, but the browser still has to present it correctly.

## Check your understanding

1. Which value owns the artefact strings in print_inventory?
2. What does &mut bytes let describe do?
3. Why can body outlive title?
4. Would you accept returning an empty successful model after a rescan error?

<details><summary>Answers and reasoning</summary>

1. The inventory stored in output owns the strings. The model borrows them.
2. It allows exclusive access to append bytes during the call. The caller retains ownership of the vector.
3. The encoded bytes occupy storage owned by the returned vector.
4. No. That would make an outage look like a clean, empty checkout. The handler returns HTTP 503 on fatal scan failure so the browser can preserve the previous snapshot.

</details>

Further reading covers [Write](https://doc.rust-lang.org/std/io/trait.Write.html), [borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html) and [error propagation](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html).

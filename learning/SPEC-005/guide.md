# Lesson SPEC-005 · Looking up artefacts by ID

Allow 10–15 minutes. Follow one relationship from the [SPEC-005 header](../../specs/SPEC-005.md) to JSON and learn how Rust maps, sets and borrowing work together.

## Follow a real scan

Run `cargo run --locked --quiet -- scan .` in this checkout. With just SPEC-004 and SPEC-005 annotated, expect two artefacts in ID order and an empty diagnostics array. This illustrates A12. The scanner ignores the new depends_on key. Compare that with `cargo run --locked --quiet -- model .`. Look for this entry in the relationships array.

```json
{"source":"SPEC-005","kind":"depends_on","target":"SPEC-004"}
```

[main](../../src/main.rs) selects Mode::Model. During the same walk used by scan, [header::parse](../../src/scan/header.rs) calls [model::links](../../src/scan/model.rs). The parser lends its YAML mapping to links. Each valid target becomes an owned String so that the file's YAML tree can be dropped before the next file is opened. A malformed list item keeps its position for reporting. A6 checks that valid siblings survive.

In [inventory](../../src/scan.rs), the current scanner groups valid documents by ID. This fragment is from the successful parse branch.

```text
Ok(entry) => groups.entry(entry.id.clone()).or_default().push(entry),
```

A BTreeMap stores key-value pairs in key order. Here each key owns a copy of an ID. Its value is a vector that owns all entries claiming that ID. Calling entry finds the slot, or_default creates an empty vector if needed, and push moves the entry into the vector. A simple insert of one artefact per ID would silently replace an earlier claim. Grouping lets the scanner diagnose all conflicting paths.

The later loop consumes the map. Unique entries move into the output and conflicting paths move into diagnostics. Once the inventory exists, a second lookup table can borrow IDs without copying them. Only surviving artefacts qualify as targets.

## Predict the result

Run `rustdoc --edition 2024 --test learning/SPEC-005/guide.md` to check the example. Predict the result of each get before reading the assertions.

```rust
use std::collections::BTreeMap;

let ids = [String::from("B"), String::from("A")];
let mut positions = BTreeMap::new();
for (position, id) in ids.iter().enumerate() {
    positions.insert(id.as_str(), position);
}
assert_eq!(positions.get("A"), Some(&1));
assert_eq!(positions.get("a"), None);
assert_eq!(positions.get("C"), None);
assert_eq!(positions.keys().copied().collect::<Vec<_>>(), ["A", "B"]);
```

The array owns both strings. The map borrows their text as &str keys and owns the numeric positions. get returns an Option containing a reference to a stored position when found. The map traverses keys in sorted order even though B occupies the first array slot. The map drops before the array at the end of this example.

Rust prevents using borrowed keys after their owners are dropped. It cannot tell whether position 1 still represents A if you later reorder a collection while retaining numeric positions. Build the index after final sorting and test the relationships against IDs. The real [resolve function](../../src/scan/model.rs) constructs its map using an iterator. Read this fragment from top to bottom.

```text
let positions: BTreeMap<_, _> = inventory
    .artefacts
    .iter()
    .enumerate()
    .map(|(i, entry)| (entry.id.as_str(), i))
    .collect();
```

The iterator lends each artefact to the closure. enumerate pairs it with its position. The closure puts the borrowed ID first so collect can use it as the key. Rust infers the two types represented by underscores. For this checkout the entries are SPEC-004 at 0 and SPEC-005 at 1.

## Why a set of edges?

A BTreeSet keeps one copy of each distinct value in sorted order. Rust derives Ord for Edge by comparing its declared fields in order, first source, then kind, then target. Repeating a dependency has no effect. A parent and a dependency between the same pair remain distinct. A5 tests both behaviours.

The lifetime parameter in `Edge<'a>` ties its borrowed text to the inventory. The positions map drops when resolve returns. The returned model can still use the strings because the inventory owns them. After serialisation the model drops before the inventory.

An A2 example of a diagnostic is `unresolved_reference`. If B names missing C, the model preserves B and reports C. The diagnostic has a null index because the issue concerns the target ID. Only malformed sequence items get a numeric index. Reordering those items changes the positions that need reporting.

## Which dependencies are cyclic?

Trace the dependencies in [A9](../../tests/model.rs). A depends on B and C. B depends on A. C depends on B and E. D depends on A. Starting at A, you can reach B and C and get back to A from either one. These three vertices form a strongly connected component.

The model flags the four internal dependency edges. D → A enters the component, but there is no path back to D. C → E leaves it, and E has no outgoing links. Both edges stay visible without a diagnostic. The same fixture also contains a three-edge parent cycle, giving seven cycle diagnostics in total.

The components function first walks the graph and records when each vertex finishes. It then follows reversed edges in decreasing finish order to label each component. A Vec acts as an explicit stack. The first pass stores each vertex alongside an iterator over the neighbours still to visit. A10 exercises a chain of 2,000 documents without requiring 2,000 nested function calls.

Parent and dependency edges are checked separately. Revisit why a return path made only of citations should never trigger a dependency warning.

## Check your understanding

1. Why resolve references after collecting every file?
2. Why does looking up lowercase a return None?
3. Which value owns the characters in each lookup key?
4. In review, would you accept selecting the first of two documents with the same ID as a parent?

<details><summary>Answers and reasoning</summary>

1. A later document may supply a missing target or invalidate a previously unique ID.
2. String comparison is case-sensitive. The example contains only uppercase A and B.
3. Each String in the array owns its text. The map borrows that text.
4. No. The choice would depend on discovery order. A7 excludes both duplicates and records an unresolved link.

</details>

Further reading covers [BTreeMap](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [BTreeSet](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html) and [borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html).

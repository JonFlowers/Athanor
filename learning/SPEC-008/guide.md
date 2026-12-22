# Lesson SPEC-008 · Grouping evidence by revision

Allow 10 minutes. Run `cargo run --locked -- serve . --github JonFlowers/Athanor` with an authenticated GitHub CLI. Delivery shows evidence for linked pull requests or a clearly labelled gap. A failed GitHub request leaves Browse available.

## Follow one request

[scan::project](../../src/scan.rs) passes a borrowed YAML field to [References::add](../../src/delivery.rs). An integer outside GitHub's positive 32-bit range fails conversion. Valid numbers become keys in a BTreeMap. The map owns the IDs because the scanner's inventory drops when the project response is built.

```rust
use std::collections::BTreeMap;
let mut refs = BTreeMap::<i32, Vec<String>>::new();
for (n, id) in [(11, "A"), (7, "B"), (11, "C")] {
    refs.entry(n).or_default().push(id.to_owned());
}
assert_eq!(refs.keys().copied().collect::<Vec<_>>(), [7, 11]);
assert_eq!(refs[&11], ["A", "C"]);
assert!(i32::try_from(i64::MAX).is_err());
```

entry returns access to one slot. or_default creates a vector only for a new key. The mutable borrow ends after push. A list alone would require a second pass to group duplicates. The sorted keys also make the request limit deterministic.

[Service::delivery](../../src/agents.rs) retains a shared snapshot while the GitHub process runs. OnceLock stores the first result, including a failure, until a fresh project snapshot is requested. In summarise, the question mark propagates missing required fields as None. The caller displays Unavailable. An empty list is a valid observation.

Rust prevents a reference from outliving its owner. It cannot tell whether two revisions agree. The [process tests](../../tests/delivery.py) change the returned commit ID to check that invariant. During development the fixture omitted the contexts mapping under the check rollup. Fixing the fixture preserved the expected check totals.

## Questions

1. Why do two documents linked to one PR share a request?
2. When does a failed read get another attempt?
3. What does None mean in summarise?
4. Would you accept a change that counts all historical approvals as current?

<details><summary>Answers</summary>

1. Both IDs belong to one map entry.
2. Refresh creates a new snapshot with an empty cache.
3. The response lacks trustworthy evidence for this PR.
4. No. An approval of an older commit does not establish review of new work.

</details>

Revisit the difference between a borrowed key and an owned value in [BTreeMap](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) and explore [OnceLock](https://doc.rust-lang.org/std/sync/struct.OnceLock.html).

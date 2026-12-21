# Lesson SPEC-000 · Modelling missing observations in Rust

This is a research lesson for [Milestone 0](../../improvement/experiments/milestone-0.md). There is no application code yet.

From the checkout try `git rev-parse b0c2506:specs/SPEC-001.md`. Expect `0c62a65d0a74935b4f82055793efd55f8bbfb1d1`. Git resolves the path at that commit and prints the blob ID. The experiment compared it with the Contents API response. Matching IDs establish file identity for this sample.

Consider a future adapter returning `Result<Vec<Thread>, FetchError>` (illustrative type fragment). The caller owns the returned value. On success the vector owns its thread records. Iterating by shared reference borrows them for inspection. Dropping the vector drops the records unless ownership has moved elsewhere.

A successful empty vector can describe the fresh local server in the experiment. The Cloud HTTP 403 belongs in the error variant. Defaulting an error to an empty vector would incorrectly report zero. An optional agent nickname can use `Option<String>` inside each record, so absent names need no invented placeholder in storage.

Rust checks exhaustive matches and borrow lifetimes. Tests must establish that the adapter classifies the 403 correctly and labels the observation's scope. Revisit ownership when retaining a stale snapshot across refreshes.

## Check your understanding

1. Which variant represents a successful empty page?
2. What does a missing nickname tell us about activity?
3. Who owns a record while a view borrows it?
4. In review, would you accept `unwrap_or_default()` on the Cloud listing result?

<details><summary>Answers</summary>

1. Ok with an empty vector. Check the cursor before concluding the list is complete.
2. Nothing. Activity has a separate source.
3. The vector retains ownership during the borrow.
4. No. A failed request would appear as a successful empty observation.

</details>

Further reading covers [Result](https://doc.rust-lang.org/std/result/), [Option](https://doc.rust-lang.org/std/option/) and [borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html). No assessment recorded.

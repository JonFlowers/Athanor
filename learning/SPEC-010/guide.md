# Lesson SPEC-010 · Sharing a project registry

Allow 10 minutes. From the root of a checkout run `cargo run --locked -- serve . --project "Other=../another-checkout"` using a second real working tree. Expect two portfolio cards. Repeating the same root fails before the listener starts.

## Trace a project selection

In [serve.rs](../../src/serve.rs), options splits each argument at its first equals sign. register canonicalises each path and calls [checkout::identity](../../src/checkout.rs). The vector owns Arc handles for projects. A slice lets HTTP workers borrow that list within the scope of the server. The routing code resolves a header against the list. It never joins a browser-provided name to a path.

A request for GitHub or Codex observations can outlive its HTTP worker's current request. Arc::clone increments a reference count so the detached thread can check project identity again before returning evidence. Cloning the entire project would give the thread separate state. A borrowed reference by itself could outlive the worker that lent it.

```rust
use std::sync::Arc;
let projects = vec![Arc::new(String::from("Main"))];
let selected = Arc::clone(&projects[0]);
let worker = std::thread::spawn(move || selected.len());
drop(projects);
assert_eq!(worker.join().unwrap(), 4);
```

Run `rustdoc --edition 2024 --test learning/SPEC-010/guide.md`. The move closure owns selected. The last handle drops when the worker finishes or the vector is dropped, whichever happens later. Arc provides shared ownership. Mutating shared state still needs synchronisation, as shown by the Mutex protecting the [snapshot queue](../../src/agents.rs).

The compiler checks lifetimes. It cannot know whether the directory at a path has been replaced. The earlier agent review identified that risk for observations. Portfolio review also found that a parent Git index could contain tracked files from a nested project. Registration now rejects overlapping roots in either order. The [portfolio tests](../../tests/portfolio.py) replace a checkout and exercise old handles as well as fresh history. [Portfolio navigation](../../src/dashboard/portfolio.js) opens a separate page so a late response belongs to the old document.

## Questions

1. What does the HTTP worker borrow?
2. What moves into the new thread?
3. Why check the checkout after reading it?
4. Would you accept a browser parameter containing the full path if it saved one lookup?

<details><summary>Answers</summary>

1. A slice of the registry, with its lifetime bounded by the server scope.
2. A cloned reference-counted handle, together with the request state.
3. A directory can be replaced during a read. A mismatched identity invalidates the response.
4. No. It would allow requests outside the operator-selected set.

</details>

Revisit [Arc](https://doc.rust-lang.org/std/sync/struct.Arc.html), [scoped threads](https://doc.rust-lang.org/std/thread/fn.scope.html) and [move closures](https://doc.rust-lang.org/book/ch13-01-closures.html).

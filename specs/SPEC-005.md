---
athanor:
  version: 1
  id: SPEC-005
  type: specification
  title: Connect workflow artefacts by ID
  status: draft
  depends_on: [SPEC-004]
---

# SPEC-005 · Connect workflow artefacts by ID

Milestone 2 · Revision 1 · Draft for Jonathan's review

As a project owner, I want to trace a task to the work that motivated it, see its prerequisites and find related evidence, even after documents move. I also want to know which links I cannot trust.

## Proposed command

Run `athanor model <root>` against one local Git working tree. Reuse [SPEC-004](SPEC-004.md) discovery, input limits, exclusions, duplicate detection and read-only guarantees. Keep `scan` and `spec validate` unchanged. No configuration or new runtime dependencies are required.

For example, a delivery task could carry this header anywhere in the checkout.

```yaml
---
athanor:
  version: 1
  id: TASK-033
  type: task
  title: Implement email delivery
  parent: SPEC-012
  depends_on: [TASK-029]
  relates_to: [REVIEW-008]
---
```

If SPEC-012 names INT-001 as its parent, following two parent links reveals the original intent. Any type can play any role. A project can omit the intent, the review or every relationship. The body stays free-form.

## Relationship contract

Each optional field sits directly under `athanor` in version 1. An edge points from the document containing the field to the referenced ID.

| Field | Value | Meaning |
| --- | --- | --- |
| parent | One non-blank string | The source belongs to the target |
| depends_on | Sequence of non-blank strings | The source declares the target as a prerequisite |
| relates_to | Sequence of non-blank strings | The source cites the target for context |

Trim surrounding whitespace using the same rules as IDs. Match exactly, including case. Accept empty sequences. Collapse repeated triples after trimming. Preserve distinct kinds between the same pair. Do not add reverse or transitive edges. Consumers can find children, dependants and incoming citations by looking up the target.

A dependency alone says nothing about whether work is blocked. Preserve status verbatim after SPEC-004 normalisation. Resolving an ID observes the current checkout only. It proves neither approval nor the revision a person reviewed. Revision evidence remains a separate concern from [the intent proposal](https://github.com/JonFlowers/Athanor/pull/7).

## Resolution and diagnostics

1. Build the complete inventory before resolving links. Keep SPEC-004 artefacts and diagnostics exactly as returned by scan. Omitted or duplicate artefacts contribute no outgoing edges.
2. For each surviving source, diagnose a wrong field shape (including explicit null) once and skip that field. In a sequence, diagnose each bad item at its zero-based index and retain valid siblings. Never discard the source because of a relationship error.
3. Reject self-links of all kinds. A target absent from the inventory is unresolved, including an ID excluded by a duplicate or invalid document. Emit one problem per distinct rejected triple. Omit rejected edges.
4. Check parent and dependency cycles independently. An edge is cyclic if another path of the same kind leads from its target back to its source. Keep these edges visible and report one problem per cyclic edge. Edges entering a cycle remain unflagged. Reciprocal citations and loops across different kinds are valid. Use iterative traversal to handle long chains.

## Output

Write one compact UTF-8 JSON object followed by a newline. Field order follows this example for an isolated checkout with two documents. Here B declares A as parent and cites a missing prerequisite C.

```json
{"artefacts":[{"id":"A","type":"intent","title":"Deliver","status":null,"path":"i.md"},{"id":"B","type":"task","title":"Send","status":null,"path":"t.md"}],"relationships":[{"source":"B","kind":"parent","target":"A"}],"diagnostics":[],"relationship_diagnostics":[{"source":"B","kind":"depends_on","target":"C","code":"unresolved_reference","index":null}]}
```

Always emit all four arrays. Keep inventory ordering. Sort edges by source, kind and target in ascending UTF-8 byte order. Sort relationship diagnostics by those same fields, then code and numeric index, with null first. Use a null target for malformed fields or items. Only malformed sequence items have a numeric index. Valid kinds are the three literal field names. Codes are `invalid_relationship`, `self_reference`, `unresolved_reference`, `parent_cycle` and `dependency_cycle`. Never emit document bodies, raw malformed values or unrelated metadata.

Exit 0 when both diagnostic arrays are empty. Exit 1 with JSON when either contains problems. In both cases stderr is empty. Fatal discovery errors retain SPEC-004 behaviour (exit 1, empty stdout and actionable stderr). Missing, empty or extra arguments give exit 2, empty stdout and model usage on stderr.

## Acceptance cases

Write binary-level tests in disposable repositories before implementing. Check streams, exit codes, deterministic output, unchanged inputs and absence of panics.

| Case | Exercise | Expected observation |
| --- | --- | --- |
| A1 | Empty tree, then an unlinked custom artefact | Four arrays, no relationships or problems, exit 0 |
| A2 | Recreate the two-document example above | Exact example bytes plus newline, exit 1 |
| A3 | Task, spec, intent, dependency and review in different directories, references declared before targets | All direct edges, two parent hops to intent, no inferred links or status changes |
| A4 | Move and rename targets, vary file creation order and reorder only fully valid lists, repeat under another root | Only paths change on moves. Equivalent trees produce identical bytes |
| A5 | Padded IDs, different case, repeated references, empty lists and two kinds for one pair | Trim, match case, deduplicate triples and preserve distinct kinds |
| A6 | Null parent, scalar depends_on and relates_to containing blank, numeric and valid entries | Two field problems and two indexed item problems. Preserve valid edge and source |
| A7 | Duplicate target IDs, malformed target document and missing target, each referenced by a valid source | Original scan diagnostics plus three unresolved references. No edges from excluded sources |
| A8 | Repeated self-links in each list and self parent | Three self_reference problems and no edges |
| A9 | Three-node parent cycle, dependency cycle with a branch, and an incoming dependency | Each cyclic edge retained and flagged once. No flag on the incoming edge |
| A10 | Reciprocal citations, mixed-kind loop and 2,000-node acyclic parent chain | Exit 0 without recursion failure or inferred edges |
| A11 | Invalid root, missing, empty and extra arguments | Fatal and usage outcomes as specified |
| A12 | Run previous suites and compare scan on fixtures with and without invalid relationship values | Existing commands and JSON contracts unchanged |

## Delivery boundary

The next dashboard can consume this model without reparsing Markdown. Agent association, GitHub requests, historical revisions, approval enforcement, cross-repository references and a visual UI remain outside this increment. See the [Rust lesson](../learning/SPEC-005/guide.md).

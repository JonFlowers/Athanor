# Lesson SPEC-003 · Intent, revisions and authority

This is a document-design companion, adapted from [the learning template](../TEMPLATE.md). Aim for 10 minutes. No Rust code changes or new runnable command are included.

## Try a review

Open [SPEC-003](../../specs/SPEC-003.md), then compare A2 and A3. Expected conclusion: a status string supplies no authority, while verified human acceptance of a particular intent revision permits specification work only.

## Walk through one initiative

A conversation becomes a proposed `intent/INT-NNN/intent.md`. A human reviews a committed revision. A derived spec records that revision and the decision evidence. An implementation task receives the separately approved spec and its scope. Delivery evidence is checked against both the spec and the relevant intent success criteria.

These paths and records are proposed contracts, not implemented features. R3 deliberately keeps new provenance fields out of the current YAML validator input.

## Concepts

- Identity names an initiative; a revision identifies the content actually reviewed.
- Provenance connects a claim to its source and evidence.
- Authority comes from a verified decision with scope, not from well-formed data.

A later Rust design could use distinct types for parsed references and verified approvals. That is a hypothetical design, not a compiler guarantee currently provided by Athanor. Neither Rust types nor Markdown alone prove that a human made a decision; verification and negative tests would still be necessary.

## Review exercise

Hypothetical finding: an intent is edited while two agents are working. Updating their stored SHA automatically would erase which requirements they originally received. Preserve the old references, assess impact and record the decision before affected work continues.

## Questions

1. Why is an intent ID insufficient to identify approved requirements?
2. Does accepting an intent authorise implementation?
3. Can one passing spec demonstrate an intent with uncovered success criteria?
4. Review question: what evidence is missing when a file says “approved” but provides no decision reference?

<details>
<summary>Answers and rationale</summary>

1. Its content can change; a Git revision identifies the reviewed version.
2. No. The specification revision and implementation scope need separate human approval.
3. No. Uncovered outcomes remain not demonstrated or unknown.
4. The actual human decision, identity, reviewed revision and granted scope are unverified.

</details>

Concepts introduced: revision identity, provenance and decision scope. Revisit automated approval verification when its own spec is proposed. No Rust concepts were implemented or assessed in this documentation change, so Rust ownership examples and compiler diagnostics are not applicable. No mastery is claimed.

# Athanor development roadmap

**Next session — start with the [handover](HANDOVER.md).** Phase 1 delivered the validator. Phase 2 begins with specification and machinery documents for Jonathan’s review. No new feature has implementation approval.

Athanor is an experimental Rust software factory. The central question is whether one engineering director can delegate complete outcomes to agents, assess them from evidence and learn Rust alongside delivery. Jonathan owns intent, architecture decisions, acceptable risk and merge decisions. Agents own technical execution, verification, documentation and teaching.

## The original six phases

The [original README](https://github.com/JonFlowers/Athanor/blob/7322a761e7baa23744e0158d63796e9ace82d4e3/README.md#proposed-sequence) establishes the order and purpose below. The suggested demonstrations and later SPEC numbers are planning aids. They grant no authority. Some capabilities, such as independent review and lessons, started manually before their automation phase.

### 1. Bootstrap and validate a specification — delivered

Start in Codex Cloud with a testable contract and a human decision. Deliver one local Rust command, `athanor spec validate <path>`. A valid file demonstrates structural correctness only. Jonathan authorised [SPEC-001 revision 2](specs/reviews/SPEC-001-r2.md), and [PR #2](https://github.com/JonFlowers/Athanor/pull/2) delivered the CLI, examples, checks and [first Rust lesson](learning/SPEC-001/guide.md).

**Evidence to retain.** Show the valid example, a rejected blank title and exit codes 0, 1 and 2. Distinguish the product merge from the separate [EXP-001](improvement/experiments/EXP-001.md) experiment. Its protected evaluation and timed decision remain unproven.

### 2. Manage specifications and decisions — planning

Let agents discover work, author specifications and identify the exact revision Jonathan has approved. The current proposal orders three features within this phase.

| Proposal | User outcome | Demonstration to design |
| --- | --- | --- |
| SPEC-002 · List | See ID and title for each valid specification in a directory | Stable ID order, empty-directory success and no partial output on invalid or duplicate input |
| SPEC-003 · Create | Start a specification in the format the validator understands | Demonstrate creation, validation and safe handling of an existing file |
| SPEC-004 · Approve | Distinguish an authorised revision and scope from a later edit | Show that a changed file or revoked decision cannot inherit permission from a previous approval |

The original plan groups creation and listing together. Listing comes first in the current proposal because it reuses the validator and can remain read-only. Decide how to identify revisions and authenticate decisions before any execution relies on approval. A status field alone must never authorise work.

### 3. Execute bounded agent work — future

**SPEC-005** would exercise a mock agent in an isolated workspace with an explicit scope and budget. Keep credentials, policy and authoritative evaluation beyond its write access. **SPEC-006** would connect a real agent through the same boundary once the mock demonstrates containment.

**Suggested demonstration.** Run an approved task, then challenge the runner with an out-of-scope change, stale approval and exhausted budget. Preserve the refusal evidence. A real adapter needs its own access and cost decision.

### 4. Automate assurance and review — future, with early local checks

Combine executable quality checks, bounded retries, independent PR review, a human merge decision and an audit history. Preserve the first failure when retrying. Tie each verdict to its candidate, approval, evaluator and toolchain. Follow the [quality register](machinery/qualities.yaml) for the validator. Each later product defines its own behavioural checks.

**Suggested demonstration.** Challenge a protected expectation and replay a stale report. Show actual rejection before claiming enforcement. Local checks and advisory CI can provide useful feedback while enforcement is unavailable. Missing controls remain visible.

### 5. Automate optional Rust learning — future, with manual lessons in use

Generate a short lesson from the verified change using the [lesson template](learning/TEMPLATE.md). Start with the relevant toolchain, packages and program structure. Trace a real request, explain trade-offs and provide optional questions. Keep personal answers local. Record exposure separately from assessed understanding.

**Suggested demonstration.** Independently run the examples and compare excerpts with the delivered source. Jonathan can make the delivery decision without completing a lesson. Record study time separately from review time.

### 6. Trial the factory on Relay — future

Apply Athanor to a separate Rust communications platform using simulated providers. The first flow accepts an email, persists it, queues delivery and reports status. Later trials cover retries, tenant isolation and idempotency under concurrency.

**Suggested demonstration.** Follow one message through the simulated flow. Then show that concurrent retries cannot duplicate delivery or expose another tenant’s data. Relay requires separate product intent, specifications and approval. No Relay project is in scope today.

## How to decide whether to expand delegation

Use [PRINCIPLES.md](PRINCIPLES.md) throughout. Record human interventions, failed checks, rework, escaped defects, review effort, cost where measurable and time to first confirmed use. Leave unknowns explicit. When a defect escapes, preserve the reproduction and show that a new check catches it while the correct case passes. Increase either the size of the outcome or the number of stages delegated at one time. Reassess after material changes to the model or environment.

Keep this document focused on the long-term plan. Update the [handover](HANDOVER.md) whenever the next action, approval boundary or evidence changes.

# SPEC-003 · Capture intent and trace it through delivery

Status: Draft for Jonathan's review.
Date: 2026-12-20.
Implementation approval: Not granted.

Jonathan requested: “Let’s add this as a new spec doc”. This authorises recording this proposal for review; it does not approve implementation or merge.

## User story

As the engineering lead delegating work across agents, I want a version-controlled record of the problem, desired outcome and constraints, so that specifications, parallel tasks and delivery reviews preserve my original intent.

## Context

Anthropic's [AI-native SDLC playbook](https://claude.com/resources/articles/the-ai-native-sdlc-playbook) describes intent.md as a human-readable proto-spec that precedes requirements and design. The directory layout, identifiers and revision rules below are Athanor proposals.

This extends the workflow described in [PRINCIPLES.md](../PRINCIPLES.md) and [AGENTS.md](../AGENTS.md). Principles govern the project; agent instructions govern working practices; an intent describes a particular initiative; specifications define testable behaviour.

## Scope and delivery boundary

The first increment is a document workflow: an intent template, one worked example, a specification-link convention and guidance for task handovers and outcome review. This spec records the complete intended relationship between those documents.

The present change adds only this draft and its learning companion. It does not create the template or example, change existing specifications, alter the validator, or introduce enforcement.

Future implementation must start from an explicitly approved revision of this specification. Existing specs are not retrospectively assigned invented intent or approval records.

## Requirements

### R1 · Store one intent per initiative

Use `intent/INT-NNN/intent.md`, with a unique identifier consisting of INT- and three ASCII digits. One intent may produce multiple specifications and tasks.

The proposed template lives at `intent/TEMPLATE.md`. Each completed intent contains:

- ID, title and originator.
- Problem and affected users or systems.
- Desired outcome.
- Constraints and explicit exclusions.
- Observable success criteria, labelled S1, S2 and so on.
- Open questions; use “None identified” when appropriate.
- Links to source discussions, incidents or other evidence when available; unavailable sources are labelled honestly.

Agents may help draft the text. The originator corrects misunderstandings. Keep implementation choices in specifications unless they are explicit constraints.

### R2 · Record decisions separately from descriptive status

A human acceptance decision identifies the intent path, the exact Git commit containing the reviewed content, the decision-maker, the decision and evidence of that decision, such as a review permalink.

A Markdown status or author name is descriptive only. An agent-written declaration of approval is not evidence of human approval.

Accepting intent permits requirements and design work. It does not authorise implementation, wider permissions or merge. Jonathan must separately approve the identified specification revision and implementation scope under the existing working agreement.

Record review decisions after the reviewed commit exists. Do not require a document to contain its own future commit identifier.

### R3 · Link specifications to immutable intent revisions

A new derived specification records:

- Intent ID and repository-relative path.
- Full Git commit SHA resolving to the reviewed intent content.
- Evidence of the human intent-acceptance decision.
- Mapping from the intent's success criteria to specification acceptance criteria, with uncovered outcomes identified.

For the first increment, use an “Intent provenance” section in Markdown specifications. This does not add keys to the current YAML input format, which rejects unknown fields. If the pending YAML-source-of-truth work lands first, agree a compatible metadata location before implementation; do not edit generated Markdown directly.

Several specs may share an intent revision. A spec may cover only part of an intent, but must state that boundary. Missing provenance is reported as unknown, never inferred from a title or matching number.

### R4 · Carry context into parallel tasks

A task handover identifies its parent specification and revision, the approved implementation scope and approval evidence, the relevant intent revision, dependencies, and expected acceptance evidence.

All agents working from the same approved spec receive the same intent reference. Agents can propose clarification or change; they cannot silently expand the approved outcome.

Git remains the authoritative document history. No particular agent vendor, cloud provider or coordination UI is required.

### R5 · Reassess affected work when intent changes

A changed intent creates a new reviewable revision. Existing task and spec references remain pinned to their previous revision.

The orchestrator or human coordinator records the change, identifies affected specifications and tasks, and obtains a human decision about whether each may continue under its existing scope or needs revision and fresh approval. Unaffected work may continue.

Affected work does not proceed under changed requirements until that decision is recorded. An edit must never silently transfer an old approval to new content. In the first increment this is a documented manual procedure, not an automated guarantee.

### R6 · Review the outcome against the intent

The delivery record links the intent revision, approved spec revision, candidate commit, review findings and evidence for each relevant acceptance criterion.

For each intent success criterion, record demonstrated, not demonstrated or unknown, with supporting evidence or a reason. Passing a partial specification's tests does not establish completion of the whole intent.

Separate merged, demonstrated and confirmed-in-use outcomes. Do not invent use dates or measured improvements. Feedback can produce a new intent linked to the earlier one without rewriting the original history.

### R7 · Supply a worked example and learning material

The first implementation supplies a draft coordination-workspace intent, explicitly labelled as an example with no approval claimed. It illustrates multiple derived tasks, an unresolved question and a change requiring reassessment.

Include a short guide showing how to move from conversation to intent, spec, task handover and outcome evidence. Explain the permission boundaries and current enforcement gaps.

## Acceptance scenarios

These scenarios define review evidence for the first document increment. Automated acceptance tests are required before any later validator or orchestrator implementation.

| ID | Given | When | Then |
| --- | --- | --- | --- |
| A1 | An initiative described in conversation | An agent drafts an intent using the template | Every R1 field is present, unknowns are explicit, and the file follows the ID/path convention |
| A2 | An intent whose text says “accepted”, without human decision evidence | A coordinator assesses readiness | Acceptance is reported as unverified and no implementation permission is inferred |
| A3 | Human acceptance of an exact intent revision | An agent derives a spec | The spec records R3 provenance and success-criterion coverage; implementation still awaits separate spec approval |
| A4 | Two specs derived from one intent | Tasks are assigned to separate agents | Each handover identifies its approved spec revision and the relevant pinned intent revision |
| A5 | A changed intent affecting one active task and leaving another unaffected | The change is assessed | Affected work awaits a recorded decision; old references remain intact and unaffected work may continue |
| A6 | An edit to intent or spec after approval | An agent claims the existing approval covers the edit | The claim is rejected unless supported by a new human decision for that revision and scope |
| A7 | All tests pass for one spec covering only S1 of an intent with S1 and S2 | Delivery is reviewed | S1 has its evidence recorded; S2 is not marked demonstrated without its own evidence |
| A8 | A legacy spec or current-format YAML input | The document workflow is introduced | Legacy records are not assigned fabricated provenance and the existing YAML contract remains unchanged |
| A9 | A worked example without an actual acceptance decision | Someone reads or reuses it | It is clearly a draft example and supplies no authority to execute |
| A10 | A result has merged but no confirmed use has been observed | An outcome record is written | Merge and use are distinguished; confirmed-use time remains unknown |

## Implementation evidence required

Review the template, example and guide against A1–A10, retaining the reviewed revision and findings. Check links and identifier consistency. Clearly label manual checks and any untested automation.

When runtime work is later proposed, write a separately approved contract for validation failures, changed-revision detection and approval verification. Test negative cases before claiming enforcement.

## Out of scope for the first increment

- CLI commands to create, validate or list intents.
- Schema changes to the existing specification validator.
- Automatic approval verification, stale-reference detection or task blocking.
- Automatic task dispatch, autonomous merge or deployment.
- Database schema changes, live GitHub synchronisation or a site Intents view.
- Backfilling provenance or changing existing governance.

## Follow-on proposals

After the document workflow is exercised, propose separate specifications for machine validation and orchestration, then a coordination-site Intents view. The view should expose goals, questions, linked specs, tasks and outcome evidence while preserving Git as the document authority.

## Open design questions

- Which durable decision format should future automation verify?
- How should provenance be represented if YAML becomes the canonical spec format?
- What is the smallest useful automation after a manual trial?

These questions do not prevent review of this document proposal. They must be resolved before implementing the affected automated behaviour.

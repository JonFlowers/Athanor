# How Athanor delegates engineering work

Athanor asks whether one engineering lead can delegate a complete feature, judge its behaviour in one sitting and still learn Rust. Our first trial is [EXP-001](improvement/experiments/EXP-001.md), using the [specification validator](specs/SPEC-001.yaml).

This is our interpretation of [Hyper-Agentic Engineering](https://hyperagentic.org/). We use *machinery* to mean the checks, tools and records that make a particular outcome trustworthy. Athanor can share a runner across products. Each product owns its definition of correct behaviour. A CLI exit code matters here. Delivery deduplication will matter in Relay.

## Three feedback loops

| Question | Jonathan decides | Agents execute | The next iteration uses |
| --- | --- | --- | --- |
| What work can we delegate? | Choose a goal small enough to demonstrate and name the constraints. | Plan and deliver the whole outcome within the granted scope. Identify missing access early. | Increase goal size or lifecycle responsibility when evidence supports it. Change one at a time. |
| What makes it trustworthy? | Agree qualities, examples and unacceptable failures. | Run the checks, correct failures and show results for the exact candidate. | Turn a missed defect into a check and demonstrate that it catches the original fault. |
| Did delegation help? | Assess the outcome and decide whether to merge. | Present a runnable demonstration, risks and unanswered questions. | Compare time to validated use, review effort and escaped defects across similar changes. |

## Who decides what

- **Before work**, Jonathan approves an identified specification revision. A well-formed YAML file grants no authority. Changed requirements need a fresh decision.
- **During work**, agents choose reversible implementation details, write acceptance tests first and keep expectations stable. Ask Jonathan about public contracts, wider permissions, changed evaluation criteria or expensive-to-reverse decisions. Record the decision, reason and condition for revisiting it.
- **Before merge**, a reviewer independent of implementation assesses the change. Label self-review explicitly. Missing independence is a limitation to report. Jonathan retains merge authority even when every check passes.
- **After delivery**, record the first confirmed use separately from merge. If use has not been observed, leave its time unknown.

## What counts as evidence

Use the [quality register](machinery/qualities.yaml) alongside the [working agreement](AGENTS.md). Each entry defines an observable failure, a check and the evidence to retain. The register describes intended controls. It cannot enforce them on its own.

Attach results to the candidate commit, approved spec revision, check definitions and toolchain. A different candidate needs fresh results. Treat missing, skipped or stale evidence as unknown. Keep authoritative expectations and merge controls outside the implementing agent's write access. Verify that a proposed change to a protected check is rejected before claiming this protection works.

For example, a validator that accepts a blank title must fail A2. If it passes, preserve that input, repair the evaluation and rerun both the faulty and correct versions. Record which intervention is now unnecessary.

## Learning and delivery

Agents produce a [Rust lesson](learning/TEMPLATE.md) alongside each feature. Jonathan can read the implementation for learning after recording his delivery decision. If he needed source code to decide, record what evidence was missing. Keep learning time separate from review time and personal answers out of version control.

## When to delegate more

Review results after each experiment and after a material model or environment change. Track **batch** as the size of the outcome and **span** as the stages an agent can complete unaided. Increase one only when a repeatable check covers the added risk. Narrow the affected permission or goal after a regression and rerun its failure case before restoring autonomy.

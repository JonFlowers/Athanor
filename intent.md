---
athanor:
  version: 1
  id: INTENT-011
  type: intent
  title: Observe local Codex Desktop activity in Athanor
  status: proposed
  relates_to: [SPEC-007]
---

# Observe local Codex Desktop activity in Athanor

I want to start work in the Codex CLI, pick it up in Desktop and still see which tasks are active or need my attention in Athanor. When Athanor loses sight of a thread, I want to know when it last saw activity and what it can still verify.

**Should we run a small macOS experiment with Codex lifecycle hooks before drafting SPEC-011?** This proposal grants no permission to install hooks, change settings or implement a feature.

## What happens today

On 22 December 2026 we followed one persistent thread from a shared CLI server into Desktop on macOS. Athanor showed **Working** and then **Idle** during the CLI run. Once the CLI server released the thread, Desktop resumed the same conversation and completed a second turn. While Desktop was working, Athanor showed **Unverified** for the assignment.

A separate check during an active Desktop turn explained the gap. Desktop reported `active`. The shared CLI server recognised the same ID but returned `notLoaded` and omitted it from `thread/loaded/list`. We found no documented listener for the running Desktop server on this installation.

The [app-server protocol](https://learn.chatgpt.com/docs/app-server) distinguishes stored history from threads loaded in memory. [SPEC-007](specs/SPEC-007.md) limits observations to the selected server and checkout. Polling that server more often cannot reveal work running elsewhere.

## What to try

Keep the existing socket integration for direct observations. Test whether [Codex lifecycle hooks](https://learn.chatgpt.com/docs/hooks) can supply a second, opt-in source of local activity. The installed CLI lists hooks as enabled. We have yet to verify which events Desktop emits or whether their session IDs match Athanor assignments.

| Event | What Athanor could report | What remains unknown |
| --- | --- | --- |
| `SessionStart`, `UserPromptSubmit` | Session started or prompt submitted | Whether work is still running |
| `PreToolUse`, `PostToolUse` | Tool activity and when it occurred | Whether the turn succeeded |
| `PermissionRequest` | Approval requested | Whether a person still needs to act |
| `Stop`, `Interrupt`, `SessionEnd` | A stop, interruption or session end was observed | Whether a stop led to continuation or the task is complete |

Show the time and source of the last observation, labelled **hook** or **socket**. A session ID alone cannot tell us whether Desktop or the CLI emitted an event. Count a thread once when both sources see it. If evidence is stale, conflicting or missing, preserve the assignment and mark activity unverified. Never infer that a quiet project is idle. Leave task status and approval decisions to people.

## How to test it

1. After explicit approval, use a disposable Git checkout and review the exact project hook definitions before trusting them. Record the macOS, Desktop and CLI versions. Keep a second checkout as a negative control.
2. Run a local Desktop turn, then repeat the CLI-to-Desktop handover. Compare the visible activity with the order and timing of hook events. Check that each session maps to the correct thread and working tree, including when both sources observe it.
3. Exercise normal completion, interruption and a permission request. Check what happens after approval or denial. Record any unobserved cases as unknown.
4. Drop, duplicate and reorder sample events. Restart the observer mid-turn. Verify that old evidence expires, duplicate events do not inflate counts and activity from the second checkout never appears.
5. Use distinctive test strings in prompts, commands and replies. Check the observer's files, logs and dashboard responses for leaks. Remove the trial hooks and verify that socket-only monitoring still works.

Hook payloads can contain conversation text and tool arguments. The observer should validate the working tree locally, discard the payload immediately and retain only the event kind, time, source and identifiers needed to correlate the checkout, session and turn. Keep that record private and short-lived. Never read transcripts, retain raw paths or credentials, transmit events externally, influence a turn or answer an approval request.

## How to decide

Proceed to a draft specification only if repeated Desktop runs show timely events for the correct assignment, the privacy and isolation checks pass, and missing events cannot leave a false **Working** or **Waiting** indicator. If the events establish only recent activity, propose that narrower display. If identity or isolation is unreliable, keep the existing **Unverified** behaviour and document the gap.

[OpenTelemetry](https://learn.chatgpt.com/docs/config-file/config-advanced#observability-and-telemetry) remains an option for later analysis. Its batched export makes it a poor first choice for live status. The [SPEC-007 Rust guide](learning/SPEC-007/guide.md) explains how Athanor distinguishes an empty observation from an unavailable source.

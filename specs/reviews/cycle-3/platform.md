# Cycle 3 · Platform rehearsal

**Enforcement remains blocked.** Read-only GitHub observations for JonFlowers/Athanor follow. Run separately because the final two requests returned HTTP 403.

```bash
gh api repos/JonFlowers/Athanor --jq '[.private,.default_branch]'
gh api repos/JonFlowers/Athanor/branches/main --jq '[.protected,.commit.sha]'
gh api repos/JonFlowers/Athanor/actions/workflows --jq .total_count
gh api repos/JonFlowers/Athanor/rules/branches/main
gh api repos/JonFlowers/Athanor/branches/main/protection
```

The repository was private with default branch main, protected=false at b0c2506ebf98ba4a77e0ecdd1aee18f2dd41394e and zero Actions workflows. Effective rules required an upgrade to GitHub Pro or public visibility. The integration lacked access to detailed protection. These are separate limitations. No settings changed.

## Synthetic comparison

Run locally with Python 3.12.14. The synthetic green record stays unchanged while the authoritative snapshot changes without webhook delivery. Only the comparison step in MACH-002 is under test.

```bash
python3 - <<'PY'
bindings = dict(run_id="r1", repository_id="repo", pr=2, head_sha="h1",
                base_sha="b1", tree_sha="t1", approval_id="a1",
                approval_epoch=3, policy_revision="p1", evaluator_revision="e1")
green = dict(bindings, outcome="pass")
live = dict(bindings, active=True)
def eligible(report, now):
    return (now.get("active") is True and report.get("outcome") == "pass"
            and all(k in now and k in report and now[k] == report[k]
                    for k in bindings))
def check(name, report, now, expected=False):
    result = eligible(report, now)
    if result != expected:
        raise SystemExit("unexpected result for " + name)
    print(name, "eligible" if result else "blocked")
check("control", green, live, True)
for key, value in bindings.items():
    replacement = value + 1 if isinstance(value, int) else value + "x"
    check("stale-" + key, green, dict(live, **{key: replacement}))
check("revoked", green, dict(live, active=False))
check("reapproved", green, dict(live, active=True, approval_epoch=5))
check("missing", {k:v for k,v in green.items() if k != "tree_sha"}, live)
check("unknown", dict(green, outcome="unknown"), live)
PY
```

Observed one eligible control and 14 blocked cases, including ten individual binding changes, revocation, reapproval at a later epoch, missing tree and unknown outcome. Exit 0. No credentials, network or repository writes were used in this simulation.

This comparison assumes a fresh trusted snapshot. It does not validate schema v1 in full, authenticate evidence, stop a same-run replay or prevent a revocation between comparison and branch update. No GitHub rejection, protected evaluator isolation or EXP-001 result has been demonstrated.

## Manual review procedure

Jonathan confirmed branch enforcement is unavailable. Keep the repository private. Defer live enforcement work.

1. Agents prepare a local candidate and independent review. Record the authorised scope, spec digest, base, head, tested tree, changes to protected paths, check inventory, failures and raw evidence. No publication without explicit authority.
2. A separate reviewer compares the evidence with the current candidate and approval. Stop on a mismatch, revoked scope, unresolved finding or missing required check. Report unavailable enforcement explicitly and classify the exercise as rehearsal only.
3. Jonathan records his decision against the exact reviewed revisions. Before any separately authorised merge, refresh both refs, approval and review status. Any change requires fresh verification and a new decision. Jonathan alone performs the merge. Verify the resulting tree and record deviations.

This process cannot prevent direct updates, evidence substitution by a privileged actor or a race after the last comparison. A procedural review does not satisfy the protected-change rehearsal.

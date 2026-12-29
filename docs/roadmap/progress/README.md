# Immutable milestone progress ledger

Read the [frozen blueprint](../FORWARD-BLUEPRINT-v1.md) and
[repository instructions](../../../AGENTS.md). This directory is the append-only
index by path, not a centrally edited checkbox table. Each milestone gets its
own subdirectory named exactly after a blueprint ID. Each new event (claim,
handoff, test, review, completion, reopening, correction) gets its own file.

Path: `<ID>/<UTC timestamp>-<worker-slug>-<unique-attempt-id>.md`, e.g.
`NIR-BASE-01/20261230T090000Z-worker-a-73f9c83a.md`. Generate a fresh
UUID/suffix for **each** event; never reuse a filename or edit an older record.
This avoids a shared status-file append collision during concurrent PRs.
List records in timestamp order within the milestone; where simultaneous
reviews conflict, open a BLOCKED record and request reconciliation. A newer
record must explicitly identify which previous record it supersedes or reopens;
it can correct the old record but must not erase it. Check open PRs/claim
records before working; a claim is not a license to overwrite other work.

Allowed events: CLAIMED, IN_PROGRESS, TESTED, BLOCKED, REVIEWED, COMPLETE,
REOPENED, CORRECTION. TESTED is not COMPLETE. A worker may propose completion;
an independent reviewer checks acceptance evidence and the integrated revision
before adding the COMPLETE event. Record missing evidence and unsafe/paid gates
as BLOCKED. No claim solely on code reading unless the relevant criterion is
explicitly documentary. A follow-up bug or conflicting merge reopens the
affected milestone and triggers dependency revalidation.

Copy the [entry template](TEMPLATE.md) into a new unique path. Record exact
commands, SHA, PR, toolchain and result even for failures, plus evidence hashes
and safe artifact links. Do not copy secrets, credentials, private datasets or
personal information. Artifact links should be durable; if expiring, record hash,
expiry and durable location when authorized. Maintain STATUS and CONFORMANCE
separately under their existing rules only when verified facts change.

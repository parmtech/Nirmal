# Nirmal repository instructions

Read [CONTRIBUTING.md](CONTRIBUTING.md), [STATUS.md](STATUS.md), and the frozen
[Forward Blueprint v1](docs/roadmap/FORWARD-BLUEPRINT-v1.md) and its
[owner-approved v1.1 linguistic scope amendment](docs/roadmap/FORWARD-BLUEPRINT-v1.1-LINGUISTIC-SCOPE.md) before work. All
existing contribution, safety, approval and release requirements remain in force.
STATUS and CONFORMANCE describe verified implementation, not future goals.

Every planned change must identify its blueprint milestone, satisfy its dependencies,
have bounded scope and record evidence in a new uniquely named
[progress entry](docs/roadmap/progress/README.md). The owner may approve changes to the blueprint and milestones. No worker may change
those independently, tick completion without evidence, overwrite another worker's
changes, or retroactively rewrite an evidence entry. Record owner-approved plan
changes in a versioned successor or amendment without erasing the earlier plan. Follow the blueprint's
acceptance and integration gates; do not merge unverified work or spend money
on compute/CI/services without owner authorization.

## Owner review and integration

Human and AI workers must use a separate branch, open a **draft PR**, link
the milestone and new evidence entry, and stop for the owner's review.
Keep it in draft. Do not enable auto-merge, approve your own work, merge
another worker's PR or push to main. The owner controls final review and
integration. Only an explicit, task-specific delegation from the owner
allows a delegate to merge that work after the applicable checks pass.
Prior delegations never carry over to another session or worker.

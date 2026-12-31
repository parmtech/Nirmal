# Nirmal repository instructions

Read [CONTRIBUTING.md](CONTRIBUTING.md), [STATUS.md](STATUS.md), and the frozen
[Forward Blueprint v1](docs/roadmap/FORWARD-BLUEPRINT-v1.md) before work. All
existing contribution, safety, approval and release requirements remain in force.
STATUS and CONFORMANCE describe verified implementation, not future goals.

Every planned change must identify its blueprint milestone, satisfy its dependencies,
have bounded scope and record evidence in a new uniquely named
[progress entry](docs/roadmap/progress/README.md). No worker may edit the frozen
blueprint, redefine milestones, tick completion without evidence, overwrite another
worker's changes, or retroactively rewrite an evidence entry. Use a separate
owner-approved versioned proposal for plan changes. Follow the blueprint's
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

## AI authority when using the owner's account

AI ਸਿਰਫ਼ ਮਾਲਕ ਵੱਲੋਂ ਸੌਂਪਿਆ ਕੰਮ ਕਰੇ। ਮਾਲਕ ਦੇ ਖਾਤੇ ਦੀ ਪਹੁੰਚ ਨੂੰ
ਮਨਜ਼ੂਰੀ ਨਾ ਮੰਨੇ। ਬਲੂਪ੍ਰਿੰਟ ਜਾਂ ਮੀਲਪੱਥਰ ਬਦਲਣ ਤੋਂ ਪਹਿਲਾਂ ਮਾਲਕ ਦੀ
ਸਪੱਸ਼ਟ ਮਨਜ਼ੂਰੀ ਲਵੇ। ਡਰਾਫਟ PR ਬਣਾ ਕੇ ਸਮੀਖਿਆ ਲਈ ਰੁਕੇ।

- Work only within the owner's assigned scope. Report other findings as
  suggestions and wait for approval before acting on them.
- Even when signed in as the owner, never treat account access, a passing
  check, silence or an earlier delegation as permission to expand scope.
- Obtain explicit owner approval for the specific change before drafting
  a blueprint amendment or changing milestones, dependencies, acceptance
  criteria, review rules, repository settings or permissions. Preserve the
  original blueprint and previous records. Log progress in new entries.
- Permission to implement does not authorize approval, merge, release or
  deployment. Stop at draft review unless the owner explicitly delegates
  the specific subsequent action for this task.

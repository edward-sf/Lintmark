## Summary
<!-- Briefly describe what this PR changes and why. -->

## Scope and issues
<!-- Task → parent epic branch. Use Refs #<task>. -->
<!-- Epic → main. List task PRs and use Closes #<number> for each completed task and the completed epic. -->
<!-- Standalone docs or maintenance → main. Close no issue. Apply area labels and milestone in all cases. -->

## Review
<!-- Keep suspected advisories out of the PR and public issues. Raise privately with the owner for joint triage. -->
<!-- Record the reviewed commit, outcome and follow-up issue links. Remove inapplicable items. -->
- [ ] An independent subagent reviewed the task diff against its parent epic or the settled epic diff against main.
- [ ] The parent agent triaged findings, verified Fix now and Major fixes in this PR and tracked remaining actionable findings under an epic or in the backlog.
- [ ] For PRs to main, leave the merge to the owner.

## Type of Change
- [ ] `feat` — New feature or capability
- [ ] `fix` — Bug fix
- [ ] `docs` — Documentation only
- [ ] `refactor` — Code change without behavior change
- [ ] `test` — Tests or fixtures
- [ ] `ci` / `chore` — Tooling, CI, or repo maintenance
- [ ] `security` — Security hardening or vulnerability fix

## Testing & Verification
<!-- Describe how you tested these changes (unit tests, integration tests, manual verification). -->
- [ ] Added/updated automated tests
- [ ] Verified locally

## Project Invariants (check all that apply)
- [ ] A static scan still starts nothing, and I/O stays in the collector (invariant 1)
- [ ] Every failure path ends in an incomplete scan or a rule marked not evaluated (invariant 2)
- [ ] Reports are byte-identical for identical input on all three systems (invariant 3)
- [ ] Findings quote evidence from the input, and quoted text is escaped everywhere (invariant 4)
- [ ] No released rule id, flag, exit code or file format changes meaning (invariant 5)
- [ ] No secret value reaches the model or any output (invariant 6)
- [ ] No scan writes `lintmark.lock` (invariant 7)
- [ ] New or changed checks have near-miss fixtures and labelled corpus findings (invariant 8)
- [ ] No secrets or real personal data in code, fixtures or logs
- [ ] N/A (docs or chore only)

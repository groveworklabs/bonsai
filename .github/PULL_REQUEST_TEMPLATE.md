## Summary
<!-- Briefly describe what this PR changes and why. -->

## Linked Issue
<!-- Use `Closes #<number>` for the sub-issue this PR completes, or `Refs #<number>` if a later PR will complete it. GitHub closes it only from a PR into `main`, so a sub-issue is closed by hand at the merge. An epic PR closes its epic.
     Give the PR the issue's `area:` labels and its milestone, if it has one. A maintainer does this for a contributor from outside. -->
Closes #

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
- [ ] If this changes how a skill behaves: the summary table `make eval` printed is above
- [ ] A fresh subagent reviewed the diff, and its findings are triaged

## Project Invariants (check all that apply)
- [ ] A skill asks before it destroys, and none pre-approves a destructive command (invariant 1)
- [ ] The guard's published list and its tests changed together (invariant 2)
- [ ] Live mode edits only what it records (invariant 3)
- [ ] Every hook exits with success when the engine is missing, slow or broken (invariant 4)
- [ ] The engine pin, its checksums and the version moved in one commit (invariant 5)
- [ ] Skills, descriptions and hook output are within their size budgets (invariant 6)
- [ ] Nothing new reaches the network or refers to anything remote (invariant 7)
- [ ] The helper server still refuses what it must, and a page's text stays data (invariant 8)
- [ ] No skill restates a convention, and every skill declares its layer and documents (invariant 9)
- [ ] No secrets or real personal data in code, fixtures, eval cases or logs
- [ ] N/A (docs or chore only)

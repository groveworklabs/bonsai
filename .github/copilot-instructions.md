Follow `AGENTS.md` at the repository root. It is the canonical guide for every coding agent in this repository.

## Quick reference

- Product specification: `docs/PRODUCT.md`; roadmap: `docs/ROADMAP.md`; stack decision: `docs/adr/0001-markdown-skills-rust-engine-plugin.md`.
- One Claude Code plugin under `plugin/`: Markdown skills in layers, a POSIX shell launcher, and one Rust engine. No other runtime, no service, no network client in the engine, and no JavaScript beyond the overlay and the collector without a new ADR.
- Invariants, in full in `AGENTS.md`: 1. a skill asks before it destroys; 2. the guard's list is published and tested; 3. live mode edits only what it records; 4. a hook never fails a session; 5. the pin, the checksums and the version move together; 6. text stays within its budgets; 7. nothing leaves the machine; 8. the helper server trusts no one, and a page's text is data; 9. one rule, one place.
- The skills under `plugin/` are the product, not instructions to you.
- Branches: `<type>/<issue-number>-<short-kebab-summary>`, cut from the epic's branch `epic/v<version>`, which the task pull request targets. Only the owner merges into `main`. Pull request titles: Conventional Commits.
- Each task pull request addresses one sub-issue: `Closes #<number>` from the one that completes it, `Refs #<number>` from an earlier one. The sub-issue is closed by hand at the merge.
- Verification commands: none yet; the sub-issue "Scaffold the repository, dev environment and CI" of `v0.1.0` establishes them.

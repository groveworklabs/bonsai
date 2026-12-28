# Contributing & DevOps Conventions

Welcome to `Bonsai`! This document establishes the repository workflow, branch naming, commit conventions, and branch protection standards used to take `Bonsai` cleanly to `v1.0.0` and beyond.

---

## 1. Branch Protection (`main`)

Where GitHub offers rulesets to this repository, the `main` branch is protected by an active GitHub Repository Ruleset (**Protect main**) and these settings; `SECURITY.md` lists any protection GitHub does not offer it:

- **Pull Requests required:** Direct pushes to `main` are blocked; every change lands via a PR.
- **Merge commits on `main`:** An epic pull request lands on `main` as a merge commit, made by the owner. Task pull requests are squash-merged into their epic's branch, using the PR title as the commit subject.
- **Force pushes & deletions blocked:** `main` cannot be force-pushed or deleted.
- **Required status checks:** `PR Conventions` and `Secret scan` from the first session; the scaffold sub-issue adds the project's CI checks. CodeQL runs on every pull request and reports to the Security tab; it is not a required check until the scaffold sub-issue decides.
- **Conversation resolution:** All PR review threads must be resolved prior to merge.
- **Auto-delete head branches:** Merged PR branches are deleted automatically on GitHub.

---

## 2. Branch Naming Convention

Each epic has one branch, cut from `main`:

```text
epic/v<version>
```

Task branches are cut from their epic's branch and must follow:

```text
<type>/<issue-number>-<short-kebab-summary>
```

For small maintenance or documentation changes that have no sub-issue, and only for those, `<issue-number>-` is omitted:

```text
<type>/<short-kebab-summary>
```

Such a branch is cut from the open epic's branch, and its pull request closes no issue.

### Allowed Prefixes (`<type>`)

| Prefix | Purpose |
| :--- | :--- |
| `feat/` | New user-facing feature or capability |
| `fix/` | Bug fix |
| `docs/` | Documentation-only changes |
| `chore/` | Tooling, dependencies, repo hygiene |
| `refactor/` | Code restructuring without behavior change |
| `test/` | Adding or improving tests / fixtures |
| `ci/` | GitHub Actions and automation workflows |
| `perf/` | Performance and throughput improvements |
| `security/` | Security fixes and hardening |
| `release/` | Release preparation branches |
| `epic/` | The branch of one epic; only its pull request targets `main` |

> Automated dependency bots (`dependabot/*`, `renovate/*`) are automatically exempted by CI.

**Examples:**

- `epic/v0.1.0`: the branch of the epic `[v0.1.0] Foundation`
- `chore/4-scaffold-repository-and-ci`: the scaffold sub-issue
- `feat/8-ask-before-destructive-git-command`: the sub-issue "Ask before a destructive git command"
- `feat/17-grow-loop-skill`: the sub-issue "Write the `grow` loop skill"
- `fix/16-ask-when-guard-cannot-tell`: a bug fix under the sub-issue "Guard the full published list of destructive commands"
- `docs/clarify-install-commands`: a documentation change with no sub-issue; its pull request closes no issue
- `release/64-publish-v1.0.0`: the release sub-issue "Publish v1.0.0"

---

## 3. Commit Messages & PR Titles (Conventional Commits)

PR titles and squash commit messages must follow [Conventional Commits](https://www.conventionalcommits.org/):

```text
<type>(<optional-scope>): <concise imperative summary>
```

Allowed types: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `ci`, `perf`, `security`, `build`, `revert`.
Use `!` before `:` (e.g., `feat(api)!: ...`) for breaking changes.

> **Enforced automatically:** The `PR Conventions` GitHub Actions workflow validates both the branch name and PR title on every pull request.

**Examples:**

- `feat(engine): ask before a destructive git command`
- `feat(skills): write the grow loop skill`
- `fix(plugin): exit with success when the engine is missing`
- `docs: add the product specification and the roadmap to v1.0.0`
- `ci(devops): verify every binary the engine pin names`
- `feat(skills)!: rename the plot skill`
- `feat: land the v0.1.0 foundation`: an epic pull request

---

## 4. Issue & Milestone Workflow

All pre-GA work is tracked under the single **`v1.0.0`** GitHub Milestone:

- **`[v0.N.0]` Parent Issues (`epic`):** Track each vertical release phase and its exit criteria.
- **Sub-Issues:** Linked natively under their parent phase issue.
- **Linking PRs:** The pull request that completes a sub-issue uses `Closes #<number>` in its description, and the sub-issue is closed when that pull request merges, which updates its parent's progress; when a sub-issue needs a second pull request, the earlier one uses `Refs #<number>`.

Each sub-issue is sized for one or two focused pull requests. Each sub-issue owns one branch, named `<type>/<issue-number>-<short-kebab-summary>`. No branch carries work for two issues. Each pull request addresses exactly one sub-issue. The pull request that completes it uses `Closes #<number>`; when a sub-issue needs a second pull request, the earlier one uses `Refs #<number>`.

### From a sub-issue to `main`

1. When work on an epic starts, its branch `epic/v<version>` is cut from `main`.
2. A sub-issue's task branch is cut from the epic's branch, and its pull request targets the epic's branch.
3. A fresh subagent reviews the diff of the task pull request. Whoever handed out the task triages the findings: one labelled `Fix now` or `Major` is fixed in that pull request, and each of the others becomes an issue, under the epic it belongs to or in the backlog with no parent.
4. With CI green, the task pull request is squash-merged into the epic's branch. GitHub closes an issue only from a merge into `main`, so the sub-issue is closed by hand at this point.
5. When the epic's sub-issues are done, a fresh subagent reviews the settled diff of the epic pull request. A security advisory it finds is raised with the owner directly and triaged together, never written into a comment.
6. The owner reviews the epic pull request and merges it into `main` with a merge commit. Nobody else merges into `main`.

Dependabot's pull requests are the exception: they target `main` directly, and the owner merges them.

---

## 5. Pull Request Checklist

Before requesting review or merging a PR, verify:

1. Branch name and PR title pass the `PR Conventions` check.
2. PR links its one sub-issue with `Closes #N`, or `Refs #N` if a later PR will complete it.
3. Tests cover both happy paths and failure/edge cases, and pass.
4. The PR targets its epic's branch, a fresh subagent has reviewed its diff, and every finding is fixed here or filed as an issue.

5. **Bonsai invariants** (when the change touches a skill, a hook, the launcher or the engine):
   - A skill that deletes, discards, removes or rewrites lists what would be lost and waits for an answer first, and no skill pre-approves a destructive command (`AGENTS.md` invariant 1).
   - A change to the guard changes its published list and its tests together, and the guard asks when it cannot tell (invariant 2).
   - Every edit live mode makes to a user's source is in the session record, with the original kept inside the wrap (invariant 3).
   - Every hook has a timeout and exits with success when the engine is missing, slow or broken (invariant 4).
   - The engine pin, its checksums and the plugin's version change in one commit, and no published binary is replaced (invariant 5).
   - Every `SKILL.md`, description, standing rule and hook output is within its size budget, and no budget was raised (invariant 6).
   - No network client crate enters the engine, the launcher requests one address only, and no page Bonsai writes refers to anything remote (invariant 7).
   - The helper server refuses a request with no token, from another host or from another origin, and passes a page's text to the agent as data (invariant 8).
   - No skill restates a convention or a standing rule, and every skill declares its layer, its calls and its documents (invariant 9).

---

## 6. Versioning & Releases

`Bonsai` follows [Semantic Versioning 2.0.0](https://semver.org/):

- `v0.1.0` – `v0.N.0`: Vertical pre-GA phases leading to feature completion, as planned in `docs/ROADMAP.md`.
- `v1.0.0-rc.1`: Feature-complete release candidate for final testing and sign-off.
- `v1.0.0`: General Availability release with the backwards-compatibility guarantees below.

From `v1.0.0`, within each major version:

- **Skill and command names:** `/bonsai <skill>`, the name of every skill and the name of every `style` command keep their names and their meaning.
- **Documents:** every release reads the documents an earlier release wrote into a user's repository, and the default place for them stays `docs/bonsai/`.
- **Settings:** the settings in a user's repository and on their machine keep their names and their meaning.
- **Directions and picks:** a direction keeps its identifier, and every release reads the record of picks an earlier release wrote.
- **The guard's list:** a destructive form is never taken off the published list. Adding one is not a breaking change.
- **Installation:** the install and update commands in the README keep working for the latest release.

A change that breaks any of these waits for the next major version and is marked with `!` in its pull request title.

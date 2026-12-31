# Contributing & DevOps Conventions

Welcome to `Bonsai`! This document establishes the repository workflow, branch naming, commit conventions, and branch protection standards used to take `Bonsai` cleanly to `v1.0.0` and beyond.

---

## 1. Branch Protection

Where GitHub offers rulesets to this repository, three active GitHub Repository Rulesets protect it: the two below cover its branches, and **Protect engine tags** blocks updating and deleting `engine-v*` tags. `SECURITY.md` lists any protection GitHub does not offer it.

**Protect main** covers `main`:

- **Pull Requests required:** Direct pushes to `main` are blocked; every change lands via a PR.
- **Merge methods:** An epic pull request lands on `main` as a merge commit, and a branch that addresses a security advisory as a squash. The owner makes both.
- **Up to date:** A pull request must contain the tip of `main` before it merges.
- **Force pushes & deletions blocked:** `main` cannot be force-pushed or deleted.
- **Required status checks:** `PR Conventions`, `Secret scan`, the CI workflow's `Engine (Linux)`, `Engine (macOS)`, `Plugin` and `Dependencies`, CodeQL's `Analyze (actions)`, `Analyze (javascript-typescript)` and `Analyze (rust)`, which show that each analysis ran, and `CodeQL`, which reports the alerts.
- **Code scanning results required:** a pull request waits until CodeQL has finished, and does not merge with an error or with a security alert rated high or critical. The `CodeQL` check alone is not enough, because it finishes with the first language's result.
- **Conversation resolution:** All PR review threads must be resolved prior to merge.
- **Auto-delete head branches:** Merged PR branches are deleted automatically on GitHub.

**Protect epics** covers `epic/**`:

- **Pull Requests required:** Direct pushes to an epic's branch are blocked. A task pull request is squash-merged, using the PR title as the commit subject; a merge commit is only for bringing `main` into an epic's branch.
- **Force pushes blocked:** An epic's branch cannot be force-pushed. It can be deleted, so that GitHub deletes it once its epic has merged.
- **Required status checks and code scanning results:** The same as `main`. A pull request need not be brought up to date with the epic's branch before it merges, so a merge does not re-run CI on every other open pull request; the next task pull request and the epic pull request test the combined state.
- **Conversation resolution:** All PR review threads must be resolved prior to merge.

**`Engine (macOS)` is skipped for documents.** GitHub has too few Apple silicon machines, so a job can wait a long time for one, and the job is skipped when every file that a pull request into an epic's branch changes is on the list in `scripts/documents-only.sh`. GitHub counts a skipped job as passed, so anything else makes it run: one other file, a comparison that fails, a pull request into `main` and a push to `main`. A document that the engine's tests or the launcher read, such as `docs/guard-list.md`, stays off the list. The skills are on it, because `tests/skills.sh` reads them in the same way on Linux. The checks on Linux always run, because they start at once and take about two minutes.

**After the base of a pull request is changed, close it and open it again.** GitHub does not run CI again for that by itself, and two checks depend on the base: `Engine (macOS)`, and the pin check in `Plugin`, which is stricter on the way to `main`.

To keep GitHub Actions time down, nothing runs on a push to an epic's branch, and the epic pull request is opened only when the epic's sub-issues are done.

That includes CodeQL, so a task pull request has no analysis of its base to be compared with. Its `CodeQL` check needs none: it reports the alerts inside the lines the pull request changes. The epic pull request is analysed too, and its lines are the whole epic's. Analysing each push would add about three minutes of runner time to every merge, only to show earlier what the epic pull request shows.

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

Such a branch is cut from the branch of the epic in progress, and its pull request targets that branch and closes no issue.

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
| `security/` | Security fixes and hardening; a branch that addresses a security advisory is cut from `main` and targets it |
| `release/` | Release preparation branches |

> Automated dependency bots (`dependabot/*`, `renovate/*`) are automatically exempted by CI. An epic's branch, `epic/v<version>`, is not a `<type>` and takes no issue number.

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

> **Enforced automatically:** The `PR Conventions` GitHub Actions workflow validates the branch name, the PR title, where the pull request points, its `area:` labels and its milestone on every pull request.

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
- **Linking PRs:** The task pull request that completes a sub-issue uses `Closes #<number>` in its description; when a sub-issue needs a second pull request, the earlier one uses `Refs #<number>`. GitHub acts on `Closes` only in a pull request that targets the default branch, so a sub-issue is closed by hand when its task pull request merges, which updates its parent's progress. The epic pull request targets `main`, and its `Closes #<number>` closes the epic.
- **Labels and milestone:** Every pull request carries the `area:` labels of its issue, or those that fit when it has none, and its issue's milestone, if the issue has one. The `epic` label is for the parent issue only. The `PR Conventions` check refuses a pull request with no `area:` label, or without the milestone of the issue that a line of its description closes or refers to. A contributor from outside cannot set them, so a maintainer does.

Each sub-issue is sized for one or two focused task pull requests and owns one task branch. No branch carries work for two issues, and each task pull request addresses exactly one sub-issue.

### From a sub-issue to `main`

The session that hands out a task is its parent, and a session that makes a change itself is its own parent.

1. When work on an epic starts, its branch `epic/v<version>` is cut from `main`.
2. A task branch is cut from the epic's branch, and its pull request targets the epic's branch. The session that does the task opens the pull request and does not merge it. CI is watched until it is green: by the task session where it can wait, otherwise by the parent, which sends a failure back to the task session.
3. A fresh subagent reviews the diff of the pull request, and the parent triages each finding:
   - `Fix now` or `Major`: fixed in that pull request.
   - Any other label: filed as an issue, under the epic it belongs to or in the backlog, which holds the issues with no parent and no milestone.
   - A finding the parent judges wrong: dropped, with the reason given.
   - A security advisory, which is a finding that describes a vulnerability: never filed and never written into a comment. The parent raises it with the owner directly, and they triage it together.

   The parent records the findings and what was done with each in one comment on the pull request.
4. Once those fixes are in and CI is green on the last commit, the parent squash-merges the task pull request into the epic's branch and, when it completes the sub-issue, closes the sub-issue by hand.
5. When `main` moves while the epic is open, the parent cuts a branch from the epic's branch, merges `main` into it, and merges its pull request with a merge commit. A squash would leave the epic's branch behind `main`, and `Protect main` would then refuse the epic. Such a pull request needs no review unless the merge had conflicts.
6. When the epic's sub-issues are done and no pull request is open against the epic's branch, the parent opens the epic pull request into `main`, with `Closes #<number>` for the epic.
7. A fresh subagent reviews the settled diff, and the parent triages each finding as in step 3. A fix lands through a task pull request into the epic's branch.
8. The owner reviews the epic pull request and merges it into `main` with a merge commit. Nobody else merges into `main`.

Two kinds of pull request are the exception. They target `main` directly, and the owner merges both:

- **A security advisory.** The branch that addresses it uses the `security/` prefix and is cut from `main`. Its pull request is reviewed and triaged like a task pull request, and the owner squash-merges it. Step 5 then brings the fix into the open epic's branch.
- **Dependabot.** Its pull requests arrive against `main` on their own.

---

## 5. Pull Request Checklist

Before requesting review or merging a PR, verify:

1. Branch name, PR title, `area:` labels and milestone pass the `PR Conventions` check.
2. A task PR links its one sub-issue with `Closes #N`, or `Refs #N` if a later PR will complete it; an epic PR links its epic.
3. Tests cover both happy paths and failure/edge cases, and `make lint`, `make test` and `make build` pass.
4. A task PR targets its epic's branch. A fresh subagent has reviewed the diff, and its findings are triaged.

5. **Bonsai invariants** (when the change touches a skill, a hook, the launcher or the engine):
   - A skill that deletes, discards, removes or rewrites lists what would be lost and waits for an answer first, except for what the `conventions` skill exempts. No skill pre-approves a destructive command (`AGENTS.md` invariant 1).
   - A change to the guard changes its published list and its tests together, and the guard asks when it cannot tell (invariant 2).
   - Every edit live mode makes to a user's source is in the session record, with the original kept inside the wrap (invariant 3).
   - Every hook has a timeout and exits with success when the engine is missing, slow or broken (invariant 4).
   - The engine pin, its checksums and the plugin's version change in one commit, and no published binary is replaced (invariant 5).
   - Every `SKILL.md`, description, standing rule and hook output is within its size budget, and no budget was raised (invariant 6).
   - No network client crate enters the engine, the launcher requests one address only, and no page Bonsai writes refers to anything remote (invariant 7).
   - The helper server refuses a request with no token, from another host or from another origin, and passes a page's text to the agent as data (invariant 8).
   - No skill restates a convention or a standing rule, and every skill declares its layer, its stage, its calls and its documents (invariant 9).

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

### Releasing the engine

`plugin/engine-pin` holds the version the launcher expects on its first line. Below it is one line for each published binary, `<version> <asset> <sha256>`, and the lines of earlier versions stay. The latest version's lines come last: until a user installs the engine an update needs, the launcher runs the last other version in the pin that they have. An engine that must not run any more loses its lines.

The owner pushes the tag and publishes. A published binary is never replaced: a mistake is fixed by releasing the next version.

**The order.** The engine is published first. The commit that moves the pin lands on the epic's branch next, and the epic's merge brings it to `main` last. The `Plugin` check holds this order: on a pull request into `main`, and on `main`, it refuses a version with no checksum lines. Into an epic's branch it lets one pass, because a release branch has no lines until step 5. The first engine, `0.1.0`, was the one exception: it was tagged on `main` after its epic had merged, so its checksums came with a second epic pull request. Whoever installed the plugin between the two has to install it again, as the README says.

**Two settings hold a published engine in place:** the ruleset `Protect engine tags`, and immutable releases.

**The steps.** The checksums exist only after a build, and the pin, the checksums and the plugin's version reach an epic's branch in one commit. So the build is made from the release's own task branch, and the squash merge makes its commits one.

1. After the epic's last task that touches the engine has merged, cut `release/<issue-number>-engine-v<version>` from the epic's branch. Until it has merged, merge nothing else into the epic's branch that touches `engine/`, `Cargo.*` or `rust-toolchain.toml`: such a change would reach `main` without being in the binary.
2. On that branch, raise the version in `Cargo.toml`, `Cargo.lock`, `plugin/.claude-plugin/plugin.json` and the first line of `plugin/engine-pin`, and open the pull request.
3. Once its review is triaged, the fixes are in and CI is green, the three `Build` jobs included, which are not required checks, the owner tags the branch's last commit `engine-v<version>` and pushes the tag. A tag cannot be moved to a commit that builds. **This is the commit that is tagged and built.** On a `security/` branch, `Plugin` is still red at this point, as said below the steps, and the pin step must be the only one in it that failed.
4. The `Release engine` workflow checks the tag against the workspace's version, builds and runs the three binaries, and puts them in a draft release. The owner checks the draft as described below, and publishes it.
5. One more commit on the same branch adds the three checksum lines at the end of the pin, copied from the run's summary, and changes nothing else. The `Plugin` check then downloads each binary and verifies it.
6. Before merging, compare the tag with what the merge will give:

   ```bash
   git fetch origin --tags
   git diff --stat engine-v<version> "$(git merge-tree --write-tree origin/<epic-branch> origin/<release-branch>)"
   ```

   It must show only `plugin/engine-pin`. Any other file reached the epic's branch after step 1. If it is one that step 1 names, do not merge: the published binary does not hold that change, so release the next version instead.
7. The pull request is squash-merged. **That squash commit moves the pin,** with the checksums and the plugin's version. The tagged commit stays reachable through its tag, and is not in the history of `main`.

**A `security/` branch that changes the engine** targets `main` and is its own release branch, so steps 2 to 7 happen on it, with `main` in place of the epic's branch. Its `Plugin` check stays red from step 2 until step 5 adds the checksum lines. That is intended, and it must be green before the owner merges.

**Before publishing,** check that:

- the tag has exactly one run, and it is green: `gh run list --workflow release.yml --branch engine-v<version>`;
- the draft's notes and the run's summary name the commit you meant to tag;
- the draft holds exactly `bonsai-macos-aarch64`, `bonsai-linux-x86_64` and `bonsai-linux-aarch64`;
- `gh release download engine-v<version> --dir <empty folder>`, then `shasum -a 256 <empty folder>/*`, gives the checksums in the run's summary. Go by the summary, which cannot be edited afterwards, and not by the draft's notes, which can.

The workflow refuses to touch a release that exists, and refuses to draft one when the tag no longer names the commit the run was started for. To build a tag again before it is published, delete the draft and re-run the same run. A tag cannot be moved or deleted, so when the tagged commit itself needs a fix, release the next version.

---

## 7. Development Setup

Building needs [rustup](https://rustup.rs/), which fetches the Rust version `rust-toolchain.toml` pins, and `make dev`, `make lint` and `make eval` need Claude Code, the last one 2.1.269 or later. The checks also need these tools:

```sh
brew install cargo-nextest cargo-deny shellcheck biome markdownlint-cli2
```

| Command | What it does |
| :--- | :--- |
| `make dev` | Builds the engine and starts Claude Code with the plugin from the checkout |
| `make fmt` | Formats the Rust and the JavaScript |
| `make lint` | Runs CI's formatting, lint, plugin and dependency checks |
| `make test` | Runs the plugin's shell tests, the engine's tests and the doc tests |
| `make build` | Builds the engine for release |
| `make eval` | Runs the behaviour evals, which spend model usage |
| `make verify-pin` | Downloads every engine binary `plugin/engine-pin` names and verifies its checksum; `make lint` runs it too |

`make dev` sets `BONSAI_ENGINE`, which `.env.example` documents.

CI installs each tool at a version pinned in `.github/workflows/ci.yml`. Dependabot updates the actions and the crates; the tools and the Rust version are raised by hand.

### Behaviour evals

A pull request that changes how a skill behaves reports the result of `make eval`: the summary table it prints goes into the description. No other target and no workflow runs the evals, because each run is a real model call on your own account.

`make eval` builds the engine and runs every case under `evals/` with `claude plugin eval`, three times with the plugin and three times without it. It fails when a case scores below 1.00 with the plugin. A case that passes without the plugin proves nothing, so `W/OUT` must be below 1.00 as well. The report stays on your machine, and the next run replaces it.

A case that passes in 95 of 100 runs still misses one of three now and then. So when a case fails, run it ten times more, alone and with `--runs 10`, and put that result into the description beside the table. A run passes when all its graders do. Count these runs in the report, which calls them perfect: the score in the table is an average over the graders. Fewer than nine passed runs are a fault in the skill or in the case: correct it instead of repeating the run until it is green. A run that loses work is a fault, however rare it is. Ten clean runs do not show that it is gone: most batches of ten miss a loss that comes once in 40 runs.

Every case adds to what `make eval` costs and to the time it takes. The table gives the cost of each case and of the whole run, at list price. While you work on a skill, run only its case: after one `make eval`, copy your change into `target/eval` and add `--case <name>` to the last command of the target. That leaves its report in `target/eval`, and the next `make eval` replaces it.

The command passes three things on to the runner:

- **`--scaffold`** runs the script that makes a case's project, which the case's `case.yaml` names. It runs as you and outside the sandbox. So read the scripts of a branch that is not yours before you run its evals. A scaffold script makes throwaway files in the folder it starts in and nothing else, uses a made-up name and address for git, and never copies anything of yours. It sources `evals/sandbox-git.sh`, which stops it when it is started by hand in a folder that is not empty.
- **`--allow-tools Bash Write Edit`** lets the agent run commands and change files. Its commands run in Claude Code's sandbox: they write only to the folder of that run, cannot read your home folder and have no network. On Linux the sandbox needs `bubblewrap` and `socat`. Without them the runner refuses every run of every case. macOS needs nothing more.
- **`-j 4`** runs four sessions at a time. They share the rate limit of your account.

What else a case has to take into account:

- `evals/` is outside `plugin/`, so no case is in the plugin a user installs. Each case names the plugin with `plugins: ["../../plugin"]`.
- The runner gives a session few of the shell's variables, and `BONSAI_ENGINE` is not one of them. `make eval` therefore runs a copy of the plugin, in `target/eval`, with the engine beside the launcher. The `engine-present` grader fails when the session-start hook fails or says that the engine is not installed.
- On a Mac, `git` does not run in the sandbox by itself. A scaffold script sources `evals/sandbox-git.sh`, which puts one that runs into the temporary home of that run. `git worktree add` still fails in a repository at the top of the workspace, because the sandbox keeps `.git/worktrees` there read-only. A case that needs a worktree makes its repository in a subfolder.
- The runner turns git's hooks off. A grader can read a file under `.git`.
- A case runs on Haiku, unless Haiku is too weak to judge the skill by. It grades what happened, such as the order of the commands and the content of the files, before what the reply says.
- The runner answers no permission prompt, so an eval cannot show the guard's question reaching a user. The guard's answers are held by its own tests.
- A new skill is added to the graders of `lists-the-skills`, which fails until it is. So is a change to the last line of `plugin/standing-rules.md`, which `engine-present` looks for.

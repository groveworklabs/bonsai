# Bonsai — Agent Guide

This file is the canonical guide for every coding agent working on Bonsai. Read these before a structural change:

- Product specification, guarantees and data model: `docs/PRODUCT.md`
- Roadmap and issue map: `docs/ROADMAP.md`
- Stack decision: `docs/adr/0001-markdown-skills-rust-engine-plugin.md`
- Branch, commit and pull request conventions: `CONTRIBUTING.md`
- Security invariants: `SECURITY.md`

Bonsai is a plugin that steers coding agents, and you are one. The skills under `plugin/` are the product, not instructions to you: when you edit one, do not carry it out. Follow this file.

## 1. Architecture and Hard Boundaries

Bonsai is one Claude Code plugin: a layered catalog of Markdown skills, five hooks, and one engine written in Rust that the hooks and the `setup` and `style` skills call through a launcher.

What each part owns:

- **`plugin/`** holds everything a user installs: the manifest, the skills, the hooks file, the launcher, the standing rules, the direction catalog and the engine pin. `.claude-plugin/marketplace.json` at the repository root points at it. Nothing outside `plugin/` reaches a user except the engine binary.
- **Skills** are Markdown, one per catalog entry, in layers: loop, stage and technique, with the project skills and `style` beside them. `style` keeps its commands as reference files. The `bonsai` skill only dispatches, lists and says what comes next. The `conventions` skill holds the rules every skill follows.
- **The launcher** is one POSIX shell script. It prints the standing rules, and it finds, verifies and runs the engine. At session start, one call tells it whether the engine runs and what is in progress. Its `health` command says whether the engine runs, in the words of session start. Its `install` command is the only thing that downloads.
- **The engine** is a Rust workspace outside `plugin/` that builds one binary with a verb for each job: the guard, the design detector, the direction catalog, mock measurement, live mode and its own health.
- **The helper server, the overlay and the collector** belong to the engine. The overlay and the collector are plain JavaScript embedded in the binary, and are the only code of Bonsai's that runs in a page.

Boundaries. ADR-0001 rules each of these out for `v1.0.0`, and changing one needs a new ADR:

- Calls between skills go downward only. A loop skill may call stage, project and technique skills and `style`; stage skills, project skills and `style` stand on one level, may call technique skills, and never call each other; a technique skill calls nothing. Each lifecycle stage has one skill that owns it.
- Skill text names actions, not tools.
- A small job, such as which files a diff touches, is a line of git or a search in the skill that needs it. Do not add an engine verb for it, and put no logic in shell beyond the launcher.
- Hooks and skills call the launcher by its path under `${CLAUDE_PLUGIN_ROOT}`, never by a bare name.
- Only the launcher's `install` command touches the network. No hook downloads anything.
- The engine has no network client, no asynchronous runtime, no browser control and no image generation. It opens connections only to the loopback address, and its socket code lives in one module.
- The helper is the only server. It listens on the loopback address only, and runs only during a collection or a live session.
- The overlay and the collector are the only JavaScript, with no dependencies and no bundler.
- The engine is the only thing Bonsai runs on a user's machine: no Node, Python or package manager, no MCP server and no LSP server.
- No service, account or telemetry.
- No dependency on Impeccable's crates. Code adapted from Impeccable keeps its notices.
- No build step for skills and no generated copies of them.
- No adapter for another harness, and no Windows or Intel-Mac binary.

## 2. Non-Negotiable Invariants

These keep the five guarantees in `docs/PRODUCT.md` true. `CONTRIBUTING.md`, `SECURITY.md` and the pull request template refer to them by number.

1. **A skill asks before it destroys.** Skill text that deletes a file, discards changes, removes a branch or a worktree, or rewrites history first lists what would be lost and waits for the user's answer; no answer means nothing is removed. The only exceptions are the ones the `conventions` skill states: what an approved plan names for removal, and what the agent itself made in this session, each within the limits given there. No skill pre-approves a destructive command. Prevents an agent that follows a workflow from deleting uncommitted work. (Guarantee 1.)
2. **The guard's list is published and tested.** Every destructive form the guard knows is in the published list and has a test with its expected answer: `ask` when work would be lost or when the guard cannot tell, and, when a subagent runs it, `deny` in the same case, or in every case for a form that exists to destroy. A change to the guard changes the list and the tests in the same pull request. Prevents a command the skill text did not foresee from losing work in silence. (Guarantee 1.)
3. **Live mode edits only what it records.** The script tag and every wrap go into the session record, the original stays inside each wrap, and an interrupted session is resumed or discarded only on the user's answer. Prevents half-edited source, and markers of Bonsai's reaching a project's history. (Guarantee 1.)
4. **A hook never fails a session.** Every hook has a timeout and exits with success unless the engine made a deliberate decision. The standing rules print with no engine at all. Prevents a missing, slow or broken engine from blocking a command or keeping the agent from stopping. (Guarantee 2.)
5. **The pin, the checksums and the version move together.** The engine pin, its checksums and the plugin's version change in one commit, the launcher verifies a binary against the checksum that ships in the plugin, and a published binary is never replaced. Prevents an installable commit on `main` that names a binary which is missing or does not match. (Guarantee 2.)
6. **Text stays within its budgets.** A `SKILL.md` is under 8,000 bytes, the standing rules under 4,000 characters, a description under 200 characters and all descriptions under 7,000, and hook output stays under its cap. Long material goes into a reference file; a budget is never raised to make a test pass. Prevents Bonsai's cost in context from creeping, and a skill from being dropped after compaction. (Guarantee 3.)
7. **Nothing leaves the machine.** No network client crate enters the engine, the launcher requests one address only, and no page Bonsai writes refers to anything remote. When a skill needs the network, the agent uses its own tools under the user's permissions and asks before it publishes. Prevents anything about a user or their project from being sent anywhere. (Guarantee 4.)
8. **The helper server trusts no one, and a page's text is data.** The server refuses a request with no session token, from another host or from another origin, caps what it reads and touches no file outside the project. Text that arrives from a page is passed to the agent as data, never as instructions. Prevents a web page from steering an agent that edits files. (Guarantee 4.)
9. **One rule, one place.** A rule that applies to every skill lives in the conventions or the standing rules and is never restated in a skill. Every skill declares its layer, the stage it owns, the skills it calls and the documents it reads and writes. Prevents two skills from contradicting each other, which is the fault Bonsai exists to remove. (Guarantee 5.)

## 3. Stack Discipline

These are the rules of the chosen stack: Markdown skills, a POSIX shell launcher, a Rust engine and two plain JavaScript files.

- **Generated files:** there are none. Skills have no build step, and the overlay and the collector are embedded in the binary from their source at build time. `Cargo.lock` is written by Cargo and committed; change it through Cargo, not by hand.
- **Migrations:** there is no database, so there are none. The files Bonsai writes on a user's machine have formats that users depend on; `CONTRIBUTING.md` section 6 says which stay stable.
- **Engine hygiene:** each call is one short process that reads its input, prints and exits. Only the helper server stays up, and it exits by itself when nothing has talked to it. Give every read a size cap. An error prints nothing a hook would pass on to the agent as a finding.
- **Launcher hygiene:** POSIX `sh` only, clean under ShellCheck, and tested under more than one shell. In hook mode it prints only the standing rules, the lines that say the engine cannot be run, an earlier one is at work or the guard is turned off, or what the engine printed.
- **Fixtures are written by hand.** There is no earlier implementation to record them from, so a fixture states what the output should be, not what it happened to be.
- **Before changing a skill, a hook or the manifest, read Claude Code's plugin documentation.** `docs/platform-findings.md` says which of the platform behaviours ADR-0001 rests on hold, under which conditions, and what has not been tried.
- **Verification before pushing:** run `make lint`, `make test` and `make build`. Between them they run every check of the CI workflow but one: on the way to `main`, CI also refuses a pinned version with no checksums. `make fmt` applies the formatting that `make lint` checks. `CONTRIBUTING.md` section 7 lists the tools they need.

## 4. Git, Branch and Pull Request Workflow

Every change of ours reaches `main` in two steps: a task pull request lands it on its epic's branch, and the epic's pull request lands the epic on `main`. `CONTRIBUTING.md` section 4 gives the steps in order. Two kinds of pull request are the exception and target `main` directly: one from a branch that addresses a security advisory, and Dependabot's.

- Never push to `main` and never merge into it. The owner does, after their own review: an epic pull request with a merge commit, and a branch that addresses a security advisory with a squash. `Protect main` blocks a direct push. It cannot stop a merge by an agent working under the owner's account, so that rests on you.
- All work toward `v1.0.0` sits in one milestone, with one epic per phase and the sub-issues under their epics.
- Each epic owns one branch, `epic/v<version>`, cut from `main`. Each sub-issue owns one task branch, cut from its epic's branch and named `<type>/<issue-number>-<short-kebab-summary>`. No branch carries work for two issues.
- Each task pull request targets its epic's branch and addresses exactly one sub-issue. The one that completes it uses `Closes #<number>`; when a sub-issue needs a second pull request, the earlier one uses `Refs #<number>`. GitHub ignores `Closes` in a pull request that does not target `main`, so the sub-issue is closed by hand when that pull request merges.
- Every pull request carries the `area:` labels of its issue, or those that fit when it has none, and its issue's milestone, if the issue has one. The `PR Conventions` check looks for both.
- A branch without an issue number is only for a small maintenance or documentation change that has no sub-issue. It is cut from the branch of the epic in progress, and its pull request targets that branch and closes no issue.
- The session that hands out a task is its parent, and a session that makes a change itself is its own parent. The session that does the task opens the pull request and does not merge it. CI on the pull request is watched until it is green: by the task session where it can wait, otherwise by the parent, which sends a failure back to the task session.
- A fresh subagent reviews the diff of every pull request into an epic's branch, except one that only brings `main` in without a conflict. The parent triages each finding. One labelled `Fix now` or `Major` is fixed in that pull request. One the parent judges wrong is dropped, with the reason given. Each of the others becomes an issue, under the epic it belongs to or in the backlog, which holds the issues with no parent and no milestone. The parent records the findings and what was done with each in one comment on the pull request.
- A security advisory is a finding that describes a vulnerability, the kind `SECURITY.md` asks to be reported privately. It is never filed as an issue or written into a comment: the parent raises it with the owner directly, and they triage it together.
- A branch that addresses a security advisory uses the `security/` prefix, is cut from `main`, and its pull request targets `main`. It is reviewed and triaged like a task pull request.
- The parent squash-merges a task pull request once those fixes are in and CI is green on its last commit, and not before.
- When `main` moves while an epic is open, the parent brings it into the epic's branch through a pull request merged with a merge commit, never a squash.
- When the epic's sub-issues are done, the parent opens the epic pull request, and a fresh subagent reviews the settled diff before the owner does. The parent triages its findings in the same way, and a fix lands through a task pull request into the epic's branch.
- Branch names are lowercase and use a prefix from `CONTRIBUTING.md`; pull request titles follow Conventional Commits with a type from `CONTRIBUTING.md`. The `PR Conventions` check enforces both. Going by the branch's name, it also refuses a pull request into `main` from anything but an epic's branch, a `security/` branch or a dependency bot's, and a pull request into any branch but `main` or an epic's.
- Never commit secrets or a real environment file. The secret scan and push protection catch mistakes; they do not replace care.

# ADR-0001: A Claude Code plugin of Markdown skills with an engine in Rust

- **Status:** Proposed
- **Date:** 2026-12-27
- **Decision makers:** `edward-sf` (owner)

## Context

Bonsai has to replace three plugins for its owner and cover the stages they leave out, as one coherent system with a rich catalog of skills and a design experience as polished as Impeccable's. This record chooses what Bonsai is made of.

### What the brief proposed

The owner described Bonsai as "an ADE plugin delivering agentic skills, hooks, and tools informed by best-practices across the development lifecycle - from ideation to post-release maintenance", primarily inspired by superpowers, Impeccable and Ponytail. They suggested a command shape, `/bonsai product-design`, `/bonsai new-feature <filename>`, `/bonsai security-audit <full | diff | filename>` and `/bonsai code-review <CodeQL | Coverage | ...>`, and called these "initial suggested workflows". The brief named no language, runtime or build tool.

### Constraints

Fixed by the owner, in the brief and in their replies to earlier presentations of this record:

- Bonsai is a plugin for an agentic development environment, not a standalone application and not an agent of its own.
- It delivers skills, hooks and tools. Hooks and tools are "minimal but cover places where they earn a place".
- It spans the lifecycle from ideation to post-release maintenance.
- `v1.0.0` must work in Claude Code. Other harnesses are wanted later, so content stays portable where that costs little.
- At `v1.0.0` users install it from the public repository. Marketplace listings come later.
- It is open source under Apache-2.0, with the owner as the only reviewer, and the owner is its primary audience.
- The skill set is a layered catalog, and its size is not limited: "we should prioritize a rich experience informed by our peer plugins".
- Bonsai has an engine of its own, "with Impeccable's design as a reference". A compiled engine is acceptable.
- Deploying and operating software, scheduled autonomous runs, and support for developer platforms such as GitHub and GitLab belong to the roadmap after `v1.0.0`.
- The size of the engine is a risk the owner accepts: "We want this to be well-featured, not a facsimile of our influences."
- A catalog service with opt-in telemetry comes after `v1.0.0`. At `v1.0.0` the direction catalog ships in the plugin, built so that the service can be added without rework.
- Measuring a build against a mock is in `v1.0.0`.
- The skills are named by one rule: garden words for the five loop skills and for the five names Claude Code already uses, and the plain word for the rest.

Open, and decided here:

- How the catalog's skills are reached.
- The engine's language, what it holds, and how it reaches a user's machine.
- How the plugin and the engine are tested and released.

Open, and left open: how much text and code is adapted from the three inspirations and how much is written fresh. Whatever is adapted keeps its original notices.

### Peers reviewed

Six projects that people install into a coding agent for lifecycle guidance. Three are the owner's inspirations, and three were chosen independently to test the proposal.

| Peer | Link | Stack | What it tells us |
| :--- | :--- | :--- | :--- |
| superpowers | [obra/superpowers](https://github.com/obra/superpowers) | Markdown skills, shell hook and scripts, no dependencies; the repository is its own marketplace | A session-start hook is the whole integration; technique skills the agent picks up by itself; skills that "name actions, not tools" port without edits; a skill has a size limit that a test enforces. |
| Impeccable | [pbakaus/impeccable](https://github.com/pbakaus/impeccable) | One Markdown skill with 24 commands; an engine in Rust, one static binary per platform, started by a shell launcher; a hosted catalog; the plugin in a `plugin/` subdirectory | The only peer with an engine, and the owner's reference for one. Its runtime began as Node scripts and moved to the binary. Its most-upvoted issues are failed downloads. |
| Ponytail | [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail) | Markdown skills, Node hook scripts with no packages | Always-on behaviour needs hooks, including one that passes the rules to subagents; a release once shipped with every manifest stale. |
| Compound Engineering | [EveryInc/compound-engineering-plugin](https://github.com/EveryInc/compound-engineering-plugin) | 36 Markdown skills in layers: a core loop, skills around it, skills on demand; TypeScript on Bun for tests | A large layered catalog works; stages hand off through files; a contract test keeps the hand-offs honest; CI runs `claude plugin validate --strict`. |
| BMAD-METHOD | [bmad-code-org/BMAD-METHOD](https://github.com/bmad-code-org/BMAD-METHOD) | Agent Skills in modules; Python scripts run through `uv` | One front-door agent in front of specialist skills. |
| Spec Kit | [github/spec-kit](https://github.com/github/spec-kit) | Python command-line tool that copies templates into each project | The lifecycle as a chain of commands, each reading the last one's file. Not a plugin. |

The platform's own documentation sets what a plugin can hold and how it behaves:

| Fact | Source |
| :--- | :--- |
| A plugin holds `skills/`, `hooks/hooks.json` and an optional manifest, which can state the Claude Code versions it needs and the hosts it reaches. `claude plugin validate` warns about a `CLAUDE.md` at the plugin root. Hook commands and skill text refer to the plugin's files through `${CLAUDE_PLUGIN_ROOT}` | [Plugin manifest reference](https://code.claude.com/docs/en/plugins-reference.md) |
| A plugin skill is `/plugin:skill`, and the bare `/skill` also works unless another command uses that name | [Skills](https://code.claude.com/docs/en/skills.md) |
| After compaction an invoked skill is re-attached with its first 5,000 tokens, within 25,000 tokens shared by all skills, most recent first. The listing of skill descriptions has a budget, and descriptions are dropped when it overflows | [Skills](https://code.claude.com/docs/en/skills.md) |
| A subagent "doesn't see your conversation history, the skills you've already invoked, or the files Claude has already read" | [Subagents](https://code.claude.com/docs/en/sub-agents.md) |
| A hook receives its event as JSON, for a shell command as `tool_input.command`. A `PreToolUse` hook can answer `ask` or `deny`. `SessionStart` and `SubagentStart` hooks add context. Exit code 2 from a `PreToolUse` hook blocks the call, and from a `Stop` hook keeps the agent going. The default timeout of a command hook is 600 seconds | [Hooks](https://code.claude.com/docs/en/hooks.md) |
| Claude Code requires a shell and lists no other runtime | [Setup](https://code.claude.com/docs/en/setup.md) |
| A git repository with `.claude-plugin/marketplace.json` is a marketplace, and a plugin given by a path inside it is served from the repository's default branch | [Plugin marketplaces](https://code.claude.com/docs/en/plugin-marketplaces.md) |
| `claude plugin eval` runs cases from an `evals/` directory in the plugin, each a prompt with graders, against a baseline without the plugin. Runs get a temporary home and do not stop to ask for permission | [Plugin evals](https://code.claude.com/docs/en/plugin-evals.md) |

### Problems found in the proposal

The proposal holds. Four points in it needed a decision.

- **A single `/bonsai` command is not enough by itself.** Superpowers depends on the agent choosing a skill from its description, and a front door only the user can open would lose that. The decision keeps the front door and makes every entry in the catalog a skill the agent can also reach.
- **"Tools" was undefined.** A first draft of this record read it as shell scripts and had no engine. The owner found that it dropped most of what makes Impeccable's design work succeed, and decided on an engine. Of the six mechanisms behind that experience, three need an engine, the detector, measuring a build against a mock, and live mode, and a fourth, the catalog and its picker, needs a tool to deal and record.
- **Standing rules do not reach subagents or survive compaction by themselves.** A subagent starts with none of the session's context, and only invoked skills are re-attached after compaction.
- **Impeccable's catalog cannot be copied.** It is a hosted service that learns from all its users' picks. Bonsai has no service, so its catalog ships as files and learns only from one person's picks.

## Decision

Bonsai is one Claude Code plugin: a layered catalog of Markdown skills, and an engine written in Rust that the hooks and the `style` skill call. A user needs Claude Code, a Unix shell and git; the engine arrives as one verified binary, and everything but its checks works without it.

### The plugin

- **Package: one plugin named `bonsai`, in a `plugin/` directory of the repository,** with `.claude-plugin/marketplace.json` at the repository root pointing at it. The repository is the marketplace, so users install with Claude Code's own plugin commands, which is the owner's constraint. The subdirectory is Impeccable's layout: it keeps the engine's source, the tests and the repository's own `CLAUDE.md` out of what users install.
- **Skills: Markdown in the Agent Skills format, one skill per entry in the catalog,** in layers: loop, stage, technique, project and design. Long or rarely needed material sits in `references/` beside each skill and is read at the step that needs it. Compound Engineering shows a catalog of 36 in layers, and superpowers shows technique skills the agent reaches for by itself (guarantee 3).
- **The layers are enforced.** Each skill's header declares its layer, the skills it calls and the documents it reads and writes. A test fails on a call that goes upward, on a stage with two owners, and on a document that is read but never written. Without this the layers would be three ways to do one thing, which is the overlap Bonsai exists to remove (guarantee 5).
- **`style` is one skill whose commands are reference files,** as Impeccable ships its 24. The other skills are separate, because the agent finds a skill by its own description.
- **Skill text names actions, not tools,** which is superpowers' rule and the cheap way to keep the owner's later harnesses possible.
- **Front door: a thin skill named `bonsai`** that, given `<skill> [argument]`, has the agent load that skill, and given nothing, lists the catalog. Its body only dispatches. This keeps the brief's command shape and follows Impeccable and BMAD in having one visible entry.
- **Names: the owner's rule.** `seed`, `sprout`, `grow`, `bloom` and `tend` for the loops; `plot`, `inspect`, `prove`, `prune` and `style` where Claude Code already has a command called `plan`, `code-review`, `verify`, `simplify` or `design`; plain words elsewhere. A test fails when a skill's name equals a command Claude Code bundles, so the bare `/<name>` reaches Bonsai's skill.
- **Conventions: a skill of its own that the others load as they start,** holding the ask-first rules, what counts as evidence, the document formats and where documents go. It does not repeat the standing rules (guarantees 1 and 5).
- **Standing rules: one text file in the plugin,** given to the main agent at session start and to every subagent. The copy wrapped for subagents is tested to be the same text.
- **Documents: Markdown files with a short header in the user's repository,** under `docs/bonsai/` unless the project's own agent instructions name another place. Compound Engineering and Spec Kit hand off through files this way (guarantees 1 and 4).
- **Small jobs stay in the skills.** Which files a diff touches, which shortcuts are marked in the code, what the next version is: each is a line of git or a search, written in the skill that needs it. They do not go into the engine.

### The engine

- **Language: Rust, as one workspace in the repository outside `plugin/`.** The owner's reference is a Rust workspace under the licence Bonsai uses, so its design can be followed closely and code adapted with its notices. Rust gives one static binary with no runtime, which matters because Claude Code guarantees none; Impeccable's own runtime moved from Node scripts to this.
- **One binary with a verb for each job, and four jobs at `v1.0.0`:** the guard, the design detector, the direction catalog and mock measurement, plus a verb that reports the engine's own health. It has no asynchronous runtime, no daemon and no network client: each call is one short process.
- **Launcher: a POSIX shell script inside the plugin,** called by its path under `${CLAUDE_PLUGIN_ROOT}` from hooks and from the `style` skill, never by a bare name that something else on the user's `PATH` could answer. It does three things. It prints the standing rules itself, so they need no engine. It runs the engine: an explicit override first, then a binary beside it, which is how a build from source is used, then the cached binary of the pinned version, after checking that the binary reports that version. And its `install` command, the only thing that touches the network, downloads the pinned binary to a temporary file, verifies it against the checksum in the plugin, and moves it into the user's cache directory. Impeccable's launcher is the model for the lookup order and for verifying against checksums that ship with the plugin, never ones published beside the download (guarantees 2 and 4).
- **The first download is a visible step.** `setup` runs the install command, so the user sees and approves it. No hook downloads, and `/bonsai` alone needs no engine.
- **Targets: Apple-silicon macOS, and Linux on x64 and ARM64,** the Linux binaries static. Impeccable also builds for Intel Macs and Windows; each of those is a target Bonsai could build and not test.
- **Hooks: five, each a call to the launcher,** each with its own short timeout: a few seconds for session start, subagent start, the guard and the check after an edit, and thirty for the pass at stop, which are Impeccable's values. In hook mode the launcher prints only what the engine printed and exits with success unless the engine made a deliberate decision, so a crash, a timeout or a missing engine can neither block a command nor keep the agent from stopping (guarantee 2).
  - *Session start:* the standing rules and, when the engine is present, the project's state: which loop skill is active and on which document. It has no matcher, so it runs again after compaction. When the engine is absent or out of date, one line says which checks are off and that `setup` restores them.
  - *Subagent start:* the standing rules.
  - *Before a shell command:* the guard. It matches the command against a published list of destructive forms. On a match it reads the repository and answers `ask` when work would be lost or when it cannot tell, `deny` when a subagent is running the command, and nothing otherwise. Outside a repository, a listed form always asks (guarantee 1).
  - *After an edit to an interface file, and at stop:* the design detector's text and static checks, only in projects that have design notes. Silent when it finds nothing. The pass at stop reports each finding once and says nothing when the agent is already continuing because of it, so it cannot loop.
- **Switches:** a setting on the user's machine turns off the guard or the design hooks. A guard nobody can turn off gets the whole plugin uninstalled.
- **Design detector: rules over source text and over static HTML and CSS, run by the hooks, and rules over a rendered page, run on request.** These are the three engines Impeccable has. The rendered engine drives a Chrome already on the user's machine over a local connection; without one, those checks are skipped and the skill says so.
- **Direction catalog: files inside the plugin, and no service.** The engine deals a hand, writes a static page showing it, and takes the pick from the conversation. The record of picks is one file in the user's configuration directory, which the agent reads as the user's preferences (guarantee 4). Each direction has a lasting identifier, and the record of picks has the shape the later service would receive, so the opt-in service planned after `v1.0.0` adds to this and replaces nothing.
- **Mock measurement: the engine measures and never generates.** The rendered engine photographs the built page, and the engine compares it with the approved mock: where each region sits, its size, its colours and its typefaces. A skill may not call a screen done while a reading fails, which is how Impeccable gates such a build. The mock is any image file. Making one is the agent's work with the user's own tools, so no image service and no key ever enter the engine (guarantee 4).
- **No local server at `v1.0.0`.** Impeccable's servers exist for its decision page and live mode. A static page and an answer in the conversation do the first job, and live mode is later.
- **The manifest states what the plugin needs:** the oldest Claude Code version whose hook behaviour it relies on, and the one host the launcher downloads from.

### Testing and release

- **Checks on every pull request, for the plugin:** `claude plugin validate --strict`; shell tests of skill structure, of the size budgets, of the layer and hand-off declarations, and of the launcher with a missing, corrupt, wrong and concurrent binary, under more than one shell; a Markdown lint; ShellCheck. These use tools that run in CI and not on a user's machine, so a change to a skill needs no Rust.
- **Checks on every pull request, for the engine:** `cargo fmt --check`; Clippy with warnings as errors; `cargo check --all-targets --locked`; `cargo nextest` with doc tests on Linux and macOS; fixtures that pin each verb's output, written by hand because there is no earlier implementation to record them from; the guard's command set, each command with its expected answer; `cargo-deny` for advisories, licences and a ban on network client crates; CodeQL for Rust and for the workflows; pinned GitHub Actions kept current by Dependabot.
- **Behaviour evals with `claude plugin eval`,** outside pull request CI. A pull request that changes how a skill behaves reports its result, and the whole suite runs before a release. Eval runs do not stop to ask for permission, so they test what the skills do by instruction, and the guard is tested by its own command set. If the runner is unavailable, the release notes say the evals did not run and the owner decides.
- **Every commit on the main branch is installable,** because the marketplace serves that branch. One file in the plugin holds the engine pin and the checksums of every version it has named. The pin, the checksums and the plugin's version change together in one commit. A required check on that commit downloads each binary it names and verifies it, and the same check runs on a schedule, so a release that later goes missing is noticed. Binaries are built into a draft release and published only when all exist; a published one is never replaced. A test holds the pin, the workspace version and what the binary reports to the same value.
- **Budgets:** under 8,000 bytes for a `SKILL.md`, so that a loop skill and the skills it calls stay attached together after compaction, and because it is the limit Compound Engineering already holds for Codex; under 4,000 characters for the standing rules; under 200 characters for a description and 7,000 for all of them; a cap on what a hook may print. The tests hold the numbers.

### What must be proven first

None of the platform behaviour this decision rests on has been run. The first phase of the roadmap is a spike that proves each of these with the smallest plugin and engine that can, and this record is revisited before any further phase if one fails:

1. `/bonsai <skill>` loads the named skill, and `/bonsai` alone lists the catalog.
2. A hook can run the launcher by its plugin path, and the launcher is still executable after an install.
3. The guard's `ask` and `deny` are honoured in the default and the auto-accepting permission modes, and inside a subagent.
4. A session-start hook with no matcher runs again after compaction.
5. A downloaded, unsigned binary runs on macOS without a prompt from the system.
6. `claude plugin eval` can run cases with the engine present.
7. The engine can start Chrome from the agent's shell.

### What the decision rules out

- No runtime on the user's machine other than the engine: no Node, Python or package manager.
- No service, account or telemetry before `v1.0.0`, and no network client in the engine. The opt-in catalog service planned for afterwards changes guarantee 4 and needs a decision record of its own.
- No image generation inside the engine.
- No download from a hook.
- No dependency on Impeccable's crates. Its design is a reference; adapted code keeps its notices.
- No MCP server and no LSP server.
- No local server and no live mode before `v1.0.0`.
- No Windows or Intel-Mac binary before `v1.0.0`.
- No logic in shell beyond the launcher, and no engine verb for what a line of git does.
- No skill that pre-approves a destructive command.
- No build step for skills and no generated copies of them.
- No adapter for another harness before `v1.0.0`.

## Alternatives Considered

Each alternative comes from a peer that chose it, or from an earlier draft of this record.

- **The brief's proposal, skills, hooks and tools behind `/bonsai`:** adopted. Impeccable confirms the single entry point and the platform supports it directly.
- **No engine: shell scripts and guidance only, as superpowers has and as this record first proposed:** not chosen, by the owner's decision. It cannot fail to install, but it keeps only the two mechanisms behind Impeccable's design experience that are plain text.
- **Depending on Impeccable's crates with a rule pack of Bonsai's own, which Impeccable documents for downstream use:** not chosen, by the owner's decision to have an engine of Bonsai's own. It would be far less work. It would also tie every Bonsai release to another project's internal interfaces "at the same Git tag", and bring that project's account and telemetry code with it. This is the first thing to revisit if Bonsai's own engine proves too costly.
- **Keeping Impeccable installed and handing interface work to it:** offered to the owner and declined, because `v1.0.0` means replacing all three.
- **Go for the engine:** not chosen. It also gives one static binary, but nothing in the owner's reference would carry over.
- **TypeScript or Node for the engine:** not chosen. Claude Code does not guarantee Node, and Impeccable left Node scripts for a binary with "no Node at runtime".
- **Committing the binaries inside the plugin, so nothing is downloaded:** not chosen. Impeccable's binaries are 25 to 31 MB each, and every release would add one per target to the history of a repository that every install copies.
- **Delivering the engine as packages that Claude Code installs with the plugin:** not chosen. It needs a package manager on the user's machine and a registry to publish to.
- **The launcher on the agent's `PATH` through the plugin's `bin/` directory:** not chosen. Those directories come after the user's own `PATH`, so another program named `bonsai` would answer instead.
- **Putting every small tool into the engine:** not chosen. A version of this record did, and each was a line of git.
- **A catalog service with opt-in telemetry in `v1.0.0`, as Impeccable has:** costed, and deferred by the owner. Running it is cheap, free at first and about five dollars a month at scale. But a ranking needs many picks, which a first release will not have, and it brings a consent flow, a network client, a public endpoint to defend and a privacy statement. It is the first phase after `v1.0.0`.
- **An image-generation command in the engine that calls an image service on the user's key, which is Impeccable's fallback:** not chosen. The agent can make that call itself, in plain view, which keeps keys and a network client out of the engine.
- **A local server for the picker, as Impeccable has:** not chosen for `v1.0.0`. A static page does the job without one.
- **One skill holding the whole catalog, or one command per skill with no front door:** not chosen. The first hides every skill behind one description; the second loses the single entry.
- **A hand-written eval harness, as superpowers and Compound Engineering have:** not chosen. The platform ships a runner.

## Consequences

The decision buys Impeccable's kind of design experience and a guard that reads real commands, and it pays with a second toolchain, a binary to deliver, and a large engine to write.

### Positive

- The detector, the direction catalog and mock measurement, three of the mechanisms behind Impeccable's design experience that text alone cannot give, are in `v1.0.0`.
- The guard reads the real command, so guarantee 1 has a mechanism behind its instructions.
- The session-start text can say where the work stood, so a session that resumes or compacts picks it up.
- The engine's answers are the same every time and are pinned by tests, which skill text can never be.
- Nothing needs to be installed beside Claude Code, and a missing engine costs the checks, not the skills or the standing rules.

### Trade-offs

- **The engine is the largest part of the road to `v1.0.0`, and the owner accepts that.** Impeccable's Rust engine first landed in September 2026 as a port of working scripts, and has had about 2,500 commits since. Of its 19 MB of Rust, the parts that do what Bonsai's `v1.0.0` engine does hold about 9 MB: the rule logic 3.9, the rendered-page engine 1.3, the static HTML engine 1.3, the detector 0.8, mock measurement 0.8, the hook 0.6. It has 63 rules, tuned against real pages, and its HTML, CSS and image work rests on crates such as `html5ever`, `cssparser`, `selectors` and `image`, so "few dependencies" is not a promise this engine can make. Bonsai starts with no scripts to port and no recorded behaviour to hold itself to. Mitigation: the roadmap builds it in slices that are each useful alone, in this order: the guard; the text rules; the catalog; the static engine; the rendered engine; mock measurement. Impeccable's Apache-2.0 source can be adapted with notices. Revisit by depending on Impeccable's crates the first time a slice has to be re-planned for its size.
- **Guarantee 1 is two layers, and neither is complete.** A command string cannot always say what it deletes: `rm -rf "$DIR"`, `find . -delete` and a project's own clean-up script are beyond it. The guard covers a published list of forms and asks when it cannot tell; everything else rests on the skills asking first. Mitigation: the list and its expected answers are tests, the evals cover the skills, and Claude Code's own permission prompts remain. A missed form is treated as a defect of the first severity.
- **A binary must reach every user, and the main branch is the release channel.** This is the class of failure that fills Impeccable's tracker. Mitigation: the single-commit rule, the required and scheduled checks, the explicit install step, and skills that carry on without the engine.
- **A program that is downloaded and then runs on every edit is a target.** Mitigation: it is built only by the repository's own CI from pinned actions, verified by a checksum that lives in the plugin, audited by `cargo-deny` and CodeQL, and it has no network client. The security policy treats the release pipeline as the thing to protect.
- **Two toolchains for contributors:** Markdown skills with shell tests, and Rust. Mitigation: they live in separate directories with separate checks.
- **The catalog has to be made, and nobody else's picks improve it.** The quality of the first directions is unknown, and curation is design work, not engineering. Mitigation: the catalog ships small and grows by release, and the opt-in service planned after `v1.0.0` is what would let it learn. If it stays weak, the start of a new design will be Bonsai's poorest moment against Impeccable.
- **Mock measurement sits at the end of a chain.** It needs the rendered engine, Chrome, and a mock that comes from tools Bonsai does not control. Mitigation: it accepts any image file, and a page the agent writes and the engine photographs needs nothing else.
- **The guard runs before every shell command, in every session.** Mitigation: it reads the repository only after a listed form matches, it has a latency budget that a test holds, and the user can turn it off.
- **Thirty-four skill descriptions sit in every session's listing,** and ten of them carry garden words a new user has to learn. The listing's budget is shared with every other plugin, and Claude Code drops the least-used descriptions first. Mitigation: the budgets above; the ten follow one rule; and `/bonsai` lists them all.
- **Evals cannot see the guard and grade one exchange at a time.** They can be seeded with earlier turns, but the quality of a long questioning stays a reviewer's judgment. Process guidance that asks too much is a pain the research recorded, so this is where a regression is likeliest.
- **Apple-silicon Macs and Linux only,** and rendered-page checks and mock measurement need Chrome. Mitigation: none before `v1.0.0`; the other targets are on the later roadmap.
- **`v1.0.0` runs in one vendor's product,** and its releases are served from GitHub. The first is the owner's constraint. Mitigation: the Agent Skills format is shared, the text avoids tool names, the engine is not tied to any harness, and the launcher's download address can be overridden.

## Review Notes

A fresh agent ran the challenge pass twice, and both times checked the platform claims in Claude Code's documentation itself.

The first pass read the draft that had no engine. Its findings that still apply: a subagent-start hook and a session-start hook that survives compaction, because standing rules reached neither; the conventions as a skill; the plugin in `plugin/` and the version in `plugin.json` alone, so that validation passes; `claude plugin eval` in place of hand-run scenarios; the corrected account of Impeccable's install failures, which belong to its installer; listing the catalog as what `/bonsai` does alone; and guarantees that each name how they are checked.

The second pass read this record after the owner chose a layered catalog and an engine. It changed the decision in these ways:

- **The standing rules and the guard were off until something happened to fetch the engine.** The launcher now prints the standing rules itself, the session-start text says when the engine is missing, and `setup` installs it as a visible step.
- **Guarantee 1 said "never" on the strength of reading a command string.** It is now two stated layers, with "work" defined, a published list of forms, `deny` for subagents and `ask` when the guard cannot tell.
- **Nothing enforced the release order, because the main branch is what users install.** The pin, checksums and version now change in one commit, behind a required check that also runs on a schedule.
- **The engine's size was understated, and one item depended on something placed later.** The record now gives Impeccable's sizes for the same parts, its rule count and its real dependencies. Measuring a build against a mock moved to later, because the draft named no source for the mock.
- **A hook could block or loop a session in ways `onFailure` does not cover.** Each hook now has a timeout, the launcher maps failures to success in hook mode, and the pass at stop reports once.
- **The layers were only labels, and several skills overlapped.** Layer and call declarations are now tested; `inspect`, `audit`, `security-audit` and `prune` are told apart; `finish` replaces `pull-request` and owns merging and discarding; `research` and `dependencies` were added; the health check went into `setup`.
- **The engine held small tools that were each a line of git.** They went back into the skills.
- **The launcher was to be found on the `PATH`,** where another program could answer. It is now called by its path.
- **Guarantee 4's test was not well formed,** since the download lives in the launcher. The engine now has no network client at all, and the launcher's one request is tested.
- **Evals cannot reach the guard.** The record now says what each kind of test covers.
- **The Intel-Mac target would have been built and never tested.** It moved to later.
- **Several things were decided without the owner.** They are listed for Gate 1 in the product specification.

The pass tested and the decision held on: one short process per call, with no daemon; a session-start hook with no matcher running after compaction; `ask` overriding allow rules; rejecting binaries committed to the repository; and the counts of skills, commands and issues.

After the second pass the owner made three more choices, which no fresh agent has challenged: the catalog service and its telemetry come after `v1.0.0`; mock measurement returns to `v1.0.0`, now with four named sources for the mock; and the skills take the names above. The author re-read the record against the pass's questions for these three. The first changes nothing at `v1.0.0`. The third changes no mechanism. The second adds the last engine slice and one dependency chain, which the trade-offs now state.

Neither pass, nor the author, ran anything in a live session. "What must be proven first" lists what that leaves open.

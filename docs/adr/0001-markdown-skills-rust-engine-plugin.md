# ADR-0001: A Claude Code plugin of Markdown skills with an engine in Rust

- **Status:** Accepted
- **Date:** 2026-12-28
- **Decision makers:** `edward-sf` (owner)
- **Corrected:** 2026-12-29, after the first phase had run. [Corrections of 2026-12-29](#corrections-of-2026-12-29) lists what changed and why. Again on 2026-12-30, for the layers: [Corrections of 2026-12-30](#corrections-of-2026-12-30).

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
- The engine is written and maintained by Bonsai: "Impeccable's approach is an influence on us, but we should make and maintain our own engine."
- Developer-platform support after `v1.0.0` means first-class support; until then a skill that needs a platform uses whatever tool the project has.
- Full live mode is in `v1.0.0`: the overlay, a helper server on the user's machine, the long poll and the wrapping of source.
- Bonsai sees a rendered page through the agent's own browser. An engine-driven browser is added later only if the first phase shows the agent's tools cannot do the job.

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
| With shell sandboxing on, a command on macOS "can't listen on a port or connect directly to servers on localhost" unless a setting allows it, and on Linux each sandboxed command has its own loopback interface. Hooks are not sandboxed | [Settings reference](https://code.claude.com/docs/en/settings-reference.md), [Sandboxing](https://code.claude.com/docs/en/sandboxing.md) |
| Claude Code's desktop app has a Browser pane in which the agent "takes screenshots, inspects the DOM, clicks elements", and the user can select an element. In the terminal and in VS Code the agent uses the user's Chromium browser through an extension, which can run a script in the page and save a screenshot to disk; neither is documented for the pane | [Desktop application](https://code.claude.com/docs/en/desktop.md), [Use Claude Code with Chrome](https://code.claude.com/docs/en/chrome.md) |
| A git repository with `.claude-plugin/marketplace.json` is a marketplace, and a plugin given by a path inside it is served from the branch the marketplace was added from: the repository's default branch, unless another is named | [Plugin marketplaces](https://code.claude.com/docs/en/plugin-marketplaces.md) |
| `claude plugin eval` runs cases from an `evals/` directory in the plugin, each a prompt with graders, against a baseline without the plugin. Runs get a temporary home and do not stop to ask for permission | [Plugin evals](https://code.claude.com/docs/en/plugin-evals.md) |

### Problems found in the proposal

The proposal holds. Four points in it needed a decision.

- **A single `/bonsai` command is not enough by itself.** Superpowers depends on the agent choosing a skill from its description, and a front door only the user can open would lose that. The decision keeps the front door and makes every entry in the catalog a skill the agent can also reach.
- **"Tools" was undefined.** A first draft of this record read it as shell scripts and had no engine. The owner found that it dropped most of what makes Impeccable's design work succeed, and decided on an engine. Of the six mechanisms behind that experience, three need an engine, the detector, measuring a build against a mock, and live mode, and a fourth, the catalog and its picker, needs a tool to deal and record.
- **Standing rules do not reach subagents or survive compaction by themselves.** A subagent starts with none of the session's context, and only invoked skills are re-attached after compaction.
- **Impeccable's catalog cannot be copied.** It is a hosted service that learns from all its users' picks. Bonsai has no service, so its catalog ships as files and learns only from one person's picks.

## Decision

Bonsai is one Claude Code plugin: a layered catalog of Markdown skills, and an engine written in Rust that the hooks and the `setup` and `style` skills call. A user needs Claude Code, a Unix shell, git, `curl` to install the engine, and `sha256sum` or `shasum` to verify it on every run; the engine arrives as one verified binary, and everything but its checks works without it.

### The plugin

- **Package: one plugin named `bonsai`, in a `plugin/` directory of the repository,** with `.claude-plugin/marketplace.json` at the repository root pointing at it. The repository is the marketplace, so users install with Claude Code's own plugin commands, which is the owner's constraint. The subdirectory is Impeccable's layout: it keeps the engine's source, the tests and the repository's own `CLAUDE.md` out of what users install.
- **Skills: Markdown in the Agent Skills format, one skill per entry in the catalog,** in layers: loop, stage, technique, project and style. Long or rarely needed material sits in `references/` beside each skill and is read at the step that needs it. Compound Engineering shows a catalog of 36 in layers, and superpowers shows technique skills the agent reaches for by itself (guarantee 3).
- **The layers are enforced.** Each skill's header declares its layer, the stage it owns, the skills it calls and the documents it reads and writes. Calls go downward only, to any layer below: loop skills stand above stage skills, project skills and `style`, which stand on one level, and technique skills stand below them all. A test fails on a call that goes upward or stays on its level, on a stage with two owners, and on a document that is read but never written. Without this the layers would be three ways to do one thing, which is the overlap Bonsai exists to remove (guarantee 5).
- **`style` is one skill whose commands are reference files,** as Impeccable ships its 24. The other skills are separate, because the agent finds a skill by its own description.
- **Skill text names actions, not tools,** which is superpowers' rule and the cheap way to keep the owner's later harnesses possible.
- **Front door: a thin skill named `bonsai`** that, given `<skill> [argument]`, has the agent load that skill, and given nothing, says which skill goes on with the project's work and lists the catalog. Its body only dispatches: the look at the project is in a reference file, which a dispatch does not read. This keeps the brief's command shape and follows Impeccable and BMAD in having one visible entry.
- **Names: the owner's rule.** `seed`, `sprout`, `grow`, `bloom` and `tend` for the loops; `plot`, `inspect`, `prove`, `prune` and `style` where Claude Code already has a command called `plan`, `code-review`, `verify`, `simplify` or `design`; plain words elsewhere. A test fails when a skill's name equals a command Claude Code bundles, so the bare `/<name>` reaches Bonsai's skill.
- **Conventions: a skill of its own that the others, except the front door, load as they start,** holding the ask-first rules, what counts as evidence, the document formats and where documents go. It does not repeat the standing rules (guarantees 1 and 5).
- **Standing rules: one text file in the plugin,** given to the main agent at session start and to every subagent but the built-in `web-fetch`, for which Claude Code runs only hooks from managed settings. The copy wrapped for subagents is tested to be the same text.
- **Documents: Markdown files with a short header in the user's repository,** under `docs/bonsai/` unless the project's own agent instructions name another place. Compound Engineering and Spec Kit hand off through files this way (guarantees 1 and 4).
- **Small jobs stay in the skills.** Which files a diff touches, which shortcuts are marked in the code, what the next version is: each is a line of git or a search, written in the skill that needs it. They do not go into the engine.

### The engine

- **Language: Rust, as one workspace in the repository outside `plugin/`.** The owner's reference is a Rust workspace under the licence Bonsai uses, so its design can be followed closely and code adapted with its notices. Rust gives one static binary with no runtime, which matters because Claude Code guarantees none; Impeccable's own runtime moved from Node scripts to this.
- **One binary with a verb for each job, and five jobs at `v1.0.0`:** the guard, the design detector, the direction catalog, mock measurement and live mode, plus a verb that reports the engine's own health and, at session start, what is in progress. It has no asynchronous runtime, and it can open connections only to the machine it runs on. Each call is one short process, except the helper server described below.
- **Launcher: a POSIX shell script inside the plugin,** called by its path under `${CLAUDE_PLUGIN_ROOT}` from hooks and from the `setup` and `style` skills, never by a bare name that something else on the user's `PATH` could answer. It does four things. It prints the standing rules itself, so they need no engine. Its `health` command says whether the engine runs and, if not, what helps, in the words of session start. It runs the engine: an explicit override first, then a binary beside it, which is how a build from source is used, then the cached binary of the pinned version, whose checksum it verifies on every run. When the pinned version is not in the cache, the newest earlier one that is there and still in the pin runs instead, verified in the same way. The first two are the user's own choice and run unverified, but they must report the pinned version before the guard uses them. And its `install` command, the only thing that touches the network, downloads the pinned binary to a temporary file, verifies it against the checksum in the plugin, and moves it into the user's cache directory. Impeccable's launcher is the model for the lookup order and for verifying against checksums that ship with the plugin, never ones published beside the download (guarantees 2 and 4).
- **The first download is a visible step.** `setup` runs the install command, so the user sees and approves it. No hook downloads, and `/bonsai` alone needs no engine.
- **Targets: Apple-silicon macOS, and Linux on x64 and ARM64,** the Linux binaries static. Impeccable also builds for Intel Macs and Windows; each of those is a target Bonsai could build and not test.
- **Hooks: five, each a call to the launcher,** each with its own short timeout: a few seconds for session start, subagent start, the guard and the check after an edit, and thirty for the pass at stop, which are Impeccable's values. In hook mode the launcher prints only the standing rules, the lines that say the engine cannot be run, an earlier one is at work or the guard is turned off, or what the engine printed. Each hook built so far exits with success whatever happened, because the guard's decision is in the line it prints, so a crash, a timeout or a missing engine can neither block a command nor keep the agent from stopping (guarantee 2).
  - *Session start:* the standing rules and, when the engine is present, what is in progress in the checkout: the plans and specs that are not finished, and the loop skill that goes on with each. It has no matcher, so it runs again after compaction. The hook has time for one call of the engine beside the checksum, so the launcher asks `health` with a variable set, and the engine adds what is in progress to the line in which it reports its version. An earlier engine does not know the variable and answers as before, where a verb of its own would make it look broken. The documents may be a stranger's, so the line holds nothing that they say in words. When the engine is absent or out of date, one line says which checks are off, or that an earlier engine is at work. Another names what the user can do: run `setup`, which installs the engine, or see to an engine they put there themselves. With no checksum in the pin to install by, as before the first engine was published, it says that there is none to install.
  - *Subagent start:* the standing rules.
  - *Before a shell command:* the guard. It matches the command against a published list of destructive forms. On a match it reads the repository and answers `ask` when work would be lost or when it cannot tell, and nothing otherwise. To a subagent it answers `deny` where it would ask, and always for a form that exists to destroy. Outside a repository, a listed form always asks, or is refused to a subagent, except a plain switch of branch (guarantee 1).
  - *After an edit to an interface file, and at stop:* the design detector's text and static checks, only in projects that have design notes. Silent when it finds nothing, and silent on a file a live session has wrapped. The pass at stop reports each finding once and says nothing when the agent is already continuing because of it, so it cannot loop.
- **Switches:** options of the plugin, which Claude Code keeps in the user's own settings and hands to the hooks, turn off the guard or the design hooks. With the guard off by its option, its hook runs no engine, and session start says that it is off in place of the lines about a missing engine. A guard nobody can turn off gets the whole plugin uninstalled.
- **Design detector: rules over source text and over static HTML and CSS, run by the hooks, and rules over a snapshot of a rendered page, run on request.** Impeccable's rendered engine injects a script into the page, takes back a snapshot and runs its rules over the snapshot. Bonsai keeps that split and gives the first half to the agent.
- **The engine has no browser.** This is the owner's decision. The page is opened in the browser the harness gives the agent, or by the user, and it hands its own snapshot to the engine: for the length of a collection, the project's entry file carries one script tag that loads a collector from the engine's helper server on this machine, and the collector posts back what it measured. This needs no script-running tool in the browser, which the desktop app's pane is not documented to have, and it carries over to the other harnesses the owner named. A picture of the page is a separate matter: it can come only from the agent's browser tool, and only where that tool saves one to disk, as the desktop app's pane and Claude's extension for Chrome both do.
- **Helper server: one small server for collection and for live mode.** It is built on the standard library's sockets and listens on the loopback address only. Every request must carry a random token made for the session, name a loopback host, and come from no other origin than the user's own app, whose address is recorded when the session starts. A post must name that origin, and a poll must name none, because only the agent polls. Anything else is refused, which is how Impeccable's server guards itself. It caps what it reads, touches no file outside the project, stops by itself when nothing has talked to it for a few minutes, and leaves a lock that says whether one is running. When a plain HTML file has no app to serve it, the server also serves that page and the project's files it needs, because a page opened from disk cannot post back. Their address holds a random key made for the session. It is not the token: such a request carries the key instead, the key gives no access to anything but those files, and a request without it is refused. Text that arrives from a page is data for the agent, never instructions (guarantee 4).
- **Direction catalog: files inside the plugin, and no service.** The engine deals a hand, writes a static page showing it, and takes the pick from the conversation. The record of picks is one file in the user's configuration directory, which the agent reads as the user's preferences (guarantee 4). Each direction has a lasting identifier, and the record of picks has the shape the later service would receive, so the opt-in service planned after `v1.0.0` adds to this and replaces nothing.
- **Mock measurement: the engine measures and never generates.** The built page is measured from its snapshot: where each region sits, its size, its colours and its typefaces, in CSS pixels, at the width the user approved the mock for. The engine compares those readings with the regions of the approved mock and allows a stated tolerance. A pixel comparison is added where the agent's browser can save a picture. The two that were tried save the window only, with fewer pixels than the screen at the one density tried, which was 2, and the desktop app's pane also changes colours and scales by a number that is not whole, so a picture never replaces the snapshot's readings. A skill may not call a screen done while a reading fails, which is how Impeccable gates such a build. The mock is any image file. Making one is the agent's work with the user's own tools, so no image service and no key ever enter the engine (guarantee 4).
- **Live mode: the helper server, an overlay and a long poll,** following Impeccable's design. The same script tag loads an overlay into the user's page. The agent waits on events from it with a long poll, run as a background command, and each event it receives says what to do next, so the procedure survives compaction. On a request for variants, the engine wraps the chosen element in the source, keeping the original inside the wrap, and the agent writes three variants in one edit, which the project's own reload shows; for a static file, which the helper server serves, the overlay reloads the page. On accept, the engine removes the wrapper and the rejected variants by their markers.
- **Live mode's edits are recorded and never undone silently.** The script tag and every wrap go into a session record. A session that was interrupted is reported at the next session start, and is resumed or discarded only on the user's answer. While a session is open the guard asks before a commit, and the design hooks leave wrapped files alone until the accept. Any change to a project's content-security policy is asked for first (guarantee 1).
- **What live mode wraps at `v1.0.0`: HTML, and JSX or TSX.** Vue, Svelte and Astro files need parsers of their own and follow later. When an element cannot be found in the source, or the file is generated, live mode says so and the agent edits by hand outside it, as Impeccable's does.
- **The overlay and the collector are plain JavaScript with no dependencies, embedded in the binary.** They are the only code of Bonsai's that runs in a page. There is no bundler and no package to install.
- **The direction picker stays a static page.** It needs no server, so it works when no live session is open.
- **The manifest states what the plugin needs:** the oldest Claude Code version whose hook behaviour it relies on, and the two hosts a download reaches: `github.com`, the launcher's one address, and GitHub's storage, to which it redirects.

### Testing and release

- **Checks on every pull request, for the plugin:** `claude plugin validate --strict`; shell tests of skill structure, of the size budgets, of the layer and hand-off declarations, and of the launcher with a missing, corrupt, wrong and concurrent binary, under more than one shell; a Markdown lint; ShellCheck. These use tools that run in CI and not on a user's machine, so a change to a skill needs no Rust.
- **Checks on every pull request, for the engine:** `cargo fmt --check`; Clippy with warnings as errors; `cargo check --all-targets --locked`; `cargo nextest` with doc tests on Linux and macOS; fixtures that pin each verb's output, written by hand because there is no earlier implementation to record them from; the guard's command set, each command with its expected answer; `cargo-deny` for advisories, licences and a ban on network client crates; CodeQL for Rust, for JavaScript and for the workflows; pinned GitHub Actions kept current by Dependabot. A lint rule keeps socket code in one module, and a test holds that module to the loopback address. For the helper server: no token is refused, a foreign host or origin is refused, and it exits when its poller is gone. For the overlay and collector: Biome for formatting and linting, and end-to-end tests of a collection and of a live session against fixture projects in a headless browser, which run in CI and not on a user's machine; they check that no marker or tag of Bonsai's remains afterwards and that nothing outside a wrapped region changed.
- **Behaviour evals with `claude plugin eval`,** outside pull request CI. A pull request that changes how a skill behaves reports its result, and the whole suite runs before a release. Eval runs do not stop to ask for permission, so they test what the skills do by instruction, and the guard is tested by its own command set. If the runner is unavailable, the release notes say the evals did not run and the owner decides.
- **Every commit on the main branch is installable,** because the marketplace serves that branch. It serves the branch's tip, so this holds for each merge into `main` and not for the commits inside a merge. One file in the plugin holds the engine pin and the checksums of every version it has named. The pin, the checksums and the plugin's version change together in one commit. The first engine was the one exception: the pin named it on `main` before it was published, and its checksums followed. A required check on that commit downloads each binary it names and verifies it, and the same check runs on a schedule, so a release that later goes missing is noticed. Binaries are built into a draft release and published only when all exist; a published one is never replaced. A test holds the pin, the workspace version and what the binary reports to the same value.
- **Budgets:** under 8,000 bytes for a `SKILL.md`, so that a loop skill and the skills it calls stay attached together after compaction, and because it is the limit Compound Engineering already holds for Codex; under 4,000 characters for the standing rules; under 200 characters for a description and 7,000 for all of them; a cap on what a hook may print. The tests hold the numbers.

### What must be proven first

None of the platform behaviour this decision rests on had been run when this record was accepted. The first phase of the roadmap is a spike that tries each of these with the smallest plugin and engine that can, and this record is revisited before any further phase if one fails. All ten have been run, on macOS only, and none failed. The sixth, seventh and eighth hold only under a condition, and the eighth has still to be run on Linux. [Platform findings](../platform-findings.md) says how each was run, on which versions, under which conditions and what was not tried:

1. `/bonsai <skill>` loads the named skill, and `/bonsai` alone lists the catalog.
2. A hook can run the launcher by its plugin path, and the launcher is still executable after an install.
3. The guard's `ask` and `deny` are honoured in the default and the auto-accepting permission modes, and inside a subagent.
4. A session-start hook with no matcher runs again after compaction.
5. A downloaded, unsigned binary runs on macOS without a prompt from the system.
6. `claude plugin eval` can run cases with the engine present.
7. A page served by the user's dev server can load a script from the helper server and post back to it, in the desktop app's Browser pane and in the user's own browser, under their content-security and local-network rules.
8. The helper server can listen, and a command can reach it, with shell sandboxing on, on macOS and on Linux.
9. A long poll can be held for minutes and its event reaches the agent, as a background command or through the harness's monitoring tool.
10. Which of the two browsers can save a picture of the page to disk, of what area, and at what size and pixel density.

### What the decision rules out

- No runtime on the user's machine other than the engine: no Node, Python or package manager.
- No service, account or telemetry before `v1.0.0`, and no network client in the engine. The opt-in catalog service planned for afterwards changes guarantee 4 and needs a decision record of its own.
- No image generation inside the engine.
- No download from a hook.
- No dependency on Impeccable's crates. Its design is a reference; adapted code keeps its notices.
- No MCP server and no LSP server.
- No server other than the helper, which listens on the loopback address only, runs only during a collection or a live session, and never accepts a request without the session's token, or, for a file of a plain HTML page, the session's key.
- No browser control inside the engine, unless the first phase shows a page cannot hand over what the engine needs.
- No JavaScript other than the overlay and the collector, and no dependencies in either.
- No edit to a user's source that is not in the session record.
- No live mode on a deployed site.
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
- **The engine driving a Chromium browser itself, as Impeccable does and as an earlier version of this record proposed:** deferred, by the owner's decision. It is repeatable and works in a bare terminal, but it needs such a browser installed and puts a browser-control client into the engine, when every harness the owner cares about already gives the agent a browser. It returns if the first phase shows the agent's tools cannot collect a snapshot.
- **A variants command in skill text only, with full live mode later:** offered to the owner and declined in favour of full live mode at `v1.0.0`.
- **A local server for the direction picker, as Impeccable has:** not chosen. A static page does that job, and works when no live session is open.
- **One skill holding the whole catalog, or one command per skill with no front door:** not chosen. The first hides every skill behind one description; the second loses the single entry.
- **A hand-written eval harness, as superpowers and Compound Engineering have:** not chosen. The platform ships a runner.

## Consequences

The decision buys Impeccable's kind of design experience and a guard that reads real commands, and it pays with a second toolchain, a binary to deliver, and a large engine to write.

### Positive

- All four of the mechanisms behind Impeccable's design experience that text alone cannot give are in `v1.0.0`: the detector, the direction catalog, mock measurement and live mode.
- The engine needs no browser of its own. The page loads the script and posts back by itself, in the desktop app's pane and in Chrome; Safari and Firefox were not tried.
- The guard reads the real command, so guarantee 1 has a mechanism behind its instructions.
- The session-start text can say where the work stood, so a session that resumes or compacts picks it up.
- The engine's answers are the same every time and are pinned by tests, which skill text can never be.
- Beside Claude Code a user needs only the common tools named above, with no language runtime and no package manager, and a missing engine costs the checks, not the skills or the standing rules.

### Trade-offs

- **The engine is the largest part of the road to `v1.0.0`, and the owner accepts that.** Impeccable's Rust engine first landed in September 2026 as a port of working scripts, and has had about 2,500 commits since. Of its 19 MB of Rust, the parts that do what Bonsai's `v1.0.0` engine does hold about 10 MB: the rule logic 3.9, live mode 1.5 with a server of 0.1, the static HTML engine 1.3, the detector 0.8, mock measurement 0.8, the hook 0.6, and that part of its 1.3 MB rendered-page engine which judges a snapshot and does not drive a browser. It has 63 rules, tuned against real pages, and its HTML, CSS and image work rests on crates such as `html5ever`, `cssparser`, `selectors` and `image`, so "few dependencies" is not a promise this engine can make. Beside the Rust, its script that runs in the page is about 14,000 lines. Bonsai starts with no scripts to port and no recorded behaviour to hold itself to. Mitigation: the roadmap builds it in slices that are each useful alone, in this order: the guard; the text rules; the catalog; the static engine; the snapshot rules; mock measurement; live mode. Impeccable's Apache-2.0 source can be adapted with notices. Revisit by depending on Impeccable's crates the first time a slice has to be re-planned for its size.
- **Guarantee 1 is two layers, and neither is complete.** A command string cannot always say what it deletes: `rm -rf "$DIR"`, `find . -delete` and a project's own clean-up script are beyond it. The guard covers a published list of forms and asks when it cannot tell; everything else rests on the skills asking first. Mitigation: the list and its expected answers are tests, the evals cover the skills, and Claude Code's own permission prompts remain. A listed form that the guard misses is treated as a defect of the first severity.
- **A binary must reach every user, and the main branch is the release channel.** This is the class of failure that fills Impeccable's tracker. Mitigation: the single-commit rule, the required and scheduled checks, the explicit install step, and skills that carry on without the engine.
- **A program that is downloaded and then runs on every edit is a target.** Mitigation: it is built only by the repository's own CI from pinned actions, verified by a checksum that lives in the plugin, audited by `cargo-deny` and CodeQL, and it has no network client. The security policy treats the release pipeline as the thing to protect.
- **Three kinds of code for contributors:** Markdown skills with shell tests, Rust, and JavaScript for the overlay and collector, which in Impeccable is a large script and not a small one. Mitigation: they live in separate directories with separate checks, and the JavaScript has no dependencies and no build.
- **The catalog has to be made, and nobody else's picks improve it.** The quality of the first directions is unknown, and curation is design work, not engineering. Mitigation: the catalog ships small and grows by release, and the opt-in service planned after `v1.0.0` is what would let it learn. If it stays weak, the start of a new design will be Bonsai's poorest moment against Impeccable.
- **What Bonsai sees of a page depends on the browser it is opened in.** The window's size and pixel density can differ between the desktop app's pane and the user's own browser, and the pictures the two save differ in scale and in colour. Mitigation: the snapshot records the width and density it was taken at and the engine works in CSS pixels with a tolerance; measuring needs no picture; the first phase tried both browsers. Revisit with an engine-driven browser if readings prove unrepeatable or a picture turns out to be needed.
- **Shell sandboxing can stop live mode.** On macOS a sandboxed command cannot listen or connect locally unless the user's settings allow it, with `sandbox.network.allowLocalBinding`. On Linux, by the documentation, that setting has no effect, and the way is to name the commands in `sandbox.excludedCommands`, which has not been tried. Mitigation: `style live` checks from a second command that the server answers, and when it does not, says so plainly and names the setting. What works on Linux is still to be established.
- **Live mode is the part most able to leave a user's source half-edited, and the hardest to make reliable.** It keeps a poll waiting for minutes, edits source while a dev server watches it, and depends on how the harness runs background commands. Impeccable's reference for it has sections for recovery, fallback and resuming. Mitigation: recorded wraps, clean-up of an interrupted session before anything else, `commit` refusing while a wrap is open, end-to-end tests against fixture projects, and live mode as the last slice, after everything it builds on is proven.
- **A server runs on the user's machine, and a script of Bonsai's runs in their page.** Any page open in any browser on that machine can try to reach a local server, and what it sent would reach an agent that can edit files. Mitigation: the token, the host and origin checks, the idle exit, never on a deployed site, page text treated as data, and the security policy names the helper server and the overlay as things a report can be about.
- **Mock measurement sits at the end of a chain.** It needs the snapshot rules, a picture from the agent's browser, and a mock that comes from tools Bonsai does not control. Mitigation: it accepts any image file, and a page the agent writes and photographs needs nothing else, though a photograph taken in the desktop app's pane does not keep the page's colours.
- **The guard runs before every shell command, in every session.** Mitigation: it reads the repository only after a listed form matches, and it stops waiting for git before the launcher's two seconds are up, which is checked when the engine is compiled. A test holds a budget in time: 100 ms for a command that is not listed and 500 ms for one that is. An option of the plugin turns it off.
- **Thirty-three skill descriptions sit in every session's listing,** and ten of them carry garden words a new user has to learn. The listing's budget is shared with every other plugin, and Claude Code drops the least-used descriptions first. Mitigation: the budgets above; the ten follow one rule; and `/bonsai` lists them all.
- **Evals cannot show the guard's question reaching a user, and grade one exchange at a time.** With Bash allowed, an eval's trace can show the guard refusing a command, by the review of #80. They can be seeded with earlier turns, but the quality of a long questioning stays a reviewer's judgment. The owner wants thorough questioning and detailed plans at `v1.0.0`, so whether a long questioning is good, and not only long, is judged by review and by the owner's own use.
- **Apple-silicon Macs and Linux only,** and a picture of a page needs a browser the agent can use: the desktop app's pane, or a Chromium browser with Claude's extension, which Anthropic offers only on some plans and not under WSL. In a terminal with neither, and in the desktop app's SSH sessions, the agent cannot open or photograph a page, and the user opens it themselves. Mitigation: none before `v1.0.0`; the other targets are on the later roadmap.
- **`v1.0.0` runs in one vendor's product,** and its releases are served from GitHub. The first is the owner's constraint. Mitigation: the Agent Skills format is shared, the text avoids tool names, the engine is not tied to any harness, and an engine built from source can be used in place of the download.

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

The passes tested and the decision held on: a server on the standard library's sockets with no asynchronous runtime, as Impeccable has; a long poll as a background command, which has no time limit in a local session; a session-start hook with no matcher running after compaction; `ask` overriding allow rules; rejecting binaries committed to the repository; and the counts of skills, commands and issues.

After the second pass the owner made three more choices, which no fresh agent has challenged: the catalog service and its telemetry come after `v1.0.0`; mock measurement returns to `v1.0.0`, now with four named sources for the mock; and the skills take the names above. The author re-read the record against the pass's questions for these three. The first changes nothing at `v1.0.0`. The third changes no mechanism. The second adds the last engine slice and one dependency chain, which the trade-offs now state.

The owner then made two further choices: full live mode in `v1.0.0`, and the agent's own browser in place of one the engine drives. A third pass by a fresh agent read only those two. It changed the decision in these ways:

- **The agent's browser tool was to run the collector, which the desktop app's pane is not documented to be able to do.** The page now loads the collector itself, through a script tag and the helper server, so any browser will do. A picture is now optional, and measuring works from the snapshot.
- **The helper server had no authentication.** Any web page open on the machine could have posted to it. It now needs the session's token and checks the host and the origin.
- **How the overlay enters the page was unstated.** It is an edit to the user's source, so it is now named, recorded and removed, and the guard asks before a commit while a session is open.
- **Clean-up after an interruption would itself have destroyed work,** by discarding variants without asking. It now reports, and resumes or discards on the user's answer; the original is kept inside each wrap.
- **Nothing ended the server, and the procedure would not have survived compaction.** The server now exits when idle, and each event carries its next step.
- **The design hooks would have fired on wrapped source.** They now leave it alone until the accept.
- **"The engine contains no network client" was no longer true,** since the poll connects to the helper. The guarantee now says the engine connects only to its own machine, and a lint and a test hold it to that.
- **Shell sandboxing was not considered.** It is now a stated limit and something the first phase must establish.
- **Live mode's cost was understated.** The record now gives the size of Impeccable's in-page script and names what is wrapped at `v1.0.0`.

Neither pass, nor the author, ran anything in a live session. "What must be proven first" lists what that leaves open.

After the record was accepted, the owner took positions on the pains the research had gathered, and two lines above changed to follow them. The catalog has thirty-three skills, because parallel work across several agents moved to after `v1.0.0`. And process guidance that asks many questions, or a plan that specifies a great deal, is not treated as a fault: the owner wants both at `v1.0.0`, with a setting for verbose or concise questioning later. Neither changes what Bonsai is made of.

## Corrections of 2026-12-29

The first phase ran the ten behaviours under "What must be proven first", on macOS only, and none failed, so the decision stands and no new record supersedes it. The sixth, seventh and eighth hold only under a condition, and the eighth has still to be run on Linux. Nothing that was run calls for a browser driven by the engine, though no page has handed over a whole snapshot yet.

[Platform findings](../platform-findings.md) holds the results. These sentences turned out to be untrue or out of date, and were corrected in place:

| What was corrected | Why | From |
| :--- | :--- | :--- |
| "None of the platform behaviour … has been run" | All ten have been | #12 |
| The marketplace serves the default branch | It serves the branch it was added from | #73 |
| The fifth layer is `design`, and every skill loads `conventions` | The layer is `style`, and the front door does not load `conventions` | #73 |
| Every subagent gets the standing rules | The built-in `web-fetch` does not, by the documentation | #74 |
| In hook mode the launcher prints only what the engine printed, and may exit with a failure on a decision | It also prints the standing rules and the lines about the engine, and always exits with success | #74, #77 |
| The session-start line names `setup` | It names the launcher's `install` until `setup` exists, or an engine the user put there, or says that there is none to install | #76 |
| The launcher checks the version of the binary before every run | It checks the cached binary's checksum on every run, and the version of one the user put there | #77, #79 |
| The manifest names one host | GitHub redirects a download to a second one | #76 |
| The download address can be overridden | It is fixed | #76 |
| A user needs only Claude Code, a shell and git | Installing the engine also takes `curl`, and every run of it a tool that computes SHA-256 | #76 |
| The pin and its checksums always change in one commit | The first engine's checksums existed only after its pin was on `main` | #76 |
| Outside a repository the guard always asks | It refuses a subagent there too | #77 |
| A test holds the guard's latency budget | The first engine held only its wait for git. The test of a budget in time came later | #77, #79, #16 |
| The user can turn the guard off | The setting does not exist yet | #16 |
| Evals cannot see the guard | A trace can show it refusing. What cannot be shown is the question reaching a user | #80 |
| Every request to the helper server comes from the user's own app | A script tag and the agent's poll name no origin | #81, #82 |
| Any browser can hand over a snapshot | Only the desktop app's pane and Chrome were tried | #81 |
| A static HTML file needs nothing more than a reload | A page opened from disk has the origin `null`, which the server cannot accept. The owner decided on 2026-12-29 that the helper server serves the page and the project's files it needs, under an address with a random key | #81, #49 |
| What sandboxing takes was left open | macOS takes `sandbox.network.allowLocalBinding`. By the documentation Linux takes something else, which was not tried, and a server there can start and still not be reached | #81 |
| The poll holds the agent | It runs as a background command, which by the documentation has no time limit in a session the user works in. A held poll also tells the server that the agent is there. The Monitor tool gives neither | #82 |
| Only some browsers can save a picture | Both that were tried do, of the window only, with fewer pixels than the screen at density 2 and, in the pane, with other colours | #82 |

The Review Notes above are kept as they were written. Some of their statements are too strong for the same reasons, among them that evals cannot reach the guard, that any browser will do, and that the pin, checksums and version change in one commit.

## Corrections of 2026-12-30

Writing the conventions (#14) showed two gaps. This record said only that no call goes upward, while `docs/PRODUCT.md`, `AGENTS.md` and the first `conventions` skill stated the rest of the rule too narrowly. And nothing in a skill's header said which stage it owns. The owner approved both corrections. Neither changes the decision: calls still go downward only, and each stage still has one owner.

| What was corrected | Why | From |
| :--- | :--- | :--- |
| A loop skill calls stage skills, and a stage skill calls technique skills | A skill may call any layer below its own, not only the next one. `grow` needs `test-first`, `prove` and `diagnose`, and no stage skill stands between them | #14 |
| Nothing says what a project skill or `style` may call | They stand on one level with stage skills: a loop skill may call them, they may call technique skills, and none of the three calls another. A technique skill calls nothing | #14 |
| A header declares a layer, calls and documents, and a test finds a stage with two owners | No such test was possible, because no header named a stage. Each header now names the one its skill owns, or none. A loop skill, a technique skill or `style` may own one as well | #14 |
| Review, Integrate and Maintain are one stage each | Each had three skills, against the rule of one owner. `docs/PRODUCT.md` now splits them into one stage for each skill | #14 |

The setting that turns the guard off, which did not exist on 2026-12-29, is now an option of the plugin (#16).

The guard no longer refuses a subagent every listed form. Forms that are part of daily work, such as `git commit --amend` and `git rebase`, are refused only where the guard would ask, because a subagent that builds a step of a plan needs them (#16).

An update of the plugin no longer turns the guard off until its engine is installed. The newest earlier engine that is installed and still in the pin runs meanwhile, and session start says so (#113).

The line at session start about a missing or earlier engine names `setup` in place of the launcher's `install` command, and the launcher has a `health` command, which `setup` runs (#22).

Session start names the plans and specs in progress by their own headers, and not the loop skill that is active, which nothing records. With the guard turned off, it runs the engine all the same, to name them (#28).

The front door finds what is in progress on every branch with a block of git and `awk` in its reference file, and not with the engine, so that it says what comes next on a machine without one. A test runs that block under each shell (#28).

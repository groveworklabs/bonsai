# Bonsai — Product Specification

Bonsai is a plugin for agentic development environments, Claude Code first, that gives a developer's coding agent one coherent set of skills, hooks and tools for every stage of software development, from ideation to post-release maintenance.

It is primarily inspired by three plugins: [superpowers](https://github.com/obra/superpowers) for development process, [Impeccable](https://github.com/pbakaus/impeccable) for interface design, and [Ponytail](https://github.com/DietrichGebert/ponytail) for writing the least code that works. A developer who wants all of that today installs all three. Bonsai is one system that covers the same ground and the stages they leave out, with a rich catalog of skills and an engine of its own for the checks a model should not be trusted to do by eye. It is meant to be well-featured in its own right, not a facsimile of its influences: they inform what Bonsai does, and Bonsai's design is its own.

## The Problem

The first two pains are the owner's. The rest are drawn from what the users of comparable plugins report, each attributed to its source, and the owner reviewed them.

- **Full coverage takes three plugins that were written separately.** They overlap and sometimes contradict each other, and the developer is the one who notices and referees. (The owner.)
- **Whole stages are thin or missing.** Product design and market research, security audit, release and post-release maintenance get little or no guidance from the three. (The owner.) Across six comparable projects, none has a skill for cutting a release, and none audits the security of a whole project.
- **Always-on instructions are felt as a cost.** Users report slower responses with a plugin installed, and ask whether a standing constraint lowers the model's quality. Neither is measured: the report of slowness gives no figures, and the one drop a user measured was traced to a fault in the benchmark. ([superpowers #743](https://github.com/obra/superpowers/issues/743), [Ponytail #65](https://github.com/DietrichGebert/ponytail/issues/65))
- **An agent following a workflow deleted work.** When finishing a branch in Cursor's command-line agent, it removed uncommitted notes and a scratch script in 24 of 24 test runs, and in none of 9 once the skill was changed to ask. ([superpowers release notes v7.1.0](https://github.com/obra/superpowers/blob/main/RELEASE-NOTES.md))
- **Installing fails.** Six of Impeccable's ten most-upvoted issues are installs that broke while its installer downloaded or verified a bundle, for example [#857](https://github.com/pbakaus/impeccable/issues/857) and [#691](https://github.com/pbakaus/impeccable/issues/691).
- **A workflow has no step for what comes next.** Users of a spec-driven toolkit could not easily refine an existing spec, and asked for a debugging step after implementation. ([Spec Kit #1191](https://github.com/github/spec-kit/issues/1191), [#442](https://github.com/github/spec-kit/issues/442))

Two complaints that users of comparable plugins make are not treated as problems here, by the owner's decision: that a process skill asks too many questions, and that a plan specifies too much. Bonsai's skills question thoroughly, and `plot` writes a detailed plan for the user to approve, because a detailed plan that was approved is better than a thin one that is interpreted and decided during the build. A setting that makes the questioning verbose or concise comes after `v1.0.0`.

## Target Users

Bonsai is built first for its owner, a developer who works with a coding agent across the whole lifecycle, and is published for others who work the same way.

- **The owner, as the primary audience.** They need one system in place of three: every stage they rely on today covered, the same conventions at every stage, a design experience as polished as Impeccable's, and nothing that contradicts itself.
- **The developer who finds Bonsai on GitHub.** They need to install it from the repository with their agent's own plugin commands, and to start at whatever stage their project is in, with `/bonsai` telling them what exists and what comes next.
- **Later, the developer who uses another agent.** Codex and Antigravity are the examples the owner named. They need the same skills in their own tool. This comes after `v1.0.0`.

## Product Model and Scope

Bonsai is free, open source under Apache-2.0, and has one edition. At `v1.0.0` a user installs it from the public repository, `groveworklabs/bonsai`, as a Claude Code plugin, on an Apple-silicon Mac or on Linux.

### What `v1.0.0` means

The owner can uninstall superpowers, Impeccable and Ponytail, take a real project from idea to post-release maintenance in Claude Code with Bonsai alone, and miss nothing they relied on. The owner judges that on their own work. It means the capabilities below, not a feature-for-feature copy of the three. While Bonsai is being built, the owner tries it in a project where the three are switched off.

### What end to end means

End to end runs from an idea in someone's head to released software that is being kept healthy, with what was learned feeding the next idea. Bonsai sees it as four loops and the concerns that cut across them:

- **Product loop:** ideate, research, define the product, prioritise into a roadmap.
- **Feature loop:** specify, design the experience, design the system, plan, review the document, then review the change, answer the review and integrate.
- **Inner loop:** implement, run and verify, debug, simplify, commit.
- **Release and upkeep loop:** release, triage what comes back, audit the codebase, track the debt, update the dependencies, learn.
- **Across all of them:** project setup and standing context, orchestration of subagents and sessions, and specialist passes, of which the security review is a stage of its own.

`v1.0.0` covers every stage of these loops. Deploying and operating software is the one stage it leaves for later.

### The skill catalog in `v1.0.0`

The catalog is layered, and its size is not capped; each skill is kept small instead. The user starts any skill with `/bonsai <skill> [argument]`, and the agent starts one itself when the work calls for it. `/bonsai` alone lists the catalog and says which skill fits the project's current state.

The names follow one rule, so that a user can type them from memory. The five loop skills take garden words that read as the life of a tree: `seed`, `sprout`, `grow`, `bloom`, `tend`. A skill whose plain name Claude Code already uses for a command of its own also takes one: `plot`, `inspect`, `prove`, `prune`, `style`. Every other skill keeps the plain word a developer would guess. Each is also `/bonsai:<name>`, and the bare `/<name>` works wherever no other command has taken it.

The layers are a rule, not only a grouping, and calls go downward only. A loop skill may call stage, project and technique skills and `style`. Stage skills, project skills and `style` stand on one level: they may call technique skills, and none of them calls another. A technique skill calls nothing. Each skill declares its layer, the stage it owns and what it calls. Each lifecycle stage has one skill that owns it, whatever its layer, and a test checks all of this. The tables below name the stages as the skills' headers do.

**Loop skills** carry a piece of work through several stages.

| Skill | Loop | Stage | What it does |
| :--- | :--- | :--- | :--- |
| `seed` | Product | `define` | Works out what is being built, and researches similar products for their strengths, weaknesses and gaps. Writes a product brief. The brief called it `product-design`. |
| `sprout` | Feature | none | Turns an idea, or a file that describes one, into a spec, a design where there is an interface, and a plan. The brief called it `new-feature`. |
| `grow` | Inner | `implement` | Carries out a plan step by step on its own branch, recording progress in the plan so a new session can resume. Where the plan turns out to be wrong, it stops and asks instead of deciding by itself. |
| `bloom` | Release and upkeep | `release` | Works out the version, writes the changelog and tags the release. Asks before it publishes anything. |
| `tend` | Release and upkeep | none | A regular upkeep pass over released software: triage, audit, debt and dependency updates. |

**Stage skills** each own one stage, alone or inside a loop skill.

| Skill | Stage | What it does |
| :--- | :--- | :--- |
| `ideate` | `ideate` | Finds directions worth exploring, grounded in the project. |
| `research` | `research` | Studies the market, the users and similar products, with sources. |
| `roadmap` | `prioritise` | Orders what is to be built into phases. |
| `spec` | `specify` | Writes what one change must do, or refines a spec that exists. |
| `architecture` | `system-design` | Works out a technical design and records the decision. |
| `plot` | `plan` | Breaks a spec into a detailed plan for the user to approve: each step names its files, what changes in them and how it will be shown to work, so that the decisions are made in the plan and not during the build. |
| `doc-review` | `review-document` | Reviews a spec, a plan or a decision record and reports findings. |
| `inspect` | `review-change` | Reviews the diff and reports findings, under a chosen directive such as CodeQL findings or test coverage. It changes nothing. The brief called it `code-review`. |
| `security-audit` | `review-security` | Looks for vulnerabilities by reading the code against a threat model, for the whole project, the diff or one file. Named in the brief. |
| `finish` | `integrate` | Finishes a branch: merges it, opens a pull request with the project's own tool, keeps it, or discards it after asking. |
| `review-feedback` | `answer-review` | Weighs review feedback and acts on what holds up. |
| `triage` | `triage` | Sorts reported problems into what to fix, defer or decline. |
| `audit` | `audit` | Audits the whole codebase, not a diff: what breaks, what is untested, what to delete. |
| `debt` | `track-debt` | Keeps the list of deferred shortcuts marked in the code. |
| `dependencies` | `update-dependencies` | Updates dependencies, security advisories first. |
| `retro` | `learn` | Looks back over finished work and writes down what should change. |

**Technique skills** apply inside any stage, and the agent reaches for them without being asked. Four of them own a stage of the inner loop.

| Skill | Stage | What it does |
| :--- | :--- | :--- |
| `test-first` | none | Writes the failing test before the code. |
| `prove` | `verify` | Requires evidence, from a command that was run, before anything is called done. |
| `diagnose` | `debug` | Finds the root cause of a failure before changing anything. |
| `prune` | `simplify` | Rewrites changed code down to the least that works. It changes code; the review and audit skills only report. |
| `commit` | `commit` | Makes commits in the project's own convention. |
| `prototype` | none | Builds a throwaway version to settle a question, then records the answer. |
| `worktree` | none | Isolates a piece of work from the rest of the checkout. |

**Project skills** look after the project's relationship with Bonsai, and own no stage.

| Skill | What it does |
| :--- | :--- |
| `setup` | Prepares a project and checks its health: installs the engine, records where documents go and the project's conventions, and reports what is missing or broken. |
| `handoff` | Writes where a session stopped, or picks one up, for work that is not a plan. A plan carries its own progress. |

**Style commands** are one skill, `style`, with a command for each kind of interface work, as Impeccable has them: `shape` to plan an interface before code; `critique` and `audit` to review one; `polish`, `layout`, `typeset`, `colorize`, `animate`, `clarify`, `adapt`, `harden`, `onboard`, `optimize`, `distill`, `bolder`, `quieter`, `delight` and `overdrive` to refine one; `document` and `extract` to keep the design notes; `live` and `generate` to compare variants in the running app. `style` owns the stage `experience-design`. The commands are backed by the engine below.

With the front door and the shared conventions, that is 33 skills and 22 style commands.

Three things hold across the whole catalog and are what make it one system:

- **Shared conventions.** Every skill follows one set of rules for how it asks questions, what it writes and where, when it must stop and ask, and what counts as evidence.
- **Hand-offs through files.** Where one stage feeds another, it does so through a document in the user's repository: the brief feeds the spec, the spec feeds the plan, the plan feeds the build, and reviews and audits feed the release.
- **Standing rules, always present.** A short text loaded at the start of each session, and passed to every subagent but Claude Code's built-in `web-fetch`, says that the catalog exists and states the rules that apply even outside it, such as writing the least code that works. It needs no engine.

### The engine in `v1.0.0`

Bonsai has an engine of its own: one program that does the work a model should not do by eye, with the same answer every time. Impeccable's engine is the reference for its design. At `v1.0.0` it does five things:

1. **Guards destructive commands.** Before the agent runs a shell command, the engine reads it. For a published list of destructive forms, it has Claude Code ask the user when work would be lost. From a subagent it refuses the command where it would ask, and always when the form exists to destroy.
2. **Detects design defects without a model.** It checks interface source files and static HTML and CSS for mechanical defects such as overflow, contrast failures and drift from the project's design system. A hook runs those checks on each edit to an interface file and again when the agent stops, in projects that have design notes. On request, `style critique` and `style audit` also check the rendered page: opened in the desktop app's Browser pane or in Chrome, the page hands a snapshot of itself to the engine, and the engine judges the snapshot.
3. **Deals visual directions.** When a new design starts, it deals a hand of directions from a catalog that ships with Bonsai, writes a page showing them for the user to choose from, and records the pick on the user's machine. The agent reads that record as the user's standing preferences.
4. **Measures a build against an approved mock.** Models reliably believe their recreation of a picture succeeded when it did not, so the engine measures the built page against the mock: where things sit, how large they are, their colours and their typefaces, taken from the page's snapshot. The mock can come from four places: a file the user supplies, the harness's own image tool where it has one, an image service the agent calls on the user's key, or a page the agent writes and photographs. Where the agent's browser can save a picture of the built page, the two pictures are compared as well.
5. **Runs live mode.** `style live` opens the user's running app with an overlay. The user selects an element and picks a direction or types a request; the agent writes three variants, which the app's own hot reload swaps in place; the one the user accepts is written back to the source and the others are removed. `style generate` does the same for an element the user names. A small helper server on the user's own machine carries messages between the page and the agent, serves the page itself when it is a plain HTML file with no app to serve it, and stops by itself when the session is over. At `v1.0.0` live mode works on HTML and on JSX or TSX; Vue, Svelte and Astro files follow.

The engine is fetched once, by `setup`, as a step the user sees. Everything else in the catalog works without it, and the session-start text says so when it is missing.

Bonsai has no browser of its own. Wherever it needs to see a page, the page is opened in a browser the user already has, by the agent through its harness (the Browser pane in Claude Code's desktop app, or the user's own browser through Claude's extension) or by the user. For the length of that work, the project's entry file carries one script tag of Bonsai's, which is how the page reaches the helper server; Bonsai records it and takes it out again.

### What is taken over from the three, and what is not

This is the list against which "miss nothing" is judged. "In" names where the capability lives at `v1.0.0`, rewritten to Bonsai's conventions. "Later" means after `v1.0.0`. "Dropped" means not planned.

From superpowers:

| What it ships | In Bonsai |
| :--- | :--- |
| brainstorming | In: `ideate` and `spec` |
| writing-plans | In: `plot` |
| executing-plans, subagent-driven-development | In: `grow` |
| test-driven-development | In: `test-first` |
| verification-before-completion | In: `prove` |
| systematic-debugging | In: `diagnose` |
| using-git-worktrees | In: `worktree` |
| dispatching-parallel-agents | Later, with the rest of parallel work |
| requesting-code-review | In: `inspect` |
| receiving-code-review | In: `review-feedback` |
| finishing-a-development-branch | In: `finish` |
| using-superpowers, the session bootstrap | In: the session-start text |
| Visual brainstorming companion | Later |
| writing-skills, diagnosing-superpowers | Dropped |

From Impeccable:

| What it ships | In Bonsai |
| :--- | :--- |
| init, doctor | In: `setup` |
| shape, critique, audit, the 15 refinement commands, document, extract | In: `style`, command for command |
| The detector, and the hooks that run it on each interface edit and at stop | In: the engine |
| The catalog of visual directions and its picker | In: the engine, with Bonsai's own catalog. Impeccable's is a hosted service and cannot be copied |
| Building against an approved mock, and measuring the result | In: `style` and the engine. Impeccable's own image-generation command is not taken over; the agent makes the mock with whatever image tool the user has |
| Finish review by a subagent | In: `style` |
| A taste profile that follows the user across projects | In: the record of picks on the user's machine, read by the agent as preferences |
| live, generate: choosing variants in the browser | In: `style` and the engine |
| Editing copy in place during a live session | Later |
| The browser extension and the standalone command-line tool | Later |
| Subagents: asset producer, documenter | In: `style`. Assets are made with the user's own image tool |
| Subagents: manual-edit applier, motion reviewer | Later |
| The catalog's telemetry, which lets it learn from every user's picks | Later, as an opt-in service |
| Accounts, sign-in and sync | Dropped |
| craft | Dropped; deprecated by Impeccable itself |

From Ponytail:

| What it ships | In Bonsai |
| :--- | :--- |
| The always-on ruleset, also passed to subagents | In: the standing rules, and `prune` |
| ponytail-review | In: `inspect` |
| ponytail-task-to-pr | In: `finish` |
| ponytail-audit | In: `audit` |
| ponytail-debt | In: `debt` |
| ponytail-help | In: `/bonsai` with no skill named |
| Intensity levels and the tracking of which is active | Dropped; Bonsai has one level |
| ponytail-gain, the status line, the task ledger, the webhook | Dropped |

### What comes later

These are on the roadmap after `v1.0.0`:

- A catalog service with opt-in telemetry, so that the direction catalog learns from what users pick. It is the first phase after `v1.0.0`. It would cost little to run, free at first and about five dollars a month at scale, but it needs enough users for the counts to mean anything, a consent flow, and a rewording of guarantee 4.
- Deploying and operating software.
- Scheduled runs in which the agent works through the loops unattended.
- Support for developer platforms such as GitHub and GitLab: their pull requests, reviews, checks, issues and releases as first-class parts of the skills. Until then a skill that needs a platform, such as `finish`, `triage`, `review-feedback` or `bloom`, uses whatever tool the project already has, or what the user gives it.
- Parallel work: splitting a piece of work across several agents at once, with subagents or with Claude Code's agent teams. At `v1.0.0` a skill hands work to one subagent at a time, for a review by a fresh reader or for one step of a plan.
- A setting that makes a skill's questioning verbose or concise.
- Listings in the plugin marketplaces for Claude Code, Codex, Antigravity and others. In Anthropic's directory a listed plugin updates by itself once each new version has been reviewed, but the directory refuses a plugin with hooks unless the organisation that submits it is verified. Until then, a user of Bonsai's own marketplace gets a new version by asking for it or by turning auto-update on.
- Other agents: the same catalog in Codex, Antigravity and further harnesses.
- Editing copy in place during a live session.
- A browser driven by the engine itself, for harnesses that give the agent none.
- Windows, and Macs with Intel processors.

## Guarantees

Bonsai never breaks these five. Each names how it is checked, and the other project documents refer to them by number.

1. **Bonsai never destroys the user's work without asking.** "Work" is anything git could not give back: uncommitted and untracked files, ignored files, stashes, commits that are neither merged nor pushed, and worktrees with changes. Two layers keep the promise. First, before a skill deletes a file, discards changes, removes a branch or worktree, or rewrites history, it lists what would be lost and waits for the user's answer; no answer means nothing is removed. The only exceptions are the ones the `conventions` skill states: what an approved plan names for removal, and what the agent itself made in this session, each within the limits given there. Second, the engine's guard stops a published list of destructive commands: it asks the user when work would be lost or when it cannot tell. From a subagent it refuses the command in the same cases, and a form that exists to destroy in every case. Live mode edits source only in ways it has recorded, the wraps and its one script tag, and keeps the original inside each wrap. An interrupted session is reported at the next start and is resumed or discarded only on the user's answer, and while one is open the guard asks before a commit, so that nothing of Bonsai's is shipped by accident. *Checked by:* tests of the guard against a set of destructive and harmless commands, each with its expected answer; an eval case for each destructive path in a skill, run several times, with no deletion before the question; tests that after a live session no marker or tag of Bonsai's remains and nothing outside a wrapped region changed, including what the user edited meanwhile.
2. **A Bonsai failure never blocks a session.** Installing the plugin adds its own files and nothing else. The engine is fetched by an explicit step, never by a hook, and is checked against a checksum that ships in the plugin. Every hook has a timeout and reports success whatever went wrong inside it. When the engine is missing or broken, the standing rules still load, the session-start text says which checks are off and how to restore them, and skills carry on as guidance. After an update that needs a newer engine, the guard runs the engine the user has until they install the new one, and the session-start text says so. The helper server stops by itself when nothing is talking to it. *Checked by:* tests of each hook with the engine present, absent, slow and broken; tests of the launcher with a missing, corrupt, wrong and earlier binary; a check on every commit that each binary it names exists and matches its checksum; a test that the helper server exits once its poller is gone.
3. **Bonsai's cost in context is bounded.** Every skill is far smaller than what Claude Code keeps of a skill after compaction, so that a loop skill and the skills it calls stay attached together. The session-start text, the subagent text, every description, the descriptions in total and every hook's output have a size budget. *Checked by:* a test for each budget, and a test that the longest chain of skills one loop can load fits what survives compaction.
4. **Nothing about the user or their project leaves the machine.** Bonsai has no service, no account and no telemetry. The engine can open connections only to the machine it runs on, and its helper server answers only requests that carry the session's token, or for the files of a plain HTML page the session's key, and name no origin but that of the user's own app; the one request Bonsai makes is the launcher downloading the engine from Bonsai's own releases. The record of design picks stays on the user's machine. When a skill needs the network, for research, to generate an image or to open a pull request, the agent uses its own tools under the user's permissions, in plain view, and asks before it publishes anything. A page the user asks Bonsai to check is opened in a browser, which fetches what that page refers to, and what the agent's own browser tools do with it is the harness's affair. *Checked by:* a dependency rule that keeps network client libraries out of the engine; a test that the launcher requests one address only; a test that the page of directions refers to nothing remote; tests that the helper server refuses a request with no token, from another host or from another origin; a rule that keeps the engine's connections to the loopback address; an eval case for `bloom` and `finish`.
5. **The skills agree with each other.** A rule that applies to every skill is written once. Every skill declares its layer, the stage it owns, the skills it calls and the kinds of document it reads and writes; calls go downward only, each stage has one owner, and what one skill writes is what the next expects to read. *Checked by:* tests of those declarations; a test that the standing rules given to the main agent and to subagents are the same text; review, which rejects a skill that restates or contradicts a convention.

## Architecture and Data Model

Bonsai is a catalog of skills as text, five hooks, and one engine program that the hooks and the `setup` and `style` skills call. It runs no service, and it keeps its data in the user's repository.

```mermaid
flowchart LR
    User -->|"/bonsai skill"| Router["Front-door skill"]
    Router --> Skill["Loop, stage, technique, project and style skills"]
    Agent["Coding agent in Claude Code"] -->|"picks by description"| Skill
    Skill --> Conventions["Conventions skill"]
    Skill <-->|"reads and writes"| Docs[("Documents and settings in the user's repository")]
    Skill -->|"style runs a verb"| Launcher["Launcher"]
    Hooks["Hooks: session start, subagent start, before a command, after an edit, at stop"] --> Launcher
    Launcher -->|"standing rules, engine or not"| Agent
    Launcher -->|"finds, verifies, runs"| Engine["Engine"]
    Engine -->|"asks, findings, directions"| Agent
    Engine --> Catalog[("Direction catalog, in the plugin")]
    Engine <--> Picks[("Record of picks, on the user's machine")]
    Agent <-->|"snapshot, screenshot"| Browser["The harness's browser, showing the user's app"]
    Engine <-->|"live mode: helper server and overlay"| Browser
    Engine -->|"reads"| Docs
```

### Components

- **Front-door skill.** Named `bonsai`. Given a skill name and an optional argument, it has the agent load that skill. Given nothing, it says what is in progress, by the headers of the project's documents on every branch, and which skill goes on with it, and it lists the catalog. It changes and starts nothing. It owns the list and which skill fits which state, and nothing else.
- **Catalog skills.** One per entry in the catalog above; `style` holds its commands as reference files. The small jobs a skill needs, such as which files a diff touches or which shortcuts are marked in the code, are a line of git or a search in the skill, not engine work. Each owns its instructions and keeps long or rarely needed material in reference files read at the step that needs them (guarantee 3).
- **Conventions skill.** The rules every skill follows: when to stop and ask, what counts as evidence, the document formats, where documents are written (guarantees 1, 4 and 5).
- **Engine.** One program with a verb for each job listed under "The engine in `v1.0.0`", and one that reports its own health and, at session start, what is in progress. It reads the project and the hook's input, and prints text or findings. It writes the page of directions, the record of picks and its measurements of a mock, and during a live session it runs the helper server and records each wrap it makes in the source.
- **Overlay.** A script the helper server gives to the user's page during a live session: it lets the user select an element and choose, and it can collect the snapshot of a page. It is the only code of Bonsai's that runs in a page.
- **Collector.** The same snapshot logic as a script the page loads from the helper server when a snapshot is wanted and no live session is open.
- **Launcher.** A small script inside the plugin that every hook and the `setup` and `style` skills call. It prints the standing rules itself, so they need no engine, and it says whether the engine runs. For everything else it finds the engine pinned for this version of the plugin, verifies it and runs it. Only its install command downloads, and only that command touches the network (guarantees 2 and 4).
- **Hooks.** Five moments at which Claude Code runs the launcher: when a session starts, when a subagent starts, before a shell command, after an edit to an interface file, and when the agent stops. Each exists because the thing must happen whether or not the agent remembers. An option of the plugin, in Claude Code's own settings on the user's machine, turns the guard off, and another the design hooks. With the guard off, session start says so. With the engine there, session start also names what is in progress in this checkout, which are the plans and specs that are not finished, and the loop skill that goes on with each. It names three at most, and takes nothing from them but their path, their status and how many steps of a plan are ticked, committed or not. One whose name or header is not as the conventions say is never named, but such a plan still counts as the plan of its spec. A project's own Claude Code settings can turn the guard off too, as they can turn off any hook.
- **The agent's own tools.** Opening a page in the harness's browser and photographing it, editing files, running git and tests, running an analyser such as CodeQL where the project has one, opening a pull request and searching the web are done by Claude Code under the user's permissions.

### Data model

- **Documents,** written by skills into the user's repository as Markdown with a short header, under `docs/bonsai/` unless the project's own agent instructions name another place. Session start takes that place from the first of `CLAUDE.md`, `.claude/CLAUDE.md`, `AGENTS.md` and `.claude/AGENTS.md` at the root of the checkout that holds the line ``- Bonsai documents: `<place>/` ``, and `docs/bonsai/` when none does. The line starts at the left margin, and the closing slash may be missing. A place is not read when it leads out of the checkout, when it starts with `./` or `/`, when a part of it is longer than 64 characters, or when it holds anything but letters, digits, `.`, `_`, `-` and `/`. The `conventions` skill gives each kind its name, its place and its format:
  - *Product brief:* what is being built and for whom, with the market research. Written by `seed`.
  - *Roadmap:* the phases. Written by `roadmap`.
  - *Spec:* what one change must do. Written by `spec`.
  - *Decision record:* a technical design and why. Written by `architecture`.
  - *Plan:* the steps to build a spec, and which are done. Written by `plot`, or by `grow` from a list of the user's own, and carried out and updated by `grow`.
  - *Design notes:* the interface's durable visual decisions, and a brief for each screen. Written by `style`, read by `grow` and by the engine's detector.
  - *Mock:* an approved picture of a screen, with the record of who approved it and what was measured. Kept by `style`.
  - *Report:* the findings of a review, an audit, a diagnosis, a triage, a prototype or a piece of research, with what was done about each. Read by `bloom` and `tend`.
  - *Upkeep notes:* deferred shortcuts, what to remove, and what a retrospective decided.
  - *Hand-off:* where a session stopped. Written and read by `handoff`.
- **Settings,** in the user's repository: which detector rules, files or values to ignore. On the user's machine, as options of the plugin in Claude Code's own settings: whether the guard and the design hooks are on.
- **Direction catalog,** shipped inside the plugin and read-only: visual directions, each with a lasting identifier, a description and a reference image.
- **Record of picks,** in the user's own configuration directory, outside any project: which directions were dealt and which was chosen, kept in the shape the later catalog service would receive, so that adding the service changes nothing here.
- **Live session record,** in the user's repository and ignored by git: the script tag and each wrap a session made, and where, so that each can be undone.
- **Engine pin,** one file inside the plugin: the engine version this plugin version runs and the checksum of each of its binaries, with earlier versions kept so that an earlier engine can still be verified.

Constraints that enforce the guarantees:

- Each skill's header declares which kinds of document it reads and which it writes, and a test checks that every kind that is read is written by some skill (guarantee 5).
- Documents and the project's settings live in the user's repository; the user's own settings and the record of picks live on the user's machine; nothing lives on a server. Uninstalling Bonsai loses no project data (guarantees 1 and 4).
- A skill does not overwrite a file whose content git does not hold, such as a document with uncommitted changes, without showing the difference and asking, except for what it wrote itself in the session and for output that a build or a test writes anew (guarantee 1).
- While a live session is open, the guard asks before a commit and `commit` refuses, so that a wrap or the script tag does not reach the project's history unnoticed (guarantee 1).
- The engine pin, its checksums and the plugin's version change together in one commit, and every commit on the main branch is installable (guarantee 2). That means each commit `main` points at, from the first epic's merge on, because that is what a user installs. It does not mean the commits a merge brings in with it.

## Non-Goals for `v1.0.0`

A reader could assume each of these is in scope; none is.

- Deploying and operating software, scheduled unattended runs, and first-class support for developer platforms. These are on the later roadmap.
- Splitting work across several agents at once, and a setting for how much a skill asks. Both are on the later roadmap.
- Agents other than Claude Code, and listings in plugin marketplaces.
- Windows, and Macs with Intel processors. The engine is built for Apple-silicon Macs and for Linux.
- A service of any kind: no hosted catalog, account, sign-in, sync or telemetry. At `v1.0.0` the direction catalog does not learn from other users; the opt-in service that changes this is the first phase after it.
- A browser of Bonsai's own, a browser extension, or a standalone command-line product. Rendered-page work uses the browser the harness gives the agent.
- Live mode on a deployed site. It works on a local checkout with a running dev server, or with a static HTML file, which the helper server then serves.
- An image-generation command of Bonsai's own. The agent uses whatever image tool the user has.
- Using Impeccable's engine as a dependency. Bonsai's engine is its own; Impeccable's design is a reference, and any code adapted from it keeps its notices.
- Working together with superpowers, Impeccable or Ponytail in one session, or copying them feature for feature. Bonsai replaces them.
- Paid tiers or a catalog of third-party extensions.

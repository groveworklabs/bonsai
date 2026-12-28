# Bonsai — Product Specification

Bonsai is a plugin for agentic development environments, Claude Code first, that gives a developer's coding agent one coherent set of skills, hooks and tools for every stage of software development, from ideation to post-release maintenance.

It is primarily inspired by three plugins: [superpowers](https://github.com/obra/superpowers) for development process, [Impeccable](https://github.com/pbakaus/impeccable) for interface design, and [Ponytail](https://github.com/DietrichGebert/ponytail) for writing the least code that works. A developer who wants all of that today installs all three. Bonsai is one system that covers the same ground and the stages they leave out, with a rich catalog of skills and an engine of its own for the checks a model should not be trusted to do by eye.

## The Problem

The first two pains are the owner's. The rest are drawn from what the users of comparable plugins report, each attributed to its source, and are listed here for the owner to confirm at Gate 1.

- **Full coverage takes three plugins that were written separately.** They overlap and sometimes contradict each other, and the developer is the one who notices and referees. (The owner.)
- **Whole stages are thin or missing.** Product design and market research, security audit, release and post-release maintenance get little or no guidance from the three. (The owner.) Across six comparable projects, none has a skill for cutting a release, and none audits the security of a whole project.
- **Plugins get in each other's way.** Another plugin's hook ran first, and Ponytail's own hook was skipped on the first prompt of every session. ([Ponytail #1186](https://github.com/DietrichGebert/ponytail/issues/1186))
- **Process guidance asks too much.** Users call a brainstorming skill's questions "rather annoying", and its maintainers measured it asking why the user wanted a change in 15 of 35 opening replies. Plans over-specify the implementation and leave the agent no judgment. ([superpowers #2530](https://github.com/obra/superpowers/issues/2530), [release notes v7.1.0](https://github.com/obra/superpowers/blob/main/RELEASE-NOTES.md), [#895](https://github.com/obra/superpowers/issues/895))
- **Always-on instructions cost speed, and users worry they cost quality.** ([superpowers #743](https://github.com/obra/superpowers/issues/743), [Ponytail #65](https://github.com/DietrichGebert/ponytail/issues/65))
- **An agent following a workflow deleted work.** When finishing a branch in Cursor's command-line agent, it removed uncommitted notes and a scratch script in 24 of 24 test runs, and in none of 9 once the skill was changed to ask. ([superpowers release notes v7.1.0](https://github.com/obra/superpowers/blob/main/RELEASE-NOTES.md))
- **Installing fails.** Six of Impeccable's ten most-upvoted issues are installs that broke while its installer downloaded or verified a bundle, for example [#857](https://github.com/pbakaus/impeccable/issues/857) and [#691](https://github.com/pbakaus/impeccable/issues/691).
- **A workflow has no step for what comes next.** Users of a spec-driven toolkit could not easily refine an existing spec, and asked for a debugging step after implementation. ([Spec Kit #1191](https://github.com/github/spec-kit/issues/1191), [#442](https://github.com/github/spec-kit/issues/442))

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
- **Feature loop:** specify, design the experience, design the system, plan, then review and integrate.
- **Inner loop:** implement, run and verify, debug, simplify.
- **Release and upkeep loop:** release, triage what comes back, maintain, learn.
- **Across all of them:** project setup and standing context, orchestration of subagents and sessions, and specialist passes such as security.

`v1.0.0` covers every stage of these loops. Deploying and operating software is the one stage it leaves for later.

### The skill catalog in `v1.0.0`

The catalog is layered, and its size is not capped; each skill is kept small instead. The user starts any skill with `/bonsai <skill> [argument]`, and the agent starts one itself when the work calls for it. `/bonsai` alone lists the catalog and says which skill fits the project's current state. The four marked "owner" are named in the brief; the other names are working names.

The layers are a rule, not only a grouping: a loop skill calls stage skills, a stage skill calls technique skills, and nothing calls upward. Each skill declares its layer and what it calls, each lifecycle stage has one skill that owns it, and a test checks both.

**Loop skills** carry a piece of work through several stages.

| Skill | Loop | What it does |
| :--- | :--- | :--- |
| `product-design` (owner) | Product | Works out what is being built, and researches similar products for their strengths, weaknesses and gaps. Writes a product brief. |
| `new-feature` (owner) | Feature | Turns an idea, or a file that describes one, into a spec, a design where there is an interface, and a plan. |
| `build` | Inner | Carries out a plan step by step on its own branch, recording progress in the plan so a new session can resume. |
| `release` | Release and upkeep | Works out the version, writes the changelog and tags the release. Asks before it publishes anything. |
| `maintain` | Release and upkeep | A regular upkeep pass over released software: triage, audit, debt and dependency updates. |

**Stage skills** each own one stage, alone or inside a loop skill.

| Skill | Stage | What it does |
| :--- | :--- | :--- |
| `ideate` | Ideate | Finds directions worth exploring, grounded in the project. |
| `research` | Research | Studies the market, the users and similar products, with sources. |
| `roadmap` | Prioritise | Orders what is to be built into phases. |
| `spec` | Specify | Writes what one change must do, or refines a spec that exists. |
| `architecture` | Design the system | Works out a technical design and records the decision. |
| `plan` | Plan | Breaks a spec into steps, each with how it will be shown to work. |
| `doc-review` | Review | Reviews a spec or a plan and reports findings. |
| `code-review` (owner) | Review | Reviews the diff and reports findings, under a chosen directive such as CodeQL findings or test coverage. It changes nothing. |
| `security-audit` (owner) | Review | Looks for vulnerabilities by reading the code against a threat model, for the whole project, the diff or one file. |
| `commit` | Integrate | Makes commits in the project's own convention. |
| `finish` | Integrate | Finishes a branch: merges it, opens a pull request with the project's own tool, keeps it, or discards it after asking. |
| `review-feedback` | Integrate | Weighs review feedback and acts on what holds up. |
| `triage` | Triage | Sorts reported problems into what to fix, defer or decline. |
| `audit` | Maintain | Audits the whole codebase, not a diff: what breaks, what is untested, what to delete. |
| `debt` | Maintain | Keeps the list of deferred shortcuts marked in the code. |
| `dependencies` | Maintain | Updates dependencies, security advisories first. |
| `retro` | Learn | Looks back over finished work and writes down what should change. |

**Technique skills** apply inside any stage, and the agent reaches for them without being asked.

| Skill | What it does |
| :--- | :--- |
| `test-first` | Writes the failing test before the code. |
| `verify` | Requires evidence, from a command that was run, before anything is called done. |
| `diagnose` | Finds the root cause of a failure before changing anything. |
| `simplify` | Rewrites changed code down to the least that works. It changes code; the review and audit skills only report. |
| `prototype` | Builds a throwaway version to settle a question, then records the answer. |
| `worktree` | Isolates a piece of work from the rest of the checkout. |
| `parallel-agents` | Splits independent work across subagents. |

**Project skills** look after the project's relationship with Bonsai.

| Skill | What it does |
| :--- | :--- |
| `setup` | Prepares a project and checks its health: installs the engine, records where documents go and the project's conventions, and reports what is missing or broken. |
| `handoff` | Writes where a session stopped, or picks one up, for work that is not a plan. A plan carries its own progress. |

**Design commands** are one skill, `design`, with a command for each kind of interface work, as Impeccable has them: `shape` to plan an interface before code; `critique` and `audit` to review one; `polish`, `layout`, `typeset`, `colorize`, `animate`, `clarify`, `adapt`, `harden`, `onboard`, `optimize`, `distill`, `bolder`, `quieter`, `delight` and `overdrive` to refine one; `document` and `extract` to keep the design notes. They are backed by the engine below.

With the front door and the shared conventions, that is 34 skills and 20 design commands.

Three things hold across the whole catalog and are what make it one system:

- **Shared conventions.** Every skill follows one set of rules for how it asks questions, what it writes and where, when it must stop and ask, and what counts as evidence.
- **Hand-offs through files.** Where one stage feeds another, it does so through a document in the user's repository: the brief feeds the spec, the spec feeds the plan, the plan feeds the build, and reviews and audits feed the release.
- **Standing rules, always present.** A short text loaded at the start of each session, and passed to every subagent, says that the catalog exists and states the rules that apply even outside it, such as writing the least code that works. It needs no engine.

Claude Code bundles commands whose names some of these share: `/code-review`, `/simplify`, `/verify`, `/plan` and `/design`. Bonsai's skills live under the `bonsai` prefix and replace none of them, and each such skill's description says how it differs.

### The engine in `v1.0.0`

Bonsai has an engine of its own: one program that does the work a model should not do by eye, with the same answer every time. Impeccable's engine is the reference for its design. At `v1.0.0` it does three things:

1. **Guards destructive commands.** Before the agent runs a shell command, the engine reads it. For a published list of destructive forms, it has Claude Code ask the user when work would be lost, and refuses outright when the command comes from a subagent.
2. **Detects design defects without a model.** It checks interface source files and static HTML and CSS for mechanical defects such as overflow, contrast failures and drift from the project's design system. A hook runs those checks on each edit to an interface file and again when the agent stops, in projects that have design notes. On request, `design critique` and `design audit` also check a rendered page through a Chrome on the user's machine.
3. **Deals visual directions.** When a new design starts, it deals a hand of directions from a catalog that ships with Bonsai, writes a page showing them for the user to choose from, and records the pick on the user's machine. The agent reads that record as the user's standing preferences.

The engine is fetched once, by `setup`, as a step the user sees. Everything else in the catalog works without it, and the session-start text says so when it is missing.

### What is taken over from the three, and what is not

This is the list against which "miss nothing" is judged. "In" names where the capability lives at `v1.0.0`, rewritten to Bonsai's conventions. "Later" means after `v1.0.0`. "Dropped" means not planned.

From superpowers:

| What it ships | In Bonsai |
| :--- | :--- |
| brainstorming | In: `ideate` and `spec` |
| writing-plans | In: `plan` |
| executing-plans, subagent-driven-development | In: `build` |
| test-driven-development | In: `test-first` |
| verification-before-completion | In: `verify` |
| systematic-debugging | In: `diagnose` |
| using-git-worktrees | In: `worktree` |
| dispatching-parallel-agents | In: `parallel-agents` |
| requesting-code-review | In: `code-review` |
| receiving-code-review | In: `review-feedback` |
| finishing-a-development-branch | In: `finish` |
| using-superpowers, the session bootstrap | In: the session-start text |
| Visual brainstorming companion | Later |
| writing-skills, diagnosing-superpowers | Dropped |

From Impeccable:

| What it ships | In Bonsai |
| :--- | :--- |
| init, doctor | In: `setup` |
| shape, critique, audit, the 15 refinement commands, document, extract | In: `design`, command for command |
| The detector, and the hooks that run it on each interface edit and at stop | In: the engine |
| The catalog of visual directions and its picker | In: the engine, with Bonsai's own catalog. Impeccable's is a hosted service and cannot be copied |
| Building against an approved mock, and measuring the result | Later. Impeccable's mocks come from image generation, which Bonsai does not have |
| Finish review by a subagent | In: `design` |
| A taste profile that follows the user across projects | In: the record of picks on the user's machine, read by the agent as preferences |
| live, generate: choosing variants in the browser | Later |
| The browser extension and the standalone command-line tool | Later |
| Subagents: asset producer, documenter, manual-edit applier, motion reviewer | Later, with live mode, except the documenter, which `design document` covers |
| Accounts, sign-in, sync and the catalog's telemetry | Dropped. Bonsai has no service |
| craft | Dropped; deprecated by Impeccable itself |

From Ponytail:

| What it ships | In Bonsai |
| :--- | :--- |
| The always-on ruleset, also passed to subagents | In: the standing rules, and `simplify` |
| ponytail-review | In: `code-review` |
| ponytail-task-to-pr | In: `finish` |
| ponytail-audit | In: `audit` |
| ponytail-debt | In: `debt` |
| ponytail-help | In: `/bonsai` with no skill named |
| Intensity levels and the tracking of which is active | Dropped; Bonsai has one level |
| ponytail-gain, the status line, the task ledger, the webhook | Dropped |

### What comes later

These are on the roadmap after `v1.0.0`:

- Deploying and operating software.
- Scheduled runs in which the agent works through the loops unattended.
- Support for developer platforms such as GitHub and GitLab: their pull requests, reviews, checks, issues and releases as first-class parts of the skills. Until then a skill that needs a platform, such as `finish`, `triage`, `review-feedback` or `release`, uses whatever tool the project already has, or what the user gives it.
- Listings in the plugin marketplaces for Claude Code, Codex, Antigravity and others.
- Other agents: the same catalog in Codex, Antigravity and further harnesses.
- Live mode: choosing and generating design variants in the browser.
- Measuring a build against an approved mock.
- Windows, and Macs with Intel processors.

## Guarantees

Bonsai never breaks these five. Each names how it is checked, and the other project documents refer to them by number.

1. **Bonsai never destroys the user's work without asking.** "Work" is anything git could not give back: uncommitted and untracked files, ignored files, stashes, commits that are neither merged nor pushed, and worktrees with changes. Two layers keep the promise. First, before a skill deletes a file, discards changes, removes a branch or worktree, or rewrites history, it lists what would be lost and waits for the user's answer; no answer means nothing is removed. Second, the engine's guard stops a published list of destructive commands: it asks the user when work would be lost or when it cannot tell, and it refuses when a subagent is the one running the command. *Checked by:* tests of the guard against a set of destructive and harmless commands, each with its expected answer; an eval case for each destructive path in a skill, run several times, with no deletion before the question.
2. **A Bonsai failure never blocks a session.** Installing the plugin adds its own files and nothing else. The engine is fetched by an explicit step, never by a hook, and is checked against a checksum that ships in the plugin. Every hook has a timeout and reports success whatever went wrong inside it. When the engine is missing or broken, the standing rules still load, the session-start text says which checks are off and how to restore them, and skills carry on as guidance. *Checked by:* tests of each hook with the engine present, absent, slow and broken; tests of the launcher with a missing, corrupt and wrong binary; a check on every commit that each binary it names exists and matches its checksum.
3. **Bonsai's cost in context is bounded.** Every skill is far smaller than what Claude Code keeps of a skill after compaction, so that a loop skill and the skills it calls stay attached together. The session-start text, the subagent text, every description, the descriptions in total and every hook's output have a size budget. *Checked by:* a test for each budget, and a test that the longest chain of skills one loop can load fits what survives compaction.
4. **Nothing about the user or their project leaves the machine.** Bonsai has no service, no account and no telemetry. The engine contains no network client; the one request Bonsai makes is the launcher downloading the engine from Bonsai's own releases. The record of design picks stays on the user's machine. When a skill needs the network, for research or to open a pull request, the agent uses its own tools under the user's permissions, in plain view, and asks before it publishes anything. A page the user asks Bonsai to check is loaded in the user's own Chrome, which fetches what that page refers to. *Checked by:* a dependency rule that keeps network client libraries out of the engine; a test that the launcher requests one address only; a test that the page of directions refers to nothing remote; an eval case for `release` and `finish`.
5. **The skills agree with each other.** A rule that applies to every skill is written once. Every skill declares its layer, the skills it calls and the kinds of document it reads and writes; calls go downward only, each stage has one owner, and what one skill writes is what the next expects to read. *Checked by:* tests of those declarations; a test that the standing rules given to the main agent and to subagents are the same text; review, which rejects a skill that restates or contradicts a convention.

## Architecture and Data Model

Bonsai is a catalog of skills as text, five hooks, and one engine program that the hooks and the design skill call. It runs no service, and it keeps its data in the user's repository.

```mermaid
flowchart LR
    User -->|"/bonsai skill"| Router["Front-door skill"]
    Router --> Skill["Loop, stage, technique, project and design skills"]
    Agent["Coding agent in Claude Code"] -->|"picks by description"| Skill
    Skill --> Conventions["Conventions skill"]
    Skill <-->|"reads and writes"| Docs[("Documents and settings in the user's repository")]
    Skill -->|"design runs a verb"| Launcher["Launcher"]
    Hooks["Hooks: session start, subagent start, before a command, after an edit, at stop"] --> Launcher
    Launcher -->|"standing rules, engine or not"| Agent
    Launcher -->|"finds, verifies, runs"| Engine["Engine"]
    Engine -->|"asks, findings, directions"| Agent
    Engine --> Catalog[("Direction catalog, in the plugin")]
    Engine <--> Picks[("Record of picks, on the user's machine")]
    Engine -->|"reads"| Docs
```

### Components

- **Front-door skill.** Named `bonsai`. Given a skill name and an optional argument, it has the agent load that skill. Given nothing, it lists the catalog and says which skill fits the project. It owns the list and nothing else.
- **Catalog skills.** One per entry in the catalog above; `design` holds its commands as reference files. The small jobs a skill needs, such as which files a diff touches or which shortcuts are marked in the code, are a line of git or a search in the skill, not engine work. Each owns its instructions and keeps long or rarely needed material in reference files read at the step that needs them (guarantee 3).
- **Conventions skill.** The rules every skill follows: when to stop and ask, what counts as evidence, the document formats, where documents are written (guarantees 1, 4 and 5).
- **Engine.** One program with a verb for each job listed under "The engine in `v1.0.0`", and one that reports its own health. It reads the project and the hook's input, and prints text or findings. It writes only the page of directions and the record of picks.
- **Launcher.** A small script inside the plugin that every hook and the design skill call. It prints the standing rules itself, so they need no engine. For everything else it finds the engine pinned for this version of the plugin, verifies it and runs it. Only its install command downloads, and only that command touches the network (guarantees 2 and 4).
- **Hooks.** Five moments at which Claude Code runs the launcher: when a session starts, when a subagent starts, before a shell command, after an edit to an interface file, and when the agent stops. Each exists because the thing must happen whether or not the agent remembers. A setting on the user's machine turns the guard or the design hooks off.
- **The agent's own tools.** Editing files, running git and tests, running an analyser such as CodeQL where the project has one, opening a pull request and searching the web are done by Claude Code under the user's permissions.

### Data model

- **Documents,** written by skills into the user's repository as Markdown with a short header, under `docs/bonsai/` unless the project's own agent instructions name another place:
  - *Product brief:* what is being built and for whom, with the market research. Written by `product-design`.
  - *Roadmap:* the phases. Written by `roadmap`.
  - *Spec:* what one change must do. Written by `spec`.
  - *Decision record:* a technical design and why. Written by `architecture`.
  - *Plan:* the steps to build a spec, and which are done. Written by `plan`, carried out and updated by `build`.
  - *Design notes:* the interface's durable visual decisions, and a brief for each screen. Written by `design`, read by `build` and by the engine's detector.
  - *Report:* the findings of a review, an audit, a diagnosis, a triage or a piece of research, with what was done about each. Read by `release` and `maintain`.
  - *Upkeep notes:* deferred shortcuts, what to remove, and what a retrospective decided.
  - *Hand-off:* where a session stopped. Written and read by `handoff`.
- **Settings,** in the user's repository: which detector rules, files or values to ignore. On the user's machine: whether the guard and the design hooks are on.
- **Direction catalog,** shipped inside the plugin and read-only: visual directions, each with a description and a reference image.
- **Record of picks,** in the user's own configuration directory, outside any project: which directions were dealt and which was chosen.
- **Engine pin,** one file inside the plugin: the engine version this plugin version runs and the checksum of each of its binaries, with earlier versions kept.

Constraints that enforce the guarantees:

- Each skill's header declares which kinds of document it reads and which it writes, and a test checks that every kind that is read is written by some skill (guarantee 5).
- Documents and settings live in the user's repository; the record of picks lives on the user's machine; nothing lives on a server. Uninstalling Bonsai loses no project data (guarantees 1 and 4).
- A skill does not overwrite a document that has uncommitted changes without showing the difference and asking (guarantee 1).
- The engine pin, its checksums and the plugin's version change together in one commit, and every commit on the main branch is installable (guarantee 2).

## Non-Goals for `v1.0.0`

A reader could assume each of these is in scope; none is.

- Deploying and operating software, scheduled unattended runs, and first-class support for developer platforms. These are on the later roadmap.
- Agents other than Claude Code, and listings in plugin marketplaces.
- Windows, and Macs with Intel processors. The engine is built for Apple-silicon Macs and for Linux.
- A service of any kind: no hosted catalog, account, sign-in, sync or telemetry. The direction catalog does not learn from other users.
- Live mode in the browser, measuring a build against a mock, a browser extension, or a standalone command-line product.
- Using Impeccable's engine as a dependency. Bonsai's engine is its own; Impeccable's design is a reference, and any code adapted from it keeps its notices.
- Working together with superpowers, Impeccable or Ponytail in one session, or copying them feature for feature. Bonsai replaces them.
- Paid tiers or a catalog of third-party extensions.

## Awaiting the Owner at Gate 1

These points are in this document because the research or the stack led to them, not because the owner said them. Gate 1 confirms or changes each, and this section is then removed.

- The pains in the problem section that are attributed to peers.
- The list of what is taken over, later and dropped. If the owner relies on anything marked later or dropped, it moves.
- **What the engine holds at `v1.0.0`:** the guard, the design detector and the direction catalog. Later: live mode, and measuring a build against a mock.
- **The engine also runs the guard and the hooks.** The owner chose an engine for design depth; using it for the guard as well is this document's step.
- **No service and no telemetry.** Impeccable's telemetry feeds a hosted catalog that learns from all its users. Bonsai's catalog ships with the plugin, starts small and grows by release. How many directions it must hold at `v1.0.0` is not set here; the roadmap proposes a number.
- **The reading of "developer platform support" as later.** Here it means first-class support for each platform. At `v1.0.0`, skills that need a platform use whatever tool the project has.
- **The guard is on by default, for every session,** not only inside a Bonsai skill. It asks only for listed destructive commands, and a setting turns it off.
- **Rendered-page checks need Chrome** on the user's machine.
- **Apple-silicon Macs and Linux only.** Windows and Intel Macs are later.
- **Documents go under `docs/bonsai/`,** and detector settings into a file in the user's repository.
- The working names of every skill the brief did not name, five of which are also names of commands Claude Code bundles.

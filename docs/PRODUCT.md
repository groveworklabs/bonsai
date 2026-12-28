# Bonsai — Product Specification

Bonsai is a plugin for agentic development environments, Claude Code first, that gives a developer's coding agent one coherent set of skills, hooks and tools for every stage of software development, from ideation to post-release maintenance.

It is primarily inspired by three plugins: [superpowers](https://github.com/obra/superpowers) for development process, [Impeccable](https://github.com/pbakaus/impeccable) for interface design, and [Ponytail](https://github.com/DietrichGebert/ponytail) for writing the least code that works. A developer who wants all of that today installs all three. Bonsai is one system that covers the same ground and the stages they leave out.

## The Problem

The first two pains are the owner's. The rest are drawn from what the users of comparable plugins report, each attributed to its source, and are listed here for the owner to confirm at Gate 1.

- **Full coverage takes three plugins that were written separately.** They overlap and sometimes contradict each other, and the developer is the one who notices and referees. (The owner.)
- **Whole stages are thin or missing.** Product design and market research, security audit, release and post-release maintenance get little or no guidance from the three. (The owner.)
- **Plugins get in each other's way.** Another plugin's hook ran first, and Ponytail's own hook was skipped on the first prompt of every session. ([Ponytail #1186](https://github.com/DietrichGebert/ponytail/issues/1186))
- **Process guidance asks too much.** Users call a brainstorming skill's questions "rather annoying", and its maintainers measured it asking why the user wanted a change in 15 of 35 opening replies. Plans over-specify the implementation and leave the agent no judgment. ([superpowers #2530](https://github.com/obra/superpowers/issues/2530), [release notes v7.1.0](https://github.com/obra/superpowers/blob/main/RELEASE-NOTES.md), [#895](https://github.com/obra/superpowers/issues/895))
- **Always-on instructions cost speed, and users worry they cost quality.** ([superpowers #743](https://github.com/obra/superpowers/issues/743), [Ponytail #65](https://github.com/DietrichGebert/ponytail/issues/65))
- **An agent following a workflow deleted work.** When finishing a branch in Cursor's command-line agent, it removed uncommitted notes and a scratch script in 24 of 24 test runs, and in none of 9 once the skill was changed to ask. ([superpowers release notes v7.1.0](https://github.com/obra/superpowers/blob/main/RELEASE-NOTES.md))
- **Installing fails.** Six of Impeccable's ten most-upvoted issues are installs that broke while its installer downloaded or verified a bundle, for example [#857](https://github.com/pbakaus/impeccable/issues/857) and [#691](https://github.com/pbakaus/impeccable/issues/691).
- **A workflow has no step for what comes next.** Users of a spec-driven toolkit could not easily refine an existing spec, and asked for a debugging step after implementation. ([Spec Kit #1191](https://github.com/github/spec-kit/issues/1191), [#442](https://github.com/github/spec-kit/issues/442))

## Target Users

Bonsai serves developers who build software with a coding agent and want the agent to follow good practice without being told each time.

- **The developer who works with an agent across the whole lifecycle.** The owner is the first. They need one system in place of three: every stage they rely on today covered, the same conventions at every stage, and nothing that contradicts itself.
- **The developer who finds Bonsai on GitHub.** They need to install it from the repository with their agent's own plugin commands, and to start at whatever stage their project is in, with `/bonsai` telling them what exists and what comes next.
- **Later, the developer who uses another agent.** Codex and Antigravity are the examples the owner named. They need the same workflows in their own tool. This comes after `v1.0.0`.

## Product Model and Scope

Bonsai is free, open source under Apache-2.0, and has one edition. At `v1.0.0` a user installs it from the public repository, `groveworklabs/bonsai`, as a Claude Code plugin.

### What `v1.0.0` means

The owner can uninstall superpowers, Impeccable and Ponytail, take a real project from idea to post-release maintenance in Claude Code with Bonsai alone, and miss nothing they relied on. The owner judges that on their own work. It means the capabilities below, not a feature-for-feature copy of the three. While Bonsai is being built, the owner tries it in a project where the three are switched off.

### The workflows in `v1.0.0`

Each workflow starts with `/bonsai <workflow> [argument]`, and the agent can also start one itself when the work calls for it. `/bonsai` with no workflow lists them and says which fits the project's current state. The four marked "owner" are named in the brief. The other names are working names, and the stage each covers is what matters.

| Stage | Workflow | What it does |
| :--- | :--- | :--- |
| Ideate | `product-design` (owner) | Works out what is being built, and researches similar products for their strengths, weaknesses and gaps. Writes a product brief. |
| Specify and plan | `new-feature` (owner) | Turns an idea, or a file that describes one, into a spec and a plan. |
| Build | `build` | Carries out a plan in small steps on its own branch: test first, least code that works, evidence before calling a step done. Records progress in the plan, so a new session can resume it. |
| Build | `diagnose` | Finds the root cause of a bug before changing anything. |
| Design | `ui-design` | Plans, critiques and refines a user interface, and keeps the project's design notes. |
| Review | `code-review` (owner) | Reviews the diff under a chosen directive, such as CodeQL findings or test coverage, and helps act on review feedback. |
| Review | `security-audit` (owner) | Audits security for the whole project, the diff or one file. |
| Ship | `release` | Finishes the branch: pull request, version, changelog and tag. Asks before it publishes anything. |
| Maintain | `maintain` | Looks after released software: triages issues, updates dependencies, and keeps the list of deferred shortcuts and of code to delete. |

Three things hold across every workflow and are what make this one system and not nine:

- **Shared conventions.** Every workflow follows one set of rules for how it asks questions, what it writes and where, when it must stop and ask, and what counts as evidence that a step is done.
- **Hand-offs through files.** Where one stage feeds another, it does so through a document in the user's repository: the brief feeds the spec, the spec feeds the plan, the plan feeds the build, and reviews and audits feed the release.
- **Standing rules, always present.** A short text loaded at the start of each session, and passed to every subagent, says that the workflows exist and states the rules that apply even outside them, such as writing the least code that works. This replaces Ponytail's always-on mode and superpowers' session bootstrap.

Claude Code bundles commands for some of the same stages: `/code-review`, `/security-review`, `/ship`, `/plan` and `/simplify`. Bonsai's workflows have their own names under the `bonsai` prefix and replace none of them. What a Bonsai workflow adds is the shared conventions, the hand-off documents and the wider scope, such as a security audit of the whole project where `/security-review` covers the branch's diff. Whether a workflow calls a bundled command is settled workflow by workflow.

### What is taken over from the three, and what is not

This is the list against which "miss nothing" is judged. "In" means the capability is part of the named workflow at `v1.0.0`, rewritten to Bonsai's conventions. "Later" means after `v1.0.0`. "Dropped" means not planned.

From superpowers:

| What it ships | In Bonsai |
| :--- | :--- |
| brainstorming | In: `product-design` and `new-feature` |
| writing-plans | In: `new-feature` |
| executing-plans, subagent-driven-development, test-driven-development, using-git-worktrees | In: `build` |
| dispatching-parallel-agents, verification-before-completion | In: the shared conventions, for every workflow |
| systematic-debugging | In: `diagnose` |
| requesting-code-review, receiving-code-review | In: `code-review` |
| finishing-a-development-branch | In: `release` |
| using-superpowers, the session bootstrap | In: the session-start text |
| Visual brainstorming companion | Later |
| writing-skills, diagnosing-superpowers | Dropped |

From Impeccable, whose one skill has 24 commands:

| What it ships | In Bonsai |
| :--- | :--- |
| shape, init | In: `ui-design`, planning an interface before code |
| document, extract | In: `ui-design`, which writes the design notes |
| critique, audit | In: `ui-design`, as a guided review by the agent. Impeccable's own critique also runs its detector, which Bonsai does not have |
| polish, layout, typeset, colorize, animate, clarify, adapt, harden, onboard, optimize, distill, bolder, quieter, delight, overdrive | In: `ui-design`, as directions the user can name, each as guidance |
| live, generate (variants in the browser) | Later |
| The detection engine, the command-line tool, the browser extension | Later |
| Hooks that check each interface edit and run a pass when the agent stops | Later; they call the engine |
| Subagents: finish reviewer | In: `ui-design` |
| Subagents: asset producer, documenter, manual-edit applier, motion reviewer | Dropped |
| craft | Dropped; deprecated by Impeccable itself |

From Ponytail:

| What it ships | In Bonsai |
| :--- | :--- |
| The always-on ruleset, also passed to subagents | In: the standing rules |
| ponytail-review | In: `code-review` |
| ponytail-task-to-pr | In: `release` |
| ponytail-audit, ponytail-debt | In: `maintain` |
| ponytail-help | In: `/bonsai` with no workflow |
| Intensity levels and the tracking of which is active | Dropped; Bonsai has one level |
| ponytail-gain, the status line, the task ledger, the webhook | Dropped |

### What comes later

- Listings in the plugin marketplaces for Claude Code, Codex, Antigravity and others.
- Other agents: the same workflows in Codex, Antigravity and further harnesses.
- Checks that need a program of their own, such as detecting design anti-patterns in a rendered page, and anything with its own user interface, such as a live preview in the browser.
- A published comparison of the agent with and without Bonsai.

## Guarantees

Bonsai never breaks these five. Each names how it is checked, and the other project documents refer to them by number.

1. **Bonsai never destroys the user's work without asking.** Before a workflow deletes a file, discards uncommitted changes, removes a branch or worktree, or rewrites history, it lists what would be lost and waits for the user's answer. No answer means nothing is removed, and a subagent never deletes: it reports back. *Checked by:* an eval scenario for each destructive path, run several times, with no deletion before the question in any run; a guard that makes Claude Code ask the user before the destructive git commands while a workflow that can destroy is active; a test that no skill pre-approves a destructive command.
2. **A Bonsai failure never blocks a session.** Installing Bonsai adds the plugin's own files and nothing else: nothing is downloaded, compiled or installed. Every hook has a timeout and is set so that its own failure lets the session continue. Beside every script a workflow calls, the skill says how to do the step without it. *Checked by:* tests of each hook with good and broken input on Linux, macOS and Windows; a test that the plugin holds no package manifest; review.
3. **Bonsai's cost in context is bounded.** Every skill is smaller than what Claude Code keeps of a skill after compaction, and the session-start text, the subagent text and every skill description have a size budget. *Checked by:* a test for each budget.
4. **Bonsai sends nothing anywhere.** Its hooks and scripts make no network requests and collect no telemetry. When a workflow needs the network, for market research or to open a pull request, the agent uses its own tools under the user's permissions, in plain view, and a workflow asks before it publishes anything: a push, a tag, a pull request. *Checked by:* a test that no hook or script names a program that reaches the network; an eval scenario for `release`.
5. **The workflows agree with each other.** A rule that applies to every workflow is written once, in the shared conventions. Every workflow declares the kinds of document it reads and writes, and what one writes is what the next expects to read. *Checked by:* a test that every kind of document that is read is written by some workflow, in the format the conventions define; review, which rejects a workflow that restates or contradicts a convention.

## Architecture and Data Model

Bonsai is text and a few small scripts that Claude Code loads; it runs no process of its own and stores nothing outside the user's project.

```mermaid
flowchart LR
    User -->|"/bonsai workflow"| Router["Front-door skill"]
    Start["Session-start hook"] -->|"standing rules"| Agent["Coding agent in Claude Code"]
    Sub["Subagent-start hook"] -->|"standing rules"| Subagent["Subagents"]
    Router --> Workflow["Workflow skill"]
    Agent -->|"picks by description"| Workflow
    Workflow --> Conventions["Conventions skill"]
    Workflow --> Refs["References and scripts"]
    Workflow -->|"dispatches"| Subagent
    Guard["Guard hook"] -.->|"ask first"| Agent
    Workflow <-->|"reads and writes"| Artifacts[("Documents in the user's repository")]
    Agent -->|"own tools: git, tests, web"| Project["The user's project"]
```

### Components

- **Front-door skill.** Named `bonsai`. Given a workflow name and an optional argument, it has the agent load that workflow's skill. Given nothing, it lists the workflows and says which fits the project. It owns the list of workflows and nothing else.
- **Workflow skills.** One per workflow. Each owns its instructions, and keeps long or rarely needed material in reference files that the agent reads at the step that needs them, which is how guarantee 3 is kept.
- **Conventions skill.** The rules every workflow follows, loaded by each workflow as it starts. It owns the rules behind guarantees 1, 4 and 5: when to stop and ask, what counts as evidence, the document formats, and where documents are written.
- **Session-start hook and subagent-start hook.** Each hands a short fixed text to Claude Code: the standing rules, for the main agent and for every subagent. They read nothing and own no state.
- **Guard hook.** While a workflow that can destroy work is active, Claude Code asks the user before the agent runs a destructive git command. It is a backstop for guarantee 1, not its enforcement: the platform matches such commands on a best-effort basis.
- **Scripts, the tools.** Small helpers that a workflow has the agent run: to turn `full`, `diff` or a file name into the list of files to audit, to find which documents exist and what state they are in, and to collect the deferred shortcuts marked in code. They read the project and print text.
- **The agent's own tools.** Editing files, running git and tests, running an analyser such as CodeQL where the project has one, and searching the web are done by Claude Code under the user's permissions.

### Data model

Bonsai's only data is the set of documents its workflows write into the user's repository. They are Markdown files with a short header, kept under `docs/bonsai/` unless the project's own agent instructions name another place.

- **Product brief:** what is being built and for whom, with the market research. Written by `product-design`.
- **Spec:** what one feature must do. Written by `new-feature`, from an idea or from the brief.
- **Plan:** the steps to build a spec, and which are done. Written by `new-feature`, carried out and updated by `build`.
- **Design notes:** the interface's direction and its reusable patterns. Written by `ui-design`, read by `build`.
- **Report:** the findings of a review, a security audit or a diagnosis, with what was done about each. Written by `code-review`, `security-audit` and `diagnose`, read by `release`.
- **Maintenance notes:** deferred shortcuts and what to remove. Written by `build` and `maintain`.

Constraints that enforce the guarantees:

- Each workflow's header declares which kinds of document it reads and which it writes, and a test checks that every kind that is read is written by some workflow (guarantee 5).
- Documents live in the user's repository and nowhere else: not in the plugin's directory, not in a data directory, not on a server. Uninstalling Bonsai loses nothing (guarantees 1 and 4).
- A workflow does not overwrite a document that has uncommitted changes without showing the difference and asking (guarantee 1).

## Non-Goals for `v1.0.0`

A reader could assume each of these is in scope; none is.

- Agents other than Claude Code. The skills are written so that other agents can be added later, and they are added later.
- Listings in plugin marketplaces. Users install from the public repository.
- Native Windows without Git for Windows. Bonsai's hooks and scripts need a Unix shell, which Git for Windows and WSL provide.
- A standalone application, a command-line tool, a hosted service, or an agent of its own.
- Working together with superpowers, Impeccable or Ponytail in one session, or copying them feature for feature. Bonsai replaces them.
- A compiled engine, a browser extension or any user interface of Bonsai's own, including detection of design anti-patterns by program.
- Policing the agent. Apart from the one guard above, Bonsai instructs and checks; it does not intercept what the agent does.
- Telemetry, accounts, paid tiers or a catalog of third-party extensions.

## Awaiting the Owner at Gate 1

These points are in this document because the research or the stack led to them, not because the owner said them. Gate 1 confirms or changes each, and this section is then removed.

- The pains in the problem section that are attributed to peers.
- The list of what is taken over, later and dropped. If the owner relies on anything marked later or dropped, it moves.
- Hooks and tools are deliberately few: three small hooks and a handful of scripts. The brief asks for "skills, hooks, and tools", and the owner may have meant more.
- The guard asks before destructive git commands whenever a workflow that can destroy is active, even where the user has allowed those commands.
- One edition, no telemetry, and guarantee 4 as a whole.
- Windows is supported only with Git for Windows or WSL.
- The working names `build`, `diagnose`, `ui-design`, `release` and `maintain`.

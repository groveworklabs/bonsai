# Bonsai

One coherent set of skills, hooks and tools for a coding agent, across the whole development lifecycle.

> **Status:** pre-release. The way from a spec to a merged branch is there: `/bonsai spec` writes the spec with you, `/bonsai plot` plans it, `/bonsai grow` builds the plan, `/bonsai inspect` reviews the result and `/bonsai finish` merges it, with technique skills that also work alone. An engine asks before [git commands that destroy work](docs/guard-list.md). The loop that takes an idea to a spec and a plan in one go, and the skills for research, security, design and releases, are still to come.

Bonsai is a plugin for agentic development environments, Claude Code first. It is primarily inspired by [superpowers](https://github.com/obra/superpowers) for development process, [Impeccable](https://github.com/pbakaus/impeccable) for interface design, and [Ponytail](https://github.com/DietrichGebert/ponytail) for writing the least code that works. It is meant to be well-featured in its own right, not a copy of its influences.

## Install

Bonsai needs [Claude Code](https://code.claude.com/docs/en/setup) 2.1.139 or later. In a shell:

```sh
claude plugin marketplace add groveworklabs/bonsai
claude plugin install bonsai@bonsai
```

Then start a new Claude Code session. `/bonsai` says what comes next in your project and lists the skills, and `/bonsai <skill>` starts one.

**Install the engine too: without it there is no guard,** and Bonsai does not ask before a git command destroys work. In the new session, type `/bonsai setup`. Once you agree, it downloads one file from this repository's releases and checks it against a checksum in the plugin. It also looks at the project, and offers to note in its instructions for agents where Bonsai's documents go. There is an engine for Macs with Apple silicon and for Linux.

**After an update of the plugin,** a newer engine may be needed. Until you install it, the guard runs the one you have, which may miss a git command that the new one asks about. The next session says so: type `/bonsai setup` again.

If `/bonsai setup` says on one of these machines that this copy of the plugin has no engine to install, the copy is older than the first engine. Run `claude plugin marketplace update bonsai`, uninstall the plugin and install it again, because an update of the plugin does not bring the engine. Then start a new session and type it again.

**To turn the guard off,** run `/config`, find `Guard` and switch it off; the same row switches it on again. It counts from the next command on, and the next session tells the agent. While it is off, nothing asks before a git command destroys work, and a subagent is no longer refused. After you switch it on, start a new session: it says so if the engine is missing. The guard is on until you turn it off, so the note about an option that is not set yet, which the install prints, needs nothing from you.

`/config` lists `Guard` from Claude Code 2.1.269 on. With an older version, or where there is no `/config`, add this to what `~/.claude/settings.json` holds, or `true` to turn it on, and start a new session. Leave the form under `/plugin` alone there: on the oldest versions it saves an empty field as off.

```json
"pluginConfigs": { "bonsai@bonsai": { "options": { "guard": false } } }
```

A project's own Claude Code settings can also turn the guard off, as they can turn off any hook. With `"guard": true` in your own settings, as above, your choice wins over the project's `env`, but not over `disableAllHooks`.

## From an Idea to a Merged Branch

Type `/bonsai` whenever you do not know what comes next. It looks at the documents and the branches of your project, names the one command that goes on with the work, and starts nothing. Each skill also names the next one at its end:

1. `/bonsai spec <idea>` asks what the change must do, and writes it down for your approval. Where the way to build it is open, `/bonsai architecture` weighs the ways first.
2. `/bonsai plot <spec>` breaks it into a plan of steps, and you approve that too.
3. `/bonsai grow <plan>` builds the plan on a branch of its own, with one tested commit for each step.
4. `/bonsai inspect <branch>` has a fresh reader look for what is wrong with it, and `/bonsai review-feedback <report>` fixes what holds up.
5. `/bonsai finish <branch>` merges the branch, opens a pull request, keeps it or discards it, as you choose, and cleans up after it.

Each step can be a session of its own, because the spec, the plan and the report are files in your repository. `/bonsai handoff` writes down what is in none of them. The line at session start that names the plan in progress needs engine 0.3.0, which is not released yet; `/bonsai` says the same without it.

## Why Bonsai?

A developer who wants a coding agent to follow good practice at every stage installs several plugins today, and they were written separately.

- **Full coverage takes three plugins.** They overlap and sometimes contradict each other, and the developer is the one who notices and referees.
- **Whole stages are thin or missing.** Product design and market research, security audit, release and post-release maintenance get little or no guidance.
- **A workflow can destroy work.** An agent following a finishing step has deleted uncommitted files without asking.
- **Installing can fail,** and a plugin that fails can block the session it was meant to help.

Bonsai is one system for the same ground and the stages the three leave out, from an idea to released software that is being kept healthy.

## Architecture

Bonsai is a catalog of skills written as Markdown, five hooks, and one engine program that the hooks, `setup` and the design skill call. It runs no service, and keeps its documents in the user's own repository.

```mermaid
flowchart LR
    User -->|"/bonsai skill"| Door["Front-door skill"]
    Door --> Skills["Loop, stage, technique, project and style skills"]
    Agent["Coding agent in Claude Code"] -->|"picks by description"| Skills
    Skills <-->|"reads and writes"| Docs[("Documents in the user's repository")]
    Hooks["Five hooks"] --> Launcher["Launcher"]
    Skills -->|"style runs a verb"| Launcher
    Launcher -->|"standing rules"| Agent
    Launcher -->|"finds, verifies, runs"| Engine["Engine"]
    Engine -->|"asks, findings, directions"| Agent
    Engine <-->|"live mode"| Browser["A browser showing the user's app"]
```

The skills are text the agent reads. The engine does the work a model should not do by eye, with the same answer every time. The launcher is the only part that downloads anything, and only when the user asks it to. The components and the data model are in [docs/PRODUCT.md](docs/PRODUCT.md).

## Core Capabilities (`v1.0.0` Scope)

Of these, the front door, `grow`, `spec`, `architecture`, `plot`, `doc-review`, `inspect`, `finish`, `review-feedback`, the seven technique skills, `setup` and `handoff`, and the guard for git commands exist so far. A line at session start that names the plan or the spec in progress is written, and comes with engine 0.3.0. At `v1.0.0`:

- **One front door:** `/bonsai` says which skill fits the project's current state and lists the catalog, and `/bonsai <skill>` starts one.
- **Four loops:** `seed` will take an idea to a product brief, `sprout` an idea to a spec and a detailed plan, `grow` a plan to tested and committed code, and `bloom` and `tend` will release software and keep it healthy.
- **Stage and technique skills:** 33 skills in all will cover research, specs, architecture, plans, reviews, security audits, commits, debugging, testing first, and proving that work is done.
- **Design:** `style` will carry 22 commands for shaping, critiquing and refining an interface, with a catalog of visual directions to start from.
- **A guard:** the engine has Claude Code ask before a destructive git command would lose work, and refuses it from a subagent.
- **Design checks without a model:** the engine will flag mechanical defects such as contrast failures as the agent edits, and will measure a build against a mock the user approved.
- **Live mode:** a user will select an element in their running app, compare three variants in place and accept one.

Bonsai makes five guarantees, listed in [docs/PRODUCT.md](docs/PRODUCT.md#guarantees): it never destroys work without asking, a failure of its own never blocks a session, its cost in context is bounded, nothing about the user or their project leaves the machine, and its skills agree with each other.

## Tech Stack

Markdown skills in the Agent Skills format, a POSIX shell launcher, an engine written in Rust and shipped as one verified binary for Apple-silicon macOS and for Linux, and two plain JavaScript files for the pages the engine looks at. The reasons are in [ADR-0001](docs/adr/0001-markdown-skills-rust-engine-plugin.md).

## Documentation

- [Product specification](docs/PRODUCT.md)
- [Roadmap to `v1.0.0`](docs/ROADMAP.md)
- [Commands the guard knows](docs/guard-list.md)
- [Stack decision](docs/adr/0001-markdown-skills-rust-engine-plugin.md)
- [Agent guide](AGENTS.md)
- [Contributing](CONTRIBUTING.md) and [security policy](SECURITY.md)

## License

Apache-2.0. See [LICENSE](LICENSE).

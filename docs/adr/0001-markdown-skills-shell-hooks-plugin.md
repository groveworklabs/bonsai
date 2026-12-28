# ADR-0001: A Claude Code plugin of Markdown skills with dependency-free shell hooks

- **Status:** Proposed
- **Date:** 2026-12-27
- **Decision makers:** `edward-sf` (owner)

## Context

Bonsai has to replace three plugins for its owner and cover the stages they leave out, as one coherent system. This record chooses what Bonsai is made of.

### What the brief proposed

The owner described Bonsai as "an ADE plugin delivering agentic skills, hooks, and tools informed by best-practices across the development lifecycle - from ideation to post-release maintenance", primarily inspired by superpowers, Impeccable and Ponytail. They suggested a command shape, `/bonsai product-design`, `/bonsai new-feature <filename>`, `/bonsai security-audit <full | diff | filename>` and `/bonsai code-review <CodeQL | Coverage | ...>`, and called these "initial suggested workflows". The brief named no language, runtime or build tool.

### Constraints

Fixed by the owner:

- Bonsai is a plugin for an agentic development environment, not a standalone application and not an agent of its own.
- It delivers skills, hooks and tools.
- It spans the lifecycle from ideation to post-release maintenance.
- `v1.0.0` must work in Claude Code. Other harnesses are wanted later, so content stays portable where that costs little.
- At `v1.0.0` users install it from the public repository. Marketplace listings come later.
- It is open source under Apache-2.0, with the owner as the only reviewer.

Open, and decided here:

- The command shape and how workflows are reached.
- The language and runtime of hooks and tools.
- How the plugin is tested and released.

Open, and left open: how much text is adapted from the three inspirations and how much is written fresh. Whatever is adapted keeps its original notices.

### Peers reviewed

Six projects that people install into a coding agent for lifecycle guidance. Three are the owner's inspirations, and three were chosen independently to test the proposal.

| Peer | Link | Stack | What it tells us |
| :--- | :--- | :--- | :--- |
| superpowers | [obra/superpowers](https://github.com/obra/superpowers) | Markdown skills, shell hook and scripts, no dependencies; the repository is its own marketplace | A session-start hook is the whole integration; skills that "name actions, not tools" port without edits; a skill has a size limit that a test enforces. |
| Impeccable | [pbakaus/impeccable](https://github.com/pbakaus/impeccable) | One Markdown skill with 24 commands, a Rust engine binary, Bun and Node tooling, a custom installer; the plugin sits in a `plugin/` subdirectory | One entry point with subcommands works. The engine buys real capability and costs a 10-minute test run and four release tracks. Its most-upvoted issues are failures of the installer that downloads its skill bundle. |
| Ponytail | [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail) | Markdown skills, Node hook scripts with no packages | Always-on behaviour needs hooks, including one that passes the rules to subagents; adapters stay thin; a release once shipped with every manifest stale. |
| Compound Engineering | [EveryInc/compound-engineering-plugin](https://github.com/EveryInc/compound-engineering-plugin) | Markdown skills, one per workflow; TypeScript on Bun for tests and release | Stages hand off through files in the user's repository; a contract test keeps the hand-offs honest; CI runs `claude plugin validate --strict`; it retired its converter and installer. |
| BMAD-METHOD | [bmad-code-org/BMAD-METHOD](https://github.com/bmad-code-org/BMAD-METHOD) | Agent Skills in modules; Python scripts run through `uv` | One front-door agent in front of specialist skills; "the repository tree itself is what … the plugin marketplaces install". |
| Spec Kit | [github/spec-kit](https://github.com/github/spec-kit) | Python command-line tool that copies templates into each project | The lifecycle as a chain of commands, each reading the last one's file. Not a plugin: its content lives in every user's repository. |

The platform's own documentation sets what a plugin can hold and how it behaves:

| Fact | Source |
| :--- | :--- |
| A plugin holds `skills/`, `hooks/hooks.json` and an optional manifest; "Prefer `skills/` for new plugins" over `commands/`. `claude plugin validate` warns about a `CLAUDE.md` at the plugin root | [Plugin manifest reference](https://code.claude.com/docs/en/plugins-reference.md) |
| A plugin skill is `/plugin:skill`, and the bare `/skill` also works unless another command uses that name | [Skills](https://code.claude.com/docs/en/skills.md) |
| After compaction an invoked skill is re-attached with its first 5,000 tokens, within 25,000 tokens shared by all skills, most recent first; a description is cut at 1,536 characters | [Skills](https://code.claude.com/docs/en/skills.md) |
| A subagent "doesn't see your conversation history, the skills you've already invoked, or the files Claude has already read" | [Subagents](https://code.claude.com/docs/en/sub-agents.md) |
| For `SessionStart`, plain text on standard output becomes context, capped at 10,000 characters. `SubagentStart` adds context through a JSON field. Text for either should read as "factual statements rather than imperative system instructions" | [Hooks](https://code.claude.com/docs/en/hooks.md) |
| A hook can be limited to matching commands with an `if` pattern such as `"Bash(git *)"`, and a `PreToolUse` hook can answer `ask`. The `if` filter "is best-effort". Hooks can be declared in a skill's frontmatter | [Hooks](https://code.claude.com/docs/en/hooks.md) |
| Shell hooks run in `sh` on macOS and Linux, and in Git Bash on Windows or PowerShell when Git Bash is missing. `onFailure` chooses whether a failed hook blocks | [Hooks](https://code.claude.com/docs/en/hooks.md) |
| Claude Code requires a shell and lists no other runtime; git is optional | [Setup](https://code.claude.com/docs/en/setup.md) |
| A plugin root that holds a `package.json` and a lockfile gets a package install when the plugin is installed | [Plugin loading](https://code.claude.com/docs/en/plugins/loading.md) |
| A git repository with `.claude-plugin/marketplace.json` is a marketplace. When a marketplace entry and `plugin.json` both set a version, validation warns | [Plugin marketplaces](https://code.claude.com/docs/en/plugin-marketplaces.md), [Marketplace reference](https://code.claude.com/docs/en/plugins/marketplace-reference.md) |
| `claude plugin eval` runs cases from an `evals/` directory in the plugin, each a prompt with graders, several times, against a baseline without the plugin, with the user's own credentials | [Plugin evals](https://code.claude.com/docs/en/plugin-evals.md) |
| Claude Code bundles `/code-review`, `/security-review`, `/ship`, `/plan` and `/simplify` | [Commands](https://code.claude.com/docs/en/commands.md) |

### Problems found in the proposal

The proposal holds. Three points in it needed a decision, and one needed a limit.

- **A single `/bonsai` command is not enough by itself.** Four of the six peers give each workflow its own command, and superpowers depends on the agent choosing a skill from its description. A front door that only the user can open would lose that. Impeccable shows the single entry point works, so the decision keeps it and adds the second way in.
- **"Tools" was undefined.** Impeccable's reading is a compiled engine and an installer of its own. The installer's failures fill its most-upvoted issues, and product guarantee 2 rules out downloading anything at install. The decision reads "tools" as scripts.
- **Standing rules do not reach subagents or survive compaction by themselves.** A subagent starts with none of the session's context, and only invoked skills are re-attached after compaction. The owner's `build` workflow uses subagents, so the decision needs a component for each case.
- **Replacing three plugins is wider than any peer.** None of the six covers process, design and code economy together. This is the gap the owner wants filled, and it is the largest risk to reaching `v1.0.0`.

## Decision

Bonsai is one Claude Code plugin made of Markdown skills, three small hooks and a few POSIX shell scripts. It needs Claude Code, a Unix shell and git, and nothing else.

- **Package: one plugin named `bonsai`, in a `plugin/` directory of the repository,** with `.claude-plugin/marketplace.json` at the repository root pointing at it. The repository is the marketplace, so users install with Claude Code's own plugin commands, which is the owner's constraint and what the inspirations do. The subdirectory is Impeccable's layout. It keeps the repository's own files out of what users install, and it keeps the root `CLAUDE.md` and any contributor tooling from tripping validation or a package install.
- **Skills: Markdown in the Agent Skills format, one skill per workflow,** with long or rarely needed material in `references/` beside it, read at the step that needs it. Every peer ships its behaviour as Markdown, and reference files are how superpowers and Impeccable keep a skill small (guarantee 3).
- **Skill text names actions, not tools.** A skill says "dispatch a subagent" or "ask the user", never a Claude Code tool name. This is superpowers' rule, and it is the cheap way to keep the owner's later harnesses possible.
- **Front door: a thin skill named `bonsai`** that, given `<workflow> [argument]`, has the agent load that workflow's skill, and given nothing, lists the workflows. The user reaches a workflow with `/bonsai product-design`, the agent reaches the same skill through its description, and `/bonsai:product-design` is the platform's namespaced form. This keeps the brief's command shape, follows Impeccable and BMAD in having one visible entry, and keeps superpowers' self-starting behaviour. Because the front door works by the agent loading a skill, no workflow can be limited to the user alone, so a workflow with outward effects asks before it acts (guarantee 4).
- **Conventions: a skill of its own that every workflow loads as it starts,** holding the ask-before-destroying rule, what counts as evidence, the document formats and where documents go. Being a skill, it is re-attached after compaction, which a reference file is not. A contract test checks each workflow's declared documents against it, as Compound Engineering's does (guarantees 1 and 5).
- **Session-start hook: prints one short text file,** the standing rules and the fact that the workflows exist. It has no matcher, so it also runs after compaction and on resume. The three inspirations all bootstrap this way. Plain text needs no JSON, and the text is written as statements of fact, as the platform advises (guarantee 3).
- **Subagent-start hook: prints one fixed JSON file** that carries the same standing rules to every subagent, as Ponytail's does.
- **Guard hook: declared in the frontmatter of the workflows that can destroy work,** `build` and `release`. For the destructive git commands, it answers `ask`, so Claude Code puts the question to the user. It matches by the platform's `if` patterns and prints a fixed answer. It is a backstop for guarantee 1, because the platform calls that matching best-effort.
- **No hook reads its input.** All three hand a fixed file to Claude Code, which does the matching. Each has a timeout and `onFailure` set to continue (guarantee 2).
- **Scripts: POSIX shell inside the plugin,** using only git and standard Unix utilities, and never the network. Claude Code guarantees a shell and no other runtime, and superpowers shows a plugin without dependencies is workable. Anything that reaches the network or needs another program, such as `gh` or CodeQL, is run by the agent with its own tools, and the workflow says what it skipped when the program is missing (guarantees 2 and 4).
- **Subagent prompts: Markdown files beside the skill that uses them,** not plugin agent definitions. Superpowers and Compound Engineering keep them there, which keeps one mechanism and one place to read.
- **Documents: Markdown files with a short header in the user's repository,** under `docs/bonsai/` unless the project's own agent instructions name another place. Compound Engineering and Spec Kit hand off through files this way, and a fixed output path is Compound Engineering's most-upvoted complaint. Bonsai keeps no other state (guarantees 1 and 4).
- **Checks on every pull request:** `claude plugin validate --strict`; ShellCheck on the scripts; shell tests of each hook and script on Linux, macOS and Windows; tests of skill structure, of the size budgets, of the hand-off contract, and that no hook or script names a network program; a Markdown lint; CodeQL for the workflows; pinned GitHub Actions kept current by Dependabot. Each of these is run by at least one peer on the same material. The checks may use tools that Bonsai itself does not, such as `jq`, because they run in CI and not on a user's machine.
- **Behaviour evals with `claude plugin eval`,** outside pull request CI. Cases live in the plugin's `evals/` directory, run several times each and compare against the agent without Bonsai. A pull request that changes how a workflow behaves reports its result, and the whole suite runs before a release. Five of the six peers keep live sessions out of pull request CI, because they are slow, cost money and need credentials.
- **Release: the version lives in `plugin.json` alone, and the release is cut from it,** as a semantic-version tag and a GitHub release. One place for the version removes the stale-manifest failure Ponytail recorded.
- **Initial budgets:** under 15,000 bytes for a `SKILL.md`, to stay inside the 5,000 tokens kept after compaction; under 4,000 characters for the session-start text; descriptions inside the platform's 1,536 characters. A workflow needs at most three Bonsai skills attached at once, the front door, the conventions and itself, which fits the shared 25,000 tokens. The tests hold the numbers.

### What the decision rules out

- No compiled binary or engine, and nothing downloaded or built when the plugin is installed or run.
- No third-party packages at run time, and no `package.json` inside `plugin/`.
- No MCP server, no LSP server and no `bin/` directory.
- No build step and no generated copies of skills.
- No network request and no telemetry from a hook or a script.
- No hook that reads or parses its input. A hook that needs to would need a runtime that can parse JSON, and a new ADR.
- No skill that pre-approves a destructive command.
- No state in the plugin's directory or its data directory.
- No adapter for another harness before `v1.0.0`.

## Alternatives Considered

Each alternative comes from a peer that chose it.

- **The brief's proposal as written, skills, hooks and tools behind `/bonsai <workflow>`:** adopted. Impeccable confirms the single entry point, and the platform supports it directly. Two things were added: each workflow is also its own skill, and "tools" means scripts.
- **One skill holding every workflow as a reference file, as Impeccable does:** not chosen. The agent could find a workflow only through one description of at most 1,536 characters for the whole lifecycle, so it would rarely start one itself.
- **One command per workflow with no front door, as Compound Engineering and Spec Kit do:** not chosen. It loses the single visible entry that makes Bonsai read as one system. The front door also keeps Bonsai's names clear of the commands Claude Code bundles, such as `/code-review`.
- **The plugin at the repository root, as superpowers, Ponytail and Compound Engineering have it:** not chosen. Validation warns about a root `CLAUDE.md`, which this repository keeps for its contributors, and Compound Engineering works around that with a symlink. A subdirectory needs no workaround.
- **Node for hooks and scripts, as Ponytail does:** not chosen for `v1.0.0`. It parses JSON easily, but Claude Code does not list Node among its requirements, so a user could have a hook that never runs. It is the first candidate if a hook must ever read its input.
- **Python through `uv`, as BMAD does:** not chosen. It needs `uv` on the user's machine, which guarantee 2 forbids.
- **A compiled engine, as Impeccable has:** not chosen. It would give checks that need no model, at the cost of the long test run, the split releases and a way to deliver a binary to every user.
- **Instructions alone for guarantee 1, with no guard, as superpowers does:** not chosen. Its own measurements show instructions work, but only an eval can show it, and a subagent or a permissive permission mode would never reach the user. The guard costs a few lines.
- **A hand-written eval harness, as superpowers and Compound Engineering have:** not chosen. Both are separate projects in another language, and the platform now ships a runner.
- **An installer or project template instead of a plugin, as Spec Kit and BMAD's installer are:** ruled out by the owner's constraint that Bonsai is a plugin.

## Consequences

The decision trades reach and mechanical enforcement for a plugin that cannot fail to install and that anyone can read from top to bottom.

### Positive

- Installing is copying files. There is nothing to download, compile or resolve, so the failures in Impeccable's tracker cannot occur.
- The whole product is readable text, and a change to a workflow is a diff a reviewer can judge.
- One runtime, the shell, and it is the one Claude Code already runs hooks in.
- A missing or failed hook costs the standing rules and nothing else; the skills still load through the plugin system.
- Skill text that names actions keeps Codex and Antigravity reachable without rewriting it.
- The eval runner also gives the comparison with and without Bonsai that the product specification lists for later.

### Trade-offs

- **Guarantee 1 still rests mostly on instructions.** The guard covers the named git commands on a best-effort match, and an agent can delete a file in other ways. Mitigation: one eval case per destructive path, run several times, before every release. Revisit under a new ADR, with a hook that reads its input, if the evals show work being deleted.
- **The hooks' behaviour is taken from the documentation, not from a run.** No live session has yet shown a fixed-answer guard in skill frontmatter, or the bare `/bonsai` handing off. Mitigation: the first phase of the roadmap builds exactly these and one workflow before the rest. If the guard does not work as documented, guarantee 1 falls back to instructions and evals, and the owner is told.
- **Without an engine, design help is guidance only.** Bonsai will not detect design anti-patterns in a rendered page, and Impeccable's own critique relies on its detector. Mitigation: the product specification lists what is taken over and what is later. Revisit after `v1.0.0` with evidence of what the guidance misses. Impeccable's engine documentation was not read, so how much of its value sits there is not established.
- **Evals grade a single prompt.** The questioning in `product-design` and `new-feature` unfolds over several turns, and its quality stays a reviewer's judgment. Mitigation: none beyond review. Process guidance that asks too much is a pain the research recorded, so this is where a regression is likeliest.
- **Behaviour can regress between releases without CI noticing,** because evals run outside pull request CI and cost money to run. Mitigation: a pull request that changes behaviour must report its eval, and the suite gates a release.
- **Windows needs Git for Windows or WSL.** Mitigation: the hook tests run on Windows in CI, and `onFailure` keeps a failed hook from blocking where no Unix shell exists.
- **Shell is a poor language for anything large.** Mitigation: the decision keeps scripts small and rules out the cases that need more. Revisit under a new ADR the first time a workflow needs real parsing.
- **Eleven skill descriptions sit in every session's listing,** nine workflows, the front door and the conventions, beside Claude Code's bundled commands for some of the same stages. Mitigation: a size test on descriptions, and each description says what the workflow adds over the bundled command.
- **`v1.0.0` runs in one vendor's product.** This is the owner's constraint. Mitigation: the Agent Skills format is shared by the peers' other harnesses, and the text avoids Claude Code tool names. The front door, the hooks and the eval runner are Claude Code's and would each need an equivalent elsewhere.
- **The scope is the largest risk.** Nine workflows must each be good enough that the owner misses nothing from three mature plugins, and `ui-design` alone takes over some twenty of Impeccable's commands. Mitigation: the roadmap orders the workflows by what the owner uses most and proves the conventions on the first one before the rest are written.

## Review Notes

A fresh agent ran the challenge pass against this record, the product specification and the research, and checked the platform claims in Claude Code's documentation itself. It changed the decision in these ways:

- **Standing rules had no way to reach subagents or survive compaction.** The draft had one hook and the conventions as a reference file. The decision now has a subagent-start hook, a session-start hook that also runs after compaction, and the conventions as a skill.
- **Guarantee 1 was aspirational, and the draft's reason for having no mechanism was wrong.** The draft said shell cannot parse JSON, so no hook could gate a tool call. The platform matches commands itself through `if` patterns, so a hook can answer `ask` without reading anything. The decision adds the guard, forbids pre-approving destructive commands, and the guarantee now names how it is checked.
- **The repository as designed would have failed `claude plugin validate --strict`,** because of the root `CLAUDE.md` and the version in two manifests. The plugin moved to `plugin/`, and the version lives in `plugin.json` alone.
- **The eval tier was the part the stack made hardest.** The draft had hand-run scenario files, with no way to grade them in shell. The decision uses `claude plugin eval`, which the research had not read.
- **Impeccable's install failures were blamed on its engine.** They are failures of its installer downloading a skill bundle. The context and the alternatives now say so.
- **The draft let a script call `gh` while guarantee 4 forbade network use.** Scripts no longer reach the network, and a test checks it.
- **`help` was a workflow, and the workflow list lived in three places.** It is now what `/bonsai` does with no argument.
- **The Windows position was wrong.** Shell hooks run under Git for Windows, so the non-goal narrowed and Windows joined the hook tests.
- **"Miss nothing" could not be judged.** The product specification named four of Impeccable's 24 commands. It now lists every skill, command and hook of the three as in, later or dropped.
- **Several guarantees had no testable form.** Each now says how it is checked, and workflows declare the documents they read and write.

It also found that the product specification stated as decided some things the owner never said: the limits on hooks and tools, one edition, no telemetry, and the Windows scope. Those are now listed there for the owner at Gate 1.

The pass tested and the decision held on: a single runtime at run time; no operation that needs two writes to be durable; no infrastructure the peers lack; installing by the platform's own two commands; the bare `/bonsai` command; plain text from a session-start hook becoming context; and a failed session-start hook not blocking.

What the pass could not verify, and neither could its author: none of the platform behaviour was run in a live session.

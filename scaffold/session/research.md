# Domain-peer research

Stage 2 notes for Bonsai, written 2026-12-27 from the confirmed playback in `scaffold/session/brief.md`.

Bonsai's core requirement, from the playback: one coherent set of skills, hooks and tools that guides a coding agent through the whole development lifecycle, installed as a plugin, Claude Code first. A peer is a project that people install into a coding agent to get that guidance, not a project that happens to be written in a particular language.

Every fact below links to a file, release note or issue opened in this session, through the GitHub API or the Claude Code documentation site. Star counts and versions are as read on 2026-12-27.

## Peers

Three are the inspirations the owner named. Three more were chosen because they cover the same lifecycle independently, so that the research tests the owner's proposal instead of only describing its sources.

### superpowers

- An agentic skills framework and software development methodology for coding agents, MIT, about 345,000 stars, pushed two days before this session. [Repository](https://github.com/obra/superpowers), [plugin.json](https://github.com/obra/superpowers/blob/main/.claude-plugin/plugin.json)
- Stack: fifteen skills as Markdown, one `skills/<name>/SKILL.md` each; shell scripts for the hook and tooling (Shell is its largest language); no runtime dependencies, and `package.json` has none. [skills/](https://github.com/obra/superpowers/tree/main/skills), [package.json](https://github.com/obra/superpowers/blob/main/package.json)
- Distribution: the repository is its own Claude Code marketplace. `.claude-plugin/marketplace.json` lists one plugin whose source is `./`. [marketplace.json](https://github.com/obra/superpowers/blob/main/.claude-plugin/marketplace.json)
- Core requirement, bootstrap: one `SessionStart` hook, matching `startup|clear|compact`, injects the `using-superpowers` skill at the start of every session. Its porting guide says "The bootstrap is the entire integration. Without it, the skill files are inert". [hooks.json](https://github.com/obra/superpowers/blob/main/hooks/hooks.json), [porting guide](https://github.com/obra/superpowers/blob/main/docs/porting-to-a-new-harness.md)
- Core requirement, portability: skills are shared verbatim by every harness and "name actions, not tools"; each harness gets a tool-mapping reference and a bootstrap injector, and skill bodies are never edited to fit a harness. The repository carries a manifest directory for each of about a dozen harnesses. [porting guide](https://github.com/obra/superpowers/blob/main/docs/porting-to-a-new-harness.md), [repository root](https://github.com/obra/superpowers)
- Decision: it is "a zero-dependency plugin by design", and pull requests that add a third-party dependency are refused unless they add a harness. [AGENTS.md](https://github.com/obra/superpowers/blob/main/AGENTS.md)
- Testing: two tiers. `tests/` holds deterministic shell, Node and Python tests of the non-LLM code. `evals/` drives real agent sessions and grades them; those take 3 to 30 minutes each, and "only the static gates … are safe for public CI". Skill changes need before-and-after eval results in the pull request. [docs/testing.md](https://github.com/obra/superpowers/blob/main/docs/testing.md), [AGENTS.md](https://github.com/obra/superpowers/blob/main/AGENTS.md)
- Lesson, context limits: a test fails any `SKILL.md` of 20,000 bytes or more, because Claude Code truncates an invoked skill when it re-attaches it after compaction; content needed only sometimes moves to `references/`. [test-skill-size.sh](https://github.com/obra/superpowers/blob/main/tests/skill-size/test-skill-size.sh)
- Lesson, data loss: in Cursor CLI tests the agent deleted uncommitted notes and a scratch script in 24 of 24 runs when finishing a branch, until the skill was changed to list the files at risk and ask. [Release notes v7.1.0](https://github.com/obra/superpowers/blob/main/RELEASE-NOTES.md)
- Lesson, versions: one version is kept in twelve files, bumped by a script driven by `.version-bump.json`. [.version-bump.json](https://github.com/obra/superpowers/blob/main/.version-bump.json), [docs/releasing.md](https://github.com/obra/superpowers/blob/main/docs/releasing.md)
- Users' pains: brainstorming asks annoying or obvious questions ([#2530](https://github.com/obra/superpowers/issues/2530), open, and the v7.1.0 notes say it asked why the user wanted a change in 15 of 35 opening replies before the fix); slower responses with the skill installed ([#743](https://github.com/obra/superpowers/issues/743), open); plans that over-specify the implementation ([#895](https://github.com/obra/superpowers/issues/895)); deprecated slash commands that confuse new users ([#756](https://github.com/obra/superpowers/issues/756)); no support for Claude Code agent teams ([#429](https://github.com/obra/superpowers/issues/429), its most-upvoted issue, open).

### Impeccable

- A design skill for coding agents: one skill with 24 commands such as `/impeccable polish`, plus anti-pattern detection, Apache-2.0, about 132,000 stars, pushed during this session. [Repository](https://github.com/pbakaus/impeccable), [plugin.json](https://github.com/pbakaus/impeccable/blob/main/.claude-plugin/plugin.json)
- Stack: the skill source is `skill/SKILL.src.md` with one `reference/<verb>.md` per command. Every command runs in an engine binary built from a Rust workspace of about twenty crates. Build and test tooling is JavaScript on Bun and Node. An npm package ships a CLI. [AGENTS.md](https://github.com/pbakaus/impeccable/blob/main/AGENTS.md), [skill/](https://github.com/pbakaus/impeccable/tree/main/skill), [package.json](https://github.com/pbakaus/impeccable/blob/main/package.json)
- Core requirement, one entry point: the single skill routes a verb to its reference file, which is the same shape as the `/bonsai <workflow>` surface in the brief. [plugin.json](https://github.com/pbakaus/impeccable/blob/main/.claude-plugin/plugin.json), [skill/reference/](https://github.com/pbakaus/impeccable/tree/main/skill/reference)
- Core requirement, portability: a build step generates a copy of the skill for each of about fifteen harness folders and for `plugin/`. The generated copies stay tracked in git so that `main` is installable, and CI fails when they differ from the source. [AGENTS.md](https://github.com/pbakaus/impeccable/blob/main/AGENTS.md), [ci.yml](https://github.com/pbakaus/impeccable/blob/main/.github/workflows/ci.yml)
- Hooks: `SessionStart`, `PostToolUse` on `Edit|Write`, and `Stop`, each running the launcher with a timeout of 5 to 30 seconds and a separate Windows command. [plugin/hooks/hooks.json](https://github.com/pbakaus/impeccable/blob/main/plugin/hooks/hooks.json)
- Testing: Bun and Node test runners for the tooling, `cargo test` for the engine, a plugin end-to-end test that installs the committed plugin into a sandboxed real Claude Code, and opt-in LLM-backed skill-behaviour tests that are kept out of CI. [AGENTS.md](https://github.com/pbakaus/impeccable/blob/main/AGENTS.md)
- Lesson, cost of the engine: the whole Rust test run takes about 10 minutes on a 10-core laptop, and releases are split across skill, engine, CLI and extension with their own checks. [AGENTS.md](https://github.com/pbakaus/impeccable/blob/main/AGENTS.md), [package.json](https://github.com/pbakaus/impeccable/blob/main/package.json)
- Lesson, triage: a broken install is severity 1, alongside security, privacy and data loss, and gets a same-day fix. [AGENTS.md](https://github.com/pbakaus/impeccable/blob/main/AGENTS.md)
- Users' pains: six of its ten most-upvoted issues are installs that fail while downloading or verifying a bundle, for example [#857](https://github.com/pbakaus/impeccable/issues/857), [#691](https://github.com/pbakaus/impeccable/issues/691), [#874](https://github.com/pbakaus/impeccable/issues/874), [#869](https://github.com/pbakaus/impeccable/issues/869), [#871](https://github.com/pbakaus/impeccable/issues/871) and [#865](https://github.com/pbakaus/impeccable/issues/865).

### Ponytail

- A "lazy senior dev" mode that makes an agent write the least code that works, MIT, about 221,000 stars, pushed two weeks before this session. [Repository](https://github.com/DietrichGebert/ponytail), [plugin.json](https://github.com/DietrichGebert/ponytail/blob/main/.claude-plugin/plugin.json)
- Stack: seven skills as Markdown under `skills/`; hooks as plain Node scripts with no npm dependencies; Python only for benchmarks. [skills/](https://github.com/DietrichGebert/ponytail/tree/main/skills), [hooks/](https://github.com/DietrichGebert/ponytail/tree/main/hooks), [package.json](https://github.com/DietrichGebert/ponytail/blob/main/package.json)
- Core requirement, always-on behaviour: three hooks. `SessionStart` loads the ruleset, `SubagentStart` passes it to subagents, and `UserPromptSubmit` tracks the level the user switched to. Each has a 15-second timeout. [claude-codex-hooks.json](https://github.com/DietrichGebert/ponytail/blob/main/hooks/claude-codex-hooks.json)
- Core requirement, portability: "Keep adapters thin." The skills hold the behaviour, and each of more than thirty hosts gets a small adapter; hosts without hooks fall back to an `AGENTS.md` copy of the rules and lose the persistent levels. [docs/agent-portability.md](https://github.com/DietrichGebert/ponytail/blob/main/docs/agent-portability.md)
- Decision, privacy: its optional webhook is empty by default, described as "Empty: nothing leaves this machine", and its token is kept in the system keychain. [plugin.json](https://github.com/DietrichGebert/ponytail/blob/main/.claude-plugin/plugin.json)
- Testing: `node --test` over the files in `tests/`, a check that the copies of the rules match `AGENTS.md`, a version-consistency check, and a separate Windows job for the hooks. [test.yml](https://github.com/DietrichGebert/ponytail/blob/main/.github/workflows/test.yml), [check-rule-copies.js](https://github.com/DietrichGebert/ponytail/blob/main/scripts/check-rule-copies.js)
- Evidence of effect: an agentic benchmark, 39 tasks with 5 runs each against the same agent without the skill, reports lines of code, tokens, cost, time and hidden checks passed. [benchmarks/README.md](https://github.com/DietrichGebert/ponytail/blob/main/benchmarks/README.md)
- Lesson, versions: v4.8.0 shipped with every manifest stale at 4.7.0 together, so a test that only compared manifests with each other passed; the check now also compares them with the release tag. [check-versions.js](https://github.com/DietrichGebert/ponytail/blob/main/scripts/check-versions.js)
- Users' pains: a host's plugin API changed and the plugin silently did nothing ([#892](https://github.com/DietrichGebert/ponytail/issues/892), [#941](https://github.com/DietrichGebert/ponytail/issues/941), [#863](https://github.com/DietrichGebert/ponytail/issues/863)); worry that an always-on constraint lowers model quality ([#65](https://github.com/DietrichGebert/ponytail/issues/65), [#100](https://github.com/DietrichGebert/ponytail/issues/100)); a plugin built into Claude Code ran first and one of Ponytail's handlers, the one that feeds its sidebar, was skipped on the first prompt of every session, while its command hook ran ([#1186](https://github.com/DietrichGebert/ponytail/issues/1186); corrected in the sixth round, which had first read this as two third-party plugins in conflict).

### Compound Engineering

- Every's plugin for the loop of brainstorm, plan, work, review and "compound" (writing down what was learned), MIT, about 27,000 stars, pushed during this session. [Repository](https://github.com/EveryInc/compound-engineering-plugin), [README](https://github.com/EveryInc/compound-engineering-plugin/blob/main/README.md)
- Stack: thirty-six skills as Markdown under `skills/`, one per workflow, most with a `ce-` prefix; TypeScript on Bun for tests, release scripts and a small clean-up command; two npm dependencies. [skills/](https://github.com/EveryInc/compound-engineering-plugin/tree/main/skills), [package.json](https://github.com/EveryInc/compound-engineering-plugin/blob/main/package.json)
- Core requirement, lifecycle as a chain: each skill is a stage, and the stages hand off through files. `/ce-compound` writes learnings into `docs/solutions/`, which the next `/ce-plan` reads. A contract test fails when the documented hand-offs between skills and the skills themselves disagree. [README](https://github.com/EveryInc/compound-engineering-plugin/blob/main/README.md), [AGENTS.md](https://github.com/EveryInc/compound-engineering-plugin/blob/main/AGENTS.md)
- Core requirement, portability: it installs through each harness's native plugin manifest, and its repository now keeps only a `cleanup` command for "artifacts left by the retired converter and installer CLI". [AGENTS.md](https://github.com/EveryInc/compound-engineering-plugin/blob/main/AGENTS.md), [README](https://github.com/EveryInc/compound-engineering-plugin/blob/main/README.md)
- Testing: CI runs `claude plugin validate --strict` on both manifests, a type check, release-metadata validation, a pull request title check and the test suite. A pull request that changes skill behaviour runs an eval on every host CLI available and reports the results. [ci.yml](https://github.com/EveryInc/compound-engineering-plugin/blob/main/.github/workflows/ci.yml), [package.json](https://github.com/EveryInc/compound-engineering-plugin/blob/main/package.json), [AGENTS.md](https://github.com/EveryInc/compound-engineering-plugin/blob/main/AGENTS.md)
- Lesson, context limits: a `SKILL.md` must stay within Codex's 8,000-byte skill prompt budget, enforced by a test as a ratchet. [AGENTS.md](https://github.com/EveryInc/compound-engineering-plugin/blob/main/AGENTS.md)
- Users' pains: review agents hit the context limit ([#166](https://github.com/EveryInc/compound-engineering-plugin/issues/166)); `claude plugins update` served stale versions without saying so ([#270](https://github.com/EveryInc/compound-engineering-plugin/issues/270), open, and the README tells users to refresh the marketplace before updating); the output path for documents is not configurable ([#338](https://github.com/EveryInc/compound-engineering-plugin/issues/338), its most-upvoted issue, open).

### BMAD-METHOD

- A method of specialist agents and workflows for agile, AI-driven development, MIT, about 57,000 stars, pushed during this session. [Repository](https://github.com/bmad-code-org/BMAD-METHOD), [LICENSE](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/LICENSE)
- Stack: skills in the open Agent Skills format, grouped into modules under `skills/<module>/`; Python scripts that declare their own dependencies inline and run with `uv`; Python tooling for validation and tests. [pyproject.toml](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/pyproject.toml), [skills/](https://github.com/bmad-code-org/BMAD-METHOD/tree/main/skills)
- Core requirement, one front door: a single `bmad` agent is the entry point that coordinates setup and "what to run next", and the specialist skills sit behind it. [README](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/README.md)
- Distribution: the repository tree is what is installed, "not a distributable package". Users install through an `npx` installer, the Skills CLI, or native plugin marketplaces for Claude Code and Codex. The installer needs `uv` and Node.js 22 or later. [pyproject.toml](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/pyproject.toml), [README](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/README.md)
- Testing: one CI job runs every lint, validation and test through pre-commit. A deterministic validator checks thirteen structural rules per skill, and an LLM-read prompt covers the rest. [quality.yaml](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/.github/workflows/quality.yaml), [tools/skill-validator.md](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/tools/skill-validator.md)
- Lesson: version 7 rebuilt the method on the skills format, and the README still has to route users of the legacy version 6 installer. [README](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/README.md)
- Users' pains: a per-project install that users wanted global ([#1728](https://github.com/bmad-code-org/BMAD-METHOD/issues/1728), [#1852](https://github.com/bmad-code-org/BMAD-METHOD/issues/1852)); an installer that crashed ([#474](https://github.com/bmad-code-org/BMAD-METHOD/issues/474)); repeated requests for one more harness ([#285](https://github.com/bmad-code-org/BMAD-METHOD/issues/285), [#320](https://github.com/bmad-code-org/BMAD-METHOD/issues/320)).

### Spec Kit

- GitHub's toolkit for spec-driven development: a constitution, then specify, plan, tasks, implement and converge, MIT, about 157,000 stars, pushed three days before this session. [Repository](https://github.com/github/spec-kit), [README](https://github.com/github/spec-kit/blob/main/README.md)
- Stack: a Python command-line tool, `specify`, installed with `uv`, with eleven runtime dependencies. It copies Markdown command templates and shell scripts into the user's project for the chosen agent. [pyproject.toml](https://github.com/github/spec-kit/blob/main/pyproject.toml), [templates/commands/](https://github.com/github/spec-kit/tree/main/templates/commands)
- Core requirement, lifecycle as a chain: one command per stage, `/speckit-constitution` through `/speckit-converge`, each reading the file the stage before it wrote. Bug and assessment flows were added as further command families. [README](https://github.com/github/spec-kit/blob/main/README.md)
- Decision: it is not a plugin. It initialises a project with files, so its content lives in each user's repository and is extended through catalogs of extensions, presets and workflows. [README](https://github.com/github/spec-kit/blob/main/README.md), [repository root](https://github.com/github/spec-kit)
- Testing: `pytest`, a lint and dependency-audit workflow that runs `pip-audit`, markdown lint, and CodeQL. [lint.yml](https://github.com/github/spec-kit/blob/main/.github/workflows/lint.yml), [.github/workflows/](https://github.com/github/spec-kit/tree/main/.github/workflows)
- Users' pains: no easy way to update or refine an existing spec ([#1191](https://github.com/github/spec-kit/issues/1191), its most-upvoted issue); no workflow for debugging after implementation ([#442](https://github.com/github/spec-kit/issues/442)); several agents in one project ([#377](https://github.com/github/spec-kit/issues/377)); naming of branches and folders not configurable ([#407](https://github.com/github/spec-kit/issues/407)).

## The platform: Claude Code plugins

The owner fixed Claude Code as the target for `v1.0.0`, so its documentation is the reference for what a plugin may contain. It is not a peer.

- A plugin is a directory with default locations: `skills/<name>/SKILL.md`, `agents/`, `hooks/hooks.json`, `.mcp.json`, `bin/`, and an optional manifest at `.claude-plugin/plugin.json`. `commands/` still loads, but the reference says "Prefer `skills/` for new plugins". A `CLAUDE.md` at the plugin root is not loaded as context. [Plugin manifest reference](https://code.claude.com/docs/en/plugins-reference.md)
- Plugin skills are namespaced as `/plugin-name:skill-name`; the bare `/skill-name` also works unless another command uses that name. So a skill named `bonsai` in the plugin `bonsai` answers `/bonsai <arguments>`. [Skills](https://code.claude.com/docs/en/skills.md)
- A skill takes arguments through `$ARGUMENTS` and `argument-hint`, and `disable-model-invocation: true` makes it run only when the user types it. [Skills](https://code.claude.com/docs/en/skills.md)
- Context limits: the description of a skill is cut at 1,536 characters in the listing; the listing as a whole has a budget of 1% of the context window, and descriptions are dropped when it overflows; after compaction an invoked skill is re-attached with its first 5,000 tokens, within a shared 25,000 tokens. [Skills](https://code.claude.com/docs/en/skills.md)
- Hooks: a plugin's `hooks/hooks.json` is active while the plugin is enabled. Events include `SessionStart`, `UserPromptSubmit`, `PreToolUse` (which can block a tool call), `PostToolUse`, `SubagentStart`, `Stop` and `PreCompact`. Hook commands get `CLAUDE_PLUGIN_ROOT`, `CLAUDE_PLUGIN_DATA` and `CLAUDE_PROJECT_DIR`. [Hooks](https://code.claude.com/docs/en/hooks.md), [Plugin manifest reference](https://code.claude.com/docs/en/plugins-reference.md)
- Distribution: a git repository with `.claude-plugin/marketplace.json` is a marketplace. Users run `claude plugin marketplace add <owner>/<repo>` and install the plugin by name. [Plugin marketplaces](https://code.claude.com/docs/en/plugin-marketplaces.md)
- Validation: "`claude plugin validate` is the authoritative check for a manifest." It warns about a `CLAUDE.md` at the plugin root, and when a marketplace entry and `plugin.json` both set a version. [Plugin manifest reference](https://code.claude.com/docs/en/plugins-reference.md), [Marketplace reference](https://code.claude.com/docs/en/plugins/marketplace-reference.md)
- Subagents: a subagent "doesn't see your conversation history, the skills you've already invoked, or the files Claude has already read". A `SubagentStart` hook can add context to it through a JSON field. [Subagents](https://code.claude.com/docs/en/sub-agents.md), [Hooks](https://code.claude.com/docs/en/hooks.md)
- Gating a command without reading input: a hook's `if` field takes a permission pattern such as `"Bash(git *)"`, and a `PreToolUse` hook can answer `ask`. The filter "is best-effort", and the documentation says to use the permission system to enforce a rule. Hooks can also be declared in a skill's frontmatter. [Hooks](https://code.claude.com/docs/en/hooks.md), [Skills](https://code.claude.com/docs/en/skills.md)
- Shells: shell hooks run in `sh` on macOS and Linux, and in Git Bash on Windows or PowerShell when Git Bash is missing. Claude Code requires a shell and lists no other runtime. [Hooks](https://code.claude.com/docs/en/hooks.md), [Setup](https://code.claude.com/docs/en/setup.md)
- Packages: a plugin root that holds a `package.json` and a lockfile gets a package install when the plugin is installed. [Plugin loading](https://code.claude.com/docs/en/plugins/loading.md)
- Evals: `claude plugin eval` runs cases from the plugin's `evals/` directory, each a prompt with graders, three times by default, against a baseline without the plugin, using the user's own credentials. [Plugin evals](https://code.claude.com/docs/en/plugin-evals.md)
- Bundled commands: Claude Code ships `/code-review`, `/security-review`, `/ship`, `/plan` and `/simplify`. [Commands](https://code.claude.com/docs/en/commands.md)

## Synthesis

### 1. Where do the peers converge?

- **The product is Markdown.** All six ship their behaviour as Markdown instructions, five of them as `SKILL.md` folders and the sixth, Spec Kit, as command templates. Code exists to deliver, check or support that text.
- **The repository is the package.** Superpowers, Impeccable, Ponytail and Compound Engineering each carry `.claude-plugin/plugin.json` and `marketplace.json`, so installing from the GitHub repository needs no registry. BMAD says the same of its tree in words.
- **A session-start hook is the bootstrap.** The three inspirations all register `SessionStart`. Superpowers states that without it the skills are inert.
- **Skills are harness-neutral and adapters are thin.** Superpowers ("skills name actions, not tools"), Ponytail ("Keep adapters thin") and Compound Engineering (native manifests, converter retired) keep one copy of the skills. Impeccable generates per-harness copies instead and pays for it with a build step, tracked generated output and a CI check.
- **Tests come in two tiers.** Deterministic checks run on every pull request: manifest validation, skill structure and size, version consistency, hook tests. LLM-backed behaviour evals exist in five of the six and are kept out of pull request CI because they are slow, cost money and run agents in permissive modes.
- **Skill size is budgeted and enforced by a test.** Superpowers caps a skill at 20,000 bytes and Compound Engineering at 8,000; both move rarely needed text into reference files.
- **One version, many files, checked by a script.** Superpowers, Ponytail and Compound Engineering each guard it, and Ponytail does so because a release shipped stale.

### 2. Where does the brief's proposal diverge, and is that justified?

The brief proposed no language or runtime. It proposed a shape: "skills, hooks, and tools" in a plugin, started as `/bonsai <workflow> [argument]`.

- **Skills, hooks and a plugin match the peers.** No divergence.
- **`/bonsai <workflow>` diverges from four of the six and matches Impeccable.** Compound Engineering, Spec Kit, Ponytail and BMAD give each workflow its own command (`/ce-plan`, `/speckit-plan`, `/ponytail-review`). Impeccable routes 24 verbs through one skill. The divergence is justified, with one condition. It is justified because Claude Code supports it directly (a skill `bonsai` in plugin `bonsai` answers `/bonsai`), because it gives the "one coherent system" the owner chose a single visible front door, as BMAD's `bmad` agent does, and because one entry keeps the skill listing small. The condition is that the router stays small and each workflow lives in its own file, read only when it runs, as Impeccable's `reference/<verb>.md` does. A single large skill would be cut at 5,000 tokens after compaction.
- **A single front door must not be the only door.** Superpowers' whole method depends on the agent choosing a skill by itself from its description, and a router that only the user can call would lose that. What the peers imply: the workflows should be reachable both by the user through `/bonsai <workflow>` and by the agent through their own descriptions.
- **"Tools" should mean scripts, not an engine.** Impeccable's Rust engine is the outlier among the six. It buys real capability, a detector that runs without a model, and it costs a 10-minute test run and four release tracks. The install failures that fill its top issues belong to its own installer, which downloads and verifies a skill bundle, and not to the engine. For Bonsai the peers imply plain scripts shipped inside the plugin, with nothing to download or compile at install time. A capability that truly needs an engine is an extension to decide on later, with its own evidence.
- **The open choice of runtime for hooks and scripts.** Superpowers uses POSIX shell with a Windows wrapper and no dependencies; Ponytail uses Node with no packages; BMAD uses Python through `uv`. All three work. The peers' convergence is on the constraint, not the language: no install step, no third-party packages, a timeout on every hook, and a Windows path that is tested. The ADR chooses the language against that constraint.
- **Replacing three plugins is wider than any one peer.** No peer covers process, design and code economy together, and none covers security audit or post-release maintenance as a first-class stage. This is the gap the owner named, and the research confirms it is real: the three inspirations each stay in one lane. It is also the main risk, because Impeccable alone is a large product.

### 3. Which guarantees do the peers treat as non-negotiable?

- **The agent never destroys the user's work without asking.** Superpowers measured and fixed a deletion of uncommitted files, and now asks before removing a worktree. Impeccable ranks data loss as severity 1.
- **Installing works, and a failed hook never breaks a session.** Impeccable treats a broken install as severity 1, and its most-upvoted issues show why. Impeccable and Ponytail set a timeout on every hook; Superpowers sets none. Ponytail and Superpowers test their hooks on Windows.
- **The cost in context is bounded and checked.** Size budgets are enforced by tests, and users report slowness and worry about model quality when always-on text grows.
- **A change to behaviour comes with evidence.** Superpowers and Compound Engineering both require an eval for a skill change, and Ponytail publishes a benchmark against the same agent without the skill.
- **Nothing leaves the machine unless the user sets it up.** Ponytail's webhook is off by default and its token stays in the keychain.
- **What is released is what is installed.** Versions agree across every manifest and with the tag, and Compound Engineering has to tell users how to avoid a stale update.

### 4. What is core, and what is an extension?

- **Core:** the skills for the main loop (shape the idea, plan, build, review, finish); a session-start bootstrap; the repository as a Claude Code marketplace; deterministic checks of manifests, skills, hooks and versions in CI.
- **Extension:** adapters for other harnesses; anything with a user interface of its own, such as Superpowers' visual brainstorming server and Impeccable's live mode and browser extension; compiled engines; installers and command-line tools (Spec Kit's `specify`, BMAD's `npx` installer, Impeccable's CLI); ledgers, webhooks and status lines; catalogs of third-party modules; published benchmarks.

For Bonsai this draws the line for `v1.0.0`: the full lifecycle in skills, hooks and scripts in Claude Code is core. Marketplace listings, other harnesses and anything that needs a compiled engine or a user interface come after, which agrees with what the owner said about marketplaces and harnesses.

## Quality gates (named, not installed)

The emerging stack is Markdown skills, JSON manifests and small hook scripts, so the gates are those the peers run on the same material. The ADR fixes the script language; the gates that depend on it are marked.

- **Manifest validation:** `claude plugin validate --strict` on `plugin.json` and `marketplace.json`. [Compound Engineering package.json](https://github.com/EveryInc/compound-engineering-plugin/blob/main/package.json), [its ci.yml](https://github.com/EveryInc/compound-engineering-plugin/blob/main/.github/workflows/ci.yml), [Plugin manifest reference](https://code.claude.com/docs/en/plugins-reference.md)
- **Skill structure and size:** frontmatter present and valid, every referenced file exists, each `SKILL.md` under a byte budget. [superpowers test-skill-size.sh](https://github.com/obra/superpowers/blob/main/tests/skill-size/test-skill-size.sh), [BMAD skill-validator.md](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/tools/skill-validator.md)
- **Version consistency:** every file that carries the version agrees, and on a release the version equals the tag. [Ponytail check-versions.js](https://github.com/DietrichGebert/ponytail/blob/main/scripts/check-versions.js), [superpowers .version-bump.json](https://github.com/obra/superpowers/blob/main/.version-bump.json)
- **Hook tests, including Windows:** each hook is run with sample input and its output checked. [Ponytail test.yml](https://github.com/DietrichGebert/ponytail/blob/main/.github/workflows/test.yml), [superpowers tests/hooks](https://github.com/obra/superpowers/tree/main/tests/hooks)
- **Formatter and linter for the scripts** (depends on the language): ShellCheck and `shfmt` for shell. [superpowers lint-shell.sh](https://github.com/obra/superpowers/blob/main/scripts/lint-shell.sh)
- **Test runner** (depends on the language): shell test scripts in Superpowers, `node --test` in Ponytail, `pytest` in BMAD and Spec Kit. [superpowers docs/testing.md](https://github.com/obra/superpowers/blob/main/docs/testing.md), [Ponytail package.json](https://github.com/DietrichGebert/ponytail/blob/main/package.json), [BMAD pyproject.toml](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/pyproject.toml)
- **Markdown lint:** Spec Kit and BMAD both lint their Markdown. [Spec Kit repository root](https://github.com/github/spec-kit), [BMAD pyproject.toml](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/pyproject.toml)
- **Dependency audit:** `pip-audit` in Spec Kit and `bun audit` in Impeccable. With no third-party packages, as in Superpowers, the audit reduces to keeping GitHub Actions pinned and updated. [Spec Kit lint.yml](https://github.com/github/spec-kit/blob/main/.github/workflows/lint.yml), [Impeccable package.json](https://github.com/pbakaus/impeccable/blob/main/package.json)
- **Static analysis:** CodeQL, which Spec Kit runs. [Spec Kit workflows](https://github.com/github/spec-kit/tree/main/.github/workflows)
- **Generated output matches its source:** `git diff --exit-code` after the build in Impeccable, and a copies check in Ponytail. It applies only if Bonsai generates files. [Impeccable ci.yml](https://github.com/pbakaus/impeccable/blob/main/.github/workflows/ci.yml), [Ponytail check-rule-copies.js](https://github.com/DietrichGebert/ponytail/blob/main/scripts/check-rule-copies.js)
- **Behaviour evals, outside pull request CI:** real agent sessions graded against scenarios, run before a release and when a skill's behaviour changes. [superpowers docs/testing.md](https://github.com/obra/superpowers/blob/main/docs/testing.md)

## Sources and their limits

- Every host needed was reachable: `api.github.com` through `gh`, and `code.claude.com`. No waiver was needed and none was asked for.
- The peers were read through their repositories, not by installing or running them. Claims about behaviour come from their own documents, tests and release notes.
- Issue rankings are GitHub's search sorted by thumbs-up reactions on 2026-12-27; they show what users upvoted, not how often a problem occurs.
- Not opened, so no claim rests on them: Impeccable's `docs/ENGINE.md` and its website; Superpowers' separate evals repository; the Claude Code pages for hosting a marketplace and publishing a plugin; the full text of most skills in every peer.
- Uncertain as a result: how much of Impeccable's value sits in its engine and not in its skill text. That decides how much design capability Bonsai can offer with skills and scripts alone, and the ADR records it as an open risk.
- The challenge pass on ADR-0001, run by a fresh agent on 2026-12-27, opened further Claude Code pages (subagents, plugin evals, commands, plugin loading, the marketplace and command-line references) and re-read the three inspirations' skills and hooks. Its corrections are folded in above: the attribution of Impeccable's install failures, the hook timeouts, and the added platform facts.
- Nothing about the platform was run in a live session. The behaviour of hooks, of the bare `/bonsai` command and of `claude plugin eval` is taken from the documentation.

## Second round, after the owner's reply at Gate 1

The owner did not approve Gate 1. They asked for a bird's-eye view of what end to end means for Bonsai, with the peers mapped onto it, and for an account of what makes Impeccable's design experience work, including its telemetry. Their words are in `scaffold/session/brief.md`. These notes were added on 2026-12-27 from sources opened then.

### What end to end means for Bonsai

End to end runs from an idea in someone's head to released software that is being kept healthy, with what was learned feeding the next idea. For a developer working with a coding agent it is four nested loops and a set of concerns that cut across them. This map is a synthesis, not a peer's claim; the peer facts are in the table under it.

- **Product loop**, per product or quarter: (1) ideate, (2) research the market and users, (3) define the product, (4) prioritise into a roadmap.
- **Feature loop**, per change: (5) specify, (6) design the experience, (7) design the system, (8) plan, then the inner loop, then (13) review and (14) integrate through commits, a pull request, CI and review feedback.
- **Inner loop**, per task: (9) implement, (10) run and verify, (11) debug, (12) simplify.
- **Release and upkeep loop**, per release and ongoing: (15) release, (16) deploy and operate, (17) triage what comes back, (18) maintain dependencies, security and debt, (19) learn from it.
- **Across all of them:** (20) project setup and standing context, (21) orchestration of subagents, parallel work, worktrees and session hand-offs, (22) specialist quality passes such as security, performance and accessibility, (23) help, health checks and skill authoring.

### The peers on that map

Skill and command names as each peer ships them. Sources: [superpowers skills](https://github.com/obra/superpowers/tree/main/skills), [Impeccable command metadata](https://github.com/pbakaus/impeccable/blob/main/skill/scripts/command-metadata.json), [Ponytail skills](https://github.com/DietrichGebert/ponytail/tree/main/skills), [Compound Engineering guides catalog](https://github.com/EveryInc/compound-engineering-plugin/blob/main/docs/guides/README.md), [BMAD README](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/README.md) and [its method skills](https://github.com/bmad-code-org/BMAD-METHOD/tree/main/skills/method), [Spec Kit README](https://github.com/github/spec-kit/blob/main/README.md), [Claude Code commands](https://code.claude.com/docs/en/commands.md).

| Stage | superpowers | Impeccable | Ponytail | Compound Engineering | BMAD | Spec Kit | Claude Code bundled |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 Ideate | brainstorming | | | ce-ideate | analyst | assess-intake | |
| 2 Research | | | | ce-pov, ce-bakeoff | analyst | assess-research | |
| 3 Define product | | init | | ce-strategy | pm | constitution, assess-define, assess-shape, assess-decide | |
| 4 Roadmap | | | | ce-strategy | po | | |
| 5 Specify | brainstorming | | | ce-brainstorm, ce-doc-review | pm | specify, clarify, checklist | |
| 6 Design the experience | | shape and 17 refinement commands, live, generate | | ce-prototype, ce-polish | ux-designer | | /design, /motion |
| 7 Design the system | | | | ce-plan, ce-bakeoff | architect | plan | /plan |
| 8 Plan | writing-plans | | | ce-plan | po | tasks, analyze | /plan |
| 9 Implement | executing-plans, subagent-driven-development, test-driven-development | | ponytail | ce-work | dev, bmad-build, bmad-build-auto | implement | /batch |
| 10 Run and verify | verification-before-completion | audit, the detector hook | | ce-test-browser, ce-dogfood | bmad-walkthrough | converge | /verify, /run |
| 11 Debug | systematic-debugging | | | ce-debug | | bug-assess, bug-fix, bug-test | |
| 12 Simplify | | distill | ponytail-review | ce-simplify-code | | | /simplify |
| 13 Review | requesting-code-review, receiving-code-review | critique, audit | ponytail-review | ce-code-review | bmad-code-review | analyze | /code-review, /security-review |
| 14 Integrate | finishing-a-development-branch, using-git-worktrees | | ponytail-task-to-pr | ce-commit, ce-commit-push-pr, ce-babysit-pr, ce-resolve-pr-feedback | | | /ship, /steward |
| 15 Release | | | | | | | |
| 16 Deploy and operate | | | | ce-product-pulse | | | |
| 17 Triage | | | | ce-sweep, ce-riffrec-feedback-analysis | | bug-assess | |
| 18 Maintain | | harden, optimize | ponytail-audit, ponytail-debt | ce-optimize | | | |
| 19 Learn | | document, extract | | ce-compound, ce-retro | bmad-retrospective | | |
| 20 Setup and context | using-superpowers | init, document, doctor | the always-on ruleset | ce-setup | bmad, bmad-project-context | the `specify` tool, constitution | /doctor |
| 21 Orchestration | dispatching-parallel-agents, subagent-driven-development, using-git-worktrees | five subagents | the subagent hook | lfg, afg, ce-worktree, ce-handoff | bmad, bmad-loop | workflows | /batch, /loop |
| 22 Specialist passes | | accessibility and performance inside audit, clarify for interface copy | | ce-noslop for prose | a test-architecture module | checklist | /security-review |
| 23 Help and authoring | writing-skills, diagnosing-superpowers | hooks, doctor | ponytail-help, ponytail-gain | ce-help, ce-retune, wtf, ce-explain | toolsmith, bmad-eval | extensions, presets | /eval-builder |

What the map shows:

- **The peers pile up in the middle.** Specify, plan, implement, review and integrate each have a skill in four or more of the seven columns. This is where the three inspirations overlap and where one set of conventions pays most.
- **Release is empty in every column.** No peer has a skill for versioning, a changelog, a tag and a release. The owner named release and post-release maintenance as thin, and the map confirms it for all six peers, not only the three inspirations.
- **Security audit exists only as Claude Code's `/security-review`,** which covers the branch's diff. No peer audits a whole project or one file.
- **The upkeep loop is covered by fragments.** Ponytail has an audit and a debt ledger, Compound Engineering has feedback sweeps and a usage report, and nothing ties triage, dependency updates and debt together.
- **The richest peers have 24 to 36 skills.** Impeccable has 24 commands and Compound Engineering 36 skills. Superpowers has 15 and gets its reach from skills the agent picks up by itself. None of them limits the count; they limit the size of each.
- **Two kinds of skill recur.** Loop-level skills that carry a change through several stages (`ce-work`, `lfg`, `bmad-build`, Spec Kit's chain), and technique skills that apply inside any stage (`test-driven-development`, `systematic-debugging`, `verification-before-completion`, `ce-simplify-code`).

### What makes Impeccable's design experience work

Read from Impeccable's own repository. Its engine documentation, which the first round had not opened, was read this time.

- **Telemetry is one narrow thing: the record of which visual directions were shown and which was picked.** "When a new design starts, the skill fetches a set of visual directions from the impeccable.style catalog. With telemetry on, it also records anonymously which directions were shown and which one you picked, which is how the catalog learns what works." It sends the ids of the templates shown and picked, the design card picked, the kind of page and a random key, and never code, files or project names. [README](https://github.com/pbakaus/impeccable/blob/main/README.md), [usage_question.rs](https://github.com/pbakaus/impeccable/blob/main/crates/context/src/usage_question.rs), [telemetry.rs](https://github.com/pbakaus/impeccable/blob/main/crates/context/src/telemetry.rs)
- **The question about telemetry is also the gate to the catalog.** "Your agent asks you once, the first time a new design reaches for the catalog, and nothing is fetched or sent until you answer". The README adds that opting out "costs nothing: new designs still get catalog directions". So what changes when a person answers is that catalog directions start arriving; the benefit comes from the catalog, and telemetry is how the catalog is ranked for everyone. [README](https://github.com/pbakaus/impeccable/blob/main/README.md), [telemetry.rs](https://github.com/pbakaus/impeccable/blob/main/crates/context/src/telemetry.rs)
- **Separately from telemetry, an account adds a taste profile:** "the person's own standing design preferences, read from their Impeccable account", given to the agent as data. A signed-in user can also sync DESIGN.md. [taste.rs](https://github.com/pbakaus/impeccable/blob/main/crates/context/src/taste.rs), [docs/RUNTIME-ENV.md](https://github.com/pbakaus/impeccable/blob/main/docs/RUNTIME-ENV.md)
- **The experience rests on six mechanisms, and the skill text is only one of them.**
  1. *Standing design context.* PRODUCT.md "owns product truth", DESIGN.md "owns durable visual decisions", and a surface brief holds the strategy for one screen. [new-work.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/new-work.md)
  2. *A hosted catalog of visual "worlds" and a picker.* A new design is dealt a hand of directions from the catalog, shown on a decision page served locally, and the pick is recorded. [new-work.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/new-work.md), [concept_seed.rs](https://github.com/pbakaus/impeccable/blob/main/crates/context/src/concept_seed.rs), [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)
  3. *A detector that needs no model.* A rule engine with a text engine, a static HTML engine with its own parser and cascade, and a URL engine that drives Chrome. A hook runs it on every direct edit to an interface file, where "per-edit scans flag immediate mechanical defects (broken images, overflow, contrast failures, gradient text, glow shadows, design-system drift)". [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md), [reference/hooks.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/hooks.md)
  4. *Comp-led building.* An approved mock is "a measured contract", checked by engine verbs that compare the built page with it and match fonts. [new-work.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/new-work.md), [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)
  5. *Live mode.* A local server and in-page script let the user select an element in the browser and generate variants. [command metadata](https://github.com/pbakaus/impeccable/blob/main/skill/scripts/command-metadata.json), [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)
  6. *A finish review by subagents* against the direction, the comp and a quality bar. [new-work.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/new-work.md), [plugin/agents](https://github.com/pbakaus/impeccable/tree/main/plugin/agents)
- **The engine is open and built to be reused.** "Everything is in this repo, Apache-2.0, and builds offline from source." A rule pack "is how a crate that depends on this workspace adds rules of its own without forking it", and "a downstream workspace can depend on the `impeccable` and `impeccable-common` packages from this repository at the same Git tag and build its own binary". The launcher beside the skill "finds or downloads one static binary per platform". [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)
- **The catalog is not in the repository.** It is served by impeccable.style, and the engine fetches from that service. Its content and its ranking are what cannot be copied.

What a similar experience would take in Bonsai, mechanism by mechanism:

| Mechanism | What Bonsai would need | Kind of work |
| :--- | :--- | :--- |
| Standing design context | Design documents in the user's repository, named in the session-start text | Skills only |
| Catalog and picker | A catalog of directions with reference images, a way to show a hand and take a pick, and a local record of picks. A catalog that learns from many users needs a service and users, which Bonsai does not have | Content to curate, plus a small tool |
| Detector on every edit | Impeccable's engine, pinned and fetched, or built from its source with Bonsai's own rule pack; a hook on interface edits and one at stop; a file of ignores | A compiled engine and its delivery |
| Comp-led building | The same engine's verbs | Comes with the engine |
| Live mode | The engine's local server and browser script | Comes with the engine; the largest part to carry |
| Finish review | Subagent prompts | Skills only |
| Taste across projects | A local preferences file read at the start of design work | Skills and one file |

### Where hooks and tools earn a place

The owner's rule: minimal, but present where they earn a place. What the peers' hooks and tools have in common is that each does something an instruction cannot guarantee.

- A **hook** earns its place when something must happen at a moment the agent does not choose, whether or not it remembers: at session start, when a subagent starts, on every edit, before a destructive command, when the agent stops.
- A **tool** earns its place when the answer must be the same every time or would cost a model more to produce than a program: scanning files for defects, measuring a page against a mock, collecting marked shortcuts, working out what changed.

| Candidate | Peer that has it | Earns a place when |
| :--- | :--- | :--- |
| Session-start text | superpowers, Impeccable, Ponytail | Always: without it the skills are inert |
| Subagent-start text | Ponytail | Always: subagents see nothing else |
| Ask before destructive git commands | none; superpowers does it by instruction | Always: it is the backstop for the no-deletion guarantee |
| Detector on interface edits, and a pass at stop | Impeccable | If the engine is adopted |
| Tracking a mode the user switched | Ponytail | Only if Bonsai has levels |
| Scope resolver, document index, debt collector | Ponytail's debt ledger; otherwise new | Always: small and deterministic |
| The detector itself | Impeccable | If the engine is adopted |
| Version and changelog helper | none | With the release workflow |

## Third round, after the owner's three choices

On 2026-12-27 the owner chose a layered catalog of skills with no cap, the recommended reach for `v1.0.0` with deploy-and-operate, scheduled autonomous runs and developer-platform support on the later roadmap, and an engine of Bonsai's own with Impeccable's design as a reference. Their words are in `scaffold/session/brief.md`.

This supersedes two positions taken in the first synthesis: that "tools" should mean scripts and not an engine, and that nothing should be downloaded when the plugin is installed or run. Both were this research's reading of the peers. The owner has decided otherwise for the engine, and the reasons the first synthesis gave now become the engine's risks to manage, not reasons against it.

### How the one peer with an engine builds and ships it

Impeccable is the only one of the six peers with a compiled engine, so it is the evidence for this part of the stack.

- **One static binary per platform, started by a shell launcher.** "Every command the skill text runs is `{{scripts_path}}/impeccable <verb>`. The launcher … finds or downloads one static binary per platform and execs it. … There is no Node at runtime." [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)
- **It was a set of Node scripts first.** The behaviour tests are "frozen JS behavior: they were recorded from the Node scripts … before those left the tree with the launcher swap", and they are "the behavior contract the engine binary is held to". [tests/oracle/README.md](https://github.com/pbakaus/impeccable/blob/main/tests/oracle/README.md)
- **Rust, with few dependencies.** A Cargo workspace on the stable toolchain with the `wasm32-unknown-unknown` target; the shared dependencies are `serde`, `serde_json`, `thiserror`, `regex` and `once_cell`; the release profile uses full link-time optimisation and strips the binary. [Cargo.toml](https://github.com/pbakaus/impeccable/blob/main/Cargo.toml), [rust-toolchain.toml](https://github.com/pbakaus/impeccable/blob/main/rust-toolchain.toml)
- **The same rule logic compiles to WebAssembly** for checks that run inside a page, in the browser extension and in live mode. [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)
- **Five release targets:** macOS on Apple silicon and on Intel, Linux on x64 and on ARM64 built against musl, and Windows on x64, which goes through a code-signing job of its own. [release-engine.yml](https://github.com/pbakaus/impeccable/blob/main/.github/workflows/release-engine.yml)
- **Downloads are verified against checksums committed beside the launcher,** "never against anything published beside the binary". The launcher tries, in order, an explicit override, a binary beside it, one in the user's home, a version-pinned cache, and then the download. [skill/scripts/impeccable](https://github.com/pbakaus/impeccable/blob/main/skill/scripts/impeccable)
- **The launcher's hot path is kept cheap,** because "hooks run this launcher on every edit and turn end, and every process it starts before the engine costs real time on a busy Windows machine". [skill/scripts/impeccable](https://github.com/pbakaus/impeccable/blob/main/skill/scripts/impeccable)
- **Releases are ordered and gated.** The engine is released first, its checksums are recorded and committed, and the skill and command-line releases are gated on that engine release existing. [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)
- **Tests:** `cargo nextest` and doc tests on Linux and Windows, `cargo check --all-targets`, a check that `Cargo.lock` matches the manifests, and the oracle replayed against a release build. On macOS only type-checking and a few tests run, and "a green macOS job does not mean the full suite passed there". [ci.yml](https://github.com/pbakaus/impeccable/blob/main/.github/workflows/ci.yml), [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)
- **Its local servers are hand-built** on a small HTTP core of its own, after a third-party server crate "could leave part of a browser's connection burst unanswered". [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)
- **It can be reused instead of rebuilt.** A downstream workspace can depend on its crates "at the same Git tag" and add a rule pack. The owner chose an engine of Bonsai's own; this path is recorded as the alternative. [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)

### What the platform offers an engine

- A plugin's `bin/` directory: "Files here are on the Bash tool's `PATH` while the plugin is enabled, so Claude runs them as bare commands." Claude.ai and Cowork do not install a plugin that has this directory. [Plugin manifest reference](https://code.claude.com/docs/en/plugins-reference.md)
- A `PreToolUse` hook receives the tool's input, for a shell command as `tool_input.command`, and may answer `ask`. [Hooks](https://code.claude.com/docs/en/hooks.md)
- Hook commands receive `CLAUDE_PLUGIN_ROOT`, `CLAUDE_PLUGIN_DATA` and `CLAUDE_PROJECT_DIR`; commands the agent runs through its shell tool do not. [Plugin manifest reference](https://code.claude.com/docs/en/plugins-reference.md)
- A plugin root with a `package.json` and a lockfile gets a package install when the plugin is installed, which is another way to deliver a per-platform binary and needs a package manager on the user's machine. [Plugin loading](https://code.claude.com/docs/en/plugins/loading.md)

### What this implies for Bonsai's engine

1. **Rust is the choice the evidence supports.** The owner's reference is a Rust workspace under the licence Bonsai uses, so its design can be followed closely and its code adapted with notices where that helps. It gives one static binary with no runtime, which matters because Claude Code guarantees none, and Impeccable itself moved from Node scripts to this.
2. **One engine should hold every deterministic tool,** not only design checks. With a binary present, the hooks can read their input properly, so the guard against destructive commands can look at the actual command and at whether work would be lost. The small shell scripts the first synthesis proposed become engine verbs, and shell shrinks to a launcher.
3. **Delivery is the risk to design for.** Impeccable's most-upvoted issues are failed downloads, and its answers are the ones to copy: checksums committed in the plugin, releases ordered so that an asset exists before anything points at it, and a launcher that never downloads on a hot path.
4. **A missing engine must degrade, not block.** Skills still load without it, so a workflow can carry on as guidance and say what it skipped.
5. **The catalog cannot be copied.** Impeccable's is hosted. Bonsai's would ship as files in the plugin and be curated release by release, with picks recorded on the user's machine.

### Quality gates the engine adds (named, not installed)

- **Formatter:** `rustfmt`, as `cargo fmt --check`. [rustfmt](https://github.com/rust-lang/rustfmt)
- **Linter:** Clippy with warnings as errors. [Clippy](https://doc.rust-lang.org/clippy/)
- **Type checking and build:** `cargo check --all-targets --locked`, which also fails when `Cargo.lock` is stale, as Impeccable checks. [Impeccable ci.yml](https://github.com/pbakaus/impeccable/blob/main/.github/workflows/ci.yml)
- **Tests:** `cargo nextest` with doc tests, as Impeccable runs. [Impeccable ci.yml](https://github.com/pbakaus/impeccable/blob/main/.github/workflows/ci.yml), [nextest](https://nexte.st/)
- **Behaviour goldens:** every verb's output pinned for a set of cases, as Impeccable's oracle does. [tests/oracle/README.md](https://github.com/pbakaus/impeccable/blob/main/tests/oracle/README.md)
- **Dependency audit:** `cargo-deny`, for advisories and licences. [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
- **Static analysis:** CodeQL, which has built-in queries for Rust. [CodeQL Rust queries](https://docs.github.com/en/code-security/reference/code-scanning/codeql/codeql-queries/rust-built-in-queries)
- **Release check:** every platform's binary exists and matches the committed checksum before a plugin version that names it is published. [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)

Not opened in this round: Impeccable's rule sources themselves, so the number of rules and how each is written is not known; the size of its binaries; and its bundle-signing document.

### Added by the second challenge pass, and checked

A fresh agent challenged the engine decision on 2026-12-27. These facts are its, each re-read here before use.

- **Size of Impeccable's engine by part,** as megabytes of Rust source in each crate: the rule logic (`core`) 3.9, the command-line router 2.4, context and the catalog roll 1.6, live mode 1.5, the rendered-page engine (`browser`) 1.3, the static HTML engine 1.3, accounts 1.2, the detector 0.8, the hook 0.6, mock measurement (`comp`, `comp-verbs`) 0.8. Live mode is the fourth-largest part, not the largest, which an earlier note here implied. [Repository tree](https://github.com/pbakaus/impeccable/tree/main/crates)
- **63 rules** in its registry. [antipatterns.json](https://github.com/pbakaus/impeccable/blob/main/crates/live/assets/antipatterns.json)
- **Its HTML, CSS and image work uses third-party crates:** `html5ever`, `scraper`, `selectors` and `cssparser` in the static engine; `tungstenite`, `png` and `image` in the rendered-page engine. The five shared dependencies noted above are only the workspace-wide ones. [crates/html/Cargo.toml](https://github.com/pbakaus/impeccable/blob/main/crates/html/Cargo.toml), [crates/browser/Cargo.toml](https://github.com/pbakaus/impeccable/blob/main/crates/browser/Cargo.toml)
- **The Rust engine first landed on 2026-09-04,** as "one binary replaces every script and the JS detector", and about 2,570 commits have touched `crates/` since. [Commit history of crates/](https://github.com/pbakaus/impeccable/commits/main/crates)
- **Its binaries are 25 to 31 MB each** in release `engine-v0.1.57`. [Releases](https://github.com/pbakaus/impeccable/releases)
- **Platform facts it added:** a plugin's `bin/` directories "come after the user's own `PATH` entries"; exit code 2 from a `Stop` hook "prevents Claude from stopping"; a command hook's default timeout is 600 seconds; the manifest's `engines` field states the Claude Code versions a plugin works on; eval runs get a temporary home and "don't stop to ask for permission". [Plugin components](https://code.claude.com/docs/en/plugins/components.md), [Hooks](https://code.claude.com/docs/en/hooks.md), [Plugin manifest reference](https://code.claude.com/docs/en/plugins-reference.md), [Plugin evals](https://code.claude.com/docs/en/plugin-evals.md)
- **Not verified by anyone:** whether a downloaded, unsigned binary runs on macOS without a system prompt; whether a hook's `ask` still prompts in the most permissive mode; whether Chrome starts from the agent's sandboxed shell. The ADR lists these to be proven in the first phase.

## Fourth round, after the second presentation of Gate 1

The owner accepted the engine's size as a risk and asked three things: what a catalog service and telemetry would cost in the first public release, how the skills should be named, and how the gap left by image generation can be closed. Their words are in `scaffold/session/brief.md`. Added on 2026-12-27.

### What a catalog service and telemetry would cost

Three levels are possible, and they differ far more in obligations than in money.

- **Level 0, the catalog ships inside the plugin.** No service. Picks are recorded on the user's machine. Running cost: none.
- **Level 1, the catalog is published on its own and fetched.** It could then grow between plugin releases and hold large reference images without growing the plugin. Static hosting costs nothing at this scale: GitHub Pages allows a published site of up to 1 GB with "a soft bandwidth limit of 100 GB per month", and Cloudflare R2's free tier is 10 GB of storage with free egress. [GitHub Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits), [R2 pricing](https://developers.cloudflare.com/r2/pricing/)
- **Level 2, opt-in telemetry and a catalog that learns.** This needs an endpoint that receives each pick, a store, and a job that turns counts into the weights the catalog deals by. On Cloudflare the free plan covers 100,000 requests a day and 100,000 database rows written a day; the paid plan has "a minimum charge of $5 USD per month" and includes 10 million requests a month. A pick is a rare event, one per new design, so this stays free until Bonsai has a very large number of users and costs $5 a month after that. [Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/), [D1 pricing](https://developers.cloudflare.com/d1/platform/pricing/)

What level 2 costs that is not money, with Impeccable's design as the reference for each:

- **A consent flow.** Impeccable's agent asks once, before anything is fetched or sent, offers "Show me what you'd share first", and honours `DO_NOT_TRACK` and a per-project switch. [README](https://github.com/pbakaus/impeccable/blob/main/README.md), [usage_question.rs](https://github.com/pbakaus/impeccable/blob/main/crates/context/src/usage_question.rs)
- **A network client in the engine,** with a time budget (Impeccable allows 4 seconds for its API calls), an offline path and a local ledger of what was sent. [telemetry.rs](https://github.com/pbakaus/impeccable/blob/main/crates/context/src/telemetry.rs)
- **The service itself:** its code, its deployment, its secrets, and protection against false picks, since anyone can post to a public endpoint and skew a ranking.
- **A published privacy statement and someone answerable for it.** Impeccable keeps a privacy page listing exactly what is sent. [README](https://github.com/pbakaus/impeccable/blob/main/README.md)
- **A changed promise.** Product guarantee 4 would read "nothing leaves without the user's say-so, and only what is listed" instead of "nothing leaves".

What it buys: a ranking of directions by what users pick. A ranking needs volume. With few users at a first release, the counts are too thin to rank a catalog, so the service would collect without yet improving anything. The quality of the first catalog depends on curation whichever level is chosen.

### How Impeccable makes its mocks, and what closing the gap takes

- **A mock comes first only for some work, and only when an image tool exists.** Impeccable asks once how "landing pages and showcase surfaces" should start; "app screens and documents are always code-first". The mock-first path is offered "when image generation is available (a harness-native image tool or `IMAGE_GEN_AVAILABLE` from `impeccable context`)". [reference/init.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/init.md)
- **The image tool is the harness's own, or OpenAI's API with the user's key.** "Prefer the harness-native image tool … The API fallback is `impeccable generate-image`", and its fixed host for image generation is `api.openai.com`. [reference/new-work-comp.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/new-work-comp.md), [docs/SECURITY-REVIEW.md](https://github.com/pbakaus/impeccable/blob/main/docs/SECURITY-REVIEW.md)
- **Three mocks are generated for a screen and the user approves one.** Painted regions of the approved mock are then regenerated one by one as separate images. [reference/visualize.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/visualize.md), [reference/new-work-comp.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/new-work-comp.md)
- **The reason for measuring:** "Models systematically believe their HTML, CSS, and SVG recreation of an image succeeded when it did not, so the build runs as a state machine on disk whose gates measure the screen against the comp". It calls this path "a frontier-tier job". [reference/new-work-comp.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/new-work-comp.md)
- **Claude Code's documentation names no image generation tool.** Its bundled `/design` drafts "UI mockups, screen flows, landing pages, or posters as artboards on one canvas", published as an artifact, which is a page and not a painted image. [Commands](https://code.claude.com/docs/en/commands.md)
- **Price of generating an image, from third-party price trackers and not the providers' own pages:** roughly half a cent to 21 cents for one 1024-pixel image from OpenAI's image models, depending on model and quality, and roughly 3 to 15 cents from Google's. The trackers disagree with each other on which models are current, so these are orders of magnitude only. [costgoat.com](https://costgoat.com/pricing/openai-images), [pricepertoken.com](https://pricepertoken.com/gpt-image-pricing), [aifreeapi.com](https://www.aifreeapi.com/en/posts/gemini-image-generation-api-pricing), [developer.puter.com](https://developer.puter.com/tutorials/gemini-api-pricing/)

The gap has two halves. Making a mock needs an image: from the harness's own tool, from an image service on the user's key, from a file the user supplies, or from a page the agent writes and the engine photographs. Measuring a build against it needs engine work and nothing else: Impeccable's two crates for it hold about 0.8 MB of Rust, and they depend on the rendered-page engine for the screenshot.

### Facts that bear on naming

- A plugin skill is `/bonsai:<name>`, and "the bare `/<name>` also invokes the skill unless another command already uses that name". [Skills](https://code.claude.com/docs/en/skills.md)
- The command menu filters as the user types, matching "from the start of the name or from a word within it, ignoring the `:`, `_`, and `-` separators". So `/bonsai` lists the whole catalog, and typing a skill's bare name finds it. [Commands](https://code.claude.com/docs/en/commands.md)
- Names Claude Code already uses, among those the catalog wanted: `plan`, `verify`, `simplify`, `design`, `code-review`, `review`, `debug`, `doctor`, `init`, `help`, `status`, `branch` and `ship`. [Commands](https://code.claude.com/docs/en/commands.md)
- How the peers name: superpowers uses long descriptive names meant for the agent, such as `verification-before-completion`; Impeccable uses single evocative verbs under one command, such as `polish`, `bolder`, `quieter` and `distill`; Compound Engineering, Spec Kit and Ponytail put a prefix on plain names, `ce-plan`, `speckit-plan`, `ponytail-review`. [superpowers skills](https://github.com/obra/superpowers/tree/main/skills), [Impeccable command metadata](https://github.com/pbakaus/impeccable/blob/main/skill/scripts/command-metadata.json), [Compound Engineering guides](https://github.com/EveryInc/compound-engineering-plugin/blob/main/docs/guides/README.md), [Spec Kit README](https://github.com/github/spec-kit/blob/main/README.md), [Ponytail skills](https://github.com/DietrichGebert/ponytail/tree/main/skills)

## Fifth round, after the third presentation of Gate 1

The owner asked for more context on live mode, and whether rendered-page work needs Chrome when "most ADEs, including Claude Code, have a built-in browser". Added on 2026-12-27.

### What browsers the harnesses give an agent

- **Claude Code's desktop app has a Browser pane.** "Claude can start a dev server and open it in the Browser pane to verify its changes", and there it "takes screenshots, inspects the DOM, clicks elements, fills forms". The user can "Select an element in the Browser" with a keyboard shortcut. In an SSH session "Claude doesn't have the Browser pane's tools". [Desktop application](https://code.claude.com/docs/en/desktop.md)
- **Claude Code in the terminal and in VS Code has no browser of its own.** It connects to the user's browser through the Claude in Chrome extension, which needs "Google Chrome, Microsoft Edge, or another Chromium-based browser", can save screenshots to disk, and is not supported under WSL. [Use Claude Code with Chrome](https://code.claude.com/docs/en/chrome.md)
- **Codex's desktop app has an in-app browser,** and its browser-use feature lets the agent "click, type, inspect rendered state, take screenshots" and run read-only inspection JavaScript in the page. [Codex in-app browser](https://developers.openai.com/codex/app/browser.md)
- **Antigravity's app has a built-in browser; its command-line tool and IDE drive the user's local Chrome.** [Antigravity browser use](https://antigravity.google/docs/browser)
- **In every case the browser belongs to the agent, not to a plugin's program.** A plugin's engine cannot reach the Browser pane; only the agent's tools can. Whether Claude Code's browser tools can run a script in the page and hand back its result is not stated in the pages read.

What this implies: Impeccable's rendered engine injects a script into the page, takes back a snapshot, and runs its rules over the snapshot natively. The two halves can be separated. If the agent collects the snapshot and the screenshot with its own browser tool, and the engine only judges them, the engine needs no browser of its own, works with whatever browser the harness has, and carries over to Codex and Antigravity. The cost is that a measurement then depends on a tool Bonsai does not control: its viewport, its pixel density and whether it can run a script at all.

### What live mode is

- **For the user:** "`/impeccable live` opens your running dev server with an overlay. Select an element, pick a direction, and Impeccable hot-swaps variants in place. Accept one and it is written back to your source. It works with Vite, Next, SvelteKit, Astro, Nuxt, and plain HTML." It also lets the user edit copy in place. [README](https://github.com/pbakaus/impeccable/blob/main/README.md)
- **How it works:** a helper server on the user's machine; an overlay script in the page; and the agent held in a long poll, ten minutes at a time, answering events from the page: generate, steer, accept, discard and manual edit. On generate, the agent wraps the chosen element in the source and writes three variants in one edit; the dev server's hot reload shows them. After an accept, the wrapper has to be cleaned out of the source again. [reference/live.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/live.md)
- **What it needs per harness:** its reference gives a separate polling policy for Claude Code, Codex and Grok Build, because each runs a long background command differently, and it has sections for recovery, fallback and resuming an interrupted session. [reference/live.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/live.md)
- **Its size:** the `live` crate is about 1.5 MB of Rust, beside the script that runs in the page, with adapters for Svelte and Vue. [docs/ENGINE.md](https://github.com/pbakaus/impeccable/blob/main/docs/ENGINE.md)
- **A second command, `generate`,** "produces variants of a named element without manual picking". [README](https://github.com/pbakaus/impeccable/blob/main/README.md)

What Bonsai's decision so far lacks for it: a local server, which the decision rules out before `v1.0.0`; JavaScript that runs in the user's page, which would be a second language in the engine's repository; and a way to hold the agent in a long poll in each harness.

What the harness already gives: in Claude Code's desktop app the user can select an element in the Browser pane and tell the agent what to change, and the dev server reloads. That is the pointing half of live mode with no server of Bonsai's. What it does not give is several variants swapped in place with accept and discard controls.

### Added by the third challenge pass, and checked

A fresh agent challenged full live mode and the agent's-browser decision on 2026-12-27. These facts are its, re-read here where marked.

- **What each Claude Code browser is documented to do.** The extension can save screenshots to disk; the desktop app's pane "takes screenshots, inspects the DOM, clicks elements, fills forms", and no page read here documents a script-running tool or saving a picture to a file for the pane. [Use Claude Code with Chrome](https://code.claude.com/docs/en/chrome.md), [Desktop application](https://code.claude.com/docs/en/desktop.md)
- **The extension has requirements of its own:** a Chromium-based browser, and it is not supported under WSL. [Use Claude Code with Chrome](https://code.claude.com/docs/en/chrome.md)
- **Shell sandboxing limits local servers.** The setting `sandbox.network.allowLocalBinding` exists to "let sandboxed commands listen on network ports and connect to localhost on macOS" (re-read). The pass reports that it is off by default, that on Linux each sandboxed command has its own loopback interface, and that hooks run outside the sandbox. [Settings reference](https://code.claude.com/docs/en/settings-reference.md), [Sandboxing](https://code.claude.com/docs/en/sandboxing.md)
- **How Impeccable's overlay enters a page:** a script tag inserted into the project's entry file, journalled, with a flow that detects a content-security policy and asks before changing it. Its live crate has files for the journal, the tag strategy and accept verification (re-read from the directory listing). [crates/live/src](https://github.com/pbakaus/impeccable/tree/main/crates/live/src), [reference/live-setup.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/live-setup.md)
- **How Impeccable guards its local server:** a random token, a test that the origin is a loopback one, and refusal when the token fails. [live_server.rs](https://github.com/pbakaus/impeccable/blob/main/crates/live/src/live_server.rs)
- **Size of Impeccable's in-page script:** `live-browser.js` is 569,601 bytes (re-read), about 14,000 lines by the pass's count. [skill/scripts](https://github.com/pbakaus/impeccable/tree/main/skill/scripts)
- **Its hooks stand down on files a live session has marked,** and its wrap falls back to hand edits when an element is not found in source, is ambiguous, or sits in a generated file. [reference/live.md](https://github.com/pbakaus/impeccable/blob/main/skill/reference/live.md)
- **A long poll as a background command** has no time limit in a local session, and new prompts are handled meanwhile; whether a finished background command wakes the main agent is documented for subagents only. Not re-read here.
- **Not verified by anyone:** whether the desktop app's pane can run a script or save a picture to a file; its rules for content security and local-network access; what sandboxing does to a helper server in practice. The ADR lists these to be proven in the first phase.

## Sixth round: the weight of evidence behind each pain

After Gate 1 the owner asked for a closer look at the pains. Each cited issue was read again on 2026-12-28 through GitHub's API: its state, its upvotes, its comment count, its text and its maintainers' replies. The figures quoted from the superpowers release notes were found in the file as quoted.

| Pain | Source | State | Upvotes | What the source supports |
| :--- | :--- | :--- | ---: | :--- |
| Brainstorming asks too much | [superpowers #2530](https://github.com/obra/superpowers/issues/2530) | Open | 39 | 51 comments; users report going back to the earlier version. The maintainers' own test: the question asked in 15 of 35 opening replies, and in 6 of 35 after the fix in v7.1.0. |
| Plans over-specify | [superpowers #895](https://github.com/obra/superpowers/issues/895) | Closed, fixed in v6.4.2 | 27 | The maintainer first answered that plans were detailed on purpose, so that a weaker model could implement them; a step now gives the signature, the file and the spec's values, and the implementer writes the body. |
| Slower with the plugin installed | [superpowers #743](https://github.com/obra/superpowers/issues/743) | Open | 33 | A one-sentence report with no measurement; the maintainer asked for specifics. Commenters split the cost between the skill listing and the time process skills take. |
| Worry about quality | [Ponytail #65](https://github.com/DietrichGebert/ponytail/issues/65), [#100](https://github.com/DietrichGebert/ponytail/issues/100) | Closed | 16, 8 | Questions, not reports of harm. The maintainer had run no task-success benchmark, and a drop one user measured was traced to a fault in the benchmark. |
| A hook that did not run | [Ponytail #1186](https://github.com/DietrichGebert/ponytail/issues/1186) | Closed | 11 | One incident, caused by a plugin built into Claude Code, affecting one handler that feeds a sidebar. Not a conflict between two third-party plugins. |
| A workflow deleted work | [superpowers release notes v7.1.0](https://github.com/obra/superpowers/blob/main/RELEASE-NOTES.md) | Fixed | n/a | The maintainers' own test in Cursor's command-line agent: 24 of 24 runs deleted uncommitted files, none of 9 with the revised instructions alone. |
| Installing fails | Impeccable [#857](https://github.com/pbakaus/impeccable/issues/857), [#691](https://github.com/pbakaus/impeccable/issues/691), [#874](https://github.com/pbakaus/impeccable/issues/874), [#869](https://github.com/pbakaus/impeccable/issues/869), [#871](https://github.com/pbakaus/impeccable/issues/871), [#865](https://github.com/pbakaus/impeccable/issues/865) | All closed | 18, 13, 9, 9, 8, 8 | Each is the installer's download or verification of a skill bundle; each was closed within three weeks. |
| No step for what comes next | Spec Kit [#1191](https://github.com/github/spec-kit/issues/1191), [#442](https://github.com/github/spec-kit/issues/442) | Closed | 105, 45 | The most-upvoted evidence in this table, and about a product that is not one of the three. Spec Kit answered the second with a bundled extension for assessing, fixing and testing a bug. |

Pains found in the first round and not carried into the product specification:

| Pain | Source | State | Upvotes |
| :--- | :--- | :--- | ---: |
| No support for Claude Code agent teams | [superpowers #429](https://github.com/obra/superpowers/issues/429) | Open | 95 |
| A host changed its plugin interface and the plugin silently did nothing | Ponytail [#892](https://github.com/DietrichGebert/ponytail/issues/892), [#941](https://github.com/DietrichGebert/ponytail/issues/941), [#863](https://github.com/DietrichGebert/ponytail/issues/863) | Closed | 33, 30, 10 |
| Deprecated commands in a new install confuse users | [superpowers #756](https://github.com/obra/superpowers/issues/756) | Closed | 36 |
| The path for written documents cannot be set | [Compound Engineering #338](https://github.com/EveryInc/compound-engineering-plugin/issues/338) | Open | 10 |
| Review agents reach the context limit | [Compound Engineering #166](https://github.com/EveryInc/compound-engineering-plugin/issues/166) | Closed | 9 |
| A plugin update serves a stale version without saying so | [Compound Engineering #270](https://github.com/EveryInc/compound-engineering-plugin/issues/270) | Open | 5 |

Limits: upvote counts are a snapshot and measure who found the issue, not how many users feel the pain. Whether an issue ranks among a project's ten most-upvoted was not recounted in this round.

### How a plugin's users get a new version, read for the owner's question on marketplaces

Read on 2026-12-28 from Claude Code's documentation. Nothing here was run.

- **A marketplace of one's own, which is Bonsai's route at `v1.0.0`: auto-update is off by default.** A user gets a release when they ask for it or after they turn auto-update on for that marketplace. `claude plugin update <plugin>@<marketplace>` "refreshes the marketplace and installs the new copy when your plugin's version has changed", which is the step the Compound Engineering report says was missing. [Publish and distribute a plugin](https://code.claude.com/docs/en/plugins/publish.md)
- **A version set in the manifest holds every user on their copy until the string changes,** however many commits are pushed. [Plugin loading](https://code.claude.com/docs/en/plugins/loading.md)
- **Anthropic's directory: its users get updates automatically,** "after the version you push is published"; each version is reviewed first. Submitting needs a paid claude.ai plan. [Publish and distribute a plugin](https://code.claude.com/docs/en/plugins/publish.md)
- **The directory refuses a plugin that includes a hook or a local MCP server unless the submitting organisation is Verified.** Bonsai has five hooks. Same page.
- **The official marketplace, `claude-plugins-official`, has auto-update on by default and takes no submissions through the directory portal.** The community marketplace has auto-update off by default. [Discover and install plugins](https://code.claude.com/docs/en/discover-plugins.md)
- Not read: how Codex's and Antigravity's marketplaces update a plugin.

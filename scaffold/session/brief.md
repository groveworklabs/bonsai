# Brief

## The brief, verbatim

### From the owner's first message (2026-12-27)

> I would like to initialize this project from the scaffold and begin building the product brief.

### From the README

Nothing. `README.md` begins with `<!-- scaffold:template-readme -->`, so it is Scaffold's own and not part of the brief.

### From the repository itself

The repository is `groveworklabs/bonsai`, public. The owner chose that name when creating it; nothing else about the product is stated anywhere.

## Questions and answers

### 1. What is Bonsai?

Asked: "What is Bonsai? Tell me in a sentence or two what you want to build and who it is for. If you only have a constraint or a rough theme so far, give me that and I'll propose a few directions for you to choose from."

The owner's answer, verbatim (2026-12-27):

> Bonsai is an ADE plugin delivering agentic skills, hooks, and tools informed by best-practices across the development lifecycle - from ideation to post-release maintenance.
> It is primarily inspired by the following plugins:
> - Jesse Vincent's [superpowers](https://github.com/obra/superpowers)
> - Paul Baukus' [Impeccable](https://github.com/pbakaus/impeccable)
> - Dietrich Gebert's [Ponytail](https://github.com/DietrichGebert/ponytail)
>
> Bonsai provides similar workflows and frameworks to support the various workflows common to software development and agentic execution patterns.
> Some initial suggested workflows, one might use...
> - `/bonsai product-design` to flesh out what's being built, research the market for similar products to identify their strengths, weaknesses, and gaps, etc.
> - `/bonsai new-feature <default: NULL | filename>` to spec and plan a new feature
> - `/bonsai security-audit <default: full | diff | filename>` to conduct a scoped security audit
> - `/bonsai code-review <default:  CodeQL | Coverage | ...>` to conduct a review of the diff with a specified directive
>
> ...and more!


### 2. What should Bonsai give that the three do not?

Asked: "Bonsai is inspired by superpowers, Impeccable and Ponytail. What should Bonsai give a developer that installing those three side by side does not? Pick every reason that is true, or write your own."

Options offered:

- **One coherent system:** One plugin whose skills, hooks and tools share conventions and hand off to each other across the lifecycle, instead of three plugins that overlap and sometimes contradict each other.
- **Explicit scoped commands:** Workflows you start on purpose with arguments, such as `/bonsai security-audit diff`, rather than skills that mostly trigger themselves.
- **Wider lifecycle coverage:** Stages the three leave thin or untouched: product design and market research, security audit, release, post-release maintenance.
- **Your own practices:** It encodes the practices you or Grovework Labs have settled on, where the three encode their authors' practices.

The owner chose (2026-12-27): "One coherent system, Wider lifecycle coverage". Not chosen: "Explicit scoped commands", "Your own practices".

### 3. Which agentic development environments must Bonsai run in?

Asked: "Which agentic development environments must Bonsai run in? (I take "ADE" to mean a coding-agent harness such as Claude Code, Codex or Cursor.) Your answer becomes a fixed constraint; anything you leave open, the research stage decides."

Options offered:

- **Claude Code only:** Bonsai is a Claude Code plugin. Other harnesses are out of scope, so it can use everything Claude Code offers (plugin format, hooks, subagents, slash commands) without a portability layer.
- **Claude Code first:** `v1.0.0` must work in Claude Code. Running in other harnesses is wanted later, so the content should stay portable where that costs little.
- **Several at v1.0.0:** `v1.0.0` must work in more than one harness.
- **Open, let research decide:** No harness is fixed.

The owner chose (2026-12-27): "Claude Code first".

### 4. What does `v1.0.0` mean?

Asked: "What must be true for you to call Bonsai `v1.0.0`, generally available? Pick the closest and adjust it in the notes, or write your own. It should be something one could observe."

Options offered:

- **Replaces the three:** You can uninstall superpowers, Impeccable and Ponytail, work on a real project with Bonsai alone from idea to post-release maintenance, and miss nothing you relied on.
- **Full lifecycle covered:** Every stage from ideation to post-release maintenance has at least one documented, working `/bonsai` workflow, and a stranger can install Bonsai from a plugin marketplace and run each one.
- **Core set, proven:** A smaller core works end to end and is installable by a stranger: the four workflows you named (product-design, new-feature, security-audit, code-review). The rest of the lifecycle comes after `v1.0.0`.

The owner chose (2026-12-27): "Replaces the three".

### 5. License and reviewers

Asked: "How will Bonsai be licensed? For reference, GitHub reports superpowers and Ponytail as MIT and Impeccable as Apache-2.0, which matters if Bonsai adapts any of their text." Options offered: MIT, Apache-2.0, Proprietary.

The owner chose (2026-12-27): "Apache-2.0".

Asked: "Will anyone besides you review pull requests on Bonsai? This sets how many approvals the `Protect main` rule requires; GitHub does not let you approve your own pull request." Options offered: Only me, One other reviewer.

The owner chose (2026-12-27): "Only me".

## Playback

Presented to the owner on 2026-12-27. Whether it is confirmed is shown only by a `## Confirmation` heading below it.

### 1. Product statement

Bonsai is a plugin for agentic development environments (ADEs), Claude Code first. It gives a coding agent skills, hooks and tools, informed by best practice, for every stage of software development from ideation to post-release maintenance, started as workflows such as `/bonsai product-design`, `/bonsai new-feature`, `/bonsai security-audit` and `/bonsai code-review`.

It is for developers who build software with a coding agent. It should exist because that coverage today takes several separately written plugins (superpowers, Impeccable and Ponytail, its main inspirations) that overlap, sometimes contradict each other, and leave stages such as product design and market research, security audit, release and post-release maintenance thin or untouched. Bonsai is distinct in being one coherent system: its skills, hooks and tools share conventions and hand off to each other across the whole lifecycle.

- Assumption: "ADE" means an agentic development environment, a coding-agent harness such as Claude Code, Codex or Cursor.
- Assumption: the first user is the owner, and after that any developer who installs it.

### 2. What `v1.0.0` means

The owner can uninstall superpowers, Impeccable and Ponytail, take a real project from idea to post-release maintenance in Claude Code with Bonsai alone, and miss nothing they relied on.

- Assumption: "nothing they relied on" is judged by the owner on their own work, and means the capabilities they use, not a feature-for-feature copy of the three. `docs/PRODUCT.md` turns it into a concrete list for the owner to approve at Gate 1.
- Assumption: someone else can install Bonsai from the public repository by following its README.

### 3. Constraints

Fixed, each from the owner's words:

- Bonsai is a plugin for an ADE, not a standalone application and not an agent of its own ("an ADE plugin").
- It delivers skills, hooks and tools ("delivering agentic skills, hooks, and tools").
- It spans the lifecycle "from ideation to post-release maintenance".
- `v1.0.0` must work in Claude Code ("Claude Code first").

Open, for the research stage to test:

- Other harnesses. They are wanted after `v1.0.0`, so the content should stay portable where that costs little. Which harnesses, and when, is open.
- The `/bonsai <workflow> [argument]` command shape and the four named workflows. The owner called them "initial suggested workflows", so they are proposals and may change.
- How much is adapted from the three inspirations and how much is written fresh.
- The languages, runtimes and structure of the hooks and tools, and how the plugin is tested and released. No stack is chosen yet.

### 4. Distribution and license

Open source under Apache-2.0, in the public repository `groveworklabs/bonsai`. The owner is the only reviewer, so pull requests need zero approvals.

- Assumption: Bonsai is free and is installed as a Claude Code plugin from the GitHub repository. Whether it is also listed in a plugin marketplace is open.
- Note: any text adapted from superpowers or Ponytail (MIT) or from Impeccable (Apache-2.0) keeps its original notices.

### 5. Non-goals

- Harnesses other than Claude Code at `v1.0.0`. This follows from "Claude Code first".
- Assumption: a standalone application, a hosted service, or an agent harness of its own.
- Assumption: running alongside superpowers, Impeccable or Ponytail, or copying them feature for feature. Bonsai replaces them.

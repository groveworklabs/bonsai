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

Presented to the owner on 2026-12-27 and changed once from their reply: installing from the public repository at `v1.0.0` is now the owner's decision, not an assumption, and marketplace listings are wanted after `v1.0.0`. This is the playback as confirmed.

### 1. Product statement

Bonsai is a plugin for agentic development environments (ADEs), Claude Code first. It gives a coding agent skills, hooks and tools, informed by best practice, for every stage of software development from ideation to post-release maintenance, started as workflows such as `/bonsai product-design`, `/bonsai new-feature`, `/bonsai security-audit` and `/bonsai code-review`.

It is for developers who build software with a coding agent. It should exist because that coverage today takes several separately written plugins (superpowers, Impeccable and Ponytail, its main inspirations) that overlap, sometimes contradict each other, and leave stages such as product design and market research, security audit, release and post-release maintenance thin or untouched. Bonsai is distinct in being one coherent system: its skills, hooks and tools share conventions and hand off to each other across the whole lifecycle.

- Assumption: "ADE" means an agentic development environment, a coding-agent harness such as Claude Code, Codex or Cursor.
- Assumption: the first user is the owner, and after that any developer who installs it.

### 2. What `v1.0.0` means

The owner can uninstall superpowers, Impeccable and Ponytail, take a real project from idea to post-release maintenance in Claude Code with Bonsai alone, and miss nothing they relied on.

- Assumption: "nothing they relied on" is judged by the owner on their own work, and means the capabilities they use, not a feature-for-feature copy of the three. `docs/PRODUCT.md` turns it into a concrete list for the owner to approve at Gate 1.
- Decided by the owner: at `v1.0.0`, users install Bonsai from the public repository.

### 3. Constraints

Fixed, each from the owner's words:

- Bonsai is a plugin for an ADE, not a standalone application and not an agent of its own ("an ADE plugin").
- It delivers skills, hooks and tools ("delivering agentic skills, hooks, and tools").
- It spans the lifecycle "from ideation to post-release maintenance".
- `v1.0.0` must work in Claude Code ("Claude Code first").

Open, for the research stage to test:

- Other harnesses. They are wanted after `v1.0.0`, so the content should stay portable where that costs little. Which harnesses, and when, is open; the owner named Codex and Antigravity as examples.
- The `/bonsai <workflow> [argument]` command shape and the four named workflows. The owner called them "initial suggested workflows", so they are proposals and may change.
- How much is adapted from the three inspirations and how much is written fresh.
- The languages, runtimes and structure of the hooks and tools, and how the plugin is tested and released. No stack is chosen yet.

### 4. Distribution and license

Open source under Apache-2.0, in the public repository `groveworklabs/bonsai`. The owner is the only reviewer, so pull requests need zero approvals.

- At `v1.0.0`, users install Bonsai from the public repository. Listing it in the plugin marketplaces for Claude Code, Codex, Antigravity and others is wanted eventually, after `v1.0.0`.
- Assumption: Bonsai is free.
- Note: any text adapted from superpowers or Ponytail (MIT) or from Impeccable (Apache-2.0) keeps its original notices.

### 5. Non-goals

- Harnesses other than Claude Code at `v1.0.0`. This follows from "Claude Code first".
- Marketplace listings at `v1.0.0`. The owner wants them eventually.
- Assumption: a standalone application, a hosted service, or an agent harness of its own.
- Assumption: running alongside superpowers, Impeccable or Ponytail, or copying them feature for feature. Bonsai replaces them.

## Confirmation

The owner's reply to the playback, verbatim (2026-12-27). They quoted one line of it, "someone else can install Bonsai from the public repository by following its README.", and commented on it:

> Eventually, we will want to see about listing on the plugin marketplaces for Claude Code, Codex, Antigravity, etc. For `v1.0.0`, however, we can have users install from the public repository.

Then:

> Otherwise, this all matches my expectations for Bonsai.

## After the playback: the owner's reply at Gate 1

Gate 1 was presented on 2026-12-27. The owner did not approve it and asked for changes, by commenting on four lines of the presentation. Their comments, verbatim, each under the line it was attached to:

On "Nine workflows for v1.0.0. Your four, plus build, diagnose, ui-design, release and maintain as working names.":

> Let's explore our options for the skills included with `v1.0.0`. I think we should start from a bird's eye view, understanding what E2E means in our context. We can then map peers onto the common software development workflows/loops

On "Bonsai sends nothing anywhere: no telemetry, one free edition.":

> One risk I see is replicating Impeccable's optimal, intended experience without a similar telemetry-rich approach. My personal experience of using Impeccable was significantly improved after enabling telemetry. It would be worth understanding what they use it for and what we'd need to implement for a similarly polished experience. It seems like the proposed product drops a lot of what makes Impeccable's approach to frontend design successful. What do we need to implement for a similar experience? I will be the primary audience for this plugin, so I'm fine with including a compiled engine like Impeccable provides, if necessary.

On "Hooks and tools are deliberately few: three hooks and a handful of scripts. You asked for "skills, hooks, and tools" and may have meant more.":

> Hooks and tools should be minimal but cover places where they earn a place.

On "Scope is the largest. Nine workflows must replace three mature plugins, and ui-design alone takes over about twenty Impeccable commands as guidance.":

> We shouldn't limit the number of skills we have. Instead, we should prioritize a rich experience informed by our peer plugins.

What this changes in the confirmed playback: the owner is the primary audience, not only the first user; a compiled engine is acceptable where it is needed; the number of skills is not to be kept small; telemetry is not ruled out before it is understood.

### The owner's three choices after the second research round

On 2026-12-27 the owner was shown the lifecycle map with the peers on it, what makes Impeccable's design experience work, and three decisions, each with options. The decisions as put:

1. Shape of the skill set: a layered catalog with no cap (loop skills, stage skills, technique skills and design commands), or stage workflows only, or porting the peers one for one.
2. How far end to end reaches at `v1.0.0`: every stage except deploy-and-operate and scheduled autonomous runs.
3. Design depth: integrate with Impeccable, or adopt Impeccable's engine inside Bonsai, or guidance only.

The owner's answer, verbatim:

> 1. Layered catalog.
> 2. Recommended reach with deploy-and-operate and scheduled autonomous runs added to a future feature roadmap along with developer platform (GitHub, GitLab, etc.) support.
> 3. Build our own engine with Impeccable's design as a reference.

What this fixes: the skill set is a layered catalog; Bonsai has an engine of its own, with Impeccable's design as a reference and not as a dependency; deploy-and-operate, scheduled autonomous runs and support for developer platforms such as GitHub and GitLab belong to the roadmap after `v1.0.0`.

### The owner's reply at the second presentation of Gate 1

Gate 1 was presented again on 2026-12-27 with the layered catalog and the engine. The owner did not approve it yet and commented on five lines. Their comments, verbatim, each under the line it was attached to:

On "The engine is the largest part of the road. The parts of Impeccable that do these three jobs hold about 8 MB of Rust and 63 tuned rules, ported from scripts that already worked. Bonsai starts with nothing to port. The roadmap would build it in slices: guard, text rules, catalog, static engine, rendered engine.":

> Accepted risk. We want this to be well-featured, not a facsimile of our influences.

On "The catalog has to be made. Impeccable's is a hosted service that learns from all its users. Ours starts small, so the start of a new design will be Bonsai's weakest moment against it.":

> Should we add a catalog to our roadmap? If we do, how much would we add in running costs for the plugin?

On "No service and no telemetry. How many directions the catalog needs at v1.0.0 is left for the roadmap.":

> Let's consider the cost of adding service and telemetry to our first public release.

On "Working names. Five of them (code-review, simplify, verify, plan, design) are also names of commands Claude Code bundles; Bonsai's sit under its own prefix.":

> We should make an intentional pass at our skill names. They need to be memorable so users can invoke them without constantly calling `/bonsai` to remember. But having some level of branding applied to the workflow names would help with collisions.

On "Impeccable's mocks come from image generation, which Bonsai doesn't have.":

> How can we close this gap and at what cost is it closed?

What this fixes: the size of the engine is a risk the owner accepts, and Bonsai is to be well-featured in its own right, not a copy of its influences. What it opens: whether Bonsai has a service and telemetry in its first public release, the names of the skills, and how mocks are produced.

### The owner's choices on the service, mocks and names

On 2026-12-27 the owner was shown what a catalog service and telemetry would cost, how the gap left by image generation could be closed, and three naming schemes, with a recommendation on each:

1. Service and telemetry: after `v1.0.0` on the roadmap, with the catalog shipping in the plugin at `v1.0.0` and built so the service can be added without rework. The alternatives were opt-in telemetry in `v1.0.0`, or never.
2. Mocks: measuring a build against a mock comes into `v1.0.0` as the last engine slice, with four sources for the mock: a file the user supplies, the harness's image tool, an image service called by the agent on the user's key, or a page the agent writes and the engine photographs. The alternative was later.
3. Names: garden words for the five loops and for the five names Claude Code already owns, and the plain word for everything else. `product-design` becomes `seed`, `new-feature` `sprout`, `build` `grow`, `release` `bloom`, `maintain` `tend`, `plan` `plot`, `code-review` `inspect`, `verify` `prove`, `simplify` `prune` and `design` `style`. The alternatives were garden words throughout, or plain names typed with the `/bonsai:` prefix.

The owner's answer, verbatim:

> I'll take your three recommendations.

### The owner's reply at the third presentation of Gate 1

Gate 1 was presented a third time on 2026-12-27, with ten points listed as the author's assumptions. The owner commented on four of them and did not yet approve. Their comments, verbatim, each under the line it was attached to:

On ""Our own engine" means written new, not built on Impeccable's crates.":

> That's correct. Impeccable's approach is an influence on us, but we should make and maintain our own engine.

On "Live mode is later.":

> I need more context to make a decision on this.

On ""Developer platform support later" means first-class support. At v1.0.0, finish, triage, review-feedback and bloom use whatever tool the project already has.":

> This matches my intentions for the plugin.

On "Rendered-page checks and mock measurement need Chrome on your machine.":

> Most ADEs, including Claude Code, have a built-in browser, don't they?

What this fixes: the engine is written and maintained by Bonsai, with Impeccable as an influence; the reading of developer-platform support is the owner's intention. What it opens: whether live mode is in `v1.0.0`, and whether rendered-page work should go through the harness's own browser instead of a Chrome on the user's machine.

### The owner's choices on live mode and the browser

On 2026-12-27 the owner was given an account of what live mode is and what it is made of, and of which browsers the harnesses give an agent, and was then asked two questions with options.

Asked: "How much of live mode (pick an element in the browser, compare variants, accept one) should Bonsai have at v1.0.0?" Options offered: "Variants command (Recommended)", a `style variants` command in skill text only, with full live mode after `v1.0.0`; "Full live mode at v1.0.0", described as "The overlay, a local helper server, the long poll and the source wrapping are all in v1.0.0. It is the largest remaining slice, adds a local server and in-page JavaScript to the engine, and has to be made reliable in each harness's way of running a background command."; "Later, nothing at v1.0.0".

The owner chose: "Full live mode at v1.0.0".

Asked: "How should Bonsai see a rendered page, for the design checks and for measuring a build against a mock?" Options offered: "Agent's browser (Recommended)", described as "The agent collects a snapshot and a screenshot with whatever browser its harness has (the desktop Browser pane, or your Chrome through the extension), and the engine only judges them. Smaller engine, no Chrome requirement of ours, carries to Codex and Antigravity. An engine-driven browser is added later only if the first phase shows the agent's tools cannot do it."; "Engine drives Chrome"; "Both at v1.0.0".

The owner chose: "Agent's browser (Recommended)".

### The owner's approval at Gate 1

On 2026-12-28, at the fifth presentation of Gate 1, the owner replied:

> I approve this direction. I'd like to take a closer look at the pains we've identified and decide a position on some of them.

What this fixes: the direction in the product specification and ADR-0001 is approved, and the approval is recorded as Gate 1. What it opens: the owner's position on the pains in the problem section, which they will decide after a closer look.

### The owner's positions on the pains

On 2026-12-28 the owner was shown the evidence behind each pain, five recommended positions, and two pains the product specification had left out. They replied by quoting five passages, with a comment on four.

On "Pain 4, questions: state, don't ask. When the request or the project makes the goal clear, a skill says what it understood and carries on unless corrected. It asks only where the answer changes what it writes, and an eval counts opening replies that ask what the prompt already answered.":

> I actually don't agree with this criticism. For v1, let's drop this pain and add a roadmap item to create a setting that makes this process verbose/concise.

On "Pain 4, plans: plot writes for a capable implementer. A step gives the file, the signature and the check, never the body. The cost is that a cheaper model does worse as implementer, which is why superpowers' maintainer first defended detailed plans.":

> I agree with the maintainer here. I'm not worried about detailed plans limiting implementer's choice. I'd rather approve a detailed plan that a thin one that gets interpreter and decided in-flight.

On "Pain 5: keep it, reworded as felt and not measured. Guarantee 3 bounds Bonsai's size and promises nothing about speed or quality. The evals already run against a no-plugin baseline, so the README can state Bonsai's measured cost.": quoted with no comment.

On "No support for Claude Code agent teams. This has 95 upvotes and is open on superpowers. parallel-agents covers subagents only, so the question is whether teams are in v1.0.0 or later.":

> Parallelized work should be a roadmap feature, not included in `v1.0.0`

On "A plugin update serves a stale version without saying so. It has only 5 upvotes, on Compound Engineering, but it is exactly Bonsai's install route. I'd answer it with one README line.":

> Does this resolve if/when we get approved for the ADE's plugin marketplace?

What this fixes: the pain about process guidance is dropped, with thorough questioning and detailed plans at `v1.0.0` and a verbose or concise setting on the later roadmap; parallel work is after `v1.0.0`. The author's readings, not the owner's words: "parallelized work" covers the `parallel-agents` skill as well as agent teams; the uncommented quote on pain 5 is agreement; the pain about a skipped hook, which the owner did not mention, is dropped because its evidence did not hold; the pain about a missing next step, which they did not mention, stays as written.

### The owner's approval at Gate 2

On 2026-12-28 the owner was shown the roadmap of nine phases, what `apply` would create and change, an answer to their question about marketplaces, and how each of their positions had been applied. The presentation named as the author's own readings: that "parallelized work" covers the `parallel-agents` skill as well as agent teams, with "Say so if you meant teams only"; that `grow` stops and asks when a plan turns out wrong; that the uncommented quote on always-on instructions was agreement; that the skipped-hook pain was dropped and the pain about a missing next step left as written; that the catalog ships 24 directions; the order of the phases; and `make` as the task runner. The owner replied:

> Approved.

What this fixes: the roadmap is approved and `apply` is authorised. The readings above were in front of the owner when they approved and they changed none, so the product specification no longer lists them as open.

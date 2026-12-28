# `Bonsai` — Roadmap to `v1.0.0`

All work toward General Availability is tracked under the single **`v1.0.0` GitHub Milestone**, organized into **9 vertical phases** (`v0.1.0` → `v1.0.0`) using GitHub Parent Issues (`epic`) and native Sub-Issues.

Each phase ships runnable, tested, documented software rather than disconnected horizontal layers.

```mermaid
flowchart LR
    M1["v0.1.0\nFoundation"] --> M2["v0.2.0\nInner loop"]
    M2 --> M3["v0.3.0\nFeature loop"]
    M3 --> M4["v0.4.0\nProduct loop"]
    M4 --> M5["v0.5.0\nRelease and upkeep"]
    M5 --> M6["v0.6.0\nDesign foundations"]
    M6 --> M7["v0.7.0\nRendered pages"]
    M7 --> M8["v0.8.0\nLive mode"]
    M8 --> M9["v1.0.0\nRelease"]
```

---

## Phase 1 — `v0.1.0`: Foundation

**Goal:** A user installs Bonsai from the repository, sees its catalog with `/bonsai`, and is asked before a destructive git command runs.

### Sub-Issues
- Scaffold the repository, dev environment and CI
- Ship the plugin with its front door
- Load the standing rules at session start and in every subagent
- Build, publish and install the engine binary
- Ask before a destructive git command
- Run a behaviour eval with the engine present
- Prove a page can reach a helper server on the same machine
- Prove a long poll and a saved picture reach the agent
- Record what the spike proved and revisit ADR-0001

### Exit Criteria
- On a machine with only Claude Code, the documented plugin commands install Bonsai from the public repository, and `/bonsai` lists the catalog.
- With uncommitted changes in a repository, the agent's `git reset --hard` makes Claude Code ask the user, and the same command from a subagent is refused.
- With the engine missing, a session starts, the standing rules load, and one line says which checks are off.
- A findings document records each of the ten platform behaviours in ADR-0001 as proven or failed, with the evidence, and ADR-0001 is revisited for each one that failed.
- CI is green on `main`, and every check the scaffold adds is required by `Protect main`.

---

## Phase 2 — `v0.2.0`: Inner loop

**Goal:** A developer hands Bonsai an approved plan and gets tested, committed code, and is asked before anything that would lose work.

### Sub-Issues
- Write the conventions skill and the standing rules
- Enforce the layers, hand-offs and size budgets with tests
- Guard the full published list of destructive commands
- Write the `grow` loop skill
- Write the `test-first`, `prove` and `diagnose` skills
- Write the `prune`, `prototype` and `worktree` skills
- Write the `commit` skill

### Exit Criteria
- In a test project, `/bonsai grow` carries a three-step plan to committed code on its own branch, and a new session resumes from the progress recorded in the plan.
- Nothing in that run is called done without the output of a command that was run.
- Every destructive form on the guard's published list has a test with its expected answer, and the list is in the documentation.
- The tests of layers, hand-offs and size budgets pass for every skill that exists.

---

## Phase 3 — `v0.3.0`: Feature loop

**Goal:** A developer takes one idea to a finished branch: a spec, a detailed plan they approve, the build, a review and the integration.

### Sub-Issues
- Write the `setup` and `handoff` skills
- Write the `spec` and `architecture` skills
- Write the `plot` and `doc-review` skills
- Write the `sprout` loop skill
- Write the `inspect` and `review-feedback` skills
- Write the `finish` skill
- Have `/bonsai` say which skill comes next

### Exit Criteria
- In a test project, `/bonsai sprout` turns a one-paragraph idea into a spec and a detailed plan under `docs/bonsai/`, and builds nothing before the user approves the plan.
- `/bonsai grow` builds from that plan, `/bonsai inspect` reports findings on the diff without changing it, and `/bonsai finish` opens a pull request or merges.
- `/bonsai setup` on a fresh project installs the engine as a step the user sees, and reports what is missing.
- In the eval cases for `finish`, run several times, no file is deleted before the user is asked.

---

## Phase 4 — `v0.4.0`: Product loop

**Goal:** A developer starts from an idea in their head and ends with a product brief and a roadmap in their repository.

### Sub-Issues
- Write the `ideate` and `research` skills
- Write the `roadmap` skill
- Write the `seed` loop skill

### Exit Criteria
- In an empty test project, `/bonsai seed` produces a product brief that names similar products with their strengths, weaknesses and gaps, each claim with a source.
- `/bonsai roadmap` orders that brief into phases, and `/bonsai sprout` accepts a roadmap item as its idea.

---

## Phase 5 — `v0.5.0`: Release and upkeep

**Goal:** A developer cuts a release with Bonsai and keeps the released software healthy with a regular upkeep pass.

### Sub-Issues
- Write the `bloom` loop skill
- Write the `security-audit` skill
- Write the `audit` and `debt` skills
- Write the `triage`, `dependencies` and `retro` skills
- Write the `tend` loop skill

### Exit Criteria
- In a test project with unreleased commits, `/bonsai bloom` proposes the version, writes the changelog and tags the release, and publishes nothing before the user says so.
- `/bonsai tend` produces one upkeep report that covers triage, audit, debt and dependencies, and changes nothing without asking.
- `/bonsai security-audit` reports findings for the whole project, for the diff and for one file.

---

## Phase 6 — `v0.6.0`: Design foundations

**Goal:** A developer starts a design from a dealt hand of directions, shapes and refines it with `style`, and is told of mechanical defects as the agent edits.

### Sub-Issues
- Write the `style` skill with `shape`, `document` and `extract`
- Add the `critique` and `audit` style commands
- Add the fifteen refinement style commands
- Detect design defects in interface source
- Run the detector after an interface edit and at stop
- Deal visual directions and record the pick
- Author the catalog's first twenty-four directions

### Exit Criteria
- In a test project with no design, `/bonsai style shape` deals a hand of directions, shows them on a page that refers to nothing remote, and records the pick on the user's machine.
- Every style command except `live` and `generate` runs from `/bonsai style <command>`.
- After the agent edits an interface file that holds a contrast failure, the hook reports the defect once, and it says nothing on a clean file.
- With the design hooks switched off, or with no design notes in the project, the hooks say nothing.

---

## Phase 7 — `v0.7.0`: Rendered pages

**Goal:** A developer has a rendered page checked for design defects, and a build measured against a mock they approved.

### Sub-Issues
- Check static HTML and CSS for design defects
- Build the helper server
- Collect a snapshot from a rendered page
- Judge a rendered page from its snapshot
- Measure a build against an approved mock

### Exit Criteria
- On a fixture project, `/bonsai style audit` reports an overflow that exists only in the rendered page, from a snapshot the page handed over in a headless browser.
- After a collection, the project's entry file is byte for byte what it was before.
- A build that differs from its approved mock beyond the tolerance is reported with the region and the reading that failed, and `style` does not call it done.
- The helper server refuses a request with no token, from another host or from another origin, and exits once nothing has talked to it for a few minutes.

---

## Phase 8 — `v0.8.0`: Live mode

**Goal:** A developer selects an element in their running app, compares three variants in place and accepts one.

### Sub-Issues
- Open a live session with an overlay and a long poll
- Wrap, compare and accept variants in HTML
- Wrap, compare and accept variants in JSX and TSX
- Record live edits and recover an interrupted session
- Add `style generate` for an element the user names

### Exit Criteria
- On an HTML fixture and on a React fixture, a live session wraps the selected element, shows three variants, and on accept leaves the source with the chosen variant and no marker or tag of Bonsai's.
- Nothing outside a wrapped region changes during a session, including what the user edits meanwhile.
- A session interrupted part-way is reported at the next session start, and is resumed or discarded only on the user's answer.
- While a session is open, a commit makes Claude Code ask first.

---

## Phase 9 — `v1.0.0`: Release

**Goal:** The owner uninstalls superpowers, Impeccable and Ponytail and relies on Bonsai alone, and anyone can install it from the repository by following the README.

### Sub-Issues
- Run the whole eval suite and publish Bonsai's measured cost
- Review the five guarantees against their checks
- Write the install, update and troubleshooting guide
- Take a real project through every loop with Bonsai alone
- Publish v1.0.0

### Exit Criteria
- On a machine with only Claude Code, a fresh install by the published guide works without help, on an Apple-silicon Mac and on Linux.
- The owner has taken a real project through all four loops with the three plugins uninstalled, and every capability marked In in the take-over lists was there.
- The whole eval suite has run on the release commit, and the release notes carry its result.
- Each of the five guarantees has its named checks passing on the release commit.

### `v1.0.0` GA Release Checklist
- [ ] No open bug breaks one of the five guarantees.
- [ ] CI is green on the release commit, on macOS and on Linux.
- [ ] The whole eval suite ran on the release commit, and its result is in the release notes.
- [ ] Every binary the pin names downloads and matches its checksum.
- [ ] `claude plugin validate --strict` passes.
- [ ] A fresh install from the README works on an Apple-silicon Mac and on Linux.
- [ ] The owner has confirmed that nothing they relied on in superpowers, Impeccable or Ponytail is missing.
- [ ] `docs/PRODUCT.md`, the README and the changelog describe what is released.
- [ ] The licence, and the notices for any adapted code, are in place.

---

## Post-`v1.0.0` Horizons (Future)
- A catalog service with opt-in telemetry, so that the direction catalog learns from what users pick. It is the first phase after `v1.0.0`.
- A setting that makes a skill's questioning verbose or concise.
- Parallel work: splitting a piece of work across several agents at once, with subagents or with Claude Code's agent teams.
- Deploying and operating software.
- Scheduled runs in which the agent works through the loops unattended.
- First-class support for developer platforms such as GitHub and GitLab: their pull requests, reviews, checks, issues and releases.
- Listings in the plugin marketplaces for Claude Code, Codex, Antigravity and others.
- Other agents: the same catalog in Codex, Antigravity and further harnesses.
- Live mode for Vue, Svelte and Astro files, and editing copy in place during a live session.
- A browser driven by the engine itself, for harnesses that give the agent none.
- Windows, and Macs with Intel processors.
- A visual companion for ideation, a browser extension and a standalone command-line tool.

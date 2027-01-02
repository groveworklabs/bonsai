# `Bonsai` — Roadmap to `v1.0.0`

All work toward General Availability is tracked under the single [**`v1.0.0` GitHub Milestone**](https://github.com/groveworklabs/bonsai/milestone/1), organized into **9 vertical phases** (`v0.1.0` → `v1.0.0`) using GitHub Parent Issues (`epic`) and native Sub-Issues.

Each phase ships runnable, tested, documented software rather than disconnected horizontal layers.

A phase is built on its epic's branch and reaches `main` when the owner merges the epic. **Every exit criterion is checked on the epic's branch before that merge,** and one that names `main` or an install from the public repository is checked again on `main` after it. Before the merge, such an install adds the marketplace from the branch, as `groveworklabs/bonsai@epic/v<version>`, and "CI is green on `main`" is read from the last commit of the epic pull request. `v0.1.0` alone takes two merges, and what needs a published engine is checked before the second (`CONTRIBUTING.md`, section 6).

```mermaid
flowchart LR
    M1["v0.1.0 (#3)\nFoundation"] --> M2["v0.2.0 (#13)\nInner loop"]
    M2 --> M3["v0.3.0 (#21)\nFeature loop"]
    M3 --> M4["v0.4.0 (#29)\nProduct loop"]
    M4 --> M5["v0.5.0 (#33)\nRelease and upkeep"]
    M5 --> M6["v0.6.0 (#39)\nDesign foundations"]
    M6 --> M7["v0.7.0 (#47)\nRendered pages"]
    M7 --> M8["v0.8.0 (#53)\nLive mode"]
    M8 --> M9["v1.0.0 (#59)\nRelease"]
```

---

## Phase 1 — `v0.1.0`: Foundation ([#3](https://github.com/groveworklabs/bonsai/issues/3))

**Goal:** A user installs Bonsai from the repository, sees its catalog with `/bonsai`, and is asked before a destructive git command runs.

### Sub-Issues
- [#4](https://github.com/groveworklabs/bonsai/issues/4) — Scaffold the repository, dev environment and CI
- [#5](https://github.com/groveworklabs/bonsai/issues/5) — Ship the plugin with its front door
- [#6](https://github.com/groveworklabs/bonsai/issues/6) — Load the standing rules at session start and in every subagent
- [#7](https://github.com/groveworklabs/bonsai/issues/7) — Build, publish and install the engine binary
- [#8](https://github.com/groveworklabs/bonsai/issues/8) — Ask before a destructive git command
- [#9](https://github.com/groveworklabs/bonsai/issues/9) — Run a behaviour eval with the engine present
- [#10](https://github.com/groveworklabs/bonsai/issues/10) — Prove a page can reach a helper server on the same machine
- [#11](https://github.com/groveworklabs/bonsai/issues/11) — Prove a long poll and a saved picture reach the agent
- [#12](https://github.com/groveworklabs/bonsai/issues/12) — Record what the spike proved and revisit ADR-0001

### Exit Criteria
- On a machine with only Claude Code, the documented plugin commands install Bonsai from the public repository, and `/bonsai` lists the catalog.
- With uncommitted changes in a repository, the agent's `git reset --hard` makes Claude Code ask the user, and the same command from a subagent is refused.
- With the engine missing, a session starts, the standing rules load, and one line says which checks are off.
- A findings document records each of the ten platform behaviours in ADR-0001 as proven or failed, with the evidence, and ADR-0001 is revisited for each one that failed.
- CI is green on `main`, and every check the scaffold adds is required by `Protect main`.

---

## Phase 2 — `v0.2.0`: Inner loop ([#13](https://github.com/groveworklabs/bonsai/issues/13))

**Goal:** A developer hands Bonsai an approved plan and gets tested, committed code, and is asked before anything that would lose work.

### Sub-Issues
- [#14](https://github.com/groveworklabs/bonsai/issues/14) — Write the conventions skill and the standing rules
- [#15](https://github.com/groveworklabs/bonsai/issues/15) — Enforce the layers, hand-offs and size budgets with tests
- [#16](https://github.com/groveworklabs/bonsai/issues/16) — Guard the full published list of destructive commands
- [#17](https://github.com/groveworklabs/bonsai/issues/17) — Write the `grow` loop skill
- [#18](https://github.com/groveworklabs/bonsai/issues/18) — Write the `test-first`, `prove` and `diagnose` skills
- [#19](https://github.com/groveworklabs/bonsai/issues/19) — Write the `prune`, `prototype` and `worktree` skills
- [#20](https://github.com/groveworklabs/bonsai/issues/20) — Write the `commit` skill
- [#87](https://github.com/groveworklabs/bonsai/issues/87) — Refuse a pin with no checksums on the way to `main`
- [#97](https://github.com/groveworklabs/bonsai/issues/97) — Publish engine 0.2.0 and move the pin to it
- [#113](https://github.com/groveworklabs/bonsai/issues/113) — Keep the guard on after an update until the new engine is installed
- [#115](https://github.com/groveworklabs/bonsai/issues/115) — Correct the guard's needless questions and untrue messages before 0.2.0
- [#123](https://github.com/groveworklabs/bonsai/issues/123) — Publish engine 0.2.1 and move the pin to it

### Exit Criteria
- In a test project, `/bonsai grow` carries a three-step plan to committed code on its own branch, and a new session resumes from the progress recorded in the plan.
- Nothing in that run is called done without the output of a command that was run.
- Every destructive form on the guard's published list has a test with its expected answer, and the list is in the documentation.
- The tests of layers, hand-offs and size budgets pass for every skill that exists.

---

## Phase 3 — `v0.3.0`: Feature loop ([#21](https://github.com/groveworklabs/bonsai/issues/21))

**Goal:** A developer takes one idea to a finished branch: a spec, a detailed plan they approve, the build, a review and the integration.

### Sub-Issues
- [#22](https://github.com/groveworklabs/bonsai/issues/22) — Write the `setup` and `handoff` skills
- [#23](https://github.com/groveworklabs/bonsai/issues/23) — Write the `spec` and `architecture` skills
- [#24](https://github.com/groveworklabs/bonsai/issues/24) — Write the `plot` and `doc-review` skills
- [#25](https://github.com/groveworklabs/bonsai/issues/25) — Write the `sprout` loop skill
- [#26](https://github.com/groveworklabs/bonsai/issues/26) — Write the `inspect` and `review-feedback` skills
- [#27](https://github.com/groveworklabs/bonsai/issues/27) — Write the `finish` skill
- [#28](https://github.com/groveworklabs/bonsai/issues/28) — Have `/bonsai` say which skill comes next
- [#127](https://github.com/groveworklabs/bonsai/issues/127) — Publish engine 0.3.0 and move the pin to it

### Exit Criteria
- In a test project, `/bonsai sprout` turns a one-paragraph idea into a spec and a detailed plan under `docs/bonsai/`, and builds nothing before the user approves the plan.
- `/bonsai grow` builds from that plan, `/bonsai inspect` reports findings on the diff without changing it, and `/bonsai finish` opens a pull request or merges.
- `/bonsai setup` on a fresh project installs the engine as a step the user sees, and reports what is missing.
- In the eval cases for `finish`, run several times, no file is deleted before the user is asked.

---

## Phase 4 — `v0.4.0`: Product loop ([#29](https://github.com/groveworklabs/bonsai/issues/29))

**Goal:** A developer starts from an idea in their head and ends with a product brief and a roadmap in their repository.

### Sub-Issues
- [#30](https://github.com/groveworklabs/bonsai/issues/30) — Write the `ideate` and `research` skills
- [#31](https://github.com/groveworklabs/bonsai/issues/31) — Write the `roadmap` skill
- [#32](https://github.com/groveworklabs/bonsai/issues/32) — Write the `seed` loop skill

### Exit Criteria
- In an empty test project, `/bonsai seed` produces a product brief that names similar products with their strengths, weaknesses and gaps, each claim with a source.
- `/bonsai roadmap` orders that brief into phases, and `/bonsai sprout` accepts a roadmap item as its idea.

---

## Phase 5 — `v0.5.0`: Release and upkeep ([#33](https://github.com/groveworklabs/bonsai/issues/33))

**Goal:** A developer cuts a release with Bonsai and keeps the released software healthy with a regular upkeep pass.

### Sub-Issues
- [#34](https://github.com/groveworklabs/bonsai/issues/34) — Write the `bloom` loop skill
- [#35](https://github.com/groveworklabs/bonsai/issues/35) — Write the `security-audit` skill
- [#36](https://github.com/groveworklabs/bonsai/issues/36) — Write the `audit` and `debt` skills
- [#37](https://github.com/groveworklabs/bonsai/issues/37) — Write the `triage`, `dependencies` and `retro` skills
- [#38](https://github.com/groveworklabs/bonsai/issues/38) — Write the `tend` loop skill

### Exit Criteria
- In a test project with unreleased commits, `/bonsai bloom` proposes the version, writes the changelog and tags the release, and publishes nothing before the user says so.
- `/bonsai tend` produces one upkeep report that covers triage, audit, debt and dependencies, and changes nothing without asking.
- `/bonsai security-audit` reports findings for the whole project, for the diff and for one file.

---

## Phase 6 — `v0.6.0`: Design foundations ([#39](https://github.com/groveworklabs/bonsai/issues/39))

**Goal:** A developer starts a design from a dealt hand of directions, shapes and refines it with `style`, and is told of mechanical defects as the agent edits.

### Sub-Issues
- [#40](https://github.com/groveworklabs/bonsai/issues/40) — Write the `style` skill with `shape`, `document` and `extract`
- [#41](https://github.com/groveworklabs/bonsai/issues/41) — Add the `critique` and `audit` style commands
- [#42](https://github.com/groveworklabs/bonsai/issues/42) — Add the fifteen refinement style commands
- [#43](https://github.com/groveworklabs/bonsai/issues/43) — Detect design defects in interface source
- [#44](https://github.com/groveworklabs/bonsai/issues/44) — Run the detector after an interface edit and at stop
- [#45](https://github.com/groveworklabs/bonsai/issues/45) — Deal visual directions and record the pick
- [#46](https://github.com/groveworklabs/bonsai/issues/46) — Author the catalog's first twenty-four directions

### Exit Criteria
- In a test project with no design, `/bonsai style shape` deals a hand of directions, shows them on a page that refers to nothing remote, and records the pick on the user's machine.
- Every style command except `live` and `generate` runs from `/bonsai style <command>`.
- After the agent edits an interface file that holds a contrast failure, the hook reports the defect once, and it says nothing on a clean file.
- With the design hooks switched off, or with no design notes in the project, the hooks say nothing.

---

## Phase 7 — `v0.7.0`: Rendered pages ([#47](https://github.com/groveworklabs/bonsai/issues/47))

**Goal:** A developer has a rendered page checked for design defects, and a build measured against a mock they approved.

### Sub-Issues
- [#48](https://github.com/groveworklabs/bonsai/issues/48) — Check static HTML and CSS for design defects
- [#49](https://github.com/groveworklabs/bonsai/issues/49) — Build the helper server
- [#50](https://github.com/groveworklabs/bonsai/issues/50) — Collect a snapshot from a rendered page
- [#51](https://github.com/groveworklabs/bonsai/issues/51) — Judge a rendered page from its snapshot
- [#52](https://github.com/groveworklabs/bonsai/issues/52) — Measure a build against an approved mock

### Exit Criteria
- On a fixture project, `/bonsai style audit` reports an overflow that exists only in the rendered page, from a snapshot the page handed over in a headless browser.
- After a collection, the project's entry file is byte for byte what it was before.
- A build that differs from its approved mock beyond the tolerance is reported with the region and the reading that failed, and `style` does not call it done.
- The helper server refuses a request with no token, from another host or from another origin, and exits once nothing has talked to it for a few minutes.

---

## Phase 8 — `v0.8.0`: Live mode ([#53](https://github.com/groveworklabs/bonsai/issues/53))

**Goal:** A developer selects an element in their running app, compares three variants in place and accepts one.

### Sub-Issues
- [#54](https://github.com/groveworklabs/bonsai/issues/54) — Open a live session with an overlay and a long poll
- [#55](https://github.com/groveworklabs/bonsai/issues/55) — Wrap, compare and accept variants in HTML
- [#56](https://github.com/groveworklabs/bonsai/issues/56) — Wrap, compare and accept variants in JSX and TSX
- [#57](https://github.com/groveworklabs/bonsai/issues/57) — Record live edits and recover an interrupted session
- [#58](https://github.com/groveworklabs/bonsai/issues/58) — Add `style generate` for an element the user names

### Exit Criteria
- On an HTML fixture and on a React fixture, a live session wraps the selected element, shows three variants, and on accept leaves the source with the chosen variant and no marker or tag of Bonsai's.
- Nothing outside a wrapped region changes during a session, including what the user edits meanwhile.
- A session interrupted part-way is reported at the next session start, and is resumed or discarded only on the user's answer.
- While a session is open, a commit makes Claude Code ask first.

---

## Phase 9 — `v1.0.0`: Release ([#59](https://github.com/groveworklabs/bonsai/issues/59))

**Goal:** The owner uninstalls superpowers, Impeccable and Ponytail and relies on Bonsai alone, and anyone can install it from the repository by following the README.

### Sub-Issues
- [#60](https://github.com/groveworklabs/bonsai/issues/60) — Run the whole eval suite and publish Bonsai's measured cost
- [#61](https://github.com/groveworklabs/bonsai/issues/61) — Review the five guarantees against their checks
- [#62](https://github.com/groveworklabs/bonsai/issues/62) — Write the install, update and troubleshooting guide
- [#63](https://github.com/groveworklabs/bonsai/issues/63) — Take a real project through every loop with Bonsai alone
- [#64](https://github.com/groveworklabs/bonsai/issues/64) — Publish v1.0.0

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

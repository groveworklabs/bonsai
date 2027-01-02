---
name: bonsai
description: Says where the project stands and what comes next, lists Bonsai's skills, or loads the one named. Use on /bonsai, and when asked where we were, what is next, what to do now or which skills there are.
metadata:
  layer: front-door
  stage: none
  calls: any
  reads: spec decision-record plan report handoff
  writes: none
---

# Bonsai

This skill is given `<skill> [argument]`, or nothing. It loads a skill, or says what comes next and lists the skills. It does no other work itself. A leading `/` or `bonsai:` on the first word is not part of the skill's name.

**When the first word is a skill in the table below,** load that skill, under its full name `bonsai:<skill>`, before you look at anything. Give it everything after the first word as its argument, word for word, and follow it. When the word is `bonsai`, take it as nothing given.

**When nothing was given,** read [references/what-comes-next.md](references/what-comes-next.md), and say what comes next as it says there. Below that, list the skills: show each layer in the order of the table, with its skills and their one line each, and say that `/bonsai <skill> [argument]` starts one. Then stop: the user starts the next skill.

**When the user asked what comes next or where they were,** in whatever words, do the same without the list, and say that `/bonsai` shows it.

**When the first word is neither,** say that Bonsai has no skill of that name, and list the skills in the same way, without saying what comes next. Do not pick another skill in its place.

| Layer | Skill | What it does |
| :--- | :--- | :--- |
| front-door | `bonsai` | Says what comes next and lists the skills, or loads the one you name. |
| conventions | `conventions` | States how a Bonsai skill asks, stops, proves its work and writes documents. |
| loop | `grow` | Builds an approved plan step by step, to tested and committed code. |
| stage | `spec` | Writes what one change must do, or refines a spec that exists. |
| stage | `architecture` | Weighs the ways to build a system, and records the decision. |
| stage | `plot` | Breaks an approved spec into a plan that can be built without a question. |
| stage | `doc-review` | Reviews a spec, a plan or a decision record against the code, and changes nothing. |
| stage | `inspect` | Reviews a change and reports what is wrong with it, without fixing it. |
| stage | `finish` | Merges a branch, opens a pull request, keeps it or discards it, as you choose. |
| stage | `review-feedback` | Weighs review feedback, fixes what holds up and declines the rest. |
| technique | `test-first` | Writes the failing test before the code. |
| technique | `prove` | Checks each claim with a command before it is made. |
| technique | `diagnose` | Finds the root cause of a failure before anything is fixed. |
| technique | `prune` | Cuts changed code down to the least that works. |
| technique | `commit` | Makes commits in the project's own convention. |
| technique | `prototype` | Settles one question with a throwaway, and records the answer. |
| technique | `worktree` | Makes a worktree for a piece of work, or removes one safely. |
| project | `setup` | Prepares a project for Bonsai, and checks that the engine and the rest are in order. |
| project | `handoff` | Writes down where a session stopped, or picks up where one did. |

---
name: bonsai
description: Lists Bonsai's skills, or loads the one that is named. Use when the user types /bonsai, names a Bonsai skill to start, or asks which Bonsai skills there are.
metadata:
  layer: front-door
  stage: none
  calls: any
  reads: none
  writes: none
---

# Bonsai

This skill is given `<skill> [argument]`, or nothing. It loads a skill or lists the skills, and does no other work itself. A leading `/` or `bonsai:` on the first word is not part of the skill's name.

**When the first word is a skill in the table below,** load that skill, under its full name `bonsai:<skill>`. Give it everything after the first word as its argument, word for word, and follow it. When the word is `bonsai`, list the skills instead.

**When nothing was given,** list the skills: show each layer in the order of the table, with its skills and their one line each, and say that `/bonsai <skill> [argument]` starts one. Then stop.

**When the first word is not in the table,** say that Bonsai has no skill of that name, and list the skills in the same way. Do not pick another skill in its place.

| Layer | Skill | What it does |
| :--- | :--- | :--- |
| front-door | `bonsai` | Lists the skills, or loads the one you name. |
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

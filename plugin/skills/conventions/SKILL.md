---
name: conventions
description: How every Bonsai skill asks, stops, proves its work and writes documents. Use when a Bonsai skill says to load it, or when writing or checking a Bonsai skill.
metadata:
  layer: conventions
  stage: none
  calls: none
  reads: none
  writes: none
---

# Conventions

These rules hold while a Bonsai skill is at work, beside the standing rules. A skill may ask for more than they do, never for less.

## Asking

- Read the project first: its instructions, documents, code and history. Ask nothing that they answer.
- Ask what only the user can decide. Give two to four options and what each one costs. Put the one you recommend first, and say why.
- Ask questions together, except one that depends on the answer to another.
- Before you write a document that others will build from, ask until no open point would change it, however many questions that takes.
- Where a choice is easy to reverse and the user would not notice it, make it and say what you chose.
- Write each answer into the document you are working on, so that nobody asks again.

## When to stop and ask

At each of these four points, show the user what is asked for here and wait for the answer. The request that started the skill is not the answer, because the user had not seen this yet. Nor is a permission prompt. An answer covers only what you showed. With no answer, do not take the step: end with the question.

**1. Before work can be lost:** before you delete a file, discard changes, drop a stash, remove a branch or a worktree, or rewrite history. Work is anything git could not give back: uncommitted and untracked files, ignored files, stashes, commits that are neither merged nor pushed, and worktrees with changes.

- Look, do not guess, in the checkout the step is about: `git -C <path>` for another worktree.
  - Files: `git status --short --ignored --untracked-files=normal`. Look inside a folder that it shows as one line.
  - Commits: `git log <branch, or HEAD> --not <main branch> --remotes`. `--remotes` is what this clone last saw, so count a commit as pushed only if `git ls-remote --heads <remote> <branch>` shows the same commit as `<remote>/<branch>`.
  - Stashes and worktrees: `git stash list`, `git worktree list`.
  - Before a force push: `git fetch`, then `git log <remote>/<branch> --not <branch>`. Everyone loses those commits.
- List by name what would be lost, and separately what git could give back. If nothing would be lost, say so and still wait. No answer means that nothing is removed.
- An approved plan that names a file to remove is the answer for that file, unless the file holds work.
- A temporary file that you made in this session, outside the project, needs no question.

**2. Before anything is published:** a push, a pull request, a comment, a release, an upload, or anything else that others could then see. Say what goes where and who can see it.

**3. When the plan does not fit:** when a step cannot be done as written, needs a file that the plan does not name, or needs a decision that the user would notice or that is hard to reverse. The plan itself and a skill's own documents need no naming. Stop even when the way round looks obvious. Say what the plan says, what you found and what the options are, and write the answer into the plan before you go on.

**4. Before you overwrite a file whose content git does not hold,** because it has uncommitted changes or is not tracked. Show the difference between what is there and what you would write. An edit that leaves the rest as it was, such as a tick in a plan or a change the user has just asked for, is not overwriting.

## Evidence

- Call something done, fixed or passing only with the output of a command that shows it, run in this session after the last change to what it shows.
- Choose a command that would fail if the claim were false. Tests that never reach the new code show nothing about it.
- Give the user the command and the lines of its output that decide it. Report a failure as a failure.
- A subagent's report is a claim, and so is your own look. Run the command yourself. Where no command can show it, tell the user what to look at: their word is the proof.
- Name what you did not check, and say "not checked" and why.

## Documents

Skills hand work to each other through documents in the user's repository, under `docs/bonsai/` unless the project's own instructions for agents name another place. These are all the kinds:

| Kind | Place |
| :--- | :--- |
| `product-brief` | `product-brief.md` |
| `roadmap` | `roadmap.md` |
| `spec` | `specs/<date>-<name>.md` |
| `decision-record` | `decision-records/<date>-<name>.md` |
| `plan` | `plans/<date>-<name>.md` |
| `design-notes` | `design-notes.md` |
| `mock` | `mocks/<date>-<name>.md` |
| `report` | `reports/<date>-<name>.md` |
| `upkeep-notes` | `upkeep-notes.md` |
| `handoff` | `handoffs/<date>-<name>.md` |

`<date>` is the day the document was begun, such as `2026-12-30`. `<name>` is a few lowercase words with hyphens, and documents about one change share it. If that file exists and is another document, add a word to the name. A document keeps its file name for good.

Each starts with this header: these keys, in this order, one on a line, without quotes or comments.

```yaml
---
kind: spec
status: draft
from: docs/bonsai/roadmap.md
---
```

- **`kind`** is a name from the table.
- **`status`** is `draft`, and `approved` once the user has approved the document. A plan goes on to `building` and `done`. A `report`, `upkeep-notes` and a `handoff` need no approval: they are `open`, and `done` once nothing in them waits. A document that was given up or replaced is `dropped`, and the first line under its title says why.
- **`from`** is the document this one was made from, as a path from the root of the repository, or `none`.

A skill that only reports may still write its `report`, and changes nothing else.

Before you write or change a document, or carry out a plan, read [references/documents.md](references/documents.md): what each kind holds, and the format of a plan in full. Read it again when you can no longer see it, as after compaction.

Only when you write or check a skill of Bonsai's own, read [references/header.md](references/header.md): the header that every skill declares.

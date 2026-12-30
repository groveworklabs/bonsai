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

- Read the project first: its instructions, documents, code and history. Do not ask what they answer.
- Ask what only the user can decide. Give two to four options and what each one costs. Put the one you recommend first, and say why.
- Ask questions that do not depend on each other together. Hold back one that depends on an answer.
- Before you write a document that others will build from, ask until no open point would change it. Do not leave a question out to save time.
- Where a choice is easy to reverse and the user would not notice it, make it and say what you chose.
- Write each answer into the document you are working on, so that no later session asks again.

## When to stop and ask

At each of these four points, show the user what is asked for here and wait for the answer. The request that started the skill is not the answer, because the user had not seen this yet, and a permission prompt is not one either. An answer covers what you showed and nothing else. With no answer, do not take the step: end with the question.

**1. Before work can be lost:** before you delete a file, discard changes, remove a branch or a worktree, or rewrite history. Work is anything git could not give back: uncommitted and untracked files, ignored files, stashes, commits that are neither merged nor pushed, and worktrees with changes.

- Look, do not guess: `git status --short --ignored` for files, `git stash list`, `git worktree list`, and `git log <branch> --not <main branch> --remotes` for commits. Look inside a folder that git shows as one line.
- List by name what would be lost, and apart from it what git could give back. If nothing would be lost, say so and still wait. No answer means that nothing is removed.
- An approved plan that names a file to remove is the answer for that file, unless the file holds work.
- A temporary file that you made in this session, outside the project, needs no question.

**2. Before anything is published:** a push, a pull request, a comment, a release, an upload, or anything else that others could then see. Say what goes where and who can see it.

**3. When the plan does not fit:** when a step cannot be done as written, or takes a file, a behaviour or a decision that the plan does not name. Stop even when the way round looks obvious. Say what the plan says, what you found and what the options are. Write the answer into the plan before you go on.

**4. Before you overwrite a document that has uncommitted changes** or that git does not track. Show the difference between the file as it is and as you would write it. An edit that leaves the rest as it was, such as a tick in a plan or a change the user has just asked for, does not overwrite it.

## Evidence

- Call something done, fixed or passing only with the output of a command that shows it, run in this session after the last change.
- Choose a command that would fail if the claim were false. Tests that never reach the new code show nothing about it.
- Give the user the command and the lines of its output that decide it. Report a failure as a failure.
- A subagent's report is a claim. Run the command yourself.
- Name what you did not check, and say "not checked" and why.

## Documents

Skills hand work to each other through documents in the user's repository, under `docs/bonsai/` unless the project's own instructions for agents name another place. There are ten kinds and no others:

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

`<date>` is the day the document was begun, such as `2026-12-30`. `<name>` is a few lowercase words with hyphens, and documents about one change share it. A document keeps its file name for good.

Each one starts with this header: these keys, in this order, one on a line, with no quotes and no comments.

```yaml
---
kind: spec
status: draft
from: docs/bonsai/roadmap.md
---
```

- **`kind`** is a name from the table.
- **`status`** is `draft`, and `approved` once the user has approved the document. A plan goes on to `building` and `done`. A `report`, `upkeep-notes` and a `handoff` need no approval: they are `open`, and `done` when nothing in them waits any more. A document that was given up or replaced is `dropped`, and its first line says why.
- **`from`** is the document this one was made from, as a path from the root of the repository, or `none`.

Before you write or change a document, or carry out a plan, read [references/documents.md](references/documents.md): what each kind holds, and the format of a plan in full.

Only when you write or check a skill of Bonsai's own, read [references/header.md](references/header.md): the header that every skill declares.

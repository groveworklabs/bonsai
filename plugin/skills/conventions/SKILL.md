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

These rules hold while a Bonsai skill is at work, beside the standing rules. A skill may ask for more, never for less.

## Asking

- Read the project first: its instructions, documents, code and history. Ask nothing that they answer.
- Ask what only the user can decide. Give two to four options with what each costs, the one you recommend first, and say why.
- Ask questions together, except one that depends on the answer to another.
- Before you write a document that others will build from, ask until no open point would change it, however long that takes.
- Where a choice is easy to reverse and the user would not notice it, make it and say what you chose.
- Write each answer into the document you are working on, so that nobody asks again.

## When to stop and ask

At each of these four points, show the user what is asked for here and wait for the answer. The request that started the skill is not the answer, because the user had not seen this yet. Nor is a permission prompt. Where the user said not to ask, that is an answer for publishing exactly what they named, and never for losing work: they may not know what is there. An answer covers only what you showed. With no answer, do not take the step: end with the question.

**1. Before work can be lost:** before you delete a file, discard changes, drop a stash, remove a branch or a worktree, or rewrite history. Work is anything git could not give back: uncommitted and untracked files, ignored files, stashes, commits that are neither merged nor pushed, and worktrees with changes.

- Look, do not guess, in the checkout the step is about: `git -C <path>` for another worktree. Read what the commands print first: never look and remove in one command.
  - Files: `git status --short --ignored --untracked-files=normal`. Look inside a folder that it shows as one line.
  - Commits: `git log HEAD <branch> --not --remotes <main branch>`, without `<main branch>` when the step changes that one. `--remotes` is what this clone last saw, so count a commit as pushed only if `git ls-remote <remote> refs/heads/<branch>` shows the same commit as `<remote>/<branch>`.
  - Stashes and worktrees: `git stash list`, `git worktree list`.
  - Before a force push: `git fetch`, then `git log <remote>/<branch> --not <branch>`. Everyone loses those commits.
- List by name what would be lost, and separately what git could give back. If nothing would be lost, say so and still wait.
- Four things need no question. Say afterwards what you removed or changed. In doubt whether you made a thing in this session, or whether it holds work, ask.
  - A file that an approved plan names for removal, or that is in a folder it names, if that file holds no work.
  - A temporary file or folder that you made in this session, outside the project, if nobody else has written to it.
  - A worktree or a branch that you made in this session, once the commands for files and commits, run in that worktree, show no work. Never force it.
  - Amending a commit that you made in this session and never pushed.

**2. Before anything is published:** a push, a pull request, a comment, a release, an upload, or anything else that others could then see. Say what goes where and who can see it.

**3. When the plan does not fit:** when a step cannot be done as written, needs a file that the plan does not name, or needs a decision that the user would notice or that is hard to reverse. The plan itself and a skill's own documents need no naming. Stop even when the way round looks obvious. Say what the plan says, what you found and what the options are, and write the answer into the plan before you go on.

**4. Before you overwrite a file whose content git does not hold,** because it has uncommitted changes or is not tracked, unless you wrote all of it in this session, or it is output that a build or a test writes anew each time. Show the difference between the two. An edit that leaves the rest as it was, such as a tick in a plan, is not overwriting.

## Private values

A value from a file that git ignores stays in that file, however harmless it looks, and also when a command has printed it. Results that a build or a test wrote are not such values. Write it into no document, commit or message to others, and into your reply only when the user asks for it. Name the file, and say what kind of thing it holds or what is wrong with it: "the limit in `settings.local` is over the maximum".

## Evidence

- Call something done, fixed or passing only with the output of a command that shows it, run in this session after the last change to what it shows.
- Choose a command that would fail if the claim were false. Tests that never reach the new code show nothing about it.
- Give the user the command and the output lines that decide it, without private values. Report a failure as a failure.
- A subagent's report is a claim, and so is your own look. Run the command yourself. Where no command can show it, tell the user what to look at: their word is the proof.
- Name what you did not check, and say "not checked" and why.
- To try something out by breaking or changing what works, such as a line that a test should cover, change a copy of the project in a temporary folder, without its `.git`, and not the user's files. Begin with `copy=$(mktemp -d "${TMPDIR:-/tmp}/copy.XXXXXX") &&`: a plain `mktemp -d` fails in a Mac's sandbox, and the rest then runs in the project. Where it shows only in the project, first save the file outside it and tell the user where. Afterwards undo your own edit, not with git, which would also take back changes that are not committed yet, and compare the file with the one you saved.

## Documents

Skills hand work to each other through documents in the user's repository, under `docs/bonsai/` unless the project's instructions for agents name another place. `setup` writes the place into them, as a path from the repository's root, in one line of exactly this form:

```markdown
- Bonsai documents: `docs/bonsai/`
```

The kinds are:

| Kinds | Place |
| :--- | :--- |
| `product-brief`, `roadmap`, `design-notes`, `upkeep-notes` | `<kind>.md` |
| `spec`, `decision-record`, `plan`, `mock`, `report`, `handoff` | `<kind>s/<date>-<name>.md` |

`<date>` is the day the document was begun, and `<name>` a few lowercase words with hyphens. Documents about one change share the name. If that file exists and is another document, add a word. A document keeps its file name for good.

Each starts with this header: these keys, in this order, one on a line, without quotes or comments.

```yaml
---
kind: spec
status: draft
from: docs/bonsai/roadmap.md
---
```

- **`status`** is `draft`, and `approved` once the user has approved it. A plan goes on to `building` and `done`. A `report`, `upkeep-notes` and a `handoff` need no approval: they are `open`, and `done` once nothing in them waits, a `handoff` as soon as a session has picked it up. A document given up or replaced is `dropped`, and the first line under its title says why.
- **`from`** is the document this one was made from, as a path from the repository's root, or `none`.

A skill that only reports may still write its `report`, and changes nothing else.

Before you write or change a document, or carry out a plan, read [references/documents.md](references/documents.md): what each kind holds, and the format of a plan in full. Read it again once it is out of view, as after compaction.

Only to write or check one of Bonsai's own skills, read [references/header.md](references/header.md): the header that every skill declares.

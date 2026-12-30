---
name: commit
description: Makes git commits in the project's own convention, each holding only the work in hand. Use before every git commit or amend, also when the user only says to commit this.
metadata:
  layer: technique
  stage: commit
  calls: none
  reads: none
  writes: none
---

# Commit

Load `bonsai:conventions` before the first command, unless its text is above already. Only there does it say what to do about a secret, a pushed commit and a question to the user.

Then commit the work in hand: what the user or the skill at work says the commit holds, or else what was done in this session. When neither tells, it is what the user has staged, and with nothing staged, all that changed. This skill never pushes, and makes or changes no branch.

## 1. See where the commit would go

Run `git status`.

- **Nothing to commit:** say so and stop.
- **A detached `HEAD`:** the commit would be on no branch. Ask first where it should go.
- **An unfinished merge, rebase, cherry-pick or revert:** a commit would become part of it. Go on only when finishing it is the work in hand and no file is in conflict. All that it brought in then belongs to the commit, and git's prepared message stays. Otherwise stop and ask.

## 2. Find the project's convention

Look in all three places, once in a session while it stays in view. Where they disagree, the first one wins:

1. **The project's instructions.** Open them, because the history does not show what they ask for. `git ls-files | grep -iE '(agents|claude|contributing)[^/]*$|commitlint|gitlint|gitmessage'` finds the usual ones.
2. **What fills in or checks a message:** a template (`git config commit.template`), a linter's configuration, a `commit-msg` hook.
3. **The history:** `git log --no-merges -15 --format='%h %an%n%B'`, here and on the main branch. Read whole messages: the subject's form, tense, length and scope, the body, the trailers, the language. The convention is what most commits by people share, not what one commit or a bot does.

Follow every part of it. Ask for a value that it needs and you cannot find, such as an issue's number, and make none up.

Where the project has no convention, the message is one short plain line that says what the commit does, with no body. Bring in no form from elsewhere: no type such as `feat:`, no scope, no emoji. The user's instructions and settings on trailers and attribution hold in every project.

## 3. Choose what goes in

Read all that changed: `git status --short --untracked-files=all`, `git diff`, `git diff --staged` and every new file. Take only what belongs to the work in hand.

- **Name every file that you add.** Never use `git add .`, `-A` or `-u`, or `git commit -a`.
- **Exactly this work is staged:** run `git commit` and name no file, because a named file is committed whole.
- **Something else is staged too:** it stays staged and stays out. `git commit -- <files>` takes those files whole and nothing else. A new file needs `git add` first, and a renamed one both its names.
- **A file holds this work and something else:** commit only this work's part. Write a patch with only those lines to a temporary file outside the project, put it in with `git apply --cached`, and name no file. If something else is staged, take it out first: `git write-tree` prints an id that keeps what is staged, `git restore --staged -- <files>` takes files out, and `git restore --source=<id> --staged -- <files>` puts them back after the commit. When you cannot tell the two apart, ask.
- **One commit holds one piece of work.** Where the changes are plainly two, make two.

## 4. Read it before you commit

Read exactly what would be committed: `git diff --staged`, or `git diff HEAD -- <files>` for files you name.

- **A secret, or a value from a file that git ignores,** stops the commit until the user has answered. How to speak of it is under "Private values" in the conventions: read that before you reply.
- **A conflict marker, a leftover from debugging, or a file that should not be there,** such as build output, stays out. Take out what you wrote yourself. Leave anything else where it is.

## 5. Commit

- **When a hook fails,** no commit was made, and what you staged is still staged. Say what failed. Repair what belongs to the work in hand, go back to step 4 and commit again, without amending. Ask about anything else. Never skip a hook, or switch off anything else, such as signing, to get a commit through.
- **When a hook changed files,** as a formatter does, its changes to this commit's files belong to the commit. Add them, commit again and tell the user.

**To amend, reword, squash or replace a commit that exists,** first go through point 1 of "When to stop and ask" in the conventions. It says how to see whether the commit is pushed, what to show, and when no question is needed. Offer a new commit on top as the other option. An amend takes along all that is staged, unless you give it `--only`.

## 6. Show it

Run `git show --stat HEAD` and `git status`. A file that you committed whole and that is still listed was changed by a hook. `git add` it, and if `git diff --staged -- <file>` then shows a change, run `git commit --amend --no-edit -- <file>`.

Tell the user, from that output: the commit and its branch, what is in it, and what you left out, by name, and why. Then go on with the work that the commit was part of.

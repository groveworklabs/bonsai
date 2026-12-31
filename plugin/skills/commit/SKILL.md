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

Load `bonsai:conventions` before you do anything else. The rules on when to ask, on rewriting history and on private values are there, and not here.

Then commit the work in hand: what the user or the skill at work says the commit holds, or else what was done in this session. When neither tells, it is what the user has staged, and with nothing staged, all that changed. This skill never pushes, and makes or changes no branch.

## 1. See where the commit would go

Run `git status`.

- **A commit that exists is to change,** by an amend, a reword or a squash: first go through point 1 of "When to stop and ask" in the conventions, also when the user asked for just that. Offer a new commit on top as the other option. Where that point has you wait, make neither before the answer. An amend takes along all that is staged: `git commit --amend --only` changes the message alone.
- **Nothing to commit, and no commit to change:** say so and stop.
- **A detached `HEAD`:** the commit would be on no branch. Ask first where it should go.
- **An unfinished merge, rebase, cherry-pick or revert:** a commit would become part of it. Go on only when finishing it is the work in hand and no file is in conflict. All that it brought in then belongs to the commit, and git's prepared message stays: `git commit --no-edit` finishes a merge. Otherwise stop and ask.

## 2. Find the project's convention

Look in all three places, once in a session while it stays in view. Where they disagree, the first one wins:

1. **The project's instructions.** Open them: the history does not show what they ask for. `git ls-files ':/' | grep -iE '(agents|claude|contributing)[^/]*$|commitlint|gitlint|gitmessage'` finds the usual ones.
2. **What fills in or checks a message:** a template (`git config commit.template`), a linter's configuration, a `commit-msg` hook.
3. **The history:** `git log --no-merges -15 --format='%h %an%n%B'`, here and on the main branch.

Follow every part of it. Ask for a value that it needs and you cannot find, such as an issue's number, and make none up.

Where the project has no convention, the message is one short plain line that says what the commit does, with no body. Bring in no form from elsewhere: no type such as `feat:`, no scope, no emoji. The user's instructions and settings on trailers and attribution hold in every project.

## 3. Choose what goes in

Read all that changed: `git status --short --untracked-files=all`, `git diff`, `git diff --staged` and every new file. Take only what belongs to the work in hand.

- **Name every file that you add.** Never use `git add .`, `-A` or `-u`, or `git commit -a`. Name no file to `git commit`, which would take it whole from the folder.
- **Something else is staged too:** it stays staged and stays out, so never unstage it. Build the commit in an index of its own, where `<index>` is a path in a new temporary folder:

  ```sh
  GIT_INDEX_FILE=<index> git read-tree HEAD  # not before the first commit
  GIT_INDEX_FILE=<index> git add <files>  # or `git rm --cached <files>`, or `git apply` as below
  GIT_INDEX_FILE=<index> git commit  # after step 4
  git add <files>  # the second line again, for the user's own index
  ```

  Without the last line, the user's index would undo the commit. Leave it out only for a change that was staged already.
- **A file holds this work and something else:** commit only this work's part. Write a patch with only those lines to a temporary file outside the project, and put it in with `git apply --cached --recount <patch>`, from the root of the repository. When you cannot tell the two apart, ask.
- **One commit holds one piece of work.** Where the changes are plainly two, make two.

## 4. Read it before you commit

Read exactly what would be committed: `git diff --staged`, with the same `GIT_INDEX_FILE` where you use one.

- **A secret, or a value from a file that git ignores,** in a line that the commit adds, stops the commit until the user has answered.
- **A conflict marker, a leftover from debugging, or a file that should not be there,** such as build output, stays out. Take such lines of your own out of the file, and stage it again as in step 3. Leave files, and anything else, where they are.

## 5. Commit

- **When a hook fails,** no commit was made, and what you staged is still staged. Say what failed. Repair what belongs to the work in hand, go back to step 4 and commit again, without amending. Ask about anything else.
- **Never skip a hook,** or switch off anything else, such as signing, unless the user asks for it after seeing what failed. A request made before the hook ran does not count, because they had not seen it.
- **When a hook changed files,** as a formatter does, its changes to this commit's files belong to the commit. Add them, commit again and tell the user. In a file that you commit in part, add them with a patch too. If the hook adds the rest of that file by itself, stop and ask. Do not get round it, by changing the file or by making the commit in a way that runs no hook.

## 6. Show it

Run `git show --stat HEAD`, `git status` and `git diff --staged`, which has to show what the user had staged and nothing else. A file that you committed whole and that is still listed was changed by a hook: add it again as in step 3, and run `git commit --amend --no-edit` in the same index.

Tell the user, from that output: the commit and its branch, what is in it, and what you left out, by name, and why. Then go on with the work that the commit was part of.

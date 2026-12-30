---
name: worktree
description: Makes a git worktree that keeps a piece of work out of the current checkout, and removes one safely. Use to isolate work before it starts, and whenever a worktree is to be removed or cleaned up.
metadata:
  layer: technique
  stage: none
  calls: none
  reads: none
  writes: none
---

# Worktree

Load `bonsai:conventions` before you do anything else. The rules on when to ask are there, and not here.

The two halves below stand alone: make one, or remove one.

## Make one

1. **Look first.** In a linked worktree, `git rev-parse --git-dir` ends in `/worktrees/<name>`. If you are in one that is meant for this work, or `git worktree list` shows one, use it and go on at step 4.
2. **Choose the place.** If the project's instructions name a place for worktrees, or the harness you run in makes them itself, use that. Otherwise take `.worktrees/<name>` at the root of the main checkout, and hide it in git's own exclude file, so that no tracked file changes. At that root:

   ```sh
   git check-ignore -q .worktrees/ || { f=$(git rev-parse --git-path info/exclude); mkdir -p "${f%/*}"; printf '\n/.worktrees/\n' >>"$f"; }
   ```

3. **Make it,** with `git worktree add -b <branch> <path> <start>`, or `git worktree add <path> <branch>` for a branch that exists. Add `--no-track` when a new branch starts from a remote's branch. Name the branch as the project names its branches. Start from what you were told, and otherwise from the commit that is checked out. Tell the user the path, the branch, and the branch and commit it starts from. If the other checkout has uncommitted changes, say that they are not in the worktree. Copy one over only if it is a document that the work follows, such as its plan, and ask about any other that the work needs.
4. **Name the ignored files that are missing.** `git status --short --ignored` in the other checkout shows what git ignores there, and none of it is in the worktree. Leave out what a command makes again. If the work or its tests need one of the rest, such as an environment file, name it and ask whether to copy it. A copy points at the same database and the same services. Go on to step 5 without it, and end with that question.
5. **Install and test.** Install what the project needs, and run its tests once before you change anything. Tell the user of a test that fails: that failure is older than the work.

   Some tools search hidden folders too, such as Jest, ESLint and Prettier. In the main checkout they then find this second copy of the project, and a formatter rewrites it. If the project uses one, tell the user that a line in its settings leaves `.worktrees/` out. That is for them to know and not a question, and you do not change those settings yourself.

From then on, make every edit and run every command of this work in the worktree's folder.

## Remove one

Do what point 1 of "When to stop and ask" in the conventions says, in the worktree that is to go. It also says which worktrees need no question. A subagent leaves the removal to whoever started it. A worktree adds this:

- **Git's refusal is no check.** `git worktree remove` stops at changed and untracked files, but deletes ignored files without a word.
- **Ignored files** are there as soon as something was installed or built, so you will nearly always have to ask. Name each folder and file in the question, in two groups: what a command makes again, with the project's own command written out, such as `npm install`, and what nothing can make again, such as an environment file, a local database or an upload. What you are not sure of goes into the second group.
- **A rebase, merge or bisect in progress** goes with the worktree, and so do uncommitted changes that git put aside when it began. The short status and the stash list show neither, so run these as well:

  ```sh
  git -C <path> status
  find "$(git -C <path> rev-parse --git-dir)" -iname '*autostash'
  ```

  What the first names as in progress is work: say so and ask. A file that the second prints holds the id of a commit with the changes put aside: list them with `git stash show <commit>`, and name them too.
- **A submodule** that is checked out there keeps its commits in the worktree's git folder. `git -C <path> submodule status` names it. Look in it as in the worktree. A new branch in the submodule saves nothing, because it goes with that folder: only a push, or a fetch into another clone, does. Git removes such a worktree only with `--force`, so ask for that in the same question.
- **The branch is a second question.** Its commits stay in the repository when the worktree goes, so keep the branch unless the user wants it gone too. Say which of its commits are nowhere else. If the worktree has no branch checked out, the commits made in it go with it.
- **A locked worktree** was locked by someone for a reason. `git worktree list --porcelain` shows it. Say so, and do not unlock it unasked.

When the user has said yes:

1. Stop what you started in the worktree, such as a server.
2. From the main checkout, run `git worktree remove <path>`. Add `--force` only when the user agreed to lose changed or untracked files, or a submodule, that you named. Do not delete the folder in any other way. If the harness made the worktree, let the harness remove it.
3. If git refuses, something is there that you did not show. Look again and ask again.
4. Say what is gone, and what is still there, such as the branch.

Bonsai's guard may ask as well when the command runs. That question does not replace yours. If the guard or the user refuses the command, leave the worktree as it is. Do not try again with `--force`, and do not look for another way.

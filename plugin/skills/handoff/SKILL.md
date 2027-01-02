---
name: handoff
description: Writes down where a session stopped, or picks up where an earlier one did. Use when the user stops or hands over work that is not a plan, or says to go on with what was begun in another session.
metadata:
  layer: project
  stage: none
  calls: none
  reads: handoff
  writes: handoff
---

# Hand-off

Load `bonsai:conventions` before you do anything else. What the document holds and where it goes is there.

The two halves below stand alone: write one, or pick one up. When the user does not say which, write one if this session has done work, and otherwise pick one up.

## Write one

The new session will have the repository and this file, and nothing of what you know now.

1. **Look for a plan.** If the work is a plan that is being built, its progress is in the plan already. Put the plan in `from`, and write down only what it does not hold. If that is nothing, write no hand-off: tell the user that `/bonsai grow <plan>` goes on with it.
2. **Look up the state.** Do not write it from memory:

   ```sh
   git rev-parse --show-toplevel
   git branch --show-current
   git log -1 --format='%h %s'
   git status --short --untracked-files=all
   git stash list
   ```

3. **Write the document.** If there is an open hand-off for this work, bring that one up to date. Otherwise make a new one. It has these sections:
   - **Goal:** what the user asked for, and how they will know that it is reached. Add no step of your own, such as a commit.
   - **State:** the branch and the commit from step 2, the worktree if it is not the main checkout, and each uncommitted file with what it holds. What is done, with the command that showed it, and what is not.
   - **Ruled out:** what was tried or considered and will not work, and why. Nothing but this session knows it, so the next one would try it again.
   - **Next action:** one action, exact enough to start with: the file, the change or the command, and what it has to show.
   - **Open questions:** what only the user can answer. Write "None" if there are none.
4. **Tell the user** where the file is. Say that neither it nor the files it names are committed, where that is so, and that another machine or another clone then does not have them. `/bonsai handoff` in a new session goes on from it.

Change nothing else, and make no commit.

## Pick one up

1. **Find it.** This looks in every worktree. If the project keeps its documents in another place, put that in:

   ```sh
   git worktree list --porcelain | sed -n 's/^worktree //p' | while IFS= read -r tree; do
     grep -rls '^status: open' "$tree/docs/bonsai/handoffs"
   done
   ```

   If there are several, show the title and the next action of each, and ask which. If it prints nothing, look for one that only a branch holds:

   ```sh
   cd "$(git rev-parse --show-toplevel)"
   git log --all --format= --name-only -- docs/bonsai/handoffs | sort -u | while IFS= read -r file; do
     git worktree list --porcelain | sed -n 's/^worktree //p' | xargs -I {} ls "{}/$file" 2>/dev/null | grep -q . ||
       git grep -l '^status: open' "$(git log --all -1 --format=%h -- "$file")" -- "$file"
   done
   ls -t docs/bonsai/handoffs | head -1
   ```

   The last line names the newest one that is done. Its session may have broken off, so if that is all there is, show its title and its next action, and ask whether to go on with it. If there is none, say so and stop.
2. **Read it, and every file that it names,** in the worktree and on the branch that it names. If that worktree or that branch is gone, stop and ask: the work may be merged, so do not make them again. Look there at `git log --oneline -10` and `git status --short --untracked-files=all`, and run the commands again whose results the hand-off reports. Change nothing yet, the hand-off included.
3. **See what is newer than the hand-off.** Somebody may have worked there after it was written. A file that fits its description can still have changed, so do not judge by reading. Run this, with every file that `git status` showed there:

   ```sh
   find <those files, with their full paths> -newer <the hand-off>
   ```

   What it prints counts as changed, even if its time seems to have a harmless reason. It is somebody's work: never take it out because the hand-off does not know it. Tell the user the goal, the next action, and what this printed and each newer commit, or that nothing has changed. The commit that holds the hand-off itself is no change.

   Stop here and ask, if one of these is true. Otherwise go on.

   - The next action works on a file that this printed.
   - The next action is done already.
   - An open question decides it.
   - The hand-off was not `open`.
4. **Set its `status` to `done`,** before you begin. This session holds the work from here on, so no other one should pick it up.
5. **Go on with the next action,** and do not try again what was ruled out. If this session has to stop too, write the hand-off again in the same file, with `status: open`.

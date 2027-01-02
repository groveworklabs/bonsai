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

   If there are several, show the title and the next action of each, and ask which. If there is none, say so and stop.
2. **Read it together with what has happened since.** It was true when it was written, and somebody may have worked here after that. Open it with this, at the root of the checkout that holds it:

   ```sh
   cat <the hand-off>
   git log --oneline -10
   git ls-files -mo --exclude-standard -z | xargs -0 -I {} find {} -newer <the hand-off>  # the files changed since
   ```

   Then go to the worktree and the branch that it names, read every file that it names, and run the commands again whose results it reports. Change nothing yet, the hand-off included.
3. **Tell the user** the goal, the next action, and each file and commit that is newer than the hand-off, or that nothing has changed. What is newer is somebody's work: never take it out because the hand-off does not know it. Stop here and ask, if the next action works on a newer file, if it is done already, or if an open question decides it. Otherwise go on.
4. **Set its `status` to `done`,** before you begin. This session holds the work and its open questions from here on, so no other one should pick it up.
5. **Go on with the next action,** and do not try again what was ruled out. If this session has to stop too, write the hand-off again in the same file, with `status: open`.

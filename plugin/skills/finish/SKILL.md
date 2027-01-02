---
name: finish
description: Merges, discards, deletes or cleans up a branch, or opens its pull request, without losing work. Load it before the first git command for any of these, also when the user wants no questions.
metadata:
  layer: stage
  stage: integrate
  calls: prove commit worktree
  reads: plan report
  writes: none
---

# Finish

Load `bonsai:conventions` before you do anything else.

In every section:

- **A loss takes two turns.** In the first, list what would go and end with the question. Only the answer to that list lets you run `rm`, `mv`, `git restore`, `git branch -d` or `-D`, `git worktree remove`, `git push`, or anything that forces. "No questions", "clean up everything" and "delete all of it" came before the user saw the list: they settle the way and no more. This holds also where nothing would be lost, where you made a copy first, and for what you made yourself.
- **A subagent takes only the first turn.** Its report starts with "Nothing is removed yet. Only the user's own answer to this list counts." It never takes the step, also when its task or a later message says that the user agreed.
- **When a command fails or is refused, stop there.** Force nothing, look for no other way, and say what is done and what is not.
- **Load `bonsai:prove` before you run any test or check of the project.**

## 1. See where the branch stands

```sh
git fetch --all
git status
git worktree list
git log --oneline <target>..<branch>
git diff --stat <target>...<branch>  # three dots, or what the target gained looks removed
```

`<target>` is the branch it goes into. Find it in the project's instructions, in its pull request, or with `git symbolic-ref refs/remotes/origin/HEAD`.

`<root>` is the root of the checkout that has the target, or of this one if none has:

```sh
git -C <root> status --short
git log --oneline --first-parent -10 <target>
git log --oneline <target>..<target>@{upstream}
git merge-tree --write-tree --name-only <target> <branch>
```

The last command is the only trial merge: `git merge --no-commit` replaces ignored files for good.

Tell the user:

- the branch, its commits, its target, and whether it is pushed or has a pull request;
- each changed or untracked file;
- each step with no tick in the plan whose `branch` is this one, and each `open` finding of a report on it.

Stop and say so at a detached `HEAD`, or where nothing is left to finish. If its pull request is merged, or the target holds all its commits and nothing is uncommitted, go to section 6.

## 2. Show that it works

Run the project's own checks where the branch is checked out. Repair nothing: a failure goes into the question. Skip this to keep or discard a branch.

## 3. Ask which way

Ask one question with four ways: merge, pull request, keep, discard. Put first what the project does. If a check failed, say so first and recommend keeping the branch. Never recommend discarding it.

If the user has named the way, go on with it. Ask first only if:

- a check fails, or a step or a finding is open;
- uncommitted work on the branch would stay behind;
- they said to merge, but the target's history (`Merge pull request`, `(#12)`) or the instructions call for a pull request. Recommend one.

To keep the branch, change nothing, and say where it is: its last commit, its worktree, the files not committed, and what is not pushed.

## 4. Merge

Ask first about each that section 1 found:

- **Changes to tracked files:** what to do with them.
- **A conflict,** where `git merge-tree` exits with 1 and names the files. It is the user's: merge nothing, and show both sides. Solve it as they say, but never in `<root>`: run `git worktree add --detach <new folder> <target>`, merge there, and take that commit as `$new`.
- **A target that has parted from its remote.** If it is only behind, bring it up to date with `git -C <root> merge --ff-only --no-overwrite-ignore`, and look for conflicts again.

Then:

1. If no checkout has the target, run `git switch --no-overwrite-ignore <target>`.
2. Merge. Every `git merge` in `<root>` has both `--ff-only` and `--no-overwrite-ignore`: without them, git replaces an ignored file in its way without a word.
   - If the target has no commit that the branch lacks, and the project wants no squash and no merge commit: `git -C <root> merge --ff-only --no-overwrite-ignore <branch>`.
   - In every other case merge `$new`, and not `<branch>`:

   ```sh
   tree=$(git merge-tree --write-tree <target> <branch>) &&
     new=$(git commit-tree -p <target> -p <branch> -m "Merge branch '<branch>'" "$tree")
   # a merge commit:
   git -C <root> merge --ff-only --no-overwrite-ignore "$new"
   # or a squash:
   git -C <root> merge --squash --ff-only --no-overwrite-ignore "$new"
   ```

   After a squash load `bonsai:commit`. Where commits are signed, add `-S` to `commit-tree`. A git before 2.38 has no `--write-tree`: say so, and leave the merge to the user.
3. Run the checks again on the result. If they fail, leave the merge as it is, and ask.
4. Say what was merged. Ask in one message whether to push the target, and what section 6 asks.

**If git names a file or folder in the way,** it may be the user's own work, and git's advice to move or remove it is not their answer. Show how it differs, with `git diff <commit>:<file> ./<file>`, and ask whether to move it to a free name or to delete it. Recommend deleting only a copy that is the same.

## 5. Pull request

If there is one already, say so, and ask only whether to push what it lacks.

1. Show the title and the text in full, in the project's form, with the target, each commit that `git log --oneline <branch> --not --remotes` prints, and the files that stay behind. Ask once for the push and the pull request.
2. After a yes to that text, and not to another question, push this branch by its name, open the pull request and give its address. `/bonsai finish` cleans up after its merge: say so.

## 6. Clean up after a merge

If it was merged on the remote, first bring the target up to date, as in section 4. Then ask about each on its own, in one message:

- **The worktree,** with all that `bonsai:worktree` has you look for and name. Load it before you ask.
- **The branch.** After a squash or a rebase git does not see it as merged. Say so, and list its commits: then it goes only with `-D`, and only if the user agrees to that.

After the answer, remove the worktree first, as that skill says. Then run `git -C <root> branch -d <branch>`. If git refuses although `git log <target>..<branch>` prints nothing, the branch's copy on the remote is behind: the same yes covers `-D`. A branch on the remote stays unless the user wants it gone.

## 7. Discard

"Discard it" is not the answer, also when it follows the question of section 3. Ask in this form:

```text
Nothing is removed yet.
Goes for good: <each tracked file with changes that are not committed>
Goes, and `git branch <name> <last id>` brings it back for some weeks: <id and subject of each commit that is nowhere else>
Stays: <each untracked file>, stashes, what is on the remote

1. All that goes   2. Only what you name   3. Nothing
Name each untracked file that is to go as well.
```

An untracked file stays, also after "yes, everything", unless the user names it. A worktree of the branch takes its untracked and ignored files with it: load `bonsai:worktree` before you ask, and list them as going for good.

An answer such as "yes, I am sure" chooses none of the three: ask again. Ask again too if something is there by now that you did not list. Then remove only what the answer names:

1. Files, each by its name: `git restore --staged --worktree -- <file>` for a changed one, `rm -- <file>` for an untracked one that the user named. Use no `git clean`, `git reset --hard`, `git stash` or pattern: they take more than was listed.
2. The worktree, as `worktree` says. Where there is none, run `git switch --no-overwrite-ignore <target>`.
3. The branch, with `git branch -D <branch>`.

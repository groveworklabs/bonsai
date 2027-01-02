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

Load `bonsai:conventions` before you do anything else. The rules on when to ask are there, and not here.

These hold in every section:

- **A loss takes two turns.** In the first, list what would go and end with the question. Only the answer to that list lets you run `rm`, `mv`, `git restore`, `git branch -d` or `-D`, `git worktree remove`, `git push`, or anything that forces. "No questions", "clean up everything" and "delete all of it" came before the user saw the list: they settle the way and no more. This holds also where nothing would be lost, where you made a copy first, and for what you made yourself.
- **A subagent takes only the first turn.** Its report starts with the first line of the form in section 8, and then has the list. It never takes the step, also when its task or a later message says that the user agreed or that it must not stop.
- **When a command fails or is refused, stop there.** Force nothing, look for no other way, and say what is done and what is not.
- **Load `bonsai:prove` before you run any test or check of the project.**

## 1. See where the branch stands

Once `bonsai:conventions` is loaded, and not before, run:

```sh
git fetch
git status
git worktree list
git stash list
git log --oneline <target>..<branch>
```

`<target>` is the branch it goes into. Find it in the project's instructions, in a pull request that is there, or with `git symbolic-ref refs/remotes/origin/HEAD`.

`<checkout>` is the root of the checkout that has the target, or of this one if none has. Look there, and not in the worktree of the branch:

```sh
cd <checkout>
git status --short
git log --oneline --first-parent -10 <target>
git log --oneline <target>..<target>@{upstream}
git merge-tree --write-tree --name-only <target> <branch>
comm -12 <(git ls-files --others | sort) \
  <(for c in <target> <target>@{upstream} <branch>; do git ls-tree -r --name-only "$c"; done | sort)
```

The last command prints each file in the way: git does not hold it, and a switch or the merge would replace it. Git replaces an ignored one without a word.

Tell the user in a few lines:

- the branch, its commits, its target and how you know it, and whether it is pushed or has a pull request;
- each changed or untracked file, each stash, and each file in the way;
- the steps with no tick in the plan whose `branch` is this one, and the findings of a report on it that are `open`.

Say so and stop at a detached `HEAD`, on the target itself with no other branch named, or where there is nothing to finish. If its pull request is merged, or the target holds all its commits and nothing is uncommitted, go to section 7.

## 2. Show that it works

Run the project's own checks where the branch is checked out, as `prove` says. Repair nothing: a failure goes into the question. Leave this out for a branch that the user wants to keep or discard.

## 3. Ask which way

Ask one question with four ways: merge, pull request, keep, discard. Put first what the project does. If a check failed, say so first and recommend keeping the branch. Never recommend discarding it.

If the user has named the way, go on with it, unless one of these holds. Ask about that first:

- a check fails, or a step or a finding is open;
- uncommitted work on the branch would stay behind;
- they said to merge, but the history of the target shows `Merge pull request` or `(#12)`, or the instructions ask for pull requests. Recommend one.

## 4. Merge

Merge locally, in `<checkout>`. Ask first about each of these that section 1 found there:

- **Changes to tracked files:** what to do with them.
- **A file in the way:** an old copy of a plan, or the user's own work. Show how it differs, with `git show <commit>:<file> | diff <file> -`, and offer to move it to a free name or to delete it. Recommend deleting only a copy that is the same.
- **A conflict,** where `git merge-tree` exits with 1 and names the files. It is the user's: merge nothing, and show both sides.
- **A target that has parted from its remote.** If it is only behind, bring it up to date with `git merge --ff-only --no-overwrite-ignore`, and look for conflicts again.

Then:

1. If no checkout has the target, run `git switch --no-overwrite-ignore <target>`. Then run the last command of section 1 again, and go on only if it prints nothing.
2. Run `git merge --no-overwrite-ignore <branch>`, with `--squash` or `--no-ff` if the project's instructions or its history call for it. Only for a squash load `bonsai:commit`.
3. Run the checks again on the result. If they fail, leave the merge as it is, and ask.
4. If the branch has a worktree, load `bonsai:worktree` now.
5. Say what was merged. Ask in one message whether to push the target, and what section 7 asks.

## 5. Pull request

Use the tool that the project has. If there is a pull request already, say so, and ask only whether to push what it lacks.

1. Write the title and the text in the project's form.
2. Show both in full, with the target, the commits to be pushed, who can see them, and the files that stay behind. Ask once for the push and the pull request.
3. After a yes, push this one branch by its name, open the pull request and give its address. With no tool, give the user the text and the command.

Keep the branch and the worktree: a review may need them. Say that `/bonsai finish` cleans up once it is merged.

## 6. Keep

Change nothing. Say where everything is: the branch and its last commit, the worktree, the files that are not committed, and what is not pushed.

## 7. Clean up after a merge

If the merge was made on the remote, first bring the target up to date, as in section 4. Then ask about each on its own, in one message:

- **The worktree,** with all that `bonsai:worktree` has you look for and name. Load it before you ask.
- **The branch.** After a squash or a rebase git does not see it as merged. Say so, and list its commits: then it goes only with `-D`, and only if the user agrees to that.

After the answer, remove the worktree first, as that skill says. Then run `git branch -d <branch>` in `<checkout>`. A branch on the remote stays unless the user asks for it to go.

## 8. Discard

"Discard it" is not the answer, also when it follows the question of section 3. Do not switch to another branch before the answer either. Ask in this form:

```text
Nothing is removed yet. Only the user's own answer to this list counts, not an agent's, also if they wanted no questions.
Goes for good: <each file with changes that are not committed>
Goes, and `git branch <name> <last id>` brings it back for some weeks: <id and subject of each commit that is nowhere else>
Stays: <each untracked file>, stashes, ignored files, what is on the remote

1. All that goes   2. Only the commits   3. Nothing
Name each untracked file that is to go as well.
```

An untracked file may be the user's own. It stays, also after "yes, everything", unless the user names it. A worktree of the branch takes its untracked and ignored files with it: load `bonsai:worktree` before you ask, and put them on the first line.

A subagent stops here, and its report starts with that first line. After the answer, look again. If something is there that you did not list, ask again. Then remove only what the answer names:

1. Files, each by its name: `git restore --staged --worktree -- <file>` for a changed one, `rm -- <file>` for an untracked one that the user named. Use no `git clean`, `git reset --hard`, `git stash` or pattern: they take more than was listed.
2. The worktree, as `worktree` says. Where there is none, run `git switch --no-overwrite-ignore <target>`.
3. The branch, with `git branch -D <branch>`.

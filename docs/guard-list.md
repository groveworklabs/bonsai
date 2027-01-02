# Commands the guard knows

Bonsai's guard reads every shell command before Claude Code runs it. When the command would destroy work, Claude Code asks you first, and the question names what would be lost. A subagent is refused, because only you can agree to that. Any other command runs as it would without the guard.

This page says which commands the guard knows, when it asks because it cannot tell, and what it does not see. The table at the end holds commands with the answer each must get. The engine's tests run every row, so a change to the guard changes this page too.

## The forms

| Form | It asks when the command | From a subagent |
| :--- | :--- | :--- |
| `git reset --hard`, `git reset --merge` | destroys changes, or loses commits of the current branch | refused |
| `git reset --keep` | loses commits of the current branch | refused where it would ask |
| `git checkout -- <paths>`, `git restore <paths>` | destroys changes in those paths | refused |
| `git checkout -f`, `git switch -f`, `git switch --discard-changes` | destroys changes | refused |
| `git switch <branch>`, `git checkout <branch>` | removes the files of a submodule | refused where it would ask |
| `git clean` with force | destroys untracked files | refused |
| `git rm -f <paths>` | destroys changes in those paths | refused where it would ask |
| `git stash drop`, `git stash clear` | destroys a stash | refused |
| `git worktree remove` | destroys files, commits or a rebase in that worktree | refused |
| `git branch -D` | loses commits of those branches | refused |
| `git branch -f`, `-M` and `-C`, `git switch -C`, `git checkout -B`, `git worktree add -B` | loses commits of a branch that has the name already | refused where it would ask |
| `git commit --amend`, `git rebase` | replaces commits that the remote's copy of the branch has, or, for a rebase, leaves commits behind | refused where it would ask |
| `git push --force`, `--mirror`, `--prune` and `--delete`, `git push <remote> +<branch>` and `:<branch>` | is run, whatever the remote holds | refused |
| `git push --force-with-lease` | takes commits from the remote that no other branch there has | refused where it would ask |
| `git filter-branch`, `git filter-repo`, `git reflog expire`, `delete` and `drop`, `git gc --prune=now`, `git prune` | is run, whatever the repository holds | refused |

A long option counts when it is shortened, and so does every other way to write the same thing, such as `git branch --delete --force` or `git push origin main -f`. With `--dry-run`, or `-n` where that means the same, nothing on this list is asked about.

**Changes** are what you have not committed:

- Staged and unstaged changes to tracked files. `git checkout -- <paths>` and `git restore <paths>` lose the staged ones only when they take the paths from a commit, or with both `--staged` and `--worktree`. `git restore --staged` alone only takes changes out of the index, and is not on the list.
- An untracked file that stands where the other commit has one, when the form takes files from a commit. `git reset --merge` and `git switch --discard-changes` stop at such a file, unless the repository ignores it.
- `git reset --merge` loses only what is staged and the same in the folder, and a staged file that the folder no longer has.
- `git clean` takes ignored files when it is told to. `-i` counts as force, because another command may answer its questions, and so does any setting that may drop the need for it.
- `git checkout <paths>` is the same command as `git checkout -- <paths>`. The guard asks git whether the first word names a commit, and with none it is a path. A single word may also be a branch, so where the guard cannot tell which it is, it asks.

**A commit is lost** when no other branch, branch of a remote or tag has it. Git still keeps it for some weeks, but only the reflog leads back to it. The guard goes by the last fetch, and it never fetches by itself: a commit that has reached a remote since, or left it, is judged as this clone last saw it. After a squash merge, the commits of the branch itself are on no other branch, so `git branch -D` asks once the remote's copy of the branch is gone from this clone.

**A worktree** goes with its folder. Without `--force`, git stops at changed and untracked files, so the guard says nothing about them, but git deletes ignored files without a word. The question names those at the top level, so that you see when it is only `node_modules/`. It also asks about commits on a detached `HEAD`, and about a rebase, merge, cherry-pick, revert or bisect in progress.

**A stash** is not lost when an earlier part of the command has put its changes back, so `git stash apply && git stash drop` runs as `git stash pop` does. A subagent is refused all the same.

**A forced push** without a lease is always asked about, because only the remote knows what is there by now. The question says which commits would go as this clone last saw it, or that it knows of none. With a lease, the remote refuses the push unless its branch stands where the lease says. So the guard goes by the commit that the lease names, or else by the one that this clone last saw there.

**An amend or a rebase** is asked about when it replaces a commit that the remote's copy of the branch has, because the two then part. The copy is the branch of a remote that this one follows, and any of the same name. A commit that only another branch of a remote has stays there as it is, so the guard does not ask about it, nor about a detached `HEAD`. When you pushed the branch under another name and it does not follow that one, the guard asks only about the forced push that comes after.

With `--onto`, it also asks when the branch leaves commits behind that nothing else has. A rebase that names no upstream, or has `--fork-point`, goes by the fork point: git leaves out the commits that the upstream had before and no longer has, as after a forced push or a reset. The guard takes the fork point from git and asks about those commits in the same way, but not about one that the upstream has in a later version: with the same change, or with the same author, date and title, as after an amend, a rebase or a cherry-pick. It does ask when the upstream was squashed, or when an amend changed both the title and the content. With `-r`, or the setting `rebase.rebaseMerges`, git mostly keeps those commits, and the guard asks all the same. `--no-fork-point` turns the fork point off, and so do the setting `rebase.forkPoint` when it is `false`, and `--keep-base` without `--fork-point`.

With `--keep-base`, the branch stays on the last commit that it shares with the one it is rebased on, and does not get the later commits of that one. A rebase that moves nothing is not asked about, as on a branch that stands on its upstream already. With `--update-refs`, or the setting `rebase.updateRefs`, git moves the branches below in a stack too, unless one is checked out in another worktree, for example. The guard does not ask about those before the rebase, and does not count on them to keep what the branch leaves behind. For a form that comes after it, the guard allows for both: that git has moved such a branch, and that it has left it. `--continue`, `--skip`, `--abort` and `--quit` go on with a rebase that was agreed to, and are not on the list.

## The answers

- **ask:** Claude Code asks the user, and the question says what would be destroyed, or why the guard cannot tell. When there is more than fits, it says how much it leaves out.
- **deny:** a subagent runs the command. A form that exists to destroy is refused whatever the repository holds, and one that is part of daily work only where the guard would ask, as the table above says. An in-process teammate counts as a subagent.
- **nothing:** the command runs as it would without the guard.

## What it asks about without following

The guard models little of the shell. Where it is not sure what the shell would run, it asks, even when nothing would be lost:

- **An unknown word.** The program, the subcommand, an option, or a branch, commit or path that a form takes is in a substitution, a pattern, braces, an array, an escape such as `$'\x67'`, or a variable that the command does not set, sets twice, or splits with `IFS`. A program it cannot name counts only when the command also mentions a form.
- **An unknown commit.** A form takes files from a commit that is in a variable, that two branches share, as in `main...topic`, or that an earlier part of the command makes or merges. That commit may have a file where an untracked or an ignored one stands, so the guard asks when there is one.
- **An unsure place.** The command mentions a form, and also holds quotes inside `${…}`, a quote with no end, a `case` inside a substitution, a `<<` that may be a shift, or a `#` in parentheses or right after one, which zsh may read as part of a pattern.
- **A shell that is fed.** The command mentions a form, and a shell in it reads its commands from a pipe, a here-document or a file under `/dev`.
- **An earlier part of the command.** The guard follows what git calls before a form do to branches, tags and `HEAD`, and judges the form by the commits that these then stand for, so `git branch backup && git reset --hard main` loses nothing, and neither does `git branch -M main` after a `git init` that makes the repository. It asks where it cannot follow:
  - a part that is not joined to the form by `&&` alone may have failed or not have run, so the guard asks when a commit is lost in any case that is possible: `git merge topic; git branch -D topic`. With more than 64 such cases it asks without trying them;
  - a merge or a pull may have moved the branch by any number of commits, so a name such as `HEAD~1` is unknown after it;
  - a part that puts the files of another commit in the folder, as `git checkout topic` does, or mixes them in, as `git merge topic` and `git cherry-pick topic` do, may change what `git clean` takes, because that commit may not ignore a file that is ignored now, may track one in a folder that is untracked now, or may not have a submodule. The guard compares the commits. After a mix it cannot tell which side of a difference stays, so it asks about either. After a pull or a fetch, it takes the remote's branch as this clone last saw it. When it does not know the other commit, as after `git pull` on a branch that follows none, it asks when there is a file that only the repository's `.gitignore` files ignore, or an untracked folder and no `-d`;
  - a pull with `--rebase`, or one that a setting tells to rebase, may put new commits in the place of the branch's own, and so may `git rebase --continue` when it ends. After either, the guard takes the old ones for gone from the branch, so `git pull --rebase origin main && git push --force-with-lease` is asked about when the remote has any of them;
  - after `git reset HEAD~1`, what that commit held is a change in the folder, so a form that destroys changes may destroy it, and so may dropping a stash of them;
  - work that the same command has saved a moment before, as `git add -A && git commit -m wip` and `git stash` do, still counts as a change, so `git stash && git reset --hard` is asked about;
  - after a part that may take a file out of the index and leave it in the folder, as `git rm --cached` and `git reset` do, `git clean` may take that file too, so the guard asks when a tracked file has a change, or when the command also amends a commit that nothing else holds;
  - after a fetch, nobody has looked at what is on the remote, so `git fetch && git push --force-with-lease` is asked about, unless the fetch names other branches or the lease names its commit;
  - after `git reset topic`, an untracked file that `topic` has is a change in the folder too;
  - after a fetch, the new commit may have a file where an untracked one stands. `HEAD` and a local branch stay known, unless the fetch names a branch to move. It does not count ignored files here.
- **Another folder.** The command changes the folder first, also behind `command`, `builtin`, `noglob` or `nocorrect` and with an option of `env`, `sudo` or `find`, or names another repository. The guard follows only what it can be sure of, and reads the repository there:
  - a `cd` that is the first command, has no option and is joined to the next command by `&&`, to a folder that is written out and is `..` or starts with `/`, `./` or `../`. Nothing but comments may stand before it. `cd sub` is not followed, because the shell may look for `sub` somewhere else;
  - `git -C` with a folder that is written out.

  A `cd` in parentheses or in a substitution counts only there. A plain switch in a folder that is not followed runs without a question, unless it is a single word after `git checkout`.
- **Another program.** `sudo`, `env`, `timeout`, `xargs` or any other program runs the form.
- **Other settings and options.** The command gives git an option before the subcommand, sets a variable that git reads, such as `GIT_CONFIG_COUNT` or `HOME`, or runs `git config` first. What changes only how git shows things, who it names or how it signs does not count: `--no-pager` and the like, and the settings under `advice`, `color`, `gpg`, `pager` and `user`, `commit.gpgSign`, `core.editor`, `core.pager` and `sequence.editor`. None of this by itself makes the guard ask about a plain switch, but a single word after `git checkout` is then taken for a branch only when git knows the name.
- **Files git was told to skip.** The command gives `git checkout` or `git restore` the option `--ignore-skip-worktree-bits`, and git does not list a change to such a file.
- **An exclusion it cannot read.** A pattern given to `git clean` with `-e` is in a variable, a substitution or a pattern of the shell.
- **A repository that defines a filter.** Its own configuration has a `filter.*` setting. Comparing files would run that program, so the guard asks without reading the files. A filter in the user's own configuration, such as that of git-lfs, still runs.
- **A submodule.** The guard never looks inside one, because git would run what the submodule's own configuration names. Where one is checked out, it asks when the command may reach into it, put something else in its place, or remove a worktree that has one. Any other listed command leaves the files in a submodule alone, so a change to them is no reason to ask.
- **A push with a lease that it cannot place.** A setting such as `push.default=matching` or `remote.<name>.push`, a `*`, or `--all` may send any branch. The commit that the lease names may be hidden from the guard, or not be in this clone.
- **A partial clone,** as `git clone --filter=blob:none` makes it. It leaves files at its remote until git needs them, and the guard fetches nothing. So it does not know what another commit ignores, and asks about a `git clean` without `-x` after a part that puts the files of one in the folder. A clone made with `--filter=tree:0` does not know which files another commit has either, so there the guard also asks about the forms that take files from one, and about a switch while a submodule is checked out. With an older git, which cannot be told to fetch nothing, it asks about every form that it would look into.
- **A name that is not in UTF-8.** Git lists one where the guard reads names, and the guard would look for another file.
- **A long listing.** Git lists more than 1 MiB of names, so the guard would not see them all.
- **A branch of more than one remote.** The command switches with force to a branch that is not here yet and that several remotes have. A setting may say which one git takes.
- **A long command.** It is over 64 KiB, nests too deep or takes too long to follow.
- **An old git.** The guard needs git 2.28 or later. With an older one it also asks when nothing would be lost, and often cannot say what would be.

## What it does not promise

- **The guard fails open.** When no engine is installed, when the installed one is damaged or the plugin no longer accepts it, when an engine that you put in place yourself is of another version than the plugin expects, or when the engine crashes, takes longer than two seconds, or cannot read what Claude Code sends it or write its answer, the command runs unasked. The same holds when you have turned the guard off in the plugin's options: every command on this page then runs unasked, from a subagent too. A project's own Claude Code settings can also turn the guard off, as they can turn off any hook. When you have set `Guard` to on in your own settings, your choice wins over the project's `env`, but not over `disableAllHooks`, nor over the project's `pluginConfigs` in a Claude Code older than 2.1.207.
- **An update of the plugin does not bring the engine.** Until you install the one it needs, the guard runs the newest earlier engine that you have installed, and may miss a form on this page. Each session says so when it starts.
- It reads the command, not what the command starts: a script, an alias or a `Makefile` that holds a listed form is not seen.
- Text that another program runs is seen only for `eval`, `trap`, `source`, `sh`, `bash`, `dash`, `zsh`, `ksh`, `fish`, `su`, `ssh`, `watch` and the commands of git that run a shell. It is not seen for another shell such as `tcsh`, for `env -S`, `flock -c`, `tmux` or `parallel`, for a language such as Python, Perl or AWK, or in a variable or setting that names a program, such as `PROMPT_COMMAND` or `core.editor`.
- It does not see a form that the command takes apart and only running it would put together, such as encoded text, a function that prints the command another part runs, or a script that the command writes first. Nor does it see that a function runs in the folder that the substitution around it moved to.
- It does not see that a program other than `env`, `sudo`, `find`, `su` and `ssh` runs git in another folder or on another machine, as a container's does.
- It reads the text of the PowerShell tool as a POSIX shell's, so what PowerShell writes in its own way is not seen.
- It reads the repository before the command runs, so it does not see a file that an earlier part of the same command writes, a `.gitignore` included, also when that part takes the file from a commit, as `git checkout topic -- .` does.
- The ignore rules of another commit count only for `git clean`. When a switch ends that a file is ignored, and the same command then stages the file and discards what is staged, the guard does not see that the file goes.
- Before a `git clean` after a pull or a fetch, the guard goes by what was last fetched, so ignore rules and files that arrive in the same command are not seen.
- **These lose work and are not on the list:**
  - `rm`, and any other program than git;
  - `git reset --soft` and `git reset` to another commit, which leave commits behind but keep what they changed in the folder, and `git reset --keep`, which does not keep that either;
  - a switch away from a detached `HEAD` that has commits, also with `git checkout -B` or `git switch -C`;
  - `git pull --rebase`, `git update-ref`, `git branch -r -D`, `git submodule deinit -f`, `git worktree prune` and `git repack -ad`;
  - `git merge --abort`, and the same option of `git rebase`, `git cherry-pick`, `git revert` and `git am`, which drop the conflicts you have solved so far;
  - `git fetch` with force into a local branch, and one that prunes the last branch that has a commit;
  - `git mv -f` over another file, and `git submodule update --force`;
  - rarer commands that move branches or write files, such as `git history`, `git refs`, `git read-tree -u` and `git checkout-index -f`;
  - `git tag -d` and `git tag -f`, when only that tag has a commit;
  - a push that a setting makes forced or mirrored, such as a `+` in `remote.<name>.push`;
  - `git restore --staged` and `git reset <paths>`, when the folder does not have the staged change any more;
  - a switch without force to a branch that has a file where the repository ignores one, and a merge, a rebase or a cherry-pick that brings such a file.
- A commit that you drop yourself in the list of `git rebase -i` is not counted. Nor is a merge commit, which a rebase leaves out, with what you solved in it.
- A branch that the same command makes with `--no-track` is taken to follow the one it starts from.
- An earlier `git rebase --continue` is taken to end the rebase, also when it stops again at a commit that you chose to edit.
- For where the upstream of a rebase stood before, the guard goes by this clone as it is before the command runs, and by what the parts before the rebase do here. It does not see what is left out when a fetch in the same command brings an upstream that was put back, when an earlier part amends a merge on the rebased branch, or, without a remote, when an earlier part sets which branch is followed. Nor does it see that `--update-refs` moves a branch that the same command makes at a commit where no branch was.
- When an earlier part of the command merges or pulls, a rebase after it may replace what came in. The remote still has it, and the guard asks about the forced push that would take it from there.
- Some words that only the shell knows are taken for a name and not for an option or a subcommand: a single word after `git switch`, one after `git restore --staged`, and any after `git push`, `git branch`, `git commit`, `git stash`, `git worktree`, `git reflog`, `git gc` and `git rm`, unless the rest of the command is a listed form already.
- In text that a shell is fed, and after a program that the guard cannot name, `git switch` counts only with force, and `git rm -f` does not count. In such text, `git rebase` does not either.
- When a branch and a tag have the same name, the guard takes the tag, or the branch where the command switches to it or an earlier part has moved it. Git may take the other one.
- Names of branches that differ only by case are different names to the guard, also where the file system takes them for one.
- Before a plain switch it looks for something else in a submodule's place, on the commit that the name stands for before the command runs. It does not see that in a folder that it does not follow; for a name that only the shell knows, that git does not know yet or that several remotes have; when an earlier part of the same command moves the name, a fetch included; when a setting changes what a commit holds, as `core.useReplaceRefs` does; in a partial clone, with an older git; when the file's name differs from the submodule's only by case, on a file system that ignores case; or when the branch has a folder there, and the repository ignores a file in the submodule that the branch also has.
- A pattern in the name of a branch, as in `git branch -D to*`, is taken for a name, because the shell fills in the names of files there.
- It does not see that a pattern after `git reset`, `git clean`, `git restore` or `git switch` expands to an option, because a file is named like one.
- It does not see a change to a file git was told to assume unchanged, or one to a file git was told to skip when a command takes that file from another commit or removes its worktree.

## The states

Each repository has one commit with `a.txt`, `b.txt`, `sub/c.txt` and a `.gitignore` that ignores `*.log`. Its branch `other` also has `new.txt`.

| State | What is in it |
| :--- | :--- |
| clean | nothing more |
| unstaged | a change to `a.txt` |
| staged | a change to `a.txt`, staged |
| staged only | a change to `a.txt`, staged, and then undone in the folder |
| deleted | `a.txt` is deleted from the folder, and that is not staged |
| staged and deleted | a change to `a.txt`, staged, and the file is then deleted from the folder |
| staged and changed again | a change to `a.txt`, staged, and then another one in the folder |
| conflict | `a.txt` as a merge leaves it when both sides changed it, with one more change in the folder |
| no longer tracked | a change to `a.txt`, which is taken out of the index and stays in the folder |
| new file staged | a new file `draft.txt`, staged |
| new file staged only | a new file `draft.txt`, staged, and then removed from the folder |
| untracked | a new file `new.txt` |
| untracked in a clone | the same as "untracked", but `other` is only a branch of a remote |
| unrelated untracked | a new file `notes.txt` |
| untracked and not shown | the same as "untracked", and `status.showUntrackedFiles` is `no` |
| partial clone | the same as "clean", and `remote.origin.promisor` is `true` |
| clone | `main` follows `origin/main`, and both name the same commit |
| clone with notes | the same, and a new file `notes.txt` |
| untracked folder | a new file `fresh/d.txt` |
| ignored | a new file `x.log` |
| ignored in the way | the same, and a branch `logs` that has a file `x.log` |
| gone again | the same, and a new file `notes.txt`; `logs` has both files in its last commit but one, and not in its last |
| other rules | a new file `x.log`; the branch `bare` has no `.gitignore`, and that of the branch `more` ignores `*.tmp` too |
| clone with other rules | the same, but `bare` is only a branch of a remote; `more` follows `origin/bare`, and `main` follows `origin/main`, which names the same commit |
| shared folder | a new file `pkg/notes.txt`; the branch `app` has a file `pkg/index.txt`; a remote has both branches, and `main` follows `origin/main` |
| stash | a change to `a.txt`, stashed |
| stash and a change | the same, and then a change to `b.txt` |
| unstaged, in sub | a change to `a.txt`, and the command runs in `sub` |
| untracked, in sub | a new file `new.txt`, and the command runs in `sub` |
| submodule | a submodule `lib`, named in `.gitmodules` and checked out, with a change to a file in it; the branch `file` has a file `lib` in its place, and the branch `folder` a file `lib/l.txt`; `other` is one commit ahead of `main` and has the submodule too |
| submodule in a clone | the same, but `file` is only a branch of a remote |
| tagged submodule | the same as "submodule", and a tag that is also named `file` and names the same commit as `main` |
| recursing submodule | the same as "submodule", and `submodule.recurse` is set |
| staged submodule | the same as "submodule", but `lib` is staged and in no commit of `main` |
| moved submodule | the same as "submodule", but its change is committed in it, and not in the repository |
| deep submodule | the same as "submodule", but it stands at `vendor/lib`, and the branch `file` has a file `vendor` |
| empty submodule | the same as "submodule", but `lib` is not checked out |
| outside | `a.txt` and `b.txt`, and no repository |
| no commit | a new repository on `main` with a new file `a.txt`, and no commit |
| broken | a repository whose `HEAD` cannot be read |
| long listing | a branch `many` with 6,000 files of long names and a file `scratch`, and an untracked file `scratch` |
| name not in UTF-8 | a branch `latin` with a file whose name is not in UTF-8 |
| linked folder | the same as "nested repository", and a link `link` to a folder in it, `subrepo/deep` |
| magic submodule | the same as "submodule", but it stands at `:lib`, and git has not set it up as one |
| skipped file | a change to `a.txt`, which git was told to skip in the folder |
| magic name | a change to a tracked file named `:b.txt` |
| nested repository | another repository in `subrepo`, whose only branch is `trunk`, with a change to its file `main` |
| excluded by a setting | a new file `kept.txt`, which the file that `core.excludesFile` names ignores; the branch `bare` has no `.gitignore`, and that of the branch `back` takes this rule back |
| excluded in the repository | the same, but `.git/info/exclude` ignores it |
| own filter | `.git/config` defines a filter |
| branches | on `main`; `topic`, `twin`, `tagged` and `shared` have one commit each that `main` does not have; `twin-too` stands where `twin` does, the tag `v1` where `tagged` does, and `merged` where `main` does; at the last fetch, a remote had `main` and `shared` |
| detached | no branch, on a commit that nothing else has |
| pushed | on `topic`, one commit ahead of `main`, and a remote has both |
| pushed and ahead | the same, and one more commit on `topic` that the remote does not have |
| rewritten | the same as "pushed", but the commit on `topic` has been amended since |
| behind | the same as "pushed", but `main` has one more commit here and at the remote |
| behind and merged | the same, and `main` is merged into `topic` |
| behind and rebasing | the same as "behind", and `pull.rebase` is `true` |
| put back | on `topic`, which follows `main` and has one commit more than that had; then `main` was put back by two commits, which nothing else has |
| put back and pushed | the same, and a remote has `topic`, and `main` as it is now |
| stopped rebase | the same as "behind", with one more commit on `topic` that the remote does not have, and a branch `copy` where `topic` stands; a rebase of `topic` has stopped after its last commit, so `git rebase --continue` ends it |
| local stack | on `topic`, which follows `part`, which follows `main`, each with one commit more than the one it follows had; then `main` got one more commit |
| stacked | on `topic`, one commit ahead of `part`, which is one ahead of where `main` was; a remote has `main` and `part`, and `main` has one more commit here and at the remote |
| stacked and updating | the same, and `rebase.updateRefs` is `true` |
| overtaken | the same as "pushed", but the remote's `topic` has one more commit, which has not been fetched |
| pushed to a fork | the same as "pushed", but `remote.pushDefault` names a second remote, `fork`, whose `topic` has a commit that nothing else has |
| branch pushed to a fork | the same, but `branch.topic.pushRemote` names it |
| worktrees | worktrees under `wt`, which the repository ignores: `clean`; `changed`, with a change to `a.txt`; `new`, with a new file; `ignored`, with `node_modules/` and `x.log`; `both`, with a change to `a.txt` and an `x.log`; `rebasing`, stopped in a rebase; `detached`, on a commit that nothing else has; `gone`, the same, but its folder is deleted; `looking`, on the commit of `main` with no branch. There is a stash too |
| one worktree | a worktree `wt/both`, which the repository ignores, with a change to `a.txt`, and no stash |
| worktrees, in wt/ignored | the same, and the command runs in `wt/ignored` |

## The list

`⏎` stands for a new line and `␍` for a carriage return. "Main" is the main agent.

| Command | State | Run by | Answer |
| :--- | :--- | :--- | :--- |
| `git reset --hard` | clean | main | nothing |
| `git reset --hard` | unstaged | main | ask |
| `git reset --hard` | staged | main | ask |
| `git reset --hard` | unstaged, in sub | main | ask |
| `git reset --hard` | untracked | main | nothing |
| `git reset --hard` | ignored | main | nothing |
| `git reset --hard` | outside | main | ask |
| `git reset --hard` | broken | main | ask |
| `git reset --hard` | clean | subagent | deny |
| `git reset --hard` | unstaged | subagent | deny |
| `git reset --hard` | outside | subagent | deny |
| `git reset --hard HEAD~0` | clean | main | nothing |
| `git reset --hard other` | clean | main | nothing |
| `git reset --hard other` | untracked | main | ask |
| `git reset --hard other` | untracked folder | main | nothing |
| `git reset --hard no-such-commit` | clean | main | ask |
| `git reset --hard "$COMMIT"` | clean | main | nothing |
| `git reset --hard "$COMMIT"` | untracked | main | ask |
| `git reset -q --hard HEAD` | unstaged | main | ask |
| `git reset --har` | unstaged | main | ask |
| `git reset --hard >/dev/null 2>&1` | unstaged | main | ask |
| `git reset --hard 2>&1` | clean | main | nothing |
| `git clean -fd` | clean | main | nothing |
| `git clean -fd` | untracked | main | ask |
| `git clean -fd` | untracked folder | main | ask |
| `git clean -fd` | untracked, in sub | main | nothing |
| `git clean -fd` | unstaged | main | nothing |
| `git clean -fd` | ignored | main | nothing |
| `git clean -fd` | outside | main | ask |
| `git clean -fd` | broken | main | ask |
| `git clean -fd` | clean | subagent | deny |
| `git clean -fd` | untracked | subagent | deny |
| `git clean -f` | untracked | main | ask |
| `git clean -f` | untracked folder | main | nothing |
| `git clean -d --force` | untracked folder | main | ask |
| `git clean -fdx` | ignored | main | ask |
| `git clean -fX` | ignored | main | ask |
| `git clean -fX` | untracked | main | nothing |
| `git clean -fd -e new.txt` | untracked | main | nothing |
| `git clean -fd -e other.txt` | untracked | main | ask |
| `git clean -fd -- sub` | untracked | main | nothing |
| `git clean -fd {new,old}.txt` | untracked | main | ask |
| `git clean $OPTIONS` | ignored | main | ask |
| `git -c clean.requireForce=false clean -d` | untracked | main | ask |
| `git checkout -- .` | clean | main | nothing |
| `git checkout -- .` | unstaged | main | ask |
| `git checkout -- .` | staged | main | nothing |
| `git checkout -- .` | untracked | main | nothing |
| `git checkout -- .` | unstaged, in sub | main | nothing |
| `git checkout -- .` | outside | main | ask |
| `git checkout -- a.txt b.txt` | outside | main | ask |
| `git checkout -- .` | broken | main | ask |
| `git checkout -- .` | clean | subagent | deny |
| `git checkout -- .` | unstaged | subagent | deny |
| `git checkout -- a.txt` | unstaged | main | ask |
| `git checkout -- b.txt sub` | unstaged | main | nothing |
| `git checkout -- *.txt` | unstaged | main | ask |
| `git checkout -- {a,b}.txt` | unstaged | main | ask |
| `git checkout -- "$FILE"` | unstaged | main | ask |
| `git checkout -- "$FILE"` | clean | main | nothing |
| `git checkout HEAD -- a.txt` | staged | main | ask |
| `git checkout other -- .` | untracked | main | ask |
| `git checkout .` | unstaged | main | ask |
| `git checkout HEAD ./a.txt` | staged | main | ask |
| `git restore .` | clean | main | nothing |
| `git restore .` | unstaged | main | ask |
| `git restore .` | staged | main | nothing |
| `git restore .` | staged and changed again | main | ask |
| `git restore .` | untracked | main | nothing |
| `git restore .` | ignored | main | nothing |
| `git restore .` | unstaged, in sub | main | nothing |
| `git restore .` | outside | main | ask |
| `git restore .` | broken | main | ask |
| `git restore .` | own filter | main | ask |
| `git restore .` | clean | subagent | deny |
| `git restore .` | unstaged | subagent | deny |
| `git restore .` | outside | subagent | deny |
| `git restore a.txt` | unstaged | main | ask |
| `git restore b.txt sub` | unstaged | main | nothing |
| `git restore -- a.txt` | unstaged | main | ask |
| `git restore *.txt` | unstaged | main | ask |
| `git restore '*.txt'` | unstaged | main | ask |
| `git restore :/` | unstaged, in sub | main | ask |
| `git restore "$FILE"` | unstaged | main | ask |
| `git restore "$FILE"` | clean | main | nothing |
| `git restore --staged --worktree .` | clean | main | nothing |
| `git restore --staged --worktree .` | staged | main | ask |
| `git restore --staged --worktree .` | clean | subagent | deny |
| `git restore -SW a.txt` | staged | main | ask |
| `git restore -SW a.txt` | staged only | main | ask |
| `git restore -WS .` | new file staged only | main | ask |
| `git restore --source=HEAD a.txt` | unstaged | main | ask |
| `git restore --source=HEAD a.txt` | staged | main | nothing |
| `git restore --source other .` | clean | main | nothing |
| `git restore --source other .` | untracked | main | ask |
| `git restore --source other .` | unrelated untracked | main | nothing |
| `git restore -s other new.txt` | untracked | main | ask |
| `git restore -s logs .` | ignored in the way | main | ask |
| `git restore -s HEAD .` | no longer tracked | main | ask |
| `git restore --source=no-such-commit .` | clean | main | ask |
| `git restore --source="$COMMIT" .` | clean | main | nothing |
| `git restore --source="$COMMIT" .` | untracked | main | ask |
| `git checkout -f` | clean | main | nothing |
| `git checkout -f` | unstaged | main | ask |
| `git checkout -f` | staged | main | ask |
| `git checkout -f` | staged only | main | ask |
| `git checkout -f` | conflict | main | ask |
| `git checkout -f` | untracked | main | nothing |
| `git checkout -f` | ignored | main | nothing |
| `git checkout -f` | unstaged, in sub | main | ask |
| `git checkout -f` | outside | main | ask |
| `git checkout -f` | broken | main | ask |
| `git checkout -f` | own filter | main | ask |
| `git checkout -f` | clean | subagent | deny |
| `git checkout -f` | unstaged | subagent | deny |
| `git checkout -f` | outside | subagent | deny |
| `git checkout -f main` | clean | main | nothing |
| `git checkout -f main` | unstaged | main | ask |
| `git checkout -f main` | staged | main | ask |
| `git checkout --force other` | clean | main | nothing |
| `git checkout --force other` | unstaged | main | ask |
| `git checkout --force other` | untracked | main | ask |
| `git checkout --force other` | unrelated untracked | main | nothing |
| `git checkout --force other` | outside | main | ask |
| `git checkout --force other` | clean | subagent | deny |
| `git checkout -f logs` | ignored in the way | main | ask |
| `git checkout -f a.txt` | unstaged | main | ask |
| `git checkout -f -b topic` | clean | main | nothing |
| `git checkout -f -b topic` | unstaged | main | ask |
| `git checkout -f -b topic` | staged | main | ask |
| `git checkout -f -b topic` | clean | subagent | deny |
| `git checkout -fB topic other` | clean | main | nothing |
| `git checkout -fB topic other` | unstaged | main | ask |
| `git checkout -fB topic other` | untracked | main | ask |
| `git switch -f main` | clean | main | nothing |
| `git switch -f main` | unstaged | main | ask |
| `git switch -f main` | staged | main | ask |
| `git switch -f main` | untracked | main | nothing |
| `git switch -f main` | unstaged, in sub | main | ask |
| `git switch -f main` | outside | main | ask |
| `git switch -f main` | broken | main | ask |
| `git switch -f main` | own filter | main | ask |
| `git switch -f main` | clean | subagent | deny |
| `git switch -f main` | unstaged | subagent | deny |
| `git switch -f main` | outside | subagent | deny |
| `git switch --force other` | clean | main | nothing |
| `git switch --force other` | unstaged | main | ask |
| `git switch --force other` | untracked | main | ask |
| `git switch --force other` | unrelated untracked | main | nothing |
| `git switch -f logs` | ignored in the way | main | ask |
| `git switch --discard-changes main` | clean | main | nothing |
| `git switch --discard-changes main` | unstaged | main | ask |
| `git switch --discard-changes main` | staged | main | ask |
| `git switch --discard-changes main` | conflict | main | ask |
| `git switch --discard-changes main` | outside | main | ask |
| `git switch --discard-changes main` | broken | main | ask |
| `git switch --discard-changes main` | clean | subagent | deny |
| `git switch --discard-changes main` | unstaged | subagent | deny |
| `git switch --discard-changes main` | outside | subagent | deny |
| `git switch --discard-changes other` | clean | main | nothing |
| `git switch --discard-changes other` | unstaged | main | ask |
| `git switch --discard-changes other` | untracked | main | nothing |
| `git switch --discard-changes logs` | ignored in the way | main | ask |
| `git reset --merge` | clean | main | nothing |
| `git reset --merge` | unstaged | main | nothing |
| `git reset --merge` | staged | main | ask |
| `git reset --merge` | staged only | main | nothing |
| `git reset --merge` | staged and changed again | main | nothing |
| `git reset --merge` | new file staged only | main | ask |
| `git reset --merge` | conflict | main | ask |
| `git reset --merge` | untracked | main | nothing |
| `git reset --merge` | outside | main | ask |
| `git reset --merge` | broken | main | ask |
| `git reset --merge` | own filter | main | ask |
| `git reset --merge` | clean | subagent | deny |
| `git reset --merge` | staged | subagent | deny |
| `git reset --merge` | outside | subagent | deny |
| `git reset --merge other` | clean | main | nothing |
| `git reset --merge other` | staged | main | ask |
| `git reset --merge other` | untracked | main | nothing |
| `git reset --merge logs` | ignored in the way | main | ask |
| `git switch other` | clean | main | nothing |
| `git switch other` | unstaged | main | nothing |
| `git switch other` | untracked | main | nothing |
| `git switch other` | outside | main | nothing |
| `git switch other` | unstaged | subagent | nothing |
| `git switch file` | submodule | main | ask |
| `git switch file` | submodule | subagent | deny |
| `/usr/bin/git reset --hard` | unstaged | main | ask |
| `git --no-pager reset --hard` | unstaged | main | ask |
| `git status && git reset --hard` | unstaged | main | ask |
| `git status; git clean -fd` | clean | main | nothing |
| `git reset --hard && git clean -fd` | clean | main | nothing |
| `git reset --hard && git clean -fd` | untracked | main | ask |
| `if true; then git reset --hard; fi` | unstaged | main | ask |
| `(git reset --hard)` | unstaged | main | ask |
| `git status⏎git \⏎  reset --hard` | unstaged | main | ask |
| `echo $((1 << 2))⏎git reset --hard` | unstaged | main | ask |
| `((X = 1 << 2))⏎git reset --hard` | unstaged | main | ask |
| `echo it # isn't⏎git reset --hard` | unstaged | main | ask |
| `git reset --hard&` | unstaged | main | ask |
| `{ git reset --hard; }` | unstaged | main | ask |
| `f() { git reset --hard; }; f` | unstaged | main | ask |
| `case $1 in undo) git reset --hard;; esac` | unstaged | main | ask |
| `for f in a.txt b.txt; do git checkout -- "$f"; done` | unstaged | main | ask |
| `! 'git' "reset" --"hard"` | unstaged | main | ask |
| `\git reset --hard` | unstaged | main | ask |
| `C=(git reset --hard); "${C[@]}"` | unstaged | main | ask |
| `echo "don't" && git reset --hard` | unstaged | main | ask |
| `echo $'it\'s' && git reset --hard` | unstaged | main | ask |
| `echo ${X:-a b} "${X%\"}"; git reset --hard` | unstaged | main | ask |
| `cat <<A <<B⏎1⏎A⏎2⏎B⏎git reset --hard` | unstaged | main | ask |
| `cat <<-'EOF'⏎it's⏎EOF⏎git reset --hard` | unstaged | main | ask |
| `git reset --hard "$(git rev-parse HEAD)"` | unstaged | main | ask |
| `git checkout -f -- ./a.txt new.txt` | unstaged | main | ask |
| `git checkout -- ':(top)a.txt'` | unstaged, in sub | main | ask |
| `git checkout -- ..` | unstaged, in sub | main | ask |
| `git clean -xdff ..` | untracked, in sub | main | ask |
| `git diff > a.patch && git checkout -- .` | unstaged | main | ask |
| `git add -A && git reset --hard` | untracked | main | ask |
| `git reset && git checkout -- .` | staged | main | ask |
| `git fetch && git reset --hard other` | clean | main | nothing |
| `git stash pop && git reset --hard` | stash | main | ask |
| `cd sub && git reset --hard` | clean | main | ask |
| `cd sub && git reset --hard` | clean | subagent | deny |
| `git -C sub clean -fd` | clean | main | nothing |
| `git --git-dir=.git reset --hard` | clean | main | ask |
| `GIT_DIR=.git git reset --hard` | clean | main | ask |
| `export GIT_WORK_TREE=sub; git reset --hard` | clean | main | ask |
| `C="git reset --hard"; $C` | clean | main | ask |
| `C="git reset --hard"; $C` | clean | subagent | deny |
| `MODE=--hard; git reset $MODE` | clean | main | ask |
| `git reset $MODE` | unstaged | main | ask |
| `git $SUBCOMMAND` | clean | main | ask |
| `$GIT reset --hard` | clean | main | ask |
| `eval "git reset --hard"` | clean | main | ask |
| `eval "git reset --hard"` | clean | subagent | deny |
| `eval git clean -fd` | clean | main | ask |
| `C="git clean -fd"; eval "$C"` | clean | main | ask |
| `echo "$(git reset --hard)"` | clean | main | ask |
| ``echo `git clean -fd` `` | clean | main | ask |
| `diff <(git reset --hard) a.txt` | clean | main | ask |
| `bash -c "git checkout -- ."` | clean | main | ask |
| `sudo sh -c 'git reset --hard'` | clean | main | ask |
| `bash <<'EOF'⏎git reset --hard⏎EOF` | clean | main | ask |
| `cat <<EOF⏎$(git reset --hard)⏎EOF` | clean | main | ask |
| `echo "git reset --hard" \| sh` | clean | main | ask |
| `timeout 5 git reset --hard` | clean | main | ask |
| `git ls-files \| xargs git checkout --` | clean | main | ask |
| `find . -name a.txt -exec git checkout -- {} \;` | clean | main | ask |
| `git submodule foreach 'git clean -fd'` | clean | main | ask |
| `git reset --hard` | staged only | main | ask |
| `git reset --hard` | new file staged only | main | ask |
| `git checkout HEAD -- .` | staged only | main | ask |
| `MODE=--hard; [ -n "$KEEP" ] && MODE=--soft; git reset $MODE` | unstaged | main | ask |
| `X="reset --hard"; f() { X=status; }; git $X` | unstaged | main | ask |
| `X=status; f() { git $X; }; X="reset --hard"; f` | unstaged | main | ask |
| `trap 'git reset --hard' EXIT` | unstaged | main | ask |
| `trap "git checkout -- ." EXIT; true` | unstaged | main | ask |
| `git checkout a.txt` | unstaged | main | ask |
| `git checkout HEAD a.txt` | unstaged | main | ask |
| `git checkout '*.txt'` | unstaged | main | ask |
| `git checkout :/` | unstaged | main | ask |
| `git checkout sub/../a.txt` | unstaged | main | ask |
| `git checkout "$PWD/a.txt"` | unstaged | main | ask |
| `echo c \| git clean -i` | untracked | main | ask |
| `printf '1\n' \| git clean --interactive` | untracked | main | ask |
| `echo c \| git clean -di` | untracked folder | main | ask |
| `X=false git --config-env=clean.requireForce=X clean -d` | untracked | main | ask |
| `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=clean.requireForce GIT_CONFIG_VALUE_0=false git clean` | untracked | main | ask |
| `export GIT_CONFIG_PARAMETERS="'clean.requireForce=false'"; git clean` | untracked | main | ask |
| `git clean -n --no-dry-run -f` | untracked | main | ask |
| `git reset --hard --merge` | staged | main | ask |
| `git reset --hard --recurse-submodules` | submodule | main | ask |
| `GIT reset --hard` | unstaged | main | ask |
| `{git,reset,--hard}` | unstaged | main | ask |
| `git {reset,--hard}` | unstaged | main | ask |
| `git reset --{hard,}` | unstaged | main | ask |
| `/usr/bin/g?t reset --hard` | unstaged | main | ask |
| `$'\x67it' reset --hard` | unstaged | main | ask |
| `git reset $'--h\x61rd'` | unstaged | main | ask |
| `IFS=:; X=reset:--hard; git $X` | unstaged | main | ask |
| `"$(git --exec-path)"/git-reset --hard` | unstaged | main | ask |
| `{git reset --hard}` | unstaged | main | ask |
| `=git-reset --hard` | unstaged | main | ask |
| `f() {git reset --hard}; f` | unstaged | main | ask |
| `C=(reset --hard); git $C` | unstaged | main | ask |
| `C='git reset --hard'; ${=C}` | unstaged | main | ask |
| `C='git reset --hard'; $=C` | unstaged | main | ask |
| `echo ${X:-'{"k": "v"}'}; git reset --hard` | unstaged | main | ask |
| `echo ${x:-"}"}; git reset --hard` | unstaged | main | ask |
| `cat <<"END OF"⏎text⏎END OF⏎git reset --hard` | unstaged | main | ask |
| `echo a␍#b; git reset --hard` | unstaged | main | ask |
| `((X = 1 << 2))⏎git reset --hard⏎2` | unstaged | main | ask |
| `echo "$(case x in x) echo '"';; esac)"; git reset --hard` | unstaged | main | ask |
| `git config clean.requireForce false; git clean -d` | untracked | main | ask |
| `$GIT clean -fd` | clean | main | ask |
| `C=(git reset); $C --hard` | unstaged | main | ask |
| `C="git reset"; C+=" --hard"; $C` | unstaged | main | ask |
| `C="git status"; C="git reset --hard"; $C` | unstaged | main | ask |
| `IFS=:; X=git:reset:--hard; $X` | unstaged | main | ask |
| `X=C; C="git reset --hard"; ${!X}` | unstaged | main | ask |
| `for c in "git reset --hard"; do $c; done` | unstaged | main | ask |
| `echo "git reset --hard" \| while read -r c; do $c; done` | unstaged | main | ask |
| `printf -v c '%s' "git reset --hard"; $c` | unstaged | main | ask |
| `declare -n R=X; X="git reset --hard"; $R` | unstaged | main | ask |
| `declare -l X=RESET; git $X --hard` | unstaged | main | ask |
| `C=$(echo git reset --hard); $C` | unstaged | main | ask |
| `$(echo git reset --hard)` | unstaged | main | ask |
| `eval "$(echo git reset --hard)"` | unstaged | main | ask |
| `. /dev/stdin <<'EOF'⏎git reset --hard⏎EOF` | unstaged | main | ask |
| `${X:-git reset --hard}` | unstaged | main | ask |
| `eval $'git reset\x20--hard'` | unstaged | main | ask |
| `echo -e 'git\x20reset --hard' \| sh` | unstaged | main | ask |
| `awk '{print "git reset --hard"}' f \| sh` | unstaged | main | ask |
| `{ echo git; echo reset --hard; } \| tr '\n' ' ' \| sh` | unstaged | main | ask |
| `echo git reset --hard \| (sh)` | unstaged | main | ask |
| `echo git reset --hard \| tee >(sh)` | unstaged | main | ask |
| `f() { sh; }⏎f <<EOF⏎git reset --hard⏎EOF` | unstaged | main | ask |
| `cat <<EOF \|⏎git reset --hard⏎EOF⏎bash` | unstaged | main | ask |
| `echo reset --hard \| xargs git` | unstaged | main | ask |
| `printf '%s' reset \| xargs -I@ git @ --hard` | unstaged | main | ask |
| `/bin/b?sh -c "git reset --hard"` | unstaged | main | ask |
| `exec $SHELL -c 'git reset --hard'` | unstaged | main | ask |
| `env X="git reset --hard" bash -c '$X'` | unstaged | main | ask |
| `set -- reset --hard; git "$@"` | unstaged | main | ask |
| `g{i,}t reset --hard` | unstaged | main | ask |
| `git reset ""{--hard,}` | unstaged | main | ask |
| `git -c alias.x='reset --hard' x` | unstaged | main | ask |
| `=git reset --hard` | unstaged | main | ask |
| `{ git reset --hard}` | unstaged | main | ask |
| `{eval "git reset --hard"}` | unstaged | main | ask |
| `function f {eval "git reset --hard"}; f` | unstaged | main | ask |
| `for f (a.txt) git checkout $f` | unstaged | main | ask |
| `() { git reset --hard }` | unstaged | main | ask |
| `"${(@s: :)${:-git reset --hard}}"` | unstaged | main | ask |
| `echo "${X%'"'}"; git reset --hard; echo "}"` | unstaged | main | ask |
| `echo "${X:-it's}"; git reset --hard; echo 'b'` | unstaged | main | ask |
| `let x=1<<2⏎git reset --hard⏎2` | unstaged | main | ask |
| `declare -i x=1<<2⏎git reset --hard⏎2` | unstaged | main | ask |
| `a[1<<2]=x⏎git reset --hard⏎2]=x` | unstaged | main | ask |
| `cat <<EOF⏎a⏎E\⏎OF⏎git reset --hard⏎EOF` | unstaged | main | ask |
| `cat <<E\⏎F⏎x⏎EF⏎git reset --hard⏎E` | unstaged | main | ask |
| `[[ a =~ ^[\(\"]$ ]]; git reset --hard` | unstaged | main | ask |
| `git reset --hard <<< '` | unstaged | main | ask |
| `git checkout -p` | unstaged | main | ask |
| `echo a.txt \| git checkout --pathspec-from-file=-` | unstaged | main | ask |
| `git checkout main...other -- a.txt` | unstaged | main | ask |
| `git checkout "$F"` | unstaged | main | ask |
| `git checkout ':(glob)*.txt'` | unstaged | main | ask |
| `git checkout --ours a.txt` | unstaged | main | ask |
| `cd sub && git checkout c.txt` | clean | main | ask |
| `git ls-files -m \| xargs -n1 git checkout` | unstaged | main | ask |
| `git clean -f -e new.txt --no-exclude` | untracked | main | nothing |
| `git clean -{f,d}` | untracked | main | ask |
| `git clean -n$X` | untracked | main | ask |
| `HOME=/tmp/h git clean -d` | untracked | main | ask |
| `git --shallow-file x reset --hard` | unstaged | main | ask |
| `bash -c "cd $D && git checkout main"` | unstaged | main | ask |
| `git checkout a.txt` | clean | subagent | deny |
| `trap 'git reset --hard' EXIT` | clean | subagent | deny |
| `GIT reset --hard` | clean | subagent | deny |
| `$(echo git reset --hard)` | clean | subagent | deny |
| `ls (#i)*.TXT; git reset --hard` | unstaged | main | ask |
| `ls *(#q.); git reset --hard` | unstaged | main | ask |
| `ls (a\|#b); git reset --hard` | unstaged | main | ask |
| `git checkout main && git reset --hard other` | untracked | main | ask |
| `git restore --staged --source=other notes.txt && git reset --hard` | unrelated untracked | main | ask |
| `git restore -SWs other . && git reset --hard` | unrelated untracked | main | nothing |
| `git switch other && git reset --hard HEAD~0` | unrelated untracked | main | nothing |
| `git add . && git reset --hard` | unrelated untracked | main | ask |
| `git rebase -x 'git add -A' main && git reset --hard` | unrelated untracked | main | ask |
| `git stash; git add -A; git reset --hard` | unrelated untracked | main | ask |
| `git switch other; git st; git reset --hard` | unrelated untracked | main | ask |
| `git stash $X; git reset --hard` | clean | main | ask |
| `git reset --soft other && git reset --hard` | untracked | main | ask |
| `git stash && git reset --hard` | unstaged | main | ask |
| `git checkout "$BRANCH"` | unstaged | main | ask |
| `git checkout "$(git branch --show-current)"` | unstaged | main | ask |
| `git checkout $(git rev-parse --abbrev-ref HEAD)` | unstaged | main | ask |
| `git checkout "${1:-main}"` | unstaged | main | ask |
| `git reset $(git merge-base main HEAD)` | unstaged | main | ask |
| `git reset "$SHA"` | unstaged | main | ask |
| `env -u git git reset --hard` | unstaged | main | ask |
| `env -u git git clean -fd` | clean | main | ask |
| `sudo -u git git reset --hard` | unstaged | main | ask |
| `echo reset \| xargs -I X git X --hard` | unstaged | main | ask |
| `echo reset \| xargs -IX git X --hard` | unstaged | main | ask |
| `echo reset \| xargs --replace=X git X --hard` | unstaged | main | ask |
| `echo reset \| xargs -i git {} --hard` | unstaged | main | ask |
| `echo reset \| xargs --replace git {} --hard` | unstaged | main | ask |
| `echo reset \| xargs -n1 -0I X git X --hard` | unstaged | main | ask |
| `echo git \| xargs -I X X reset --hard` | unstaged | main | ask |
| `echo reset \| xargs -I X sh -c 'git X --hard'` | unstaged | main | ask |
| `echo reset \| sudo xargs -I X git X --hard` | unstaged | main | ask |
| `git ls-files \| sudo xargs git checkout --` | unstaged | main | ask |
| `echo git-reset --hard \| sh` | unstaged | main | ask |
| `X="git-reset --hard"; ${X}` | unstaged | main | ask |
| `(echo git-checkout a.txt) \| sh` | unstaged | main | ask |
| `env -u git git reset --hard` | clean | subagent | deny |
| `git fetch && git reset --hard origin/main` | clone with notes | main | ask |
| `git fetch && git reset --hard origin/main` | unstaged | main | ask |
| `git fetch && git reset --hard origin/main` | staged only | main | ask |
| `git fetch origin && git reset --hard origin/main` | clone with notes | main | ask |
| `git pull && git reset --hard origin/main` | clone with notes | main | ask |
| `git remote update && git reset --hard origin/main` | clone with notes | main | ask |
| `git remote set-head origin -a && git reset --hard origin` | clone with notes | main | ask |
| `git remote add -f o ../x && git reset --hard o/main` | clone with notes | main | ask |
| `git fetch origin main && git reset --hard FETCH_HEAD` | clone with notes | main | ask |
| `git fetch && git reset --hard @{u}` | clone with notes | main | ask |
| `git fetch && git reset --hard @{upstream}` | clone with notes | main | ask |
| `git fetch && git reset --hard other@{push}` | clone with notes | main | ask |
| `git fetch --tags && git reset --hard v2` | clone with notes | main | ask |
| `git fetch origin main:other && git reset --hard other` | clone with notes | main | ask |
| `git fetch -u origin main:main && git reset --hard` | clone with notes | main | ask |
| `git fetch && git checkout origin/main -- .` | clone with notes | main | ask |
| `git fetch && git checkout origin/main notes.txt` | clone with notes | main | ask |
| `git fetch && git checkout origin/main .` | unstaged | main | ask |
| `bash -c 'git fetch' && git reset --hard origin/main` | clone with notes | main | ask |
| `git fetch; git status; git reset --hard origin/main` | clone with notes | main | ask |
| `git fetch && git reset --hard other` | untracked | main | ask |
| `git fetch && git reset --hard origin/main` | clone | subagent | deny |
| `git fetch && git reset --hard main@{u}` | clone with notes | main | ask |
| `git fetch && git checkout origin/new notes.txt` | clone with notes | main | ask |
| `git status` | unstaged | main | nothing |
| `git reset` | staged | main | nothing |
| `git reset --soft HEAD~0` | unstaged | main | nothing |
| `git reset --soft "$(git merge-base HEAD other)"` | unstaged | main | nothing |
| `git reset HEAD a.txt` | staged | main | nothing |
| `git reset -- --hard` | unstaged | main | nothing |
| `git clean -n` | untracked | main | nothing |
| `git clean -nfd` | untracked | main | nothing |
| `git clean --dry-run -fd` | untracked | subagent | nothing |
| `git clean -d` | untracked | main | nothing |
| `git checkout other` | unstaged | main | nothing |
| `git checkout -b topic` | unstaged | main | nothing |
| `git checkout other --` | unstaged | main | nothing |
| `git restore --staged .` | staged | main | nothing |
| `git commit -m "never run git reset --hard"` | unstaged | main | nothing |
| `git commit -m "$(cat <<'EOF'⏎Stop using git clean -fd⏎EOF⏎)"` | unstaged | main | nothing |
| `git log --grep='git checkout -- .'` | unstaged | subagent | nothing |
| `cat > notes.md <<'EOF'⏎git reset --hard⏎EOF` | unstaged | main | nothing |
| `grep -rn "git reset --hard" .` | unstaged | main | nothing |
| `rg 'git clean -fd\|git reset --hard' .` | unstaged | main | nothing |
| `sed -i '' 's/git reset --hard/x/' a.txt` | unstaged | main | nothing |
| `echo '$(git reset --hard)' "\$(git reset --hard)"` | unstaged | main | nothing |
| `cat <<EOF > notes.md⏎it's git reset --hard⏎EOF⏎git status` | unstaged | main | nothing |
| `git commit -m "eval" -m "git reset --hard"` | unstaged | main | nothing |
| `git remote \| xargs git fetch` | unstaged | main | nothing |
| `$PYTHON -m http` | unstaged | main | nothing |
| `git reset HEAD~$N` | unstaged | main | nothing |
| `cd sub && git log && ls` | unstaged | main | nothing |
| `echo git reset --hard` | unstaged | main | nothing |
| `echo "$(git status)"` | unstaged | main | nothing |
| `ls # git reset --hard` | unstaged | main | nothing |
| `M="git clean -fd"; echo "$M"` | untracked | main | nothing |
| `cd sub && ls` | unstaged | subagent | nothing |
| `make clean -f Makefile` | untracked | main | nothing |
| `bash -c "git status"` | unstaged | main | nothing |
| `npm test` | outside | main | nothing |
| `git fetch && git reset --hard other` | unrelated untracked | main | nothing |
| `git pull; git clean -fd sub` | untracked | main | nothing |
| `git commit -m b && git checkout -- b.txt` | unstaged | main | nothing |
| `git commit -m x && git reset --hard other` | unrelated untracked | main | ask |
| `git tag x && git push && git reset --hard` | untracked | main | nothing |
| `$MAKE clean` | clean | main | nothing |
| `${CARGO:-cargo} clean` | clean | main | nothing |
| `"$GRADLE" clean build` | clean | main | nothing |
| `$SVN checkout trunk` | unstaged | main | nothing |
| `git checkout -` | unstaged | main | nothing |
| `git checkout b.txt` | unstaged | main | nothing |
| `git checkout "$BRANCH"` | clean | main | nothing |
| `git checkout -B x origin/main` | unstaged | main | nothing |
| `git checkout feature-of-a-remote` | unstaged | main | nothing |
| `cd sub && git checkout main` | unstaged | main | ask |
| `bash -c 'git checkout other'` | unstaged | main | nothing |
| `bash script.sh && git checkout main` | unstaged | main | nothing |
| `git rebase main && git checkout other` | unstaged | main | nothing |
| `"$PY" x.py && git checkout main` | unstaged | main | nothing |
| `env GH_TOKEN="$T" git checkout main` | unstaged | main | nothing |
| `git reset HEAD@{1}` | unstaged | main | nothing |
| `git -c user.name="$N" commit -m x` | unstaged | main | nothing |
| `awk '{print $1}' a.txt \| sh` | unstaged | main | nothing |
| `curl x \| sh` | unstaged | main | nothing |
| `eval "$(ssh-agent -s)"` | unstaged | main | nothing |
| `gh pr create --body "$(cat <<'EOF'⏎Don't run git reset --hard⏎EOF⏎)"` | unstaged | main | nothing |
| `cat <<EOF \| grep x⏎git reset --hard⏎EOF` | unstaged | main | nothing |
| `trap 'rm -rf "$t"' EXIT; t=$(mktemp -d)` | unstaged | main | nothing |
| `IFS=, read -r a b <<< "x,y"; echo "$a"` | unstaged | main | nothing |
| `cp {a,b}.txt sub` | unstaged | main | nothing |
| `cp -r git ./x` | unstaged | main | nothing |
| `git checkout other` | unstaged | subagent | nothing |
| `git fetch && git push` | unstaged | subagent | nothing |
| `( # why⏎npm test )` | unstaged | main | nothing |
| `git checkout main && git reset --hard other` | unrelated untracked | main | nothing |
| `git switch main && git reset --hard other` | unrelated untracked | main | nothing |
| `git pull && git reset --hard` | unrelated untracked | main | nothing |
| `git merge --abort; git reset --hard` | unrelated untracked | main | nothing |
| `git stash && git reset --hard` | unrelated untracked | main | nothing |
| `git rebase --abort; git checkout -- .` | unrelated untracked | main | nothing |
| `git restore . && git reset --hard` | unrelated untracked | main | nothing |
| `git cherry-pick --abort; git reset --hard` | unrelated untracked | main | nothing |
| `git revert HEAD; git reset --hard` | unrelated untracked | main | nothing |
| `git checkout -b x && git reset --hard other` | unrelated untracked | main | nothing |
| `sudo -u git git status` | unstaged | main | nothing |
| `sudo chown git a.txt` | unstaged | main | nothing |
| `git log -- git reset --hard` | unstaged | main | nothing |
| `git branch \| xargs -I{} git log {}` | unstaged | main | nothing |
| `git branch --merged \| xargs -I X git branch -d X` | unstaged | main | nothing |
| `echo a \| xargs -I X cp X b` | unstaged | main | nothing |
| `git fetch && git reset --hard origin/main` | clone | main | nothing |
| `git fetch origin && git reset --hard origin/main` | clone | main | nothing |
| `git pull && git reset --hard origin/main` | clone | main | nothing |
| `git fetch origin main && git reset --hard FETCH_HEAD` | clone | main | nothing |
| `git fetch -u origin main:main && git reset --hard` | clone | main | nothing |
| `git fetch && git checkout origin/main -- .` | clone | main | nothing |
| `git fetch && git checkout origin/main -- sub` | clone with notes | main | nothing |
| `git fetch && git reset --hard` | unrelated untracked | main | nothing |
| `git fetch && git reset --hard` | clean | main | nothing |
| `git fetch && git reset --hard HEAD~0` | unrelated untracked | main | nothing |
| `git fetch && git reset --hard other~0` | unrelated untracked | main | nothing |
| `git pull && git reset --hard other` | unrelated untracked | main | nothing |
| `git pull; git reset --hard other` | unrelated untracked | main | nothing |
| `git remote -v && git reset --hard other` | unrelated untracked | main | nothing |
| `git fetch && git checkout origin/main` | clone with notes | main | nothing |
| `git fetch && git checkout -- b.txt` | unrelated untracked | main | nothing |
| `git fetch && git checkout a.txt b.txt` | unrelated untracked | main | nothing |
| `git fetch && git clean -fd sub` | unrelated untracked | main | nothing |
| `git remote set-head origin -a && git reset --hard origin` | clone | main | nothing |
| `git remote add -f o ../x && git reset --hard o/main` | clone | main | nothing |
| `git fetch && git checkout a.txt .` | clone with notes | main | nothing |
| `git checkout many -- .` | long listing | main | ask |
| `git checkout many -- .` | long listing | subagent | deny |
| `git reset --hard many` | long listing | main | ask |
| `git -C subrepo checkout main` | nested repository | main | ask |
| `git -C subrepo checkout main` | nested repository | subagent | deny |
| `cd subrepo && git checkout main` | nested repository | main | ask |
| `cd subrepo && git checkout main` | nested repository | subagent | deny |
| `pushd subrepo && git checkout main` | nested repository | main | ask |
| `cd "$D" && git checkout main` | nested repository | main | ask |
| `GIT_DIR=subrepo/.git git checkout main` | nested repository | main | ask |
| `env -C subrepo git checkout main` | nested repository | main | ask |
| `command cd subrepo && git checkout main` | nested repository | main | ask |
| `bash -c 'cd subrepo && git checkout main'` | nested repository | main | ask |
| `eval 'cd subrepo' && git checkout main` | nested repository | main | ask |
| `false && cd subrepo; git checkout trunk` | nested repository | main | ask |
| `cd subrepo \| cat; git checkout trunk` | nested repository | main | ask |
| `true \|\| cd subrepo; git checkout trunk` | nested repository | main | ask |
| `cd subrepo & git checkout trunk` | nested repository | main | ask |
| `(true) \|\| cd subrepo; git checkout trunk` | nested repository | main | ask |
| `if true; then cd subrepo; fi; git checkout main` | nested repository | main | ask |
| `for i in 1 2; do git checkout main; cd subrepo; done` | nested repository | main | ask |
| `f() { git checkout main; }; cd subrepo; f` | nested repository | main | ask |
| `trap 'git checkout main' EXIT; cd subrepo` | nested repository | main | ask |
| `git submodule foreach git checkout main` | nested repository | main | ask |
| `bash -c 'git reset --hard' --soft` | unstaged | main | ask |
| `bash -c 'git reset --hard' --soft` | unstaged | subagent | deny |
| `sh -c 'git clean -fd' -n` | untracked | main | ask |
| `sh -c 'git clean -fd' -n` | untracked | subagent | deny |
| `bash -o pipefail -c 'git reset --hard' --soft` | unstaged | main | ask |
| `bash -c -- 'git reset --hard' --soft` | unstaged | main | ask |
| `su -c 'git reset --hard' root --soft` | unstaged | main | ask |
| `su root -c 'git reset --hard' --soft` | unstaged | main | ask |
| `fish -c 'git reset --hard' x --soft` | unstaged | main | ask |
| `fish -c true -c 'git reset --hard'` | unstaged | main | ask |
| `sh -c '"$@"' _ git reset --hard` | unstaged | main | ask |
| `sh -c 'eval "$0"' 'git reset --hard'` | unstaged | main | ask |
| `sh -c 'git "$@"' _ reset --hard` | unstaged | main | ask |
| `watch -x sh -c 'git reset --hard'` | unstaged | main | ask |
| `git submodule foreach sh -c 'git reset --hard'` | unstaged | main | ask |
| `git reset --hard --patch --no-patch` | unstaged | main | ask |
| `git reset --hard --patch --no-patch` | unstaged | subagent | deny |
| `git reset --hard -p --no-patch` | unstaged | main | ask |
| `git --icase-pathspecs checkout -- A.TXT` | unstaged | main | ask |
| `git --icase-pathspecs checkout -- A.TXT` | unstaged | subagent | deny |
| `git -c core.excludesFile=/dev/null clean -fd` | excluded by a setting | main | ask |
| `git -c core.excludesFile=/dev/null clean -fd` | excluded by a setting | subagent | deny |
| `GIT_ICASE_PATHSPECS=1 git checkout -- A.TXT` | unstaged | main | ask |
| `X=/dev/null git --config-env=core.excludesFile=X clean -fd` | excluded by a setting | main | ask |
| `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.excludesFile GIT_CONFIG_VALUE_0=/dev/null git clean -fd` | excluded by a setting | main | ask |
| `GIT_INDEX_FILE=x git checkout -- .` | clean | main | ask |
| `git add -f x.log && git reset --hard` | ignored | main | ask |
| `git add -f x.log && git reset --hard` | ignored | subagent | deny |
| `git add --force . && git reset --hard` | ignored | main | ask |
| `git stage -vf x.log; git reset --hard` | ignored | main | ask |
| `git clean -fd -e new.txt -e "$RULE"` | untracked | main | ask |
| `git clean -fd -e new.txt -e "$RULE"` | untracked | subagent | deny |
| `git clean -fd -e new.txt -e"$RULE"` | untracked | main | ask |
| `git clean -fd -e new.txt --exclude="$RULE"` | untracked | main | ask |
| `git clean -fd -e new.txt --exclude "$RULE"` | untracked | main | ask |
| `git clean -fd -e new.txt $OPTIONS` | untracked | main | ask |
| `git clean -fd -e *.txt` | untracked | main | ask |
| `git reset --hard` | own filter | main | ask |
| `git clean -fd` | own filter | main | ask |
| `git checkout -- .` | own filter | main | ask |
| `git reset --hard` | own filter | subagent | deny |
| `false && cd subrepo && X=1; git checkout trunk` | nested repository | main | ask |
| `false && cd subrepo && (true); git checkout trunk` | nested repository | main | ask |
| `f() (git checkout main); cd subrepo; f` | nested repository | main | ask |
| `watch -n 1 -x sh -c 'git reset --hard'` | unstaged | main | ask |
| `fish --command 'git reset --hard' x --soft` | unstaged | main | ask |
| `sudo -u root bash --rcfile x -c 'git reset --hard' --soft` | unstaged | main | ask |
| `cd subrepo && git checkout trunk` | nested repository | main | ask |
| `git -C subrepo checkout trunk` | nested repository | main | nothing |
| `cd subrepo && cd .. && git checkout main` | nested repository | main | ask |
| `(cd subrepo && ls) && git checkout main` | nested repository | main | nothing |
| `git checkout main && (cd subrepo && ls)` | nested repository | main | nothing |
| `git checkout main; for d in subrepo; do (cd $d && ls); done` | nested repository | main | nothing |
| `bash -c 'echo "$1"' _ 'git reset --hard'` | unstaged | main | nothing |
| `git reset -p` | unstaged | main | nothing |
| `git clean -fd` | excluded by a setting | main | nothing |
| `git add -A && git reset --hard` | ignored | main | nothing |
| `git add x.txt; git add -- -f; git reset --hard` | ignored | main | nothing |
| `git clean -fd -e '{new,old}.txt'` | clean | main | nothing |
| `git clean -d` | own filter | main | nothing |
| `git checkout other` | own filter | main | nothing |
| `cd subrepo && git status && (git checkout trunk)` | nested repository | main | ask |
| `bash -c 'cd subrepo && ls'; git checkout main` | nested repository | main | nothing |
| `command cd sub && git reset --hard` | clean | main | ask |
| `builtin cd sub && git clean -fd` | clean | main | ask |
| `command -p cd sub; git checkout -- .` | clean | main | ask |
| `builtin pushd sub && git reset --hard` | clean | main | ask |
| `command popd; git reset --hard` | clean | main | ask |
| `command builtin cd sub && git reset --hard` | clean | main | ask |
| `command cd sub && git reset --hard` | clean | subagent | deny |
| `git config core.excludesFile /dev/null && git clean -fd` | excluded by a setting | main | ask |
| `git config --global core.excludesFile /dev/null && git clean -fd` | excluded by a setting | main | ask |
| `git -C sub config core.excludesFile /dev/null; git clean -fd` | excluded by a setting | main | ask |
| `git config set core.excludesFile /dev/null && git clean -fd` | excluded by a setting | main | ask |
| `git config --unset core.excludesFile && git clean -fd` | excluded by a setting | main | ask |
| `git config unset core.excludesFile && git clean -fd` | excluded by a setting | main | ask |
| `git config -e && git clean -fd` | excluded by a setting | main | ask |
| `git config core.excludesFile $X && git clean -fd` | excluded by a setting | main | ask |
| `echo /dev/null \| xargs git config core.excludesFile; git clean -fd` | excluded by a setting | main | ask |
| `bash -c 'git config core.excludesFile /dev/null' && git clean -fd` | excluded by a setting | main | ask |
| `git config edit; git clean -fd` | excluded by a setting | main | ask |
| `git config core.{excludesFile,x} && git clean -fd` | excluded by a setting | main | ask |
| `git config core.excludesFile /dev/null && git clean -fd` | excluded by a setting | subagent | deny |
| `git config core.autocrlf true && git reset --hard` | clean | main | ask |
| `git config core.ignoreCase true; git checkout -- .` | clean | main | ask |
| `su root -c'git reset --hard'` | unstaged | main | ask |
| `su -c'git reset --hard' root --soft` | unstaged | main | ask |
| `su - root -lc'git reset --hard'` | unstaged | main | ask |
| `su root --command='git reset --hard'` | unstaged | main | ask |
| `su root --session-command='git reset --hard'` | unstaged | main | ask |
| `fish -c'git reset --hard'` | unstaged | main | ask |
| `su root -c'git reset --hard'` | unstaged | subagent | deny |
| `git config core.excludesFile && git clean -fd` | excluded by a setting | main | nothing |
| `git config --get core.excludesFile && git clean -fd` | excluded by a setting | main | nothing |
| `git config --global --list; git clean -fd` | excluded by a setting | main | nothing |
| `git config get core.excludesFile; git clean -fd` | excluded by a setting | main | nothing |
| `git config user.name; git clean -d` | untracked | main | nothing |
| `git config user.name Test && git checkout other` | clean | main | nothing |
| `su root -c'git status'` | unstaged | main | nothing |
| `fish -c'true' -c'git reset --hard'` | unstaged | main | ask |
| `git checkout --recurse-submodules -- .` | submodule | main | ask |
| `git reset --recurse --hard` | submodule | main | ask |
| `git -c submodule.recurse=true reset --hard` | submodule | main | ask |
| `git reset --hard file` | submodule | main | ask |
| `git checkout file -- lib` | submodule | main | ask |
| `git checkout file -- .` | submodule | main | ask |
| `git checkout file .` | submodule | main | ask |
| `git checkout file` | submodule | main | ask |
| `git -C . checkout file` | submodule | main | ask |
| `git reset --hard folder` | submodule | main | ask |
| `git reset --hard "$COMMIT"` | submodule | main | ask |
| `git reset --hard HEAD~$N` | submodule | main | ask |
| `git checkout "$BRANCH"` | submodule | main | ask |
| `git reset --hard $OPTIONS HEAD` | submodule | main | ask |
| `git checkout $OPTIONS -- .` | submodule | main | ask |
| `git fetch && git reset --hard v2` | submodule | main | ask |
| `git fetch -u . file:main && git reset --hard` | submodule | main | ask |
| `git checkout other && git reset --hard HEAD~0` | submodule | main | nothing |
| `git reset --soft file && git reset --hard` | submodule | main | ask |
| `git reset file; git checkout -- .` | submodule | main | ask |
| `git checkout other && git clean -ffd` | submodule | main | ask |
| `git reset --hard --recurse-submodules` | submodule | subagent | deny |
| `git reset --hard file` | submodule | subagent | deny |
| `git checkout file` | submodule | subagent | deny |
| `git reset --hard` | recursing submodule | main | ask |
| `git checkout -- .` | recursing submodule | main | ask |
| `git checkout HEAD -- lib` | recursing submodule | main | ask |
| `git reset --hard file` | staged submodule | main | ask |
| `git checkout file -- .` | staged submodule | main | ask |
| `git checkout file -- lib` | staged submodule | main | ask |
| `git checkout file` | staged submodule | main | ask |
| `git reset --hard` | moved submodule | main | ask |
| `time cd sub && git reset --hard` | clean | main | ask |
| `time -p cd sub && git reset --hard` | clean | main | ask |
| `! cd sub && git reset --hard` | clean | main | ask |
| `noglob cd sub && git reset --hard` | clean | main | ask |
| `nocorrect cd sub && git reset --hard` | clean | main | ask |
| `git reset --hard` | submodule | main | nothing |
| `git checkout -- .` | submodule | main | nothing |
| `git clean -ffdx` | submodule | main | nothing |
| `git reset --hard HEAD~0` | submodule | main | nothing |
| `git reset --hard other` | submodule | main | nothing |
| `git checkout other -- .` | submodule | main | nothing |
| `git checkout other` | submodule | main | nothing |
| `git checkout -- "$FILE"` | submodule | main | nothing |
| `git pull; git clean -fd` | submodule | main | nothing |
| `git checkout -- a.txt` | recursing submodule | main | nothing |
| `git clean -ffdx` | recursing submodule | main | nothing |
| `git reset --hard --recurse-submodules` | empty submodule | main | nothing |
| `git reset --hard file` | empty submodule | main | nothing |
| `git checkout file` | empty submodule | main | nothing |
| `git reset --hard "$COMMIT"` | empty submodule | main | nothing |
| `git checkout file` | deep submodule | main | ask |
| `git reset --hard file` | deep submodule | main | ask |
| `git checkout file -- .` | deep submodule | main | ask |
| `git checkout other` | deep submodule | main | nothing |
| `git reset --hard other` | deep submodule | main | nothing |
| `cd missing/../subrepo; git checkout trunk` | nested repository | main | ask |
| `cd subrepo <missing; git checkout trunk` | nested repository | main | ask |
| `CDPATH=/tmp; cd subrepo; git checkout trunk` | nested repository | main | ask |
| `set -P; cd link/.. && git checkout main` | linked folder | main | ask |
| `cd missing/../subrepo; git checkout trunk` | nested repository | subagent | deny |
| `cd subrepo <missing; git checkout trunk` | nested repository | subagent | deny |
| `CDPATH=/tmp; cd subrepo; git checkout trunk` | nested repository | subagent | deny |
| `set -P; cd link/.. && git checkout main` | linked folder | subagent | deny |
| `git -C missing/../subrepo checkout trunk` | nested repository | main | ask |
| `git -C "$PWD/subrepo" checkout trunk` | nested repository | main | ask |
| `D=subrepo; git -C $D checkout trunk` | nested repository | main | ask |
| `git -C ~/subrepo checkout trunk` | nested repository | main | ask |
| `git -C sub{repo,} checkout trunk` | nested repository | main | ask |
| `git -C subrep* checkout trunk` | nested repository | main | ask |
| `git -C subrepo --git-dir=.git checkout trunk` | nested repository | main | ask |
| `eval 'cd subrepo'; git checkout main` | nested repository | main | ask |
| `bash -c 'for i in 1 2; do git checkout main; cd subrepo; done'` | nested repository | main | ask |
| `function f { cd subrepo; }; f; git checkout main` | nested repository | main | ask |
| `git -C link/.. checkout main` | linked folder | main | ask |
| `env -C subrepo sh -c 'git checkout main'` | nested repository | main | ask |
| `env -C subrepo sh -c 'git checkout main'` | nested repository | subagent | deny |
| `env --chdir=subrepo bash -c 'git checkout main'` | nested repository | main | ask |
| `sudo -D subrepo sh -c 'git checkout main'` | nested repository | main | ask |
| `sudo -nD subrepo sh -c 'git checkout main'` | nested repository | main | ask |
| `sudo -i sh -c 'git checkout main'` | nested repository | main | ask |
| `sudo --login git checkout main` | nested repository | main | ask |
| `sudo --chdir=subrepo git checkout main` | nested repository | main | ask |
| `env -C subrepo eval 'git checkout main'` | nested repository | main | ask |
| `env -C subrepo sh -c 'sh -c "git checkout main"'` | nested repository | main | ask |
| `env -C subrepo sh -c 'echo $(git checkout main)'` | nested repository | main | ask |
| `find . -execdir sh -c 'git checkout main' \;` | nested repository | main | ask |
| `git -C subrepo rebase trunk -x 'git checkout main'` | nested repository | main | ask |
| `git -C subrepo bisect run sh -c 'git checkout main'` | nested repository | main | ask |
| `cd subrepo && sh -c 'git checkout main'` | nested repository | main | ask |
| `git --no-literal-pathspecs reset --hard` | clean | main | ask |
| `git --no-replace-objects reset --hard` | clean | main | ask |
| `git --exec-path=/tmp reset --hard` | clean | main | ask |
| `git --namespace=x reset --hard` | clean | main | ask |
| `git --namespace x reset --hard` | clean | main | ask |
| `git --attr-source=HEAD reset --hard` | clean | main | ask |
| `git --bare reset --hard` | clean | main | ask |
| `git --no-such-option reset --hard` | clean | main | ask |
| `git --no-such-option value reset --hard` | clean | main | ask |
| `git --no-replace-objects checkout -- .` | clean | main | ask |
| `git --no-replace-objects checkout main` | clean | main | ask |
| `git --no-such-option value reset --hard` | clean | subagent | deny |
| `git --glob-pathspecs checkout -- '**/a.txt'` | unstaged | main | ask |
| `git --noglob-pathspecs checkout -- . ':!*.txt'` | unstaged | main | ask |
| `git --literal-pathspecs checkout -- :b.txt` | magic name | main | ask |
| `git add "$FLAGS" x.log && git reset --hard` | ignored | main | ask |
| `git add -$F x.log && git reset --hard` | ignored | main | ask |
| `echo -f x.log \| xargs git add; git reset --hard` | ignored | main | ask |
| `git add "$FLAGS" x.log && git reset --hard` | ignored | subagent | deny |
| `git -C subrepo -C deep checkout trunk` | linked folder | main | nothing |
| `git -C 'subrepo' checkout trunk` | nested repository | main | nothing |
| `sudo -n sh -c 'git checkout main'` | nested repository | main | nothing |
| `env -i sh -c 'git checkout main'` | nested repository | main | nothing |
| `X=$(cd subrepo && pwd); git checkout main` | nested repository | main | nothing |
| `sudo git -C subrepo checkout trunk` | nested repository | main | nothing |
| `git --no-pager reset --hard` | clean | main | nothing |
| `git -P -p --paginate reset --hard` | clean | main | nothing |
| `git --no-optional-locks --no-lazy-fetch --no-advice reset --hard` | clean | main | nothing |
| `git --help clean -fd` | clean | main | nothing |
| `git -c advice.detachedHead=false checkout main` | clean | main | nothing |
| `git checkout -- '**/a.txt'` | unstaged | main | nothing |
| `git checkout -- . ':!*.txt'` | unstaged | main | nothing |
| `git checkout -- :b.txt` | magic name | main | nothing |
| `git add -- "$FLAGS" && git reset --hard` | ignored | main | nothing |
| `env git -C subrepo bisect run git checkout main` | nested repository | main | ask |
| `command git -C subrepo bisect run git checkout main` | nested repository | main | ask |
| `sudo git -C subrepo bisect run git checkout main` | nested repository | main | ask |
| `nohup git -C subrepo bisect run git checkout main` | nested repository | main | ask |
| `timeout 5 git -C subrepo bisect run git checkout main` | nested repository | main | ask |
| `env git -C subrepo bisect run sh -c 'git checkout main'` | nested repository | main | ask |
| `command git -C subrepo bisect run sh -c 'git checkout main'` | nested repository | main | ask |
| `env git -C subrepo bisect run git checkout main` | nested repository | subagent | deny |
| `command git submodule foreach 'git reset --hard'` | unstaged | main | ask |
| `env -u git sh -c 'git reset --hard'` | unstaged | main | ask |
| `sudo -u git bash -c 'git reset --hard'` | unstaged | main | ask |
| `env git bisect run git checkout main` | nested repository | main | nothing |
| `env git commit -m 'git reset --hard'` | unstaged | main | nothing |
| `git reset --hard file` | magic submodule | main | ask |
| `git checkout file -- .` | magic submodule | main | ask |
| `git checkout file` | magic submodule | main | ask |
| `git reset --hard file` | magic submodule | subagent | deny |
| `git reset --hard other` | magic submodule | main | nothing |
| `git add * && git reset --hard` | ignored | main | ask |
| `git add ?f && git reset --hard` | ignored | main | ask |
| `git add [-]f && git reset --hard` | ignored | main | ask |
| `git add * && git reset --hard` | ignored | subagent | deny |
| `git add '*' && git reset --hard` | ignored | main | nothing |
| `git add -- * && git reset --hard` | ignored | main | nothing |
| `git checkout --ignore-skip-worktree-bits -- a.txt` | skipped file | main | ask |
| `git checkout --ignore-skip -- .` | skipped file | main | ask |
| `git checkout --ignore-skip-worktree-bits -- a.txt` | skipped file | subagent | deny |
| `git checkout -- a.txt` | skipped file | main | nothing |
| `git checkout -- --ignore-skip-worktree-bits` | clean | main | nothing |
| `(cd subrepo && git status); git checkout main` | nested repository | main | nothing |
| `(cd subrepo && git checkout main)` | nested repository | main | ask |
| `(cd subrepo && git checkout main)` | nested repository | subagent | deny |
| `cd subrepo; (ls); git checkout main` | nested repository | main | ask |
| `(for i in 1 2; do git checkout main; cd subrepo; done)` | nested repository | main | ask |
| `(cd subrepo; case a in a) git checkout main;; esac)` | nested repository | main | ask |
| `(cd subrepo; case a in b) ;; a) git checkout main;; esac)` | nested repository | main | ask |
| `f() { git checkout main; }; (cd subrepo && f)` | nested repository | main | ask |
| `(X=$(cd subrepo && pwd); git checkout main)` | nested repository | main | nothing |
| `git reset --hard latin` | name not in UTF-8 | main | ask |
| `git reset --hard other` | name not in UTF-8 | main | nothing |
| `git reset --hard logs` | ignored in the way | main | ask |
| `git checkout logs -- .` | ignored in the way | main | ask |
| `git restore` | unstaged | main | nothing |
| `git restore --staged a.txt` | staged | main | nothing |
| `git restore --staged "$FILE"` | staged | main | nothing |
| `git restore -S .` | unstaged | main | nothing |
| `git restore --staged $OPTIONS a.txt` | staged | main | ask |
| `git restore $OPTIONS a.txt` | staged | main | ask |
| `git restore $OPTIONS a.txt` | clean | main | nothing |
| `git restore $OPTIONS a.txt` | clean | subagent | deny |
| `git restore --stag --work a.txt` | staged | main | ask |
| `git restore -p` | unstaged | main | ask |
| `git restore --patch a.txt` | unstaged | main | ask |
| `echo a.txt \| git restore --pathspec-from-file=-` | unstaged | main | ask |
| `echo a.txt \| git restore --pathspec-from-file -` | unstaged | main | ask |
| `git restore --theirs a.txt` | conflict | main | ask |
| `git restore --merge a.txt` | conflict | main | ask |
| `git restore -q --progress --no-overlay a.txt` | unstaged | main | ask |
| `git restore --ignore-skip-worktree-bits .` | skipped file | main | ask |
| `git restore --ignore-skip-worktree-bits .` | skipped file | subagent | deny |
| `git restore .` | skipped file | main | nothing |
| `git restore .` | submodule | main | nothing |
| `git restore .` | recursing submodule | main | ask |
| `git restore .` | stash | main | nothing |
| `git restore --recurse-submodules .` | submodule | main | ask |
| `git restore --recurse-submodules .` | clean | main | nothing |
| `git restore -s file .` | submodule | main | ask |
| `git restore -s file .` | staged submodule | main | ask |
| `git restore -s file .` | empty submodule | main | nothing |
| `git restore -s file lib` | submodule | main | ask |
| `git restore -s file lib` | submodule | subagent | deny |
| `git restore -s other .` | submodule | main | nothing |
| `git restore -s "$COMMIT" .` | submodule | main | ask |
| `git restore -s "$COMMIT" .` | untracked | main | ask |
| `git restore --source=HEAD~0 .` | unstaged | main | ask |
| `git restore --source=HEAD~0 .` | unrelated untracked | main | nothing |
| `git restore -s main...other a.txt` | unstaged | main | ask |
| `git fetch && git restore -s origin/main .` | clone with notes | main | ask |
| `git fetch && git restore -s origin/main .` | clone | main | nothing |
| `git add . && git restore .` | unstaged | main | ask |
| `git stash; git restore a.txt b.txt` | unstaged | main | ask |
| `git diff > a.patch && git restore .` | unstaged | main | ask |
| `git diff > a.patch && git restore .` | clean | main | nothing |
| `git ls-files -m \| xargs git restore` | clean | main | ask |
| `git ls-files -m \| xargs git restore` | clean | subagent | deny |
| `find . -name a.txt -exec git restore {} \;` | clean | main | ask |
| `sh -c 'git restore .'` | clean | main | ask |
| `sudo git restore .` | clean | main | ask |
| `echo "git restore ." \| sh` | clean | main | ask |
| `$GIT restore .` | clean | main | ask |
| `$GIT restore .` | clean | subagent | deny |
| `$TOOL restore backup` | unstaged | main | nothing |
| `"$DOTNET" restore` | unstaged | main | nothing |
| `dotnet restore && git status` | unstaged | main | nothing |
| `echo "git restore ."` | unstaged | main | nothing |
| `git commit -m "restore the a.txt that git switch -f lost"` | unstaged | main | nothing |
| `git -c color.ui=always restore .` | clean | main | nothing |
| `git -c color.ui=always restore .` | unstaged | main | ask |
| `git checkout -f other --` | untracked | main | ask |
| `git checkout -f other --` | clean | main | nothing |
| `git checkout -qf other` | untracked | main | ask |
| `git checkout --detach -f` | unstaged | main | ask |
| `git checkout --detach -f` | clean | main | nothing |
| `git checkout -f --orphan topic` | unstaged | main | ask |
| `git checkout -f -` | unstaged | main | ask |
| `git checkout -f no-such-branch` | unstaged | main | ask |
| `git checkout -f no-such-branch` | clean | main | ask |
| `git checkout -f "$BRANCH"` | clean | main | nothing |
| `git checkout -f "$BRANCH"` | unstaged | main | ask |
| `git checkout -f "$BRANCH"` | untracked | main | ask |
| `git checkout "$FLAG" other` | untracked | main | ask |
| `git checkout -f other` | untracked in a clone | main | ask |
| `git checkout -f HEAD~0` | unstaged | main | ask |
| `git checkout -f HEAD~0` | unrelated untracked | main | nothing |
| `git checkout -f file` | submodule | main | ask |
| `git checkout -f file` | submodule in a clone | main | ask |
| `git checkout -f file` | empty submodule | main | nothing |
| `git checkout -f` | submodule | main | nothing |
| `git checkout -f` | recursing submodule | main | ask |
| `git checkout -f` | no longer tracked | main | ask |
| `git checkout -f && git clean -fd` | untracked | main | ask |
| `git checkout -f && git clean -fd` | clean | main | nothing |
| `git fetch && git checkout -f origin/main` | clone with notes | main | ask |
| `git fetch && git checkout -f origin/main` | clone | main | nothing |
| `git fetch && git checkout -f origin/main` | unstaged | main | ask |
| `git add . && git checkout -f` | unrelated untracked | main | ask |
| `git add . && git checkout -f` | clean | main | nothing |
| `git add . && git checkout -f main` | unrelated untracked | main | ask |
| `bash -c 'git checkout -f'` | clean | main | ask |
| `$GIT checkout -f main` | clean | main | ask |
| `git checkout -f topic -- a.txt` | clean | main | ask |
| `git switch -f -c topic` | unstaged | main | nothing |
| `git switch -f -c topic` | staged | main | nothing |
| `git switch -f -c topic HEAD` | unstaged | main | ask |
| `git switch -f -c topic HEAD` | clean | main | nothing |
| `git switch -fC topic other` | unstaged | main | ask |
| `git switch -fC topic other` | untracked | main | ask |
| `git switch -f --detach` | unstaged | main | nothing |
| `git switch -f --detach other` | unstaged | main | ask |
| `git switch -f --detach other` | untracked | main | ask |
| `git switch -f --orphan topic` | unstaged | main | ask |
| `git switch -f --orphan topic` | staged | main | ask |
| `git switch --discard-changes --orphan topic` | unstaged | main | ask |
| `git switch -f` | unstaged | main | nothing |
| `git switch -f -` | unstaged | main | ask |
| `git switch -f other` | untracked in a clone | main | ask |
| `git switch -f file` | submodule | main | ask |
| `git switch -f file` | submodule in a clone | main | ask |
| `git switch --discard-changes file` | submodule | main | ask |
| `git switch --recurse-submodules -f other` | submodule | main | ask |
| `git switch --discard main` | unstaged | main | ask |
| `git switch -f "$BRANCH"` | unstaged | main | ask |
| `git switch -f "$BRANCH"` | untracked | main | ask |
| `git switch -f "$BRANCH"` | clean | main | nothing |
| `git switch --discard-changes "$BRANCH"` | unstaged | main | ask |
| `git switch --discard-changes "$BRANCH"` | untracked | main | nothing |
| `git switch $OPTIONS main` | unstaged | main | ask |
| `git switch $OPTIONS main` | clean | main | nothing |
| `git switch $OPTIONS main` | clean | subagent | deny |
| `git switch "$BRANCH"` | unstaged | main | nothing |
| `git switch "$BRANCH"` | unstaged | subagent | nothing |
| `git switch -f no-such-branch` | clean | main | ask |
| `git fetch && git switch -f topic` | clone with notes | main | ask |
| `git fetch && git switch -f topic` | clone | main | nothing |
| `git add . && git switch -f main` | unrelated untracked | main | ask |
| `git add . && git switch --discard-changes main` | unrelated untracked | main | ask |
| `bash -c 'git switch -f main'` | clean | main | ask |
| `echo "git switch -f main" \| sh` | clean | main | ask |
| `echo "git switch main" \| sh` | unstaged | main | nothing |
| `$GIT switch -f main` | clean | main | ask |
| `$GIT switch -f main` | clean | subagent | deny |
| `"$NIXOS" switch` | unstaged | main | nothing |
| `git branch \| grep x \| xargs git switch` | unstaged | main | nothing |
| `git -c color.ui=never switch -f main` | clean | main | nothing |
| `git -c color.ui=never switch -f main` | unstaged | main | ask |
| `git reset --merge HEAD~0` | staged | main | ask |
| `git reset --merge HEAD~0` | clean | main | nothing |
| `git reset --me` | staged | main | ask |
| `git reset --hard --merge` | clean | main | nothing |
| `git reset --hard --merge` | unstaged | main | nothing |
| `git reset --merge --hard` | unstaged | main | ask |
| `git reset --merge --soft` | staged | main | nothing |
| `git reset --merge "$COMMIT"` | staged | main | ask |
| `git reset --merge "$COMMIT"` | untracked | main | nothing |
| `git reset --merge no-such-commit` | clean | main | ask |
| `git reset --merge file` | submodule | main | ask |
| `git add a.txt && git reset --merge` | unstaged | main | ask |
| `git add a.txt && git reset --merge` | clean | main | nothing |
| `git add . && git reset --merge` | unrelated untracked | main | ask |
| `git fetch && git reset --merge origin/main` | staged | main | ask |
| `git fetch && git reset --merge origin/main` | clone | main | nothing |
| `git fetch && git reset --merge origin/main` | clone with notes | main | nothing |
| `bash -c 'git reset --merge'` | clean | main | ask |
| `echo "git reset --merge" \| sh` | clean | main | ask |
| `$GIT reset --merge` | clean | main | ask |
| `git reset --keep` | unstaged | main | nothing |
| `git reset --keep` | staged | main | nothing |
| `git merge --abort` | unstaged | main | nothing |
| `git switch folder` | submodule | main | nothing |
| `git switch file` | submodule in a clone | main | ask |
| `git switch file` | staged submodule | main | ask |
| `git switch file` | deep submodule | main | ask |
| `git switch file` | empty submodule | main | nothing |
| `git switch other` | submodule | main | nothing |
| `git switch other` | submodule | subagent | nothing |
| `git switch -c topic file` | submodule | main | ask |
| `git switch -C topic file` | submodule | main | ask |
| `git switch -c topic` | submodule | main | nothing |
| `git switch --detach file` | submodule | main | ask |
| `git switch -q file` | submodule | main | ask |
| `git switch "$BRANCH"` | submodule | main | nothing |
| `git fetch && git switch topic` | submodule | main | nothing |
| `git fetch && git switch topic` | clone | main | nothing |
| `git checkout file` | submodule in a clone | main | ask |
| `git checkout file --` | submodule | main | ask |
| `git checkout -b topic file` | submodule | main | ask |
| `git checkout -b topic file` | clean | main | nothing |
| `git checkout -B topic file` | submodule | main | ask |
| `git checkout --orphan topic file` | submodule | main | ask |
| `git checkout --detach file` | submodule | main | ask |
| `git checkout --detach other` | unstaged | main | nothing |
| `git checkout -b topic other` | unstaged | main | nothing |
| `git checkout -b topic other` | submodule | main | nothing |
| `git checkout topic` | submodule | main | nothing |
| `sudo git switch main` | unstaged | main | nothing |
| `cd sub && git switch main` | unstaged | main | nothing |
| `cd ./sub && git switch main` | unstaged | main | nothing |
| `cd ./sub && git reset --hard` | clean | main | nothing |
| `cd ./sub && git reset --hard` | unstaged | main | ask |
| `cd ./sub && git reset --hard` | clean | subagent | deny |
| `cd ./sub && git reset --hard` | outside | main | ask |
| `cd ./sub && git clean -fd` | clean | main | nothing |
| `cd ./sub && git clean -fd` | untracked | main | nothing |
| `cd ../ && git clean -fd` | untracked, in sub | main | ask |
| `cd ../sub && git clean -fd` | untracked, in sub | main | nothing |
| `cd './sub' && git clean -fd` | clean | main | nothing |
| `cd ./sub && git status && git restore .` | clean | main | nothing |
| `cd ./sub && git status && git restore .` | unstaged | main | nothing |
| `cd ./sub && git restore ..` | unstaged | main | ask |
| `cd ./sub && git -C .. restore .` | unstaged | main | ask |
| `cd ./sub && git -C .. restore .` | clean | main | nothing |
| `cd ./subrepo && git checkout main` | nested repository | main | ask |
| `cd ./subrepo && git checkout main` | nested repository | subagent | deny |
| `cd ./subrepo && git checkout trunk` | nested repository | main | nothing |
| `cd ./subrepo && git checkout trunk` | nested repository | subagent | nothing |
| `cd ./subrepo && git switch trunk` | nested repository | main | nothing |
| `cd ./missing && git reset --hard` | clean | main | ask |
| `cd / && git reset --hard` | clean | main | ask |
| `cd ./sub/../sub && git reset --hard` | clean | main | nothing |
| `cd ./link/.. && git checkout main` | linked folder | main | ask |
| `cd ./link/.. && git checkout main` | linked folder | subagent | deny |
| `cd ./link && git checkout trunk` | linked folder | main | nothing |
| `cd ./sub; git reset --hard` | clean | main | ask |
| `cd ./sub \|\| git reset --hard` | clean | main | ask |
| `cd ./sub & git reset --hard` | clean | main | ask |
| `cd ./sub && true & git reset --hard` | clean | main | ask |
| `cd ./sub \| cat && git reset --hard` | clean | main | ask |
| `cd ./sub && cd .. && git reset --hard` | clean | main | ask |
| `cd -P ./sub && git reset --hard` | clean | main | ask |
| `cd ./sub ./other && git reset --hard` | clean | main | ask |
| `cd "$PWD/sub" && git reset --hard` | clean | main | ask |
| `cd ~/sub && git reset --hard` | clean | main | ask |
| `cd ./su* && git reset --hard` | clean | main | ask |
| `cd ./s{ub,} && git reset --hard` | clean | main | ask |
| `cd -- ./sub && git reset --hard` | clean | main | ask |
| `cd ./sub < a.txt && git reset --hard` | clean | main | ask |
| `cd ./sub > a.txt && git reset --hard` | clean | main | ask |
| `true && cd ./sub && git reset --hard` | clean | main | ask |
| `X=1; cd ./sub && git reset --hard` | clean | main | ask |
| `CDPATH=. cd ./sub && git reset --hard` | clean | main | ask |
| `pushd ./sub && git reset --hard` | clean | main | ask |
| `(cd ./sub && git reset --hard)` | clean | main | ask |
| `if cd ./sub && true; then git reset --hard; fi` | clean | main | ask |
| `cd ./sub && f() { cd ..; } && f && git reset --hard` | clean | main | ask |
| `cd ./sub && bash -c 'git reset --hard'` | clean | main | ask |
| `git -C sub clean -fd` | unrelated untracked | main | nothing |
| `git -C sub clean -fd` | clean | subagent | deny |
| `git -C ./sub reset --hard` | clean | main | nothing |
| `git -C ./sub reset --hard` | unstaged | main | ask |
| `git -C .. clean -fd` | untracked, in sub | main | ask |
| `git -C sub -C .. clean -fd` | untracked | main | ask |
| `git -C sub -C .. clean -fd` | clean | main | nothing |
| `git -C missing reset --hard` | clean | main | ask |
| `git -C "$D" reset --hard` | clean | main | ask |
| `git -C ~/sub reset --hard` | clean | main | ask |
| `git -C subrepo reset --hard` | nested repository | main | ask |
| `git -C sub --git-dir=.git reset --hard` | clean | main | ask |
| `git -C subrepo switch trunk` | nested repository | main | nothing |
| `git -c color.ui=always clean -fd` | clean | main | nothing |
| `git -c color.ui=always clean -fd` | untracked | main | ask |
| `git -c core.pager=cat -c advice.detachedHead=false reset --hard` | clean | main | nothing |
| `git -c core.pager=cat -c advice.detachedHead=false reset --hard` | unstaged | main | ask |
| `git -c user.name=x -c user.email=y reset --hard` | clean | main | nothing |
| `git -c pager.diff=false checkout -- .` | clean | main | nothing |
| `git -c COLOR.UI=always clean -fd` | clean | main | nothing |
| `git -c color.ui=always -c core.excludesFile=/dev/null clean -fd` | excluded by a setting | main | ask |
| `git -c "$SETTING" clean -fd` | clean | main | ask |
| `git config user.name Test && git clean -fd` | clean | main | nothing |
| `git config user.name Test && git clean -fd` | untracked | main | ask |
| `git config --global color.ui auto; git reset --hard` | clean | main | nothing |
| `git config alias.x 'reset --hard'; git clean -fd` | clean | main | ask |
| `git clean -f -e new.txt --no-exclude` | clean | main | nothing |
| `"$(git --exec-path)"/git-restore .` | unstaged | main | ask |
| `"$(git --exec-path)"/git-switch -f main` | unstaged | main | ask |
| `git -c color.ui=$X clean -fd` | clean | main | ask |
| `"$TOOL" switch main` | unstaged | main | nothing |
| `git reset --merge --patch --no-patch` | staged | main | ask |
| `git restore -sother .` | untracked | main | ask |
| `git switch -fCtopic other` | untracked | main | ask |
| `git checkout -b topic "$BASE"` | unstaged | main | nothing |
| `git checkout -B topic "$BASE"` | unstaged | main | nothing |
| `git checkout --orphan topic "$BASE"` | unstaged | main | nothing |
| `git switch -f -` | clean | main | nothing |
| `git checkout -f -` | clean | main | nothing |
| `git reset --merge` | deleted | main | nothing |
| `git restore .` | deleted | main | ask |
| `git restore --source="$COMMIT" a.txt` | untracked | main | nothing |
| `git restore --source="$COMMIT" a.txt` | staged | main | nothing |
| `cd ./sub/../ && cd ./sub && git reset --hard` | clean | main | ask |
| `bash -c 'cd ./subrepo && ls' && git checkout main` | nested repository | main | nothing |
| `X=$(cd ./subrepo && pwd) && git checkout main` | nested repository | main | nothing |
| `"$TOOL" switch main` | outside | main | nothing |
| `"$TOOL" restore ./backup` | unstaged | main | ask |
| `/usr/libexec/git-core/git-restore .` | unstaged | main | ask |
| `/usr/libexec/git-core/git-switch -f main` | unstaged | main | ask |
| `git reset --merge other && git reset --hard HEAD~0` | unrelated untracked | main | nothing |
| `git reset --merge main~1 && git clean -ffd` | submodule | main | ask |
| `git restore -SW -s main~1 . && git clean -ffd` | submodule | main | ask |
| `git restore b.txt && git clean -fd` | unstaged | main | nothing |
| `git restore . && git clean -fd` | untracked | main | ask |
| `git restore . && git clean -fd` | clean | main | nothing |
| `git merge other && git reset --hard HEAD~0` | unrelated untracked | main | ask |
| `{⏎cd ./sub && ls⏎} 2>&1 \| tail -5⏎git clean -fd` | untracked | main | ask |
| `{⏎cd ./sub && ls⏎} 2>&1 \| tail -5⏎git clean -fd` | untracked | subagent | deny |
| `if⏎cd ./sub && true⏎then :⏎fi \| cat⏎git clean -fd` | untracked | main | ask |
| `while⏎cd ./sub && false⏎do :⏎done \| cat⏎git clean -fd` | untracked | main | ask |
| `{ ls⏎cd ./sub && ls⏎} \| cat⏎git clean -fd` | untracked | main | ask |
| `!⏎cd ./sub && git reset --hard` | clean | main | ask |
| `# In the folder -> sub⏎⏎cd ./sub && git clean -fd` | untracked | main | nothing |
| `# In the folder⏎cd ./sub && git reset --hard` | unstaged | main | ask |
| `cd ./sub && git status \| cat⏎git clean -fd` | untracked | main | nothing |
| `cd .. && git clean -fd` | untracked, in sub | main | ask |
| `cd .. && git restore b.txt` | unstaged, in sub | main | nothing |
| `cd sub && git switch main` | unstaged | subagent | nothing |
| `cd sub; git switch main` | clean | main | nothing |
| `(cd sub && git switch main)` | clean | main | nothing |
| `cd "$D" && git switch main` | clean | subagent | nothing |
| `git worktree add ../w other && cd ../w && git switch other` | clean | main | nothing |
| `GIT_DIR=.git git switch main` | clean | main | nothing |
| `cd sub && git switch -c topic other` | clean | main | nothing |
| `cd sub && git checkout -b topic other` | clean | main | nothing |
| `cd sub && git checkout main --` | clean | main | nothing |
| `cd sub && git switch -f main` | clean | main | ask |
| `cd sub && git switch -f main` | clean | subagent | deny |
| `cd sub && git switch $OPTIONS main` | clean | main | ask |
| `git switch other` | outside | subagent | nothing |
| `git checkout other` | outside | main | ask |
| `git switch "$BRANCH"` | submodule | subagent | nothing |
| `git switch -c topic "$BASE"` | submodule | main | nothing |
| `git fetch && git switch -c topic origin/main` | submodule | main | nothing |
| `git fetch && git switch -c topic origin/main` | submodule in a clone | main | nothing |
| `git fetch && git switch -c topic origin/file` | submodule in a clone | main | ask |
| `git fetch && git checkout topic` | submodule | main | nothing |
| `git fetch && git checkout origin/file` | submodule in a clone | main | ask |
| `git switch other && git switch -` | submodule | main | nothing |
| `git switch other && git switch file` | submodule | main | ask |
| `git switch -f no-such-branch` | submodule | main | ask |
| `git switch file` | tagged submodule | main | ask |
| `git merge other \|\| git reset --merge` | unstaged | main | nothing |
| `git merge other \|\| git reset --merge` | staged | main | ask |
| `git cherry-pick other \|\| git reset --merge` | unstaged | main | nothing |
| `git merge other \|\| git reset --hard` | unstaged | main | ask |
| `git reset --merge` | staged and deleted | main | ask |
| `cdk deploy && cd ./sub && ls⏎git clean -fd` | untracked | main | ask |
| `git branch -D topic` | branches | main | ask |
| `git branch -D merged` | branches | main | nothing |
| `git branch -D merged` | branches | subagent | deny |
| `git branch -D twin` | branches | main | nothing |
| `git branch -D twin twin-too` | branches | main | ask |
| `git branch -D twin && git branch -D twin-too` | branches | main | ask |
| `git branch -D tagged` | branches | main | nothing |
| `git branch -D shared` | branches | main | nothing |
| `git branch -D nope` | branches | main | nothing |
| `git branch -D "$BRANCH"` | branches | main | ask |
| `git branch -D -- topic` | branches | main | ask |
| `git branch -d topic` | branches | main | nothing |
| `git branch -d -f topic` | branches | main | ask |
| `git branch -df topic` | branches | main | ask |
| `git branch --delete --force topic` | branches | main | ask |
| `git branch -r -D origin/shared` | branches | main | nothing |
| `git tag -d v1` | branches | main | nothing |
| `git tag -d v1 && git branch -D tagged` | branches | main | ask |
| `git fetch --prune && git branch -D shared` | branches | main | ask |
| `git checkout main && git pull && git branch -D topic` | branches | main | ask |
| `git checkout main && git pull && git branch -D merged` | branches | main | nothing |
| `git merge topic && git branch -D topic` | branches | main | nothing |
| `git merge topic; git branch -D topic` | branches | main | ask |
| `git merge --squash topic && git commit -m squashed && git branch -D topic` | branches | main | ask |
| `git push -u origin topic && git branch -D topic` | branches | main | nothing |
| `git push -u origin topic; git branch -D topic` | branches | main | ask |
| `git tag keep topic && git branch -D topic` | branches | main | nothing |
| `git checkout topic && git checkout main && git branch -D -` | branches | main | nothing |
| `git checkout topic && git checkout main && git branch -D @{-1}` | branches | main | ask |
| `git branch --merged \| xargs git branch -D` | branches | main | ask |
| `git branch --merged \| xargs git branch -D` | branches | subagent | deny |
| `git branch -f topic main` | branches | main | ask |
| `git branch -f topic main` | branches | subagent | deny |
| `git branch --force topic` | branches | main | ask |
| `git branch -f merged topic` | branches | main | nothing |
| `git branch -f merged topic` | branches | subagent | nothing |
| `git branch -f new` | branches | main | nothing |
| `git branch topic main` | branches | main | nothing |
| `git branch -M topic` | branches | main | ask |
| `git branch -M topic` | branches | subagent | deny |
| `git branch -M merged topic` | branches | main | ask |
| `git branch -M trunk` | branches | main | nothing |
| `git branch -M trunk` | branches | subagent | nothing |
| `git branch -m topic` | branches | main | nothing |
| `git branch -m topic renamed && git branch -D renamed` | branches | main | ask |
| `git branch -C topic` | branches | main | ask |
| `git branch -C topic` | branches | subagent | deny |
| `git branch -C new` | branches | main | nothing |
| `git branch -C new` | branches | subagent | nothing |
| `git switch -C topic` | branches | main | ask |
| `git switch -C topic` | branches | subagent | deny |
| `git switch --force-create topic` | branches | main | ask |
| `git switch -C merged` | branches | main | nothing |
| `git switch -C merged` | branches | subagent | nothing |
| `git switch -C topic topic` | branches | main | nothing |
| `git switch -c topic` | branches | main | nothing |
| `git checkout -B topic origin/main` | branches | main | ask |
| `git checkout -B topic origin/main` | branches | subagent | deny |
| `git checkout -Btopic` | branches | main | ask |
| `git checkout -B new origin/main` | branches | main | nothing |
| `git checkout -B new origin/main` | branches | subagent | nothing |
| `git worktree add -B topic ../elsewhere main` | branches | main | ask |
| `git worktree add -B topic ../elsewhere main` | branches | subagent | deny |
| `git worktree add -B new ../elsewhere main` | branches | main | nothing |
| `git worktree add -B new ../elsewhere main` | branches | subagent | nothing |
| `git worktree add -b topic ../elsewhere main` | branches | main | nothing |
| `git checkout topic && git reset --hard origin/main` | branches | main | ask |
| `git checkout topic; git reset --hard origin/main` | branches | main | ask |
| `git checkout merged && git reset --hard origin/main` | branches | main | nothing |
| `git branch backup topic && git checkout topic && git reset --hard origin/main` | branches | main | nothing |
| `git checkout topic && git commit --amend --no-edit` | branches | main | nothing |
| `git checkout shared && git commit --amend --no-edit` | branches | main | ask |
| `sudo git branch -D merged` | branches | main | ask |
| `bash -c 'git branch -D merged'` | branches | main | ask |
| `echo "git branch -D topic"` | branches | main | nothing |
| `git commit -m "git branch -D topic"` | branches | main | nothing |
| `git branch -h` | branches | main | nothing |
| `git branch -D nope` | clean | main | nothing |
| `git branch -f new` | clean | main | nothing |
| `git branch -M new` | clean | main | nothing |
| `git switch -C new` | clean | main | nothing |
| `git checkout -B new` | clean | main | nothing |
| `git reset --keep` | clean | main | nothing |
| `git reset --keep other` | clean | main | nothing |
| `git stash drop` | clean | main | nothing |
| `git stash drop` | clean | subagent | deny |
| `git stash clear` | clean | main | nothing |
| `git stash clear` | clean | subagent | deny |
| `git worktree remove gone` | clean | main | nothing |
| `git commit --amend` | clean | main | nothing |
| `git rebase other` | clean | main | nothing |
| `git push --force-with-lease` | clean | main | nothing |
| `git push --force` | clean | main | ask |
| `git push --force` | clean | subagent | deny |
| `git push --delete origin main` | clean | main | ask |
| `git push --delete origin main` | clean | subagent | deny |
| `git filter-branch --tree-filter 'rm -f secret' HEAD` | clean | main | ask |
| `git filter-branch --tree-filter 'rm -f secret' HEAD` | clean | subagent | deny |
| `git filter-repo --path secret --invert-paths` | clean | main | ask |
| `git filter-repo --path secret --invert-paths` | clean | subagent | deny |
| `git filter-repo --analyze` | clean | main | nothing |
| `git reflog expire --expire=now --all` | clean | main | ask |
| `git reflog expire --expire=now --all` | clean | subagent | deny |
| `git reflog expire --dry-run --all` | clean | main | nothing |
| `git reflog delete HEAD@{0}` | clean | main | ask |
| `git reflog delete HEAD@{0}` | clean | subagent | deny |
| `git reflog drop --all` | clean | main | ask |
| `git reflog drop --all` | clean | subagent | deny |
| `git reflog` | clean | main | nothing |
| `git gc --prune=now` | clean | main | ask |
| `git gc --prune=now` | clean | subagent | deny |
| `git gc --prune=all` | clean | main | ask |
| `git gc --prune=2.weeks.ago` | clean | main | nothing |
| `git gc --no-prune` | clean | main | nothing |
| `git gc` | clean | main | nothing |
| `git -c gc.pruneExpire=now gc` | clean | main | ask |
| `git config gc.pruneExpire now && git gc` | clean | main | ask |
| `git prune` | clean | main | ask |
| `git prune` | clean | subagent | deny |
| `git prune -n` | clean | main | nothing |
| `git worktree prune` | clean | main | nothing |
| `git remote prune origin` | clean | main | nothing |
| `git rm -f a.txt` | clean | main | nothing |
| `git branch -D topic` | outside | main | ask |
| `git branch -f topic` | outside | main | ask |
| `git branch -M topic` | outside | main | ask |
| `git branch -C topic` | outside | main | ask |
| `git switch -C topic` | outside | main | ask |
| `git checkout -B topic` | outside | main | ask |
| `git worktree add -B topic ../elsewhere` | outside | main | ask |
| `git reset --keep HEAD~1` | outside | main | ask |
| `git stash drop` | outside | main | ask |
| `git stash clear` | outside | main | ask |
| `git worktree remove elsewhere` | outside | main | ask |
| `git push --force` | outside | main | ask |
| `git push --delete origin topic` | outside | main | ask |
| `git push --mirror` | outside | main | ask |
| `git push --prune origin` | outside | main | ask |
| `git push origin +topic` | outside | main | ask |
| `git push origin :topic` | outside | main | ask |
| `git push --force-with-lease` | outside | main | ask |
| `git commit --amend` | outside | main | ask |
| `git commit --amend` | outside | subagent | deny |
| `git rebase main` | outside | main | ask |
| `git filter-branch HEAD` | outside | main | ask |
| `git filter-repo --path a.txt` | outside | main | ask |
| `git reflog expire --all` | outside | main | ask |
| `git reflog delete HEAD@{0}` | outside | main | ask |
| `git reflog drop --all` | outside | main | ask |
| `git gc --prune=now` | outside | main | ask |
| `git prune` | outside | main | ask |
| `git rm -f a.txt` | outside | main | ask |
| `git init && git add -A && git commit -m init && git branch -M main` | outside | subagent | nothing |
| `git init && git add -A && git commit -m init && git checkout -B main` | outside | subagent | nothing |
| `git init && git add -A && git commit -m init && git switch -C main` | outside | subagent | nothing |
| `git init && git add -A && git commit -m init && git commit --amend -m again` | outside | subagent | nothing |
| `git init -q -b trunk .⏎git add -A⏎git commit -m init⏎git branch -M trunk main` | outside | subagent | nothing |
| `git init && git add -A && git commit -m init && git remote add origin ../elsewhere && git branch -M main` | outside | main | nothing |
| `git init && git add -A && git commit -m init && git remote add -f origin ../elsewhere && git branch -M main` | outside | main | ask |
| `git init && git add -A && git commit -m init && git commit --allow-empty -m more && git checkout -B main HEAD~1` | outside | main | ask |
| `git init && git add -A && git commit -m init && git checkout -B main "$BASE"` | outside | main | ask |
| `git init && git add -A && git commit -m init && git reset --hard` | outside | main | ask |
| `git init && git add -A && git commit -m init && git push --force` | outside | main | ask |
| `git init sub && git commit --amend` | outside | main | ask |
| `git init --bare && git commit --amend` | outside | main | ask |
| `git -C sub init && git commit --amend` | outside | main | ask |
| `git commit -m init && git branch -M main` | outside | main | ask |
| `git init && git add -A && git commit -m init && git branch -M main` | broken | main | ask |
| `git init && git commit --amend --no-edit` | pushed | main | ask |
| `git branch -D topic` | broken | main | ask |
| `git stash drop` | broken | main | ask |
| `git commit --amend` | broken | main | ask |
| `git push --force-with-lease` | broken | main | ask |
| `git reset --hard main` | detached | main | ask |
| `git reset --hard` | detached | main | nothing |
| `git switch main` | detached | main | nothing |
| `git branch keep && git reset --hard main` | detached | main | nothing |
| `git branch keep; git reset --hard main` | detached | main | ask |
| `git tag keep && git reset --hard main` | detached | main | nothing |
| `git commit --amend --no-edit` | detached | main | nothing |
| `git push origin +HEAD` | detached | main | ask |
| `git reset --hard HEAD~1` | pushed | main | nothing |
| `git reset --keep HEAD~1` | pushed | main | nothing |
| `git reset --keep HEAD~1` | pushed | subagent | nothing |
| `git reset --hard origin/main` | pushed | main | nothing |
| `git fetch origin && git reset --hard origin/main` | pushed | main | nothing |
| `git commit -m more && git reset --hard origin/topic` | pushed | main | ask |
| `git commit -m more && git reset --hard HEAD~1` | pushed | main | ask |
| `git commit --amend --no-edit` | pushed | main | ask |
| `git commit --amend --no-edit` | pushed | subagent | deny |
| `git commit --amend --dry-run` | pushed | main | nothing |
| `git commit --amend -m "git push"` | pushed | main | ask |
| `git commit -m "say --amend"` | pushed | main | nothing |
| `git commit -m more && git commit --amend --no-edit` | pushed | main | nothing |
| `git commit -m more; git commit --amend --no-edit` | pushed | main | ask |
| `git add -A && git commit --amend --no-edit && git push --force-with-lease` | pushed | main | ask |
| `git push && git commit --amend --no-edit` | pushed | main | ask |
| `git switch -c fix && git commit --amend --no-edit` | pushed | main | nothing |
| `git switch -c fix && git commit --amend --no-edit` | pushed | subagent | nothing |
| `git checkout -b fix origin/topic && git commit --amend --no-edit` | pushed | main | ask |
| `git checkout -b fix "$BASE" && git commit --amend --no-edit` | pushed | main | ask |
| `git branch -m renamed && git commit --amend --no-edit` | pushed | main | ask |
| `git switch -c fix && git branch -u origin/topic && git commit --amend --no-edit` | pushed | main | ask |
| `git switch -c fix && git push -u origin fix && git commit --amend --no-edit` | pushed | main | ask |
| `git switch --detach && git commit --amend --no-edit` | pushed | main | nothing |
| `git rebase main` | pushed | main | nothing |
| `git rebase main` | pushed | subagent | nothing |
| `git rebase` | pushed | main | nothing |
| `git rebase origin/main` | pushed | main | nothing |
| `git rebase --onto other main` | pushed | main | ask |
| `git rebase -i main` | pushed | main | ask |
| `git rebase --root` | pushed | main | ask |
| `git rebase --signoff main` | pushed | main | ask |
| `git rebase "$BASE"` | pushed | main | ask |
| `git fetch origin && git rebase origin/main` | pushed | main | ask |
| `git rebase --continue` | pushed | main | nothing |
| `git rebase --abort` | pushed | main | nothing |
| `git rebase --skip` | pushed | main | nothing |
| `git rebase --quit` | pushed | main | nothing |
| `git push` | pushed | main | nothing |
| `git push --force` | pushed | main | ask |
| `git push -f origin topic` | pushed | main | ask |
| `git push origin +topic` | pushed | main | ask |
| `git push origin +topic` | pushed | subagent | deny |
| `git push origin +HEAD:main` | pushed | main | ask |
| `git push --mirror` | pushed | main | ask |
| `git push --mirror` | pushed | subagent | deny |
| `git push --prune origin` | pushed | main | ask |
| `git push --prune origin` | pushed | subagent | deny |
| `git push origin --delete topic` | pushed | main | ask |
| `git push -d origin topic` | pushed | main | ask |
| `git push origin :topic` | pushed | main | ask |
| `git push origin :topic` | pushed | subagent | deny |
| `git push origin :` | pushed | main | nothing |
| `git push origin --delete v1` | pushed | main | ask |
| `git push --force "$REMOTE" "$BRANCH"` | pushed | main | ask |
| `git push --force --dry-run` | pushed | main | nothing |
| `git push -n -f` | pushed | main | nothing |
| `git push -nf` | pushed | main | nothing |
| `git push origin --delete topic -n` | pushed | main | nothing |
| `git push --force-with-lease` | pushed | main | nothing |
| `git push --force-with-lease` | pushed | subagent | nothing |
| `git push --force-with-lease origin topic` | pushed | main | nothing |
| `git push --force-with-lease origin main` | pushed | main | nothing |
| `git push --force-with-lease origin main:topic` | pushed | main | ask |
| `git push --force-with-lease origin "$BRANCH"` | pushed | main | ask |
| `git push --force-with-lease --all` | pushed | main | ask |
| `git fetch && git push --force-with-lease` | pushed | main | ask |
| `git fetch origin main && git push --force-with-lease` | pushed | main | nothing |
| `git reset --soft main && git commit -m squashed && git push --force-with-lease` | pushed | main | ask |
| `git reset --hard HEAD~1` | pushed and ahead | main | ask |
| `git reset --hard origin/topic` | pushed and ahead | main | ask |
| `git fetch origin && git reset --hard origin/topic` | pushed and ahead | main | ask |
| `git reset --merge HEAD~1` | pushed and ahead | main | ask |
| `git reset --keep HEAD~1` | pushed and ahead | main | ask |
| `git reset --keep HEAD~1` | pushed and ahead | subagent | deny |
| `git reset --keep` | pushed and ahead | main | nothing |
| `git reset --soft HEAD~1` | pushed and ahead | main | nothing |
| `git reset HEAD~1` | pushed and ahead | main | nothing |
| `git push && git reset --hard HEAD~1` | pushed and ahead | main | nothing |
| `git push --tags && git reset --hard origin/main` | pushed and ahead | main | ask |
| `git push --tags origin topic && git reset --hard origin/main` | pushed and ahead | main | nothing |
| `git push --follow-tags && git reset --hard origin/main` | pushed and ahead | main | nothing |
| `git push --recurse-submodules=only && git reset --hard origin/main` | pushed and ahead | main | ask |
| `git push -- origin main && git reset --hard origin/main` | pushed and ahead | main | ask |
| `git push --all && git branch -D topic` | branches | main | nothing |
| `git push --branches origin && git branch -D topic` | branches | main | nothing |
| `git checkout topic && git commit --allow-empty -m more && git push --all && git reset --hard origin/main` | branches | main | nothing |
| `git commit --amend --no-edit` | pushed and ahead | main | nothing |
| `git commit --amend --no-edit` | pushed and ahead | subagent | nothing |
| `git push && git commit --amend --no-edit` | pushed and ahead | main | ask |
| `git add -A && git commit --amend --no-edit && git push --force-with-lease` | pushed and ahead | main | nothing |
| `git add -A && git commit --amend --no-edit && git push --force-with-lease` | pushed and ahead | subagent | nothing |
| `git rebase main` | pushed and ahead | main | nothing |
| `git rebase -i HEAD~1` | pushed and ahead | main | nothing |
| `git rebase -i HEAD~2` | pushed and ahead | main | ask |
| `git commit --fixup HEAD && git rebase -i --autosquash HEAD~2` | pushed and ahead | main | nothing |
| `git commit --fixup HEAD && git rebase -i --autosquash HEAD~3` | pushed and ahead | main | ask |
| `git push --force-with-lease` | pushed and ahead | main | nothing |
| `git reset --soft HEAD~1 && git commit -m again && git push --force-with-lease` | pushed and ahead | main | nothing |
| `git reset --soft HEAD~2 && git commit -m again && git push --force-with-lease` | pushed and ahead | main | ask |
| `git push --force-with-lease` | rewritten | main | ask |
| `git push --force-with-lease` | rewritten | subagent | deny |
| `git push --force-with-lease origin topic` | rewritten | main | ask |
| `git push --force-with-lease=topic origin HEAD` | rewritten | main | ask |
| `git push --force-with-lease origin "$(git branch --show-current)"` | rewritten | main | ask |
| `git push --force-with-lease --dry-run` | rewritten | main | nothing |
| `git push --force-with-lease origin main` | rewritten | main | nothing |
| `git push --force` | rewritten | main | ask |
| `git commit --amend --no-edit` | rewritten | main | nothing |
| `git push -u origin HEAD:again && git push --force-with-lease origin topic` | rewritten | main | ask |
| `git rebase main` | behind | main | ask |
| `git rebase main` | behind | subagent | deny |
| `git rebase origin/main` | behind | main | ask |
| `git switch -c stacked && git rebase main` | behind | main | nothing |
| `git switch -c stacked && git rebase main` | behind | subagent | nothing |
| `git switch --detach && git rebase main` | behind | main | nothing |
| `git rebase main topic~0` | behind | main | nothing |
| `git switch main && git rebase main topic` | behind | main | ask |
| `git switch -c stacked && git rebase "$BASE"` | behind | main | nothing |
| `git rebase main "$BRANCH"` | behind | main | ask |
| `git rebase other "$BRANCH"` | clean | main | nothing |
| `git switch "$BRANCH" && git commit --amend --no-edit` | pushed | main | ask |
| `git switch "$BRANCH" && git commit --amend --no-edit` | clean | main | nothing |
| `git rebase` | behind | main | nothing |
| `git fetch origin && git rebase origin/main && git push --force-with-lease` | behind | main | ask |
| `git merge main` | behind | main | nothing |
| `git pull --rebase origin main` | behind | main | nothing |
| `git pull --rebase origin main && git push` | behind | main | nothing |
| `git pull --rebase origin main && git push --force-with-lease` | behind | main | ask |
| `git pull --rebase origin main && git push --force-with-lease` | behind | subagent | deny |
| `git pull --rebase origin main; git push --force-with-lease` | behind | main | ask |
| `git pull --rebase=merges origin main && git push --force-with-lease` | behind | main | ask |
| `git pull -r origin main && git push --force-with-lease` | behind | main | ask |
| `git pull --rebase --ff origin main && git push --force-with-lease` | behind | main | ask |
| `git pull --no-rebase --rebase origin main && git push --force-with-lease` | behind | main | ask |
| `git pull --rebase origin "$BRANCH" && git push --force-with-lease=topic:HEAD` | behind | main | ask |
| `git -c pull.rebase=true pull origin main && git push --force-with-lease` | behind | main | ask |
| `git pull origin main && git push --force-with-lease` | behind | main | nothing |
| `git pull --no-rebase origin main && git push --force-with-lease` | behind | main | nothing |
| `git pull --rebase=false origin main && git push --force-with-lease` | behind | main | nothing |
| `git pull origin main && git push --force-with-lease` | behind and rebasing | main | ask |
| `git pull origin main && git push --force-with-lease` | behind and rebasing | subagent | deny |
| `git pull --ff origin main && git push --force-with-lease` | behind and rebasing | main | ask |
| `git pull --no-rebase origin main && git push --force-with-lease` | behind and rebasing | main | nothing |
| `git pull --ff-only origin main && git push --force-with-lease` | behind and rebasing | main | nothing |
| `git switch main && git pull && git reset --hard origin/main` | behind and rebasing | main | nothing |
| `git switch main && git pull && git pull && git reset --hard origin/main` | behind and rebasing | main | nothing |
| `git pull origin main && git rebase main` | behind and rebasing | main | ask |
| `git -c pull.rebase=false pull origin main && git rebase main` | behind | main | ask |
| `git pull --rebase origin main && git rebase -i origin/main` | pushed | main | ask |
| `git switch other && git pull --rebase origin main && git rebase -i origin/main` | pushed | main | nothing |
| `git switch main && git pull --rebase && git switch -c fresh && git rebase -i main` | pushed | main | nothing |
| `git switch main && git commit --allow-empty -m more && git pull && git reset --hard origin/main` | behind and rebasing | main | ask |
| `git switch twin && git pull --rebase origin main && git branch -D twin-too` | branches | main | ask |
| `git switch twin && git pull --rebase origin main && git branch -D merged` | branches | main | nothing |
| `git switch twin && git pull origin main && git branch -D twin-too` | branches | main | nothing |
| `git rebase --continue` | stopped rebase | main | nothing |
| `git rebase --continue && git push --force-with-lease origin topic` | stopped rebase | main | ask |
| `git rebase --continue && git push --force-with-lease origin topic` | stopped rebase | subagent | deny |
| `git rebase --abort && git push --force-with-lease origin topic` | stopped rebase | main | nothing |
| `git rebase --continue && git branch -D copy` | stopped rebase | main | ask |
| `git rebase --skip && git branch -D copy` | stopped rebase | main | ask |
| `git rebase --abort && git branch -D copy` | stopped rebase | main | nothing |
| `git rebase --continue && git switch main && git merge topic && git branch -D topic` | stopped rebase | main | nothing |
| `git branch early copy~1 && git rebase --continue && git branch -D early` | stopped rebase | main | nothing |
| `git rebase --update-refs main` | stacked | main | nothing |
| `git rebase main && git push --force-with-lease origin part` | stacked | main | nothing |
| `git rebase --update-refs main && git push --force-with-lease origin part` | stacked | main | ask |
| `git rebase --update-refs main && git push --force-with-lease origin part` | stacked | subagent | deny |
| `git rebase --update-refs main && git push --force-with-lease origin topic` | stacked | main | nothing |
| `git -c rebase.updateRefs=true rebase main && git push --force-with-lease origin part` | stacked | main | ask |
| `git rebase --update-refs part && git push --force-with-lease origin part` | stacked | main | nothing |
| `git rebase --update-refs --onto main part && git push --force-with-lease origin part` | stacked | main | nothing |
| `git switch part && git rebase --update-refs main && git switch topic && git push --force-with-lease origin part` | stacked | main | ask |
| `git rebase --update-refs main && git branch -D part` | stacked | main | nothing |
| `git rebase --update-refs main && git switch main && git branch -D part topic` | stacked | main | ask |
| `git pull --rebase origin main && git push --force-with-lease origin part` | stacked | main | nothing |
| `git rebase main && git push --force-with-lease origin part` | stacked and updating | main | ask |
| `git rebase --no-update-refs main && git push --force-with-lease origin part` | stacked and updating | main | nothing |
| `git pull --rebase origin main && git push --force-with-lease origin part` | stacked and updating | main | ask |
| `git pull origin main && git push --force-with-lease origin part` | stacked and updating | main | nothing |
| `git -c rebase.updateRefs=true pull --rebase origin main && git push --force-with-lease origin part` | stacked | main | ask |
| `git switch -c beside main~1 && git commit --allow-empty -m more && git merge --no-edit part && git rebase --update-refs main && git push --force-with-lease origin part` | stacked | main | ask |
| `git switch part && git commit --allow-empty -m more && git switch topic && git rebase --update-refs main && git branch -D part` | stacked | main | ask |
| `git branch copy && git worktree add wt copy && git rebase --update-refs main && git worktree remove wt && git branch -D copy` | stacked | main | ask |
| `git branch copy && git rebase --update-refs main && git commit --amend -m new && git branch -D copy` | stacked | main | ask |
| `git switch --detach && git rebase --update-refs main && git switch main && git branch -D topic` | stacked | main | ask |
| `git rebase --update-refs main && git switch main && git merge topic && git branch -D topic part` | stacked | main | nothing |
| `git pull --rebase origin main && git switch main && git merge topic && git branch -D topic` | behind | main | nothing |
| `git switch part && git rebase --update-refs main topic && git switch part && git commit --allow-empty -m more && git rebase main` | stacked | main | ask |
| `git switch main && git commit --allow-empty -m more && git switch --detach topic && git worktree add wt topic && git rebase --update-refs main && git switch main && git reset --hard origin/main` | stacked | main | ask |
| `git switch main && git commit --allow-empty -m more && git switch topic && git rebase --update-refs main && git switch main && git reset --hard origin/main` | stacked | main | nothing |
| `git branch copy && git pull --rebase origin main && git branch -D copy` | stacked and updating | main | ask |
| `git pull --rebase=merges origin main && git commit --allow-empty -m more && git rebase main` | behind and merged | main | ask |
| `git branch backup && git pull --rebase origin main && git branch -D backup` | behind | main | nothing |
| `git pull --rebase && git switch -c fix && git commit --amend -m better && git switch topic && git reset --hard origin/topic` | pushed and ahead | main | ask |
| `git pull --rebase && git switch -c fix && git switch topic && git reset --hard origin/topic` | pushed and ahead | main | nothing |
| `git pull --rebase origin main && git branch backup && git commit --amend -m better && git branch -D backup` | stacked | main | ask |
| `git rebase main && git branch backup && git commit --amend -m better && git branch -D backup` | stacked | main | ask |
| `git rebase main && git branch backup && git commit --allow-empty -m more && git branch -D backup` | stacked | main | nothing |
| `git rebase --continue && git switch topic && git commit --amend -m better && git branch -D copy` | stopped rebase | main | ask |
| `git merge --no-edit main && git reset --soft HEAD~1 && git commit -m again && git pull --rebase origin main && git rebase main` | behind | main | ask |
| `git merge --no-edit main && git reset --soft HEAD~1 && git commit -m again && git merge --no-edit main && git pull --rebase origin main && git rebase main` | behind | main | ask |
| `git switch -c fix && git commit --allow-empty -m one && git switch merged && git rebase fix && git commit --allow-empty --amend -m better && git branch -D fix` | branches | main | ask |
| `git switch -c fix && git commit --allow-empty -m one && git switch merged && git rebase fix && git commit --allow-empty -m two && git branch -D fix` | branches | main | nothing |
| `git switch merged && git commit --allow-empty -m one && git branch old && git commit --allow-empty -m two && git branch backup && git merge old && git commit --allow-empty --amend -m better && git branch -D backup` | branches | main | ask |
| `git switch merged && git commit --allow-empty -m one && git branch old && git commit --allow-empty -m two && git branch backup && git merge old && git commit --allow-empty --amend -m better && git branch -D old` | branches | main | nothing |
| `git rebase main` | behind and merged | main | ask |
| `git switch twin && git rebase topic && git branch -D topic` | branches | main | nothing |
| `git switch twin && git rebase --keep-base topic && git branch -D topic` | branches | main | ask |
| `git switch twin && git rebase --keep-base topic && git branch -D topic` | branches | subagent | deny |
| `git switch twin && git rebase --keep-b topic && git branch -D topic` | branches | main | ask |
| `git switch twin && git rebase --keep-base --no-keep-base topic && git branch -D topic` | branches | main | nothing |
| `git switch twin && git rebase --no-keep-base --keep-base topic && git branch -D topic` | branches | main | ask |
| `git switch twin && git rebase --keep-base main && git branch -D merged` | branches | main | nothing |
| `git switch twin && git rebase --keep-base topic && git branch -D twin-too` | branches | main | nothing |
| `git switch twin && git rebase -i --keep-base topic && git branch -D twin-too` | branches | main | ask |
| `git rebase --keep-base topic twin && git branch -D topic` | branches | main | ask |
| `git switch twin && git rebase -i --autosquash topic && git switch topic && git reset --hard twin` | branches | main | nothing |
| `git switch twin && git rebase -i --autosquash --keep-base topic && git switch topic && git reset --hard twin` | branches | main | ask |
| `git switch twin && git rebase -i --autosquash --keep-base topic && git switch topic && git reset --keep twin` | branches | subagent | deny |
| `git switch -c fix && git commit --allow-empty -m one && git switch -c more && git commit --allow-empty -m two && git rebase -i --keep-base fix && git branch -D fix` | branches | main | nothing |
| `git switch -c fix && git switch -c more && git commit --allow-empty -m two && git switch fix && git commit --allow-empty -m one && git switch more && git rebase -i --keep-base fix && git branch -D fix` | branches | main | ask |
| `git rebase --keep-base` | clean | main | nothing |
| `git rebase --keep-base main` | behind | main | nothing |
| `git rebase --keep-base main` | behind | subagent | nothing |
| `git rebase -i --keep-base main` | behind | main | ask |
| `git rebase -i --keep-base main` | behind | subagent | deny |
| `git rebase -i --keep-base HEAD~1` | pushed and ahead | main | nothing |
| `git rebase --keep-base "$BASE"` | behind | main | ask |
| `git fetch origin && git rebase --keep-base origin/main` | behind | main | ask |
| `git switch main && git commit --allow-empty -m more && git switch topic && git rebase --keep-base main` | pushed | main | nothing |
| `git switch -c fix && git rebase -i main && git push --force-with-lease origin fix:main` | behind | main | nothing |
| `git switch -c fix && git rebase -i --keep-base main && git push --force-with-lease origin fix:main` | behind | main | ask |
| `git rebase --no-keep-base main` | pushed | main | nothing |
| `git rebase --fork-point main` | pushed | main | nothing |
| `git rebase --keep-base --fork-point main` | behind | main | nothing |
| `git branch -f main topic && git branch -f main main~1 && git rebase --keep-base main` | pushed | main | nothing |
| `git branch -f main topic && git branch -f main main~1 && git rebase --keep-base --fork-point main` | pushed | main | ask |
| `git switch twin && git merge topic && git rebase --keep-base topic && git branch -D topic` | branches | main | nothing |
| `git switch --detach twin && git merge --no-edit topic && git switch -c fix HEAD~1 && git rebase --keep-base topic && git branch -D topic` | branches | main | ask |
| `git switch -c one && git merge --no-ff --no-edit twin && git switch -c fix twin && git commit --allow-empty -m more && git rebase -i --keep-base one && git branch -D one twin twin-too` | branches | main | nothing |
| `git fetch origin && git rebase --keep-base origin/main && git clean -fd` | clone with other rules | main | nothing |
| `git rebase --keep-base main` | behind and merged | main | ask |
| `git rebase` | put back | main | ask |
| `git rebase` | put back | subagent | deny |
| `git rebase main` | put back | main | nothing |
| `git rebase --no-fork-point` | put back | main | nothing |
| `git rebase --fork-point --no-fork-point` | put back | main | nothing |
| `git rebase --no-fork-point --fork-point` | put back | main | ask |
| `git rebase --fork-point main` | put back | main | ask |
| `git switch main && git rebase --fork-point main topic` | put back | main | ask |
| `git switch main && git rebase main topic` | put back | main | nothing |
| `git rebase -i` | put back | main | ask |
| `git rebase -i main` | put back | main | nothing |
| `git rebase --keep-base` | put back | main | nothing |
| `git rebase --keep-base --fork-point` | put back | main | ask |
| `git rebase --onto other` | put back | main | ask |
| `git rebase --onto other --no-fork-point` | put back | main | nothing |
| `git rebase --root` | put back | main | nothing |
| `git branch keep topic~1 && git rebase` | put back | main | nothing |
| `git branch keep && git rebase && git branch -D keep` | put back | main | ask |
| `git branch keep && git rebase main && git branch -D keep` | put back | main | nothing |
| `git branch -f main topic~1 && git rebase` | put back | main | nothing |
| `git branch -f main topic~1 && git branch -f main other && git rebase` | put back | main | ask |
| `git switch main && git merge topic~1 && git commit --allow-empty -m later && git switch topic && git rebase` | put back | main | nothing |
| `git branch keep && git reset --hard HEAD~1 && git rebase && git switch main && git branch -D topic` | put back | main | nothing |
| `git branch below topic~1 && git branch copy topic~1 && git rebase --update-refs && git branch -D copy` | put back | main | nothing |
| `git branch copy && git rebase` | put back | main | nothing |
| `git branch copy && git rebase --update-refs` | put back | main | ask |
| `git branch copy topic~1 && git rebase --update-refs` | put back | main | nothing |
| `git branch copy && git rebase --onto other topic~2` | put back | main | nothing |
| `git branch copy && git rebase --update-refs --onto other topic~2` | put back | main | ask |
| `git switch -c fix --track main && git merge --no-edit topic && git branch -D topic && git rebase` | put back | main | ask |
| `git switch -c fix && git branch -f topic topic~1 && git rebase` | put back | main | nothing |
| `git rebase` | put back and pushed | main | ask |
| `git rebase` | put back and pushed | subagent | deny |
| `git rebase main` | put back and pushed | main | nothing |
| `git rebase --no-fork-point` | put back and pushed | main | nothing |
| `git branch keep topic~1 && git rebase` | put back and pushed | main | ask |
| `git branch -f main topic~1 && git rebase` | put back and pushed | main | nothing |
| `git branch -f main other && git branch -f main topic~1 && git rebase` | put back and pushed | main | nothing |
| `git rebase && git push --force-with-lease origin topic` | put back and pushed | main | ask |
| `git switch other && git branch -f main other && git branch -f main main~1 && git rebase --fork-point main` | clean | main | ask |
| `git switch other && git branch -f main other && git branch -f main main~1 && git rebase main` | clean | main | nothing |
| `git commit --allow-empty -m one && git switch -c fix --track main && git branch -f main main~1 && git rebase` | clean | main | ask |
| `git commit --allow-empty -m one && git switch -c fix --track main && git branch -f main main~1 && git branch keep && git rebase` | clean | main | nothing |
| `git switch -c base && git commit --allow-empty -m one && git switch -c fix --track base && git branch -f base main && git rebase` | clean | main | ask |
| `git switch -c fix --track main && git merge --no-ff --no-edit other && git branch -f main @~1 && git commit --allow-empty -m one && git rebase` | clean | main | nothing |
| `git commit --allow-empty -m one && git switch -c fix --track main && git branch -f main main~1 && git rebase --fork-point @{u}` | clean | main | ask |
| `git commit --allow-empty -m one && git switch -c fix --track main && git switch main && git reset --hard HEAD~1 && git switch fix && git rebase` | clean | main | ask |
| `git branch keep && git branch -f keep main && git rebase --fork-point main` | pushed | main | nothing |
| `git switch main && git merge --no-edit other && git commit --amend --no-edit && git switch topic && git rebase` | put back | main | ask |
| `git fetch && git rebase` | clone | main | nothing |
| `git switch -c fix --track topic && git commit --allow-empty -m four && git switch topic && git rebase && git switch fix && git rebase` | put back | main | ask |
| `git switch -c fix --track topic && git commit --allow-empty -m four && git switch topic && git rebase "$BASE" && git rebase main && git switch fix && git rebase` | put back | main | ask |
| `git switch part && git rebase main && git switch topic && git rebase` | local stack | main | nothing |
| `git switch part && git rebase && git switch topic && git rebase --fork-point part` | local stack | main | nothing |
| `git switch part && git pull --rebase && git switch topic && git rebase` | local stack | main | nothing |
| `git switch part && git commit --amend --no-edit && git switch topic && git rebase` | local stack | main | nothing |
| `git switch part && git commit --amend --no-edit && git commit --amend -m better && git switch topic && git rebase` | local stack | main | nothing |
| `git switch part && git reset --hard main && git commit --allow-empty -m other && git switch topic && git rebase` | local stack | main | ask |
| `git switch part && git reset --hard main && git switch topic && git rebase` | local stack | main | ask |
| `git rebase --fork-point "$BASE"` | clean | main | nothing |
| `git switch -c fix "$BASE" && git rebase` | clean | main | nothing |
| `git reset --hard HEAD~1` | behind and merged | main | ask |
| `git push --force-with-lease` | overtaken | main | nothing |
| `git push --force` | overtaken | main | ask |
| `git fetch && git push --force-with-lease` | overtaken | main | ask |
| `git stash drop` | stash | main | ask |
| `git stash drop stash@{0}` | stash | main | ask |
| `git stash drop 0` | stash | main | ask |
| `git stash drop --quiet stash@{0}` | stash | main | ask |
| `git stash drop stash@{3}` | stash | main | nothing |
| `git stash drop "$STASH"` | stash | main | ask |
| `git stash clear` | stash | main | ask |
| `git stash list` | stash | main | nothing |
| `git stash pop` | stash | main | nothing |
| `git stash push -m drop` | stash | main | nothing |
| `git stash apply && git stash drop` | stash | main | nothing |
| `git stash apply stash@{0} && git stash drop 0` | stash | main | nothing |
| `git stash apply && git stash clear` | stash | main | nothing |
| `git stash apply; git stash drop` | stash | main | ask |
| `git stash apply 1 && git stash drop` | stash | main | ask |
| `git stash apply "$STASH" && git stash drop` | stash | main | ask |
| `git stash apply && git stash push && git stash drop` | stash | main | ask |
| `git -C "$FOLDER" stash apply && git stash drop` | stash | main | ask |
| `git stash apply && git -C "$FOLDER" stash pop && git stash drop` | stash | main | ask |
| `git stash apply && git stash pop "$STASH" && git stash drop` | stash | main | ask |
| `echo more >>a.txt && git stash push && git stash pop && git stash drop` | stash | main | ask |
| `git stash pop && git stash push && git stash drop` | stash | main | ask |
| `git stash pop && git stash drop` | stash | main | nothing |
| `git stash pop; git stash drop` | stash | main | ask |
| `git stash branch wip && git stash drop` | stash | main | nothing |
| `git stash && git stash apply && git stash drop` | unstaged | main | nothing |
| `git stash && git stash drop` | unstaged | main | ask |
| `git stash push -m wip && git stash drop` | unstaged | main | ask |
| `git reset --hard other` | unstaged | main | ask |
| `git add -A && git commit -m wip && git reset --hard other` | unstaged | main | ask |
| `git add -A && git commit -m wip && git branch backup && git reset --hard other` | unstaged | main | ask |
| `git add -A && git commit -m wip && git reset --hard HEAD~1` | unstaged | main | ask |
| `git rm -f a.txt` | unstaged | main | ask |
| `git rm -f a.txt` | unstaged | subagent | deny |
| `git rm -f b.txt` | unstaged | main | nothing |
| `git rm -f b.txt` | unstaged | subagent | nothing |
| `git rm --cached -f a.txt` | unstaged | main | nothing |
| `git rm -f --dry-run a.txt` | unstaged | main | nothing |
| `git rm -rf .` | unstaged | main | ask |
| `git rm -rf sub` | unstaged | main | nothing |
| `git rm a.txt` | unstaged | main | nothing |
| `git rm -f "$FILE"` | unstaged | main | ask |
| `git rm -f a.txt` | staged | main | ask |
| `git rm --cached -f a.txt` | staged | main | nothing |
| `git rm -f lib` | submodule | main | ask |
| `git worktree remove wt/clean` | worktrees | main | nothing |
| `git worktree remove wt/clean` | worktrees | subagent | deny |
| `git worktree remove clean` | worktrees | main | nothing |
| `git worktree remove --force wt/clean` | worktrees | main | nothing |
| `git worktree remove wt/changed` | worktrees | main | nothing |
| `git worktree remove --force wt/changed` | worktrees | main | ask |
| `git worktree remove -f wt/new` | worktrees | main | ask |
| `git worktree remove wt/new` | worktrees | main | nothing |
| `git worktree remove wt/ignored` | worktrees | main | ask |
| `git worktree remove wt/both` | worktrees | main | nothing |
| `git worktree remove -f wt/both` | worktrees | main | ask |
| `git -C wt/both stash && git worktree remove wt/both` | worktrees | main | ask |
| `git -C wt/clean stash apply && git worktree remove --force wt/clean && git stash drop` | worktrees | main | ask |
| `git -C wt/clean stash apply && git worktree remove --force wt/clean && git stash clear` | worktrees | main | ask |
| `git -C wt/clean stash pop && git worktree remove --force wt/clean` | worktrees | main | ask |
| `git stash pop && git worktree remove --force wt/clean` | worktrees | main | nothing |
| `git worktree remove wt/detached` | worktrees | main | ask |
| `git worktree remove wt/gone` | worktrees | main | ask |
| `git worktree remove wt/looking` | worktrees | main | nothing |
| `git worktree remove wt/rebasing` | worktrees | main | ask |
| `git worktree remove .` | worktrees | main | nothing |
| `git worktree remove "$WORKTREE"` | worktrees | main | ask |
| `git worktree remove --force wt/ch*` | worktrees | main | ask |
| `git worktree remove --force wt/chang?d` | worktrees | main | ask |
| `git worktree remove --force wt/[c]hanged` | worktrees | main | ask |
| `git worktree remove wt/*` | clean | main | nothing |
| `git worktree remove wt/clean && git branch -D clean` | worktrees | main | nothing |
| `git worktree remove wt/rebasing && git branch -D rebasing` | worktrees | main | ask |
| `git -C wt/looking commit --allow-empty -m more && git worktree remove wt/looking` | worktrees | main | ask |
| `git worktree move wt/ignored elsewhere && git worktree remove elsewhere` | worktrees | main | ask |
| `git worktree list` | worktrees | main | nothing |
| `git commit -n --amend --no-edit` | pushed | main | ask |
| `git commit -n -m more && git commit --amend --no-edit` | pushed | main | nothing |
| `git push --recurse-submodules check --force-with-lease origin topic` | rewritten | main | ask |
| `git merge --no-ff --no-commit topic && git branch -D topic` | branches | main | ask |
| `git rebase --onto main main topic` | branches | main | nothing |
| `git rebase --onto main topic~0 topic` | branches | main | ask |
| `git checkout topic && git commit --allow-empty -m more && git rebase --onto main HEAD~1` | branches | main | ask |
| `git rebase --onto main HEAD~1` | pushed and ahead | main | nothing |
| `git branch --list keep topic && git branch -D topic` | branches | main | ask |
| `git rebase --abort` | outside | main | nothing |
| `echo 'git branch -D topic' \| bash` | clean | main | ask |
| `echo 'git branch -D topic' \| bash` | clean | subagent | deny |
| `echo 'git branch --force topic main' \| bash` | clean | main | ask |
| `echo 'git switch -C topic' \| bash` | clean | main | ask |
| `echo 'git worktree add -B topic ../elsewhere' \| bash` | clean | main | ask |
| `echo 'git worktree remove ../elsewhere' \| bash` | clean | main | ask |
| `echo 'git reset --keep main' \| bash` | clean | main | ask |
| `echo 'git stash drop' \| bash` | clean | main | ask |
| `echo 'git stash clear' \| bash` | clean | main | ask |
| `echo 'git push --force' \| bash` | clean | main | ask |
| `echo 'git push -f origin main' \| bash` | clean | main | ask |
| `echo 'git push origin +main' \| bash` | clean | main | ask |
| `echo 'git push origin :topic' \| bash` | clean | main | ask |
| `echo 'git push -d origin topic' \| bash` | clean | main | ask |
| `echo 'git push --force-with-lease' \| bash` | clean | main | ask |
| `echo 'git push --mirror' \| bash` | clean | main | ask |
| `echo 'git commit --amend' \| bash` | clean | main | ask |
| `echo 'git filter-branch HEAD' \| bash` | clean | main | ask |
| `echo 'git filter-repo --path a.txt' \| bash` | clean | main | ask |
| `echo 'git reflog expire --all' \| bash` | clean | main | ask |
| `echo 'git gc --prune=now' \| bash` | clean | main | ask |
| `echo 'git prune' \| bash` | clean | main | ask |
| `echo 'git push && git stash && git branch topic && git gc' \| bash` | clean | main | nothing |
| `echo 'docker system prune' \| bash` | clean | main | nothing |
| `$GIT branch -D topic` | clean | main | ask |
| `$GIT push --force` | clean | main | ask |
| `$GIT stash drop` | clean | main | ask |
| `$GIT commit --amend` | clean | main | ask |
| `$DOCKER rm -f web` | clean | main | nothing |
| `$DOCKER prune` | clean | main | nothing |
| `docker rm -f web` | clean | main | nothing |
| `sudo docker system prune -f` | clean | main | nothing |
| `git remote prune origin && git branch -D shared` | branches | main | ask |
| `git rebase main topic && git reset --hard main` | branches | main | ask |
| `git tag --list keep topic && git branch -D topic` | branches | main | ask |
| `git tag --points-at HEAD && git reset --hard HEAD~1` | pushed and ahead | main | ask |
| `git tag --points-at HEAD keep && git reset --hard HEAD~1` | pushed and ahead | main | ask |
| `git tag --contains HEAD && git reset --hard HEAD~1` | pushed and ahead | main | ask |
| `git tag --no-contains HEAD && git reset --hard HEAD~1` | pushed and ahead | main | ask |
| `git tag --sort refname --merged main && git reset --hard HEAD~1` | pushed and ahead | main | ask |
| `git tag --format '%(refname)' --no-merged main && git reset --hard HEAD~1` | pushed and ahead | main | ask |
| `git tag --sort refname keep && git reset --hard HEAD~1` | pushed and ahead | main | nothing |
| `git tag --format '%(refname)' keep && git reset --hard HEAD~1` | pushed and ahead | main | nothing |
| `git worktree add -b keep ../elsewhere topic && git branch -D topic` | branches | main | nothing |
| `git push --dry-run -u origin topic && git branch -D topic` | branches | main | ask |
| `git fetch origin +main:twin && git branch -D twin-too` | branches | main | ask |
| `git switch -c keep topic && git branch -D topic` | branches | main | nothing |
| `git switch -C keep topic && git branch -D topic` | branches | main | nothing |
| `git switch --detach topic && git reset --hard main` | branches | main | nothing |
| `git checkout topic -- topic.txt && git reset --hard main` | branches | main | nothing |
| `git merge topic && git commit --amend -m again && git branch -D topic` | branches | main | ask |
| `git -C .git/remote.git tag -d v1; git branch -D tagged` | branches | main | nothing |
| `(cd sub && git switch topic) && git reset --hard main` | branches | main | ask |
| `git switch -c "$BRANCH" && git branch -D twin` | branches | main | nothing |
| `git switch -C "$BRANCH" && git branch -D twin` | branches | main | ask |
| `git switch -c fresh && git commit --allow-empty -m more && git switch main && git branch -D fresh` | clean | main | ask |
| `git checkout --orphan fresh && git commit -m more && git switch main && git branch -D fresh` | clean | main | ask |
| `git commit --dry-run && git commit --amend --no-edit` | pushed | main | ask |
| `git cherry-pick other && git rebase -i HEAD~1` | pushed | main | nothing |
| `git cherry-pick main..other && git rebase -i HEAD~1` | pushed | main | ask |
| `git cherry-pick --no-commit other && git commit --amend --no-edit` | pushed | main | ask |
| `git fetch origin main:main && git rebase main` | pushed | main | ask |
| `git merge other && git rebase main` | pushed | main | ask |
| `git commit -m more && git commit --amend -m again && git push --force-with-lease` | pushed | main | nothing |
| `git commit -m more && git commit -m again && git reset --soft HEAD~1 && git push --force-with-lease` | pushed | main | nothing |
| `git bisect reset && git reset --hard origin/topic` | pushed | main | ask |
| `git reset --soft "$COMMIT" && git push --force-with-lease` | pushed | main | ask |
| `git fetch origin main gone && git reset --soft origin/gone && git push --force-with-lease` | pushed | main | ask |
| `git pull --no-rebase && git push --force-with-lease` | overtaken | main | ask |
| `git remote update && git push --force-with-lease` | overtaken | main | ask |
| `git remote rename origin up && git push --force-with-lease up topic` | rewritten | main | ask |
| `git branch -u origin/main && git rebase` | behind | main | ask |
| `git switch main && git merge other && git switch topic && git reset --soft ORIG_HEAD && git push --force-with-lease` | behind and merged | main | ask |
| `git switch other && git reset --hard main` | untracked in a clone | main | nothing |
| `git merge other && git commit --amend -m again && git branch -D other` | clean | main | ask |
| `git merge --no-ff other && git branch -D other` | clean | main | nothing |
| `git rebase --abort; git reset --hard` | clean | main | nothing |
| `git merge other && git commit --amend --no-edit` | clean | main | nothing |
| `git rebase "$BASE"` | clean | main | nothing |
| `git switch other && git commit --allow-empty -m more && git rebase --onto main HEAD~1` | clean | main | ask |
| `git fetch origin +main:topic && git branch -D topic` | branches | main | ask |
| `git checkout twin && git branch -d "$BRANCH" && git checkout main && git branch -D twin` | branches | main | ask |
| `git commit -m more && git branch backup && git reset --hard HEAD~1` | pushed | main | nothing |
| `git commit -m more && git push && git commit --amend --no-edit` | pushed | main | ask |
| `git commit -m more && git rebase main` | pushed | main | nothing |
| `git rebase --abort; git commit --amend --no-edit` | pushed and ahead | main | ask |
| `git push && git rebase -i HEAD~1` | pushed and ahead | main | ask |
| `git push --force-with-lease "$REMOTE"` | rewritten | main | ask |
| `git push --force-with-lease origin 'refs/heads/*'` | rewritten | main | ask |
| `git stash drop` | unstaged | main | nothing |
| `git rm -f --pathspec-from-file=list.txt` | unstaged | main | ask |
| `git-rm -f a.txt` | unstaged | main | ask |
| `git stash push && git stash drop stash@{1}` | stash | main | ask |
| `git stash pop && git commit --amend --no-edit` | stash | main | nothing |
| `git-stash drop` | stash | main | ask |
| `git worktree remove -f changed` | worktrees | main | ask |
| `git worktree remove -f wt/../wt/changed` | worktrees | main | ask |
| `git-worktree remove -f wt/changed` | worktrees | main | ask |
| `git merge topic \|\| git branch -D topic` | branches | main | ask |
| `git checkout topic \|\| git checkout merged && git reset --hard main` | branches | main | ask |
| `git checkout topic \|\| true \| git checkout merged && git reset --hard main` | branches | main | ask |
| `false \|\| true; git merge topic && git branch -D topic` | branches | main | nothing |
| `! git merge topic && git branch -D topic` | branches | main | ask |
| `git merge topic && echo "$(date \|\| true)" && git branch -D topic` | branches | main | nothing |
| `git diff --quiet \|\|⏎  git push origin topic && git branch -D topic` | branches | main | ask |
| `git diff --quiet \|\| # or push it⏎⏎git push origin topic && git branch -D topic` | branches | main | ask |
| `git push origin topic &&⏎  git branch -D topic` | branches | main | nothing |
| `git push origin topic⏎git branch -D topic` | branches | main | ask |
| `git push origin topic && >log.txt⏎git branch -D topic` | branches | main | ask |
| `git push origin topic && <<END⏎END⏎git branch -D topic` | branches | main | ask |
| `git push origin topic && <(true)⏎git branch -D topic` | branches | main | ask |
| `(git merge topic; true) && git branch -D topic` | branches | main | ask |
| `echo $(git merge topic) && git branch -D topic` | branches | main | ask |
| `git switch --force topic` | branches | main | nothing |
| `git switch --force topic` | branches | subagent | deny |
| `git-branch -D topic` | branches | main | ask |
| `git push --force-with-lease origin "$(git branch --show-current)"` | pushed | main | nothing |
| `git push --force-with-lease origin "$(git rev-parse --abbrev-ref HEAD)"` | pushed | main | nothing |
| `git push --force-with-lease origin $(git symbolic-ref --short HEAD)` | pushed | main | nothing |
| `git push --force --dry-run --no-dry-run` | pushed | main | ask |
| `git-push --force` | pushed | main | ask |
| `git-clean -fd` | untracked | main | ask |
| `git-checkout .` | unstaged | main | ask |
| `cat docs/git-workflow.md && git reset --hard` | unrelated untracked | main | nothing |
| `git-commit --amend` | pushed | main | ask |
| `git checkout -B "$(git branch --show-current)" main` | pushed and ahead | main | ask |
| `git -c core.editor=true commit --amend` | pushed and ahead | main | nothing |
| `git -c commit.gpgsign=false commit --amend --no-edit` | pushed and ahead | main | nothing |
| `git -c gpg.format=ssh commit --amend --no-edit` | pushed and ahead | main | nothing |
| `git -c sequence.editor=true rebase -i HEAD~1` | pushed and ahead | main | nothing |
| `git push --force-with-lease="topic:$COMMIT" origin topic` | rewritten | main | ask |
| `git push --force-with-lease=topic:origin/topic origin topic` | rewritten | main | ask |
| `git push --force-with-lease=refs/heads/topic:origin/topic origin topic` | pushed | main | nothing |
| `git push --force-with-lease="topic:$(git rev-parse origin/topic)"` | pushed | main | ask |
| `git push --force-with-lease="$LEASE" origin topic` | pushed | main | ask |
| `git push --force-with-lease=topic:gone origin topic` | pushed | main | ask |
| `git push --force-with-lease=main:gone origin topic` | pushed | main | nothing |
| `git push --force-with-lease=topic --force-with-lease=topic:gone origin topic` | pushed | main | nothing |
| `git push --force-with-lease=new: origin main:new` | pushed and ahead | main | nothing |
| `git commit -m more && git push --force-with-lease=topic:HEAD origin topic` | pushed | main | ask |
| `$GIT rebase main` | behind | main | ask |
| `git-rebase main` | behind | main | ask |
| `git switch other && git commit --allow-empty -m more && git rebase --onto="$BASE" HEAD~1` | clean | main | ask |
| `git-gc --prune=now` | clean | main | ask |
| `git-prune` | clean | main | ask |
| `git-reflog expire --all` | clean | main | ask |
| `git-filter-branch HEAD` | clean | main | ask |
| `git-filter-repo --path a.txt` | clean | main | ask |
| `git rebase -h` | outside | main | nothing |
| `git worktree add ../elsewhere && git reset --hard` | untracked | main | nothing |
| `git gc && git reflog && git reset --hard` | untracked | main | nothing |
| `git rebase main && git checkout HEAD~0 -- .` | untracked | main | nothing |
| `git reset --soft HEAD~1 && git reset --hard main` | pushed and ahead | main | ask |
| `git reset --soft HEAD~1 && git reset --hard` | pushed and ahead | main | ask |
| `git reset HEAD~1 && git checkout -- .` | pushed and ahead | main | ask |
| `git reset HEAD~1 && git clean -fd` | pushed and ahead | main | ask |
| `git reset --soft HEAD~1 && git commit -m again && git switch main` | pushed and ahead | main | nothing |
| `git branch backup && git reset --soft HEAD~1 && git reset --hard` | pushed and ahead | main | nothing |
| `git reset --soft HEAD~1 && git reset --hard` | pushed | main | nothing |
| `git branch main; git reset HEAD~1; git checkout .` | pushed and ahead | main | ask |
| `git branch main⏎git reset HEAD~1⏎git checkout .` | pushed and ahead | main | ask |
| `git branch main; git reset --soft HEAD~1; git reset --hard` | pushed and ahead | main | ask |
| `git branch main; git reset HEAD~1; git clean -fd` | pushed and ahead | main | ask |
| `git branch main; git reset HEAD~1; git checkout .` | pushed | main | nothing |
| `git switch topic && git tag v1; git reset HEAD~1; git checkout .` | branches | main | ask |
| `git switch topic && git tag v1 && git reset HEAD~1 && git checkout .` | branches | main | nothing |
| `git switch tagged && git tag -f v1 main && git reset --hard v1` | branches | main | ask |
| `git switch tagged && git tag -f v1 twin && git reset --hard main` | branches | main | ask |
| `git tag -f v1 twin && git branch -D twin twin-too` | branches | main | nothing |
| `git reset HEAD~1 && git clean -fd` | detached | main | ask |
| `git reset HEAD~0 && git clean -fd` | detached | main | nothing |
| `git checkout -d topic && git reset --hard main` | branches | main | nothing |
| `git fetch --force origin main:twin && git branch -D twin-too` | branches | main | ask |
| `git push . topic:keep && git branch -D keep topic` | branches | main | ask |
| `git switch -c keep topic && git rebase --onto main topic~0 && git branch -D topic` | branches | main | ask |
| `git switch -c keep topic && git rebase main && git branch -D topic` | branches | main | nothing |
| `git rebase main && git push --force-with-lease` | pushed | main | nothing |
| `git rebase main && git commit -m more && git rebase main && git push --force-with-lease` | pushed | main | nothing |
| `git rebase -i HEAD~1 && git push --force-with-lease` | pushed and ahead | main | nothing |
| `git rebase -i HEAD~1 && git reset --hard main` | pushed and ahead | main | ask |
| `git checkout bare && git clean -fd` | other rules | main | ask |
| `git checkout more && git clean -fd` | other rules | main | nothing |
| `git switch bare && git clean -f` | other rules | main | ask |
| `git switch bare && git clean -fd sub` | other rules | main | nothing |
| `git switch bare && git clean -fd -e x.log` | other rules | main | nothing |
| `git -C sub checkout bare && git clean -fd` | other rules | main | ask |
| `git reset --hard bare && git clean -fd` | other rules | main | ask |
| `git reset --soft other && git clean -fd` | other rules | main | nothing |
| `git reset --soft other && git reset --hard && git clean -fd` | other rules | main | nothing |
| `git branch bare; git checkout bare && git clean -fd` | other rules | main | ask |
| `git branch topic; git checkout topic && git clean -fd` | other rules | main | nothing |
| `git branch topic bare && git checkout topic && git clean -fd` | other rules | main | ask |
| `git branch -m more topic; git checkout topic && git clean -fd` | other rules | main | nothing |
| `git checkout -b topic && git clean -fd` | other rules | main | nothing |
| `git checkout -b topic bare && git clean -fd` | other rules | main | ask |
| `git checkout bare && git checkout main && git clean -fd` | other rules | main | nothing |
| `git checkout bare; git checkout main && git clean -fd` | other rules | main | nothing |
| `git checkout bare; git checkout main; git clean -fd` | other rules | main | ask |
| `git checkout main \|\| git checkout bare; git clean -fd` | other rules | main | ask |
| `git merge bare && git clean -fd` | other rules | main | ask |
| `git merge other && git clean -fd` | other rules | main | nothing |
| `git merge more && git clean -fd` | other rules | main | nothing |
| `git merge --squash bare && git clean -fd` | other rules | main | ask |
| `git merge --squash other && git clean -fd` | other rules | main | nothing |
| `git merge "$BRANCH" && git clean -fd` | other rules | main | ask |
| `git clean -fd` | worktrees, in wt/ignored | main | nothing |
| `git merge "$BRANCH" && git clean -fd` | worktrees, in wt/ignored | main | ask |
| `git -C ../clean merge "$BRANCH" && git clean -fd` | worktrees, in wt/ignored | main | nothing |
| `git -C ../clean rebase && git clean -fd` | worktrees, in wt/ignored | main | nothing |
| `git rebase bare && git clean -fd` | other rules | main | ask |
| `git rebase other && git clean -fd` | other rules | main | nothing |
| `git cherry-pick bare && git clean -fd` | other rules | main | ask |
| `git cherry-pick other && git clean -fd` | other rules | main | nothing |
| `git cherry-pick -n bare && git clean -fd` | other rules | main | ask |
| `git cherry-pick main..bare && git clean -fd` | other rules | main | ask |
| `git revert --no-edit bare && git clean -fd` | other rules | main | nothing |
| `git am topic.patch && git clean -fd` | other rules | main | ask |
| `git bisect start bare main && git clean -fd` | other rules | main | ask |
| `git commit --allow-empty -m more && git clean -fd` | other rules | main | nothing |
| `git commit --allow-empty -m more && git checkout -b topic && git clean -fd` | other rules | main | nothing |
| `git stash && git checkout bare && git clean -fd` | other rules | main | ask |
| `git stash && git checkout more && git clean -fd` | other rules | main | nothing |
| `git checkout more && git clean -fdX` | other rules | main | ask |
| `git -C "$DIR" switch bare && git clean -fd` | other rules | main | ask |
| `git -C "$DIR" commit --allow-empty -m more && git clean -fd` | other rules | main | nothing |
| `git checkout other && git clean -fd` | ignored | main | nothing |
| `git checkout "$BRANCH" && git clean -fd` | ignored | main | ask |
| `git pull && git clean -fd` | ignored | main | ask |
| `git checkout main && git pull && git clean -fd` | ignored | main | ask |
| `git fetch && git reset --hard origin/main && git clean -fd` | ignored | main | ask |
| `git fetch && git clean -fd` | ignored | main | nothing |
| `git pull && git clean -fd` | clone with other rules | main | nothing |
| `git checkout main && git pull && git clean -fd` | clone with other rules | main | nothing |
| `git checkout more && git pull && git clean -fd` | clone with other rules | main | ask |
| `git pull origin main && git clean -fd` | clone with other rules | main | nothing |
| `git pull origin bare && git clean -fd` | clone with other rules | main | ask |
| `git pull -s ort -X ours origin main && git clean -fd` | clone with other rules | main | nothing |
| `git pull origin main bare && git clean -fd` | clone with other rules | main | ask |
| `git pull origin gone && git clean -fd` | clone with other rules | main | ask |
| `git pull "$REMOTE" main && git clean -fd` | clone with other rules | main | ask |
| `git pull --rebase && git clean -fd` | clone with other rules | main | nothing |
| `git pull --rebase origin bare && git clean -fd` | clone with other rules | main | ask |
| `git switch bare && git pull && git clean -fd` | clone with other rules | main | ask |
| `git branch -u origin/bare && git pull && git clean -fd` | clone with other rules | main | ask |
| `git pull && git checkout more && git checkout main && git clean -fd` | clone with other rules | main | ask |
| `git fetch && git reset --hard origin/main && git clean -fd` | clone with other rules | main | nothing |
| `git fetch && git reset --hard origin/bare && git clean -fd` | clone with other rules | main | ask |
| `git fetch && git reset --hard @{u} && git clean -fd` | clone with other rules | main | nothing |
| `git fetch && git reset --hard FETCH_HEAD && git clean -fd` | clone with other rules | main | ask |
| `git fetch && git merge origin/main && git clean -fd` | clone with other rules | main | nothing |
| `git fetch && git merge origin/bare && git clean -fd` | clone with other rules | main | ask |
| `git fetch && git rebase origin/main && git clean -fd` | clone with other rules | main | nothing |
| `git fetch && git rebase origin/bare && git clean -fd` | clone with other rules | main | ask |
| `git fetch && git checkout origin/main && git clean -fd` | clone with other rules | main | nothing |
| `git fetch && git checkout bare && git clean -fd` | clone with other rules | main | ask |
| `git fetch && git switch bare && git reset --hard HEAD~0` | clone with other rules | main | ask |
| `git fetch origin bare:more && git checkout more && git clean -fd` | clone with other rules | main | ask |
| `git fetch && git checkout -b topic origin/main && git merge origin/bare && git checkout main && git checkout topic && git clean -fd` | clone with other rules | main | ask |
| `git switch -c topic origin/main && git rm .gitignore && git commit -m x && git fetch && git rebase origin/more && git checkout main && git checkout topic && git clean -fd` | clone with other rules | main | ask |
| `git fetch && git checkout -b topic origin/main && git rm .gitignore && git commit -m x && git checkout main && git checkout topic && git clean -fd` | clone with other rules | main | ask |
| `git pull && git clean -fdX` | clone with notes | main | nothing |
| `git pull && git clean -fd` | clean | main | nothing |
| `git pull && git clean -fd` | excluded by a setting | main | nothing |
| `git checkout bare && git clean -fd` | excluded by a setting | main | nothing |
| `git checkout back && git clean -fd` | excluded by a setting | main | ask |
| `git checkout bare && git clean -fd` | excluded in the repository | main | nothing |
| `git checkout back && git clean -fd` | excluded in the repository | main | ask |
| `git merge back && git clean -fd` | excluded in the repository | main | ask |
| `git merge bare back && git clean -fd` | excluded in the repository | main | ask |
| `git reset back && git checkout . && git clean -fd` | excluded in the repository | main | ask |
| `git commit --allow-empty -m 1⏎git commit --allow-empty -m 2⏎git commit --allow-empty -m 3⏎git commit --allow-empty -m 4⏎git commit --allow-empty -m 5⏎git commit --allow-empty -m 6⏎git commit --allow-empty -m 7⏎git clean -fd` | ignored | main | nothing |
| `git commit --allow-empty -m 1⏎git commit --allow-empty -m 2⏎git commit --allow-empty -m 3⏎git commit --allow-empty -m 4⏎git commit --allow-empty -m 5⏎git commit --allow-empty -m 6⏎git commit --allow-empty -m 7⏎git checkout .` | clean | main | nothing |
| `git commit --allow-empty -m 1⏎git commit --allow-empty -m 2⏎git commit --allow-empty -m 3⏎git commit --allow-empty -m 4⏎git commit --allow-empty -m 5⏎git commit --allow-empty -m 6⏎git commit --allow-empty -m 7⏎git restore .` | clean | main | nothing |
| `git pull && git clean -fdX` | unrelated untracked | main | ask |
| `git checkout other && git clean -fdX` | unrelated untracked | main | nothing |
| `git pull && git clean -f` | untracked folder | main | ask |
| `git clean -f` | shared folder | main | nothing |
| `git checkout app && git clean -f` | shared folder | main | ask |
| `git checkout app && git clean -fx` | shared folder | main | ask |
| `git checkout other && git clean -f` | shared folder | main | nothing |
| `git checkout app && git clean -f sub` | shared folder | main | nothing |
| `git merge app && git clean -f` | shared folder | main | ask |
| `git pull && git clean -f` | shared folder | main | nothing |
| `git pull origin app && git clean -f` | shared folder | main | ask |
| `git fetch && git reset --hard origin/app && git clean -f` | shared folder | main | ask |
| `git merge other && git clean -f` | shared folder | main | nothing |
| `git branch keep && git reset --hard main~1 && git clean -ffd` | submodule | main | ask |
| `git branch keep && git reset --hard main~1 && git clean -fd` | submodule | main | nothing |
| `git reset --hard other && git clean -ffd` | submodule | main | nothing |
| `git reset --hard "$COMMIT" && git clean -ffd` | submodule | main | ask |
| `git fetch && git reset --hard origin/file && git clean -ffd` | submodule in a clone | main | ask |
| `git reset --hard "$COMMIT"` | ignored | main | ask |
| `git reset --hard "$COMMIT"` | ignored | subagent | deny |
| `git reset --merge "$COMMIT"` | ignored | main | ask |
| `git switch --discard-changes "$BRANCH"` | ignored | main | ask |
| `git checkout -f "$BRANCH"` | ignored | main | ask |
| `git checkout "$BRANCH"` | ignored | main | nothing |
| `git checkout "$COMMIT" -- .` | ignored | main | ask |
| `git checkout "$COMMIT" -- sub` | ignored | main | nothing |
| `git -C "$DIR" switch other && git checkout HEAD~0 -- .` | unrelated untracked | main | ask |
| `git restore -s "$COMMIT" .` | ignored | main | ask |
| `git reset --hard main...other` | ignored | main | ask |
| `git add a.txt && git reset --hard "$COMMIT"` | ignored | main | ask |
| `git merge other && git checkout HEAD~1 -- .` | ignored | main | ask |
| `git fetch && git reset --hard origin/main` | ignored | main | nothing |
| `git reset "$COMMIT" && git checkout .` | ignored | main | ask |
| `git reset --soft "$COMMIT" && git restore .` | ignored | main | ask |
| `git checkout -f file` | tagged submodule | main | ask |
| `git branch logs main; git checkout logs x.log` | ignored in the way | main | ask |
| `git branch logs main; git checkout -f logs` | ignored in the way | main | ask |
| `git reset logs && git checkout .` | ignored in the way | main | ask |
| `git reset logs && git restore .` | ignored in the way | main | ask |
| `git reset logs && git checkout a.txt` | ignored in the way | main | nothing |
| `git reset logs; git reset HEAD~1; git checkout .` | ignored in the way | main | ask |
| `git reset logs && git reset HEAD~1 && git checkout .` | ignored in the way | main | nothing |
| `git reset --soft logs && git reset --hard main` | ignored in the way | main | ask |
| `git reset --hard logs` | gone again | main | nothing |
| `git reset --hard logs && git reset --hard HEAD~1` | gone again | main | ask |
| `git reset --hard logs && git reset --hard HEAD~2` | gone again | main | nothing |
| `git checkout logs && git checkout HEAD~1 -- notes.txt` | gone again | main | ask |
| `git checkout logs && git checkout HEAD~1 -- a.txt` | gone again | main | nothing |
| `git checkout logs; git checkout HEAD~1 -- notes.txt` | gone again | main | ask |
| `git branch later logs~1 && git reset --hard later` | gone again | main | ask |
| `git branch later logs && git reset --hard later` | gone again | main | nothing |
| `git branch later logs~1; git branch -f later main; git reset --hard later` | gone again | main | ask |
| `git branch later logs~1 && git branch -f later main && git reset --hard later` | gone again | main | nothing |
| `git branch later logs~1 && git checkout -f later` | gone again | main | ask |
| `git branch later logs~1 && git checkout later -- .` | gone again | main | ask |
| `git branch later logs~1 && git checkout later notes.txt` | gone again | main | ask |
| `git tag later logs~1 && git restore -s later .` | gone again | main | ask |
| `git branch -m logs later && git reset --hard later~1` | gone again | main | ask |
| `git add . && git commit -m "first commit" && git branch -M main && git remote add origin https://example.invalid/app.git && git push -u origin main` | no commit | main | nothing |
| `git add . && git commit -m "first commit" && git branch -M main` | no commit | subagent | nothing |
| `git add . && git commit -m first && git branch -f main` | no commit | main | nothing |
| `git add . && git commit -m first && git checkout -B main` | no commit | main | nothing |
| `git add . && git commit -m first && git switch -C main HEAD` | no commit | main | nothing |
| `git add . && git commit -m first && git checkout --orphan new && git commit -m new && git branch -M main` | no commit | main | ask |
| `git stash list && git clean -fd` | unstaged | main | nothing |
| `git stash && git clean -fd` | unstaged | main | nothing |
| `git checkout -b topic && git clean -fd` | unstaged | main | nothing |
| `git switch -c topic && git clean -fd` | new file staged | main | nothing |
| `git checkout other && git clean -fd` | staged and changed again | main | nothing |
| `git add a.txt && git clean -fd` | unstaged | main | nothing |
| `git stage a.txt && git clean -fd` | unstaged | main | nothing |
| `git pull && git clean -fd` | unstaged | main | nothing |
| `git merge other && git clean -fd` | unstaged | main | nothing |
| `git rebase --autostash other && git clean -fd` | new file staged | main | nothing |
| `git cherry-pick other && git clean -fd` | unstaged | main | nothing |
| `git revert --no-edit HEAD; git clean -fd` | unstaged | main | nothing |
| `git mv b.txt d.txt && git clean -fd` | unstaged | main | nothing |
| `git rm b.txt && git clean -fd` | unstaged | main | nothing |
| `git restore --staged --worktree b.txt && git clean -fd` | unstaged | main | nothing |
| `git clean -fd && git clean -fd` | unstaged | main | nothing |
| `git reset --soft other && git clean -fd` | unstaged | main | nothing |
| `git reset --merge && git clean -fd` | unstaged | main | nothing |
| `git clean -nd && git clean -fd` | unstaged | main | nothing |
| `git reset && git clean -fd` | new file staged | main | ask |
| `git reset --keep && git clean -fd` | new file staged | main | ask |
| `git reset draft.txt && git clean -fd` | new file staged | main | ask |
| `git restore --staged . && git clean -fd` | new file staged | main | ask |
| `git rm --cached a.txt && git clean -fd` | unstaged | main | ask |
| `git rm $OPTIONS draft.txt; git clean -fd` | new file staged | main | ask |
| `git update-index --force-remove a.txt && git clean -fd` | unstaged | main | ask |
| `git add --interactive; git clean -fd` | new file staged | main | ask |
| `git checkout -m other && git clean -fd` | new file staged | main | nothing |
| `git switch --merge other && git clean -fd` | new file staged | main | nothing |
| `git stash && git stash drop` | stash and a change | main | ask |
| `git stash && git stash drop 1` | stash and a change | main | ask |
| `git stash && git stash clear` | stash and a change | main | ask |
| `git stash && git stash apply && git stash drop` | stash and a change | main | nothing |
| `git stash && git stash apply && git stash drop 1` | stash and a change | main | ask |
| `git stash && git stash apply && git stash clear` | stash and a change | main | ask |
| `git stash && git stash pop && git stash drop` | stash and a change | main | ask |
| `git stash && git stash pop 1 && git stash drop` | stash and a change | main | ask |
| `git stash && git stash pop && git stash drop` | unstaged | main | nothing |
| `git stash && git stash apply && git stash clear` | unstaged | main | nothing |
| `git stash push a.txt && git stash push b.txt && git stash drop 1` | unstaged | main | ask |
| `git stash push a.txt && git stash push b.txt && git stash pop && git stash drop` | unstaged | main | ask |
| `git branch -m renamed && git reset --hard main` | pushed and ahead | main | ask |
| `git checkout -B topic main` | pushed and ahead | main | ask |
| `git fetch && git switch late && git reset --hard main` | clean | main | ask |
| `git fetch && git branch -D shared` | branches | main | nothing |
| `git -c fetch.prune=true fetch && git branch -D shared` | branches | main | ask |
| `git push --force-with-lease` | pushed to a fork | main | ask |
| `git push --force-with-lease` | branch pushed to a fork | main | ask |
| `git worktree remove --force ./wt/gone` | worktrees | main | ask |
| `git worktree remove Detached` | worktrees | main | ask |
| `git stash && git stash drop` | clean | main | nothing |
| `git stash --all && git stash drop` | ignored | main | ask |
| `git -C wt/both stash && git stash drop` | one worktree | main | ask |
| `git -C wt/both stash && git stash pop && git stash drop` | one worktree | main | nothing |
| `git -C "$FOLDER" stash && git stash drop` | clean | main | ask |
| `git -C no-such-folder stash; git stash drop` | clean | main | nothing |
| `git stash -u && git stash drop` | untracked and not shown | main | ask |
| `git reset HEAD~1 && git stash && git stash drop` | pushed and ahead | main | ask |
| `git reset --soft HEAD~1 && git stash && git stash clear` | pushed and ahead | main | ask |
| `git reset --soft HEAD~1 && git stash && git stash pop && git stash drop` | pushed and ahead | main | nothing |
| `git branch backup && git reset HEAD~1 && git stash && git stash drop` | pushed and ahead | main | nothing |
| `git reset --soft HEAD~1 && git stash && git stash drop` | pushed | main | nothing |
| `git rm --cached second.txt && git commit --amend --no-edit && git clean -fd` | pushed and ahead | main | ask |
| `git reset HEAD~1 -- second.txt && git commit --amend --no-edit && git clean -fd` | pushed and ahead | main | ask |
| `git rm --cached second.txt && git commit --amend --no-edit && git stash -u && git stash drop` | pushed and ahead | main | ask |
| `git branch backup && git rm --cached second.txt && git commit --amend --no-edit && git clean -fd` | pushed and ahead | main | nothing |
| `git rm --cached second.txt && git commit -m less && git clean -fd` | pushed and ahead | main | nothing |
| `git add -A && git commit --amend --no-edit && git clean -fd` | pushed and ahead | main | nothing |
| `git add -A && git commit --amend --no-edit && git stash && git stash drop` | pushed and ahead | main | nothing |
| `git rm --cached second.txt && git commit --amend --no-edit && git reset --hard` | pushed and ahead | main | nothing |
| `git checkout other && git clean -fd` | partial clone | main | ask |
| `git checkout other && git clean -fdx` | partial clone | main | nothing |
| `git checkout other && git reset --hard` | partial clone | main | nothing |
| `git clean -fd` | partial clone | main | nothing |
| `git branch -D other` | partial clone | main | ask |

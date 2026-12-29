# The guard's list

The commands Bonsai's guard knows, each with the answer it must give. The engine's tests run every row of the table, so a change to the guard changes this file too. It is the published list until the documentation holds it.

The guard knows three forms:

- `git reset --hard` destroys staged and unstaged changes to tracked files. When it moves to another commit, it also overwrites an untracked file that stands where that commit has one.
- `git clean` with force destroys untracked files, and ignored ones when it is told to take them.
- `git checkout -- <paths>` destroys unstaged changes in those paths. When it takes the paths from a commit, it destroys staged changes too, and overwrites untracked files as above. `git checkout .` is the same command: no branch's name starts with a dot.

## The answers

- **ask:** Claude Code asks the user, and the question says what would be destroyed, or why the guard cannot tell.
- **deny:** a subagent runs the command, so it is refused, whatever the repository holds. An in-process teammate counts as a subagent.
- **nothing:** the command runs as it would without the guard.

## What it does not promise

- **The guard fails open.** When the engine is missing, crashes, takes longer than two seconds or cannot write its answer, the command runs unasked.
- It reads the command, not what the command starts: a script, an alias or a `Makefile` that holds a listed form is not seen.
- It reads the repository before the command runs, so it does not see a file that an earlier part of the same command writes.
- It does not see a change to a file git was told to assume unchanged.
- It does not count commits that a reset leaves without a branch.

## The states

Each repository has one commit with `a.txt`, `b.txt`, `sub/c.txt` and a `.gitignore` that ignores `*.log`. Its branch `other` also has `new.txt`.

| State | What is in it |
| :--- | :--- |
| clean | nothing more |
| unstaged | a change to `a.txt` |
| staged | a change to `a.txt`, staged |
| untracked | a new file `new.txt` |
| untracked folder | a new file `fresh/d.txt` |
| ignored | a new file `x.log` |
| stash | a change to `a.txt`, stashed |
| unstaged, in sub | a change to `a.txt`, and the command runs in `sub` |
| untracked, in sub | a new file `new.txt`, and the command runs in `sub` |
| outside | `a.txt` and `b.txt`, and no repository |
| broken | a repository whose `HEAD` cannot be read |

## The list

`⏎` stands for a new line. "Main" is the main agent.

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
| `git -C sub clean -fd` | clean | main | ask |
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
| `git status` | unstaged | main | nothing |
| `git status` | unstaged | subagent | nothing |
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

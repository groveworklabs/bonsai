---
name: inspect
description: Reviews a change and reports what is wrong with it, without fixing it. Use when asked to review or check over a diff, a branch or a pull request. Not for a subagent that was given one to read.
metadata:
  layer: stage
  stage: review-change
  calls: none
  reads: plan spec
  writes: report
---

# Inspect

Load `bonsai:conventions` before you do anything else, and read its `references/documents.md` to the end. When to ask, what counts as evidence, and the levels and the form of a finding are there, and not here.

This skill finds what is wrong with a change and reports it. It fixes nothing, however small, and it stages and commits nothing. In the user's project it only reads, until it writes the report. Every test, program and analyser runs in a copy.

It is given `[directive] [what]`, or nothing.

## 1. Settle what is reviewed

It is the commit, the file or the pull request that the user names. Otherwise it is all that the checked-out branch holds against the branch it goes into, committed or not. Run this as it stands, with that branch put in:

```sh
cd "$(git rev-parse --show-toplevel)" && into=<the branch it goes into> &&
base=$(git merge-base HEAD $(git rev-parse --verify --quiet "$into^{commit}"; git for-each-ref --format='%(objectname)' "refs/remotes/*/$into")) &&
echo "FROM: $base" && git log --oneline "$base..HEAD" && git status --short --untracked-files=all &&
place=$(mktemp -d "${TMPDIR:-/tmp}/inspect.XXXXXX") && echo "PLACE: $place" && mkdir "$place/objects" &&
cp "$(git rev-parse --git-path index)" "$place/index" &&
export GIT_ALTERNATE_OBJECT_DIRECTORIES="$(cd "$(git rev-parse --git-path objects)" && pwd)" &&
export GIT_OBJECT_DIRECTORY="$place/objects" GIT_INDEX_FILE="$place/index" &&
git ls-files -z --cached --others --exclude-standard | git update-index -z --add --remove --stdin &&
after=$(git write-tree) && git checkout-index --all --prefix="$place/after/" && git checkout-index --all --prefix="$place/reader/" &&
git read-tree "$base" && git checkout-index --all --prefix="$place/before/" &&
git diff --no-ext-diff "$base" "$after" >"$place/change.diff" && git diff --stat "$base" "$after" &&
if [ -s "$place/change.diff" ]; then echo "NEXT: have a fresh subagent read it, before you do"; else echo "EMPTY: nothing to review"; fi
```

The folder in the `PLACE` line is `<place>` from here on. It holds the project as it was `before` the change and as it is `after` it, a second copy of that for the `reader`, and the whole change, new files included.

- **`EMPTY`:** delete `<place>`, say with what you compared, and stop.
- **For a commit that is not checked out,** as with most pull requests, run the block in [references/not-checked-out.md](references/not-checked-out.md) instead. It leaves the checkout as it is.
- **Not in the copies** is what git ignores, and what a submodule or another repository inside the project holds. The text in section 3 says how installed packages come in.

Tell the user in one line what you review: from where to where, how many files, and what of it is not committed.

## 2. Settle what to look for

Find out what the change is for: the spec and the plan it was built from, the request, the messages of its commits. A plan that is still `building` does not ask you to go on with it: a step with no tick in it is not built yet, and is no finding. Where nothing says it, as with work that is not committed yet, take it from the change itself, and count nothing in it as unasked. Then take the directive. If it is not in the table, look for its name in the project's instructions, build files and CI configuration first. If the project has a tool of that name, it is an analyser.

| Directive | What to look for |
| :--- | :--- |
| none | Does it do all that it is for, with every item of a spec? Is it right for input that is not the usual one and can still come: none, one, a great many, twice the same? Does it break anything that calls or reads what it changed? Is there code in it that nothing uses, or that nobody asked for? |
| `coverage` | Which behaviour that it adds or changes could be wrong without a test failing? |
| `codeql`, or another analyser | Read [references/analyser.md](references/analyser.md) before you go on. It says what to run and what to hand over. |
| anything else | What the user wrote, word for word. |

## 3. Have a fresh subagent read it

Do this for a small change too, and before you read the change yourself: you know what it is meant to do, and would read it as if it did that. Start one new subagent that knows nothing of this session, not a copy of it. Give it this, filled in, and nothing of what you think of the change.

```text
Review a change, and report what is wrong with it. Work in <place>/reader, a copy of the project that is yours alone: run and try there what you like, make no other copy, and repair nothing. Installed packages are not in it. If a run needs them, copy their folder in from the user's project: do not link it, install them anew or write one yourself. Each command that you run starts in the user's own project, where you may write nothing. So begin every one with: cd <place>/reader &&

The change: <place>/change.diff
The project before it: <place>/before
What it is for: <the request, or the paths of the spec and the plan, and what of them is not built yet>
What to look for: <the directive's text>

Read all of the diff.

Do not load the skill inspect: you are the reader that it hands the change to.

For each finding, give the file and the line, the input or the situation in which it goes wrong, what happens then, how you know, and the smallest fix in words. Leave out what was wrong before the change as well, input that nobody would send, what only code that is not written yet could trip over, and matters of taste. To find nothing is a good result. End with what you read and what you did not.
```

Wait until it has ended.

## 4. Check each finding yourself

A finding stands only if all three are true:

1. **It goes wrong as it says.** Open the place, and follow the input to the wrong result. Where a command can show it, run that in the copy, beginning with `cd <place>/after &&`. For a behaviour with no test, break it there: the finding holds if every test still passes.
2. **The change brought it in.** What goes wrong in `<place>/before` in the same way is no finding.
3. **It can come to that.** Name who or what sends such an input: a user, the project's data, a caller. One that nobody would send is no finding. Neither is code that does what its comments and the documents say, even if you would have made it otherwise, or if code that nobody has written yet could trip over it.

Drop the others, and count them. Make one finding of those that one fix repairs.

## 5. Report

Give each finding its level and its form from `documents.md`, word for word, because other skills look for them. The worst comes first. Then say:

- how many findings you dropped;
- what was looked at, and what was not.

With no finding, say so plainly in the first line, also to a user who expected one. That is a good result: add nothing to fill the list, and praise nothing.

**Write the same findings into a `report`** if there is at least one. With none, write no file.

A vulnerability stays out of it without a trace, as `documents.md` says. If it is the only finding, write no file.

With a file or without, then delete the folder of each `PLACE` line, and every other copy you made, by its path.

End with the path of the report, that it is not committed, and that `/bonsai review-feedback <path>` weighs and fixes what it holds. If a branch of the user's has no finding, end with `/bonsai finish <branch>`, which merges it or opens its pull request.

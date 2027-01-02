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
cd "$(git rev-parse --show-toplevel)" &&
base=$(git merge-base HEAD <the branch it goes into>) &&
place=$(mktemp -d "${TMPDIR:-/tmp}/inspect.XXXXXX") && mkdir "$place/before" "$place/after" &&
git archive "$base" | tar -xf - -C "$place/before" &&
git ls-files -z --cached --others --exclude-standard | tar -cf - --null -T - | tar -xf - -C "$place/after" &&
cp -R "$place/after" "$place/reader" &&
cp "$(git rev-parse --git-path index)" "$place/index" &&
GIT_INDEX_FILE="$place/index" git add --intent-to-add . &&
GIT_INDEX_FILE="$place/index" git diff "$base" >"$place/change.diff" &&
GIT_INDEX_FILE="$place/index" git diff --stat "$base" &&
git log --oneline "$base"..HEAD && git status --short --untracked-files=all &&
echo "PLACE: $place" &&
if [ -s "$place/change.diff" ]; then echo "NEXT: have a fresh subagent read it, before you do"; else echo "EMPTY: nothing to review"; fi
```

It copies the project into a new temporary folder, as it was before the change and as it is after it, and writes the whole change beside the copies, new files included.

- **`EMPTY`:** say so, with what you compared, and stop.
- **For a commit that is not checked out,** as with most pull requests, leave the checkout as it is. Fill `after` with `git archive <commit>`, as `before` is filled, and take the change from `git diff <base> <commit>`. Read a pull request with the tool the project has for it.
- **What git ignores is not in the copies.** If a test needs installed packages, link their folder into the copy.

Tell the user in one line what you review: from where to where, how many files, and what of it is not committed.

## 2. Settle what to look for

Find out what the change is for: the spec and the plan it was built from, the request, the messages of its commits. A plan that is still `building` does not ask you to go on with it: a step with no tick in it is not built yet, and is no finding. Where nothing says it, as with work that is not committed yet, take it from the change itself, and count nothing in it as unasked. Then take the directive. If it is not in the table, look for its name in the project's instructions, build files and CI configuration first. If the project has a tool of that name, it is an analyser.

| Directive | What to look for |
| :--- | :--- |
| none | Does it do all that it is for, with every item of a spec? Is it right for input that is not the usual one and can still come: none, one, a great many, twice the same? Does it break anything that calls or reads what it changed? Is there code in it that nothing uses, or that nobody asked for? |
| `coverage` | Which behaviour that it adds or changes could be wrong without a test failing? Break each one in turn to find out: a test can run a line and not hold it. |
| `codeql`, or another analyser | Read [references/analyser.md](references/analyser.md) before you go on. It says what to run and what to hand over. |
| anything else | What the user wrote, word for word. |

## 3. Have a fresh subagent read it

Do this for a small change too, and before you read the change yourself: you know what it is meant to do, and would read it as if it did that. Start one new subagent that knows nothing of this session, not a copy of it. Give it this, filled in, and nothing of what you think of the change.

```text
Review a change, and report what is wrong with it. Work in <place>/reader, a copy of the project that is yours alone: run and try there what you like, make no other copy, and repair nothing. Each command that you run starts in the user's own project, where you may write nothing. So begin every one with: cd <place>/reader &&

The change: <place>/change.diff
The project before it: <place>/before
What it is for: <the request, or the paths of the spec and the plan, and what of them is not built yet>
What to look for: <the directive's text>

Read all of the diff. Then search the project for everything that calls or reads what it changed, and open that too: a fault is often in a file that the diff does not show.

Do not load the skill inspect: you are the reader that it hands the change to.

For each finding, give the file and the line, the input or the situation in which it goes wrong, what happens then, how you know, and the smallest fix in words. Leave out what was wrong before the change as well, input that nobody would send, and matters of taste. To find nothing is a good result. End with what you read and what you did not.
```

Wait until it has ended.

## 4. Check each finding yourself

A finding stands only if all three are true:

1. **It goes wrong as it says.** Open the place, and follow the input to the wrong result. Where a command can show it, run that in the copy, beginning with `cd <place>/after &&`. For a behaviour with no test, break it there: the finding holds if every test still passes.
2. **The change brought it in.** What goes wrong in `<place>/before` in the same way is no finding.
3. **It can come to that.** Name who or what sends such an input: a user, the project's data, a caller. One that nobody would send is no finding. Neither is a design that works and that you would have made otherwise, even if you can think of later code that it would trip.

Drop the others, and count them. Make one finding of those that one fix repairs.

## 5. Report

Give each finding its level and its form from `documents.md`, word for word, because other skills look for them. The worst comes first. Then say:

- how many findings you dropped;
- what was looked at, and what was not.

With no finding, say so plainly in the first line, also to a user who expected one. That is a good result: add nothing to fill the list, and praise nothing.

**Write the same findings into a `report`** if there is at least one. With none, write no file.

**A vulnerability stays out of that file,** which is committed and may be public. That is a fault that someone could use against the people who run or use the program. Put it only into your reply, say why, and ask where it should go. Leave no hint of it in the file, not even that something was left out. If it is the only finding, write no file.

End with the path of the report, that it is not committed, and that `/bonsai review-feedback <path>` weighs and fixes what it holds.

---
name: diagnose
description: Finds the root cause of a bug. Use whenever something fails or gives a wrong result, to find out why as well as to fix it, and load it before you look at the code, however obvious the cause seems.
metadata:
  layer: technique
  stage: debug
  calls: none
  reads: none
  writes: report
---

# Diagnose

Load `bonsai:conventions` before you do anything else. The rules on when to stop, on how to ask and on the form of a report are there, and not here.

This skill ends with a cause that has been shown. The fix comes after it, and is no part of it. It makes no commit.

## 1. See it fail

- Run what fails, and keep the output. Then find the smallest command that still fails in the same way: one test, one input, one call.
- Read the whole error from its first line. The first error is often the cause of the ones below it.
- Look at what changed: `git log` and `git diff` for the files involved, and the versions, settings and data they use.

If it does not fail for you, say so. Tell the user what differs between their run and yours, and ask for what is missing. Name no cause for a failure you have not seen: the same error from an input you made up is an idea, and no more.

## 2. Test one idea at a time

1. **State the idea** in one line: what causes the failure, and how.
2. **Say what you expect to see** if it is true, and what if it is not, before you run anything.
3. **Run the smallest experiment** that tells the two apart. Print a value or call one function before you change anything. Where code or data has to change, change a copy in a temporary folder if the failure shows there too.
4. **Take the experiment's change out again** before the next idea, and only what the experiment put in. Undo your own edit; do not use git for it, which would also take back changes that are not committed yet.
5. **Say what you saw,** and whether the idea stands or is ruled out.

Follow a wrong value back, from where it shows to where it was made.

## 3. Name the cause

Call it the cause only when you can switch the failure on and off with it, and with nothing else. Run the same command twice: with the cause there, and with the cause gone, by an experiment as in section 2. Show both outputs. Until you have them, it is an idea, and you do not call it the cause.

Before that, write no fix, not even one of a single character, and go on to no other skill. Reading the code does not replace the second run, and neither does the fix passing its test. A guard where the error shows, a retry or a longer timeout is no fix at all.

## 4. When the cause is not found

When three ideas have been ruled out, the user's own included, stop. Do not try a fourth: what you think of next goes into the report as still possible. Stop sooner if nothing is left that you can test.

1. Write the report described below.
2. Show the user the smallest command that fails, each idea with the output that ruled it out, and what is still possible.
3. Ask how to go on.

## 5. Hand it over

End with:

- the cause, in one sentence, and the two outputs that show it;
- where the fix belongs: the file and line where the fault starts, not where it shows, and any other place with the same fault;
- the test that would hold it: its input, and what it checks;
- what you did not check.

That is the end of this skill, and not always the end of the work. If the user asked for the fix as well, go on to it now without asking again, and start with that test.

## The report

Write a `report` when the user asks for one, or when you stop by section 4. For any other bug, write none.

Its place, its header and its form are in the conventions and in their reference on documents: read both before you write it. It holds the failing command, each idea with its evidence, and what is still open.

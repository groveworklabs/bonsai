---
name: test-first
description: Writes a failing test before the code that makes it pass. Use whenever you add or change what code does, fix a bug or write a test for code that is there already, and load it before you edit.
metadata:
  layer: technique
  stage: none
  calls: none
  reads: none
  writes: none
---

# Test first

Load `bonsai:conventions` before you do anything else. The rules on when to ask and on what counts as evidence are there, and not here.

This skill takes a change from a failing test to code that passes it, one behaviour at a time. It makes no commit.

A test shows something only once you have seen it fail for want of the code.

## Before the first test

Find out how this project tests, from its instructions, its build files and the tests nearest to the code:

- the command that runs everything, and the one that runs a single test or file;
- where a test for this code belongs;
- how the tests beside it are named and how they set up their data.

Run the tests nearest to the change once. If one fails already, tell the user which, and keep it apart from your own.

## For each behaviour

1. **Write one test for it, and leave the code alone.** Call the code the way its callers do, and check one result. Name the test after the behaviour.
2. **Run it and read why it fails.** The line that fails has to be the test's own check of the result. A typo, a bad import, missing set-up or a name that does not exist yet is another failure: correct the test, or add the name with a body that does nothing, and run it again. If the test passes, either the behaviour is there already or the test does not reach it. Find out which before you go on.
3. **Quote the line that shows the failure,** before you write the code.
4. **Write the least code that passes.** Do not bend the test to fit the code. If the test turns out to be wrong, correct it and see it fail once more.
5. **Run it again, with the tests around it.** Then tidy up what you wrote, and run them after that too.

Go on to the next behaviour only when these pass.

For a bug, the first test does what the user did, and fails with what the user saw. A test that fails in some other way has found something else.

## When the code was there first

Keep the code. Never delete it to write it again.

1. Write the test and see it pass.
2. Break only the line that the test covers, by an edit, and see the test fail.
3. Put the line back by undoing that edit, not with git: git would also take back changes that are not committed yet. Run the test again.

If the test still passed in step 2, it does not cover that line. Correct the test.

## Where a test does not fit

Say in one line that you wrote none and why, and do this instead:

| What changes | Instead |
| :--- | :--- |
| Configuration or a build file | Run what reads it, and look for the difference in what it prints |
| Prose | Run the project's checks on documents, if it has any |
| How something looks | Tell the user which page or screen to open, and what they should see |
| A throwaway | Run it once |

What to do in a project with no tests is in the standing rules.

## At the end

For each behaviour, give the test's name, the line it failed with, and the line that shows it passing.

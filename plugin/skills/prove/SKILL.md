---
name: prove
description: Proves that work is done. Use before you call a feature, a fix or a plan's step finished, and whenever you write or confirm that something is passing or ready, as in a pull request.
metadata:
  layer: technique
  stage: verify
  calls: none
  reads: none
  writes: none
---

# Prove

Load `bonsai:conventions` before you do anything else. The rules on when to ask, on what counts as proof, on a private value that a command prints and on what was not checked are there, and not here.

This skill is the way to get the proof. It changes no code and makes no commit.

## 1. List the claims

Write down each thing you are about to say that could be false, one on a line. Look for them in:

- your own words: "fixed", "all tests pass", "nothing else changed", "works with an empty file";
- what the user asked you to write or confirm, which is a claim until you have checked it;
- what a plan, a commit message or an earlier message says;
- the request itself: each thing it asked for is a claim that it is there.

"It works" is several claims. Split it into what it does.

## 2. Choose a command for each

For each thing that the program is said to do, start the program itself, the way its user does, with the very input that the claim names. Do so also when a test of it passes: a test often calls only the function that changed, and the program around it can still fail.

| Claim | What shows it | What does not |
| :--- | :--- | :--- |
| All tests pass | The command that runs all of them | One file's tests |
| The bug is fixed | The program, started with the input that failed, now gives the right result | The new code being there, or a test that passes |
| It builds | The build | The linter |
| Nothing else changed | `git status --short` and `git diff --stat` | What you remember |

## 3. Run it now, and read all of it

- Run it so that you see its own exit code. After `| tail` you see the exit code of `tail`.
- Read to the end, also above a line that says it went well: tests that were skipped or not found, warnings, an error the command went on after.
- Count the tests that ran, and compare that with the tests there are. Many tools exit with success when they find no test, or miss a whole file.

## 4. Show it

Give each claim a row:

| Claim | Command | What it printed |
| :--- | :--- | :--- |
| All tests pass | `npm test` | `Tests: 41 passed, 41 total` |

## When something fails

Say that first. Take back the claim, and every claim that rests on it. Do not repair it here, and never without a word.

- **If you were asked to check, to confirm or to write about the work,** end with the failure and change no code. If a text was asked for, still write it, with what is true and what you did not check.
- **If the work itself is yours to finish,** say that it failed, leave this skill and go back to the work. After the last change, start again at step 1.

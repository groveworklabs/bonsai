---
name: prove
description: Proves that work is done. Load it at the end of every change you make, before you say so, and whenever you write or confirm that something is finished, passing or ready, as in a pull request.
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
- what a plan, a commit message, a subagent or an earlier message says;
- the request itself: each thing it asked for is a claim that it is there.

"It works" is several claims. Split it into what it does.

## 2. Choose a command for each

Ask what the command would print if the claim were false. If that is the same as when it is true, choose another.

Run what the user runs, from start to end. The function that changed can be right by itself while the program around it still fails.

| Claim | What shows it | What does not |
| :--- | :--- | :--- |
| All tests pass | The command that runs all of them | One file's tests, or a run from before the last edit |
| The bug is fixed | The steps that showed the bug, now with the right result | The new code being there, or a call of the changed function alone |
| It handles a case | A test or a run with that very case | Passing tests, none of which has that case |
| It builds | The build | The linter |
| Nothing else changed | `git status --short` and `git diff --stat` | What you remember |

## 3. Run it now, and read all of it

- Run it so that you see its own exit code. After `| tail` you see the exit code of `tail`.
- Read to the end, also above a line that says it went well: tests that were skipped or not found, warnings, an error the command went on after.
- Count. A run of no tests exits with success in many tools, and shows nothing.

## 4. Show it

Put claim, command and deciding line together:

| Claim | Command | What it printed |
| :--- | :--- | :--- |
| All tests pass | `npm test` | `Tests: 41 passed, 41 total` |

Below it, list the claims that no command can show, each with what the user has to open and what they should see there.

## When something fails

Say that first, with the line that shows it. Take back the claim, and every claim that rests on it. Do not repair it here, and never without a word.

- **If you were asked to check, to confirm or to write about the work,** end with the failure and change no code. If a text was asked for, still write it, with what is true and not what you were asked to say.
- **If the work itself is yours to finish,** say that it failed, leave this skill and go back to the work. After the last change, start again at step 1.

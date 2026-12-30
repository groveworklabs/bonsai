---
name: grow
description: Builds an approved plan step by step into tested, committed code, or resumes one. Use when the user asks to build, carry out or go on with a plan. Not for a subagent that was given one step of it.
metadata:
  layer: loop
  stage: implement
  calls: worktree test-first prune prove commit diagnose
  reads: plan
  writes: plan
---

# Grow

Load `bonsai:conventions` before you do anything else, and read its `references/documents.md` to the end. How a plan is started, resumed, ticked, stopped and changed is there, and not here.

This skill builds a plan on a branch of its own, one tested and committed step after the other. The plan has made the decisions. What it leaves open is the user's to decide, and not yours.

## 1. Find the plan

It is the one you were given, or else the one whose status is `approved` or `building`. If there are several, ask which. Take its latest copy, as `documents.md` says, and read all of that one.

- **A `draft` is not built,** also when the user asks you to build it: they may not know that it is one. Ask for their approval in section 3.
- **A plan in another format,** such as the user's own list, you first write anew in Bonsai's, as a `draft` whose `from` names the original. Leave the original as it is. Put the whole new plan into your reply, not only a summary of it, and ask for approval in section 3.
- **`done` or `dropped`:** say so, and stop.

## 2. Check all of it against the code

If that copy is `building`, first switch to its branch as `documents.md` says. That needs no question: the code is there, and the plan has settled where to build. Otherwise make no branch and change no line yet.

Go through every step that has no tick. Open each file that it names and all that its proof runs, and note everything that does not fit:

- a file that is `changed` or `removed` and is not there, or `new` and is there already;
- a name that something else has already, or a step whose change is there already;
- a step that needs a later one, or a file or a decision that it does not name;
- a proof that cannot run, that passes without the step, or that cannot come out as it says. Work out every value that it expects with a command, from the project's own data: by eye, a wrong one looks right;
- a proof whose run would change the user's data or reach other people;
- a file that a step changes and that holds changes which are not committed.

## 3. Ask once

Ask all that is open in one message:

1. **What does not fit,** all of it, each with its options, the approval if the plan is a `draft`, and any `Question:` that the plan still holds. If the plan is `building`, write each new question into the plan first and commit it, as in section 6: another session has to see it too.
2. **Where to build,** if the user has not said it and the plan names no branch: in this checkout, or in a worktree. Recommend the worktree if the checkout holds changes that are not committed, and otherwise the checkout. Name the new branch, and the branch and commit it starts from.
3. **Who builds,** if neither the user nor the plan has said it: you, or a subagent for each step, one after the other. Recommend yourself for up to five steps, and subagents for more, because each starts with nothing else in mind.

What the request says, such as "in this checkout" or "with subagents", or what the plan says or shows in an example, is settled: do not have it confirmed. With nothing open, ask nothing and go on.

Otherwise end here, with the questions. Build no step before the answer, not even one that fits, because the answer can change it as well. After the answer, change the plan by it.

## 4. Start

Do what `documents.md` says. For a worktree, load `bonsai:worktree` and give it the branch and the commit to start from.

The first commit also adds a line that says who builds, such as "A subagent builds each step.", so that no later session asks again. It goes under `## Decisions`, which you add if the plan has none.

## 5. Build one step

Take the first step with no tick, and finish it before you look at the next. One that you find half done goes through every point as well. A skill that is still in view need not be loaded again.

1. Load `bonsai:test-first`, and make the step's change. With subagents, follow [references/subagents.md](references/subagents.md) for this point and the next.
2. Load `bonsai:prune`, with the step as its scope.
3. Load `bonsai:prove`, and run the step's own proof as the plan words it. If the user has to see it, tell them what to open and what they should see, and wait.
4. In the last step, run the proof of every other step again. Do not ask the user to look at anything twice: say at the end that it was not checked again.
5. Tick the step in the plan. In the last step, set `done` as well.
6. Load `bonsai:commit`, and name the step and its files, with the plan among them.
7. Tell the user in one line: the step, its commit, and what the proof printed. Then take the next step, without asking.

When anything fails on the way, load `bonsai:diagnose` first. Then repair the cause in the files that the step names.

## 6. Stop when it does not fit

A step can turn out not to fit when you are in the middle of it. Then stop, as the conventions say, and also when three ideas have not found the cause of a failure.

1. Leave the step's unfinished code where it is, not committed.
2. Write the `Question:` line under the step, and commit the plan alone.
3. End with the question, and name the files that hold unfinished work.

When a skill that you loaded ends with a question of its own, pass it on and wait. Until it is answered the step is not done, and no other step starts.

## 7. At the end

Merge nothing, push nothing, leave the checkout on the branch, and tell the user:

- the branch, and that it is neither merged nor pushed;
- each step with its commit, and what its proof printed;
- what was not checked, and that nobody but you has reviewed the code;
- if you made a worktree: its path, and that they can ask you to remove it once the branch is merged. Leave it there, and ask nothing about it.

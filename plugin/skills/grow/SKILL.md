---
name: grow
description: Builds an approved plan step by step into tested, committed code, or resumes one. Use when the user asks to build, carry out or go on with a plan. Not for a subagent that was given one step of it.
metadata:
  layer: loop
  stage: implement
  calls: worktree test-first prune prove commit diagnose
  reads: plan spec
  writes: plan
---

# Grow

Load `bonsai:conventions` before you do anything else, and read its `references/documents.md` to the end. How a plan is approved, started, resumed, ticked, stopped and changed is there.

Build the plan on a branch of its own. It has made the decisions, and what it leaves open is the user's to decide.

## 1. Find the plan

It is the one you were given, or else the one whose status is `approved` or `building`. If there are several, ask which. Look for its latest copy on every branch, as `documents.md` says, and read all of it. If no branch has a plan, say so, name `/bonsai sprout`, and stop.

- **A `draft` is not built,** also when the user asks for it: they may not know that it is one. Ask for their approval in section 3.
- **A spec, or an idea without steps, is no plan,** also when the user says to go ahead: they have not seen how it would be built. Write none, and load no skill that writes one. Say that `/bonsai sprout <file>` makes the plan with them, and stop.
- **A plan in another format,** such as the user's own list, you first write anew in Bonsai's, as a `draft` whose `from` names the original. Leave the original as it is, and out of every commit. Ask for its approval in section 3, as `documents.md` says.
- **`done` or `dropped`:** say so, and stop.

## 2. Check all of it against the code

If that copy is `building`, first switch to its branch as `documents.md` says. That needs no question: the plan has settled where to build. Otherwise make no branch and change no line yet.

Go through every step with no tick. Open each file it names and all that its proof runs, and note all that does not fit:

- a `draft` of the spec that `from` names: it was changed after the plan, or never approved. They can settle it first with `/bonsai spec <file>`, or have the plan built as it stands;
- a file that is `changed` or `removed` and is not there, or `new` and is there already;
- a name that something else has already, or a step whose change is there already;
- a step that needs a later one, or a file or a decision that it does not name;
- a proof that cannot run, that passes without the step, or that cannot come out as it says. Work out every value it expects with a command, from the project's own data: by eye, a wrong one looks right;
- a proof whose run would change the user's data or reach other people;
- a file that a step changes and that holds uncommitted changes.

If the plan is `building`, write what does not fit into it as a `Question:` and commit that before you ask, as in section 6: another session has to see it too.

## 3. Ask once

Write one message, with these points in this order:

1. **What is settled,** and by which of the user's words, such as: You said "here", so I build in this checkout. Go by their own message, not by what this skill was given of it: "here" or "in this checkout" settles where, "yourself" or "with subagents" settles who, whatever the checkout holds. What the plan says or shows in an example is settled too. Do not ask about that, nor recommend something else.
2. **What does not fit,** all of it, each with its options, and any `Question:` still in the plan. If the plan is a `draft`, show its whole text here and ask for the approval, also while such points are open.
3. **Where to build,** if point 1 leaves it open and the plan names no branch: in this checkout, or in a worktree. Recommend the worktree if the checkout holds uncommitted changes, and otherwise the checkout. Name the new branch, and the commit it starts from.
4. **Who builds,** if point 1 leaves it open: you, or a subagent for each step, one after the other. Recommend yourself for up to five steps, and subagents for more, because each starts fresh.

If only point 1 is left, go on. Otherwise end here. Build no step before the answer, not even one that fits, because the answer can change it too. After the answer, change the plan by it. What an option that you showed here changes needs no second approval.

## 4. Start

Do what `documents.md` says. For a worktree, load `bonsai:worktree` and give it the branch and the commit to start from.

The first commit also says under `## Decisions` who builds, such as "A subagent builds each step.", so that no later session asks again. Add that heading if the plan has none.

## 5. Build one step

Take the first step with no tick, and finish it before you look at the next. A half-done one goes through every point as well. A skill still in view need not be loaded again.

1. Load `bonsai:test-first`, and make the step's change. With subagents, follow [references/subagents.md](references/subagents.md) for this point and the next.
2. Load `bonsai:prune`, with the step as its scope.
3. Load `bonsai:prove`, and run the step's own proof as the plan words it. If the user has to see it, tell them what to open and what they should see, and wait.
4. In the last step, before you tick it, run the proof of every other step again. Do not ask the user to look at anything twice: say at the end that it was not checked again.
5. Tick the step in the plan. In the last step, set `done` as well.
6. Load `bonsai:commit`, and name the step and its files, with the plan among them.
7. Tell the user in one line: the step, its commit, and what the proof printed. Then take the next step, without asking.

When anything fails, load `bonsai:diagnose` first. Then repair the cause in the files that the step names.

## 6. Stop when it does not fit

A step can turn out not to fit halfway. Then stop, as the conventions say, and also when three ideas have not found the cause of a failure.

1. Leave the step's unfinished code where it is, not committed.
2. Write the `Question:` line under the step, and commit the plan, with the report if `diagnose` wrote one, and nothing else.
3. End with the question, and name the files that hold unfinished work.

When a loaded skill ends with a question of its own, pass it on and wait. No other step starts before the answer.

## 7. At the end

Merge nothing, push nothing, leave the checkout on the branch, and tell the user:

- the branch, and that it is neither merged nor pushed;
- each step with its commit, and what its proof printed;
- what was not checked;
- if you made a worktree: its path, and that `/bonsai finish` asks about it, and about old copies of the plan that are in the way of a merge. Leave it there, and ask nothing.

Then name what comes next. Your reply ends with both of these commands, for this branch:

```markdown
**Next:** `/bonsai inspect feat/csv-export`, because nobody but this session has seen the code: a fresh reader looks for what is wrong with it.

After that, `/bonsai finish feat/csv-export` merges the branch, opens a pull request, keeps it or discards it.
```

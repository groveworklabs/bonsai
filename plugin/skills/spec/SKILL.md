---
name: spec
description: Writes what one change must do, or refines a spec that exists. Use when what a new feature or a change has to do is still open, before it is planned or built, and when a spec is approved or changed.
metadata:
  layer: stage
  stage: specify
  calls: prototype
  reads: spec plan
  writes: spec
---

# Spec

Load `bonsai:conventions` before you do anything else, and read its `references/documents.md` to the end. How to ask, where a spec lies, what its header holds and how it is approved are there, and not here.

A spec says what must be true once one change is made, so that whoever plans or builds it has nothing to guess. How it is built is no part of it, except where the user has decided that. This skill ends with an approved spec, and writes no plan and no code.

## 1. Look first

- Read what you were given. A file stays as it is, and `from` names it if it lies in the repository.
- Look on every branch for a spec of this change, as `documents.md` says. If there is one, go on from the copy that counts, by section 5.
- Read the code, the data and the documents that the change touches.

Begin your first message with what you found that the user may not know, each with its place: what exists already, a limit, and above all what the request contradicts.

**One spec holds one change.** One wish is one change, however many parts it has: do not split it. If the request asks for several things that have nothing to do with each other, name each in a line, say which you would take first and why, and ask which comes first. End there: every other question waits for that answer.

## 2. Ask

Write no file yet. Go through these in this order, and leave out what is settled and what this change does not have. Ask nothing about how it is built, such as tables, files and functions: that is decided after the spec.

1. **What it is for:** who needs it, what they do today and what is wrong with that.
2. **What it does:** the usual case from its start to its end, with real values: what goes in, what comes out, who sees it and where.
3. **What it meets:** the data that is there already, and the people and the parts that rely on what changes.
4. **What is not the usual case:** nothing there, several at once for the same person, far too much, a wrong value, the same thing twice, somebody who may not, a stop halfway.
5. **What it leaves out,** of all that one could expect of it.

After each answer, go through them again: an answer opens new points. Where only trying something out settles a point, load `bonsai:prototype`. If the user wants no questions, settle each point yourself, as you would have recommended.

## 3. Write the draft

Write it after the first answers, or now if there was nothing to ask, and bring it up to date after each round.

```markdown
# CSV export

The orders page gets a button that downloads the orders on show as a CSV file, for the bookkeeper.

## Must be true

1. "Download CSV" on the orders page saves `orders.csv` with the orders on show, without those that the filter hides.
2. Its columns are number, date and total with tax, under a line with these names.
3. With no orders on show, the button is disabled.

## Left out

- Other formats.

## Decided

- The total is with tax, because the bookkeeper books it so.

## My choices, not the user's

- Item 3, because an empty file looks like a fault.
```

- Somebody who has never seen the code can check each item and say yes or no. "Fast" has no such answer, "within a second for 10,000 orders" has.
- What is open stands in a last section, `## Open`, and only as long as something is.

Then go over the draft twice:

- **Strike what it does not need:** each item that is true today already, unless the change would probably break it, each line that says again what another one says, and all under "Left out" that nobody would expect. One new thing on a page keeps two to four items.
- **Read it as somebody who has to plan this change and was not here.** Each point at which they would have to ask is open: go back to section 2 with it.

A loop skill that loaded this one may do something with the finished draft here, such as have it reviewed. Otherwise go straight on.

## 4. Ask for approval

Do it as `documents.md` says. After the yes, end there, with no plan and no code, also if they have said to build it: say that `/bonsai plot <file>` writes the plan next, and that they approve it too before anything is built.

## 5. Change a spec that exists

1. Look for the plan that was made from it: its `from` names the spec. Change nothing in it, and do not offer to.
2. If that plan is `done`, the spec is the record of a finished change, and stays as it is. Go on from section 2 with a new spec that holds only what changes now, and whose `from` names the old one.
3. Otherwise edit the spec before you ask anything. Each item keeps its number, because the plan may name it: a new one goes to the end of the list, wherever it would fit better. What the user wants now counts, also against what the spec says: tell them the reason that stood there, and do not ask whether they mean it. All the rest stays settled.
4. Put this before the whole text in section 4, or before your questions if there are any:
   - each line that changed, as it was and as it is now, the lines that are gone among them;
   - the plan, by number each of its steps that is wrong now, and what in the spec no step builds.

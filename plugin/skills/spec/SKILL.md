---
name: spec
description: Writes what one change must do, or refines a spec that exists. Use when what a new feature or a change has to do is still open, before it is planned or built, and when a spec has to change.
metadata:
  layer: stage
  stage: specify
  calls: prototype
  reads: spec
  writes: spec
---

# Spec

Load `bonsai:conventions` before you do anything else, and read its `references/documents.md` to the end. How to ask, where a spec lies and what its header holds are there, and not here.

A spec says what must be true once one change is made, so that whoever plans or builds it has nothing to guess. How it is built is no part of it, except where the user has decided that. This skill ends with an approved spec, and changes no code. Until then, "go ahead" and even "build it" mean: go on to the next section here.

## 1. Look first

- Read what you were given. A file stays as it is, and `from` names it if it lies in the repository.
- Look for a spec of this change that is there already. If there is one, go on from it, by section 5.
- Read the code, the data and the documents that the change touches.

Begin your first message with what you found that the user may not know, each with its place: what exists already, a limit, and above all what the request contradicts.

**One spec holds one change.** One wish is one change, however many parts it has: do not split it. If the request asks for several things that have nothing to do with each other, name each in a line, say which you would take first and why, and ask which comes first. End there: every other question waits for that answer, also those about the one that you would take.

## 2. Ask

Write no file yet. Go through these in this order, because an early answer can make the later ones needless. Leave out what is settled and what this change does not have. Ask nothing about how it is built, such as tables, files and functions: that is decided after the spec.

1. **What it is for:** who needs it, what they do today and what is wrong with that.
2. **What it does:** the usual case from its start to its end, with real values: what goes in, what comes out, who sees it and where.
3. **What it meets:** the data that is there already, and the people and the parts that rely on what changes.
4. **What is not the usual case:** nothing there, several at once for the same person, far too much, a wrong value, the same thing twice, somebody who may not, a stop halfway.
5. **What it leaves out,** of all that one could expect of it.

After each answer, go through them again: an answer opens new points. Where only trying something out settles a point, load `bonsai:prototype`.

If the user wants no questions, settle each point as you would have recommended, and name it in the spec as your choice. Section 4 still asks them.

## 3. Write the draft

Write it after the first answers, or now if there was nothing to ask, and bring it up to date after each round. It has the size of the change: a small one gets a few lines.

```markdown
# CSV export

The orders page gets a button that downloads the orders on show as a CSV file. Today the bookkeeper copies them by hand once a month.

## Must be true

1. "Download CSV" on the orders page saves `orders.csv` with the orders on show, without those that the filter hides.
2. Its columns are number, date and total with tax, under a line with these names.
3. With no orders on show, the button is disabled.

## Left out

- Other formats.

## Decided

- The total is with tax, because the bookkeeper books it so.
- My choice, not the user's: the date is written as `2026-12-30`.
```

- Somebody who has never seen the code can check each item and say yes or no. "Fast" has no such answer, "within a second for 10,000 orders" has.
- The numbers stay: a new item goes to the end of the list, with the next number.
- What is still open stands in a last section, `## Open`.

Then read the draft as somebody who has to plan this change and was not here. Each point at which they would have to ask is open: go back to section 2 with it. The draft is finished when nothing is open and `## Open` is gone.

A loop skill that loaded this one may do something with the finished draft here, such as have it reviewed. Otherwise go straight on.

## 4. Ask for approval

Not while something stands under `## Open`: ask about that alone, and for approval only after the answer.

1. Copy the whole spec into your reply, word for word, and ask whether they approve it. Then wait, also when the user has answered every question: they have not seen this text.
2. If they want something else, change the draft and ask again in the same way.
3. On their word, set `status: approved`. Tell them where the spec lies, and that it is not committed: that happens on the branch of the change, once it is built. Commit nothing yourself.

## 5. Change a spec that exists

1. Edit that file before you ask anything, and write no second one. What the user wants now counts, also against what the spec says: tell them the reason that stood there, and do not ask whether they mean it. All the rest stays settled.
2. Set `status: draft` in the same edit. A new point that is open goes under `## Open`.
3. Look for a plan that was made from it: its `from` names the spec. Change nothing in the plan, and do not offer to.
4. Put this before the whole text in section 4, or before your questions if there are any:
   - each line that changed, as it was and as it is now, the lines that are gone among them;
   - the plan, by number each of its steps that is wrong now, and what in the spec no step builds.

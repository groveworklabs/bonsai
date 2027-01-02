---
name: architecture
description: Weighs the ways to build something, and records the user's decision. Use when asked how to build, store, send or connect something, even as a mere question, or when more than one design would work.
metadata:
  layer: stage
  stage: system-design
  calls: prototype
  reads: spec decision-record
  writes: decision-record
---

# Architecture

Load `bonsai:conventions` before you do anything else, and read its `references/documents.md` to the end. How to ask, where a record lies and what its header holds are there, and not here.

This skill settles one question about how the system is built. You work out the ways, and the user decides between them. It ends with an approved record, and changes no code. Until then, "yes", "go ahead" and even "build it" mean: go on to the next section here. Tell the user what has to be decided before it can be built.

## 1. Look first

- Read every decision record, and the project's own, which may lie elsewhere, such as in `docs/adr/`.
- Read the spec, if there is one, the code that the question touches, and what it runs on.
- If a record answers this question already, a changed detail is changed in that file: set it to `draft` in the same edit, and go to section 5. A different decision gets a record of its own, which replaces the old one.

**Then look for the obvious way, before you ask anything.** If the project already does a thing of the same kind, such as keeping a similar value or making a similar call, the new one goes the same way and nothing is in question. Say so in a few lines, name the place that shows it, and stop: no questions, no ways and no record.

Otherwise write the question down in one line. If the user asks how something works that is not there yet, the question is how it will be built: say that it is missing, and go on. If there are several questions, take the one that the others hang on.

## 2. Ask

Find out what tells the ways apart, in this order, because an early answer can rule out a way. Leave out what is settled and what would change nothing.

1. **What it has to do:** how much, how often and how fast, today and as far ahead as the user can see.
2. **What must not happen:** what it costs when data is lost, when a part stands still, when something is done twice.
3. **What it has to fit into:** where it runs, who looks after it, and what may be added: a dependency, a service, money.
4. **What is likely to change,** and what would then be hard to undo.

After each answer, go through them again. Where only trying something out settles a point, load `bonsai:prototype`. When nothing is open, go on to section 3, also when the answers seem to leave one way: the user has not seen the ways yet.

## 3. Show the ways

Show two or three ways that would really work here. One of them is the simplest that fits, with the least code and the fewest new parts. Give for each:

- **How it works:** its parts, where they go in this project, and what passes between them.
- **What it costs here:** what has to be written, added and run, which code has to change, and what it makes harder later.
- **When it stops being enough.**

If a way goes against an earlier decision, name that record and what it says, and ask whether it is to be replaced.

Recommend one, with the reason from the user's own answers. Then ask, and wait, however clear it looks: write no record before the user has chosen. If they choose something else, work that out in the same way first.

If the user had decided before this skill started, show no ways. Say what the decision breaks, if it does, and go on.

## 4. Write the draft

Start here only once the user has chosen from the ways that you showed, or if they had decided before.

```markdown
# Where the thumbnails are made

The web server makes a thumbnail when a picture is uploaded, and keeps it beside the picture.

## Question

When and where do we make the thumbnails?

## Decision

`save_upload()` makes it with Pillow, before it answers, and writes `<name>.thumb.jpg` into the same folder. If that fails, the upload is kept, and the page shows the picture itself.

## Why

- There are about 20 uploads a day, and one takes 0.3 seconds.

## Not taken

- A queue with a worker: a second process to run, for a wait that nobody notices.
- Making it when it is first shown: the first visitor waits, and every page has to handle a thumbnail that is not there.

## Reopen when

More than one picture a second is uploaded.
```

- The decision names the parts, what each does, what passes between them and what happens when one fails. Whoever plans from it has no design left to make.
- The reasons are those that decided, and the user's own. If they left the choice to you, say so there.
- `from` names the spec, or is `none`. An earlier decision is named in the text.

**Where the project keeps records of its own,** the new one goes there, in the project's form and under its next number, below the header that the conventions ask for. Where that form has a status too, both say the same. If its instructions for agents do not name that place, ask, and recommend it: nobody looks in two places for a decision.

Ask now about whatever is still open: a finished draft has no open point. A loop skill that loaded this one may do something with it here, such as have it reviewed. Otherwise go straight on.

## 5. Ask for approval

1. Copy the whole record into your reply, word for word, and ask whether they approve it. Then wait, also when they chose the way a moment ago: they have not seen this text.
2. If they want something else, change the draft and ask again in the same way.
3. On their word, set `status: approved`. If they agreed to replace an earlier record, set that one to `dropped` now and not before, and name the new one in the line that says why. One in the project's own form is marked in the way of that form.
4. Tell them where the record lies, and that it is not committed: that happens on the branch of the change, once it is built. Commit nothing yourself. If the spec says something else now, name the item, and leave the spec as it is: `/bonsai spec <file>` changes it.

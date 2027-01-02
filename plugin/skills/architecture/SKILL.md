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

Load `bonsai:conventions` before you do anything else, and read its `references/documents.md` to the end. How to ask, where a record lies, what its header holds and how it is approved are there, and not here.

You work out the ways to build something, and the user decides between them. This skill ends with an approved record, and writes no plan and no code.

## 1. Look first

- Read every decision record, the project's own too, the spec if there is one, and the code that the question touches.
- If a record answers this question already, a changed detail is changed in that file: go to section 4 with it. A different decision gets a record of its own, which replaces the old one.

**Then look for the obvious way, before you ask anything.** If the project does a thing of the same kind already, such as keep a similar value or make a similar call, the new one goes the same way. Say so in a few lines, name the place that shows it, and stop: no questions, no ways and no record.

Otherwise write the question down in one line. If the user asks how something works that is not there yet, the question is how it will be built: say that it is missing, and go on. If there are several questions, take the one that the others hang on.

**If the user has decided already,** show no ways. Say what the decision breaks, if it does. Ask only what they have not said: of the questions in section 2, of what section 3 wants of a decision, and which other ways they looked at and why not those. Then go to section 3.

## 2. Ask, and show the ways

Do both in one message. Ask what tells the ways apart, in this order, and leave out what is settled and what would change nothing:

1. **What it has to do:** how much, how often and how fast, today and as far ahead as the user can see.
2. **What must not happen:** what it costs when data is lost, when a part stands still, when something is done twice.
3. **What it has to fit into:** where it runs, who looks after it, and what may be added: a dependency, a service, money.
4. **What is likely to change,** and what would then be hard to undo.

Below the questions, show two or three ways that would really work here, as far as you can see them now, among them the simplest that fits. Give for each, under these three names, also for one that you do not recommend:

- **How it works:** its parts, where they go in this project, and what passes between them.
- **What it costs here:** what has to be written and run, each new dependency by its name, which code has to change, and what it makes harder later.
- **Enough until:** what would make it too small, or wrong.

If a way goes against an earlier decision, name that record and what it says, and ask whether it is to be replaced. Recommend one way with the reason, say which answer would change that, and ask which one they choose.

Then wait, however clear it looks. If their answers change the ways, or if they want something else, show that in the same way and ask again. Where only trying something out settles a point, load `bonsai:prototype`.

## 3. Write the draft

Start here only once the user has chosen from the ways that you showed, or if they had decided before. Write the file, and not only your reply.

```markdown
# Where the thumbnails are made

The web server makes a thumbnail when a picture is uploaded, and keeps it beside the picture.

## Question

When and where do we make the thumbnails?

## Decision

`save_upload()` makes it with Pillow, before it answers, and writes `<name>.thumb.jpg` into the same folder. If that fails, the upload is kept, and the page shows the picture itself.

## Why

- There are about 20 uploads a day, and one takes 0.3 seconds.

## My choices, not the user's

- The name `<name>.thumb.jpg`, because the two files then lie side by side.

## Not taken

- A queue with a worker: a second process to run, for a wait that nobody notices.
- Making it when it is first shown: the first visitor waits.

## Reopen when

More than one picture a second is uploaded.
```

- The decision names the parts, what each does, what passes between them and what happens when one fails. Whoever plans from it has no design left to make.
- `from` names the spec, or is `none`. An earlier decision is named in the text.
- A record that replaces another says again what still holds of the old one, because that one is dropped as a whole.

What is open you ask now, and go on only after the answer. A loop skill that loaded this one may do something with the finished draft here, such as have it reviewed. Otherwise go straight on.

## 4. Ask for approval

Do it as `documents.md` says. After the yes, and not before:

1. Set an earlier record that they agreed to replace to `dropped`, and name the new one in the line that says why.
2. If the spec says something else now, name the item, and leave the spec as it is: `/bonsai spec <file>` changes it.
3. End there, with no plan and no code, also if they have said to build it: say that `/bonsai plot <spec>` writes the plan next, or `/bonsai spec` first if there is no spec, and that they approve each before anything is built.

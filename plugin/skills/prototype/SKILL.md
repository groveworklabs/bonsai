---
name: prototype
description: Settles a question in a throwaway, and records the answer. Use before you write or run any code only to find something out, even one command, such as an experiment, a benchmark or two layouts.
metadata:
  layer: technique
  stage: none
  calls: none
  reads: none
  writes: report
---

# Prototype

Load `bonsai:conventions` before you do anything else. The rules on when to ask, and the form of the report, are there and not here.

A prototype settles one question. The answer stays, and the code goes.

## 1. Write down the question

Before any code, tell the user two things in a line each:

- **The question,** as one that has an answer: "Does the parser read a 200 MB file in under two seconds?", not "Is the parser good?". Of several questions, take the one that the others hang on.
- **What will settle it:** what you will measure or look at, and which result means what.

Then see whether the project, the documentation or a search settles it. If so, give the answer with its source, and build nothing.

## 2. Build it outside the project

- Make a temporary folder with `mktemp -d "${TMPDIR:-/tmp}/prototype.XXXXXX"`, and keep everything in it, installed packages too.
- Build only what the question needs. No tests, no polish, and no handling of cases that the question does not ask about.
- Make up the values it needs. If it cannot run without a private one, ask the user.

Some questions hang on the project's own code. Then try things out on a copy in the temporary folder: copy the files that matter, or clone the whole project with `git clone`. Never copy `.git`: in a linked worktree it points back at the user's repository. Where you need git, clone. A clone holds no uncommitted changes, so add those that matter, and never push from it, because its remote is the user's project. Point the copy at a database of its own before you run it.

Some questions can only be settled inside the project, because they need a running service, real data or a device. Then say what you would do there, how you would undo it and what it could touch, and ask before you start.

## 3. Run it

Run it, and compare what you see with what was to settle the question. Measure more than once when the answer is a number. Stop as soon as the question is settled. If the prototype cannot settle it, do not build it out further: the answer is then that the question is open, and what would settle it.

If the user asked to see it, or the answer is theirs to judge, your own look at it settles nothing. Tell them how to open it and what to look at, and stop there. Record the answer and delete the prototype only after they have answered.

## 4. Record the answer

Write a `report`, as the conventions' `documents.md` describes it for a question. Its status is `done`, or `open` if the question still is. As evidence, give the command, the lines of its output that decide, and the versions and the machine if they matter. Add how the prototype was built, in a few sentences, so that someone could build it again.

The report is the only file that this skill leaves in the project.

## 5. Delete the prototype

Once the report is written, stop what you started for the prototype, delete the temporary folder by its path, and say so. The conventions say when that needs no question. Move none of its code into the project: the real thing is written anew, with its tests.

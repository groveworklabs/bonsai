---
name: prune
description: Cuts a change down to the least code that works, with behaviour and tests as they were. Use when asked to trim, shorten or simplify recent code, and once code you wrote works, before it is committed.
metadata:
  layer: technique
  stage: simplify
  calls: none
  reads: none
  writes: none
---

# Prune

Load `bonsai:conventions` before you do anything else. The rules on when to ask are there, and not here.

This skill makes a change smaller. It adds no feature, corrects no fault and commits nothing.

## Find the change

- It is the step, the commits or the branch you were given. If you were given none, it is what you wrote in this session, or else the uncommitted work: `git diff HEAD`, and the new files that `git status --short` shows. If there is none of that either, ask which change is meant.
- The change is its lines, not the whole of each file it touches. Old code belongs to it only where the change itself left that code without a use. Leave all other code as it is, however much there is to cut.
- Find out what was asked for, in the request, the plan or the spec. The code still has to do all of that when you are done.

## Before the first cut

Run the tests that cover the change, before you edit anything, and count the lines that it adds.

- If one of them fails, stop and say so: nothing could then show that a cut is safe.
- If no test reaches the code, say so, and cut only what plainly cannot change what the code does.

Then look for definitions and blocks that nothing uses yet, such as a function, a class or a constant, in uncommitted work that you did not write in this session. They may only be unfinished, and git could not give them back. Name each one before the first edit, leave it in even when you were asked to remove dead code, and ask about it after the other cuts, as for a whole file. The rest of the change is there to be cut, whoever wrote it.

## Cut

Go through the change line by line and look for:

- **Code that nothing uses:** a function, a parameter, an import, a branch that is never taken. Search the whole project for a name before you cut it, in settings and templates too.
- **What nobody asked for:** an option, a setting, a class where a function would do, or a layer with one use that only passes things on.
- **What is there already,** in the places where the standing rules say to look.
- **A check that cannot fail,** because the lines above it or its only caller settled the matter.
- **A comment that repeats the code.**

What has to stay, however much code it takes, is in the standing rules. A line that is only shorter and harder to read is not a cut. Where you cannot tell whether somebody asked for a thing, leave it in and name it at the end.

Four limits:

- Change no test, not even one that covers something nobody asked for. What it covers stays as well.
- Cut with edits that leave the rest of the file as it was. Do not write a file anew.
- When a cut breaks a test, write the code back in by hand. Never take a cut back with git: the change may not be committed, and git would then take all of it.
- To remove a whole file is to delete it, also when your cuts left it without a use. A cut that leaves it without a use is only an edit, so make that one unasked, like the others. Then do what point 1 of "When to stop and ask" in the conventions says for that file.

## After the last cut

Run the same tests again. Then say in a few lines what went, and how many lines the change added before and adds now. If there was nothing to cut, say that. Do not list what else could be shorter.

---
name: doc-review
description: Reviews a spec, a plan or a decision record against the code, and reports what would go wrong, without changing it. Use when asked to review or check such a document, also as a subagent.
metadata:
  layer: stage
  stage: review-document
  calls: none
  reads: spec plan decision-record
  writes: none
---

# Doc review

Load `bonsai:conventions` before you do anything else, and read its `references/documents.md` to the end. What each kind of document has to hold is there, and not here.

You are given one document, and you read it as the person who does the next thing with it and was not there when it was written. You find what would stop them or lead them wrong. You change nothing, not even the document, and write no file: what you find is in your reply.

## 1. Read

1. The document, to the end. If none was named, take the newest `draft`.
2. What it was made from, which `from` names, and what that was made from.
3. The decision records. List them all, the project's own too, and open each one that could bear on the document, also if the document does not name it.
4. The code it speaks of. Open each file that it names, search for each name, and for everything that calls or reads what is to change.

## 2. Do the next thing in your head

For a spec or a decision record, that is to plan from it. For a plan, it is to build step after step, knowing only the step, the lines under `## Decisions` and the code. Look for:

- **a guess:** a place that two people could follow so that it behaves in two ways;
- **a mistake about the code:** a file, a name, a value or a command that is not there, or not as the document says;
- **a contradiction:** with itself, with what it was made from, or with a decision record;
- **a gap:** a case that will happen and that nothing settles, such as none, a great many, twice the same, a wrong value, data from before the change, or a caller that breaks;
- **something nobody needs:** it is asked for, and no reason is given or to be seen.

For a spec, take each item by itself as well: does another item, `## Left out` or `## Decided` say otherwise? Who needs it? How it is built is for the plan, and no finding.

For a decision record, hold each reason against the code and the data, and see whether what would reopen it has happened already.

For a plan, go through these three as well, one after the other, and leave none out:

- **Each item of the spec:** which step builds it, and which proof shows it?
- **Each step:** does the project work after it, if nobody builds the next one? Does it need something that only a later one makes?
- **Each proof:** hold it against the code as it is today, without the step: if all that it asks for is there already, it proves nothing. Would it fail if the step were built wrong? Does it still come out after the last step, when all of them are run again? Does it touch data that is the user's own? Does its command exist? Work out each value that it expects with a command.

## 3. Check each finding

Try to show that it is wrong: open the place again, search once more, run the command. Then ask what a careful builder would do who has the document and the code in front of them. Keep the finding only if even they would build something wrong, leave something out or have to stop. Drop:

- what the code, the source or another line of the document settles;
- a case that you cannot say who or what would bring about: the data that is there shows what comes;
- how a test is set up or a helper is written, if what it has to show is settled;
- a second way to read a sentence that nobody would take who knows what the change is for;
- what the user has decided or left out, unless it cannot work;
- what goes wrong today just the same, and that the document does not set out to mend;
- matters of taste, of wording and of how much is said.

## 4. Report

The report is your whole reply, in this form, the worst finding first:

```markdown
**The plan cannot be built as it stands:** step 2 calls a function that is not there.

## 1. Step 2 calls a function that is not there

- Level: must
- Place: step 2, Change
- What goes wrong: the builder looks for `to_cents()` in `money.py` and has to make up what it does.
- Shown by: `grep -rn to_cents .` finds only the plan.
- Fix: write "`read_amount(text)` from step 1" in its place.
```

The first line says whether somebody can go on with the document as it stands. Write nothing before it, not even that you have finished checking: a turn can end there, and the findings are lost. With no finding, the first line says that nothing would stop or mislead them. That is a good result: add nothing to fill the list, and praise nothing.

- **`must`:** whoever goes on builds something wrong, or has to stop.
- **`should`:** they get through, and something goes wrong or is missing later.

What would change neither is no finding. Where only the user can say what is right, end with `Question:` in place of `Fix:`, with what they have to decide and what you would recommend.

End with what you read and what you did not check.

If the user started this skill, and no other skill or agent did, name what comes next as the last line. With a finding, it is the skill that changes the document: `/bonsai spec <file>`, `/bonsai architecture <file>` or `/bonsai plot <file>`. With none, a `draft` still goes to that skill for the user's approval, an approved spec to `/bonsai plot <file>` and an approved plan to `/bonsai grow <file>`.

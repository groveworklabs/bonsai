---
name: plot
description: Breaks an approved spec, or a small clear request, into a plan of steps. Use when asked to plan a change, to change a plan, or to answer its question. Not for building one.
metadata:
  layer: stage
  stage: plan
  calls: prototype
  reads: spec decision-record plan
  writes: plan
---

# Plot

Load `bonsai:conventions` before you do anything else, and read its `references/documents.md` to the end. The form of a plan, where it lies and how it is approved are there, and not here.

You decide how one change is built, step by step, so that whoever builds it has nothing left to decide. This skill ends with an approved plan. It writes no code and commits nothing.

## 1. Look first

- **The spec:** before you go by the copy in front of you, run the commands that `documents.md` has under "The copy that counts". A `draft` here can be approved on another branch. Then say under `## Decisions` on which branch the approved one lies, and that the building starts from there: whoever builds or reviews has only the plan. If the copy that counts is a `draft`, say that it has to be approved first, name `/bonsai spec <file>`, and end there.
- **No spec:** if what the user asked for leaves nothing open about what the change has to do, plan it from that, with `from: none`. Otherwise say what is open, name `/bonsai spec`, and end there.
- **A plan of this change that is there already:** go on with section 6.
- **The decision records,** the project's own too, that touch the change. The plan keeps to them.
- **The code:** each file that will change, everything that calls or reads what changes, and the tests beside it. Find out how the project runs its checks, and run them once, so that you know what they print today.

## 2. Settle what is open

Go through the change as if you built it, and note each point that the spec, the records and the code leave open.

- What `documents.md` lets you settle yourself, you settle, in the way the project does the like already.
- All the rest you ask, in one message and before you write the plan. So too where the spec is wrong about the code, or goes against a record.
- If two designs would work, differ in what they cost later, and neither is plainly the better here, name both in a line each, name `/bonsai architecture`, and end there.
- What the user wants or answers can go against the spec. Say so, and plan it all the same: it stands under `## Decisions` as theirs, with what it replaces in the spec. Leave the spec as it is, and its status.

Where only trying something out shows whether a step can work, load `bonsai:prototype`.

## 3. Write the draft

Write the file in the form that `documents.md` gives, each step with its three lines and no other.

- **Each step is for somebody who has read nothing else.** They get the step and the lines under `## Decisions`, and not the spec or the other steps. So name what they use from an earlier step with what it takes and returns.
- **Change** settles every name, what goes in and what comes out, each message word for word, and what happens with nothing, with too much and with a wrong value. If two people could build it so that it behaves in two ways, it is not finished:
  - open: "Check the amount and show an error."
  - settled: "`read_amount(text)` returns whole cents. For an empty text, a letter or an amount below 0 it raises `BadAmount` with `not an amount: <text>`, which `main` prints before it ends with 1."
- **Files** holds the tests, the documents and the callers too that the change would leave wrong.
- **Proof** is one command and what it prints once the step is built. What a user gets is shown by the program itself, with real values. If data has to be there first, a test of the step makes it: the plan holds no script. Every proof is run again after the last step and has to come out then too. So say what each new test holds, and not how many run, and expect no line or total that a later step changes. What the project's checks print on success, copy from your own run. Each value that the proof expects, also a number of days or a sum, comes from a command that you run before you write it down, and never from your head. Where the project's checks are slow, cost something or need a service, name the one that is enough, and what has to run for it.
- **The order:** first what could show that the plan does not work. After each step the project works, also if nobody builds the next one.
- **The length:** a step is one thing that is tested, and rarely takes more than 300 words. If one does, see whether it is two. Most changes take two to seven steps. If one needs more than ten, say where you would cut it in two, and ask.

Leave out what the builder does anyway, such as running the tests, tidying up and committing, and code that they would write as well from a sentence.

## 4. Check the draft

Open the draft and the spec again, and correct what you find in each of these:

1. Each item under `## Must be true` is built by a step, with every condition and number that it names, and its proof shows it. No step builds what no item asks for.
2. Search the code for each file, name, field and command in the plan. It is there today, or an earlier step makes it. Where the plan says what the program does "as today", run that and see.
3. Run each proof that can run today: it starts, and does not pass already. Hold each value that it expects against what the program prints right after this step, with no later one built.
4. Go through the steps in order. Where one changes what an earlier one built, such as a usage line or a total, it names the test of that under its files too.
5. Read each step alone. Each point at which you would have to look into the spec or ask is open: go back to section 2 with it.

A loop skill that loaded this one may do something with the finished draft here, such as have it reviewed. Otherwise go straight on.

## 5. Ask for approval

Do it as `documents.md` says. Before the text, say in a line each which steps build which item of the spec, what you settled that the user would notice, and which command gave the values in the proofs. After the yes this skill is at its end: say that `/bonsai grow <file>` builds the plan.

## 6. Change a plan that exists

1. Work on the copy that counts. If the plan is `done`, leave it, and write a new one for what changes now.
2. A `Question:` in it is for the user alone to answer, also if they tell you to settle it or the spec seems to: show it with what you recommend, and end there. Once they have answered, write that into the step at once, with all that follows from it, and take the line out. It needs no second yes.
3. Compare it with the spec and the code as they are now. An `approved` spec is approved as it stands: do not ask about its status. Change the steps as `documents.md` says under "When the plan has to change". What a ticked step built and nobody wants any more is a fault in it too. No open step gets another number, so that the user finds again what they know: a new one starts with `- [ ]` and the next number that is free, also when it then stands before a lower one.
4. Settle what is open, as in section 2.
5. Check it, as in section 4.
6. Show what else changes and why, and then the whole text, and wait, also if they have said to go on building: they have not seen this change. Write it into the file only after the yes: until then somebody could build it. Its status and its branch stay as they are. Only a `draft` you change at once, and go on with section 5.

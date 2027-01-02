# What the documents hold

The kinds, their places and their common header are in the conventions. This file says what each kind holds at least. The skill that writes one may ask for more.

After its header, every document has a title and a few lines that say what it is about and what came of it, so that a reader can stop there.

| Kind | Holds at least |
| :--- | :--- |
| `product-brief` | The problem and who has it. What the first release includes and what it leaves out. Similar products, with their strengths, weaknesses and gaps. A source for every claim about the world outside the project. |
| `roadmap` | The phases in order. Each has a goal, a way to tell that it is done, and items that can each become a spec. |
| `spec` | What must be true once the change is made, as a list in which each item can be checked. What the change leaves out. What the user decided. |
| `decision-record` | The question, the decision and the reasons for it. The other options, and why each was not taken. What would reopen the question. |
| `plan` | See below. |
| `design-notes` | The visual decisions that last, such as colours, type and spacing, with their values. Then one section for each screen. |
| `mock` | The picture's file, which lies beside the document under the same name. The screen it shows, the width it was approved for, who approved it and when, and what was measured against it. |
| `report` | What was looked at, on which branch and at which commit, and how. Its findings, each in the form below. Where the report settles a question, the question, the answer and the evidence instead of findings. What was not checked. |
| `upkeep-notes` | Three lists: shortcuts put off, with the file and the limit of each; things to remove; and what a look back decided. |
| `handoff` | The goal, what is done, what is not, and the next action. The branch, the worktree and the uncommitted files that hold the work. The questions still open. |

**A detail that changes neither the design nor what the user gets, you settle yourself** rather than ask: a name, a number, a setting. In a `spec` or a `decision-record` it stands, with its reason, in a section of its own, `## My choices, not the user's`. So does an idea of yours, and what happens on a failure, if the user did not say. All the rest comes from the user or the project, also what people do today. A new dependency is no such choice: ask.

**Where the project keeps decision records of its own,** such as in `docs/adr/`, a new one goes there, in the project's form alone: with its word for the status, and without the header of Bonsai's. Whoever looks for a record looks there too, and goes by that word: `accepted` is `approved`.

## The copy that counts

Once a change is being built, its documents change on its branch, so the copy in front of you can be old, or missing. Before you go on with one or change it, run `git fetch`, and look on every branch: `git log --all --source --oneline -- <place>`, with the place of the documents, names the branch of each change. Where `git worktree list` shows that branch, work on the copy there. Where it does not, and you only want to change a document, ask before you switch the user's checkout.

## Approval

A document that needs the user's approval gets it in this way, and in no other:

1. **Settle what is open in it.** Ask about that alone, each point with what you recommend, or with what you assume where a fact is missing. A plain "yes", "go ahead" or even "build it" takes all of that: do not ask about it again. Ask for approval once the draft has no `## Open` any more.
2. **Show the whole text in your reply, word for word,** ask whether they approve it, and wait. A "go ahead" from before they saw this text is no approval, and neither are their answers to your questions.
3. **Only a yes to the text as it stands counts.** If anything comes with it, such as "yes, but …", "approved, only …" or a new fact, change the draft and go back to 2, also when they say to build it then: they have not seen that text.
4. **On that yes, set the status to `approved`, and change no other line.** If the text still held something open, the yes took what you recommended there: write that in, and go back to 2. Otherwise say where the document lies, and that it is not committed: the first commit of the building does that.

Nothing is made from the document before that yes, and the yes covers this document alone. The next one is shown and approved in the same way, and only an approved plan leads to code, also when the user has said to build it.

When what an approved spec or decision record says changes, it is a `draft` again from that edit on.

## The findings of a report

Each finding has a section of its own, the worst first:

```markdown
## 1. An order without an address stops the export

- Level: must
- Place: `src/csv.ts:41`
- What goes wrong: with an order that has no address, `toCsv` throws, and the user gets no file.
- Shown by: `node export.js orders/no-address.json` ends with `TypeError: Cannot read properties of undefined`.
- Fix: leave the column empty when the order has no address.
- State: open
```

**Level** says what happens if nobody acts:

- `must`: someone who uses it gets a wrong result, a crash or a loss, or it does not do what was asked for. It is dealt with before the change is merged.
- `should`: something is wrong, but nobody meets it yet, such as a wrong result for a call that nothing makes so far, or a behaviour that no test holds.
- `could`: nobody would notice, such as code that could go.

**State** is `open`, `fixed`, `deferred` or `declined`. After the last three comes a colon and the reason: what was changed, why it waits, or what shows that it does not hold. For example: `- State: fixed: the column stays empty when there is no address`.

**A vulnerability stays out of every report,** because the file is committed and may be public. That is a fault that someone could use against the people who run or use the program. Put it only into your reply. Say there that no file holds it, so that the user has to note it now, and why, and ask where it should go. Leave no hint of it in the file, not even that something was left out.

## The plan

A plan holds every decision, so that whoever builds it has none left to make. It also holds its own progress, so that a new session can go on from the file alone.

### Its header

A plan has one more key, `branch`, after `from`:

- **`branch`** is `none` until the building starts, and then the name of the branch the plan is built on.
- **`status`** is `draft`, and `approved` once the user has approved the plan. The first commit on that branch, before any step, holds the plan with `status: building` and the branch's name, and the Bonsai documents it was made from if they are not committed yet. The commit that ticks the last step sets `done`.

### Its parts

1. A title, and a few lines on what is there when the plan is done.
2. `## Decisions`: what was decided that more than one step rests on, or that goes against the spec, and why. Where the two differ, this holds and the spec stays as it is: the user approved it later. Leave it out when there is nothing to say.
3. `## Steps`: the steps, in the order they are carried out.

### A step

A step is one commit. It can be shown to work without the steps after it, and it leaves the project working. It starts at the left margin with `- [ ]`, a number and a title. Nothing else in a plan has a checkbox. Below it, indented by two spaces, are three lines:

- **Files:** every file the step touches, each marked `new`, `changed` or `removed`.
- **Change:** what changes in them, with the names, the values and the behaviour decided. It may run over several lines.
- **Proof:** the command that shows the step works, and what its output has to show. Where no command can show it, what the user has to look at and what they have to see. The user's word is then the proof.

A fourth line, **Question:**, stands there only while the work is stopped at this step. It says what did not fit and what the user was asked. Commit the line without the step's unfinished code, so that another session or machine sees why the work stopped. Once there is an answer, change the step and take the line out.

### Example

```markdown
---
kind: plan
status: building
from: docs/bonsai/specs/2026-12-30-csv-export.md
branch: feat/csv-export
---

# CSV export

The orders page gets a button that downloads the orders on show as a CSV file.

## Decisions

- The file is made in the browser, because the page already holds every row it shows.

## Steps

- [x] 1. Turn orders into CSV
  - Files: `src/csv.ts` (new), `src/csv.test.ts` (new)
  - Change: `toCsv(orders)` returns a header line and one line for each order, with the columns number, date and total. A value that holds a comma, a quote or a line break is quoted.
  - Proof: `npm test -- csv` passes, with a test for each of those three characters.
- [ ] 2. Add the button
  - Files: `src/orders-page.tsx` (changed), `src/orders-page.test.tsx` (changed)
  - Change: a button "Download CSV" beside the filter saves `orders.csv`. With no orders on show it is disabled.
  - Proof: `npm test -- orders-page` passes, with a test for the file's name and one for the disabled button.
```

### Its progress

- **A tick, `- [x]`, means that the step's proof was run and passed, or that the user gave it, and that the step is committed.** Tick the step after the proof has passed, and commit the tick together with the step. A tick that is not committed does not count.
- **A plan that git ignores is never committed or copied.** Write its status, its branch, the ticks and the questions into the one file there is, where it is, also when the work is in a worktree. Tick a step after its commit.
- **To start a plan, or to go on with one:**
  1. Find the copy that counts, as above, even when the plan says `branch: none`.
  2. Look at `git status` before you switch to that branch. Changes that are there already are not the step's: leave them out of every commit.
  3. Where `git worktree list` shows the branch in another worktree, work there. Otherwise switch to it, or create it if no copy names one. If git refuses, or if a step has to change a file that holds such changes, stop and ask.
  4. Read the plan again on its branch, and start at the first step with no tick in the committed copy, `git show HEAD:<plan>`, or in the file itself if git ignores it. Uncommitted changes that were already on that branch are probably that step's unfinished work: look at them, and do not discard them.
- **When the plan has to change,** change it once the user has agreed, and change only steps with no tick. A ticked step stays as it is. A fault in one gets a new step, after the last ticked one, with the next free number. If its repair leaves true all that the plan says, it gets none, and is a commit of its own.

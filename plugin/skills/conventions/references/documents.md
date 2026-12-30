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
| `report` | What was looked at, at which commit, and how. Each finding with its place, its evidence, how much it matters and what was done about it: `open`, `fixed`, `deferred` or `declined`, with the reason. Where the report settles a question, the question, the answer and the evidence instead of findings. What was not checked. |
| `upkeep-notes` | Three lists: shortcuts put off, with the file and the limit of each; things to remove; and what a look back decided. |
| `handoff` | The goal, what is done, what is not, and the next action. The branch, the worktree and the uncommitted files that hold the work. The questions still open. |

## The plan

A plan holds every decision, so that whoever builds it has none left to make. It also holds its own progress, so that a new session can go on from the file alone.

### Its header

A plan has one more key, `branch`, after `from`:

- **`branch`** is `none` until the building starts, and then the name of the branch the plan is built on.
- **`status`** is `draft`, and `approved` once the user has approved the plan. The first commit on that branch, before any step, holds the plan with `status: building` and the branch's name. The commit that ticks the last step sets `done`.

### Its parts

1. A title, and a few lines on what is there when the plan is done.
2. `## Decisions`: what was decided that more than one step rests on, and why. Leave it out when there is nothing to say.
3. `## Steps`: the steps, in the order they are carried out.

### A step

A step is one commit. It can be shown to work without the steps after it, and it leaves the project working. It starts at the left margin with `- [ ]`, a number and a title. Nothing else in a plan has a checkbox. Below it, indented by two spaces, are three lines:

- **Files:** every file the step touches, each marked `new`, `changed` or `removed`.
- **Change:** what changes in them, with the names, the values and the behaviour decided. It may run over several lines.
- **Proof:** the command that shows the step works, and what its output has to show. Where no command can show it, what to look at and what has to be seen.

A fourth line, **Question:**, stands there only while the work is stopped at this step. It says what did not fit and what the user was asked. Once there is an answer, change the step and take the line out.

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

- **A tick, `- [x]`, means that the step's proof was run and passed, and that the step is committed.** Tick the step after the proof has passed, and commit the tick together with the step. A tick that is not committed does not count. If git does not track the plan, tick the step after its commit.
- **To go on with a plan,** read `status` and `branch`, switch to that branch, and start at the first step with no tick. Uncommitted changes there are probably that step's unfinished work: look at them, and do not discard them.
- **A plan changes on its own branch,** so a copy on another branch can be out of date. Before you start a plan that says `branch: none`, look for a later copy with `git log --all --oneline -- <plan>`.
- **When the plan has to change,** change only steps with no tick, once the user has agreed. A ticked step stays as it is.

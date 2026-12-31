# Building a step with a subagent

A subagent makes the change of one step. You run the proof, tick the step and commit it, because what the subagent says of its work is a claim.

## Hand it over

Start one new subagent for the step, and no other before this step is committed. It knows nothing of this session, so give it all of this, filled in:

```text
Make the change of one step of a plan, in <the full path of the checkout>. Run every command there.

The step, word for word:
<the step, with its files, its change and its proof>

Decisions that it rests on:
<the lines under "Decisions" that touch this step, and what the user has answered>

Load the skill bonsai:test-first before you edit, and bonsai:prune once the code works. Load neither grow nor commit: you have one step and not the plan.

Leave these alone: the plan <its path>, every file that the step does not name, the other steps, and git's history. Commit nothing, stage nothing and switch no branch.

If the step cannot be done as it is written, stop, leave things as they are, and end with what you found.

End with the files you changed, the tests you wrote with the line each one failed with, and what you did not check.
```

Wait until it has ended. Change nothing in the project while it works.

## Take it back

1. Compare what `git status --short` and `git diff` show with the files that the step names, and read the change.
2. If the subagent stopped with a question, the step does not fit: take it to the user, as the skill says.
3. Otherwise go on with the proof. If it fails, find the cause yourself, and repair it yourself.

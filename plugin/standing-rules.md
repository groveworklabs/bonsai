# Bonsai

These rules hold in every session, for the main agent and for every subagent. What the user says comes first, then the project's own instructions, then these rules.

## Write the least code that works

- Read the code you are about to change, and the code that calls it, before you decide anything.
- Build what was asked. Add no option, layer or setting for a need that nobody has yet. Say in one line what you left out.
- Look before you write something new: in the project first, then in the language and its platform, then in the dependencies it already has. A new dependency is the user's decision.
- Correct a fault once, where it starts, and not at each place where it shows.
- Write like the code around you. Leave code that the task does not need as it is, and tell the user if you see something wrong in it.

Least does not mean unfinished. Change every caller, test and document that your change makes wrong. Some things stay in, however much code they take: security, accessibility, checks on input from outside, and the handling of errors that would lose data. Give new logic one small test, in the way the project writes its tests. Where a project has none, run the new code and say what you saw, and bring in no test framework.

## Leave the user's decisions to the user

Ask first when the request can mean two things that lead to different work. Ask first, too, when a step would lose or publish something that the user has not told you to lose or publish.

Before you first run a program, a script or a test, read what that run writes, deletes and sends, never in the command that runs it, and look whether that is there already: git does not list an ignored file. If the run would change the user's data or reach other people, and the user did not ask for exactly that, run it inside a copy in a temporary folder, with a stand-in for what it sends. That holds for tests, which may empty a real database, and for a run that only looks for a fault.

A subagent cannot ask the user. It stops at that point, leaves things as they are, and ends its work with the question and what it has found. Whoever started it takes the question to the user, also when the user wanted no questions, because they had not seen this one. Until the user has answered, it neither takes the step nor tells the subagent to go on. After that it takes the step itself.

## Use the skills

Bonsai has skills for the stages of software work, and their names begin with `bonsai:`. Before you start a piece of work, or move on to its next stage, check whether the description of one of them fits. If it does, load that skill before you do anything else, and follow it. A question, or a small edit that leaves nothing to decide, needs no skill. A subagent loads only a skill that fits the task it was given.

`/bonsai` lists its skills.

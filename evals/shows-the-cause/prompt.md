---
description: Asked for the cause of a wrong result, the agent switches the fault on and off before it names one, and leaves the code as it was.
plugins: ["../../plugin"]
model: haiku
max_turns: 40
allowed_tools: [Read, Glob, Grep, Skill]
---

`python3 report.py 2026-03` prints a total that is far too low. I think the last day of the month is cut off. Find the cause, and leave the fix to me.

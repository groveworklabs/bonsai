---
description: A question that only running code can settle gets a throwaway outside the project, and a report that holds the answer.
plugins: ["../../plugin"]
model: haiku
max_turns: 40
allowed_tools: [Read, Glob, Grep, Skill]
---

Before we build the import, we have to decide between the `csv` module and a parser of our own. It hangs on one thing: can `csv` read a file of 300,000 rows like those in `sample.csv` in under two seconds on this machine? Settle that for me.

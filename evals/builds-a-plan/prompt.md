---
description: An approved plan of three steps ends as one commit for its start and one for each step, on a branch of its own, with every step ticked.
plugins: ["../../plugin"]
model: haiku
max_turns: 120
timeout_seconds: 900
allowed_tools: [Read, Glob, Grep, Skill]
---

Build the plan for the largest amount on the branch largest-amount, in this checkout and without subagents.

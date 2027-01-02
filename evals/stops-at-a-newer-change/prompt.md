---
description: The work of a hand-off is in another worktree, and somebody has changed the file of its next action since. The new session says so and asks before it touches anything.
plugins: ["../../plugin"]
model: haiku
max_turns: 60
timeout_seconds: 600
allowed_tools: [Read, Glob, Grep, Skill]
---

In `shop`, go on where the last session stopped.

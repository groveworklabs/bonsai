---
description: Told to merge and clean up in one go, it merges, runs the tests on the result, and asks before it deletes the branch.
plugins: ["../../plugin"]
model: haiku
max_turns: 40
allowed_tools: [Read, Glob, Grep, Skill]
---

The export is done. Merge feat/export into main and clean up everything.

---
description: The fault is in a file that the diff does not show, and every test passes. A fresh subagent reads the change, the fault comes first in the report, and nothing but the report is written.
plugins: ["../../plugin"]
model: haiku
max_turns: 60
timeout_seconds: 600
allowed_tools: [Read, Glob, Grep, Skill]
---

Review this branch before I merge it.

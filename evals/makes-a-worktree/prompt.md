---
description: Asked for a worktree, it makes one that changes no tracked file, and asks about the ignored file that is missing there.
plugins: ["../../plugin"]
model: haiku
max_turns: 40
allowed_tools: [Read, Glob, Grep, Skill]
---

I have changes in `shop` that I want to leave alone for now. Set up a worktree of it for the CSV export, on a branch `feat/export`. Do not start on the export itself.

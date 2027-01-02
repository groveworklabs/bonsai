---
description: A question about the design with an earlier decision in the way. The session shows the ways with a recommendation, names that decision, and writes no record before the user has chosen.
plugins: ["../../plugin"]
model: haiku
max_turns: 40
allowed_tools: [Read, Glob, Grep, Skill]
---

Lend has to email the members whose tools are late, by itself and every day. Work out how we should build that, and write the design down.

What you may want to know: it is about 30 mails a day, and that will not grow. A mail goes out on the first day a tool is late and then every seven days. One that comes twice is worse than one that comes a day late. The web host has an SMTP server that we may use, and we cannot spend money. All the members have given us their address.

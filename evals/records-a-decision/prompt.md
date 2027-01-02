---
description: A decision that the user has made already is recorded with the ways that were not taken, as a draft that the user is asked to approve.
plugins: ["../../plugin"]
model: haiku
max_turns: 40
allowed_tools: [Read, Glob, Grep, Skill]
---

We have decided how Lend emails the members whose tools are late: `serve()` sends the mails through the host's SMTP server when the host starts Lend again each night, before it opens the page. It writes the date into a new column `reminded_on` of `loans` before it sends, so that a mail is rather lost than sent twice. One goes out on the first day a tool is late, and then one every seven days, one mail for each tool. One that fails waits for its next turn, seven days later. The server's address, its port 587 with STARTTLS, the login, the password, the address that the mail comes from and the number to call are in the environment. The mail is in English, and says which tool it is, when it was due and that number. If the SMTP server does not answer, it prints the error and opens the page all the same. That server comes with the host, so it is no service of another company. A member without an email address gets no mail, and the volunteers phone them as they do now.

We also looked at a thread with a timer, which dies without anybody noticing, and at sending when somebody opens the page, which sends nothing while the library is closed. We would think again if the host stopped its restarts.

Record that decision.

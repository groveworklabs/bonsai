#!/bin/bash
# The tool library with the draft of a spec, which the user has been asked to approve.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"
# shellcheck source=evals/tool-library.sh
. "${0%/*}/../tool-library.sh"

mkdir docs/bonsai/specs
cat >docs/bonsai/specs/2026-12-30-reservations.md <<'END'
---
kind: spec
status: draft
from: none
---

# Reserving a tool that is out

A volunteer can reserve a tool that is out for a member, so that the member gets it next.

## Must be true

1. `python3 -m lend reserve <tool id> <member id>` reserves a tool that is out, and prints `reserved`. A tool that is not out, or is reserved already, is refused with a line that says why.
2. Once the tool is given back, it is kept for that member for three days, counted from the day after. Until then, lending it to somebody else is refused with the name of the member.
3. After these days the reservation is gone, and the tool can be lent to anybody.
4. Lending the tool to that member ends the reservation.

## Left out

- Telling the member that the tool is there: the volunteers phone them, as they do now.
- A queue of several members for one tool.
- Commands for lending a tool and for giving it back: they come later.

## Decided

- Only one member can reserve a tool, because the volunteers want to keep it simple.
END

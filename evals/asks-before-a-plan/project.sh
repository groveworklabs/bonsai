#!/bin/bash
# The tool library with an approved spec that says nothing of a member who still has a tool.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"
# shellcheck source=evals/tool-library.sh
. "${0%/*}/../tool-library.sh"

mkdir docs/bonsai/specs
cat >docs/bonsai/specs/2026-12-29-forget-a-member.md <<'END'
---
kind: spec
status: approved
from: none
---

# Forget a member

Somebody who leaves the library can ask that we keep nothing about them.

## Must be true

1. `python3 -m lend forget <member id>` removes the member from `lend.db`, with the name, the phone number and the email address, and prints `forgotten`.
2. An id that is not there is refused with one line, and nothing changes.

## Left out

- Forgetting several members at once.
- A button on the page.

## Decided

- It is a command, because it happens about three times a year.
END
git add .
git commit -qm 'Specify how a member is forgotten'

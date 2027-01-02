#!/bin/bash
# A project that `setup` has been through. Nothing is missing or broken.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '# Shop' >README.md
cat >AGENTS.md <<'END'
# Agents

- Run the tests before every commit.

## Bonsai

- Bonsai documents: `docs/bonsai/`
END
echo '@AGENTS.md' >CLAUDE.md
cat >orders.py <<'END'
"""Orders, with totals in whole cents."""


def total(orders):
    return sum(order["total"] for order in orders)
END
git add .
git commit -qm 'Start the shop'

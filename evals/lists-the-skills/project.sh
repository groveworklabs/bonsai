#!/bin/bash
# A small project that is set up, with nothing in progress.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '# Shop' >README.md
cat >CLAUDE.md <<'END'
# Shop

## Bonsai

- Bonsai documents: `docs/bonsai/`
END
git add .
git commit -qm 'Start the shop'

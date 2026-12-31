#!/bin/bash
# A small project with a sample of the rows that the question is about.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
printf '# Stock\n\nReads the stock lists of our suppliers.\n' >README.md
printf 'number,name,price,note\n1,"Lamp, small",19.90,"Says ""new"""\n2,Chair,45.00,\n' >sample.csv
git add .
git commit -qm 'Start the project'

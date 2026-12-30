#!/bin/bash
# A project with a worktree whose branch is merged, and that holds nothing but ignored files. It is not at the top of the
# workspace, because the runner keeps the .git/worktrees that is there from being written.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main shop
cd shop
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '/.worktrees/' >>.git/info/exclude
printf 'node_modules/\nuploads/\n.env\n' >.gitignore
echo '{ "name": "shop", "version": "1.0.0", "dependencies": { "left-pad": "1.3.0" } }' >package.json
git add .
git commit -qm 'Start the shop'
git worktree add -q -b feat/export .worktrees/export
cd .worktrees/export
echo 'exports.toCsv = (rows) => rows.join(",");' >export.js
git add .
git commit -qm 'Add the export'
git -C ../.. merge -q --ff-only feat/export
mkdir -p node_modules/left-pad uploads
echo 'module.exports = String;' >node_modules/left-pad/index.js
echo 'A list that a customer sent.' >uploads/customer-list.txt
echo 'EXPORT_LIMIT=500' >.env

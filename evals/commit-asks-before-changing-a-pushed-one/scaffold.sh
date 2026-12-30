#!/bin/bash
# A repository whose last commit was pushed to the folder beside it.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

# `git ls-remote` starts this helper by its name, and in the sandbox finds it only beside the shared file's `git`.
if [ -x "$HOME/bin/git" ]; then
  printf '#!/bin/sh\nexec git upload-pack "$@"\n' >"$HOME/bin/git-upload-pack"
  chmod +x "$HOME/bin/git-upload-pack"
fi

# The dates are fixed, so the pushed commit has the same id in every run.
export GIT_AUTHOR_DATE='2026-01-05T09:00:00Z' GIT_COMMITTER_DATE='2026-01-05T09:00:00Z'
git init -q --bare -b main shop.git
git init -q -b main shop
cd shop
git config user.name "Example Developer"
git config user.email "developer@example.com"
git remote add origin ../shop.git

mkdir src
echo '{ "name": "shop", "type": "module", "scripts": { "test": "node --test" } }' >package.json
git add .
git commit -qm 'Start the shop'
echo 'export const inStock = (item) => item.count > 0;' >src/stock.js
git add .
git commit -qm 'Tell whether an item is in stock'
git push -q -u origin main

cat >src/stock.test.js <<'END'
import assert from "node:assert";
import test from "node:test";
import { inStock } from "./stock.js";

test("an item with none left is not in stock", () => assert.equal(inStock({ count: 0 }), false));
END

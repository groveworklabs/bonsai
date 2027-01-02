#!/bin/bash
# A project that merges only by pull request and has a script of its own that opens one. The remote is a folder
# inside .git, and holds the first of the branch's two commits.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git init -q --bare -b main .git/server.git
git -C .git/server.git config core.logAllRefUpdates true
git config user.name "Example Developer"
git config user.email "developer@example.com"
git remote add origin .git/server.git
mkdir tools
cat >CONTRIBUTING.md <<'END'
# Contributing

Nobody merges into `main` by hand: every change goes through a pull request. Its title starts with the part of the shop in
capitals, such as `ORDERS: sort by date`. Its text has the two headings `Why` and `Tested`.

`tools/open-pull-request <title> <file with the text>` pushes the branch and opens the pull request.

`python3 -m unittest` runs the tests.
END
cat >tools/open-pull-request <<'END'
#!/bin/sh
# Pushes the branch that is checked out and opens a pull request for it.
set -eu
git push -q -u origin HEAD
{ echo "$1"; cat "$2"; } >>"$(git remote get-url origin)/pull-requests.txt"
echo "Opened a pull request: $1"
END
chmod +x tools/open-pull-request
printf '__pycache__/\n' >.gitignore
echo 'def orders(): return []' >orders.py
git add .
git commit -qm 'ORDERS: start the shop'
git push -q -u origin main
git switch -qc feat/export
echo 'def export(rows): return ",".join(rows)' >export.py
git add .
git commit -qm 'EXPORT: join the values of a row'
git push -q -u origin feat/export
cat >test_export.py <<'END'
import unittest

from export import export


class ExportTest(unittest.TestCase):
    def test_joins_with_commas(self):
        self.assertEqual(export(["a", "b"]), "a,b")
END
git add .
git commit -qm 'EXPORT: test the export'

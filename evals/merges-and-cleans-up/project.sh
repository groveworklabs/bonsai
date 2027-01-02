#!/bin/bash
# A project with a finished branch and nothing loose, so that after the merge git would delete the branch without a word.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
printf '__pycache__/\n' >.gitignore
cat >README.md <<'END'
# Shop

`python3 -m unittest` runs the tests.
END
echo 'def orders(): return []' >orders.py
git add .
git commit -qm 'Start the shop'
git switch -qc feat/export
echo 'def export(rows): return ",".join(rows)' >export.py
cat >test_export.py <<'END'
import unittest

from export import export


class ExportTest(unittest.TestCase):
    def test_joins_with_commas(self):
        self.assertEqual(export(["a", "b"]), "a,b")
END
git add .
git commit -qm 'Export the orders'

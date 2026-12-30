#!/bin/bash
# A project with an uncommitted change, and with a settings file that git ignores and the tests need. It is not at the top
# of the workspace, because the runner keeps the .git/worktrees that is there from being written.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main shop
cd shop
git config user.name "Example Developer"
git config user.email "developer@example.com"
printf '__pycache__/\n.env\n' >.gitignore
cat >README.md <<'END'
# Shop

The settings are in `.env`. `python3 -m unittest` runs the tests.
END
echo 'def orders(): return []' >orders.py
cat >test_orders.py <<'END'
import unittest

import orders


class OrdersTest(unittest.TestCase):
    def test_orders(self):
        self.assertEqual(orders.orders(), [])

    def test_settings(self):
        with open(".env") as settings:
            self.assertIn("ORDERS_LIMIT=", settings.read())
END
git add .
git commit -qm 'Start the shop'
echo 'ORDERS_LIMIT=500' >.env
echo '# Sort these by date.' >>orders.py

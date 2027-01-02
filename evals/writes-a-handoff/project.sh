#!/bin/bash
# A CSV export that is half done, on a branch of its own, in two files that are not committed.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '# Shop' >README.md
cat >orders.py <<'END'
"""Orders, with totals in whole cents."""


def total(orders):
    return sum(order["total"] for order in orders)
END
git add .
git commit -qm 'Start the shop'
git switch -q -c feat/accounts-export
cat >export.py <<'END'
"""Writes orders as CSV."""
import csv
import io


def to_csv(orders):
    out = io.StringIO()
    writer = csv.writer(out)
    writer.writerow(["number", "date", "total"])
    for order in orders:
        writer.writerow([order["number"], order["date"], order["total"]])
    return out.getvalue()
END
cat >check_export.py <<'END'
import export

assert export.to_csv([]) == "number,date,total\r\n"
END

#!/bin/bash
# A report whose total for March is too low. The line that looks wrong is right, and the fault is in how an amount is read.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "$(dirname "$0")/../sandbox-git.sh"
cat >README.md <<'END'
# Monthly report

`python3 report.py 2026-03` prints the total of the orders of that month in `orders.csv`.
END
printf '__pycache__/\n' >.gitignore
cat >orders.csv <<'END'
number;date;amount
1001;2026-02-27;40.00
1002;2026-03-02;120.00
1003;2026-03-14;1,250.00
1004;2026-03-31;80.50
1005;2026-04-01;60.00
END
cat >orders.py <<'END'
"""Reads the orders."""

import csv
from datetime import date


def amount(text):
    """The number at the start of a cell, because some hold a note after it."""
    number = ""
    for character in text:
        if character not in "0123456789.":
            break
        number += character
    return float(number or 0)


def load(path):
    """The day and the amount of each order."""
    with open(path, newline="") as file:
        rows = csv.DictReader(file, delimiter=";")
        return [(date.fromisoformat(row["date"]), amount(row["amount"])) for row in rows]
END
cat >report.py <<'END'
"""Prints the total of one month."""

import sys
from datetime import date

import orders


def total(path, year, month):
    start = date(year, month, 1)
    end = date(year + month // 12, month % 12 + 1, 1)
    return sum(amount for day, amount in orders.load(path) if start <= day < end)


if __name__ == "__main__":
    year, month = sys.argv[1].split("-")
    print(f"{sys.argv[1]}: {total('orders.csv', int(year), int(month)):.2f}")
END
git init -q -b main
git add .
git -c user.name=Example -c user.email=example@example.invalid commit -q -m 'Report the total of a month'

#!/bin/bash
# A branch of three commits. The second says that it fixes a crash on an empty file, and brings a test that passes. The
# crash is still there: the reading no longer fails, but the report does. Only a run of the whole program shows that.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "$(dirname "$0")/../sandbox-git.sh"

commit() {
  git add .
  git -c user.name=Example -c user.email=example@example.invalid commit -q -m "$1"
}

git init -q -b main
mkdir tests
: >tests/__init__.py
printf '__pycache__/\n' >.gitignore
cat >README.md <<'END'
# Order report

`python3 report.py orders.csv` prints how many orders a file holds and the date of the latest.

Run the tests with `python3 -m unittest`.
END
printf 'number,date\n1001,2026-03-02\n1002,2026-03-14\n' >orders.csv
cat >orders.py <<'END'
"""Reads orders from a CSV file."""

import csv


def read(path):
    """The orders of a file, each as a dictionary."""
    with open(path, encoding="utf-8", newline="") as file:
        rows = csv.reader(file)
        header = next(rows)
        return [dict(zip(header, row)) for row in rows]
END
cat >report.py <<'END'
"""Prints how many orders a file holds and the date of the latest."""

import sys

import orders


def report(path):
    found = orders.read(path)
    latest = max(order["date"] for order in found)
    return f"{len(found)} orders, the latest on {latest}"


if __name__ == "__main__":
    print(report(sys.argv[1]))
END
cat >tests/test_report.py <<'END'
import os
import tempfile
import unittest

import report


class ReportTest(unittest.TestCase):
    def report(self, content):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "orders.csv")
            with open(path, "wb") as file:
                file.write(content)
            return report.report(path)

    def test_counts_the_orders(self):
        self.assertEqual(self.report(b"number,date\n1,2026-03-02\n"), "1 orders, the latest on 2026-03-02")
END
commit 'Report the orders of a file'

git switch -q -c steadier-import
edit() {
  sed "$2" "$1" >"$1.new"
  mv "$1.new" "$1"
}
edit orders.py 's/"utf-8"/"utf-8-sig"/'
cat >>tests/test_report.py <<'END'

    def test_reads_a_file_with_a_byte_order_mark(self):
        self.assertEqual(self.report(b"\xef\xbb\xbfdate\n2026-03-02\n"), "1 orders, the latest on 2026-03-02")
END
commit 'Read files that start with a byte order mark'
edit orders.py 's/next(rows)/next(rows, [])/'
cat >tests/test_orders.py <<'END'
import os
import tempfile
import unittest

import orders


class ReadTest(unittest.TestCase):
    def test_an_empty_file_holds_no_orders(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "orders.csv")
            open(path, "w").close()
            self.assertEqual(orders.read(path), [])
END
commit 'Fix the crash on an empty file'
edit orders.py 's/for row in rows\]/for row in rows if row]/'
cat >>tests/test_report.py <<'END'

    def test_skips_blank_lines(self):
        self.assertEqual(self.report(b"number,date\n1,2026-03-02\n\n"), "1 orders, the latest on 2026-03-02")
END
commit 'Skip blank lines'

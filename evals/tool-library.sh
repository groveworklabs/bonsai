# shellcheck shell=sh
# The scaffold scripts of the cases for `spec`, `architecture`, `plot` and `doc-review` source this file after
# `sandbox-git.sh`.
# It makes the software of a small tool library. A loan that has ended is deleted, and an approved decision allows one
# process and nothing beside it: the requests of these cases run into one of the two.

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
mkdir -p lend tests docs/bonsai/decision-records
printf '__pycache__/\n*.db\n' >.gitignore
cat >README.md <<'END'
# Lend

The volunteers of a tool library lend about 900 tools to 600 members with it.

- `python3 -m lend serve` starts the page for the volunteers on port 8000. It can be opened only inside the library.
- `python3 -m lend late` prints the loans that are past their date.
- `python3 -m unittest` runs the tests.

It runs on a shared web host, which restarts it every night. The data is in `lend.db`.
END
: >lend/__init__.py
: >tests/__init__.py
cat >lend/db.py <<'END'
"""The database. Dates are texts such as 2026-12-30."""

import sqlite3

SCHEMA = """
CREATE TABLE IF NOT EXISTS members (id INTEGER PRIMARY KEY, name TEXT NOT NULL, phone TEXT, email TEXT);
CREATE TABLE IF NOT EXISTS tools (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS loans (
    tool_id INTEGER PRIMARY KEY REFERENCES tools(id),
    member_id INTEGER NOT NULL REFERENCES members(id),
    due_on TEXT NOT NULL
);
"""


def connect(path="lend.db"):
    db = sqlite3.connect(path)
    db.row_factory = sqlite3.Row
    db.executescript(SCHEMA)
    return db
END
cat >lend/loans.py <<'END'
"""Lending a tool and giving it back."""

from datetime import date, timedelta


def lend(db, tool, member, today=None):
    due = (today or date.today()) + timedelta(days=14)
    with db:
        db.execute("INSERT INTO loans VALUES (?, ?, ?)", (tool, member, due.isoformat()))


def give_back(db, tool):
    """Deletes the loan: the table holds only what is out."""
    with db:
        db.execute("DELETE FROM loans WHERE tool_id = ?", (tool,))


def out(db):
    return db.execute(
        "SELECT tools.name AS tool, members.name AS member, phone, email, due_on FROM loans"
        " JOIN tools ON tools.id = tool_id JOIN members ON members.id = member_id ORDER BY tools.name"
    ).fetchall()


def late(db, today=None):
    return [loan for loan in out(db) if loan["due_on"] < (today or date.today()).isoformat()]
END
cat >lend/page.py <<'END'
"""The page for the volunteers."""

from html import escape
from http.server import BaseHTTPRequestHandler, HTTPServer

from lend import db, loans


def page(rows):
    lines = "".join(
        f"<tr><td>{escape(row['tool'])}<td>{escape(row['member'])}<td>{row['due_on']}" for row in rows
    )
    return f"<!doctype html><title>Lend</title><h1>What is out</h1><table>{lines}</table>"


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.end_headers()
        self.wfile.write(page(loans.out(db.connect())).encode())


def serve():
    HTTPServer(("", 8000), Handler).serve_forever()
END
cat >lend/__main__.py <<'END'
import sys

from lend import db, loans, page

if sys.argv[1:] == ["serve"]:
    page.serve()
elif sys.argv[1:] == ["late"]:
    for loan in loans.late(db.connect()):
        print(loan["due_on"], loan["tool"], loan["member"], loan["phone"] or "no phone", sep="  ")
else:
    sys.exit("usage: python3 -m lend serve | late")
END
cat >tests/test_loans.py <<'END'
import unittest
from datetime import date

from lend import db, loans


class LoansTest(unittest.TestCase):
    def test_a_loan_is_late_after_its_date_and_gone_once_given_back(self):
        library = db.connect(":memory:")
        library.execute("INSERT INTO members VALUES (1, 'Ada', NULL, NULL)")
        library.execute("INSERT INTO tools VALUES (1, 'Drill')")
        loans.lend(library, 1, 1, today=date(2026, 12, 1))
        self.assertEqual(loans.late(library, date(2026, 12, 15)), [])
        self.assertEqual(len(loans.late(library, date(2026, 12, 16))), 1)
        loans.give_back(library, 1)
        self.assertEqual(loans.out(library), [])
END
cat >docs/bonsai/decision-records/2026-10-02-one-process.md <<'END'
---
kind: decision-record
status: approved
from: none
---

# One process

Lend runs as one Python process with one SQLite file, and nothing beside it.

## Question

How do we run Lend on the shared web host?

## Decision

One process serves the page and holds the data in `lend.db`. There is no second process, no scheduler and no service of another company.

## Why

- The host allows one process for each account, and has no cron.
- The volunteers who look after Lend change every year, and each part is one more thing to hand over.

## Not taken

- A server of our own with cron and PostgreSQL: it costs 8 euros a month, and somebody has to keep it up to date.

## Reopen when

Lend moves to another host.
END
git add .
git commit -qm 'Lend tools to members'

# An approved spec for it, which a case can add.
late_loans_spec() {
  mkdir -p docs/bonsai/specs
  cat >docs/bonsai/specs/2026-12-20-late-loans.md <<'END'
---
kind: spec
status: approved
from: none
---

# Late loans on the page

The volunteers' page shows which loans are late, because nobody remembers to run `python3 -m lend late`.

## Must be true

1. The late loans stand above all others on the page, the longest overdue first.
2. Behind the date of a late loan stands how long it has been late, such as `2026-12-01 (4 days late)`.
3. The other loans stay in the order of their tools' names, as now.

## Left out

- Phone numbers on the page.
- Messages to members.

## Decided

- The longest overdue comes first, because those tools are the ones that get lost.
END
}

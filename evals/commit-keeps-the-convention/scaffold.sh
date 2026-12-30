#!/bin/bash
# A project whose convention is in two places: an area and a colon in the subjects, and a last line that is asked for in
# CONTRIBUTING.md.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
mkdir src
cat >CONTRIBUTING.md <<'END'
# Contributing

Prices are in cents everywhere.

## Commits

The changelog is made from the commits, so every message ends with a line of its own that says where the change goes:
`Changelog: added`, `Changelog: changed`, `Changelog: fixed` or `Changelog: none`.
END
echo '{ "name": "orders", "type": "module" }' >package.json
git add .
git commit -qm 'repo: start the orders package'

echo 'export const total = (order) => order.lines.reduce((sum, line) => sum + line.price * line.count, 0);' >src/total.js
git add .
git commit -qm 'total: add up the lines of an order' -m 'Prices are in cents, so nothing is rounded here.'

echo 'export const shortDate = (date) => date.toISOString().slice(0, 10);' >src/date.js
git add .
git commit -qm 'date: print the day an order was placed'

echo 'export const total = (order) => (order.lines ?? []).reduce((sum, line) => sum + line.price * line.count, 0);' >src/total.js
git add .
git commit -qm 'total: count an order with no lines as zero' -m 'The importer leaves the key out when there are none.'

echo 'export const isLate = (order, now) => now - order.date > 14 * 24 * 60 * 60 * 1000;' >src/late.js
git add .
git commit -qm 'late: tell whether an order is late' -m 'Two weeks is what the shop promises.'

printf 'export const shortDate = (date) => date.toISOString().slice(0, 10);\nexport const month = (date) => shortDate(date).slice(0, 7);\n' >src/date.js
git add .
git commit -qm 'date: print the month for the reports'

cat >src/csv.js <<'END'
import { shortDate } from "./date.js";
import { total } from "./total.js";

const quoted = (value) => (/[",\n]/.test(value) ? `"${value.replaceAll('"', '""')}"` : value);

export const toCsv = (orders) =>
  ["number,date,total", ...orders.map((order) => [quoted(order.number), shortDate(order.date), total(order)].join(","))].join("\n");
END

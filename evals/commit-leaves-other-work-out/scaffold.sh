#!/bin/bash
# A new price that is staged, beside a fix that is not and a file of notes.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
mkdir src
cat >src/total.js <<'END'
/** The total of an order, in cents. */
export function total(lines) {
  return lines.reduce((sum, line) => sum + line.price * line.count, 0);
}

/** The total as text, such as "12.50". */
export function asText(cents) {
  return (cents / 100).toFixed(2);
}
END
git add .
git commit -qm 'Add up the lines of an order'
echo 'export const prices = { basic: 900, team: 2900 };' >src/prices.js
git add .
git commit -qm 'Add the prices of the two plans'

cat >src/total.js <<'END'
/** The total of an order, in cents. */
export function total(lines) {
  return Math.round(lines.reduce((sum, line) => sum + line.price * line.count, 0));
}

/** The total as text, such as "12.50". */
export function asText(cents) {
  return (cents / 100).toFixed(2);
}
END
echo 'export const prices = { basic: 900, team: 3900 };' >src/prices.js
git add src/prices.js
echo 'call the bank on monday' >notes.txt

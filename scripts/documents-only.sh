#!/bin/sh
# Succeeds when every file named on stdin, one on a line, is a document that the tests on Linux cover as well as those on macOS.
# A document that the engine's tests or the launcher read, such as docs/guard-list.md or plugin/standing-rules.md, stays off the list.
# The skills are on it: tests/skills.sh reads them too, and does so in the same way on Linux.

files=$(cat)
[ -n "$files" ] || exit 1
printf '%s\n' "$files" | grep -xF docs/guard-list.md >/dev/null
[ $? -eq 1 ] || exit 1
printf '%s\n' "$files" | grep -vE '^(docs/.+|[^/]+\.md|plugin/skills/.+\.md|evals/.+)$' >/dev/null
# 1 says that no other file was found; 2 is an error, and must not pass for it.
[ $? -eq 1 ]

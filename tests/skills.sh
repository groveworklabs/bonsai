#!/bin/sh
# Checks each skill's name, and holds the front door's list to the skills that exist.
set -u
cd "$(dirname "$0")/.." || exit 1

bundled=tests/bundled-commands.txt
failed=0

fail() {
  echo "tests/skills.sh: $1" >&2
  failed=1
}

# Prints the value of a key in a skill's front matter: field <key> <file>
field() {
  awk -v key="$1:" '
    /^---$/ { if (n++) exit; next }
    $1 == key { sub(/^[^:]*: */, ""); print }
  ' "$2"
}

[ -s "$bundled" ] || fail "$bundled is missing or empty"

for dir in plugin/skills/*/; do
  name=$(basename "$dir")
  [ "$(field name "$dir/SKILL.md")" = "$name" ] ||
    fail "$name: the name in its front matter is not the name of its folder"
  if grep -qxF -- "$name" "$bundled"; then
    fail "$name: Claude Code bundles a command of this name"
  fi
done

installed=$(for dir in plugin/skills/*/; do
  echo "$(field layer "$dir/SKILL.md") $(basename "$dir")"
done | sort)
listed=$(awk -F ' *[|] *' '/^[|] [a-z]/ { gsub(/`/, "", $3); print $2, $3 }' plugin/skills/bonsai/SKILL.md | sort)
[ "$listed" = "$installed" ] || fail "the front door does not list the skills that exist
listed:
$listed
installed:
$installed"

exit "$failed"

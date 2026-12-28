#!/bin/sh
# Tests plugin/launcher in a copy of the plugin, run by the shell that TEST_SHELL names.

root=$(cd "$(dirname "$0")/.." && pwd)
shell=${TEST_SHELL:-sh}
# The space in the path is deliberate: a user's plugin folder may have one.
tmp=$(mktemp -d "${TMPDIR:-/tmp}/bonsai test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
unset BONSAI_ENGINE

plugin="$tmp/plugin"
mkdir "$plugin"
cp "$root/plugin/launcher" "$root/plugin/standing-rules.md" "$root/plugin/engine-pin" "$plugin/"

failures=0
fail() {
  echo "FAIL: $*"
  failures=$((failures + 1))
}

# run <case> <hook> <expected output>: the hook succeeds, inside its timeout, and prints exactly that.
run() {
  start=$(date +%s)
  "$shell" "$plugin/launcher" "$2" >"$tmp/out" 2>"$tmp/err"
  code=$?
  elapsed=$(($(date +%s) - start))
  [ "$code" -eq 0 ] || fail "$1: $2 exited with $code"
  [ "$elapsed" -lt 5 ] || fail "$1: $2 took $elapsed seconds"
  [ ! -s "$tmp/err" ] || fail "$1: $2 wrote to stderr: $(cat "$tmp/err")"
  printf '%s\n' "$3" | diff - "$tmp/out" || fail "$1: $2 printed something else"
}

# check <case> <expected session-start output>: runs both hooks. The engine never changes the subagent's copy.
check() {
  run "$1" session-start "$2"
  run "$1" subagent-start "$subagent_rules"
}

# engine <file>: installs a stand-in engine whose script is read from stdin.
engine() {
  cat >"$1"
  chmod +x "$1"
}

rules=$(cat "$root/plugin/standing-rules.md")
rules_and_line="$rules

Bonsai's engine is not installed or is out of date, so its checks are off."

[ -x "$root/plugin/launcher" ] || fail "the launcher is not executable"
[ "$(wc -c <"$root/plugin/standing-rules.md")" -lt 4000 ] || fail "the standing rules are over their budget"
# The launcher escapes only what a line of Markdown needs, and JSON allows no raw control character.
if LC_ALL=C grep -q '[[:cntrl:]]' "$root/plugin/standing-rules.md"; then
  fail "the standing rules hold a tab or another control character"
fi

# The subagent's copy, taken out of its JSON, is the main agent's text.
subagent_rules=$("$shell" "$plugin/launcher" subagent-start) || fail "subagent-start failed"
escaped=$(printf '%s\n' "$subagent_rules" | sed -e 's/^{"hookSpecificOutput":{"hookEventName":"SubagentStart","additionalContext":"//' \
  -e 's/"}}$//' -e 's/\\"/\\0042/g')
[ "$(printf '%b' "$escaped")" = "$rules" ] || fail "the subagent's rules differ from the main agent's"

check "missing engine" "$rules_and_line"

engine "$plugin/bonsai" <<'EOF'
#!/bin/sh
[ "$*" = health ] && echo "bonsai 0.1.0 macos-aarch64"
EOF
echo 0.1.0 >"$plugin/engine-pin"
check "right engine beside the launcher" "$rules"

BONSAI_ENGINE="$tmp/nowhere"
export BONSAI_ENGINE
check "BONSAI_ENGINE names no file" "$rules_and_line"

BONSAI_ENGINE="$tmp/engine"
cp "$plugin/bonsai" "$BONSAI_ENGINE"
rm "$plugin/bonsai"
check "right engine in BONSAI_ENGINE" "$rules"

for version in 0.0.9 0.1.0-rc.1 0.1.01; do
  engine "$BONSAI_ENGINE" <<EOF
#!/bin/sh
echo "bonsai $version macos-aarch64"
EOF
  check "engine of version $version" "$rules_and_line"
done

printf '\177ELF\000\001\002 truncated' | engine "$BONSAI_ENGINE"
check "corrupt engine" "$rules_and_line"

engine "$BONSAI_ENGINE" <<'EOF'
#!/bin/sh
echo "broken" >&2
exit 1
EOF
check "engine that fails" "$rules_and_line"

# Its child outlives it and keeps its output open, which must not hold the hook.
engine "$BONSAI_ENGINE" <<EOF
#!/bin/sh
echo \$\$ >"$tmp/pid"
sleep 20
echo "bonsai 0.1.0 macos-aarch64"
EOF
check "slow engine" "$rules_and_line"
if kill -0 "$(cat "$tmp/pid")" 2>/dev/null; then
  fail "the slow engine is still running"
fi
# Characters that JSON escapes.
cat >"$plugin/standing-rules.md" <<'EOF'
Say "yes" to \n and C:\.
EOF
run "rules with quotes and backslashes" subagent-start "$(cat <<'EOF'
{"hookSpecificOutput":{"hookEventName":"SubagentStart","additionalContext":"Say \"yes\" to \\n and C:\\.\n"}}
EOF
)"

[ "$failures" -eq 0 ]

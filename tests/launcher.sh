#!/bin/sh
# Tests plugin/launcher in a copy of the plugin, under the shell that runs this test.

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd) || exit 1
shell=$(ps -p $$ -o comm=)
# Linux names a script started through its first line after the script, not after its shell.
case ${shell##*/} in
  sh | dash | bash | zsh) ;;
  *) shell='sh' ;;
esac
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

# run <case> <hook> <expected output>: the hook succeeds, well inside its five seconds, and prints exactly that.
run() {
  start=$(date +%s)
  "$shell" "$plugin/launcher" "$2" >"$tmp/out" 2>"$tmp/err"
  code=$?
  elapsed=$(($(date +%s) - start))
  [ "$code" -eq 0 ] || fail "$1: $2 exited with $code"
  [ "$elapsed" -lt 4 ] || fail "$1: $2 took $elapsed seconds"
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
iconv -f UTF-8 -t UTF-8 "$root/plugin/standing-rules.md" >/dev/null 2>&1 || fail "the standing rules are not valid UTF-8"

# An install from the repository would run a committed engine.
tracked=$(git -C "$root" ls-files plugin/bonsai) || fail "git cannot list the plugin's files"
[ -z "$tracked" ] || fail "plugin/bonsai is tracked by git"

# usage <argument>...: the launcher refuses these arguments and prints nothing a hook would pass on.
usage() {
  "$shell" "$plugin/launcher" "$@" >"$tmp/out" 2>/dev/null
  code=$?
  [ "$code" -eq 1 ] || fail "usage error for '$*' exited with $code"
  [ ! -s "$tmp/out" ] || fail "usage error for '$*' wrote to stdout"
}
usage
usage prune

# The subagent's copy, taken out of its JSON, is the main agent's text.
subagent_rules=$("$shell" "$plugin/launcher" subagent-start) || fail "subagent-start failed"
escaped=$(printf '%s\n' "$subagent_rules" | sed -e 's/^{"hookSpecificOutput":{"hookEventName":"SubagentStart","additionalContext":"//' \
  -e 's/"}}$//' -e 's/\\"/\\0042/g')
[ "$(printf '%b' "$escaped")" = "$rules" ] || fail "the subagent's rules differ from the main agent's"

check "missing engine" "$rules_and_line"

# Not the version that ships, so that a launcher which never reads the pin fails.
echo 7.8.9 >"$plugin/engine-pin"
engine "$plugin/bonsai" <<'EOF'
#!/bin/sh
[ "$*" = health ] && echo "bonsai 7.8.9 macos-aarch64"
EOF
check "right engine beside the launcher" "$rules"

BONSAI_ENGINE="$tmp/nowhere"
export BONSAI_ENGINE
check "BONSAI_ENGINE names no file" "$rules_and_line"

# The right engine, which leaves a mark when it runs. Each relative form resolves from here, the bare name through PATH.
# The right engine beside the launcher is still there, and must not stand in for a refused one.
engine "$tmp/marking" <<EOF
#!/bin/sh
: >"$tmp/mark"
echo "bonsai 7.8.9 macos-aarch64"
EOF
cd "$tmp" || exit 1
saved_path=$PATH
PATH="$tmp:$PATH"
for BONSAI_ENGINE in ./marking plugin/../marking marking; do
  check "relative BONSAI_ENGINE $BONSAI_ENGINE" "$rules_and_line"
  [ ! -e "$tmp/mark" ] || fail "relative BONSAI_ENGINE $BONSAI_ENGINE was run"
  rm -f "$tmp/mark"
done
PATH=$saved_path
BONSAI_ENGINE="$tmp/marking"
check "the same engine by its absolute path" "$rules"
[ -e "$tmp/mark" ] || fail "the engine named by its absolute path was not run"
cd "$root" || exit 1

BONSAI_ENGINE="$tmp/engine"
cp "$plugin/bonsai" "$BONSAI_ENGINE"
rm "$plugin/bonsai"
check "right engine in BONSAI_ENGINE" "$rules"

for version in 7.8.8 7.8.9-rc.1 7.8.91; do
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

# It ignores TERM, and gives the right answer half a second after the launcher should have stopped it.
# Its child outlives it and keeps its output open, which must not hold the hook.
engine "$BONSAI_ENGINE" <<EOF
#!/bin/sh
trap '' TERM
echo \$\$ >"$tmp/pid"
sleep 20 &
echo \$! >"$tmp/child"
sleep 2.5
echo "bonsai 7.8.9 macos-aarch64"
wait
EOF
check "slow engine" "$rules_and_line"
if kill -0 "$(cat "$tmp/pid")" 2>/dev/null; then
  fail "the slow engine is still running"
fi
kill -9 "$(cat "$tmp/child")"

# Characters that JSON escapes.
cat >"$plugin/standing-rules.md" <<'EOF'
Say "yes" to \n and C:\.
EOF
run "rules with quotes and backslashes" subagent-start "$(cat <<'EOF'
{"hookSpecificOutput":{"hookEventName":"SubagentStart","additionalContext":"Say \"yes\" to \\n and C:\\.\n"}}
EOF
)"

[ "$failures" -eq 0 ]

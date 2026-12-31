#!/bin/sh
# Tests scripts/verify-pin.sh in a copy, with a stand-in for curl.

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd) || exit 1
tmp=$(mktemp -d "${TMPDIR:-/tmp}/bonsai test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
mkdir "$tmp/plugin" "$tmp/scripts" "$tmp/stubs"
cp "$root/scripts/verify-pin.sh" "$tmp/scripts/"

# Serves `binary` for every address but one that holds `0.0.404`.
cat >"$tmp/stubs/curl" <<EOF
#!/bin/sh
echo "\$*" >>"$tmp/requests"
case \$* in *0.0.404*) exit 22 ;; esac
while [ "\$1" != -o ]; do shift; done
echo binary >"\$2"
EOF
chmod +x "$tmp/stubs/curl"
PATH="$tmp/stubs:$PATH"

failures=0
fail() {
  echo "FAIL: $*"
  failures=$((failures + 1))
}

# verify <case> <pass | fail> <number of downloads> [<branch>]: runs the script on the pin file read from stdin.
verify() {
  cat >"$tmp/plugin/engine-pin"
  : >"$tmp/requests"
  if sh "$tmp/scripts/verify-pin.sh" ${4+"$4"} >"$tmp/out" 2>&1; then result=pass; else result='fail'; fi
  [ "$result" = "$2" ] || fail "$1: expected $2: $(cat "$tmp/out")"
  [ "$(grep -c . "$tmp/requests")" -eq "$3" ] || fail "$1: asked for $(cat "$tmp/requests")"
}

# The checksum of "binary" and a newline.
sum=58eaf5a78d580f5dbd49d31a5b733094169b31bfdf49055b74bcac2877d8f58c

verify "no checksum lines" pass 0 <<EOF
0.1.0
EOF
grep -q 'nothing was downloaded' "$tmp/out" || fail "no checksum lines: the output does not say so"

cat >"$tmp/expected" <<'EOF'
-q -fsSL --proto =https --max-redirs 3 --max-time 60 --retry 3 -o FILE https://github.com/groveworklabs/bonsai/releases/download/engine-v0.1.0/bonsai-linux-x86_64
-q -fsSL --proto =https --max-redirs 3 --max-time 60 --retry 3 -o FILE https://github.com/groveworklabs/bonsai/releases/download/engine-v0.2.0/bonsai-macos-aarch64
-q -fsSL --proto =https --max-redirs 3 --max-time 60 --retry 3 -o FILE https://github.com/groveworklabs/bonsai/releases/download/engine-v0.2.0/bonsai-linux-x86_64
-q -fsSL --proto =https --max-redirs 3 --max-time 60 --retry 3 -o FILE https://github.com/groveworklabs/bonsai/releases/download/engine-v0.2.0/bonsai-linux-aarch64
EOF
verify "every binary matches" pass 4 main <<EOF
0.2.0
0.1.0 bonsai-linux-x86_64 $sum
0.2.0 bonsai-macos-aarch64 $sum
0.2.0 bonsai-linux-x86_64 $sum
0.2.0 bonsai-linux-aarch64 $sum
EOF
sed 's/-o .*\/binary /-o FILE /' "$tmp/requests" | diff - "$tmp/expected" || fail "curl was asked for something else"

verify "the pinned version's lines above an earlier one's" fail 0 <<EOF
0.2.0
0.2.0 bonsai-macos-aarch64 $sum
0.2.0 bonsai-linux-x86_64 $sum
0.2.0 bonsai-linux-aarch64 $sum
0.1.0 bonsai-linux-x86_64 $sum
EOF
grep -q 'come last' "$tmp/out" || fail "the pinned version's lines above an earlier one's: the output does not say so"

# A release branch before its engine is published: the only lines are an earlier version's.
cat >"$tmp/unpublished" <<EOF
0.2.0
0.1.0 bonsai-macos-aarch64 $sum
EOF
verify "an unpublished version, on the way to main" fail 0 main <"$tmp/unpublished"
grep -q 'no checksum for 0.2.0' "$tmp/out" || fail "an unpublished version, on the way to main: the output does not say so"
verify "an unpublished version, into an epic's branch" pass 1 epic/v0.2.0 <"$tmp/unpublished"
verify "an unpublished version, and no branch" pass 1 <"$tmp/unpublished"

verify "an earlier version that does not match" fail 1 <<EOF
0.2.0
0.1.0 bonsai-linux-x86_64 0000000000000000000000000000000000000000000000000000000000000000
0.1.0 bonsai-macos-aarch64 $sum
EOF

verify "a release that went missing" fail 2 <<EOF
0.2.0
0.1.0 bonsai-macos-aarch64 $sum
0.0.404 bonsai-macos-aarch64 $sum
EOF

# `read` alone would skip a last line that has no newline.
printf '0.2.0\n0.0.404 bonsai-macos-aarch64 %s' "$sum" >"$tmp/unterminated"
verify "no newline at the end" fail 1 <"$tmp/unterminated"

verify "two of the pinned version's three" fail 0 <<EOF
0.2.0
0.2.0 bonsai-macos-aarch64 $sum
0.2.0 bonsai-linux-x86_64 $sum
EOF

verify "three lines for two of the three" fail 0 <<EOF
0.2.0
0.2.0 bonsai-macos-aarch64 $sum
0.2.0 bonsai-linux-x86_64 $sum
0.2.0 bonsai-linux-x86_64 $sum
EOF

# Lines the launcher can never use. The last three hold the right bytes' checksum in capitals, and by two other algorithms.
while read -r line; do
  verify "the line '$line'" fail 0 <<EOF
0.2.0
$line
EOF
done <<EOF
0.1.0 bonsai-macos-aarch64
0.1.0 bonsai-windows-x86_64 $sum
0.1.0  bonsai-macos-aarch64 $sum
v0.1.0 bonsai-macos-aarch64 $sum
0.1.0 bonsai-macos-aarch64 $sum more
0.1.0 bonsai-macos-aarch64 $(echo "$sum" | tr a-f A-F)
0.1.0 bonsai-macos-aarch64 5b1baec8306885df52fdf341efb0087f1a8ac81e
0.1.0 bonsai-macos-aarch64 146c31a77baae217251a4121be1d4a41eaf82b3ad3271712b58de31695fc807428a7a25a4c19b6e500e655e2f2ee09dc08175c13d7d158d3402aa4bd457e09aa
EOF

[ "$failures" -eq 0 ]

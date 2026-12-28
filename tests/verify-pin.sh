#!/bin/sh
# Tests scripts/verify-pin.sh in a copy, with a stand-in for curl.

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd) || exit 1
tmp=$(mktemp -d "${TMPDIR:-/tmp}/bonsai test.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/plugin" "$tmp/scripts" "$tmp/stubs"
cp "$root/scripts/verify-pin.sh" "$tmp/scripts/"

# Serves `binary` for every address but one that holds `missing`.
cat >"$tmp/stubs/curl" <<EOF
#!/bin/sh
while [ \$# -gt 0 ]; do
  case \$1 in
    -o) out=\$2 && shift ;;
    *://*) url=\$1 ;;
  esac
  shift
done
echo "\$url" >>"$tmp/requests"
case \$url in *missing*) exit 22 ;; esac
echo binary >"\$out"
EOF
chmod +x "$tmp/stubs/curl"
PATH="$tmp/stubs:$PATH"

failures=0
fail() {
  echo "FAIL: $*"
  failures=$((failures + 1))
}

# verify <case> <pass | fail> <number of downloads>: runs the script on the pin file read from stdin.
verify() {
  cat >"$tmp/plugin/engine-pin"
  : >"$tmp/requests"
  if sh "$tmp/scripts/verify-pin.sh" >"$tmp/out" 2>&1; then result=pass; else result='fail'; fi
  [ "$result" = "$2" ] || fail "$1: expected $2: $(cat "$tmp/out")"
  [ "$(grep -c . "$tmp/requests")" -eq "$3" ] || fail "$1: asked for $(cat "$tmp/requests")"
}

# The checksum of "binary" and a newline.
sum=58eaf5a78d580f5dbd49d31a5b733094169b31bfdf49055b74bcac2877d8f58c

verify "no checksum lines" pass 0 <<EOF
0.1.0
EOF
grep -q 'nothing was downloaded' "$tmp/out" || fail "no checksum lines: the output does not say so"

verify "two that match" pass 2 <<EOF
0.2.0
0.1.0 bonsai-linux-x86_64 $sum
0.2.0 bonsai-macos-aarch64 $sum
EOF
diff - "$tmp/requests" <<'EOF' || fail "the binaries were asked for at another address"
https://github.com/groveworklabs/bonsai/releases/download/engine-v0.1.0/bonsai-linux-x86_64
https://github.com/groveworklabs/bonsai/releases/download/engine-v0.2.0/bonsai-macos-aarch64
EOF

verify "an earlier version that does not match" fail 1 <<EOF
0.2.0
0.1.0 bonsai-linux-x86_64 0000000000000000000000000000000000000000000000000000000000000000
0.2.0 bonsai-macos-aarch64 $sum
EOF

verify "a release that went missing" fail 2 <<EOF
0.2.0
0.2.0 bonsai-macos-aarch64 $sum
0.2.0 bonsai-missing $sum
EOF

verify "a line with no checksum" fail 1 <<EOF
0.1.0
0.1.0 bonsai-macos-aarch64
EOF

# `read` alone would skip a last line that has no newline.
printf '0.1.0\n0.1.0 bonsai-missing %s' "$sum" >"$tmp/unterminated"
verify "no newline at the end" fail 1 <"$tmp/unterminated"

[ "$failures" -eq 0 ]

#!/bin/sh
# Downloads every binary plugin/engine-pin names, from the address the launcher uses, and verifies its checksum.
# Its argument is the branch the pin is on its way to. With `main`, it refuses a pinned version that has no checksums.
set -eu

pin=$(dirname "$0")/../plugin/engine-pin
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM

# The launcher compares text, so a line in any other form is one it can never use.
line_form='[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)? bonsai-(macos-aarch64|linux-x86_64|linux-aarch64) [0-9a-f]{64}'
if sed 1d "$pin" | grep -Evx "$line_form"; then
  echo "engine-pin holds the lines above, which are not '<version> <asset> <sha256>'." >&2
  exit 1
fi

assets=$(awk 'NR == 1 { version = $1; next } $1 == version && !seen[$2]++ { n++ } END { print n + 0 }' "$pin")
case $assets in
  3)
    # Until a user installs the pinned version, the launcher runs the last other one in the pin that they have.
    if [ "$(tail -n 1 "$pin" | cut -d ' ' -f 1)" != "$(head -n 1 "$pin")" ]; then
      echo "engine-pin holds the lines of another version below those of $(head -n 1 "$pin"), the version it pins. The latest version's lines come last." >&2
      exit 1
    fi
    ;;
  0)
    if [ "${1:-}" = main ]; then
      echo "engine-pin holds no checksum for $(head -n 1 "$pin"), the version it pins, so nobody could install the engine from main." >&2
      echo "The owner publishes that engine, and then its three checksum lines are added, as CONTRIBUTING.md section 6 says." >&2
      exit 1
    fi
    ;;
  *)
    echo "engine-pin holds a checksum for $assets of the pinned version's three binaries." >&2
    exit 1
    ;;
esac

count=0
{
  read -r version
  while read -r version asset sum || [ -n "$version" ]; do
    echo "$version $asset"
    # -q must come first, and ignores .curlrc.
    curl -q -fsSL --proto '=https' --max-redirs 3 --max-time 60 --retry 3 -o "$tmp/binary" \
      "https://github.com/groveworklabs/bonsai/releases/download/engine-v$version/$asset"
    found=$(shasum -a 256 <"$tmp/binary")
    if [ "${found%% *}" != "$sum" ]; then
      echo "$version $asset does not match: its checksum is ${found%% *}, and engine-pin holds $sum." >&2
      exit 1
    fi
    count=$((count + 1))
  done
} <"$pin"

if [ "$count" -eq 0 ]; then
  echo "engine-pin holds no checksum, so nothing was downloaded."
else
  echo "All $count binaries that engine-pin names exist and match."
fi

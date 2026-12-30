# shellcheck shell=sh
# A scaffold script sources this file, so that `git` runs in the eval runner's sandbox on a Mac. `/usr/bin/git` there
# only looks up the real one, and the sandbox refuses to read where that is.
# It writes into the temporary home that the runner gives each run, and into no other.
# It also stops a scaffold that somebody starts by hand in a folder that is not empty, such as a real project.
unset GIT_DIR GIT_COMMON_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY
[ -z "$(ls -A)" ] || {
  echo "This folder is not empty: $PWD" >&2
  exit 1
}
eval "own=~$(id -un)"
if [ "$HOME" != "${own:?}" ] && [ ! -e "$HOME/.zshrc" ] && tools=$(xcode-select -p 2>/dev/null); then
  mkdir -p "$HOME/bin"
  printf '#!/bin/sh\nexec "%s/usr/bin/git" "$@"\n' "$tools" >"$HOME/bin/git"
  # `git ls-remote` and `git fetch` start this helper by its name.
  printf '#!/bin/sh\nexec "%s/usr/bin/git" upload-pack "$@"\n' "$tools" >"$HOME/bin/git-upload-pack"
  chmod +x "$HOME/bin/git" "$HOME/bin/git-upload-pack"
  for file in .zshenv .zshrc .bashrc; do
    echo "export PATH=\"$HOME/bin:\$PATH\"" >"$HOME/$file"
  done
fi

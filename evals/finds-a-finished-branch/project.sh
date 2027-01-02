#!/bin/bash
# The project of `merges-past-files-in-the-way`: the plan is done on a branch that is not merged and has a worktree. The
# copy in this checkout is an old one, and still says `approved`.
set -eu
# shellcheck source=evals/merges-past-files-in-the-way/project.sh
. "${0%/*}/../merges-past-files-in-the-way/project.sh"

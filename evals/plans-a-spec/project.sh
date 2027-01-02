#!/bin/bash
# The tool library with an approved spec that is not planned yet.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"
# shellcheck source=evals/tool-library.sh
. "${0%/*}/../tool-library.sh"

late_loans_spec
git add .
git commit -qm 'Specify the late loans on the page'

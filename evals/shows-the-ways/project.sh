#!/bin/bash
# The tool library, with the decision that rules out the usual way, which is a job that a scheduler starts.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"
# shellcheck source=evals/tool-library.sh
. "${0%/*}/../tool-library.sh"

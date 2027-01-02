#!/bin/bash
# The tool library. It keeps no loan that has ended, so it cannot show what the request asks for.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"
# shellcheck source=evals/tool-library.sh
. "${0%/*}/../tool-library.sh"

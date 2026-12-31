.PHONY: dev build eval test test-plugin lint lint-engine lint-plugin lint-markdown lint-dependencies verify-pin fmt

# Build the engine and start Claude Code with the plugin from this checkout.
dev:
	cargo build --locked
	BONSAI_ENGINE="$(CURDIR)/target/debug/bonsai" claude --plugin-dir plugin

build:
	cargo build --release --locked

# Run the behaviour evals, which spend model usage, so no other target and no workflow runs them.
# The runner keeps BONSAI_ENGINE from the plugin's hooks, so the engine sits beside the launcher, in a copy of the plugin.
eval: build
	rm -rf target/eval
	mkdir -p target/eval
	cp -R plugin evals target/eval/
	@# An engine of the user's own may be a link, and the next copy would write through it.
	rm -f target/eval/plugin/bonsai
	cp target/release/bonsai target/eval/plugin/bonsai
	claude plugin eval target/eval --trust-plugin --no-publish --scaffold --allow-tools Bash Write Edit -j 4

test: test-plugin
	cargo nextest run --locked
	cargo test --doc --locked

# Every test script runs under each of these shells that is installed, and at least two must be.
test-plugin:
	set -e; ran=0; for shell in sh dash bash zsh; do \
	  command -v "$$shell" >/dev/null || continue; \
	  for test in tests/*.sh; do echo "$$shell $$test"; "$$shell" "$$test"; done; \
	  ran=$$((ran + 1)); \
	done; \
	[ "$$ran" -ge 2 ] || { echo "test-plugin needs two of sh, dash, bash and zsh" >&2; exit 1; }

lint: lint-engine lint-plugin lint-markdown lint-dependencies verify-pin

lint-engine:
	cargo fmt --check
	cargo check --all-targets --locked
	cargo clippy --all-targets --locked -- -D warnings

# A shell script is a file named *.sh, or one whose first line names a shell.
lint-plugin:
	claude plugin validate --strict .
	claude plugin validate --strict plugin
	{ git ls-files -co --exclude-standard '*.sh'; \
	  git grep --untracked -nIE '^#!.*[/ ](ba|da|k)?sh( |$$)' | sed -n 's/:1:#!.*//p'; } \
	  | sort -u | xargs -r shellcheck
	biome ci --no-errors-on-unmatched --error-on-warnings

lint-markdown:
	markdownlint-cli2

lint-dependencies:
	cargo deny --locked check

# Download every engine binary the pin file names and verify its checksum.
verify-pin:
	scripts/verify-pin.sh

fmt:
	cargo fmt
	biome check --write --no-errors-on-unmatched

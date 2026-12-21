# Homebrew's cargo ignores rust-toolchain.toml; prefer rustup's shim, which
# reads the pin (the same reason as aval's Makefile).
CARGO := $(shell command -v rustup >/dev/null 2>&1 && test -x "$(HOME)/.cargo/bin/cargo" && echo "$(HOME)/.cargo/bin/cargo" || echo cargo)

.PHONY: all check lint test build fmt pins-check

all: check

## Everything CI runs, in the order it runs it.
check: lint test

lint:
	$(CARGO) fmt --all --check
	$(CARGO) clippy --all-targets -- -D warnings

test:
	$(CARGO) test

build:
	$(CARGO) build --release

fmt:
	$(CARGO) fmt --all

## Re-download every pinned manifest and compare it with its pin and copy,
## then the pinned skills tarball against the skills and agents the catalog lists.
## Needs the network, so it is not part of `check`; CI runs it in its own job.
## Both checks run even when the first fails, and the target exits 1 if either did.
pins-check:
	@rc=0; \
	$(CARGO) run --locked --example pins -- check || rc=1; \
	$(CARGO) test --locked --test catalog_tarball -- --ignored || rc=1; \
	exit $$rc

.DEFAULT_GOAL := verify
CARGO ?= cargo
PYTHON ?= python3

.PHONY: verify verify-assets
verify-assets:
	$(PYTHON) -B tools/layouts/compile_avro.py --check
	$(PYTHON) -B crates/borno-core/data/khipro/compile.py --check
	$(PYTHON) -B -m unittest discover -s tools/layouts -p 'test_*.py'

verify: verify-assets
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --offline --workspace --all-targets -- -D warnings
	$(CARGO) test --locked --offline --workspace

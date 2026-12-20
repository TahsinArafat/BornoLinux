CARGO ?= cargo
PKG_CONFIG ?= pkg-config
BUILD ?= $(CURDIR)/target/ibus
RUST_TARGET := $(abspath $(BUILD)/cargo)
ENGINE := $(abspath $(BUILD)/borno-ibus)

.PHONY: verify ibus ibus-check-env ibus-smoke
verify:
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --offline --workspace --all-targets -- -D warnings
	$(CARGO) test --locked --offline --workspace

ibus-check-env:
	@test "$$(uname -s)" = Linux || { echo 'IBus adapter build requires Linux.' >&2; exit 1; }
	@$(PKG_CONFIG) --atleast-version=1.5.28 ibus-1.0 || { echo 'Need libibus-1.0 development headers (1.5.28+) and pkg-config.' >&2; exit 1; }

ibus: ibus-check-env
	$(CARGO) build --locked --offline --release --target-dir "$(RUST_TARGET)" -p borno-ibus-abi
	$(CC) $(CPPFLAGS) $(CFLAGS) -std=c17 -Wall -Wextra -Werror -O2 $$( $(PKG_CONFIG) --cflags ibus-1.0 ) 		adapters/ibus/borno_ibus.c "$(RUST_TARGET)/release/libborno_ibus_abi.a" $(LDFLAGS) 		$$( $(PKG_CONFIG) --libs ibus-1.0 ) -lpthread -ldl -lm -lrt -lutil -o "$(ENGINE)"
	"$(ENGINE)" --component-xml "$(ENGINE)" >"$(BUILD)/borno.xml"
	@printf 'Native adapter: %s\nStaged descriptor: %s\n' "$(ENGINE)" "$(BUILD)/borno.xml"

ibus-smoke: ibus
	$(CC) $(CPPFLAGS) $(CFLAGS) -std=c17 -Wall -Wextra -Werror -O2 $$( $(PKG_CONFIG) --cflags ibus-1.0 ) 		adapters/ibus/tests/client.c $(LDFLAGS) $$( $(PKG_CONFIG) --libs ibus-1.0 ) -o "$(BUILD)/ibus-fixture"
	./adapters/ibus/tests/run-private.sh "$(ENGINE)" "$(BUILD)/ibus-fixture"

.PHONY: ibus-check
ibus-check: ibus
	$(CC) $(CPPFLAGS) $(CFLAGS) -std=c17 -Wall -Wextra -Werror -O2 $$( $(PKG_CONFIG) --cflags ibus-1.0 ) 		adapters/ibus/tests/callbacks.c "$(RUST_TARGET)/release/libborno_ibus_abi.a" $(LDFLAGS) 		$$( $(PKG_CONFIG) --libs ibus-1.0 ) -lpthread -ldl -lm -lrt -lutil -o "$(BUILD)/ibus-callbacks"
	"$(BUILD)/ibus-callbacks"

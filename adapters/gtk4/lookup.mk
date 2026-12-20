# Standalone candidate and typography checks; no module install or selection.
# Run from adapters/gtk4. The principal module has its own Makefile.
CARGO ?= cargo
PKG_CONFIG ?= pkg-config
BUILD ?= ../../target/gtk4-lookup
OUT := $(abspath $(BUILD))
RUST_TARGET ?= $(OUT)/cargo
ABI := $(abspath $(RUST_TARGET))/release/libborno_ibus_abi.a
STRICT_C := -std=c17 -Wall -Wextra -Werror -O2
FONT_DEPS := pangoft2 pangocairo fontconfig

.PHONY: check check-font check-lookup check-display lookup-fixture font-fixture
check: check-font check-lookup

font-fixture:
	@$(PKG_CONFIG) --exists $(FONT_DEPS) || { echo "Need $(FONT_DEPS) development files." >&2; exit 1; }
	mkdir -p "$(OUT)" "$(OUT)/font-test-cache"
	$(CC) $(CPPFLAGS) $(CFLAGS) $(STRICT_C) $$( $(PKG_CONFIG) --cflags $(FONT_DEPS) ) borno_gtk4_font.c tests/lookup-font.c $(LDFLAGS) $$( $(PKG_CONFIG) --libs $(FONT_DEPS) ) -o "$(OUT)/lookup-font"

check-font: font-fixture
	XDG_CACHE_HOME="$(OUT)/font-test-cache" G_DEBUG=fatal-warnings "$(OUT)/lookup-font" "$(abspath ../../companion/fonts)"

lookup-fixture:
	mkdir -p "$(OUT)"
	@$(PKG_CONFIG) --atleast-version=4.14 gtk4 || { echo 'Need GTK 4.14+ development headers.' >&2; exit 1; }
	$(CARGO) build --manifest-path ../../Cargo.toml --locked --offline --release --target-dir "$(abspath $(RUST_TARGET))" -p borno-ibus-abi
	$(CC) $(CPPFLAGS) $(CFLAGS) $(STRICT_C) $$( $(PKG_CONFIG) --cflags gtk4 ) borno_gtk4_lookup.c tests/lookup.c "$(ABI)" $(LDFLAGS) $$( $(PKG_CONFIG) --libs gtk4 ) -lpthread -ldl -lm -lrt -lutil -o "$(OUT)/lookup-fixture"

check-lookup: lookup-fixture
	G_DEBUG=fatal-warnings "$(OUT)/lookup-fixture"

# The caller must separately provide a disposable Linux display.
check-display: lookup-fixture
	G_DEBUG=fatal-warnings "$(OUT)/lookup-fixture" --display

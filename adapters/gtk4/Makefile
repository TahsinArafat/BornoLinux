CARGO ?= cargo
PKG_CONFIG ?= pkg-config
BUILD ?= ../../target/gtk4-prototype
OUT := $(abspath $(BUILD))
RUST_OUT := $(OUT)/cargo
MODULE := $(OUT)/libim-borno-gtk4.so
GTK4_MODULE_DEPS := gtk4 pangoft2 pangocairo fontconfig
GTK4_MODULE_SOURCES := borno_gtk4.c borno_gtk4_config.c borno_gtk4_lookup.c borno_gtk4_font.c

.PHONY: check-policy module check
check-policy:
	mkdir -p "$(OUT)"
	$(CC) -std=c17 -Wall -Wextra -Werror -O2 tests/policy.c -o "$(OUT)/policy"
	"$(OUT)/policy"

module:
	@test "$$(uname -s)" = Linux || { echo 'Prototype module target is Linux only.' >&2; exit 1; }
	@$(PKG_CONFIG) --atleast-version=4.14 gtk4 || { echo 'Need GTK4 development headers 4.14 or newer.' >&2; exit 1; }
	cd ../.. && RUSTFLAGS='-C relocation-model=pic' $(CARGO) build --offline --locked --release --target-dir "$(RUST_OUT)" -p borno-ibus-abi
	$(CC) $(CPPFLAGS) $(CFLAGS) -std=c17 -Wall -Wextra -Werror -O2 -fPIC -shared $$( $(PKG_CONFIG) --cflags $(GTK4_MODULE_DEPS) ) $(GTK4_MODULE_SOURCES) "$(RUST_OUT)/release/libborno_ibus_abi.a" $(LDFLAGS) -Wl,--exclude-libs,ALL $$( $(PKG_CONFIG) --libs $(GTK4_MODULE_DEPS) ) -lpthread -ldl -lm -lrt -lutil -o "$(MODULE)"

check: check-policy module
	$(MAKE) -f config.mk check BUILD="$(OUT)/config"
	$(MAKE) -f lookup.mk check BUILD="$(OUT)/lookup" RUST_TARGET="$(RUST_OUT)"
	$(CC) $(CPPFLAGS) $(CFLAGS) -std=c17 -Wall -Wextra -Werror -O2 $$( $(PKG_CONFIG) --cflags gtk4 ) tests/load.c $(LDFLAGS) $$( $(PKG_CONFIG) --libs gtk4 ) -o "$(OUT)/load-test"
	G_DEBUG=fatal-warnings "$(OUT)/load-test" "$(MODULE)"

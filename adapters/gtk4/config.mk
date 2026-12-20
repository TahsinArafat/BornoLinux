# Work-in-progress configuration helper; independent of the GTK4 module.
CC ?= cc
PKG_CONFIG ?= pkg-config
BUILD ?= ../../target/gtk4-config
OUT := $(abspath $(BUILD))

.PHONY: check
check:
	mkdir -p "$(OUT)"
	$(CC) $(CPPFLAGS) $(CFLAGS) -std=c17 -Wall -Wextra -Werror $$( $(PKG_CONFIG) --cflags gio-2.0 ) borno_gtk4_config.c tests/config.c $(LDFLAGS) $$( $(PKG_CONFIG) --libs gio-2.0 ) -o "$(OUT)/config"
	G_DEBUG=fatal-warnings "$(OUT)/config"

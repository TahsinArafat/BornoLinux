#!/bin/sh
# Synthetic tests only: a fresh private bus, socket, and configuration.
set -eu
[ "$#" -eq 2 ] && [ -x "$1" ] && [ -x "$2" ] || {
    echo 'Usage: run-private.sh /absolute/borno-ibus /absolute/test-client' >&2
    exit 2
}
case $1 in /*) ;; *) exit 2 ;; esac
case $2 in /*) ;; *) exit 2 ;; esac
private=$(mktemp -d /tmp/borno-ibus-test.XXXXXXXX)
trap 'rm -rf -- "$private"' 0
trap 'exit 130' INT
trap 'exit 143' TERM
dbus-run-session -- sh -eu -c '
    private=$1
    engine=$2
    fixture=$3
    mkdir -p "$private"/home "$private"/config "$private"/cache "$private"/run "$private"/components
    chmod 700 "$private/run"
    export HOME="$private/home" XDG_CONFIG_HOME="$private/config" XDG_CACHE_HOME="$private/cache"
    export XDG_RUNTIME_DIR="$private/run" XDG_DATA_HOME="$private/home/data"
    export GSETTINGS_BACKEND=memory
    unset DISPLAY WAYLAND_DISPLAY DBUS_STARTER_ADDRESS DBUS_STARTER_BUS_TYPE
    export IBUS_ADDRESS="unix:path=$private/ibus.sock" IBUS_COMPONENT_PATH="$private/components"
    export IBUS_ADDRESS_FILE="$private/ibus-address"
    "$engine" --component-xml "$engine" >"$private/components/borno.xml"
    "${IBUS_DAEMON:-ibus-daemon}" --single --panel=disable --config=disable \
        --emoji-extension=disable --cache=none --address="$IBUS_ADDRESS" >"$private/daemon.log" 2>&1 &
    daemon=$!
    trap "kill \"\$daemon\" 2>/dev/null || :; wait \"\$daemon\" 2>/dev/null || :" 0
    attempt=0
    until [ -S "$private/ibus.sock" ]; do
        attempt=$((attempt + 1))
        if [ "$attempt" -gt 100 ] || ! kill -0 "$daemon" 2>/dev/null; then
            cat "$private/daemon.log" >&2
            echo "Private IBus daemon did not open its socket." >&2
            exit 1
        fi
        sleep .05
    done
    if ! timeout --kill-after=2s 35s "$fixture"; then
        cat "$private/daemon.log" >&2
        exit 1
    fi
' sh "$private" "$1" "$2"

# Optional IBus adapter

**Status: native adapter preview.** The Rust engine and command-line tool
need no IBus libraries. On a Linux development machine the optional adapter
links dynamically to the system's official libibus; no direct compositor
integration, hand-written D-Bus protocol, keyboard-device hook, or cross-app
key interception is used. The C translation unit binds the GObject
lifecycle/API; Rust still owns every edit and every layout. A future Fcitx5
adapter can reuse `borno_linux::InputContext` without libibus.

## Build and verify without installing

Requirements: Rust 1.85+, C compiler, make, pkg-config, libibus development
headers 1.5.28 or newer, plus an IBus daemon and dbus-run-session for the full
transport fixture. The default executable and generated component descriptor
are staged under `target/ibus/`. No target installs or selects a keyboard.

```sh
make verify      # Rust only: formatter, linter and tests
make ibus-check  # real libibus GObject + Rust ABI test; no sockets needed
make ibus-smoke  # separate daemon, bus, two fake editors and protected fields
```

The last command requires a Linux runtime that allows private Unix sockets.
It does not contact the running desktop service. A future package must
generate a component descriptor for the **final** binary path, instead of
shipping the build machine's path. The executable normally starts through
IBus' component activation, not as a manually launched keyboard service.

The descriptor advertises `borno`, `borno-avro`, `borno-khipro`,
`borno-national`, `borno-probhat`, and `borno-latin`. The phonetic variants
request a US Latin keymap for Romanized Bangla; the two positional layouts
and Latin don't override the host layout. IBus keycodes are already in
evdev space for reviewed GTK clients; do not subtract eight a second time.
Phonetic letters follow the decoded keysym, including remaps; fixed letters
use their ANSI position. Left Alt, Control, Super, forwarded/released keys,
and unavailable Level3 bindings remain with the application.

## Focus and privacy

- The engine waits for identified focus, an enabled session, and
  preedit/focus capabilities. This preview accepts the GTK 3/4 IBus module
  client routes (including when those modules are used on Wayland). It
  intentionally passes through unmatched frontends, XIM, Qt, GNOME Shell's
  bridge and the generic `wayland` bridge pending integration testing.
- The adapter reads the daemon-delivered cached content type before decoding
  a key. Password, PIN, private, hidden-text, Latin-only, terminal, structured
  or unknown purposes pass through. A toolkit that fails to identify a
  protected field can't be corrected by the engine. These client labels are
  a compatibility gate, not authentication or a new security boundary.
- Dropping focus or resetting discards the draft. There's no focus-out commit.
  If a toolkit reuses a context, widget changes must still reach IBus as a
  focus/reset/content change; the adapter cannot observe widget identity it
  is not given. No delayed key/editor work can cross the boundary.
- Borno does not log input, request surrounding text, or retain unsolicited
  surrounding text. The framework itself can transiently deserialize text
  before the base API calls our no-op handler. There is no history or learning.

## Design references

- [Public IBusEngine API](https://ibus.github.io/docs/ibus-1.5/IBusEngine.html)
  and [input context API](https://ibus.github.io/docs/ibus-1.5/IBusInputContext.html).
- [Pinned libibus 1.5.32 broker](https://github.com/ibus/ibus/blob/1.5.32/bus/inputcontext.c)
  and its [engine proxy](https://github.com/ibus/ibus/blob/1.5.32/bus/engineproxy.c)
  for focus/content order and cached content equality; [GTK input](https://github.com/ibus/ibus/blob/1.5.32/client/gtk2/ibusimcontext.c)
  for text and keycode normalization. [Hidden-text wire bit](https://github.com/ibus/ibus/blob/main/src/ibustypes.h)
  is recognized even when building against the older headers.
- [IBus Avro](https://github.com/sarim/ibus-avro/tree/dd521a139af0b4bb64eaeeca44fef03f5fb770cf)
  was a read-only reference for standard component/factory integration (local
  pin, MPL 2.0). No source, rules, dictionaries or artwork from that project
  are included. No per-key logging or commit-on-focus-out behavior was adopted.

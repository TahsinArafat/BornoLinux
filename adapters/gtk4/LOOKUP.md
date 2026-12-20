# Optional direct GTK4 candidates

This is an isolated companion to the experimental direct GTK4 input context.
It is not part of the released IBus adapter or the current Debian preview.
The principal input module must integrate it only after real-editor
protected-field tests pass. It doesn't widen the set of supported editors.

## User interaction

The candidate popover uses the normal GTK theme and stays with the exact
client's caret. It does not grab focus or accept mouse input. When there is
a choice, **Down** and **Up** highlight it and **Enter** applies it. Plain
**Enter** and **Space** still keep the typed Bangla. **Escape** first dismisses
a highlighted choice. Digits and modified keypresses remain ordinary input.
Emoji is an exact Bengali-word option, never automatic insertion.

Rows come from the same offline Rust index as Borno on Mac. The first row
is the unchanged composition; up to four alternatives and one exact emoji
can follow. Ranking happens asynchronously. Pending work is revoked on a
new composition, lost focus/access, preference change, or deadline. A slow
load gets slower polling for up to 30 seconds, then the still-current literal
can stay visible without retaining a pending request or valid option index.

## Owner contract

Only call `mark` after the current preedit is successfully published and
revalidated. Pass the actual live epoch and a copy of that published literal.
Use `set_rect` for the client-relative GTK caret; hidden or invalid geometry
must not display an off-anchor popup. Call `reset(TRUE, TRUE)` when the
host becomes masked, access changes, ownership changes, or the context loses
focus. `reset(FALSE, FALSE)` suffices for a completed edit in the same client.
Call `free` before freeing the borrowed Rust handle.

The owner provides callbacks to acquire only the exact active visible editor
and to commit only after rechecking that same state. The lookup also rechecks
before firing a timer, painting, moving selection, or accepting an option.
The guarded owner must continue to check actual widget visibility and
ordinary purpose before decoding any key. Connect preference values as
`set_options(enabled, emoji)` without changing their existing meaning.

Optional Bornomala Regular/Bold uses an isolated PangoFc map constructed
with the trusted bundled files (SIL OFL 1.0). It is set only on Bengali
candidate labels, not the editor or the rest of the application. Emoji uses
system glyphs. If the optional map cannot load, use GTK's normal font.
No font is installed or added to the global map.

## Developer checks

From the source root, on a Linux build environment with GTK 4.14,
Pango/Freetype, Fontconfig, and the usual Rust/C tools:

```sh
make -C adapters/gtk4 -f lookup.mk check
```

This checks an unbound/expired editor without a display, and independently
resolves and shapes text from the exact private Bornomala files. It does not
verify popup geometry or system integration. On a separately provisioned,
disposable display, the following exercises a real stock GtkText **fixture**
and native GtkPopover using only synthetic compositions:

```sh
make -C adapters/gtk4 -f lookup.mk check-display
```

Before opt-in packaging, verify the actual GTK input-module entry point
across a visible-to-masked change on the same focused widget, app/focus/layout
changes, pending rank, a clipped/disabled caret, no retained popup text after
dismissal, and keyboard-only acceptance on actual Noble X11 and Wayland
test windows. This helper does not select a desktop input source.

Primary APIs: [GTK caret coordinates](https://docs.gtk.org/gtk4/method.IMContext.set_cursor_location.html),
[nonmodal popovers](https://docs.gtk.org/gtk4/method.Popover.set_autohide.html),
[widget-scoped font maps](https://docs.gtk.org/gtk4/method.Widget.set_font_map.html),
and [private PangoFc configuration](https://docs.gtk.org/PangoFc/method.FontMap.set_config.html).

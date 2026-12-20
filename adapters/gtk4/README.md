# Direct GTK4 Borno development

Do not install development modules system-wide. This is a separate GTK4
`gtk-im-module` GIO extension called `borno-gtk4`. It no longer uses the
withdrawn Borno IBus input route. The extension is registered only when
explicitly selected first in GNOME GTK settings or an isolated developer
process. GTK's cached effective selection is checked again before every
key. A previous GTK module can follow the Borno ID as a fallback. Reopen
apps after changing this setting so their module discovery runs again.

The module processes stock `GtkText` or `GtkEntry` only when the text is
actually visible and editable, the widget has focus, and both widget and
context purpose/hints are ordinary. It rejects `GtkPasswordEntry` even
when revealed, hides and releases the current preedit/candidate session
on visibility or focus changes, and does not request surrounding text.
`GtkTextView`, unknown/custom controls, terminals and other toolkits are
outside this integration. Those fields (and the Latin layout) are handled
by GTK's own Simple input method, not the Rust engine. There is no key
capture outside the toolkit.

The six layouts and suggestion toggles are read from Borno's existing
private preferences file when the editor activates. The active client watches
the Guide's atomic preference changes without doing I/O during key processing.
Phonetic layouts support offline candidates. A separate, app-local
Bornomala map is used only for Bengali suggestion labels when installed.
No suggestion automatically replaces the typed spelling.

The fixed layouts use checked XKB-compatible keycodes only on GTK4
Wayland or X11. Wayland [adds eight to evdev codes](https://github.com/GNOME/gtk/blob/4.14.2/gdk/wayland/gdkseat-wayland.c#L1321-L1338),
and X11 [passes the XKB keycode](https://github.com/GNOME/gtk/blob/4.14.2/gdk/x11/gdkdevicemanager-xi2.c#L1477-L1488).
The adapter removes that offset once. Missing positions and other backends
do not map a fixed key.

## Developer checks (no install)

```sh
make -C adapters/gtk4 check-policy
make -C adapters/gtk4 check
```

The tests cover fail-closed policy, bounded configuration, native GIO
loading without default activation, and independent candidate/font
contracts. They do not replace real GTK widget tests. Before distributing
a package, test the **exact built archive** in a disposable Ubuntu 24.04
session. Include an already-focused field changing from visible to
masked, a revealed password, PIN/private fields, the no-opt-in case,
ordinary layout and candidate behavior, opt-in restoration, and migration
from the original IBus preview. Do not use the old previews as substitutes.

Primary interfaces: [GTK IMContext](https://docs.gtk.org/gtk4/class.IMContext.html)
and the [GtkText client binding](https://github.com/GNOME/gtk/blob/4.14.2/gtk/gtktext.c#L2080-L2103).

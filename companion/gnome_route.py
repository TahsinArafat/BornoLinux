"""Access one GNOME preference and probe the installed GTK4 module without changing it."""
from __future__ import annotations

import os
from pathlib import Path
import stat
import subprocess

from gi.repository import Gio, GLib

from preferences import GTK4_ROUTE


SCHEMA = "org.gnome.desktop.interface"
KEY = "gtk-im-module"
LIBRARY = "libim-borno-gtk4.so"
MULTIARCH = {"x86_64": "x86_64-linux-gnu", "aarch64": "aarch64-linux-gnu"}
DISCOVERY_PROBE = """
import sys
import gi
gi.require_version("Gtk", "4.0")
from gi.repository import Gtk

if not Gtk.init_check():
    raise SystemExit(1)
# Ask for GTK's actually chosen module, not a forced context ID.
# Do not create a window or widget, set a setting, or route any key.
context = Gtk.IMMulticontext.new()
if context.get_context_id() != sys.argv[1]:
    raise SystemExit(1)
preedit, _attrs, cursor = context.get_preedit_string()
raise SystemExit(0 if preedit == "" and cursor == 0 else 1)
"""


class GnomeSettings:
    def __init__(self, settings):
        self.settings = settings

    @classmethod
    def open(cls):
        source = Gio.SettingsSchemaSource.get_default()
        schema = source.lookup(SCHEMA, True) if source is not None else None
        if schema is None or not schema.has_key(KEY):
            return None
        if not schema.get_key(KEY).get_value_type().equal(GLib.VariantType.new("s")):
            return None
        return cls(Gio.Settings.new_full(schema, None, None))

    def effective(self):
        return self.settings.get_string(KEY)

    def user_value(self):
        value = self.settings.get_user_value(KEY)
        return value.get_string() if value is not None else None

    def writable(self):
        return self.settings.is_writable(KEY)

    def set_user_value(self, value):
        if value is None:
            self.settings.reset(KEY)
        elif not self.settings.set_string(KEY, value):
            return False
        Gio.Settings.sync()
        return self.user_value() == value


def ubuntu_noble():
    try:
        platform = {
            key: value.strip('"\'')
            for line in Path("/etc/os-release").read_text(encoding="utf-8").splitlines()
            if not line.startswith("#") and "=" in line
            for key, value in (line.split("=", 1),)
        }
    except (OSError, UnicodeError):
        return False
    return platform.get("ID") == "ubuntu" and platform.get("VERSION_ID") == "24.04"


def module_identity() -> tuple[int, int, int, int] | None:
    """Fingerprint the system-installed file, not an app's override paths."""
    machine = MULTIARCH.get(os.uname().machine)
    if machine is None:
        return None
    location = Path("/usr/lib") / machine / "gtk-4.0/4.0.0/immodules" / LIBRARY
    try:
        info = location.lstat()
    except OSError:
        return None
    if (not stat.S_ISREG(info.st_mode) or info.st_uid != 0 or info.st_mode & 0o022 or
            info.st_size == 0):
        return None
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns


def enable_blocker(backend) -> str | None:
    if backend is None or not backend.writable():
        return "A writable GNOME GTK input setting was not found."
    desktops = {part.upper() for part in os.environ.get("XDG_CURRENT_DESKTOP", "").split(":")}
    if not ubuntu_noble() or "GNOME" not in desktops:
        return "This Direct GTK4 build is for the Ubuntu 24.04 GNOME desktop."
    if os.environ.get("XDG_SESSION_TYPE") not in ("wayland", "x11"):
        return "Open the Guide from your signed-in GNOME desktop session."
    if "GTK_IM_MODULE" in os.environ:
        return "GTK_IM_MODULE is already set in this session. Borno won’t override it."
    if module_identity() is None:
        return "The Direct GTK4 module is not installed. The Guide still works for practice."
    return None


def probe_direct_module() -> tuple[int, int, int, int] | None:
    """Read-only child probe. This environment exists only for the child process."""
    before = module_identity()
    if before is None:
        return None
    env = dict(os.environ)
    for name in ("GTK_PATH", "GTK_MODULES", "GTK_EXE_PREFIX", "GTK_DATA_PREFIX",
                 "GIO_EXTRA_MODULES", "GIO_MODULE_DIR", "GI_TYPELIB_PATH",
                 "LD_PRELOAD", "LD_LIBRARY_PATH", "GTK_IM_MODULE_FILE"):
        env.pop(name, None)
    env.update({"GTK_IM_MODULE": GTK4_ROUTE, "GSETTINGS_BACKEND": "memory", "NO_AT_BRIDGE": "1"})
    try:
        process = subprocess.run(
            ["/usr/bin/python3", "-I", "-B", "-c", DISCOVERY_PROBE, GTK4_ROUTE],
            env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL, timeout=3, check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    return before if process.returncode == 0 and module_identity() == before else None

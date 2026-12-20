#!/usr/bin/python3 -B
"""Check the real Gio schema and GLib key-file reader without a real desktop write."""
from pathlib import Path
import os
import sys
from tempfile import TemporaryDirectory


os.environ["GSETTINGS_BACKEND"] = "memory"
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from gi.repository import GLib

from unittest.mock import patch

import gnome_route
from gnome_route import GnomeSettings, probe_direct_module
from preferences import GTK4_ROUTE, GtkRoute, Preferences, SettingsError, direct_override


def main():
    backend = GnomeSettings.open()
    if backend is None:
        raise SystemExit("need the GNOME desktop interface schema to run this test")
    with TemporaryDirectory() as isolated:
        prefs = Preferences(Path(isolated) / "borno" / "preferences.ini")
        route = GtkRoute(prefs, backend)
        assert backend.user_value() is None
        expected = direct_override(backend.effective())
        assert route.enable() and backend.user_value() == expected
        assert route.restore() and backend.user_value() is None
        assert backend.set_user_value("fcitx")
        assert route.enable() and backend.user_value() == "borno-gtk4:fcitx"
        assert route.restore() and backend.user_value() == "fcitx"
        assert route.enable()
        assert backend.set_user_value("wayland")
        try:
            route.restore()
        except SettingsError:
            pass
        else:
            raise AssertionError("externally changed preference was not protected")
        assert backend.user_value() == "wayland"
        route.forget_if_changed()
        prefs.set_layout("probhat")
        prefs.set_suggestion("enabled", True)
        prefs.set_suggestion("emoji", False)
        native = GLib.KeyFile.new()
        native.load_from_file(str(prefs.path), GLib.KeyFileFlags.NONE)
        assert native.get_string("Layout", "active") == "probhat"
        assert native.get_boolean("Suggestions", "enabled")
        assert not native.get_boolean("Suggestions", "emoji")
    # The probe's process-only GTK selector must never leak into this
    # executable, and a module replaced during the probe cannot be enabled.
    stamp, changed = (1, 2, 3, 4), (5, 6, 7, 8)
    initial = os.environ.get("GTK_IM_MODULE")
    with patch.object(gnome_route, "module_identity", side_effect=[stamp, stamp]):
        with patch.object(gnome_route.subprocess, "run") as child:
            child.return_value.returncode = 0
            assert probe_direct_module() == stamp
            assert child.call_args.kwargs["env"]["GTK_IM_MODULE"] == GTK4_ROUTE
            assert child.call_args.kwargs["env"]["GSETTINGS_BACKEND"] == "memory"
            assert os.environ.get("GTK_IM_MODULE") == initial
    with patch.object(gnome_route, "module_identity", side_effect=[stamp, changed]):
        with patch.object(gnome_route.subprocess, "run") as child:
            child.return_value.returncode = 0
            assert probe_direct_module() is None
    with patch.object(gnome_route, "module_identity", return_value=None):
        with patch.object(gnome_route.subprocess, "run") as child:
            assert probe_direct_module() is None
            child.assert_not_called()
    print("PASS: Gio memory-only Direct GTK4 setup, exact undo, GLib layout/preferences and guarded module probing")


if __name__ == "__main__":
    main()

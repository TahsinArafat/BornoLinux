"""Offline checks. BORNO_TEST_CLI may name the built native Rust CLI."""
from pathlib import Path
import os
import stat
import sys
import tempfile
import unittest


sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from engine import (ALL_CODES, LAYOUTS, FIXED_SAMPLES, EngineError, convert,
                    generate_map, key_legend, validate_map)
from preferences import GTK4_ROUTE, GtkRecord, GtkRoute, Preferences, SettingsError, direct_override
from stage import FONT_FILES, verified_fonts


class FakeBackend:
    def __init__(self, value=None, locked=False, fail=False, default=""):
        self.value = value
        self.default = default
        self.locked = locked
        self.fail = fail
        self.writes = []

    def effective(self):
        return self.default if self.value is None else self.value

    def user_value(self):
        return self.value

    def writable(self):
        return not self.locked

    def set_user_value(self, value):
        self.writes.append(value)
        if self.fail:
            return False
        self.value = value
        return True


class PreferenceTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.prefs = Preferences(Path(tmp.name) / "borno" / "preferences.ini")

    def test_defaults_have_no_side_effects_and_writes_preserve_keys(self):
        self.assertEqual(self.prefs.suggestions(), (True, True))
        self.assertEqual(self.prefs.layout(), "borno")
        self.assertFalse(self.prefs.path.parent.exists())
        self.prefs.set_suggestion("emoji", False)
        self.prefs.set_layout("national")
        self.assertEqual(self.prefs.suggestions(), (True, False))
        route = GtkRoute(self.prefs, FakeBackend("fcitx"))
        route.enable()
        self.prefs.set_suggestion("enabled", False)
        self.assertEqual(self.prefs.gtk_record(), GtkRecord("fcitx", "borno-gtk4:fcitx"))
        self.assertEqual(self.prefs.suggestions(), (False, False))
        self.assertEqual(self.prefs.layout(), "national")
        self.assertEqual(stat.S_IMODE(self.prefs.path.stat().st_mode), 0o600)
        self.assertEqual(stat.S_IMODE(self.prefs.path.parent.stat().st_mode), 0o700)

    def test_all_layout_ids_persist_only_when_explicitly_set(self):
        for layout in LAYOUTS:
            self.prefs.set_layout(layout)
            self.assertEqual(Preferences(self.prefs.path).layout(), layout)
        with self.assertRaises(ValueError):
            self.prefs.set_layout("not-a-layout")
        self.assertEqual(self.prefs.layout(), "latin")

    def test_restore_unset_empty_custom_and_distribution_default(self):
        for original, default, applied in (
            (None, "", GTK4_ROUTE), ("", "wayland", GTK4_ROUTE),
            (None, "wayland", "borno-gtk4:wayland"),
            ("fcitx:ibus", "", "borno-gtk4:fcitx:ibus"),
        ):
            with self.subTest(original=original, default=default):
                bus = FakeBackend(original, default=default)
                route = GtkRoute(self.prefs, bus)
                self.assertTrue(route.enable())
                self.assertEqual(self.prefs.gtk_record(), GtkRecord(original, applied))
                self.assertTrue(route.restore())
                self.assertEqual(bus.writes, [applied, original])
                self.assertIsNone(self.prefs.gtk_record())

    def test_existing_direct_route_not_claimed_or_overwritten(self):
        bus = FakeBackend("borno-gtk4:fcitx")
        route = GtkRoute(self.prefs, bus)
        self.assertFalse(route.enable())
        self.assertFalse(route.restore())
        self.assertEqual(bus.writes, [])
        self.assertFalse(self.prefs.path.exists())
        bus.value = "fcitx"
        self.assertTrue(route.enable())
        bus.value = "borno-gtk4:wayland"
        with self.assertRaisesRegex(SettingsError, "did not overwrite"):
            route.restore()
        self.assertEqual(bus.value, "borno-gtk4:wayland")
        route.forget_if_changed()
        self.assertIsNone(self.prefs.gtk_record())

    def test_legacy_ibus_backup_can_undo_but_cannot_enable_ibus(self):
        self.prefs.path.parent.mkdir(mode=0o700)
        self.prefs.path.write_text('[GnomeGtkIntegration]\nprevious-user-value="wayland"\n', encoding="utf-8")
        bus = FakeBackend("ibus")
        route = GtkRoute(self.prefs, bus)
        self.assertEqual(self.prefs.gtk_record(), GtkRecord("wayland", "ibus"))
        with self.assertRaisesRegex(SettingsError, "Restore or forget"):
            route.enable()
        self.assertEqual(bus.writes, [])
        self.assertTrue(route.restore())
        self.assertEqual(bus.writes, ["wayland"])
        self.assertTrue(route.enable())
        self.assertEqual(bus.writes[-1], "borno-gtk4:wayland")

    def test_only_known_route_prefix_and_parseable_fallbacks(self):
        self.assertEqual(direct_override("ibus:borno-gtk4:fcitx"),
                         "borno-gtk4:ibus:fcitx")
        for prior in ("other [unsafe]", "fcitx\nname", "::", "x" * 1100):
            with self.subTest(prior=prior), self.assertRaises(SettingsError):
                direct_override(prior)

    def test_locked_failure_and_corrupt_preferences_never_claim_enable(self):
        bus = FakeBackend(locked=True)
        with self.assertRaises(SettingsError):
            GtkRoute(self.prefs, bus).enable()
        self.assertEqual(bus.writes, [])
        bus.locked = False
        bus.fail = True
        with self.assertRaises(SettingsError):
            GtkRoute(self.prefs, bus).enable()
        self.assertIsNone(self.prefs.gtk_record())
        self.prefs.path.write_text("malformed", encoding="utf-8")
        with self.assertRaises(SettingsError):
            self.prefs.set_suggestion("emoji", False)

    def test_symlink_preferences_are_not_replaced_or_followed(self):
        self.prefs.path.parent.mkdir(mode=0o700)
        other = self.prefs.path.parent / "other"
        other.write_text("do not change", encoding="utf-8")
        self.prefs.path.symlink_to(other)
        with self.assertRaises(SettingsError):
            self.prefs.set_suggestion("enabled", False)
        self.assertEqual(other.read_text(encoding="utf-8"), "do not change")


class GuideCoreTests(unittest.TestCase):
    def test_visible_key_identities_and_missing_map(self):
        self.assertEqual(tuple(LAYOUTS), ("borno", "avro", "khipro", "national", "probhat", "latin"))
        self.assertEqual(len(set(ALL_CODES)), 47)
        self.assertEqual(key_legend("\u200c"), "ZWNJ")
        self.assertEqual(key_legend("\u200d"), "ZWJ")
        self.assertEqual(key_legend("া"), "◌া")
        with self.assertRaises(EngineError):
            validate_map({"national": {}})

    def test_bundled_font_hashes(self):
        folder = verified_fonts()
        self.assertEqual({p.name for p in folder.iterdir()}, set(FONT_FILES))

    @unittest.skipUnless(os.environ.get("BORNO_TEST_CLI"), "test requires the native borno CLI")
    def test_real_guide_engine_round_trip(self):
        cli = Path(os.environ["BORNO_TEST_CLI"]).resolve(strict=True)
        self.assertEqual(convert(cli, "borno", "ami bangla"), "আমি বাংলা")
        self.assertEqual(convert(cli, "avro", "ami"), "আমি")
        self.assertNotEqual(convert(cli, "khipro", "ami"), "ami")
        self.assertEqual(convert(cli, "latin", "Borno 123"), "Borno 123")
        maps = generate_map(cli)
        for layout, (_sample, sequence) in FIXED_SAMPLES.items():
            with self.subTest(layout=layout):
                self.assertEqual(len(maps[layout]), 47)
                self.assertEqual("".join(maps[layout][str(code)][level] for code, level in sequence),
                                 "বাংলা")
        self.assertEqual(maps["probhat"]["19"][2], "₹")
        self.assertEqual(maps["national"]["5"][3], "৲")


if __name__ == "__main__":
    unittest.main()

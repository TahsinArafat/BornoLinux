#!/usr/bin/python3
"""Native GTK companion for Borno Linux. The Guide is not an input daemon."""
from __future__ import annotations

import ctypes
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
gi.require_version("PangoCairo", "1.0")
from gi.repository import Gdk, Gio, GLib, Gtk, Pango, PangoCairo

from engine import (EXAMPLES, FIXED, FIXED_SAMPLES, KEY_ROWS, LAYERS, LAYOUTS,
                    MAX_PREVIEW_CHARS, EngineError, convert, key_legend, validate_map)
from gnome_route import GnomeSettings, enable_blocker, module_identity, probe_direct_module
from preferences import GtkRoute, Preferences, SettingsError, is_direct


APP_ID = "org.borno.Guide"
RESOURCES = Path(__file__).resolve().parent
ENGINE = Path("/usr/libexec/borno/borno")
USAGE = "Usage: borno-guide [--preferences | --setup | --layout NAME]"
MOD = Gdk.ModifierType


def private_fonts() -> bool:
    """Register exact bundled fonts in this process only; no font installation."""
    try:
        lib = ctypes.CDLL("libfontconfig.so.1")
        lib.FcConfigGetCurrent.restype = ctypes.c_void_p
        lib.FcConfigAppFontAddFile.argtypes = (ctypes.c_void_p, ctypes.c_char_p)
        lib.FcConfigAppFontAddFile.restype = ctypes.c_int
        config = lib.FcConfigGetCurrent()
        if not config:
            return False
        for name in ("Bornomala-Regular.ttf", "Bornomala-Bold.ttf"):
            if not lib.FcConfigAppFontAddFile(config, os.fsencode(RESOURCES / "fonts" / name)):
                return False
        fontmap = PangoCairo.FontMap.get_default()
        fontmap.changed()
        return any(family.get_name() == "Bornomala" for family in fontmap.list_families())
    except (OSError, AttributeError):
        return False


def label(text: str, *classes: str) -> Gtk.Label:
    widget = Gtk.Label(label=text, xalign=0, wrap=True)
    widget.set_line_wrap_mode(Pango.WrapMode.WORD_CHAR)
    for cls in classes:
        widget.get_style_context().add_class(cls)
    return widget


def column(gap=12) -> Gtk.Box:
    return Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=gap)


def row(gap=12) -> Gtk.Box:
    return Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=gap)


def add(container: Gtk.Box, *widgets) -> None:
    for widget in widgets:
        container.pack_start(widget, False, False, 0)


def card(*widgets) -> Gtk.Box:
    box = column()
    box.get_style_context().add_class("borno-card")
    add(box, *widgets)
    return box


def accessible(widget: Gtk.Widget, name: str) -> None:
    widget.get_accessible().set_name(name)


class Guide(Gtk.ApplicationWindow):
    def __init__(self, app, fonts):
        super().__init__(application=app, title="Borno Guide", default_width=856, default_height=688)
        self.set_icon_name(APP_ID)
        self.fonts_loaded = fonts
        self.prefs = Preferences()
        self.gnome = GnomeSettings.open()
        self.route = GtkRoute(self.prefs, self.gnome) if self.gnome is not None else None
        self.profile = "borno"
        self.level = 0
        self.right_alt = False
        self.preview_epoch = 0
        self.timer = 0
        self.in_flight = False
        self.closed = False
        self.worker = ThreadPoolExecutor(max_workers=1, thread_name_prefix="borno-practice")
        self.route_probe = ThreadPoolExecutor(max_workers=1, thread_name_prefix="borno-gtk-check")
        self.probe_in_flight = False
        self.probe_attempted = False
        self.probe_result = None
        self.connect("destroy", self.on_destroy)
        try:
            self.maps = json.loads((RESOURCES / "fixed-maps.json").read_text(encoding="utf-8"))
            validate_map(self.maps)
        except (OSError, ValueError, EngineError):
            self.maps = None

        self.stack = Gtk.Stack(transition_type=Gtk.StackTransitionType.NONE, hhomogeneous=False, vhomogeneous=False)
        switcher = Gtk.StackSwitcher(stack=self.stack, halign=Gtk.Align.CENTER)
        accessible(switcher, "Borno Guide sections")
        header = Gtk.HeaderBar(title="Borno Guide", show_close_button=True)
        self.set_titlebar(header)
        header.set_custom_title(switcher)
        for page_id, title, content in (
            ("overview", "Overview", self.overview()), ("layouts", "Layouts", self.layouts()),
            ("preferences", "Preferences", self.settings()), ("setup", "Set Up", self.setup()),
        ):
            scroll = Gtk.ScrolledWindow(hscrollbar_policy=Gtk.PolicyType.NEVER)
            padded = column()
            padded.set_border_width(22)
            padded.pack_start(content, False, False, 0)
            scroll.add(padded)
            self.stack.add_titled(scroll, page_id, title)
        self.add(self.stack)
        self.stack.connect("notify::visible-child-name", self.refresh_visible)
        self.show_all()
        self.refresh_layout()
        self.navigate("overview")
        self.refresh_setup()

    def navigate(self, page: str) -> None:
        self.stack.set_visible_child_name(page)

    def refresh_visible(self, *_args):
        name = self.stack.get_visible_child_name()
        if name == "preferences":
            self.refresh_settings()
        if name == "setup":
            self.refresh_setup()
            if not self.probe_attempted:
                self.start_route_probe()

    def overview(self) -> Gtk.Box:
        home = column(16)
        hero = row(22)
        hero.get_style_context().add_class("borno-hero")
        mark = Gtk.Label(label="ব", valign=Gtk.Align.CENTER)
        mark.get_style_context().add_class("borno-mark")
        accessible(mark, "Bengali letter Bo")
        hero.pack_start(mark, False, False, 0)
        pitch = column(8)
        add(pitch, label("BANGLA KEYBOARD · LINUX", "borno-eyebrow"),
            label("Get comfortable typing Bangla", "borno-title"),
            label("Explore six layouts, try a word, and set up Borno without leaving the Guide."))
        hero.pack_start(pitch, True, True, 0)
        actions = row(10)
        browse = Gtk.Button(label="Explore layouts")
        browse.get_style_context().add_class("suggested-action")
        browse.connect("clicked", lambda *_: self.navigate("layouts"))
        setup = Gtk.Button(label="Set up the keyboard")
        setup.connect("clicked", lambda *_: self.navigate("setup"))
        add(actions, browse, setup)
        add(home, hero, actions, card(label("A practice space, not your keyboard", "borno-heading"),
             label("The Guide never changes your active input source. Practice stays in this window. "
                   "Use Set Up for the optional Direct GTK4 keyboard. Practice does not enable it.")),
             card(label("Off by itself. Offline by design.", "borno-heading"),
                  label("Suggestions are local and optional. Your spelling stays as typed unless you pick an alternative.")))
        return home

    def practice_entry(self, name: str, prompt: str) -> Gtk.Entry:
        entry = Gtk.Entry(placeholder_text=prompt, max_length=MAX_PREVIEW_CHARS)
        # Prevent the active desktop IM from translating a Guide exercise before
        # its local renderer receives it. This is per widget, not a system setting.
        entry.set_property("im-module", "gtk-im-context-simple")
        accessible(entry, name)
        return entry

    def layouts(self) -> Gtk.Box:
        box = column(12)
        controls = row()
        self.layout_choice = Gtk.ComboBoxText()
        accessible(self.layout_choice, "Practice layout")
        for profile, (title, _description) in LAYOUTS.items():
            self.layout_choice.append(profile, title)
        self.layout_choice.set_active_id(self.profile)
        self.layout_choice.connect("changed", self.pick_layout)
        sample = Gtk.Button(label="Try a sample")
        sample.connect("clicked", self.sample)
        clear = Gtk.Button(label="Clear")
        clear.connect("clicked", self.clear)
        add(controls, self.layout_choice, sample, clear)
        self.description = label("")
        self.roman = self.practice_entry("Roman keys for practice", "Type Roman keys here")
        self.roman.connect("changed", self.schedule_preview)
        self.result = label("", "borno-bengali", "borno-preview")
        self.result.set_selectable(True)
        accessible(self.result, "Practice result")
        self.phonetic = card(self.roman, self.result)
        self.fixed_input = self.practice_entry("Positional practice input", "Type on the physical keyboard or click keycaps")
        self.fixed_input.get_style_context().add_class("borno-bengali")
        self.fixed_input.connect("key-press-event", self.fixed_press)
        self.fixed_input.connect("key-release-event", self.fixed_release)
        self.fixed_input.connect("focus-out-event", self.focus_out)
        self.fixed_note = label("")
        self.fixed = card(self.fixed_input, self.fixed_note)
        self.tab_choices = row(8)
        self.tiles = column(7)
        self.display_help = label("", "borno-muted")
        add(box, controls, self.description, self.phonetic, self.fixed,
            self.tab_choices, self.tiles, self.display_help)
        return box

    def pick_layout(self, picker):
        selected = picker.get_active_id()
        if selected and selected != self.profile:
            self.profile = selected
            self.level = 0
            self.right_alt = False
            self.roman.set_text("")
            self.fixed_input.set_text("")
            self.refresh_layout()

    def refresh_layout(self):
        fixed = self.profile in FIXED
        self.description.set_text(LAYOUTS[self.profile][1])
        self.phonetic.set_visible(not fixed)
        self.fixed.set_visible(fixed)
        self.display_help.set_text(
            "Right Alt is AltGr on many keyboards. The buttons change the map, "
            "not the modifiers held on your physical keyboard. A dash is unmapped."
            if fixed else "This is a local practice preview. It does not change the desktop input source.")
        if fixed:
            self.fixed_note.set_text("Try " + FIXED_SAMPLES[self.profile][0] + " to type বাংলা.")
        self.refresh_tiles()
        self.schedule_preview()

    def layer_changed(self, _widget, level):
        self.level = level
        self.refresh_tiles()

    def refresh_tiles(self):
        for holder in (self.tab_choices, self.tiles):
            for child in holder.get_children():
                child.destroy()
        fixed = self.profile in FIXED
        categories = LAYERS if fixed else tuple(category for category, _ in EXAMPLES.get(self.profile, ()))
        for i, name in enumerate(categories):
            button = Gtk.ToggleButton(label=name)
            button.set_active(i == self.level)
            button.connect("clicked", self.layer_changed, i)
            add(self.tab_choices, button)
        if fixed:
            if self.maps is None:
                add(self.tiles, label("The positional map is missing. Reinstall the verified package."))
            else:
                self.render_keymap()
        elif self.profile in EXAMPLES:
            variants = EXAMPLES[self.profile][self.level][1]
            picks = Gtk.FlowBox(selection_mode=Gtk.SelectionMode.NONE, min_children_per_line=3,
                                max_children_per_line=6, row_spacing=8, column_spacing=8)
            for value in variants:
                tile = Gtk.Button(label=value)
                accessible(tile, f"Practice {value}")
                tile.connect("clicked", lambda _button, value=value: self.roman.set_text(value))
                picks.add(tile)
            add(self.tiles, picks)
        self.tab_choices.show_all()
        self.tiles.show_all()

    def render_keymap(self):
        selected = self.maps[self.profile]
        for sequence in KEY_ROWS:
            key_row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=4, homogeneous=True)
            for code, key in sequence:
                text = selected[str(code)][self.level]
                face = column(2)
                physical = Gtk.Label(label=key.upper())
                physical.get_style_context().add_class("borno-key-id")
                glyph = Gtk.Label(label=key_legend(text))
                glyph.get_style_context().add_class("borno-bengali")
                add(face, physical, glyph)
                button = Gtk.Button(sensitive=bool(text))
                button.get_style_context().add_class("borno-key")
                button.add(face)
                accessible(button, f"{key}, {LAYERS[self.level]}: {key_legend(text)}")
                button.connect("clicked", lambda _button, value=text: self.insert_fixed(value, refocus=True))
                key_row.pack_start(button, True, True, 0)
            add(self.tiles, key_row)

    def clear(self, *_args):
        self.roman.set_text("")
        self.fixed_input.set_text("")

    def sample(self, *_args):
        if self.profile in FIXED and self.maps is not None:
            keys = self.maps[self.profile]
            self.fixed_input.set_text("".join(keys[str(code)][level]
                                      for code, level in FIXED_SAMPLES[self.profile][1]))
        elif self.profile not in FIXED:
            self.roman.set_text({"borno": "ami bangla", "avro": "ami bangla",
                                 "khipro": "ami baMla", "latin": "Hello from Borno"}[self.profile])
            self.roman.set_position(-1)

    def insert_fixed(self, value, refocus=False):
        if not value:
            return
        if refocus:
            self.fixed_input.grab_focus()
        bounds = self.fixed_input.get_selection_bounds()
        if bounds:
            self.fixed_input.delete_selection()
        position = self.fixed_input.get_position()
        added = self.fixed_input.get_buffer().insert_text(position, value, len(value))
        self.fixed_input.set_position(position + added)

    def fixed_press(self, _entry, event):
        if self.profile not in FIXED or self.maps is None:
            return False
        if event.hardware_keycode == 108 or event.keyval in (Gdk.KEY_Alt_R, Gdk.KEY_ISO_Level3_Shift):
            self.right_alt = True
            return True
        if event.state & (MOD.CONTROL_MASK | MOD.SUPER_MASK | MOD.META_MASK):
            return False
        if event.state & MOD.MOD1_MASK and not self.right_alt:
            return False
        # GTK's XKB hardware keycodes use evdev+8, unlike Linux input events.
        code = str(event.hardware_keycode - 8)
        levels = self.maps[self.profile].get(code)
        if levels is None:
            return False
        level = int(bool(event.state & MOD.SHIFT_MASK))
        if self.right_alt or event.state & MOD.MOD5_MASK:
            level += 2
        self.insert_fixed(levels[level])
        return True

    def fixed_release(self, _entry, event):
        if event.hardware_keycode == 108 or event.keyval in (Gdk.KEY_Alt_R, Gdk.KEY_ISO_Level3_Shift):
            self.right_alt = False
            return True
        return False

    def focus_out(self, *_args):
        self.right_alt = False
        return False

    def schedule_preview(self, *_args):
        self.preview_epoch += 1
        if self.timer:
            GLib.source_remove(self.timer)
            self.timer = 0
        if self.profile in FIXED or self.closed:
            return
        if not self.roman.get_text():
            self.result.set_text("Your preview appears here.")
        elif not self.in_flight:
            self.timer = GLib.timeout_add(45, self.start_preview)

    def start_preview(self):
        self.timer = 0
        if self.closed or self.in_flight or self.profile in FIXED:
            return GLib.SOURCE_REMOVE
        generation = self.preview_epoch
        self.in_flight = True
        future = self.worker.submit(convert, ENGINE, self.profile, self.roman.get_text())
        future.add_done_callback(lambda result: GLib.idle_add(self.apply_preview, generation, result))
        return GLib.SOURCE_REMOVE

    def apply_preview(self, generation, future):
        self.in_flight = False
        if self.closed:
            return GLib.SOURCE_REMOVE
        if generation == self.preview_epoch and self.profile not in FIXED:
            try:
                self.result.set_text(future.result())
            except EngineError:
                self.result.set_text("Practice engine unavailable. Reinstall the verified package.")
        else:
            self.schedule_preview()
        return GLib.SOURCE_REMOVE

    def settings(self):
        pane = column(14)
        self.word_switch = Gtk.Switch(valign=Gtk.Align.CENTER)
        self.emoji_switch = Gtk.Switch(valign=Gtk.Align.CENTER)
        self.word_switch.connect("notify::active", self.toggle_pref, "enabled")
        self.emoji_switch.connect("notify::active", self.toggle_pref, "emoji")
        self.updating_switches = False
        self.settings_status = label("", "borno-muted")
        self.direct_layout = Gtk.ComboBoxText(halign=Gtk.Align.START)
        accessible(self.direct_layout, "Direct GTK4 typing layout")
        for profile, (title, _description) in LAYOUTS.items():
            self.direct_layout.append(profile, title)
        self.direct_layout.connect("changed", self.save_direct_layout)
        add(pane, label("Preferences", "borno-title"),
            card(label("Typing layout", "borno-heading"),
                 label("Choose Borno’s layout for supported GTK4 text fields. The separate Layouts tab is practice only."),
                 self.direct_layout),
            card(self.setting_row("Offline word suggestions", "Show alternatives while composing in supported apps.", self.word_switch),
                 self.setting_row("Emoji suggestions", "Offer matching emoji. Nothing is inserted unless you choose a row.", self.emoji_switch),
                 self.settings_status),
            card(label("Privacy", "borno-heading"),
                 label("Suggestions run offline. Borno does not save your typing, history, or clipboard."),
                 label("Bengali type: Bornomala 1.0.0.3 (Codepotro, SIL OFL 1.0). "
                       + ("Both bundled faces are available." if self.fonts_loaded else "The system fallback font is in use."))))
        self.refresh_settings()
        return pane

    def setting_row(self, title, explanation, switch):
        pair = row(14)
        captions = column(4)
        add(captions, label(title, "borno-heading"), label(explanation))
        pair.pack_start(captions, True, True, 0)
        pair.pack_start(switch, False, False, 0)
        accessible(switch, title)
        return pair

    def refresh_settings(self):
        self.updating_switches = True
        try:
            on, emoji = self.prefs.suggestions()
            self.word_switch.set_sensitive(True)
            self.emoji_switch.set_sensitive(on)
            self.word_switch.set_active(on)
            self.emoji_switch.set_active(emoji)
            self.direct_layout.set_active_id(self.prefs.layout())
            self.direct_layout.set_sensitive(True)
        except SettingsError as error:
            self.settings_status.set_text(str(error))
            self.word_switch.set_sensitive(False)
            self.emoji_switch.set_sensitive(False)
            self.direct_layout.set_sensitive(False)
        finally:
            self.updating_switches = False

    def toggle_pref(self, switch, _param, key):
        if self.updating_switches:
            return
        try:
            self.prefs.set_suggestion(key, switch.get_active())
            self.settings_status.set_text("Saved for this account.")
        except SettingsError as error:
            self.settings_status.set_text(str(error))
        self.refresh_settings()

    def save_direct_layout(self, selector):
        profile = selector.get_active_id()
        if self.updating_switches or profile is None:
            return
        try:
            self.prefs.set_layout(profile)
            self.settings_status.set_text("Typing layout saved for this account.")
        except SettingsError as error:
            self.settings_status.set_text(str(error))
        self.refresh_settings()

    def setup(self):
        pane = column(14)
        preferences = Gtk.Button(label="Choose typing layout", halign=Gtk.Align.START)
        preferences.connect("clicked", lambda *_: self.navigate("preferences"))
        self.check_button = Gtk.Button(label="Check GTK4 module")
        self.enable_button = Gtk.Button(label="Enable Direct GTK4")
        self.restore_button = Gtk.Button(label="Restore previous GTK setting")
        self.forget_button = Gtk.Button(label="Forget saved GTK setting")
        self.check_button.connect("clicked", self.start_route_probe)
        self.enable_button.connect("clicked", self.route_action, "enable")
        self.restore_button.connect("clicked", self.route_action, "restore")
        self.forget_button.connect("clicked", self.route_action, "forget_if_changed")
        actions = Gtk.FlowBox(selection_mode=Gtk.SelectionMode.NONE, column_spacing=8, row_spacing=6)
        for control in (self.check_button, self.enable_button, self.restore_button, self.forget_button):
            actions.add(control)
        self.route_status = label("", "borno-muted")
        self.route_result = label("")
        add(pane, label("Set up Borno", "borno-title"),
            card(label("1  Choose your layout", "borno-heading"),
                 label("Use Preferences to choose one of Borno’s six layouts. For phonetic layouts, leave an ordinary "
                       "Roman keyboard selected in GNOME; Borno is not another entry in the Input Sources list."),
                 preferences),
            card(label("2  Direct GTK4 keyboard", "borno-heading"),
                 label("Opt in to use Borno in supported GTK4 text fields on Ubuntu 24.04 GNOME. Reopen apps after enabling. "
                       "This is a GTK preference for your account, not a system-wide keyboard. "
                       "It does not add Borno to GTK3, Qt, Electron or sandboxed apps."),
                 self.route_status, actions, self.route_result),
            card(label("3  Try a blank editor", "borno-heading"),
                 label("With Borno Phonetic selected, type ami bangla and press Space in a supported editor. "
                       "Use a blank, ordinary text field for the test."),
                 label("The Guide’s own practice always works independently of desktop input routing.")),
            card(label("Remove Borno", "borno-heading"),
                 label("If the Guide changed your GTK setting, restore it above before removing the package. "
                       "Then reopen your GTK apps. The separate practice and suggestion preferences can stay.")))
        if self.gnome is not None:
            self.gnome.settings.connect("changed::gtk-im-module", self.refresh_setup)
        return pane

    def refresh_setup(self, *_args):
        if self.closed:
            return
        writable = self.gnome is not None and self.gnome.writable()
        effective = self.gnome.effective() if self.gnome is not None else None
        user = self.gnome.user_value() if self.gnome is not None else None
        try:
            record = self.prefs.gtk_record()
            blocked = enable_blocker(self.gnome)
        except SettingsError as error:
            record, blocked, writable = None, str(error), False
        ready = self.probe_result is not None and self.probe_result == module_identity()
        enable_available = writable and record is None and not blocked and not is_direct(effective)
        matches = record is not None and user == record.applied
        self.check_button.set_visible(enable_available and not ready)
        self.check_button.set_sensitive(not self.probe_in_flight)
        self.enable_button.set_visible(enable_available and ready)
        self.enable_button.set_sensitive(enable_available and ready and not self.probe_in_flight)
        self.restore_button.set_visible(matches)
        self.restore_button.set_sensitive(writable)
        self.forget_button.set_visible(record is not None and not matches and self.gnome is not None)
        if record is not None and self.gnome is None:
            status = "A prior GTK setting is saved. Open the Guide from GNOME to restore it."
        elif record is not None and not matches:
            status = "GTK was changed elsewhere. Borno will not overwrite the new setting."
        elif matches and not writable:
            status = "GNOME has locked this setting. Borno will keep its backup."
        elif matches and record.applied == "ibus":
            status = "An earlier Borno test set GTK to IBus. Restore the previous setting before enabling Direct GTK4."
        elif matches:
            status = "Direct GTK4 is selected. The previous setting is saved."
        elif is_direct(effective):
            status = "Direct GTK4 was selected outside this Guide. Borno will not change it."
        elif blocked:
            status = blocked
        elif self.probe_in_flight:
            status = "Checking whether GTK4 can load the installed module…"
        elif ready:
            status = "GTK4 found the installed module. Enable it to start using Borno in supported GTK4 fields."
        elif self.probe_attempted:
            status = "The module files are installed, but GTK4 did not confirm it could load them. No setting was changed."
        else:
            status = "Check the installed module before enabling Borno."
        self.route_status.set_text(status)

    def start_route_probe(self, *_args):
        if self.closed or self.probe_in_flight or enable_blocker(self.gnome):
            return
        try:
            if self.prefs.gtk_record() is not None or is_direct(self.gnome.effective()):
                return
        except SettingsError:
            return
        self.probe_result = None
        self.probe_attempted = True
        self.probe_in_flight = True
        self.refresh_setup()
        future = self.route_probe.submit(probe_direct_module)
        future.add_done_callback(lambda finished: GLib.idle_add(self.finish_route_probe, finished))

    def finish_route_probe(self, future):
        if self.closed:
            return GLib.SOURCE_REMOVE
        self.probe_in_flight = False
        self.probe_result = future.result()
        self.refresh_setup()
        return GLib.SOURCE_REMOVE

    def check_enable(self):
        blocker = enable_blocker(self.gnome)
        if blocker:
            raise SettingsError(blocker)
        if self.probe_result is None or self.probe_result != module_identity():
            raise SettingsError("Check that GTK4 can load the installed Borno module before enabling it.")

    def route_action(self, _button, action):
        if self.route is None:
            return
        if action == "enable":
            try:
                self.check_enable()
            except SettingsError as error:
                self.route_result.set_text(str(error))
                return
        titles = {"enable": "Enable Direct GTK4?", "restore": "Restore previous GTK setting?",
                  "forget_if_changed": "Forget the saved GTK setting?"}
        explanation = {
            "enable": "Borno will change your account’s GNOME GTK input preference so compatible GTK4 apps use Borno. "
                      "Your previous choice is kept as a fallback for apps without this module. "
                      "Reopen affected apps afterward. You can restore the exact prior setting here.",
            "restore": "Borno will restore only the setting it saved and will not overwrite a later change.",
            "forget_if_changed": "This deletes Borno’s backup without changing your current GTK input setting.",
        }
        confirm = {"enable": "Enable", "restore": "Restore", "forget_if_changed": "Forget"}
        dialog = Gtk.MessageDialog(transient_for=self, modal=True, message_type=Gtk.MessageType.QUESTION,
                                   text=titles[action])
        dialog.format_secondary_text(explanation[action])
        dialog.add_buttons("Cancel", Gtk.ResponseType.CANCEL, confirm[action], Gtk.ResponseType.OK)
        dialog.set_default_response(Gtk.ResponseType.CANCEL)
        reply = dialog.run()
        dialog.destroy()
        if reply != Gtk.ResponseType.OK:
            return
        try:
            if action == "enable":
                self.check_enable()
                changed = self.route.enable()
            elif action == "restore":
                changed = self.route.restore()
            else:
                self.route.forget_if_changed()
                changed = False
            self.route_result.set_text("Done. Reopen affected GTK apps." if changed else "No GTK settings changed.")
        except SettingsError as error:
            self.route_result.set_text(str(error))
        self.refresh_setup()

    def on_destroy(self, *_args):
        self.closed = True
        if self.timer:
            GLib.source_remove(self.timer)
        self.worker.shutdown(wait=False, cancel_futures=True)
        self.route_probe.shutdown(wait=False, cancel_futures=True)


class BornoApplication(Gtk.Application):
    def __init__(self):
        super().__init__(application_id=APP_ID, flags=Gio.ApplicationFlags.HANDLES_COMMAND_LINE)
        self.window = None

    def do_command_line(self, command):
        args = command.get_arguments()[1:]
        if args in (["--help"], ["-h"]):
            print(USAGE)
            return 0
        if args and args not in (["--preferences"], ["--setup"]) and not (
                len(args) == 2 and args[0] == "--layout" and args[1] in LAYOUTS):
            print(USAGE, file=sys.stderr)
            return 2
        self.activate()
        if args == ["--preferences"]:
            self.window.navigate("preferences")
        elif args == ["--setup"]:
            self.window.navigate("setup")
        elif args:
            self.window.layout_choice.set_active_id(args[1])
            self.window.navigate("layouts")
        return 0

    def do_activate(self):
        if self.window is None:
            fonts = private_fonts()
            css = Gtk.CssProvider()
            css.load_from_path(str(RESOURCES / "style.css"))
            Gtk.StyleContext.add_provider_for_screen(Gdk.Screen.get_default(), css,
                                                     Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
            self.window = Guide(self, fonts)
            self.window.connect("destroy", lambda *_: setattr(self, "window", None))
        self.window.present()


if __name__ == "__main__":
    if sys.argv[1:] in (["--help"], ["-h"]):
        print(USAGE)
        sys.exit(0)
    sys.exit(BornoApplication().run(sys.argv))

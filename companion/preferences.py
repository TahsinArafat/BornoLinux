"""Per-user Borno settings. This file never stores typed content."""
from __future__ import annotations

import configparser
from dataclasses import dataclass
import json
import os
from pathlib import Path
import re
import stat
import tempfile

from engine import LAYOUTS


SUGGESTIONS = "Suggestions"
LAYOUT = "Layout"
GTK4_ROUTE = "borno-gtk4"
GTK_INTEGRATION = "GnomeGtkIntegration"
MAX_PREFS_BYTES = 64 * 1024


class SettingsError(RuntimeError):
    """A settings operation could not safely be completed."""


def preferences_path() -> Path:
    setting_home = Path(os.environ.get("XDG_CONFIG_HOME", ""))
    if not setting_home.is_absolute():
        setting_home = Path.home() / ".config"
    return setting_home / "borno" / "preferences.ini"


def _parser() -> configparser.ConfigParser:
    config = configparser.ConfigParser(interpolation=None)
    config.optionxform = str
    return config


class Preferences:
    def __init__(self, path: Path | None = None):
        self.path = preferences_path() if path is None else path

    def _read(self):
        config = _parser()
        try:
            flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
            with os.fdopen(os.open(self.path, flags), "rb") as source:
                attributes = os.fstat(source.fileno())
                if not stat.S_ISREG(attributes.st_mode) or attributes.st_uid != os.getuid():
                    raise SettingsError("The Borno preference file isn't an owned regular file.")
                data = source.read(MAX_PREFS_BYTES + 1)
                if len(data) > MAX_PREFS_BYTES:
                    raise SettingsError("The Borno preference file is too large.")
                if data:
                    config.read_string(data.decode("utf-8"))
        except FileNotFoundError:
            pass
        except (OSError, UnicodeError, configparser.Error) as error:
            raise SettingsError("The Borno preference file could not be read safely.") from error
        return config

    def _write(self, config) -> None:
        directory = self.path.parent
        try:
            directory.mkdir(parents=True, mode=0o700, exist_ok=True)
            attributes = directory.lstat()
            if not stat.S_ISDIR(attributes.st_mode) or attributes.st_uid != os.getuid():
                raise SettingsError("The Borno preference folder isn't an owned directory.")
            if attributes.st_mode & 0o022:
                raise SettingsError("Other users can write to the Borno preference folder.")
            fd, temporary = tempfile.mkstemp(prefix=".settings-", dir=directory, text=True)
            try:
                # mkstemp creates a 0600 file. Replace is atomic to GLib readers.
                with os.fdopen(fd, "w", encoding="utf-8") as output:
                    config.write(output, space_around_delimiters=False)
                    output.flush()
                    os.fsync(output.fileno())
                os.replace(temporary, self.path)
            finally:
                Path(temporary).unlink(missing_ok=True)
        except OSError as error:
            raise SettingsError("The Borno preference file could not be saved.") from error

    def suggestions(self) -> tuple[bool, bool]:
        config = self._read()
        output = []
        for name in ("enabled", "emoji"):
            try:
                output.append(config.getboolean(SUGGESTIONS, name, fallback=True))
            except ValueError:
                output.append(True)
        return output[0], output[1]

    def set_suggestion(self, key: str, enabled: bool) -> None:
        if key not in ("enabled", "emoji") or not isinstance(enabled, bool):
            raise ValueError("invalid suggestion preference")
        config = self._read()
        if not config.has_section(SUGGESTIONS):
            config.add_section(SUGGESTIONS)
        config.set(SUGGESTIONS, key, "true" if enabled else "false")
        self._write(config)

    def layout(self) -> str:
        selected = self._read().get(LAYOUT, "active", fallback="borno")
        return selected if selected in LAYOUTS else "borno"

    def set_layout(self, layout: str) -> None:
        if layout not in LAYOUTS:
            raise ValueError("invalid Borno layout")
        config = self._read()
        if not config.has_section(LAYOUT):
            config.add_section(LAYOUT)
        config.set(LAYOUT, "active", layout)
        self._write(config)

    def gtk_record(self) -> GtkRecord | None:
        config = self._read()
        if not config.has_section(GTK_INTEGRATION):
            return None
        try:
            previous = json.loads(config.get(GTK_INTEGRATION, "previous-user-value"))
            # Older Guide versions never wrote this field; they only ever
            # set exactly "ibus". Permit undo, not opting in to that route.
            applied = json.loads(config.get(GTK_INTEGRATION, "applied-user-value", fallback='"ibus"'))
        except (configparser.Error, ValueError) as error:
            raise SettingsError("Borno's saved GTK setting is unreadable.") from error
        if previous is not None and (not isinstance(previous, str) or len(previous) > 1024 or "\0" in previous):
            raise SettingsError("Borno's saved previous GTK setting is invalid.")
        if not isinstance(applied, str) or (applied != "ibus" and not is_direct(applied)):
            raise SettingsError("Borno's saved applied GTK setting is invalid.")
        return GtkRecord(previous=previous, applied=applied)

    def save_gtk_record(self, previous: str | None, applied: str) -> None:
        if not is_direct(applied):
            raise ValueError("unsupported GTK routing selection")
        config = self._read()
        if config.has_section(GTK_INTEGRATION):
            raise SettingsError("Restore or forget the saved GTK setting first.")
        config.add_section(GTK_INTEGRATION)
        config.set(GTK_INTEGRATION, "previous-user-value", json.dumps(previous, ensure_ascii=True))
        config.set(GTK_INTEGRATION, "applied-user-value", json.dumps(applied, ensure_ascii=True))
        self._write(config)

    def drop_gtk_record(self) -> None:
        config = self._read()
        if config.remove_section(GTK_INTEGRATION):
            self._write(config)


@dataclass(frozen=True)
class GtkRecord:
    previous: str | None
    applied: str


def is_direct(value: str | None) -> bool:
    return isinstance(value, str) and len(value) <= 1100 and (
        re.fullmatch(re.escape(GTK4_ROUTE) + r"(?::[A-Za-z0-9_-]+)*", value) is not None
    )


def direct_override(prior: str) -> str:
    """GTK3 skips our GTK4 name and still sees its previous ordered list."""
    if not prior:
        return GTK4_ROUTE
    if len(prior) > 1024 or re.fullmatch(r"[A-Za-z0-9_-]+(?::[A-Za-z0-9_-]+)*", prior) is None:
        raise SettingsError("Borno cannot preserve this GTK input-method list safely.")
    return ":".join((GTK4_ROUTE, *(part for part in prior.split(":") if part != GTK4_ROUTE)))


class GtkRoute:
    """Explicit, reversible opt-in to one GNOME GSettings key."""

    def __init__(self, preferences: Preferences, backend):
        self.preferences = preferences
        self.backend = backend

    def enable(self) -> bool:
        before = self.backend.user_value()
        prior = self.backend.effective()
        if is_direct(prior):
            return False
        if not self.backend.writable():
            raise SettingsError("The GNOME GTK input setting is locked.")
        if before is not None and (len(before) > 1024 or "\0" in before):
            raise SettingsError("The previous GTK setting cannot be backed up safely.")
        applied = direct_override(prior)
        self.preferences.save_gtk_record(before, applied)
        if self.backend.user_value() != before or self.backend.effective() != prior:
            self.preferences.drop_gtk_record()
            raise SettingsError("GTK's input setting changed elsewhere. Borno did not overwrite it.")
        try:
            if not self.backend.set_user_value(applied) or self.backend.user_value() != applied:
                raise SettingsError("GNOME did not confirm the setting. No background retry was scheduled.")
        except SettingsError:
            if self.backend.user_value() != applied:
                self.preferences.drop_gtk_record()
            raise
        return True

    def restore(self) -> bool:
        record = self.preferences.gtk_record()
        if record is None:
            return False
        if self.backend.user_value() != record.applied:
            raise SettingsError("Another app changed the GTK setting. Borno did not overwrite it.")
        if not self.backend.writable():
            raise SettingsError("The GNOME GTK input setting is locked.")
        if not self.backend.set_user_value(record.previous) or self.backend.user_value() != record.previous:
            raise SettingsError("GNOME did not confirm the restore. Borno kept the backup.")
        self.preferences.drop_gtk_record()
        return True

    def forget_if_changed(self) -> None:
        record = self.preferences.gtk_record()
        if record is None:
            return
        if self.backend.user_value() == record.applied:
            raise SettingsError("Restore the GTK setting before removing Borno's backup.")
        self.preferences.drop_gtk_record()

#ifndef BORNO_GTK4_CONFIG_H
#define BORNO_GTK4_CONFIG_H

#include <gio/gio.h>
#include "../shared/borno_abi.h"

typedef struct {
    guint32 layout;
    gboolean word_suggestions;
    gboolean emoji_suggestions;
} BornoGtk4Preferences;

BornoGtk4Preferences borno_gtk4_preferences_from_bytes(const gchar *data, gsize length);
BornoGtk4Preferences borno_gtk4_preferences_read(const gchar *absolute_path);

/* Watch the existing preferences directory for Guide's atomic replacement.
 * This never creates a file. Callbacks run on the owning GLib main context. */
typedef struct BornoGtk4PreferencesWatch BornoGtk4PreferencesWatch;
BornoGtk4PreferencesWatch *borno_gtk4_preferences_watch(const gchar *absolute_path,
                                                         GSourceFunc changed,
                                                         gpointer data);
void borno_gtk4_preferences_watch_free(BornoGtk4PreferencesWatch *watch);

/* GDK 4.14 delivers XKB-compatible hardware positions from both its
 * X11 and Wayland backends. Unknown backends must explicitly pass FALSE. */
guint32 borno_gtk4_evdev_position(guint32 hardware_code, gboolean known_xkb_backend);

#endif

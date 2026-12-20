#define _POSIX_C_SOURCE 200809L
#include "borno_gtk4_config.h"
#include <errno.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>

#define MAX_PREFERENCES_BYTES (64u * 1024u)
#define XKB_POSITION_OFFSET 8u

static BornoGtk4Preferences defaults(void) {
    return (BornoGtk4Preferences){BORNO_PHONETIC, TRUE, TRUE};
}

static gboolean read_option(GKeyFile *keys, const gchar *name, gboolean fallback) {
    g_autoptr(GError) error = NULL;
    gboolean value = g_key_file_get_boolean(keys, "Suggestions", name, &error);
    return error ? fallback : value;
}

BornoGtk4Preferences borno_gtk4_preferences_from_bytes(const gchar *data, gsize length) {
    BornoGtk4Preferences result = defaults();
    if (!data || !length || length > MAX_PREFERENCES_BYTES)
        return result;

    g_autoptr(GKeyFile) keys = g_key_file_new();
    if (!g_key_file_load_from_data(keys, data, length, G_KEY_FILE_NONE, NULL))
        return result;
    static const gchar *const layouts[] = {"borno", "avro", "khipro", "national", "probhat", "latin"};
    g_autofree gchar *wanted = g_key_file_get_string(keys, "Layout", "active", NULL);
    for (guint32 i = 0; i < G_N_ELEMENTS(layouts); ++i) {
        if (g_strcmp0(wanted, layouts[i]) == 0) {
            result.layout = i;
            break;
        }
    }
    result.word_suggestions = read_option(keys, "enabled", result.word_suggestions);
    result.emoji_suggestions = read_option(keys, "emoji", result.emoji_suggestions);
    return result;
}

BornoGtk4Preferences borno_gtk4_preferences_read(const gchar *absolute_path) {
    if (!absolute_path || !g_path_is_absolute(absolute_path))
        return defaults();

    /* Preferences are optional. Never follow a symbolic-link leaf or
     * block reading a pipe, device or socket. This runs off the key path. */
    int fd = open(absolute_path, O_RDONLY | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK);
    if (fd < 0)
        return defaults();
    struct stat info;
    if (fstat(fd, &info) != 0 || !S_ISREG(info.st_mode) || info.st_uid != geteuid() ||
        (info.st_mode & (S_IWGRP | S_IWOTH)) != 0 ||
        info.st_size < 0 || (uintmax_t)info.st_size > MAX_PREFERENCES_BYTES) {
        close(fd);
        return defaults();
    }

    gchar bytes[MAX_PREFERENCES_BYTES + 1u];
    gsize used = 0;
    while (used < sizeof bytes) {
        const ssize_t count = read(fd, bytes + used, sizeof bytes - used);
        if (count > 0) {
            used += (gsize)count;
        } else if (count == 0) {
            break;
        } else if (errno != EINTR) {
            close(fd);
            return defaults();
        }
    }
    close(fd);
    return borno_gtk4_preferences_from_bytes(bytes, used);
}

struct BornoGtk4PreferencesWatch {
    GFile *file;
    GFileMonitor *monitor;
    GSourceFunc changed;
    gpointer data;
};

static void preferences_event(GFileMonitor *monitor, GFile *file, GFile *other,
                              GFileMonitorEvent event, gpointer data) {
    BornoGtk4PreferencesWatch *watch = data;
    (void)monitor;
    /* In particular, don't react to the partial temporary file that the
     * Guide writes and fsyncs before renaming it over preferences.ini. */
    if (event != G_FILE_MONITOR_EVENT_CHANGES_DONE_HINT &&
        event != G_FILE_MONITOR_EVENT_CREATED &&
        event != G_FILE_MONITOR_EVENT_DELETED &&
        event != G_FILE_MONITOR_EVENT_RENAMED &&
        event != G_FILE_MONITOR_EVENT_MOVED_IN &&
        event != G_FILE_MONITOR_EVENT_MOVED_OUT)
        return;
    if ((file && g_file_equal(file, watch->file)) ||
        (other && g_file_equal(other, watch->file)))
        (void)watch->changed(watch->data); /* The callback may free the watch. */
}

BornoGtk4PreferencesWatch *borno_gtk4_preferences_watch(const gchar *absolute_path,
                                                         GSourceFunc changed,
                                                         gpointer data) {
    if (!absolute_path || !g_path_is_absolute(absolute_path) || !changed)
        return NULL;
    g_autoptr(GFile) file = g_file_new_for_path(absolute_path);
    g_autoptr(GFile) parent = g_file_get_parent(file);
    g_autoptr(GFileMonitor) monitor = parent
        ? g_file_monitor_directory(parent, G_FILE_MONITOR_WATCH_MOVES, NULL, NULL)
        : NULL;
    if (!monitor)
        return NULL; /* Focus-in always rereads, including a missing directory. */
    BornoGtk4PreferencesWatch *watch = g_new0(BornoGtk4PreferencesWatch, 1);
    watch->file = g_steal_pointer(&file);
    watch->monitor = g_steal_pointer(&monitor);
    watch->changed = changed;
    watch->data = data;
    g_signal_connect(watch->monitor, "changed", G_CALLBACK(preferences_event), watch);
    return watch;
}

void borno_gtk4_preferences_watch_free(BornoGtk4PreferencesWatch *watch) {
    if (!watch)
        return;
    g_signal_handlers_disconnect_by_data(watch->monitor, watch);
    g_file_monitor_cancel(watch->monitor);
    g_object_unref(watch->monitor);
    g_object_unref(watch->file);
    g_free(watch);
}

guint32 borno_gtk4_evdev_position(guint32 hardware_code, gboolean known_xkb_backend) {
    if (!known_xkb_backend || hardware_code <= XKB_POSITION_OFFSET ||
        hardware_code - XKB_POSITION_OFFSET > 255u)
        return 0;
    return hardware_code - XKB_POSITION_OFFSET;
}

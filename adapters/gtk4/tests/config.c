#define _POSIX_C_SOURCE 200809L
#include "../borno_gtk4_config.h"
#include <glib/gstdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static BornoGtk4Preferences from_string(const gchar *raw) {
    return borno_gtk4_preferences_from_bytes(raw, strlen(raw));
}

typedef struct {
    const gchar *path;
    guint calls;
    BornoGtk4Preferences latest;
} Fixture;

static gboolean read_update(gpointer data) {
    Fixture *fixture = data;
    fixture->calls++;
    fixture->latest = borno_gtk4_preferences_read(fixture->path);
    return G_SOURCE_REMOVE;
}

static void wait_for_update(Fixture *fixture, guint already_seen) {
    const gint64 deadline = g_get_monotonic_time() + 2 * G_TIME_SPAN_SECOND;
    while (fixture->calls == already_seen && g_get_monotonic_time() < deadline) {
        (void)g_main_context_iteration(NULL, FALSE);
        g_usleep(1000);
    }
    g_assert_cmpuint(fixture->calls, >, already_seen);
}

static void check_atomic_guide_save(const gchar *file, const gchar *scratch) {
    g_autofree gchar *staged = g_build_filename(scratch, ".Guide-tmp.ini", NULL);
    Fixture fixture = {.path = file};
    BornoGtk4PreferencesWatch *watch = borno_gtk4_preferences_watch(file, read_update, &fixture);
    g_assert_nonnull(watch);
    g_assert_true(g_file_set_contents_full(staged,
        "[Layout]\nactive=borno\n[Suggestions]\nenabled=true\nemoji=false\n",
        -1, G_FILE_SET_CONTENTS_CONSISTENT, 0600, NULL));
    g_assert_cmpint(g_rename(staged, file), ==, 0);
    wait_for_update(&fixture, 0);
    g_assert_true(fixture.latest.word_suggestions);
    g_assert_false(fixture.latest.emoji_suggestions);
    const guint previous = fixture.calls;
    g_assert_true(g_file_set_contents_full(staged,
        "[Layout]\nactive=borno\n[Suggestions]\nenabled=false\nemoji=false\n",
        -1, G_FILE_SET_CONTENTS_CONSISTENT, 0600, NULL));
    g_assert_cmpint(g_rename(staged, file), ==, 0);
    wait_for_update(&fixture, previous);
    g_assert_false(fixture.latest.word_suggestions || fixture.latest.emoji_suggestions);
    borno_gtk4_preferences_watch_free(watch);
    const guint stopped = fixture.calls;
    g_assert_true(g_file_set_contents(file, "[Layout]\nactive=latin\n", -1, NULL));
    for (guint i = 0; i < 10; ++i) {
        (void)g_main_context_iteration(NULL, FALSE);
        g_usleep(1000);
    }
    g_assert_cmpuint(fixture.calls, ==, stopped);
}

int main(void) {
    static const gchar *const layouts[] = {"borno", "avro", "khipro", "national", "probhat", "latin"};
    for (guint i = 0; i < G_N_ELEMENTS(layouts); ++i) {
        g_autofree gchar *text =
            g_strdup_printf("[Layout]\nactive=%s\n[Suggestions]\nenabled=false\nemoji=true\n", layouts[i]);
        BornoGtk4Preferences config = from_string(text);
        g_assert_cmpuint(config.layout, ==, i);
        g_assert_false(config.word_suggestions);
        g_assert_true(config.emoji_suggestions);
    }
    BornoGtk4Preferences unset = from_string("[Layout]\nactive=foreign\n[Suggestions]\nenabled=??\n");
    g_assert_cmpuint(unset.layout, ==, BORNO_PHONETIC);
    g_assert_true(unset.word_suggestions && unset.emoji_suggestions);
    g_assert_cmpuint(from_string("[garbage").layout, ==, BORNO_PHONETIC);
    gchar overlong[64 * 1024 + 1] = {0};
    g_assert_cmpuint(borno_gtk4_preferences_from_bytes(overlong, sizeof overlong).layout, ==, BORNO_PHONETIC);

    g_autofree gchar *scratch = g_dir_make_tmp("borno-gtk4-config.XXXXXX", NULL);
    g_assert_nonnull(scratch);
    g_autofree gchar *file = g_build_filename(scratch, "preferences.ini", NULL);
    g_autofree gchar *link = g_build_filename(scratch, "link.ini", NULL);
    g_autofree gchar *fifo = g_build_filename(scratch, "pipe.ini", NULL);
    g_assert_true(g_file_set_contents(file, "[Layout]\nactive=avro\n", -1, NULL));
    g_assert_cmpint(g_chmod(file, 0600), ==, 0);
    g_assert_cmpuint(borno_gtk4_preferences_read(file).layout, ==, BORNO_AVRO);
    g_assert_cmpint(g_chmod(file, 0666), ==, 0);
    g_assert_cmpuint(borno_gtk4_preferences_read(file).layout, ==, BORNO_PHONETIC);
    g_assert_cmpint(g_chmod(file, 0600), ==, 0);
    g_assert_cmpint(symlink(file, link), ==, 0);
    g_assert_cmpuint(borno_gtk4_preferences_read(link).layout, ==, BORNO_PHONETIC);
    g_assert_cmpint(mkfifo(fifo, 0600), ==, 0);
    g_assert_cmpuint(borno_gtk4_preferences_read(fifo).layout, ==, BORNO_PHONETIC);
    g_assert_cmpuint(borno_gtk4_preferences_read(scratch).layout, ==, BORNO_PHONETIC);
    g_assert_cmpint(g_unlink(fifo), ==, 0);
    g_assert_cmpint(g_unlink(link), ==, 0);
    check_atomic_guide_save(file, scratch);
    g_assert_cmpint(g_unlink(file), ==, 0);
    g_assert_cmpint(g_rmdir(scratch), ==, 0);

    g_assert_cmpuint(borno_gtk4_evdev_position(41, TRUE), ==, 33); /* fixed 'f' */
    g_assert_cmpuint(borno_gtk4_evdev_position(56, TRUE), ==, 48); /* fixed 'b' */
    g_assert_cmpuint(borno_gtk4_evdev_position(108, TRUE), ==, 100); /* right Alt */
    g_assert_cmpuint(borno_gtk4_evdev_position(41, FALSE), ==, 0);
    g_assert_cmpuint(borno_gtk4_evdev_position(8, TRUE), ==, 0);
    g_assert_cmpuint(borno_gtk4_evdev_position(G_MAXUINT32, TRUE), ==, 0);
    g_print("PASS GTK4 layout preferences, atomic preference reload, bounded file admission, and XKB position normalization\n");
}

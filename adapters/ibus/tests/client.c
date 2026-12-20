#include <ibus.h>
#include <stdio.h>
#include <stdlib.h>

#ifdef G_DISABLE_ASSERT
#error The test program requires GLib assertions.
#endif

/* Only synthetic text in a demonstrably private bus/socket. */
typedef struct {
    IBusInputContext *ic;
    gchar *preedit;
    GString *committed;
    guint cursor;
    guint commits;
    gboolean visible;
} Fixture;

static void update_preedit(IBusInputContext *ic, IBusText *text, guint cursor,
                           gboolean visible, gpointer data) {
    (void)ic;
    Fixture *f = data;
    g_free(f->preedit);
    f->preedit = g_strdup(ibus_text_get_text(text));
    f->cursor = cursor;
    f->visible = visible;
}

static void hide_preedit(IBusInputContext *ic, gpointer data) {
    (void)ic;
    ((Fixture *)data)->visible = FALSE;
}

static void commit_text(IBusInputContext *ic, IBusText *text, gpointer data) {
    (void)ic;
    Fixture *f = data;
    f->commits += 1;
    g_string_append(f->committed, ibus_text_get_text(text));
}

static void pump(void) {
    for (guint i = 0; i < 24; ++i) {
        while (g_main_context_iteration(NULL, FALSE)) {}
        g_usleep(1000);
    }
}

static void prepare(Fixture *f, IBusBus *bus, const gchar *client, guint purpose) {
    f->ic = ibus_bus_create_input_context(bus, client);
    g_assert_nonnull(f->ic);
    f->committed = g_string_new("");
    f->preedit = g_strdup("");
    g_signal_connect(f->ic, "update-preedit-text", G_CALLBACK(update_preedit), f);
    g_signal_connect(f->ic, "hide-preedit-text", G_CALLBACK(hide_preedit), f);
    g_signal_connect(f->ic, "commit-text", G_CALLBACK(commit_text), f);
    ibus_input_context_set_capabilities(f->ic, IBUS_CAP_FOCUS | IBUS_CAP_PREEDIT_TEXT);
    ibus_input_context_set_content_type(f->ic, purpose, IBUS_INPUT_HINT_NONE);
}

static void finish(Fixture *f) {
    g_object_unref(f->ic);
    g_string_free(f->committed, TRUE);
    g_free(f->preedit);
}

static void expect_engine(IBusBus *bus, Fixture *f, const gchar *id) {
    g_assert_true(ibus_bus_set_global_engine(bus, id));
    for (guint i = 0; i < 75; ++i) {
        pump();
        IBusEngineDesc *desc = ibus_input_context_get_engine(f->ic);
        if (desc && g_strcmp0(ibus_engine_desc_get_name(desc), id) == 0)
            return;
    }
    g_error("The private daemon did not activate the requested fixture engine");
}

static void press(Fixture *f, guint key, guint code, guint state, gboolean consume) {
    gboolean got = ibus_input_context_process_key_event(f->ic, key, code, state);
    g_assert_cmpint(got, ==, consume);
    pump();
}

static void expect_preedit(Fixture *f, const gchar *expected) {
    g_assert_true(f->visible);
    g_assert_cmpstr(f->preedit, ==, expected);
    g_assert_cmpuint(f->cursor, ==, g_utf8_strlen(expected, -1));
}

static void expect_commit(Fixture *f, const gchar *expected, guint number) {
    g_assert_cmpstr(f->committed->str, ==, expected);
    g_assert_cmpuint(f->commits, ==, number);
    g_assert_false(f->visible);
}

int main(void) {
    const gchar *address = g_getenv("IBUS_ADDRESS");
    g_assert_true(address && g_str_has_prefix(address, "unix:path=/tmp/borno-ibus-test."));
    g_assert_null(g_getenv("DISPLAY"));
    g_assert_null(g_getenv("WAYLAND_DISPLAY"));
    ibus_init();
    IBusBus *bus = ibus_bus_new();
    g_assert_true(ibus_bus_is_connected(bus));

    Fixture a = {0}, b = {0}, locked = {0}, unknown = {0};
    prepare(&a, bus, "gtk3-im:borno-synthetic-a", IBUS_INPUT_PURPOSE_FREE_FORM);
    prepare(&b, bus, "gtk4-im:borno-synthetic-b", IBUS_INPUT_PURPOSE_FREE_FORM);
    prepare(&locked, bus, "gtk3-im:borno-synthetic-password", IBUS_INPUT_PURPOSE_PASSWORD);
    prepare(&unknown, bus, "unknown-test-frontend", IBUS_INPUT_PURPOSE_FREE_FORM);
    ibus_input_context_focus_in(a.ic);
    pump();
    expect_engine(bus, &a, "borno");

    /* SetEngine has acknowledged. The very first key goes to the real
     * native component; no key injection outside this private context. */
    press(&a, IBUS_KEY_a, 30, 0, TRUE);
    expect_preedit(&a, "আ");
    press(&a, IBUS_KEY_m, 50, 0, TRUE);
    expect_preedit(&a, "আম");
    press(&a, IBUS_KEY_i, 23, IBUS_RELEASE_MASK, FALSE);
    press(&a, IBUS_KEY_Shift_L, 42, IBUS_SHIFT_MASK, FALSE);
    expect_preedit(&a, "আম");
    press(&a, IBUS_KEY_i, 23, 0, TRUE);
    expect_preedit(&a, "আমি");
    press(&a, IBUS_KEY_space, 57, 0, TRUE);
    expect_commit(&a, "আমি ", 1);
    press(&a, IBUS_KEY_a, 30, 0, TRUE);
    press(&a, IBUS_KEY_BackSpace, 0, 0, TRUE);
    expect_commit(&a, "আমি ", 1);
    press(&a, IBUS_KEY_a, 0, 0, TRUE);
    press(&a, IBUS_KEY_Escape, 0, 0, TRUE);
    expect_commit(&a, "আমি ", 1);
    press(&a, IBUS_KEY_a, 0, 0, TRUE);
    ibus_input_context_reset(a.ic);
    pump();
    expect_commit(&a, "আমি ", 1);
    press(&a, IBUS_KEY_Return, 0, 0, FALSE);
    press(&a, IBUS_KEY_a, 30, 0, TRUE);
    press(&a, IBUS_KEY_c, 46, IBUS_CONTROL_MASK, FALSE);
    expect_commit(&a, "আমি আ", 2);

    /* A's draft must not be auto-committed or handed to B. This also
     * exercises cached FREE_FORM→FREE_FORM content type and capabilities. */
    press(&a, IBUS_KEY_a, 30, 0, TRUE);
    ibus_input_context_focus_out(a.ic);
    ibus_input_context_focus_in(locked.ic);
    /* No artificially settled delay before the first password key. */
    press(&locked, IBUS_KEY_a, 30, 0, FALSE);
    expect_commit(&locked, "", 0);
    ibus_input_context_focus_out(locked.ic);
    ibus_input_context_focus_in(b.ic);
    pump();
    press(&b, IBUS_KEY_b, 48, 0, TRUE);
    expect_preedit(&b, "ব");
    press(&b, IBUS_KEY_Return, 0, 0, TRUE);
    expect_commit(&b, "ব", 1);
    expect_commit(&a, "আমি আ", 2);

    static const struct { guint purpose, hints; } protected_fields[] = {
        {IBUS_INPUT_PURPOSE_PASSWORD, 0},
        {IBUS_INPUT_PURPOSE_PIN, 0},
        {IBUS_INPUT_PURPOSE_FREE_FORM, IBUS_INPUT_HINT_PRIVATE},
        {IBUS_INPUT_PURPOSE_FREE_FORM, 1u << 12},
        {G_MAXUINT, 0},
    };
    for (gsize i = 0; i < G_N_ELEMENTS(protected_fields); ++i) {
        press(&b, IBUS_KEY_a, 30, 0, TRUE);
        expect_preedit(&b, "আ");
        ibus_input_context_set_content_type(b.ic, protected_fields[i].purpose,
                                            protected_fields[i].hints);
        pump();
        expect_commit(&b, "ব", 1);
        press(&b, IBUS_KEY_a, 30, 0, FALSE);
        press(&b, IBUS_KEY_Return, 0, 0, FALSE);
        expect_commit(&b, "ব", 1);
        ibus_input_context_set_content_type(b.ic, IBUS_INPUT_PURPOSE_FREE_FORM, 0);
        pump();
    }
    ibus_input_context_focus_out(b.ic);
    ibus_input_context_focus_in(unknown.ic);
    pump();
    press(&unknown, IBUS_KEY_a, 30, 0, FALSE);
    expect_commit(&unknown, "", 0);
    ibus_input_context_focus_out(unknown.ic);
    ibus_input_context_focus_in(a.ic);
    pump();

    expect_engine(bus, &a, "borno-avro");
    press(&a, IBUS_KEY_k, 37, 0, TRUE);
    press(&a, IBUS_KEY_asciicircum, 7, IBUS_SHIFT_MASK, TRUE);
    expect_preedit(&a, "কঁ");
    press(&a, IBUS_KEY_Return, 0, 0, TRUE);
    expect_commit(&a, "আমি আকঁ", 3);

    expect_engine(bus, &a, "borno-probhat");
    static const guint codes[] = {48, 30, 38, 38, 30};
    for (guint i = 0; i < G_N_ELEMENTS(codes); ++i)
        press(&a, IBUS_KEY_z, codes[i], i == 2 ? IBUS_SHIFT_MASK : 0, TRUE);
    press(&a, IBUS_KEY_r, 19, IBUS_MOD5_MASK, TRUE);
    press(&a, IBUS_KEY_r, 19, IBUS_MOD5_MASK | IBUS_CONTROL_MASK, FALSE);
    press(&a, IBUS_KEY_r, 0, 0, FALSE);
    expect_commit(&a, "আমি আকঁবাংলা₹", 9);

    expect_engine(bus, &a, "borno-latin");
    press(&a, IBUS_KEY_a, 30, 0, FALSE);
    expect_commit(&a, "আমি আকঁবাংলা₹", 9);

    ibus_input_context_focus_out(a.ic);
    finish(&a);
    finish(&b);
    finish(&locked);
    finish(&unknown);
    g_object_unref(bus);
    puts("PASS private IBus: lifecycle, protected fields, preedit/commits, shortcuts and fixed positions");
    return 0;
}

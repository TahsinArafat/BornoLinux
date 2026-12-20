#include <ibus.h>
#include <stdio.h>
#include <string.h>

#ifdef G_DISABLE_ASSERT
#error The test program requires GLib assertions.
#endif

/* Exercise the production GLib subclass and Rust ABI. Intercept exactly the
 * two outgoing D-Bus APIs and the daemon's cached content properties; this
 * binary intentionally registers no GDBusConnection and opens no socket. */
static void capture_preedit(IBusEngine *, IBusText *, guint, gboolean, IBusPreeditFocusMode);
static void capture_commit(IBusEngine *, IBusText *);
static void fixture_content(IBusEngine *, guint *, guint *);
#define ibus_engine_update_preedit_text_with_mode capture_preedit
#define ibus_engine_commit_text capture_commit
#define ibus_engine_get_content_type fixture_content
#define main borno_adapter_entrypoint
#include "../borno_ibus.c"
#undef main

static gchar *draft;
static GString *document;
static guint commit_count;
static guint clear_count;
static guint cursor_index;
static guint fixture_purpose = IBUS_INPUT_PURPOSE_FREE_FORM;
static guint fixture_hints;

static void capture_preedit(IBusEngine *engine, IBusText *text, guint cursor, gboolean visible,
                            IBusPreeditFocusMode mode) {
    g_assert_true(IBUS_IS_ENGINE(engine));
    g_assert_cmpint(mode, ==, IBUS_ENGINE_PREEDIT_CLEAR);
    g_free(draft);
    draft = visible ? g_strdup(ibus_text_get_text(text)) : NULL;
    cursor_index = cursor;
    if (!visible)
        clear_count++;
    g_object_unref(g_object_ref_sink(text));
}

static void capture_commit(IBusEngine *engine, IBusText *text) {
    g_assert_true(IBUS_IS_ENGINE(engine));
    g_assert_null(draft);
    commit_count++;
    g_string_append(document, ibus_text_get_text(text));
    g_object_unref(g_object_ref_sink(text));
}

static void fixture_content(IBusEngine *engine, guint *purpose, guint *hints) {
    g_assert_true(IBUS_IS_ENGINE(engine));
    *purpose = fixture_purpose;
    *hints = fixture_hints;
}

static BornoEngine *engine_for(guint32 layout) {
    BornoEngine *engine = g_object_new(borno_engine_get_type(),
                                      "engine-name", "borno-fixture",
                                      "object-path", "/borno/test/engine",
                                      "has-focus-id", TRUE,
                                      NULL);
    engine->session = borno_ibus_session_new(layout);
    engine->positional = layout == BORNO_NATIONAL || layout == BORNO_PROBHAT;
    g_assert_nonnull(engine->session);
    return g_object_ref_sink(engine);
}

static gboolean key(BornoEngine *engine, guint keyval, guint evdev, guint mods) {
    gboolean consumed = FALSE;
    g_signal_emit_by_name(engine, "process-key-event", keyval, evdev, mods, &consumed);
    return consumed;
}

static void focus(BornoEngine *engine, const gchar *id, const gchar *client) {
    g_signal_emit_by_name(engine, "focus-in-id", id, client);
}

static void metadata(BornoEngine *engine, guint purpose, guint hints) {
    fixture_purpose = purpose;
    fixture_hints = hints;
    g_signal_emit_by_name(engine, "set-content-type", purpose, hints);
}

static void expect_draft(const gchar *text) {
    g_assert_cmpstr(draft, ==, text);
    g_assert_cmpuint(cursor_index, ==, g_utf8_strlen(text, -1));
}

int main(void) {
    ibus_init();
    document = g_string_new("");
    BornoEngine *engine = engine_for(BORNO_PHONETIC);
    GObjectClass *base = g_type_class_peek(IBUS_TYPE_ENGINE);
    g_assert_nonnull(base);
    g_assert_true(IBUS_ENGINE_GET_CLASS(engine)->set_surrounding_text !=
                  IBUS_ENGINE_CLASS(base)->set_surrounding_text);
    IBusText *canary = g_object_ref_sink(ibus_text_new_from_string("fixture-only context"));
    IBUS_ENGINE_GET_CLASS(engine)->set_surrounding_text(IBUS_ENGINE(engine), canary, 0, 0);
    g_object_unref(canary);

    g_assert_false(key(engine, IBUS_KEY_a, 30, 0));
    g_signal_emit_by_name(engine, "enable");
    g_signal_emit_by_name(engine, "set-capabilities", (guint)MINIMUM_CAPS);
    g_signal_emit_by_name(engine, "focus-in");
    g_assert_false(key(engine, IBUS_KEY_a, 30, 0));
    focus(engine, "/borno/test/editor_a", "gtk3-im:fixture-a");
    /* Even if the host remapped a physical Backspace to 'a', phonetic
     * input follows the keysym, not the Backspace position code. */
    g_assert_true(key(engine, IBUS_KEY_a, 14, 0));
    expect_draft("আ");
    g_assert_true(key(engine, IBUS_KEY_m, 50, 0));
    g_assert_false(key(engine, IBUS_KEY_i, 23, IBUS_RELEASE_MASK));
    g_assert_false(key(engine, IBUS_KEY_i, 23, IBUS_FORWARD_MASK));
    g_assert_false(key(engine, IBUS_KEY_i, 23, IBUS_HANDLED_MASK));
    g_assert_false(key(engine, IBUS_KEY_Shift_L, 0, IBUS_SHIFT_MASK));
    expect_draft("আম");
    g_assert_true(key(engine, IBUS_KEY_i, 23, 0));
    expect_draft("আমি");
    g_assert_true(key(engine, IBUS_KEY_space, 57, 0));
    g_assert_cmpstr(document->str, ==, "আমি ");
    g_assert_cmpuint(commit_count, ==, 1);

    g_assert_true(key(engine, IBUS_KEY_a, 0, 0));
    g_assert_true(key(engine, IBUS_KEY_BackSpace, 0, 0));
    g_assert_null(draft);
    g_assert_true(key(engine, IBUS_KEY_a, 30, 0));
    g_signal_emit_by_name(engine, "reset");
    g_assert_null(draft);
    g_assert_false(key(engine, IBUS_KEY_Return, 0, 0));

    g_assert_true(key(engine, IBUS_KEY_a, 30, 0));
    metadata(engine, IBUS_INPUT_PURPOSE_PASSWORD, 0);
    g_assert_null(draft);
    g_assert_false(key(engine, IBUS_KEY_a, 30, 0));
    metadata(engine, IBUS_INPUT_PURPOSE_PIN, 0);
    g_assert_false(key(engine, IBUS_KEY_a, 30, 0));
    metadata(engine, IBUS_INPUT_PURPOSE_FREE_FORM, IBUS_INPUT_HINT_PRIVATE);
    g_assert_false(key(engine, IBUS_KEY_a, 30, 0));
    metadata(engine, IBUS_INPUT_PURPOSE_FREE_FORM, HINT_HIDDEN_TEXT);
    g_assert_false(key(engine, IBUS_KEY_a, 30, 0));
    metadata(engine, G_MAXUINT, 0);
    g_assert_false(key(engine, IBUS_KEY_a, 30, 0));
    metadata(engine, IBUS_INPUT_PURPOSE_FREE_FORM, 0);
    g_assert_true(key(engine, IBUS_KEY_a, 30, 0));
    expect_draft("আ");

    /* During a real focus change the broker clears A independently. The
     * adapter must not send A's clear or commit into the new context. */
    guint prior_clears = clear_count;
    focus(engine, "/borno/test/editor_b", "gtk4-im:fixture-b");
    g_assert_cmpuint(clear_count, ==, prior_clears);
    g_clear_pointer(&draft, g_free);
    g_signal_emit_by_name(engine, "focus-out-id", "/borno/test/editor_a");
    g_assert_true(key(engine, IBUS_KEY_b, 48, 0));
    expect_draft("ব");
    g_assert_false(key(engine, IBUS_KEY_c, 46, IBUS_CONTROL_MASK));
    g_assert_cmpstr(document->str, ==, "আমি ব");
    g_assert_cmpuint(commit_count, ==, 2);
    g_signal_emit_by_name(engine, "focus-out-id", "/borno/test/editor_b");
    focus(engine, "/borno/test/no_metadata", "wayland");
    g_assert_false(key(engine, IBUS_KEY_a, 30, 0));
    focus(engine, "/borno/test/editor_c", "gtk4-im:fixture-c");
    g_signal_emit_by_name(engine, "disable");
    g_assert_false(key(engine, IBUS_KEY_a, 30, 0));
    g_object_unref(engine);

    BornoEngine *fixed = engine_for(BORNO_PROBHAT);
    g_signal_emit_by_name(fixed, "enable");
    g_signal_emit_by_name(fixed, "set-capabilities", (guint)MINIMUM_CAPS);
    focus(fixed, "/borno/test/fixed", "gtk4-im:fixture");
    g_assert_true(key(fixed, IBUS_KEY_z, 48, 0));
    g_assert_true(key(fixed, IBUS_KEY_z, 30, 0));
    g_assert_true(key(fixed, IBUS_KEY_z, 38, IBUS_SHIFT_MASK));
    g_assert_true(key(fixed, IBUS_KEY_z, 38, 0));
    g_assert_true(key(fixed, IBUS_KEY_z, 30, 0));
    g_assert_true(key(fixed, IBUS_KEY_r, 19, IBUS_MOD5_MASK));
    g_assert_false(key(fixed, IBUS_KEY_r, 19, IBUS_MOD5_MASK | IBUS_CONTROL_MASK));
    g_assert_false(key(fixed, IBUS_KEY_r, 0, 0));
    g_assert_false(key(fixed, IBUS_KEY_dead_acute, 40, 0));
    g_assert_cmpstr(document->str, ==, "আমি ববাংলা₹");
    g_assert_cmpuint(commit_count, ==, 8);
    g_object_unref(fixed);
    g_string_free(document, TRUE);
    puts("PASS actual libibus GObject callbacks, Rust ABI, protected/focus policy, preedit and fixed keys (no socket)");
}

/* Synthetic local GtkText fixtures only. No real keyboard is selected, no
 * package is installed, and no global events or editor documents are read. */
#include "../borno_gtk4_lookup.h"

#ifdef G_DISABLE_ASSERT
#error The lookup fixture requires GLib assertions
#endif

/* A minimal GtkIMContext without Compose resources or a display. Real
 * widget tests below supply a disposable display explicitly. */
typedef struct { GtkIMContext parent; } LookupFixtureContext;
typedef struct { GtkIMContextClass parent; } LookupFixtureContextClass;

G_DEFINE_TYPE(LookupFixtureContext, lookup_fixture_context, GTK_TYPE_IM_CONTEXT)

static void lookup_fixture_context_init(LookupFixtureContext *self) { (void)self; }
static void lookup_fixture_context_class_init(LookupFixtureContextClass *self) { (void)self; }

static GtkIMContext *fixture_context(void) {
    return g_object_new(lookup_fixture_context_get_type(), NULL);
}

typedef struct {
    GtkWidget *editor;
    BornoIbusSession *session;
    BornoGtk4Lookup *lookup;
    guint64 epoch;
    guint acquired;
    guint accepted;
    gchar *commit;
} Fixture;

static GtkWidget *acquire(GtkIMContext *owner, guint64 epoch) {
    Fixture *fixture = g_object_get_data(G_OBJECT(owner), "fixture");
    fixture->acquired++;
    if (!fixture->editor || fixture->epoch != epoch ||
        !gtk_text_get_visibility(GTK_TEXT(fixture->editor)) ||
        !gtk_widget_has_focus(fixture->editor))
        return NULL;
    return g_object_ref(fixture->editor);
}

static gboolean accept(GtkIMContext *owner, guint64 epoch, uint64_t token, guint row) {
    Fixture *fixture = g_object_get_data(G_OBJECT(owner), "fixture");
    g_autoptr(GtkWidget) editor = acquire(owner, epoch);
    if (!editor)
        return FALSE;
    const BornoIbusUpdate update = borno_ibus_candidate_accept(fixture->session, token, row);
    if (update.action != BORNO_COMMIT || !update.consumed)
        return FALSE;
    g_free(fixture->commit);
    fixture->commit = g_strdup(update.text);
    fixture->accepted++;
    borno_gtk4_lookup_reset(fixture->lookup, FALSE, FALSE);
    return TRUE;
}

static void begin(Fixture *fixture, GtkIMContext *owner) {
    fixture->session = borno_ibus_session_new(BORNO_PHONETIC);
    g_assert_nonnull(fixture->session);
    fixture->epoch = 1;
    borno_ibus_set_focus(fixture->session, BORNO_EDITABLE);
    g_object_set_data(G_OBJECT(owner), "fixture", fixture);
    fixture->lookup = borno_gtk4_lookup_new(owner, fixture->session, acquire, accept);
    g_assert_nonnull(fixture->lookup);
}

static void finish(Fixture *fixture) {
    borno_gtk4_lookup_free(fixture->lookup);
    borno_ibus_session_free(fixture->session);
    g_free(fixture->commit);
}

static void pump(void) {
    while (g_main_context_iteration(NULL, FALSE)) {}
}

static void blocked_without_display(void) {
    Fixture fixture = {0};
    g_autoptr(GtkIMContext) owner = fixture_context();
    begin(&fixture, owner);
    const GdkRectangle rect = {3, 2, 0, 9};
    borno_gtk4_lookup_set_rect(fixture.lookup, &rect);
    const BornoIbusUpdate edit = borno_ibus_press(fixture.session, 0, 'a', 0);
    g_assert_cmpuint(edit.action, ==, BORNO_PREEDIT);
    borno_gtk4_lookup_mark(fixture.lookup, fixture.epoch, edit.text);
    g_assert_cmpuint(fixture.acquired, ==, 1);
    g_assert_false(borno_gtk4_lookup_key(fixture.lookup, fixture.epoch, GDK_KEY_Down, 0));
    fixture.epoch++;
    borno_gtk4_lookup_reset(fixture.lookup, TRUE, TRUE);
    g_assert_false(borno_gtk4_lookup_key(fixture.lookup, fixture.epoch - 1, GDK_KEY_Return, 0));
    g_clear_object(&owner); /* owner weak reference expires before a later call */
    borno_gtk4_lookup_mark(fixture.lookup, fixture.epoch, "আ");
    finish(&fixture);
    pump();
    g_assert_cmpuint(fixture.accepted, ==, 0);
    g_assert_cmpuint(fixture.acquired, ==, 1);
    g_print("PASS display-free candidate gate: no widget or expired owner, no queued work or commit\n");
}

static void type_synthetic(Fixture *fixture, const char *reading, const char *literal) {
    for (const unsigned char *c = (const unsigned char *)reading; *c; ++c) {
        const BornoIbusUpdate edit = borno_ibus_press(fixture->session, 0, *c, 0);
        g_assert_cmpuint(edit.action, ==, BORNO_PREEDIT);
        g_autofree gchar *copy = g_strdup(edit.text);
        borno_gtk4_lookup_mark(fixture->lookup, fixture->epoch, copy);
        if (!c[1])
            g_assert_cmpstr(copy, ==, literal);
    }
}

static gboolean collect_row(GtkWidget *widget, const char *text) {
    if (GTK_IS_LABEL(widget) && g_strcmp0(gtk_label_get_text(GTK_LABEL(widget)), text) == 0)
        return TRUE;
    for (GtkWidget *child = gtk_widget_get_first_child(widget); child;
         child = gtk_widget_get_next_sibling(child))
        if (collect_row(child, text))
            return TRUE;
    return FALSE;
}

static GtkWidget *popup_for(Fixture *fixture) {
    for (GtkWidget *child = gtk_widget_get_first_child(fixture->editor); child;
         child = gtk_widget_get_next_sibling(child))
        if (GTK_IS_POPOVER(child) && gtk_widget_get_mapped(child))
            return child;
    return NULL;
}

static GtkWidget *wait_row(Fixture *fixture, const char *text) {
    const gint64 stop = g_get_monotonic_time() + 32 * G_TIME_SPAN_SECOND;
    do {
        pump();
        GtkWidget *popup = popup_for(fixture);
        if (popup && collect_row(popup, text))
            return popup;
        g_usleep(3000);
    } while (g_get_monotonic_time() < stop);
    g_error("The temporary GTK window never received candidate %s", text);
}

/* Optional on a disposable display only. This is not the principal module
 * test: it exercises these GTK widgets with actual Rust preedit snapshots. */
static void exercises_window(void) {
    g_assert_true(gtk_init_check());
    g_autoptr(GtkIMContext) owner = fixture_context();
    GtkWidget *window = gtk_window_new();
    g_object_ref_sink(window);
    gtk_window_set_default_size(GTK_WINDOW(window), 420, 190);
    GtkWidget *editor = gtk_text_new();
    gtk_window_set_child(GTK_WINDOW(window), editor);
    gtk_window_present(GTK_WINDOW(window));
    gtk_widget_grab_focus(editor);
    const gint64 stop = g_get_monotonic_time() + 5 * G_TIME_SPAN_SECOND;
    while ((!gtk_widget_has_focus(editor) || !gtk_widget_get_mapped(editor)) &&
           g_get_monotonic_time() < stop) {
        pump();
        g_usleep(3000);
    }
    g_assert_true(gtk_widget_has_focus(editor));
    Fixture fixture = {.editor = editor};
    begin(&fixture, owner);
    const GdkRectangle rect = {12, 8, 0, 18};
    borno_gtk4_lookup_set_rect(fixture.lookup, &rect);

    type_synthetic(&fixture, "bhalo", "ভাল");
    GtkWidget *popup = wait_row(&fixture, "ভালো");
    g_assert_true(collect_row(popup, "ভাল"));
    g_assert_false(gtk_popover_get_autohide(GTK_POPOVER(popup)));
    g_assert_false(gtk_widget_get_focusable(popup));
    g_assert_true(gtk_widget_has_focus(editor));
    g_assert_false(borno_gtk4_lookup_key(fixture.lookup, fixture.epoch, GDK_KEY_Return, 0));
    g_assert_true(borno_gtk4_lookup_key(fixture.lookup, fixture.epoch, GDK_KEY_Down, 0));
    g_assert_false(borno_gtk4_lookup_key(fixture.lookup, fixture.epoch, GDK_KEY_space, 0));
    g_assert_true(borno_gtk4_lookup_key(fixture.lookup, fixture.epoch, GDK_KEY_Escape, 0));
    g_assert_null(popup_for(&fixture));
    g_assert_cmpuint(fixture.accepted, ==, 0);
    borno_ibus_reset(fixture.session);

    type_synthetic(&fixture, "bhalo", "ভাল");
    wait_row(&fixture, "ভালো");
    g_assert_true(borno_gtk4_lookup_key(fixture.lookup, fixture.epoch, GDK_KEY_Down, 0));
    g_assert_true(borno_gtk4_lookup_key(fixture.lookup, fixture.epoch, GDK_KEY_Return, 0));
    g_assert_cmpstr(fixture.commit, ==, "ভালো");
    g_assert_cmpuint(fixture.accepted, ==, 1);
    g_assert_null(popup_for(&fixture));

    type_synthetic(&fixture, "kanna", "কান্না");
    wait_row(&fixture, "😢");
    g_assert_true(gtk_widget_has_focus(editor));
    /* Make visibility change in-place without a focus transition. The next
     * actual candidate event must be refused even before owner notification. */
    gtk_text_set_visibility(GTK_TEXT(editor), FALSE);
    g_assert_false(borno_gtk4_lookup_key(fixture.lookup, fixture.epoch, GDK_KEY_Down, 0));
    g_assert_null(popup_for(&fixture));
    g_assert_cmpuint(fixture.accepted, ==, 1);
    fixture.epoch++;
    borno_gtk4_lookup_reset(fixture.lookup, TRUE, TRUE);
    g_assert_false(borno_gtk4_lookup_key(fixture.lookup, fixture.epoch - 1, GDK_KEY_Return, 0));

    finish(&fixture);
    gtk_window_destroy(GTK_WINDOW(window));
    g_object_unref(window);
    pump();
    g_print("PASS disposable GtkText non-focus lookup, literal, explicit alternative and masked-field rejection\n");
}

int main(int argc, char **argv) {
    blocked_without_display();
    if (argc == 2 && g_str_equal(argv[1], "--display"))
        exercises_window();
    else if (argc != 1)
        return 2;
}

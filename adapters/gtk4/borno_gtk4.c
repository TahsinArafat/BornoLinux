/* Experimental, application-local GTK4 IM context. It does not use IBus,
 * ask for surrounding text, alter desktop preferences, or record input. */
#include <gio/gio.h>
#include <gtk/gtk.h>
#include <string.h>

#include "../shared/borno_abi.h"
#include "borno_policy.h"
#include "borno_gtk4_config.h"
#include "borno_gtk4_font.h"
#include "borno_gtk4_lookup.h"

#define BORNO_GTK4_ID "borno-gtk4"

typedef struct {
    GtkIMContextSimple parent;
    GWeakRef widget;
    GtkSettings *settings;
    BornoIbusSession *session;
    BornoGtk4Lookup *lookup;
    BornoGtk4Preferences preferences;
    BornoGtk4PreferencesWatch *preferences_watch;
    gchar *preferences_path;
    gchar *draft;
    guint64 epoch;
    gboolean focus_claimed;
    gboolean use_preedit;
    gboolean armed;
    gboolean handling_key;
    gboolean right_alt_down;
    gboolean left_alt_down;
    gboolean disposing;
} BornoGtk4Context;

typedef struct {
    GtkIMContextSimpleClass parent;
} BornoGtk4ContextClass;

G_DEFINE_DYNAMIC_TYPE(BornoGtk4Context, borno_gtk4_context, GTK_TYPE_IM_CONTEXT_SIMPLE)

static GtkIMContextClass *native_class(void) {
    return GTK_IM_CONTEXT_CLASS(borno_gtk4_context_parent_class);
}

static void native_reset(BornoGtk4Context *self) {
    if (native_class()->reset)
        native_class()->reset(GTK_IM_CONTEXT(self));
}

static gboolean native_filter(GtkIMContext *context, GdkEvent *event) {
    if (!event || !native_class()->filter_keypress)
        return FALSE;
    /* Native GtkIMContextSimple emits directly to the widget. Borno does
     * not decode, capture, forward strings or log the protected event. */
    return native_class()->filter_keypress(context, event);
}

static gboolean native_is_composing(GtkIMContext *context) {
    gint cursor = 0;
    if (native_class()->get_preedit_string)
        native_class()->get_preedit_string(context, NULL, NULL, &cursor);
    return cursor > 0;
}

/* GTK may prefer an installed GIO extension over the built-in fallback,
 * even at a low priority. Only advertise Borno after explicit selection.
 * In a developer fixture the environment route is private to its process. */
static gboolean is_selected(const gchar *value) {
    const gsize len = sizeof(BORNO_GTK4_ID) - 1;
    return value && g_str_has_prefix(value, BORNO_GTK4_ID) &&
           (value[len] == '\0' || value[len] == ':');
}

static gboolean explicit_module_requested(void) {
    const gchar *override = g_getenv("GTK_IM_MODULE");
    if (override && *override)
        return is_selected(override);
    GSettingsSchemaSource *source = g_settings_schema_source_get_default();
    if (!source)
        return FALSE;
    g_autoptr(GSettingsSchema) schema =
        g_settings_schema_source_lookup(source, "org.gnome.desktop.interface", TRUE);
    if (!schema || !g_settings_schema_has_key(schema, "gtk-im-module"))
        return FALSE;
    g_autoptr(GSettingsSchemaKey) key = g_settings_schema_get_key(schema, "gtk-im-module");
    if (!g_variant_type_equal(g_settings_schema_key_get_value_type(key), G_VARIANT_TYPE_STRING))
        return FALSE;
    g_autoptr(GSettings) settings = g_settings_new_full(schema, NULL, NULL);
    g_autofree gchar *value = g_settings_get_string(settings, "gtk-im-module");
    return is_selected(value);
}

static gboolean ordinary(GtkInputPurpose purpose) {
    return purpose == GTK_INPUT_PURPOSE_FREE_FORM || purpose == GTK_INPUT_PURPOSE_ALPHA ||
           purpose == GTK_INPUT_PURPOSE_NAME;
}

static gboolean known_control(GtkWidget *widget) {
    /* GTK4 delegates a normal GtkEntry to its inner GtkText. Its native
     * visibility property is the evidence that was lost over Noble IBus.
     * Custom subclasses and GtkTextView are intentionally unverified. */
    return widget && (G_OBJECT_TYPE(widget) == GTK_TYPE_TEXT ||
                      G_OBJECT_TYPE(widget) == GTK_TYPE_ENTRY);
}

static gboolean current_selection(BornoGtk4Context *self) {
    const gchar *override = g_getenv("GTK_IM_MODULE");
    if (override && *override)
        return is_selected(override);
    g_autofree gchar *selected_module = NULL;
    if (self->settings)
        g_object_get(self->settings, "gtk-im-module", &selected_module, NULL);
    return is_selected(selected_module);
}

static gboolean widget_allows(BornoGtk4Context *self) {
    if (self->disposing || !self->session || !self->focus_claimed || !self->use_preedit)
        return FALSE;

    g_autoptr(GtkWidget) widget = g_weak_ref_get(&self->widget);
    if (!known_control(widget))
        return FALSE;

    GtkInputPurpose purpose = GTK_INPUT_PURPOSE_PASSWORD;
    GtkInputHints hints = GTK_INPUT_HINT_PRIVATE;
    gboolean visible = FALSE;
    if (GTK_IS_TEXT(widget)) {
        GtkText *text = GTK_TEXT(widget);
        visible = gtk_text_get_visibility(text);
        purpose = gtk_text_get_input_purpose(text);
        hints = gtk_text_get_input_hints(text);
    } else {
        GtkEntry *entry = GTK_ENTRY(widget);
        visible = gtk_entry_get_visibility(entry);
        purpose = gtk_entry_get_input_purpose(entry);
        hints = gtk_entry_get_input_hints(entry);
    }

    GtkInputPurpose context_purpose = GTK_INPUT_PURPOSE_PASSWORD;
    GtkInputHints context_hints = GTK_INPUT_HINT_PRIVATE;
    g_object_get(self, "input-purpose", &context_purpose, "input-hints", &context_hints, NULL);
    const BornoGtk4InputPolicy policy = {
        .module_explicitly_selected = current_selection(self),
        .known_native_control = TRUE,
        .text_is_visible = visible,
        .password_ancestor = gtk_widget_get_ancestor(widget, GTK_TYPE_PASSWORD_ENTRY) != NULL,
        .ordinary_widget_purpose = ordinary(purpose),
        .ordinary_context_purpose = ordinary(context_purpose),
        .private_input = ((hints | context_hints) & GTK_INPUT_HINT_PRIVATE) != 0,
        .editable = gtk_widget_is_sensitive(widget) && gtk_editable_get_editable(GTK_EDITABLE(widget)),
        .actually_focused = gtk_widget_get_mapped(widget) && gtk_widget_has_focus(widget),
    };
    return borno_gtk4_allows_input(policy);
}

static void notify_preedit_cleared(BornoGtk4Context *self, guint64 epoch) {
    if (self->disposing || self->epoch != epoch)
        return;
    g_signal_emit_by_name(self, "preedit-changed");
    if (self->epoch == epoch && !self->disposing)
        g_signal_emit_by_name(self, "preedit-end");
}

static void clear_preedit(BornoGtk4Context *self) {
    if (self->draft) {
        g_clear_pointer(&self->draft, g_free);
        notify_preedit_cleared(self, self->epoch);
    }
}

static guint64 stop(BornoGtk4Context *self) {
    const guint64 stopped_epoch = ++self->epoch;
    const gboolean had_session = self->armed;
    const gboolean had_draft = self->draft != NULL;
    /* Revoke the old owner and drop all text before changing UI. A popup
     * hide or preedit signal can reenter focus/widget callbacks. */
    self->armed = FALSE;
    self->right_alt_down = FALSE;
    self->left_alt_down = FALSE;
    g_clear_pointer(&self->draft, g_free);
    if (self->session && had_session)
        (void)borno_ibus_set_focus(self->session, BORNO_PROTECTED);
    borno_gtk4_lookup_reset(self->lookup, TRUE, TRUE);
    if (had_session && self->epoch == stopped_epoch)
        native_reset(self);
    if (had_draft)
        notify_preedit_cleared(self, stopped_epoch);
    return stopped_epoch;
}

static gboolean ready(BornoGtk4Context *self) {
    if (self->preferences.layout == BORNO_LATIN || !widget_allows(self)) {
        stop(self);
        return FALSE;
    }
    if (!self->armed) {
        const guint64 epoch = self->epoch;
        /* Drop any native Compose sequence from a previously protected
         * state before this context may inspect an ordinary key. */
        native_reset(self);
        if (self->epoch != epoch || !widget_allows(self))
            return FALSE;
        (void)borno_ibus_set_focus(self->session, BORNO_EDITABLE);
        self->epoch++;
        self->armed = TRUE;
    }
    return TRUE;
}

static void check_property(GObject *object, GParamSpec *property, BornoGtk4Context *self) {
    (void)object;
    (void)property;
    if (self->armed && !widget_allows(self))
        stop(self);
}

static void stop_watching_preferences(BornoGtk4Context *self) {
    g_clear_pointer(&self->preferences_watch, borno_gtk4_preferences_watch_free);
    g_clear_pointer(&self->preferences_path, g_free);
}

static void client_unmap(GtkWidget *widget, BornoGtk4Context *self) {
    (void)widget;
    self->focus_claimed = FALSE;
    stop_watching_preferences(self);
    stop(self);
}

static void set_client_widget(GtkIMContext *context, GtkWidget *widget) {
    BornoGtk4Context *self = (BornoGtk4Context *)context;
    g_autoptr(GtkWidget) previous = g_weak_ref_get(&self->widget);
    if (previous == widget)
        return;

    if (previous)
        g_signal_handlers_disconnect_by_data(previous, self);
    if (self->settings)
        g_signal_handlers_disconnect_by_data(self->settings, self);
    g_clear_object(&self->settings);
    g_weak_ref_set(&self->widget, NULL);
    const gboolean had_native_fallback = !self->armed;
    self->focus_claimed = FALSE;
    stop_watching_preferences(self);
    const guint64 transfer_epoch = stop(self);
    if (had_native_fallback && self->epoch == transfer_epoch)
        native_reset(self);
    /* A host may synchronously rebind this context from a preedit signal.
     * Do not overwrite the newer client or resurrect the old draft. */
    if (self->disposing || self->epoch != transfer_epoch)
        return;

    if (native_class()->set_client_widget)
        native_class()->set_client_widget(context, widget);
    if (self->disposing || self->epoch != transfer_epoch)
        return;
    g_weak_ref_set(&self->widget, widget);
    if (known_control(widget)) {
        const gchar *properties[] = {
            "notify::visibility", "notify::editable", "notify::input-purpose",
            "notify::input-hints", "notify::has-focus", "notify::sensitive",
        };
        for (gsize i = 0; i < G_N_ELEMENTS(properties); ++i)
            g_signal_connect_object(widget, properties[i], G_CALLBACK(check_property), self, 0);
        g_signal_connect_object(widget, "unmap", G_CALLBACK(client_unmap), self, 0);
        g_set_object(&self->settings, gtk_widget_get_settings(widget));
        if (self->settings)
            g_signal_connect_object(self->settings, "notify::gtk-im-module",
                                    G_CALLBACK(check_property), self, 0);
    }
}

static gboolean retained(BornoGtk4Context *self, guint64 epoch);

static GtkWidget *acquire_lookup_widget(GtkIMContext *owner, guint64 epoch) {
    BornoGtk4Context *self = (BornoGtk4Context *)owner;
    return retained(self, epoch) ? g_weak_ref_get(&self->widget) : NULL;
}

static gboolean accept_lookup(GtkIMContext *owner, guint64 epoch, uint64_t token, guint row);

static void setup_lookup(BornoGtk4Context *self) {
    if (!self->session || self->preferences.layout >= BORNO_NATIONAL)
        return;
    self->lookup = borno_gtk4_lookup_new(GTK_IM_CONTEXT(self), self->session,
                                       acquire_lookup_widget, accept_lookup);
    borno_gtk4_lookup_set_options(self->lookup, self->preferences.word_suggestions,
                                self->preferences.emoji_suggestions);
}

static PangoFontMap *bundled_font_map(void) {
    static gsize initialized = 0;
    static PangoFontMap *map;
    if (g_once_init_enter(&initialized)) {
        map = borno_gtk4_bengali_font_map_new("/usr/share/borno/guide/fonts");
        g_once_init_leave(&initialized, 1);
    }
    return map;
}

static gchar *find_preferences(void) {
    const gchar *config_home = g_getenv("XDG_CONFIG_HOME");
    g_autofree gchar *default_home = NULL;
    if (!config_home || !g_path_is_absolute(config_home))
        config_home = default_home = g_build_filename(g_get_home_dir(), ".config", NULL);
    return g_build_filename(config_home, "borno", "preferences.ini", NULL);
}

static void refresh_preferences(BornoGtk4Context *self) {
    /* Read on activation and Guide's atomic update, not during key dispatch.
     * Preferences never grant eligibility to handle a widget, key or edit. */
    g_autoptr(GtkWidget) widget = g_weak_ref_get(&self->widget);
    if (self->disposing || !self->focus_claimed || !known_control(widget) ||
        !current_selection(self) || !self->preferences_path)
        return;
    const BornoGtk4Preferences next = borno_gtk4_preferences_read(self->preferences_path);
    if (next.layout != self->preferences.layout || !self->session) {
        const guint64 epoch = stop(self);
        if (self->disposing || self->epoch != epoch)
            return;
        g_clear_pointer(&self->lookup, borno_gtk4_lookup_free);
        if (self->disposing || self->epoch != epoch)
            return;
        g_clear_pointer(&self->session, borno_ibus_session_free);
        self->preferences = next;
        self->session = borno_ibus_session_new(next.layout);
        setup_lookup(self);
    } else {
        self->preferences = next;
    }
    /* A known selected client can be activated before GTK advertises
     * has-focus. Configure the inactive lookup as well. The stricter
     * retained() check still gates every candidate query, paint and commit. */
    BornoGtk4Lookup *lookup = self->lookup;
    const guint64 epoch = self->epoch;
    if (lookup) {
        borno_gtk4_lookup_set_options(lookup, next.word_suggestions, next.emoji_suggestions);
        if (!self->disposing && self->epoch == epoch && self->lookup == lookup &&
            next.word_suggestions)
            borno_gtk4_lookup_set_font_map(lookup, bundled_font_map());
    }
}

static gboolean preferences_changed(gpointer data) {
    /* A GTK notification during a popup reset may detach the context. */
    g_autoptr(GtkIMContext) context = g_object_ref(GTK_IM_CONTEXT(data));
    refresh_preferences((BornoGtk4Context *)context);
    return G_SOURCE_REMOVE;
}

static void focus_in(GtkIMContext *context) {
    BornoGtk4Context *self = (BornoGtk4Context *)context;
    if (native_class()->focus_in)
        native_class()->focus_in(context);
    self->focus_claimed = TRUE;
    g_autoptr(GtkWidget) widget = g_weak_ref_get(&self->widget);
    if (known_control(widget) && current_selection(self)) {
        if (!self->preferences_path)
            self->preferences_path = find_preferences();
        if (!self->preferences_watch)
            self->preferences_watch =
                borno_gtk4_preferences_watch(self->preferences_path, preferences_changed, self);
        refresh_preferences(self);
    }
    (void)ready(self);
}

static void focus_out(GtkIMContext *context) {
    BornoGtk4Context *self = (BornoGtk4Context *)context;
    const gboolean had_native_fallback = !self->armed;
    self->focus_claimed = FALSE;
    stop_watching_preferences(self);
    const guint64 epoch = stop(self);
    if (had_native_fallback && self->epoch == epoch)
        native_reset(self);
    if (self->epoch == epoch && native_class()->focus_out)
        native_class()->focus_out(context);
}

static void reset(GtkIMContext *context) {
    BornoGtk4Context *self = (BornoGtk4Context *)context;
    const gboolean had_native_fallback = !self->armed;
    const guint64 epoch = stop(self);
    if (had_native_fallback && self->epoch == epoch)
        native_reset(self);
}

static void set_use_preedit(GtkIMContext *context, gboolean enabled) {
    BornoGtk4Context *self = (BornoGtk4Context *)context;
    self->use_preedit = enabled;
    if (!enabled)
        stop(self);
    if (native_class()->set_use_preedit)
        native_class()->set_use_preedit(context, enabled);
}

static void get_preedit(GtkIMContext *context, gchar **text, PangoAttrList **attrs, gint *cursor) {
    BornoGtk4Context *self = (BornoGtk4Context *)context;
    if (!self->draft && native_class()->get_preedit_string) {
        native_class()->get_preedit_string(context, text, attrs, cursor);
        return;
    }
    const gchar *draft = self->draft ? self->draft : "";
    if (text)
        *text = g_strdup(draft);
    if (attrs) {
        *attrs = pango_attr_list_new();
        if (*draft) {
            PangoAttribute *underline = pango_attr_underline_new(PANGO_UNDERLINE_SINGLE);
            underline->start_index = 0;
            underline->end_index = (guint)strlen(draft);
            pango_attr_list_insert(*attrs, underline);
        }
    }
    if (cursor)
        *cursor = (gint)g_utf8_strlen(draft, -1);
}

static void set_cursor_location(GtkIMContext *context, GdkRectangle *rect) {
    BornoGtk4Context *self = (BornoGtk4Context *)context;
    if (widget_allows(self))
        borno_gtk4_lookup_set_rect(self->lookup, rect);
    if (native_class()->set_cursor_location)
        native_class()->set_cursor_location(context, rect);
}

static gboolean known_xkb_backend(GdkEvent *event) {
    GdkDisplay *display = gdk_event_get_display(event);
    if (!display)
        return FALSE;
    const gchar *name = G_OBJECT_TYPE_NAME(display);
    return g_str_equal(name, "GdkX11Display") || g_str_equal(name, "GdkWaylandDisplay");
}

static guint control_position(guint keyval) {
    switch (keyval) {
    case GDK_KEY_Escape: return 1;
    case GDK_KEY_BackSpace: return 14;
    case GDK_KEY_Return: return 28;
    case GDK_KEY_space: return 57;
    case GDK_KEY_KP_Enter: return 96;
    default: return 0;
    }
}

static gboolean retained(BornoGtk4Context *self, guint64 epoch) {
    return self->armed && self->epoch == epoch && widget_allows(self);
}

static void publish_edit(BornoGtk4Context *self, guint action, gchar *payload, guint64 epoch) {
    if (!retained(self, epoch)) {
        if (self->epoch == epoch)
            stop(self);
        return;
    }
    switch (action) {
    case BORNO_PREEDIT: {
        if (!payload || !*payload) {
            borno_gtk4_lookup_reset(self->lookup, FALSE, FALSE);
            if (self->epoch == epoch)
                clear_preedit(self);
            break;
        }
        const gboolean new_preedit = self->draft == NULL;
        g_free(self->draft);
        self->draft = g_strdup(payload);
        if (new_preedit)
            g_signal_emit_by_name(self, "preedit-start");
        if (retained(self, epoch))
            g_signal_emit_by_name(self, "preedit-changed");
        if (retained(self, epoch) && self->draft)
            borno_gtk4_lookup_mark(self->lookup, epoch, payload);
        break;
    }
    case BORNO_CLEAR:
        borno_gtk4_lookup_reset(self->lookup, FALSE, FALSE);
        if (self->epoch == epoch)
            clear_preedit(self);
        break;
    case BORNO_COMMIT:
        borno_gtk4_lookup_reset(self->lookup, FALSE, FALSE);
        if (self->epoch == epoch)
            clear_preedit(self);
        /* Signal callbacks can synchronously move focus or hide the entry. */
        if (payload && *payload && retained(self, epoch))
            g_signal_emit_by_name(self, "commit", payload);
        break;
    default:
        break;
    }
}

static gboolean accept_lookup(GtkIMContext *owner, guint64 epoch, uint64_t token, guint row) {
    BornoGtk4Context *self = (BornoGtk4Context *)owner;
    if (!retained(self, epoch))
        return FALSE;
    const gboolean already_handling = self->handling_key;
    self->handling_key = TRUE;
    const BornoIbusUpdate edit = borno_ibus_candidate_accept(self->session, token, row);
    g_autofree gchar *payload = g_strdup(edit.text);
    publish_edit(self, edit.action, payload, epoch);
    self->handling_key = already_handling;
    return edit.consumed != 0;
}

static gboolean filter_keypress(GtkIMContext *context, GdkEvent *event) {
    BornoGtk4Context *self = (BornoGtk4Context *)context;
    if (self->handling_key || !event)
        return FALSE;
    if (!ready(self))
        return native_filter(context, event); /* No Borno keyval or text read. */
    if (!self->draft && native_is_composing(context))
        return native_filter(context, event); /* Preserve GTK Compose/hex input. */
    const GdkEventType type = gdk_event_get_event_type(event);
    if (type != GDK_KEY_PRESS && type != GDK_KEY_RELEASE)
        return native_filter(context, event);
    const gboolean fixed = self->preferences.layout == BORNO_NATIONAL ||
                           self->preferences.layout == BORNO_PROBHAT;
    const GdkModifierType state = gdk_event_get_modifier_state(event);
    const guint keyval = gdk_key_event_get_keyval(event);
    const guint hardware = fixed ? borno_gtk4_evdev_position(gdk_key_event_get_keycode(event),
                                  known_xkb_backend(event)) : 0;
    if (hardware == 100 && (keyval == GDK_KEY_Alt_R || keyval == GDK_KEY_ISO_Level3_Shift))
        self->right_alt_down = type == GDK_KEY_PRESS;
    if (hardware == 56 && keyval == GDK_KEY_Alt_L)
        self->left_alt_down = type == GDK_KEY_PRESS;
    if (type != GDK_KEY_PRESS || gdk_key_event_is_modifier(event))
        return native_filter(context, event);

    const guint64 epoch = self->epoch;
    self->handling_key = TRUE;
    if (borno_gtk4_lookup_key(self->lookup, epoch, keyval, state)) {
        self->handling_key = FALSE;
        return TRUE;
    }
    if (!retained(self, epoch)) {
        self->handling_key = FALSE;
        return FALSE;
    }

    const guint level = fixed && hardware ? gdk_key_event_get_level(event) : 0;
    const gboolean third = fixed && hardware && (self->right_alt_down || level == 2 || level == 3);
    const gboolean shortcut =
        (state & (GDK_CONTROL_MASK | GDK_SUPER_MASK | GDK_META_MASK | GDK_HYPER_MASK)) != 0 ||
        (state & GDK_ALT_MASK && (!third || self->left_alt_down));
    const guint modifiers = (state & GDK_SHIFT_MASK ? BORNO_SHIFT : 0) |
                            (third ? BORNO_LEVEL3 : 0) | (shortcut ? BORNO_SHORTCUT : 0);
    gunichar scalar = gdk_keyval_to_unicode(keyval);
    if (g_unichar_iscntrl(scalar))
        scalar = 0;
    guint position = control_position(keyval);
    if (!position && (scalar || keyval == 0 || keyval == GDK_KEY_VoidSymbol))
        position = hardware;
    const BornoIbusUpdate edit = borno_ibus_press(self->session, position, scalar, modifiers);
    /* The C ABI pointer is borrowed only through the next operation. Copy
     * before any GTK callback can reset or replace the owning Rust handle. */
    g_autofree gchar *payload = g_strdup(edit.text);
    publish_edit(self, edit.action, payload, epoch);
    const gboolean consumed = edit.consumed ||
        (retained(self, epoch) && native_filter(context, event));
    self->handling_key = FALSE;
    return consumed;
}

static void dispose(GObject *object) {
    BornoGtk4Context *self = (BornoGtk4Context *)object;
    self->disposing = TRUE;
    stop_watching_preferences(self);
    g_autoptr(GtkWidget) widget = g_weak_ref_get(&self->widget);
    if (widget)
        g_signal_handlers_disconnect_by_data(widget, self);
    if (self->settings)
        g_signal_handlers_disconnect_by_data(self->settings, self);
    g_clear_object(&self->settings);
    g_weak_ref_set(&self->widget, NULL);
    g_clear_pointer(&self->draft, g_free);
    g_clear_pointer(&self->lookup, borno_gtk4_lookup_free);
    g_clear_pointer(&self->session, borno_ibus_session_free);
    G_OBJECT_CLASS(borno_gtk4_context_parent_class)->dispose(object);
}

static void finalize(GObject *object) {
    BornoGtk4Context *self = (BornoGtk4Context *)object;
    g_weak_ref_clear(&self->widget);
    G_OBJECT_CLASS(borno_gtk4_context_parent_class)->finalize(object);
}

static void borno_gtk4_context_init(BornoGtk4Context *self) {
    g_weak_ref_init(&self->widget, NULL);
    self->preferences = (BornoGtk4Preferences){BORNO_PHONETIC, TRUE, TRUE};
    self->session = borno_ibus_session_new(BORNO_PHONETIC);
    self->use_preedit = TRUE;
    setup_lookup(self);
    g_signal_connect(self, "notify::input-purpose", G_CALLBACK(check_property), self);
    g_signal_connect(self, "notify::input-hints", G_CALLBACK(check_property), self);
}

static void borno_gtk4_context_class_init(BornoGtk4ContextClass *klass) {
    GtkIMContextClass *im = GTK_IM_CONTEXT_CLASS(klass);
    GObjectClass *object = G_OBJECT_CLASS(klass);
    object->dispose = dispose;
    object->finalize = finalize;
    im->set_client_widget = set_client_widget;
    im->focus_in = focus_in;
    im->focus_out = focus_out;
    im->reset = reset;
    im->set_use_preedit = set_use_preedit;
    im->set_cursor_location = set_cursor_location;
    im->get_preedit_string = get_preedit;
    im->filter_keypress = filter_keypress;
}

static void borno_gtk4_context_class_finalize(BornoGtk4ContextClass *klass) {
    (void)klass;
}

G_MODULE_EXPORT void g_io_module_load(GIOModule *module) {
    if (!explicit_module_requested())
        return;
    borno_gtk4_context_register_type(G_TYPE_MODULE(module));
    g_io_extension_point_implement("gtk-im-module", borno_gtk4_context_get_type(),
                                   BORNO_GTK4_ID, G_MININT);
}

G_MODULE_EXPORT void g_io_module_unload(GIOModule *module) {
    (void)module;
}

G_MODULE_EXPORT gchar **g_io_module_query(void) {
    gchar **extensions = g_new0(gchar *, 2);
    extensions[0] = g_strdup("gtk-im-module");
    return extensions;
}

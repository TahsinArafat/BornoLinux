#include <ibus.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "borno_abi.h"

#define COMPONENT_NAME "org.freedesktop.IBus.Borno"
#define MINIMUM_CAPS (IBUS_CAP_FOCUS | IBUS_CAP_PREEDIT_TEXT)
/* Stable wire bits introduced in 1.5.34; build with the 1.5.28+ headers too. */
#define HINT_HIDDEN_TEXT (1u << 12)
#define HINT_LATIN (1u << 13)

typedef struct {
    const gchar *id;
    const gchar *label;
    guint32 layout;
} EngineDescription;

static const EngineDescription descriptions[] = {
    {"borno", "Borno Phonetic", BORNO_PHONETIC},
    {"borno-avro", "Borno (Avro Phonetic)", BORNO_AVRO},
    {"borno-khipro", "Borno (Khipro Classic)", BORNO_KHIPRO},
    {"borno-national", "Borno (National/Jatiya XKB)", BORNO_NATIONAL},
    {"borno-probhat", "Borno (Probhat XKB)", BORNO_PROBHAT},
    {"borno-latin", "Borno (Latin pass-through)", BORNO_LATIN},
};

typedef struct {
    IBusEngine parent;
    BornoIbusSession *session;
    gchar *focus_id;
    guint caps;
    guint32 focus;
    gboolean positional;
    gboolean supported_client;
    gboolean enabled;
    gboolean visible;
} BornoEngine;

typedef struct {
    IBusEngineClass parent;
} BornoEngineClass;

G_DEFINE_TYPE(BornoEngine, borno_engine, IBUS_TYPE_ENGINE)

static void clear_preedit(BornoEngine *self) {
    if (!self->visible)
        return;
    self->visible = FALSE;
    ibus_engine_update_preedit_text_with_mode(
        IBUS_ENGINE(self), ibus_text_new_from_string(""), 0, FALSE,
        IBUS_ENGINE_PREEDIT_CLEAR);
}

static void show_action(BornoEngine *self, BornoIbusUpdate update) {
    switch (update.action) {
    case BORNO_PREEDIT: {
        /* IBus indices count Unicode characters, not UTF-8 bytes. IBusText
         * duplicates the borrowed Rust string before another Rust call. */
        IBusText *text = ibus_text_new_from_string(update.text);
        guint length = ibus_text_get_length(text);
        ibus_text_append_attribute(text, IBUS_ATTR_TYPE_UNDERLINE,
                                   IBUS_ATTR_UNDERLINE_SINGLE, 0, length);
        self->visible = TRUE;
        ibus_engine_update_preedit_text_with_mode(IBUS_ENGINE(self), text, length,
                                                    TRUE, IBUS_ENGINE_PREEDIT_CLEAR);
        break;
    }
    case BORNO_CLEAR:
        clear_preedit(self);
        break;
    case BORNO_COMMIT: {
        IBusText *text = ibus_text_new_from_string(update.text);
        clear_preedit(self);
        ibus_engine_commit_text(IBUS_ENGINE(self), text);
        break;
    }
    default:
        break;
    }
}

static void forget_focus(BornoEngine *self) {
    /* ibus-daemon already cleared the old preedit. Never send even a
     * clear, much less a commit, after a different context takes ownership. */
    borno_ibus_set_focus(self->session, BORNO_INACTIVE);
    self->focus = BORNO_INACTIVE;
    self->visible = FALSE;
    self->supported_client = FALSE;
    g_clear_pointer(&self->focus_id, g_free);
}

static gboolean client_reports_content(const gchar *client) {
    return client &&
           (g_str_equal(client, "gtk3-im") || g_str_has_prefix(client, "gtk3-im:") ||
            g_str_equal(client, "gtk4-im") || g_str_has_prefix(client, "gtk4-im:"));
}

static guint32 live_focus(BornoEngine *self) {
    if (!self->enabled || !self->focus_id || !self->supported_client ||
        (self->caps & MINIMUM_CAPS) != MINIMUM_CAPS)
        return BORNO_INACTIVE;

    guint purpose = G_MAXUINT, hints = 0;
    /* This reads libibus' local, daemon-ordered property cache. The daemon
     * deduplicates identical ContentType on A→B, so a mandatory new signal
     * after every focus would disable ordinary consecutive editors. */
    ibus_engine_get_content_type(IBUS_ENGINE(self), &purpose, &hints);
    if (hints & (IBUS_INPUT_HINT_PRIVATE | HINT_HIDDEN_TEXT | HINT_LATIN))
        return BORNO_PROTECTED;
    switch (purpose) {
    case IBUS_INPUT_PURPOSE_FREE_FORM:
    case IBUS_INPUT_PURPOSE_ALPHA:
    case IBUS_INPUT_PURPOSE_NAME:
        return BORNO_EDITABLE;
    default:
        /* Password/PIN as well as terminal, structured and unknown purposes
         * take the conservative pass-through path. */
        return BORNO_PROTECTED;
    }
}

static gboolean update_focus(BornoEngine *self) {
    guint32 next = live_focus(self);
    if (next != self->focus) {
        self->focus = next;
        show_action(self, borno_ibus_set_focus(self->session, next));
    }
    return self->focus == BORNO_EDITABLE;
}

static void focus_in_id(IBusEngine *engine, const gchar *path, const gchar *client) {
    BornoEngine *self = (BornoEngine *)engine;
    if (path != NULL && g_strcmp0(path, self->focus_id) == 0)
        return;
    forget_focus(self);
    if (path != NULL && g_variant_is_object_path(path)) {
        self->focus_id = g_strdup(path);
        self->supported_client = client_reports_content(client);
    }
    /* Wait for key delivery or a content update: focus-in precedes the
     * daemon's capabilities/content refresh on the same bus connection. */
}

static void focus_out_id(IBusEngine *engine, const gchar *path) {
    BornoEngine *self = (BornoEngine *)engine;
    if (path != NULL && g_strcmp0(path, self->focus_id) == 0)
        forget_focus(self);
}

static void focus_out(IBusEngine *engine) {
    forget_focus((BornoEngine *)engine);
}

static void reset(IBusEngine *engine) {
    BornoEngine *self = (BornoEngine *)engine;
    show_action(self, borno_ibus_reset(self->session));
}

static void enable(IBusEngine *engine) {
    ((BornoEngine *)engine)->enabled = TRUE;
}

static void disable(IBusEngine *engine) {
    BornoEngine *self = (BornoEngine *)engine;
    self->enabled = FALSE;
    forget_focus(self);
}

static void set_capabilities(IBusEngine *engine, guint caps) {
    BornoEngine *self = (BornoEngine *)engine;
    self->caps = caps;
    if (self->focus == BORNO_EDITABLE)
        update_focus(self);
}

static void set_content_type(IBusEngine *engine, guint purpose, guint hints) {
    (void)purpose;
    (void)hints;
    update_focus((BornoEngine *)engine);
}

/* Some GTK clients send initial surrounding text even when never asked.
 * The base class retains that IBusText; explicitly replace it with a no-op.
 * libibus may deserialize its payload before the callback, but Borno never
 * reads, keeps or requests it. */
static void ignore_surrounding(IBusEngine *engine, IBusText *text,
                               guint cursor, guint anchor) {
    (void)engine;
    (void)text;
    (void)cursor;
    (void)anchor;
}

static gboolean modifier_key(guint keyval) {
    switch (keyval) {
    case IBUS_KEY_Shift_L: case IBUS_KEY_Shift_R:
    case IBUS_KEY_Control_L: case IBUS_KEY_Control_R:
    case IBUS_KEY_Alt_L: case IBUS_KEY_Alt_R:
    case IBUS_KEY_Super_L: case IBUS_KEY_Super_R:
    case IBUS_KEY_Meta_L: case IBUS_KEY_Meta_R:
    case IBUS_KEY_Hyper_L: case IBUS_KEY_Hyper_R:
    case IBUS_KEY_Caps_Lock: case IBUS_KEY_Num_Lock: case IBUS_KEY_Scroll_Lock:
    case IBUS_KEY_Mode_switch: case IBUS_KEY_ISO_Level3_Shift:
    case IBUS_KEY_ISO_Level3_Latch: case IBUS_KEY_ISO_Level3_Lock:
    case IBUS_KEY_ISO_Level5_Shift: case IBUS_KEY_ISO_Level5_Latch:
    case IBUS_KEY_ISO_Level5_Lock:
        return TRUE;
    default:
        return FALSE;
    }
}

static guint rule_key_code(guint keyval, guint keycode, gunichar scalar,
                           gboolean positional) {
    switch (keyval) {
    case IBUS_KEY_Escape:    return 1;
    case IBUS_KEY_BackSpace: return 14;
    case IBUS_KEY_Return:    return 28;
    case IBUS_KEY_space:     return 57;
    case IBUS_KEY_KP_Enter:  return 96;
    default:
        /* Normalized IBus keycode is already evdev. Do not map explicit
         * navigation/dead/Compose keysyms as positional letter strokes.
         * A zero or VoidSymbol keysym can still carry a known position. */
        return positional && (scalar != 0 || keyval == 0 || keyval == IBUS_KEY_VoidSymbol)
                   ? keycode : 0;
    }
}

static gboolean process_key(IBusEngine *engine, guint keyval, guint keycode, guint state) {
    BornoEngine *self = (BornoEngine *)engine;
    /* Nothing below this gate inspects or decodes protected input. */
    if (!update_focus(self) ||
        (state & (IBUS_RELEASE_MASK | IBUS_FORWARD_MASK | IBUS_HANDLED_MASK)) ||
        modifier_key(keyval))
        return FALSE;

    guint32 flags = 0;
    if (state & IBUS_SHIFT_MASK)
        flags |= BORNO_SHIFT;
    if (state & IBUS_MOD5_MASK)
        flags |= BORNO_LEVEL3;
    if (state & (IBUS_CONTROL_MASK | IBUS_MOD1_MASK | IBUS_MOD3_MASK |
                 IBUS_MOD4_MASK | IBUS_SUPER_MASK | IBUS_META_MASK | IBUS_HYPER_MASK))
        flags |= BORNO_SHORTCUT;

    gunichar scalar = ibus_keyval_to_unicode(keyval);
    if (g_unichar_iscntrl(scalar))
        scalar = 0;
    BornoIbusUpdate update = borno_ibus_press(
        self->session, rule_key_code(keyval, keycode, scalar, self->positional), scalar, flags);
    show_action(self, update);
    /* Never synthesize/forward the input again. IBus does native fall-through. */
    return update.consumed != 0;
}

static void borno_engine_finalize(GObject *object) {
    BornoEngine *self = (BornoEngine *)object;
    g_clear_pointer(&self->focus_id, g_free);
    borno_ibus_session_free(self->session);
    G_OBJECT_CLASS(borno_engine_parent_class)->finalize(object);
}

static void borno_engine_class_init(BornoEngineClass *klass) {
    G_OBJECT_CLASS(klass)->finalize = borno_engine_finalize;
    IBusEngineClass *engine_class = IBUS_ENGINE_CLASS(klass);
    engine_class->focus_in_id = focus_in_id;
    engine_class->focus_out_id = focus_out_id;
    /* Plain FocusIn is deliberately not enough to accept a key. */
    engine_class->focus_out = focus_out;
    engine_class->reset = reset;
    engine_class->enable = enable;
    engine_class->disable = disable;
    engine_class->set_capabilities = set_capabilities;
    engine_class->set_content_type = set_content_type;
    engine_class->set_surrounding_text = ignore_surrounding;
    engine_class->process_key_event = process_key;
}

static void borno_engine_init(BornoEngine *self) { (void)self; }

static IBusEngine *create_engine(IBusFactory *factory, const gchar *id, gpointer data) {
    guint64 *serial = data;
    for (gsize i = 0; i < G_N_ELEMENTS(descriptions); ++i) {
        if (g_strcmp0(id, descriptions[i].id) != 0)
            continue;
        if (*serial == G_MAXUINT64)
            return NULL;
        BornoIbusSession *session = borno_ibus_session_new(descriptions[i].layout);
        if (!session)
            return NULL;
        g_autofree gchar *path = g_strdup_printf("/org/freedesktop/IBus/Engine/Borno/%" G_GUINT64_FORMAT,
                                                  ++*serial);
        BornoEngine *self = g_object_new(borno_engine_get_type(),
                                          "engine-name", id,
                                          "object-path", path,
                                          "connection", ibus_service_get_connection(IBUS_SERVICE(factory)),
                                          "has-focus-id", TRUE,
                                          NULL);
        self->session = session;
        self->positional = descriptions[i].layout == BORNO_NATIONAL ||
                           descriptions[i].layout == BORNO_PROBHAT;
        return IBUS_ENGINE(self);
    }
    return NULL;
}

static void disconnected(IBusBus *bus, gpointer data) {
    (void)bus;
    (void)data;
    ibus_quit();
}

static int print_component(const gchar *binary) {
    if (!g_path_is_absolute(binary) || !g_utf8_validate(binary, -1, NULL)) {
        fputs("borno-ibus: component executable must be an absolute UTF-8 path\n", stderr);
        return 2;
    }
    for (const unsigned char *p = (const unsigned char *)binary; *p != '\0'; ++p) {
        if (*p < 32 || *p == 127) {
            fputs("borno-ibus: invalid control in executable path\n", stderr);
            return 2;
        }
    }
    g_autofree gchar *quoted = g_shell_quote(binary);
    g_autofree gchar *escaped = g_markup_escape_text(quoted, -1);
    g_print("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n"
            "<component>\n"
            "  <name>" COMPONENT_NAME "</name>\n"
            "  <description>Borno Bangla input methods</description>\n"
            "  <exec>%s --ibus</exec>\n"
            "  <version>0.1.0</version>\n"
            "  <engines>\n", escaped);
    for (gsize i = 0; i < G_N_ELEMENTS(descriptions); ++i) {
        g_print("    <engine><name>%s</name><longname>%s</longname>"
                "<description>Offline Borno Linux input</description>"
                "<language>%s</language><layout>%s</layout><rank>0</rank></engine>\n",
                descriptions[i].id, descriptions[i].label,
                descriptions[i].layout == BORNO_LATIN ? "en" : "bn",
                descriptions[i].layout >= BORNO_NATIONAL ? "default" : "us");
    }
    g_print("  </engines>\n</component>\n");
    return fflush(stdout) == 0 ? 0 : 1;
}

int main(int argc, char **argv) {
    if (argc == 3 && g_str_equal(argv[1], "--component-xml"))
        return print_component(argv[2]);
    if (argc == 2 && g_str_equal(argv[1], "--help")) {
        puts("Usage: borno-ibus --component-xml /absolute/executable | --ibus");
        return 0;
    }
    if (argc != 2 || !g_str_equal(argv[1], "--ibus")) {
        fputs("borno-ibus: use --help; IBus normally starts this engine\n", stderr);
        return 2;
    }

    ibus_init();
    IBusBus *bus = ibus_bus_new();
    if (!ibus_bus_is_connected(bus)) {
        fputs("borno-ibus: no IBus daemon is available\n", stderr);
        g_object_unref(bus);
        return 1;
    }
    guint64 serial = 0;
    IBusFactory *factory = ibus_factory_new(ibus_bus_get_connection(bus));
    g_signal_connect(factory, "create-engine", G_CALLBACK(create_engine), &serial);
    g_signal_connect(bus, "disconnected", G_CALLBACK(disconnected), NULL);
    if (ibus_bus_request_name(bus, COMPONENT_NAME, IBUS_BUS_NAME_FLAG_DO_NOT_QUEUE) !=
        IBUS_BUS_REQUEST_NAME_REPLY_PRIMARY_OWNER) {
        fputs("borno-ibus: could not own the IBus component name\n", stderr);
        g_object_unref(factory);
        g_object_unref(bus);
        return 1;
    }
    ibus_main();
    g_object_unref(factory);
    g_object_unref(bus);
    return 0;
}

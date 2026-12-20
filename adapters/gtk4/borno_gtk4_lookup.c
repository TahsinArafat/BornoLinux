#include "borno_gtk4_lookup.h"

/* Optional app-local candidates, confined to the exact visible GTK client
 * acquired from the IM context. There is no GtkWindow, global lookup
 * service, grab, document query, clipboard, or outside-window key hook. */
#define ROW_LIMIT 6u
#define COLD_LIMIT (30 * G_TIME_SPAN_SECOND)

struct BornoGtk4Lookup {
    grefcount refs;
    GWeakRef owner;
    GMainContext *main_context;
    BornoIbusSession *session; /* borrowed; owner calls free first */
    BornoGtk4LookupAcquire acquire;
    BornoGtk4LookupAccept accept;
    GSource *poll;
    GtkPopover *popup;
    PangoFontMap *font_map;
    BornoIbusCandidates view;
    GdkRectangle rect;
    gint64 started;
    guint64 epoch;
    guint64 painted_token;
    guint selected;
    gboolean has_rect;
    gboolean enabled;
    gboolean emoji;
    gboolean disposed;
};

static BornoGtk4Lookup *lookup_ref(BornoGtk4Lookup *lookup) {
    g_ref_count_inc(&lookup->refs);
    return lookup;
}

static void lookup_unref(gpointer data) {
    BornoGtk4Lookup *lookup = data;
    if (g_ref_count_dec(&lookup->refs)) {
        g_weak_ref_clear(&lookup->owner);
        g_main_context_unref(lookup->main_context);
        g_free(lookup);
    }
}

static void stop_poll(BornoGtk4Lookup *lookup) {
    GSource *source = g_steal_pointer(&lookup->poll);
    if (source) {
        g_source_destroy(source);
        g_source_unref(source);
    }
}

static void hide(BornoGtk4Lookup *lookup) {
    lookup->painted_token = 0;
    GtkPopover *popup = g_steal_pointer(&lookup->popup);
    if (popup) {
        /* Do not leave text in a pop-down animation when the editor has
         * become masked. Remove contents before hiding/unparenting. */
        gtk_popover_set_child(popup, NULL);
        gtk_widget_set_visible(GTK_WIDGET(popup), FALSE);
        if (gtk_widget_get_parent(GTK_WIDGET(popup)))
            gtk_widget_unparent(GTK_WIDGET(popup));
        g_object_unref(popup);
    }
}

static void clear(BornoGtk4Lookup *lookup, gboolean release_worker, gboolean forget_rect) {
    stop_poll(lookup);
    lookup->view = (BornoIbusCandidates){0};
    lookup->epoch = 0;
    lookup->selected = 0;
    if (forget_rect)
        lookup->has_rect = FALSE;
    if (lookup->session)
        borno_ibus_candidates_invalidate(lookup->session, release_worker);
    hide(lookup);
}

static GtkWidget *acquire_widget(BornoGtk4Lookup *lookup, guint64 epoch) {
    if (lookup->disposed || !lookup->session || !lookup->enabled || !epoch)
        return NULL;
    g_autoptr(GtkIMContext) owner = g_weak_ref_get(&lookup->owner);
    return owner ? lookup->acquire(owner, epoch) : NULL;
}

static gboolean same_view(const BornoGtk4Lookup *lookup, guint64 epoch, uint64_t token) {
    return !lookup->disposed && lookup->epoch == epoch && lookup->view.token == token;
}

static gboolean anchor_rect(const BornoGtk4Lookup *lookup, GtkWidget *widget,
                            GdkRectangle *result) {
    if (!lookup->has_rect || !gtk_widget_get_mapped(widget) ||
        !gtk_widget_get_native(widget) || !gtk_widget_get_root(widget))
        return FALSE;
    const int width = gtk_widget_get_width(widget), height = gtk_widget_get_height(widget);
    const GdkRectangle rect = lookup->rect;
    /* GTK permits a zero-width caret and a rectangle partially clipped by
     * the editor edge. Do not anchor a popup to an entirely hidden caret. */
    if (width <= 0 || height <= 0 || rect.x < 0 || rect.x > width ||
        rect.y < 0 || rect.y >= height || rect.width < 0 || rect.height < 0)
        return FALSE;
    *result = (GdkRectangle){
        .x = MIN(rect.x, width - 1),
        .y = rect.y,
        .width = MIN(MAX(rect.width, 1), width - MIN(rect.x, width - 1)),
        .height = MIN(MAX(rect.height, 1), height - rect.y),
    };
    return TRUE;
}

static void unfocusable(GtkWidget *widget) {
    gtk_widget_set_focusable(widget, FALSE);
    gtk_widget_set_can_focus(widget, FALSE);
    gtk_widget_set_can_target(widget, FALSE);
}

static GtkWidget *label(const char *text, PangoFontMap *map, gboolean emphasis) {
    GtkWidget *widget = gtk_label_new(text);
    unfocusable(widget);
    gtk_label_set_xalign(GTK_LABEL(widget), 0.0f);
    gtk_label_set_single_line_mode(GTK_LABEL(widget), TRUE);
    gtk_label_set_max_width_chars(GTK_LABEL(widget), 28);
    gtk_label_set_ellipsize(GTK_LABEL(widget), PANGO_ELLIPSIZE_END);
    if (map) {
        /* Set on this label only, not the popover, editor, or display. */
        gtk_widget_set_font_map(widget, map);
        g_autoptr(PangoAttrList) attrs = pango_attr_list_new();
        pango_attr_list_insert(attrs, pango_attr_family_new("Bornomala"));
        if (emphasis)
            pango_attr_list_insert(attrs, pango_attr_weight_new(PANGO_WEIGHT_BOLD));
        gtk_label_set_attributes(GTK_LABEL(widget), attrs);
    }
    return widget;
}

static GtkWidget *candidate_list(BornoGtk4Lookup *lookup, uint64_t token, guint count,
                                 const gchar *literal_only) {
    GtkWidget *content = gtk_box_new(GTK_ORIENTATION_VERTICAL, 5);
    g_object_ref_sink(content);
    unfocusable(content);
    gtk_widget_set_size_request(content, 200, -1);
    GtkWidget *list = gtk_list_box_new();
    unfocusable(list);
    gtk_widget_add_css_class(list, "navigation-sidebar");
    gtk_list_box_set_activate_on_single_click(GTK_LIST_BOX(list), FALSE);
    gtk_box_append(GTK_BOX(content), list);

    GtkListBoxRow *selected_row = NULL;
    for (guint i = 0; i < count; ++i) {
        const BornoIbusCandidateRow option = literal_only
            ? (BornoIbusCandidateRow){.text = literal_only}
            : borno_ibus_candidate_row(lookup->session, token, i);
        if (!option.text) {
            g_object_unref(content);
            return NULL;
        }
        /* Copy both borrowed ABI strings before GTK can reenter the owner.
         * Keep annotation separate so the system shapes emoji itself. */
        g_autofree gchar *text = g_strdup(option.text);
        g_autofree gchar *annotation = g_strdup(option.annotation);
        GtkWidget *row = gtk_list_box_row_new();
        unfocusable(row);
        gtk_list_box_row_set_activatable(GTK_LIST_BOX_ROW(row), FALSE);
        GtkWidget *line = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
        unfocusable(line);
        gtk_widget_set_margin_start(line, 8);
        gtk_widget_set_margin_end(line, 8);
        gtk_widget_set_margin_top(line, 4);
        gtk_widget_set_margin_bottom(line, 4);

        GtkWidget *word = label(text, annotation ? NULL : lookup->font_map, i == 0);
        gtk_box_append(GTK_BOX(line), word);
        if (annotation)
            gtk_box_append(GTK_BOX(line), label(annotation, lookup->font_map, FALSE));
        if (i == 0) {
            GtkWidget *typed = label("Typed", NULL, FALSE);
            gtk_widget_add_css_class(typed, "dim-label");
            gtk_box_append(GTK_BOX(line), typed);
        }
        gtk_list_box_row_set_child(GTK_LIST_BOX_ROW(row), line);
        gtk_list_box_append(GTK_LIST_BOX(list), row);
        if (i != 0 && lookup->selected == i)
            selected_row = GTK_LIST_BOX_ROW(row);
    }
    if (selected_row)
        gtk_list_box_select_row(GTK_LIST_BOX(list), selected_row);
    if (count > 1) {
        GtkWidget *help = label("Up / Down to choose · Enter to apply", NULL, FALSE);
        gtk_widget_add_css_class(help, "dim-label");
        gtk_widget_add_css_class(help, "caption");
        gtk_box_append(GTK_BOX(content), help);
    }
    return content;
}

static gboolean paint(BornoGtk4Lookup *lookup, const gchar *literal_only) {
    const guint64 epoch = lookup->epoch;
    const uint64_t token = lookup->view.token;
    const guint count = literal_only ? 1 : lookup->view.count;
    if (!count || count > ROW_LIMIT)
        return FALSE;
    g_autoptr(GtkWidget) widget = acquire_widget(lookup, epoch);
    GdkRectangle rect;
    if (!widget || !anchor_rect(lookup, widget, &rect)) {
        hide(lookup);
        return FALSE;
    }
    g_autoptr(GtkWidget) content = candidate_list(lookup, token, count, literal_only);
    if (!content || !same_view(lookup, epoch, token))
        return FALSE;

    if (lookup->popup && gtk_widget_get_parent(GTK_WIDGET(lookup->popup)) != widget)
        hide(lookup);
    if (!same_view(lookup, epoch, token))
        return FALSE;
    if (!lookup->popup) {
        g_autoptr(GtkPopover) created = GTK_POPOVER(g_object_ref_sink(gtk_popover_new()));
        lookup->popup = g_object_ref(created);
        GtkPopover *popup = created;
        gtk_widget_set_visible(GTK_WIDGET(popup), FALSE);
        unfocusable(GTK_WIDGET(popup));
        gtk_widget_set_name(GTK_WIDGET(popup), "borno-offline-lookup");
        gtk_popover_set_autohide(popup, FALSE);
        gtk_popover_set_has_arrow(popup, FALSE);
        gtk_popover_set_position(popup, GTK_POS_BOTTOM);
        if (same_view(lookup, epoch, token) && lookup->popup == popup)
            gtk_widget_set_parent(GTK_WIDGET(popup), widget);
    }
    if (!same_view(lookup, epoch, token) || !lookup->popup)
        return FALSE;
    g_autoptr(GtkPopover) popup = g_object_ref(lookup->popup);
    gtk_popover_set_pointing_to(popup, &rect);
    /* GTK may reenter lifecycle code while updating the anchor. */
    g_autoptr(GtkWidget) before_child = acquire_widget(lookup, epoch);
    if (!same_view(lookup, epoch, token))
        return FALSE;
    if (lookup->popup != popup || before_child != widget) {
        hide(lookup);
        return FALSE;
    }
    gtk_popover_set_child(popup, content);
    /* Recheck after GTK UI work, before exposing any candidate to a window. */
    g_autoptr(GtkWidget) still_eligible = acquire_widget(lookup, epoch);
    if (!same_view(lookup, epoch, token))
        return FALSE;
    if (lookup->popup != popup || still_eligible != widget) {
        hide(lookup);
        return FALSE;
    }
    if (gtk_widget_get_visible(GTK_WIDGET(popup)))
        gtk_popover_present(popup);
    else
        gtk_popover_popup(popup);
    if (!same_view(lookup, epoch, token) || lookup->popup != popup)
        return FALSE;
    g_autoptr(GtkWidget) after_map = acquire_widget(lookup, epoch);
    if (after_map != widget) {
        hide(lookup);
        return FALSE;
    }
    lookup->painted_token = literal_only ? 0 : token;
    return TRUE;
}

static gboolean poll_now(gpointer data);

static void queue_poll(BornoGtk4Lookup *lookup, guint interval) {
    if (lookup->disposed || !lookup->view.token)
        return;
    GSource *source = g_timeout_source_new(interval);
    g_source_set_priority(source, G_PRIORITY_DEFAULT_IDLE);
    g_source_set_callback(source, poll_now, lookup_ref(lookup), lookup_unref);
    lookup->poll = source;
    g_source_attach(source, lookup->main_context);
}

static gboolean poll_now(gpointer data) {
    BornoGtk4Lookup *lookup = data;
    g_clear_pointer(&lookup->poll, g_source_unref);
    const guint64 epoch = lookup->epoch;
    const uint64_t token = lookup->view.token;
    g_autoptr(GtkWidget) widget = acquire_widget(lookup, epoch);
    if (!widget || !token) {
        clear(lookup, TRUE, TRUE);
        return G_SOURCE_REMOVE;
    }

    const BornoIbusCandidates next = borno_ibus_candidates_poll(lookup->session, token);
    if (!next.count || next.token != token) {
        clear(lookup, FALSE, FALSE);
        return G_SOURCE_REMOVE;
    }
    const guint prior_count = lookup->view.count;
    if (lookup->view.pending && next.count > prior_count && lookup->selected > 0 &&
        lookup->selected + 1 == prior_count)
        lookup->selected = next.count - 1; /* preserve the exact emoji at the tail */
    lookup->view = next;

    const gint64 elapsed = g_get_monotonic_time() - lookup->started;
    if (next.pending && elapsed >= COLD_LIMIT) {
        /* Typed row stays visible, but there is no outstanding query, cached
         * alternative, or accepted index after the bounded cold window. */
        g_autofree gchar *literal = g_strdup(borno_ibus_candidate_row(lookup->session, token, 0).text);
        borno_ibus_candidates_invalidate(lookup->session, TRUE);
        lookup->view = (BornoIbusCandidates){.count = literal ? 1 : 0};
        lookup->selected = 0;
        if (!literal || !paint(lookup, literal))
            hide(lookup);
        return G_SOURCE_REMOVE;
    }

    if (!lookup->popup || lookup->painted_token != token || prior_count != next.count)
        paint(lookup, NULL);
    if (same_view(lookup, epoch, token) && lookup->view.pending && !lookup->poll) {
        const guint interval = elapsed < 250 * G_TIME_SPAN_MILLISECOND ? 12
            : elapsed < 2 * G_TIME_SPAN_SECOND ? 50 : 125;
        queue_poll(lookup, interval);
    }
    return G_SOURCE_REMOVE;
}

BornoGtk4Lookup *borno_gtk4_lookup_new(GtkIMContext *owner, BornoIbusSession *session,
                                      BornoGtk4LookupAcquire acquire,
                                      BornoGtk4LookupAccept accept) {
    if (!owner || !session || !acquire || !accept)
        return NULL;
    BornoGtk4Lookup *lookup = g_new0(BornoGtk4Lookup, 1);
    g_ref_count_init(&lookup->refs);
    g_weak_ref_init(&lookup->owner, G_OBJECT(owner));
    lookup->main_context = g_main_context_ref_thread_default();
    lookup->session = session;
    lookup->acquire = acquire;
    lookup->accept = accept;
    lookup->enabled = TRUE;
    lookup->emoji = TRUE;
    return lookup;
}

void borno_gtk4_lookup_set_options(BornoGtk4Lookup *lookup, gboolean enabled, gboolean emoji) {
    if (!lookup || lookup->disposed || (lookup->enabled == !!enabled && lookup->emoji == !!emoji))
        return;
    lookup_ref(lookup);
    lookup->enabled = !!enabled;
    lookup->emoji = !!emoji;
    clear(lookup, !enabled, FALSE);
    lookup_unref(lookup);
}

void borno_gtk4_lookup_set_font_map(BornoGtk4Lookup *lookup, PangoFontMap *map) {
    if (!lookup || lookup->disposed)
        return;
    g_set_object(&lookup->font_map, map);
}

void borno_gtk4_lookup_set_rect(BornoGtk4Lookup *lookup, const GdkRectangle *rect) {
    if (!lookup || lookup->disposed)
        return;
    if (lookup->popup && rect && lookup->has_rect && gdk_rectangle_equal(rect, &lookup->rect))
        return; /* GTK can announce the same candidate caret in a layout cycle. */
    lookup_ref(lookup);
    lookup->has_rect = rect != NULL;
    if (rect)
        lookup->rect = *rect;
    if (lookup->popup) {
        g_autoptr(GtkWidget) widget = acquire_widget(lookup, lookup->epoch);
        GdkRectangle area;
        if (!widget || gtk_widget_get_parent(GTK_WIDGET(lookup->popup)) != widget ||
            !anchor_rect(lookup, widget, &area)) {
            /* During a geometry-only change, drop the UI but let current
             * text regain an anchor. Unknown focus also ends the worker. */
            if (!widget)
                clear(lookup, TRUE, TRUE);
            else
                hide(lookup);
        } else {
            g_autoptr(GtkPopover) popup = g_object_ref(lookup->popup);
            /* GTK4 already presents the visible popup from this setter. */
            gtk_popover_set_pointing_to(popup, &area);
        }
    } else if (lookup->has_rect && lookup->view.token && !lookup->poll) {
        queue_poll(lookup, 1);
    }
    lookup_unref(lookup);
}

void borno_gtk4_lookup_mark(BornoGtk4Lookup *lookup, guint64 epoch, const gchar *literal) {
    if (!lookup || lookup->disposed || !lookup->enabled)
        return;
    lookup_ref(lookup);
    g_autoptr(GtkWidget) widget = acquire_widget(lookup, epoch);
    if (!widget || !literal || !*literal) {
        clear(lookup, !widget, !widget);
        lookup_unref(lookup);
        return;
    }
    /* Preserve the exact caller text before making another ABI call. */
    g_autofree gchar *expected = g_strndup(literal, 2049);
    stop_poll(lookup);
    lookup->epoch = epoch;
    lookup->selected = 0;
    lookup->view = borno_ibus_candidates_begin(lookup->session, lookup->emoji);
    const uint64_t token = lookup->view.token;
    const BornoIbusCandidateRow typed = borno_ibus_candidate_row(lookup->session, token, 0);
    if (!token || g_strcmp0(expected, typed.text) != 0) {
        clear(lookup, FALSE, FALSE);
    } else {
        lookup->started = g_get_monotonic_time();
        /* Start dictionary/emoji work from idle, not a typing callback. If
         * already visible, clear stale rows immediately without moving focus. */
        if (lookup->popup)
            paint(lookup, NULL);
        if (same_view(lookup, epoch, token) && !lookup->poll)
            queue_poll(lookup, 5);
    }
    lookup_unref(lookup);
}

gboolean borno_gtk4_lookup_key(BornoGtk4Lookup *lookup, guint64 epoch, guint keyval,
                                GdkModifierType state) {
    const GdkModifierType modified = GDK_SHIFT_MASK | GDK_CONTROL_MASK | GDK_ALT_MASK |
                                     GDK_SUPER_MASK | GDK_META_MASK | GDK_HYPER_MASK;
    if (!lookup || lookup->disposed || epoch != lookup->epoch || (state & modified) ||
        !lookup->view.token || lookup->view.count <= 1 ||
        lookup->painted_token != lookup->view.token || !lookup->popup ||
        !gtk_widget_get_mapped(GTK_WIDGET(lookup->popup)))
        return FALSE;

    lookup_ref(lookup);
    g_autoptr(GtkWidget) widget = acquire_widget(lookup, epoch);
    gboolean consumed = FALSE;
    if (!widget || gtk_widget_get_parent(GTK_WIDGET(lookup->popup)) != widget) {
        clear(lookup, TRUE, TRUE);
        lookup_unref(lookup);
        return FALSE;
    }
    switch (keyval) {
    case GDK_KEY_Down:
        lookup->selected = MIN(lookup->selected + 1, lookup->view.count - 1);
        consumed = paint(lookup, NULL);
        break;
    case GDK_KEY_Up:
        if (lookup->selected > 0) {
            lookup->selected--;
            consumed = paint(lookup, NULL);
        }
        break;
    case GDK_KEY_Escape:
        if (lookup->selected > 0) {
            clear(lookup, FALSE, FALSE);
            consumed = TRUE;
        }
        break;
    case GDK_KEY_Return:
    case GDK_KEY_KP_Enter:
        if (lookup->selected > 0) {
            g_autoptr(GtkIMContext) owner = g_weak_ref_get(&lookup->owner);
            if (owner)
                consumed = lookup->accept(owner, epoch, lookup->view.token, lookup->selected);
        }
        break;
    default:
        break; /* In particular, highlighted Space never accepts an option. */
    }
    lookup_unref(lookup);
    return consumed;
}

void borno_gtk4_lookup_reset(BornoGtk4Lookup *lookup, gboolean release_worker, gboolean forget_rect) {
    if (!lookup || lookup->disposed)
        return;
    lookup_ref(lookup);
    clear(lookup, release_worker, forget_rect);
    lookup_unref(lookup);
}

void borno_gtk4_lookup_free(BornoGtk4Lookup *lookup) {
    if (!lookup || lookup->disposed)
        return;
    lookup->disposed = TRUE;
    clear(lookup, TRUE, TRUE);
    lookup->session = NULL;
    g_weak_ref_set(&lookup->owner, NULL);
    g_clear_object(&lookup->font_map);
    lookup_unref(lookup);
}

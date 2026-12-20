#include <gio/gio.h>
#include <gtk/gtk.h>

int main(int argc, char **argv) {
    g_assert_cmpint(argc, ==, 2);
    g_assert_true(g_setenv("GSETTINGS_BACKEND", "memory", TRUE));
    g_unsetenv("GTK_IM_MODULE");
    g_unsetenv("DISPLAY");
    g_unsetenv("WAYLAND_DISPLAY");
    /* GtkIMContextSimple needs GTK's registered compose resources even
     * when this test intentionally has no graphical display. */
    (void)gtk_init_check();
    GIOExtensionPoint *point = g_io_extension_point_register("gtk-im-module");
    g_io_extension_point_set_required_type(point, GTK_TYPE_IM_CONTEXT);
    /* Exercise the same GIO loading contract as GTK, without opening a
     * display. This cannot test actual widget visibility or key dispatch. */
    GIOModule *module = g_io_module_new(argv[1]);
    g_assert_true(g_type_module_use(G_TYPE_MODULE(module)));
    g_assert_null(g_io_extension_point_get_extension_by_name(point, "borno-gtk4"));
    g_type_module_unuse(G_TYPE_MODULE(module));
    g_assert_true(g_setenv("GTK_IM_MODULE", "simple:borno-gtk4", TRUE));
    g_assert_true(g_type_module_use(G_TYPE_MODULE(module)));
    g_assert_null(g_io_extension_point_get_extension_by_name(point, "borno-gtk4"));
    g_type_module_unuse(G_TYPE_MODULE(module));
    g_assert_true(g_setenv("GTK_IM_MODULE", "borno-gtk4:simple", TRUE));
    g_assert_true(g_type_module_use(G_TYPE_MODULE(module)));
    GIOExtension *item = g_io_extension_point_get_extension_by_name(point, "borno-gtk4");
    g_assert_nonnull(item);
    GtkIMContext *context = g_object_new(g_io_extension_get_type(item), NULL);
    g_assert_true(GTK_IS_IM_CONTEXT(context));
    g_assert_true(GTK_IS_IM_CONTEXT_SIMPLE(context));
    gtk_im_context_focus_in(context);
    g_assert_false(GTK_IM_CONTEXT_GET_CLASS(context)->filter_keypress(context, NULL));
    g_autofree gchar *result = NULL;
    PangoAttrList *attrs = NULL;
    gint cursor = -1;
    gtk_im_context_get_preedit_string(context, &result, &attrs, &cursor);
    g_assert_cmpstr(result, ==, "");
    g_assert_cmpint(cursor, ==, 0);
    pango_attr_list_unref(attrs);
    gtk_im_context_focus_out(context);
    g_object_unref(context);
    g_type_module_unuse(G_TYPE_MODULE(module));
    /* GTK likewise keeps the GTypeModule object for process lifetime. */
    g_print("PASS GTK4 explicit-only GIO load and unknown-widget pass-through (no display)\n");
    return 0;
}

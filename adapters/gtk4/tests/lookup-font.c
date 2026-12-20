/* No display, user typing, font installation, or application preference I/O. */
#include "../borno_gtk4_font.h"

#include <fontconfig/fontconfig.h>
#include <pango/pangocairo.h>
#include <pango/pangofc-font.h>

#ifdef G_DISABLE_ASSERT
#error The native font test requires GLib assertions
#endif

static void expect_exact(PangoFontMap *map, PangoContext *context, const char *path,
                         gboolean emphasis) {
    g_autoptr(PangoFontDescription) desc = pango_font_description_new();
    pango_font_description_set_family(desc, "Bornomala");
    pango_font_description_set_size(desc, 16 * PANGO_SCALE);
    pango_font_description_set_weight(desc, emphasis ? PANGO_WEIGHT_BOLD : PANGO_WEIGHT_NORMAL);
    g_autoptr(PangoFont) font = pango_font_map_load_font(map, context, desc);
    g_assert_true(PANGO_IS_FC_FONT(font));
    FcPattern *pattern = pango_fc_font_get_pattern(PANGO_FC_FONT(font));
    FcChar8 *origin = NULL;
    g_assert_cmpint(FcPatternGetString(pattern, FC_FILE, 0, &origin), ==, FcResultMatch);
    g_assert_cmpstr((const char *)origin, ==, path);

    g_autoptr(PangoLayout) layout = pango_layout_new(context);
    pango_layout_set_font_description(layout, desc);
    pango_layout_set_text(layout, "আমি বাংলা লিখি।", -1);
    PangoRectangle logical;
    pango_layout_get_pixel_extents(layout, NULL, &logical);
    g_assert_cmpint(logical.width, >, 0);
    g_assert_cmpint(pango_layout_get_unknown_glyphs_count(layout), ==, 0);
}

int main(int argc, char **argv) {
    if (argc != 2 || !g_path_is_absolute(argv[1]))
        return 2;
    FcConfig *global = FcConfigGetCurrent();
    PangoFontMap *global_pango = pango_cairo_font_map_get_default();
    g_autoptr(PangoFontMap) map = borno_gtk4_bengali_font_map_new(argv[1]);
    g_assert_nonnull(map);
    g_assert_true(map != global_pango);
    g_assert_true(FcConfigGetCurrent() == global);
    g_assert_true(pango_cairo_font_map_get_default() == global_pango);
    PangoContext *context = pango_font_map_create_context(map);
    g_autofree gchar *regular = g_build_filename(argv[1], "Bornomala-Regular.ttf", NULL);
    g_autofree gchar *bold = g_build_filename(argv[1], "Bornomala-Bold.ttf", NULL);
    expect_exact(map, context, regular, FALSE);
    expect_exact(map, context, bold, TRUE);
    g_object_unref(context);
    g_assert_null(borno_gtk4_bengali_font_map_new("/not-a-packaged-font-directory"));
    g_assert_null(borno_gtk4_bengali_font_map_new("relative"));
    g_assert_true(FcConfigGetCurrent() == global);
    g_assert_true(pango_cairo_font_map_get_default() == global_pango);
    g_print("PASS private Bornomala Regular/Bold file resolution and Bengali shaping; global font maps unchanged\n");
}

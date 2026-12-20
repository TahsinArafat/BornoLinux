#include "borno_gtk4_font.h"

#include <fontconfig/fontconfig.h>
#include <pango/pangocairo.h>
#include <pango/pangofc-fontmap.h>

PangoFontMap *borno_gtk4_bengali_font_map_new(const char *directory) {
    if (!directory || !g_path_is_absolute(directory))
        return NULL;

    /* Empty private config: never borrow, replace, or augment the process's
     * current one. Only Bengali labels receive this map; the editor, UI
     * chrome, and emoji glyph labels retain their own font fallback. */
    FcConfig *config = FcConfigCreate();
    if (!config)
        return NULL;
    g_autofree gchar *regular = g_build_filename(directory, "Bornomala-Regular.ttf", NULL);
    g_autofree gchar *bold = g_build_filename(directory, "Bornomala-Bold.ttf", NULL);
    PangoFontMap *map = NULL;
    if (FcConfigAppFontAddFile(config, (const FcChar8 *)regular) &&
        FcConfigAppFontAddFile(config, (const FcChar8 *)bold)) {
        map = pango_cairo_font_map_new_for_font_type(CAIRO_FONT_TYPE_FT);
        if (map && PANGO_IS_FC_FONT_MAP(map))
            pango_fc_font_map_set_config(PANGO_FC_FONT_MAP(map), config);
        else
            g_clear_object(&map);
    }
    FcConfigDestroy(config);
    return map;
}

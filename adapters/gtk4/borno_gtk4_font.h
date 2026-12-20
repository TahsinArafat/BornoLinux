#ifndef BORNO_GTK4_FONT_H
#define BORNO_GTK4_FONT_H

#include <pango/pango.h>

/* Owned Pango map, or NULL for GTK's normal font. Pass the application's
 * trusted bundle directory containing the original licensed Regular and Bold.
 * Never installs fonts or changes the default Fontconfig/Pango font map. */
PangoFontMap *borno_gtk4_bengali_font_map_new(const char *absolute_asset_dir);

#endif

#ifndef BORNO_GTK4_LOOKUP_H
#define BORNO_GTK4_LOOKUP_H

#include <gtk/gtk.h>
#include "../shared/borno_abi.h"

typedef struct BornoGtk4Lookup BornoGtk4Lookup;

/* Called only on the IM context's GTK thread. acquire returns a new reference
 * to that epoch's exact eligible, active editor, or NULL. It must not read
 * any editor text. accept is the host's guarded commit transaction: recheck
 * editor/focus/visibility, call borno_ibus_candidate_accept, copy its result,
 * and recheck before emitting GTK commit just as for an ordinary edit. */
typedef GtkWidget *(*BornoGtk4LookupAcquire)(GtkIMContext *owner, guint64 epoch);
typedef gboolean (*BornoGtk4LookupAccept)(GtkIMContext *owner, guint64 epoch,
                                           uint64_t rust_token, guint row);

BornoGtk4Lookup *borno_gtk4_lookup_new(GtkIMContext *owner, BornoIbusSession *borrowed,
                                      BornoGtk4LookupAcquire acquire,
                                      BornoGtk4LookupAccept accept);
void borno_gtk4_lookup_set_options(BornoGtk4Lookup *, gboolean enabled, gboolean emoji);
void borno_gtk4_lookup_set_font_map(BornoGtk4Lookup *, PangoFontMap *bengali_map);
void borno_gtk4_lookup_set_rect(BornoGtk4Lookup *, const GdkRectangle *client_rect);
/* Call only after the preedit update succeeded at this exact epoch. `literal`
 * must be the owner’s current preedit, not surrounding or committed text. */
void borno_gtk4_lookup_mark(BornoGtk4Lookup *, guint64 epoch, const gchar *literal);
/* Call only from the already-gated key-press path, before normal dispatch. */
gboolean borno_gtk4_lookup_key(BornoGtk4Lookup *, guint64 epoch, guint keyval,
                                GdkModifierType state);
/* Use TRUE/TRUE on focus/client/access change. Use FALSE/FALSE for ordinary
 * commit or cancel in the same editor. Free before releasing the Rust handle. */
void borno_gtk4_lookup_reset(BornoGtk4Lookup *, gboolean release_worker, gboolean forget_rect);
void borno_gtk4_lookup_free(BornoGtk4Lookup *);

#endif

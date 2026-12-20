#ifndef BORNO_GTK4_POLICY_H
#define BORNO_GTK4_POLICY_H

#include <stdbool.h>

/* Explicit positive widget evidence, not inferred from the absence of a
 * password hint. The adapter computes this before looking at a key. */
typedef struct {
    bool module_explicitly_selected;
    bool known_native_control;
    bool text_is_visible;
    bool password_ancestor;
    bool ordinary_widget_purpose;
    bool ordinary_context_purpose;
    bool private_input;
    bool editable;
    bool actually_focused;
} BornoGtk4InputPolicy;

static inline bool borno_gtk4_allows_input(BornoGtk4InputPolicy p) {
    return p.module_explicitly_selected && p.known_native_control &&
           p.text_is_visible && !p.password_ancestor && p.ordinary_widget_purpose && p.ordinary_context_purpose && !p.private_input &&
           p.editable && p.actually_focused;
}

#endif

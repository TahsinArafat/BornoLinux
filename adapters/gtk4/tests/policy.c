#include "../borno_policy.h"
#include <assert.h>
#include <stdio.h>

int main(void) {
    unsigned int permitted = 0;
    for (unsigned int facts = 0; facts < 512; facts++) {
        const BornoGtk4InputPolicy policy = {
            .module_explicitly_selected = (facts & 256) != 0,
            .known_native_control = (facts & 1) != 0,
            .text_is_visible = (facts & 2) != 0,
            .password_ancestor = (facts & 4) != 0,
            .ordinary_widget_purpose = (facts & 8) != 0,
            .ordinary_context_purpose = (facts & 16) != 0,
            .private_input = (facts & 32) != 0,
            .editable = (facts & 64) != 0,
            .actually_focused = (facts & 128) != 0,
        };
        const bool allowed = borno_gtk4_allows_input(policy);
        permitted += allowed;
        assert(allowed == (facts == 475));
    }
    assert(permitted == 1);
    puts("PASS GTK4 fail-closed visibility policy, all 512 combinations");
}

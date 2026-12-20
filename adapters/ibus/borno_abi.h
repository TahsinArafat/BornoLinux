#ifndef BORNO_IBUS_ABI_H
#define BORNO_IBUS_ABI_H
#include <stdint.h>

typedef struct BornoIbusSession BornoIbusSession;

enum BornoIbusLayout {
    BORNO_PHONETIC, BORNO_AVRO, BORNO_KHIPRO, BORNO_NATIONAL, BORNO_PROBHAT, BORNO_LATIN
};
enum BornoIbusAction {
    BORNO_NO_EDIT, BORNO_PREEDIT, BORNO_CLEAR, BORNO_COMMIT
};
enum BornoIbusFocus {
    BORNO_INACTIVE, BORNO_EDITABLE, BORNO_PROTECTED
};
enum BornoIbusModifiers {
    BORNO_SHIFT = 1, BORNO_LEVEL3 = 2, BORNO_SHORTCUT = 4
};
typedef struct {
    uint32_t action;
    uint32_t consumed;
    /* Borrowed UTF-8 NUL-terminated until the next operation on this
     * handle. NULL for no edit or clear. C must not free this pointer. */
    const char *text;
} BornoIbusUpdate;

/* One handle per libibus engine, serial calls on the GLib main context. */
BornoIbusSession *borno_ibus_session_new(uint32_t layout);
void borno_ibus_session_free(BornoIbusSession *session);
BornoIbusUpdate borno_ibus_set_focus(BornoIbusSession *session, uint32_t focus);
BornoIbusUpdate borno_ibus_reset(BornoIbusSession *session);
BornoIbusUpdate borno_ibus_press(BornoIbusSession *session, uint32_t evdev_code,
                                uint32_t unicode_scalar, uint32_t modifiers);

#endif

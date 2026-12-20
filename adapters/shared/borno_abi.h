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

/* Transport-neutral FFI used within Direct GTK4. The historical borno_ibus
 * names do not load libibus or register an IBus source. One handle per
 * eligible editor context, always serialized by the caller. */
BornoIbusSession *borno_ibus_session_new(uint32_t layout);
void borno_ibus_session_free(BornoIbusSession *session);
BornoIbusUpdate borno_ibus_set_focus(BornoIbusSession *session, uint32_t focus);
BornoIbusUpdate borno_ibus_reset(BornoIbusSession *session);
BornoIbusUpdate borno_ibus_press(BornoIbusSession *session, uint32_t evdev_code,
                                uint32_t unicode_scalar, uint32_t modifiers);

typedef struct {
    uint64_t token;
    uint32_t count;
    uint32_t pending;
} BornoIbusCandidates;
typedef struct {
    const char *text;
    const char *annotation;
} BornoIbusCandidateRow;

/* Same serialized edit handle. A nonzero token belongs only to this
 * handle's current revision. Copy borrowed row text before any mutation. */
BornoIbusCandidates borno_ibus_candidates_begin(BornoIbusSession *, uint32_t emoji_enabled);
BornoIbusCandidates borno_ibus_candidates_poll(BornoIbusSession *, uint64_t token);
BornoIbusCandidateRow borno_ibus_candidate_row(const BornoIbusSession *, uint64_t token, uint32_t index);
BornoIbusUpdate borno_ibus_candidate_accept(BornoIbusSession *, uint64_t token, uint32_t index);
void borno_ibus_candidates_invalidate(BornoIbusSession *, uint32_t release_worker);

#endif

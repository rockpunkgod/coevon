/* Linked in the generated translation unit. Clang routes checked arithmetic
 * here before the invalid instruction executes. Abort just that case, so
 * MIN / -1, division by zero and a later valid call all produce observations. */
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <setjmp.h>
static jmp_buf coevon_recover;
static volatile int coevon_note;

#ifdef __cplusplus
extern "C" {
#endif
#define COEVON_FAULT(name, reason) \
    __attribute__((noreturn)) void __ubsan_handle_##name##_abort( \
        void *info, uintptr_t a, uintptr_t b) { longjmp(coevon_recover, reason); }
COEVON_FAULT(divrem_overflow, b == 0 ? 1 : 2)
COEVON_FAULT(add_overflow, 2)
COEVON_FAULT(sub_overflow, 2)
COEVON_FAULT(mul_overflow, 2)
COEVON_FAULT(shift_out_of_bounds, 3)
__attribute__((noreturn)) void __ubsan_handle_type_mismatch_v1_abort(void *info, uintptr_t p) {
    longjmp(coevon_recover, 4);
}
__attribute__((noreturn)) void __ubsan_handle_negate_overflow_abort(void *info, uintptr_t a) {
    longjmp(coevon_recover, 2);
}
/* Unsigned arithmetic and implicit conversions can be intentional. Retain the
 * real result with a note instead of treating every wrap as a failed test. */
#define COEVON_WRAP(name) \
    void __ubsan_handle_##name(void *info, uintptr_t a, uintptr_t b) { coevon_note=1; }
COEVON_WRAP(add_overflow)
COEVON_WRAP(sub_overflow)
COEVON_WRAP(mul_overflow)
void __ubsan_handle_negate_overflow(void *info, uintptr_t a) { coevon_note=1; }
void __ubsan_handle_implicit_conversion(void *info, uintptr_t a, uintptr_t b) { coevon_note=1; }
#ifdef __cplusplus
}
#endif
#define COEVON_RECORD(...) do { printf("\n" COEVON_MARK " %d ",coevon_id); \
    printf(__VA_ARGS__); putchar('\n'); fflush(stdout); } while(0)

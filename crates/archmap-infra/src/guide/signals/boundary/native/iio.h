/* User-space arithmetic adapter, not a device or kernel emulation. */
typedef int32_t s32;
typedef int64_t s64;
typedef uint32_t u32;
typedef uint64_t u64;
struct rescale { s32 numerator, denominator, offset; };
#define IIO_VAL_INT 1
#define IIO_VAL_INT_PLUS_MICRO 2
#define IIO_VAL_INT_PLUS_NANO 3
#define IIO_VAL_FRACTIONAL 10
#define IIO_VAL_FRACTIONAL_LOG2 11
#define NANO 1000000000LL
#define MICRO 1000000LL
#ifndef EINVAL
#define EINVAL 22
#endif
#define EOPNOTSUPP 95
#define ULL(x) x##ULL
#define fallthrough ((void)0)
#define check_mul_overflow(x,y,z) __builtin_mul_overflow(x,y,z)
#ifdef abs
#undef abs
#endif
static int coevon_abs(int n) { return n < 0 ? -n : n; }
#define abs(x) coevon_abs(x)
static s64 div_s64(s64 x,s32 y) { return x/y; }
static s64 div64_s64(s64 x,s64 y) { return x/y; }
static s64 div_s64_rem(s64 x,s32 y,s32 *r) { *r=(s32)(x%y); return x/y; }

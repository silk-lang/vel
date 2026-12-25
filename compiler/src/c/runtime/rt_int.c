/* Freestanding Silk C Runtime Support Library: RT-1 (128-bit & _BitInt integer helpers).
 *
 * Implements standard compiler-rt / libgcc 128-bit division, remainder, overflow-checked
 * multiply, 128-bit <-> IEEE 754 binary32/binary64 conversions (exact RNE / trunc), and
 * general little-endian 32-bit-limb _BitInt helpers.
 *
 * Define `SILK_RT_PREFIX(name)` before including/compiling to test alongside compiler-rt
 * without symbol collision (defaults to standard ABI symbol names).
 */

#include <stdint.h>

#ifndef SILK_RT_PREFIX
#define SILK_RT_PREFIX(name) name
#endif

__extension__ typedef unsigned __int128 silk_u128;
__extension__ typedef __int128 silk_i128;

typedef union {
  float f;
  uint32_t u;
} silk_f32_bits;

typedef union {
  double d;
  uint64_t u;
} silk_f64_bits;

static inline uint32_t silk_clz64(uint64_t x) {
  if (x == 0) return 64;
  return (uint32_t)__builtin_clzll(x);
}

static inline uint32_t silk_clz128(silk_u128 x) {
  uint64_t hi = (uint64_t)(x >> 64);
  if (hi != 0) return silk_clz64(hi);
  return 64u + silk_clz64((uint64_t)x);
}

/* ============================================================================
 * 128-bit unsigned/signed division, remainder, and overflow-checked multiply
 * ============================================================================ */

silk_u128 SILK_RT_PREFIX(__udivmodti4)(silk_u128 n, silk_u128 d, silk_u128 *rem) {
  if (d == 0) {
    if (rem) *rem = 0;
    return 0;
  }
  if (d > n) {
    if (rem) *rem = n;
    return 0;
  }
  if (d == n) {
    if (rem) *rem = 0;
    return 1;
  }
  if ((d >> 64) == 0 && (n >> 64) == 0) {
    uint64_t n64 = (uint64_t)n;
    uint64_t d64 = (uint64_t)d;
    if (rem) *rem = (silk_u128)(n64 % d64);
    return (silk_u128)(n64 / d64);
  }
  uint32_t shift = silk_clz128(d) - silk_clz128(n);
  silk_u128 denom = d << shift;
  silk_u128 quot = 0;
  silk_u128 r = n;
  for (uint32_t i = 0; i <= shift; i++) {
    quot <<= 1;
    if (r >= denom) {
      r -= denom;
      quot |= 1;
    }
    denom >>= 1;
  }
  if (rem) *rem = r;
  return quot;
}

silk_u128 SILK_RT_PREFIX(__udivti3)(silk_u128 a, silk_u128 b) {
  return SILK_RT_PREFIX(__udivmodti4)(a, b, (silk_u128 *)0);
}

silk_u128 SILK_RT_PREFIX(__umodti3)(silk_u128 a, silk_u128 b) {
  silk_u128 r = 0;
  (void)SILK_RT_PREFIX(__udivmodti4)(a, b, &r);
  return r;
}

silk_i128 SILK_RT_PREFIX(__divti3)(silk_i128 a, silk_i128 b) {
  int neg_a = a < 0;
  int neg_b = b < 0;
  silk_u128 ua = neg_a ? ((silk_u128)0 - (silk_u128)a) : (silk_u128)a;
  silk_u128 ub = neg_b ? ((silk_u128)0 - (silk_u128)b) : (silk_u128)b;
  silk_u128 q = SILK_RT_PREFIX(__udivmodti4)(ua, ub, (silk_u128 *)0);
  if (neg_a ^ neg_b) {
    return (silk_i128)((silk_u128)0 - q);
  }
  return (silk_i128)q;
}

silk_i128 SILK_RT_PREFIX(__modti3)(silk_i128 a, silk_i128 b) {
  int neg_a = a < 0;
  int neg_b = b < 0;
  silk_u128 ua = neg_a ? ((silk_u128)0 - (silk_u128)a) : (silk_u128)a;
  silk_u128 ub = neg_b ? ((silk_u128)0 - (silk_u128)b) : (silk_u128)b;
  silk_u128 r = 0;
  (void)SILK_RT_PREFIX(__udivmodti4)(ua, ub, &r);
  if (neg_a) {
    return (silk_i128)((silk_u128)0 - r);
  }
  return (silk_i128)r;
}

silk_i128 SILK_RT_PREFIX(__muloti4)(silk_i128 a, silk_i128 b, int *overflow) {
  const silk_i128 min_val = (silk_i128)((silk_u128)1 << 127);
  const silk_i128 max_val = ~min_val;
  silk_u128 prod_u = (silk_u128)a * (silk_u128)b;
  silk_i128 result = (silk_i128)prod_u;
  *overflow = 0;
  if (a == min_val) {
    if (b != 0 && b != 1) *overflow = 1;
    return result;
  }
  if (b == min_val) {
    if (a != 0 && a != 1) *overflow = 1;
    return result;
  }
  silk_i128 sa = a >> 127;
  silk_i128 sb = b >> 127;
  silk_u128 abs_a = (silk_u128)((a ^ sa) - sa);
  silk_u128 abs_b = (silk_u128)((b ^ sb) - sb);
  if (abs_a < 2 || abs_b < 2) {
    return result;
  }
  if (sa == sb) {
    if (abs_a > SILK_RT_PREFIX(__udivti3)((silk_u128)max_val, abs_b)) {
      *overflow = 1;
    }
  } else {
    silk_u128 max_neg = (silk_u128)1 << 127;
    if (abs_a > SILK_RT_PREFIX(__udivti3)(max_neg, abs_b)) {
      *overflow = 1;
    }
  }
  return result;
}

/* ============================================================================
 * 128-bit <-> IEEE 754 float (binary32) and double (binary64) conversions
 * ============================================================================ */

static float silk_u128_to_f32(silk_u128 a, uint32_t sign_bit) {
  silk_f32_bits out;
  if (a == 0) {
    out.u = 0;
    return out.f;
  }
  uint32_t msb = 127u - silk_clz128(a);
  uint32_t exp = msb + 127u;
  uint32_t mant;
  if (msb <= 23u) {
    mant = (uint32_t)(a << (23u - msb)) & 0x7FFFFFu;
  } else {
    uint32_t shift = msb - 23u;
    uint32_t truncated = (uint32_t)(a >> shift);
    silk_u128 rem = a & (((silk_u128)1 << shift) - 1u);
    silk_u128 half = (silk_u128)1 << (shift - 1u);
    if (rem > half || (rem == half && (truncated & 1u) != 0u)) {
      truncated += 1u;
      if (truncated == (1u << 24)) {
        truncated >>= 1;
        exp += 1u;
      }
    }
    mant = truncated & 0x7FFFFFu;
  }
  out.u = sign_bit | (exp << 23) | mant;
  return out.f;
}

static double silk_u128_to_f64(silk_u128 a, uint64_t sign_bit) {
  silk_f64_bits out;
  if (a == 0) {
    out.u = 0;
    return out.d;
  }
  uint32_t msb = 127u - silk_clz128(a);
  uint64_t exp = (uint64_t)(msb + 1023u);
  uint64_t mant;
  if (msb <= 52u) {
    mant = (uint64_t)(a << (52u - msb)) & 0x000FFFFFFFFFFFFFULL;
  } else {
    uint32_t shift = msb - 52u;
    uint64_t truncated = (uint64_t)(a >> shift);
    silk_u128 rem = a & (((silk_u128)1 << shift) - 1u);
    silk_u128 half = (silk_u128)1 << (shift - 1u);
    if (rem > half || (rem == half && (truncated & 1ULL) != 0ULL)) {
      truncated += 1ULL;
      if (truncated == (1ULL << 53)) {
        truncated >>= 1;
        exp += 1ULL;
      }
    }
    mant = truncated & 0x000FFFFFFFFFFFFFULL;
  }
  out.u = sign_bit | (exp << 52) | mant;
  return out.d;
}

float SILK_RT_PREFIX(__floatuntisf)(silk_u128 a) {
  return silk_u128_to_f32(a, 0u);
}

float SILK_RT_PREFIX(__floattisf)(silk_i128 a) {
  if (a < 0) {
    return silk_u128_to_f32((silk_u128)0 - (silk_u128)a, 0x80000000u);
  }
  return silk_u128_to_f32((silk_u128)a, 0u);
}

double SILK_RT_PREFIX(__floatuntidf)(silk_u128 a) {
  return silk_u128_to_f64(a, 0ULL);
}

double SILK_RT_PREFIX(__floattidf)(silk_i128 a) {
  if (a < 0) {
    return silk_u128_to_f64((silk_u128)0 - (silk_u128)a, 0x8000000000000000ULL);
  }
  return silk_u128_to_f64((silk_u128)a, 0ULL);
}

silk_u128 SILK_RT_PREFIX(__fixunssfti)(float a) {
  silk_f32_bits in;
  in.f = a;
  if ((in.u & 0x80000000u) != 0u) return 0;
  int32_t exp = (int32_t)((in.u >> 23) & 0xFFu) - 127;
  if (exp < 0) return 0;
  if (exp >= 128) return ~(silk_u128)0;
  silk_u128 sig = (silk_u128)((in.u & 0x7FFFFFu) | 0x800000u);
  if (exp < 23) return sig >> (uint32_t)(23 - exp);
  return sig << (uint32_t)(exp - 23);
}

silk_i128 SILK_RT_PREFIX(__fixsfti)(float a) {
  silk_f32_bits in;
  in.f = a;
  int neg = (in.u & 0x80000000u) != 0u;
  int32_t exp = (int32_t)((in.u >> 23) & 0xFFu) - 127;
  if (exp < 0) return 0;
  if (exp >= 127) {
    silk_i128 min_val = (silk_i128)((silk_u128)1 << 127);
    return neg ? min_val : ~min_val;
  }
  silk_u128 sig = (silk_u128)((in.u & 0x7FFFFFu) | 0x800000u);
  silk_u128 mag = (exp < 23) ? (sig >> (uint32_t)(23 - exp)) : (sig << (uint32_t)(exp - 23));
  return neg ? (silk_i128)((silk_u128)0 - mag) : (silk_i128)mag;
}

silk_u128 SILK_RT_PREFIX(__fixunsdfti)(double a) {
  silk_f64_bits in;
  in.d = a;
  if ((in.u & 0x8000000000000000ULL) != 0ULL) return 0;
  int32_t exp = (int32_t)((in.u >> 52) & 0x7FFu) - 1023;
  if (exp < 0) return 0;
  if (exp >= 128) return ~(silk_u128)0;
  silk_u128 sig = (silk_u128)((in.u & 0x000FFFFFFFFFFFFFULL) | 0x0010000000000000ULL);
  if (exp < 52) return sig >> (uint32_t)(52 - exp);
  return sig << (uint32_t)(exp - 52);
}

silk_i128 SILK_RT_PREFIX(__fixdfti)(double a) {
  silk_f64_bits in;
  in.d = a;
  int neg = (in.u & 0x8000000000000000ULL) != 0ULL;
  int32_t exp = (int32_t)((in.u >> 52) & 0x7FFu) - 1023;
  if (exp < 0) return 0;
  if (exp >= 127) {
    silk_i128 min_val = (silk_i128)((silk_u128)1 << 127);
    return neg ? min_val : ~min_val;
  }
  silk_u128 sig = (silk_u128)((in.u & 0x000FFFFFFFFFFFFFULL) | 0x0010000000000000ULL);
  silk_u128 mag = (exp < 52) ? (sig >> (uint32_t)(52 - exp)) : (sig << (uint32_t)(exp - 52));
  return neg ? (silk_i128)((silk_u128)0 - mag) : (silk_i128)mag;
}

/* ============================================================================
 * General _BitInt(N) little-endian 32-bit-limb helpers (mul, udivmod, sdivmod, shifts)
 * ============================================================================ */

static inline uint32_t silk_limbs(uint32_t bits) {
  return (bits + 31u) >> 5;
}

static inline uint32_t silk_top_mask(uint32_t bits) {
  uint32_t rem = bits & 31u;
  return rem == 0u ? 0xFFFFFFFFu : ((1u << rem) - 1u);
}

static inline void silk_mask_top(uint32_t *limbs, uint32_t bits) {
  uint32_t n = silk_limbs(bits);
  if (n > 0u) limbs[n - 1u] &= silk_top_mask(bits);
}

static inline int silk_bit_get(const uint32_t *limbs, uint32_t bit) {
  return (int)((limbs[bit >> 5] >> (bit & 31u)) & 1u);
}

static inline void silk_bit_set(uint32_t *limbs, uint32_t bit) {
  limbs[bit >> 5] |= (1u << (bit & 31u));
}

static int silk_u_cmp(const uint32_t *a, const uint32_t *b, uint32_t n) {
  for (uint32_t i = n; i > 0u; i--) {
    uint32_t idx = i - 1u;
    if (a[idx] < b[idx]) return -1;
    if (a[idx] > b[idx]) return 1;
  }
  return 0;
}

static void silk_u_sub(uint32_t *dst, const uint32_t *b, uint32_t n) {
  uint64_t borrow = 0;
  for (uint32_t i = 0; i < n; i++) {
    uint64_t ai = (uint64_t)dst[i];
    uint64_t bi = (uint64_t)b[i] + borrow;
    if (ai < bi) {
      dst[i] = (uint32_t)((ai + (1ULL << 32)) - bi);
      borrow = 1;
    } else {
      dst[i] = (uint32_t)(ai - bi);
      borrow = 0;
    }
  }
}

static void silk_u_neg(uint32_t *dst, const uint32_t *src, uint32_t bits) {
  uint32_t n = silk_limbs(bits);
  uint64_t carry = 1;
  for (uint32_t i = 0; i < n; i++) {
    uint64_t v = (uint64_t)(~src[i]) + carry;
    dst[i] = (uint32_t)v;
    carry = v >> 32;
  }
  silk_mask_top(dst, bits);
}

void SILK_RT_PREFIX(__silk_bitint_mul)(
    uint32_t *dst, const uint32_t *a, const uint32_t *b, uint32_t bits) {
  uint32_t n = silk_limbs(bits);
  for (uint32_t i = 0; i < n; i++) dst[i] = 0u;
  for (uint32_t i = 0; i < n; i++) {
    uint64_t carry = 0;
    for (uint32_t j = 0; j + i < n; j++) {
      uint64_t cur = (uint64_t)dst[i + j] + (uint64_t)a[i] * (uint64_t)b[j] + carry;
      dst[i + j] = (uint32_t)cur;
      carry = cur >> 32;
    }
  }
  silk_mask_top(dst, bits);
}

void SILK_RT_PREFIX(__silk_bitint_shl)(
    uint32_t *dst, const uint32_t *a, uint32_t shift, uint32_t bits) {
  uint32_t n = silk_limbs(bits);
  for (uint32_t i = 0; i < n; i++) dst[i] = 0u;
  if (shift >= bits) return;
  uint32_t word_shift = shift >> 5;
  uint32_t bit_shift = shift & 31u;
  for (uint32_t i = n; i > 0u; i--) {
    uint32_t idx = i - 1u;
    if (idx < word_shift) continue;
    uint32_t src_i = idx - word_shift;
    uint32_t val = a[src_i] << bit_shift;
    if (bit_shift != 0u && src_i > 0u) {
      val |= a[src_i - 1u] >> (32u - bit_shift);
    }
    dst[idx] = val;
  }
  silk_mask_top(dst, bits);
}

void SILK_RT_PREFIX(__silk_bitint_lshr)(
    uint32_t *dst, const uint32_t *a, uint32_t shift, uint32_t bits) {
  uint32_t n = silk_limbs(bits);
  uint32_t top = silk_top_mask(bits);
  for (uint32_t i = 0; i < n; i++) dst[i] = 0u;
  if (shift >= bits) return;
  uint32_t word_shift = shift >> 5;
  uint32_t bit_shift = shift & 31u;
  for (uint32_t i = 0; i + word_shift < n; i++) {
    uint32_t lo = a[i + word_shift];
    if (i + word_shift == n - 1u) lo &= top;
    uint32_t val = lo >> bit_shift;
    if (bit_shift != 0u && i + word_shift + 1u < n) {
      uint32_t hi = a[i + word_shift + 1u];
      if (i + word_shift + 1u == n - 1u) hi &= top;
      val |= hi << (32u - bit_shift);
    }
    dst[i] = val;
  }
  silk_mask_top(dst, bits);
}

void SILK_RT_PREFIX(__silk_bitint_ashr)(
    uint32_t *dst, const uint32_t *a, uint32_t shift, uint32_t bits) {
  uint32_t n = silk_limbs(bits);
  int neg = bits > 0u && silk_bit_get(a, bits - 1u);
  if (shift >= bits) {
    uint32_t fill = neg ? 0xFFFFFFFFu : 0u;
    for (uint32_t i = 0; i < n; i++) dst[i] = fill;
    silk_mask_top(dst, bits);
    return;
  }
  SILK_RT_PREFIX(__silk_bitint_lshr)(dst, a, shift, bits);
  if (neg && shift > 0u) {
    for (uint32_t b = bits - shift; b < bits; b++) {
      silk_bit_set(dst, b);
    }
  }
  silk_mask_top(dst, bits);
}

void SILK_RT_PREFIX(__silk_bitint_udivmod)(
    uint32_t *q, uint32_t *r, const uint32_t *a, const uint32_t *b, uint32_t bits) {
  uint32_t n = silk_limbs(bits);
  uint32_t b_masked[64];
  uint32_t rem[64];
  uint32_t quot[64];
  for (uint32_t i = 0; i < n; i++) {
    b_masked[i] = b[i];
    rem[i] = 0u;
    quot[i] = 0u;
  }
  silk_mask_top(b_masked, bits);
  int b_zero = 1;
  for (uint32_t i = 0; i < n; i++) {
    if (b_masked[i] != 0u) { b_zero = 0; break; }
  }
  if (!b_zero) {
    for (uint32_t bit = bits; bit > 0u; bit--) {
      uint32_t bidx = bit - 1u;
      /* rem = (rem << 1) | bit(a, bidx) */
      uint32_t carry = (uint32_t)silk_bit_get(a, bidx);
      for (uint32_t i = 0; i < n; i++) {
        uint32_t next_carry = rem[i] >> 31;
        rem[i] = (rem[i] << 1) | carry;
        carry = next_carry;
      }
      if (silk_u_cmp(rem, b_masked, n) >= 0) {
        silk_u_sub(rem, b_masked, n);
        silk_bit_set(quot, bidx);
      }
    }
  }
  silk_mask_top(quot, bits);
  silk_mask_top(rem, bits);
  if (q) { for (uint32_t i = 0; i < n; i++) q[i] = quot[i]; }
  if (r) { for (uint32_t i = 0; i < n; i++) r[i] = rem[i]; }
}

void SILK_RT_PREFIX(__silk_bitint_sdivmod)(
    uint32_t *q, uint32_t *r, const uint32_t *a, const uint32_t *b, uint32_t bits) {
  uint32_t n = silk_limbs(bits);
  int neg_a = bits > 0u && silk_bit_get(a, bits - 1u);
  int neg_b = bits > 0u && silk_bit_get(b, bits - 1u);
  uint32_t ua[64], ub[64], uq[64], ur[64];
  if (neg_a) silk_u_neg(ua, a, bits); else { for (uint32_t i = 0; i < n; i++) ua[i] = a[i]; silk_mask_top(ua, bits); }
  if (neg_b) silk_u_neg(ub, b, bits); else { for (uint32_t i = 0; i < n; i++) ub[i] = b[i]; silk_mask_top(ub, bits); }
  SILK_RT_PREFIX(__silk_bitint_udivmod)(uq, ur, ua, ub, bits);
  if (q) {
    if (neg_a ^ neg_b) silk_u_neg(q, uq, bits);
    else { for (uint32_t i = 0; i < n; i++) q[i] = uq[i]; }
  }
  if (r) {
    if (neg_a) silk_u_neg(r, ur, bits);
    else { for (uint32_t i = 0; i < n; i++) r[i] = ur[i]; }
  }
}

/* The magnitude of `a`, whose limbs are all in `out`. Returns whether `a` is negative. */
static int silk_magnitude(uint32_t *out, const uint32_t *a, uint32_t bits, int32_t is_signed) {
  if (is_signed && silk_bit_get(a, bits - 1u)) {
    silk_u_neg(out, a, bits);
    return 1;
  }
  for (uint32_t i = 0; i < silk_limbs(bits); i++) out[i] = a[i];
  silk_mask_top(out, bits);
  return 0;
}

/* Converts `a` to a binary128 number (low word first) of at most `precision` significant bits,
 * rounded to even, which the narrower type then holds exactly or not at all. */
void SILK_RT_PREFIX(__silk_bitint_to_real)(
    uint64_t *out, const uint32_t *a, uint32_t bits, int32_t is_signed, uint32_t precision) {
  uint32_t m[64];
  uint64_t sign = silk_magnitude(m, a, bits, is_signed) ? 1ULL << 63 : 0;
  uint32_t length = bits;
  while (length > 0u && !silk_bit_get(m, length - 1u)) length--;
  out[0] = 0;
  out[1] = sign;
  if (length == 0u) return;
  silk_u128 top = 0;
  for (uint32_t i = 0; i < precision; i++) {
    top = (top << 1) | (silk_u128)(i < length ? silk_bit_get(m, length - 1u - i) : 0);
  }
  if (length > precision) {
    uint32_t below = length - precision;
    int more = 0;
    for (uint32_t i = 0; i + 1u < below; i++) more |= silk_bit_get(m, i);
    if (silk_bit_get(m, below - 1u) && (more || (top & 1u))) top++;
    if (top >> precision) {
      top >>= 1;
      length++;
    }
  }
  top <<= 113u - precision;
  out[0] = (uint64_t)top;
  out[1] = sign | ((uint64_t)(16382u + length) << 48) | ((uint64_t)(top >> 64) & 0xffffffffffffULL);
}

/* Converts a finite binary128 number to an integer of `bits` bits, discarding its fraction. */
void SILK_RT_PREFIX(__silk_bitint_from_real)(uint32_t *dst, const uint64_t *in, uint32_t bits) {
  uint32_t n = silk_limbs(bits);
  int32_t shift = (int32_t)((in[1] >> 48) & 0x7fffu) - 16383 - 112;
  silk_u128 m = ((silk_u128)((in[1] & 0xffffffffffffULL) | (1ULL << 48)) << 64) | in[0];
  for (uint32_t i = 0; i < n; i++) dst[i] = 0u;
  for (int32_t i = shift < 0 ? -shift : 0; i < 113 && i + shift < (int32_t)bits; i++) {
    if ((m >> i) & 1u) silk_bit_set(dst, (uint32_t)(i + shift));
  }
  if (in[1] >> 63) silk_u_neg(dst, dst, bits);
}

static uint32_t silk_u_divide_by_10(uint32_t *m, uint32_t n) {
  uint64_t rem = 0;
  for (uint32_t i = n; i > 0u; i--) {
    uint64_t cur = (rem << 32) | m[i - 1u];
    m[i - 1u] = (uint32_t)(cur / 10u);
    rem = cur % 10u;
  }
  return (uint32_t)rem;
}

/* Converts `a` to a decimal128 number (low word first) of at most `digits` digits, rounded to even. */
void SILK_RT_PREFIX(__silk_bitint_to_decimal)(
    uint64_t *out, const uint32_t *a, uint32_t bits, int32_t is_signed, uint32_t digits) {
  uint32_t m[64];
  uint32_t n = silk_limbs(bits);
  uint64_t sign = silk_magnitude(m, a, bits, is_signed) ? 1ULL << 63 : 0;
  silk_u128 limit = 1;
  for (uint32_t i = 0; i < digits; i++) limit *= 10u;
  uint64_t exponent = 6176;
  uint32_t last = 0;
  int more = 0;
  silk_u128 c = 0;
  for (;;) {
    int is_wide = 0;
    for (uint32_t i = 4; i < n; i++) is_wide |= m[i] != 0u;
    c = 0;
    for (uint32_t i = n < 4u ? n : 4u; i > 0u; i--) c = (c << 32) | m[i - 1u];
    if (!is_wide && c < limit) break;
    more |= last != 0u;
    last = silk_u_divide_by_10(m, n);
    exponent++;
  }
  if (last > 5u || (last == 5u && (more || (c & 1u)))) c++;
  if (c == limit) {
    c = limit / 10u;
    exponent++;
  }
  out[0] = (uint64_t)c;
  out[1] = sign | (exponent << 49) | (uint64_t)(c >> 64);
}

/* Converts a finite decimal128 number to an integer of `bits` bits, discarding its fraction. */
void SILK_RT_PREFIX(__silk_bitint_from_decimal)(uint32_t *dst, const uint64_t *in, uint32_t bits) {
  uint32_t n = silk_limbs(bits);
  silk_u128 c = ((silk_u128)(in[1] & 0x1ffffffffffffULL) << 64) | in[0];
  int32_t exponent = (int32_t)((in[1] >> 49) & 0x3fffu) - 6176;
  if (((in[1] >> 61) & 3u) == 3u) c = 0;
  for (; exponent < 0 && c != 0; exponent++) c /= 10u;
  for (uint32_t i = 0; i < n; i++) dst[i] = i < 4u ? (uint32_t)(c >> (32u * i)) : 0u;
  for (; exponent > 0 && c != 0; exponent--) {
    uint64_t carry = 0;
    for (uint32_t i = 0; i < n; i++) {
      carry += (uint64_t)dst[i] * 10u;
      dst[i] = (uint32_t)carry;
      carry >>= 32;
    }
  }
  silk_mask_top(dst, bits);
  if (in[1] >> 63) silk_u_neg(dst, dst, bits);
}

// For long_double.rs. Rust can't take or give a `long double`, which lives on the stack of the x87, so all of it goes by address.
#include <math.h>
#include <stdbool.h>
#include <stdint.h>

typedef long double f80;

void rt_f80_from_f64(f80 *to, double x) { *to = x; }
void rt_f80_from_i64(f80 *to, int64_t x) { *to = x; }
void rt_f80_from_u64(f80 *to, uint64_t x) { *to = x; }
double rt_f80_to_f64(const f80 *x) { return *x; }
float rt_f80_to_f32(const f80 *x) { return *x; }
int64_t rt_f80_to_i64(const f80 *x) { return *x; }
uint64_t rt_f80_to_u64(const f80 *x) { return *x; }

void rt_f80_add(f80 *to, const f80 *x, const f80 *y) { *to = *x + *y; }
void rt_f80_sub(f80 *to, const f80 *x, const f80 *y) { *to = *x - *y; }
void rt_f80_mul(f80 *to, const f80 *x, const f80 *y) { *to = *x * *y; }
void rt_f80_div(f80 *to, const f80 *x, const f80 *y) { *to = *x / *y; }
void rt_f80_pow(f80 *to, const f80 *x, const f80 *y) { *to = powl(*x, *y); }

// 0: less, 1: equal, 2: greater, 3: one of them is not a number.
int32_t rt_f80_compare(const f80 *x, const f80 *y) { return *x < *y ? 0 : *x == *y ? 1 : *x > *y ? 2 : 3; }

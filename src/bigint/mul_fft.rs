// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/mul-fft.cc

use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, UniquePtrArrayArray, make_unique_for_overwrite};
use crate::src::bigint::bigint::{
    DIGIT_BITS, Digits, FFT_INNER_THRESHOLD, LOG2_DIGIT_BITS, PlatformDeleter, RWDigits, bit_length, digit_add2,
    digit_add3, digit_sub, digit_sub2,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits};
use crate::src::bigint::util::{count_trailing_zeros, round_up};
use crate::src::bigint::vector_arithmetic::add_and_return_overflow;
use rt::{Place as _, Ptr, Text as _};

// FFT-based multiplication, due to Schönhage and Strassen.
// This implementation mostly follows the description given in:
// Christoph Lüders: Fast Multiplication of Large Integers,
// http://arxiv.org/abs/1503.04955

//
// Part 1: Functions for "mod F_n" arithmetic.
// F_n is of the shape 2^K + 1, and for convenience we use K to count the
// number of digits rather than the number of bits, so F_n (or K) are implicit
// and deduced from the length {len} of the digits array.

/// Helper function for {mod_fn} below.
pub unsafe fn mod_fn_helper(x: Ptr<usize>, len: u32, high: isize) {
    if high > 0 {
        let mut borrow = high as usize;
        *x.offset(len.wrapping_sub(1) as isize).m() = 0;
        for i in 0..len {
            *x.offset(i as isize).m() = digit_sub(*x.offset(i as isize), borrow, borrow.p());
            if borrow == 0 {
                break;
            }
        }
    } else {
        let mut carry = high.wrapping_neg() as usize;
        *x.offset(len.wrapping_sub(1) as isize).m() = 0;
        for i in 0..len {
            *x.offset(i as isize).m() = digit_add2(*x.offset(i as isize), carry, carry.p());
            if carry == 0 {
                break;
            }
        }
    }
}

/// {x} := {x} mod F_n, assuming that {x} is "slightly" larger than F_n (e.g.
/// after addition of two numbers that were mod-F_n-normalized before).
pub unsafe fn mod_fn(x: Ptr<usize>, len: u32) {
    let k = len.wrapping_sub(1);
    let mut high = *x.offset(k as isize) as isize;
    if high == 0 {
        return;
    }
    mod_fn_helper(x, len, high);
    high = *x.offset(k as isize) as isize;
    if high == 0 {
        return;
    }
    mod_fn_helper(x, len, high);
    high = *x.offset(k as isize) as isize;
    if high == -1 {
        mod_fn_helper(x, len, high);
    }
}

/// {dest} := {src} mod F_n, assuming that {src} is about twice as long as F_n
/// (e.g. after multiplication of two numbers that were mod-F_n-normalized
/// before).
/// {len} is length of {dest}; {src} is twice as long.
pub unsafe fn mod_fn_double_width(dest: Ptr<usize>, src: Ptr<usize>, len: u32) {
    let k = len.wrapping_sub(1);
    let mut borrow: usize = 0;
    for i in 0..k {
        *dest.offset(i as isize).m() =
            digit_sub2(*src.offset(i as isize), *src.offset(i.wrapping_add(k) as isize), borrow, borrow.p());
    }
    *dest.offset(k as isize).m() = digit_sub2(0, *src.offset(2u32.wrapping_mul(k) as isize), borrow, borrow.p());
    // {borrow} may be non-zero here, that's OK as {mod_fn} will take care of it.
    mod_fn(dest, len);
}

/// Sets {sum} := {a} + {b} and {diff} := {a} - {b}, which is more efficient
/// than computing sum and difference separately. Applies "mod F_n" normalization
/// to both results.
pub unsafe fn sum_diff(sum: Ptr<usize>, diff: Ptr<usize>, a: Ptr<usize>, b: Ptr<usize>, len: u32) {
    let mut carry: usize = 0;
    let mut borrow: usize = 0;
    for i in 0..len {
        // Read both values first, because inputs and outputs can overlap.
        let ai = *a.offset(i as isize);
        let bi = *b.offset(i as isize);
        *sum.offset(i as isize).m() = digit_add3(ai, bi, carry, carry.p());
        *diff.offset(i as isize).m() = digit_sub2(ai, bi, borrow, borrow.p());
    }
    mod_fn(sum, len);
    mod_fn(diff, len);
}

/// {result} := ({input} << shift) mod F_n, where shift >= K.
pub unsafe fn shift_mod_fn_large(result: Ptr<usize>, input: Ptr<usize>, mut digit_shift: u32, bits_shift: i32, k: u32) {
    // If {digit_shift} is greater than K, we use the following transformation
    // (where, since everything is mod 2^K + 1, we are allowed to add or
    // subtract any multiple of 2^K + 1 at any time):
    //      x * 2^{K+m}   mod 2^K + 1
    //   == x * 2^K * 2^m - (2^K + 1)*(x * 2^m)   mod 2^K + 1
    //   == x * 2^K * 2^m - x * 2^K * 2^m - x * 2^m   mod 2^K + 1
    //   == -x * 2^m   mod 2^K + 1
    // So the flow is the same as for m < K, but we invert the subtraction's
    // operands. In order to avoid underflow, we virtually initialize the
    // result to 2^K + 1:
    //   input  =  [ iK ][iK-1] ....  .... [ i1 ][ i0 ]
    //   result =  [   1][0000] ....  .... [0000][0001]
    //            +                  [ iK ] .... [ iX ]
    //            -      [iX-1] .... [ i0 ]
    digit_shift = digit_shift.wrapping_sub(k);
    let mut borrow: usize = 0;
    if bits_shift == 0 {
        let mut carry: usize = 1;
        for i in 0..digit_shift {
            *result.offset(i as isize).m() =
                digit_add2(*input.offset(i.wrapping_add(k).wrapping_sub(digit_shift) as isize), carry, carry.p());
        }
        *result.offset(digit_shift as isize).m() =
            digit_sub((*input.offset(k as isize)).wrapping_add(carry), *input.add(0), borrow.p());
        for i in digit_shift.wrapping_add(1)..k {
            let mut d = *input.offset(i.wrapping_sub(digit_shift) as isize);
            *result.offset(i as isize).m() = digit_sub2(0, d, borrow, borrow.p());
        }
    } else {
        let mut add_carry: usize = 1;
        let mut input_carry = (*input.offset(k.wrapping_sub(digit_shift).wrapping_sub(1) as isize))
            .wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        for i in 0..digit_shift {
            let mut d = *input.offset(i.wrapping_add(k).wrapping_sub(digit_shift) as isize);
            let summand = d.wrapping_shl(bits_shift as u32) | input_carry;
            *result.offset(i as isize).m() = digit_add2(summand, add_carry, add_carry.p());
            input_carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        }
        // result[digit_shift] = (add_carry + iK_part) - i0_part
        let mut d = *input.offset(k as isize);
        let i_k_part = d.wrapping_shl(bits_shift as u32) | input_carry;
        let mut i_k_carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        let sum = digit_add2(add_carry, i_k_part, add_carry.p());
        // {iK_carry} is less than a full digit, so we can merge {add_carry}
        // into it without overflow.
        i_k_carry = i_k_carry.wrapping_add(add_carry);
        d = *input.add(0);
        let i0_part = d.wrapping_shl(bits_shift as u32);
        *result.offset(digit_shift as isize).m() = digit_sub(sum, i0_part, borrow.p());
        input_carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        if digit_shift.wrapping_add(1) < k {
            d = *input.add(1);
            let subtrahend = d.wrapping_shl(bits_shift as u32) | input_carry;
            *result.offset(digit_shift.wrapping_add(1) as isize).m() =
                digit_sub2(i_k_carry, subtrahend, borrow, borrow.p());
            input_carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        }
        for i in digit_shift.wrapping_add(2)..k {
            let mut d = *input.offset(i.wrapping_sub(digit_shift) as isize);
            let subtrahend = d.wrapping_shl(bits_shift as u32) | input_carry;
            *result.offset(i as isize).m() = digit_sub2(0, subtrahend, borrow, borrow.p());
            input_carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        }
    }
    // The virtual 1 in result[K] should be eliminated by {borrow}. If there
    // is no borrow, then the virtual initialization was too much. Subtract
    // 2^K + 1.
    *result.offset(k as isize).m() = 0;
    if borrow != 1 {
        borrow = 1;
        for i in 0..k {
            *result.offset(i as isize).m() = digit_sub(*result.offset(i as isize), borrow, borrow.p());
            if borrow == 0 {
                break;
            }
        }
        if borrow != 0 {
            // The result must be 2^K.
            for i in 0..k {
                *result.offset(i as isize).m() = 0;
            }
            *result.offset(k as isize).m() = 1;
        }
    }
}

/// Sets {result} := {input} * 2^{power_of_two} mod 2^{K} + 1.
/// This function is highly relevant for overall performance.
pub unsafe fn shift_mod_fn(result: Ptr<usize>, input: Ptr<usize>, power_of_two: i32, k: u32, zero_above: u32) {
    // The modulo-reduction amounts to a subtraction, which we combine
    // with the shift as follows:
    //   input  =  [ iK ][iK-1] ....  .... [ i1 ][ i0 ]
    //   result =        [iX-1] .... [ i0 ] <---------- shift by {power_of_two}
    //            -                  [ iK ] .... [ iX ]
    // where "X" is the index "K - digit_shift".
    let mut digit_shift = (power_of_two / DIGIT_BITS) as u32;
    let bits_shift = power_of_two % DIGIT_BITS;
    // By an analogous construction to the "digit_shift >= K" case,
    // it turns out that:
    //    x * 2^{2K+m} == x * 2^m   mod 2^K + 1.
    while digit_shift >= 2u32.wrapping_mul(k) {
        digit_shift = digit_shift.wrapping_sub(2u32.wrapping_mul(k)); // Faster than '%'!
    }
    if digit_shift >= k {
        shift_mod_fn_large(result, input, digit_shift, bits_shift, k);
        return;
    }
    let mut borrow: usize = 0;
    if bits_shift == 0 {
        // We do a single pass over {input}, starting by copying digits [i1] to
        // [iX-1] to result indices digit_shift+1 to K-1.
        let mut i: u32 = 1;
        // Read input digits unless we know they are zero.
        let mut cap = k.wrapping_sub(digit_shift).min(zero_above);
        while i < cap {
            *result.offset(i.wrapping_add(digit_shift) as isize).m() = *input.offset(i as isize);
            i += 1;
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        while i < k.wrapping_sub(digit_shift) {
            *result.offset(i.wrapping_add(digit_shift) as isize).m() = 0;
            i += 1;
        }
        // Second phase: subtract input digits [iX] to [iK] from (virtually) zero-
        // initialized result indices 0 to digit_shift-1.
        cap = k.min(zero_above);
        while i < cap {
            let d = *input.offset(i as isize);
            *result.offset(i.wrapping_sub(k).wrapping_add(digit_shift) as isize).m() =
                digit_sub2(0, d, borrow, borrow.p());
            i += 1;
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        while i < k {
            *result.offset(i.wrapping_sub(k).wrapping_add(digit_shift) as isize).m() = digit_sub(0, borrow, borrow.p());
            i += 1;
        }
        // Last step: subtract [iK] from [i0] and store at result index digit_shift.
        *result.offset(digit_shift as isize).m() =
            digit_sub2(*input.add(0), *input.offset(k as isize), borrow, borrow.p());
    } else {
        // Same flow as before, but taking bits_shift != 0 into account.
        // First phase: result indices digit_shift+1 to K.
        let mut carry: usize = 0;
        let mut i: u32 = 0;
        // Read input digits unless we know they are zero.
        let mut cap = k.wrapping_sub(digit_shift).min(zero_above);
        while i < cap {
            let d = *input.offset(i as isize);
            *result.offset(i.wrapping_add(digit_shift) as isize).m() = d.wrapping_shl(bits_shift as u32) | carry;
            carry = d.wrapping_shr((DIGIT_BITS - bits_shift) as u32);
            i += 1;
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        while i < k.wrapping_sub(digit_shift) {
            *result.offset(i.wrapping_add(digit_shift) as isize).m() = carry;
            carry = 0;
            i += 1;
        }
        // Second phase: result indices 0 to digit_shift - 1.
        cap = k.min(zero_above);
        while i < cap {
            let d = *input.offset(i as isize);
            *result.offset(i.wrapping_sub(k).wrapping_add(digit_shift) as isize).m() =
                digit_sub2(0, d.wrapping_shl(bits_shift as u32) | carry, borrow, borrow.p());
            carry = d.wrapping_shr((DIGIT_BITS - bits_shift) as u32);
            i += 1;
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        if i < k {
            *result.offset(i.wrapping_sub(k).wrapping_add(digit_shift) as isize).m() =
                digit_sub2(0, carry, borrow, borrow.p());
            carry = 0;
            i += 1;
        }
        while i < k {
            *result.offset(i.wrapping_sub(k).wrapping_add(digit_shift) as isize).m() = digit_sub(0, borrow, borrow.p());
            i += 1;
        }
        // Last step: compute result[digit_shift].
        let d = *input.offset(k as isize);
        *result.offset(digit_shift as isize).m() = digit_sub2(
            *result.offset(digit_shift as isize),
            d.wrapping_shl(bits_shift as u32) | carry,
            borrow,
            borrow.p(),
        );
        // No carry left.
    }
    *result.offset(k as isize).m() = 0;
    let mut i = digit_shift + 1;
    while i <= k && borrow > 0 {
        *result.offset(i as isize).m() = digit_sub(*result.offset(i as isize), borrow, borrow.p());
        i = i.wrapping_add(1);
    }
    if borrow > 0 {
        // Underflow means we subtracted too much. Add 2^K + 1.
        let mut carry: usize = 1;
        let mut i: u32 = 0;
        while i <= k {
            *result.offset(i as isize).m() = digit_add2(*result.offset(i as isize), carry, carry.p());
            if carry == 0 {
                break;
            }
            i = i.wrapping_add(1);
        }
        *result.offset(k as isize).m() = digit_add2(*result.offset(k as isize), 1, carry.p());
    }
}

//
// Part 2: FFT-based multiplication is very sensitive to appropriate choice
// of parameters. The following functions choose the parameters that the
// subsequent actual computation will use. This is partially based on formal
// constraints and partially on experimentally-determined heuristics.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parameters {
    /// We never use the default values, but skipping zero-initialization
    /// of these fields saddens and confuses MSan.
    pub m: i32,
    pub k: u32,
    pub n: u32,
    pub s: u32,
    pub r: i32,
}

impl Parameters {
    #[inline]
    pub unsafe fn new() -> Self { Self { m: 0, k: 0, n: 0, s: 0, r: 0 } }
}

/// Computes parameters for the main calculation, given a bit length {N} and
/// an {m}. See the paper for details.
pub unsafe fn compute_parameters(mut n: u32, m: i32, params: Ptr<Parameters>) {
    n = n.wrapping_mul(DIGIT_BITS as u32);
    let n_2 = 1i32.wrapping_shl(m as u32) as u32; // 2^m
    let nhalf = n_2 >> 1;
    let mut s = n.wrapping_add(n_2).wrapping_sub(1).wrapping_shr(m as u32); // ceil(N/n)
    s = round_up(s as i32, DIGIT_BITS) as u32;
    let mut k = (m as u32).wrapping_add(2u32.wrapping_mul(s)).wrapping_add(1); // K must be at least this big...
    k = round_up(k as i32, nhalf as i32) as u32; // ...and a multiple of n/2.
    let mut r = k.wrapping_shr(m.wrapping_sub(1) as u32); // Which multiple?
    // We want recursive calls to make progress, so force K to be a multiple
    // of 8 if it's above the recursion threshold. Otherwise, K must be a
    // multiple of DIGIT_BITS.
    let threshold: i32 = if k.wrapping_add(1) >= FFT_INNER_THRESHOLD * DIGIT_BITS as u32 {
        3 + LOG2_DIGIT_BITS
    } else {
        LOG2_DIGIT_BITS
    };
    let mut k_tz = count_trailing_zeros(k);
    while k_tz < threshold {
        k = k.wrapping_add(1u32.wrapping_shl(k_tz as u32));
        r = k.wrapping_shr(m.wrapping_sub(1) as u32);
        k_tz = count_trailing_zeros(k);
    }
    params.m().k = k / DIGIT_BITS as u32;
    params.m().s = s / DIGIT_BITS as u32;
    params.m().n = n_2;
    params.m().r = r as i32;
}

/// Computes parameters for recursive invocations ("inner layer").
pub unsafe fn compute_parameters_inner(mut n: u32, params: Ptr<Parameters>) {
    let max_m = count_trailing_zeros(n);
    let n_bits = bit_length(n as i32);
    let mut m = n_bits.wrapping_sub(4); // Don't let s get too small.
    m = max_m.min(m);
    n = n.wrapping_mul(DIGIT_BITS as u32);
    let n_2 = 1i32.wrapping_shl(m as u32) as u32; // 2^m
    // We can't round up s in the inner layer, because N = n*s is fixed.
    let s = n.wrapping_shr(m as u32);
    let mut k = (m as u32).wrapping_add(2u32.wrapping_mul(s)).wrapping_add(1); // K must be at least this big...
    k = round_up(k as i32, n_2 as i32) as u32; // ...and a multiple of n and DIGIT_BITS.
    k = round_up(k as i32, DIGIT_BITS) as u32;
    params.m().r = k.wrapping_shr(m as u32) as i32; // Which multiple?
    params.m().k = k / DIGIT_BITS as u32;
    params.m().s = s / DIGIT_BITS as u32;
    params.m().n = n_2;
    params.m().m = m;
}

pub unsafe fn predict_inner_k(n: u32) -> u32 {
    let mut params = Parameters::new();
    compute_parameters_inner(n, params.p());
    params.k
}

/// Applies heuristics to decide whether {m} should be decremented, by looking
/// at what would happen to {K} and {s} if {m} was decremented.
pub unsafe fn should_decrement_m(current: Ptr<Parameters>, next: Ptr<Parameters>, after_next: Ptr<Parameters>) -> bool {
    // K == 64 seems to work particularly well.
    if current.k == 64 && next.k >= 112 {
        return false;
    }
    // Small values for s are never efficient.
    if current.s < 6 {
        return true;
    }
    // The time is roughly determined by K * n. When we decrement m, then
    // n always halves, and K usually gets bigger, by up to 2x.
    // For not-quite-so-small s, look at how much bigger K would get: if
    // the K increase is small enough, making n smaller is worth it.
    // Empirically, it's most meaningful to look at the K *after* next.
    // The specific threshold values have been chosen by running many
    // benchmarks on inputs of many sizes, and manually selecting thresholds
    // that seemed to produce good results.
    let factor = after_next.k as f64 / current.k as f64;
    // --
    // --
    // --
    // --
    if (current.s == 6 && factor < 3.85)
        || (current.s == 7 && factor < 3.73)
        || (current.s == 8 && factor < 3.55)
        || (current.s == 9 && factor < 3.50)
        || factor < 3.4
    {
        return true;
    }
    // If K is just below the recursion threshold, make sure we do recurse,
    // unless doing so would be particularly inefficient (large inner_K).
    // If K is just above the recursion threshold, doubling it often makes
    // the inner call more efficient.
    if current.k >= 160 && current.k < 250 && predict_inner_k(next.k) < 28 {
        return true;
    }
    // If we found no reason to decrement, keep m as large as possible.
    false
}

/// Decides what parameters to use for a given input bit length {N}.
/// Returns the chosen m.
pub unsafe fn get_parameters(n: u32, params: Ptr<Parameters>) -> i32 {
    let n_bits = bit_length(n as i32);
    let mut max_m = n_bits.wrapping_sub(3); // Larger m make s too small.
    max_m = LOG2_DIGIT_BITS.max(max_m); // Smaller m break the logic below.
    let mut m = max_m;
    let mut current = Parameters::new();
    compute_parameters(n, m, current.p());
    let mut next = Parameters::new();
    compute_parameters(n, m.wrapping_sub(1), next.p());
    while m > 2 {
        let mut after_next = Parameters::new();
        compute_parameters(n, m - 2, after_next.p());
        if should_decrement_m(current.p(), next.p(), after_next.p()) {
            m -= 1;
            current = next;
            next = after_next;
        } else {
            break;
        }
    }
    *params.m() = current;
    m
}

//
// Part 3: Fast Fourier Transformation.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FFTContainer {
    /// Number of parts.
    pub n: u32,
    /// Always length - 1.
    pub k: u32,
    /// Length of each part, in digits.
    pub length: u32,
    pub processor: Ptr<ProcessorImpl>,
    /// Combined storage of all parts.
    pub storage: UniquePtrArrayArray<PlatformDeleter, usize>,
    /// Pointers to each part.
    pub part: UniquePtrArray<DefaultDeleteArray<[Ptr<usize>; 0]>, Ptr<usize>>,
    /// Temporary storage with size 2 * length.
    pub temp: UniquePtrArrayArray<PlatformDeleter, usize>,
}

impl FFTContainer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.temp.destroy_2();
        self.part.destroy();
        self.storage.destroy_2();
    }

    /// {n} is the number of chunks, whose length is {K}+1.
    /// {K} determines F_n = 2^(K * DIGIT_BITS) + 1.
    #[inline]
    pub unsafe fn construct(&self, n: u32, k: u32, processor: Ptr<ProcessorImpl>) {
        self.m().n = n;
        self.m().k = k;
        self.m().length = k.wrapping_add(1);
        self.m().processor = processor;
        self.m().storage = UniquePtrArrayArray::with_ptr(
            self.processor.platform().allocate(self.length.wrapping_mul(self.n) as usize),
            PlatformDeleter::new(self.processor.platform()),
        );
        self.m().part = make_unique_for_overwrite::<Ptr<usize>>(n as usize);
        self.m().temp = UniquePtrArrayArray::with_ptr(
            self.processor.platform().allocate(self.length.wrapping_mul(2) as usize),
            PlatformDeleter::new(self.processor.platform()),
        );
        let mut ptr = self.storage.get();
        let mut i: u32 = 0;
        while i < n {
            *self.part.index(i as usize).m() = ptr;
            i += 1;
            ptr = ptr.offset(self.length as isize);
        }
    }

    #[inline]
    pub unsafe fn temp(&self) -> Ptr<usize> { self.temp.get() }
}

impl rt::Destroy for FFTContainer {
    #[inline(always)]
    unsafe fn destroy(this: *mut FFTContainer) { FFTContainer::destroy(&*this) }
}

#[inline]
pub unsafe fn copy_and_zero_extend(dst: Ptr<usize>, src: Ptr<usize>, digits_to_copy: i32, total_bytes: usize) {
    let bytes_to_copy = (digits_to_copy as usize).wrapping_mul(size_of::<usize>());
    rt::memcpy(dst.cast::<rt::c_void>(), src.cast::<rt::c_void>(), bytes_to_copy);
    rt::memset(dst.offset(digits_to_copy as isize).cast::<rt::c_void>(), 0i32, total_bytes.wrapping_sub(bytes_to_copy));
}

impl FFTContainer {
    /// Reads {X} into the FFTContainer's internal storage, dividing it into chunks
    /// while doing so; then performs the forward FFT.
    pub unsafe fn start_default(&self, x: Digits, mut chunk_size: u32, theta: i32, omega: i32) {
        let mut len = x.len();
        let mut pointer = x.digits();
        let part_length_in_bytes = self.length as usize * size_of::<usize>();
        let mut current_theta: i32 = 0;
        let mut i: u32 = 0;
        while i < self.n && len > 0 {
            chunk_size = chunk_size.min(len);
            // For invocations via multiply_fft_inner, X.len() == n_ * chunk_size + 1,
            // because the outer layer's "K" is passed as the inner layer's "N".
            // Since X is (mod Fn)-normalized on the outer layer, there is the rare
            // corner case where X[n_ * chunk_size] == 1. Detect that case, and handle
            // the extra bit as part of the last chunk; we always have the space.
            if i == self.n.wrapping_sub(1) && len == chunk_size.wrapping_add(1) {
                chunk_size = chunk_size.wrapping_add(1);
            }
            if current_theta != 0 {
                // Multiply with theta^i, and reduce modulo 2^K + 1.
                // We pass theta as a shift amount; it really means 2^theta.
                copy_and_zero_extend(self.temp(), pointer, chunk_size as i32, part_length_in_bytes);
                shift_mod_fn(*self.part.index(i as usize), self.temp(), current_theta, self.k, chunk_size);
            } else {
                copy_and_zero_extend(*self.part.index(i as usize), pointer, chunk_size as i32, part_length_in_bytes);
            }
            pointer = pointer.offset(chunk_size as isize);
            len = len.wrapping_sub(chunk_size);
            i += 1;
            current_theta = current_theta.wrapping_add(theta);
        }
        while i < self.n {
            rt::memset((*self.part.index(i as usize)).cast::<rt::c_void>(), 0i32, part_length_in_bytes);
            i += 1;
        }
        self.fft_return_shuffled_threadsafe(0, self.n, omega, self.temp());
    }

    /// This version of Start is optimized for the case where ~half of the
    /// container will be filled with padding zeros.
    pub unsafe fn start(&self, x: Digits, mut chunk_size: u32, theta: i32, omega: i32) {
        let mut len = x.len();
        if len > self.n.wrapping_mul(chunk_size) / 2 {
            self.start_default(x, chunk_size, theta, omega);
            return;
        }
        let mut pointer = x.digits();
        let part_length_in_bytes = self.length as usize * size_of::<usize>();
        let nhalf = self.n / 2;
        // Unrolled first iteration.
        chunk_size = chunk_size.min(len);
        copy_and_zero_extend(*self.part.index(0), pointer, chunk_size as i32, part_length_in_bytes);
        copy_and_zero_extend(*self.part.index(nhalf as usize), pointer, chunk_size as i32, part_length_in_bytes);
        pointer = pointer.offset(chunk_size as isize);
        len = len.wrapping_sub(chunk_size);
        let mut i: u32 = 1;
        while i < nhalf && len > 0 {
            chunk_size = chunk_size.min(len);
            copy_and_zero_extend(*self.part.index(i as usize), pointer, chunk_size as i32, part_length_in_bytes);
            let w = omega.wrapping_mul(i as i32);
            shift_mod_fn(*self.part.index((i + nhalf) as usize), *self.part.index(i as usize), w, self.k, chunk_size);
            pointer = pointer.offset(chunk_size as isize);
            len = len.wrapping_sub(chunk_size);
            i += 1;
        }
        while i < nhalf {
            rt::memset((*self.part.index(i as usize)).cast::<rt::c_void>(), 0i32, part_length_in_bytes);
            rt::memset((*self.part.index((i + nhalf) as usize)).cast::<rt::c_void>(), 0i32, part_length_in_bytes);
            i += 1;
        }
        self.fft_recurse(0, nhalf, omega, self.temp());
    }

    /// Forward transformation.
    /// We use the "DIF" aka "decimation in frequency" transform, because it
    /// leaves the result in "bit reversed" order, which is precisely what we
    /// need as input for the "DIT" aka "decimation in time" backwards transform.
    pub unsafe fn fft_return_shuffled_threadsafe(&self, start: u32, len: u32, omega: i32, temp: Ptr<usize>) {
        let half = len / 2;
        sum_diff(
            *self.part.index(start as usize),
            *self.part.index(start.wrapping_add(half) as usize),
            *self.part.index(start as usize),
            *self.part.index(start.wrapping_add(half) as usize),
            self.length,
        );
        for k in 1..half {
            sum_diff(
                *self.part.index(start.wrapping_add(k) as usize),
                temp,
                *self.part.index(start.wrapping_add(k) as usize),
                *self.part.index(start.wrapping_add(half).wrapping_add(k) as usize),
                self.length,
            );
            let w = omega.wrapping_mul(k as i32);
            shift_mod_fn(
                *self.part.index(start.wrapping_add(half).wrapping_add(k) as usize),
                temp,
                w,
                self.k,
                0x7FFFFFFF,
            );
        }
        self.fft_recurse(start, half, omega, temp);
    }

    /// Recursive step of the above, factored out for additional callers.
    pub unsafe fn fft_recurse(&self, start: u32, half: u32, omega: i32, temp: Ptr<usize>) {
        if half > 1 {
            self.fft_return_shuffled_threadsafe(start, half, 2i32.wrapping_mul(omega), temp);
            self.fft_return_shuffled_threadsafe(start.wrapping_add(half), half, 2i32.wrapping_mul(omega), temp);
        }
    }

    /// Backward transformation.
    /// We use the "DIT" aka "decimation in time" transform here, because it
    /// turns bit-reversed input into normally sorted output.
    pub unsafe fn backward_fft(&self, start: u32, len: u32, omega: i32) {
        self.backward_fft_threadsafe(start, len, omega, self.temp());
    }

    pub unsafe fn backward_fft_threadsafe(&self, start: u32, len: u32, omega: i32, temp: Ptr<usize>) {
        let half = len / 2;
        // Don't recurse for half == 2, as pointwise_multiply already performed
        // the first level of the backwards FFT.
        if half > 2 {
            self.backward_fft_threadsafe(start, half, 2i32.wrapping_mul(omega), temp);
            self.backward_fft_threadsafe(start.wrapping_add(half), half, 2i32.wrapping_mul(omega), temp);
        }
        sum_diff(
            *self.part.index(start as usize),
            *self.part.index(start.wrapping_add(half) as usize),
            *self.part.index(start as usize),
            *self.part.index(start.wrapping_add(half) as usize),
            self.length,
        );
        for k in 1..half {
            let w = (omega as u32).wrapping_mul(len.wrapping_sub(k)) as i32;
            shift_mod_fn(
                temp,
                *self.part.index(start.wrapping_add(half).wrapping_add(k) as usize),
                w,
                self.k,
                0x7FFFFFFF,
            );
            sum_diff(
                *self.part.index(start.wrapping_add(k) as usize),
                *self.part.index(start.wrapping_add(half).wrapping_add(k) as usize),
                *self.part.index(start.wrapping_add(k) as usize),
                temp,
                self.length,
            );
        }
    }

    /// Recombines the result's parts into {Z}, after backwards FFT.
    pub unsafe fn normalize_and_recombine(&self, omega: i32, m: i32, z: RWDigits, chunk_size: u32) {
        z.clear();
        let mut z_index: u32 = 0;
        let shift = (self.n as i32).wrapping_mul(omega).wrapping_sub(m);
        let mut i: u32 = 0;
        while i < self.n {
            let part = *self.part.index(i as usize);
            shift_mod_fn(self.temp(), part, shift, self.k, 0x7FFFFFFF);
            let mut carry: usize = 0;
            let mut zi = z_index;
            let mut j: u32 = 0;
            while j < self.length && zi < z.len() {
                let a =
                    digit_add3(Ptr::to(&mut z.index(zi)).to_usize(), *self.temp.index_2(j as usize), carry, carry.p());
                Ptr::to(&mut z.index(zi)).assign(a);
                j += 1;
                zi += 1;
            }
            while j < self.length {
                j += 1;
            }
            if carry != 0 {
                Ptr::to(&mut z.index(zi)).assign(carry);
            }
            i += 1;
            z_index = z_index.wrapping_add(chunk_size);
        }
    }
}

/// Helper function for {counter_weight_and_recombine} below.
pub unsafe fn should_be_negative(x: Ptr<usize>, xlen: u32, threshold: usize, s: i32) -> bool {
    if *x.offset(2i32.wrapping_mul(s) as isize) >= threshold {
        return true;
    }
    for i in 2i32.wrapping_mul(s).wrapping_add(1) as u32..xlen {
        if *x.offset(i as isize) > 0 {
            return true;
        }
    }
    false
}

impl FFTContainer {
    /// Same as {normalize_and_recombine} above, but for the needs of the recursive
    /// invocation ("inner layer") of FFT multiplication, where an additional
    /// counter-weighting step is required.
    pub unsafe fn counter_weight_and_recombine(&self, theta: i32, m: i32, z: RWDigits, s: u32) {
        z.clear();
        let mut z_index: u32 = 0;
        let mut k: u32 = 0;
        while k < self.n {
            let mut shift = theta.wrapping_neg().wrapping_mul(k as i32).wrapping_sub(m);
            if shift < 0 {
                shift = (shift as u32).wrapping_add(2u32.wrapping_mul(self.n).wrapping_mul(theta as u32)) as i32;
            }
            let input = *self.part.index(k as usize);
            shift_mod_fn(self.temp(), input, shift, self.k, 0x7FFFFFFF);
            let remaining_z = z.len().wrapping_sub(z_index);
            if should_be_negative(self.temp(), self.length, (k + 1) as usize, s as i32) {
                // Subtract F_n from input before adding to result. We use the following
                // transformation (knowing that X < F_n):
                // Z + (X - F_n) == Z - (F_n - X)
                let mut borrow_z: usize = 0;
                let mut borrow_fn: usize = 0;
                // i == 0:
                let d = digit_sub(1, *self.temp.index_2(0), borrow_fn.p());
                let a = digit_sub(Ptr::to(&mut z.index(z_index)).to_usize(), d, borrow_z.p());
                Ptr::to(&mut z.index(z_index)).assign(a);
                let mut i: u32 = 1;
                while i < self.k && i < remaining_z {
                    let d = digit_sub2(0, *self.temp.index_2(i as usize), borrow_fn, borrow_fn.p());
                    let a_2 = digit_sub2(
                        Ptr::to(&mut z.index(z_index.wrapping_add(i))).to_usize(),
                        d,
                        borrow_z,
                        borrow_z.p(),
                    );
                    Ptr::to(&mut z.index(z_index.wrapping_add(i))).assign(a_2);
                    i += 1;
                }
                while i < self.length && i < remaining_z {
                    let d = digit_sub2(1, *self.temp.index_2(i as usize), borrow_fn, borrow_fn.p());
                    let a_2 = digit_sub2(
                        Ptr::to(&mut z.index(z_index.wrapping_add(i))).to_usize(),
                        d,
                        borrow_z,
                        borrow_z.p(),
                    );
                    Ptr::to(&mut z.index(z_index.wrapping_add(i))).assign(a_2);
                    i += 1;
                }
                while borrow_z > 0 && i < remaining_z {
                    let a_2 =
                        digit_sub(Ptr::to(&mut z.index(z_index.wrapping_add(i))).to_usize(), borrow_z, borrow_z.p());
                    Ptr::to(&mut z.index(z_index.wrapping_add(i))).assign(a_2);
                    i += 1;
                }
            } else {
                let mut carry: usize = 0;
                let mut i: u32 = 0;
                while i < self.length && i < remaining_z {
                    let a = digit_add3(
                        Ptr::to(&mut z.index(z_index.wrapping_add(i))).to_usize(),
                        *self.temp.index_2(i as usize),
                        carry,
                        carry.p(),
                    );
                    Ptr::to(&mut z.index(z_index.wrapping_add(i))).assign(a);
                    i += 1;
                }
                while i < self.length {
                    i += 1;
                }
                while carry > 0 && i < remaining_z {
                    let a = digit_add2(Ptr::to(&mut z.index(z_index.wrapping_add(i))).to_usize(), carry, carry.p());
                    Ptr::to(&mut z.index(z_index.wrapping_add(i))).assign(a);
                    i += 1;
                }
                // {carry} might be != 0 here if Z was negative before. That's fine.
            }
            k += 1;
            z_index = z_index.wrapping_add(s);
        }
    }
}

/// Main FFT function for recursive invocations ("inner layer").
pub unsafe fn multiply_fft_inner(
    z: RWDigits,
    x: Digits,
    y: Digits,
    params: Ptr<Parameters>,
    processor: Ptr<ProcessorImpl>,
) {
    let omega: i32 = 2i32.wrapping_mul(params.r); // really: 2^(2r)
    let theta = params.r; // really: 2^r
    rt::object!(a = FFTContainer::construct(params.n, params.k, processor));
    a.start_default(x, params.s, theta, omega);
    rt::object!(b = FFTContainer::construct(params.n, params.k, processor));
    b.start_default(y, params.s, theta, omega);
    a.pointwise_multiply(b);
    if processor.should_terminate() {
        return;
    }
    let c = a;
    c.backward_fft(0, params.n, omega);
    c.counter_weight_and_recombine(theta, params.m, z, params.s);
}

impl FFTContainer {
    /// Actual implementation of pointwise multiplications.
    pub unsafe fn do_pointwise_multiplication(&self, other: Ptr<Self>, start: u32, end: u32, temp: Ptr<usize>) {
        // The (K_ & 3) != 0 condition makes sure that the inner FFT gets
        // to split the work into at least 4 chunks.
        let use_fft = self.length >= FFT_INNER_THRESHOLD && (self.k & 3) == 0;
        let mut params = Parameters::new();
        if use_fft {
            compute_parameters_inner(self.k, params.p());
        }
        let result = RWDigits::new(temp, 2u32.wrapping_mul(self.length));
        for i in start..end {
            let a = Digits::with_mem_mut(*self.part.index(i as usize), self.length);
            let b = Digits::with_mem_mut(*other.part.index(i as usize), self.length);
            if use_fft {
                multiply_fft_inner(result, a, b, params.p(), self.processor);
            } else {
                self.processor.multiply(result, a, b);
            }
            if self.processor.should_terminate() {
                return;
            }
            mod_fn_double_width(*self.part.index(i as usize), result.digits(), self.length);
            // To improve cache friendliness, we perform the first level of the
            // backwards FFT here.
            if (i & 1) == 1 {
                sum_diff(
                    *self.part.index(i.wrapping_sub(1) as usize),
                    *self.part.index(i as usize),
                    *self.part.index(i.wrapping_sub(1) as usize),
                    *self.part.index(i as usize),
                    self.length,
                );
            }
        }
    }

    /// Convenient entry point for pointwise multiplications.
    pub unsafe fn pointwise_multiply(&self, other: Ptr<Self>) {
        self.do_pointwise_multiplication(other, 0, self.n, self.temp());
    }
}

impl ProcessorImpl {
    //
    // Part 4: Tying everything together into a multiplication algorithm.

    // TODO(jkummerow): Consider doing a "Mersenne transform" and CRT reconstruction
    // of the final result. Might yield a few percent of perf improvement.

    // TODO(jkummerow): Consider implementing the "sqrt(2) trick".
    // Gaudry/Kruppa/Zimmerman report that it saved them around 10%.

    pub unsafe fn multiply_fft(&self, z: RWDigits, x: Digits, y: Digits) {
        // TODO(jkummerow): Determine a good threshold value. Earlier experiments
        // suggested that "a few hundred" might work well.
        let mut params = Parameters::new();
        if x.eq(y) {
            // Squaring.
            let m = get_parameters(x.len().wrapping_mul(2), params.p());
            let omega = params.r; // really: 2^r
            rt::object!(a = FFTContainer::construct(params.n, params.k, self.p()));
            a.start(x, params.s, 0, omega);
            a.pointwise_multiply(a);
            if self.should_terminate() {
                return;
            }
            a.backward_fft(0, params.n, omega);
            a.normalize_and_recombine(omega, m, z, params.s);
        } else if x.len() > y.len().wrapping_mul(ASYMMETRIC_CHUNKING_THRESHOLD) {
            // Asymmetric input sizes. Proceed in chunks. See {multiply_toom_cook()}.
            let k = y.len();
            let m = get_parameters(k.wrapping_mul(2), params.p());
            let omega = params.r; // really: 2^r
            // The container {b} only needs to be initialized once, whereas {a} will
            // be reused for each chunk.
            rt::object!(b = FFTContainer::construct(params.n, params.k, self.p()));
            b.start(y, params.s, 0, omega);
            rt::object!(a = FFTContainer::construct(params.n, params.k, self.p()));
            // Unroll the first iteration to initialize {Z}.
            let x0 = Digits::with_src(x, 0, k);
            a.start(x0, params.s, 0, omega);
            a.pointwise_multiply(b);
            if self.should_terminate() {
                return;
            }
            a.backward_fft(0, params.n, omega);
            a.normalize_and_recombine(omega, m, z, params.s);
            // Then loop for the remaining chunks.
            rt::scoped!(ScratchDigits, t = ScratchDigits::new(2u32.wrapping_mul(k), self.platform()));
            let mut i = k;
            while i < x.len() {
                let xi = Digits::with_src(x, i, k);
                a.start(xi, params.s, 0, omega);
                a.pointwise_multiply(b);
                if self.should_terminate() {
                    return;
                }
                a.backward_fft(0, params.n, omega);
                a.normalize_and_recombine(omega, m, t.base, params.s);
                add_and_return_overflow(z.add(i), t.base.base); // Can't overflow.
                i = i.wrapping_add(k);
            }
        } else {
            // Similar-ish sized inputs. Handle them in one go.
            let m = get_parameters(x.len().wrapping_add(y.len()), params.p());
            let omega = params.r; // really: 2^r
            rt::object!(a = FFTContainer::construct(params.n, params.k, self.p()));
            a.start(x, params.s, 0, omega);
            rt::object!(b = FFTContainer::construct(params.n, params.k, self.p()));
            b.start(y, params.s, 0, omega);
            a.pointwise_multiply(b);
            if self.should_terminate() {
                return;
            }
            a.backward_fft(0, params.n, omega);
            a.normalize_and_recombine(omega, m, z, params.s);
        }
    }
}

/// TODO(jkummerow): Determine a good threshold value. Earlier experiments
/// suggested that "a few hundred" might work well.
pub const ASYMMETRIC_CHUNKING_THRESHOLD: u32 = 100;

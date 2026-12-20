// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/mul-fft.cc

use crate::lib::memory::{UniquePtrArray, UniquePtrUsizePtrArray, make_unique_for_overwrite};
use crate::src::bigint::bigint::{
    DIGIT_BITS, Digits, FFT_INNER_THRESHOLD, LOG2_DIGIT_BITS, PlatformDeleter, PlatformVtable, Processor, RWDigits,
    WritableDigitReference, bit_length, digit_add2, digit_add3, digit_sub, digit_sub2,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits};
use crate::src::bigint::util::{count_trailing_zeros, round_up};
use crate::src::bigint::vector_arithmetic::add_and_return_overflow;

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
pub unsafe fn mod_fn_helper(x: *mut usize, len: u32, high: isize) {
    if high > 0 {
        let mut borrow = high as usize;
        *x.offset(len.wrapping_sub(1) as isize) = 0;
        for i in 0..len {
            *x.offset(i as isize) = digit_sub(*x.offset(i as isize), borrow, &raw mut borrow);
            if borrow == 0 {
                break;
            }
        }
    } else {
        let mut carry = high.wrapping_neg() as usize;
        *x.offset(len.wrapping_sub(1) as isize) = 0;
        for i in 0..len {
            *x.offset(i as isize) = digit_add2(*x.offset(i as isize), carry, &raw mut carry);
            if carry == 0 {
                break;
            }
        }
    }
}

/// {x} := {x} mod F_n, assuming that {x} is "slightly" larger than F_n (e.g.
/// after addition of two numbers that were mod-F_n-normalized before).
pub unsafe fn mod_fn(x: *mut usize, len: u32) {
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
pub unsafe fn mod_fn_double_width(dest: *mut usize, src: *const usize, len: u32) {
    let k = len.wrapping_sub(1);
    let mut borrow: usize = 0;
    for i in 0..k {
        *dest.offset(i as isize) =
            digit_sub2(*src.offset(i as isize), *src.offset(i.wrapping_add(k) as isize), borrow, &raw mut borrow);
    }
    *dest.offset(k as isize) = digit_sub2(0, *src.offset(2u32.wrapping_mul(k) as isize), borrow, &raw mut borrow);
    // {borrow} may be non-zero here, that's OK as {mod_fn} will take care of it.
    mod_fn(dest, len);
}

/// Sets {sum} := {a} + {b} and {diff} := {a} - {b}, which is more efficient
/// than computing sum and difference separately. Applies "mod F_n" normalization
/// to both results.
pub unsafe fn sum_diff(sum: *mut usize, diff: *mut usize, a: *const usize, b: *const usize, len: u32) {
    let mut carry: usize = 0;
    let mut borrow: usize = 0;
    for i in 0..len {
        // Read both values first, because inputs and outputs can overlap.
        let ai = *a.offset(i as isize);
        let bi = *b.offset(i as isize);
        *sum.offset(i as isize) = digit_add3(ai, bi, carry, &raw mut carry);
        *diff.offset(i as isize) = digit_sub2(ai, bi, borrow, &raw mut borrow);
    }
    mod_fn(sum, len);
    mod_fn(diff, len);
}

/// {result} := ({input} << shift) mod F_n, where shift >= K.
pub unsafe fn shift_mod_fn_large(
    result: *mut usize,
    input: *const usize,
    mut digit_shift: u32,
    bits_shift: i32,
    k: u32,
) {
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
            *result.offset(i as isize) =
                digit_add2(*input.offset(i.wrapping_add(k).wrapping_sub(digit_shift) as isize), carry, &raw mut carry);
        }
        *result.offset(digit_shift as isize) =
            digit_sub((*input.offset(k as isize)).wrapping_add(carry), *input.add(0), &raw mut borrow);
        for i in digit_shift.wrapping_add(1)..k {
            let mut d = *input.offset(i.wrapping_sub(digit_shift) as isize);
            *result.offset(i as isize) = digit_sub2(0, d, borrow, &raw mut borrow);
        }
    } else {
        let mut add_carry: usize = 1;
        let mut input_carry = (*input.offset(k.wrapping_sub(digit_shift).wrapping_sub(1) as isize))
            .wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        for i in 0..digit_shift {
            let mut d = *input.offset(i.wrapping_add(k).wrapping_sub(digit_shift) as isize);
            let summand = d.wrapping_shl(bits_shift as u32) | input_carry;
            *result.offset(i as isize) = digit_add2(summand, add_carry, &raw mut add_carry);
            input_carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        }
        // result[digit_shift] = (add_carry + iK_part) - i0_part
        let mut d = *input.offset(k as isize);
        let i_k_part = d.wrapping_shl(bits_shift as u32) | input_carry;
        let mut i_k_carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        let sum = digit_add2(add_carry, i_k_part, &raw mut add_carry);
        // {iK_carry} is less than a full digit, so we can merge {add_carry}
        // into it without overflow.
        i_k_carry = i_k_carry.wrapping_add(add_carry);
        d = *input.add(0);
        let i0_part = d.wrapping_shl(bits_shift as u32);
        *result.offset(digit_shift as isize) = digit_sub(sum, i0_part, &raw mut borrow);
        input_carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        if digit_shift.wrapping_add(1) < k {
            d = *input.add(1);
            let subtrahend = d.wrapping_shl(bits_shift as u32) | input_carry;
            *result.offset(digit_shift.wrapping_add(1) as isize) =
                digit_sub2(i_k_carry, subtrahend, borrow, &raw mut borrow);
            input_carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        }
        for i in digit_shift.wrapping_add(2)..k {
            let mut d = *input.offset(i.wrapping_sub(digit_shift) as isize);
            let subtrahend = d.wrapping_shl(bits_shift as u32) | input_carry;
            *result.offset(i as isize) = digit_sub2(0, subtrahend, borrow, &raw mut borrow);
            input_carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(bits_shift) as u32);
        }
    }
    // The virtual 1 in result[K] should be eliminated by {borrow}. If there
    // is no borrow, then the virtual initialization was too much. Subtract
    // 2^K + 1.
    *result.offset(k as isize) = 0;
    if borrow != 1 {
        borrow = 1;
        for i in 0..k {
            *result.offset(i as isize) = digit_sub(*result.offset(i as isize), borrow, &raw mut borrow);
            if borrow == 0 {
                break;
            }
        }
        if borrow != 0 {
            // The result must be 2^K.
            for i in 0..k {
                *result.offset(i as isize) = 0;
            }
            *result.offset(k as isize) = 1;
        }
    }
}

/// Sets {result} := {input} * 2^{power_of_two} mod 2^{K} + 1.
/// This function is highly relevant for overall performance.
pub unsafe fn shift_mod_fn(result: *mut usize, input: *const usize, power_of_two: i32, k: u32, zero_above: u32) {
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
            *result.offset(i.wrapping_add(digit_shift) as isize) = *input.offset(i as isize);
            i += 1;
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        while i < k.wrapping_sub(digit_shift) {
            *result.offset(i.wrapping_add(digit_shift) as isize) = 0;
            i += 1;
        }
        // Second phase: subtract input digits [iX] to [iK] from (virtually) zero-
        // initialized result indices 0 to digit_shift-1.
        cap = k.min(zero_above);
        while i < cap {
            let d = *input.offset(i as isize);
            *result.offset(i.wrapping_sub(k).wrapping_add(digit_shift) as isize) =
                digit_sub2(0, d, borrow, &raw mut borrow);
            i += 1;
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        while i < k {
            *result.offset(i.wrapping_sub(k).wrapping_add(digit_shift) as isize) =
                digit_sub(0, borrow, &raw mut borrow);
            i += 1;
        }
        // Last step: subtract [iK] from [i0] and store at result index digit_shift.
        *result.offset(digit_shift as isize) =
            digit_sub2(*input.add(0), *input.offset(k as isize), borrow, &raw mut borrow);
    } else {
        // Same flow as before, but taking bits_shift != 0 into account.
        // First phase: result indices digit_shift+1 to K.
        let mut carry: usize = 0;
        let mut i: u32 = 0;
        // Read input digits unless we know they are zero.
        let mut cap = k.wrapping_sub(digit_shift).min(zero_above);
        while i < cap {
            let d = *input.offset(i as isize);
            *result.offset(i.wrapping_add(digit_shift) as isize) = d.wrapping_shl(bits_shift as u32) | carry;
            carry = d.wrapping_shr((DIGIT_BITS - bits_shift) as u32);
            i += 1;
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        while i < k.wrapping_sub(digit_shift) {
            *result.offset(i.wrapping_add(digit_shift) as isize) = carry;
            carry = 0;
            i += 1;
        }
        // Second phase: result indices 0 to digit_shift - 1.
        cap = k.min(zero_above);
        while i < cap {
            let d = *input.offset(i as isize);
            *result.offset(i.wrapping_sub(k).wrapping_add(digit_shift) as isize) =
                digit_sub2(0, d.wrapping_shl(bits_shift as u32) | carry, borrow, &raw mut borrow);
            carry = d.wrapping_shr((DIGIT_BITS - bits_shift) as u32);
            i += 1;
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        if i < k {
            *result.offset(i.wrapping_sub(k).wrapping_add(digit_shift) as isize) =
                digit_sub2(0, carry, borrow, &raw mut borrow);
            carry = 0;
            i += 1;
        }
        while i < k {
            *result.offset(i.wrapping_sub(k).wrapping_add(digit_shift) as isize) =
                digit_sub(0, borrow, &raw mut borrow);
            i += 1;
        }
        // Last step: compute result[digit_shift].
        let d = *input.offset(k as isize);
        *result.offset(digit_shift as isize) = digit_sub2(
            *result.offset(digit_shift as isize),
            d.wrapping_shl(bits_shift as u32) | carry,
            borrow,
            &raw mut borrow,
        );
        // No carry left.
    }
    *result.offset(k as isize) = 0;
    let mut i = digit_shift + 1;
    while i <= k && borrow > 0 {
        *result.offset(i as isize) = digit_sub(*result.offset(i as isize), borrow, &raw mut borrow);
        i = i.wrapping_add(1);
    }
    if borrow > 0 {
        // Underflow means we subtracted too much. Add 2^K + 1.
        let mut carry: usize = 1;
        let mut i: u32 = 0;
        while i <= k {
            *result.offset(i as isize) = digit_add2(*result.offset(i as isize), carry, &raw mut carry);
            if carry == 0 {
                break;
            }
            i = i.wrapping_add(1);
        }
        *result.offset(k as isize) = digit_add2(*result.offset(k as isize), 1, &raw mut carry);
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
pub unsafe fn compute_parameters(mut n: u32, m: i32, params: *mut Parameters) {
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
    (*params).k = k / DIGIT_BITS as u32;
    (*params).s = s / DIGIT_BITS as u32;
    (*params).n = n_2;
    (*params).r = r as i32;
}

/// Computes parameters for recursive invocations ("inner layer").
pub unsafe fn compute_parameters_inner(mut n: u32, params: *mut Parameters) {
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
    (*params).r = k.wrapping_shr(m as u32) as i32; // Which multiple?
    (*params).k = k / DIGIT_BITS as u32;
    (*params).s = s / DIGIT_BITS as u32;
    (*params).n = n_2;
    (*params).m = m;
}

pub unsafe fn predict_inner_k(n: u32) -> u32 {
    let mut params = Parameters::new();
    compute_parameters_inner(n, &raw mut params);
    params.k
}

/// Applies heuristics to decide whether {m} should be decremented, by looking
/// at what would happen to {K} and {s} if {m} was decremented.
pub unsafe fn should_decrement_m(
    current: *const Parameters,
    next: *const Parameters,
    after_next: *const Parameters,
) -> bool {
    // K == 64 seems to work particularly well.
    if (*current).k == 64 && (*next).k >= 112 {
        return false;
    }
    // Small values for s are never efficient.
    if (*current).s < 6 {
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
    let factor = (*after_next).k as f64 / (*current).k as f64;
    // --
    // --
    // --
    // --
    if ((*current).s == 6 && factor < 3.85)
        || ((*current).s == 7 && factor < 3.73)
        || ((*current).s == 8 && factor < 3.55)
        || ((*current).s == 9 && factor < 3.50)
        || factor < 3.4
    {
        return true;
    }
    // If K is just below the recursion threshold, make sure we do recurse,
    // unless doing so would be particularly inefficient (large inner_K).
    // If K is just above the recursion threshold, doubling it often makes
    // the inner call more efficient.
    if (*current).k >= 160 && (*current).k < 250 && predict_inner_k((*next).k) < 28 {
        return true;
    }
    // If we found no reason to decrement, keep m as large as possible.
    false
}

/// Decides what parameters to use for a given input bit length {N}.
/// Returns the chosen m.
pub unsafe fn get_parameters(n: u32, params: *mut Parameters) -> i32 {
    let n_bits = bit_length(n as i32);
    let mut max_m = n_bits.wrapping_sub(3); // Larger m make s too small.
    max_m = LOG2_DIGIT_BITS.max(max_m); // Smaller m break the logic below.
    let mut m = max_m;
    let mut current = Parameters::new();
    compute_parameters(n, m, &raw mut current);
    let mut next = Parameters::new();
    compute_parameters(n, m.wrapping_sub(1), &raw mut next);
    while m > 2 {
        let mut after_next = Parameters::new();
        compute_parameters(n, m - 2, &raw mut after_next);
        if should_decrement_m(&raw const current, &raw const next, &raw const after_next) {
            m -= 1;
            current = next;
            next = after_next;
        } else {
            break;
        }
    }
    *params = current;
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
    pub processor: *mut ProcessorImpl,
    /// Combined storage of all parts.
    pub storage: UniquePtrArray<PlatformDeleter, usize>,
    /// Pointers to each part.
    pub part: UniquePtrUsizePtrArray,
    /// Temporary storage with size 2 * length.
    pub temp: UniquePtrArray<PlatformDeleter, usize>,
}

impl FFTContainer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrArray::<PlatformDeleter, usize>::destroy_2(&raw mut (*this).temp);
        UniquePtrUsizePtrArray::destroy(&raw mut (*this).part);
        UniquePtrArray::<PlatformDeleter, usize>::destroy_2(&raw mut (*this).storage);
    }

    /// {n} is the number of chunks, whose length is {K}+1.
    /// {K} determines F_n = 2^(K * DIGIT_BITS) + 1.
    #[inline]
    pub unsafe fn construct(this: *mut Self, n: u32, k: u32, processor: *mut ProcessorImpl) {
        (*this).n = n;
        (*this).k = k;
        (*this).length = k.wrapping_add(1);
        (*this).processor = processor;
        let object = Processor::platform((*this).processor as *mut Processor);
        (*this).storage = UniquePtrArray::<PlatformDeleter, usize>::with_ptr(
            ((**(object as *const *const PlatformVtable)).allocate)(
                object,
                (*this).length.wrapping_mul((*this).n) as usize,
            ),
            PlatformDeleter::new(Processor::platform((*this).processor as *mut Processor)),
        );
        (*this).part = make_unique_for_overwrite::<*mut usize>(n as usize);
        let object_2 = Processor::platform((*this).processor as *mut Processor);
        (*this).temp = UniquePtrArray::<PlatformDeleter, usize>::with_ptr(
            ((**(object_2 as *const *const PlatformVtable)).allocate)(
                object_2,
                (*this).length.wrapping_mul(2) as usize,
            ),
            PlatformDeleter::new(Processor::platform((*this).processor as *mut Processor)),
        );
        let mut ptr = (*this).storage.get();
        let mut i: u32 = 0;
        while i < n {
            *(*this).part.index(i as usize) = ptr;
            i += 1;
            ptr = ptr.offset((*this).length as isize);
        }
    }

    #[inline]
    pub unsafe fn temp(this: *mut Self) -> *mut usize { (*this).temp.get() }
}

impl rt::Destroy for FFTContainer {
    #[inline(always)]
    unsafe fn destroy(this: *mut FFTContainer) { FFTContainer::destroy(this) }
}

#[inline]
pub unsafe fn copy_and_zero_extend(dst: *mut usize, src: *const usize, digits_to_copy: i32, total_bytes: usize) {
    let bytes_to_copy = (digits_to_copy as usize).wrapping_mul(size_of::<usize>());
    rt::memcpy(dst as *mut rt::c_void, src as *const rt::c_void, bytes_to_copy);
    rt::memset(dst.offset(digits_to_copy as isize) as *mut rt::c_void, 0i32, total_bytes.wrapping_sub(bytes_to_copy));
}

impl FFTContainer {
    /// Reads {X} into the FFTContainer's internal storage, dividing it into chunks
    /// while doing so; then performs the forward FFT.
    pub unsafe fn start_default(this: *mut Self, mut x: Digits, mut chunk_size: u32, theta: i32, omega: i32) {
        let mut len = Digits::len(&raw mut x);
        let mut pointer = x.digits();
        let part_length_in_bytes = (*this).length as usize * size_of::<usize>();
        let mut current_theta: i32 = 0;
        let mut i: u32 = 0;
        while i < (*this).n && len > 0 {
            chunk_size = chunk_size.min(len);
            // For invocations via multiply_fft_inner, X.len() == n_ * chunk_size + 1,
            // because the outer layer's "K" is passed as the inner layer's "N".
            // Since X is (mod Fn)-normalized on the outer layer, there is the rare
            // corner case where X[n_ * chunk_size] == 1. Detect that case, and handle
            // the extra bit as part of the last chunk; we always have the space.
            if i == (*this).n.wrapping_sub(1) && len == chunk_size.wrapping_add(1) {
                chunk_size = chunk_size.wrapping_add(1);
            }
            if current_theta != 0 {
                // Multiply with theta^i, and reduce modulo 2^K + 1.
                // We pass theta as a shift amount; it really means 2^theta.
                copy_and_zero_extend(Self::temp(this), pointer, chunk_size as i32, part_length_in_bytes);
                shift_mod_fn(*(*this).part.index(i as usize), Self::temp(this), current_theta, (*this).k, chunk_size);
            } else {
                copy_and_zero_extend(*(*this).part.index(i as usize), pointer, chunk_size as i32, part_length_in_bytes);
            }
            pointer = pointer.offset(chunk_size as isize);
            len = len.wrapping_sub(chunk_size);
            i += 1;
            current_theta = current_theta.wrapping_add(theta);
        }
        while i < (*this).n {
            rt::memset(*(*this).part.index(i as usize) as *mut rt::c_void, 0i32, part_length_in_bytes);
            i += 1;
        }
        Self::fft_return_shuffled_threadsafe(this, 0, (*this).n, omega, Self::temp(this));
    }

    /// This version of Start is optimized for the case where ~half of the
    /// container will be filled with padding zeros.
    pub unsafe fn start(this: *mut Self, mut x: Digits, mut chunk_size: u32, theta: i32, omega: i32) {
        let mut len = Digits::len(&raw mut x);
        if len > (*this).n.wrapping_mul(chunk_size) / 2 {
            Self::start_default(this, x, chunk_size, theta, omega);
            return;
        }
        let mut pointer = x.digits();
        let part_length_in_bytes = (*this).length as usize * size_of::<usize>();
        let nhalf = (*this).n / 2;
        // Unrolled first iteration.
        chunk_size = chunk_size.min(len);
        copy_and_zero_extend(*(*this).part.index(0), pointer, chunk_size as i32, part_length_in_bytes);
        copy_and_zero_extend(*(*this).part.index(nhalf as usize), pointer, chunk_size as i32, part_length_in_bytes);
        pointer = pointer.offset(chunk_size as isize);
        len = len.wrapping_sub(chunk_size);
        let mut i: u32 = 1;
        while i < nhalf && len > 0 {
            chunk_size = chunk_size.min(len);
            copy_and_zero_extend(*(*this).part.index(i as usize), pointer, chunk_size as i32, part_length_in_bytes);
            let w = omega.wrapping_mul(i as i32);
            shift_mod_fn(
                *(*this).part.index((i + nhalf) as usize),
                *(*this).part.index(i as usize),
                w,
                (*this).k,
                chunk_size,
            );
            pointer = pointer.offset(chunk_size as isize);
            len = len.wrapping_sub(chunk_size);
            i += 1;
        }
        while i < nhalf {
            rt::memset(*(*this).part.index(i as usize) as *mut rt::c_void, 0i32, part_length_in_bytes);
            rt::memset(*(*this).part.index((i + nhalf) as usize) as *mut rt::c_void, 0i32, part_length_in_bytes);
            i += 1;
        }
        Self::fft_recurse(this, 0, nhalf, omega, Self::temp(this));
    }

    /// Forward transformation.
    /// We use the "DIF" aka "decimation in frequency" transform, because it
    /// leaves the result in "bit reversed" order, which is precisely what we
    /// need as input for the "DIT" aka "decimation in time" backwards transform.
    pub unsafe fn fft_return_shuffled_threadsafe(this: *mut Self, start: u32, len: u32, omega: i32, temp: *mut usize) {
        let half = len / 2;
        sum_diff(
            *(*this).part.index(start as usize),
            *(*this).part.index(start.wrapping_add(half) as usize),
            *(*this).part.index(start as usize),
            *(*this).part.index(start.wrapping_add(half) as usize),
            (*this).length,
        );
        for k in 1..half {
            sum_diff(
                *(*this).part.index(start.wrapping_add(k) as usize),
                temp,
                *(*this).part.index(start.wrapping_add(k) as usize),
                *(*this).part.index(start.wrapping_add(half).wrapping_add(k) as usize),
                (*this).length,
            );
            let w = omega.wrapping_mul(k as i32);
            shift_mod_fn(
                *(*this).part.index(start.wrapping_add(half).wrapping_add(k) as usize),
                temp,
                w,
                (*this).k,
                0x7FFFFFFF,
            );
        }
        Self::fft_recurse(this, start, half, omega, temp);
    }

    /// Recursive step of the above, factored out for additional callers.
    pub unsafe fn fft_recurse(this: *mut Self, start: u32, half: u32, omega: i32, temp: *mut usize) {
        if half > 1 {
            Self::fft_return_shuffled_threadsafe(this, start, half, 2i32.wrapping_mul(omega), temp);
            Self::fft_return_shuffled_threadsafe(this, start.wrapping_add(half), half, 2i32.wrapping_mul(omega), temp);
        }
    }

    /// Backward transformation.
    /// We use the "DIT" aka "decimation in time" transform here, because it
    /// turns bit-reversed input into normally sorted output.
    pub unsafe fn backward_fft(this: *mut Self, start: u32, len: u32, omega: i32) {
        Self::backward_fft_threadsafe(this, start, len, omega, Self::temp(this));
    }

    pub unsafe fn backward_fft_threadsafe(this: *mut Self, start: u32, len: u32, omega: i32, temp: *mut usize) {
        let half = len / 2;
        // Don't recurse for half == 2, as pointwise_multiply already performed
        // the first level of the backwards FFT.
        if half > 2 {
            Self::backward_fft_threadsafe(this, start, half, 2i32.wrapping_mul(omega), temp);
            Self::backward_fft_threadsafe(this, start.wrapping_add(half), half, 2i32.wrapping_mul(omega), temp);
        }
        sum_diff(
            *(*this).part.index(start as usize),
            *(*this).part.index(start.wrapping_add(half) as usize),
            *(*this).part.index(start as usize),
            *(*this).part.index(start.wrapping_add(half) as usize),
            (*this).length,
        );
        for k in 1..half {
            let w = (omega as u32).wrapping_mul(len.wrapping_sub(k)) as i32;
            shift_mod_fn(
                temp,
                *(*this).part.index(start.wrapping_add(half).wrapping_add(k) as usize),
                w,
                (*this).k,
                0x7FFFFFFF,
            );
            sum_diff(
                *(*this).part.index(start.wrapping_add(k) as usize),
                *(*this).part.index(start.wrapping_add(half).wrapping_add(k) as usize),
                *(*this).part.index(start.wrapping_add(k) as usize),
                temp,
                (*this).length,
            );
        }
    }

    /// Recombines the result's parts into {Z}, after backwards FFT.
    pub unsafe fn normalize_and_recombine(this: *mut Self, omega: i32, m: i32, mut z: RWDigits, chunk_size: u32) {
        RWDigits::clear(&raw mut z);
        let mut z_index: u32 = 0;
        let shift = ((*this).n as i32).wrapping_mul(omega).wrapping_sub(m);
        let mut i: u32 = 0;
        while i < (*this).n {
            let part = *(*this).part.index(i as usize);
            shift_mod_fn(Self::temp(this), part, shift, (*this).k, 0x7FFFFFFF);
            let mut carry: usize = 0;
            let mut zi = z_index;
            let mut j: u32 = 0;
            while j < (*this).length && zi < Digits::len(&raw mut z.base) {
                let a = digit_add3(
                    WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, zi)),
                    *(*this).temp.index_2(j as usize),
                    carry,
                    &raw mut carry,
                );
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, zi), a);
                j += 1;
                zi += 1;
            }
            while j < (*this).length {
                j += 1;
            }
            if carry != 0 {
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, zi), carry);
            }
            i += 1;
            z_index = z_index.wrapping_add(chunk_size);
        }
    }
}

/// Helper function for {counter_weight_and_recombine} below.
pub unsafe fn should_be_negative(x: *const usize, xlen: u32, threshold: usize, s: i32) -> bool {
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
    pub unsafe fn counter_weight_and_recombine(this: *mut Self, theta: i32, m: i32, mut z: RWDigits, s: u32) {
        RWDigits::clear(&raw mut z);
        let mut z_index: u32 = 0;
        let mut k: u32 = 0;
        while k < (*this).n {
            let mut shift = theta.wrapping_neg().wrapping_mul(k as i32).wrapping_sub(m);
            if shift < 0 {
                shift = (shift as u32).wrapping_add(2u32.wrapping_mul((*this).n).wrapping_mul(theta as u32)) as i32;
            }
            let input = *(*this).part.index(k as usize);
            shift_mod_fn(Self::temp(this), input, shift, (*this).k, 0x7FFFFFFF);
            let remaining_z = Digits::len(&raw mut z.base).wrapping_sub(z_index);
            if should_be_negative(Self::temp(this), (*this).length, (k + 1) as usize, s as i32) {
                // Subtract F_n from input before adding to result. We use the following
                // transformation (knowing that X < F_n):
                // Z + (X - F_n) == Z - (F_n - X)
                let mut borrow_z: usize = 0;
                let mut borrow_fn: usize = 0;
                // i == 0:
                let d = digit_sub(1, *(*this).temp.index_2(0), &raw mut borrow_fn);
                let a = digit_sub(
                    WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, z_index)),
                    d,
                    &raw mut borrow_z,
                );
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index), a);
                let mut i: u32 = 1;
                while i < (*this).k && i < remaining_z {
                    let d = digit_sub2(0, *(*this).temp.index_2(i as usize), borrow_fn, &raw mut borrow_fn);
                    let a_2 = digit_sub2(
                        WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, z_index.wrapping_add(i))),
                        d,
                        borrow_z,
                        &raw mut borrow_z,
                    );
                    WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index.wrapping_add(i)), a_2);
                    i += 1;
                }
                while i < (*this).length && i < remaining_z {
                    let d = digit_sub2(1, *(*this).temp.index_2(i as usize), borrow_fn, &raw mut borrow_fn);
                    let a_2 = digit_sub2(
                        WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, z_index.wrapping_add(i))),
                        d,
                        borrow_z,
                        &raw mut borrow_z,
                    );
                    WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index.wrapping_add(i)), a_2);
                    i += 1;
                }
                while borrow_z > 0 && i < remaining_z {
                    let a_2 = digit_sub(
                        WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, z_index.wrapping_add(i))),
                        borrow_z,
                        &raw mut borrow_z,
                    );
                    WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index.wrapping_add(i)), a_2);
                    i += 1;
                }
            } else {
                let mut carry: usize = 0;
                let mut i: u32 = 0;
                while i < (*this).length && i < remaining_z {
                    let a = digit_add3(
                        WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, z_index.wrapping_add(i))),
                        *(*this).temp.index_2(i as usize),
                        carry,
                        &raw mut carry,
                    );
                    WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index.wrapping_add(i)), a);
                    i += 1;
                }
                while i < (*this).length {
                    i += 1;
                }
                while carry > 0 && i < remaining_z {
                    let a = digit_add2(
                        WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, z_index.wrapping_add(i))),
                        carry,
                        &raw mut carry,
                    );
                    WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index.wrapping_add(i)), a);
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
    params: *const Parameters,
    processor: *mut ProcessorImpl,
) {
    let omega: i32 = 2i32.wrapping_mul((*params).r); // really: 2^(2r)
    let theta = (*params).r; // really: 2^r
    rt::object!(a = FFTContainer::construct((*params).n, (*params).k, processor));
    FFTContainer::start_default(a, x, (*params).s, theta, omega);
    rt::object!(b = FFTContainer::construct((*params).n, (*params).k, processor));
    FFTContainer::start_default(b, y, (*params).s, theta, omega);
    FFTContainer::pointwise_multiply(a, b);
    if ProcessorImpl::should_terminate(processor) {
        return;
    }
    let c = a;
    FFTContainer::backward_fft(c, 0, (*params).n, omega);
    FFTContainer::counter_weight_and_recombine(c, theta, (*params).m, z, (*params).s);
}

impl FFTContainer {
    /// Actual implementation of pointwise multiplications.
    pub unsafe fn do_pointwise_multiplication(
        this: *mut Self,
        other: *const Self,
        start: u32,
        end: u32,
        temp: *mut usize,
    ) {
        // The (K_ & 3) != 0 condition makes sure that the inner FFT gets
        // to split the work into at least 4 chunks.
        let use_fft = (*this).length >= FFT_INNER_THRESHOLD && ((*this).k & 3) == 0;
        let mut params = Parameters::new();
        if use_fft {
            compute_parameters_inner((*this).k, &raw mut params);
        }
        let mut result = RWDigits::new(temp, 2u32.wrapping_mul((*this).length));
        for i in start..end {
            let a = Digits::with_mem_2(*(*this).part.index(i as usize), (*this).length);
            let b = Digits::with_mem_2(*(*other).part.index(i as usize), (*this).length);
            if use_fft {
                multiply_fft_inner(result, a, b, &raw const params, (*this).processor);
            } else {
                ProcessorImpl::multiply((*this).processor, result, a, b);
            }
            if ProcessorImpl::should_terminate((*this).processor) {
                return;
            }
            mod_fn_double_width(*(*this).part.index(i as usize), RWDigits::digits(&raw mut result), (*this).length);
            // To improve cache friendliness, we perform the first level of the
            // backwards FFT here.
            if (i & 1) == 1 {
                sum_diff(
                    *(*this).part.index(i.wrapping_sub(1) as usize),
                    *(*this).part.index(i as usize),
                    *(*this).part.index(i.wrapping_sub(1) as usize),
                    *(*this).part.index(i as usize),
                    (*this).length,
                );
            }
        }
    }

    /// Convenient entry point for pointwise multiplications.
    pub unsafe fn pointwise_multiply(this: *mut Self, other: *const Self) {
        Self::do_pointwise_multiplication(this, other, 0, (*this).n, Self::temp(this));
    }
}

impl ProcessorImpl {
    //
    // Part 4: Tying everything together into a multiplication algorithm.

    // TODO(jkummerow): Consider doing a "Mersenne transform" and CRT reconstruction
    // of the final result. Might yield a few percent of perf improvement.

    // TODO(jkummerow): Consider implementing the "sqrt(2) trick".
    // Gaudry/Kruppa/Zimmerman report that it saved them around 10%.

    pub unsafe fn multiply_fft(this: *mut Self, mut z: RWDigits, mut x: Digits, mut y: Digits) {
        // TODO(jkummerow): Determine a good threshold value. Earlier experiments
        // suggested that "a few hundred" might work well.
        let mut params = Parameters::new();
        if x.eq(y) {
            // Squaring.
            let m = get_parameters(Digits::len(&raw mut x).wrapping_mul(2), &raw mut params);
            let omega = params.r; // really: 2^r
            rt::object!(a = FFTContainer::construct(params.n, params.k, this));
            FFTContainer::start(a, x, params.s, 0, omega);
            FFTContainer::pointwise_multiply(a, a);
            if Self::should_terminate(this) {
                return;
            }
            FFTContainer::backward_fft(a, 0, params.n, omega);
            FFTContainer::normalize_and_recombine(a, omega, m, z, params.s);
        } else if Digits::len(&raw mut x) > Digits::len(&raw mut y).wrapping_mul(ASYMMETRIC_CHUNKING_THRESHOLD) {
            // Asymmetric input sizes. Proceed in chunks. See {multiply_toom_cook()}.
            let k = Digits::len(&raw mut y);
            let m = get_parameters(k.wrapping_mul(2), &raw mut params);
            let omega = params.r; // really: 2^r
            // The container {b} only needs to be initialized once, whereas {a} will
            // be reused for each chunk.
            rt::object!(b = FFTContainer::construct(params.n, params.k, this));
            FFTContainer::start(b, y, params.s, 0, omega);
            rt::object!(a = FFTContainer::construct(params.n, params.k, this));
            // Unroll the first iteration to initialize {Z}.
            let x0 = Digits::with_src(x, 0, k);
            FFTContainer::start(a, x0, params.s, 0, omega);
            FFTContainer::pointwise_multiply(a, b);
            if Self::should_terminate(this) {
                return;
            }
            FFTContainer::backward_fft(a, 0, params.n, omega);
            FFTContainer::normalize_and_recombine(a, omega, m, z, params.s);
            // Then loop for the remaining chunks.
            rt::scoped!(
                ScratchDigits,
                t = ScratchDigits::new(2u32.wrapping_mul(k), Processor::platform(this as *mut Processor))
            );
            let mut i = k;
            while i < Digits::len(&raw mut x) {
                let xi = Digits::with_src(x, i, k);
                FFTContainer::start(a, xi, params.s, 0, omega);
                FFTContainer::pointwise_multiply(a, b);
                if Self::should_terminate(this) {
                    return;
                }
                FFTContainer::backward_fft(a, 0, params.n, omega);
                FFTContainer::normalize_and_recombine(a, omega, m, t.base, params.s);
                add_and_return_overflow(RWDigits::add(&raw mut z, i), t.base.base); // Can't overflow.
                i = i.wrapping_add(k);
            }
        } else {
            // Similar-ish sized inputs. Handle them in one go.
            let m = get_parameters(Digits::len(&raw mut x).wrapping_add(Digits::len(&raw mut y)), &raw mut params);
            let omega = params.r; // really: 2^r
            rt::object!(a = FFTContainer::construct(params.n, params.k, this));
            FFTContainer::start(a, x, params.s, 0, omega);
            rt::object!(b = FFTContainer::construct(params.n, params.k, this));
            FFTContainer::start(b, y, params.s, 0, omega);
            FFTContainer::pointwise_multiply(a, b);
            if Self::should_terminate(this) {
                return;
            }
            FFTContainer::backward_fft(a, 0, params.n, omega);
            FFTContainer::normalize_and_recombine(a, omega, m, z, params.s);
        }
    }
}

/// TODO(jkummerow): Determine a good threshold value. Earlier experiments
/// suggested that "a few hundred" might work well.
pub const ASYMMETRIC_CHUNKING_THRESHOLD: u32 = 100;

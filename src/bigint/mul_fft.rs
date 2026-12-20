// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/mul-fft.cc

use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_5c72d, make_unique_for_overwrite, unique_ptr_usize_ptr_array};
use crate::src::bigint::bigint::{
    BitLength, Digits, Platform_Deleter, Platform_vtable, Processor, RWDigits, RWDigits_WritableDigitReference,
    digit_add2, digit_add3, digit_sub, digit_sub2, kDigitBits, kFftInnerThreshold, kLog2DigitBits,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits};
use crate::src::bigint::util::{CountTrailingZeros, RoundUp};
use crate::src::bigint::vector_arithmetic::AddAndReturnOverflow;

// FFT-based multiplication, due to Schönhage and Strassen.
// This implementation mostly follows the description given in:
// Christoph Lüders: Fast Multiplication of Large Integers,
// http://arxiv.org/abs/1503.04955

//
// Part 1: Functions for "mod F_n" arithmetic.
// F_n is of the shape 2^K + 1, and for convenience we use K to count the
// number of digits rather than the number of bits, so F_n (or K) are implicit
// and deduced from the length {len} of the digits array.

/// Helper function for {ModFn} below.
pub unsafe fn ModFn_Helper(x: *mut usize, len: u32, high: isize) {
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
pub unsafe fn ModFn(x: *mut usize, len: u32) {
    let K = len.wrapping_sub(1);
    let mut high = *x.offset(K as isize) as isize;
    if high == 0 {
        return;
    }
    ModFn_Helper(x, len, high);
    high = *x.offset(K as isize) as isize;
    if high == 0 {
        return;
    }
    ModFn_Helper(x, len, high);
    high = *x.offset(K as isize) as isize;
    if high == -1 {
        ModFn_Helper(x, len, high);
    }
}

/// {dest} := {src} mod F_n, assuming that {src} is about twice as long as F_n
/// (e.g. after multiplication of two numbers that were mod-F_n-normalized
/// before).
/// {len} is length of {dest}; {src} is twice as long.
pub unsafe fn ModFnDoubleWidth(dest: *mut usize, src: *const usize, len: u32) {
    let K = len.wrapping_sub(1);
    let mut borrow: usize = 0;
    for i in 0..K {
        *dest.offset(i as isize) =
            digit_sub2(*src.offset(i as isize), *src.offset(i.wrapping_add(K) as isize), borrow, &raw mut borrow);
    }
    *dest.offset(K as isize) = digit_sub2(0, *src.offset(2u32.wrapping_mul(K) as isize), borrow, &raw mut borrow);
    // {borrow} may be non-zero here, that's OK as {ModFn} will take care of it.
    ModFn(dest, len);
}

/// Sets {sum} := {a} + {b} and {diff} := {a} - {b}, which is more efficient
/// than computing sum and difference separately. Applies "mod F_n" normalization
/// to both results.
pub unsafe fn SumDiff(sum: *mut usize, diff: *mut usize, a: *const usize, b: *const usize, len: u32) {
    let mut carry: usize = 0;
    let mut borrow: usize = 0;
    for i in 0..len {
        // Read both values first, because inputs and outputs can overlap.
        let ai = *a.offset(i as isize);
        let bi = *b.offset(i as isize);
        *sum.offset(i as isize) = digit_add3(ai, bi, carry, &raw mut carry);
        *diff.offset(i as isize) = digit_sub2(ai, bi, borrow, &raw mut borrow);
    }
    ModFn(sum, len);
    ModFn(diff, len);
}

/// {result} := ({input} << shift) mod F_n, where shift >= K.
pub unsafe fn ShiftModFn_Large(result: *mut usize, input: *const usize, mut digit_shift: u32, bits_shift: i32, K: u32) {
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
    digit_shift = digit_shift.wrapping_sub(K);
    let mut borrow: usize = 0;
    if bits_shift == 0 {
        let mut carry: usize = 1;
        for i in 0..digit_shift {
            *result.offset(i as isize) =
                digit_add2(*input.offset(i.wrapping_add(K).wrapping_sub(digit_shift) as isize), carry, &raw mut carry);
        }
        *result.offset(digit_shift as isize) =
            digit_sub((*input.offset(K as isize)).wrapping_add(carry), *input.add(0), &raw mut borrow);
        for i in digit_shift.wrapping_add(1)..K {
            let mut d = *input.offset(i.wrapping_sub(digit_shift) as isize);
            *result.offset(i as isize) = digit_sub2(0, d, borrow, &raw mut borrow);
        }
    } else {
        let mut add_carry: usize = 1;
        let mut input_carry = (*input.offset(K.wrapping_sub(digit_shift).wrapping_sub(1) as isize))
            .wrapping_shr(kDigitBits.wrapping_sub(bits_shift) as u32);
        for i in 0..digit_shift {
            let mut d = *input.offset(i.wrapping_add(K).wrapping_sub(digit_shift) as isize);
            let summand = d.wrapping_shl(bits_shift as u32) | input_carry;
            *result.offset(i as isize) = digit_add2(summand, add_carry, &raw mut add_carry);
            input_carry = d.wrapping_shr(kDigitBits.wrapping_sub(bits_shift) as u32);
        }
        // result[digit_shift] = (add_carry + iK_part) - i0_part
        let mut d = *input.offset(K as isize);
        let iK_part = d.wrapping_shl(bits_shift as u32) | input_carry;
        let mut iK_carry = d.wrapping_shr(kDigitBits.wrapping_sub(bits_shift) as u32);
        let sum = digit_add2(add_carry, iK_part, &raw mut add_carry);
        // {iK_carry} is less than a full digit, so we can merge {add_carry}
        // into it without overflow.
        iK_carry = iK_carry.wrapping_add(add_carry);
        d = *input.add(0);
        let i0_part = d.wrapping_shl(bits_shift as u32);
        *result.offset(digit_shift as isize) = digit_sub(sum, i0_part, &raw mut borrow);
        input_carry = d.wrapping_shr(kDigitBits.wrapping_sub(bits_shift) as u32);
        if digit_shift.wrapping_add(1) < K {
            d = *input.add(1);
            let subtrahend = d.wrapping_shl(bits_shift as u32) | input_carry;
            *result.offset(digit_shift.wrapping_add(1) as isize) =
                digit_sub2(iK_carry, subtrahend, borrow, &raw mut borrow);
            input_carry = d.wrapping_shr(kDigitBits.wrapping_sub(bits_shift) as u32);
        }
        for i in digit_shift.wrapping_add(2)..K {
            let mut d = *input.offset(i.wrapping_sub(digit_shift) as isize);
            let subtrahend = d.wrapping_shl(bits_shift as u32) | input_carry;
            *result.offset(i as isize) = digit_sub2(0, subtrahend, borrow, &raw mut borrow);
            input_carry = d.wrapping_shr(kDigitBits.wrapping_sub(bits_shift) as u32);
        }
    }
    // The virtual 1 in result[K] should be eliminated by {borrow}. If there
    // is no borrow, then the virtual initialization was too much. Subtract
    // 2^K + 1.
    *result.offset(K as isize) = 0;
    if borrow != 1 {
        borrow = 1;
        for i in 0..K {
            *result.offset(i as isize) = digit_sub(*result.offset(i as isize), borrow, &raw mut borrow);
            if borrow == 0 {
                break;
            }
        }
        if borrow != 0 {
            // The result must be 2^K.
            for i in 0..K {
                *result.offset(i as isize) = 0;
            }
            *result.offset(K as isize) = 1;
        }
    }
}

/// Sets {result} := {input} * 2^{power_of_two} mod 2^{K} + 1.
/// This function is highly relevant for overall performance.
pub unsafe fn ShiftModFn(result: *mut usize, input: *const usize, power_of_two: i32, K: u32, zero_above: u32) {
    // The modulo-reduction amounts to a subtraction, which we combine
    // with the shift as follows:
    //   input  =  [ iK ][iK-1] ....  .... [ i1 ][ i0 ]
    //   result =        [iX-1] .... [ i0 ] <---------- shift by {power_of_two}
    //            -                  [ iK ] .... [ iX ]
    // where "X" is the index "K - digit_shift".
    let mut digit_shift = (power_of_two / kDigitBits) as u32;
    let bits_shift = power_of_two % kDigitBits;
    // By an analogous construction to the "digit_shift >= K" case,
    // it turns out that:
    //    x * 2^{2K+m} == x * 2^m   mod 2^K + 1.
    while digit_shift >= 2u32.wrapping_mul(K) {
        digit_shift = digit_shift.wrapping_sub(2u32.wrapping_mul(K)); // Faster than '%'!
    }
    if digit_shift >= K {
        ShiftModFn_Large(result, input, digit_shift, bits_shift, K);
        return;
    }
    let mut borrow: usize = 0;
    if bits_shift == 0 {
        // We do a single pass over {input}, starting by copying digits [i1] to
        // [iX-1] to result indices digit_shift+1 to K-1.
        let mut i: u32 = 1;
        // Read input digits unless we know they are zero.
        let mut cap = K.wrapping_sub(digit_shift).min(zero_above);
        while i < cap {
            *result.offset(i.wrapping_add(digit_shift) as isize) = *input.offset(i as isize);
            i = i.wrapping_add(1);
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        while i < K.wrapping_sub(digit_shift) {
            *result.offset(i.wrapping_add(digit_shift) as isize) = 0;
            i = i.wrapping_add(1);
        }
        // Second phase: subtract input digits [iX] to [iK] from (virtually) zero-
        // initialized result indices 0 to digit_shift-1.
        cap = K.min(zero_above);
        while i < cap {
            let d = *input.offset(i as isize);
            *result.offset(i.wrapping_sub(K).wrapping_add(digit_shift) as isize) =
                digit_sub2(0, d, borrow, &raw mut borrow);
            i = i.wrapping_add(1);
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        while i < K {
            *result.offset(i.wrapping_sub(K).wrapping_add(digit_shift) as isize) =
                digit_sub(0, borrow, &raw mut borrow);
            i = i.wrapping_add(1);
        }
        // Last step: subtract [iK] from [i0] and store at result index digit_shift.
        *result.offset(digit_shift as isize) =
            digit_sub2(*input.add(0), *input.offset(K as isize), borrow, &raw mut borrow);
    } else {
        // Same flow as before, but taking bits_shift != 0 into account.
        // First phase: result indices digit_shift+1 to K.
        let mut carry: usize = 0;
        let mut i: u32 = 0;
        // Read input digits unless we know they are zero.
        let mut cap = K.wrapping_sub(digit_shift).min(zero_above);
        while i < cap {
            let d = *input.offset(i as isize);
            *result.offset(i.wrapping_add(digit_shift) as isize) = d.wrapping_shl(bits_shift as u32) | carry;
            carry = d.wrapping_shr(kDigitBits.wrapping_sub(bits_shift) as u32);
            i = i.wrapping_add(1);
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        while i < K.wrapping_sub(digit_shift) {
            *result.offset(i.wrapping_add(digit_shift) as isize) = carry;
            carry = 0;
            i = i.wrapping_add(1);
        }
        // Second phase: result indices 0 to digit_shift - 1.
        cap = K.min(zero_above);
        while i < cap {
            let d = *input.offset(i as isize);
            *result.offset(i.wrapping_sub(K).wrapping_add(digit_shift) as isize) =
                digit_sub2(0, d.wrapping_shl(bits_shift as u32) | carry, borrow, &raw mut borrow);
            carry = d.wrapping_shr(kDigitBits.wrapping_sub(bits_shift) as u32);
            i = i.wrapping_add(1);
        }
        // Any remaining work can hard-code the knowledge that input[i] == 0.
        if i < K {
            *result.offset(i.wrapping_sub(K).wrapping_add(digit_shift) as isize) =
                digit_sub2(0, carry, borrow, &raw mut borrow);
            carry = 0;
            i = i.wrapping_add(1);
        }
        while i < K {
            *result.offset(i.wrapping_sub(K).wrapping_add(digit_shift) as isize) =
                digit_sub(0, borrow, &raw mut borrow);
            i = i.wrapping_add(1);
        }
        // Last step: compute result[digit_shift].
        let d = *input.offset(K as isize);
        *result.offset(digit_shift as isize) = digit_sub2(
            *result.offset(digit_shift as isize),
            d.wrapping_shl(bits_shift as u32) | carry,
            borrow,
            &raw mut borrow,
        );
        // No carry left.
    }
    *result.offset(K as isize) = 0;
    let mut i = digit_shift.wrapping_add(1);
    while i <= K && borrow > 0 {
        *result.offset(i as isize) = digit_sub(*result.offset(i as isize), borrow, &raw mut borrow);
        i = i.wrapping_add(1);
    }
    if borrow > 0 {
        // Underflow means we subtracted too much. Add 2^K + 1.
        let mut carry: usize = 1;
        let mut i: u32 = 0;
        while i <= K {
            *result.offset(i as isize) = digit_add2(*result.offset(i as isize), carry, &raw mut carry);
            if carry == 0 {
                break;
            }
            i = i.wrapping_add(1);
        }
        *result.offset(K as isize) = digit_add2(*result.offset(K as isize), 1, &raw mut carry);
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
    pub K: u32,
    pub n: u32,
    pub s: u32,
    pub r: i32,
}

impl Parameters {
    #[inline]
    pub unsafe fn new() -> Self { Self { m: 0, K: 0, n: 0, s: 0, r: 0 } }
}

/// Computes parameters for the main calculation, given a bit length {N} and
/// an {m}. See the paper for details.
pub unsafe fn ComputeParameters(mut N: u32, m: i32, params: *mut Parameters) {
    N = N.wrapping_mul(kDigitBits as u32);
    let n = 1i32.wrapping_shl(m as u32) as u32; // 2^m
    let nhalf = n >> 1;
    let mut s = N.wrapping_add(n).wrapping_sub(1).wrapping_shr(m as u32); // ceil(N/n)
    s = RoundUp(s as i32, kDigitBits) as u32;
    let mut K = (m as u32).wrapping_add(2u32.wrapping_mul(s)).wrapping_add(1); // K must be at least this big...
    K = RoundUp(K as i32, nhalf as i32) as u32; // ...and a multiple of n/2.
    let mut r = K.wrapping_shr(m.wrapping_sub(1) as u32); // Which multiple?
    // We want recursive calls to make progress, so force K to be a multiple
    // of 8 if it's above the recursion threshold. Otherwise, K must be a
    // multiple of kDigitBits.
    let threshold: i32 =
        if K.wrapping_add(1) >= kFftInnerThreshold * kDigitBits as u32 { 3 + kLog2DigitBits } else { kLog2DigitBits };
    let mut K_tz = CountTrailingZeros(K);
    while K_tz < threshold {
        K = K.wrapping_add(1u32.wrapping_shl(K_tz as u32));
        r = K.wrapping_shr(m.wrapping_sub(1) as u32);
        K_tz = CountTrailingZeros(K);
    }
    (*params).K = K / kDigitBits as u32;
    (*params).s = s / kDigitBits as u32;
    (*params).n = n;
    (*params).r = r as i32;
}

/// Computes parameters for recursive invocations ("inner layer").
pub unsafe fn ComputeParameters_Inner(mut N: u32, params: *mut Parameters) {
    let max_m = CountTrailingZeros(N);
    let N_bits = BitLength(N as i32);
    let mut m = N_bits.wrapping_sub(4); // Don't let s get too small.
    m = max_m.min(m);
    N = N.wrapping_mul(kDigitBits as u32);
    let n = 1i32.wrapping_shl(m as u32) as u32; // 2^m
    // We can't round up s in the inner layer, because N = n*s is fixed.
    let s = N.wrapping_shr(m as u32);
    let mut K = (m as u32).wrapping_add(2u32.wrapping_mul(s)).wrapping_add(1); // K must be at least this big...
    K = RoundUp(K as i32, n as i32) as u32; // ...and a multiple of n and kDigitBits.
    K = RoundUp(K as i32, kDigitBits) as u32;
    (*params).r = K.wrapping_shr(m as u32) as i32; // Which multiple?
    (*params).K = K / kDigitBits as u32;
    (*params).s = s / kDigitBits as u32;
    (*params).n = n;
    (*params).m = m;
}

pub unsafe fn PredictInnerK(N: u32) -> u32 {
    let mut params = Parameters::new();
    ComputeParameters_Inner(N, &raw mut params);
    params.K
}

/// Applies heuristics to decide whether {m} should be decremented, by looking
/// at what would happen to {K} and {s} if {m} was decremented.
pub unsafe fn ShouldDecrementM(
    current: *const Parameters,
    next: *const Parameters,
    after_next: *const Parameters,
) -> bool {
    // K == 64 seems to work particularly well.
    if (*current).K == 64 && (*next).K >= 112 {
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
    let factor = (*after_next).K as f64 / (*current).K as f64;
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
    if (*current).K >= 160 && (*current).K < 250 && PredictInnerK((*next).K) < 28 {
        return true;
    }
    // If we found no reason to decrement, keep m as large as possible.
    false
}

/// Decides what parameters to use for a given input bit length {N}.
/// Returns the chosen m.
pub unsafe fn GetParameters(N: u32, params: *mut Parameters) -> i32 {
    let N_bits = BitLength(N as i32);
    let mut max_m = N_bits.wrapping_sub(3); // Larger m make s too small.
    max_m = kLog2DigitBits.max(max_m); // Smaller m break the logic below.
    let mut m = max_m;
    let mut current = Parameters::new();
    ComputeParameters(N, m, &raw mut current);
    let mut next = Parameters::new();
    ComputeParameters(N, m.wrapping_sub(1), &raw mut next);
    while m > 2 {
        let mut after_next = Parameters::new();
        ComputeParameters(N, m.wrapping_sub(2), &raw mut after_next);
        if ShouldDecrementM(&raw const current, &raw const next, &raw const after_next) {
            m = m.wrapping_sub(1);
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
    pub n_: u32,
    /// Always length_ - 1.
    pub K_: u32,
    /// Length of each part, in digits.
    pub length_: u32,
    pub processor_: *mut ProcessorImpl,
    /// Combined storage of all parts.
    pub storage_: __Cr_unique_ptr_5c72d<Platform_Deleter, usize>,
    /// Pointers to each part.
    pub part_: unique_ptr_usize_ptr_array,
    /// Temporary storage with size 2 * length_.
    pub temp_: __Cr_unique_ptr_5c72d<Platform_Deleter, usize>,
}

impl rt::Destroy for FFTContainer {
    #[inline(always)]
    unsafe fn destroy(this: *mut FFTContainer) { FFTContainer::dtor(this) }
}

impl FFTContainer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::__Cr_dtor_b0c75(&raw mut (*this).temp_);
        unique_ptr_usize_ptr_array::__Cr_dtor_1d923(&raw mut (*this).part_);
        __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::__Cr_dtor_b0c75(&raw mut (*this).storage_);
    }

    /// {n} is the number of chunks, whose length is {K}+1.
    /// {K} determines F_n = 2^(K * kDigitBits) + 1.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, n: u32, K: u32, processor: *mut ProcessorImpl) {
        (*this).n_ = n;
        (*this).K_ = K;
        (*this).length_ = K.wrapping_add(1);
        (*this).processor_ = processor;
        let this_1 = Processor::platform((*this).processor_ as *mut Processor);
        (*this).storage_ = __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::new_Deleter_ref(
            ((**(this_1 as *const *const Platform_vtable)).Allocate)(
                this_1,
                (*this).length_.wrapping_mul((*this).n_) as usize,
            ),
            Platform_Deleter::new(Processor::platform((*this).processor_ as *mut Processor)),
        );
        (*this).part_ = make_unique_for_overwrite::<*mut usize>(n as usize);
        let this_2 = Processor::platform((*this).processor_ as *mut Processor);
        (*this).temp_ = __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::new_Deleter_ref(
            ((**(this_2 as *const *const Platform_vtable)).Allocate)(this_2, (*this).length_.wrapping_mul(2) as usize),
            Platform_Deleter::new(Processor::platform((*this).processor_ as *mut Processor)),
        );
        let mut ptr = (*this).storage_.__Cr_get_const_d80cf();
        let mut i: u32 = 0;
        while i < n {
            *(*this).part_.__Cr_op_index_usize_const_49957(i as usize) = ptr;
            i = i.wrapping_add(1);
            ptr = ptr.offset((*this).length_ as isize);
        }
    }

    #[inline]
    pub unsafe fn temp(this: *mut Self) -> *mut usize { (*this).temp_.__Cr_get_const_d80cf() }
}

#[inline]
pub unsafe fn CopyAndZeroExtend(dst: *mut usize, src: *const usize, digits_to_copy: i32, total_bytes: usize) {
    let bytes_to_copy = (digits_to_copy as usize).wrapping_mul(size_of::<usize>());
    rt::memcpy(dst as *mut rt::c_void, src as *const rt::c_void, bytes_to_copy);
    rt::memset(dst.offset(digits_to_copy as isize) as *mut rt::c_void, 0i32, total_bytes.wrapping_sub(bytes_to_copy));
}

impl FFTContainer {
    /// Reads {X} into the FFTContainer's internal storage, dividing it into chunks
    /// while doing so; then performs the forward FFT.
    pub unsafe fn Start_Default(this: *mut Self, mut X: Digits, mut chunk_size: u32, theta: i32, omega: i32) {
        let mut len = Digits::len(&raw mut X);
        let mut pointer = X.digits();
        let part_length_in_bytes = ((*this).length_ as usize).wrapping_mul(size_of::<usize>());
        let mut current_theta: i32 = 0;
        let mut i: u32 = 0;
        while i < (*this).n_ && len > 0 {
            chunk_size = chunk_size.min(len);
            // For invocations via MultiplyFFT_Inner, X.len() == n_ * chunk_size + 1,
            // because the outer layer's "K" is passed as the inner layer's "N".
            // Since X is (mod Fn)-normalized on the outer layer, there is the rare
            // corner case where X[n_ * chunk_size] == 1. Detect that case, and handle
            // the extra bit as part of the last chunk; we always have the space.
            if i == (*this).n_.wrapping_sub(1) && len == chunk_size.wrapping_add(1) {
                chunk_size = chunk_size.wrapping_add(1);
            }
            if current_theta != 0 {
                // Multiply with theta^i, and reduce modulo 2^K + 1.
                // We pass theta as a shift amount; it really means 2^theta.
                CopyAndZeroExtend(Self::temp(this), pointer, chunk_size as i32, part_length_in_bytes);
                ShiftModFn(
                    *(*this).part_.__Cr_op_index_usize_const_49957(i as usize),
                    Self::temp(this),
                    current_theta,
                    (*this).K_,
                    chunk_size,
                );
            } else {
                CopyAndZeroExtend(
                    *(*this).part_.__Cr_op_index_usize_const_49957(i as usize),
                    pointer,
                    chunk_size as i32,
                    part_length_in_bytes,
                );
            }
            pointer = pointer.offset(chunk_size as isize);
            len = len.wrapping_sub(chunk_size);
            i = i.wrapping_add(1);
            current_theta = current_theta.wrapping_add(theta);
        }
        while i < (*this).n_ {
            rt::memset(
                *(*this).part_.__Cr_op_index_usize_const_49957(i as usize) as *mut rt::c_void,
                0i32,
                part_length_in_bytes,
            );
            i = i.wrapping_add(1);
        }
        Self::FFT_ReturnShuffledThreadsafe(this, 0, (*this).n_, omega, Self::temp(this));
    }

    /// This version of Start is optimized for the case where ~half of the
    /// container will be filled with padding zeros.
    pub unsafe fn Start(this: *mut Self, mut X: Digits, mut chunk_size: u32, theta: i32, omega: i32) {
        let mut len = Digits::len(&raw mut X);
        if len > (*this).n_.wrapping_mul(chunk_size) / 2 {
            Self::Start_Default(this, X, chunk_size, theta, omega);
            return;
        }
        let mut pointer = X.digits();
        let part_length_in_bytes = ((*this).length_ as usize).wrapping_mul(size_of::<usize>());
        let nhalf = (*this).n_ / 2;
        // Unrolled first iteration.
        chunk_size = chunk_size.min(len);
        CopyAndZeroExtend(
            *(*this).part_.__Cr_op_index_usize_const_49957(0),
            pointer,
            chunk_size as i32,
            part_length_in_bytes,
        );
        CopyAndZeroExtend(
            *(*this).part_.__Cr_op_index_usize_const_49957(nhalf as usize),
            pointer,
            chunk_size as i32,
            part_length_in_bytes,
        );
        pointer = pointer.offset(chunk_size as isize);
        len = len.wrapping_sub(chunk_size);
        let mut i: u32 = 1;
        while i < nhalf && len > 0 {
            chunk_size = chunk_size.min(len);
            CopyAndZeroExtend(
                *(*this).part_.__Cr_op_index_usize_const_49957(i as usize),
                pointer,
                chunk_size as i32,
                part_length_in_bytes,
            );
            let w = omega.wrapping_mul(i as i32);
            ShiftModFn(
                *(*this).part_.__Cr_op_index_usize_const_49957(i.wrapping_add(nhalf) as usize),
                *(*this).part_.__Cr_op_index_usize_const_49957(i as usize),
                w,
                (*this).K_,
                chunk_size,
            );
            pointer = pointer.offset(chunk_size as isize);
            len = len.wrapping_sub(chunk_size);
            i = i.wrapping_add(1);
        }
        while i < nhalf {
            rt::memset(
                *(*this).part_.__Cr_op_index_usize_const_49957(i as usize) as *mut rt::c_void,
                0i32,
                part_length_in_bytes,
            );
            rt::memset(
                *(*this).part_.__Cr_op_index_usize_const_49957(i.wrapping_add(nhalf) as usize) as *mut rt::c_void,
                0i32,
                part_length_in_bytes,
            );
            i = i.wrapping_add(1);
        }
        Self::FFT_Recurse(this, 0, nhalf, omega, Self::temp(this));
    }

    /// Forward transformation.
    /// We use the "DIF" aka "decimation in frequency" transform, because it
    /// leaves the result in "bit reversed" order, which is precisely what we
    /// need as input for the "DIT" aka "decimation in time" backwards transform.
    pub unsafe fn FFT_ReturnShuffledThreadsafe(this: *mut Self, start: u32, len: u32, omega: i32, temp: *mut usize) {
        let half = len / 2;
        SumDiff(
            *(*this).part_.__Cr_op_index_usize_const_49957(start as usize),
            *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(half) as usize),
            *(*this).part_.__Cr_op_index_usize_const_49957(start as usize),
            *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(half) as usize),
            (*this).length_,
        );
        for k in 1..half {
            SumDiff(
                *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(k) as usize),
                temp,
                *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(k) as usize),
                *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(half).wrapping_add(k) as usize),
                (*this).length_,
            );
            let w = omega.wrapping_mul(k as i32);
            ShiftModFn(
                *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(half).wrapping_add(k) as usize),
                temp,
                w,
                (*this).K_,
                0x7FFFFFFF,
            );
        }
        Self::FFT_Recurse(this, start, half, omega, temp);
    }

    /// Recursive step of the above, factored out for additional callers.
    pub unsafe fn FFT_Recurse(this: *mut Self, start: u32, half: u32, omega: i32, temp: *mut usize) {
        if half > 1 {
            Self::FFT_ReturnShuffledThreadsafe(this, start, half, 2i32.wrapping_mul(omega), temp);
            Self::FFT_ReturnShuffledThreadsafe(this, start.wrapping_add(half), half, 2i32.wrapping_mul(omega), temp);
        }
    }

    /// Backward transformation.
    /// We use the "DIT" aka "decimation in time" transform here, because it
    /// turns bit-reversed input into normally sorted output.
    pub unsafe fn BackwardFFT(this: *mut Self, start: u32, len: u32, omega: i32) {
        Self::BackwardFFT_Threadsafe(this, start, len, omega, Self::temp(this));
    }

    pub unsafe fn BackwardFFT_Threadsafe(this: *mut Self, start: u32, len: u32, omega: i32, temp: *mut usize) {
        let half = len / 2;
        // Don't recurse for half == 2, as PointwiseMultiply already performed
        // the first level of the backwards FFT.
        if half > 2 {
            Self::BackwardFFT_Threadsafe(this, start, half, 2i32.wrapping_mul(omega), temp);
            Self::BackwardFFT_Threadsafe(this, start.wrapping_add(half), half, 2i32.wrapping_mul(omega), temp);
        }
        SumDiff(
            *(*this).part_.__Cr_op_index_usize_const_49957(start as usize),
            *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(half) as usize),
            *(*this).part_.__Cr_op_index_usize_const_49957(start as usize),
            *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(half) as usize),
            (*this).length_,
        );
        for k in 1..half {
            let w = (omega as u32).wrapping_mul(len.wrapping_sub(k)) as i32;
            ShiftModFn(
                temp,
                *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(half).wrapping_add(k) as usize),
                w,
                (*this).K_,
                0x7FFFFFFF,
            );
            SumDiff(
                *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(k) as usize),
                *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(half).wrapping_add(k) as usize),
                *(*this).part_.__Cr_op_index_usize_const_49957(start.wrapping_add(k) as usize),
                temp,
                (*this).length_,
            );
        }
    }

    /// Recombines the result's parts into {Z}, after backwards FFT.
    pub unsafe fn NormalizeAndRecombine(this: *mut Self, omega: i32, m: i32, mut Z: RWDigits, chunk_size: u32) {
        RWDigits::Clear(&raw mut Z);
        let mut z_index: u32 = 0;
        let shift = ((*this).n_ as i32).wrapping_mul(omega).wrapping_sub(m);
        let mut i: u32 = 0;
        while i < (*this).n_ {
            let part = *(*this).part_.__Cr_op_index_usize_const_49957(i as usize);
            ShiftModFn(Self::temp(this), part, shift, (*this).K_, 0x7FFFFFFF);
            let mut carry: usize = 0;
            let mut zi = z_index;
            let mut j: u32 = 0;
            while j < (*this).length_ && zi < Digits::len(&raw mut Z.base) {
                let a_1 = digit_add3(
                    RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut Z, zi)),
                    *(*this).temp_.__Cr_op_index_usize_const_5084d(j as usize),
                    carry,
                    &raw mut carry,
                );
                RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, zi), a_1);
                j = j.wrapping_add(1);
                zi = zi.wrapping_add(1);
            }
            while j < (*this).length_ {
                j = j.wrapping_add(1);
            }
            if carry != 0 {
                RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, zi), carry);
            }
            i = i.wrapping_add(1);
            z_index = z_index.wrapping_add(chunk_size);
        }
    }
}

/// Helper function for {CounterWeightAndRecombine} below.
pub unsafe fn ShouldBeNegative(x: *const usize, xlen: u32, threshold: usize, s: i32) -> bool {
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
    /// Same as {NormalizeAndRecombine} above, but for the needs of the recursive
    /// invocation ("inner layer") of FFT multiplication, where an additional
    /// counter-weighting step is required.
    pub unsafe fn CounterWeightAndRecombine(this: *mut Self, theta: i32, m: i32, mut Z: RWDigits, s: u32) {
        RWDigits::Clear(&raw mut Z);
        let mut z_index: u32 = 0;
        let mut k: u32 = 0;
        while k < (*this).n_ {
            let mut shift = theta.wrapping_neg().wrapping_mul(k as i32).wrapping_sub(m);
            if shift < 0 {
                shift = (shift as u32).wrapping_add(2u32.wrapping_mul((*this).n_).wrapping_mul(theta as u32)) as i32;
            }
            let input = *(*this).part_.__Cr_op_index_usize_const_49957(k as usize);
            ShiftModFn(Self::temp(this), input, shift, (*this).K_, 0x7FFFFFFF);
            let remaining_z = Digits::len(&raw mut Z.base).wrapping_sub(z_index);
            if ShouldBeNegative(Self::temp(this), (*this).length_, k.wrapping_add(1) as usize, s as i32) {
                // Subtract F_n from input before adding to result. We use the following
                // transformation (knowing that X < F_n):
                // Z + (X - F_n) == Z - (F_n - X)
                let mut borrow_z: usize = 0;
                let mut borrow_Fn: usize = 0;
                // i == 0:
                let d = digit_sub(1, *(*this).temp_.__Cr_op_index_usize_const_5084d(0), &raw mut borrow_Fn);
                let a_1 = digit_sub(
                    RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut Z, z_index)),
                    d,
                    &raw mut borrow_z,
                );
                RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, z_index), a_1);
                let mut i: u32 = 1;
                while i < (*this).K_ && i < remaining_z {
                    let d = digit_sub2(
                        0,
                        *(*this).temp_.__Cr_op_index_usize_const_5084d(i as usize),
                        borrow_Fn,
                        &raw mut borrow_Fn,
                    );
                    let a_2 = digit_sub2(
                        RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(
                            &raw mut Z,
                            z_index.wrapping_add(i),
                        )),
                        d,
                        borrow_z,
                        &raw mut borrow_z,
                    );
                    RWDigits_WritableDigitReference::op_assign(
                        &mut RWDigits::op_index(&raw mut Z, z_index.wrapping_add(i)),
                        a_2,
                    );
                    i = i.wrapping_add(1);
                }
                while i < (*this).length_ && i < remaining_z {
                    let d = digit_sub2(
                        1,
                        *(*this).temp_.__Cr_op_index_usize_const_5084d(i as usize),
                        borrow_Fn,
                        &raw mut borrow_Fn,
                    );
                    let a_3 = digit_sub2(
                        RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(
                            &raw mut Z,
                            z_index.wrapping_add(i),
                        )),
                        d,
                        borrow_z,
                        &raw mut borrow_z,
                    );
                    RWDigits_WritableDigitReference::op_assign(
                        &mut RWDigits::op_index(&raw mut Z, z_index.wrapping_add(i)),
                        a_3,
                    );
                    i = i.wrapping_add(1);
                }
                while borrow_z > 0 && i < remaining_z {
                    let a_4 = digit_sub(
                        RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(
                            &raw mut Z,
                            z_index.wrapping_add(i),
                        )),
                        borrow_z,
                        &raw mut borrow_z,
                    );
                    RWDigits_WritableDigitReference::op_assign(
                        &mut RWDigits::op_index(&raw mut Z, z_index.wrapping_add(i)),
                        a_4,
                    );
                    i = i.wrapping_add(1);
                }
            } else {
                let mut carry: usize = 0;
                let mut i: u32 = 0;
                while i < (*this).length_ && i < remaining_z {
                    let a_5 = digit_add3(
                        RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(
                            &raw mut Z,
                            z_index.wrapping_add(i),
                        )),
                        *(*this).temp_.__Cr_op_index_usize_const_5084d(i as usize),
                        carry,
                        &raw mut carry,
                    );
                    RWDigits_WritableDigitReference::op_assign(
                        &mut RWDigits::op_index(&raw mut Z, z_index.wrapping_add(i)),
                        a_5,
                    );
                    i = i.wrapping_add(1);
                }
                while i < (*this).length_ {
                    i = i.wrapping_add(1);
                }
                while carry > 0 && i < remaining_z {
                    let a_6 = digit_add2(
                        RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(
                            &raw mut Z,
                            z_index.wrapping_add(i),
                        )),
                        carry,
                        &raw mut carry,
                    );
                    RWDigits_WritableDigitReference::op_assign(
                        &mut RWDigits::op_index(&raw mut Z, z_index.wrapping_add(i)),
                        a_6,
                    );
                    i = i.wrapping_add(1);
                }
                // {carry} might be != 0 here if Z was negative before. That's fine.
            }
            k = k.wrapping_add(1);
            z_index = z_index.wrapping_add(s);
        }
    }
}

/// Main FFT function for recursive invocations ("inner layer").
pub unsafe fn MultiplyFFT_Inner(
    Z: RWDigits,
    X: Digits,
    Y: Digits,
    params: *const Parameters,
    processor: *mut ProcessorImpl,
) {
    let omega: i32 = 2i32.wrapping_mul((*params).r); // really: 2^(2r)
    let theta = (*params).r; // really: 2^r
    rt::local!(a, FFTContainer);
    FFTContainer::ctor(a, (*params).n, (*params).K, processor);
    let _a = rt::guard(a);
    FFTContainer::Start_Default(a, X, (*params).s, theta, omega);
    rt::local!(b, FFTContainer);
    FFTContainer::ctor(b, (*params).n, (*params).K, processor);
    let _b = rt::guard(b);
    FFTContainer::Start_Default(b, Y, (*params).s, theta, omega);
    FFTContainer::PointwiseMultiply(a, b);
    if ProcessorImpl::should_terminate(processor) {
        return;
    }
    let c = a;
    FFTContainer::BackwardFFT(c, 0, (*params).n, omega);
    FFTContainer::CounterWeightAndRecombine(c, theta, (*params).m, Z, (*params).s);
}

impl FFTContainer {
    /// Actual implementation of pointwise multiplications.
    pub unsafe fn DoPointwiseMultiplication(
        this: *mut Self,
        other: *const Self,
        start: u32,
        end: u32,
        temp: *mut usize,
    ) {
        // The (K_ & 3) != 0 condition makes sure that the inner FFT gets
        // to split the work into at least 4 chunks.
        let use_fft = (*this).length_ >= kFftInnerThreshold && ((*this).K_ & 3) == 0;
        let mut params = Parameters::new();
        if use_fft {
            ComputeParameters_Inner((*this).K_, &raw mut params);
        }
        let mut result = RWDigits::new(temp, 2u32.wrapping_mul((*this).length_));
        for i in start..end {
            let A = Digits::bigint_new_usize_ptr_u32_1fe30(
                *(*this).part_.__Cr_op_index_usize_const_49957(i as usize),
                (*this).length_,
            );
            let B = Digits::bigint_new_usize_ptr_u32_1fe30(
                *(*other).part_.__Cr_op_index_usize_const_49957(i as usize),
                (*this).length_,
            );
            if use_fft {
                MultiplyFFT_Inner(result, A, B, &raw const params, (*this).processor_);
            } else {
                ProcessorImpl::Multiply((*this).processor_, result, A, B);
            }
            if ProcessorImpl::should_terminate((*this).processor_) {
                return;
            }
            ModFnDoubleWidth(
                *(*this).part_.__Cr_op_index_usize_const_49957(i as usize),
                RWDigits::digits(&raw mut result),
                (*this).length_,
            );
            // To improve cache friendliness, we perform the first level of the
            // backwards FFT here.
            if (i & 1) == 1 {
                SumDiff(
                    *(*this).part_.__Cr_op_index_usize_const_49957(i.wrapping_sub(1) as usize),
                    *(*this).part_.__Cr_op_index_usize_const_49957(i as usize),
                    *(*this).part_.__Cr_op_index_usize_const_49957(i.wrapping_sub(1) as usize),
                    *(*this).part_.__Cr_op_index_usize_const_49957(i as usize),
                    (*this).length_,
                );
            }
        }
    }

    /// Convenient entry point for pointwise multiplications.
    pub unsafe fn PointwiseMultiply(this: *mut Self, other: *const Self) {
        Self::DoPointwiseMultiplication(this, other, 0, (*this).n_, Self::temp(this));
    }
}

impl ProcessorImpl {
    //
    // Part 4: Tying everything together into a multiplication algorithm.

    // TODO(jkummerow): Consider doing a "Mersenne transform" and CRT reconstruction
    // of the final result. Might yield a few percent of perf improvement.

    // TODO(jkummerow): Consider implementing the "sqrt(2) trick".
    // Gaudry/Kruppa/Zimmerman report that it saved them around 10%.

    pub unsafe fn MultiplyFFT(this: *mut Self, mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
        // TODO(jkummerow): Determine a good threshold value. Earlier experiments
        // suggested that "a few hundred" might work well.
        let mut params = Parameters::new();
        if X.op_eq(Y) {
            // Squaring.
            let m = GetParameters(Digits::len(&raw mut X).wrapping_mul(2), &raw mut params);
            let omega = params.r; // really: 2^r
            rt::local!(a, FFTContainer);
            FFTContainer::ctor(a, params.n, params.K, this);
            let _a = rt::guard(a);
            FFTContainer::Start(a, X, params.s, 0, omega);
            FFTContainer::PointwiseMultiply(a, a);
            if Self::should_terminate(this) {
                return;
            }
            FFTContainer::BackwardFFT(a, 0, params.n, omega);
            FFTContainer::NormalizeAndRecombine(a, omega, m, Z, params.s);
        } else if Digits::len(&raw mut X)
            > Digits::len(&raw mut Y).wrapping_mul(ProcessorImpl_MultiplyFFT_kAsymmetricChunkingThreshold)
        {
            // Asymmetric input sizes. Proceed in chunks. See {MultiplyToomCook()}.
            let k = Digits::len(&raw mut Y);
            let m = GetParameters(k.wrapping_mul(2), &raw mut params);
            let omega = params.r; // really: 2^r
            // The container {b} only needs to be initialized once, whereas {a} will
            // be reused for each chunk.
            rt::local!(b, FFTContainer);
            FFTContainer::ctor(b, params.n, params.K, this);
            let _b = rt::guard(b);
            FFTContainer::Start(b, Y, params.s, 0, omega);
            rt::local!(a, FFTContainer);
            FFTContainer::ctor(a, params.n, params.K, this);
            let _a_2 = rt::guard(a);
            // Unroll the first iteration to initialize {Z}.
            let X0 = Digits::new_Digits(X, 0, k);
            FFTContainer::Start(a, X0, params.s, 0, omega);
            FFTContainer::PointwiseMultiply(a, b);
            if Self::should_terminate(this) {
                return;
            }
            FFTContainer::BackwardFFT(a, 0, params.n, omega);
            FFTContainer::NormalizeAndRecombine(a, omega, m, Z, params.s);
            // Then loop for the remaining chunks.
            let mut T = ScratchDigits::new(2u32.wrapping_mul(k), Processor::platform(this as *mut Processor));
            let _T = rt::guard(&raw mut T);
            let mut i = k;
            while i < Digits::len(&raw mut X) {
                let Xi = Digits::new_Digits(X, i, k);
                FFTContainer::Start(a, Xi, params.s, 0, omega);
                FFTContainer::PointwiseMultiply(a, b);
                if Self::should_terminate(this) {
                    return;
                }
                FFTContainer::BackwardFFT(a, 0, params.n, omega);
                FFTContainer::NormalizeAndRecombine(a, omega, m, T.base, params.s);
                AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, i), T.base.base); // Can't overflow.
                i = i.wrapping_add(k);
            }
        } else {
            // Similar-ish sized inputs. Handle them in one go.
            let m = GetParameters(Digits::len(&raw mut X).wrapping_add(Digits::len(&raw mut Y)), &raw mut params);
            let omega = params.r; // really: 2^r
            rt::local!(a, FFTContainer);
            FFTContainer::ctor(a, params.n, params.K, this);
            let _a_3 = rt::guard(a);
            FFTContainer::Start(a, X, params.s, 0, omega);
            rt::local!(b, FFTContainer);
            FFTContainer::ctor(b, params.n, params.K, this);
            let _b_2 = rt::guard(b);
            FFTContainer::Start(b, Y, params.s, 0, omega);
            FFTContainer::PointwiseMultiply(a, b);
            if Self::should_terminate(this) {
                return;
            }
            FFTContainer::BackwardFFT(a, 0, params.n, omega);
            FFTContainer::NormalizeAndRecombine(a, omega, m, Z, params.s);
        }
    }
}

/// TODO(jkummerow): Determine a good threshold value. Earlier experiments
/// suggested that "a few hundred" might work well.
pub const ProcessorImpl_MultiplyFFT_kAsymmetricChunkingThreshold: u32 = 100;

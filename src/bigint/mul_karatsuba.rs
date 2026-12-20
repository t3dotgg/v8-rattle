// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Karatsuba multiplication. This is loosely based on Go's implementation
// found at https://golang.org/src/math/big/nat.go, licensed as follows:
//
// Copyright 2009 The Go Authors. All rights reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file [1].
//
// [1] https://golang.org/LICENSE
//
// From src/bigint/mul-karatsuba.cc

use crate::src::bigint::bigint::{
    BitLength, Digits, GreaterThanOrEqual, MultiplySchoolbook, MultiplySingle, Processor, RWDigits,
    RWDigits_WritableDigitReference, digit_sub, digit_sub2, kKaratsubaThreshold,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, kMaxNumDigits};
use crate::src::bigint::util::RoundUp;
use crate::src::bigint::vector_arithmetic::{AddAndReturnOverflow, SubAndReturnBorrow};
use crate::src::copies::lib::__utility::swap::swap_Digits;

/// The Karatsuba algorithm sometimes finishes more quickly when the
/// input length is rounded up a bit. This method encodes some heuristics
/// to accomplish this. The details have been determined experimentally.
pub unsafe fn RoundUpLen(len: u32) -> u32 {
    if len <= 36 {
        return RoundUp(len as i32, 2) as u32;
    }
    // Keep the 4 or 5 most significant non-zero bits.
    let mut shift = BitLength(len as i32).wrapping_sub(5);
    if len.wrapping_shr(shift as u32) >= 0x18 {
        shift = shift.wrapping_add(1);
    }
    // Round up, unless we're only just above the threshold. This smoothes
    // the steps by which time goes up as input size increases.
    let additive = 1i32.wrapping_shl(shift as u32).wrapping_sub(1) as u32;
    if shift >= 2 && (len & additive) < 1i32.wrapping_shl(shift.wrapping_sub(2) as u32) as u32 {
        return len;
    }
    len.wrapping_add(additive).wrapping_shr(shift as u32).wrapping_shl(shift as u32)
}

/// This method makes the final decision how much to bump up the input size.
pub unsafe fn KaratsubaLength(mut n: u32) -> u32 {
    n = RoundUpLen(n);
    let mut i: u32 = 0;
    while n > kKaratsubaThreshold {
        n >>= 1;
        i = i.wrapping_add(1);
    }
    n.wrapping_shl(i)
}

/// Performs the specific subtraction required by {KaratsubaMain} below.
pub unsafe fn KaratsubaSubtractionHelper(mut result: RWDigits, mut X: Digits, mut Y: Digits, sign: *mut i32) {
    Digits::Normalize(&raw mut X);
    Digits::Normalize(&raw mut Y);
    let mut borrow: usize = 0;
    let mut i: u32 = 0;
    if !GreaterThanOrEqual(X, Y) {
        *sign = (*sign).wrapping_neg();
        swap_Digits(&raw mut X, &raw mut Y);
    }
    while i < Digits::len(&raw mut Y) {
        let a_1 = digit_sub2(Digits::op_index(&raw mut X, i), Digits::op_index(&raw mut Y, i), borrow, &raw mut borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut result, i), a_1);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut X) {
        let a_2 = digit_sub(Digits::op_index(&raw mut X, i), borrow, &raw mut borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut result, i), a_2);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut result.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut result, i), 0);
        i = i.wrapping_add(1);
    }
}

impl ProcessorImpl {
    pub unsafe fn MultiplyKaratsuba(this: *mut Self, Z: RWDigits, X: Digits, mut Y: Digits) {
        let k = KaratsubaLength(Digits::len(&raw mut Y));
        const { assert!(kMaxNumDigits <= u32::MAX / 4) };
        let scratch_len: u32 = 4u32.wrapping_mul(k);
        let mut scratch = ScratchDigits::new(scratch_len, Processor::platform(this as *mut Processor));
        let _scratch = rt::guard(&raw mut scratch);
        Self::KaratsubaStart(this, Z, X, Y, scratch.base, k);
    }

    /// Entry point for Karatsuba-based multiplication, takes care of inputs
    /// with unequal lengths by chopping the larger into chunks.
    pub unsafe fn KaratsubaStart(
        this: *mut Self,
        mut Z: RWDigits,
        mut X: Digits,
        mut Y: Digits,
        scratch: RWDigits,
        k: u32,
    ) {
        Self::KaratsubaMain(this, Z, X, Y, scratch, k);
        let mut i: u32 = 2u32.wrapping_mul(k);
        while i < Digits::len(&raw mut Z.base) {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
            i = i.wrapping_add(1);
        }
        if k < Digits::len(&raw mut Y) || Digits::len(&raw mut X) != Digits::len(&raw mut Y) {
            let mut T = ScratchDigits::new(2u32.wrapping_mul(k), Processor::platform(this as *mut Processor));
            let _T = rt::guard(&raw mut T);
            // Add X0 * Y1 * b.
            let X0 = Digits::new_Digits(X, 0, k);
            let mut Y1 = Digits::op_add(&raw mut Y, k.min(Digits::len(&raw mut Y)));
            if Digits::len(&raw mut Y1) > 0 {
                Self::KaratsubaChunk(this, T.base, X0, Y1, scratch);
                AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, k), T.base.base); // Can't overflow.
            }
            // Add Xi * Y0 << i and Xi * Y1 * b << (i + k).
            let Y0 = Digits::new_Digits(Y, 0, k);
            let mut i = k;
            while i < Digits::len(&raw mut X) {
                let Xi = Digits::new_Digits(X, i, k);
                Self::KaratsubaChunk(this, T.base, Xi, Y0, scratch);
                AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, i), T.base.base); // Can't overflow.
                if Digits::len(&raw mut Y1) > 0 {
                    Self::KaratsubaChunk(this, T.base, Xi, Y1, scratch);
                    AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, i.wrapping_add(k)), T.base.base); // Can't overflow.
                }
                i = i.wrapping_add(k);
            }
        }
    }

    /// Entry point for chunk-wise multiplications, selects an appropriate
    /// algorithm for the inputs based on their sizes.
    pub unsafe fn KaratsubaChunk(this: *mut Self, mut Z: RWDigits, mut X: Digits, mut Y: Digits, scratch: RWDigits) {
        Digits::Normalize(&raw mut X);
        Digits::Normalize(&raw mut Y);
        if Digits::len(&raw mut X) == 0 || Digits::len(&raw mut Y) == 0 {
            RWDigits::Clear(&raw mut Z);
            return;
        }
        if Digits::len(&raw mut X) < Digits::len(&raw mut Y) {
            swap_Digits(&raw mut X, &raw mut Y);
        }
        if Digits::len(&raw mut Y) == 1 {
            MultiplySingle(Z, X, Digits::op_index(&raw mut Y, 0));
            Self::AddWorkEstimate(this, Digits::len(&raw mut X) as usize);
            return;
        }
        if Digits::len(&raw mut Y) < kKaratsubaThreshold {
            MultiplySchoolbook(Z, X, Y);
            Self::AddWorkEstimate(this, Digits::len(&raw mut X).wrapping_mul(Digits::len(&raw mut Y)) as usize);
            return;
        }
        let k = KaratsubaLength(Digits::len(&raw mut Y));
        Self::KaratsubaStart(this, Z, X, Y, scratch, k);
    }

    /// The main recursive Karatsuba method.
    pub unsafe fn KaratsubaMain(
        this: *mut Self,
        mut Z: RWDigits,
        mut X: Digits,
        mut Y: Digits,
        scratch: RWDigits,
        n: u32,
    ) {
        if n < kKaratsubaThreshold {
            Digits::Normalize(&raw mut X);
            Digits::Normalize(&raw mut Y);
            if Digits::len(&raw mut X) >= Digits::len(&raw mut Y) {
                MultiplySchoolbook(RWDigits::new_RWDigits(Z, 0, 2u32.wrapping_mul(n)), X, Y);
            } else {
                MultiplySchoolbook(RWDigits::new_RWDigits(Z, 0, 2u32.wrapping_mul(n)), Y, X);
            }
            Self::AddWorkEstimate(this, Digits::len(&raw mut X).wrapping_mul(Digits::len(&raw mut Y)) as usize);
            return;
        }
        let n2 = n >> 1;
        let X0 = Digits::new_Digits(X, 0, n2);
        let X1 = Digits::new_Digits(X, n2, n2);
        let Y0 = Digits::new_Digits(Y, 0, n2);
        let Y1 = Digits::new_Digits(Y, n2, n2);
        let scratch_for_recursion = RWDigits::new_RWDigits(scratch, 2u32.wrapping_mul(n), 2u32.wrapping_mul(n));
        let mut P0 = RWDigits::new_RWDigits(scratch, 0, n);
        Self::KaratsubaMain(this, P0, X0, Y0, scratch_for_recursion, n2);
        for i in 0..n {
            RWDigits_WritableDigitReference::op_assign_WritableDigitReference_ref(
                &mut RWDigits::op_index(&raw mut Z, i),
                RWDigits::op_index(&raw mut P0, i),
            );
        }
        let mut P2 = RWDigits::new_RWDigits(scratch, n, n);
        Self::KaratsubaMain(this, P2, X1, Y1, scratch_for_recursion, n2);
        let mut Z2 = RWDigits::op_add(&raw mut Z, n);
        let end = Digits::len(&raw mut Z2.base).min(Digits::len(&raw mut P2.base));
        for i in 0..end {
            RWDigits_WritableDigitReference::op_assign_WritableDigitReference_ref(
                &mut RWDigits::op_index(&raw mut Z2, i),
                RWDigits::op_index(&raw mut P2, i),
            );
        }
        // The intermediate result can be one digit too large; the subtraction
        // below will fix this.
        let mut overflow = AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, n2), P0.base);
        overflow = overflow.wrapping_add(AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, n2), P2.base));
        let X_diff = RWDigits::new_RWDigits(scratch, 0, n2);
        let Y_diff = RWDigits::new_RWDigits(scratch, n2, n2);
        let mut sign: i32 = 1;
        KaratsubaSubtractionHelper(X_diff, X1, X0, &raw mut sign);
        KaratsubaSubtractionHelper(Y_diff, Y0, Y1, &raw mut sign);
        let P1 = RWDigits::new_RWDigits(scratch, n, n);
        Self::KaratsubaMain(this, P1, X_diff.base, Y_diff.base, scratch_for_recursion, n2);
        if sign > 0 {
            overflow = overflow.wrapping_add(AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, n2), P1.base));
        } else {
            overflow = overflow.wrapping_sub(SubAndReturnBorrow(RWDigits::op_add(&raw mut Z, n2), P1.base));
        }
        // The intermediate result may have been bigger, but the final result fits.
    }
}

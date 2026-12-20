// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/vector-arithmetic-inl.h

use crate::src::bigint::bigint::{
    CountLeadingZeros_usize, Digits, RWDigits, RWDigits_WritableDigitReference, digit_add2, digit_add3, digit_sub,
    digit_sub2, kDigitBits,
};

// Helper functions that operate on {Digits} vectors of digits.

/// Z += X. Returns carry on overflow.
#[inline]
pub unsafe fn AddAndReturnOverflow(mut Z: RWDigits, mut X: Digits) -> usize {
    Digits::Normalize(&raw mut X);
    if Digits::len(&raw mut X) == 0 {
        return 0;
    }
    let mut carry: usize = 0;
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut X) {
        let a_1 = digit_add3(
            RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut Z, i)),
            Digits::op_index(&raw mut X, i),
            carry,
            &raw mut carry,
        );
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) && carry != 0 {
        let a_2 = digit_add2(
            RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut Z, i)),
            carry,
            &raw mut carry,
        );
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_2);
        i = i.wrapping_add(1);
    }
    carry
}

/// Z -= X. Returns borrow on overflow.
#[inline]
pub unsafe fn SubAndReturnBorrow(mut Z: RWDigits, mut X: Digits) -> usize {
    Digits::Normalize(&raw mut X);
    if Digits::len(&raw mut X) == 0 {
        return 0;
    }
    let mut borrow: usize = 0;
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut X) {
        let a_1 = digit_sub2(
            RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut Z, i)),
            Digits::op_index(&raw mut X, i),
            borrow,
            &raw mut borrow,
        );
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) && borrow != 0 {
        let a_2 = digit_sub(
            RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut Z, i)),
            borrow,
            &raw mut borrow,
        );
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_2);
        i = i.wrapping_add(1);
    }
    borrow
}

#[inline]
pub unsafe fn BitLength(mut X: Digits) -> u32 {
    Digits::len(&raw mut X)
        .wrapping_mul(kDigitBits as u32)
        .wrapping_sub(CountLeadingZeros_usize(Digits::msd(&raw mut X)) as u32)
}

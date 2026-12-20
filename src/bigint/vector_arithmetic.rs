// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/vector-arithmetic-inl.h

use crate::src::bigint::bigint::{
    DIGIT_BITS, Digits, RWDigits, WritableDigitReference, count_leading_zeros, digit_add2, digit_add3, digit_sub,
    digit_sub2,
};

// Helper functions that operate on {Digits} vectors of digits.

/// Z += X. Returns carry on overflow.
#[inline]
pub unsafe fn add_and_return_overflow(mut z: RWDigits, mut x: Digits) -> usize {
    Digits::normalize(&raw mut x);
    if Digits::len(&raw mut x) == 0 {
        return 0;
    }
    let mut carry: usize = 0;
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut x) {
        let a = digit_add3(
            WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, i)),
            Digits::index(&raw mut x, i),
            carry,
            &raw mut carry,
        );
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    while i < Digits::len(&raw mut z.base) && carry != 0 {
        let a =
            digit_add2(WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, i)), carry, &raw mut carry);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    carry
}

/// Z -= X. Returns borrow on overflow.
#[inline]
pub unsafe fn sub_and_return_borrow(mut z: RWDigits, mut x: Digits) -> usize {
    Digits::normalize(&raw mut x);
    if Digits::len(&raw mut x) == 0 {
        return 0;
    }
    let mut borrow: usize = 0;
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut x) {
        let a = digit_sub2(
            WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, i)),
            Digits::index(&raw mut x, i),
            borrow,
            &raw mut borrow,
        );
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    while i < Digits::len(&raw mut z.base) && borrow != 0 {
        let a =
            digit_sub(WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, i)), borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
        i += 1;
    }
    borrow
}

#[inline]
pub unsafe fn bit_length(mut x: Digits) -> u32 {
    Digits::len(&raw mut x)
        .wrapping_mul(DIGIT_BITS as u32)
        .wrapping_sub(count_leading_zeros(Digits::msd(&raw mut x)) as u32)
}

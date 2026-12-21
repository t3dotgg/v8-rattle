// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/vector-arithmetic-inl.h

use crate::src::bigint::bigint::{
    DIGIT_BITS, Digits, RWDigits, count_leading_zeros, digit_add2, digit_add3, digit_sub, digit_sub2,
};
use rt::{Place as _, Ptr, Text as _};

// Helper functions that operate on {Digits} vectors of digits.

/// Z += X. Returns carry on overflow.
#[inline]
pub unsafe fn add_and_return_overflow(z: RWDigits, x: Digits) -> usize {
    x.normalize();
    if x.len() == 0 {
        return 0;
    }
    let mut carry: usize = 0;
    let mut i: u32 = 0;
    while i < x.len() {
        let a = digit_add3(Ptr::to(&mut z.index(i)).to_usize(), x.index(i), carry, carry.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    while i < z.len() && carry != 0 {
        let a = digit_add2(Ptr::to(&mut z.index(i)).to_usize(), carry, carry.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    carry
}

/// Z -= X. Returns borrow on overflow.
#[inline]
pub unsafe fn sub_and_return_borrow(z: RWDigits, x: Digits) -> usize {
    x.normalize();
    if x.len() == 0 {
        return 0;
    }
    let mut borrow: usize = 0;
    let mut i: u32 = 0;
    while i < x.len() {
        let a = digit_sub2(Ptr::to(&mut z.index(i)).to_usize(), x.index(i), borrow, borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    while i < z.len() && borrow != 0 {
        let a = digit_sub(Ptr::to(&mut z.index(i)).to_usize(), borrow, borrow.p());
        Ptr::to(&mut z.index(i)).assign(a);
        i += 1;
    }
    borrow
}

#[inline]
pub unsafe fn bit_length(x: Digits) -> u32 {
    x.len().wrapping_mul(DIGIT_BITS as u32).wrapping_sub(count_leading_zeros(x.msd()) as u32)
}

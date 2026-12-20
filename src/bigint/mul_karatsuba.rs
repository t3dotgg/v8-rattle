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

use crate::lib::utility::swap_ref_3;
use crate::src::bigint::bigint::{
    Digits, KARATSUBA_THRESHOLD, Processor, RWDigits, WritableDigitReference, bit_length, digit_sub, digit_sub2,
    greater_than_or_equal, multiply_schoolbook, multiply_single,
};
use crate::src::bigint::bigint_internal::{MAX_NUM_DIGITS, ProcessorImpl, ScratchDigits};
use crate::src::bigint::util::round_up;
use crate::src::bigint::vector_arithmetic::{add_and_return_overflow, sub_and_return_borrow};

/// The Karatsuba algorithm sometimes finishes more quickly when the
/// input length is rounded up a bit. This method encodes some heuristics
/// to accomplish this. The details have been determined experimentally.
pub unsafe fn round_up_len(len: u32) -> u32 {
    if len <= 36 {
        return round_up(len as i32, 2) as u32;
    }
    // Keep the 4 or 5 most significant non-zero bits.
    let mut shift = bit_length(len as i32).wrapping_sub(5);
    if len.wrapping_shr(shift as u32) >= 0x18 {
        shift = shift.wrapping_add(1);
    }
    // Round up, unless we're only just above the threshold. This smoothes
    // the steps by which time goes up as input size increases.
    let additive = 1i32.wrapping_shl(shift as u32).wrapping_sub(1) as u32;
    if shift >= 2 && (len & additive) < 1i32.wrapping_shl((shift - 2) as u32) as u32 {
        return len;
    }
    len.wrapping_add(additive).wrapping_shr(shift as u32).wrapping_shl(shift as u32)
}

/// This method makes the final decision how much to bump up the input size.
pub unsafe fn karatsuba_length(mut n: u32) -> u32 {
    n = round_up_len(n);
    let mut i: u32 = 0;
    while n > KARATSUBA_THRESHOLD {
        n >>= 1;
        i = i.wrapping_add(1);
    }
    n.wrapping_shl(i)
}

/// Performs the specific subtraction required by {karatsuba_main} below.
pub unsafe fn karatsuba_subtraction_helper(mut result: RWDigits, mut x: Digits, mut y: Digits, sign: *mut i32) {
    Digits::normalize(&raw mut x);
    Digits::normalize(&raw mut y);
    let mut borrow: usize = 0;
    let mut i: u32 = 0;
    if !greater_than_or_equal(x, y) {
        *sign = (*sign).wrapping_neg();
        swap_ref_3::<Digits>(&raw mut x, &raw mut y);
    }
    while i < Digits::len(&raw mut y) {
        let a = digit_sub2(Digits::index(&raw mut x, i), Digits::index(&raw mut y, i), borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut result, i), a);
        i += 1;
    }
    while i < Digits::len(&raw mut x) {
        let a = digit_sub(Digits::index(&raw mut x, i), borrow, &raw mut borrow);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut result, i), a);
        i += 1;
    }
    while i < Digits::len(&raw mut result.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut result, i), 0);
        i += 1;
    }
}

impl ProcessorImpl {
    pub unsafe fn multiply_karatsuba(this: *mut Self, z: RWDigits, x: Digits, mut y: Digits) {
        let k = karatsuba_length(Digits::len(&raw mut y));
        const { assert!(MAX_NUM_DIGITS <= u32::MAX / 4) };
        let scratch_len: u32 = 4u32.wrapping_mul(k);
        rt::scoped!(
            ScratchDigits,
            scratch = ScratchDigits::new(scratch_len, Processor::platform(this as *mut Processor))
        );
        Self::karatsuba_start(this, z, x, y, scratch.base, k);
    }

    /// Entry point for Karatsuba-based multiplication, takes care of inputs
    /// with unequal lengths by chopping the larger into chunks.
    pub unsafe fn karatsuba_start(
        this: *mut Self,
        mut z: RWDigits,
        mut x: Digits,
        mut y: Digits,
        scratch: RWDigits,
        k: u32,
    ) {
        Self::karatsuba_main(this, z, x, y, scratch, k);
        let mut i: u32 = 2u32.wrapping_mul(k);
        while i < Digits::len(&raw mut z.base) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
            i += 1;
        }
        if k < Digits::len(&raw mut y) || Digits::len(&raw mut x) != Digits::len(&raw mut y) {
            rt::scoped!(
                ScratchDigits,
                t = ScratchDigits::new(2u32.wrapping_mul(k), Processor::platform(this as *mut Processor))
            );
            // Add X0 * Y1 * b.
            let x0 = Digits::with_src(x, 0, k);
            let mut y1 = Digits::add(&raw mut y, k.min(Digits::len(&raw mut y)));
            if Digits::len(&raw mut y1) > 0 {
                Self::karatsuba_chunk(this, t.base, x0, y1, scratch);
                add_and_return_overflow(RWDigits::add(&raw mut z, k), t.base.base); // Can't overflow.
            }
            // Add Xi * Y0 << i and Xi * Y1 * b << (i + k).
            let y0 = Digits::with_src(y, 0, k);
            let mut i = k;
            while i < Digits::len(&raw mut x) {
                let xi = Digits::with_src(x, i, k);
                Self::karatsuba_chunk(this, t.base, xi, y0, scratch);
                add_and_return_overflow(RWDigits::add(&raw mut z, i), t.base.base); // Can't overflow.
                if Digits::len(&raw mut y1) > 0 {
                    Self::karatsuba_chunk(this, t.base, xi, y1, scratch);
                    add_and_return_overflow(RWDigits::add(&raw mut z, i.wrapping_add(k)), t.base.base); // Can't overflow.
                }
                i = i.wrapping_add(k);
            }
        }
    }

    /// Entry point for chunk-wise multiplications, selects an appropriate
    /// algorithm for the inputs based on their sizes.
    pub unsafe fn karatsuba_chunk(this: *mut Self, mut z: RWDigits, mut x: Digits, mut y: Digits, scratch: RWDigits) {
        Digits::normalize(&raw mut x);
        Digits::normalize(&raw mut y);
        if Digits::len(&raw mut x) == 0 || Digits::len(&raw mut y) == 0 {
            RWDigits::clear(&raw mut z);
            return;
        }
        if Digits::len(&raw mut x) < Digits::len(&raw mut y) {
            swap_ref_3::<Digits>(&raw mut x, &raw mut y);
        }
        if Digits::len(&raw mut y) == 1 {
            multiply_single(z, x, Digits::index(&raw mut y, 0));
            Self::add_work_estimate(this, Digits::len(&raw mut x) as usize);
            return;
        }
        if Digits::len(&raw mut y) < KARATSUBA_THRESHOLD {
            multiply_schoolbook(z, x, y);
            Self::add_work_estimate(this, Digits::len(&raw mut x).wrapping_mul(Digits::len(&raw mut y)) as usize);
            return;
        }
        let k = karatsuba_length(Digits::len(&raw mut y));
        Self::karatsuba_start(this, z, x, y, scratch, k);
    }

    /// The main recursive Karatsuba method.
    pub unsafe fn karatsuba_main(
        this: *mut Self,
        mut z: RWDigits,
        mut x: Digits,
        mut y: Digits,
        scratch: RWDigits,
        n: u32,
    ) {
        if n < KARATSUBA_THRESHOLD {
            Digits::normalize(&raw mut x);
            Digits::normalize(&raw mut y);
            if Digits::len(&raw mut x) >= Digits::len(&raw mut y) {
                multiply_schoolbook(RWDigits::with_src(z, 0, 2 * n), x, y);
            } else {
                multiply_schoolbook(RWDigits::with_src(z, 0, 2 * n), y, x);
            }
            Self::add_work_estimate(this, Digits::len(&raw mut x).wrapping_mul(Digits::len(&raw mut y)) as usize);
            return;
        }
        let n2 = n >> 1;
        let x0 = Digits::with_src(x, 0, n2);
        let x1 = Digits::with_src(x, n2, n2);
        let y0 = Digits::with_src(y, 0, n2);
        let y1 = Digits::with_src(y, n2, n2);
        let scratch_for_recursion = RWDigits::with_src(scratch, 2u32.wrapping_mul(n), 2u32.wrapping_mul(n));
        let mut p0 = RWDigits::with_src(scratch, 0, n);
        Self::karatsuba_main(this, p0, x0, y0, scratch_for_recursion, n2);
        for i in 0..n {
            WritableDigitReference::assign_writable_digit_reference(
                &mut RWDigits::index(&raw mut z, i),
                RWDigits::index(&raw mut p0, i),
            );
        }
        let mut p2 = RWDigits::with_src(scratch, n, n);
        Self::karatsuba_main(this, p2, x1, y1, scratch_for_recursion, n2);
        let mut z2 = RWDigits::add(&raw mut z, n);
        let end = Digits::len(&raw mut z2.base).min(Digits::len(&raw mut p2.base));
        for i in 0..end {
            WritableDigitReference::assign_writable_digit_reference(
                &mut RWDigits::index(&raw mut z2, i),
                RWDigits::index(&raw mut p2, i),
            );
        }
        // The intermediate result can be one digit too large; the subtraction
        // below will fix this.
        let mut overflow = add_and_return_overflow(RWDigits::add(&raw mut z, n2), p0.base);
        overflow = overflow.wrapping_add(add_and_return_overflow(RWDigits::add(&raw mut z, n2), p2.base));
        let x_diff = RWDigits::with_src(scratch, 0, n2);
        let y_diff = RWDigits::with_src(scratch, n2, n2);
        let mut sign: i32 = 1;
        karatsuba_subtraction_helper(x_diff, x1, x0, &raw mut sign);
        karatsuba_subtraction_helper(y_diff, y0, y1, &raw mut sign);
        let p1 = RWDigits::with_src(scratch, n, n);
        Self::karatsuba_main(this, p1, x_diff.base, y_diff.base, scratch_for_recursion, n2);
        if sign > 0 {
            overflow = overflow.wrapping_add(add_and_return_overflow(RWDigits::add(&raw mut z, n2), p1.base));
        } else {
            overflow = overflow.wrapping_sub(sub_and_return_borrow(RWDigits::add(&raw mut z, n2), p1.base));
        }
        // The intermediate result may have been bigger, but the final result fits.
    }
}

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
    Digits, KARATSUBA_THRESHOLD, RWDigits, bit_length, digit_sub, digit_sub2, greater_than_or_equal,
    multiply_schoolbook, multiply_single,
};
use crate::src::bigint::bigint_internal::{MAX_NUM_DIGITS, ProcessorImpl, ScratchDigits};
use crate::src::bigint::util::round_up;
use crate::src::bigint::vector_arithmetic::{add_and_return_overflow, sub_and_return_borrow};
use crate::src::copies::lib::utility::swap_mut_digits;
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn karatsuba_subtraction_helper(result: RWDigits, mut x: Digits, mut y: Digits, sign: Ptr<i32>) {
    x.normalize();
    y.normalize();
    let mut borrow: usize = 0;
    let mut i: u32 = 0;
    if !greater_than_or_equal(x, y) {
        *sign.m() = (*sign).wrapping_neg();
        swap_mut_digits(x.p(), y.p());
    }
    while i < y.len() {
        let a = digit_sub2(x.index(i), y.index(i), borrow, borrow.p());
        Ptr::to(&mut result.index(i)).assign(a);
        i += 1;
    }
    while i < x.len() {
        let a = digit_sub(x.index(i), borrow, borrow.p());
        Ptr::to(&mut result.index(i)).assign(a);
        i += 1;
    }
    while i < result.len() {
        Ptr::to(&mut result.index(i)).assign(0);
        i += 1;
    }
}

impl ProcessorImpl {
    pub unsafe fn multiply_karatsuba(&self, z: RWDigits, x: Digits, y: Digits) {
        let k = karatsuba_length(y.len());
        const { assert!(MAX_NUM_DIGITS <= u32::MAX / 4) };
        let scratch_len: u32 = 4u32.wrapping_mul(k);
        rt::scoped!(ScratchDigits, scratch = ScratchDigits::new(scratch_len, self.platform()));
        self.karatsuba_start(z, x, y, scratch.base, k);
    }

    /// Entry point for Karatsuba-based multiplication, takes care of inputs
    /// with unequal lengths by chopping the larger into chunks.
    pub unsafe fn karatsuba_start(&self, z: RWDigits, x: Digits, y: Digits, scratch: RWDigits, k: u32) {
        self.karatsuba_main(z, x, y, scratch, k);
        let mut i: u32 = 2u32.wrapping_mul(k);
        while i < z.len() {
            Ptr::to(&mut z.index(i)).assign(0);
            i += 1;
        }
        if k < y.len() || x.len() != y.len() {
            rt::scoped!(ScratchDigits, t = ScratchDigits::new(2u32.wrapping_mul(k), self.platform()));
            // Add X0 * Y1 * b.
            let x0 = Digits::with_src(x, 0, k);
            let y1 = y.add(k.min(y.len()));
            if y1.len() > 0 {
                self.karatsuba_chunk(t.base, x0, y1, scratch);
                add_and_return_overflow(z.add(k), t.base.base); // Can't overflow.
            }
            // Add Xi * Y0 << i and Xi * Y1 * b << (i + k).
            let y0 = Digits::with_src(y, 0, k);
            let mut i = k;
            while i < x.len() {
                let xi = Digits::with_src(x, i, k);
                self.karatsuba_chunk(t.base, xi, y0, scratch);
                add_and_return_overflow(z.add(i), t.base.base); // Can't overflow.
                if y1.len() > 0 {
                    self.karatsuba_chunk(t.base, xi, y1, scratch);
                    add_and_return_overflow(z.add(i.wrapping_add(k)), t.base.base); // Can't overflow.
                }
                i = i.wrapping_add(k);
            }
        }
    }

    /// Entry point for chunk-wise multiplications, selects an appropriate
    /// algorithm for the inputs based on their sizes.
    pub unsafe fn karatsuba_chunk(&self, z: RWDigits, mut x: Digits, mut y: Digits, scratch: RWDigits) {
        x.normalize();
        y.normalize();
        if x.len() == 0 || y.len() == 0 {
            z.clear();
            return;
        }
        if x.len() < y.len() {
            swap_mut_digits(x.p(), y.p());
        }
        if y.len() == 1 {
            multiply_single(z, x, y.index(0));
            self.add_work_estimate(x.len() as usize);
            return;
        }
        if y.len() < KARATSUBA_THRESHOLD {
            multiply_schoolbook(z, x, y);
            self.add_work_estimate(x.len().wrapping_mul(y.len()) as usize);
            return;
        }
        let k = karatsuba_length(y.len());
        self.karatsuba_start(z, x, y, scratch, k);
    }

    /// The main recursive Karatsuba method.
    pub unsafe fn karatsuba_main(&self, z: RWDigits, x: Digits, y: Digits, scratch: RWDigits, n: u32) {
        if n < KARATSUBA_THRESHOLD {
            x.normalize();
            y.normalize();
            if x.len() >= y.len() {
                multiply_schoolbook(RWDigits::with_src(z, 0, 2 * n), x, y);
            } else {
                multiply_schoolbook(RWDigits::with_src(z, 0, 2 * n), y, x);
            }
            self.add_work_estimate(x.len().wrapping_mul(y.len()) as usize);
            return;
        }
        let n2 = n >> 1;
        let x0 = Digits::with_src(x, 0, n2);
        let x1 = Digits::with_src(x, n2, n2);
        let y0 = Digits::with_src(y, 0, n2);
        let y1 = Digits::with_src(y, n2, n2);
        let scratch_for_recursion = RWDigits::with_src(scratch, 2u32.wrapping_mul(n), 2u32.wrapping_mul(n));
        let p0 = RWDigits::with_src(scratch, 0, n);
        self.karatsuba_main(p0, x0, y0, scratch_for_recursion, n2);
        for i in 0..n {
            Ptr::to(&mut z.index(i)).assign_writable_digit_reference(p0.index(i));
        }
        let p2 = RWDigits::with_src(scratch, n, n);
        self.karatsuba_main(p2, x1, y1, scratch_for_recursion, n2);
        let z2 = z.add(n);
        let end = z2.len().min(p2.len());
        for i in 0..end {
            Ptr::to(&mut z2.index(i)).assign_writable_digit_reference(p2.index(i));
        }
        // The intermediate result can be one digit too large; the subtraction
        // below will fix this.
        let mut overflow = add_and_return_overflow(z.add(n2), p0.base);
        overflow = overflow.wrapping_add(add_and_return_overflow(z.add(n2), p2.base));
        let x_diff = RWDigits::with_src(scratch, 0, n2);
        let y_diff = RWDigits::with_src(scratch, n2, n2);
        let mut sign: i32 = 1;
        karatsuba_subtraction_helper(x_diff, x1, x0, sign.p());
        karatsuba_subtraction_helper(y_diff, y0, y1, sign.p());
        let p1 = RWDigits::with_src(scratch, n, n);
        self.karatsuba_main(p1, x_diff.base, y_diff.base, scratch_for_recursion, n2);
        if sign > 0 {
            overflow = overflow.wrapping_add(add_and_return_overflow(z.add(n2), p1.base));
        } else {
            overflow = overflow.wrapping_sub(sub_and_return_borrow(z.add(n2), p1.base));
        }
        // The intermediate result may have been bigger, but the final result fits.
    }
}

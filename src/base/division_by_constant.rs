// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/division-by-constant.cc, src/base/division-by-constant.h

use crate::third_party::googletest::src::googletest::include::gtest::gtest::Eq;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// ----------------------------------------------------------------------------

/// The magic numbers for division via multiplication, see Warren's "Hacker's
/// Delight", chapter 10.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MagicNumbersForDivision<T> {
    pub multiplier: T,
    pub shift: u32,
    pub add: bool,
}

impl<T: Copy> MagicNumbersForDivision<T> {
    #[inline]
    pub unsafe fn new(m: T, s: u32, a: bool) -> Self { Self { multiplier: m, shift: s, add: a } }
}

impl MagicNumbersForDivision<u32> {
    #[inline]
    pub unsafe fn eq(self, rhs: Self) -> bool {
        self.multiplier == rhs.multiplier && self.shift == rhs.shift && self.add == rhs.add
    }
}

impl MagicNumbersForDivision<usize> {
    #[inline]
    pub unsafe fn eq(self, rhs: Self) -> bool {
        self.multiplier == rhs.multiplier && self.shift == rhs.shift && self.add == rhs.add
    }
}

rt::forward!(MagicNumbersForDivision<u32> as Eq: eq(self, rhs: Self) -> bool = Self::eq);
rt::forward!(MagicNumbersForDivision<usize> as Eq: eq(self, rhs: Self) -> bool = Self::eq);

/// Calculate the multiplier and shift for signed division via multiplication.
/// The divisor must not be -1, 0 or 1 when interpreted as a signed value.
pub unsafe fn signed_division_by_constant_u32(d: u32) -> MagicNumbersForDivision<u32> {
    // DCHECK(d != static_cast<T>(-1) && d != 0 && d != 1);
    let bits = size_of::<u32>() as u32 * 8;
    let min: u32 = 1u32.wrapping_shl(bits.wrapping_sub(1));
    let neg = (min & d) != 0;
    let ad: u32 = if neg { 0u32.wrapping_sub(d) } else { d };
    let t = min.wrapping_add(d.wrapping_shr(bits.wrapping_sub(1)));
    let anc = t.wrapping_sub(1).wrapping_sub(rt::rem(t, ad)); // Absolute value of nc
    let mut p = bits.wrapping_sub(1); // Init. p.
    let mut q1: u32 = rt::div(min, anc); // Init. q1 = 2**p/|nc|.
    let mut r1 = min.wrapping_sub(q1.wrapping_mul(anc)); // Init. r1 = rem(2**p, |nc|).
    let mut q2: u32 = rt::div(min, ad); // Init. q2 = 2**p/|d|.
    let mut r2 = min.wrapping_sub(q2.wrapping_mul(ad)); // Init. r2 = rem(2**p, |d|).
    let mut delta: u32 = 0;
    loop {
        p = p.wrapping_add(1);
        q1 = 2u32.wrapping_mul(q1); // Update q1 = 2**p/|nc|.
        r1 = 2u32.wrapping_mul(r1); // Update r1 = rem(2**p, |nc|).
        if r1 >= anc {
            // Must be an unsigned comparison here.
            q1 = q1.wrapping_add(1);
            r1 = r1.wrapping_sub(anc);
        }
        q2 = 2u32.wrapping_mul(q2); // Update q2 = 2**p/|d|.
        r2 = 2u32.wrapping_mul(r2); // Update r2 = rem(2**p, |d|).
        if r2 >= ad {
            // Must be an unsigned comparison here.
            q2 = q2.wrapping_add(1);
            r2 = r2.wrapping_sub(ad);
        }
        delta = ad.wrapping_sub(r2);
        if !(q1 < delta || (q1 == delta && r1 == 0)) {
            break;
        }
    }
    let mul = q2.wrapping_add(1);
    MagicNumbersForDivision::new(if neg { 0u32.wrapping_sub(mul) } else { mul }, p.wrapping_sub(bits), false)
}

pub unsafe fn signed_division_by_constant_usize(d: usize) -> MagicNumbersForDivision<usize> {
    // DCHECK(d != static_cast<T>(-1) && d != 0 && d != 1);
    let bits = size_of::<usize>() as u32 * 8;
    let min: usize = 1usize.wrapping_shl(bits.wrapping_sub(1));
    let neg = (min & d) != 0;
    let ad: usize = if neg { 0usize.wrapping_sub(d) } else { d };
    let t = min.wrapping_add(d.wrapping_shr(bits.wrapping_sub(1)));
    let anc = t.wrapping_sub(1).wrapping_sub(rt::rem(t, ad)); // Absolute value of nc
    let mut p = bits.wrapping_sub(1); // Init. p.
    let mut q1: usize = rt::div(min, anc); // Init. q1 = 2**p/|nc|.
    let mut r1 = min.wrapping_sub(q1.wrapping_mul(anc)); // Init. r1 = rem(2**p, |nc|).
    let mut q2: usize = rt::div(min, ad); // Init. q2 = 2**p/|d|.
    let mut r2 = min.wrapping_sub(q2.wrapping_mul(ad)); // Init. r2 = rem(2**p, |d|).
    let mut delta: usize = 0;
    loop {
        p = p.wrapping_add(1);
        q1 = 2usize.wrapping_mul(q1); // Update q1 = 2**p/|nc|.
        r1 = 2usize.wrapping_mul(r1); // Update r1 = rem(2**p, |nc|).
        if r1 >= anc {
            // Must be an unsigned comparison here.
            q1 = q1.wrapping_add(1);
            r1 = r1.wrapping_sub(anc);
        }
        q2 = 2usize.wrapping_mul(q2); // Update q2 = 2**p/|d|.
        r2 = 2usize.wrapping_mul(r2); // Update r2 = rem(2**p, |d|).
        if r2 >= ad {
            // Must be an unsigned comparison here.
            q2 = q2.wrapping_add(1);
            r2 = r2.wrapping_sub(ad);
        }
        delta = ad.wrapping_sub(r2);
        if !(q1 < delta || (q1 == delta && r1 == 0)) {
            break;
        }
    }
    let mul = q2.wrapping_add(1);
    MagicNumbersForDivision::new(if neg { 0usize.wrapping_sub(mul) } else { mul }, p.wrapping_sub(bits), false)
}

/// Calculate the multiplier and shift for unsigned division via multiplication,
/// see Warren's "Hacker's Delight", chapter 10. The divisor must not be 0 and
/// leading_zeros can be used to speed up the calculation if the given number of
/// upper bits of the dividend value are known to be zero.
pub unsafe fn unsigned_division_by_constant_u32(d: u32, leading_zeros: u32) -> MagicNumbersForDivision<u32> {
    // DCHECK_NE(d, 0);
    let bits = size_of::<u32>() as u32 * 8;
    let ones: u32 = (!0u32).wrapping_shr(leading_zeros);
    let min: u32 = 1u32.wrapping_shl(bits.wrapping_sub(1));
    let max: u32 = !0 >> 1;
    let nc = ones.wrapping_sub(rt::rem(ones.wrapping_sub(d), d));
    let mut a = false; // Init. "add" indicator.
    let mut p = bits.wrapping_sub(1); // Init. p.
    let mut q1: u32 = rt::div(min, nc); // Init. q1 = 2**p/nc
    let mut r1 = min.wrapping_sub(q1.wrapping_mul(nc)); // Init. r1 = rem(2**p,nc)
    let mut q2: u32 = rt::div(max, d); // Init. q2 = (2**p - 1)/d.
    let mut r2 = max.wrapping_sub(q2.wrapping_mul(d)); // Init. r2 = rem(2**p - 1, d).
    let mut delta: u32 = 0;
    loop {
        p = p.wrapping_add(1);
        if r1 >= nc.wrapping_sub(r1) {
            q1 = 2u32.wrapping_mul(q1).wrapping_add(1);
            r1 = 2u32.wrapping_mul(r1).wrapping_sub(nc);
        } else {
            q1 = 2u32.wrapping_mul(q1);
            r1 = 2u32.wrapping_mul(r1);
        }
        if r2.wrapping_add(1) >= d.wrapping_sub(r2) {
            if q2 >= max {
                a = true;
            }
            q2 = 2u32.wrapping_mul(q2).wrapping_add(1);
            r2 = 2u32.wrapping_mul(r2).wrapping_add(1).wrapping_sub(d);
        } else {
            if q2 >= min {
                a = true;
            }
            q2 = 2u32.wrapping_mul(q2);
            r2 = 2u32.wrapping_mul(r2).wrapping_add(1);
        }
        delta = d.wrapping_sub(1).wrapping_sub(r2);
        if !(p < bits.wrapping_mul(2) && (q1 < delta || (q1 == delta && r1 == 0))) {
            break;
        }
    }
    MagicNumbersForDivision::new(q2.wrapping_add(1), p.wrapping_sub(bits), a)
}

pub unsafe fn unsigned_division_by_constant_usize(d: usize, leading_zeros: u32) -> MagicNumbersForDivision<usize> {
    // DCHECK_NE(d, 0);
    let bits = size_of::<usize>() as u32 * 8;
    let ones: usize = (!0usize).wrapping_shr(leading_zeros);
    let min: usize = 1usize.wrapping_shl(bits.wrapping_sub(1));
    let max: usize = !0 >> 1;
    let nc = ones.wrapping_sub(rt::rem(ones.wrapping_sub(d), d));
    let mut a = false; // Init. "add" indicator.
    let mut p = bits.wrapping_sub(1); // Init. p.
    let mut q1: usize = rt::div(min, nc); // Init. q1 = 2**p/nc
    let mut r1 = min.wrapping_sub(q1.wrapping_mul(nc)); // Init. r1 = rem(2**p,nc)
    let mut q2: usize = rt::div(max, d); // Init. q2 = (2**p - 1)/d.
    let mut r2 = max.wrapping_sub(q2.wrapping_mul(d)); // Init. r2 = rem(2**p - 1, d).
    let mut delta: usize = 0;
    loop {
        p = p.wrapping_add(1);
        if r1 >= nc.wrapping_sub(r1) {
            q1 = 2usize.wrapping_mul(q1).wrapping_add(1);
            r1 = 2usize.wrapping_mul(r1).wrapping_sub(nc);
        } else {
            q1 = 2usize.wrapping_mul(q1);
            r1 = 2usize.wrapping_mul(r1);
        }
        if r2.wrapping_add(1) >= d.wrapping_sub(r2) {
            if q2 >= max {
                a = true;
            }
            q2 = 2usize.wrapping_mul(q2).wrapping_add(1);
            r2 = 2usize.wrapping_mul(r2).wrapping_add(1).wrapping_sub(d);
        } else {
            if q2 >= min {
                a = true;
            }
            q2 = 2usize.wrapping_mul(q2);
            r2 = 2usize.wrapping_mul(r2).wrapping_add(1);
        }
        delta = d.wrapping_sub(1).wrapping_sub(r2);
        if !(p < bits.wrapping_mul(2) && (q1 < delta || (q1 == delta && r1 == 0))) {
            break;
        }
    }
    MagicNumbersForDivision::new(q2.wrapping_add(1), p.wrapping_sub(bits), a)
}

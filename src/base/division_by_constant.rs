// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/division-by-constant.cc, src/base/division-by-constant.h

pub unsafe fn SignedDivisionByConstant_u32(d: u32) -> MagicNumbersForDivision_u32 {
    let bits: u32 = size_of::<u32>() as u32 * 8;
    let min: u32 = 1u32.wrapping_shl(bits.wrapping_sub(1));
    let neg: bool = (min & d) != 0;
    let ad: u32 = if neg { 0u32.wrapping_sub(d) } else { d };
    let t: u32 = min.wrapping_add(d.wrapping_shr(bits.wrapping_sub(1)));
    let anc: u32 = t.wrapping_sub(1).wrapping_sub(rt::rem(t, ad));
    let mut p: u32 = bits.wrapping_sub(1);
    let mut q1: u32 = rt::div(min, anc);
    let mut r1: u32 = min.wrapping_sub(q1.wrapping_mul(anc));
    let mut q2: u32 = rt::div(min, ad);
    let mut r2: u32 = min.wrapping_sub(q2.wrapping_mul(ad));
    let mut delta: u32 = 0;
    loop {
        p = p.wrapping_add(1);
        q1 = 2u32.wrapping_mul(q1);
        r1 = 2u32.wrapping_mul(r1);
        if r1 >= anc {
            q1 = q1.wrapping_add(1);
            r1 = r1.wrapping_sub(anc);
        }
        q2 = 2u32.wrapping_mul(q2);
        r2 = 2u32.wrapping_mul(r2);
        if r2 >= ad {
            q2 = q2.wrapping_add(1);
            r2 = r2.wrapping_sub(ad);
        }
        delta = ad.wrapping_sub(r2);
        if !(q1 < delta || (q1 == delta && r1 == 0)) {
            break;
        }
    }
    let mul: u32 = q2.wrapping_add(1);
    MagicNumbersForDivision_u32::new(if neg { 0u32.wrapping_sub(mul) } else { mul }, p.wrapping_sub(bits), false)
}

pub unsafe fn SignedDivisionByConstant_usize(d: usize) -> MagicNumbersForDivision_usize {
    let bits: u32 = size_of::<usize>() as u32 * 8;
    let min: usize = 1usize.wrapping_shl(bits.wrapping_sub(1));
    let neg: bool = (min & d) != 0;
    let ad: usize = if neg { 0usize.wrapping_sub(d) } else { d };
    let t: usize = min.wrapping_add(d.wrapping_shr(bits.wrapping_sub(1)));
    let anc: usize = t.wrapping_sub(1).wrapping_sub(rt::rem(t, ad));
    let mut p: u32 = bits.wrapping_sub(1);
    let mut q1: usize = rt::div(min, anc);
    let mut r1: usize = min.wrapping_sub(q1.wrapping_mul(anc));
    let mut q2: usize = rt::div(min, ad);
    let mut r2: usize = min.wrapping_sub(q2.wrapping_mul(ad));
    let mut delta: usize = 0;
    loop {
        p = p.wrapping_add(1);
        q1 = 2usize.wrapping_mul(q1);
        r1 = 2usize.wrapping_mul(r1);
        if r1 >= anc {
            q1 = q1.wrapping_add(1);
            r1 = r1.wrapping_sub(anc);
        }
        q2 = 2usize.wrapping_mul(q2);
        r2 = 2usize.wrapping_mul(r2);
        if r2 >= ad {
            q2 = q2.wrapping_add(1);
            r2 = r2.wrapping_sub(ad);
        }
        delta = ad.wrapping_sub(r2);
        if !(q1 < delta || (q1 == delta && r1 == 0)) {
            break;
        }
    }
    let mul: usize = q2.wrapping_add(1);
    MagicNumbersForDivision_usize::new(if neg { 0usize.wrapping_sub(mul) } else { mul }, p.wrapping_sub(bits), false)
}

pub unsafe fn UnsignedDivisionByConstant_u32(d: u32, leading_zeros: u32) -> MagicNumbersForDivision_u32 {
    let bits: u32 = size_of::<u32>() as u32 * 8;
    let ones: u32 = (!0u32).wrapping_shr(leading_zeros);
    let min: u32 = 1u32.wrapping_shl(bits.wrapping_sub(1));
    let max: u32 = !0 >> 1;
    let nc: u32 = ones.wrapping_sub(rt::rem(ones.wrapping_sub(d), d));
    let mut a: bool = false;
    let mut p: u32 = bits.wrapping_sub(1);
    let mut q1: u32 = rt::div(min, nc);
    let mut r1: u32 = min.wrapping_sub(q1.wrapping_mul(nc));
    let mut q2: u32 = rt::div(max, d);
    let mut r2: u32 = max.wrapping_sub(q2.wrapping_mul(d));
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
    MagicNumbersForDivision_u32::new(q2.wrapping_add(1), p.wrapping_sub(bits), a)
}

pub unsafe fn UnsignedDivisionByConstant_usize(d: usize, leading_zeros: u32) -> MagicNumbersForDivision_usize {
    let bits: u32 = size_of::<usize>() as u32 * 8;
    let ones: usize = (!0usize).wrapping_shr(leading_zeros);
    let min: usize = 1usize.wrapping_shl(bits.wrapping_sub(1));
    let max: usize = !0 >> 1;
    let nc: usize = ones.wrapping_sub(rt::rem(ones.wrapping_sub(d), d));
    let mut a: bool = false;
    let mut p: u32 = bits.wrapping_sub(1);
    let mut q1: usize = rt::div(min, nc);
    let mut r1: usize = min.wrapping_sub(q1.wrapping_mul(nc));
    let mut q2: usize = rt::div(max, d);
    let mut r2: usize = max.wrapping_sub(q2.wrapping_mul(d));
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
    MagicNumbersForDivision_usize::new(q2.wrapping_add(1), p.wrapping_sub(bits), a)
}

// The magic numbers for division via multiplication, see Warren's "Hacker's
// Delight", chapter 10.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MagicNumbersForDivision_u32 {
    pub multiplier: u32,
    pub shift: u32,
    pub add: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MagicNumbersForDivision_usize {
    pub multiplier: usize,
    pub shift: u32,
    pub add: bool,
}

impl MagicNumbersForDivision_u32 {
    #[inline]
    pub unsafe fn new(m: u32, s: u32, a: bool) -> Self { Self { multiplier: m, shift: s, add: a } }
}

impl MagicNumbersForDivision_usize {
    #[inline]
    pub unsafe fn new(m: usize, s: u32, a: bool) -> Self { Self { multiplier: m, shift: s, add: a } }
}

impl MagicNumbersForDivision_u32 {
    #[inline]
    pub unsafe fn op_eq(self, rhs: Self) -> bool {
        self.multiplier == rhs.multiplier && self.shift == rhs.shift && self.add == rhs.add
    }
}

impl MagicNumbersForDivision_usize {
    #[inline]
    pub unsafe fn op_eq(self, rhs: Self) -> bool {
        self.multiplier == rhs.multiplier && self.shift == rhs.shift && self.add == rhs.add
    }
}

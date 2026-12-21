// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/mul-toom.cc

use crate::src::bigint::bigint::{
    DIGIT_BITS, Digits, HALF_DIGIT_BITS, HALF_DIGIT_MASK, RWDigits, add_digits_, add_signed, subtract_signed,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, Storage};
use crate::src::bigint::vector_arithmetic::add_and_return_overflow;
use rt::{Place as _, Ptr, Text as _};

// Toom-Cook multiplication.
// Reference: https://en.wikipedia.org/wiki/Toom%E2%80%93Cook_multiplication

pub unsafe fn times_two(x: RWDigits) {
    let mut carry: usize = 0;
    let mut i: u32 = 0;
    while i < x.len() {
        let d = Ptr::to(&mut x.index(i)).to_usize();
        Ptr::to(&mut x.index(i)).assign((d << 1) | carry);
        carry = d >> (DIGIT_BITS - 1);
        i += 1;
    }
}

pub unsafe fn divide_by_two(x: RWDigits) {
    let mut carry: usize = 0;
    let mut i = x.len();
    while {
        let v = i;
        i = v.wrapping_sub(1);
        v
    } > 0
    {
        let d = Ptr::to(&mut x.index(i)).to_usize();
        Ptr::to(&mut x.index(i)).assign((d >> 1) | carry);
        carry = d << (DIGIT_BITS - 1);
    }
}

pub unsafe fn divide_by_three(x: RWDigits) {
    let mut remainder: usize = 0;
    let mut i = x.len();
    while {
        let v = i;
        i = v.wrapping_sub(1);
        v
    } > 0
    {
        let d = Ptr::to(&mut x.index(i)).to_usize();
        let upper = (remainder << HALF_DIGIT_BITS) | (d >> HALF_DIGIT_BITS);
        let u_result = upper / 3;
        remainder = upper.wrapping_sub(3 * u_result);
        let lower = (remainder << HALF_DIGIT_BITS) | (d & HALF_DIGIT_MASK);
        let l_result = lower / 3;
        remainder = lower.wrapping_sub(3 * l_result);
        Ptr::to(&mut x.index(i)).assign((u_result << HALF_DIGIT_BITS) | l_result);
    }
}

impl ProcessorImpl {
    // Set {len} to 1 rather than 0 so that attempts to access the first digit
    // will crash.

    pub unsafe fn toom3_main(&self, z: RWDigits, x: Digits, y: Digits) {
        // Phase 1: Splitting.
        let i = x.len().max(y.len()).wrapping_sub(1) / 3 + 1;
        let x0 = Digits::with_src(x, 0, i);
        let x1 = Digits::with_src(x, i, i);
        let x2 = Digits::with_src(x, 2 * i, i);
        let y0 = Digits::with_src(y, 0, i);
        let y1 = Digits::with_src(y, i, i);
        let y2 = Digits::with_src(y, 2 * i, i);
        // Temporary storage.
        let p_len = i + 1; // For all px, qx below.
        let r_len: u32 = 2 * p_len; // For all r_x, Rx below.
        rt::scoped!(Storage, temp_storage = Storage::new(4u32.wrapping_mul(r_len), self.platform()));
        // We will use the same variable names as the Wikipedia article, as much as
        // C++ lets us: our "p_m1" is their "p(-1)" etc. For consistency with other
        // algorithms, we use X and Y where Wikipedia uses m and n.
        // We will use and reuse the temporary storage as follows:
        //
        //   chunk                  | -------- time ----------->
        //   [0 .. i]               |( po )( p_m1 ) ( r_m2  )
        //   [i+1 .. rlen-1]        |( qo )( q_m1 ) ( r_m2  )
        //   [rlen .. rlen+i]       | (p_1 ) ( p_m2 ) (r_inf)
        //   [rlen+i+1 .. 2*rlen-1] | (q_1 ) ( q_m2 ) (r_inf)
        //   [2*rlen .. 3*rlen-1]   |      (   r_1          )
        //   [3*rlen .. 4*rlen-1]   |             (  r_m1   )
        //
        // This requires interleaving phases 2 and 3 a bit: after computing
        // r_1 = p_1 * q_1, we can reuse p_1's storage for p_m2, and so on.
        let t = temp_storage.get();
        let po = RWDigits::new(t, p_len);
        let qo = RWDigits::new(t.offset(p_len as isize), p_len);
        let p_m2 = RWDigits::new(t.offset(r_len as isize), p_len);
        let q_m2 = RWDigits::new(t.offset(r_len as isize).offset(p_len as isize), p_len);
        let r_1 = RWDigits::new(t.offset(2u32.wrapping_mul(r_len) as isize), r_len);
        let r_m1 = RWDigits::new(t.offset(3u32.wrapping_mul(r_len) as isize), r_len);
        // We can also share the  backing stores of Z, r_0, R0.
        let r_0 = RWDigits::with_src(z, 0, r_len);
        // Phase 2a: Evaluation, steps 0, 1, m1.
        // po = X0 + X2
        add_digits_(po, x0, x2);
        // p_0 = X0
        // p_1 = po + X1
        add_digits_(p_m2, po.base, x1);
        // p_m1 = po - X1
        let p_m1 = po;
        let p_m1_sign = subtract_signed(p_m1, po.base, false, x1, false);
        // qo = Y0 + Y2
        add_digits_(qo, y0, y2);
        // q_0 = Y0
        // q_1 = qo + Y1
        add_digits_(q_m2, qo.base, y1);
        // q_m1 = qo - Y1
        let q_m1 = qo;
        let q_m1_sign = subtract_signed(q_m1, qo.base, false, y1, false);
        // Phase 3a: Pointwise multiplication, steps 0, 1, m1.
        self.multiply(r_0, x0, y0);
        self.multiply(r_1, p_m2.base, q_m2.base);
        self.multiply(r_m1, p_m1.base, q_m1.base);
        let r_m1_sign = p_m1_sign != q_m1_sign;
        // Phase 2b: Evaluation, steps m2 and inf.
        // p_m2 = (p_m1 + X2) * 2 - X0
        let mut p_m2_sign = add_signed(p_m2, p_m1.base, p_m1_sign, x2, false);
        times_two(p_m2);
        p_m2_sign = subtract_signed(p_m2, p_m2.base, p_m2_sign, x0, false);
        // p_inf = X2

        // q_m2 = (q_m1 + Y2) * 2 - Y0
        let mut q_m2_sign = add_signed(q_m2, q_m1.base, q_m1_sign, y2, false);
        times_two(q_m2);
        q_m2_sign = subtract_signed(q_m2, q_m2.base, q_m2_sign, y0, false);
        // q_inf = Y2

        // Phase 3b: Pointwise multiplication, steps m2 and inf.
        let r_m2 = RWDigits::new(t, r_len);
        self.multiply(r_m2, p_m2.base, q_m2.base);
        let r_m2_sign = p_m2_sign != q_m2_sign;
        let r_inf = RWDigits::new(t.offset(r_len as isize), r_len);
        self.multiply(r_inf, x2, y2);
        // Phase 4: Interpolation.
        let r0 = r_0.base;
        let r4 = r_inf.base;
        // R3 <- (r_m2 - r_1) / 3
        let r3 = r_m2;
        let mut r3_sign = subtract_signed(r3, r_m2.base, r_m2_sign, r_1.base, false);
        divide_by_three(r3);
        // R1 <- (r_1 - r_m1) / 2
        let r1 = r_1;
        let mut r1_sign = subtract_signed(r1, r_1.base, false, r_m1.base, r_m1_sign);
        divide_by_two(r1);
        // R2 <- r_m1 - r_0
        let r2 = r_m1;
        let mut r2_sign = subtract_signed(r2, r_m1.base, r_m1_sign, r0, false);
        // R3 <- (R2 - R3) / 2 + 2 * r_inf
        r3_sign = subtract_signed(r3, r2.base, r2_sign, r3.base, r3_sign);
        divide_by_two(r3);
        // TODO(jkummerow): Would it be a measurable improvement to write an
        // "AddTwice" helper?
        r3_sign = add_signed(r3, r3.base, r3_sign, r_inf.base, false);
        r3_sign = add_signed(r3, r3.base, r3_sign, r_inf.base, false);
        // R2 <- R2 + R1 - R4
        r2_sign = add_signed(r2, r2.base, r2_sign, r1.base, r1_sign);
        r2_sign = subtract_signed(r2, r2.base, r2_sign, r4, false);
        // R1 <- R1 - R3
        r1_sign = subtract_signed(r1, r1.base, r1_sign, r3.base, r3_sign);
        // Phase 5: Recomposition. R0 is already in place. Overflow can't happen.
        let mut j = r0.len();
        while j < z.len() {
            Ptr::to(&mut z.index(j)).assign(0);
            j += 1;
        }
        add_and_return_overflow(z.add(i), r1.base);
        add_and_return_overflow(z.add(2 * i), r2.base);
        add_and_return_overflow(z.add(3u32.wrapping_mul(i)), r3.base);
        add_and_return_overflow(z.add(4u32.wrapping_mul(i)), r4);
    }

    pub unsafe fn multiply_toom_cook(&self, z: RWDigits, x: Digits, y: Digits) {
        let k = y.len();
        // TODO(jkummerow): Would it be a measurable improvement to share the
        // scratch memory for several invocations?
        let x0 = Digits::with_src(x, 0, k);
        self.toom3_main(z, x0, y);
        if x.len() > y.len() {
            rt::scoped!(ScratchDigits, t = ScratchDigits::new(2u32.wrapping_mul(k), self.platform()));
            let mut i = k;
            while i < x.len() {
                let xi = Digits::with_src(x, i, k);
                // TODO(jkummerow): would it be a measurable improvement to craft a
                // "ToomChunk" method in the style of {karatsuba_chunk}?
                self.toom3_main(t.base, xi, y);
                add_and_return_overflow(z.add(i), t.base.base); // Can't overflow.
                i = i.wrapping_add(k);
            }
        }
    }
}

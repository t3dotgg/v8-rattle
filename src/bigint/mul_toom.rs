// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/mul-toom.cc

use crate::src::bigint::bigint::{
    AddSigned, Add_Digits, Digits, Processor, RWDigits, RWDigits_WritableDigitReference, SubtractSigned, kDigitBits,
    kHalfDigitBits, kHalfDigitMask,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, Storage};
use crate::src::bigint::vector_arithmetic::AddAndReturnOverflow;

// Toom-Cook multiplication.
// Reference: https://en.wikipedia.org/wiki/Toom%E2%80%93Cook_multiplication

pub unsafe fn TimesTwo(mut X: RWDigits) {
    let mut carry: usize = 0;
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut X.base) {
        let d = RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut X, i));
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut X, i), (d << 1) | carry);
        carry = d.wrapping_shr((kDigitBits - 1) as u32);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn DivideByTwo(mut X: RWDigits) {
    let mut carry: usize = 0;
    let mut i = Digits::len(&raw mut X.base);
    while {
        let v_1 = i;
        i = v_1.wrapping_sub(1);
        v_1
    } > 0
    {
        let d = RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut X, i));
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut X, i), (d >> 1) | carry);
        carry = d.wrapping_shl((kDigitBits - 1) as u32);
    }
}

pub unsafe fn DivideByThree(mut X: RWDigits) {
    let mut remainder: usize = 0;
    let mut i = Digits::len(&raw mut X.base);
    while {
        let v_1 = i;
        i = v_1.wrapping_sub(1);
        v_1
    } > 0
    {
        let d = RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut X, i));
        let upper = remainder.wrapping_shl(kHalfDigitBits as u32) | d.wrapping_shr(kHalfDigitBits as u32);
        let u_result = upper / 3;
        remainder = upper.wrapping_sub(3usize.wrapping_mul(u_result));
        let lower = remainder.wrapping_shl(kHalfDigitBits as u32) | (d & kHalfDigitMask);
        let l_result = lower / 3;
        remainder = lower.wrapping_sub(3usize.wrapping_mul(l_result));
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut X, i),
            u_result.wrapping_shl(kHalfDigitBits as u32) | l_result,
        );
    }
}

impl ProcessorImpl {
    // Set {len_} to 1 rather than 0 so that attempts to access the first digit
    // will crash.

    pub unsafe fn Toom3Main(this: *mut Self, mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
        // Phase 1: Splitting.
        let i = (Digits::len(&raw mut X).max(Digits::len(&raw mut Y)).wrapping_sub(1) / 3).wrapping_add(1);
        let X0 = Digits::new_Digits(X, 0, i);
        let X1 = Digits::new_Digits(X, i, i);
        let X2 = Digits::new_Digits(X, 2u32.wrapping_mul(i), i);
        let Y0 = Digits::new_Digits(Y, 0, i);
        let Y1 = Digits::new_Digits(Y, i, i);
        let Y2 = Digits::new_Digits(Y, 2u32.wrapping_mul(i), i);
        // Temporary storage.
        let p_len = i.wrapping_add(1); // For all px, qx below.
        let r_len: u32 = 2u32.wrapping_mul(p_len); // For all r_x, Rx below.
        let mut temp_storage = Storage::new(4u32.wrapping_mul(r_len), Processor::platform(this as *mut Processor));
        let _temp_storage = rt::guard(&raw mut temp_storage);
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
        let t = Storage::get(&raw mut temp_storage);
        let po = RWDigits::new(t, p_len);
        let qo = RWDigits::new(t.offset(p_len as isize), p_len);
        let p_m2 = RWDigits::new(t.offset(r_len as isize), p_len);
        let q_m2 = RWDigits::new(t.offset(r_len as isize).offset(p_len as isize), p_len);
        let r_1 = RWDigits::new(t.offset(2u32.wrapping_mul(r_len) as isize), r_len);
        let r_m1 = RWDigits::new(t.offset(3u32.wrapping_mul(r_len) as isize), r_len);
        // We can also share the  backing stores of Z, r_0, R0.
        let r_0 = RWDigits::new_RWDigits(Z, 0, r_len);
        // Phase 2a: Evaluation, steps 0, 1, m1.
        // po = X0 + X2
        Add_Digits(po, X0, X2);
        // p_0 = X0
        // p_1 = po + X1
        Add_Digits(p_m2, po.base, X1);
        // p_m1 = po - X1
        let p_m1 = po;
        let p_m1_sign = SubtractSigned(p_m1, po.base, false, X1, false);
        // qo = Y0 + Y2
        Add_Digits(qo, Y0, Y2);
        // q_0 = Y0
        // q_1 = qo + Y1
        Add_Digits(q_m2, qo.base, Y1);
        // q_m1 = qo - Y1
        let q_m1 = qo;
        let q_m1_sign = SubtractSigned(q_m1, qo.base, false, Y1, false);
        // Phase 3a: Pointwise multiplication, steps 0, 1, m1.
        Self::Multiply(this, r_0, X0, Y0);
        Self::Multiply(this, r_1, p_m2.base, q_m2.base);
        Self::Multiply(this, r_m1, p_m1.base, q_m1.base);
        let r_m1_sign = p_m1_sign != q_m1_sign;
        // Phase 2b: Evaluation, steps m2 and inf.
        // p_m2 = (p_m1 + X2) * 2 - X0
        let mut p_m2_sign = AddSigned(p_m2, p_m1.base, p_m1_sign, X2, false);
        TimesTwo(p_m2);
        p_m2_sign = SubtractSigned(p_m2, p_m2.base, p_m2_sign, X0, false);
        // p_inf = X2

        // q_m2 = (q_m1 + Y2) * 2 - Y0
        let mut q_m2_sign = AddSigned(q_m2, q_m1.base, q_m1_sign, Y2, false);
        TimesTwo(q_m2);
        q_m2_sign = SubtractSigned(q_m2, q_m2.base, q_m2_sign, Y0, false);
        // q_inf = Y2

        // Phase 3b: Pointwise multiplication, steps m2 and inf.
        let r_m2 = RWDigits::new(t, r_len);
        Self::Multiply(this, r_m2, p_m2.base, q_m2.base);
        let r_m2_sign = p_m2_sign != q_m2_sign;
        let r_inf = RWDigits::new(t.offset(r_len as isize), r_len);
        Self::Multiply(this, r_inf, X2, Y2);
        // Phase 4: Interpolation.
        let mut R0 = r_0.base;
        let R4 = r_inf.base;
        // R3 <- (r_m2 - r_1) / 3
        let R3 = r_m2;
        let mut R3_sign = SubtractSigned(R3, r_m2.base, r_m2_sign, r_1.base, false);
        DivideByThree(R3);
        // R1 <- (r_1 - r_m1) / 2
        let R1 = r_1;
        let mut R1_sign = SubtractSigned(R1, r_1.base, false, r_m1.base, r_m1_sign);
        DivideByTwo(R1);
        // R2 <- r_m1 - r_0
        let R2 = r_m1;
        let mut R2_sign = SubtractSigned(R2, r_m1.base, r_m1_sign, R0, false);
        // R3 <- (R2 - R3) / 2 + 2 * r_inf
        R3_sign = SubtractSigned(R3, R2.base, R2_sign, R3.base, R3_sign);
        DivideByTwo(R3);
        // TODO(jkummerow): Would it be a measurable improvement to write an
        // "AddTwice" helper?
        R3_sign = AddSigned(R3, R3.base, R3_sign, r_inf.base, false);
        R3_sign = AddSigned(R3, R3.base, R3_sign, r_inf.base, false);
        // R2 <- R2 + R1 - R4
        R2_sign = AddSigned(R2, R2.base, R2_sign, R1.base, R1_sign);
        R2_sign = SubtractSigned(R2, R2.base, R2_sign, R4, false);
        // R1 <- R1 - R3
        R1_sign = SubtractSigned(R1, R1.base, R1_sign, R3.base, R3_sign);
        // Phase 5: Recomposition. R0 is already in place. Overflow can't happen.
        let mut j = Digits::len(&raw mut R0);
        while j < Digits::len(&raw mut Z.base) {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, j), 0);
            j = j.wrapping_add(1);
        }
        AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, i), R1.base);
        AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, 2u32.wrapping_mul(i)), R2.base);
        AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, 3u32.wrapping_mul(i)), R3.base);
        AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, 4u32.wrapping_mul(i)), R4);
    }

    pub unsafe fn MultiplyToomCook(this: *mut Self, mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
        let k = Digits::len(&raw mut Y);
        // TODO(jkummerow): Would it be a measurable improvement to share the
        // scratch memory for several invocations?
        let X0 = Digits::new_Digits(X, 0, k);
        Self::Toom3Main(this, Z, X0, Y);
        if Digits::len(&raw mut X) > Digits::len(&raw mut Y) {
            let mut T = ScratchDigits::new(2u32.wrapping_mul(k), Processor::platform(this as *mut Processor));
            let _T = rt::guard(&raw mut T);
            let mut i = k;
            while i < Digits::len(&raw mut X) {
                let Xi = Digits::new_Digits(X, i, k);
                // TODO(jkummerow): would it be a measurable improvement to craft a
                // "ToomChunk" method in the style of {KaratsubaChunk}?
                Self::Toom3Main(this, T.base, Xi, Y);
                AddAndReturnOverflow(RWDigits::op_add(&raw mut Z, i), T.base.base); // Can't overflow.
                i = i.wrapping_add(k);
            }
        }
    }
}

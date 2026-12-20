// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/div-barrett.cc

use std::ptr;
use crate::src::bigint::bigint::{
    BURNIKEL_THRESHOLD, DIGIT_BITS, Digits, NEWTON_INVERSION_THRESHOLD, Processor, RWDigits, WritableDigitReference,
    add, add_digits_, digit_div, digit_sub2, div_ceil, greater_than_or_equal, inplace_add_and_return_carry,
    inplace_sub_and_return_borrow, subtract, subtract_and_return_borrow,
};
use crate::src::bigint::bigint_internal::{MAX_NUM_DIGITS, ProcessorImpl, ScratchDigits};
use crate::src::bigint::div_helpers::{
    INVERT_NEWTON_EXTRA_SPACE, ShiftedDigits, divide_barrett_scratch_space, invert_scratch_space, left_shift, put_at,
    right_shift,
};

impl ProcessorImpl {
    /// Z := (the fractional part of) 1/V, via naive division.
    /// See comments at {Invert} and {invert_newton} below for details.
    pub unsafe fn invert_basecase(this: *mut Self, mut z: RWDigits, mut v: Digits, scratch: RWDigits) {
        let n = Digits::len(&raw mut v);
        let mut x = RWDigits::with_src(scratch, 0, 2u32.wrapping_mul(n));
        let mut borrow: usize = 0;
        let mut i: u32 = 0;
        while i < n {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut x, i), 0);
            i += 1;
        }
        while i < 2u32.wrapping_mul(n) {
            let a = digit_sub2(0, Digits::index(&raw mut v, i.wrapping_sub(n)), borrow, &raw mut borrow);
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut x, i), a);
            i += 1;
        }
        let mut r = RWDigits::new(ptr::null_mut(), 0); // We don't need the remainder.
        if n < BURNIKEL_THRESHOLD {
            Self::divide_schoolbook(this, &raw mut z, &raw mut r, &raw mut x.base, &raw mut v);
        } else {
            Self::divide_burnikel_ziegler(this, z, r, x.base, v);
        }
    }

    /// This is Algorithm 4.2 from the paper.
    /// Computes the inverse of V, shifted by DIGIT_BITS * 2 * V.len, accurate to
    /// V.len+1 digits. The V.len low digits of the result digits will be written
    /// to Z, plus there is an implicit top digit with value 1.
    /// Needs invert_newton_scratch_space(V.len) of scratch space.
    /// The result is either correct or off by one (about half the time it is
    /// correct, half the time it is one too much, and in the corner case where V is
    /// minimal and the implicit top digit would have to be 2 it is one too little).
    /// Barrett's division algorithm can handle that, so we don't care.
    pub unsafe fn invert_newton(this: *mut Self, mut z: RWDigits, mut v: Digits, scratch: RWDigits) {
        let vn = Digits::len(&raw mut v);
        let s_offset: u32 = 0;
        let w_offset: u32 = 0; // S and W can share their scratch space.
        let u_offset = vn.wrapping_add(INVERT_NEWTON_EXTRA_SPACE);
        // The base case won't work otherwise.
        let basecase_precision = (NEWTON_INVERSION_THRESHOLD - 1).min(vn.wrapping_sub(1) / 2 + 1);
        // V must have more digits than the basecase.
        // Step (1): Setup.
        // Calculate precision required at each step.
        // {k} is the number of fraction bits for the current iteration.
        const { assert!(MAX_NUM_DIGITS <= u32::MAX / DIGIT_BITS as u32) };
        let mut k = vn.wrapping_mul(DIGIT_BITS as u32);
        rt::local!(target_fraction_bits, [i32; 8 * size_of::<u32>()]); // "k_i" in the paper.
        let mut iteration: i32 = -1; // "i" in the paper, except inverted to run downwards.
        while k > basecase_precision.wrapping_mul(DIGIT_BITS as u32) {
            iteration = iteration.wrapping_add(1);
            *(target_fraction_bits as *mut i32).offset(iteration as isize) = k as i32;
            k = k.wrapping_sub(1) / 2 + 1;
        }
        // At this point, k <= kBasecasePrecision*DIGIT_BITS is the number of
        // fraction bits to use in the base case. {iteration} is the highest index
        // in use for f[].

        // Step (2): Initial approximation.
        let initial_digits = div_ceil!(k.wrapping_add(1));
        let top_part_of_v = Digits::with_src(v, vn.wrapping_sub(initial_digits), initial_digits);
        Self::invert_basecase(this, z, top_part_of_v, scratch);
        WritableDigitReference::assign(
            &mut RWDigits::index(&raw mut z, initial_digits),
            WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, initial_digits)).wrapping_add(1),
        ); // Implicit top digit.
        // From now on, we'll keep Z.len updated to the part that's already computed.
        RWDigits::set_len(&raw mut z, initial_digits + 1);
        // Step (3): Precision doubling loop.
        loop {
            // (3b): S = Z^2
            let mut s = RWDigits::with_src(scratch, s_offset, 2u32.wrapping_mul(Digits::len(&raw mut z.base)));
            Self::multiply(this, s, z.base, z.base);
            if Self::should_terminate(this) {
                return;
            }
            Digits::trim_one(&raw mut s.base); // Top digit of S is unused.
            // (3c): T = V, truncated so that at least 2k+3 fraction bits remain.
            let mut fraction_digits: u32 = div_ceil!(2u32.wrapping_mul(k).wrapping_add(3));
            let t_len = Digits::len(&raw mut v).min(fraction_digits);
            let mut t = Digits::with_src(v, Digits::len(&raw mut v).wrapping_sub(t_len), t_len);
            // (3d): U = T * S, truncated so that at least 2k+1 fraction bits remain
            // (U has one integer digit, which might be zero).
            fraction_digits = div_ceil!(2u32.wrapping_mul(k).wrapping_add(1));
            let mut u = RWDigits::with_src(
                scratch,
                u_offset,
                Digits::len(&raw mut s.base).wrapping_add(Digits::len(&raw mut t)),
            );
            Self::multiply(this, u, s.base, t);
            if Self::should_terminate(this) {
                return;
            }
            u = RWDigits::add(
                &raw mut u,
                Digits::len(&raw mut u.base).wrapping_sub(1u32.wrapping_add(fraction_digits)),
            );
            // (3e): W = 2 * Z, padded with "0" fraction bits so that it has the
            // same number of fraction bits as U.
            let mut w = RWDigits::with_src(scratch, w_offset, Digits::len(&raw mut u.base));
            let padding_digits = Digits::len(&raw mut u.base).wrapping_sub(Digits::len(&raw mut z.base));
            for i in 0..padding_digits {
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut w, i), 0);
            }
            left_shift(RWDigits::add(&raw mut w, padding_digits), z.base, 1);
            // (3f): Z = W - U.
            // This check is '<=' instead of '<' because U's top digit is its
            // integer part, and we want vn fraction digits.
            if Digits::len(&raw mut u.base) <= vn {
                // Normal subtraction.
                // This is not the last iteration.
                RWDigits::set_len(&raw mut z, Digits::len(&raw mut u.base));
                subtract_and_return_borrow(z, w.base, u.base);
            } else {
                // Truncate some least significant digits so that we get vn
                // fraction digits, and compute the integer digit separately.
                // This is the last iteration.
                RWDigits::set_len(&raw mut z, vn);
                let w_part =
                    Digits::with_src(w.base, Digits::len(&raw mut w.base).wrapping_sub(vn).wrapping_sub(1), vn);
                let u_part =
                    Digits::with_src(u.base, Digits::len(&raw mut u.base).wrapping_sub(vn).wrapping_sub(1), vn);
                let borrow = subtract_and_return_borrow(z, w_part, u_part);
                let integer_part =
                    Digits::msd(&raw mut w.base).wrapping_sub(Digits::msd(&raw mut u.base)).wrapping_sub(borrow);
                if integer_part == 2 {
                    // This is the rare case where the correct result would be 2.0, but
                    // since we can't express that by returning only the fractional part
                    // with an implicit 1-digit, we have to return [1.]9999... instead.
                    let mut i: u32 = 0;
                    while i < Digits::len(&raw mut z.base) {
                        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), !0);
                        i += 1;
                    }
                }
                break;
            }
            // (3g, 3h): Update local variables and loop.
            k = *(target_fraction_bits as *mut i32).offset(iteration as isize) as u32;
            iteration = iteration.wrapping_sub(1);
        }
    }

    /// Computes the inverse of V, shifted by DIGIT_BITS * 2 * V.len, accurate to
    /// V.len+1 digits. The V.len low digits of the result digits will be written
    /// to Z, plus there is an implicit top digit with value 1.
    /// (Corner case: if V is minimal, the implicit digit should be 2; in that case
    /// we return one less than the correct answer. divide_barrett can handle that.)
    /// Needs invert_scratch_space(V.len) digits of scratch space.
    pub unsafe fn invert(this: *mut Self, mut z: RWDigits, mut v: Digits, scratch: RWDigits) {
        let vn = Digits::len(&raw mut v);
        if vn >= NEWTON_INVERSION_THRESHOLD {
            Self::invert_newton(this, z, v, scratch);
            return;
        }
        if vn == 1 {
            let d = Digits::index(&raw mut v, 0);
            let mut dummy_remainder: usize = 0;
            let a = digit_div(!d, !0, d, &raw mut dummy_remainder);
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, 0), a);
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, 1), 0);
        } else {
            Self::invert_basecase(this, z, v, scratch);
            if WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut z, vn)) == 1 {
                for i in 0..vn {
                    WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), !0);
                }
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, vn), 0);
            }
        }
    }

    /// This is algorithm 3.5 from the paper.
    /// Computes Q(uotient) and R(emainder) for A/B using I, which is a
    /// precomputed approximation of 1/B (e.g. with invert() above).
    /// Needs divide_barrett_scratch_space(A.len) scratch space.
    pub unsafe fn divide_barrett_with_digits(
        this: *mut Self,
        mut q: RWDigits,
        mut r: RWDigits,
        mut a: Digits,
        mut b: Digits,
        mut i: Digits,
        scratch: RWDigits,
    ) {
        let orig_q_len = Digits::len(&raw mut q.base);
        // (1): A1 = A with B.len fewer digits.
        let a1 = Digits::add(&raw mut a, Digits::len(&raw mut b));
        // (2): Q = A1*I with I.len fewer digits.
        // {I} has an implicit high digit with value 1, so we add {A1} to the high
        // part of the multiplication result.
        let mut k = RWDigits::with_src(scratch, 0, 2u32.wrapping_mul(Digits::len(&raw mut i)));
        Self::multiply(this, k, a1, i);
        if Self::should_terminate(this) {
            return;
        }
        RWDigits::set_len(&raw mut q, Digits::len(&raw mut i).wrapping_add(1));
        add_digits_(q, RWDigits::add(&raw mut k, Digits::len(&raw mut i)).base, a1);
        // K is no longer used, can reuse {scratch} for P.

        // (3): R = A - B*Q (approximate remainder).
        let mut p = RWDigits::with_src(scratch, 0, Digits::len(&raw mut a).wrapping_add(1));
        Self::multiply(this, p, b, q.base);
        if Self::should_terminate(this) {
            return;
        }
        let borrow = subtract_and_return_borrow(r, a, Digits::with_src(p.base, 0, Digits::len(&raw mut b)));
        // R may be allocated wider than B, zero out any extra digits if so.
        let mut i_2 = Digits::len(&raw mut b);
        while i_2 < Digits::len(&raw mut r.base) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut r, i_2), 0);
            i_2 += 1;
        }
        let mut r_high = Digits::index(&raw mut a, Digits::len(&raw mut b))
            .wrapping_sub(WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut p, Digits::len(&raw mut b))))
            .wrapping_sub(borrow);
        // Adjust R and Q so that they become the correct remainder and quotient.
        // The number of iterations is guaranteed to be at most some very small
        // constant, unless the caller gave us a bad approximate quotient.
        if r_high >> (DIGIT_BITS - 1) == 1 {
            // (5b): R < 0, so R += B
            let mut q_sub: usize = 0;
            loop {
                r_high = r_high.wrapping_add(inplace_add_and_return_carry(r, b));
                q_sub = q_sub.wrapping_add(1);
                if r_high == 0 {
                    break;
                }
            }
            subtract(q, q_sub);
        } else {
            let mut q_add: usize = 0;
            while r_high != 0 || greater_than_or_equal(r.base, b) {
                // (5c): R >= B, so R -= B
                r_high = r_high.wrapping_sub(inplace_sub_and_return_borrow(r, b));
                q_add = q_add.wrapping_add(1);
            }
            add(q, q_add);
        }
        // (5a): Return.
        let final_q_len = Digits::len(&raw mut q.base);
        RWDigits::set_len(&raw mut q, orig_q_len);
        for i_2 in final_q_len..orig_q_len {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut q, i_2), 0);
        }
    }

    /// Computes Q(uotient) and R(emainder) for A/B, using Barrett division.
    pub unsafe fn divide_barrett(this: *mut Self, mut q: RWDigits, r: RWDigits, mut a: Digits, mut b: Digits) {
        // Normalize B, and shift A by the same amount.
        rt::scoped!(
            ShiftedDigits,
            b_normalized = ShiftedDigits::new(&raw mut b, Processor::platform(this as *mut Processor), -1, false)
        );
        rt::scoped!(
            ShiftedDigits,
            a_normalized = ShiftedDigits::new(
                &raw mut a,
                Processor::platform(this as *mut Processor),
                ShiftedDigits::shift(&raw mut b_normalized),
                false
            )
        );
        // Keep the code below more concise.
        b = *(&raw const b_normalized as *const Digits);
        a = *(&raw const a_normalized as *const Digits);
        // The core divide_barrett function above only supports A having at most
        // twice as many digits as B. We generalize this to arbitrary inputs
        // similar to Burnikel-Ziegler division by performing a t-by-1 division
        // of B-sized chunks. It's easy to special-case the situation where we
        // don't need to bother.
        let barrett_dividend_length: u32 = if Digits::len(&raw mut a) <= 2u32.wrapping_mul(Digits::len(&raw mut b)) {
            Digits::len(&raw mut a)
        } else {
            2u32.wrapping_mul(Digits::len(&raw mut b))
        };
        let i_len = barrett_dividend_length.wrapping_sub(Digits::len(&raw mut b));
        // +1 is for temporary use by invert().
        rt::scoped!(
            ScratchDigits,
            i = ScratchDigits::new(i_len.wrapping_add(1), Processor::platform(this as *mut Processor))
        );
        let scratch_len = invert_scratch_space(i_len).max(divide_barrett_scratch_space(barrett_dividend_length));
        rt::scoped!(
            ScratchDigits,
            scratch = ScratchDigits::new(scratch_len, Processor::platform(this as *mut Processor))
        );
        Self::invert(
            this,
            i.base,
            Digits::with_src(b, Digits::len(&raw mut b).wrapping_sub(i_len), i_len),
            scratch.base,
        );
        if Self::should_terminate(this) {
            return;
        }
        Digits::trim_one(&raw mut i.base.base);
        if Digits::len(&raw mut a) > 2u32.wrapping_mul(Digits::len(&raw mut b)) {
            // This follows the variable names and and algorithmic steps of
            // divide_burnikel_ziegler().
            let n = Digits::len(&raw mut b); // Chunk length.
            // (5): {t} is the number of B-sized chunks of A.
            let t: u32 = rt::div(Digits::len(&raw mut a).wrapping_sub(1), n).wrapping_add(1);
            // (6)/(7): Z is used for the current 2-chunk block to be divided by B,
            // initialized to the two topmost chunks of A.
            let z_len = n.wrapping_mul(2);
            rt::scoped!(ScratchDigits, z = ScratchDigits::new(z_len, Processor::platform(this as *mut Processor)));
            put_at(z.base, Digits::add(&raw mut a, n.wrapping_mul(t.wrapping_sub(2))), z_len);
            // (8): For i from t-2 downto 0 do
            let qi_len = n.wrapping_add(1);
            rt::scoped!(ScratchDigits, qi = ScratchDigits::new(qi_len, Processor::platform(this as *mut Processor)));
            rt::scoped!(ScratchDigits, ri = ScratchDigits::new(n, Processor::platform(this as *mut Processor)));
            // First iteration unrolled and specialized.
            let mut i_2 = t.wrapping_sub(2);
            Self::divide_barrett_with_digits(this, qi.base, ri.base, z.base.base, b, i.base.base, scratch.base);
            if Self::should_terminate(this) {
                return;
            }
            let mut target = RWDigits::add(&raw mut q, n.wrapping_mul(i_2));
            // In the first iteration, all qi_len = n + 1 digits may be used.
            let to_copy = qi_len.min(Digits::len(&raw mut target.base));
            for j in 0..to_copy {
                WritableDigitReference::assign_writable_digit_reference(
                    &mut RWDigits::index(&raw mut target, j),
                    RWDigits::index(&raw mut qi.base, j),
                );
            }
            let mut j = to_copy;
            while j < Digits::len(&raw mut target.base) {
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut target, j), 0);
                j += 1;
            }
            // Now loop over any remaining iterations.
            let mut i_2 = t.wrapping_sub(3) as i32;
            while i_2 >= 0 {
                // (8b): If i > 0, set Z_(i-1) = [Ri, A_(i-1)].
                // (De-duped with unrolled first iteration, hence reading A_(i).)
                put_at(RWDigits::add(&raw mut z.base, n), ri.base.base, n);
                put_at(z.base, Digits::add(&raw mut a, n.wrapping_mul(i_2 as u32)), n);
                // (8a): Compute Qi, Ri such that Zi = B*Qi + Ri.
                Self::divide_barrett_with_digits(this, qi.base, ri.base, z.base.base, b, i.base.base, scratch.base);
                if Self::should_terminate(this) {
                    return;
                }
                // (9): Return Q = [Q_(t-2), ..., Q_0]...
                put_at(RWDigits::add(&raw mut q, n.wrapping_mul(i_2 as u32)), qi.base.base, n);
                i_2 -= 1;
            }
            Digits::normalize(&raw mut ri.base.base);
            // (9): ...and R = R_0 * 2^(-leading_zeros).
            right_shift(r, ri.base.base, ShiftedDigits::shift(&raw mut b_normalized));
        } else {
            Self::divide_barrett_with_digits(this, q, r, a, b, i.base.base, scratch.base);
            if Self::should_terminate(this) {
                return;
            }
            right_shift(r, r.base, ShiftedDigits::shift(&raw mut b_normalized));
        }
    }
}

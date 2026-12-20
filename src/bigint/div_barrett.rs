// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/div-barrett.cc

use crate::src::bigint::bigint::{
    Add, Add_Digits, Digits, GreaterThanOrEqual, InplaceAddAndReturnCarry, InplaceSubAndReturnBorrow, Processor,
    RWDigits, RWDigits_WritableDigitReference, Subtract, SubtractAndReturnBorrow, digit_div, digit_sub2,
    kBurnikelThreshold, kDigitBits, kNewtonInversionThreshold,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, kMaxNumDigits};
use crate::src::bigint::div_helpers::{
    DivideBarrettScratchSpace, InvertScratchSpace, LeftShift, PutAt, RightShift, ShiftedDigits, kInvertNewtonExtraSpace,
};

impl ProcessorImpl {
    /// Z := (the fractional part of) 1/V, via naive division.
    /// See comments at {Invert} and {InvertNewton} below for details.
    pub unsafe fn InvertBasecase(this: *mut Self, mut Z: RWDigits, mut V: Digits, scratch: RWDigits) {
        let n = Digits::len(&raw mut V);
        let mut X = RWDigits::new_RWDigits(scratch, 0, 2u32.wrapping_mul(n));
        let mut borrow: usize = 0;
        let mut i: u32 = 0;
        while i < n {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut X, i), 0);
            i = i.wrapping_add(1);
        }
        while i < 2u32.wrapping_mul(n) {
            let a_1 = digit_sub2(0, Digits::op_index(&raw mut V, i.wrapping_sub(n)), borrow, &raw mut borrow);
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut X, i), a_1);
            i = i.wrapping_add(1);
        }
        let mut R = RWDigits::new(std::ptr::null_mut::<usize>(), 0); // We don't need the remainder.
        if n < kBurnikelThreshold {
            Self::DivideSchoolbook(this, &raw mut Z, &raw mut R, &raw mut X.base, &raw mut V);
        } else {
            Self::DivideBurnikelZiegler(this, Z, R, X.base, V);
        }
    }

    /// This is Algorithm 4.2 from the paper.
    /// Computes the inverse of V, shifted by kDigitBits * 2 * V.len, accurate to
    /// V.len+1 digits. The V.len low digits of the result digits will be written
    /// to Z, plus there is an implicit top digit with value 1.
    /// Needs InvertNewtonScratchSpace(V.len) of scratch space.
    /// The result is either correct or off by one (about half the time it is
    /// correct, half the time it is one too much, and in the corner case where V is
    /// minimal and the implicit top digit would have to be 2 it is one too little).
    /// Barrett's division algorithm can handle that, so we don't care.
    pub unsafe fn InvertNewton(this: *mut Self, mut Z: RWDigits, mut V: Digits, scratch: RWDigits) {
        let vn = Digits::len(&raw mut V);
        let kSOffset: u32 = 0;
        let kWOffset: u32 = 0; // S and W can share their scratch space.
        let kUOffset = vn.wrapping_add(kInvertNewtonExtraSpace);
        // The base case won't work otherwise.
        let basecase_precision = (kNewtonInversionThreshold - 1).min((vn.wrapping_sub(1) / 2).wrapping_add(1));
        // V must have more digits than the basecase.
        // Step (1): Setup.
        // Calculate precision required at each step.
        // {k} is the number of fraction bits for the current iteration.
        const { assert!(kMaxNumDigits <= u32::MAX / kDigitBits as u32) };
        let mut k = vn.wrapping_mul(kDigitBits as u32);
        rt::local!(target_fraction_bits, [i32; 8 * size_of::<u32>()]); // "k_i" in the paper.
        let mut iteration: i32 = -1; // "i" in the paper, except inverted to run downwards.
        while k > basecase_precision.wrapping_mul(kDigitBits as u32) {
            iteration = iteration.wrapping_add(1);
            *(target_fraction_bits as *mut i32).offset(iteration as isize) = k as i32;
            k = (k.wrapping_sub(1) / 2).wrapping_add(1);
        }
        // At this point, k <= kBasecasePrecision*kDigitBits is the number of
        // fraction bits to use in the base case. {iteration} is the highest index
        // in use for f[].

        // Step (2): Initial approximation.
        let initial_digits = (k.wrapping_add(1).wrapping_sub(1) / kDigitBits as u32).wrapping_add(1);
        let top_part_of_v = Digits::new_Digits(V, vn.wrapping_sub(initial_digits), initial_digits);
        Self::InvertBasecase(this, Z, top_part_of_v, scratch);
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, initial_digits),
            RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut Z, initial_digits))
                .wrapping_add(1),
        ); // Implicit top digit.
        // From now on, we'll keep Z.len updated to the part that's already computed.
        RWDigits::set_len(&raw mut Z, initial_digits.wrapping_add(1));
        // Step (3): Precision doubling loop.
        loop {
            // (3b): S = Z^2
            let mut S = RWDigits::new_RWDigits(scratch, kSOffset, 2u32.wrapping_mul(Digits::len(&raw mut Z.base)));
            Self::Multiply(this, S, Z.base, Z.base);
            if Self::should_terminate(this) {
                return;
            }
            Digits::TrimOne(&raw mut S.base); // Top digit of S is unused.
            // (3c): T = V, truncated so that at least 2k+3 fraction bits remain.
            let mut fraction_digits: u32 =
                (2u32.wrapping_mul(k).wrapping_add(3).wrapping_sub(1) / kDigitBits as u32).wrapping_add(1);
            let t_len = Digits::len(&raw mut V).min(fraction_digits);
            let mut T = Digits::new_Digits(V, Digits::len(&raw mut V).wrapping_sub(t_len), t_len);
            // (3d): U = T * S, truncated so that at least 2k+1 fraction bits remain
            // (U has one integer digit, which might be zero).
            fraction_digits =
                (2u32.wrapping_mul(k).wrapping_add(1).wrapping_sub(1) / kDigitBits as u32).wrapping_add(1);
            let mut U = RWDigits::new_RWDigits(
                scratch,
                kUOffset,
                Digits::len(&raw mut S.base).wrapping_add(Digits::len(&raw mut T)),
            );
            Self::Multiply(this, U, S.base, T);
            if Self::should_terminate(this) {
                return;
            }
            U = RWDigits::op_add(
                &raw mut U,
                Digits::len(&raw mut U.base).wrapping_sub(1u32.wrapping_add(fraction_digits)),
            );
            // (3e): W = 2 * Z, padded with "0" fraction bits so that it has the
            // same number of fraction bits as U.
            let mut W = RWDigits::new_RWDigits(scratch, kWOffset, Digits::len(&raw mut U.base));
            let padding_digits = Digits::len(&raw mut U.base).wrapping_sub(Digits::len(&raw mut Z.base));
            for i in 0..padding_digits {
                RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut W, i), 0);
            }
            LeftShift(RWDigits::op_add(&raw mut W, padding_digits), Z.base, 1);
            // (3f): Z = W - U.
            // This check is '<=' instead of '<' because U's top digit is its
            // integer part, and we want vn fraction digits.
            if Digits::len(&raw mut U.base) <= vn {
                // Normal subtraction.
                // This is not the last iteration.
                RWDigits::set_len(&raw mut Z, Digits::len(&raw mut U.base));
                SubtractAndReturnBorrow(Z, W.base, U.base);
            } else {
                // Truncate some least significant digits so that we get vn
                // fraction digits, and compute the integer digit separately.
                // This is the last iteration.
                RWDigits::set_len(&raw mut Z, vn);
                let W_part =
                    Digits::new_Digits(W.base, Digits::len(&raw mut W.base).wrapping_sub(vn).wrapping_sub(1), vn);
                let U_part =
                    Digits::new_Digits(U.base, Digits::len(&raw mut U.base).wrapping_sub(vn).wrapping_sub(1), vn);
                let borrow = SubtractAndReturnBorrow(Z, W_part, U_part);
                let integer_part =
                    Digits::msd(&raw mut W.base).wrapping_sub(Digits::msd(&raw mut U.base)).wrapping_sub(borrow);
                if integer_part == 2 {
                    // This is the rare case where the correct result would be 2.0, but
                    // since we can't express that by returning only the fractional part
                    // with an implicit 1-digit, we have to return [1.]9999... instead.
                    let mut i: u32 = 0;
                    while i < Digits::len(&raw mut Z.base) {
                        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), !0);
                        i = i.wrapping_add(1);
                    }
                }
                break;
            }
            // (3g, 3h): Update local variables and loop.
            k = *(target_fraction_bits as *mut i32).offset(iteration as isize) as u32;
            iteration = iteration.wrapping_sub(1);
        }
    }

    /// Computes the inverse of V, shifted by kDigitBits * 2 * V.len, accurate to
    /// V.len+1 digits. The V.len low digits of the result digits will be written
    /// to Z, plus there is an implicit top digit with value 1.
    /// (Corner case: if V is minimal, the implicit digit should be 2; in that case
    /// we return one less than the correct answer. DivideBarrett can handle that.)
    /// Needs InvertScratchSpace(V.len) digits of scratch space.
    pub unsafe fn Invert(this: *mut Self, mut Z: RWDigits, mut V: Digits, scratch: RWDigits) {
        let vn = Digits::len(&raw mut V);
        if vn >= kNewtonInversionThreshold {
            Self::InvertNewton(this, Z, V, scratch);
            return;
        }
        if vn == 1 {
            let d = Digits::op_index(&raw mut V, 0);
            let mut dummy_remainder: usize = 0;
            let a_1 = digit_div(!d, !0, d, &raw mut dummy_remainder);
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, 0), a_1);
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, 1), 0);
        } else {
            Self::InvertBasecase(this, Z, V, scratch);
            if RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut Z, vn)) == 1 {
                for i in 0..vn {
                    RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), !0);
                }
                RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, vn), 0);
            }
        }
    }

    /// This is algorithm 3.5 from the paper.
    /// Computes Q(uotient) and R(emainder) for A/B using I, which is a
    /// precomputed approximation of 1/B (e.g. with Invert() above).
    /// Needs DivideBarrettScratchSpace(A.len) scratch space.
    pub unsafe fn DivideBarrett_Digits(
        this: *mut Self,
        mut Q: RWDigits,
        mut R: RWDigits,
        mut A: Digits,
        mut B: Digits,
        mut I: Digits,
        scratch: RWDigits,
    ) {
        let orig_q_len = Digits::len(&raw mut Q.base);
        // (1): A1 = A with B.len fewer digits.
        let A1 = Digits::op_add(&raw mut A, Digits::len(&raw mut B));
        // (2): Q = A1*I with I.len fewer digits.
        // {I} has an implicit high digit with value 1, so we add {A1} to the high
        // part of the multiplication result.
        let mut K = RWDigits::new_RWDigits(scratch, 0, 2u32.wrapping_mul(Digits::len(&raw mut I)));
        Self::Multiply(this, K, A1, I);
        if Self::should_terminate(this) {
            return;
        }
        RWDigits::set_len(&raw mut Q, Digits::len(&raw mut I).wrapping_add(1));
        Add_Digits(Q, RWDigits::op_add(&raw mut K, Digits::len(&raw mut I)).base, A1);
        // K is no longer used, can reuse {scratch} for P.

        // (3): R = A - B*Q (approximate remainder).
        let mut P = RWDigits::new_RWDigits(scratch, 0, Digits::len(&raw mut A).wrapping_add(1));
        Self::Multiply(this, P, B, Q.base);
        if Self::should_terminate(this) {
            return;
        }
        let borrow = SubtractAndReturnBorrow(R, A, Digits::new_Digits(P.base, 0, Digits::len(&raw mut B)));
        // R may be allocated wider than B, zero out any extra digits if so.
        let mut i = Digits::len(&raw mut B);
        while i < Digits::len(&raw mut R.base) {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut R, i), 0);
            i = i.wrapping_add(1);
        }
        let mut r_high = Digits::op_index(&raw mut A, Digits::len(&raw mut B))
            .wrapping_sub(RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(
                &raw mut P,
                Digits::len(&raw mut B),
            )))
            .wrapping_sub(borrow);
        // Adjust R and Q so that they become the correct remainder and quotient.
        // The number of iterations is guaranteed to be at most some very small
        // constant, unless the caller gave us a bad approximate quotient.
        if r_high.wrapping_shr((kDigitBits - 1) as u32) == 1 {
            // (5b): R < 0, so R += B
            let mut q_sub: usize = 0;
            loop {
                r_high = r_high.wrapping_add(InplaceAddAndReturnCarry(R, B));
                q_sub = q_sub.wrapping_add(1);
                if r_high == 0 {
                    break;
                }
            }
            Subtract(Q, q_sub);
        } else {
            let mut q_add: usize = 0;
            while r_high != 0 || GreaterThanOrEqual(R.base, B) {
                // (5c): R >= B, so R -= B
                r_high = r_high.wrapping_sub(InplaceSubAndReturnBorrow(R, B));
                q_add = q_add.wrapping_add(1);
            }
            Add(Q, q_add);
        }
        // (5a): Return.
        let final_q_len = Digits::len(&raw mut Q.base);
        RWDigits::set_len(&raw mut Q, orig_q_len);
        for i in final_q_len..orig_q_len {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Q, i), 0);
        }
    }

    /// Computes Q(uotient) and R(emainder) for A/B, using Barrett division.
    pub unsafe fn DivideBarrett(this: *mut Self, mut Q: RWDigits, R: RWDigits, mut A: Digits, mut B: Digits) {
        // Normalize B, and shift A by the same amount.
        let mut b_normalized = ShiftedDigits::new(&raw mut B, Processor::platform(this as *mut Processor), -1, false);
        let _b_normalized = rt::guard(&raw mut b_normalized);
        let mut a_normalized = ShiftedDigits::new(
            &raw mut A,
            Processor::platform(this as *mut Processor),
            ShiftedDigits::shift(&raw mut b_normalized),
            false,
        );
        let _a_normalized = rt::guard(&raw mut a_normalized);
        // Keep the code below more concise.
        B = *(&raw const b_normalized as *const Digits);
        A = *(&raw const a_normalized as *const Digits);
        // The core DivideBarrett function above only supports A having at most
        // twice as many digits as B. We generalize this to arbitrary inputs
        // similar to Burnikel-Ziegler division by performing a t-by-1 division
        // of B-sized chunks. It's easy to special-case the situation where we
        // don't need to bother.
        let barrett_dividend_length: u32 = if Digits::len(&raw mut A) <= 2u32.wrapping_mul(Digits::len(&raw mut B)) {
            Digits::len(&raw mut A)
        } else {
            2u32.wrapping_mul(Digits::len(&raw mut B))
        };
        let i_len = barrett_dividend_length.wrapping_sub(Digits::len(&raw mut B));
        // +1 is for temporary use by Invert().
        let mut I = ScratchDigits::new(i_len.wrapping_add(1), Processor::platform(this as *mut Processor));
        let _I = rt::guard(&raw mut I);
        let scratch_len = InvertScratchSpace(i_len).max(DivideBarrettScratchSpace(barrett_dividend_length));
        let mut scratch = ScratchDigits::new(scratch_len, Processor::platform(this as *mut Processor));
        let _scratch = rt::guard(&raw mut scratch);
        Self::Invert(
            this,
            I.base,
            Digits::new_Digits(B, Digits::len(&raw mut B).wrapping_sub(i_len), i_len),
            scratch.base,
        );
        if Self::should_terminate(this) {
            return;
        }
        Digits::TrimOne(&raw mut I.base.base);
        if Digits::len(&raw mut A) > 2u32.wrapping_mul(Digits::len(&raw mut B)) {
            // This follows the variable names and and algorithmic steps of
            // DivideBurnikelZiegler().
            let n = Digits::len(&raw mut B); // Chunk length.
            // (5): {t} is the number of B-sized chunks of A.
            let t: u32 = rt::div(Digits::len(&raw mut A).wrapping_sub(1), n).wrapping_add(1);
            // (6)/(7): Z is used for the current 2-chunk block to be divided by B,
            // initialized to the two topmost chunks of A.
            let z_len = n.wrapping_mul(2);
            let mut Z = ScratchDigits::new(z_len, Processor::platform(this as *mut Processor));
            let _Z = rt::guard(&raw mut Z);
            PutAt(Z.base, Digits::op_add(&raw mut A, n.wrapping_mul(t.wrapping_sub(2))), z_len);
            // (8): For i from t-2 downto 0 do
            let qi_len = n.wrapping_add(1);
            let mut Qi = ScratchDigits::new(qi_len, Processor::platform(this as *mut Processor));
            let _Qi = rt::guard(&raw mut Qi);
            let mut Ri = ScratchDigits::new(n, Processor::platform(this as *mut Processor));
            let _Ri = rt::guard(&raw mut Ri);
            // First iteration unrolled and specialized.
            let mut i = t.wrapping_sub(2);
            Self::DivideBarrett_Digits(this, Qi.base, Ri.base, Z.base.base, B, I.base.base, scratch.base);
            if Self::should_terminate(this) {
                return;
            }
            let mut target = RWDigits::op_add(&raw mut Q, n.wrapping_mul(i));
            // In the first iteration, all qi_len = n + 1 digits may be used.
            let to_copy = qi_len.min(Digits::len(&raw mut target.base));
            for j in 0..to_copy {
                RWDigits_WritableDigitReference::op_assign_WritableDigitReference_ref(
                    &mut RWDigits::op_index(&raw mut target, j),
                    RWDigits::op_index(&raw mut Qi.base, j),
                );
            }
            let mut j = to_copy;
            while j < Digits::len(&raw mut target.base) {
                RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut target, j), 0);
                j = j.wrapping_add(1);
            }
            // Now loop over any remaining iterations.
            let mut i = t.wrapping_sub(3) as i32;
            while i >= 0 {
                // (8b): If i > 0, set Z_(i-1) = [Ri, A_(i-1)].
                // (De-duped with unrolled first iteration, hence reading A_(i).)
                PutAt(RWDigits::op_add(&raw mut Z.base, n), Ri.base.base, n);
                PutAt(Z.base, Digits::op_add(&raw mut A, n.wrapping_mul(i as u32)), n);
                // (8a): Compute Qi, Ri such that Zi = B*Qi + Ri.
                Self::DivideBarrett_Digits(this, Qi.base, Ri.base, Z.base.base, B, I.base.base, scratch.base);
                if Self::should_terminate(this) {
                    return;
                }
                // (9): Return Q = [Q_(t-2), ..., Q_0]...
                PutAt(RWDigits::op_add(&raw mut Q, n.wrapping_mul(i as u32)), Qi.base.base, n);
                i = i.wrapping_sub(1);
            }
            Digits::Normalize(&raw mut Ri.base.base);
            // (9): ...and R = R_0 * 2^(-leading_zeros).
            RightShift(R, Ri.base.base, ShiftedDigits::shift(&raw mut b_normalized));
        } else {
            Self::DivideBarrett_Digits(this, Q, R, A, B, I.base.base, scratch.base);
            if Self::should_terminate(this) {
                return;
            }
            RightShift(R, R.base, ShiftedDigits::shift(&raw mut b_normalized));
        }
    }
}

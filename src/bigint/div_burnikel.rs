// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/div-burnikel.cc

use crate::src::bigint::bigint::{
    AddAndReturnCarry, BitLength, Compare, CountLeadingZeros_usize, Digits, DivideSingle, InplaceAddAndReturnCarry,
    InplaceSubAndReturnBorrow, Platform, Processor, RWDigits, RWDigits_WritableDigitReference, Subtract,
    SubtractWithNormalization, kBurnikelThreshold,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, Storage, kMaxNumDigits};
use crate::src::bigint::div_helpers::{LeftShift, PutAt, RightShift};

// Burnikel-Ziegler division.
// Reference: "Fast Recursive Division" by Christoph Burnikel and Joachim
// Ziegler, found at http://cr.yp.to/bib/1998/burnikel.ps

/// Compares [a_high, A] with B.
/// Returns:
/// - a value < 0 if [a_high, A] < B
/// - 0           if [a_high, A] == B
/// - a value > 0 if [a_high, A] > B.
pub unsafe fn SpecialCompare(a_high: usize, mut A: Digits, mut B: Digits) -> i32 {
    Digits::Normalize(&raw mut B);
    let a_len: u32 = if a_high == 0 {
        Digits::Normalize(&raw mut A);
        Digits::len(&raw mut A)
    } else {
        Digits::len(&raw mut A).wrapping_add(1)
    };
    const { assert!(kMaxNumDigits <= 2147483647) };
    let diff = a_len.wrapping_sub(Digits::len(&raw mut B)) as i32;
    if diff != 0 {
        return diff;
    }
    let mut i = a_len.wrapping_sub(1) as i32;
    if a_high != 0 {
        if a_high > Digits::op_index(&raw mut B, i as u32) {
            return 1;
        }
        if a_high < Digits::op_index(&raw mut B, i as u32) {
            return -1;
        }
        i = i.wrapping_sub(1);
    }
    while i >= 0 && Digits::op_index(&raw mut A, i as u32) == Digits::op_index(&raw mut B, i as u32) {
        i = i.wrapping_sub(1);
    }
    if i < 0 {
        return 0;
    }
    if Digits::op_index(&raw mut A, i as u32) > Digits::op_index(&raw mut B, i as u32) { 1 } else { -1 }
}

pub unsafe fn SetOnes(mut X: RWDigits) {
    rt::memset(
        RWDigits::digits(&raw mut X) as *mut rt::c_void,
        0xFFi32,
        (Digits::len(&raw mut X.base) as usize).wrapping_mul(size_of::<usize>()),
    );
}

/// Since the Burnikel-Ziegler method is inherently recursive, we put
/// non-changing data into a container object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BZ {
    pub proc_: *mut ProcessorImpl,
    pub platform_: *mut Platform,
    pub scratch_mem_: Storage,
}

impl rt::Destroy for BZ {
    #[inline(always)]
    unsafe fn destroy(this: *mut BZ) { BZ::dtor(this) }
}

impl BZ {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Storage::dtor(&raw mut (*this).scratch_mem_); }

    #[inline]
    pub unsafe fn new(proc: *mut ProcessorImpl, scratch_space: u32) -> Self {
        let mut this = Self {
            proc_: proc,
            platform_: Processor::platform(proc as *mut Processor),
            scratch_mem_: rt::room!(Storage),
        };
        this.scratch_mem_ =
            Storage::new(if scratch_space >= kBurnikelThreshold { scratch_space } else { 0 }, this.platform_);
        this
    }

    pub unsafe fn DivideBasecase(this: *mut Self, mut Q: RWDigits, mut R: RWDigits, mut A: Digits, mut B: Digits) {
        Digits::Normalize(&raw mut A);
        Digits::Normalize(&raw mut B);
        let cmp = Compare(A, B);
        if cmp <= 0 {
            RWDigits::Clear(&raw mut Q);
            if cmp == 0 {
                // If A == B, then Q=1, R=0.
                RWDigits::Clear(&raw mut R);
                RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Q, 0), 1);
            } else {
                // If A < B, then Q=0, R=A.
                PutAt(R, A, Digits::len(&raw mut R.base));
            }
            return;
        }
        if Digits::len(&raw mut B) == 1 {
            DivideSingle(Q, RWDigits::digits(&raw mut R), A, Digits::op_index(&raw mut B, 0));
            ProcessorImpl::AddWorkEstimate((*this).proc_, Digits::len(&raw mut A) as usize);
            return;
        }
        ProcessorImpl::DivideSchoolbook((*this).proc_, &raw mut Q, &raw mut R, &raw mut A, &raw mut B);
    }

    /// Algorithm 2 from the paper. Variable names same as there.
    /// Returns Q(uotient) and R(emainder) for A/B, with B having two thirds
    /// the size of A = [A1, A2, A3].
    pub unsafe fn D3n2n(this: *mut Self, Q: RWDigits, R: RWDigits, A1A2: Digits, A3: Digits, mut B: Digits) {
        let n = Digits::len(&raw mut B) / 2;
        // Actual condition is stricter than length: A < B * 2^(kDigitBits * n)
        // 1. Split A into three parts A = [A1, A2, A3] with Ai < 2^(kDigitBits * n).
        let A1 = Digits::new_Digits(A1A2, n, n);
        // 2. Split B into two parts B = [B1, B2] with Bi < 2^(kDigitBits * n).
        let B1 = Digits::new_Digits(B, n, n);
        let B2 = Digits::new_Digits(B, 0, n);
        // 3. Distinguish the cases A1 < B1 or A1 >= B1.
        let Qhat = Q;
        let R1 = RWDigits::new_RWDigits(R, n, n);
        let mut r1_high: usize = 0;
        if Compare(A1, B1) < 0 {
            // 3a. If A1 < B1, compute Qhat = floor([A1, A2] / B1) with remainder R1
            //     using algorithm D2n1n.
            Self::D2n1n(this, Qhat, R1, A1A2, B1);
            if ProcessorImpl::should_terminate((*this).proc_) {
                return;
            }
        } else {
            // 3b. If A1 >= B1, set Qhat = 2^(kDigitBits * n) - 1 and set
            //     R1 = [A1, A2] - [B1, 0] + [0, B1]
            SetOnes(Qhat);
            // Step 1: compute A1 - B1, which can't underflow because of the comparison
            // guarding this else-branch, and always has a one-digit result because
            // of this function's preconditions.
            let mut temp = R1;
            SubtractWithNormalization(temp, A1, B1);
            Digits::Normalize(&raw mut temp.base);
            if Digits::len(&raw mut temp.base) > 0 {
                r1_high = RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut temp, 0));
            }
            // Step 2: compute A2 + B1.
            let A2 = Digits::new_Digits(A1A2, 0, n);
            r1_high = r1_high.wrapping_add(AddAndReturnCarry(R1, A2, B1));
        }
        // 4. Compute D = Qhat * B2 using (Karatsuba) multiplication.
        let D = RWDigits::new(Storage::get(&raw mut (*this).scratch_mem_), 2u32.wrapping_mul(n));
        ProcessorImpl::Multiply((*this).proc_, D, Qhat.base, B2);
        if ProcessorImpl::should_terminate((*this).proc_) {
            return;
        }
        // 5. Compute Rhat = R1*2^(kDigitBits * n) + A3 - D = [R1, A3] - D.
        PutAt(R, A3, n);
        // 6. As long as Rhat < 0, repeat:
        while SpecialCompare(r1_high, R.base, D.base) < 0 {
            // 6a. Rhat = Rhat + B
            r1_high = r1_high.wrapping_add(InplaceAddAndReturnCarry(R, B));
            // 6b. Qhat = Qhat - 1
            Subtract(Qhat, 1);
        }
        // 5. Compute Rhat = R1*2^(kDigitBits * n) + A3 - D = [R1, A3] - D.
        InplaceSubAndReturnBorrow(R, D.base);
        // 7. Return R = Rhat, Q = Qhat.
    }

    /// Algorithm 1 from the paper. Variable names same as there.
    /// Returns Q(uotient) and (R)emainder for A/B, with A twice the size of B.
    pub unsafe fn D2n1n(this: *mut Self, Q: RWDigits, R: RWDigits, A: Digits, mut B: Digits) {
        let n = Digits::len(&raw mut B);
        // A < B * 2^(kDigitsBits * n)
        // 1. If n is odd or smaller than some convenient constant, compute Q and R
        //    by school division and return.
        if (n & 1) == 1 || n < kBurnikelThreshold {
            Self::DivideBasecase(this, Q, R, A, B);
            return;
        }
        // 2. Split A into four parts A = [A1, ..., A4] with
        //    Ai < 2^(kDigitBits * n / 2). Split B into two parts [B2, B1] with
        //    Bi < 2^(kDigitBits * n / 2).
        let A1A2 = Digits::new_Digits(A, n, n);
        let A3 = Digits::new_Digits(A, n / 2, n / 2);
        let A4 = Digits::new_Digits(A, 0, n / 2);
        // 3. Compute the high part Q1 of floor(A/B) as
        //    Q1 = floor([A1, A2, A3] / [B1, B2]) with remainder R1 = [R11, R12],
        //    using algorithm D3n2n.
        let Q1 = RWDigits::new_RWDigits(Q, n / 2, n / 2);
        let mut R1 = ScratchDigits::new(n, (*this).platform_);
        let _R1 = rt::guard(&raw mut R1);
        Self::D3n2n(this, Q1, R1.base, A1A2, A3, B);
        if ProcessorImpl::should_terminate((*this).proc_) {
            return;
        }
        // 4. Compute the low part Q2 of floor(A/B) as
        //    Q2 = floor([R11, R12, A4] / [B1, B2]) with remainder R, using
        //    algorithm D3n2n.
        let Q2 = RWDigits::new_RWDigits(Q, 0, n / 2);
        Self::D3n2n(this, Q2, R, R1.base.base, A4, B);
        // 5. Return Q = [Q1, Q2] and R.
    }
}

impl ProcessorImpl {
    /// Algorithm 3 from the paper. Variables names same as there.
    /// Returns Q(uotient) and R(emainder) for A/B (no size restrictions).
    /// R is optional, Q is not.
    pub unsafe fn DivideBurnikelZiegler(
        this: *mut Self,
        mut Q: RWDigits,
        mut R: RWDigits,
        mut A: Digits,
        mut B: Digits,
    ) {
        let mut r = Digits::len(&raw mut A);
        let s = Digits::len(&raw mut B);
        // The requirements are:
        // - n >= s, n as small as possible.
        // - m must be a power of two.
        // 1. Set m = min {2^k | 2^k * kBurnikelThreshold > s}.
        let m = 1i32.wrapping_shl(BitLength((s / kBurnikelThreshold) as i32) as u32) as u32;
        // 2. Set j = roundup(s/m) and n = j * m.
        let j: u32 = rt::div(s.wrapping_sub(1), m).wrapping_add(1);
        let n = j.wrapping_mul(m);
        // 3. Set sigma = max{tao | 2^tao * B < 2^(kDigitBits * n)}.
        let sigma = CountLeadingZeros_usize(Digits::op_index(&raw mut B, s.wrapping_sub(1)));
        let digit_shift = n.wrapping_sub(s);
        // 4. Set B = B * 2^sigma to normalize B. Shift A by the same amount.
        // Usage of temp: B[n], Z[2n], Ri[n], Qi[n].
        let mut temp = ScratchDigits::new(n.wrapping_mul(5), Processor::platform(this as *mut Processor));
        let _temp = rt::guard(&raw mut temp);
        let mut B_shifted = RWDigits::new_RWDigits(temp.base, 0, n);
        LeftShift(RWDigits::op_add(&raw mut B_shifted, digit_shift), B, sigma);
        for i in 0..digit_shift {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut B_shifted, i), 0);
        }
        B = B_shifted.base;
        // We need an extra digit if A's top digit does not have enough space for
        // the left-shift by {sigma}. Additionally, the top bit of A must be 0
        // (see "-1" in step 5 below), which combined with B being normalized (i.e.
        // B's top bit is 1) ensures the preconditions of the helper functions.
        let extra_digit: i32 =
            if CountLeadingZeros_usize(Digits::op_index(&raw mut A, r.wrapping_sub(1))) < sigma.wrapping_add(1) {
                1
            } else {
                0
            };
        r = Digits::len(&raw mut A).wrapping_add(digit_shift).wrapping_add(extra_digit as u32);
        let mut A_shifted = ScratchDigits::new(r, Processor::platform(this as *mut Processor));
        let _A_shifted = rt::guard(&raw mut A_shifted);
        LeftShift(RWDigits::op_add(&raw mut A_shifted.base, digit_shift), A, sigma);
        for i in 0..digit_shift {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut A_shifted.base, i), 0);
        }
        A = A_shifted.base.base;
        // 5. Set t = min{t >= 2 | A < 2^(kDigitBits * t * n - 1)}.
        let t: u32 = rt::div(r.wrapping_sub(1), n).wrapping_add(1).max(2);
        // 6. Split A conceptually into t blocks.
        // 7. Set Z_(t-2) = [A_(t-1), A_(t-2)].
        let z_len = n.wrapping_mul(2);
        let mut Z = RWDigits::new_RWDigits(temp.base, n, z_len);
        PutAt(Z, Digits::op_add(&raw mut A, n.wrapping_mul(t.wrapping_sub(2))), z_len);
        // 8. For i from t-2 downto 0 do:
        let mut bz = BZ::new(this, n);
        let _bz = rt::guard(&raw mut bz);
        let mut Ri = RWDigits::new_RWDigits(temp.base, 3u32.wrapping_mul(n), n);
        // First iteration unrolled and specialized.
        // We might not have n digits at the top of Q, so use temporary storage
        // for Qi...
        let mut Qi = RWDigits::new_RWDigits(temp.base, 4u32.wrapping_mul(n), n);
        BZ::D2n1n(&raw mut bz, Qi, Ri, Z.base, B);
        if Self::should_terminate(this) {
            return;
        }
        // ...but there *will* be enough space for any non-zero result digits!
        Digits::Normalize(&raw mut Qi.base);
        let mut target = RWDigits::op_add(&raw mut Q, n.wrapping_mul(t.wrapping_sub(2)));
        PutAt(target, Qi.base, Digits::len(&raw mut target.base));
        // Now loop over any remaining iterations.
        let mut i = t.wrapping_sub(3) as i32;
        while i >= 0 {
            // 8b. If i > 0, set Z_(i-1) = [Ri, A_(i-1)].
            // (De-duped with unrolled first iteration, hence reading A_(i).)
            PutAt(RWDigits::op_add(&raw mut Z, n), Ri.base, n);
            PutAt(Z, Digits::op_add(&raw mut A, n.wrapping_mul(i as u32)), n);
            // 8a. Using algorithm D2n1n compute Qi, Ri such that Zi = B*Qi + Ri.
            let mut Qi = RWDigits::new_RWDigits(Q, (i as u32).wrapping_mul(n), n);
            BZ::D2n1n(&raw mut bz, Qi, Ri, Z.base, B);
            if Self::should_terminate(this) {
                return;
            }
            i = i.wrapping_sub(1);
        }
        if Digits::len(&raw mut R.base) != 0 {
            let mut Ri_part = Digits::new_Digits(Ri.base, digit_shift, Digits::len(&raw mut Ri.base));
            Digits::Normalize(&raw mut Ri_part);
            RightShift(R, Ri_part, sigma);
        }
    }
}

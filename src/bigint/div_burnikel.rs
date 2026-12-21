// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/div-burnikel.cc

use crate::src::bigint::bigint::{
    BURNIKEL_THRESHOLD, Digits, Platform, RWDigits, add_and_return_carry, bit_length, compare, count_leading_zeros,
    divide_single, inplace_add_and_return_carry, inplace_sub_and_return_borrow, subtract, subtract_with_normalization,
};
use crate::src::bigint::bigint_internal::{MAX_NUM_DIGITS, ProcessorImpl, ScratchDigits, Storage};
use crate::src::bigint::div_helpers::{left_shift, put_at, right_shift};
use rt::{Place as _, Ptr, Text as _};

// Burnikel-Ziegler division.
// Reference: "Fast Recursive Division" by Christoph Burnikel and Joachim
// Ziegler, found at http://cr.yp.to/bib/1998/burnikel.ps

/// Compares [a_high, A] with B.
/// Returns:
/// - a value < 0 if [a_high, A] < B
/// - 0           if [a_high, A] == B
/// - a value > 0 if [a_high, A] > B.
pub unsafe fn special_compare(a_high: usize, a: Digits, b: Digits) -> i32 {
    b.normalize();
    let a_len: u32 = if a_high == 0 {
        a.normalize();
        a.len()
    } else {
        a.len().wrapping_add(1)
    };
    const { assert!(MAX_NUM_DIGITS <= 2147483647) };
    let diff = a_len.wrapping_sub(b.len()) as i32;
    if diff != 0 {
        return diff;
    }
    let mut i = a_len.wrapping_sub(1) as i32;
    if a_high != 0 {
        if a_high > b.index(i as u32) {
            return 1;
        }
        if a_high < b.index(i as u32) {
            return -1;
        }
        i = i.wrapping_sub(1);
    }
    while i >= 0 && a.index(i as u32) == b.index(i as u32) {
        i -= 1;
    }
    if i < 0 {
        return 0;
    }
    if a.index(i as u32) > b.index(i as u32) { 1 } else { -1 }
}

pub unsafe fn set_ones(x: RWDigits) {
    rt::memset(x.digits().cast::<rt::c_void>(), 0xFFi32, x.len() as usize * size_of::<usize>());
}

/// Since the Burnikel-Ziegler method is inherently recursive, we put
/// non-changing data into a container object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BZ {
    pub proc: Ptr<ProcessorImpl>,
    pub platform: Ptr<Platform>,
    pub scratch_mem: Storage,
}

impl BZ {
    #[inline]
    pub unsafe fn destroy(&self) { self.scratch_mem.destroy(); }

    #[inline]
    pub unsafe fn new(proc: Ptr<ProcessorImpl>, scratch_space: u32) -> Self {
        let mut this = Self { proc, platform: proc.platform(), scratch_mem: rt::room!(Storage) };
        this.scratch_mem =
            Storage::new(if scratch_space >= BURNIKEL_THRESHOLD { scratch_space } else { 0 }, this.platform);
        this
    }
}

impl rt::Destroy for BZ {
    #[inline(always)]
    unsafe fn destroy(this: *mut BZ) { BZ::destroy(&*this) }
}

impl BZ {
    pub unsafe fn divide_basecase(&self, mut q: RWDigits, mut r: RWDigits, mut a: Digits, mut b: Digits) {
        a.normalize();
        b.normalize();
        let cmp = compare(a, b);
        if cmp <= 0 {
            q.clear();
            if cmp == 0 {
                // If A == B, then Q=1, R=0.
                r.clear();
                Ptr::to(&mut q.index(0)).assign(1);
            } else {
                // If A < B, then Q=0, R=A.
                put_at(r, a, r.len());
            }
            return;
        }
        if b.len() == 1 {
            divide_single(q, r.digits(), a, b.index(0));
            self.proc.add_work_estimate(a.len() as usize);
            return;
        }
        ProcessorImpl::divide_schoolbook(self.proc.raw(), q.p().raw(), r.p().raw(), a.p().raw(), b.p().raw());
    }

    /// Algorithm 2 from the paper. Variable names same as there.
    /// Returns Q(uotient) and R(emainder) for A/B, with B having two thirds
    /// the size of A = [A1, A2, A3].
    pub unsafe fn d3n2n(&self, q: RWDigits, r: RWDigits, a1_a2: Digits, a3: Digits, b: Digits) {
        let n = b.len() / 2;
        // Actual condition is stricter than length: A < B * 2^(DIGIT_BITS * n)
        // 1. Split A into three parts A = [A1, A2, A3] with Ai < 2^(kDigitBits * n).
        let a1 = Digits::with_src(a1_a2, n, n);
        // 2. Split B into two parts B = [B1, B2] with Bi < 2^(kDigitBits * n).
        let b1 = Digits::with_src(b, n, n);
        let b2 = Digits::with_src(b, 0, n);
        // 3. Distinguish the cases A1 < B1 or A1 >= B1.
        let qhat = q;
        let r1 = RWDigits::with_src(r, n, n);
        let mut r1_high: usize = 0;
        if compare(a1, b1) < 0 {
            // 3a. If A1 < B1, compute Qhat = floor([A1, A2] / B1) with remainder R1
            //     using algorithm D2n1n.
            self.d2n1n(qhat, r1, a1_a2, b1);
            if self.proc.should_terminate() {
                return;
            }
        } else {
            // 3b. If A1 >= B1, set Qhat = 2^(kDigitBits * n) - 1 and set
            //     R1 = [A1, A2] - [B1, 0] + [0, B1]
            set_ones(qhat);
            // Step 1: compute A1 - B1, which can't underflow because of the comparison
            // guarding this else-branch, and always has a one-digit result because
            // of this function's preconditions.
            let temp = r1;
            subtract_with_normalization(temp, a1, b1);
            temp.normalize();
            if temp.len() > 0 {
                r1_high = Ptr::to(&mut temp.index(0)).to_usize();
            }
            // Step 2: compute A2 + B1.
            let a2 = Digits::with_src(a1_a2, 0, n);
            r1_high = r1_high.wrapping_add(add_and_return_carry(r1, a2, b1));
        }
        // 4. Compute D = Qhat * B2 using (Karatsuba) multiplication.
        let d = RWDigits::new(self.scratch_mem.get(), 2 * n);
        self.proc.multiply(d, qhat.base, b2);
        if self.proc.should_terminate() {
            return;
        }
        // 5. Compute Rhat = R1*2^(kDigitBits * n) + A3 - D = [R1, A3] - D.
        put_at(r, a3, n);
        // 6. As long as Rhat < 0, repeat:
        while special_compare(r1_high, r.base, d.base) < 0 {
            // 6a. Rhat = Rhat + B
            r1_high = r1_high.wrapping_add(inplace_add_and_return_carry(r, b));
            // 6b. Qhat = Qhat - 1
            subtract(qhat, 1);
        }
        // 5. Compute Rhat = R1*2^(kDigitBits * n) + A3 - D = [R1, A3] - D.
        inplace_sub_and_return_borrow(r, d.base);
        // 7. Return R = Rhat, Q = Qhat.
    }

    /// Algorithm 1 from the paper. Variable names same as there.
    /// Returns Q(uotient) and (R)emainder for A/B, with A twice the size of B.
    pub unsafe fn d2n1n(&self, q: RWDigits, r: RWDigits, a: Digits, b: Digits) {
        let n = b.len();
        // A < B * 2^(kDigitsBits * n)
        // 1. If n is odd or smaller than some convenient constant, compute Q and R
        //    by school division and return.
        if (n & 1) == 1 || n < BURNIKEL_THRESHOLD {
            self.divide_basecase(q, r, a, b);
            return;
        }
        // 2. Split A into four parts A = [A1, ..., A4] with
        //    Ai < 2^(DIGIT_BITS * n / 2). Split B into two parts [B2, B1] with
        //    Bi < 2^(DIGIT_BITS * n / 2).
        let a1_a2 = Digits::with_src(a, n, n);
        let a3 = Digits::with_src(a, n / 2, n / 2);
        let a4 = Digits::with_src(a, 0, n / 2);
        // 3. Compute the high part Q1 of floor(A/B) as
        //    Q1 = floor([A1, A2, A3] / [B1, B2]) with remainder R1 = [R11, R12],
        //    using algorithm D3n2n.
        let q1 = RWDigits::with_src(q, n / 2, n / 2);
        rt::scoped!(ScratchDigits, r1 = ScratchDigits::new(n, self.platform));
        self.d3n2n(q1, r1.base, a1_a2, a3, b);
        if self.proc.should_terminate() {
            return;
        }
        // 4. Compute the low part Q2 of floor(A/B) as
        //    Q2 = floor([R11, R12, A4] / [B1, B2]) with remainder R, using
        //    algorithm D3n2n.
        let q2 = RWDigits::with_src(q, 0, n / 2);
        self.d3n2n(q2, r, r1.base.base, a4, b);
        // 5. Return Q = [Q1, Q2] and R.
    }
}

impl ProcessorImpl {
    /// Algorithm 3 from the paper. Variables names same as there.
    /// Returns Q(uotient) and R(emainder) for A/B (no size restrictions).
    /// R is optional, Q is not.
    pub unsafe fn divide_burnikel_ziegler(&self, q: RWDigits, r: RWDigits, mut a: Digits, mut b: Digits) {
        let mut r_2 = a.len();
        let s = b.len();
        // The requirements are:
        // - n >= s, n as small as possible.
        // - m must be a power of two.
        // 1. Set m = min {2^k | 2^k * kBurnikelThreshold > s}.
        let m = 1i32.wrapping_shl(bit_length((s / BURNIKEL_THRESHOLD) as i32) as u32) as u32;
        // 2. Set j = roundup(s/m) and n = j * m.
        let j: u32 = rt::div(s.wrapping_sub(1), m).wrapping_add(1);
        let n = j.wrapping_mul(m);
        // 3. Set sigma = max{tao | 2^tao * B < 2^(kDigitBits * n)}.
        let sigma = count_leading_zeros(b.index(s.wrapping_sub(1)));
        let digit_shift = n.wrapping_sub(s);
        // 4. Set B = B * 2^sigma to normalize B. Shift A by the same amount.
        // Usage of temp: B[n], Z[2n], Ri[n], Qi[n].
        rt::scoped!(ScratchDigits, temp = ScratchDigits::new(n.wrapping_mul(5), self.platform()));
        let b_shifted = RWDigits::with_src(temp.base, 0, n);
        left_shift(b_shifted.add(digit_shift), b, sigma);
        for i in 0..digit_shift {
            Ptr::to(&mut b_shifted.index(i)).assign(0);
        }
        b = b_shifted.base;
        // We need an extra digit if A's top digit does not have enough space for
        // the left-shift by {sigma}. Additionally, the top bit of A must be 0
        // (see "-1" in step 5 below), which combined with B being normalized (i.e.
        // B's top bit is 1) ensures the preconditions of the helper functions.
        let extra_digit: i32 =
            if count_leading_zeros(a.index(r_2.wrapping_sub(1))) < sigma.wrapping_add(1) { 1 } else { 0 };
        r_2 = a.len().wrapping_add(digit_shift).wrapping_add(extra_digit as u32);
        rt::scoped!(ScratchDigits, a_shifted = ScratchDigits::new(r_2, self.platform()));
        left_shift(a_shifted.add(digit_shift), a, sigma);
        for i in 0..digit_shift {
            Ptr::to(&mut a_shifted.index(i)).assign(0);
        }
        a = a_shifted.base.base;
        // 5. Set t = min{t >= 2 | A < 2^(kDigitBits * t * n - 1)}.
        let t: u32 = rt::div(r_2.wrapping_sub(1), n).wrapping_add(1).max(2);
        // 6. Split A conceptually into t blocks.
        // 7. Set Z_(t-2) = [A_(t-1), A_(t-2)].
        let z_len = n.wrapping_mul(2);
        let z = RWDigits::with_src(temp.base, n, z_len);
        put_at(z, a.add(n.wrapping_mul(t.wrapping_sub(2))), z_len);
        // 8. For i from t-2 downto 0 do:
        rt::scoped!(BZ, bz = BZ::new(self.p(), n));
        let ri = RWDigits::with_src(temp.base, 3u32.wrapping_mul(n), n);
        // First iteration unrolled and specialized.
        // We might not have n digits at the top of Q, so use temporary storage
        // for Qi...
        let qi = RWDigits::with_src(temp.base, 4u32.wrapping_mul(n), n);
        bz.d2n1n(qi, ri, z.base, b);
        if self.should_terminate() {
            return;
        }
        // ...but there *will* be enough space for any non-zero result digits!
        qi.normalize();
        let target = q.add(n.wrapping_mul(t.wrapping_sub(2)));
        put_at(target, qi.base, target.len());
        // Now loop over any remaining iterations.
        let mut i = t.wrapping_sub(3) as i32;
        while i >= 0 {
            // 8b. If i > 0, set Z_(i-1) = [Ri, A_(i-1)].
            // (De-duped with unrolled first iteration, hence reading A_(i).)
            put_at(z.add(n), ri.base, n);
            put_at(z, a.add(n.wrapping_mul(i as u32)), n);
            // 8a. Using algorithm D2n1n compute Qi, Ri such that Zi = B*Qi + Ri.
            let qi = RWDigits::with_src(q, (i as u32).wrapping_mul(n), n);
            bz.d2n1n(qi, ri, z.base, b);
            if self.should_terminate() {
                return;
            }
            i -= 1;
        }
        if r.len() != 0 {
            let ri_part = Digits::with_src(ri.base, digit_shift, ri.len());
            ri_part.normalize();
            right_shift(r, ri_part, sigma);
        }
    }
}

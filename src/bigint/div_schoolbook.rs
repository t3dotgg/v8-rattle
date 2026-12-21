// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// "Schoolbook" division. This is loosely based on Go's implementation
// found at https://golang.org/src/math/big/nat.go, licensed as follows:
//
// Copyright 2009 The Go Authors. All rights reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file [1].
//
// [1] https://golang.org/LICENSE
//
// From src/bigint/div-schoolbook.cc

use crate::src::bigint::bigint::{Digits, Processor, RWDigits, digit_add2, digit_add3, digit_div, digit_mul};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits};
use rt::{Place as _, Ptr, Text as _};

// "Schoolbook" division. This is loosely based on Go's implementation
// found at https://golang.org/src/math/big/nat.go, licensed as follows:
//
// Copyright 2009 The Go Authors. All rights reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file [1].
//
// [1] https://golang.org/LICENSE

/// Returns whether (factor1 * factor2) > (high << DIGIT_BITS) + low.
pub unsafe fn product_greater_than(factor1: usize, factor2: usize, high: usize, low: usize) -> bool {
    let mut result_high: usize = 0;
    let result_low = digit_mul(factor1, factor2, result_high.p());
    result_high > high || (result_high == high && result_low > low)
}

/// {divide_schoolbook} below performs 2-by-1 digit divisions. On arm/arm64, there
/// is no matching machine instruction for that, and the fallback is slow.
/// Fortunately, the divisor is always the same, so a faster alternative is to
/// precompute its modular multiplicative inverse, and then replace the division
/// with a multiplication-based instruction sequence.
/// On x64 this is approximately as fast as using {digit_div} directly.
/// Note: this relies on {divisor} being left-shifted such that its most
/// significant bit is set, making this technique difficult to apply to
/// {divide_single}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplicativeDigitDiv {
    pub divisor: usize,
    pub inverse: usize,
}

impl MultiplicativeDigitDiv {
    #[inline]
    pub unsafe fn new(divisor: usize) -> Self { Self { divisor, inverse: Self::compute_inverse(divisor) } }

    /// Reference:
    /// https://gmplib.org/~tege/division-paper.pdf, "Algorithm 4".
    #[inline]
    pub unsafe fn div(&self, high: usize, low: usize, remainder: Ptr<usize>) -> usize {
        // Paper: u1 = high, u0 = low, d = divisor, v = inverse,
        // "mod β" means "truncate to digit_t width".
        // 1. <q1, q0> ← v*u1
        let mut q1: usize = 0;
        let mut q0 = digit_mul(high, self.inverse, q1.p());
        // 2. <q1, q0> ← <q1, q0> + <u1, u0>
        let mut carry: usize = 0;
        q0 = digit_add2(q0, low, carry.p());
        q1 = digit_add3(q1, high, carry, carry.p());
        // 3. q1 ← (q1 + 1) mod β
        q1 = q1.wrapping_add(1);
        // 4. r ← (u0 − q1*d) mod β
        let mut r = low.wrapping_sub(q1.wrapping_mul(self.divisor));
        // 5. if r > q0:  // Unpredictable condition
        if r > q0 {
            // 6. q1 ← (q1 − 1) mod β
            q1 = q1.wrapping_sub(1);
            // 7. r ← (r + d) mod β
            r = r.wrapping_add(self.divisor);
        }
        // 8 if r >= d:  // Unlikely condition
        if r >= self.divisor {
            // 9. q1 ← q1 + 1
            q1 = q1.wrapping_add(1);
            // 10. r ← r − d
            r = r.wrapping_sub(self.divisor);
        }
        // 11. return q1, r
        *remainder.m() = r;
        q1
    }

    pub unsafe fn div_raw(p0: *mut Self, p1: usize, p2: usize, p3: *mut usize) -> usize {
        (*p0).div(p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn compute_inverse(divisor: usize) -> usize {
        let high = !divisor;
        let low: usize = !0;
        // Single {div} machine instruction via inline assembly.
        let mut remainder: usize = 0;
        digit_div(high, low, divisor, remainder.p().raw())
    }
}

impl ProcessorImpl {
    // Computes Q(uotient) and R(emainder) for A/B, such that
    // Q = (A - R) / B, with 0 <= R < B.
    // Both Q and R are optional: callers that are only interested in one of them
    // can pass the other with len == 0.
    // If Q is present, its length must be at least A.len - B.len + 1.
    // If R is present, its length must be at least B.len.
    // See Knuth, Volume 2, section 4.3.1, Algorithm D.
    pub unsafe fn divide_schoolbook(
        this: *mut Self,
        Q: *mut RWDigits,
        R: *mut RWDigits,
        A: *mut Digits,
        B: *mut Digits,
    ) {
        let processor = this as *mut Processor;
        let needed_scratch_space = (*A).len.wrapping_add((*B).len).wrapping_add(1);
        // Try to avoid allocations by caching some scratch memory on the processor.
        if needed_scratch_space <= Processor::SMALL_SCRATCH_SIZE {
            divide(this, *Q, *R, *A, *B, at(Processor::get_small_scratch_raw(processor).base.digits));
        } else {
            let scratch = rt::scoped(ScratchDigits::new_raw(needed_scratch_space, Processor::platform_raw(processor)));
            divide(this, *Q, *R, *A, *B, at(scratch.0.base.base.digits));
        }
    }
}

/// The address in a pointer of the translated code, which is a `*mut T` or an `rt::Ptr<T>`.
#[inline(always)]
fn at(digits: impl rt::Pointer<Of = usize>) -> *mut usize { rt::Pointer::address(digits) }

#[inline(always)]
unsafe fn get(digits: *const usize, i: usize) -> usize { digits.add(i).read_unaligned() }

#[inline(always)]
unsafe fn set(digits: *mut usize, i: usize, digit: usize) { digits.add(i).write_unaligned(digit); }

/// z[..n] = x[..n] << shift, which is less than 64. Returns the bits that fall out.
#[inline(always)]
unsafe fn shift_left(z: *mut usize, x: *const usize, n: usize, shift: u32) -> usize {
    let mut before: usize = 0;
    let mut i = 0usize;
    while i < n {
        let digit = get(x, i);
        set(z, i, digit.wrapping_shl(shift) | (before >> 1).wrapping_shr(63u32.wrapping_sub(shift)));
        before = digit;
        i = i.wrapping_add(1);
    }
    (before >> 1).wrapping_shr(63u32.wrapping_sub(shift))
}

/// z[..n] = x[..n] >> shift, which is less than 64.
#[inline(always)]
unsafe fn shift_right(z: *mut usize, x: *const usize, n: usize, shift: u32) {
    let mut digit = get(x, 0);
    let mut i = 1usize;
    while i < n {
        let next = get(x, i);
        set(z, i.wrapping_sub(1), digit.wrapping_shr(shift) | (next << 1).wrapping_shl(63u32.wrapping_sub(shift)));
        digit = next;
        i = i.wrapping_add(1);
    }
    set(z, n.wrapping_sub(1), digit.wrapping_shr(shift));
}

/// u[..n + 1] -= b[..n] * q. Returns whether it was too much.
#[inline(always)]
unsafe fn subtract_product(u: *mut usize, b: *const usize, n: usize, q: usize) -> bool {
    let mut carry: usize = 0;
    let mut i = 0usize;
    while i < n {
        let product = (get(b, i) as u128).wrapping_mul(q as u128).wrapping_add(carry as u128);
        let (difference, borrow) = get(u, i).overflowing_sub(product as usize);
        set(u, i, difference);
        carry = ((product >> 64) as usize).wrapping_add(borrow as usize);
        i = i.wrapping_add(1);
    }
    let (difference, borrow) = get(u, n).overflowing_sub(carry);
    set(u, n, difference);
    borrow
}

/// u[..n + 1] += b[..n], without what is over.
#[inline(always)]
unsafe fn add_back(u: *mut usize, b: *const usize, n: usize) {
    let mut carry = false;
    let mut i = 0usize;
    while i < n {
        let (sum, c) = get(u, i).carrying_add(get(b, i), carry);
        set(u, i, sum);
        carry = c;
        i = i.wrapping_add(1);
    }
    set(u, n, get(u, n).wrapping_add(carry as usize));
}

/// {DivideSchoolbook} with room for one digit more than A and B have together.
#[inline]
unsafe fn divide(processor: *mut ProcessorImpl, Q: RWDigits, R: RWDigits, A: Digits, B: Digits, scratch: *mut usize) {
    // The unusual variable names inside this function are consistent with
    // Knuth's book, as well as with Go's implementation of this algorithm.
    // Maintaining this consistency is probably more useful than trying to
    // come up with more descriptive names for them.
    let n = B.len as usize;
    let a_len = A.len as usize;
    let q_len = Q.base.len as usize;
    let m = a_len.wrapping_sub(n);

    // D1.
    // Left-shift inputs so that the divisor's MSB is set. This is necessary
    // to prevent the digit-wise divisions (see {vn1_divisor.div()} below) from
    // overflowing (they take a two digits wide input, and return a one digit
    // result).
    let shift = get(at(B.digits), n.wrapping_sub(1)).leading_zeros();
    // {b} is B normalized. Don't use {B} past this point!
    let b = scratch;
    shift_left(b, at(B.digits), n, shift);
    // {u} holds the (continuously updated) remaining part of the dividend, which
    // eventually becomes the remainder.
    let u = scratch.add(n);
    let top = shift_left(u, at(A.digits), a_len, shift);
    set(u, a_len, top);

    // D2.
    // Iterate over the dividend's digits (like the "grad school" algorithm).
    // {vn1} is the divisor's most significant digit.
    let vn1 = get(b, n.wrapping_sub(1));
    let vn2 = get(b, n.wrapping_sub(2));
    let mut vn1_divisor = MultiplicativeDigitDiv::new(vn1);
    let mut j = m;
    loop {
        let uj = u.add(j);
        // D3.
        // Estimate the current iteration's quotient digit (see Knuth for details).
        // {qhat} is the current quotient digit.
        let mut qhat: usize = !0;
        // {ujn} is the dividend's most significant remaining digit.
        let ujn = get(uj, n);
        if ujn != vn1 {
            // {rhat} is the current iteration's remainder.
            let mut rhat: usize = 0;
            // Estimate the current quotient digit by dividing the most significant
            // digits of dividend and divisor. The result will not be too small,
            // but could be a bit too large.
            qhat =
                MultiplicativeDigitDiv::div_raw(&raw mut vn1_divisor, ujn, get(uj, n.wrapping_sub(1)), &raw mut rhat);

            // Decrement the quotient estimate as needed by looking at the next
            // digit, i.e. by testing whether
            // qhat * v_{n-2} > (rhat << kDigitBits) + u_{j+n-2}.
            let ujn2 = get(uj, n.wrapping_sub(2));
            while product_greater_than(qhat, vn2, rhat, ujn2) {
                qhat = qhat.wrapping_sub(1);
                let (sum, over) = rhat.overflowing_add(vn1);
                rhat = sum;
                // v[n-1] >= 0, so this tests for overflow.
                if over {
                    break;
                }
            }
        }

        // D4.
        // Multiply the divisor with the current quotient digit, and subtract
        // it from the dividend. If there was "borrow", then the quotient digit
        // was one too high, so we must correct it and undo one subtraction of
        // the (shifted) divisor.
        if qhat != 0 {
            ProcessorImpl::add_work_estimate_raw(processor, n);
            if subtract_product(uj, b, n, qhat) {
                add_back(uj, b, n);
                qhat = qhat.wrapping_sub(1);
            }
        }

        if j < q_len {
            set(at(Q.base.digits), j, qhat);
        }
        if j == 0 {
            break;
        }
        j = j.wrapping_sub(1);
    }
    let r_len = R.base.len as usize;
    if r_len != 0 {
        shift_right(at(R.base.digits), u, n, shift);
        for i in n..r_len {
            set(at(R.base.digits), i, 0);
        }
    }
    // If Q has extra storage, clear it.
    for i in m.wrapping_add(1)..q_len {
        set(at(Q.base.digits), i, 0);
    }
}

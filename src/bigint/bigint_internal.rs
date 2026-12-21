// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/bigint-internal.cc, src/bigint/bigint-internal.h

use crate::imports::{abort, cerr};
use crate::lib::memory::UniquePtrArrayArray;
use crate::lib::ostream::print_str;
use crate::src::bigint::bigint::{
    BARRETT_THRESHOLD, BURNIKEL_THRESHOLD, DIGIT_BITS, Digits, FFT_THRESHOLD, KARATSUBA_THRESHOLD, Platform,
    PlatformDeleter, Processor, RWDigits, Status, TOOM_THRESHOLD, add, check, divide_result_length,
    multiply_schoolbook, multiply_single,
};
use crate::src::copies::lib::utility::swap_mut_digits;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessorImpl {
    pub base: Processor,
}

rt::derives!(ProcessorImpl, base: Processor);

impl ProcessorImpl {
    #[inline]
    pub unsafe fn should_terminate(&self) -> bool { matches!(self.status, Status::Interrupted) }

    /// Each unit is supposed to represent approximately one CPU {mul} instruction.
    /// Doesn't need to be accurate; we just want to make sure to check for
    /// interrupt requests every now and then (roughly every 10-100 ms; often
    /// enough not to appear stuck, rarely enough not to cause noticeable
    /// overhead).
    pub const WORK_ESTIMATE_THRESHOLD: usize = 5000000;

    #[inline]
    pub unsafe fn add_work_estimate(&self, estimate: usize) {
        self.m().work_estimate = self.work_estimate.wrapping_add(estimate);
        if self.work_estimate >= Self::WORK_ESTIMATE_THRESHOLD {
            self.m().work_estimate = 0;
            if self.platform.interrupt_requested() {
                self.m().status = Status::Interrupted;
            }
        }
    }

    pub unsafe fn add_work_estimate_raw(p0: *mut Self, p1: usize) { (*p0).add_work_estimate(p1) }
}

/// Prevent computations of scratch space and number of bits from overflowing.
pub const MAX_NUM_DIGITS: u32 = u32::MAX / DIGIT_BITS as u32;

/// RAII memory for a Digits array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage {
    pub ptr: UniquePtrArrayArray<PlatformDeleter, usize>,
}

impl Storage {
    #[inline]
    pub unsafe fn destroy(&self) { self.ptr.destroy_2(); }

    #[inline]
    pub unsafe fn new(count: u32, platform: Ptr<Platform>) -> Self {
        Self { ptr: UniquePtrArrayArray::with_ptr(platform.allocate(count as usize), PlatformDeleter::new(platform)) }
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<usize> { self.ptr.get() }
}

impl rt::Destroy for Storage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Storage) { Storage::destroy(&*this) }
}

/// A writable Digits array with attached storage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScratchDigits {
    pub base: RWDigits,
    pub storage: Storage,
}

rt::derives!(ScratchDigits, base: RWDigits);

impl ScratchDigits {
    #[inline]
    pub unsafe fn destroy(&self) { self.storage.destroy(); }

    #[inline]
    pub unsafe fn new(len: u32, platform: Ptr<Platform>) -> Self {
        let mut this = Self { base: RWDigits::new(Ptr::null(), len), storage: Storage::new(len, platform) };
        this.digits = this.storage.get();
        this
    }

    pub unsafe fn new_raw(p0: u32, p1: *mut Platform) -> Self { Self::new(p0, Ptr::new(p1)) }
}

impl rt::Destroy for ScratchDigits {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScratchDigits) { ScratchDigits::destroy(&*this) }
}

impl ProcessorImpl {
    pub unsafe fn get_and_clear_status(&self) -> Status {
        let result = self.status;
        self.m().status = Status::Ok;
        result
    }
}

impl Processor {
    /// When not using std::unique_ptr, call this to delete the instance.
    pub unsafe fn dispose(&self) {
        if !self.p().is_null() {
            self.destroy();
            rt::operator_delete(self.p().cast::<rt::c_void>());
        }
    }
}

impl ProcessorImpl {
    pub unsafe fn multiply(&self, mut z: RWDigits, mut x: Digits, mut y: Digits) {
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
        self.multiply_large(z.p(), x.p(), y.p());
    }

    pub unsafe fn multiply_large(&self, z: Ptr<RWDigits>, x: Ptr<Digits>, y: Ptr<Digits>) {
        check!(
            x.len() <= MAX_NUM_DIGITS,
            c"../../src/bigint/bigint-internal.cc",
            51,
            c"Assertion failed: X.len() <= kMaxNumDigits\n"
        );
        if y.len() < TOOM_THRESHOLD {
            self.multiply_karatsuba(*z, *x, *y);
            return;
        }
        if y.len() < FFT_THRESHOLD {
            self.multiply_toom_cook(*z, *x, *y);
            return;
        }
        self.multiply_fft(*z, *x, *y);
    }
}

impl Processor {
    /// Z := X * Y
    pub unsafe fn multiply_large(&self, z: Ptr<RWDigits>, x: Ptr<Digits>, y: Ptr<Digits>) -> Status {
        let impl_ = self.p().cast::<ProcessorImpl>();
        impl_.multiply_large(z, x, y);
        impl_.get_and_clear_status()
    }

    /// Q := A / B
    pub unsafe fn divide_large(&self, q: Ptr<RWDigits>, a: Ptr<Digits>, b: Ptr<Digits>) -> Status {
        let impl_ = self.p().cast::<ProcessorImpl>();
        let mut r0 = RWDigits::new(Ptr::null(), 0);
        if b.len() < BURNIKEL_THRESHOLD {
            ProcessorImpl::divide_schoolbook(impl_.raw(), q.raw(), r0.p().raw(), a.raw(), b.raw());
            return impl_.get_and_clear_status();
        }
        check!(
            a.len() <= MAX_NUM_DIGITS,
            c"../../src/bigint/bigint-internal.cc",
            77,
            c"Assertion failed: A.len() <= kMaxNumDigits\n"
        );
        if b.len() < BARRETT_THRESHOLD || a.len() == b.len() {
            impl_.divide_burnikel_ziegler(*q, r0, *a, *b);
        } else {
            rt::scoped!(ScratchDigits, r = ScratchDigits::new(b.len(), self.platform()));
            impl_.divide_barrett(*q, r.base, *a, *b);
        }
        impl_.get_and_clear_status()
    }

    /// R := A % B
    pub unsafe fn modulo_large(&self, r: Ptr<RWDigits>, a: Ptr<Digits>, b: Ptr<Digits>) -> Status {
        let impl_ = self.p().cast::<ProcessorImpl>();
        if b.len() < BURNIKEL_THRESHOLD {
            let mut q = RWDigits::new(Ptr::null(), 0);
            ProcessorImpl::divide_schoolbook(impl_.raw(), q.p().raw(), r.raw(), a.raw(), b.raw());
            return impl_.get_and_clear_status();
        }
        check!(
            a.len() < MAX_NUM_DIGITS,
            c"../../src/bigint/bigint-internal.cc",
            101,
            c"Assertion failed: A.len() < kMaxNumDigits\n"
        );
        let q_len = divide_result_length(*a, *b);
        rt::scoped!(ScratchDigits, q = ScratchDigits::new(q_len, self.platform()));
        if b.len() < BARRETT_THRESHOLD || a.len() == b.len() {
            impl_.divide_burnikel_ziegler(q.base, *r, *a, *b);
        } else {
            impl_.divide_barrett(q.base, *r, *a, *b);
        }
        impl_.get_and_clear_status()
    }

    pub unsafe fn allocate_cached_inverse_for(&self, divisor: Ptr<Digits>) -> Ptr<RWDigits> {
        let divisor_len = divisor.len();
        let inverse_len = divisor_len.wrapping_add(1);
        let len = divisor_len.wrapping_add(inverse_len);
        if len > self.cached_inverse_allocated_length {
            self.cached_inverse_storage.reset_with_ptr(self.platform.allocate(len as usize));
            self.m().cached_inverse_allocated_length = len;
        }
        self.m().cached_divisor = RWDigits::new(self.cached_inverse_storage.get(), divisor_len);
        for i in 0..divisor_len {
            Ptr::to(&mut self.cached_divisor.index(i)).assign(divisor.index(i));
        }
        self.m().cached_inverse =
            RWDigits::new(self.cached_inverse_storage.get().offset(divisor_len as isize), inverse_len);
        self.cached_inverse.p()
    }
}

impl ProcessorImpl {
    pub unsafe fn cached_mod_make_inverse(&self, b: Ptr<Digits>) {
        let n = b.len();
        let inv = self.allocate_cached_inverse_for(b);
        // Use the cached copy of B now, just to prevent any confusion arising
        // from concurrent mutation.
        let cached_b = self.get_cached_divisor();
        if !(cached_b.msd() != 0) {
            // {B} must have been canonicalized.
            print_str(
                print_str(print_str(cerr.p(), c"../../src/bigint/bigint-internal.cc".p()), c":".p()).shl_i32(137),
                c": ".p(),
            );
            print_str(cerr.p(), c"Assertion failed: cached_B.msd() != 0\n".p());
            abort();
        }
        self.set_cached_mod_fold_factor(0);
        // {cached_mod} relies on the "small scratch" having been allocated, so make
        // sure that has happened regardless of {divide_schoolbook}'s internal
        // decisions, and of which of the two paths below we take.
        self.get_small_scratch();
        // We can't use {get_small_scratch()} for the working space below, because
        // {divide_schoolbook} already does that (usually). It's fine because we don't
        // expect to call this function very often. One allocation serves both the
        // fold check below and the inverse computation afterwards, which needs
        // {n * 2} digits.
        rt::scoped!(
            ScratchDigits,
            scratch = ScratchDigits::new(n.wrapping_add(1).wrapping_add(2).wrapping_add(n), self.platform())
        );
        // T := 1 << (n * DIGIT_BITS), i.e. the smallest power of the digit base
        // above the divisor. If T == q * B + C has a small q and a single-digit C,
        // then C is the factor {cached_mod_fold} folds the dividend's high half by.
        let mut t = RWDigits::with_src(scratch.base, 0, n.wrapping_add(1));
        t.clear();
        Ptr::to(&mut t.index(n)).assign(1);
        let mut q = RWDigits::with_src(scratch.base, n.wrapping_add(1), 2);
        let mut r = RWDigits::with_src(scratch.base, n.wrapping_add(3), n);
        Self::divide_schoolbook(self.p().raw(), q.p().raw(), r.p().raw(), t.base.p().raw(), cached_b.raw());
        q.normalize();
        r.normalize();
        // Cap the quotient so the corrective while loop in {cached_mod_fold} doesn't
        // have to subtract the divisor too many times.
        let max_fold_quotient: usize = 4;
        if q.len() == 1 && Ptr::to(&mut q.index(0)).to_usize() <= max_fold_quotient && r.len() == 1 {
            self.set_cached_mod_fold_factor(Ptr::to(&mut r.index(0)).to_usize());
            return;
        }
        let mut a = RWDigits::with_src(scratch.base, 0, n.wrapping_mul(2));
        // The idea is to set A = 1 << 2*n, and then compute Inv = A / B. However,
        // having that lone "1" bit in A's top digit is inefficient and far-reaching:
        // it requires us to make Inv bigger too. So we use a trick: first we
        // set A = (1 << 2*n) - (B << n), which eliminates the top digit. Then
        // after the division we undo the subtraction by adding back 1 << n.
        // We also approximate the subtraction by using bit negation instead, which
        // avoids the need for propagating borrows and is almost the same in two's
        // complement: -x == ~x + 1. We model the +1 by setting the lower part of
        // A to all 1-bits (effectively: -x ≈ ~x + 0.99999...).
        let mut i: u32 = 0;
        while i < n {
            Ptr::to(&mut a.index(i)).assign(!0);
            i += 1;
        }
        while i < a.len() {
            Ptr::to(&mut a.index(i)).assign(!cached_b.index(i.wrapping_sub(n)));
            i += 1;
        }
        let mut r = RWDigits::new(Ptr::null(), 0);
        Self::divide_schoolbook(self.p().raw(), inv.raw(), r.p().raw(), a.base.p().raw(), cached_b.raw());
        add((*inv).add(n), 1);
        // If we add 1 here, we increase our chances of getting lucky in the
        // corrective loop in {CachedDiv}. But don't do it when there's a risk
        // of overflowing {inv}.
        if Ptr::to(&mut inv.index(0)).to_usize() != !0 || inv.msd() != !0 {
            add(*inv, 1);
        }
    }
}

impl Processor {
    pub unsafe fn cached_mod_make_inverse(&self, b: Ptr<Digits>) -> Status {
        let impl_ = self.p().cast::<ProcessorImpl>();
        impl_.cached_mod_make_inverse(b);
        impl_.get_and_clear_status()
    }
}

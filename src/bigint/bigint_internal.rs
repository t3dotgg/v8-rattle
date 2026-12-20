// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/bigint-internal.cc, src/bigint/bigint-internal.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::{abort, cerr};
use crate::lib::memory::UniquePtrArray;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::utility::swap_ref_3;
use crate::src::bigint::bigint::{
    BARRETT_THRESHOLD, BURNIKEL_THRESHOLD, DIGIT_BITS, Digits, FFT_THRESHOLD, KARATSUBA_THRESHOLD, Platform,
    PlatformDeleter, PlatformVtable, Processor, RWDigits, Status, TOOM_THRESHOLD, WritableDigitReference, add,
    divide_result_length, multiply_schoolbook, multiply_single,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessorImpl {
    pub base: Processor,
}

impl ProcessorImpl {
    #[inline]
    pub unsafe fn should_terminate(this: *mut Self) -> bool { matches!((*this).base.status, Status::Interrupted) }

    /// Each unit is supposed to represent approximately one CPU {mul} instruction.
    /// Doesn't need to be accurate; we just want to make sure to check for
    /// interrupt requests every now and then (roughly every 10-100 ms; often
    /// enough not to appear stuck, rarely enough not to cause noticeable
    /// overhead).
    pub const WORK_ESTIMATE_THRESHOLD: usize = 5000000;

    #[inline]
    pub unsafe fn add_work_estimate(this: *mut Self, estimate: usize) {
        (*this).base.work_estimate = (*this).base.work_estimate.wrapping_add(estimate);
        if (*this).base.work_estimate >= Self::WORK_ESTIMATE_THRESHOLD {
            (*this).base.work_estimate = 0;
            let object = (*this).base.platform.arrow();
            if ((**(object as *const *const PlatformVtable)).interrupt_requested)(object) {
                (*this).base.status = Status::Interrupted;
            }
        }
    }
}

/// Prevent computations of scratch space and number of bits from overflowing.
pub const MAX_NUM_DIGITS: u32 = u32::MAX / DIGIT_BITS as u32;

/// RAII memory for a Digits array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage {
    pub ptr: UniquePtrArray<PlatformDeleter, usize>,
}

impl Storage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrArray::<PlatformDeleter, usize>::destroy_2(&raw mut (*this).ptr);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Storage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Storage::destroy(this) }
}

impl Storage {
    #[inline]
    pub unsafe fn new(count: u32, platform: *mut Platform) -> Self {
        Self {
            ptr: UniquePtrArray::<PlatformDeleter, usize>::with_ptr(
                ((**(platform as *const *const PlatformVtable)).allocate)(platform, count as usize),
                PlatformDeleter::new(platform),
            ),
        }
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut usize { (*this).ptr.get() }
}

impl rt::Destroy for Storage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Storage) { Storage::destroy(this) }
}

/// A writable Digits array with attached storage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScratchDigits {
    pub base: RWDigits,
    pub storage: Storage,
}

impl ScratchDigits {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Storage::destroy(&raw mut (*this).storage); }

    #[inline]
    pub unsafe fn new(len: u32, platform: *mut Platform) -> Self {
        let mut this =
            Self { base: RWDigits::new(std::ptr::null_mut::<usize>(), len), storage: Storage::new(len, platform) };
        this.base.base.digits = Storage::get(&raw mut this.storage);
        this
    }
}

impl rt::Destroy for ScratchDigits {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScratchDigits) { ScratchDigits::destroy(this) }
}

impl ProcessorImpl {
    pub unsafe fn get_and_clear_status(this: *mut Self) -> Status {
        let result = (*this).base.status;
        (*this).base.status = Status::Ok;
        result
    }
}

impl Processor {
    /// When not using std::unique_ptr, call this to delete the instance.
    pub unsafe fn destroy_2(this: *mut Self) {
        if !this.is_null() {
            Self::destroy(this);
            rt::operator_delete(this as *mut rt::c_void);
        }
    }
}

impl ProcessorImpl {
    pub unsafe fn multiply(this: *mut Self, mut z: RWDigits, mut x: Digits, mut y: Digits) {
        Digits::normalize(&raw mut x);
        Digits::normalize(&raw mut y);
        if Digits::len(&raw mut x) == 0 || Digits::len(&raw mut y) == 0 {
            RWDigits::clear(&raw mut z);
            return;
        }
        if Digits::len(&raw mut x) < Digits::len(&raw mut y) {
            swap_ref_3::<Digits>(&raw mut x, &raw mut y);
        }
        if Digits::len(&raw mut y) == 1 {
            multiply_single(z, x, Digits::index(&raw mut y, 0));
            Self::add_work_estimate(this, Digits::len(&raw mut x) as usize);
            return;
        }
        if Digits::len(&raw mut y) < KARATSUBA_THRESHOLD {
            multiply_schoolbook(z, x, y);
            Self::add_work_estimate(this, Digits::len(&raw mut x).wrapping_mul(Digits::len(&raw mut y)) as usize);
            return;
        }
        Self::multiply_large(this, &raw mut z, &raw mut x, &raw mut y);
    }

    pub unsafe fn multiply_large(this: *mut Self, z: *mut RWDigits, x: *mut Digits, y: *mut Digits) {
        if !(Digits::len(x) <= MAX_NUM_DIGITS) {
            print_str(
                basic_ostream::shl_i32(
                    print_str(print_str(cerr.p(), c"../../src/bigint/bigint-internal.cc".as_ptr()), c":".as_ptr()),
                    51,
                ),
                c": ".as_ptr(),
            );
            print_str(cerr.p(), c"Assertion failed: X.len() <= kMaxNumDigits\n".as_ptr());
            abort();
        }
        if Digits::len(y) < TOOM_THRESHOLD {
            Self::multiply_karatsuba(this, *z, *x, *y);
            return;
        }
        if Digits::len(y) < FFT_THRESHOLD {
            Self::multiply_toom_cook(this, *z, *x, *y);
            return;
        }
        Self::multiply_fft(this, *z, *x, *y);
    }
}

impl Processor {
    /// Z := X * Y
    pub unsafe fn multiply_large(this: *mut Self, z: *mut RWDigits, x: *mut Digits, y: *mut Digits) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        ProcessorImpl::multiply_large(impl_, z, x, y);
        ProcessorImpl::get_and_clear_status(impl_)
    }

    /// Q := A / B
    pub unsafe fn divide_large(this: *mut Self, q: *mut RWDigits, a: *mut Digits, b: *mut Digits) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        let mut r0 = RWDigits::new(std::ptr::null_mut::<usize>(), 0);
        if Digits::len(b) < BURNIKEL_THRESHOLD {
            ProcessorImpl::divide_schoolbook(impl_, q, &raw mut r0, a, b);
            return ProcessorImpl::get_and_clear_status(impl_);
        }
        if !(Digits::len(a) <= MAX_NUM_DIGITS) {
            print_str(
                basic_ostream::shl_i32(
                    print_str(print_str(cerr.p(), c"../../src/bigint/bigint-internal.cc".as_ptr()), c":".as_ptr()),
                    77,
                ),
                c": ".as_ptr(),
            );
            print_str(cerr.p(), c"Assertion failed: A.len() <= kMaxNumDigits\n".as_ptr());
            abort();
        }
        if Digits::len(b) < BARRETT_THRESHOLD || Digits::len(a) == Digits::len(b) {
            ProcessorImpl::divide_burnikel_ziegler(impl_, *q, r0, *a, *b);
        } else {
            rt::scoped!(ScratchDigits, r = ScratchDigits::new(Digits::len(b), Self::platform(this)));
            ProcessorImpl::divide_barrett(impl_, *q, r.base, *a, *b);
        }
        ProcessorImpl::get_and_clear_status(impl_)
    }

    /// R := A % B
    pub unsafe fn modulo_large(this: *mut Self, r: *mut RWDigits, a: *mut Digits, b: *mut Digits) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        if Digits::len(b) < BURNIKEL_THRESHOLD {
            let mut q = RWDigits::new(std::ptr::null_mut::<usize>(), 0);
            ProcessorImpl::divide_schoolbook(impl_, &raw mut q, r, a, b);
            return ProcessorImpl::get_and_clear_status(impl_);
        }
        if !(Digits::len(a) < MAX_NUM_DIGITS) {
            print_str(
                basic_ostream::shl_i32(
                    print_str(print_str(cerr.p(), c"../../src/bigint/bigint-internal.cc".as_ptr()), c":".as_ptr()),
                    101,
                ),
                c": ".as_ptr(),
            );
            print_str(cerr.p(), c"Assertion failed: A.len() < kMaxNumDigits\n".as_ptr());
            abort();
        }
        let q_len = divide_result_length(*a, *b);
        rt::scoped!(ScratchDigits, q = ScratchDigits::new(q_len, Self::platform(this)));
        if Digits::len(b) < BARRETT_THRESHOLD || Digits::len(a) == Digits::len(b) {
            ProcessorImpl::divide_burnikel_ziegler(impl_, q.base, *r, *a, *b);
        } else {
            ProcessorImpl::divide_barrett(impl_, q.base, *r, *a, *b);
        }
        ProcessorImpl::get_and_clear_status(impl_)
    }

    pub unsafe fn allocate_cached_inverse_for(this: *mut Self, divisor: *mut Digits) -> *mut RWDigits {
        let divisor_len = Digits::len(divisor);
        let inverse_len = divisor_len.wrapping_add(1);
        let len = divisor_len.wrapping_add(inverse_len);
        if len > (*this).cached_inverse_allocated_length {
            let object = (*this).platform.arrow();
            UniquePtrArray::<PlatformDeleter, usize>::reset_with_ptr_usize(
                &raw mut (*this).cached_inverse_storage,
                ((**(object as *const *const PlatformVtable)).allocate)(object, len as usize),
            );
            (*this).cached_inverse_allocated_length = len;
        }
        (*this).cached_divisor = RWDigits::new((*this).cached_inverse_storage.get(), divisor_len);
        for i in 0..divisor_len {
            WritableDigitReference::assign(
                &mut RWDigits::index(&raw mut (*this).cached_divisor, i),
                Digits::index(divisor, i),
            );
        }
        (*this).cached_inverse =
            RWDigits::new((*this).cached_inverse_storage.get().offset(divisor_len as isize), inverse_len);
        &raw mut (*this).cached_inverse
    }
}

impl ProcessorImpl {
    pub unsafe fn cached_mod_make_inverse(this: *mut Self, b: *mut Digits) {
        let n = Digits::len(b);
        let inv = Processor::allocate_cached_inverse_for(this as *mut Processor, b);
        // Use the cached copy of B now, just to prevent any confusion arising
        // from concurrent mutation.
        let cached_b = Processor::get_cached_divisor(this as *mut Processor);
        if !(Digits::msd(cached_b) != 0) {
            // {B} must have been canonicalized.
            print_str(
                basic_ostream::shl_i32(
                    print_str(print_str(cerr.p(), c"../../src/bigint/bigint-internal.cc".as_ptr()), c":".as_ptr()),
                    137,
                ),
                c": ".as_ptr(),
            );
            print_str(cerr.p(), c"Assertion failed: cached_B.msd() != 0\n".as_ptr());
            abort();
        }
        Processor::set_cached_mod_fold_factor(this as *mut Processor, 0);
        // {cached_mod} relies on the "small scratch" having been allocated, so make
        // sure that has happened regardless of {divide_schoolbook}'s internal
        // decisions, and of which of the two paths below we take.
        Processor::get_small_scratch(this as *mut Processor);
        // We can't use {get_small_scratch()} for the working space below, because
        // {divide_schoolbook} already does that (usually). It's fine because we don't
        // expect to call this function very often. One allocation serves both the
        // fold check below and the inverse computation afterwards, which needs
        // {n * 2} digits.
        rt::scoped!(
            ScratchDigits,
            scratch = ScratchDigits::new(
                n.wrapping_add(1).wrapping_add(2).wrapping_add(n),
                Processor::platform(this as *mut Processor)
            )
        );
        // T := 1 << (n * DIGIT_BITS), i.e. the smallest power of the digit base
        // above the divisor. If T == q * B + C has a small q and a single-digit C,
        // then C is the factor {cached_mod_fold} folds the dividend's high half by.
        let mut t = RWDigits::with_src(scratch.base, 0, n.wrapping_add(1));
        RWDigits::clear(&raw mut t);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut t, n), 1);
        let mut q = RWDigits::with_src(scratch.base, n.wrapping_add(1), 2);
        let mut r = RWDigits::with_src(scratch.base, n.wrapping_add(3), n);
        Self::divide_schoolbook(this, &raw mut q, &raw mut r, &raw mut t.base, cached_b);
        Digits::normalize(&raw mut q.base);
        Digits::normalize(&raw mut r.base);
        // Cap the quotient so the corrective while loop in {cached_mod_fold} doesn't
        // have to subtract the divisor too many times.
        let max_fold_quotient: usize = 4;
        if Digits::len(&raw mut q.base) == 1
            && WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut q, 0)) <= max_fold_quotient
            && Digits::len(&raw mut r.base) == 1
        {
            Processor::set_cached_mod_fold_factor(
                this as *mut Processor,
                WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut r, 0)),
            );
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
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut a, i), !0);
            i += 1;
        }
        while i < Digits::len(&raw mut a.base) {
            WritableDigitReference::assign(
                &mut RWDigits::index(&raw mut a, i),
                !Digits::index(cached_b, i.wrapping_sub(n)),
            );
            i += 1;
        }
        let mut r = RWDigits::new(std::ptr::null_mut::<usize>(), 0);
        Self::divide_schoolbook(this, inv, &raw mut r, &raw mut a.base, cached_b);
        add(RWDigits::add(inv, n), 1);
        // If we add 1 here, we increase our chances of getting lucky in the
        // corrective loop in {CachedDiv}. But don't do it when there's a risk
        // of overflowing {inv}.
        if WritableDigitReference::to_usize(&mut RWDigits::index(inv, 0)) != !0 || Digits::msd(inv as *mut Digits) != !0
        {
            add(*inv, 1);
        }
    }
}

impl Processor {
    pub unsafe fn cached_mod_make_inverse(this: *mut Self, b: *mut Digits) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        ProcessorImpl::cached_mod_make_inverse(impl_, b);
        ProcessorImpl::get_and_clear_status(impl_)
    }
}

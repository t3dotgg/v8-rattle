// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/bigint-internal.cc, src/bigint/bigint-internal.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::{abort, cerr};
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_5c72d;
use crate::src::bigint::bigint::{
    Add, Digits, DivideResultLength, MultiplySchoolbook, MultiplySingle, Platform, Platform_Deleter, Platform_vtable,
    Processor, RWDigits, RWDigits_WritableDigitReference, Status, kBarrettThreshold, kBurnikelThreshold, kDigitBits,
    kFftThreshold, kKaratsubaThreshold, kToomThreshold, status,
};
use crate::src::copies::lib::__utility::swap::swap_Digits;

impl ProcessorImpl {
    pub unsafe fn get_and_clear_status(this: *mut Self) -> Status {
        let result = (*this).base.status_;
        (*this).base.status_ = status::kOk;
        result
    }
}

impl Processor {
    /// When not using std::unique_ptr, call this to delete the instance.
    pub unsafe fn Destroy(this: *mut Self) {
        if !this.is_null() {
            Self::dtor(this);
            rt::operator_delete(this as *mut rt::c_void);
        }
    }
}

impl ProcessorImpl {
    pub unsafe fn Multiply(this: *mut Self, mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
        Digits::Normalize(&raw mut X);
        Digits::Normalize(&raw mut Y);
        if Digits::len(&raw mut X) == 0 || Digits::len(&raw mut Y) == 0 {
            RWDigits::Clear(&raw mut Z);
            return;
        }
        if Digits::len(&raw mut X) < Digits::len(&raw mut Y) {
            swap_Digits(&raw mut X, &raw mut Y);
        }
        if Digits::len(&raw mut Y) == 1 {
            MultiplySingle(Z, X, Digits::op_index(&raw mut Y, 0));
            Self::AddWorkEstimate(this, Digits::len(&raw mut X) as usize);
            return;
        }
        if Digits::len(&raw mut Y) < kKaratsubaThreshold {
            MultiplySchoolbook(Z, X, Y);
            Self::AddWorkEstimate(this, Digits::len(&raw mut X).wrapping_mul(Digits::len(&raw mut Y)) as usize);
            return;
        }
        Self::MultiplyLarge(this, &raw mut Z, &raw mut X, &raw mut Y);
    }

    pub unsafe fn MultiplyLarge(this: *mut Self, Z: *mut RWDigits, X: *mut Digits, Y: *mut Digits) {
        if Digits::len(X) > kMaxNumDigits {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"../../src/bigint/bigint-internal.cc".as_ptr()),
                        c":".as_ptr(),
                    ),
                    51,
                ),
                c": ".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Assertion failed: X.len() <= kMaxNumDigits\n".as_ptr());
            abort();
        }
        if Digits::len(Y) < kToomThreshold {
            Self::MultiplyKaratsuba(this, *Z, *X, *Y);
            return;
        }
        if Digits::len(Y) < kFftThreshold {
            Self::MultiplyToomCook(this, *Z, *X, *Y);
            return;
        }
        Self::MultiplyFFT(this, *Z, *X, *Y);
    }
}

impl Processor {
    /// Z := X * Y
    pub unsafe fn MultiplyLarge(this: *mut Self, Z: *mut RWDigits, X: *mut Digits, Y: *mut Digits) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        ProcessorImpl::MultiplyLarge(impl_, Z, X, Y);
        ProcessorImpl::get_and_clear_status(impl_)
    }

    /// Q := A / B
    pub unsafe fn DivideLarge(this: *mut Self, Q: *mut RWDigits, A: *mut Digits, B: *mut Digits) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        let mut R0 = RWDigits::new(std::ptr::null_mut::<usize>(), 0);
        if Digits::len(B) < kBurnikelThreshold {
            ProcessorImpl::DivideSchoolbook(impl_, Q, &raw mut R0, A, B);
            return ProcessorImpl::get_and_clear_status(impl_);
        }
        if Digits::len(A) > kMaxNumDigits {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"../../src/bigint/bigint-internal.cc".as_ptr()),
                        c":".as_ptr(),
                    ),
                    77,
                ),
                c": ".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Assertion failed: A.len() <= kMaxNumDigits\n".as_ptr());
            abort();
        }
        if Digits::len(B) < kBarrettThreshold || Digits::len(A) == Digits::len(B) {
            ProcessorImpl::DivideBurnikelZiegler(impl_, *Q, R0, *A, *B);
        } else {
            let mut R = ScratchDigits::new(Digits::len(B), Self::platform(this));
            let _R = rt::guard(&raw mut R);
            ProcessorImpl::DivideBarrett(impl_, *Q, R.base, *A, *B);
        }
        ProcessorImpl::get_and_clear_status(impl_)
    }

    /// R := A % B
    pub unsafe fn ModuloLarge(this: *mut Self, R: *mut RWDigits, A: *mut Digits, B: *mut Digits) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        if Digits::len(B) < kBurnikelThreshold {
            let mut Q = RWDigits::new(std::ptr::null_mut::<usize>(), 0);
            ProcessorImpl::DivideSchoolbook(impl_, &raw mut Q, R, A, B);
            return ProcessorImpl::get_and_clear_status(impl_);
        }
        if Digits::len(A) >= kMaxNumDigits {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"../../src/bigint/bigint-internal.cc".as_ptr()),
                        c":".as_ptr(),
                    ),
                    101,
                ),
                c": ".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Assertion failed: A.len() < kMaxNumDigits\n".as_ptr());
            abort();
        }
        let q_len = DivideResultLength(*A, *B);
        let mut Q = ScratchDigits::new(q_len, Self::platform(this));
        let _Q = rt::guard(&raw mut Q);
        if Digits::len(B) < kBarrettThreshold || Digits::len(A) == Digits::len(B) {
            ProcessorImpl::DivideBurnikelZiegler(impl_, Q.base, *R, *A, *B);
        } else {
            ProcessorImpl::DivideBarrett(impl_, Q.base, *R, *A, *B);
        }
        ProcessorImpl::get_and_clear_status(impl_)
    }

    pub unsafe fn AllocateCachedInverseFor(this: *mut Self, divisor: *mut Digits) -> *mut RWDigits {
        let divisor_len = Digits::len(divisor);
        let inverse_len = divisor_len.wrapping_add(1);
        let len = divisor_len.wrapping_add(inverse_len);
        if len > (*this).cached_inverse_allocated_length_ {
            let this_1 = (*this).platform_.op_arrow();
            __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::reset_usize_ptr_0(
                &raw mut (*this).cached_inverse_storage_,
                ((**(this_1 as *const *const Platform_vtable)).Allocate)(this_1, len as usize),
            );
            (*this).cached_inverse_allocated_length_ = len;
        }
        (*this).cached_divisor_ = RWDigits::new((*this).cached_inverse_storage_.__Cr_get_const_d80cf(), divisor_len);
        for i in 0..divisor_len {
            RWDigits_WritableDigitReference::op_assign(
                &mut RWDigits::op_index(&raw mut (*this).cached_divisor_, i),
                Digits::op_index(divisor, i),
            );
        }
        (*this).cached_inverse_ = RWDigits::new(
            (*this).cached_inverse_storage_.__Cr_get_const_d80cf().offset(divisor_len as isize),
            inverse_len,
        );
        &raw mut (*this).cached_inverse_
    }
}

impl ProcessorImpl {
    pub unsafe fn CachedMod_MakeInverse(this: *mut Self, B: *mut Digits) {
        let n = Digits::len(B);
        let Inv = Processor::AllocateCachedInverseFor(this as *mut Processor, B);
        // Use the cached copy of B now, just to prevent any confusion arising
        // from concurrent mutation.
        let cached_B = Processor::GetCachedDivisor(this as *mut Processor);
        if Digits::msd(cached_B) == 0 {
            // {B} must have been canonicalized.
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"../../src/bigint/bigint-internal.cc".as_ptr()),
                        c":".as_ptr(),
                    ),
                    137,
                ),
                c": ".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Assertion failed: cached_B.msd() != 0\n".as_ptr());
            abort();
        }
        Processor::set_cached_mod_fold_factor(this as *mut Processor, 0);
        // {CachedMod} relies on the "small scratch" having been allocated, so make
        // sure that has happened regardless of {DivideSchoolbook}'s internal
        // decisions, and of which of the two paths below we take.
        Processor::GetSmallScratch(this as *mut Processor);
        // We can't use {GetSmallScratch()} for the working space below, because
        // {DivideSchoolbook} already does that (usually). It's fine because we don't
        // expect to call this function very often. One allocation serves both the
        // fold check below and the inverse computation afterwards, which needs
        // {n * 2} digits.
        let mut scratch = ScratchDigits::new(
            n.wrapping_add(1).wrapping_add(2).wrapping_add(n),
            Processor::platform(this as *mut Processor),
        );
        let _scratch = rt::guard(&raw mut scratch);
        // T := 1 << (n * kDigitBits), i.e. the smallest power of the digit base
        // above the divisor. If T == q * B + C has a small q and a single-digit C,
        // then C is the factor {CachedModFold} folds the dividend's high half by.
        let mut T = RWDigits::new_RWDigits(scratch.base, 0, n.wrapping_add(1));
        RWDigits::Clear(&raw mut T);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut T, n), 1);
        let mut Q = RWDigits::new_RWDigits(scratch.base, n.wrapping_add(1), 2);
        let mut R = RWDigits::new_RWDigits(scratch.base, n.wrapping_add(3), n);
        Self::DivideSchoolbook(this, &raw mut Q, &raw mut R, &raw mut T.base, cached_B);
        Digits::Normalize(&raw mut Q.base);
        Digits::Normalize(&raw mut R.base);
        // Cap the quotient so the corrective while loop in {CachedModFold} doesn't
        // have to subtract the divisor too many times.
        let kMaxFoldQuotient: usize = 4;
        if Digits::len(&raw mut Q.base) == 1
            && RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut Q, 0)) <= kMaxFoldQuotient
            && Digits::len(&raw mut R.base) == 1
        {
            Processor::set_cached_mod_fold_factor(
                this as *mut Processor,
                RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut R, 0)),
            );
            return;
        }
        let mut A = RWDigits::new_RWDigits(scratch.base, 0, n.wrapping_mul(2));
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
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut A, i), !0);
            i = i.wrapping_add(1);
        }
        while i < Digits::len(&raw mut A.base) {
            RWDigits_WritableDigitReference::op_assign(
                &mut RWDigits::op_index(&raw mut A, i),
                !Digits::op_index(cached_B, i.wrapping_sub(n)),
            );
            i = i.wrapping_add(1);
        }
        let mut R = RWDigits::new(std::ptr::null_mut::<usize>(), 0);
        Self::DivideSchoolbook(this, Inv, &raw mut R, &raw mut A.base, cached_B);
        Add(RWDigits::op_add(Inv, n), 1);
        // If we add 1 here, we increase our chances of getting lucky in the
        // corrective loop in {CachedDiv}. But don't do it when there's a risk
        // of overflowing {inv}.
        if RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(Inv, 0)) != !0
            || Digits::msd(Inv as *mut Digits) != !0
        {
            Add(*Inv, 1);
        }
    }
}

impl Processor {
    pub unsafe fn CachedMod_MakeInverse(this: *mut Self, B: *mut Digits) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        ProcessorImpl::CachedMod_MakeInverse(impl_, B);
        ProcessorImpl::get_and_clear_status(impl_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessorImpl {
    pub base: Processor,
}

impl ProcessorImpl {
    #[inline]
    pub unsafe fn should_terminate(this: *mut Self) -> bool { (*this).base.status_ == status::kInterrupted }

    /// Each unit is supposed to represent approximately one CPU {mul} instruction.
    /// Doesn't need to be accurate; we just want to make sure to check for
    /// interrupt requests every now and then (roughly every 10-100 ms; often
    /// enough not to appear stuck, rarely enough not to cause noticeable
    /// overhead).
    pub const kWorkEstimateThreshold: usize = 5000000;

    #[inline]
    pub unsafe fn AddWorkEstimate(this: *mut Self, estimate: usize) {
        (*this).base.work_estimate_ = (*this).base.work_estimate_.wrapping_add(estimate);
        if (*this).base.work_estimate_ >= Self::kWorkEstimateThreshold {
            (*this).base.work_estimate_ = 0;
            let this_1 = (*this).base.platform_.op_arrow();
            if ((**(this_1 as *const *const Platform_vtable)).InterruptRequested)(this_1) {
                (*this).base.status_ = status::kInterrupted;
            }
        }
    }
}

/// Prevent computations of scratch space and number of bits from overflowing.
pub const kMaxNumDigits: u32 = u32::MAX / kDigitBits as u32;

/// RAII memory for a Digits array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage {
    pub ptr_: __Cr_unique_ptr_5c72d<Platform_Deleter, usize>,
}

impl rt::Destroy for Storage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Storage) { Storage::dtor(this) }
}

impl Storage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::__Cr_dtor_b0c75(&raw mut (*this).ptr_);
    }

    #[inline]
    pub unsafe fn new(count: u32, platform: *mut Platform) -> Self {
        Self {
            ptr_: __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::new_Deleter_ref(
                ((**(platform as *const *const Platform_vtable)).Allocate)(platform, count as usize),
                Platform_Deleter::new(platform),
            ),
        }
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut usize { (*this).ptr_.__Cr_get_const_d80cf() }
}

/// A writable Digits array with attached storage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScratchDigits {
    pub base: RWDigits,
    pub storage_: Storage,
}

impl rt::Destroy for ScratchDigits {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScratchDigits) { ScratchDigits::dtor(this) }
}

impl ScratchDigits {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Storage::dtor(&raw mut (*this).storage_); }

    #[inline]
    pub unsafe fn new(len: u32, platform: *mut Platform) -> Self {
        let mut this =
            Self { base: RWDigits::new(std::ptr::null_mut::<usize>(), len), storage_: Storage::new(len, platform) };
        this.base.base.digits_ = Storage::get(&raw mut this.storage_);
        this
    }
}

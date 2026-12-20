// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/div-helpers-inl.h

use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_5c72d;
use crate::src::bigint::bigint::{
    CountLeadingZeros_usize, Digits, Platform, Platform_Deleter, Platform_vtable, RWDigits,
    RWDigits_WritableDigitReference, kDigitBits, kNewtonInversionThreshold,
};
use crate::src::bigint::bigint_internal::kMaxNumDigits;

/// These constants are primarily needed for Barrett division in div-barrett.cc,
/// and they're also needed by fast to-string conversion in tostring.cc.
#[inline]
pub unsafe fn DivideBarrettScratchSpace(n: u32) -> u32 { n.wrapping_add(2) }

/// Local values S and W need "n plus a few" digits; U needs 2*n "plus a few".
/// In all tested cases the "few" were either 2 or 3, so give 5 to be safe.
/// S and W are not live at the same time.
pub const kInvertNewtonExtraSpace: u32 = 5;

#[inline]
pub unsafe fn InvertNewtonScratchSpace(n: u32) -> u32 {
    const { assert!(3 * kMaxNumDigits as usize + (2 * kInvertNewtonExtraSpace) as usize <= 4294967295) };
    3u32.wrapping_mul(n).wrapping_add(2 * kInvertNewtonExtraSpace)
}

#[inline]
pub unsafe fn InvertScratchSpace(n: u32) -> u32 {
    if n < kNewtonInversionThreshold { 2u32.wrapping_mul(n) } else { InvertNewtonScratchSpace(n) }
}

#[inline]
pub unsafe fn Copy_(mut Z: RWDigits, mut X: Digits) {
    if Z.base.op_eq(X) {
        return;
    }
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut X) {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut X, i),
        );
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

/// Z := X << shift
/// Z and X may alias for an in-place shift.
#[inline]
pub unsafe fn LeftShift(mut Z: RWDigits, mut X: Digits, shift: i32) {
    if shift == 0 {
        Copy_(Z, X);
        return;
    }
    let mut carry: usize = 0;
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut X) {
        let d = Digits::op_index(&raw mut X, i);
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            d.wrapping_shl(shift as u32) | carry,
        );
        carry = d.wrapping_shr(kDigitBits.wrapping_sub(shift) as u32);
        i = i.wrapping_add(1);
    }
    if i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), carry);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

/// Z := X >> shift
/// Z and X may alias for an in-place shift.
#[inline]
pub unsafe fn RightShift(mut Z: RWDigits, mut X: Digits, shift: i32) {
    Digits::Normalize(&raw mut X);
    if shift == 0 {
        Copy_(Z, X);
        return;
    }
    let mut i: u32 = 0;
    if Digits::len(&raw mut X) > 0 {
        let mut carry = Digits::op_index(&raw mut X, 0).wrapping_shr(shift as u32);
        let last = Digits::len(&raw mut X).wrapping_sub(1);
        while i < last {
            let d = Digits::op_index(&raw mut X, i.wrapping_add(1));
            RWDigits_WritableDigitReference::op_assign(
                &mut RWDigits::op_index(&raw mut Z, i),
                d.wrapping_shl(kDigitBits.wrapping_sub(shift) as u32) | carry,
            );
            carry = d.wrapping_shr(shift as u32);
            i = i.wrapping_add(1);
        }
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), carry);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

#[inline]
pub unsafe fn PutAt(mut Z: RWDigits, mut A: Digits, count: u32) {
    let len = Digits::len(&raw mut A).min(count);
    let mut i: u32 = 0;
    while i < len {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut A, i),
        );
        i = i.wrapping_add(1);
    }
    while i < count {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

/// Division algorithms typically need to left-shift their inputs into
/// "bit-normalized" form (i.e. top bit is set). The inputs are considered
/// read-only, and V8 relies on that by allowing concurrent reads from them,
/// so by default, {ShiftedDigits} allocate temporary storage for their
/// contents. In-place modification is opt-in for cases where callers can
/// guarantee that it is safe.
/// When callers allow in-place shifting and wish to undo it, they have to do
/// so manually using {Reset()}.
/// If {shift} is not given, it is auto-detected from {original}'s
/// leading zeros.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftedDigits {
    pub digits_: *mut usize,
    pub len_: u32,
    pub shift_: i32,
    pub inplace_: bool,
    pub storage_: __Cr_unique_ptr_5c72d<Platform_Deleter, usize>,
}

impl rt::Destroy for ShiftedDigits {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftedDigits) { ShiftedDigits::dtor(this) }
}

impl ShiftedDigits {
    #[inline]
    pub unsafe fn new(original: *mut Digits, platform: *mut Platform, mut shift: i32, mut allow_inplace: bool) -> Self {
        let mut this = Self {
            digits_: std::ptr::null_mut::<usize>(),
            len_: 0,
            shift_: 0,
            inplace_: false,
            storage_: rt::room!(__Cr_unique_ptr_5c72d<Platform_Deleter, usize>),
        };
        *(&raw mut this as *mut Digits) = Digits::bigint_new_usize_ptr_u32_1fe30((*original).digits_, (*original).len_);
        this.storage_ = __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::new_Deleter_0(
            std::ptr::null_mut::<rt::c_void>(),
            Platform_Deleter::new(platform),
        );
        let leading_zeros = CountLeadingZeros_usize(Digits::msd(original));
        if shift < 0 {
            shift = leading_zeros;
        } else if shift > leading_zeros {
            allow_inplace = false;
            this.len_ = this.len_.wrapping_add(1);
        }
        this.shift_ = shift;
        if shift == 0 {
            this.inplace_ = true;
            return this;
        }
        this.inplace_ = allow_inplace;
        if !this.inplace_ {
            __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::reset_usize_ptr_0(
                &raw mut this.storage_,
                ((**(platform as *const *const Platform_vtable)).Allocate)(platform, this.len_ as usize),
            );
            this.digits_ = this.storage_.__Cr_get_const_d80cf();
        }
        let rw_view = RWDigits::new(this.digits_, this.len_);
        LeftShift(rw_view, *original, this.shift_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::__Cr_dtor_b0c75(&raw mut (*this).storage_);
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).inplace_ && (*this).shift_ != 0 {
            let rw_view = RWDigits::new((*this).digits_, (*this).len_);
            RightShift(rw_view, rw_view.base, (*this).shift_);
        }
    }

    #[inline]
    pub unsafe fn shift(this: *mut Self) -> i32 { (*this).shift_ }
}

// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/div-helpers-inl.h

use crate::lib::memory::UniquePtrArray;
use crate::src::bigint::bigint::{
    DIGIT_BITS, Digits, NEWTON_INVERSION_THRESHOLD, Platform, PlatformDeleter, PlatformVtable, RWDigits,
    WritableDigitReference, count_leading_zeros,
};
use crate::src::bigint::bigint_internal::MAX_NUM_DIGITS;

/// These constants are primarily needed for Barrett division in div-barrett.cc,
/// and they're also needed by fast to-string conversion in tostring.cc.
#[inline]
pub unsafe fn divide_barrett_scratch_space(n: u32) -> u32 { n.wrapping_add(2) }

/// Local values S and W need "n plus a few" digits; U needs 2*n "plus a few".
/// In all tested cases the "few" were either 2 or 3, so give 5 to be safe.
/// S and W are not live at the same time.
pub const INVERT_NEWTON_EXTRA_SPACE: u32 = 5;

#[inline]
pub unsafe fn invert_newton_scratch_space(n: u32) -> u32 {
    const { assert!(3 * MAX_NUM_DIGITS as usize + (2 * INVERT_NEWTON_EXTRA_SPACE) as usize <= 4294967295) };
    3u32.wrapping_mul(n).wrapping_add(2 * INVERT_NEWTON_EXTRA_SPACE)
}

#[inline]
pub unsafe fn invert_scratch_space(n: u32) -> u32 {
    if n < NEWTON_INVERSION_THRESHOLD { 2 * n } else { invert_newton_scratch_space(n) }
}

#[inline]
pub unsafe fn copy(mut z: RWDigits, mut x: Digits) {
    if z.base.eq(x) {
        return;
    }
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut x) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), Digits::index(&raw mut x, i));
        i += 1;
    }
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
}

/// Z := X << shift
/// Z and X may alias for an in-place shift.
#[inline]
pub unsafe fn left_shift(mut z: RWDigits, mut x: Digits, shift: i32) {
    if shift == 0 {
        copy(z, x);
        return;
    }
    let mut carry: usize = 0;
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut x) {
        let d = Digits::index(&raw mut x, i);
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), d.wrapping_shl(shift as u32) | carry);
        carry = d.wrapping_shr(DIGIT_BITS.wrapping_sub(shift) as u32);
        i += 1;
    }
    if i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), carry);
        i += 1;
    }
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
}

/// Z := X >> shift
/// Z and X may alias for an in-place shift.
#[inline]
pub unsafe fn right_shift(mut z: RWDigits, mut x: Digits, shift: i32) {
    Digits::normalize(&raw mut x);
    if shift == 0 {
        copy(z, x);
        return;
    }
    let mut i: u32 = 0;
    if Digits::len(&raw mut x) > 0 {
        let mut carry = Digits::index(&raw mut x, 0).wrapping_shr(shift as u32);
        let last = Digits::len(&raw mut x).wrapping_sub(1);
        while i < last {
            let d = Digits::index(&raw mut x, i + 1);
            WritableDigitReference::assign(
                &mut RWDigits::index(&raw mut z, i),
                d.wrapping_shl(DIGIT_BITS.wrapping_sub(shift) as u32) | carry,
            );
            carry = d.wrapping_shr(shift as u32);
            i += 1;
        }
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), carry);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut z.base) {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
    }
}

#[inline]
pub unsafe fn put_at(mut z: RWDigits, mut a: Digits, count: u32) {
    let len = Digits::len(&raw mut a).min(count);
    let mut i: u32 = 0;
    while i < len {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), Digits::index(&raw mut a, i));
        i += 1;
    }
    while i < count {
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
        i += 1;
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
    pub digits: *mut usize,
    pub len: u32,
    pub shift: i32,
    pub inplace: bool,
    pub storage: UniquePtrArray<PlatformDeleter, usize>,
}

impl ShiftedDigits {
    #[inline]
    pub unsafe fn new(original: *mut Digits, platform: *mut Platform, mut shift: i32, mut allow_inplace: bool) -> Self {
        let mut this = Self {
            digits: std::ptr::null_mut::<usize>(),
            len: 0,
            shift: 0,
            inplace: false,
            storage: rt::room!(UniquePtrArray<PlatformDeleter, usize>),
        };
        *(&raw mut this as *mut Digits) = Digits::with_mem_2((*original).digits, (*original).len);
        this.storage = UniquePtrArray::<PlatformDeleter, usize>::with_mutrtcvoid_platform_deleter(
            std::ptr::null_mut::<rt::c_void>(),
            PlatformDeleter::new(platform),
        );
        let leading_zeros = count_leading_zeros(Digits::msd(original));
        if shift < 0 {
            shift = leading_zeros;
        } else if shift > leading_zeros {
            allow_inplace = false;
            this.len = this.len.wrapping_add(1);
        }
        this.shift = shift;
        if shift == 0 {
            this.inplace = true;
            return this;
        }
        this.inplace = allow_inplace;
        if !this.inplace {
            UniquePtrArray::<PlatformDeleter, usize>::reset_with_ptr_usize(
                &raw mut this.storage,
                ((**(platform as *const *const PlatformVtable)).allocate)(platform, this.len as usize),
            );
            this.digits = this.storage.get();
        }
        let rw_view = RWDigits::new(this.digits, this.len);
        left_shift(rw_view, *original, this.shift);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrArray::<PlatformDeleter, usize>::destroy_2(&raw mut (*this).storage);
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).inplace && (*this).shift != 0 {
            let rw_view = RWDigits::new((*this).digits, (*this).len);
            right_shift(rw_view, rw_view.base, (*this).shift);
        }
    }

    #[inline]
    pub unsafe fn shift(this: *mut Self) -> i32 { (*this).shift }
}

impl rt::Destroy for ShiftedDigits {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftedDigits) { ShiftedDigits::destroy(this) }
}

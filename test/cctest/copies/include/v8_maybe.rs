// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_primitive::BigInt;
use crate::src::api::api::FromJustIsNothing;

impl Maybe<f32> {
    #[inline]
    pub unsafe fn v8_new_e04ac() -> Self { Self { has_value_: false, value_: 0.0 } }
}

impl Maybe<Local<BigInt>> {
    #[inline]
    pub unsafe fn v8_new_ffdea() -> Self { Self { has_value_: false, value_: Local::<BigInt>::new() } }
}

impl Maybe<*mut rt::c_void> {
    /// *
    /// An alias for |FromJust|. Will crash if the Maybe<> is nothing.
    #[inline(always)]
    pub unsafe fn v8_ToChecked_const_134c3(this: *const Self) -> *mut rt::c_void { Self::v8_FromJust_const_95d33(this) }

    /// *
    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[inline(always)]
    pub unsafe fn v8_FromJust_const_95d33(this: *const Self) -> *mut rt::c_void {
        if !(*this).v8_IsJust_const_90e4f() {
            FromJustIsNothing();
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn new_mutrtcvoid_ref(t: *mut *mut rt::c_void) -> Self {
        Self { has_value_: true, value_: std::ptr::null_mut::<rt::c_void>() }
    }
}

impl Maybe<u32> {
    #[inline(always)]
    pub unsafe fn op_eq_Maybe_PropertyAttribute_ref(this: *const Self, other: *const Self) -> bool {
        (*this).v8_IsJust_const_90e4f() == (*other).v8_IsJust_const_90e4f()
            && (!(*this).v8_IsJust_const_90e4f()
                || Self::v8_FromJust_const_fc48b(this) == Self::v8_FromJust_const_fc48b(other))
    }
}

#[inline]
pub unsafe fn Nothing_f32() -> Maybe<f32> { Maybe::<f32>::v8_new_e04ac() }

#[inline]
pub unsafe fn Nothing_Local_BigInt() -> Maybe<Local<BigInt>> { Maybe::<Local<BigInt>>::v8_new_ffdea() }

/// Don't use forwarding references here but instead use two overloads.
/// Forwarding references only work when type deduction takes place, which is not
/// the case for callsites such as Just<Type>(t).
#[inline]
pub unsafe fn Just_mutrtcvoid(t: *mut *mut rt::c_void) -> Maybe<*mut rt::c_void> {
    Maybe::<*mut rt::c_void>::new_mutrtcvoid_ref(t)
}

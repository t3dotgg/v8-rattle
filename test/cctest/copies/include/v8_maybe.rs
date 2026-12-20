// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::include::v8_local_handle::Local_BigInt;
use crate::include::v8_maybe::{Maybe_PropertyAttribute, Maybe_isize, Maybe_u32, Maybe_usize, Maybe_void};
use crate::include::v8_object::PropertyAttribute;
use crate::src::api::api::FromJustIsNothing;

// *
// A simple Maybe type, representing an object which may or may not have a
// value, see https://hackage.haskell.org/package/base/docs/Data-Maybe.html.
//
// If an API method returns a Maybe<>, the API method can potentially fail
// either because an exception is thrown, or because an exception is pending,
// e.g. because a previous API call threw an exception that hasn't been caught
// yet, or because a TerminateExecution exception was thrown. In that case, a
// "Nothing" value is returned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_f32 {
    pub has_value_: bool,
    pub value_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_mutrtcvoid {
    pub has_value_: bool,
    pub value_: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Local_BigInt {
    pub has_value_: bool,
    pub value_: Local_BigInt,
}

impl Maybe_f32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0.0 } }
}

impl Maybe_mutrtcvoid {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: std::ptr::null_mut::<rt::c_void>() } }
}

impl Maybe_Local_BigInt {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: Local_BigInt::new() } }
}

impl Maybe_PropertyAttribute {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_f32 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_mutrtcvoid {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Local_BigInt {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_f32 {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> f32 { Self::FromJust(this) }
}

impl Maybe_isize {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> isize { Self::FromJust_const(this) }
}

impl Maybe_mutrtcvoid {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> *mut rt::c_void { Self::FromJust(this) }
}

impl Maybe_usize {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> usize { Self::FromJust(this) }
}

impl Maybe_Local_BigInt {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> Local_BigInt { Self::FromJust(this) }
}

impl Maybe_f32 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> f32 {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_mutrtcvoid {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> *mut rt::c_void {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        std::ptr::null_mut::<rt::c_void>()
    }
}

impl Maybe_Local_BigInt {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Local_BigInt {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_PropertyAttribute {
    #[inline(always)]
    pub unsafe fn FromJust_const(this: *const Self) -> PropertyAttribute {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }

    #[inline(always)]
    pub unsafe fn FromJust(this: *mut Self) -> PropertyAttribute {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_u32 {
    #[inline(always)]
    pub unsafe fn FromMaybe(self, default_value: *const u32) -> u32 {
        if self.has_value_ { self.value_ } else { *default_value }
    }
}

impl Maybe_PropertyAttribute {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).IsJust() == (*other).IsJust()
            && (!(*this).IsJust() || Self::FromJust_const(this) as i32 == Self::FromJust_const(other) as i32)
    }
}

impl Maybe_f32 {
    #[inline]
    pub unsafe fn new_f32_ref(t: f32) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_mutrtcvoid {
    #[inline]
    pub unsafe fn new_mutrtcvoid_ref(t: *mut *mut rt::c_void) -> Self {
        Self { has_value_: true, value_: std::ptr::null_mut::<rt::c_void>() }
    }
}

impl Maybe_Local_BigInt {
    #[inline]
    pub unsafe fn new_Local_BigInt_ref(t: Local_BigInt) -> Self { Self { has_value_: true, value_: t } }
}

#[inline]
pub unsafe fn Nothing_f32() -> Maybe_f32 { Maybe_f32::new() }

#[inline]
pub unsafe fn Nothing_mutrtcvoid() -> Maybe_mutrtcvoid { Maybe_mutrtcvoid::new() }

#[inline]
pub unsafe fn Nothing_Local_BigInt() -> Maybe_Local_BigInt { Maybe_Local_BigInt::new() }

#[inline]
pub unsafe fn Nothing_void() -> Maybe_void { Maybe_void::new() }

// Don't use forwarding references here but instead use two overloads.
// Forwarding references only work when type deduction takes place, which is not
// the case for callsites such as Just<Type>(t).
#[inline]
pub unsafe fn Just_f32(t: f32) -> Maybe_f32 { Maybe_f32::new_f32_ref(t) }

#[inline]
pub unsafe fn Just_mutrtcvoid(t: *mut *mut rt::c_void) -> Maybe_mutrtcvoid { Maybe_mutrtcvoid::new_mutrtcvoid_ref(t) }

#[inline]
pub unsafe fn Just_Local_BigInt(t: Local_BigInt) -> Maybe_Local_BigInt { Maybe_Local_BigInt::new_Local_BigInt_ref(t) }

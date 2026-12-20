// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::include::v8_maybe::{Maybe_IntlMathematicalValue, Maybe_i32, Maybe_string_view, Maybe_vector_u8};
use crate::lib::string_view::string_view;
use crate::src::api::api::FromJustIsNothing;
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::objects::js_number_format::IntlMathematicalValue;
use crate::test_::unittests::api::v8_maybe_unittest::Movable;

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
pub struct Maybe_Movable {
    pub has_value_: bool,
    pub value_: Movable,
}

impl Maybe_Movable {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: rt::zeroed!(Movable) } }
}

impl Maybe_string_view {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_vector_u8 {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_Movable {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }

    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_IntlMathematicalValue {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> IntlMathematicalValue { Self::FromJust(this) }
}

impl Maybe_vector_u8 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut vector_u8) -> bool {
        if Self::IsJust(this) {
            vector_u8::__Cr_op_assign_vector_u8_ref_dc176(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_string_view {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> string_view {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_IntlMathematicalValue {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> IntlMathematicalValue {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_Movable {
    #[inline(always)]
    pub unsafe fn FromJust(this: *mut Self) -> Movable {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_i32 {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).IsJust() == (*other).IsJust()
            && (!(*this).IsJust() || Self::FromJust_const(this) == Self::FromJust_const(other))
    }
}

impl Maybe_Movable {
    #[inline]
    pub unsafe fn new_Movable_ref(t: Movable) -> Self { Self { has_value_: true, value_: t } }
}

#[inline]
pub unsafe fn Nothing_vector_u8(ret: *mut Maybe_vector_u8) { *ret = Maybe_vector_u8::new(); }

#[inline]
pub unsafe fn Nothing_Movable() -> Maybe_Movable { Maybe_Movable::new() }

// Don't use forwarding references here but instead use two overloads.
// Forwarding references only work when type deduction takes place, which is not
// the case for callsites such as Just<Type>(t).
#[inline]
pub unsafe fn Just_Movable(t: Movable) -> Maybe_Movable { Maybe_Movable::new_Movable_ref(t) }

// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::include::v8_maybe::Maybe;
use crate::lib::__vector::vector::vector_JsType;
use crate::src::objects::js_number_format::IntlMathematicalValue;

impl Maybe<IntlMathematicalValue> {
    #[inline(always)]
    pub unsafe fn v8_ToChecked_const_e66b7(this: *const Self) -> IntlMathematicalValue {
        Self::v8_FromJust_const_4ae7b(this)
    }
}

impl Maybe<vector_JsType> {
    #[inline(always)]
    pub unsafe fn To_vector_u8_ptr(this: *const Self, out: *mut vector_JsType) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            vector_JsType::__Cr_op_assign_T_d372b(out, &raw const (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }
}

impl Maybe<i32> {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).v8_IsJust_const_90e4f() == (*other).v8_IsJust_const_90e4f()
            && (!(*this).v8_IsJust_const_90e4f()
                || Self::v8_FromJust_const_fc48b(this) == Self::v8_FromJust_const_fc48b(other))
    }
}

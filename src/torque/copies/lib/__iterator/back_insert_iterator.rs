// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/back_insert_iterator.h

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{
    vector_ClassFieldExpression, vector_Method_ptr, vector_optional_const_Type_ptr, vector_string,
};
use crate::lib::string::basic_string;
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::declarable::Method;
use crate::src::torque::types::Type;

impl back_insert_iterator<vector_ClassFieldExpression> {
    #[inline]
    pub unsafe fn op_assign_ClassFieldExpression_ref(
        this: *mut Self,
        __value: *const ClassFieldExpression,
    ) -> *mut Self {
        vector_ClassFieldExpression::__Cr_push_back_ClassFieldExpression_ref_00eb4((*this).container, __value);
        this
    }
}

impl back_insert_iterator<vector_Method_ptr> {
    #[inline]
    pub unsafe fn op_assign_Method_ptr_ref(this: *mut Self, __value: *mut Method) -> *mut Self {
        vector_Method_ptr::__Cr_push_back_T_dbd19((*this).container, __value);
        this
    }
}

impl back_insert_iterator<vector_optional_const_Type_ptr> {
    #[inline]
    pub unsafe fn op_assign_optional_const_Type_ptr_ref(
        this: *mut Self,
        __value: __Cr_optional_15d95<*const Type>,
    ) -> *mut Self {
        vector_optional_const_Type_ptr::__Cr_push_back_T_208ff((*this).container, __value);
        this
    }
}

impl back_insert_iterator<vector_string> {
    #[inline]
    pub unsafe fn op_assign_string_ref(this: *mut Self, __value: *mut basic_string<i8>) -> *mut Self {
        vector_string::__Cr_push_back_string_ref_dcb97((*this).container, __value);
        this
    }
}

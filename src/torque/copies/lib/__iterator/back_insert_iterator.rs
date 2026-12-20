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

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::copies::lib::__optional::optional::optional_const_Type_ptr;
use crate::src::torque::copies::lib::__vector::vector::{
    vector_ClassFieldExpression, vector_Method_ptr, vector_optional_const_Type_ptr,
};
use crate::src::torque::declarable::Method;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_optional_const_Type_ptr {
    pub container: *mut vector_optional_const_Type_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_string {
    pub container: *mut vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_ClassFieldExpression {
    pub container: *mut vector_ClassFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_Method_ptr {
    pub container: *mut vector_Method_ptr,
}

impl back_insert_iterator_string {
    #[inline]
    pub unsafe fn __Cr_new_string_ref_42f53(__x: *mut string) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_optional_const_Type_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_optional_const_Type_ptr) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_string {
    #[inline]
    pub unsafe fn new(__x: *mut vector_string) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_ClassFieldExpression {
    #[inline]
    pub unsafe fn new(__x: *mut vector_ClassFieldExpression) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_Method_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Method_ptr) -> Self { Self { container: __x } }
}

impl back_insert_iterator_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_i8_ref_d5c97(this: *mut Self, __value: i8) -> *mut Self {
        string::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_ClassFieldExpression {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const ClassFieldExpression) -> *mut Self {
        vector_ClassFieldExpression::__Cr_push_back_ClassFieldExpression_ref_00eb4((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_Method_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const *mut Method) -> *mut Self {
        vector_Method_ptr::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_optional_const_Type_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut optional_const_Type_ptr) -> *mut Self {
        vector_optional_const_Type_ptr::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut string) -> *mut Self {
        vector_string::__Cr_push_back_string_ref_dcb97((*this).container, __value);
        this
    }
}

impl back_insert_iterator_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_eea82(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_optional_const_Type_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_string {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_ClassFieldExpression {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_Method_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

#[inline]
pub unsafe fn back_inserter_string(__x: *mut string) -> back_insert_iterator_string {
    back_insert_iterator_string::__Cr_new_string_ref_42f53(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_optional_const_Type_ptr(
    __x: *mut vector_optional_const_Type_ptr,
) -> back_insert_iterator_vector_optional_const_Type_ptr {
    back_insert_iterator_vector_optional_const_Type_ptr::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_string(__x: *mut vector_string) -> back_insert_iterator_vector_string {
    back_insert_iterator_vector_string::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_ClassFieldExpression(
    __x: *mut vector_ClassFieldExpression,
) -> back_insert_iterator_vector_ClassFieldExpression {
    back_insert_iterator_vector_ClassFieldExpression::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_Method_ptr(__x: *mut vector_Method_ptr) -> back_insert_iterator_vector_Method_ptr {
    back_insert_iterator_vector_Method_ptr::new(__x)
}

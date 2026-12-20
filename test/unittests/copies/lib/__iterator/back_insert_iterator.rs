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

use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_i8, vector_u8};
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_Matcher_BasicBlock_ptr_ref, vector_Matcher_Node_ptr_ref, vector_Matcher_i32_ref, vector_Matcher_string_ref,
    vector_Matcher_u32_ref, vector_Matcher_u8_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_BasicBlock_ptr_ref, Matcher_Node_ptr_ref, Matcher_i32_ref, Matcher_u32_ref, Matcher_u8_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_i8 {
    pub container: *mut vector_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_i32 {
    pub container: *mut vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_Matcher_i32_ref {
    pub container: *mut vector_Matcher_i32_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_Matcher_string_ref {
    pub container: *mut vector_Matcher_string_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_Matcher_u8_ref {
    pub container: *mut vector_Matcher_u8_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_Matcher_u32_ref {
    pub container: *mut vector_Matcher_u32_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_eead {
    pub container: *mut vector_Matcher_BasicBlock_ptr_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_Matcher_Node_ptr_ref {
    pub container: *mut vector_Matcher_Node_ptr_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_u8 {
    pub container: *mut vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_u16 {
    pub container: *mut __Cr_vector_u16_afb8d,
}

impl back_insert_iterator_vector_i8 {
    #[inline]
    pub unsafe fn new(__x: *mut vector_i8) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_i32 {
    #[inline]
    pub unsafe fn new(__x: *mut vector_i32) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_Matcher_i32_ref {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Matcher_i32_ref) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_Matcher_string_ref {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Matcher_string_ref) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_Matcher_u8_ref {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Matcher_u8_ref) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_Matcher_u32_ref {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Matcher_u32_ref) -> Self { Self { container: __x } }
}

impl back_insert_iterator_eead {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Matcher_BasicBlock_ptr_ref) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Matcher_Node_ptr_ref) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_u8 {
    #[inline]
    pub unsafe fn new(__x: *mut vector_u8) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_u16 {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_vector_u16_afb8d) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_i8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const i8) -> *mut Self {
        vector_i8::__Cr_push_back_i8_ref_a5027((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const i32) -> *mut Self {
        vector_i32::__Cr_push_back_i32_ref_d2721((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_u8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const u8) -> *mut Self {
        vector_u8::__Cr_push_back_u8_ref_b487e((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_u16 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const u16) -> *mut Self {
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_701cc((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_Matcher_i32_ref {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut Matcher_i32_ref) -> *mut Self {
        vector_Matcher_i32_ref::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_Matcher_string_ref {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut Matcher_string_ref) -> *mut Self {
        vector_Matcher_string_ref::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_Matcher_u8_ref {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut Matcher_u8_ref) -> *mut Self {
        vector_Matcher_u8_ref::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_Matcher_u32_ref {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut Matcher_u32_ref) -> *mut Self {
        vector_Matcher_u32_ref::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_eead {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut Matcher_BasicBlock_ptr_ref) -> *mut Self {
        vector_Matcher_BasicBlock_ptr_ref::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut Matcher_Node_ptr_ref) -> *mut Self {
        vector_Matcher_Node_ptr_ref::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_i8 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_i32 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_Matcher_i32_ref {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_Matcher_string_ref {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_Matcher_u8_ref {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_Matcher_u32_ref {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_eead {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_u8 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_u16 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_Matcher_i32_ref {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self { *this }
}

impl back_insert_iterator_vector_Matcher_string_ref {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self { *this }
}

impl back_insert_iterator_vector_Matcher_u8_ref {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self { *this }
}

impl back_insert_iterator_vector_Matcher_u32_ref {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self { *this }
}

impl back_insert_iterator_eead {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self { *this }
}

impl back_insert_iterator_vector_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self { *this }
}

#[inline]
pub unsafe fn back_inserter_vector_i8(__x: *mut vector_i8) -> back_insert_iterator_vector_i8 {
    back_insert_iterator_vector_i8::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_i32(__x: *mut vector_i32) -> back_insert_iterator_vector_i32 {
    back_insert_iterator_vector_i32::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_Matcher_i32_ref(
    __x: *mut vector_Matcher_i32_ref,
) -> back_insert_iterator_vector_Matcher_i32_ref {
    back_insert_iterator_vector_Matcher_i32_ref::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_Matcher_string_ref(
    __x: *mut vector_Matcher_string_ref,
) -> back_insert_iterator_vector_Matcher_string_ref {
    back_insert_iterator_vector_Matcher_string_ref::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_Matcher_u8_ref(
    __x: *mut vector_Matcher_u8_ref,
) -> back_insert_iterator_vector_Matcher_u8_ref {
    back_insert_iterator_vector_Matcher_u8_ref::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_Matcher_u32_ref(
    __x: *mut vector_Matcher_u32_ref,
) -> back_insert_iterator_vector_Matcher_u32_ref {
    back_insert_iterator_vector_Matcher_u32_ref::new(__x)
}

#[inline]
pub unsafe fn back_inserter_4806(__x: *mut vector_Matcher_BasicBlock_ptr_ref) -> back_insert_iterator_eead {
    back_insert_iterator_eead::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_Matcher_Node_ptr_ref(
    __x: *mut vector_Matcher_Node_ptr_ref,
) -> back_insert_iterator_vector_Matcher_Node_ptr_ref {
    back_insert_iterator_vector_Matcher_Node_ptr_ref::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_u8(__x: *mut vector_u8) -> back_insert_iterator_vector_u8 {
    back_insert_iterator_vector_u8::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_u16(__x: *mut __Cr_vector_u16_afb8d) -> back_insert_iterator_vector_u16 {
    back_insert_iterator_vector_u16::new(__x)
}

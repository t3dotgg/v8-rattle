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

use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator_string;
use crate::lib::string::string;
use crate::src::base::small_vector::SmallVector_ScheduleGraphNode_ptr_8;
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_NormalPage_ptr_f8e8a, vector_MemoryRange, vector_u32};
use crate::src::heap::normal_page::NormalPage;
use crate::src::zone::zone_containers::IntVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_u32 {
    pub container: *mut vector_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_MemoryRange {
    pub container: *mut vector_MemoryRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_NormalPage_ptr {
    pub container: *mut __Cr_vector_NormalPage_ptr_f8e8a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_bf2d {
    pub container: *mut SmallVector_ScheduleGraphNode_ptr_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_IntVector {
    pub container: *mut IntVector,
}

impl back_insert_iterator_string {
    #[inline]
    pub unsafe fn __Cr_new_string_ref_b278b(__x: *mut string) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_u32 {
    #[inline]
    pub unsafe fn new(__x: *mut vector_u32) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_MemoryRange {
    #[inline]
    pub unsafe fn new(__x: *mut vector_MemoryRange) -> Self { Self { container: __x } }
}

impl back_insert_iterator_vector_NormalPage_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut __Cr_vector_NormalPage_ptr_f8e8a) -> Self { Self { container: __x } }
}

impl back_insert_iterator_bf2d {
    #[inline]
    pub unsafe fn new(__x: *mut SmallVector_ScheduleGraphNode_ptr_8) -> Self { Self { container: __x } }
}

impl back_insert_iterator_IntVector {
    #[inline]
    pub unsafe fn new(__x: *mut IntVector) -> Self { Self { container: __x } }
}

impl back_insert_iterator_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_i8_ref_10573(this: *mut Self, __value: i8) -> *mut Self {
        string::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_u32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const u32) -> *mut Self {
        vector_u32::__Cr_push_back_u32_ref_333f9((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_MemoryRange {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const MemoryRange) -> *mut Self {
        vector_MemoryRange::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_bf2d {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut InstructionScheduler_ScheduleGraphNode) -> *mut Self {
        SmallVector_ScheduleGraphNode_ptr_8::push_back((*this).container, __value);
        this
    }
}

impl back_insert_iterator_vector_NormalPage_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut *mut NormalPage) -> *mut Self {
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_NormalPage_ptr_ref_1768f((*this).container, __value);
        this
    }
}

impl back_insert_iterator_IntVector {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut i32) -> *mut Self {
        IntVector::internal_push_back_i32_ref_f3443((*this).container, __value);
        this
    }
}

impl back_insert_iterator_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_b9cd3(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_u32 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_MemoryRange {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_vector_NormalPage_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_bf2d {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl back_insert_iterator_IntVector {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

#[inline]
pub unsafe fn back_inserter_string(__x: *mut string) -> back_insert_iterator_string {
    back_insert_iterator_string::__Cr_new_string_ref_b278b(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_u32(__x: *mut vector_u32) -> back_insert_iterator_vector_u32 {
    back_insert_iterator_vector_u32::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_MemoryRange(
    __x: *mut vector_MemoryRange,
) -> back_insert_iterator_vector_MemoryRange {
    back_insert_iterator_vector_MemoryRange::new(__x)
}

#[inline]
pub unsafe fn back_inserter_vector_NormalPage_ptr(
    __x: *mut __Cr_vector_NormalPage_ptr_f8e8a,
) -> back_insert_iterator_vector_NormalPage_ptr {
    back_insert_iterator_vector_NormalPage_ptr::new(__x)
}

#[inline]
pub unsafe fn back_inserter_2ea2(__x: *mut SmallVector_ScheduleGraphNode_ptr_8) -> back_insert_iterator_bf2d {
    back_insert_iterator_bf2d::new(__x)
}

#[inline]
pub unsafe fn back_inserter_IntVector(__x: *mut IntVector) -> back_insert_iterator_IntVector {
    back_insert_iterator_IntVector::new(__x)
}

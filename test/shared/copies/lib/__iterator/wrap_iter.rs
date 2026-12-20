// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::handles::handles::{Handle_Name, Handle_Object};
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9581 {
    pub __i_: *mut unique_ptr_WasmFunctionCompiler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_i32_ptr {
    pub __i_: *mut vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Chunk_ptr {
    pub __i_: *mut Collector_i8_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_Name_ptr {
    pub __i_: *mut Handle_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Handle_Object_ptr {
    pub __i_: *mut Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_HeapEntry_ptr_ptr {
    pub __i_: *mut *mut HeapEntry,
}

impl __wrap_iter_vector_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut vector_i32 { self.__i_ }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_9581 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_WasmFunctionCompiler { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_i32 { self.__i_.offset(__n) }
}

impl __wrap_iter_Chunk_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Collector_i8_Chunk { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_Name_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_Name { self.__i_.offset(__n) }
}

impl __wrap_iter_Handle_Object_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Handle_Object { self.__i_.offset(__n) }
}

impl __wrap_iter_HeapEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut HeapEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_9581 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_WasmFunctionCompiler) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Chunk_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Collector_i8_Chunk) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_Name_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_Name) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Handle_Object_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Handle_Object) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_HeapEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut HeapEntry) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_vector_i32_ptr, p2: __wrap_iter_vector_i32_ptr) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_cmp_i8_ptr(__x: __wrap_iter_i8_ptr, __y: __wrap_iter_i8_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

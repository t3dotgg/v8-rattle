// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::lib::__type_traits::integral_constant::false_type;
use crate::lib::__utility::swap::swap_usize;
use crate::src::copies::lib::__memory::allocate_at_least::__allocate_at_least_04df;
use crate::src::copies::lib::__memory::allocator::allocator_HeapEntry_ptr;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_HeapEntry_ptr;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_HeapEntry_ptr;
use crate::src::copies::lib::__utility::swap::swap_HeapEntry_ptr_ptr;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::handles::handles::Handle_Name;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::test_::shared::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_89b3, __allocate_at_least_allocator_Chunk_c8ec, __allocate_at_least_b215,
    __allocate_at_least_cadd, __allocate_at_least_eae4,
};
use crate::test_::shared::copies::lib::__memory::allocator::{
    allocator_Chunk, allocator_DirectHandleUnchecked_JSFunction, allocator_Handle_Name,
    allocator_unique_ptr_WasmFunctionCompiler, allocator_vector_i32,
};
use crate::test_::shared::copies::lib::__memory::allocator_traits::{
    allocator_traits_585c, allocator_traits_allocator_Chunk, allocator_traits_allocator_Handle_Name,
    allocator_traits_allocator_vector_i32, allocator_traits_beb2,
};
use crate::test_::shared::copies::lib::__memory::pointer_traits::{
    __to_address_Chunk, __to_address_DirectHandleUnchecked_JSFunction, __to_address_Handle_Name,
    __to_address_unique_ptr_WasmFunctionCompiler, __to_address_vector_i32,
};
use crate::test_::shared::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_3a1d, __uninitialized_allocator_relocate_445b,
    __uninitialized_allocator_relocate_8a0a, __uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr,
    __uninitialized_allocator_relocate_e2c7, __uninitialized_allocator_relocate_f937,
};
use crate::test_::shared::copies::lib::__utility::swap::{
    swap_Chunk_ptr, swap_Handle_Name_ptr, swap_b45d, swap_e758, swap_vector_i32_ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_acf2 {
    pub __front_cap_: *mut unique_ptr_WasmFunctionCompiler,
    pub __begin_: *mut unique_ptr_WasmFunctionCompiler,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_2541 {
    pub __front_cap_: *mut vector_i32,
    pub __begin_: *mut vector_i32,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7621 {
    pub __front_cap_: *mut Collector_i8_Chunk,
    pub __begin_: *mut Collector_i8_Chunk,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_be50 {
    pub __front_cap_: *mut DirectHandleUnchecked_JSFunction,
    pub __begin_: *mut DirectHandleUnchecked_JSFunction,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_beca {
    pub __front_cap_: *mut Handle_Name,
    pub __begin_: *mut Handle_Name,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7807 {
    pub __front_cap_: *mut *mut HeapEntry,
    pub __begin_: *mut *mut HeapEntry,
    pub __size_: usize,
    pub __cap_: usize,
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_WasmFunctionCompiler) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_WasmFunctionCompiler>(),
            __begin_: std::ptr::null_mut::<unique_ptr_WasmFunctionCompiler>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_vector_i32) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<vector_i32>(),
            __begin_: std::ptr::null_mut::<vector_i32>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Chunk) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Collector_i8_Chunk>(),
            __begin_: std::ptr::null_mut::<Collector_i8_Chunk>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_DirectHandleUnchecked_JSFunction) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<DirectHandleUnchecked_JSFunction>(),
            __begin_: std::ptr::null_mut::<DirectHandleUnchecked_JSFunction>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Handle_Name) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Handle_Name>(),
            __begin_: std::ptr::null_mut::<Handle_Name>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_HeapEntry_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut HeapEntry>(),
            __begin_: std::ptr::null_mut::<*mut HeapEntry>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_WasmFunctionCompiler { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut vector_i32 { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Collector_i8_Chunk { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut DirectHandleUnchecked_JSFunction { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Handle_Name { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut HeapEntry { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_WasmFunctionCompiler { (*this).__begin_ }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut vector_i32 { (*this).__begin_ }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Collector_i8_Chunk { (*this).__begin_ }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DirectHandleUnchecked_JSFunction { (*this).__begin_ }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Handle_Name { (*this).__begin_ }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut HeapEntry { (*this).__begin_ }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_WasmFunctionCompiler { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut vector_i32 { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Collector_i8_Chunk { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DirectHandleUnchecked_JSFunction {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Handle_Name { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut HeapEntry { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_WasmFunctionCompiler {
        this as *mut allocator_unique_ptr_WasmFunctionCompiler
    }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_vector_i32 { this as *mut allocator_vector_i32 }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Chunk { this as *mut allocator_Chunk }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_DirectHandleUnchecked_JSFunction {
        this as *mut allocator_DirectHandleUnchecked_JSFunction
    }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Handle_Name { this as *mut allocator_Handle_Name }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_HeapEntry_ptr {
        this as *mut allocator_HeapEntry_ptr
    }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_WasmFunctionCompiler) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut vector_i32) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Collector_i8_Chunk) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut DirectHandleUnchecked_JSFunction) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Handle_Name) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut HeapEntry) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_WasmFunctionCompiler,
        __new_end: *mut unique_ptr_WasmFunctionCompiler,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut vector_i32, __new_end: *mut vector_i32) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Collector_i8_Chunk,
        __new_end: *mut Collector_i8_Chunk,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut DirectHandleUnchecked_JSFunction,
        __new_end: *mut DirectHandleUnchecked_JSFunction,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Handle_Name, __new_end: *mut Handle_Name) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut HeapEntry, __new_end: *mut *mut HeapEntry) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_WasmFunctionCompiler) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut vector_i32) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Collector_i8_Chunk) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut DirectHandleUnchecked_JSFunction) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Handle_Name) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut HeapEntry) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_WasmFunctionCompiler,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_e758(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut vector_i32,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_vector_i32_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Collector_i8_Chunk,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Chunk_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut DirectHandleUnchecked_JSFunction,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_b45d(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Handle_Name,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Handle_Name_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut HeapEntry,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_HeapEntry_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_acf2 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_WasmFunctionCompiler,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_WasmFunctionCompiler = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_WasmFunctionCompiler = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3a1d(
            this as *mut allocator_unique_ptr_WasmFunctionCompiler,
            __to_address_unique_ptr_WasmFunctionCompiler(*__first),
            __to_address_unique_ptr_WasmFunctionCompiler(last),
            __to_address_unique_ptr_WasmFunctionCompiler(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_2541 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut vector_i32, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut vector_i32 = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut vector_i32 = (*__first).add(*__n);
        __uninitialized_allocator_relocate_445b(
            this as *mut allocator_vector_i32,
            __to_address_vector_i32(*__first),
            __to_address_vector_i32(last),
            __to_address_vector_i32(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7621 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Collector_i8_Chunk,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Collector_i8_Chunk = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Collector_i8_Chunk = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr(
            this as *mut allocator_Chunk,
            __to_address_Chunk(*__first),
            __to_address_Chunk(last),
            __to_address_Chunk(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_be50 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut DirectHandleUnchecked_JSFunction,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut DirectHandleUnchecked_JSFunction = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut DirectHandleUnchecked_JSFunction = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8a0a(
            this as *mut allocator_DirectHandleUnchecked_JSFunction,
            __to_address_DirectHandleUnchecked_JSFunction(*__first),
            __to_address_DirectHandleUnchecked_JSFunction(last),
            __to_address_DirectHandleUnchecked_JSFunction(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_beca {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Handle_Name, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Handle_Name = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Handle_Name = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e2c7(
            this as *mut allocator_Handle_Name,
            __to_address_Handle_Name(*__first),
            __to_address_Handle_Name(last),
            __to_address_Handle_Name(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7807 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut HeapEntry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut HeapEntry = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut HeapEntry = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f937(
            this as *mut allocator_HeapEntry_ptr,
            __to_address_HeapEntry_ptr(*__first),
            __to_address_HeapEntry_ptr(last),
            __to_address_HeapEntry_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
// relocating its contents until it runs out of room. This characteristic sets it apart from
// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
// for implementing both `std::vector` and `std::deque`.
//
// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
// uninitialized memory and `x` denotes a valid object):
//
//     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
//      ^                  ^                                    ^                       ^
//  __front_cap_        __begin_                              __end_               __back_cap_
//
// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
//
// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
// `_Layout` allows the above pointers to be stored as different representations, such as integer
// offsets. A layout class template must provide the following interface:
//
//    template<class _Tp, class _Allocator, class _Layout>
//    class __layout {
//    protected:
//      using value_type                     = _Tp;
//      using allocator_type                 = _Allocator;
//      using __alloc_traits                 = allocator_traits<allocator_type>;
//      using reference                      = value_type&;
//      using const_reference                = const value_type&;
//      using size_type                      = typename __alloc_traits::size_type;
//      using difference_type                = typename __alloc_traits::difference_type;
//      using pointer                        = typename __alloc_traits::pointer;
//      using const_pointer                  = typename __alloc_traits::const_pointer;
//      using iterator                       = pointer;
//      using const_iterator                 = const_pointer;
//      using __sentinel_type                = /* type that represents the layout's sentinel */;
//
//    public:
//      __layout() = default;
//      explicit __layout(const allocator_type&);
//
//      pointer __front_cap();
//      const_pointer __front_cap() const;
//
//      pointer begin();
//      const_pointer begin() const;
//
//      pointer end();
//      pointer end() const;
//
//      size_type size() const;
//      bool empty() const;
//      size_type capacity() const;
//
//      allocator_type& __get_allocator();
//      allocator_type const& __get_allocator() const;
//
//      __sentinel_type __raw_sentinel() const;
//      __sentinel_type __raw_capacity() const;
//
//      void __set_data(pointer);
//      void __set_valid_range(pointer __begin, pointer __end);
//      void __set_valid_range(pointer __begin, size_type __size);
//      void __set_sentinel(pointer __end);
//      void __set_sentinel(size_type __size);
//
//      void __set_capacity(size_type __capacity);
//      void __set_capacity(pointer __capacity);
//
//      size_type __front_spare() const;
//      size_type __back_spare() const;
//
//      reference back();
//      const_reference back() const;
//
//      template<class _OtherLayout>
//      void __swap_without_allocator(_OtherLayout&);
//      void swap(__layout&);
//
//      void __reset();
//      void __copy_without_alloc(__layout const&);
//    };
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_6ca1 {
    pub base: __split_buffer_size_layout_acf2,
}

impl rt::Destroy for __split_buffer_6ca1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_6ca1) { __split_buffer_6ca1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_vector_i32_efb5 {
    pub base: __split_buffer_size_layout_2541,
}

impl rt::Destroy for __split_buffer_vector_i32_efb5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_vector_i32_efb5) { __split_buffer_vector_i32_efb5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Chunk_dd2f {
    pub base: __split_buffer_size_layout_7621,
}

impl rt::Destroy for __split_buffer_Chunk_dd2f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Chunk_dd2f) { __split_buffer_Chunk_dd2f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_4f96 {
    pub base: __split_buffer_size_layout_be50,
}

impl rt::Destroy for __split_buffer_4f96 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4f96) { __split_buffer_4f96::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Handle_Name_3a6a {
    pub base: __split_buffer_size_layout_beca,
}

impl rt::Destroy for __split_buffer_Handle_Name_3a6a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Handle_Name_3a6a) { __split_buffer_Handle_Name_3a6a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_HeapEntry_ptr_b53f {
    pub base: __split_buffer_size_layout_7807,
}

impl rt::Destroy for __split_buffer_HeapEntry_ptr_b53f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_HeapEntry_ptr_b53f) { __split_buffer_HeapEntry_ptr_b53f::dtor(this) }
}

impl __split_buffer_6ca1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_acf2::begin(this as *mut __split_buffer_size_layout_acf2),
        );
    }
}

impl __split_buffer_vector_i32_efb5 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_2541::begin(this as *mut __split_buffer_size_layout_2541),
        );
    }
}

impl __split_buffer_Chunk_dd2f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7621::begin(this as *mut __split_buffer_size_layout_7621),
        );
    }
}

impl __split_buffer_4f96 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_be50::begin(this as *mut __split_buffer_size_layout_be50),
        );
    }
}

impl __split_buffer_Handle_Name_3a6a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_beca::begin(this as *mut __split_buffer_size_layout_beca),
        );
    }
}

impl __split_buffer_HeapEntry_ptr_b53f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7807::begin(this as *mut __split_buffer_size_layout_7807),
        );
    }
}

impl __split_buffer_6ca1 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_WasmFunctionCompiler) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_vector_i32_efb5 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut vector_i32) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Chunk_dd2f {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Collector_i8_Chunk) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_4f96 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut DirectHandleUnchecked_JSFunction) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Handle_Name_3a6a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Handle_Name) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_HeapEntry_ptr_b53f {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut HeapEntry) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_4f96__ConstructTransaction {
    pub __pos_: *mut DirectHandleUnchecked_JSFunction,
    pub __end_: *mut DirectHandleUnchecked_JSFunction,
    pub __parent_: *mut __split_buffer_4f96,
}

impl rt::Destroy for __split_buffer_4f96__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4f96__ConstructTransaction) {
        __split_buffer_4f96__ConstructTransaction::dtor(this)
    }
}

impl __split_buffer_4f96__ConstructTransaction {
    #[inline]
    pub unsafe fn new(
        __parent: *mut __split_buffer_4f96,
        __p: *mut DirectHandleUnchecked_JSFunction,
        __n: usize,
    ) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_be50::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_be50,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_4f96 {
    //  Default constructs __n objects starting at `end()`
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_4f96__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_be50::end(this as *mut __split_buffer_size_layout_be50),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_585c::construct_bf31(
                *__split_buffer_size_layout_be50::__get_allocator(this as *mut __split_buffer_size_layout_be50),
                __to_address_DirectHandleUnchecked_JSFunction(tx.__pos_),
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_6ca1 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_WasmFunctionCompiler,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_acf2::end(this as *mut __split_buffer_size_layout_acf2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_beb2::destroy_1f8d(
                *__split_buffer_size_layout_acf2::__get_allocator(this as *mut __split_buffer_size_layout_acf2),
                __to_address_unique_ptr_WasmFunctionCompiler(end),
            );
        }
        __split_buffer_size_layout_acf2::__set_sentinel(this as *mut __split_buffer_size_layout_acf2, end);
    }
}

impl __split_buffer_vector_i32_efb5 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut vector_i32, p2: false_type) {
        let mut end = __split_buffer_size_layout_2541::end(this as *mut __split_buffer_size_layout_2541);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_vector_i32::destroy_vector_i32_0(
                *__split_buffer_size_layout_2541::__get_allocator(this as *mut __split_buffer_size_layout_2541),
                __to_address_vector_i32(end),
            );
        }
        __split_buffer_size_layout_2541::__set_sentinel(this as *mut __split_buffer_size_layout_2541, end);
    }
}

impl __split_buffer_Chunk_dd2f {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Collector_i8_Chunk, p2: false_type) {
        let mut end = __split_buffer_size_layout_7621::end(this as *mut __split_buffer_size_layout_7621);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Chunk::destroy_Chunk_0(
                *__split_buffer_size_layout_7621::__get_allocator(this as *mut __split_buffer_size_layout_7621),
                __to_address_Chunk(end),
            );
        }
        __split_buffer_size_layout_7621::__set_sentinel(this as *mut __split_buffer_size_layout_7621, end);
    }
}

impl __split_buffer_4f96 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut DirectHandleUnchecked_JSFunction,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_be50::end(this as *mut __split_buffer_size_layout_be50);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_be50::__set_sentinel(this as *mut __split_buffer_size_layout_be50, end);
    }
}

impl __split_buffer_Handle_Name_3a6a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Handle_Name, p2: false_type) {
        let mut end = __split_buffer_size_layout_beca::end(this as *mut __split_buffer_size_layout_beca);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_beca::__set_sentinel(this as *mut __split_buffer_size_layout_beca, end);
    }
}

impl __split_buffer_HeapEntry_ptr_b53f {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut HeapEntry, p2: false_type) {
        let mut end = __split_buffer_size_layout_7807::end(this as *mut __split_buffer_size_layout_7807);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_7807::__set_sentinel(this as *mut __split_buffer_size_layout_7807, end);
    }
}

impl __split_buffer_6ca1 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_unique_ptr_WasmFunctionCompiler,
    ) {
        *(this as *mut __split_buffer_size_layout_acf2) = __split_buffer_size_layout_acf2::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_89b3(
                __split_buffer_size_layout_acf2::__get_allocator(this as *mut __split_buffer_size_layout_acf2),
                __cap,
            );
            __split_buffer_size_layout_acf2::__set_data(this as *mut __split_buffer_size_layout_acf2, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_WasmFunctionCompiler =
            __split_buffer_size_layout_acf2::__front_cap(this as *mut __split_buffer_size_layout_acf2).add(__start);
        __split_buffer_size_layout_acf2::__set_valid_range(this as *mut __split_buffer_size_layout_acf2, begin, begin);
        __split_buffer_size_layout_acf2::__set_capacity(this as *mut __split_buffer_size_layout_acf2, __cap);
    }
}

impl __split_buffer_vector_i32_efb5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_vector_i32) {
        *(this as *mut __split_buffer_size_layout_2541) = __split_buffer_size_layout_2541::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_eae4(
                __split_buffer_size_layout_2541::__get_allocator(this as *mut __split_buffer_size_layout_2541),
                __cap,
            );
            __split_buffer_size_layout_2541::__set_data(this as *mut __split_buffer_size_layout_2541, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut vector_i32 =
            __split_buffer_size_layout_2541::__front_cap(this as *mut __split_buffer_size_layout_2541).add(__start);
        __split_buffer_size_layout_2541::__set_valid_range(this as *mut __split_buffer_size_layout_2541, begin, begin);
        __split_buffer_size_layout_2541::__set_capacity(this as *mut __split_buffer_size_layout_2541, __cap);
    }
}

impl __split_buffer_Chunk_dd2f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Chunk) {
        *(this as *mut __split_buffer_size_layout_7621) = __split_buffer_size_layout_7621::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Chunk_c8ec(
                __split_buffer_size_layout_7621::__get_allocator(this as *mut __split_buffer_size_layout_7621),
                __cap,
            );
            __split_buffer_size_layout_7621::__set_data(this as *mut __split_buffer_size_layout_7621, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Collector_i8_Chunk =
            __split_buffer_size_layout_7621::__front_cap(this as *mut __split_buffer_size_layout_7621).add(__start);
        __split_buffer_size_layout_7621::__set_valid_range(this as *mut __split_buffer_size_layout_7621, begin, begin);
        __split_buffer_size_layout_7621::__set_capacity(this as *mut __split_buffer_size_layout_7621, __cap);
    }
}

impl __split_buffer_4f96 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_DirectHandleUnchecked_JSFunction,
    ) {
        *(this as *mut __split_buffer_size_layout_be50) = __split_buffer_size_layout_be50::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_cadd(
                __split_buffer_size_layout_be50::__get_allocator(this as *mut __split_buffer_size_layout_be50),
                __cap,
            );
            __split_buffer_size_layout_be50::__set_data(this as *mut __split_buffer_size_layout_be50, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut DirectHandleUnchecked_JSFunction =
            __split_buffer_size_layout_be50::__front_cap(this as *mut __split_buffer_size_layout_be50).add(__start);
        __split_buffer_size_layout_be50::__set_valid_range(this as *mut __split_buffer_size_layout_be50, begin, begin);
        __split_buffer_size_layout_be50::__set_capacity(this as *mut __split_buffer_size_layout_be50, __cap);
    }
}

impl __split_buffer_Handle_Name_3a6a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Handle_Name) {
        *(this as *mut __split_buffer_size_layout_beca) = __split_buffer_size_layout_beca::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b215(
                __split_buffer_size_layout_beca::__get_allocator(this as *mut __split_buffer_size_layout_beca),
                __cap,
            );
            __split_buffer_size_layout_beca::__set_data(this as *mut __split_buffer_size_layout_beca, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Handle_Name =
            __split_buffer_size_layout_beca::__front_cap(this as *mut __split_buffer_size_layout_beca).add(__start);
        __split_buffer_size_layout_beca::__set_valid_range(this as *mut __split_buffer_size_layout_beca, begin, begin);
        __split_buffer_size_layout_beca::__set_capacity(this as *mut __split_buffer_size_layout_beca, __cap);
    }
}

impl __split_buffer_HeapEntry_ptr_b53f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_HeapEntry_ptr) {
        *(this as *mut __split_buffer_size_layout_7807) = __split_buffer_size_layout_7807::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_04df(
                __split_buffer_size_layout_7807::__get_allocator(this as *mut __split_buffer_size_layout_7807),
                __cap,
            );
            __split_buffer_size_layout_7807::__set_data(this as *mut __split_buffer_size_layout_7807, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut HeapEntry =
            __split_buffer_size_layout_7807::__front_cap(this as *mut __split_buffer_size_layout_7807).add(__start);
        __split_buffer_size_layout_7807::__set_valid_range(this as *mut __split_buffer_size_layout_7807, begin, begin);
        __split_buffer_size_layout_7807::__set_capacity(this as *mut __split_buffer_size_layout_7807, __cap);
    }
}

impl __split_buffer_6ca1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_acf2::__front_cap(this as *mut __split_buffer_size_layout_acf2).is_null() {
            allocator_traits_beb2::deallocate(
                __split_buffer_size_layout_acf2::__get_allocator(this as *mut __split_buffer_size_layout_acf2),
                __split_buffer_size_layout_acf2::__front_cap(this as *mut __split_buffer_size_layout_acf2),
                __split_buffer_size_layout_acf2::capacity(this as *const __split_buffer_size_layout_acf2),
            );
        }
    }
}

impl __split_buffer_vector_i32_efb5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_2541::__front_cap(this as *mut __split_buffer_size_layout_2541).is_null() {
            allocator_traits_allocator_vector_i32::deallocate(
                __split_buffer_size_layout_2541::__get_allocator(this as *mut __split_buffer_size_layout_2541),
                __split_buffer_size_layout_2541::__front_cap(this as *mut __split_buffer_size_layout_2541),
                __split_buffer_size_layout_2541::capacity(this as *const __split_buffer_size_layout_2541),
            );
        }
    }
}

impl __split_buffer_Chunk_dd2f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7621::__front_cap(this as *mut __split_buffer_size_layout_7621).is_null() {
            allocator_traits_allocator_Chunk::deallocate(
                __split_buffer_size_layout_7621::__get_allocator(this as *mut __split_buffer_size_layout_7621),
                __split_buffer_size_layout_7621::__front_cap(this as *mut __split_buffer_size_layout_7621),
                __split_buffer_size_layout_7621::capacity(this as *const __split_buffer_size_layout_7621),
            );
        }
    }
}

impl __split_buffer_4f96 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_be50::__front_cap(this as *mut __split_buffer_size_layout_be50).is_null() {
            allocator_traits_585c::deallocate(
                __split_buffer_size_layout_be50::__get_allocator(this as *mut __split_buffer_size_layout_be50),
                __split_buffer_size_layout_be50::__front_cap(this as *mut __split_buffer_size_layout_be50),
                __split_buffer_size_layout_be50::capacity(this as *const __split_buffer_size_layout_be50),
            );
        }
    }
}

impl __split_buffer_Handle_Name_3a6a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_beca::__front_cap(this as *mut __split_buffer_size_layout_beca).is_null() {
            allocator_traits_allocator_Handle_Name::deallocate(
                __split_buffer_size_layout_beca::__get_allocator(this as *mut __split_buffer_size_layout_beca),
                __split_buffer_size_layout_beca::__front_cap(this as *mut __split_buffer_size_layout_beca),
                __split_buffer_size_layout_beca::capacity(this as *const __split_buffer_size_layout_beca),
            );
        }
    }
}

impl __split_buffer_HeapEntry_ptr_b53f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7807::__front_cap(this as *mut __split_buffer_size_layout_7807).is_null() {
            allocator_traits_allocator_HeapEntry_ptr::deallocate(
                __split_buffer_size_layout_7807::__get_allocator(this as *mut __split_buffer_size_layout_7807),
                __split_buffer_size_layout_7807::__front_cap(this as *mut __split_buffer_size_layout_7807),
                __split_buffer_size_layout_7807::capacity(this as *const __split_buffer_size_layout_7807),
            );
        }
    }
}

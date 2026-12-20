//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::lib::__vector::layout::__vector_layout_string_allocator_string;
use crate::lib::string::string;
use crate::src::copies::lib::__memory::allocator::allocator_HeapEntry_ptr;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_string;
use crate::src::copies::lib::__vector::layout::{
    __vector_layout_Handle_Object_091b, __vector_layout_vector_u16_allocator_vector_u16,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32};
use crate::src::handles::handles::Handle_Name;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::lib::__vector::layout::{__vector_layout_1e46, __vector_layout_dcd4};
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::test_::shared::copies::lib::__memory::allocator::{
    allocator_Chunk, allocator_DirectHandleUnchecked_JSFunction, allocator_Handle_Name,
    allocator_unique_ptr_WasmFunctionCompiler, allocator_vector_i32,
};
use crate::test_::shared::copies::lib::__split_buffer::{
    __split_buffer_4f96, __split_buffer_6ca1, __split_buffer_Chunk_dd2f, __split_buffer_Handle_Name_3a6a,
    __split_buffer_HeapEntry_ptr_b53f, __split_buffer_size_layout_2541, __split_buffer_size_layout_7621,
    __split_buffer_size_layout_7807, __split_buffer_size_layout_acf2, __split_buffer_size_layout_be50,
    __split_buffer_size_layout_beca, __split_buffer_vector_i32_efb5,
};

// Defines `std::vector`'s storage layout and any operations that are affected by a change in the
// layout.
//
// `std::vector` can be represented in a variety of ways. Each representation strongly influences
// the codegen when calling vector operations, which can significantly impact runtime performance
// and memory utilisation. libc++ provides two alternative layouts for `std::vector`, although only
// one can be active for an entire binary:
//
//   * pointer-based layout (stable ABI default)
//   * size-based layout (unstable ABI alternative)
//
// We describe these layouts below. All vector representations have a pointer that points to where
// the memory is allocated (called `__begin_`).
//
// **Pointer-based layout**
//
// The pointer-based layout uses two more pointers in addition to `__begin_`. The second pointer
// (called `__end_`) points past the end of the part of the buffer that holds valid elements.
// Another pointer (called `__capacity_`) points past the end of the allocated buffer. The original
// libc++ `std::vector` implementation only provided the pointer-based layout. libc++ continues to
// use the pointer-based layout, by default, in order to maintain binary compatibility with
// existing software.
//
// The `__end_` pointer has three primary use-cases:
//   * to compute the size of the vector; and
//   * to construct the past-the-end iterator; and
//   * to indicate where the next element should be appended.
//
// The `__capacity_` is used to compute the capacity of the vector, which lets the vector know how
// many elements can be added to the vector before a reallocation is necessary.
//
//    __begin_ = 0xE4FD0, __end_ = 0xE4FF0, __capacity_ = 0xE5000
//                 0xE4FD0                             0xE4FF0           0xE5000
//                    v                                   v                 v
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//                    ^                                   ^                 ^
//                __begin_                             __end_          __capacity_
//
//    Figure 1: A visual representation of a pointer-based `std::vector<short>`. This vector has
//    four elements, with the capacity to store six. Boxes with numbers are valid elements within
//    the vector, and boxes with `xx` have been allocated, but aren't being used as elements right
//    now.
//
// This is the default layout for libc++.
//
// **Size-based layout**
//
// The size-based layout uses integers to track its size and capacity, and computes pointers to
// past-the-end of the valid range and the whole buffer only when it's necessary. Programs using
// the size-based layout have been measured to yield improved compute and memory performance over
// the pointer-based layout. Despite these promising measurements, the size-based layout is opt-in,
// to preserve ABI compatibility with prebuilt binaries. Given the improved performance, we
// recommend preferring the size-based layout in the absence of such ABI constraints.
//
//    __begin_ = 0xE4FD0, __size_ = 4, __capacity_ = 6
//                 0xE4FD0
//                    v
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//                    ^
//                __begin_
//
//    Figure 2: A visual representation of this a size-based layout. Blank boxes are not a part
//    of the vector's allocated buffer.
//
// **Class design**
//
// __vector_layout was designed with the following goals:
//    1. to abstractly represent the buffer's boundaries; and
//    2. to limit the number of `#ifdef` blocks that a reader needs to pass through; and
//    3. given (1) and (2), to have no logically identical components in multiple `#ifdef` clauses.
//
// To facilitate these goals, there is a single `__vector_layout` definition. Users must choose
// their vector's layout when libc++ is being configured, so there is no need to manage multiple
// vector layout types (e.g. `__vector_size_layout`, `__vector_pointer_layout`, etc.). In doing so,
// we reduce a significant portion of duplicate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_vector_i32_allocator_vector_i32 {
    pub __begin_: *mut vector_i32,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Chunk_allocator_Chunk {
    pub __begin_: *mut Collector_i8_Chunk,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Handle_Name_fedb {
    pub __begin_: *mut Handle_Name,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_HeapEntry_ptr_2de6 {
    pub __begin_: *mut *mut HeapEntry,
    pub __size_: usize,
    pub __capacity_: usize,
}

impl __vector_layout_dcd4 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_WasmFunctionCompiler>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_vector_i32_allocator_vector_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<vector_i32>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Chunk_allocator_Chunk {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Collector_i8_Chunk>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_1e46 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<DirectHandleUnchecked_JSFunction>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Handle_Name_fedb {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Handle_Name>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_HeapEntry_ptr_2de6 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut HeapEntry>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_dcd4 {
    // Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_WasmFunctionCompiler {
        this as *mut allocator_unique_ptr_WasmFunctionCompiler
    }
}

impl __vector_layout_vector_i32_allocator_vector_i32 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_i32 { this as *mut allocator_vector_i32 }
}

impl __vector_layout_Chunk_allocator_Chunk {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Chunk { this as *mut allocator_Chunk }
}

impl __vector_layout_1e46 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_DirectHandleUnchecked_JSFunction {
        this as *mut allocator_DirectHandleUnchecked_JSFunction
    }
}

impl __vector_layout_Handle_Name_fedb {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Handle_Name { this as *mut allocator_Handle_Name }
}

impl __vector_layout_HeapEntry_ptr_2de6 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_HeapEntry_ptr { this as *mut allocator_HeapEntry_ptr }
}

impl __vector_layout_dcd4 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_WasmFunctionCompiler {
        this as *const allocator_unique_ptr_WasmFunctionCompiler
    }
}

impl __vector_layout_vector_i32_allocator_vector_i32 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_vector_i32 {
        this as *const allocator_vector_i32
    }
}

impl __vector_layout_Chunk_allocator_Chunk {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Chunk { this as *const allocator_Chunk }
}

impl __vector_layout_1e46 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_DirectHandleUnchecked_JSFunction {
        this as *const allocator_DirectHandleUnchecked_JSFunction
    }
}

impl __vector_layout_Handle_Name_fedb {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Handle_Name {
        this as *const allocator_Handle_Name
    }
}

impl __vector_layout_HeapEntry_ptr_2de6 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_HeapEntry_ptr {
        this as *const allocator_HeapEntry_ptr
    }
}

impl __vector_layout_dcd4 {
    // Returns a pointer to the beginning of the buffer.
    //
    // `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    // is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_WasmFunctionCompiler { (*this).__begin_ }
}

impl __vector_layout_vector_i32_allocator_vector_i32 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut vector_i32 { (*this).__begin_ }
}

impl __vector_layout_Chunk_allocator_Chunk {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Collector_i8_Chunk { (*this).__begin_ }
}

impl __vector_layout_1e46 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut DirectHandleUnchecked_JSFunction { (*this).__begin_ }
}

impl __vector_layout_Handle_Name_fedb {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Handle_Name { (*this).__begin_ }
}

impl __vector_layout_HeapEntry_ptr_2de6 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut HeapEntry { (*this).__begin_ }
}

impl __vector_layout_vector_u16_allocator_vector_u16 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const __Cr_vector_u16_afb8d { (*this).__begin_ }
}

impl __vector_layout_string_allocator_string {
    // Returns a built-in pointer to the beginning of the buffer.
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut string { __to_address_string((*this).__begin_) }
}

impl __vector_layout_dcd4 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_WasmFunctionCompiler) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_vector_i32_allocator_vector_i32 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut vector_i32) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Chunk_allocator_Chunk {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Collector_i8_Chunk) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_1e46 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut DirectHandleUnchecked_JSFunction) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Handle_Name_fedb {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Handle_Name) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_HeapEntry_ptr_2de6 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut HeapEntry) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_dcd4 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_6ca1) {
        __split_buffer_size_layout_acf2::__relocate(
            __buffer as *mut __split_buffer_size_layout_acf2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_vector_i32_allocator_vector_i32 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_vector_i32_efb5) {
        __split_buffer_size_layout_2541::__relocate(
            __buffer as *mut __split_buffer_size_layout_2541,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Chunk_allocator_Chunk {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Chunk_dd2f) {
        __split_buffer_size_layout_7621::__relocate(
            __buffer as *mut __split_buffer_size_layout_7621,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_1e46 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_4f96) {
        __split_buffer_size_layout_be50::__relocate(
            __buffer as *mut __split_buffer_size_layout_be50,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Handle_Name_fedb {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Handle_Name_3a6a) {
        __split_buffer_size_layout_beca::__relocate(
            __buffer as *mut __split_buffer_size_layout_beca,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_HeapEntry_ptr_2de6 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_HeapEntry_ptr_b53f) {
        __split_buffer_size_layout_7807::__relocate(
            __buffer as *mut __split_buffer_size_layout_7807,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_dcd4 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_vector_i32_allocator_vector_i32 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Chunk_allocator_Chunk {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_1e46 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Handle_Name_fedb {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_HeapEntry_ptr_2de6 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_dcd4 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_vector_i32_allocator_vector_i32 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Chunk_allocator_Chunk {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_1e46 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Handle_Name_fedb {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_HeapEntry_ptr_2de6 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_dcd4 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_vector_i32_allocator_vector_i32 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Chunk_allocator_Chunk {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Handle_Name_fedb {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Handle_Object_091b {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_HeapEntry_ptr_2de6 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_dcd4 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_WasmFunctionCompiler {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_vector_i32_allocator_vector_i32 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut vector_i32 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Chunk_allocator_Chunk {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Collector_i8_Chunk { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_1e46 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut DirectHandleUnchecked_JSFunction {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Handle_Name_fedb {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Handle_Name { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_HeapEntry_ptr_2de6 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut HeapEntry { (*this).__begin_.add((*this).__size_) }
}

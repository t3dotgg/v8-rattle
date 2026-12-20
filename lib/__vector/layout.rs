//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::lib::__memory::allocator::{
    allocator_MemoryRegion, allocator_SharedLibraryAddress, allocator_pair_string_string, allocator_string,
    allocator_usize,
};
use crate::lib::__split_buffer::{
    __split_buffer_42a4, __split_buffer_MemoryRegion_1d53, __split_buffer_size_layout_1e79,
    __split_buffer_size_layout_4cbd, __split_buffer_size_layout_9e88, __split_buffer_usize_3b9e,
};
use crate::lib::__utility::exchange::{__exchange_usize_i32, __exchange_usize_ptr_mutrtcvoid};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;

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
pub struct __vector_layout_3c0c {
    pub __begin_: *mut pair_string_string,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_string_allocator_string {
    pub __begin_: *mut string,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_usize_allocator_usize {
    pub __begin_: *mut usize,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_MemoryRegion_e210 {
    pub __begin_: *mut MemoryRegion,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_b587 {
    pub __begin_: *mut OS_SharedLibraryAddress,
    pub __size_: usize,
    pub __capacity_: usize,
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr_new_d66ef() -> Self {
        Self { __begin_: std::ptr::null_mut::<usize>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_MemoryRegion_e210 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<MemoryRegion>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<OS_SharedLibraryAddress>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_3c0c {
    // Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __Cr___alloc_aef84(this: *mut Self) -> *mut allocator_pair_string_string {
        this as *mut allocator_pair_string_string
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___alloc_a3d42(this: *mut Self) -> *mut allocator_string { this as *mut allocator_string }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___alloc_2c8c1(this: *mut Self) -> *mut allocator_usize { this as *mut allocator_usize }

    #[inline]
    pub unsafe fn __Cr___alloc_efdec(this: *mut Self) -> *mut allocator_usize { this as *mut allocator_usize }
}

impl __vector_layout_MemoryRegion_e210 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_MemoryRegion { this as *mut allocator_MemoryRegion }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_SharedLibraryAddress {
        this as *mut allocator_SharedLibraryAddress
    }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___alloc_const_d7259(this: *const Self) -> *const allocator_usize {
        this as *const allocator_usize
    }
}

impl __vector_layout_MemoryRegion_e210 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_MemoryRegion {
        this as *const allocator_MemoryRegion
    }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_SharedLibraryAddress {
        this as *const allocator_SharedLibraryAddress
    }
}

impl __vector_layout_3c0c {
    // Returns a pointer to the beginning of the buffer.
    //
    // `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    // is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __Cr___begin_ptr_c3423(this: *mut Self) -> *mut pair_string_string { (*this).__begin_ }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___begin_ptr_c23b3(this: *mut Self) -> *mut string { (*this).__begin_ }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___begin_ptr_67342(this: *mut Self) -> *mut usize { (*this).__begin_ }

    #[inline]
    pub unsafe fn __Cr___begin_ptr_20d14(this: *mut Self) -> *mut usize { (*this).__begin_ }
}

impl __vector_layout_MemoryRegion_e210 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut MemoryRegion { (*this).__begin_ }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut OS_SharedLibraryAddress { (*this).__begin_ }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn new___vector_layout_usize_allocator_usize_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_usize_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }

    #[inline]
    pub unsafe fn __Cr___set_layout_usize_ptr_usize_usize_ba69d(
        this: *mut Self,
        __new_begin: *mut usize,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___set_bound_using_pointer_pair_string_string_ptr_9ff18(
        this: *mut Self,
        __ptr: *mut pair_string_string,
    ) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___set_bound_using_pointer_string_ptr_bf539(this: *mut Self, __ptr: *mut string) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___set_bound_using_pointer_usize_ptr_64cfc(this: *mut Self, __ptr: *mut usize) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }

    #[inline]
    pub unsafe fn __Cr___set_bound_using_pointer_usize_ptr_23d7a(this: *mut Self, __ptr: *mut usize) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_MemoryRegion_e210 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut MemoryRegion) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut OS_SharedLibraryAddress) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___relocate___split_buffer_usize_3b9e_ref_de451(
        this: *mut Self,
        __buffer: *mut __split_buffer_usize_3b9e,
    ) {
        __split_buffer_size_layout_9e88::__Cr___relocate_usize_ptr_ref_usize_ref_usize_ref_e082c(
            __buffer as *mut __split_buffer_size_layout_9e88,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_MemoryRegion_e210 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_MemoryRegion_1d53) {
        __split_buffer_size_layout_1e79::__relocate(
            __buffer as *mut __split_buffer_size_layout_1e79,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_42a4) {
        __split_buffer_size_layout_4cbd::__relocate(
            __buffer as *mut __split_buffer_size_layout_4cbd,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___size_const_96b1b(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___size_const_7225a(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___size_const_31e9e(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn __Cr___size_const_0ae37(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_MemoryRegion_e210 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___capacity_const_9b281(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___capacity_const_1faed(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___capacity_const_7aef1(this: *const Self) -> usize { (*this).__capacity_ }

    #[inline]
    pub unsafe fn __Cr___capacity_const_f3804(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_MemoryRegion_e210 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___empty_const_a81d0(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_MemoryRegion_e210 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __Cr___end_ptr_f45b8(this: *mut Self) -> *mut pair_string_string {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___end_ptr_31700(this: *mut Self) -> *mut string { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___end_ptr_77ebe(this: *mut Self) -> *mut usize { (*this).__begin_.add((*this).__size_) }

    #[inline]
    pub unsafe fn __Cr___end_ptr_7917f(this: *mut Self) -> *mut usize { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_MemoryRegion_e210 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut MemoryRegion { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut OS_SharedLibraryAddress { (*this).__begin_.add((*this).__size_) }
}

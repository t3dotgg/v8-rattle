//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::lib::__utility::exchange::__exchange_usize_i32;
use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::allocator::{
    allocator_InstanceType, allocator_ObjectProperty_ptr, allocator_StructProperty_ptr, allocator_TypedObject,
    allocator_unique_ptr_ObjectProperty, allocator_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::copies::lib::__memory::pointer_traits::{
    __to_address_ObjectProperty_ptr, __to_address_StructProperty_ptr,
};
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::copies::lib::__split_buffer::{
    __split_buffer_4704, __split_buffer_574b, __split_buffer_9dcd, __split_buffer_InstanceType_9379,
    __split_buffer_TypedObject_11b7, __split_buffer_d456, __split_buffer_size_layout_1534,
    __split_buffer_size_layout_2839, __split_buffer_size_layout_5572, __split_buffer_size_layout_95c8,
    __split_buffer_size_layout_d70c, __split_buffer_size_layout_ecee,
};
use crate::tools::debug_helper::copies::lib::__utility::exchange::{
    __exchange_TypedObject_ptr_mutrtcvoid, __exchange_a664, __exchange_ef1d,
};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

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
pub struct __vector_layout_f68f {
    pub __begin_: *mut unique_ptr_ObjectProperty,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_20c7 {
    pub __begin_: *mut unique_ptr_StructProperty,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_b478 {
    pub __begin_: *mut *mut ObjectProperty,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_eb90 {
    pub __begin_: *mut *mut StructProperty,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_InstanceType_3549 {
    pub __begin_: *mut InstanceType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TypedObject_9409 {
    pub __begin_: *mut TypedObject,
    pub __size_: usize,
    pub __capacity_: usize,
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_ObjectProperty>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_StructProperty>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_b478 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut ObjectProperty>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut StructProperty>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_InstanceType_3549 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<InstanceType>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<TypedObject>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_f68f {
    // Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_ObjectProperty {
        this as *mut allocator_unique_ptr_ObjectProperty
    }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_StructProperty {
        this as *mut allocator_unique_ptr_StructProperty
    }
}

impl __vector_layout_b478 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ObjectProperty_ptr {
        this as *mut allocator_ObjectProperty_ptr
    }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_StructProperty_ptr {
        this as *mut allocator_StructProperty_ptr
    }
}

impl __vector_layout_InstanceType_3549 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_InstanceType { this as *mut allocator_InstanceType }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TypedObject { this as *mut allocator_TypedObject }
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_ObjectProperty {
        this as *const allocator_unique_ptr_ObjectProperty
    }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_StructProperty {
        this as *const allocator_unique_ptr_StructProperty
    }
}

impl __vector_layout_b478 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ObjectProperty_ptr {
        this as *const allocator_ObjectProperty_ptr
    }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_StructProperty_ptr {
        this as *const allocator_StructProperty_ptr
    }
}

impl __vector_layout_InstanceType_3549 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_InstanceType {
        this as *const allocator_InstanceType
    }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TypedObject {
        this as *const allocator_TypedObject
    }
}

impl __vector_layout_f68f {
    // Returns a pointer to the beginning of the buffer.
    //
    // `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    // is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_ObjectProperty { (*this).__begin_ }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_StructProperty { (*this).__begin_ }
}

impl __vector_layout_b478 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut ObjectProperty { (*this).__begin_ }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut StructProperty { (*this).__begin_ }
}

impl __vector_layout_InstanceType_3549 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut InstanceType { (*this).__begin_ }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut TypedObject { (*this).__begin_ }
}

impl __vector_layout_b478 {
    // Returns a built-in pointer to the beginning of the buffer.
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut *mut ObjectProperty {
        __to_address_ObjectProperty_ptr((*this).__begin_)
    }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut *mut StructProperty {
        __to_address_StructProperty_ptr((*this).__begin_)
    }
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn new___vector_layout_f68f_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_a664(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn new___vector_layout_20c7_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_ef1d(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn new___vector_layout_TypedObject_9409_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_TypedObject_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_ObjectProperty) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_StructProperty) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_b478 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut ObjectProperty) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut StructProperty) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_InstanceType_3549 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut InstanceType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut TypedObject) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<unique_ptr_ObjectProperty>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<TypedObject>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_9dcd) {
        __split_buffer_size_layout_1534::__relocate(
            __buffer as *mut __split_buffer_size_layout_1534,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_574b) {
        __split_buffer_size_layout_ecee::__relocate(
            __buffer as *mut __split_buffer_size_layout_ecee,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b478 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_4704) {
        __split_buffer_size_layout_d70c::__relocate(
            __buffer as *mut __split_buffer_size_layout_d70c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_d456) {
        __split_buffer_size_layout_2839::__relocate(
            __buffer as *mut __split_buffer_size_layout_2839,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_InstanceType_3549 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_InstanceType_9379) {
        __split_buffer_size_layout_5572::__relocate(
            __buffer as *mut __split_buffer_size_layout_5572,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TypedObject_11b7) {
        __split_buffer_size_layout_95c8::__relocate(
            __buffer as *mut __split_buffer_size_layout_95c8,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_b478 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_InstanceType_3549 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_b478 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_InstanceType_3549 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_b478 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_InstanceType_3549 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_f68f {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_ObjectProperty { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_20c7 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_StructProperty { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_b478 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut ObjectProperty { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_eb90 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut StructProperty { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_InstanceType_3549 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut InstanceType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut TypedObject { (*this).__begin_.add((*this).__size_) }
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::include::v8_persistent_handle::{Global_SharedArrayBuffer, Global_WasmModuleObject};
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_e6e27;
use crate::lib::third_party::partition_alloc::src::partition_alloc::scheduler_loop_quarantine::{
    GlobalSchedulerLoopQuarantineBranch_QuarantineSlot, SanitizedObjectSchedulerLoopQuarantineBranch_QuarantineSlot,
};
use crate::src::copies::lib::__memory::allocator::__Cr_allocator_shared_ptr_BackingStore_65a1d;
use crate::src::copies::lib::__vector::layout::{__vector_layout_0198, __vector_layout_66e9};
use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_31fa, allocator_80aa, allocator_BundlePart, allocator_ExecutionItem, allocator_Global_SharedArrayBuffer,
    allocator_Global_WasmModuleObject, allocator_Realm, allocator_bd96, allocator_pair_string_Counter_ptr,
    allocator_shared_ptr_AsyncHooksWrap, allocator_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_AsyncHooksWrap;
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__split_buffer::{
    __split_buffer_28b4, __split_buffer_73f6, __split_buffer_8eb6, __split_buffer_9396, __split_buffer_9a72,
    __split_buffer_BundlePart_8f49, __split_buffer_ExecutionItem_a971, __split_buffer_Realm_9483, __split_buffer_b4b0,
    __split_buffer_bb6f, __split_buffer_size_layout_03ac, __split_buffer_size_layout_4337,
    __split_buffer_size_layout_5f7f, __split_buffer_size_layout_6982, __split_buffer_size_layout_7a5a,
    __split_buffer_size_layout_86a2, __split_buffer_size_layout_88ca, __split_buffer_size_layout_89b6,
    __split_buffer_size_layout_a3cf, __split_buffer_size_layout_d764,
};
use crate::src::d8::copies::lib::__utility::pair::{pair_Global_String__Global_Module, pair_string_Counter_ptr};
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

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
pub struct __vector_layout_ExecutionItem_c1da {
    pub __begin_: *mut TryExecuteBundle_ExecutionItem,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_QuarantineSlot_b253 {
    pub __begin_: *mut GlobalSchedulerLoopQuarantineBranch_QuarantineSlot,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_QuarantineSlot_9a10 {
    pub __begin_: *mut SanitizedObjectSchedulerLoopQuarantineBranch_QuarantineSlot,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_77d9 {
    pub __begin_: *mut __map_iterator_fbf0,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_f39e {
    pub __begin_: *mut pair_string_Counter_ptr,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_fd03 {
    pub __begin_: *mut pair_Global_String__Global_Module,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_a774 {
    pub __begin_: *mut shared_ptr_AsyncHooksWrap,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_e631 {
    pub __begin_: *mut tuple_Global_Promise_67ea,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_7820 {
    pub __begin_: *mut unique_ptr_SerializationData,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_BundlePart_allocator_BundlePart {
    pub __begin_: *mut BundlePart,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_4ddb {
    pub __begin_: *mut Global_SharedArrayBuffer,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_4fcc {
    pub __begin_: *mut Global_WasmModuleObject,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Realm_allocator_Realm {
    pub __begin_: *mut Realm,
    pub __size_: usize,
    pub __capacity_: usize,
}

impl __vector_layout_ExecutionItem_c1da {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<TryExecuteBundle_ExecutionItem>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_77d9 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<__map_iterator_fbf0>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_f39e {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_string_Counter_ptr>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_Global_String__Global_Module>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_a774 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<shared_ptr_AsyncHooksWrap>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<tuple_Global_Promise_67ea>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_SerializationData>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<BundlePart>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_4ddb {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Global_SharedArrayBuffer>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_4fcc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Global_WasmModuleObject>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Realm>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_66e9 {
    #[inline]
    pub unsafe fn new_allocator_shared_ptr_BackingStore_ref(__a: __Cr_allocator_shared_ptr_BackingStore_65a1d) -> Self {
        Self { __begin_: std::ptr::null_mut::<__Cr_shared_ptr_BackingStore_e6e27>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ExecutionItem_c1da {
    // Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ExecutionItem { this as *mut allocator_ExecutionItem }
}

impl __vector_layout_77d9 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_31fa { this as *mut allocator_31fa }
}

impl __vector_layout_f39e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_string_Counter_ptr {
        this as *mut allocator_pair_string_Counter_ptr
    }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_bd96 { this as *mut allocator_bd96 }
}

impl __vector_layout_a774 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_shared_ptr_AsyncHooksWrap {
        this as *mut allocator_shared_ptr_AsyncHooksWrap
    }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_80aa { this as *mut allocator_80aa }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_SerializationData {
        this as *mut allocator_unique_ptr_SerializationData
    }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_BundlePart { this as *mut allocator_BundlePart }
}

impl __vector_layout_4ddb {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Global_SharedArrayBuffer {
        this as *mut allocator_Global_SharedArrayBuffer
    }
}

impl __vector_layout_4fcc {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Global_WasmModuleObject {
        this as *mut allocator_Global_WasmModuleObject
    }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Realm { this as *mut allocator_Realm }
}

impl __vector_layout_ExecutionItem_c1da {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ExecutionItem {
        this as *const allocator_ExecutionItem
    }
}

impl __vector_layout_77d9 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_31fa { this as *const allocator_31fa }
}

impl __vector_layout_f39e {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_string_Counter_ptr {
        this as *const allocator_pair_string_Counter_ptr
    }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_bd96 { this as *const allocator_bd96 }
}

impl __vector_layout_a774 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_shared_ptr_AsyncHooksWrap {
        this as *const allocator_shared_ptr_AsyncHooksWrap
    }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_80aa { this as *const allocator_80aa }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_SerializationData {
        this as *const allocator_unique_ptr_SerializationData
    }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_BundlePart {
        this as *const allocator_BundlePart
    }
}

impl __vector_layout_4ddb {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Global_SharedArrayBuffer {
        this as *const allocator_Global_SharedArrayBuffer
    }
}

impl __vector_layout_4fcc {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Global_WasmModuleObject {
        this as *const allocator_Global_WasmModuleObject
    }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Realm { this as *const allocator_Realm }
}

impl __vector_layout_ExecutionItem_c1da {
    // Returns a pointer to the beginning of the buffer.
    //
    // `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    // is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut TryExecuteBundle_ExecutionItem { (*this).__begin_ }
}

impl __vector_layout_77d9 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut __map_iterator_fbf0 { (*this).__begin_ }
}

impl __vector_layout_f39e {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_string_Counter_ptr { (*this).__begin_ }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_Global_String__Global_Module { (*this).__begin_ }
}

impl __vector_layout_a774 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut shared_ptr_AsyncHooksWrap { (*this).__begin_ }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut tuple_Global_Promise_67ea { (*this).__begin_ }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_SerializationData { (*this).__begin_ }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut BundlePart { (*this).__begin_ }
}

impl __vector_layout_4ddb {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Global_SharedArrayBuffer { (*this).__begin_ }
}

impl __vector_layout_4fcc {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Global_WasmModuleObject { (*this).__begin_ }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Realm { (*this).__begin_ }
}

impl __vector_layout_66e9 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const __Cr_shared_ptr_BackingStore_e6e27 { (*this).__begin_ }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const tuple_Global_Promise_67ea { (*this).__begin_ }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const unique_ptr_SerializationData { (*this).__begin_ }
}

impl __vector_layout_0198 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const CompiledWasmModule { (*this).__begin_ }
}

impl __vector_layout_f39e {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut pair_string_Counter_ptr,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_66e9 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut __Cr_shared_ptr_BackingStore_e6e27,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_ExecutionItem_c1da {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut TryExecuteBundle_ExecutionItem) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_77d9 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut __map_iterator_fbf0) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_f39e {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_string_Counter_ptr) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_Global_String__Global_Module) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_a774 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut shared_ptr_AsyncHooksWrap) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut tuple_Global_Promise_67ea) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_SerializationData) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut BundlePart) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_4ddb {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Global_SharedArrayBuffer) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_4fcc {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Global_WasmModuleObject) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Realm) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_66e9 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<__Cr_shared_ptr_BackingStore_e6e27>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }

    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_ExecutionItem_c1da {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_ExecutionItem_a971) {
        __split_buffer_size_layout_5f7f::__relocate(
            __buffer as *mut __split_buffer_size_layout_5f7f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_77d9 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_9a72) {
        __split_buffer_size_layout_88ca::__relocate(
            __buffer as *mut __split_buffer_size_layout_88ca,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_73f6) {
        __split_buffer_size_layout_89b6::__relocate(
            __buffer as *mut __split_buffer_size_layout_89b6,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_a774 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_bb6f) {
        __split_buffer_size_layout_86a2::__relocate(
            __buffer as *mut __split_buffer_size_layout_86a2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_8eb6) {
        __split_buffer_size_layout_7a5a::__relocate(
            __buffer as *mut __split_buffer_size_layout_7a5a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_9396) {
        __split_buffer_size_layout_03ac::__relocate(
            __buffer as *mut __split_buffer_size_layout_03ac,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_BundlePart_8f49) {
        __split_buffer_size_layout_a3cf::__relocate(
            __buffer as *mut __split_buffer_size_layout_a3cf,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_4ddb {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_b4b0) {
        __split_buffer_size_layout_4337::__relocate(
            __buffer as *mut __split_buffer_size_layout_4337,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_4fcc {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_28b4) {
        __split_buffer_size_layout_6982::__relocate(
            __buffer as *mut __split_buffer_size_layout_6982,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Realm_9483) {
        __split_buffer_size_layout_d764::__relocate(
            __buffer as *mut __split_buffer_size_layout_d764,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ExecutionItem_c1da {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_77d9 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_f39e {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_a774 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_4ddb {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_4fcc {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ExecutionItem_c1da {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_77d9 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_f39e {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_a774 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_4ddb {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_4fcc {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ExecutionItem_c1da {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_77d9 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_a774 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_4ddb {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_4fcc {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ExecutionItem_c1da {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut TryExecuteBundle_ExecutionItem {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_77d9 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut __map_iterator_fbf0 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_f39e {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_string_Counter_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_Global_String__Global_Module {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_a774 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut shared_ptr_AsyncHooksWrap { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut tuple_Global_Promise_67ea { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_7820 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_SerializationData {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut BundlePart { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_4ddb {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Global_SharedArrayBuffer { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_4fcc {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Global_WasmModuleObject { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Realm { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_66e9 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const __Cr_shared_ptr_BackingStore_e6e27 {
        (*this).__begin_.add((*this).__size_)
    }
}

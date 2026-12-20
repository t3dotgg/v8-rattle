//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support/c11.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::persistent_node::PersistentNode;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__atomic::memory_order::memory_order;
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::MaskedPointer;
use crate::src::copies::lib::__atomic::support::c11::{
    __cxx_atomic_base_impl_PersistentNode_ptr, __cxx_atomic_base_impl_const_void_ptr,
};
use crate::test_::unittests::copies::lib::__atomic::clear_padding::{
    __clear_padding_if_needed_MaskedPointer_0, __clear_padding_if_needed_MemoryRange_ptr_0,
    __clear_padding_if_needed_State_ptr_0,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::re2::{DFASearchFailure, DFAStateCacheReset};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_MaskedPointer {
    pub __a_value: MaskedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_CompressedPointer {
    pub __a_value: CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_RawPointer {
    pub __a_value: RawPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_State_ptr {
    pub __a_value: *mut DFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_MemoryRange_ptr {
    pub __a_value: *mut MemoryRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_fn_e92cf {
    pub __a_value: Option<unsafe fn(*const i8, usize)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_fn_549ab {
    pub __a_value: Option<unsafe fn(*const DFASearchFailure)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_fn_7ba8d {
    pub __a_value: Option<unsafe fn(*const DFAStateCacheReset)>,
}

impl __cxx_atomic_base_impl_MaskedPointer {
    #[inline]
    pub unsafe fn new(mut __value: MaskedPointer) -> Self {
        Self { __a_value: *__clear_padding_if_needed_MaskedPointer_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_State_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut DFA_State) -> Self {
        Self { __a_value: *__clear_padding_if_needed_State_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_MemoryRange_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut MemoryRange) -> Self {
        Self { __a_value: *__clear_padding_if_needed_MemoryRange_ptr_0(&raw mut __value) }
    }
}

pub unsafe fn __cxx_atomic_store_const_void_ptr(
    __a: *mut __cxx_atomic_base_impl_const_void_ptr,
    __val: *const rt::c_void,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_CompressedPointer(
    __a: *mut __cxx_atomic_base_impl_CompressedPointer,
    __val: CompressedPointer,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_RawPointer(
    __a: *mut __cxx_atomic_base_impl_RawPointer,
    __val: RawPointer,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_State_ptr(
    __a: *mut __cxx_atomic_base_impl_State_ptr,
    __val: *mut DFA_State,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_MemoryRange_ptr(
    __a: *mut __cxx_atomic_base_impl_MemoryRange_ptr,
    __val: *mut MemoryRange,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_fn___cxx_atomic_base_impl_fn_ptr_fn_memory_order_7_2070e(
    __a: *mut __Cr___cxx_atomic_base_impl_fn_e92cf,
    __val: Option<unsafe fn(*const i8, usize)>,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_fn___cxx_atomic_base_impl_fn_ptr_fn_memory_order_7_43f0f(
    __a: *mut __Cr___cxx_atomic_base_impl_fn_549ab,
    __val: Option<unsafe fn(*const DFASearchFailure)>,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __Cr___cxx_atomic_store_fn___cxx_atomic_base_impl_fn_ptr_fn_memory_order_7_fbc8b(
    __a: *mut __Cr___cxx_atomic_base_impl_fn_7ba8d,
    __val: Option<unsafe fn(*const DFAStateCacheReset)>,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_load_MaskedPointer(
    __a: *const __cxx_atomic_base_impl_MaskedPointer,
    __order: memory_order,
) -> MaskedPointer {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_PersistentNode_ptr(
    __a: *const __cxx_atomic_base_impl_PersistentNode_ptr,
    __order: memory_order,
) -> *mut PersistentNode {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_State_ptr(
    __a: *const __cxx_atomic_base_impl_State_ptr,
    __order: memory_order,
) -> *mut DFA_State {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_MemoryRange_ptr(
    __a: *const __cxx_atomic_base_impl_MemoryRange_ptr,
    __order: memory_order,
) -> *mut MemoryRange {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_8d4ee(
    __a: *const __Cr___cxx_atomic_base_impl_fn_e92cf,
    __order: memory_order,
) -> Option<unsafe fn(*const i8, usize)> {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_f94a0(
    __a: *const __Cr___cxx_atomic_base_impl_fn_549ab,
    __order: memory_order,
) -> Option<unsafe fn(*const DFASearchFailure)> {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_bb49e(
    __a: *const __Cr___cxx_atomic_base_impl_fn_7ba8d,
    __order: memory_order,
) -> Option<unsafe fn(*const DFAStateCacheReset)> {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

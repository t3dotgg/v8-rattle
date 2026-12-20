//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::persistent_node::PersistentNode;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__atomic::memory_order::memory_order;
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::MaskedPointer;
use crate::src::copies::lib::__atomic::atomic::{__atomic_base_PersistentNode_ptr_0, __atomic_base_const_void_ptr_0};
use crate::src::copies::lib::__atomic::support::c11::{
    __cxx_atomic_base_impl_PersistentNode_ptr, __cxx_atomic_base_impl_const_void_ptr,
};
use crate::test_::unittests::copies::lib::__atomic::support::{
    __Cr___cxx_atomic_impl_fn_acf02, __Cr___cxx_atomic_impl_fn_df2fd, __Cr___cxx_atomic_impl_fn_df35f,
    __cxx_atomic_impl_CompressedPointer, __cxx_atomic_impl_MaskedPointer, __cxx_atomic_impl_MemoryRange_ptr,
    __cxx_atomic_impl_RawPointer, __cxx_atomic_impl_State_ptr,
};
use crate::test_::unittests::copies::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_base_impl_fn_549ab, __Cr___cxx_atomic_base_impl_fn_7ba8d, __Cr___cxx_atomic_base_impl_fn_e92cf,
    __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_8d4ee,
    __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_bb49e,
    __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_f94a0,
    __Cr___cxx_atomic_store_fn___cxx_atomic_base_impl_fn_ptr_fn_memory_order_7_2070e,
    __Cr___cxx_atomic_store_fn___cxx_atomic_base_impl_fn_ptr_fn_memory_order_7_43f0f,
    __Cr___cxx_atomic_store_fn___cxx_atomic_base_impl_fn_ptr_fn_memory_order_7_fbc8b,
    __cxx_atomic_base_impl_CompressedPointer, __cxx_atomic_base_impl_MaskedPointer,
    __cxx_atomic_base_impl_MemoryRange_ptr, __cxx_atomic_base_impl_RawPointer, __cxx_atomic_base_impl_State_ptr,
    __cxx_atomic_load_MaskedPointer, __cxx_atomic_load_MemoryRange_ptr, __cxx_atomic_load_PersistentNode_ptr,
    __cxx_atomic_load_State_ptr, __cxx_atomic_store_CompressedPointer, __cxx_atomic_store_MemoryRange_ptr,
    __cxx_atomic_store_RawPointer, __cxx_atomic_store_State_ptr, __cxx_atomic_store_const_void_ptr,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::re2::{DFASearchFailure, DFAStateCacheReset};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_MaskedPointer_0 {
    pub __a_: __cxx_atomic_impl_MaskedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_CompressedPointer_0 {
    pub __a_: __cxx_atomic_impl_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_RawPointer_0 {
    pub __a_: __cxx_atomic_impl_RawPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_State_ptr_0 {
    pub __a_: __cxx_atomic_impl_State_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_MemoryRange_ptr_0 {
    pub __a_: __cxx_atomic_impl_MemoryRange_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_fn_0_84556 {
    pub __a_: __Cr___cxx_atomic_impl_fn_acf02,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_fn_0_a05bb {
    pub __a_: __Cr___cxx_atomic_impl_fn_df2fd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_fn_0_25283 {
    pub __a_: __Cr___cxx_atomic_impl_fn_df35f,
}

impl __atomic_base_const_void_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *const rt::c_void, __m: memory_order) {
        __cxx_atomic_store_const_void_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_const_void_ptr,
            __d,
            __m,
        );
    }
}

impl __atomic_base_CompressedPointer_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: CompressedPointer, __m: memory_order) {
        __cxx_atomic_store_CompressedPointer(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_CompressedPointer,
            __d,
            __m,
        );
    }
}

impl __atomic_base_RawPointer_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: RawPointer, __m: memory_order) {
        __cxx_atomic_store_RawPointer(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_RawPointer, __d, __m);
    }
}

impl __atomic_base_State_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut DFA_State, __m: memory_order) {
        __cxx_atomic_store_State_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_State_ptr, __d, __m);
    }
}

impl __atomic_base_MemoryRange_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut MemoryRange, __m: memory_order) {
        __cxx_atomic_store_MemoryRange_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_MemoryRange_ptr,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_fn_0_84556 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: Option<unsafe fn(*const i8, usize)>, __m: memory_order) {
        __Cr___cxx_atomic_store_fn___cxx_atomic_base_impl_fn_ptr_fn_memory_order_7_2070e(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_fn_e92cf,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_fn_0_a05bb {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: Option<unsafe fn(*const DFASearchFailure)>, __m: memory_order) {
        __Cr___cxx_atomic_store_fn___cxx_atomic_base_impl_fn_ptr_fn_memory_order_7_43f0f(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_fn_549ab,
            __d,
            __m,
        );
    }
}

impl __Cr___atomic_base_fn_0_25283 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: Option<unsafe fn(*const DFAStateCacheReset)>, __m: memory_order) {
        __Cr___cxx_atomic_store_fn___cxx_atomic_base_impl_fn_ptr_fn_memory_order_7_fbc8b(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_fn_7ba8d,
            __d,
            __m,
        );
    }
}

impl __atomic_base_MaskedPointer_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> MaskedPointer {
        __cxx_atomic_load_MaskedPointer(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_MaskedPointer,
            __m,
        )
    }
}

impl __atomic_base_PersistentNode_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut PersistentNode {
        __cxx_atomic_load_PersistentNode_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_PersistentNode_ptr,
            __m,
        )
    }
}

impl __atomic_base_State_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut DFA_State {
        __cxx_atomic_load_State_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_State_ptr,
            __m,
        )
    }
}

impl __atomic_base_MemoryRange_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut MemoryRange {
        __cxx_atomic_load_MemoryRange_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_MemoryRange_ptr,
            __m,
        )
    }
}

impl __Cr___atomic_base_fn_0_84556 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Option<unsafe fn(*const i8, usize)> {
        __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_8d4ee(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_fn_e92cf,
            __m,
        )
    }
}

impl __Cr___atomic_base_fn_0_a05bb {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Option<unsafe fn(*const DFASearchFailure)> {
        __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_f94a0(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_fn_549ab,
            __m,
        )
    }
}

impl __Cr___atomic_base_fn_0_25283 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Option<unsafe fn(*const DFAStateCacheReset)> {
        __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_bb49e(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_fn_7ba8d,
            __m,
        )
    }
}

impl __atomic_base_State_ptr_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_State_ptr::new(std::ptr::null_mut::<DFA_State>()) } }
}

impl __atomic_base_MaskedPointer_0 {
    #[inline]
    pub unsafe fn new(__d: MaskedPointer) -> Self { Self { __a_: __cxx_atomic_impl_MaskedPointer::new(__d) } }
}

impl __atomic_base_State_ptr_0 {
    #[inline]
    pub unsafe fn new_State_ptr(__d: *mut DFA_State) -> Self { Self { __a_: __cxx_atomic_impl_State_ptr::new(__d) } }
}

impl __atomic_base_MemoryRange_ptr_0 {
    #[inline]
    pub unsafe fn new(__d: *mut MemoryRange) -> Self { Self { __a_: __cxx_atomic_impl_MemoryRange_ptr::new(__d) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_MaskedPointer {
    pub base: __atomic_base_MaskedPointer_0,
}

impl atomic_MaskedPointer {
    #[inline]
    pub unsafe fn new(__d: MaskedPointer) -> Self { Self { base: __atomic_base_MaskedPointer_0::new(__d) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_State_ptr {
    pub base: __atomic_base_State_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_MemoryRange_ptr {
    pub base: __atomic_base_MemoryRange_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_fn_10aef {
    pub base: __Cr___atomic_base_fn_0_84556,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_fn_4df85 {
    pub base: __Cr___atomic_base_fn_0_a05bb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_fn_5f1fd {
    pub base: __Cr___atomic_base_fn_0_25283,
}

impl atomic_State_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_State_ptr_0::new() } }

    #[inline]
    pub unsafe fn new_State_ptr(__d: *mut DFA_State) -> Self {
        Self { base: __atomic_base_State_ptr_0::new_State_ptr(__d) }
    }
}

impl atomic_MemoryRange_ptr {
    #[inline]
    pub unsafe fn new(__d: *mut MemoryRange) -> Self { Self { base: __atomic_base_MemoryRange_ptr_0::new(__d) } }
}

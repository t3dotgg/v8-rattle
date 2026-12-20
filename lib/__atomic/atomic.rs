//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::lib::__atomic::memory_order::{memory_order, memory_order_seq_cst};
use crate::lib::__atomic::support::{
    __Cr___cxx_atomic_impl_fn_00102, __Cr___cxx_atomic_impl_fn_51b4b, __Cr___cxx_atomic_impl_fn_634f4,
    __Cr___cxx_atomic_impl_fn_c0861, __cxx_atomic_impl_CordzInfo_ptr, __cxx_atomic_impl_ForceState,
    __cxx_atomic_impl_HashtablezInfo_ptr, __cxx_atomic_impl_State, __cxx_atomic_impl_WaitState, __cxx_atomic_impl_bool,
    __cxx_atomic_impl_i32, __cxx_atomic_impl_isize, __cxx_atomic_impl_u32, __cxx_atomic_impl_u8,
    __cxx_atomic_impl_usize, __cxx_atomic_impl_void_ptr,
};
use crate::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_base_impl_fn_3efbc, __Cr___cxx_atomic_base_impl_fn_5cd89, __Cr___cxx_atomic_base_impl_fn_809fc,
    __Cr___cxx_atomic_base_impl_fn_b909a,
    __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_04468,
    __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_05a56,
    __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_b6c9c,
    __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_dff4c, __cxx_atomic_base_impl_ForceState,
    __cxx_atomic_base_impl_HashtablezInfo_ptr, __cxx_atomic_base_impl_bool, __cxx_atomic_base_impl_i32,
    __cxx_atomic_base_impl_u32, __cxx_atomic_base_impl_u8, __cxx_atomic_base_impl_usize,
    __cxx_atomic_compare_exchange_strong_fn, __cxx_atomic_compare_exchange_strong_u32,
    __cxx_atomic_compare_exchange_strong_u8, __cxx_atomic_compare_exchange_weak_HashtablezInfo_ptr,
    __cxx_atomic_exchange_u32, __cxx_atomic_fetch_add_i32, __cxx_atomic_fetch_add_usize, __cxx_atomic_fetch_and_usize,
    __cxx_atomic_fetch_or_usize, __cxx_atomic_fetch_sub_i32, __cxx_atomic_fetch_sub_usize,
    __cxx_atomic_load_ForceState, __cxx_atomic_load_HashtablezInfo_ptr, __cxx_atomic_load_bool, __cxx_atomic_load_i32,
    __cxx_atomic_load_u32, __cxx_atomic_load_u8, __cxx_atomic_load_usize, __cxx_atomic_store_ForceState,
    __cxx_atomic_store_bool, __cxx_atomic_store_fn, __cxx_atomic_store_i32, __cxx_atomic_store_u8,
    __cxx_atomic_store_usize,
};
use crate::lib::__optional::optional::optional_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::LogSeverity;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::{
    HashtablezInfo, ShouldForceSampling_ForceState,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_ForceState_0 {
    pub __a_: __cxx_atomic_impl_ForceState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_State_0 {
    pub __a_: __cxx_atomic_impl_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_WaitState_0 {
    pub __a_: __cxx_atomic_impl_WaitState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_HashtablezInfo_ptr_0 {
    pub __a_: __cxx_atomic_impl_HashtablezInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_CordzInfo_ptr_0 {
    pub __a_: __cxx_atomic_impl_CordzInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_bool_0 {
    pub __a_: __cxx_atomic_impl_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_i32_0 {
    pub __a_: __cxx_atomic_impl_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_isize_0 {
    pub __a_: __cxx_atomic_impl_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_fn_0_cc2b2 {
    pub __a_: __Cr___cxx_atomic_impl_fn_634f4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_u8_0 {
    pub __a_: __cxx_atomic_impl_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_u32_0 {
    pub __a_: __cxx_atomic_impl_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_usize_0 {
    pub __a_: __cxx_atomic_impl_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_fn_0_d1535 {
    pub __a_: __Cr___cxx_atomic_impl_fn_00102,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_fn_0_44251 {
    pub __a_: __Cr___cxx_atomic_impl_fn_c0861,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___atomic_base_fn_0_6aba9 {
    pub __a_: __Cr___cxx_atomic_impl_fn_51b4b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_void_ptr_0 {
    pub __a_: __cxx_atomic_impl_void_ptr,
}

impl __atomic_base_ForceState_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: ShouldForceSampling_ForceState, __m: memory_order) {
        __cxx_atomic_store_ForceState(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_ForceState, __d, __m);
    }
}

impl __atomic_base_bool_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: bool, __m: memory_order) {
        __cxx_atomic_store_bool(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_bool, __d, __m);
    }
}

impl __atomic_base_i32_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: i32, __m: memory_order) {
        __cxx_atomic_store_i32(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_i32, __d, __m);
    }
}

impl __atomic_base_u8_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: u8, __m: memory_order) {
        __cxx_atomic_store_u8(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u8, __d, __m);
    }
}

impl __atomic_base_usize_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: usize, __m: memory_order) {
        __cxx_atomic_store_usize(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_usize, __d, __m);
    }
}

impl __Cr___atomic_base_fn_0_d1535 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: Option<unsafe fn()>, __m: memory_order) {
        __cxx_atomic_store_fn(&raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_fn_b909a, __d, __m);
    }
}

impl __atomic_base_ForceState_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> ShouldForceSampling_ForceState {
        __cxx_atomic_load_ForceState(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_ForceState,
            __m,
        )
    }
}

impl __atomic_base_HashtablezInfo_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut HashtablezInfo {
        __cxx_atomic_load_HashtablezInfo_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_HashtablezInfo_ptr,
            __m,
        )
    }
}

impl __atomic_base_bool_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> bool {
        __cxx_atomic_load_bool(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_bool, __m)
    }
}

impl __atomic_base_i32_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> i32 {
        __cxx_atomic_load_i32(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_i32, __m)
    }
}

impl __Cr___atomic_base_fn_0_cc2b2 {
    #[inline]
    pub unsafe fn load(
        this: *const Self,
        __m: memory_order,
    ) -> Option<unsafe fn(*mut optional_string, string_view, *const Cord)> {
        __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_b6c9c(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_fn_5cd89,
            __m,
        )
    }
}

impl __atomic_base_u8_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> u8 {
        __cxx_atomic_load_u8(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_u8, __m)
    }
}

impl __atomic_base_u32_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> u32 {
        __cxx_atomic_load_u32(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_u32, __m)
    }
}

impl __atomic_base_usize_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> usize {
        __cxx_atomic_load_usize(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_usize, __m)
    }
}

impl __Cr___atomic_base_fn_0_d1535 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Option<unsafe fn()> {
        __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_04468(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_fn_b909a,
            __m,
        )
    }
}

impl __Cr___atomic_base_fn_0_44251 {
    #[inline]
    pub unsafe fn load(
        this: *const Self,
        __m: memory_order,
    ) -> Option<unsafe fn(LogSeverity, *const i8, i32, *const string)> {
        __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_dff4c(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_fn_809fc,
            __m,
        )
    }
}

impl __Cr___atomic_base_fn_0_6aba9 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Option<unsafe fn(*const HashtablezInfo)> {
        __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_05a56(
            &raw mut (*(this as *mut Self)).__a_ as *const __Cr___cxx_atomic_base_impl_fn_3efbc,
            __m,
        )
    }
}

impl __atomic_base_i32_0 {
    #[inline]
    pub unsafe fn to_i32(this: *const Self) -> i32 { Self::load(this, memory_order_seq_cst) }
}

impl __atomic_base_u32_0 {
    #[inline]
    pub unsafe fn exchange(this: *mut Self, __d: u32, __m: memory_order) -> u32 {
        __cxx_atomic_exchange_u32(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u32, __d, __m)
    }
}

impl __atomic_base_HashtablezInfo_ptr_0 {
    #[inline]
    pub unsafe fn compare_exchange_weak(
        this: *mut Self,
        __e: *mut *mut HashtablezInfo,
        __d: *mut HashtablezInfo,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_weak_HashtablezInfo_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_HashtablezInfo_ptr,
            __e,
            __d,
            __s,
            __f,
        )
    }
}

impl __Cr___atomic_base_fn_0_cc2b2 {
    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut Option<unsafe fn(*mut optional_string, string_view, *const Cord)>,
        __d: Option<unsafe fn(*mut optional_string, string_view, *const Cord)>,
        __s: memory_order,
        __f: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong_fn(
            &raw mut (*this).__a_ as *mut __Cr___cxx_atomic_base_impl_fn_5cd89,
            __e,
            __d,
            __s,
            __f,
        )
    }
}

impl __atomic_base_u8_0 {
    #[inline]
    pub unsafe fn compare_exchange_strong(this: *mut Self, __e: *mut u8, __d: u8, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_strong_u8(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u8,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_u32_0 {
    #[inline]
    pub unsafe fn compare_exchange_strong(this: *mut Self, __e: *mut u32, __d: u32, __m: memory_order) -> bool {
        __cxx_atomic_compare_exchange_strong_u32(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_u32,
            __e,
            __d,
            __m,
            __m,
        )
    }
}

impl __atomic_base_usize_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_usize::new(0) } }
}

impl __atomic_base_HashtablezInfo_ptr_0 {
    #[inline]
    pub unsafe fn new(__d: *mut HashtablezInfo) -> Self {
        Self { __a_: __cxx_atomic_impl_HashtablezInfo_ptr::new(__d) }
    }
}

impl __atomic_base_bool_0 {
    #[inline]
    pub unsafe fn new_bool(__d: bool) -> Self { Self { __a_: __cxx_atomic_impl_bool::new(__d) } }
}

impl __atomic_base_i32_0 {
    #[inline]
    pub unsafe fn new_i32(__d: i32) -> Self { Self { __a_: __cxx_atomic_impl_i32::new(__d) } }
}

impl __atomic_base_isize_0 {
    #[inline]
    pub unsafe fn new(__d: isize) -> Self { Self { __a_: __cxx_atomic_impl_isize::new(__d) } }
}

impl __atomic_base_u32_0 {
    #[inline]
    pub unsafe fn new_u32(__d: u32) -> Self { Self { __a_: __cxx_atomic_impl_u32::new(__d) } }
}

impl __atomic_base_usize_0 {
    #[inline]
    pub unsafe fn new_usize(__d: usize) -> Self { Self { __a_: __cxx_atomic_impl_usize::new(__d) } }
}

impl __Cr___atomic_base_fn_0_6aba9 {
    #[inline]
    pub unsafe fn new(__d: Option<unsafe fn(*const HashtablezInfo)>) -> Self {
        Self { __a_: __Cr___cxx_atomic_impl_fn_51b4b::new(__d) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_i32_1 {
    pub base: __atomic_base_i32_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_isize_1 {
    pub base: __atomic_base_isize_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_u8_1 {
    pub base: __atomic_base_u8_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_u32_1 {
    pub base: __atomic_base_u32_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_usize_1 {
    pub base: __atomic_base_usize_0,
}

impl __atomic_base_usize_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_usize_0::new() } }
}

impl __atomic_base_i32_1 {
    #[inline]
    pub unsafe fn new_i32(__d: i32) -> Self { Self { base: __atomic_base_i32_0::new_i32(__d) } }
}

impl __atomic_base_isize_1 {
    #[inline]
    pub unsafe fn new(__d: isize) -> Self { Self { base: __atomic_base_isize_0::new(__d) } }
}

impl __atomic_base_u32_1 {
    #[inline]
    pub unsafe fn new_u32(__d: u32) -> Self { Self { base: __atomic_base_u32_0::new_u32(__d) } }
}

impl __atomic_base_usize_1 {
    #[inline]
    pub unsafe fn new_usize(__d: usize) -> Self { Self { base: __atomic_base_usize_0::new_usize(__d) } }
}

impl __atomic_base_i32_1 {
    #[inline]
    pub unsafe fn fetch_add(this: *mut Self, __op: i32, __m: memory_order) -> i32 {
        __cxx_atomic_fetch_add_i32(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_i32, __op, __m)
    }
}

impl __atomic_base_usize_1 {
    #[inline]
    pub unsafe fn fetch_add(this: *mut Self, __op: usize, __m: memory_order) -> usize {
        __cxx_atomic_fetch_add_usize(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_usize, __op, __m)
    }
}

impl __atomic_base_i32_1 {
    #[inline]
    pub unsafe fn fetch_sub(this: *mut Self, __op: i32, __m: memory_order) -> i32 {
        __cxx_atomic_fetch_sub_i32(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_i32, __op, __m)
    }
}

impl __atomic_base_usize_1 {
    #[inline]
    pub unsafe fn fetch_sub(this: *mut Self, __op: usize, __m: memory_order) -> usize {
        __cxx_atomic_fetch_sub_usize(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_usize, __op, __m)
    }

    #[inline]
    pub unsafe fn fetch_and(this: *mut Self, __op: usize, __m: memory_order) -> usize {
        __cxx_atomic_fetch_and_usize(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_usize, __op, __m)
    }

    #[inline]
    pub unsafe fn fetch_or(this: *mut Self, __op: usize, __m: memory_order) -> usize {
        __cxx_atomic_fetch_or_usize(&raw mut (*this).base.__a_ as *mut __cxx_atomic_base_impl_usize, __op, __m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_ForceState {
    pub base: __atomic_base_ForceState_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_State {
    pub base: __atomic_base_State_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_WaitState {
    pub base: __atomic_base_WaitState_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_bool {
    pub base: __atomic_base_bool_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_i32 {
    pub base: __atomic_base_i32_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_isize {
    pub base: __atomic_base_isize_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_u8 {
    pub base: __atomic_base_u8_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_u32 {
    pub base: __atomic_base_u32_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_usize {
    pub base: __atomic_base_usize_1,
}

impl atomic_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_usize_1::new() } }
}

impl atomic_bool {
    #[inline]
    pub unsafe fn new_bool(__d: bool) -> Self { Self { base: __atomic_base_bool_0::new_bool(__d) } }
}

impl atomic_i32 {
    #[inline]
    pub unsafe fn new_i32(__d: i32) -> Self { Self { base: __atomic_base_i32_1::new_i32(__d) } }
}

impl atomic_isize {
    #[inline]
    pub unsafe fn new(__d: isize) -> Self { Self { base: __atomic_base_isize_1::new(__d) } }
}

impl atomic_u32 {
    #[inline]
    pub unsafe fn new_u32(__d: u32) -> Self { Self { base: __atomic_base_u32_1::new_u32(__d) } }
}

impl atomic_usize {
    #[inline]
    pub unsafe fn new_usize(__d: usize) -> Self { Self { base: __atomic_base_usize_1::new_usize(__d) } }
}

impl atomic_bool {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: bool) -> bool {
        __atomic_base_bool_0::store(this as *mut __atomic_base_bool_0, __d, memory_order_seq_cst);
        __d
    }
}

impl atomic_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __d: i32) -> i32 {
        __atomic_base_i32_0::store(this as *mut __atomic_base_i32_0, __d, memory_order_seq_cst);
        __d
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_HashtablezInfo_ptr {
    pub base: __atomic_base_HashtablezInfo_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_CordzInfo_ptr {
    pub base: __atomic_base_CordzInfo_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_fn_1879e {
    pub base: __Cr___atomic_base_fn_0_cc2b2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_fn_12ebc {
    pub base: __Cr___atomic_base_fn_0_d1535,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_fn_b6e7c {
    pub base: __Cr___atomic_base_fn_0_44251,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_atomic_fn_a4325 {
    pub base: __Cr___atomic_base_fn_0_6aba9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_void_ptr {
    pub base: __atomic_base_void_ptr_0,
}

impl atomic_HashtablezInfo_ptr {
    #[inline]
    pub unsafe fn new(__d: *mut HashtablezInfo) -> Self { Self { base: __atomic_base_HashtablezInfo_ptr_0::new(__d) } }
}

impl __Cr_atomic_fn_a4325 {
    #[inline]
    pub unsafe fn new(__d: Option<unsafe fn(*const HashtablezInfo)>) -> Self {
        Self { base: __Cr___atomic_base_fn_0_6aba9::new(__d) }
    }
}

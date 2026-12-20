//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support/c11.h

use crate::lib::__atomic::clear_padding::{
    __atomic_cas_with_clear_padding_b353, __atomic_cas_with_clear_padding_fn_fn_Lambda_0,
    __atomic_cas_with_clear_padding_u32_u32_Lambda_0, __atomic_cas_with_clear_padding_u8_u8_Lambda_0,
    __clear_padding_if_needed_HashtablezInfo_ptr_0, __clear_padding_if_needed_bool_0, __clear_padding_if_needed_fn_0,
    __clear_padding_if_needed_i32_0, __clear_padding_if_needed_isize_0, __clear_padding_if_needed_u32_0,
    __clear_padding_if_needed_usize_0,
};
use crate::lib::__atomic::memory_order::{
    memory_order, memory_order_acq_rel, memory_order_acquire, memory_order_relaxed, memory_order_release,
};
use crate::lib::__optional::optional::optional_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::internal::thread_identity::{
    PerThreadSynch_State, ThreadIdentity_WaitState,
};
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::LogSeverity;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::cordz_info::CordzInfo;
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::{
    HashtablezInfo, ShouldForceSampling_ForceState,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_ForceState {
    pub __a_value: ShouldForceSampling_ForceState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_State {
    pub __a_value: PerThreadSynch_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_WaitState {
    pub __a_value: ThreadIdentity_WaitState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_HashtablezInfo_ptr {
    pub __a_value: *mut HashtablezInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_CordzInfo_ptr {
    pub __a_value: *mut CordzInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_bool {
    pub __a_value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_i32 {
    pub __a_value: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_isize {
    pub __a_value: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_fn_5cd89 {
    pub __a_value: Option<unsafe fn(*mut optional_string, string_view, *const Cord)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_u8 {
    pub __a_value: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_u32 {
    pub __a_value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_usize {
    pub __a_value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_fn_b909a {
    pub __a_value: Option<unsafe fn()>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_fn_809fc {
    pub __a_value: Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_fn_3efbc {
    pub __a_value: Option<unsafe fn(*const HashtablezInfo)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_void_ptr {
    pub __a_value: *mut rt::c_void,
}

impl __cxx_atomic_base_impl_HashtablezInfo_ptr {
    #[inline]
    pub unsafe fn new(mut __value: *mut HashtablezInfo) -> Self {
        Self { __a_value: *__clear_padding_if_needed_HashtablezInfo_ptr_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_bool {
    #[inline]
    pub unsafe fn new(mut __value: bool) -> Self {
        Self { __a_value: *__clear_padding_if_needed_bool_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_i32 {
    #[inline]
    pub unsafe fn new(mut __value: i32) -> Self {
        Self { __a_value: *__clear_padding_if_needed_i32_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_isize {
    #[inline]
    pub unsafe fn new(mut __value: isize) -> Self {
        Self { __a_value: *__clear_padding_if_needed_isize_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_u32 {
    #[inline]
    pub unsafe fn new(mut __value: u32) -> Self {
        Self { __a_value: *__clear_padding_if_needed_u32_0(&raw mut __value) }
    }
}

impl __cxx_atomic_base_impl_usize {
    #[inline]
    pub unsafe fn new(mut __value: usize) -> Self {
        Self { __a_value: *__clear_padding_if_needed_usize_0(&raw mut __value) }
    }
}

impl __Cr___cxx_atomic_base_impl_fn_3efbc {
    #[inline]
    pub unsafe fn new(mut __value: Option<unsafe fn(*const HashtablezInfo)>) -> Self {
        Self { __a_value: *__clear_padding_if_needed_fn_0(&raw mut __value) }
    }
}

#[inline]
pub unsafe fn __cxx_atomic_thread_fence(__order: memory_order) { rt::atomic_thread_fence(__order as i32); }

#[inline]
pub unsafe fn __cxx_atomic_signal_fence(__order: memory_order) { rt::atomic_signal_fence(__order as i32); }

pub unsafe fn __cxx_atomic_store_ForceState(
    __a: *mut __cxx_atomic_base_impl_ForceState,
    __val: ShouldForceSampling_ForceState,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_bool(__a: *mut __cxx_atomic_base_impl_bool, __val: bool, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_i32(__a: *mut __cxx_atomic_base_impl_i32, __val: i32, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_u8(__a: *mut __cxx_atomic_base_impl_u8, __val: u8, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_usize(__a: *mut __cxx_atomic_base_impl_usize, __val: usize, __order: memory_order) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_fn(
    __a: *mut __Cr___cxx_atomic_base_impl_fn_b909a,
    __val: Option<unsafe fn()>,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_load_ForceState(
    __a: *const __cxx_atomic_base_impl_ForceState,
    __order: memory_order,
) -> ShouldForceSampling_ForceState {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_HashtablezInfo_ptr(
    __a: *const __cxx_atomic_base_impl_HashtablezInfo_ptr,
    __order: memory_order,
) -> *mut HashtablezInfo {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_bool(__a: *const __cxx_atomic_base_impl_bool, __order: memory_order) -> bool {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_i32(__a: *const __cxx_atomic_base_impl_i32, __order: memory_order) -> i32 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_b6c9c(
    __a: *const __Cr___cxx_atomic_base_impl_fn_5cd89,
    __order: memory_order,
) -> Option<unsafe fn(*mut optional_string, string_view, *const Cord)> {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_u8(__a: *const __cxx_atomic_base_impl_u8, __order: memory_order) -> u8 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_u32(__a: *const __cxx_atomic_base_impl_u32, __order: memory_order) -> u32 {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_usize(__a: *const __cxx_atomic_base_impl_usize, __order: memory_order) -> usize {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_04468(
    __a: *const __Cr___cxx_atomic_base_impl_fn_b909a,
    __order: memory_order,
) -> Option<unsafe fn()> {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_dff4c(
    __a: *const __Cr___cxx_atomic_base_impl_fn_809fc,
    __order: memory_order,
) -> Option<unsafe fn(LogSeverity, *const i8, i32, *const string)> {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __Cr___cxx_atomic_load_fn___cxx_atomic_base_impl_fn_ptr_memory_order_89_05a56(
    __a: *const __Cr___cxx_atomic_base_impl_fn_3efbc,
    __order: memory_order,
) -> Option<unsafe fn(*const HashtablezInfo)> {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_exchange_u32(
    __a: *mut __cxx_atomic_base_impl_u32,
    __value: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_exchange(&raw mut (*__a).__a_value, __value, __order as i32)
}

#[inline]
pub unsafe fn __to_failure_order(__order: memory_order) -> memory_order {
    // Avoid switch statement to make this a constexpr.
    if __order == memory_order_release {
        memory_order_relaxed
    } else if __order == memory_order_acq_rel {
        memory_order_acquire
    } else {
        __order
    }
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_fn(
    __a: *mut __Cr___cxx_atomic_base_impl_fn_5cd89,
    __expected: *mut Option<unsafe fn(*mut optional_string, string_view, *const Cord)>,
    __value: Option<unsafe fn(*mut optional_string, string_view, *const Cord)>,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_fn_fn_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_fn_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_u8(
    __a: *mut __cxx_atomic_base_impl_u8,
    __expected: *mut u8,
    __value: u8,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_u8_u8_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_u8_Lambda { __a, __success, __failure },
    )
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_u32(
    __a: *mut __cxx_atomic_base_impl_u32,
    __expected: *mut u32,
    __value: u32,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_u32_u32_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_u32_Lambda { __a, __success, __failure },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_fn_Lambda {
    pub __a: *mut __Cr___cxx_atomic_base_impl_fn_5cd89,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_u32_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_u32,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_u8_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_u8,
    pub __success: memory_order,
    pub __failure: memory_order,
}

impl __cxx_atomic_compare_exchange_strong_fn_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut Option<unsafe fn(*mut optional_string, string_view, *const Cord)>,
        __value_maybe_padding_cleared: Option<unsafe fn(*mut optional_string, string_view, *const Cord)>,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_strong_u8_Lambda {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut u8, __value_maybe_padding_cleared: u8) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

impl __cxx_atomic_compare_exchange_strong_u32_Lambda {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut u32, __value_maybe_padding_cleared: u32) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

pub unsafe fn __cxx_atomic_compare_exchange_weak_HashtablezInfo_ptr(
    __a: *mut __cxx_atomic_base_impl_HashtablezInfo_ptr,
    __expected: *mut *mut HashtablezInfo,
    __value: *mut HashtablezInfo,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_b353(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_HashtablezInfo_ptr_Lambda { __a, __success, __failure },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_HashtablezInfo_ptr_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_HashtablezInfo_ptr,
    pub __success: memory_order,
    pub __failure: memory_order,
}

impl __cxx_atomic_compare_exchange_weak_HashtablezInfo_ptr_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut *mut HashtablezInfo,
        __value_maybe_padding_cleared: *mut HashtablezInfo,
    ) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

pub unsafe fn __cxx_atomic_fetch_add_i32(
    __a: *mut __cxx_atomic_base_impl_i32,
    __delta: i32,
    __order: memory_order,
) -> i32 {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_add_usize(
    __a: *mut __cxx_atomic_base_impl_usize,
    __delta: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_i32(
    __a: *mut __cxx_atomic_base_impl_i32,
    __delta: i32,
    __order: memory_order,
) -> i32 {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_usize(
    __a: *mut __cxx_atomic_base_impl_usize,
    __delta: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_usize(
    __a: *mut __cxx_atomic_base_impl_usize,
    __pattern: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_usize(
    __a: *mut __cxx_atomic_base_impl_usize,
    __pattern: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

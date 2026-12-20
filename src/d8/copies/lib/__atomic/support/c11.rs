//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support/c11.h

use crate::lib::__atomic::memory_order::memory_order;
use crate::lib::__atomic::support::c11::__to_failure_order;
use crate::src::d8::copies::lib::__atomic::clear_padding::{
    __atomic_cas_with_clear_padding_State_State_Lambda_0, __clear_padding_if_needed_State_0,
};
use crate::src::d8::d8::Worker_State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_State {
    pub __a_value: Worker_State,
}

impl __cxx_atomic_base_impl_State {
    #[inline]
    pub unsafe fn new(mut __value: Worker_State) -> Self {
        Self { __a_value: *__clear_padding_if_needed_State_0(&raw mut __value) }
    }
}

pub unsafe fn __cxx_atomic_store_State(
    __a: *mut __cxx_atomic_base_impl_State,
    __val: Worker_State,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_load_State(__a: *const __cxx_atomic_base_impl_State, __order: memory_order) -> Worker_State {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_compare_exchange_strong_State(
    __a: *mut __cxx_atomic_base_impl_State,
    __expected: *mut Worker_State,
    __value: Worker_State,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_State_State_Lambda_0(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_State_Lambda { __a, __success, __failure },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_State_Lambda {
    pub __a: *mut __cxx_atomic_base_impl_State,
    pub __success: memory_order,
    pub __failure: memory_order,
}

impl __cxx_atomic_compare_exchange_strong_State_Lambda {
    #[inline(always)]
    pub unsafe fn call(
        this: *const Self,
        __expected_or_copy: *mut Worker_State,
        __value_maybe_padding_cleared: Worker_State,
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

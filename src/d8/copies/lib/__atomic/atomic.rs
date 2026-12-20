//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::lib::__atomic::memory_order::memory_order;
use crate::src::d8::copies::lib::__atomic::support::__cxx_atomic_impl_State;
use crate::src::d8::copies::lib::__atomic::support::c11::{
    __cxx_atomic_base_impl_State, __cxx_atomic_compare_exchange_strong_State, __cxx_atomic_load_State,
    __cxx_atomic_store_State,
};
use crate::src::d8::d8::Worker_State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_State_0 {
    pub __a_: __cxx_atomic_impl_State,
}

impl __atomic_base_State_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: Worker_State, __m: memory_order) {
        __cxx_atomic_store_State(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_State, __d, __m);
    }

    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> Worker_State {
        __cxx_atomic_load_State(&raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_State, __m)
    }

    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        __e: *mut Worker_State,
        __d: Worker_State,
        __m: memory_order,
    ) -> bool {
        __cxx_atomic_compare_exchange_strong_State(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_State,
            __e,
            __d,
            __m,
            __m,
        )
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __a_: __cxx_atomic_impl_State::new(0) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_State {
    pub base: __atomic_base_State_0,
}

impl atomic_State {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __atomic_base_State_0::new() } }
}

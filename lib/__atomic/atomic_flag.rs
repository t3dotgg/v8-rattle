//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic_flag.h

use crate::lib::__atomic::memory_order::memory_order;
use crate::lib::__atomic::support::__cxx_atomic_impl_bool;
use crate::lib::__atomic::support::c11::{__cxx_atomic_base_impl_bool, __cxx_atomic_store_bool};
use crate::src::copies::lib::__atomic::support::c11::__cxx_atomic_exchange_bool;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_flag {
    pub __a_: __cxx_atomic_impl_bool,
}

impl atomic_flag {
    #[inline]
    pub unsafe fn test_and_set(this: *mut Self, __m: memory_order) -> bool {
        __cxx_atomic_exchange_bool(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_bool, true, __m)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, __m: memory_order) {
        __cxx_atomic_store_bool(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_bool, false, __m);
    }

    #[inline]
    pub unsafe fn new(__b: bool) -> Self { Self { __a_: __cxx_atomic_impl_bool::new(__b) } }
}

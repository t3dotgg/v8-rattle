//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/unique_lock.h

use crate::imports::{__Cr_lock_9ca98, __Cr_unlock_79ec7};
use crate::lib::__mutex::mutex::mutex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_lock_mutex {
    pub __m_: *mut mutex,
    pub __owns_: bool,
}

impl unique_lock_mutex {
    #[inline]
    pub unsafe fn new(__m: *mut mutex) -> Self {
        let this = Self { __m_: __m, __owns_: true };
        __Cr_lock_9ca98(this.__m_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__owns_ {
            __Cr_unlock_79ec7((*this).__m_);
        }
    }
}

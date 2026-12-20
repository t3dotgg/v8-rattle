// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/mutex

use crate::imports::{__Cr_lock_9ca98, __Cr_unlock_79ec7};
use crate::lib::__mutex::mutex::mutex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scoped_lock_mutex {
    pub __m_: *mut mutex,
}

impl rt::Destroy for scoped_lock_mutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut scoped_lock_mutex) { scoped_lock_mutex::dtor(this) }
}

impl scoped_lock_mutex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __m: *mut mutex) {
        (*this).__m_ = __m;
        __Cr_lock_9ca98((*this).__m_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unlock_79ec7((*this).__m_); }
}

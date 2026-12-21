//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/lock_guard.h, third_party/libc++/src/include/__mutex/unique_lock.h

use crate::imports::{lock_4, unlock_3};
use crate::lib::mutex::mutex;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct lock_guard {
    pub __m: Ptr<mutex>,
}

impl lock_guard {
    #[inline]
    pub unsafe fn construct(&self, __m: Ptr<mutex>) {
        self.m().__m = __m;
        lock_4(self.__m.raw());
    }

    #[inline]
    pub unsafe fn destroy(&self) { unlock_3(self.__m.raw()); }
}

impl rt::Destroy for lock_guard {
    #[inline(always)]
    unsafe fn destroy(this: *mut lock_guard) { lock_guard::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_lock {
    pub __m: Ptr<mutex>,
    pub __owns: bool,
}

impl unique_lock {
    #[inline]
    pub unsafe fn new(__m: Ptr<mutex>) -> Self {
        let this = Self { __m, __owns: true };
        lock_4(this.__m.raw());
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__owns {
            unlock_3(self.__m.raw());
        }
    }
}

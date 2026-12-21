//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/linear_congruential_engine.h

use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lce_ta {
    pub _empty: u8,
}

impl __lce_ta {
    #[inline]
    pub unsafe fn next(__x: u64) -> u64 { 48271u64.wrapping_mul(__x) % 0x7fffffff }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct minstd_rand {
    pub __x: usize,
}

impl minstd_rand {
    #[inline]
    pub unsafe fn new(__s: usize) -> Self {
        let this = Self { __x: 0 };
        this.seed(__s);
        this
    }

    #[inline]
    pub unsafe fn seed(&self, __s: usize) { self.m().__x = if __s % 0x7fffffff == 0 { 1 } else { __s % 0x7fffffff }; }

    /// generating functions
    #[inline]
    pub unsafe fn call(&self) -> usize {
        self.m().__x = __lce_ta::next(self.__x as u64) as usize;
        self.__x
    }

    #[inline]
    pub unsafe fn discard(&self, mut __z: u64) {
        while __z != 0 {
            self.call();
            __z -= 1;
        }
    }
}

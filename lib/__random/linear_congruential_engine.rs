//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/linear_congruential_engine.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lce_ta_48271_0_c56d {
    pub _empty: u8,
}

impl __lce_ta_48271_0_c56d {
    #[inline]
    pub unsafe fn next(__x: u64) -> u64 { 48271u64.wrapping_mul(__x) % 0x7fffffff }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct minstd_rand {
    pub __x_: usize,
}

impl minstd_rand {
    #[inline]
    pub unsafe fn new(__s: usize) -> Self {
        let mut this = Self { __x_: 0 };
        Self::seed(&raw mut this, __s);
        this
    }

    #[inline]
    pub unsafe fn seed(this: *mut Self, __s: usize) {
        (*this).__x_ = if __s % 0x7fffffff == 0 { 1 } else { __s % 0x7fffffff };
    }

    /// generating functions
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize {
        (*this).__x_ = __lce_ta_48271_0_c56d::next((*this).__x_ as u64) as usize;
        (*this).__x_
    }

    #[inline]
    pub unsafe fn discard(this: *mut Self, mut __z: u64) {
        while __z != 0 {
            Self::call(this);
            __z = __z.wrapping_sub(1);
        }
    }
}

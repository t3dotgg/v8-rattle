//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/mersenne_twister_engine.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct mt19937 {
    pub __x_: [usize; 624],
    pub __i_: usize,
}

impl mt19937 {
    #[inline]
    pub unsafe fn min() -> usize { 0 }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __sd: usize) { Self::seed(this, __sd); }

    #[inline]
    pub unsafe fn seed(this: *mut Self, __sd: usize) {
        (*this).__x_[0] = __sd & 0xffffffff;
        for __i in 1..624usize {
            *(&raw mut (*this).__x_ as *mut usize).add(__i) = 1812433253usize
                .wrapping_mul(
                    *(&raw mut (*this).__x_ as *mut usize).add(__i.wrapping_sub(1))
                        ^ Self::__rshift_30(*(&raw mut (*this).__x_ as *mut usize).add(__i.wrapping_sub(1))),
                )
                .wrapping_add(__i)
                & 0xffffffff;
        }
        (*this).__i_ = 0;
        Self::__update_all_states(this);
    }

    #[inline]
    pub unsafe fn __update_state_usize(this: *mut Self, __i: usize, __k: usize) {
        let j: usize = __i.wrapping_add(1) % 624;
        let mask: usize = (1 << 31) - 1;
        let yp: usize = (*(&raw mut (*this).__x_ as *mut usize).add(__i) & !mask)
            | (*(&raw mut (*this).__x_ as *mut usize).add(j) & mask);
        *(&raw mut (*this).__x_ as *mut usize).add(__i) = *(&raw mut (*this).__x_ as *mut usize).add(__k)
            ^ Self::__rshift_1(yp)
            ^ 2567483615usize.wrapping_mul(yp & 1);
    }

    #[inline]
    pub unsafe fn __update_state(this: *mut Self, __i: usize) {
        Self::__update_state_usize(this, __i, __i.wrapping_add(397) % 624);
    }

    #[inline]
    pub unsafe fn __update_all_states(this: *mut Self) {
        let mut i: usize = 0;
        // This is split into two loops to help the compiler vectorize the code
        while i != 624 - 397 {
            Self::__update_state(this, i);
            i = i.wrapping_add(1);
        }
        let mut j: usize = 0;
        while i != 624 {
            Self::__update_state_usize(this, i, j);
            i = i.wrapping_add(1);
            j = j.wrapping_add(1);
        }
    }

    // generating functions
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize {
        let val = *(&raw mut (*this).__x_ as *mut usize).add((*this).__i_);
        (*this).__i_ = (*this).__i_.wrapping_add(1);
        if (*this).__i_ == 624 {
            Self::__update_all_states(this);
            (*this).__i_ = 0;
        }
        let mut z: usize = val ^ (Self::__rshift_11(val) & 0xffffffff);
        z ^= Self::__lshift_7(z) & 2636928640;
        z ^= Self::__lshift_15(z) & 4022730752;
        z ^ Self::__rshift_18(z)
    }

    #[inline]
    pub unsafe fn __lshift_15(__x: usize) -> usize { (__x << 15) & 0xffffffff }

    #[inline]
    pub unsafe fn __lshift_7(__x: usize) -> usize { (__x << 7) & 0xffffffff }

    #[inline]
    pub unsafe fn __rshift_11(__x: usize) -> usize { __x >> 11 }

    #[inline]
    pub unsafe fn __rshift_18(__x: usize) -> usize { __x >> 18 }

    #[inline]
    pub unsafe fn __rshift_1(__x: usize) -> usize { __x >> 1 }

    #[inline]
    pub unsafe fn __rshift_30(__x: usize) -> usize { __x >> 30 }
}

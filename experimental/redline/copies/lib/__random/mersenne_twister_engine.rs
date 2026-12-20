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
pub struct mt19937_64 {
    pub __x_: [usize; 312],
    pub __i_: usize,
}

impl mt19937_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __sd: usize) { Self::seed(this, __sd); }

    #[inline]
    pub unsafe fn seed(this: *mut Self, __sd: usize) {
        (*this).__x_[0] = __sd & usize::MAX;
        for __i in 1..312usize {
            *(&raw mut (*this).__x_ as *mut usize).add(__i) = 6364136223846793005usize
                .wrapping_mul(
                    *(&raw mut (*this).__x_ as *mut usize).add(__i.wrapping_sub(1))
                        ^ Self::__rshift_62(*(&raw mut (*this).__x_ as *mut usize).add(__i.wrapping_sub(1))),
                )
                .wrapping_add(__i)
                & usize::MAX;
        }
        (*this).__i_ = 0;
        Self::__update_all_states(this);
    }

    #[inline]
    pub unsafe fn __update_state_usize(this: *mut Self, __i: usize, __k: usize) {
        let j: usize = __i.wrapping_add(1) % 312;
        let mask: usize = (1 << 31) - 1;
        let yp: usize = (*(&raw mut (*this).__x_ as *mut usize).add(__i) & !mask)
            | (*(&raw mut (*this).__x_ as *mut usize).add(j) & mask);
        *(&raw mut (*this).__x_ as *mut usize).add(__i) = *(&raw mut (*this).__x_ as *mut usize).add(__k)
            ^ Self::__rshift_1(yp)
            ^ 13043109905998158313usize.wrapping_mul(yp & 1);
    }

    #[inline]
    pub unsafe fn __update_state(this: *mut Self, __i: usize) {
        Self::__update_state_usize(this, __i, __i.wrapping_add(156) % 312);
    }

    #[inline]
    pub unsafe fn __update_all_states(this: *mut Self) {
        let mut i: usize = 0;
        // This is split into two loops to help the compiler vectorize the code
        while i != 312 - 156 {
            Self::__update_state(this, i);
            i = i.wrapping_add(1);
        }
        let mut j: usize = 0;
        while i != 312 {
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
        if (*this).__i_ == 312 {
            Self::__update_all_states(this);
            (*this).__i_ = 0;
        }
        let mut z: usize = val ^ (Self::__rshift_29(val) & 6148914691236517205);
        z ^= Self::__lshift_17(z) & 8202884508482404352;
        z ^= Self::__lshift_37(z) & 18444473444759240704;
        z ^ Self::__rshift_43(z)
    }

    #[inline]
    pub unsafe fn __lshift_17(__x: usize) -> usize { (__x << 17) & usize::MAX }

    #[inline]
    pub unsafe fn __lshift_37(__x: usize) -> usize { (__x << 37) & usize::MAX }

    #[inline]
    pub unsafe fn __rshift_1(__x: usize) -> usize { __x >> 1 }

    #[inline]
    pub unsafe fn __rshift_29(__x: usize) -> usize { __x >> 29 }

    #[inline]
    pub unsafe fn __rshift_43(__x: usize) -> usize { __x >> 43 }

    #[inline]
    pub unsafe fn __rshift_62(__x: usize) -> usize { __x >> 62 }
}

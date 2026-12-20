//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/mersenne_twister_engine.h

use crate::lib::random::MersenneTwisterEngine64;

impl MersenneTwisterEngine64 {
    #[inline]
    pub unsafe fn seed(this: *mut Self, __sd: usize) {
        (*this).__x[0] = __sd & usize::MAX;
        for __i in 1..312usize {
            *(&raw mut (*this).__x as *mut usize).add(__i) = 6364136223846793005usize
                .wrapping_mul(
                    *(&raw mut (*this).__x as *mut usize).add(__i - 1)
                        ^ Self::__rshift::<62>(*(&raw mut (*this).__x as *mut usize).add(__i - 1)),
                )
                .wrapping_add(__i)
                & usize::MAX;
        }
        (*this).__i = 0;
        Self::__update_all_states(this);
    }

    /// generating functions
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize {
        let val = *(&raw mut (*this).__x as *mut usize).add((*this).__i);
        (*this).__i = (*this).__i.wrapping_add(1);
        if (*this).__i == 312 {
            Self::__update_all_states(this);
            (*this).__i = 0;
        }
        let mut z = val ^ (Self::__rshift::<29>(val) & 6148914691236517205);
        z ^= Self::__lshift::<17>(z) & 8202884508482404352;
        z ^= Self::__lshift::<37>(z) & 18444473444759240704;
        z ^ Self::__rshift::<43>(z)
    }
}

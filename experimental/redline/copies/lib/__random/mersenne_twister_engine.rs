//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/mersenne_twister_engine.h

use crate::lib::__random::mersenne_twister_engine::mt19937_64;

impl mt19937_64 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_bebf5(this: *mut Self, __sd: usize) { Self::__Cr_seed_usize_32d98(this, __sd); }

    #[inline]
    pub unsafe fn __Cr_seed_usize_32d98(this: *mut Self, __sd: usize) {
        (*this).__x_[0] = __sd & usize::MAX;
        for __i in 1..312usize {
            *(&raw mut (*this).__x_ as *mut usize).add(__i) = 6364136223846793005usize
                .wrapping_mul(
                    *(&raw mut (*this).__x_ as *mut usize).add(__i.wrapping_sub(1))
                        ^ Self::__rshift::<62>(*(&raw mut (*this).__x_ as *mut usize).add(__i.wrapping_sub(1))),
                )
                .wrapping_add(__i)
                & usize::MAX;
        }
        (*this).__i_ = 0;
        Self::__update_all_states(this);
    }

    /// generating functions
    #[inline]
    pub unsafe fn __Cr_call_a8b78(this: *mut Self) -> usize {
        let val = *(&raw mut (*this).__x_ as *mut usize).add((*this).__i_);
        (*this).__i_ = (*this).__i_.wrapping_add(1);
        if (*this).__i_ == 312 {
            Self::__update_all_states(this);
            (*this).__i_ = 0;
        }
        let mut z = val ^ (Self::__rshift::<29>(val) & 6148914691236517205);
        z ^= Self::__Cr___lshift_usize_318_b440b::<17>(z) & 8202884508482404352;
        z ^= Self::__Cr___lshift_usize_318_b440b::<37>(z) & 18444473444759240704;
        z ^ Self::__rshift::<43>(z)
    }
}

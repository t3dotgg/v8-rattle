//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/mersenne_twister_engine.h

use crate::lib::__random::mersenne_twister_engine::mt19937;

impl mt19937 {
    #[inline]
    pub unsafe fn min() -> usize { 0 }

    #[inline]
    pub unsafe fn __Cr_ctor_usize_da44b(this: *mut Self, __sd: usize) { Self::__Cr_seed_usize_bcbe1(this, __sd); }

    #[inline]
    pub unsafe fn __Cr_seed_usize_bcbe1(this: *mut Self, __sd: usize) {
        (*this).__x_[0] = __sd & 0xffffffff;
        for __i in 1..624usize {
            *(&raw mut (*this).__x_ as *mut usize).add(__i) = 1812433253usize
                .wrapping_mul(
                    *(&raw mut (*this).__x_ as *mut usize).add(__i.wrapping_sub(1))
                        ^ Self::__rshift::<30>(*(&raw mut (*this).__x_ as *mut usize).add(__i.wrapping_sub(1))),
                )
                .wrapping_add(__i)
                & 0xffffffff;
        }
        (*this).__i_ = 0;
        Self::__update_all_states(this);
    }

    /// generating functions
    #[inline]
    pub unsafe fn __Cr_call_9d43b(this: *mut Self) -> usize {
        let val = *(&raw mut (*this).__x_ as *mut usize).add((*this).__i_);
        (*this).__i_ = (*this).__i_.wrapping_add(1);
        if (*this).__i_ == 624 {
            Self::__update_all_states(this);
            (*this).__i_ = 0;
        }
        let mut z = val ^ (Self::__rshift::<11>(val) & 0xffffffff);
        z ^= Self::__Cr___lshift_usize_318_abbbd::<7>(z) & 2636928640;
        z ^= Self::__Cr___lshift_usize_318_abbbd::<15>(z) & 4022730752;
        z ^ Self::__rshift::<18>(z)
    }
}

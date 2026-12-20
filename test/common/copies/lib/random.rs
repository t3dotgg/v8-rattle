//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/mersenne_twister_engine.h, third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::lib::random::{MersenneTwisterEngine32, __independent_bits_engine};
use crate::lib::type_traits::integral_constant;

impl MersenneTwisterEngine32 {
    #[inline]
    pub unsafe fn min() -> usize { 0 }

    #[inline]
    pub unsafe fn seed(this: *mut Self, __sd: usize) {
        (*this).__x[0] = __sd & 0xffffffff;
        for __i in 1..624usize {
            *(&raw mut (*this).__x as *mut usize).add(__i) = 1812433253usize
                .wrapping_mul(
                    *(&raw mut (*this).__x as *mut usize).add(__i - 1)
                        ^ Self::__rshift::<30>(*(&raw mut (*this).__x as *mut usize).add(__i - 1)),
                )
                .wrapping_add(__i)
                & 0xffffffff;
        }
        (*this).__i = 0;
        Self::__update_all_states(this);
    }

    /// generating functions
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize {
        let val = *(&raw mut (*this).__x as *mut usize).add((*this).__i);
        (*this).__i = (*this).__i.wrapping_add(1);
        if (*this).__i == 624 {
            Self::__update_all_states(this);
            (*this).__i = 0;
        }
        let mut z = val ^ (Self::__rshift::<11>(val) & 0xffffffff);
        z ^= Self::__lshift::<7>(z) & 2636928640;
        z ^= Self::__lshift::<15>(z) & 4022730752;
        z ^ Self::__rshift::<18>(z)
    }
}

impl __independent_bits_engine<MersenneTwisterEngine32, usize> {
    /// generating functions
    #[inline]
    pub unsafe fn call_mt19937(this: *mut Self) -> usize {
        Self::__eval_true_type(this, rt::zeroed!(integral_constant<bool>))
    }

    pub unsafe fn __eval_true_type(this: *mut Self, p1: integral_constant<bool>) -> usize {
        let w_rt: usize = 64;
        let mut sp: usize = 0;
        let mut k: usize = 0;
        while k < (*this).__n0 {
            let mut u: usize = 0;
            loop {
                u = MersenneTwisterEngine32::call((*this).__e).wrapping_sub(MersenneTwisterEngine32::min());
                if u < (*this).__y0 {
                    break;
                }
            }
            if (*this).__w0 < w_rt {
                sp = sp.wrapping_shl((*this).__w0 as u32);
            } else {
                sp = 0;
            }
            sp = sp.wrapping_add(u & (*this).__mask0);
            k += 1;
        }
        let mut k_2 = (*this).__n0;
        while k_2 < (*this).__n {
            let mut u: usize = 0;
            loop {
                u = MersenneTwisterEngine32::call((*this).__e).wrapping_sub(MersenneTwisterEngine32::min());
                if u < (*this).__y1 {
                    break;
                }
            }
            if (*this).__w0 < w_rt - 1 {
                sp = sp.wrapping_shl((*this).__w0.wrapping_add(1) as u32);
            } else {
                sp = 0;
            }
            sp = sp.wrapping_add(u & (*this).__mask1);
            k_2 += 1;
        }
        sp
    }
}

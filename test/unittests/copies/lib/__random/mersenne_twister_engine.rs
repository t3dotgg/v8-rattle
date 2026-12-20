//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/mersenne_twister_engine.h

use crate::lib::__random::seed_seq::seed_seq;
use crate::test_::common::copies::lib::__random::mersenne_twister_engine::mt19937;

impl mt19937 {
    #[inline]
    pub unsafe fn ctor_seed_seq_0(this: *mut Self, __q: *mut seed_seq) { Self::seed_seed_seq_0(this, __q); }

    #[inline]
    pub unsafe fn seed_seed_seq_0(this: *mut Self, __q: *mut seed_seq) {
        let k = (1usize + (32 - 1) / 32) as u32;
        rt::local!(ar, [u32; 624]);
        seed_seq::generate_u32_ptr(__q, ar as *mut u32, (ar as *mut u32).add(624usize.wrapping_mul(k as usize)));
        for __i in 0..624usize {
            *(&raw mut (*this).__x_ as *mut usize).add(__i) = (*(ar as *mut u32).add(__i) & 0xffffffff) as usize;
        }
        let mask: usize = (1 << 31) - 1;
        (*this).__i_ = 0;
        if ((*this).__x_[0] & !mask) == 0 {
            let mut i: usize = 1;
            while i < 624 {
                if *(&raw mut (*this).__x_ as *mut usize).add(i) != 0 {
                    break;
                }
                i = i.wrapping_add(1);
            }
            if i == 624 {
                (*this).__x_[0] = 1 << (32usize - 1);
            }
        }
        Self::__update_all_states(this);
    }
}

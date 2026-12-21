//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/mersenne_twister_engine.h, third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::lib::random::{Mt19937, __independent_bits_engine};
use crate::lib::type_traits::false_type;
use rt::{Place as _, Ptr, Text as _};

impl Mt19937 {
    #[inline]
    pub unsafe fn min() -> usize { 0 }

    #[inline]
    pub unsafe fn seed(&self, __sd: usize) {
        self.m().__x[0] = __sd & 0xffffffff;
        for __i in 1..624usize {
            *self.__x.p().cast::<usize>().add(__i).m() = 1812433253usize
                .wrapping_mul(
                    *self.__x.p().cast::<usize>().add(__i - 1)
                        ^ Self::__rshift::<30>(*self.__x.p().cast::<usize>().add(__i - 1)),
                )
                .wrapping_add(__i)
                & 0xffffffff;
        }
        self.m().__i = 0;
        self.__update_all_states();
    }

    /// generating functions
    #[inline]
    pub unsafe fn call(&self) -> usize {
        let val = *self.__x.p().cast::<usize>().add(self.__i);
        self.m().__i = self.__i.wrapping_add(1);
        if self.__i == 624 {
            self.__update_all_states();
            self.m().__i = 0;
        }
        let mut z = val ^ (Self::__rshift::<11>(val) & 0xffffffff);
        z ^= Self::__lshift::<7>(z) & 2636928640;
        z ^= Self::__lshift::<15>(z) & 4022730752;
        z ^ Self::__rshift::<18>(z)
    }
}

impl __independent_bits_engine<Mt19937, usize> {
    pub unsafe fn __eval_true_type(&self, p1: false_type) -> usize {
        let w_rt: usize = 64;
        let mut sp: usize = 0;
        let mut k: usize = 0;
        while k < self.__n0 {
            let mut u: usize = 0;
            loop {
                u = self.__e.call().wrapping_sub(Mt19937::min());
                if u < self.__y0 {
                    break;
                }
            }
            if self.__w0 < w_rt {
                sp = sp.wrapping_shl(self.__w0 as u32);
            } else {
                sp = 0;
            }
            sp = sp.wrapping_add(u & self.__mask0);
            k += 1;
        }
        let mut k_2 = self.__n0;
        while k_2 < self.__n {
            let mut u: usize = 0;
            loop {
                u = self.__e.call().wrapping_sub(Mt19937::min());
                if u < self.__y1 {
                    break;
                }
            }
            if self.__w0 < w_rt.wrapping_sub(1) {
                sp = sp.wrapping_shl(self.__w0.wrapping_add(1) as u32);
            } else {
                sp = 0;
            }
            sp = sp.wrapping_add(u & self.__mask1);
            k_2 += 1;
        }
        sp
    }
}

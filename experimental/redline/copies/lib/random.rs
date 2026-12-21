//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/mersenne_twister_engine.h, third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::lib::random::{Mt19937_64, __independent_bits_engine};
use crate::lib::type_traits::false_type;
use rt::{Place as _, Ptr, Text as _};

impl Mt19937_64 {
    #[inline]
    pub unsafe fn seed(&self, __sd: usize) {
        self.m().__x[0] = __sd & usize::MAX;
        for __i in 1..312usize {
            *self.__x.p().cast::<usize>().add(__i).m() = 6364136223846793005usize
                .wrapping_mul(
                    *self.__x.p().cast::<usize>().add(__i - 1)
                        ^ Self::__rshift::<62>(*self.__x.p().cast::<usize>().add(__i - 1)),
                )
                .wrapping_add(__i)
                & usize::MAX;
        }
        self.m().__i = 0;
        self.__update_all_states();
    }

    /// generating functions
    #[inline]
    pub unsafe fn call(&self) -> usize {
        let val = *self.__x.p().cast::<usize>().add(self.__i);
        self.m().__i = self.__i.wrapping_add(1);
        if self.__i == 312 {
            self.__update_all_states();
            self.m().__i = 0;
        }
        let mut z = val ^ (Self::__rshift::<29>(val) & 6148914691236517205);
        z ^= Self::__lshift::<17>(z) & 8202884508482404352;
        z ^= Self::__lshift::<37>(z) & 18444473444759240704;
        z ^ Self::__rshift::<43>(z)
    }
}

impl __independent_bits_engine<Mt19937_64, usize> {
    #[inline]
    pub unsafe fn __eval(&self, p1: false_type) -> usize { self.__e.call() & self.__mask0 }
}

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
pub struct mersenne_twister_engine<
    const __W: usize,
    const __N: usize,
    const __M: usize,
    const __A: usize,
    const __U: usize,
    const __D: usize,
    const __S: usize,
    const __B: usize,
    const __T: usize,
    const __C: usize,
    const __L: usize,
    const __F: usize,
> {
    pub __x_: [usize; __N],
    pub __i_: usize,
}

pub type mt19937 =
    mersenne_twister_engine<32, 624, 397, 2567483615, 11, 0xffffffff, 7, 2636928640, 15, 4022730752, 18, 1812433253>;

pub type mt19937_64 = mersenne_twister_engine<
    64,
    312,
    156,
    13043109905998158313,
    29,
    6148914691236517205,
    17,
    8202884508482404352,
    37,
    18444473444759240704,
    43,
    6364136223846793005,
>;

impl<
    const __W: usize,
    const __N: usize,
    const __M: usize,
    const __A: usize,
    const __U: usize,
    const __D: usize,
    const __S: usize,
    const __B: usize,
    const __T: usize,
    const __C: usize,
    const __L: usize,
    const __F: usize,
> mersenne_twister_engine<__W, __N, __M, __A, __U, __D, __S, __B, __T, __C, __L, __F>
{
    #[inline]
    pub unsafe fn __update_state_usize(this: *mut Self, __i: usize, __k: usize) {
        let j = __i.wrapping_add(1) % __N;
        let mask: usize = (1 << 31) - 1;
        let yp = (*(&raw mut (*this).__x_ as *mut usize).add(__i) & !mask)
            | (*(&raw mut (*this).__x_ as *mut usize).add(j) & mask);
        *(&raw mut (*this).__x_ as *mut usize).add(__i) =
            *(&raw mut (*this).__x_ as *mut usize).add(__k) ^ Self::__rshift::<1>(yp) ^ __A.wrapping_mul(yp & 1);
    }

    #[inline]
    pub unsafe fn __update_state(this: *mut Self, __i: usize) {
        Self::__update_state_usize(this, __i, __i.wrapping_add(__M) % __N);
    }

    #[inline]
    pub unsafe fn __update_all_states(this: *mut Self) {
        let mut i: usize = 0;
        // This is split into two loops to help the compiler vectorize the code
        while i != __N - __M {
            Self::__update_state(this, i);
            i = i.wrapping_add(1);
        }
        let mut j: usize = 0;
        while i != __N {
            Self::__update_state_usize(this, i, j);
            i = i.wrapping_add(1);
            j = j.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn __rshift<const N: i32>(__x: usize) -> usize { __x >> N }
}

impl mt19937 {
    #[inline]
    pub unsafe fn __Cr___lshift_usize_318_abbbd<const N: i32>(__x: usize) -> usize { (__x << N) & 0xffffffff }
}

impl mt19937_64 {
    #[inline]
    pub unsafe fn __Cr___lshift_usize_318_b440b<const N: i32>(__x: usize) -> usize { (__x << N) & usize::MAX }
}

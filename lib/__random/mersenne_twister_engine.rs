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
    const __w: usize,
    const __n: usize,
    const __m: usize,
    const __a: usize,
    const __u: usize,
    const __d: usize,
    const __s: usize,
    const __b: usize,
    const __t: usize,
    const __c: usize,
    const __l: usize,
    const __f: usize,
> {
    pub __x_: [usize; __n],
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
    const __w: usize,
    const __n: usize,
    const __m: usize,
    const __a: usize,
    const __u: usize,
    const __d: usize,
    const __s: usize,
    const __b: usize,
    const __t: usize,
    const __c: usize,
    const __l: usize,
    const __f: usize,
> mersenne_twister_engine<__w, __n, __m, __a, __u, __d, __s, __b, __t, __c, __l, __f>
{
    #[inline]
    pub unsafe fn __update_state_usize(this: *mut Self, __i: usize, __k: usize) {
        let j = __i.wrapping_add(1) % __n;
        let mask: usize = (1 << 31) - 1;
        let yp = (*(&raw mut (*this).__x_ as *mut usize).add(__i) & !mask)
            | (*(&raw mut (*this).__x_ as *mut usize).add(j) & mask);
        *(&raw mut (*this).__x_ as *mut usize).add(__i) =
            *(&raw mut (*this).__x_ as *mut usize).add(__k) ^ Self::__rshift::<1>(yp) ^ __a.wrapping_mul(yp & 1);
    }

    #[inline]
    pub unsafe fn __update_state(this: *mut Self, __i: usize) {
        Self::__update_state_usize(this, __i, __i.wrapping_add(__m) % __n);
    }

    #[inline]
    pub unsafe fn __update_all_states(this: *mut Self) {
        let mut i: usize = 0;
        // This is split into two loops to help the compiler vectorize the code
        while i != __n - __m {
            Self::__update_state(this, i);
            i = i.wrapping_add(1);
        }
        let mut j: usize = 0;
        while i != __n {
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

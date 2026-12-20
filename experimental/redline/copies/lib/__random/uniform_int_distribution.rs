//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::lib::__bit::countl::__countl_zero_usize;
use crate::lib::__random::mersenne_twister_engine::mt19937_64;
use crate::lib::__random::uniform_int_distribution::{
    __independent_bits_engine, uniform_int_distribution, uniform_int_distribution_param_type,
};
use crate::lib::__type_traits::integral_constant::integral_constant;

impl __independent_bits_engine<mt19937_64, usize> {
    /// generating functions
    #[inline]
    pub unsafe fn __Cr_call_7fe0a(this: *mut Self) -> usize {
        Self::__Cr___eval_false_type_1e03e(this, rt::zeroed!(integral_constant<bool>))
    }

    #[inline]
    pub unsafe fn __Cr___eval_false_type_1e03e(this: *mut Self, p1: integral_constant<bool>) -> usize {
        mt19937_64::__Cr_call_a8b78((*this).__e_) & (*this).__mask0_
    }
}

impl uniform_int_distribution<isize> {
    pub unsafe fn call_mt19937_64(
        this: *mut Self,
        __g: *mut mt19937_64,
        __p: *const uniform_int_distribution_param_type<isize>,
    ) -> isize {
        let rp = ((*__p).b() as usize).wrapping_sub((*__p).a() as usize).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 64;
        if rp == 0 {
            return {
                rt::local!(t_1, __independent_bits_engine<mt19937_64, usize>);
                <__independent_bits_engine<mt19937_64, usize>>::ctor(t_1, __g, dt);
                <__independent_bits_engine<mt19937_64, usize>>::__Cr_call_7fe0a(t_1) as isize
            };
        }
        let mut w = dt.wrapping_sub(__countl_zero_usize(rp) as usize).wrapping_sub(1);
        if (rp & usize::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        rt::local!(e, __independent_bits_engine<mt19937_64, usize>);
        <__independent_bits_engine<mt19937_64, usize>>::ctor(e, __g, w);
        let mut u: usize = 0;
        loop {
            u = <__independent_bits_engine<mt19937_64, usize>>::__Cr_call_7fe0a(e);
            if u < rp {
                break;
            }
        }
        (u as isize).wrapping_add((*__p).a())
    }
}

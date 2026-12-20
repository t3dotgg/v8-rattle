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
use crate::lib::__random::mersenne_twister_engine::mt19937;
use crate::lib::__random::uniform_int_distribution::{
    __independent_bits_engine, uniform_int_distribution, uniform_int_distribution_param_type,
};
use crate::lib::__type_traits::integral_constant::integral_constant;

impl __independent_bits_engine<mt19937, usize> {
    /// generating functions
    #[inline]
    pub unsafe fn __Cr_call_5359d(this: *mut Self) -> usize {
        Self::__Cr___eval_true_type_80596(this, rt::zeroed!(integral_constant<bool>))
    }

    pub unsafe fn __Cr___eval_true_type_80596(this: *mut Self, p1: integral_constant<bool>) -> usize {
        let w_rt: usize = 64;
        let mut sp: usize = 0;
        let mut k: usize = 0;
        while k < (*this).__n0_ {
            let mut u: usize = 0;
            loop {
                u = mt19937::__Cr_call_9d43b((*this).__e_).wrapping_sub(mt19937::min());
                if u < (*this).__y0_ {
                    break;
                }
            }
            if (*this).__w0_ < w_rt {
                sp = sp.wrapping_shl((*this).__w0_ as u32);
            } else {
                sp = 0;
            }
            sp = sp.wrapping_add(u & (*this).__mask0_);
            k = k.wrapping_add(1);
        }
        let mut k_2 = (*this).__n0_;
        while k_2 < (*this).__n_ {
            let mut u_2: usize = 0;
            loop {
                u_2 = mt19937::__Cr_call_9d43b((*this).__e_).wrapping_sub(mt19937::min());
                if u_2 < (*this).__y1_ {
                    break;
                }
            }
            if (*this).__w0_ < w_rt.wrapping_sub(1) {
                sp = sp.wrapping_shl((*this).__w0_.wrapping_add(1) as u32);
            } else {
                sp = 0;
            }
            sp = sp.wrapping_add(u_2 & (*this).__mask1_);
            k_2 = k_2.wrapping_add(1);
        }
        sp
    }
}

impl uniform_int_distribution<isize> {
    pub unsafe fn __Cr_call_mt19937_mt19937_ref_param_type_ref_210_88bb0(
        this: *mut Self,
        __g: *mut mt19937,
        __p: *const uniform_int_distribution_param_type<isize>,
    ) -> isize {
        let rp = ((*__p).b() as usize).wrapping_sub((*__p).a() as usize).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 64;
        if rp == 0 {
            return {
                rt::local!(t_1, __independent_bits_engine<mt19937, usize>);
                <__independent_bits_engine<mt19937, usize>>::ctor_mt19937_ref(t_1, __g, dt);
                <__independent_bits_engine<mt19937, usize>>::__Cr_call_5359d(t_1) as isize
            };
        }
        let mut w = dt.wrapping_sub(__countl_zero_usize(rp) as usize).wrapping_sub(1);
        if (rp & usize::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        rt::local!(e, __independent_bits_engine<mt19937, usize>);
        <__independent_bits_engine<mt19937, usize>>::ctor_mt19937_ref(e, __g, w);
        let mut u: usize = 0;
        loop {
            u = <__independent_bits_engine<mt19937, usize>>::__Cr_call_5359d(e);
            if u < rp {
                break;
            }
        }
        (u as isize).wrapping_add((*__p).a())
    }
}

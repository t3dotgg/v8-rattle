//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::experimental::redline::copies::lib::__random::mersenne_twister_engine::mt19937_64;
use crate::lib::__bit::countl::__Cr___countl_zero_usize_usize_26_b0cf0;
use crate::lib::__random::uniform_int_distribution::{
    uniform_int_distribution_isize, uniform_int_distribution_isize_param_type,
};
use crate::lib::__type_traits::integral_constant::false_type;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __independent_bits_engine_mt19937_64_usize {
    pub __e_: *mut mt19937_64,
    pub __w_: usize,
    pub __w0_: usize,
    pub __n_: usize,
    pub __n0_: usize,
    pub __y0_: usize,
    pub __y1_: usize,
    pub __mask0_: usize,
    pub __mask1_: usize,
}

impl __independent_bits_engine_mt19937_64_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { Self::__eval(this, rt::zeroed!(false_type)) }

    pub unsafe fn ctor(this: *mut Self, __e: *mut mt19937_64, __w: usize) {
        (*this).__e_ = __e;
        (*this).__w_ = __w;
        (*this).__n_ = ((*this).__w_ / 64).wrapping_add(((*this).__w_ % 64 != 0) as usize);
        (*this).__w0_ = rt::div((*this).__w_, (*this).__n_);
        (*this).__y0_ = 0;
        if 0usize.wrapping_sub((*this).__y0_) > rt::div((*this).__y0_, (*this).__n_) {
            (*this).__n_ = (*this).__n_.wrapping_add(1);
            (*this).__w0_ = rt::div((*this).__w_, (*this).__n_);
            if (*this).__w0_ < 64 {
                (*this).__y0_ = 0usize.wrapping_shr((*this).__w0_ as u32).wrapping_shl((*this).__w0_ as u32);
            } else {
                (*this).__y0_ = 0;
            }
        }
        (*this).__n0_ = (*this).__n_.wrapping_sub(rt::rem((*this).__w_, (*this).__n_));
        if (*this).__w0_ < 64 - 1 {
            (*this).__y1_ = 0usize
                .wrapping_shr((*this).__w0_.wrapping_add(1) as u32)
                .wrapping_shl((*this).__w0_.wrapping_add(1) as u32);
        } else {
            (*this).__y1_ = 0;
        }
        (*this).__mask0_ = if (*this).__w0_ > 0 {
            (!0i32 as usize).wrapping_shr(64usize.wrapping_sub((*this).__w0_) as u32)
        } else {
            0
        };
        (*this).__mask1_ = if (*this).__w0_ < 64 - 1 {
            (!0i32 as usize).wrapping_shr(64usize.wrapping_sub((*this).__w0_.wrapping_add(1)) as u32)
        } else {
            !0i32 as usize
        };
    }

    #[inline]
    pub unsafe fn __eval(this: *mut Self, p1: false_type) -> usize { mt19937_64::call((*this).__e_) & (*this).__mask0_ }
}

impl uniform_int_distribution_isize {
    pub unsafe fn call_mt19937_64(
        this: *mut Self,
        __g: *mut mt19937_64,
        __p: *const uniform_int_distribution_isize_param_type,
    ) -> isize {
        let rp: usize = ((*__p).b() as usize).wrapping_sub((*__p).a() as usize).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 64;
        if rp == 0 {
            return {
                let mut t_1 = rt::room!(__independent_bits_engine_mt19937_64_usize);
                __independent_bits_engine_mt19937_64_usize::ctor(&raw mut t_1, __g, dt);
                __independent_bits_engine_mt19937_64_usize::call(&raw mut t_1) as isize
            };
        }
        let mut w: usize = dt.wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0(rp) as usize).wrapping_sub(1);
        if (rp & usize::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        let mut e = rt::room!(__independent_bits_engine_mt19937_64_usize);
        __independent_bits_engine_mt19937_64_usize::ctor(&raw mut e, __g, w);
        let mut u: usize = 0;
        loop {
            u = __independent_bits_engine_mt19937_64_usize::call(&raw mut e);
            if u < rp {
                break;
            }
        }
        u.wrapping_add((*__p).a() as usize) as isize
    }
}

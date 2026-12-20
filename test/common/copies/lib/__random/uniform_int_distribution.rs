//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::lib::__bit::countl::__Cr___countl_zero_usize_usize_26_b0cf0;
use crate::lib::__random::uniform_int_distribution::{
    uniform_int_distribution_isize, uniform_int_distribution_isize_param_type,
};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::test_::common::copies::lib::__random::mersenne_twister_engine::mt19937;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __independent_bits_engine_mt19937_usize {
    pub __e_: *mut mt19937,
    pub __w_: usize,
    pub __w0_: usize,
    pub __n_: usize,
    pub __n0_: usize,
    pub __y0_: usize,
    pub __y1_: usize,
    pub __mask0_: usize,
    pub __mask1_: usize,
}

impl __independent_bits_engine_mt19937_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { Self::__eval(this, rt::zeroed!(true_type)) }

    pub unsafe fn ctor(this: *mut Self, __e: *mut mt19937, __w: usize) {
        (*this).__e_ = __e;
        (*this).__w_ = __w;
        (*this).__n_ = ((*this).__w_ / 32).wrapping_add(((*this).__w_ % 32 != 0) as usize);
        (*this).__w0_ = rt::div((*this).__w_, (*this).__n_);
        if (*this).__w0_ < 64 {
            (*this).__y0_ = 4294967296usize.wrapping_shr((*this).__w0_ as u32).wrapping_shl((*this).__w0_ as u32);
        } else {
            (*this).__y0_ = 0;
        }
        if 4294967296usize.wrapping_sub((*this).__y0_) > rt::div((*this).__y0_, (*this).__n_) {
            (*this).__n_ = (*this).__n_.wrapping_add(1);
            (*this).__w0_ = rt::div((*this).__w_, (*this).__n_);
            if (*this).__w0_ < 64 {
                (*this).__y0_ = 4294967296usize.wrapping_shr((*this).__w0_ as u32).wrapping_shl((*this).__w0_ as u32);
            } else {
                (*this).__y0_ = 0;
            }
        }
        (*this).__n0_ = (*this).__n_.wrapping_sub(rt::rem((*this).__w_, (*this).__n_));
        if (*this).__w0_ < 64 - 1 {
            (*this).__y1_ = 4294967296usize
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

    pub unsafe fn __eval(this: *mut Self, p1: true_type) -> usize {
        let w_rt: usize = 64;
        let mut sp: usize = 0;
        let mut k: usize = 0;
        while k < (*this).__n0_ {
            let mut u: usize = 0;
            loop {
                u = mt19937::call((*this).__e_).wrapping_sub(mt19937::min());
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
                u_2 = mt19937::call((*this).__e_).wrapping_sub(mt19937::min());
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

impl uniform_int_distribution_isize {
    pub unsafe fn call_mt19937(
        this: *mut Self,
        __g: *mut mt19937,
        __p: *const uniform_int_distribution_isize_param_type,
    ) -> isize {
        let rp: usize = ((*__p).b() as usize).wrapping_sub((*__p).a() as usize).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 64;
        if rp == 0 {
            return {
                let mut t_1 = rt::room!(__independent_bits_engine_mt19937_usize);
                __independent_bits_engine_mt19937_usize::ctor(&raw mut t_1, __g, dt);
                __independent_bits_engine_mt19937_usize::call(&raw mut t_1) as isize
            };
        }
        let mut w: usize = dt.wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0(rp) as usize).wrapping_sub(1);
        if (rp & usize::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        let mut e = rt::room!(__independent_bits_engine_mt19937_usize);
        __independent_bits_engine_mt19937_usize::ctor(&raw mut e, __g, w);
        let mut u: usize = 0;
        loop {
            u = __independent_bits_engine_mt19937_usize::call(&raw mut e);
            if u < rp {
                break;
            }
        }
        u.wrapping_add((*__p).a() as usize) as isize
    }
}

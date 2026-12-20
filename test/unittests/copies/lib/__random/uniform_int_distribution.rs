//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::lib::__bit::countl::{__countl_zero, __countl_zero_usize};
use crate::lib::__random::mersenne_twister_engine::mt19937;
use crate::lib::__random::uniform_int_distribution::{
    __independent_bits_engine, __independent_bits_engine_RandomNumberGenerator_usize,
    __independent_bits_engine_mt19937_u32, uniform_int_distribution, uniform_int_distribution_param_type,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;

impl __independent_bits_engine<BitGenRef, usize> {
    /// generating functions
    #[inline]
    pub unsafe fn __Cr_call_edb16(this: *mut Self) -> usize {
        Self::__Cr___eval_false_type_76d9c(this, rt::zeroed!(integral_constant<bool>))
    }

    #[inline]
    pub unsafe fn __Cr___eval_false_type_76d9c(this: *mut Self, p1: integral_constant<bool>) -> usize {
        BitGenRef::call((*this).__e_) & (*this).__mask0_
    }
}

impl __independent_bits_engine_mt19937_u32 {
    #[inline]
    pub unsafe fn __Cr_call_67e1c(this: *mut Self) -> u32 {
        Self::__Cr___eval_true_type_ace4d(this, rt::zeroed!(integral_constant<bool>))
    }

    pub unsafe fn __Cr___eval_true_type_ace4d(this: *mut Self, p1: integral_constant<bool>) -> u32 {
        let w_rt: usize = 32;
        let mut sp: u32 = 0;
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
            sp = (sp as usize).wrapping_add(u & (*this).__mask0_) as u32;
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
            sp = (sp as usize).wrapping_add(u_2 & (*this).__mask1_) as u32;
            k_2 = k_2.wrapping_add(1);
        }
        sp
    }
}

impl __independent_bits_engine_RandomNumberGenerator_usize {
    #[inline]
    pub unsafe fn __Cr_call_070cc(this: *mut Self) -> usize {
        Self::__Cr___eval_true_type_21ed4(this, rt::zeroed!(integral_constant<bool>))
    }

    /// constructors and seeding functions
    pub unsafe fn ctor_RandomNumberGenerator_ref(this: *mut Self, __e: *mut RandomNumberGenerator, __w: usize) {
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
        (*this).__mask0_ =
            if (*this).__w0_ > 0 { (!0u32).wrapping_shr(32usize.wrapping_sub((*this).__w0_) as u32) } else { 0 };
        (*this).__mask1_ = if (*this).__w0_ < 32 - 1 {
            (!0u32).wrapping_shr(32usize.wrapping_sub((*this).__w0_.wrapping_add(1)) as u32)
        } else {
            !0
        };
    }

    pub unsafe fn __Cr___eval_true_type_21ed4(this: *mut Self, p1: integral_constant<bool>) -> usize {
        let w_rt: usize = 64;
        let mut sp: usize = 0;
        let mut k: usize = 0;
        while k < (*this).__n0_ {
            let mut u: u32 = 0;
            loop {
                u = RandomNumberGenerator::call((*this).__e_).wrapping_sub(RandomNumberGenerator::min());
                if (u as usize) < (*this).__y0_ {
                    break;
                }
            }
            if (*this).__w0_ < w_rt {
                sp = sp.wrapping_shl((*this).__w0_ as u32);
            } else {
                sp = 0;
            }
            sp = sp.wrapping_add((u & (*this).__mask0_) as usize);
            k = k.wrapping_add(1);
        }
        let mut k_2 = (*this).__n0_;
        while k_2 < (*this).__n_ {
            let mut u_2: u32 = 0;
            loop {
                u_2 = RandomNumberGenerator::call((*this).__e_).wrapping_sub(RandomNumberGenerator::min());
                if (u_2 as usize) < (*this).__y1_ {
                    break;
                }
            }
            if (*this).__w0_ < w_rt.wrapping_sub(1) {
                sp = sp.wrapping_shl((*this).__w0_.wrapping_add(1) as u32);
            } else {
                sp = 0;
            }
            sp = sp.wrapping_add((u_2 & (*this).__mask1_) as usize);
            k_2 = k_2.wrapping_add(1);
        }
        sp
    }
}

impl uniform_int_distribution<i32> {
    /// generating functions
    #[inline]
    pub unsafe fn call_mt19937(this: *mut Self, __g: *mut mt19937) -> i32 {
        Self::__Cr_call_mt19937_mt19937_ref_param_type_ref_210_219a0(this, __g, &raw const (*this).__p_)
    }

    pub unsafe fn __Cr_call_mt19937_mt19937_ref_param_type_ref_210_219a0(
        this: *mut Self,
        __g: *mut mt19937,
        __p: *const uniform_int_distribution_param_type<i32>,
    ) -> i32 {
        let rp = ((*__p).b() as u32).wrapping_sub((*__p).a() as u32).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 32;
        if rp == 0 {
            return {
                rt::local!(t_1, __independent_bits_engine_mt19937_u32);
                __independent_bits_engine_mt19937_u32::ctor_mt19937_ref(t_1, __g, dt);
                __independent_bits_engine_mt19937_u32::__Cr_call_67e1c(t_1) as i32
            };
        }
        let mut w = dt.wrapping_sub(__countl_zero(rp) as usize).wrapping_sub(1);
        if (rp & u32::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        rt::local!(e, __independent_bits_engine_mt19937_u32);
        __independent_bits_engine_mt19937_u32::ctor_mt19937_ref(e, __g, w);
        let mut u: u32 = 0;
        loop {
            u = __independent_bits_engine_mt19937_u32::__Cr_call_67e1c(e);
            if u < rp {
                break;
            }
        }
        (u as i32).wrapping_add((*__p).a())
    }
}

impl uniform_int_distribution<isize> {
    pub unsafe fn call_BitGenRef(
        this: *mut Self,
        __g: *mut BitGenRef,
        __p: *const uniform_int_distribution_param_type<isize>,
    ) -> isize {
        let rp = ((*__p).b() as usize).wrapping_sub((*__p).a() as usize).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 64;
        if rp == 0 {
            return {
                rt::local!(t_1, __independent_bits_engine<BitGenRef, usize>);
                <__independent_bits_engine<BitGenRef, usize>>::ctor(t_1, __g, dt);
                <__independent_bits_engine<BitGenRef, usize>>::__Cr_call_edb16(t_1) as isize
            };
        }
        let mut w = dt.wrapping_sub(__countl_zero_usize(rp) as usize).wrapping_sub(1);
        if (rp & usize::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        rt::local!(e, __independent_bits_engine<BitGenRef, usize>);
        <__independent_bits_engine<BitGenRef, usize>>::ctor(e, __g, w);
        let mut u: usize = 0;
        loop {
            u = <__independent_bits_engine<BitGenRef, usize>>::__Cr_call_edb16(e);
            if u < rp {
                break;
            }
        }
        (u as isize).wrapping_add((*__p).a())
    }

    pub unsafe fn call_RandomNumberGenerator(
        this: *mut Self,
        __g: *mut RandomNumberGenerator,
        __p: *const uniform_int_distribution_param_type<isize>,
    ) -> isize {
        let rp = ((*__p).b() as usize).wrapping_sub((*__p).a() as usize).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 64;
        if rp == 0 {
            return {
                rt::local!(t_1, __independent_bits_engine_RandomNumberGenerator_usize);
                __independent_bits_engine_RandomNumberGenerator_usize::ctor_RandomNumberGenerator_ref(t_1, __g, dt);
                __independent_bits_engine_RandomNumberGenerator_usize::__Cr_call_070cc(t_1) as isize
            };
        }
        let mut w = dt.wrapping_sub(__countl_zero_usize(rp) as usize).wrapping_sub(1);
        if (rp & usize::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        rt::local!(e, __independent_bits_engine_RandomNumberGenerator_usize);
        __independent_bits_engine_RandomNumberGenerator_usize::ctor_RandomNumberGenerator_ref(e, __g, w);
        let mut u: usize = 0;
        loop {
            u = __independent_bits_engine_RandomNumberGenerator_usize::__Cr_call_070cc(e);
            if u < rp {
                break;
            }
        }
        (u as isize).wrapping_add((*__p).a())
    }
}

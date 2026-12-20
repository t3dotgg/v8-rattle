//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::lib::__bit::countl::{__Cr___countl_zero_u32_u32_26_4a4fe, __Cr___countl_zero_usize_usize_26_b0cf0};
use crate::lib::__random::uniform_int_distribution::{
    uniform_int_distribution_isize, uniform_int_distribution_isize_param_type,
};
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::test_::common::copies::lib::__random::mersenne_twister_engine::mt19937;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __independent_bits_engine_BitGenRef_usize {
    pub __e_: *mut BitGenRef,
    pub __w_: usize,
    pub __w0_: usize,
    pub __n_: usize,
    pub __n0_: usize,
    pub __y0_: usize,
    pub __y1_: usize,
    pub __mask0_: usize,
    pub __mask1_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __independent_bits_engine_mt19937_u32 {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __independent_bits_engine_RandomNumberGenerator_usize {
    pub __e_: *mut RandomNumberGenerator,
    pub __w_: usize,
    pub __w0_: usize,
    pub __n_: usize,
    pub __n0_: usize,
    pub __y0_: usize,
    pub __y1_: usize,
    pub __mask0_: u32,
    pub __mask1_: u32,
}

impl __independent_bits_engine_BitGenRef_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { Self::__eval(this, rt::zeroed!(false_type)) }
}

impl __independent_bits_engine_mt19937_u32 {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> u32 { Self::__eval(this, rt::zeroed!(true_type)) }
}

impl __independent_bits_engine_RandomNumberGenerator_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { Self::__eval(this, rt::zeroed!(true_type)) }
}

impl __independent_bits_engine_BitGenRef_usize {
    pub unsafe fn ctor(this: *mut Self, __e: *mut BitGenRef, __w: usize) {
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
}

impl __independent_bits_engine_mt19937_u32 {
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
}

impl __independent_bits_engine_RandomNumberGenerator_usize {
    pub unsafe fn ctor(this: *mut Self, __e: *mut RandomNumberGenerator, __w: usize) {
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
            if (*this).__w0_ > 0 { (!0i32 as u32).wrapping_shr(32usize.wrapping_sub((*this).__w0_) as u32) } else { 0 };
        (*this).__mask1_ = if (*this).__w0_ < 32 - 1 {
            (!0i32 as u32).wrapping_shr(32usize.wrapping_sub((*this).__w0_.wrapping_add(1)) as u32)
        } else {
            !0i32 as u32
        };
    }
}

impl __independent_bits_engine_BitGenRef_usize {
    #[inline]
    pub unsafe fn __eval(this: *mut Self, p1: false_type) -> usize { BitGenRef::call((*this).__e_) & (*this).__mask0_ }
}

impl __independent_bits_engine_mt19937_u32 {
    pub unsafe fn __eval(this: *mut Self, p1: true_type) -> u32 {
        let w_rt: usize = 32;
        let mut sp: u32 = 0;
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
            sp = (sp as usize).wrapping_add(u & (*this).__mask0_) as u32;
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
            sp = (sp as usize).wrapping_add(u_2 & (*this).__mask1_) as u32;
            k_2 = k_2.wrapping_add(1);
        }
        sp
    }
}

impl __independent_bits_engine_RandomNumberGenerator_usize {
    pub unsafe fn __eval(this: *mut Self, p1: true_type) -> usize {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution {
    pub __p_: uniform_int_distribution_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_param_type {
    pub __a_: i32,
    pub __b_: i32,
}

impl uniform_int_distribution_param_type {
    #[inline]
    pub unsafe fn new(__a: i32, __b: i32) -> Self { Self { __a_: __a, __b_: __b } }

    #[inline]
    pub unsafe fn a(self) -> i32 { self.__a_ }

    #[inline]
    pub unsafe fn b(self) -> i32 { self.__b_ }
}

impl uniform_int_distribution {
    #[inline]
    pub unsafe fn new(__a: i32, __b: i32) -> Self { Self { __p_: uniform_int_distribution_param_type::new(__a, __b) } }

    // generating functions
    #[inline]
    pub unsafe fn call_mt19937(this: *mut Self, __g: *mut mt19937) -> i32 {
        Self::call_mt19937_param_type_ref(this, __g, &raw const (*this).__p_)
    }

    pub unsafe fn call_mt19937_param_type_ref(
        this: *mut Self,
        __g: *mut mt19937,
        __p: *const uniform_int_distribution_param_type,
    ) -> i32 {
        let rp: u32 = ((*__p).b() as u32).wrapping_sub((*__p).a() as u32).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 32;
        if rp == 0 {
            return {
                let mut t_1 = rt::room!(__independent_bits_engine_mt19937_u32);
                __independent_bits_engine_mt19937_u32::ctor(&raw mut t_1, __g, dt);
                __independent_bits_engine_mt19937_u32::call(&raw mut t_1) as i32
            };
        }
        let mut w: usize = dt.wrapping_sub(__Cr___countl_zero_u32_u32_26_4a4fe(rp) as usize).wrapping_sub(1);
        if (rp & u32::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        let mut e = rt::room!(__independent_bits_engine_mt19937_u32);
        __independent_bits_engine_mt19937_u32::ctor(&raw mut e, __g, w);
        let mut u: u32 = 0;
        loop {
            u = __independent_bits_engine_mt19937_u32::call(&raw mut e);
            if u < rp {
                break;
            }
        }
        u.wrapping_add((*__p).a() as u32) as i32
    }
}

impl uniform_int_distribution_isize {
    pub unsafe fn call_BitGenRef(
        this: *mut Self,
        __g: *mut BitGenRef,
        __p: *const uniform_int_distribution_isize_param_type,
    ) -> isize {
        let rp: usize = ((*__p).b() as usize).wrapping_sub((*__p).a() as usize).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 64;
        if rp == 0 {
            return {
                let mut t_1 = rt::room!(__independent_bits_engine_BitGenRef_usize);
                __independent_bits_engine_BitGenRef_usize::ctor(&raw mut t_1, __g, dt);
                __independent_bits_engine_BitGenRef_usize::call(&raw mut t_1) as isize
            };
        }
        let mut w: usize = dt.wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0(rp) as usize).wrapping_sub(1);
        if (rp & usize::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        let mut e = rt::room!(__independent_bits_engine_BitGenRef_usize);
        __independent_bits_engine_BitGenRef_usize::ctor(&raw mut e, __g, w);
        let mut u: usize = 0;
        loop {
            u = __independent_bits_engine_BitGenRef_usize::call(&raw mut e);
            if u < rp {
                break;
            }
        }
        u.wrapping_add((*__p).a() as usize) as isize
    }

    pub unsafe fn call_RandomNumberGenerator(
        this: *mut Self,
        __g: *mut RandomNumberGenerator,
        __p: *const uniform_int_distribution_isize_param_type,
    ) -> isize {
        let rp: usize = ((*__p).b() as usize).wrapping_sub((*__p).a() as usize).wrapping_add(1);
        if rp == 1 {
            return (*__p).a();
        }
        let dt: usize = 64;
        if rp == 0 {
            return {
                let mut t_1 = rt::room!(__independent_bits_engine_RandomNumberGenerator_usize);
                __independent_bits_engine_RandomNumberGenerator_usize::ctor(&raw mut t_1, __g, dt);
                __independent_bits_engine_RandomNumberGenerator_usize::call(&raw mut t_1) as isize
            };
        }
        let mut w: usize = dt.wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0(rp) as usize).wrapping_sub(1);
        if (rp & usize::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        let mut e = rt::room!(__independent_bits_engine_RandomNumberGenerator_usize);
        __independent_bits_engine_RandomNumberGenerator_usize::ctor(&raw mut e, __g, w);
        let mut u: usize = 0;
        loop {
            u = __independent_bits_engine_RandomNumberGenerator_usize::call(&raw mut e);
            if u < rp {
                break;
            }
        }
        u.wrapping_add((*__p).a() as usize) as isize
    }
}

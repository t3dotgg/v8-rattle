//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::lib::__random::mersenne_twister_engine::{mt19937, mt19937_64};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __independent_bits_engine<_Engine, _UIntType, T> {
    pub __e_: *mut _Engine,
    pub __w_: usize,
    pub __w0_: usize,
    pub __n_: usize,
    pub __n0_: usize,
    pub __y0_: usize,
    pub __y1_: usize,
    pub __mask0_: T,
    pub __mask1_: T,
    pub _of: std::marker::PhantomData<_UIntType>,
}

#[cfg(feature = "unittests")]
pub type __independent_bits_engine_BitGenRef_usize = __independent_bits_engine<BitGenRef, usize, usize>;

pub type __independent_bits_engine_mt19937_u32 = __independent_bits_engine<mt19937, u32, usize>;

pub type __independent_bits_engine_mt19937_usize = __independent_bits_engine<mt19937, usize, usize>;

pub type __independent_bits_engine_mt19937_64_usize = __independent_bits_engine<mt19937_64, usize, usize>;

pub type __independent_bits_engine_RandomNumberGenerator_usize =
    __independent_bits_engine<RandomNumberGenerator, usize, u32>;

impl<_Engine: Copy> __independent_bits_engine<_Engine, usize, usize> {
    /// constructors and seeding functions
    pub unsafe fn ctor(this: *mut Self, __e: *mut _Engine, __w: usize) {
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

impl<_UIntType: Copy> __independent_bits_engine<mt19937, _UIntType, usize> {
    pub unsafe fn ctor_mt19937_ref(this: *mut Self, __e: *mut mt19937, __w: usize) {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution<_IntType> {
    pub __p_: uniform_int_distribution_param_type<_IntType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_param_type<_IntType> {
    pub __a_: _IntType,
    pub __b_: _IntType,
}

impl<_IntType: Copy> uniform_int_distribution_param_type<_IntType> {
    #[inline]
    pub unsafe fn new(__a: _IntType, __b: _IntType) -> Self { Self { __a_: __a, __b_: __b } }

    #[inline]
    pub unsafe fn a(self) -> _IntType { self.__a_ }

    #[inline]
    pub unsafe fn b(self) -> _IntType { self.__b_ }
}

impl uniform_int_distribution<isize> {
    // constructors and reset functions

    #[inline]
    pub unsafe fn new() -> Self { Self::new_T(0, isize::MAX) }
}

impl<_IntType: Copy> uniform_int_distribution<_IntType> {
    #[inline]
    pub unsafe fn new_T(__a: _IntType, __b: _IntType) -> Self {
        Self { __p_: uniform_int_distribution_param_type::<_IntType>::new(__a, __b) }
    }
}

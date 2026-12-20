// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/random/exponential_distribution.h

use crate::imports::log1p;
use crate::lib::math;
use crate::lib::absl::random::internal::fast_uniform_bits::{FastUniformBits, GENERATE_ITERS, GENERATE_SHIFT};
use crate::lib::absl::random::internal::generate_real::{
    generate_real_from_bits_generate_negative_tag_f32, generate_real_from_bits_generate_negative_tag_f64,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

/// absl::exponential_distribution:
/// Generates a number conforming to an exponential distribution and is
/// equivalent to the standard [rand.dist.pois.exp] distribution.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct exponential_distribution<RealType> {
    pub param: exponential_distribution_param_type<RealType>,
    pub fast_u64: FastUniformBits<usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct exponential_distribution_param_type<RealType> {
    pub lambda: RealType,
    pub neg_inv_lambda: RealType,
}

impl exponential_distribution_param_type<f64> {
    #[inline]
    pub unsafe fn new(lambda: f64) -> Self {
        let mut this = Self { lambda, neg_inv_lambda: 0.0 };
        this.neg_inv_lambda = -1.0 / this.lambda;
        this
    }
}

impl exponential_distribution_param_type<f32> {
    #[inline]
    pub unsafe fn new(lambda: f32) -> Self {
        let mut this = Self { lambda, neg_inv_lambda: 0.0 };
        this.neg_inv_lambda = -1.0 / this.lambda;
        this
    }
}

impl<RealType: Copy> exponential_distribution<RealType> {
    #[inline]
    pub unsafe fn new(lambda: RealType) -> Self
    where
        exponential_distribution_param_type<RealType>: New<RealType>,
    {
        Self {
            param: <exponential_distribution_param_type<RealType> as New<RealType>>::new(lambda),
            fast_u64: rt::room!(FastUniformBits<usize>),
        }
    }

    /// Generating functions
    #[inline]
    pub unsafe fn call(this: *mut Self, g: *mut FuzzingMockStream) -> RealType
    where
        Self: Call<RealType>,
    {
        // NOLINT(runtime/references)
        <Self as Call<RealType>>::call(this, g, &raw const (*this).param)
    }
}

pub trait New<RealType>: Sized {
    unsafe fn new(lambda: RealType) -> Self;
}

impl New<f64> for exponential_distribution_param_type<f64> {
    #[inline(always)]
    unsafe fn new(lambda: f64) -> Self { exponential_distribution_param_type::<f64>::new(lambda) }
}

impl New<f32> for exponential_distribution_param_type<f32> {
    #[inline(always)]
    unsafe fn new(lambda: f32) -> Self { exponential_distribution_param_type::<f32>::new(lambda) }
}

pub trait Call<RealType>: Sized {
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const exponential_distribution_param_type<RealType>,
    ) -> RealType;
}

impl exponential_distribution<f64> {
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const exponential_distribution_param_type<f64>,
    ) -> f64 {
        let u = generate_real_from_bits_generate_negative_tag_f64(
            FastUniformBits::<usize>::call::<FuzzingMockStream, { GENERATE_ITERS }, { GENERATE_SHIFT }>(
                &raw mut (*this).fast_u64,
                g,
            ),
            0,
        ); // U(-1, 0)
        // log1p(-x) is mathematically equivalent to log(1 - x) but has more
        // accuracy for x near zero.
        (*p).neg_inv_lambda * log1p(u)
    }
}

impl exponential_distribution<f32> {
    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const exponential_distribution_param_type<f32>,
    ) -> f32 {
        let u = generate_real_from_bits_generate_negative_tag_f32(
            FastUniformBits::<usize>::call::<FuzzingMockStream, { GENERATE_ITERS }, { GENERATE_SHIFT }>(
                &raw mut (*this).fast_u64,
                g,
            ),
            0,
        ); // U(-1, 0)
        // log1p(-x) is mathematically equivalent to log(1 - x) but has more
        // accuracy for x near zero.
        (*p).neg_inv_lambda * math::log1p(u)
    }
}

impl Call<f64> for exponential_distribution<f64> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const exponential_distribution_param_type<f64>,
    ) -> f64 {
        exponential_distribution::<f64>::call_with_p(this, g, p)
    }
}

impl Call<f32> for exponential_distribution<f32> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const exponential_distribution_param_type<f32>,
    ) -> f32 {
        exponential_distribution::<f32>::call_with_p(this, g, p)
    }
}

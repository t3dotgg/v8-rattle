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
use crate::lib::third_party::abseil_cpp::absl::random::internal::fast_uniform_bits::FastUniformBits;
use crate::lib::third_party::abseil_cpp::absl::random::internal::generate_real::{
    GenerateRealFromBits_f32_GenerateNegativeTag_0, GenerateRealFromBits_f64_GenerateNegativeTag_0,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

// absl::exponential_distribution:
// Generates a number conforming to an exponential distribution and is
// equivalent to the standard [rand.dist.pois.exp] distribution.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct exponential_distribution {
    pub param_: exponential_distribution_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct exponential_distribution_f32 {
    pub param_: exponential_distribution_f32_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct exponential_distribution_param_type {
    pub lambda_: f64,
    pub neg_inv_lambda_: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct exponential_distribution_f32_param_type {
    pub lambda_: f32,
    pub neg_inv_lambda_: f32,
}

impl exponential_distribution_param_type {
    #[inline]
    pub unsafe fn new(lambda: f64) -> Self {
        let mut this = Self { lambda_: lambda, neg_inv_lambda_: 0.0 };
        this.neg_inv_lambda_ = -1.0 / this.lambda_;
        this
    }
}

impl exponential_distribution_f32_param_type {
    #[inline]
    pub unsafe fn new(lambda: f32) -> Self {
        let mut this = Self { lambda_: lambda, neg_inv_lambda_: 0.0 };
        this.neg_inv_lambda_ = -1.0 / this.lambda_;
        this
    }
}

impl exponential_distribution {
    #[inline]
    pub unsafe fn new(lambda: f64) -> Self {
        Self { param_: exponential_distribution_param_type::new(lambda), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl exponential_distribution_f32 {
    #[inline]
    pub unsafe fn new(lambda: f32) -> Self {
        Self { param_: exponential_distribution_f32_param_type::new(lambda), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl exponential_distribution {
    // Generating functions
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> f64 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl exponential_distribution_f32 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> f32 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl exponential_distribution {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const exponential_distribution_param_type,
    ) -> f64 {
        let u = GenerateRealFromBits_f64_GenerateNegativeTag_0(
            FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
            0,
        );
        // log1p(-x) is mathematically equivalent to log(1 - x) but has more
        // accuracy for x near zero.
        (*p).neg_inv_lambda_ * log1p(u)
    }
}

impl exponential_distribution_f32 {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const exponential_distribution_f32_param_type,
    ) -> f32 {
        let u = GenerateRealFromBits_f32_GenerateNegativeTag_0(
            FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
            0,
        );
        // log1p(-x) is mathematically equivalent to log(1 - x) but has more
        // accuracy for x near zero.
        (*p).neg_inv_lambda_ * crate::lib::__math::logarithms::log1p(u)
    }
}

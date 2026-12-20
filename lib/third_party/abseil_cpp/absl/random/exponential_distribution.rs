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

/// absl::exponential_distribution:
/// Generates a number conforming to an exponential distribution and is
/// equivalent to the standard [rand.dist.pois.exp] distribution.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct exponential_distribution<RealType> {
    pub param_: exponential_distribution_param_type<RealType>,
    pub fast_u64_: FastUniformBits<usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct exponential_distribution_param_type<RealType> {
    pub lambda_: RealType,
    pub neg_inv_lambda_: RealType,
}

impl exponential_distribution_param_type<f64> {
    #[inline]
    pub unsafe fn new_f64(lambda: f64) -> Self {
        let mut this = Self { lambda_: lambda, neg_inv_lambda_: 0.0 };
        this.neg_inv_lambda_ = -1.0 / this.lambda_;
        this
    }
}

impl exponential_distribution_param_type<f32> {
    #[inline]
    pub unsafe fn new(lambda: f32) -> Self {
        let mut this = Self { lambda_: lambda, neg_inv_lambda_: 0.0 };
        this.neg_inv_lambda_ = -1.0 / this.lambda_;
        this
    }
}

impl exponential_distribution<f64> {
    #[inline]
    pub unsafe fn new_f64(lambda: f64) -> Self {
        Self {
            param_: exponential_distribution_param_type::<f64>::new_f64(lambda),
            fast_u64_: rt::room!(FastUniformBits<usize>),
        }
    }

    /// Generating functions
    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_84_7a4d8(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> f64 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_123_70030(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_123_70030(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const exponential_distribution_param_type<f64>,
    ) -> f64 {
        let u = GenerateRealFromBits_f64_GenerateNegativeTag_0(
            FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                &raw mut (*this).fast_u64_,
                g,
            ),
            0,
        ); // U(-1, 0)
        // log1p(-x) is mathematically equivalent to log(1 - x) but has more
        // accuracy for x near zero.
        (*p).neg_inv_lambda_ * log1p(u)
    }
}

impl exponential_distribution<f32> {
    #[inline]
    pub unsafe fn new(lambda: f32) -> Self {
        Self {
            param_: exponential_distribution_param_type::<f32>::new(lambda),
            fast_u64_: rt::room!(FastUniformBits<usize>),
        }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_84_5d415(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> f32 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_123_2190d(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_123_2190d(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const exponential_distribution_param_type<f32>,
    ) -> f32 {
        let u = GenerateRealFromBits_f32_GenerateNegativeTag_0(
            FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                &raw mut (*this).fast_u64_,
                g,
            ),
            0,
        ); // U(-1, 0)
        // log1p(-x) is mathematically equivalent to log(1 - x) but has more
        // accuracy for x near zero.
        (*p).neg_inv_lambda_ * crate::lib::__math::logarithms::log1p(u)
    }
}

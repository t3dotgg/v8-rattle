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
// -----------------------------------------------------------------------------
// File: uniform_real_distribution.h
// -----------------------------------------------------------------------------
//
// This header defines a class for representing a uniform floating-point
// distribution over a half-open interval [a,b). You use this distribution in
// combination with an Abseil random bit generator to produce random values
// according to the rules of the distribution.
//
// `absl::uniform_real_distribution` is a drop-in replacement for the C++11
// `std::uniform_real_distribution` [rand.dist.uni.real] but is considerably
// faster than the libstdc++ implementation.
//
// Note: the standard-library version may occasionally return `1.0` when
// default-initialized. See https://bugs.llvm.org//show_bug.cgi?id=18767
// `absl::uniform_real_distribution` does not exhibit this behavior.
//
// From third_party/abseil-cpp/absl/random/uniform_real_distribution.h

use crate::lib::__math::traits::{isfinite, isfinite_f64};
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::internal::fast_uniform_bits::FastUniformBits;
use crate::lib::third_party::abseil_cpp::absl::random::internal::generate_real::{
    GenerateRealFromBits_f32_GeneratePositiveTag_1, GenerateRealFromBits_f64_GeneratePositiveTag_1,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

/// absl::uniform_real_distribution<T>
///
/// This distribution produces random floating-point values uniformly distributed
/// over the half-open interval [a, b).
///
/// Example:
///
///   absl::BitGen gen;
///
///   // Use the distribution to produce a value between 0.0 (inclusive)
///   // and 1.0 (exclusive).
///   double value = absl::uniform_real_distribution<double>(0, 1)(gen);
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_real_distribution<RealType> {
    pub param_: uniform_real_distribution_param_type<RealType>,
    pub fast_u64_: FastUniformBits<usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_real_distribution_param_type<RealType> {
    pub lo_: RealType,
    pub hi_: RealType,
    pub range_: RealType,
}

impl uniform_real_distribution_param_type<f64> {
    #[inline]
    pub unsafe fn new_f64(lo: f64, hi: f64) -> Self {
        // [rand.dist.uni.real] preconditions 2 & 3
        // NOTE: For integral types, we can promote the range to an unsigned type,
        // which gives full width of the range. However for real (fp) types, this
        // is not possible, so value generation cannot use the full range of the
        // real type.
        Self { lo_: lo, hi_: hi, range_: hi - lo }
    }

    #[inline]
    pub unsafe fn absl_a_const_e61c9(this: *const Self) -> f64 { (*this).lo_ }

    #[inline]
    pub unsafe fn absl_b_const_448fd(this: *const Self) -> f64 { (*this).hi_ }
}

impl uniform_real_distribution_param_type<f32> {
    #[inline]
    pub unsafe fn new(lo: f32, hi: f32) -> Self {
        // [rand.dist.uni.real] preconditions 2 & 3
        // NOTE: For integral types, we can promote the range to an unsigned type,
        // which gives full width of the range. However for real (fp) types, this
        // is not possible, so value generation cannot use the full range of the
        // real type.
        Self { lo_: lo, hi_: hi, range_: hi - lo }
    }

    #[inline]
    pub unsafe fn absl_a_const_da796(self) -> f32 { self.lo_ }

    #[inline]
    pub unsafe fn absl_b_const_29eec(self) -> f32 { self.hi_ }
}

impl uniform_real_distribution<f64> {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_f64(0.0, 1.0) }

    #[inline]
    pub unsafe fn new_f64(lo: f64, hi: f64) -> Self {
        Self {
            param_: uniform_real_distribution_param_type::<f64>::new_f64(lo, hi),
            fast_u64_: rt::room!(FastUniformBits<usize>),
        }
    }

    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, gen_: *mut BitGenRef) -> f64 {
        // NOLINT(runtime/references)
        Self::call_BitGenRef_param_type_ref(this, gen_, &raw const (*this).param_)
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_120_d5771(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> f64 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_157_bc922(
            this,
            gen_,
            &raw const (*this).param_,
        )
    }

    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        gen_: *mut BitGenRef,
        p: *const uniform_real_distribution_param_type<f64>,
    ) -> f64 {
        // NOLINT(runtime/references)
        loop {
            let sample = GenerateRealFromBits_f64_GeneratePositiveTag_1(
                FastUniformBits::<usize>::random_internal_call_BitGenRef_BitGenRef_ref_122_a8f79(
                    &raw mut (*this).fast_u64_,
                    gen_,
                ),
                0,
            );
            let res = uniform_real_distribution_param_type::<f64>::absl_a_const_e61c9(p) + sample * (*p).range_;
            if res < uniform_real_distribution_param_type::<f64>::absl_b_const_448fd(p)
                || (*p).range_ <= 0.0
                || !isfinite_f64((*p).range_)
            {
                return res;
            }
            // else sample rejected, try again.
        }
    }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_157_bc922(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        p: *const uniform_real_distribution_param_type<f64>,
    ) -> f64 {
        // NOLINT(runtime/references)
        loop {
            let sample = GenerateRealFromBits_f64_GeneratePositiveTag_1(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    gen_,
                ),
                0,
            );
            let res = uniform_real_distribution_param_type::<f64>::absl_a_const_e61c9(p) + sample * (*p).range_;
            if res < uniform_real_distribution_param_type::<f64>::absl_b_const_448fd(p)
                || (*p).range_ <= 0.0
                || !isfinite_f64((*p).range_)
            {
                return res;
            }
            // else sample rejected, try again.
        }
    }
}

impl uniform_real_distribution<f32> {
    #[inline]
    pub unsafe fn new_f32(lo: f32, hi: f32) -> Self {
        Self {
            param_: uniform_real_distribution_param_type::<f32>::new(lo, hi),
            fast_u64_: rt::room!(FastUniformBits<usize>),
        }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_120_40049(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
    ) -> f32 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_157_f830d(
            this,
            gen_,
            &raw const (*this).param_,
        )
    }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_157_f830d(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        p: *const uniform_real_distribution_param_type<f32>,
    ) -> f32 {
        // NOLINT(runtime/references)
        loop {
            let sample = GenerateRealFromBits_f32_GeneratePositiveTag_1(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    gen_,
                ),
                0,
            );
            let res = (*p).absl_a_const_da796() + sample * (*p).range_;
            if res < (*p).absl_b_const_29eec() || (*p).range_ <= 0.0 || !isfinite((*p).range_) {
                return res;
            }
            // else sample rejected, try again.
        }
    }
}

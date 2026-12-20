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

// absl::uniform_real_distribution<T>
//
// This distribution produces random floating-point values uniformly distributed
// over the half-open interval [a, b).
//
// Example:
//
//   absl::BitGen gen;
//
//   // Use the distribution to produce a value between 0.0 (inclusive)
//   // and 1.0 (exclusive).
//   double value = absl::uniform_real_distribution<double>(0, 1)(gen);
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_real_distribution {
    pub param_: uniform_real_distribution_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_real_distribution_f32 {
    pub param_: uniform_real_distribution_f32_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_real_distribution_param_type {
    pub lo_: f64,
    pub hi_: f64,
    pub range_: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_real_distribution_f32_param_type {
    pub lo_: f32,
    pub hi_: f32,
    pub range_: f32,
}

impl uniform_real_distribution_param_type {
    #[inline]
    pub unsafe fn new(lo: f64, hi: f64) -> Self { Self { lo_: lo, hi_: hi, range_: hi - lo } }
}

impl uniform_real_distribution_f32_param_type {
    #[inline]
    pub unsafe fn new(lo: f32, hi: f32) -> Self { Self { lo_: lo, hi_: hi, range_: hi - lo } }
}

impl uniform_real_distribution_param_type {
    #[inline]
    pub unsafe fn a(this: *const Self) -> f64 { (*this).lo_ }
}

impl uniform_real_distribution_f32_param_type {
    #[inline]
    pub unsafe fn a(self) -> f32 { self.lo_ }
}

impl uniform_real_distribution_param_type {
    #[inline]
    pub unsafe fn b(this: *const Self) -> f64 { (*this).hi_ }
}

impl uniform_real_distribution_f32_param_type {
    #[inline]
    pub unsafe fn b(self) -> f32 { self.hi_ }
}

impl uniform_real_distribution {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_f64(0.0, 1.0) }

    #[inline]
    pub unsafe fn new_f64(lo: f64, hi: f64) -> Self {
        Self { param_: uniform_real_distribution_param_type::new(lo, hi), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl uniform_real_distribution_f32 {
    #[inline]
    pub unsafe fn new(lo: f32, hi: f32) -> Self {
        Self { param_: uniform_real_distribution_f32_param_type::new(lo, hi), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl uniform_real_distribution {
    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, gen_: *mut BitGenRef) -> f64 {
        Self::call_BitGenRef_param_type_ref(this, gen_, &raw const (*this).param_)
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> f64 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, &raw const (*this).param_)
    }
}

impl uniform_real_distribution_f32 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, gen_: *mut FuzzingMockStream) -> f32 {
        Self::call_FuzzingMockStream_param_type_ref(this, gen_, &raw const (*this).param_)
    }
}

impl uniform_real_distribution {
    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        gen_: *mut BitGenRef,
        p: *const uniform_real_distribution_param_type,
    ) -> f64 {
        loop {
            let sample = GenerateRealFromBits_f64_GeneratePositiveTag_1(
                FastUniformBits::call_BitGenRef(&raw mut (*this).fast_u64_, gen_),
                0,
            );
            let res: f64 = uniform_real_distribution_param_type::a(p) + sample * (*p).range_;
            if res < uniform_real_distribution_param_type::b(p) || (*p).range_ <= 0.0 || !isfinite_f64((*p).range_) {
                return res;
            }
        }
    }

    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        p: *const uniform_real_distribution_param_type,
    ) -> f64 {
        loop {
            let sample = GenerateRealFromBits_f64_GeneratePositiveTag_1(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, gen_),
                0,
            );
            let res: f64 = uniform_real_distribution_param_type::a(p) + sample * (*p).range_;
            if res < uniform_real_distribution_param_type::b(p) || (*p).range_ <= 0.0 || !isfinite_f64((*p).range_) {
                return res;
            }
        }
    }
}

impl uniform_real_distribution_f32 {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        p: *const uniform_real_distribution_f32_param_type,
    ) -> f32 {
        loop {
            let sample = GenerateRealFromBits_f32_GeneratePositiveTag_1(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, gen_),
                0,
            );
            let res: f32 = (*p).a() + sample * (*p).range_;
            if res < (*p).b() || (*p).range_ <= 0.0 || !isfinite((*p).range_) {
                return res;
            }
        }
    }
}

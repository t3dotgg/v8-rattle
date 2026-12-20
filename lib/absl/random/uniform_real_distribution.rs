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

use crate::lib::absl::random::internal::fast_uniform_bits::{FastUniformBits, GENERATE_ITERS, GENERATE_SHIFT};
use crate::lib::absl::random::internal::generate_real::{
    generate_real_from_bits_generate_positive_tag_f32_include_zero,
    generate_real_from_bits_generate_positive_tag_f64_include_zero,
};
use crate::lib::absl::random::uniform_int_distribution::New_2;
use crate::lib::math::{isfinite, isfinite_f64};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream;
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
    pub param: uniform_real_distribution_param_type<RealType>,
    pub fast_u64: FastUniformBits<usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_real_distribution_param_type<RealType> {
    pub lo: RealType,
    pub hi: RealType,
    pub range: RealType,
}

impl uniform_real_distribution_param_type<f64> {
    #[inline]
    pub unsafe fn new(lo: f64, hi: f64) -> Self {
        // [rand.dist.uni.real] preconditions 2 & 3
        // NOTE: For integral types, we can promote the range to an unsigned type,
        // which gives full width of the range. However for real (fp) types, this
        // is not possible, so value generation cannot use the full range of the
        // real type.
        Self { lo, hi, range: hi - lo }
    }

    #[inline]
    pub unsafe fn a(this: *const Self) -> f64 { (*this).lo }

    #[inline]
    pub unsafe fn b(this: *const Self) -> f64 { (*this).hi }
}

impl uniform_real_distribution_param_type<f32> {
    #[inline]
    pub unsafe fn new(lo: f32, hi: f32) -> Self {
        // [rand.dist.uni.real] preconditions 2 & 3
        // NOTE: For integral types, we can promote the range to an unsigned type,
        // which gives full width of the range. However for real (fp) types, this
        // is not possible, so value generation cannot use the full range of the
        // real type.
        Self { lo, hi, range: hi - lo }
    }

    #[inline]
    pub unsafe fn a(self) -> f32 { self.lo }

    #[inline]
    pub unsafe fn b(self) -> f32 { self.hi }
}

impl uniform_real_distribution<f64> {
    #[inline]
    pub unsafe fn new() -> Self { Self::with_lo(0.0, 1.0) }
}

impl<RealType: Copy> uniform_real_distribution<RealType> {
    #[inline]
    pub unsafe fn with_lo(lo: RealType, hi: RealType) -> Self
    where
        uniform_real_distribution_param_type<RealType>: New<RealType>,
    {
        Self {
            param: <uniform_real_distribution_param_type<RealType> as New<RealType>>::new(lo, hi),
            fast_u64: rt::room!(FastUniformBits<usize>),
        }
    }

    #[inline]
    pub unsafe fn call<URBG: Copy>(this: *mut Self, gen_: *mut URBG) -> RealType
    where
        Self: Call<URBG, RealType>,
    {
        // NOLINT(runtime/references)
        <Self as Call<URBG, RealType>>::call(this, gen_, &raw const (*this).param)
    }
}

pub trait New<RealType>: Sized {
    unsafe fn new(lo: RealType, hi: RealType) -> Self;
}

impl New<f64> for uniform_real_distribution_param_type<f64> {
    #[inline(always)]
    unsafe fn new(lo: f64, hi: f64) -> Self { uniform_real_distribution_param_type::<f64>::new(lo, hi) }
}

impl New<f32> for uniform_real_distribution_param_type<f32> {
    #[inline(always)]
    unsafe fn new(lo: f32, hi: f32) -> Self { uniform_real_distribution_param_type::<f32>::new(lo, hi) }
}

impl<RealType: Copy> New_2<RealType> for uniform_real_distribution<RealType>
where
    uniform_real_distribution_param_type<RealType>: New<RealType>,
{
    #[inline(always)]
    unsafe fn new(lo: RealType, hi: RealType) -> Self { uniform_real_distribution::<RealType>::with_lo(lo, hi) }
}

impl uniform_real_distribution<f64> {
    pub unsafe fn call_with_p<URBG: Copy>(
        this: *mut Self,
        gen_: *mut URBG,
        p: *const uniform_real_distribution_param_type<f64>,
    ) -> f64
    where
        URBG: fuzzing_mock_stream::Call,
    {
        // NOLINT(runtime/references)
        loop {
            let sample = generate_real_from_bits_generate_positive_tag_f64_include_zero(
                FastUniformBits::<usize>::call::<URBG, { GENERATE_ITERS }, { GENERATE_SHIFT }>(
                    &raw mut (*this).fast_u64,
                    gen_,
                ),
                0,
            );
            let res = uniform_real_distribution_param_type::<f64>::a(p) + sample * (*p).range;
            if res < uniform_real_distribution_param_type::<f64>::b(p) || (*p).range <= 0.0 || !isfinite_f64((*p).range)
            {
                return res;
            }
            // else sample rejected, try again.
        }
    }
}

pub trait Call<URBG, RealType>: Sized {
    unsafe fn call(
        this: *mut Self,
        gen_: *mut URBG,
        p: *const uniform_real_distribution_param_type<RealType>,
    ) -> RealType;
}

impl uniform_real_distribution<f32> {
    pub unsafe fn call_with_p(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        p: *const uniform_real_distribution_param_type<f32>,
    ) -> f32 {
        // NOLINT(runtime/references)
        loop {
            let sample = generate_real_from_bits_generate_positive_tag_f32_include_zero(
                FastUniformBits::<usize>::call::<FuzzingMockStream, { GENERATE_ITERS }, { GENERATE_SHIFT }>(
                    &raw mut (*this).fast_u64,
                    gen_,
                ),
                0,
            );
            let res = (*p).a() + sample * (*p).range;
            if res < (*p).b() || (*p).range <= 0.0 || !isfinite((*p).range) {
                return res;
            }
            // else sample rejected, try again.
        }
    }
}

impl<URBG: Copy> Call<URBG, f64> for uniform_real_distribution<f64>
where
    URBG: fuzzing_mock_stream::Call,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, gen_: *mut URBG, p: *const uniform_real_distribution_param_type<f64>) -> f64 {
        uniform_real_distribution::<f64>::call_with_p::<URBG>(this, gen_, p)
    }
}

impl Call<FuzzingMockStream, f32> for uniform_real_distribution<f32> {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        gen_: *mut FuzzingMockStream,
        p: *const uniform_real_distribution_param_type<f32>,
    ) -> f32 {
        uniform_real_distribution::<f32>::call_with_p(this, gen_, p)
    }
}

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
// From third_party/abseil-cpp/absl/random/poisson_distribution.h

use crate::imports::{exp, log_f64};
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::internal::fast_uniform_bits::FastUniformBits;
use crate::lib::third_party::abseil_cpp::absl::random::internal::fastmath::StirlingLogFactorial;
use crate::lib::third_party::abseil_cpp::absl::random::internal::generate_real::{
    GenerateRealFromBits_f64_GeneratePositiveTag_0, GenerateRealFromBits_f64_GeneratePositiveTag_1,
    GenerateRealFromBits_f64_GenerateSignedTag_0,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

// absl::poisson_distribution:
// Generates discrete variates conforming to a Poisson distribution.
//   p(n) = (mean^n / n!) exp(-mean)
//
// Depending on the parameter, the distribution selects one of the following
// algorithms:
// * The standard algorithm, attributed to Knuth, extended using a split method
// for larger values
// * The "Ratio of Uniforms as a convenient method for sampling from classical
// discrete distributions", Stadlober, 1989.
// http://www.sciencedirect.com/science/article/pii/0377042790903495
//
// NOTE: param_type.mean() is a double, which permits values larger than
// poisson_distribution<IntType>::max(), however this should be avoided and
// the distribution results are limited to the max() value.
//
// The goals of this implementation are to provide good performance while still
// being thread-safe: This limits the implementation to not using lgamma
// provided by <math.h>.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_poisson_distribution_i8_16ec9 {
    pub param_: absl_poisson_distribution_i8_param_type_8f12e,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution {
    pub param_: poisson_distribution_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_i64 {
    pub param_: poisson_distribution_i64_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_isize {
    pub param_: poisson_distribution_isize_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_i16 {
    pub param_: poisson_distribution_i16_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_poisson_distribution_i8_2c833 {
    pub param_: absl_poisson_distribution_i8_param_type_55c72,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_u8 {
    pub param_: poisson_distribution_u8_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_u32 {
    pub param_: poisson_distribution_u32_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_u64 {
    pub param_: poisson_distribution_u64_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_usize {
    pub param_: poisson_distribution_usize_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_u16 {
    pub param_: poisson_distribution_u16_param_type,
    pub fast_u64_: FastUniformBits,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_poisson_distribution_i8_param_type_8f12e {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_param_type {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_i64_param_type {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_isize_param_type {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_i16_param_type {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_poisson_distribution_i8_param_type_55c72 {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_u8_param_type {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_u32_param_type {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_u64_param_type {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_usize_param_type {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct poisson_distribution_u16_param_type {
    pub mean_: f64,
    pub emu_: f64,
    pub lmu_: f64,
    pub s_: f64,
    pub log_k_: f64,
    pub split_: i32,
}

impl absl_poisson_distribution_i8_16ec9 {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: absl_poisson_distribution_i8_param_type_8f12e::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl poisson_distribution {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: poisson_distribution_param_type::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl poisson_distribution_i64 {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: poisson_distribution_i64_param_type::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl poisson_distribution_isize {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: poisson_distribution_isize_param_type::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl poisson_distribution_i16 {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: poisson_distribution_i16_param_type::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl absl_poisson_distribution_i8_2c833 {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: absl_poisson_distribution_i8_param_type_55c72::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl poisson_distribution_u8 {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: poisson_distribution_u8_param_type::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl poisson_distribution_u32 {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: poisson_distribution_u32_param_type::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl poisson_distribution_u64 {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: poisson_distribution_u64_param_type::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl poisson_distribution_usize {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: poisson_distribution_usize_param_type::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl poisson_distribution_u16 {
    #[inline]
    pub unsafe fn new(mean: f64) -> Self {
        Self { param_: poisson_distribution_u16_param_type::new(mean), fast_u64_: rt::room!(FastUniformBits) }
    }
}

impl absl_poisson_distribution_i8_16ec9 {
    // generating functions
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> i8 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl poisson_distribution {
    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, g: *mut BitGenRef) -> i32 {
        Self::call_BitGenRef_param_type_ref(this, g, &raw const (*this).param_)
    }

    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> i32 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl poisson_distribution_i64 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> i64 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl poisson_distribution_isize {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> isize {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl poisson_distribution_i16 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> i16 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl absl_poisson_distribution_i8_2c833 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> i8 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl poisson_distribution_u8 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u8 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl poisson_distribution_u32 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u32 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl poisson_distribution_u64 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u64 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl poisson_distribution_usize {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> usize {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl poisson_distribution_u16 {
    #[inline]
    pub unsafe fn call_FuzzingMockStream(this: *mut Self, g: *mut FuzzingMockStream) -> u16 {
        Self::call_FuzzingMockStream_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl absl_poisson_distribution_i8_16ec9 {
    #[inline]
    pub unsafe fn max(this: *const Self) -> i8 { i8::MAX }
}

impl poisson_distribution {
    #[inline]
    pub unsafe fn max(this: *const Self) -> i32 { i32::MAX }
}

impl poisson_distribution_i64 {
    #[inline]
    pub unsafe fn max(this: *const Self) -> i64 { i64::MAX }
}

impl poisson_distribution_isize {
    #[inline]
    pub unsafe fn max(this: *const Self) -> isize { isize::MAX }
}

impl poisson_distribution_i16 {
    #[inline]
    pub unsafe fn max(this: *const Self) -> i16 { i16::MAX }
}

impl absl_poisson_distribution_i8_2c833 {
    #[inline]
    pub unsafe fn max(this: *const Self) -> i8 { i8::MAX }
}

impl poisson_distribution_u8 {
    #[inline]
    pub unsafe fn max(this: *const Self) -> u8 { u8::MAX }
}

impl poisson_distribution_u32 {
    #[inline]
    pub unsafe fn max(this: *const Self) -> u32 { u32::MAX }
}

impl poisson_distribution_u64 {
    #[inline]
    pub unsafe fn max(this: *const Self) -> u64 { u64::MAX }
}

impl poisson_distribution_usize {
    #[inline]
    pub unsafe fn max(this: *const Self) -> usize { usize::MAX }
}

impl poisson_distribution_u16 {
    #[inline]
    pub unsafe fn max(this: *const Self) -> u16 { u16::MAX }
}

impl absl_poisson_distribution_i8_param_type_8f12e {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl poisson_distribution_param_type {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl poisson_distribution_i64_param_type {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl poisson_distribution_isize_param_type {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl poisson_distribution_i16_param_type {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl absl_poisson_distribution_i8_param_type_55c72 {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl poisson_distribution_u8_param_type {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl poisson_distribution_u32_param_type {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl poisson_distribution_u64_param_type {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl poisson_distribution_usize_param_type {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl poisson_distribution_u16_param_type {
    pub unsafe fn new(mean: f64) -> Self {
        let mut this = Self { mean_: mean, emu_: 0.0, lmu_: 0.0, s_: 0.0, log_k_: 0.0, split_: 0 };
        if this.mean_ < 1e01 {
            // For small lambda, use the knuth method.
            this.split_ = 1;
            this.emu_ = exp(-this.mean_);
        } else if this.mean_ <= 5e01 {
            // Use split-knuth method.
            this.split_ = 1i32.wrapping_add(rt::f64_to_i32(this.mean_ / 10.0));
            this.emu_ = exp(-this.mean_ / this.split_ as f64);
        } else {
            // Use ratio of uniforms method.
            let k2E: f64 = 0.7357588823428846;
            let kSA: f64 = 0.4494580810294493;
            this.lmu_ = log_f64(this.mean_);
            let a: f64 = this.mean_ + 0.5;
            this.s_ = kSA + rt::math::sqrt(k2E * a);
            let mode: f64 = rt::math::ceil(this.mean_) - 1.0;
            this.log_k_ = this.lmu_ * mode - StirlingLogFactorial(mode);
        }
        this
    }
}

impl absl_poisson_distribution_i8_16ec9 {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const absl_poisson_distribution_i8_param_type_8f12e,
    ) -> i8 {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: i8 = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_i8(x) };
            }
        }
    }
}

impl poisson_distribution {
    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        g: *mut BitGenRef,
        p: *const poisson_distribution_param_type,
    ) -> i32 {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: i32 = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_BitGenRef(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_BitGenRef(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_BitGenRef(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_i32(x) };
            }
        }
    }

    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_param_type,
    ) -> i32 {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: i32 = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_i32(x) };
            }
        }
    }
}

impl poisson_distribution_i64 {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_i64_param_type,
    ) -> i64 {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: i64 = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_i64(x) };
            }
        }
    }
}

impl poisson_distribution_isize {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_isize_param_type,
    ) -> isize {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: isize = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_isize(x) };
            }
        }
    }
}

impl poisson_distribution_i16 {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_i16_param_type,
    ) -> i16 {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: i16 = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_i16(x) };
            }
        }
    }
}

impl absl_poisson_distribution_i8_2c833 {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const absl_poisson_distribution_i8_param_type_55c72,
    ) -> i8 {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: i8 = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_i8(x) };
            }
        }
    }
}

impl poisson_distribution_u8 {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_u8_param_type,
    ) -> u8 {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: u8 = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_u8(x) };
            }
        }
    }
}

impl poisson_distribution_u32 {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_u32_param_type,
    ) -> u32 {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: u32 = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_u32(x) };
            }
        }
    }
}

impl poisson_distribution_u64 {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_u64_param_type,
    ) -> u64 {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: u64 = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_u64(x) };
            }
        }
    }
}

impl poisson_distribution_usize {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_usize_param_type,
    ) -> usize {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: usize = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_usize(x) };
            }
        }
    }
}

impl poisson_distribution_u16 {
    pub unsafe fn call_FuzzingMockStream_param_type_ref(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const poisson_distribution_u16_param_type,
    ) -> u16 {
        if (*p).split_ != 0 {
            // Use Knuth's algorithm with range splitting to avoid floating-point
            // errors. Knuth's algorithm is: Ui is a sequence of uniform variates on
            // (0,1); return the number of variates required for product(Ui) <
            // exp(-lambda).
            //
            // The expected number of variates required for Knuth's method can be
            // computed as follows:
            // The expected value of U is 0.5, so solving for 0.5^n < exp(-lambda) gives
            // the expected number of uniform variates
            // required for a given lambda, which is:
            //  lambda = [2, 5,  9, 10, 11, 12, 13, 14, 15, 16, 17]
            //  n      = [3, 8, 13, 15, 16, 18, 19, 21, 22, 24, 25]
            //
            let mut n: u16 = 0;
            let mut split = (*p).split_;
            while split > 0 {
                let mut r: f64 = 1.0;
                loop {
                    r *= GenerateRealFromBits_f64_GeneratePositiveTag_1(
                        FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                        0,
                    );
                    n = n.wrapping_add(1);
                    if !(r > (*p).emu_) {
                        break;
                    }
                }
                n = n.wrapping_sub(1);
                split = split.wrapping_sub(1);
            }
            return n;
        }
        // Use ratio of uniforms method.
        //
        // Let u ~ Uniform(0, 1), v ~ Uniform(-1, 1),
        //     a = lambda + 1/2,
        //     s = 1.5 - sqrt(3/e) + sqrt(2(lambda + 1/2)/e),
        //     x = s * v/u + a.
        // P(floor(x) = k | u^2 < f(floor(x))/k), where
        // f(m) = lambda^m exp(-lambda)/ m!, for 0 <= m, and f(m) = 0 otherwise,
        // and k = max(f).
        let a: f64 = (*p).mean_ + 0.5;
        loop {
            let u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let v = GenerateRealFromBits_f64_GenerateSignedTag_0(
                FastUniformBits::call_FuzzingMockStream(&raw mut (*this).fast_u64_, g),
                0,
            );
            let x: f64 = rt::math::floor((*p).s_ * v / u + a);
            if x < 0.0 {
                continue;
            }
            let rhs: f64 = x * (*p).lmu_;
            // clang-format off
            let s: f64 = if x <= 1.0 {
                0.0
            } else if x == 2.0 {
                0.693147180559945
            } else {
                StirlingLogFactorial(x)
            };
            // clang-format on
            let lhs: f64 = 2.0 * log_f64(u) + (*p).log_k_ + s;
            if lhs < rhs {
                return if x > Self::max(this) as f64 { Self::max(this) } else { rt::f64_to_u16(x) };
            }
        }
    }
}

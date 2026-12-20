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
// File: distributions.h
// -----------------------------------------------------------------------------
//
// This header defines functions representing distributions, which you use in
// combination with an Abseil random bit generator to produce random values
// according to the rules of that distribution.
//
// The Abseil random library defines the following distributions within this
// file:
//
//   * `absl::Uniform` for uniform (constant) distributions having constant
//     probability
//   * `absl::Bernoulli` for discrete distributions having exactly two outcomes
//   * `absl::Beta` for continuous distributions parameterized through two
//     free parameters
//   * `absl::Exponential` for discrete distributions of events occurring
//     continuously and independently at a constant average rate
//   * `absl::Gaussian` (also known as "normal distributions") for continuous
//     distributions using an associated quadratic function
//   * `absl::LogUniform` for discrete distributions where the log to the given
//     base of all values is uniform
//   * `absl::Poisson` for discrete probability distributions that express the
//     probability of a given number of events occurring within a fixed interval
//   * `absl::Zipf` for discrete probability distributions commonly used for
//     modelling of rare events
//
// Prefer use of these distribution function classes over manual construction of
// your own distribution classes, as it allows library maintainers greater
// flexibility to change the underlying implementation in the future.
//
// From third_party/abseil-cpp/absl/random/distributions.h

use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::internal::distribution_caller::{
    DistributionCaller_BitGen, DistributionCaller_BitGenRef,
};
use crate::lib::third_party::abseil_cpp::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IntervalClosedOpenTag, IntervalOpenClosedTag, is_uniform_range_valid_f64,
    is_uniform_range_valid_i32, is_uniform_range_valid_i8, is_uniform_range_valid_u16, is_uniform_range_valid_u32,
    is_uniform_range_valid_u8, is_uniform_range_valid_usize, uniform_lower_bound_f64_IntervalClosedOpenTag,
    uniform_lower_bound_f64_IntervalOpenClosedTag, uniform_lower_bound_i32_IntervalClosedClosedTag,
    uniform_lower_bound_i32_IntervalClosedOpenTag, uniform_lower_bound_i32_IntervalOpenClosedTag,
    uniform_lower_bound_i8_IntervalClosedClosedTag, uniform_lower_bound_i8_IntervalClosedOpenTag,
    uniform_lower_bound_i8_IntervalOpenClosedTag, uniform_lower_bound_u16_IntervalClosedClosedTag,
    uniform_lower_bound_u16_IntervalClosedOpenTag, uniform_lower_bound_u16_IntervalOpenClosedTag,
    uniform_lower_bound_u32_IntervalClosedClosedTag, uniform_lower_bound_u32_IntervalClosedOpenTag,
    uniform_lower_bound_u32_IntervalOpenClosedTag, uniform_lower_bound_u8_IntervalClosedClosedTag,
    uniform_lower_bound_u8_IntervalClosedOpenTag, uniform_lower_bound_u8_IntervalOpenClosedTag,
    uniform_lower_bound_usize_IntervalClosedClosedTag, uniform_lower_bound_usize_IntervalClosedOpenTag,
    uniform_upper_bound_f64_IntervalClosedOpenTag, uniform_upper_bound_f64_IntervalOpenClosedTag,
    uniform_upper_bound_i32_IntervalClosedClosedTag, uniform_upper_bound_i32_IntervalClosedOpenTag,
    uniform_upper_bound_i32_IntervalOpenClosedTag, uniform_upper_bound_i8_IntervalClosedClosedTag,
    uniform_upper_bound_i8_IntervalClosedOpenTag, uniform_upper_bound_i8_IntervalOpenClosedTag,
    uniform_upper_bound_u16_IntervalClosedClosedTag, uniform_upper_bound_u16_IntervalClosedOpenTag,
    uniform_upper_bound_u16_IntervalOpenClosedTag, uniform_upper_bound_u32_IntervalClosedClosedTag,
    uniform_upper_bound_u32_IntervalClosedOpenTag, uniform_upper_bound_u32_IntervalOpenClosedTag,
    uniform_upper_bound_u8_IntervalClosedClosedTag, uniform_upper_bound_u8_IntervalClosedOpenTag,
    uniform_upper_bound_u8_IntervalOpenClosedTag, uniform_upper_bound_usize_IntervalClosedClosedTag,
    uniform_upper_bound_usize_IntervalClosedOpenTag,
};
use crate::lib::third_party::abseil_cpp::absl::random::random::BitGen;

pub const IntervalClosedClosed: IntervalClosedClosedTag = IntervalClosedClosedTag { _empty: 0 };

pub const IntervalClosedOpen: IntervalClosedOpenTag = IntervalClosedOpenTag { _empty: 0 };

pub const IntervalOpenClosed: IntervalOpenClosedTag = IntervalOpenClosedTag { _empty: 0 };

// -----------------------------------------------------------------------------
// absl::Uniform<T>(tag, bitgen, lo, hi)
// -----------------------------------------------------------------------------
//
// `absl::Uniform()` produces random values of type `T` uniformly distributed in
// a defined interval {lo, hi}. The interval `tag` defines the type of interval
// which should be one of the following possible values:
//
//   * `absl::IntervalOpenOpen`
//   * `absl::IntervalOpenClosed`
//   * `absl::IntervalClosedOpen`
//   * `absl::IntervalClosedClosed`
//
// where "open" refers to an exclusive value (excluded) from the output, while
// "closed" refers to an inclusive value (included) from the output.
//
// In the absence of an explicit return type `T`, `absl::Uniform()` will deduce
// the return type based on the provided endpoint arguments {A lo, B hi}.
// Given these endpoints, one of {A, B} will be chosen as the return type, if
// a type can be implicitly converted into the other in a lossless way. The
// lack of any such implicit conversion between {A, B} will produce a
// compile-time error
//
// See https://en.wikipedia.org/wiki/Uniform_distribution_(continuous)
//
// Example:
//
//   absl::BitGen bitgen;
//
//   // Produce a random float value between 0.0 and 1.0, inclusive
//   auto x = absl::Uniform(absl::IntervalClosedClosed, bitgen, 0.0f, 1.0f);
//
//   // The most common interval of `absl::IntervalClosedOpen` is available by
//   // default:
//
//   auto x = absl::Uniform(bitgen, 0.0f, 1.0f);
//
//   // Return-types are typically inferred from the arguments, however callers
//   // can optionally provide an explicit return-type to the template.
//
//   auto x = absl::Uniform<float>(bitgen, 0, 1);
//
pub unsafe fn Uniform_i8_5775(tag: IntervalClosedClosedTag, urbg: *mut BitGenRef, lo: i8, hi: i8) -> i8 {
    let a = uniform_lower_bound_i8_IntervalClosedClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_i8_IntervalClosedClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_i8(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_53ca(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_i8_79ee(tag: IntervalClosedOpenTag, urbg: *mut BitGenRef, lo: i8, hi: i8) -> i8 {
    let a = uniform_lower_bound_i8_IntervalClosedOpenTag(tag, lo, hi);
    let b = uniform_upper_bound_i8_IntervalClosedOpenTag(tag, lo, hi);
    if !is_uniform_range_valid_i8(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_333c(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_i8_bf4f(tag: IntervalOpenClosedTag, urbg: *mut BitGenRef, lo: i8, hi: i8) -> i8 {
    let a = uniform_lower_bound_i8_IntervalOpenClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_i8_IntervalOpenClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_i8(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_86b2(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_f64_1e3e(tag: IntervalClosedOpenTag, urbg: *mut BitGenRef, lo: f64, hi: f64) -> f64 {
    let a = uniform_lower_bound_f64_IntervalClosedOpenTag(tag, lo, hi);
    let b = uniform_upper_bound_f64_IntervalClosedOpenTag(tag, lo, hi);
    if !is_uniform_range_valid_f64(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_0638(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_f64_40d2(tag: IntervalOpenClosedTag, urbg: *mut BitGenRef, lo: f64, hi: f64) -> f64 {
    let a = uniform_lower_bound_f64_IntervalOpenClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_f64_IntervalOpenClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_f64(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_8f80(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_i32_9d20(tag: IntervalClosedClosedTag, urbg: *mut BitGenRef, lo: i32, hi: i32) -> i32 {
    let a = uniform_lower_bound_i32_IntervalClosedClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_i32_IntervalClosedClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_i32(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_34b2(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_i32_5156(tag: IntervalClosedOpenTag, urbg: *mut BitGenRef, lo: i32, hi: i32) -> i32 {
    let a = uniform_lower_bound_i32_IntervalClosedOpenTag(tag, lo, hi);
    let b = uniform_upper_bound_i32_IntervalClosedOpenTag(tag, lo, hi);
    if !is_uniform_range_valid_i32(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_4872(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_i32_f09d(tag: IntervalOpenClosedTag, urbg: *mut BitGenRef, lo: i32, hi: i32) -> i32 {
    let a = uniform_lower_bound_i32_IntervalOpenClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_i32_IntervalOpenClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_i32(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_6983(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_u8_506e(tag: IntervalClosedClosedTag, urbg: *mut BitGenRef, lo: u8, hi: u8) -> u8 {
    let a = uniform_lower_bound_u8_IntervalClosedClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_u8_IntervalClosedClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_u8(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_0a68(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_u8_d103(tag: IntervalClosedOpenTag, urbg: *mut BitGenRef, lo: u8, hi: u8) -> u8 {
    let a = uniform_lower_bound_u8_IntervalClosedOpenTag(tag, lo, hi);
    let b = uniform_upper_bound_u8_IntervalClosedOpenTag(tag, lo, hi);
    if !is_uniform_range_valid_u8(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_41db(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_u8_0590(tag: IntervalOpenClosedTag, urbg: *mut BitGenRef, lo: u8, hi: u8) -> u8 {
    let a = uniform_lower_bound_u8_IntervalOpenClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_u8_IntervalOpenClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_u8(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_9825(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_u32_a270(tag: IntervalClosedClosedTag, urbg: *mut BitGenRef, lo: u32, hi: u32) -> u32 {
    let a = uniform_lower_bound_u32_IntervalClosedClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_u32_IntervalClosedClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_u32(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_a8ed(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_u32_58d6(tag: IntervalClosedOpenTag, urbg: *mut BitGenRef, lo: u32, hi: u32) -> u32 {
    let a = uniform_lower_bound_u32_IntervalClosedOpenTag(tag, lo, hi);
    let b = uniform_upper_bound_u32_IntervalClosedOpenTag(tag, lo, hi);
    if !is_uniform_range_valid_u32(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_4a51(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_u32_4419(tag: IntervalOpenClosedTag, urbg: *mut BitGenRef, lo: u32, hi: u32) -> u32 {
    let a = uniform_lower_bound_u32_IntervalOpenClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_u32_IntervalOpenClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_u32(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_64f5(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_usize_1748(tag: IntervalClosedClosedTag, urbg: *mut BitGenRef, lo: usize, hi: usize) -> usize {
    let a = uniform_lower_bound_usize_IntervalClosedClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_usize_IntervalClosedClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_usize(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_6073(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_u16_2120(tag: IntervalClosedClosedTag, urbg: *mut BitGenRef, lo: u16, hi: u16) -> u16 {
    let a = uniform_lower_bound_u16_IntervalClosedClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_u16_IntervalClosedClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_u16(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_e67b(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_u16_18be(tag: IntervalClosedOpenTag, urbg: *mut BitGenRef, lo: u16, hi: u16) -> u16 {
    let a = uniform_lower_bound_u16_IntervalClosedOpenTag(tag, lo, hi);
    let b = uniform_upper_bound_u16_IntervalClosedOpenTag(tag, lo, hi);
    if !is_uniform_range_valid_u16(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_4844(urbg, tag, lo, hi)
}

pub unsafe fn Uniform_u16_f8c1(tag: IntervalOpenClosedTag, urbg: *mut BitGenRef, lo: u16, hi: u16) -> u16 {
    let a = uniform_lower_bound_u16_IntervalOpenClosedTag(tag, lo, hi);
    let b = uniform_upper_bound_u16_IntervalOpenClosedTag(tag, lo, hi);
    if !is_uniform_range_valid_u16(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_c0fe(urbg, tag, lo, hi)
}

// absl::Uniform<T>(bitgen, lo, hi)
//
// Overload of `Uniform()` using the default closed-open interval of [lo, hi),
// and returning values of type `T`
pub unsafe fn Uniform_f64_BitGenRef_ref(urbg: *mut BitGenRef, lo: f64, hi: f64) -> f64 {
    let tag: IntervalClosedOpenTag = IntervalClosedOpen;
    let a = uniform_lower_bound_f64_IntervalClosedOpenTag(tag, lo, hi);
    let b = uniform_upper_bound_f64_IntervalClosedOpenTag(tag, lo, hi);
    if !is_uniform_range_valid_f64(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_e5a5(urbg, lo, hi)
}

pub unsafe fn Uniform_i32_BitGenRef_ref(urbg: *mut BitGenRef, lo: i32, hi: i32) -> i32 {
    let tag: IntervalClosedOpenTag = IntervalClosedOpen;
    let a = uniform_lower_bound_i32_IntervalClosedOpenTag(tag, lo, hi);
    let b = uniform_upper_bound_i32_IntervalClosedOpenTag(tag, lo, hi);
    if !is_uniform_range_valid_i32(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_e0b9(urbg, lo, hi)
}

pub unsafe fn Uniform_usize_BitGenRef_ref(urbg: *mut BitGenRef, lo: usize, hi: usize) -> usize {
    let tag: IntervalClosedOpenTag = IntervalClosedOpen;
    let a = uniform_lower_bound_usize_IntervalClosedOpenTag(tag, lo, hi);
    let b = uniform_upper_bound_usize_IntervalClosedOpenTag(tag, lo, hi);
    if !is_uniform_range_valid_usize(a, b) {
        return lo;
    }
    DistributionCaller_BitGenRef::Call_35ee(urbg, lo, hi)
}

// absl::Uniform(bitgen, lo, hi)
//
// Overload of `Uniform()` using different (but compatible) lo, hi types and the
// default closed-open interval of [lo, hi). Note that a compile-error will
// result if the return type cannot be deduced correctly from the passed types.
pub unsafe fn Uniform_void_BitGenRef_ref_u32_usize(urbg: *mut BitGenRef, lo: u32, hi: usize) -> usize {
    let tag: IntervalClosedOpenTag = IntervalClosedOpen;
    let a = uniform_lower_bound_usize_IntervalClosedOpenTag(tag, lo as usize, hi);
    let b = uniform_upper_bound_usize_IntervalClosedOpenTag(tag, lo as usize, hi);
    if !is_uniform_range_valid_usize(a, b) {
        return lo as usize;
    }
    DistributionCaller_BitGenRef::Call_a1cd(urbg, lo as usize, hi)
}

// absl::Uniform<unsigned T>(bitgen)
//
// Overload of Uniform() using the minimum and maximum values of a given type
// `T` (which must be unsigned), returning a value of type `unsigned T`
pub unsafe fn Uniform_u32_BitGen_ref(urbg: *mut BitGen) -> u32 {
    DistributionCaller_BitGen::Call_UniformDistributionWrapper_u32(urbg)
}

// -----------------------------------------------------------------------------
// absl::Bernoulli(bitgen, p)
// -----------------------------------------------------------------------------
//
// `absl::Bernoulli` produces a random boolean value, with probability `p`
// (where 0.0 <= p <= 1.0) equaling `true`.
//
// Prefer `absl::Bernoulli` to produce boolean values over other alternatives
// such as comparing an `absl::Uniform()` value to a specific output.
//
// See https://en.wikipedia.org/wiki/Bernoulli_distribution
//
// Example:
//
//   absl::BitGen bitgen;
//   ...
//   if (absl::Bernoulli(bitgen, 1.0/3721.0)) {
//     std::cout << "Asteroid field navigation successful.";
//   }
//
pub unsafe fn Bernoulli_BitGenRef_ref(urbg: *mut BitGenRef, p: f64) -> bool {
    DistributionCaller_BitGenRef::Call_bernoulli_distribution_f64_ref(urbg, p)
}

// -----------------------------------------------------------------------------
// absl::Poisson<T>(bitgen, mean = 1)
// -----------------------------------------------------------------------------
//
// `absl::Poisson` produces discrete probabilities for a given number of events
// occurring within a fixed interval within the closed interval [0, max]. `T`
// must be an integral type.
//
// See https://en.wikipedia.org/wiki/Poisson_distribution
//
// Example:
//
//   absl::BitGen bitgen;
//   ...
//   int requests_per_minute = absl::Poisson<int>(bitgen, 3.2);
//
pub unsafe fn Poisson_i32_BitGenRef_ref(urbg: *mut BitGenRef, mean: f64) -> i32 {
    DistributionCaller_BitGenRef::Call_poisson_distribution_f64_ref(urbg, mean)
}

// -----------------------------------------------------------------------------
// absl::Zipf<T>(bitgen, hi = max, q = 2, v = 1)
// -----------------------------------------------------------------------------
//
// `absl::Zipf` produces discrete probabilities commonly used for modelling of
// rare events over the closed interval [0, hi]. The parameters `v` and `q`
// determine the skew of the distribution. `T`  must be an integral type, but
// may be inferred from the type of `hi`.
//
// See http://mathworld.wolfram.com/ZipfDistribution.html
//
// Example:
//
//   absl::BitGen bitgen;
//   ...
//   int term_rank = absl::Zipf<int>(bitgen);
//
pub unsafe fn Zipf_i32_BitGenRef_ref(urbg: *mut BitGenRef, hi: i32, q: f64, v: f64) -> i32 {
    DistributionCaller_BitGenRef::Call_8871(urbg, hi, q, v)
}

pub unsafe fn Zipf_usize_BitGenRef_ref(urbg: *mut BitGenRef, hi: usize, q: f64, v: f64) -> usize {
    DistributionCaller_BitGenRef::Call_6aa4(urbg, hi, q, v)
}

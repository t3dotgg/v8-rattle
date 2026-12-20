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

use crate::lib::absl::random::bernoulli_distribution::bernoulli_distribution;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::internal::distribution_caller::{DistributionCaller, ImplIntervalClosedClosedTag, ImplUsize};
use crate::lib::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IntervalClosedOpenTag, IntervalOpenClosedTag, UniformDistributionWrapper,
    is_uniform_range_valid_a_usize, uniform_lower_bound, uniform_upper_bound_usize,
};
use crate::lib::absl::random::poisson_distribution::poisson_distribution;
use crate::lib::absl::random::random::BitGen;
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::random::zipf_distribution::zipf_distribution;

pub const INTERVAL_CLOSED_CLOSED: IntervalClosedClosedTag = IntervalClosedClosedTag { _empty: 0 };

pub const INTERVAL_CLOSED_OPEN: IntervalClosedOpenTag = IntervalClosedOpenTag { _empty: 0 };

pub const INTERVAL_OPEN_CLOSED: IntervalOpenClosedTag = IntervalOpenClosedTag { _empty: 0 };

/// -----------------------------------------------------------------------------
/// absl::uniform<T>(tag, bitgen, lo, hi)
/// -----------------------------------------------------------------------------
///
/// `absl::uniform()` produces random values of type `T` uniformly distributed in
/// a defined interval {lo, hi}. The interval `tag` defines the type of interval
/// which should be one of the following possible values:
///
///   * `absl::IntervalOpenOpen`
///   * `absl::INTERVAL_OPEN_CLOSED`
///   * `absl::INTERVAL_CLOSED_OPEN`
///   * `absl::INTERVAL_CLOSED_CLOSED`
///
/// where "open" refers to an exclusive value (excluded) from the output, while
/// "closed" refers to an inclusive value (included) from the output.
///
/// In the absence of an explicit return type `T`, `absl::uniform()` will deduce
/// the return type based on the provided endpoint arguments {A lo, B hi}.
/// Given these endpoints, one of {A, B} will be chosen as the return type, if
/// a type can be implicitly converted into the other in a lossless way. The
/// lack of any such implicit conversion between {A, B} will produce a
/// compile-time error
///
/// See https://en.wikipedia.org/wiki/Uniform_distribution_(continuous)
///
/// Example:
///
///   absl::BitGen bitgen;
///
///   // Produce a random float value between 0.0 and 1.0, inclusive
///   auto x = absl::uniform(absl::INTERVAL_CLOSED_CLOSED, bitgen, 0.0f, 1.0f);
///
///   // The most common interval of `absl::INTERVAL_CLOSED_OPEN` is available by
///   // default:
///
///   auto x = absl::uniform(bitgen, 0.0f, 1.0f);
///
///   // Return-types are typically inferred from the arguments, however callers
///   // can optionally provide an explicit return-type to the template.
///
///   auto x = absl::uniform<float>(bitgen, 0, 1);
pub unsafe fn uniform_tag<TagType: Copy, R: Copy, T: Copy>(tag: TagType, urbg: *mut BitGenRef, lo: R, hi: R) -> R
where
    TagType: UniformLowerBound<R> + UniformUpperBound<R>,
    R: IsUniformRangeValid,
    DistributionCaller<BitGenRef>:
        ImplIntervalClosedClosedTag<TagType, R, R, UniformDistributionWrapper<R, T>, *mut TagType, *mut R>,
{
    let a = <TagType as UniformLowerBound<R>>::uniform_lower_bound(tag, lo, hi);
    let b = <TagType as UniformUpperBound<R>>::uniform_upper_bound(tag, lo, hi);
    if !<R as IsUniformRangeValid>::is_uniform_range_valid(a, b) {
        return lo;
    }
    DistributionCaller::<BitGenRef>::call::<TagType, R, R, UniformDistributionWrapper<R, T>>(urbg, tag, lo, hi)
}

pub trait UniformLowerBound<NumType>: Sized {
    unsafe fn uniform_lower_bound(p1: Self, a: NumType, p3: NumType) -> NumType;
}

pub trait UniformUpperBound<IntType>: Sized {
    unsafe fn uniform_upper_bound(p1: Self, p2: IntType, b: IntType) -> IntType;
}

pub trait IsUniformRangeValid: Sized {
    unsafe fn is_uniform_range_valid(a: Self, b: Self) -> bool;
}

/// absl::uniform<T>(bitgen, lo, hi)
///
/// Overload of `uniform()` using the default closed-open interval of [lo, hi),
/// and returning values of type `T`
pub unsafe fn uniform_bit_gen_ref<R: Copy, T: Copy>(urbg: *mut BitGenRef, lo: R, hi: R) -> R
where
    IntervalClosedOpenTag: UniformUpperBound<R>,
    R: IsUniformRangeValid,
    DistributionCaller<BitGenRef>: ImplUsize<R, UniformDistributionWrapper<R, T>, *mut R>,
{
    let tag = INTERVAL_CLOSED_OPEN;
    let a = uniform_lower_bound::<IntervalClosedOpenTag, R>(tag, lo, hi);
    let b = <IntervalClosedOpenTag as UniformUpperBound<R>>::uniform_upper_bound(tag, lo, hi);
    if !<R as IsUniformRangeValid>::is_uniform_range_valid(a, b) {
        return lo;
    }
    DistributionCaller::<BitGenRef>::call_2::<R, T, *mut R>(urbg, lo, hi)
}

/// absl::uniform(bitgen, lo, hi)
///
/// Overload of `uniform()` using different (but compatible) lo, hi types and the
/// default closed-open interval of [lo, hi). Note that a compile-error will
/// result if the return type cannot be deduced correctly from the passed types.
pub unsafe fn uniform_bit_gen_ref_u32(urbg: *mut BitGenRef, lo: u32, hi: usize) -> usize {
    let tag = INTERVAL_CLOSED_OPEN;
    let a = uniform_lower_bound::<IntervalClosedOpenTag, usize>(tag, lo as usize, hi);
    let b = uniform_upper_bound_usize(tag, lo as usize, hi);
    if !is_uniform_range_valid_a_usize(a, b) {
        return lo as usize;
    }
    DistributionCaller::<BitGenRef>::call_2::<usize, uniform_int_distribution<usize>, usize>(urbg, lo as usize, hi)
}

/// absl::uniform<unsigned T>(bitgen)
///
/// Overload of uniform() using the minimum and maximum values of a given type
/// `T` (which must be unsigned), returning a value of type `unsigned T`
pub unsafe fn uniform(urbg: *mut BitGen) -> u32 {
    // NOLINT(runtime/references)
    DistributionCaller::<BitGen>::call(urbg)
}

/// -----------------------------------------------------------------------------
/// absl::bernoulli(bitgen, p)
/// -----------------------------------------------------------------------------
///
/// `absl::bernoulli` produces a random boolean value, with probability `p`
/// (where 0.0 <= p <= 1.0) equaling `true`.
///
/// Prefer `absl::bernoulli` to produce boolean values over other alternatives
/// such as comparing an `absl::uniform()` value to a specific output.
///
/// See https://en.wikipedia.org/wiki/Bernoulli_distribution
///
/// Example:
///
///   absl::BitGen bitgen;
///   ...
///   if (absl::bernoulli(bitgen, 1.0/3721.0)) {
///     std::cout << "Asteroid field navigation successful.";
///   }
pub unsafe fn bernoulli(urbg: *mut BitGenRef, p: f64) -> bool {
    DistributionCaller::<BitGenRef>::call_f64::<bool, bernoulli_distribution>(urbg, p)
}

/// -----------------------------------------------------------------------------
/// absl::poisson<T>(bitgen, mean = 1)
/// -----------------------------------------------------------------------------
///
/// `absl::poisson` produces discrete probabilities for a given number of events
/// occurring within a fixed interval within the closed interval [0, max]. `T`
/// must be an integral type.
///
/// See https://en.wikipedia.org/wiki/Poisson_distribution
///
/// Example:
///
///   absl::BitGen bitgen;
///   ...
///   int requests_per_minute = absl::poisson<int>(bitgen, 3.2);
pub unsafe fn poisson(urbg: *mut BitGenRef, mean: f64) -> i32 {
    DistributionCaller::<BitGenRef>::call_f64::<i32, poisson_distribution<i32>>(urbg, mean)
}

/// -----------------------------------------------------------------------------
/// absl::zipf<T>(bitgen, hi = max, q = 2, v = 1)
/// -----------------------------------------------------------------------------
///
/// `absl::zipf` produces discrete probabilities commonly used for modelling of
/// rare events over the closed interval [0, hi]. The parameters `v` and `q`
/// determine the skew of the distribution. `T`  must be an integral type, but
/// may be inferred from the type of `hi`.
///
/// See http://mathworld.wolfram.com/ZipfDistribution.html
///
/// Example:
///
///   absl::BitGen bitgen;
///   ...
///   int term_rank = absl::zipf<int>(bitgen);
pub unsafe fn zipf<IntType: Copy>(urbg: *mut BitGenRef, hi: IntType, q: f64, v: f64) -> IntType
where
    DistributionCaller<BitGenRef>:
        ImplIntervalClosedClosedTag<IntType, f64, IntType, zipf_distribution<IntType>, *mut IntType, *mut f64>,
{
    DistributionCaller::<BitGenRef>::call::<IntType, f64, IntType, zipf_distribution<IntType>>(urbg, hi, q, v)
}

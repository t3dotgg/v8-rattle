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
// From third_party/abseil-cpp/absl/random/bernoulli_distribution.h

use crate::lib::__random::mersenne_twister_engine::mt19937;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::internal::fast_uniform_bits::FastUniformBits;

/// absl::bernoulli_distribution is a drop in replacement for
/// std::bernoulli_distribution. It guarantees that (given a perfect
/// UniformRandomBitGenerator) the acceptance probability is *exactly* equal to
/// the given double.
///
/// The implementation assumes that double is IEEE754
#[repr(C)]
#[derive(Clone, Copy)]
pub struct bernoulli_distribution {
    pub param_: bernoulli_distribution_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bernoulli_distribution_param_type {
    pub prob_: f64,
}

impl bernoulli_distribution_param_type {
    #[inline]
    pub unsafe fn new(p: f64) -> Self { Self { prob_: p } }

    #[inline]
    pub unsafe fn p(self) -> f64 { self.prob_ }
}

impl bernoulli_distribution {
    #[inline]
    pub unsafe fn new(p: f64) -> Self { Self { param_: bernoulli_distribution_param_type::new(p) } }

    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, g: *mut BitGenRef) -> bool {
        // NOLINT(runtime/references)
        Self::Generate_BitGenRef((*this).param_.p(), g)
    }

    #[inline]
    pub unsafe fn call_mt19937(this: *mut Self, g: *mut mt19937) -> bool {
        // NOLINT(runtime/references)
        Self::Generate_mt19937((*this).param_.p(), g)
    }

    pub const kP32: usize = 1 << 32;

    /// NOLINT(runtime/references)
    pub unsafe fn Generate_BitGenRef(mut p: f64, g: *mut BitGenRef) -> bool {
        // NOLINT(runtime/references)
        let mut fast_u32 = rt::room!(FastUniformBits<u32>);
        loop {
            // There are two aspects of the definition of `c` below that are worth
            // commenting on.  First, because `p` is in the range [0, 1], `c` is in the
            // range [0, 2^32] which does not fit in a uint32_t and therefore requires
            // 64 bits.
            //
            // Second, `c` is constructed by first casting explicitly to a signed
            // integer and then casting explicitly to an unsigned integer of the same
            // size.  This is done because the hardware conversion instructions produce
            // signed integers from double; if taken as a uint64_t the conversion would
            // be wrong for doubles greater than 2^63 (not relevant in this use-case).
            // If converted directly to an unsigned integer, the compiler would end up
            // emitting code to handle such large values that are not relevant due to
            // the known bounds on `c`.  To avoid these extra instructions this
            // implementation converts first to the signed type and then convert to
            // unsigned (which is a no-op).
            let c = rt::f64_to_isize(p * Self::kP32 as f64) as usize;
            let v =
                FastUniformBits::<u32>::random_internal_call_BitGenRef_BitGenRef_ref_122_5752d(&raw mut fast_u32, g);
            // FAST PATH: this path fails with probability 1/2^32.  Note that simply
            // returning v <= c would approximate P very well (up to an absolute error
            // of 1/2^32); the slow path (taken in that range of possible error, in the
            // case of equality) eliminates the remaining error.
            if v as usize != c {
                return (v as usize) < c;
            }
            // It is guaranteed that `q` is strictly less than 1, because if `q` were
            // greater than or equal to 1, the same would be true for `p`. Certainly `p`
            // cannot be greater than 1, and if `p == 1`, then the fast path would
            // necessary have been taken already.
            let q = c as f64 / Self::kP32 as f64;
            // The probability of acceptance on the fast path is `q` and so the
            // probability of acceptance here should be `p - q`.
            //
            // Note that `q` is obtained from `p` via some shifts and conversions, the
            // upshot of which is that `q` is simply `p` with some of the
            // least-significant bits of its mantissa set to zero. This means that the
            // difference `p - q` will not have any rounding errors. To see why, pretend
            // that double has 10 bits of resolution and q is obtained from `p` in such
            // a way that the 4 least-significant bits of its mantissa are set to zero.
            // For example:
            //   p   = 1.1100111011 * 2^-1
            //   q   = 1.1100110000 * 2^-1
            // p - q = 1.011        * 2^-8
            // The difference `p - q` has exactly the nonzero mantissa bits that were
            // "lost" in `q` producing a number which is certainly representable in a
            // double.
            let left = p - q;
            // By construction, the probability of being on this slow path is 1/2^32, so
            // P(accept in slow path) = P(accept| in slow path) * P(slow path),
            // which means the probability of acceptance here is `1 / (left * kP32)`:
            let here = left * Self::kP32 as f64;
            // The simplest way to compute the result of this trial is to repeat the
            // whole algorithm with the new probability. This terminates because even
            // given  arbitrarily unfriendly "random" bits, each iteration either
            // multiplies a tiny probability by 2^32 (if c == 0) or strips off some
            // number of nonzero mantissa bits. That process is bounded.
            if here == 0.0 {
                return false;
            }
            p = here;
        }
    }

    pub unsafe fn Generate_mt19937(mut p: f64, g: *mut mt19937) -> bool {
        // NOLINT(runtime/references)
        let mut fast_u32 = rt::room!(FastUniformBits<u32>);
        loop {
            // There are two aspects of the definition of `c` below that are worth
            // commenting on.  First, because `p` is in the range [0, 1], `c` is in the
            // range [0, 2^32] which does not fit in a uint32_t and therefore requires
            // 64 bits.
            //
            // Second, `c` is constructed by first casting explicitly to a signed
            // integer and then casting explicitly to an unsigned integer of the same
            // size.  This is done because the hardware conversion instructions produce
            // signed integers from double; if taken as a uint64_t the conversion would
            // be wrong for doubles greater than 2^63 (not relevant in this use-case).
            // If converted directly to an unsigned integer, the compiler would end up
            // emitting code to handle such large values that are not relevant due to
            // the known bounds on `c`.  To avoid these extra instructions this
            // implementation converts first to the signed type and then convert to
            // unsigned (which is a no-op).
            let c = rt::f64_to_isize(p * Self::kP32 as f64) as usize;
            let v = FastUniformBits::<u32>::random_internal_call_mt19937_mt19937_ref_122_75360(&raw mut fast_u32, g);
            // FAST PATH: this path fails with probability 1/2^32.  Note that simply
            // returning v <= c would approximate P very well (up to an absolute error
            // of 1/2^32); the slow path (taken in that range of possible error, in the
            // case of equality) eliminates the remaining error.
            if v as usize != c {
                return (v as usize) < c;
            }
            // It is guaranteed that `q` is strictly less than 1, because if `q` were
            // greater than or equal to 1, the same would be true for `p`. Certainly `p`
            // cannot be greater than 1, and if `p == 1`, then the fast path would
            // necessary have been taken already.
            let q = c as f64 / Self::kP32 as f64;
            // The probability of acceptance on the fast path is `q` and so the
            // probability of acceptance here should be `p - q`.
            //
            // Note that `q` is obtained from `p` via some shifts and conversions, the
            // upshot of which is that `q` is simply `p` with some of the
            // least-significant bits of its mantissa set to zero. This means that the
            // difference `p - q` will not have any rounding errors. To see why, pretend
            // that double has 10 bits of resolution and q is obtained from `p` in such
            // a way that the 4 least-significant bits of its mantissa are set to zero.
            // For example:
            //   p   = 1.1100111011 * 2^-1
            //   q   = 1.1100110000 * 2^-1
            // p - q = 1.011        * 2^-8
            // The difference `p - q` has exactly the nonzero mantissa bits that were
            // "lost" in `q` producing a number which is certainly representable in a
            // double.
            let left = p - q;
            // By construction, the probability of being on this slow path is 1/2^32, so
            // P(accept in slow path) = P(accept| in slow path) * P(slow path),
            // which means the probability of acceptance here is `1 / (left * kP32)`:
            let here = left * Self::kP32 as f64;
            // The simplest way to compute the result of this trial is to repeat the
            // whole algorithm with the new probability. This terminates because even
            // given  arbitrarily unfriendly "random" bits, each iteration either
            // multiplies a tiny probability by 2^32 (if c == 0) or strips off some
            // number of nonzero mantissa bits. That process is bounded.
            if here == 0.0 {
                return false;
            }
            p = here;
        }
    }
}

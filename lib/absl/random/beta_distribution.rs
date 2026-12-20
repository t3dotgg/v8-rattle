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
// From third_party/abseil-cpp/absl/random/beta_distribution.h

use crate::imports::{exp, log_with_x};
use crate::lib::math;
use crate::lib::absl::random::internal::fast_uniform_bits::FastUniformBits;
use crate::lib::absl::random::internal::generate_real::{
    generate_real_from_bits_generate_positive_tag_f32_no_include_zero,
    generate_real_from_bits_generate_positive_tag_f64_no_include_zero,
};
use crate::lib::math::{isfinite, isfinite_f64, isinf, isinf_f64, log, sqrt};
use crate::test_::unittests::copies::lib::absl::random::internal::fast_uniform_bits::{
    GENERATE_ITERS, GENERATE_MIN, GENERATE_SHIFT,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

/// absl::beta_distribution:
/// Generate a floating-point variate conforming to a Beta distribution:
///   pdf(x) \propto x^(alpha-1) * (1-x)^(beta-1),
/// where the params alpha and beta are both strictly positive real values.
///
/// The support is the open interval (0, 1), but the return value might be equal
/// to 0 or 1, due to numerical errors when alpha and beta are very different.
///
/// Usage note: One usage is that alpha and beta are counts of number of
/// successes and failures. When the total number of trials are large, consider
/// approximating a beta distribution with a Gaussian distribution with the same
/// mean and variance. One could use the skewness, which depends only on the
/// smaller of alpha and beta when the number of trials are sufficiently large,
/// to quantify how far a beta distribution is from the normal distribution.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct beta_distribution<RealType> {
    pub param: beta_distribution_param_type<RealType>,
    pub fast_u64: FastUniformBits<usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct beta_distribution_param_type<RealType> {
    pub alpha: RealType,
    pub beta: RealType,
    /// the smaller of {alpha, beta}, or 1.0/alpha_ in JOEHNK
    pub a: RealType,
    /// the larger of {alpha, beta}, or 1.0/beta_ in JOEHNK
    pub b: RealType,
    /// alpha + beta, or the result in degenerate cases
    pub x: RealType,
    /// log(x_)
    pub log_x: RealType,
    /// "beta" in Cheng
    pub y: RealType,
    /// "gamma" in Cheng
    pub gamma: RealType,
    pub method: ParamTypeMethod,
    /// Placing this last for optimal alignment.
    /// Whether alpha != a_, i.e. true iff alpha > beta.
    pub inverted: bool,
}

pub type ParamTypeMethod = u32;
/// Uses algorithm Joehnk
pub const JOEHNK: ParamTypeMethod = 0;
/// Uses algorithm BA in Cheng
pub const CHENG_BA: ParamTypeMethod = 1;
/// Uses algorithm BB in Cheng
pub const CHENG_BB: ParamTypeMethod = 2;
// Note: See also:
//   Hung et al. Evaluation of beta generation algorithms. Communications
//   in Statistics-Simulation and Computation 38.4 (2009): 750-770.
// especially:
//   Zechner, Heinz, and Ernst Stadlober. Generating beta variates via
//   patchwork rejection. Computing 50.1 (1993): 1-18.

/// a_ is abnormally small.
pub const DEGENERATE_SMALL: ParamTypeMethod = 3;
/// a_ is abnormally large.
pub const DEGENERATE_LARGE: ParamTypeMethod = 4;

impl beta_distribution_param_type<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, alpha: f64, beta: f64) {
        (*this).alpha = alpha;
        (*this).beta = beta;
        (*this).a = 0.0;
        (*this).b = 0.0;
        (*this).x = 0.0;
        (*this).log_x = 0.0;
        (*this).y = 0.0;
        (*this).gamma = 0.0;
        (*this).method = 0;
        (*this).inverted = false;
        if alpha == 0.0 || beta == 0.0 {
            (*this).method = DEGENERATE_SMALL;
            (*this).x = if alpha >= beta { 1i32 } else { 0i32 } as f64;
            return;
        }
        // a_ = min(beta, alpha), b_ = max(beta, alpha).
        if beta < alpha {
            (*this).inverted = true;
            (*this).a = beta;
            (*this).b = alpha;
        } else {
            (*this).inverted = false;
            (*this).a = alpha;
            (*this).b = beta;
        }
        if (*this).a <= 1.0 && (*this).b >= Self::threshold_for_large_a() {
            (*this).method = DEGENERATE_SMALL;
            (*this).x = if (*this).inverted { 1.0 } else { 0.0 };
            return;
        }
        // For threshold values, see also:
        // Evaluation of Beta Generation Algorithms, Ying-Chao Hung, et. al.
        // February, 2009.
        if ((*this).b < 1.0 && (*this).a + (*this).b <= 1.2) || (*this).a <= Self::threshold_for_small_a() {
            // Choose Joehnk over Cheng when it's faster or when Cheng encounters
            // numerical issues.
            (*this).method = JOEHNK;
            (*this).a = 1.0 / (*this).alpha;
            (*this).b = 1.0 / (*this).beta;
            if isinf_f64((*this).a) || isinf_f64((*this).b) {
                (*this).method = DEGENERATE_SMALL;
                (*this).x = if (*this).inverted { 1.0 } else { 0.0 };
            }
            return;
        }
        if (*this).a >= Self::threshold_for_large_a() {
            (*this).method = DEGENERATE_LARGE;
            // Note: on PPC for long double, evaluating
            // `std::numeric_limits::max() / threshold_for_large_a` results in NaN.
            let r = (*this).a / (*this).b;
            (*this).x = if (*this).inverted { 1.0 } else { r } / (1.0 + r);
            return;
        }
        (*this).x = (*this).a + (*this).b;
        (*this).log_x = log_with_x((*this).x);
        if (*this).a <= 1.0 {
            (*this).method = CHENG_BA;
            (*this).y = 1.0 / (*this).a;
            (*this).gamma = (*this).a + (*this).a;
            return;
        }
        (*this).method = CHENG_BB;
        let r = ((*this).a - 1.0) / ((*this).b - 1.0);
        (*this).y = rt::math::sqrt((1.0 + r) / ((*this).b * r * 2.0 - r + 1.0));
        (*this).gamma = (*this).a + 1.0 / (*this).y;
    }

    // MSVC does not have constexpr implementations for std::log and std::exp
    // so they are computed at runtime.

    /// The threshold for whether std::exp(1/a) is finite.
    /// Note that this value is quite large, and a smaller a_ is NOT abnormal.
    #[inline]
    pub unsafe fn threshold_for_small_a() -> f64 { 1.0 / log_with_x(f64::MAX) }

    /// The threshold for whether a * std::log(a) is finite.
    #[inline]
    pub unsafe fn threshold_for_large_a() -> f64 {
        exp(log_with_x(f64::MAX) - log_with_x(log_with_x(f64::MAX)) - Self::threshold_padding())
    }

    /// Pad the threshold for large A for long double on PPC. This is done via a
    /// template specialization below.
    #[inline]
    pub unsafe fn threshold_padding() -> f64 { 0.0 }
}

impl beta_distribution_param_type<f32> {
    #[inline]
    pub unsafe fn new(alpha: f32, beta: f32) -> Self {
        let mut this =
            Self { alpha, beta, a: 0.0, b: 0.0, x: 0.0, log_x: 0.0, y: 0.0, gamma: 0.0, method: 0, inverted: false };
        if alpha == 0.0 || beta == 0.0 {
            this.method = DEGENERATE_SMALL;
            this.x = if alpha >= beta { 1i32 } else { 0i32 } as f32;
            return this;
        }
        // a_ = min(beta, alpha), b_ = max(beta, alpha).
        if beta < alpha {
            this.inverted = true;
            this.a = beta;
            this.b = alpha;
        } else {
            this.inverted = false;
            this.a = alpha;
            this.b = beta;
        }
        if this.a <= 1.0 && this.b >= Self::threshold_for_large_a() {
            this.method = DEGENERATE_SMALL;
            this.x = if this.inverted { 1.0 } else { 0.0 };
            return this;
        }
        // For threshold values, see also:
        // Evaluation of Beta Generation Algorithms, Ying-Chao Hung, et. al.
        // February, 2009.
        if ((this.b as f64) < 1.0 && (this.a + this.b) as f64 <= 1.2) || this.a <= Self::threshold_for_small_a() {
            // Choose Joehnk over Cheng when it's faster or when Cheng encounters
            // numerical issues.
            this.method = JOEHNK;
            this.a = 1.0 / this.alpha;
            this.b = 1.0 / this.beta;
            if isinf(this.a) || isinf(this.b) {
                this.method = DEGENERATE_SMALL;
                this.x = if this.inverted { 1.0 } else { 0.0 };
            }
            return this;
        }
        if this.a >= Self::threshold_for_large_a() {
            this.method = DEGENERATE_LARGE;
            // Note: on PPC for long double, evaluating
            // `std::numeric_limits::max() / threshold_for_large_a` results in NaN.
            let r = this.a / this.b;
            this.x = if this.inverted { 1.0 } else { r } / (1.0 + r);
            return this;
        }
        this.x = this.a + this.b;
        this.log_x = log(this.x);
        if this.a <= 1.0 {
            this.method = CHENG_BA;
            this.y = 1.0 / this.a;
            this.gamma = this.a + this.a;
            return this;
        }
        this.method = CHENG_BB;
        let r = (this.a - 1.0) / (this.b - 1.0);
        this.y = sqrt((1.0 + r) / (this.b * r * 2.0 - r + 1.0));
        this.gamma = this.a + 1.0 / this.y;
        this
    }

    #[inline]
    pub unsafe fn threshold_for_small_a() -> f32 { 1.0 / log(f32::MAX) }

    #[inline]
    pub unsafe fn threshold_for_large_a() -> f32 {
        math::exp(log(f32::MAX) - log(log(f32::MAX)) - Self::threshold_padding())
    }

    #[inline]
    pub unsafe fn threshold_padding() -> f32 { 0.0 }
}

impl beta_distribution<f64> {
    #[inline]
    pub unsafe fn new(alpha: f64, beta: f64) -> Self {
        let mut this =
            Self { param: rt::room!(beta_distribution_param_type<f64>), fast_u64: rt::room!(FastUniformBits<usize>) };
        beta_distribution_param_type::<f64>::construct(&raw mut this.param, alpha, beta);
        this
    }

    #[inline]
    pub unsafe fn degenerate_case(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f64>,
    ) -> f64 {
        if (*p).method == DEGENERATE_SMALL && (*p).alpha == (*p).beta {
            // Returns 0 or 1 with equal probability.
            let mut fast_u8 = rt::room!(FastUniformBits<u8>);
            // pick any single bit.
            return ((FastUniformBits::<u8>::call::<FuzzingMockStream, 0, 0, 0>(&raw mut fast_u8, g) & 0x10) != 0) as u8
                as f64;
        }
        (*p).x
    }

    pub unsafe fn algorithm_joehnk(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f64>,
    ) -> f64 {
        // Based on Joehnk, M. D. Erzeugung von betaverteilten und gammaverteilten
        // Zufallszahlen. Metrika 8.1 (1964): 5-15.
        // This method is described in Knuth, Vol 2 (Third Edition), pp 134.

        let mut u = 0.0f64;
        let mut v = 0.0f64;
        let mut x = 0.0f64;
        let mut y = 0.0f64;
        let mut z = 0.0f64;
        loop {
            u = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            );
            v = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            );
            // Direct method. std::pow is slow for float, so rely on the optimizer to
            // remove the std::pow() path for that case.
            x = rt::math::pow(u, (*p).a);
            y = rt::math::pow(v, (*p).b);
            z = x + y;
            if z > 1.0 {
                // Reject if and only if `x + y > 1.0`
                continue;
            }
            if z > 0.0 {
                // When both alpha and beta are small, x and y are both close to 0, so
                // divide by (x+y) directly may result in nan.
                return x / z;
            }
            // Log transform.
            // x = log( pow(u, p.a_) ), y = log( pow(v, p.b_) )
            // since u, v <= 1.0,  x, y < 0.
            x = log_with_x(u) * (*p).a;
            y = log_with_x(v) * (*p).b;
            if !isfinite_f64(x) || !isfinite_f64(y) {
                continue;
            }
            // z = log( pow(u, a) + pow(v, b) )
            z = if x > y { x + log_with_x(1.0 + exp(y - x)) } else { y + log_with_x(1.0 + exp(x - y)) };
            // Reject iff log(x+y) > 0.
            if z > 0.0 {
                continue;
            }
            return exp(x - z);
        }
    }

    pub unsafe fn algorithm_cheng(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f64>,
    ) -> f64 {
        // Based on Cheng, Russell CH. Generating beta variates with nonintegral
        // shape parameters. Communications of the ACM 21.4 (1978): 317-322.
        // (https://dl.acm.org/citation.cfm?id=359482).
        let use_algorithm_ba = (*p).method == CHENG_BA;
        let mut u1 = 0.0f64;
        let mut u2 = 0.0f64;
        let mut v = 0.0f64;
        let mut w = 0.0f64;
        let mut z = 0.0f64;
        let mut r = 0.0f64;
        let mut s = 0.0f64;
        let mut t = 0.0f64;
        let mut bw_inv = 0.0f64;
        let mut lhs = 0.0f64;
        loop {
            u1 = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            );
            u2 = generate_real_from_bits_generate_positive_tag_f64_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            );
            v = (*p).y * log_with_x(u1 / (1.0 - u1));
            w = (*p).a * exp(v);
            bw_inv = 1.0 / ((*p).b + w);
            r = (*p).gamma * v - LOG_FOUR_F64;
            s = (*p).a + r - w;
            z = u1 * u1 * u2;
            if !use_algorithm_ba && s + ALGORITHM_CHENG_S_F64 >= 5.0 * z {
                break;
            }
            t = log_with_x(z);
            if !use_algorithm_ba && s >= t {
                break;
            }
            lhs = (*p).x * ((*p).log_x + log_with_x(bw_inv)) + r;
            if lhs >= t {
                break;
            }
        }
        if (*p).inverted { 1.0 - w * bw_inv } else { w * bw_inv }
    }
}

impl beta_distribution<f32> {
    #[inline]
    pub unsafe fn new(alpha: f32, beta: f32) -> Self {
        Self {
            param: beta_distribution_param_type::<f32>::new(alpha, beta),
            fast_u64: rt::room!(FastUniformBits<usize>),
        }
    }

    #[inline]
    pub unsafe fn degenerate_case(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f32>,
    ) -> f32 {
        if (*p).method == DEGENERATE_SMALL && (*p).alpha == (*p).beta {
            // Returns 0 or 1 with equal probability.
            let mut fast_u8 = rt::room!(FastUniformBits<u8>);
            // pick any single bit.
            return ((FastUniformBits::<u8>::call::<FuzzingMockStream, 0, 0, 0>(&raw mut fast_u8, g) & 0x10) != 0) as u8
                as f32;
        }
        (*p).x
    }

    pub unsafe fn algorithm_joehnk(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f32>,
    ) -> f32 {
        // Based on Joehnk, M. D. Erzeugung von betaverteilten und gammaverteilten
        // Zufallszahlen. Metrika 8.1 (1964): 5-15.
        // This method is described in Knuth, Vol 2 (Third Edition), pp 134.

        let mut u = 0.0f32;
        let mut v = 0.0f32;
        let mut x = 0.0f32;
        let mut y = 0.0f32;
        let mut z = 0.0f32;
        loop {
            u = generate_real_from_bits_generate_positive_tag_f32_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            );
            v = generate_real_from_bits_generate_positive_tag_f32_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            );
            // Direct method. std::pow is slow for float, so rely on the optimizer to
            // remove the std::pow() path for that case.
            // Log transform.
            // x = log( pow(u, p.a_) ), y = log( pow(v, p.b_) )
            // since u, v <= 1.0,  x, y < 0.
            x = log(u) * (*p).a;
            y = log(v) * (*p).b;
            if !isfinite(x) || !isfinite(y) {
                continue;
            }
            // z = log( pow(u, a) + pow(v, b) )
            z = if x > y { x + log(1.0 + math::exp(y - x)) } else { y + log(1.0 + math::exp(x - y)) };
            // Reject iff log(x+y) > 0.
            if z > 0.0 {
                continue;
            }
            return math::exp(x - z);
        }
    }

    pub unsafe fn algorithm_cheng(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f32>,
    ) -> f32 {
        // Based on Cheng, Russell CH. Generating beta variates with nonintegral
        // shape parameters. Communications of the ACM 21.4 (1978): 317-322.
        // (https://dl.acm.org/citation.cfm?id=359482).
        let use_algorithm_ba = (*p).method == CHENG_BA;
        let mut u1 = 0.0f32;
        let mut u2 = 0.0f32;
        let mut v = 0.0f32;
        let mut w = 0.0f32;
        let mut z = 0.0f32;
        let mut r = 0.0f32;
        let mut s = 0.0f32;
        let mut t = 0.0f32;
        let mut bw_inv = 0.0f32;
        let mut lhs = 0.0f32;
        loop {
            u1 = generate_real_from_bits_generate_positive_tag_f32_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            );
            u2 = generate_real_from_bits_generate_positive_tag_f32_no_include_zero(
                FastUniformBits::<usize>::call::<
                    FuzzingMockStream,
                    { GENERATE_MIN },
                    { GENERATE_ITERS },
                    { GENERATE_SHIFT },
                >(&raw mut (*this).fast_u64, g),
                0,
            );
            v = (*p).y * log(u1 / (1.0 - u1));
            w = (*p).a * math::exp(v);
            bw_inv = 1.0 / ((*p).b + w);
            r = (*p).gamma * v - LOG_FOUR_F32;
            s = (*p).a + r - w;
            z = u1 * u1 * u2;
            if !use_algorithm_ba && s + ALGORITHM_CHENG_S_F32 >= 5.0 * z {
                break;
            }
            t = log(z);
            if !use_algorithm_ba && s >= t {
                break;
            }
            lhs = (*p).x * ((*p).log_x + log(bw_inv)) + r;
            if lhs >= t {
                break;
            }
        }
        if (*p).inverted { 1.0 - w * bw_inv } else { w * bw_inv }
    }
}

impl<RealType: Copy> beta_distribution<RealType> {
    /// Generating functions
    #[inline]
    pub unsafe fn call(this: *mut Self, g: *mut FuzzingMockStream) -> RealType
    where
        Self: AlgorithmJoehnk<RealType> + AlgorithmCheng<RealType> + DegenerateCase<RealType>,
    {
        // NOLINT(runtime/references)
        Self::call_with_p(this, g, &raw const (*this).param)
    }

    pub unsafe fn call_with_p(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<RealType>,
    ) -> RealType
    where
        Self: AlgorithmJoehnk<RealType> + AlgorithmCheng<RealType> + DegenerateCase<RealType>,
    {
        match (*p).method {
            JOEHNK => <Self as AlgorithmJoehnk<RealType>>::algorithm_joehnk(this, g, p),
            CHENG_BA | CHENG_BB => <Self as AlgorithmCheng<RealType>>::algorithm_cheng(this, g, p),
            _ => <Self as DegenerateCase<RealType>>::degenerate_case(this, g, p),
        }
    }
}

/// Based on Cheng, Russell CH. Generating beta variates with nonintegral
/// shape parameters. Communications of the ACM 21.4 (1978): 317-322.
/// (https://dl.acm.org/citation.cfm?id=359482).
/// log(4)
pub const LOG_FOUR_F32: f32 = 1.3862944;

pub const LOG_FOUR_F64: f64 = 1.3862943611198906;

/// 1+log(5)
pub const ALGORITHM_CHENG_S_F32: f32 = 2.609438;

pub const ALGORITHM_CHENG_S_F64: f64 = 2.6094379124341005;

rt::forward!(beta_distribution<f64> as DegenerateCase<f64>: degenerate_case(this: *mut Self, g: *mut FuzzingMockStream, p: *const beta_distribution_param_type<f64>) -> f64 = beta_distribution::<f64>::degenerate_case);
rt::forward!(beta_distribution<f32> as DegenerateCase<f32>: degenerate_case(this: *mut Self, g: *mut FuzzingMockStream, p: *const beta_distribution_param_type<f32>) -> f32 = beta_distribution::<f32>::degenerate_case);
rt::forward!(beta_distribution<f64> as AlgorithmJoehnk<f64>: algorithm_joehnk(this: *mut Self, g: *mut FuzzingMockStream, p: *const beta_distribution_param_type<f64>) -> f64 = beta_distribution::<f64>::algorithm_joehnk);
rt::forward!(beta_distribution<f32> as AlgorithmJoehnk<f32>: algorithm_joehnk(this: *mut Self, g: *mut FuzzingMockStream, p: *const beta_distribution_param_type<f32>) -> f32 = beta_distribution::<f32>::algorithm_joehnk);
rt::forward!(beta_distribution<f64> as AlgorithmCheng<f64>: algorithm_cheng(this: *mut Self, g: *mut FuzzingMockStream, p: *const beta_distribution_param_type<f64>) -> f64 = beta_distribution::<f64>::algorithm_cheng);
rt::forward!(beta_distribution<f32> as AlgorithmCheng<f32>: algorithm_cheng(this: *mut Self, g: *mut FuzzingMockStream, p: *const beta_distribution_param_type<f32>) -> f32 = beta_distribution::<f32>::algorithm_cheng);

pub trait DegenerateCase<RealType>: Sized {
    unsafe fn degenerate_case(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<RealType>,
    ) -> RealType;
}

pub trait AlgorithmJoehnk<RealType>: Sized {
    unsafe fn algorithm_joehnk(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<RealType>,
    ) -> RealType;
}

pub trait AlgorithmCheng<RealType>: Sized {
    unsafe fn algorithm_cheng(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<RealType>,
    ) -> RealType;
}

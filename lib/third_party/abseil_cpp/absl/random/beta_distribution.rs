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

use crate::imports::{exp, log_f64};
use crate::lib::__math::logarithms::log;
use crate::lib::__math::roots::sqrt;
use crate::lib::__math::traits::{isfinite, isfinite_f64, isinf, isinf_f64};
use crate::lib::third_party::abseil_cpp::absl::random::internal::fast_uniform_bits::FastUniformBits;
use crate::lib::third_party::abseil_cpp::absl::random::internal::generate_real::{
    GenerateRealFromBits_f32_GeneratePositiveTag_0, GenerateRealFromBits_f64_GeneratePositiveTag_0,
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
    pub param_: beta_distribution_param_type<RealType>,
    pub fast_u64_: FastUniformBits<usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct beta_distribution_param_type<RealType> {
    pub alpha_: RealType,
    pub beta_: RealType,
    /// the smaller of {alpha, beta}, or 1.0/alpha_ in JOEHNK
    pub a_: RealType,
    /// the larger of {alpha, beta}, or 1.0/beta_ in JOEHNK
    pub b_: RealType,
    /// alpha + beta, or the result in degenerate cases
    pub x_: RealType,
    /// log(x_)
    pub log_x_: RealType,
    /// "beta" in Cheng
    pub y_: RealType,
    /// "gamma" in Cheng
    pub gamma_: RealType,
    pub method_: beta_distribution_param_type_Method,
    /// Placing this last for optimal alignment.
    /// Whether alpha_ != a_, i.e. true iff alpha_ > beta_.
    pub inverted_: bool,
}

impl beta_distribution_param_type<f64> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, alpha: f64, beta: f64) {
        (*this).alpha_ = alpha;
        (*this).beta_ = beta;
        (*this).a_ = 0.0;
        (*this).b_ = 0.0;
        (*this).x_ = 0.0;
        (*this).log_x_ = 0.0;
        (*this).y_ = 0.0;
        (*this).gamma_ = 0.0;
        (*this).method_ = 0;
        (*this).inverted_ = false;
        if alpha == 0.0 || beta == 0.0 {
            (*this).method_ = DEGENERATE_SMALL;
            (*this).x_ = if alpha >= beta { 1i32 } else { 0i32 } as f64;
            return;
        }
        // a_ = min(beta, alpha), b_ = max(beta, alpha).
        if beta < alpha {
            (*this).inverted_ = true;
            (*this).a_ = beta;
            (*this).b_ = alpha;
        } else {
            (*this).inverted_ = false;
            (*this).a_ = alpha;
            (*this).b_ = beta;
        }
        if (*this).a_ <= 1.0 && (*this).b_ >= Self::absl_ThresholdForLargeA_d2c4e() {
            (*this).method_ = DEGENERATE_SMALL;
            (*this).x_ = if (*this).inverted_ { 1.0 } else { 0.0 };
            return;
        }
        // For threshold values, see also:
        // Evaluation of Beta Generation Algorithms, Ying-Chao Hung, et. al.
        // February, 2009.
        if ((*this).b_ < 1.0 && (*this).a_ + (*this).b_ <= 1.2) || (*this).a_ <= Self::absl_ThresholdForSmallA_2ca30() {
            // Choose Joehnk over Cheng when it's faster or when Cheng encounters
            // numerical issues.
            (*this).method_ = JOEHNK;
            (*this).a_ = 1.0 / (*this).alpha_;
            (*this).b_ = 1.0 / (*this).beta_;
            if isinf_f64((*this).a_) || isinf_f64((*this).b_) {
                (*this).method_ = DEGENERATE_SMALL;
                (*this).x_ = if (*this).inverted_ { 1.0 } else { 0.0 };
            }
            return;
        }
        if (*this).a_ >= Self::absl_ThresholdForLargeA_d2c4e() {
            (*this).method_ = DEGENERATE_LARGE;
            // Note: on PPC for long double, evaluating
            // `std::numeric_limits::max() / ThresholdForLargeA` results in NaN.
            let r = (*this).a_ / (*this).b_;
            (*this).x_ = if (*this).inverted_ { 1.0 } else { r } / (1.0 + r);
            return;
        }
        (*this).x_ = (*this).a_ + (*this).b_;
        (*this).log_x_ = log_f64((*this).x_);
        if (*this).a_ <= 1.0 {
            (*this).method_ = CHENG_BA;
            (*this).y_ = 1.0 / (*this).a_;
            (*this).gamma_ = (*this).a_ + (*this).a_;
            return;
        }
        (*this).method_ = CHENG_BB;
        let r = ((*this).a_ - 1.0) / ((*this).b_ - 1.0);
        (*this).y_ = rt::math::sqrt((1.0 + r) / ((*this).b_ * r * 2.0 - r + 1.0));
        (*this).gamma_ = (*this).a_ + 1.0 / (*this).y_;
    }

    // MSVC does not have constexpr implementations for std::log and std::exp
    // so they are computed at runtime.

    /// The threshold for whether std::exp(1/a) is finite.
    /// Note that this value is quite large, and a smaller a_ is NOT abnormal.
    #[inline]
    pub unsafe fn absl_ThresholdForSmallA_2ca30() -> f64 { 1.0 / log_f64(f64::MAX) }

    /// The threshold for whether a * std::log(a) is finite.
    #[inline]
    pub unsafe fn absl_ThresholdForLargeA_d2c4e() -> f64 {
        exp(log_f64(f64::MAX) - log_f64(log_f64(f64::MAX)) - Self::absl_ThresholdPadding_7bb0c())
    }

    /// Pad the threshold for large A for long double on PPC. This is done via a
    /// template specialization below.
    #[inline]
    pub unsafe fn absl_ThresholdPadding_7bb0c() -> f64 { 0.0 }
}

impl beta_distribution_param_type<f32> {
    #[inline]
    pub unsafe fn new(alpha: f32, beta: f32) -> Self {
        let mut this = Self {
            alpha_: alpha,
            beta_: beta,
            a_: 0.0,
            b_: 0.0,
            x_: 0.0,
            log_x_: 0.0,
            y_: 0.0,
            gamma_: 0.0,
            method_: 0,
            inverted_: false,
        };
        if alpha == 0.0 || beta == 0.0 {
            this.method_ = DEGENERATE_SMALL;
            this.x_ = if alpha >= beta { 1i32 } else { 0i32 } as f32;
            return this;
        }
        // a_ = min(beta, alpha), b_ = max(beta, alpha).
        if beta < alpha {
            this.inverted_ = true;
            this.a_ = beta;
            this.b_ = alpha;
        } else {
            this.inverted_ = false;
            this.a_ = alpha;
            this.b_ = beta;
        }
        if this.a_ <= 1.0 && this.b_ >= Self::absl_ThresholdForLargeA_519d1() {
            this.method_ = DEGENERATE_SMALL;
            this.x_ = if this.inverted_ { 1.0 } else { 0.0 };
            return this;
        }
        // For threshold values, see also:
        // Evaluation of Beta Generation Algorithms, Ying-Chao Hung, et. al.
        // February, 2009.
        if ((this.b_ as f64) < 1.0 && (this.a_ + this.b_) as f64 <= 1.2)
            || this.a_ <= Self::absl_ThresholdForSmallA_d2f15()
        {
            // Choose Joehnk over Cheng when it's faster or when Cheng encounters
            // numerical issues.
            this.method_ = JOEHNK;
            this.a_ = 1.0 / this.alpha_;
            this.b_ = 1.0 / this.beta_;
            if isinf(this.a_) || isinf(this.b_) {
                this.method_ = DEGENERATE_SMALL;
                this.x_ = if this.inverted_ { 1.0 } else { 0.0 };
            }
            return this;
        }
        if this.a_ >= Self::absl_ThresholdForLargeA_519d1() {
            this.method_ = DEGENERATE_LARGE;
            // Note: on PPC for long double, evaluating
            // `std::numeric_limits::max() / ThresholdForLargeA` results in NaN.
            let r = this.a_ / this.b_;
            this.x_ = if this.inverted_ { 1.0 } else { r } / (1.0 + r);
            return this;
        }
        this.x_ = this.a_ + this.b_;
        this.log_x_ = log(this.x_);
        if this.a_ <= 1.0 {
            this.method_ = CHENG_BA;
            this.y_ = 1.0 / this.a_;
            this.gamma_ = this.a_ + this.a_;
            return this;
        }
        this.method_ = CHENG_BB;
        let r = (this.a_ - 1.0) / (this.b_ - 1.0);
        this.y_ = sqrt((1.0 + r) / (this.b_ * r * 2.0 - r + 1.0));
        this.gamma_ = this.a_ + 1.0 / this.y_;
        this
    }

    #[inline]
    pub unsafe fn absl_ThresholdForSmallA_d2f15() -> f32 { 1.0 / log(f32::MAX) }

    #[inline]
    pub unsafe fn absl_ThresholdForLargeA_519d1() -> f32 {
        crate::lib::__math::exponential_functions::exp(
            log(f32::MAX) - log(log(f32::MAX)) - Self::absl_ThresholdPadding_54264(),
        )
    }

    #[inline]
    pub unsafe fn absl_ThresholdPadding_54264() -> f32 { 0.0 }
}

pub type beta_distribution_param_type_Method = u32;
/// Uses algorithm Joehnk
pub const JOEHNK: beta_distribution_param_type_Method = 0;
/// Uses algorithm BA in Cheng
pub const CHENG_BA: beta_distribution_param_type_Method = 1;
/// Uses algorithm BB in Cheng
pub const CHENG_BB: beta_distribution_param_type_Method = 2;
// Note: See also:
//   Hung et al. Evaluation of beta generation algorithms. Communications
//   in Statistics-Simulation and Computation 38.4 (2009): 750-770.
// especially:
//   Zechner, Heinz, and Ernst Stadlober. Generating beta variates via
//   patchwork rejection. Computing 50.1 (1993): 1-18.

/// a_ is abnormally small.
pub const DEGENERATE_SMALL: beta_distribution_param_type_Method = 3;
/// a_ is abnormally large.
pub const DEGENERATE_LARGE: beta_distribution_param_type_Method = 4;

impl beta_distribution<f64> {
    #[inline]
    pub unsafe fn new_f64(alpha: f64, beta: f64) -> Self {
        let mut this =
            Self { param_: rt::room!(beta_distribution_param_type<f64>), fast_u64_: rt::room!(FastUniformBits<usize>) };
        beta_distribution_param_type::<f64>::ctor(&raw mut this.param_, alpha, beta);
        this
    }

    /// Generating functions
    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_214_3dc65(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> f64 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_383_4218e(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_DegenerateCase_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_250_40414(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f64>,
    ) -> f64 {
        if (*p).method_ == DEGENERATE_SMALL && (*p).alpha_ == (*p).beta_ {
            // Returns 0 or 1 with equal probability.
            let mut fast_u8 = rt::room!(FastUniformBits<u8>);
            // pick any single bit.
            return ((FastUniformBits::<u8>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_3ed35(
                &raw mut fast_u8,
                g,
            ) & 0x10)
                != 0) as u8 as f64;
        }
        (*p).x_
    }

    pub unsafe fn absl_AlgorithmJoehnk_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_278_ebc93(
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
            u = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            );
            v = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            );
            // Direct method. std::pow is slow for float, so rely on the optimizer to
            // remove the std::pow() path for that case.
            x = rt::math::pow(u, (*p).a_);
            y = rt::math::pow(v, (*p).b_);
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
            x = log_f64(u) * (*p).a_;
            y = log_f64(v) * (*p).b_;
            if !isfinite_f64(x) || !isfinite_f64(y) {
                continue;
            }
            // z = log( pow(u, a) + pow(v, b) )
            z = if x > y { x + log_f64(1.0 + exp(y - x)) } else { y + log_f64(1.0 + exp(x - y)) };
            // Reject iff log(x+y) > 0.
            if z > 0.0 {
                continue;
            }
            return exp(x - z);
        }
    }

    pub unsafe fn absl_AlgorithmCheng_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_336_f0218(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f64>,
    ) -> f64 {
        // Based on Cheng, Russell CH. Generating beta variates with nonintegral
        // shape parameters. Communications of the ACM 21.4 (1978): 317-322.
        // (https://dl.acm.org/citation.cfm?id=359482).
        let use_algorithm_ba = (*p).method_ == CHENG_BA;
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
            u1 = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            );
            u2 = GenerateRealFromBits_f64_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            );
            v = (*p).y_ * log_f64(u1 / (1.0 - u1));
            w = (*p).a_ * exp(v);
            bw_inv = 1.0 / ((*p).b_ + w);
            r = (*p).gamma_ * v - beta_distribution_AlgorithmCheng_FuzzingMockStream_kLogFour;
            s = (*p).a_ + r - w;
            z = u1 * u1 * u2;
            if !use_algorithm_ba && s + beta_distribution_AlgorithmCheng_FuzzingMockStream_kS >= 5.0 * z {
                break;
            }
            t = log_f64(z);
            if !use_algorithm_ba && s >= t {
                break;
            }
            lhs = (*p).x_ * ((*p).log_x_ + log_f64(bw_inv)) + r;
            if lhs >= t {
                break;
            }
        }
        if (*p).inverted_ { 1.0 - w * bw_inv } else { w * bw_inv }
    }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_383_4218e(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f64>,
    ) -> f64 {
        match (*p).method_ {
            JOEHNK => {
                Self::absl_AlgorithmJoehnk_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_278_ebc93(this, g, p)
            }
            CHENG_BA | CHENG_BB => {
                Self::absl_AlgorithmCheng_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_336_f0218(this, g, p)
            }
            _ => Self::absl_DegenerateCase_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_250_40414(this, g, p),
        }
    }
}

impl beta_distribution<f32> {
    #[inline]
    pub unsafe fn new(alpha: f32, beta: f32) -> Self {
        Self {
            param_: beta_distribution_param_type::<f32>::new(alpha, beta),
            fast_u64_: rt::room!(FastUniformBits<usize>),
        }
    }

    #[inline]
    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_214_22d52(
        this: *mut Self,
        g: *mut FuzzingMockStream,
    ) -> f32 {
        // NOLINT(runtime/references)
        Self::absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_383_9f508(
            this,
            g,
            &raw const (*this).param_,
        )
    }

    #[inline]
    pub unsafe fn absl_DegenerateCase_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_250_2d422(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f32>,
    ) -> f32 {
        if (*p).method_ == DEGENERATE_SMALL && (*p).alpha_ == (*p).beta_ {
            // Returns 0 or 1 with equal probability.
            let mut fast_u8 = rt::room!(FastUniformBits<u8>);
            // pick any single bit.
            return ((FastUniformBits::<u8>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_3ed35(
                &raw mut fast_u8,
                g,
            ) & 0x10)
                != 0) as u8 as f32;
        }
        (*p).x_
    }

    pub unsafe fn absl_AlgorithmJoehnk_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_278_d54de(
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
            u = GenerateRealFromBits_f32_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            );
            v = GenerateRealFromBits_f32_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            );
            // Direct method. std::pow is slow for float, so rely on the optimizer to
            // remove the std::pow() path for that case.
            // Log transform.
            // x = log( pow(u, p.a_) ), y = log( pow(v, p.b_) )
            // since u, v <= 1.0,  x, y < 0.
            x = log(u) * (*p).a_;
            y = log(v) * (*p).b_;
            if !isfinite(x) || !isfinite(y) {
                continue;
            }
            // z = log( pow(u, a) + pow(v, b) )
            z = if x > y {
                x + log(1.0 + crate::lib::__math::exponential_functions::exp(y - x))
            } else {
                y + log(1.0 + crate::lib::__math::exponential_functions::exp(x - y))
            };
            // Reject iff log(x+y) > 0.
            if z > 0.0 {
                continue;
            }
            return crate::lib::__math::exponential_functions::exp(x - z);
        }
    }

    pub unsafe fn absl_AlgorithmCheng_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_336_73c2a(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f32>,
    ) -> f32 {
        // Based on Cheng, Russell CH. Generating beta variates with nonintegral
        // shape parameters. Communications of the ACM 21.4 (1978): 317-322.
        // (https://dl.acm.org/citation.cfm?id=359482).
        let use_algorithm_ba = (*p).method_ == CHENG_BA;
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
            u1 = GenerateRealFromBits_f32_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            );
            u2 = GenerateRealFromBits_f32_GeneratePositiveTag_0(
                FastUniformBits::<usize>::random_internal_call_FuzzingMockStream_FuzzingMockStream_ref_122_bae48(
                    &raw mut (*this).fast_u64_,
                    g,
                ),
                0,
            );
            v = (*p).y_ * log(u1 / (1.0 - u1));
            w = (*p).a_ * crate::lib::__math::exponential_functions::exp(v);
            bw_inv = 1.0 / ((*p).b_ + w);
            r = (*p).gamma_ * v - beta_distribution_f32_AlgorithmCheng_FuzzingMockStream_kLogFour;
            s = (*p).a_ + r - w;
            z = u1 * u1 * u2;
            if !use_algorithm_ba && s + beta_distribution_f32_AlgorithmCheng_FuzzingMockStream_kS >= 5.0 * z {
                break;
            }
            t = log(z);
            if !use_algorithm_ba && s >= t {
                break;
            }
            lhs = (*p).x_ * ((*p).log_x_ + log(bw_inv)) + r;
            if lhs >= t {
                break;
            }
        }
        if (*p).inverted_ { 1.0 - w * bw_inv } else { w * bw_inv }
    }

    pub unsafe fn absl_call_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_383_9f508(
        this: *mut Self,
        g: *mut FuzzingMockStream,
        p: *const beta_distribution_param_type<f32>,
    ) -> f32 {
        match (*p).method_ {
            JOEHNK => {
                Self::absl_AlgorithmJoehnk_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_278_d54de(this, g, p)
            }
            CHENG_BA | CHENG_BB => {
                Self::absl_AlgorithmCheng_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_336_73c2a(this, g, p)
            }
            _ => Self::absl_DegenerateCase_FuzzingMockStream_FuzzingMockStream_ref_param_type_ref_250_2d422(this, g, p),
        }
    }
}

/// Based on Cheng, Russell CH. Generating beta variates with nonintegral
/// shape parameters. Communications of the ACM 21.4 (1978): 317-322.
/// (https://dl.acm.org/citation.cfm?id=359482).
/// log(4)
pub const beta_distribution_f32_AlgorithmCheng_FuzzingMockStream_kLogFour: f32 = 1.3862944;

pub const beta_distribution_AlgorithmCheng_FuzzingMockStream_kLogFour: f64 = 1.3862943611198906;

/// 1+log(5)
pub const beta_distribution_f32_AlgorithmCheng_FuzzingMockStream_kS: f32 = 2.609438;

pub const beta_distribution_AlgorithmCheng_FuzzingMockStream_kS: f64 = 2.6094379124341005;

// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/ieee754.cc

use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::src::flags::flags::v8_flags;

pub unsafe fn pow(mut x: f64, y: f64) -> f64 {
    if isnan_f64(y) {
        // 1. If exponent is NaN, return NaN.
        return f64::NAN;
    }
    if isinf_f64(y) && (x == 1.0 || x == -1.0) {
        // 9. If exponent is +∞𝔽, then
        //   b. If abs(ℝ(base)) = 1, return NaN.
        // and
        // 10. If exponent is -∞𝔽, then
        //   b. If abs(ℝ(base)) = 1, return NaN.
        return f64::NAN;
    }
    if isnan_f64(x) {
        // libm pow distinguishes between quiet and signaling NaN; JS doesn't.
        x = f64::NAN;
    }
    // The following special cases just exist to match the optimizing compilers'
    // behavior, which avoid calls to `pow` in those cases.
    if y == 2.0 {
        // x ** 2   ==>   x * x
        return x * x;
    } else if y == 0.5 {
        // x ** 0.5   ==>  sqrt(x), except if x is -Infinity
        if isinf_f64(x) {
            return f64::INFINITY;
        } else {
            // Note the +0 so that we get +0 for -0**0.5 rather than -0.
            return rt::math::sqrt(x + 0.0);
        }
    }
    if (*v8_flags.p()).use_std_math_pow.to_bool() {
        if (*v8_flags.p()).correctness_fuzzer_cross_arch_suppressions.to_bool() {
            if y == 0.0 {
                return 1.0;
            }
            if isnan_f64(x) {
                return x;
            }
            // Return a dummy value to avoid architecture-specific precision
            // differences in std::pow during differential correctness fuzzing.
            return 42.0;
        }
        return rt::math::pow(x, y);
    }
    crate::src::base::ieee754::pow(x, y)
}

// The following is adapted from fdlibm (http://www.netlib.org/fdlibm).
//
// ====================================================
// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//
// Developed at SunSoft, a Sun Microsystems, Inc. business.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
// ====================================================
//
// The original source code covered by the above license above has been
// modified significantly by Google Inc.
// Copyright 2016 the V8 project authors. All rights reserved.
//
// From src/base/ieee754.cc

use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::src::base::macros::bit_cast;
use crate::third_party::llvm_libc::src::src::__support::math::{
    cosh_double_eval, exp_double_eval, sinh_double_eval, tanh_double_eval,
};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub unsafe fn acos(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::acos::acos(x) }

/// acosh(x)
/// Method :
///     Based on
///             acosh(x) = log [ x + sqrt(x*x-1) ]
///     we have
///             acosh(x) := log(x)+ln2, if x is large; else
///             acosh(x) := log(2x-1/(sqrt(x*x-1)+x)) if x>2; else
///             acosh(x) := log1p(t+sqrt(2.0*t+t*t)); where t=x-1.
///
/// Special cases:
///     acosh(x) is NaN with signal if x<1.
///     acosh(NaN) is NaN without signal.
pub unsafe fn acosh(x: f64) -> f64 {
    let mut hx: i32 = 0;
    let mut lx: u32 = 0;
    let bits = bit_cast::<usize, _>(x.p());
    hx = (bits >> 32) as i32;
    lx = (bits & 0xFFFFFFFF) as u32;
    let t: f64;
    if hx < 0x3FF00000 {
        // x < 1
        f64::from_bits(0x7FF4000000000000)
    } else if hx >= 0x41B00000 {
        // x > 2**28
        if hx >= 0x7FF00000 {
            // x is inf of NaN
            x + x
        } else {
            // acosh(huge)=log(2x)
            log(x) + ACOSH_LN2
        }
    } else if ((hx - 0x3FF00000) as u32 | lx) == 0 {
        // acosh(1) = 0
        0.0
    } else if hx > 0x40000000 {
        // 2**28 > x > 2
        t = x * x;
        log(2.0 * x - ACOSH_ONE / (x + rt::math::sqrt(t - ACOSH_ONE)))
    } else {
        // 1<x<2
        t = x - ACOSH_ONE;
        log1p(t + rt::math::sqrt(2.0 * t + t * t))
    }
}

pub const ACOSH_ONE: f64 = 1.0;

/// 0x3FE62E42, 0xFEFA39EF
pub const ACOSH_LN2: f64 = 6.93147180559945286227e-01;

pub unsafe fn asin(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::asin::asin(x) }

/// asinh(x)
/// Method :
///     Based on
///             asinh(x) = sign(x) * log [ |x| + sqrt(x*x+1) ]
///     we have
///     asinh(x) := x  if  1+x*x=1,
///              := sign(x)*(log(x)+ln2)) for large |x|, else
///              := sign(x)*log(2|x|+1/(|x|+sqrt(x*x+1))) if|x|>2, else
///              := sign(x)*log1p(|x| + x^2/(1 + sqrt(1+x^2)))
pub unsafe fn asinh(x: f64) -> f64 {
    let mut t = 0.0f64;
    let mut hx: i32 = 0;
    let bits = bit_cast::<usize, _>(x.p());
    hx = (bits >> 32) as i32;
    let ix = hx & 0x7FFFFFFF;
    if ix >= 0x7FF00000 {
        // x is inf or NaN
        return x + x;
    }
    if ix < 0x3E300000 {
        // |x|<2**-28
        if ASINH_HUGE + x > ASINH_ONE {
            // return x inexact except 0
            return x;
        }
    }
    let w: f64 = if ix > 0x41B00000 {
        // |x| > 2**28
        log(rt::math::fabs(x)) + ASINH_LN2
    } else if ix > 0x40000000 {
        // 2**28 > |x| > 2.0
        t = rt::math::fabs(x);
        log(2.0 * t + ASINH_ONE / (rt::math::sqrt(x * x + ASINH_ONE) + t))
    } else {
        // 2.0 > |x| > 2**-28
        t = x * x;
        log1p(rt::math::fabs(x) + t / (ASINH_ONE + rt::math::sqrt(ASINH_ONE + t)))
    };
    if hx > 0 { w } else { -w }
}

/// 0x3FF00000, 0x00000000
pub const ASINH_ONE: f64 = 1.00000000000000000000e+00;

/// 0x3FE62E42, 0xFEFA39EF
pub const ASINH_LN2: f64 = 6.93147180559945286227e-01;

pub const ASINH_HUGE: f64 = 1.00000000000000000000e+300;

pub unsafe fn atan(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::atan::atan(x) }

pub unsafe fn atan2(y: f64, x: f64) -> f64 {
    crate::third_party::llvm_libc::src::src::__support::math::atan2::atan2(y, x)
}

pub unsafe fn cos(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::cos::cos(x) }

pub unsafe fn exp(x: f64) -> f64 { exp_double_eval::exp(x) }

/// Method :
///   1.Reduced x to positive by atanh(-x) = -atanh(x)
///   2.for x>=0.5
///             1              2x                          x
/// atanh(x) = --- * log(1 + -------) = 0.5 * log1p(2 * --------)
///             2             1 - x                      1 - x
///
///  For x<0.5
/// atanh(x) = 0.5*log1p(2x+2x*x/(1-x))
///
/// Special cases:
/// atanh(x) is NaN if |x| > 1 with signal;
/// atanh(NaN) is that NaN with no signal;
/// atanh(+-1) is +-INF with signal.
pub unsafe fn atanh(mut x: f64) -> f64 {
    let mut hx: i32 = 0;
    let mut lx: u32 = 0;
    let mut bits = bit_cast::<usize, _>(x.p());
    hx = (bits >> 32) as i32;
    lx = (bits & 0xFFFFFFFF) as u32;
    let ix = hx & 0x7FFFFFFF;
    if (ix as u32 | ((lx | negate_with_wraparound(lx as i32) as u32) >> 31)) > 0x3FF00000 {
        // |x|>1
        return f64::from_bits(0x7FF4000000000000);
    }
    if ix == 0x3FF00000 {
        return if x > 0.0 { f64::INFINITY } else { -f64::INFINITY };
    }
    if ix < 0x3E300000 && ATANH_HUGE + x > ATANH_ZERO {
        // x<2**-28
        return x;
    }
    let mut bits = bit_cast::<usize, _>(x.p());
    bits &= 0x0000_0000_FFFF_FFFF;
    bits |= (ix as usize) << 32;
    x = bit_cast::<f64, _>(bits.p());
    let mut t: f64;
    if ix < 0x3FE00000 {
        // x < 0.5
        t = x + x;
        t = 0.5 * log1p(t + t * x / (ATANH_ONE - x));
    } else {
        t = 0.5 * log1p((x + x) / (ATANH_ONE - x));
    }
    if hx >= 0 { t } else { -t }
}

pub const ATANH_HUGE: f64 = 1e300;

pub const ATANH_ONE: f64 = 1.0;

pub const ATANH_ZERO: f64 = 0.0;

pub unsafe fn log(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::log::log(x) }

pub unsafe fn log1p(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::log1p::log1p(x) }

pub unsafe fn log2(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::log2::log2(x) }

pub unsafe fn log10(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::log10::log10(x) }

pub unsafe fn expm1(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::expm1::expm1(x) }

pub unsafe fn cbrt(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::cbrt::cbrt(x) }

pub unsafe fn sin(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::sin::sin(x) }

pub unsafe fn tan(x: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::tan::tan(x) }

pub unsafe fn cosh(x: f64) -> f64 { cosh_double_eval::cosh(x) }

pub unsafe fn pow(x: f64, y: f64) -> f64 { crate::third_party::llvm_libc::src::src::__support::math::pow::pow(x, y) }

pub unsafe fn sinh(x: f64) -> f64 { sinh_double_eval::sinh(x) }

pub unsafe fn tanh(x: f64) -> f64 { tanh_double_eval::tanh(x) }

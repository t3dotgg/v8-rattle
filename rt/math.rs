//! C's functions for floats, by the names of `<math.h>` and of clang's builtins without `__builtin_`. Those that are a few instructions are written out,
//! with the results of glibc's for every value. The others are glibc's own (`rt::libc`), since V8's results depend on their last bit.
//!
//! The rounding mode is always "to nearest".

pub use crate::arith::{fma, fmaf};
pub use crate::direct::{fmod, pow};
pub use crate::libc::{
    acos, acosf, acosh, asin, asinf, asinh, atan, atan2, atan2f, atanf, atanh, cbrt, cbrtf, cos, cosf, cosh, coshf, exp, exp2, exp2f, expf, expm1, expm1f, hypot, hypotf, log, log2, log2f, log10,
    log10f, log1p, log1pf, logf, nextafter, nextafterf, powf, remainder, sin, sincos, sinf, sinh, sinhf, tan, tanf, tanh, tanhf,
};

macro_rules! by_method {
    ($($name:ident $float:ident $method:ident;)*) => { $(
        #[inline(always)]
        pub fn $name(x: $float) -> $float {
            x.$method()
        }
    )* };
}
by_method! {
    fabs f64 abs; fabsf f32 abs; sqrt f64 sqrt; sqrtf f32 sqrt; floor f64 floor; floorf f32 floor; ceil f64 ceil; ceilf f32 ceil; trunc f64 trunc; truncf f32 trunc;
    round f64 round; roundf f32 round; rint f64 round_ties_even; rintf f32 round_ties_even; nearbyint f64 round_ties_even; nearbyintf f32 round_ties_even;
    roundeven f64 round_ties_even; roundevenf f32 round_ties_even;
}

macro_rules! of_two {
    ($($name:ident $float:ident |$x:ident, $y:ident| $value:expr;)*) => { $(
        #[inline(always)]
        pub fn $name($x: $float, $y: $float) -> $float {
            $value
        }
    )* };
}
of_two! {
    copysign f64 |x, y| x.copysign(y); copysignf f32 |x, y| x.copysign(y);
    fmin f64 |x, y| x.min(y); fminf f32 |x, y| x.min(y); fmax f64 |x, y| x.max(y); fmaxf f32 |x, y| x.max(y);
    fmodf f32 |x, y| unsafe { crate::libc::fmodf(x, y) };
}

/// What kind of number a float is, for both sizes.
pub trait Float: Copy {
    fn is_nan(self) -> bool;
    fn is_inf(self) -> bool;
    fn is_finite(self) -> bool;
    fn is_normal(self) -> bool;
    fn is_zero(self) -> bool;
    fn has_sign(self) -> bool;
}

macro_rules! floats {
    ($($float:ident $bits:ident $sign:literal $fraction:literal;)*) => { $(impl Float for $float {
        #[inline(always)]
        fn is_nan(self) -> bool {
            self != self
        }
        #[inline(always)]
        fn is_inf(self) -> bool {
            self.to_bits() << 1 == $float::INFINITY.to_bits() << 1
        }
        #[inline(always)]
        fn is_finite(self) -> bool {
            self.to_bits() << 1 < $float::INFINITY.to_bits() << 1
        }
        #[inline(always)]
        fn is_normal(self) -> bool {
            // The exponent is neither the lowest nor the highest one.
            let low = 1 << ($fraction + 1);
            (self.to_bits() << 1).wrapping_sub(low) < ($float::INFINITY.to_bits() << 1) - low
        }
        #[inline(always)]
        fn is_zero(self) -> bool {
            self == 0.0
        }
        #[inline(always)]
        fn has_sign(self) -> bool {
            self.to_bits() >> $sign != 0
        }
    })* };
}
floats! { f32 u32 31 23; f64 u64 63 52; }

#[inline(always)]
pub fn isnan<T: Float>(x: T) -> bool {
    T::is_nan(x)
}

#[inline(always)]
pub fn isinf<T: Float>(x: T) -> bool {
    T::is_inf(x)
}

/// `__builtin_isinf_sign`: 1, -1 or 0.
#[inline(always)]
pub fn isinf_sign<T: Float>(x: T) -> i32 {
    if !T::is_inf(x) {
        0
    } else if T::has_sign(x) {
        -1
    } else {
        1
    }
}

#[inline(always)]
pub fn isfinite<T: Float>(x: T) -> bool {
    T::is_finite(x)
}

#[inline(always)]
pub fn isnormal<T: Float>(x: T) -> bool {
    T::is_normal(x)
}

#[inline(always)]
pub fn signbit<T: Float>(x: T) -> bool {
    T::has_sign(x)
}

pub const FP_NAN: i32 = 0;
pub const FP_INFINITE: i32 = 1;
pub const FP_ZERO: i32 = 2;
pub const FP_SUBNORMAL: i32 = 3;
pub const FP_NORMAL: i32 = 4;

/// `__builtin_fpclassify`: the first five are what to return.
#[inline(always)]
pub fn fpclassify<T: Float>(nan: i32, infinite: i32, normal: i32, subnormal: i32, zero: i32, x: T) -> i32 {
    if T::is_nan(x) {
        nan
    } else if T::is_inf(x) {
        infinite
    } else if T::is_normal(x) {
        normal
    } else if T::is_zero(x) {
        zero
    } else {
        subnormal
    }
}

macro_rules! parts {
    ($($modf:ident $frexp:ident $ldexp:ident $scalbn:ident $float:ident $bits:ident $fraction:literal $bias:literal $mask:literal $shift_up:literal;)*) => { $(
        /// The part after the point, with the sign of `x`. The part before it goes to `*whole`.
        #[inline]
        pub unsafe fn $modf(x: $float, whole: *mut $float) -> $float {
            let up = x.trunc();
            *whole = up;
            // For infinity there is no difference, and the parts of -3 are -3 and -0.
            if up == x || Float::is_inf(x) { (0.0 as $float).copysign(x) } else { x - up }
        }

        /// `x` as a number from 0.5 to 1 and a power of two, which goes to `*exponent`.
        #[inline]
        pub unsafe fn $frexp(x: $float, exponent: *mut i32) -> $float {
            let size = x.abs();
            if !(size > 0.0 && size < $float::INFINITY) {
                *exponent = 0;
                // This makes a signaling NaN a quiet one, as glibc does.
                return x + x;
            }
            // A number without the hidden bit gets it by a factor.
            let is_small = size < $float::MIN_POSITIVE;
            let bits = if is_small { (x * $shift_up).to_bits() } else { x.to_bits() };
            let less = if is_small { $fraction } else { 0i32 };
            *exponent = ((bits >> $fraction & $mask) as i32).wrapping_sub($bias - 1).wrapping_sub(less);
            $float::from_bits(bits & !(($mask as $bits) << $fraction) | (($bias - 1) as $bits) << $fraction)
        }

        /// `x` times two to the power of `n`, rounded once.
        #[inline]
        pub unsafe fn $ldexp(x: $float, n: i32) -> $float {
            crate::libc::$ldexp(x, n)
        }
        #[inline]
        pub unsafe fn $scalbn(x: $float, n: i32) -> $float {
            crate::libc::$ldexp(x, n)
        }
    )* };
}
parts! {
    modf frexp ldexp scalbn f64 u64 52 1023 0x7ff 4503599627370496.0;
    modff frexpf ldexpf scalbnf f32 u32 23 127 0xff 8388608.0;
}

/// To the nearest number, halves away from zero. Outside of `i64` it is x64's "indefinite" number, as glibc's.
#[inline(always)]
pub fn lround(x: f64) -> i64 {
    crate::f64_to_i64(x.round())
}

#[inline(always)]
pub fn llround(x: f64) -> i64 {
    crate::f64_to_i64(x.round())
}

/// To the nearest number, halves to the even one.
#[inline(always)]
pub fn lrint(x: f64) -> i64 {
    crate::f64_to_i64(x.round_ties_even())
}

#[inline(always)]
pub fn llrint(x: f64) -> i64 {
    crate::f64_to_i64(x.round_ties_even())
}

#[inline(always)]
pub fn lroundf(x: f32) -> i64 {
    lround(x as f64)
}

#[inline(always)]
pub fn llroundf(x: f32) -> i64 {
    lround(x as f64)
}

#[inline(always)]
pub fn lrintf(x: f32) -> i64 {
    lrint(x as f64)
}

#[inline(always)]
pub fn llrintf(x: f32) -> i64 {
    lrint(x as f64)
}

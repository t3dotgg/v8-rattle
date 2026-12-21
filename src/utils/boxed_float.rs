// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/boxed-float.h

use crate::include::v8_maybe::New;
use crate::lib::math::{isinf, isnan, isnan_f64};
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashing::hash_value_usize;
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::{Double, double_to_uint64};
use crate::src::common::globals::{HOLE_NAN_INT64, UNDEFINED_NAN_INT64};
use crate::src::compiler::operator::OpShl;
use crate::src::utils::ostreams::{AsHex, print_as_hex};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::utils::boxed_float::absl_stringify;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::arg::AbslStringifyWithValue;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_format::FormatSink;

// TODO(ahaas): Make these classes with the one in double.h

/// Safety wrapper for a 32-bit floating-point value to make sure we don't lose
/// the exact bit pattern during deoptimization when passing this value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32 {
    pub bit_pattern: u32,
}

impl Float32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bit_pattern: 0 } }

    /// This constructor does not guarantee that bit pattern of the input value
    /// is preserved if the input is a NaN.
    #[inline]
    pub unsafe fn with_value(value: f32) -> Self {
        // Check that the provided value is not a NaN, because the bit pattern of a
        // NaN may be changed by a base::bit_cast, e.g. for signalling NaNs on
        // ia32.
        rt::dcheck!(!isnan(value));
        Self { bit_pattern: bit_cast(value.p()) }
    }

    #[inline]
    pub unsafe fn get_bits(self) -> u32 { self.bit_pattern }

    #[inline]
    pub unsafe fn get_scalar(&self) -> f32 { bit_cast(self.bit_pattern.p()) }

    #[inline]
    pub unsafe fn is_nan(&self) -> bool {
        // Even though {get_scalar()} might set the quiet NaN bit, it's ok here,
        // because this does not change the is_nan property.
        let nan = isnan(self.get_scalar());
        // DCHECK_EQ(nan, exponent() == 0xff && mantissa() != 0);
        nan
    }

    #[inline]
    pub unsafe fn is_quiet_nan(&self) -> bool { self.is_nan() && (self.bit_pattern & Self::QUIET_NAN_BIT) != 0 }

    #[inline]
    pub unsafe fn is_inf(&self) -> bool {
        let inf = isinf(self.get_scalar());
        // DCHECK_EQ(inf, exponent() == 0xff && mantissa() == 0);
        inf
    }

    #[inline]
    pub unsafe fn to_quiet_nan(self) -> Self {
        rt::dcheck!(self.is_nan());
        let quiet_nan = Self::with_bit_pattern(self.bit_pattern | Self::QUIET_NAN_BIT);
        rt::dcheck!(quiet_nan.is_quiet_nan());
        quiet_nan
    }

    #[inline]
    pub unsafe fn to_negative(self) -> Self { Self::from_bits(self.bit_pattern | Self::SIGN_BIT) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.bit_pattern == other.bit_pattern }

    #[inline]
    pub unsafe fn from_bits(bits: u32) -> Self { Self::with_bit_pattern(bits) }

    /// This static constructor allows passing NaNs, but as the signalling bit
    /// might get lost when passing the float parameter we explicitly put this in
    /// the method name, and still DCHECK for it (which might not trigger if a
    /// signalling NaN is implicitly silenced when passed here).
    #[inline]
    pub unsafe fn from_non_signalling_float(value: f32) -> Self {
        let result = Self::from_bits(bit_cast::<u32, _>(value.p()));
        rt::dcheck!(!result.is_nan() || result.is_quiet_nan());
        result
    }

    #[inline]
    pub unsafe fn quiet_nan() -> Self { Self::from_bits((0xff << Self::EXPONENT_SHIFT) | Self::QUIET_NAN_BIT) }

    #[inline]
    pub unsafe fn with_bit_pattern(bit_pattern: u32) -> Self { Self { bit_pattern } }

    pub const EXPONENT_SHIFT: i32 = 23;

    pub const QUIET_NAN_BIT: u32 = 1 << 22;

    pub const SIGN_BIT: u32 = 1 << 31;
}

rt::forward!(Float32 as New: new() -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<FormatSink> as AbslStringifyWithValue<Float32>: absl_stringify(sink: Self, f: Float32) = absl_stringify);

#[inline]
pub unsafe fn print_float32(os: Ptr<ostream>, float32: Ptr<Float32>) -> Ptr<ostream> {
    print_str(
        print_as_hex(
            print_str(os.shl_f32(float32.get_scalar()), c" (".p()),
            Ptr::to(&mut AsHex::new(float32.get_bits() as usize, 8, true)),
        ),
        c")".p(),
    )
}

/// Safety wrapper for a 64-bit floating-point value to make sure we don't lose
/// the exact bit pattern during deoptimization when passing this value.
/// TODO(ahaas): Unify this class with Double in double.h
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64 {
    pub bit_pattern: usize,
}

impl Float64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bit_pattern: 0 } }

    /// This constructor does not guarantee that bit pattern of the input value
    /// is preserved if the input is a NaN.
    #[inline]
    pub unsafe fn with_value(value: f64) -> Self {
        // Check that the provided value is not a NaN, because the bit pattern of a
        // NaN may be changed by a base::bit_cast, e.g. for signalling NaNs on
        // ia32.
        rt::dcheck!(!isnan_f64(value));
        Self { bit_pattern: bit_cast(value.p()) }
    }

    #[inline]
    pub unsafe fn with_value_double(value: Double) -> Self { Self { bit_pattern: value.as_uint64() } }

    #[inline]
    pub unsafe fn quiet_nan() -> Self { Self::from_bits(double_to_uint64(f64::NAN)) }

    #[inline]
    pub unsafe fn hole_nan() -> Self { Self::from_bits(HOLE_NAN_INT64) }

    #[inline]
    pub unsafe fn undefined_nan() -> Self { Self::from_bits(UNDEFINED_NAN_INT64) }

    #[inline]
    pub unsafe fn get_bits(self) -> usize { self.bit_pattern }

    #[inline]
    pub unsafe fn get_scalar(&self) -> f64 { bit_cast(self.bit_pattern.p()) }

    #[inline]
    pub unsafe fn is_hole_nan(self) -> bool { self.bit_pattern == HOLE_NAN_INT64 }

    #[inline]
    pub unsafe fn is_undefined_nan(self) -> bool { self.bit_pattern == UNDEFINED_NAN_INT64 }

    #[inline]
    pub unsafe fn is_undefined_or_hole_nan(self) -> bool { self.is_undefined_nan() || self.is_hole_nan() }

    #[inline]
    pub unsafe fn is_nan(&self) -> bool {
        // Even though {get_scalar()} might set the quiet NaN bit, it's ok here,
        // because this does not change the is_nan property.
        let nan = isnan_f64(self.get_scalar());
        // DCHECK_EQ(nan, exponent() == 0x7ff && mantissa() != 0);
        nan
    }

    #[inline]
    pub unsafe fn is_quiet_nan(&self) -> bool { self.is_nan() && (self.bit_pattern & (1 << 51)) != 0 }

    #[inline]
    pub unsafe fn is_signalling_nan(&self) -> bool { self.is_nan() && !self.is_quiet_nan() }

    #[inline]
    pub unsafe fn to_quiet_nan(self) -> Self {
        rt::dcheck!(self.is_nan());
        let quiet_nan = Self::with_bit_pattern(self.bit_pattern | (1 << 51));
        rt::dcheck!(quiet_nan.is_quiet_nan());
        quiet_nan
    }

    #[inline]
    pub unsafe fn from_bits(bits: usize) -> Self { Self::with_bit_pattern(bits) }

    /// Explicit static constructor that allows NaN values, when we don't care
    /// about the NaN bitpattern.
    #[inline]
    pub unsafe fn from_maybe_nan(value: f64) -> Self {
        let ret_ = Self::with_bit_pattern(double_to_uint64(value));
        rt::dcheck!(isnan_f64(value) == ret_.is_nan());
        ret_
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.bit_pattern == other.bit_pattern }

    #[inline]
    pub unsafe fn hash_value(self) -> usize { hash_value_usize(self.bit_pattern) }

    #[inline]
    pub unsafe fn with_bit_pattern(bit_pattern: usize) -> Self { Self { bit_pattern } }
}

rt::forward!(Float64 as New: new() -> Self = Self::new);

#[inline]
pub unsafe fn print_float64(os: Ptr<ostream>, float64: Ptr<Float64>) -> Ptr<ostream> {
    print_str(
        print_as_hex(
            print_str(os.shl_f64(float64.get_scalar()), c" (".p()),
            Ptr::to(&mut AsHex::new(float64.get_bits(), 16, true)),
        ),
        c")".p(),
    )
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<Float64>>: op_shl(os: Self, float64: Ptr<Float64>) -> Self = print_float64);

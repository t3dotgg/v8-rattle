// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions_impl.h

// The std library doesn't provide a binary max_exponent for integers, however
// we can compute an analog using std::numeric_limits<>::digits.
pub const kMaxExponent_f64: i32 = 1024;

pub const kMaxExponent_f32: i32 = 128;

pub const kMaxExponent_i32: i32 = 31 + 1;

pub const kMaxExponent_isize: i32 = 63 + 1;

pub const kMaxExponent_u32: i32 = 32 + 1;

pub const kMaxExponent_usize: i32 = 64 + 1;

// Determines if a numeric value is negative without throwing compiler
// warnings on: unsigned(value) < 0.
#[inline]
pub unsafe fn IsValueNegative_i32(value: i32) -> bool { value < 0 }

#[inline]
pub unsafe fn IsValueNegative_isize(value: isize) -> bool { value < 0 }

#[inline]
pub unsafe fn IsValueNegative_i16(value: i16) -> bool { value < 0 }

#[inline]
pub unsafe fn IsValueNegative_i8(value: i8) -> bool { value < 0 }

#[inline]
pub unsafe fn IsValueNegative_u8(value: u8) -> bool { false }

#[inline]
pub unsafe fn IsValueNegative_u32(value: u32) -> bool { false }

#[inline]
pub unsafe fn IsValueNegative_usize(value: usize) -> bool { false }

#[inline]
pub unsafe fn IsValueNegative_u16(value: u16) -> bool { false }

// This performs a fast negation, returning a signed value. It works on unsigned
// arguments, but probably doesn't do what you want for any unsigned value
// larger than max / 2 + 1 (i.e. signed min cast to unsigned).
#[inline]
pub unsafe fn ConditionalNegate_i32(x: i32, is_negative: bool) -> i32 {
    (x as u32 ^ (is_negative as i32).wrapping_neg() as u32).wrapping_add(is_negative as u32) as i32
}

#[inline]
pub unsafe fn ConditionalNegate_u32(x: u32, is_negative: bool) -> i32 {
    (x ^ (is_negative as i32).wrapping_neg() as u32).wrapping_add(is_negative as u32) as i32
}

#[inline]
pub unsafe fn ConditionalNegate_usize(x: usize, is_negative: bool) -> isize {
    (x ^ (is_negative as isize).wrapping_neg() as usize).wrapping_add(is_negative as usize) as isize
}

// This performs a safe, absolute value via unsigned overflow.
#[inline]
pub unsafe fn SafeUnsignedAbs_i32(value: i32) -> u32 {
    if IsValueNegative_i32(value) { 0u32.wrapping_sub(value as u32) } else { value as u32 }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_isize(value: isize) -> usize {
    if IsValueNegative_isize(value) { 0usize.wrapping_sub(value as usize) } else { value as usize }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_i16(value: i16) -> u16 {
    if IsValueNegative_i16(value) { 0u32.wrapping_sub(value as u16 as u32) as u16 } else { value as u16 }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_i8(value: i8) -> u8 {
    if IsValueNegative_i8(value) { 0u32.wrapping_sub(value as u8 as u32) as u8 } else { value as u8 }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_u8(value: u8) -> u8 {
    if IsValueNegative_u8(value) { 0u32.wrapping_sub(value as u32) as u8 } else { value }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_u32(value: u32) -> u32 {
    if IsValueNegative_u32(value) { 0u32.wrapping_sub(value) } else { value }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_usize(value: usize) -> usize {
    if IsValueNegative_usize(value) { 0usize.wrapping_sub(value) } else { value }
}

#[inline]
pub unsafe fn SafeUnsignedAbs_u16(value: u16) -> u16 {
    if IsValueNegative_u16(value) { 0u32.wrapping_sub(value as u32) as u16 } else { value }
}

// Forces a crash, like a NOTREACHED(). Used for numeric boundary errors.
// Also used in a constexpr template to trigger a compilation failure on
// an error condition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckOnFailure {
    pub _empty: u8,
}

impl CheckOnFailure {
    #[inline]
    pub unsafe fn HandleFailure_bool() -> bool { rt::trap() }

    #[inline]
    pub unsafe fn HandleFailure_i32() -> i32 { rt::trap() }

    #[inline]
    pub unsafe fn HandleFailure_isize() -> isize { rt::trap() }

    #[inline]
    pub unsafe fn HandleFailure_u8() -> u8 { rt::trap() }

    #[inline]
    pub unsafe fn HandleFailure_u32() -> u32 { rt::trap() }

    #[inline]
    pub unsafe fn HandleFailure_usize() -> usize { rt::trap() }

    #[inline]
    pub unsafe fn HandleFailure_u16() -> u16 { rt::trap() }
}

// This class wraps the range constraints as separate booleans so the compiler
// can identify constants and eliminate unused code paths.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeCheck {
    // Do not change the order of these member variables. The integral conversion
    // optimization depends on this exact order.
    pub is_underflow_: bool,
    pub is_overflow_: bool,
}

impl RangeCheck {
    #[inline]
    pub unsafe fn new(is_in_lower_bound: bool, is_in_upper_bound: bool) -> Self {
        Self { is_underflow_: !is_in_lower_bound, is_overflow_: !is_in_upper_bound }
    }

    #[inline]
    pub unsafe fn IsValid(self) -> bool { !self.is_overflow_ && !self.is_underflow_ }

    #[inline]
    pub unsafe fn IsOverflowFlagSet(self) -> bool { self.is_overflow_ }

    #[inline]
    pub unsafe fn IsUnderflowFlagSet(self) -> bool { self.is_underflow_ }
}

// The following helper template addresses a corner case in range checks for
// conversion from a floating-point type to an integral type of smaller range
// but larger precision (e.g. float -> unsigned). The problem is as follows:
//   1. Integral maximum is always one less than a power of two, so it must be
//      truncated to fit the mantissa of the floating point. The direction of
//      rounding is implementation defined, but by default it's always IEEE
//      floats, which round to nearest and thus result in a value of larger
//      magnitude than the integral value.
//      Example: float f = UINT_MAX; // f is 4294967296f but UINT_MAX
//                                   // is 4294967295u.
//   2. If the floating point value is equal to the promoted integral maximum
//      value, a range check will erroneously pass.
//      Example: (4294967296f <= 4294967295u) // This is true due to a precision
//                                            // loss in rounding up to float.
//   3. When the floating point value is then converted to an integral, the
//      resulting value is out of range for the target integral type and
//      thus is implementation defined.
//      Example: unsigned u = (float)INT_MAX; // u will typically overflow to 0.
// To fix this bug we manually truncate the maximum value when the destination
// type is an integral of larger precision than the source floating-point type,
// such that the resulting maximum is represented exactly as a floating point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_f64_f64_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_f32_f64_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i32_f64_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i32_f64_SaturationDefaultLimits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i32_i32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i32_isize_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i32_u32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i32_u32_SaturationDefaultLimits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i32_usize_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i32_usize_c663 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_isize_f64_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_isize_f64_bb27 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_isize_f32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_isize_usize_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i16_f64_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_i8_f64_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u8_f64_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u8_i32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u8_i32_SaturationDefaultLimits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u8_isize_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u8_usize_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u32_f64_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u32_i32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u32_u32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u32_u32_SaturationDefaultLimits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u32_usize_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_usize_f64_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_usize_f64_8412 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_usize_f32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_usize_i32_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_usize_usize_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_usize_usize_5fd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u16_f64_numeric_limits {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NarrowingRange_u16_i32_numeric_limits {
    pub _empty: u8,
}

impl NarrowingRange_i32_f64_numeric_limits {
    // Computes the mask required to make an accurate comparison between types.
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i32_f64_SaturationDefaultLimits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i32_i32_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i32_isize_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i32_u32_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i32_u32_SaturationDefaultLimits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i32_usize_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i32_usize_c663 {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_isize_f64_numeric_limits {
    pub const kShift: i32 = if kMaxExponent_f64 > kMaxExponent_isize { 63 - 53 } else { 0 };
}

impl NarrowingRange_isize_f64_bb27 {
    pub const kShift: i32 = if kMaxExponent_f64 > kMaxExponent_isize { 63 - 53 } else { 0 };
}

impl NarrowingRange_isize_f32_numeric_limits {
    pub const kShift: i32 = if kMaxExponent_f32 > kMaxExponent_isize { 63 - 24 } else { 0 };
}

impl NarrowingRange_isize_usize_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i16_f64_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_i8_f64_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u8_f64_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u8_i32_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u8_i32_SaturationDefaultLimits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u8_isize_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u8_usize_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u32_f64_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u32_i32_numeric_limits {
    pub const kShift: i32 = if kMaxExponent_i32 > kMaxExponent_u32 { 32 - 31 } else { 0 };
}

impl NarrowingRange_u32_u32_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u32_u32_SaturationDefaultLimits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u32_usize_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_usize_f64_numeric_limits {
    pub const kShift: i32 = if kMaxExponent_f64 > kMaxExponent_usize { 64 - 53 } else { 0 };
}

impl NarrowingRange_usize_f64_8412 {
    pub const kShift: i32 = if kMaxExponent_f64 > kMaxExponent_usize { 64 - 53 } else { 0 };
}

impl NarrowingRange_usize_f32_numeric_limits {
    pub const kShift: i32 = if kMaxExponent_f32 > kMaxExponent_usize { 64 - 24 } else { 0 };
}

impl NarrowingRange_usize_i32_numeric_limits {
    pub const kShift: i32 = if kMaxExponent_i32 > kMaxExponent_usize { 64 - 31 } else { 0 };
}

impl NarrowingRange_usize_usize_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_usize_usize_5fd4 {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u16_f64_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_u16_i32_numeric_limits {
    pub const kShift: i32 = 0;
}

impl NarrowingRange_f64_f64_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_f64(value: f64) -> f64 { value }
}

impl NarrowingRange_f32_f64_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_f32(value: f32) -> f32 { value }
}

impl NarrowingRange_i32_f64_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i32(value: i32) -> i32 {
        ConditionalNegate_u32(SafeUnsignedAbs_i32(value) & !((1 << Self::kShift) - 1), IsValueNegative_i32(value))
    }
}

impl NarrowingRange_i32_f64_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn Adjust_i32(value: i32) -> i32 {
        ConditionalNegate_u32(SafeUnsignedAbs_i32(value) & !((1 << Self::kShift) - 1), IsValueNegative_i32(value))
    }
}

impl NarrowingRange_i32_i32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i32(value: i32) -> i32 {
        ConditionalNegate_u32(SafeUnsignedAbs_i32(value) & !((1 << Self::kShift) - 1), IsValueNegative_i32(value))
    }
}

impl NarrowingRange_i32_isize_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i32(value: i32) -> i32 {
        ConditionalNegate_u32(SafeUnsignedAbs_i32(value) & !((1 << Self::kShift) - 1), IsValueNegative_i32(value))
    }
}

impl NarrowingRange_i32_u32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i32(value: i32) -> i32 {
        ConditionalNegate_u32(SafeUnsignedAbs_i32(value) & !((1 << Self::kShift) - 1), IsValueNegative_i32(value))
    }
}

impl NarrowingRange_i32_u32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn Adjust_i32(value: i32) -> i32 {
        ConditionalNegate_u32(SafeUnsignedAbs_i32(value) & !((1 << Self::kShift) - 1), IsValueNegative_i32(value))
    }
}

impl NarrowingRange_i32_usize_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i32(value: i32) -> i32 {
        ConditionalNegate_u32(SafeUnsignedAbs_i32(value) & !((1 << Self::kShift) - 1), IsValueNegative_i32(value))
    }
}

impl NarrowingRange_i32_usize_c663 {
    #[inline]
    pub unsafe fn Adjust_i32(value: i32) -> i32 {
        ConditionalNegate_u32(SafeUnsignedAbs_i32(value) & !((1 << Self::kShift) - 1), IsValueNegative_i32(value))
    }
}

impl NarrowingRange_isize_f64_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_isize(value: isize) -> isize {
        ConditionalNegate_usize(SafeUnsignedAbs_isize(value) & !((1 << Self::kShift) - 1), IsValueNegative_isize(value))
    }
}

impl NarrowingRange_isize_f64_bb27 {
    #[inline]
    pub unsafe fn Adjust_isize(value: isize) -> isize {
        ConditionalNegate_usize(SafeUnsignedAbs_isize(value) & !((1 << Self::kShift) - 1), IsValueNegative_isize(value))
    }
}

impl NarrowingRange_isize_f32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_isize(value: isize) -> isize {
        ConditionalNegate_usize(SafeUnsignedAbs_isize(value) & !((1 << Self::kShift) - 1), IsValueNegative_isize(value))
    }
}

impl NarrowingRange_isize_usize_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_isize(value: isize) -> isize {
        ConditionalNegate_usize(SafeUnsignedAbs_isize(value) & !((1 << Self::kShift) - 1), IsValueNegative_isize(value))
    }
}

impl NarrowingRange_i16_f64_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i16(value: i16) -> i16 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_i16(value) as i32 & !((1 << Self::kShift) - 1),
            IsValueNegative_i16(value),
        ) as i16
    }
}

impl NarrowingRange_i8_f64_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_i8(value: i8) -> i8 {
        ConditionalNegate_i32(SafeUnsignedAbs_i8(value) as i32 & !((1 << Self::kShift) - 1), IsValueNegative_i8(value))
            as i8
    }
}

impl NarrowingRange_u8_f64_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u8(value: u8) -> u8 {
        ConditionalNegate_i32(SafeUnsignedAbs_u8(value) as i32 & !((1 << Self::kShift) - 1), IsValueNegative_u8(value))
            as u8
    }
}

impl NarrowingRange_u8_i32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u8(value: u8) -> u8 {
        ConditionalNegate_i32(SafeUnsignedAbs_u8(value) as i32 & !((1 << Self::kShift) - 1), IsValueNegative_u8(value))
            as u8
    }
}

impl NarrowingRange_u8_i32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn Adjust_u8(value: u8) -> u8 {
        ConditionalNegate_i32(SafeUnsignedAbs_u8(value) as i32 & !((1 << Self::kShift) - 1), IsValueNegative_u8(value))
            as u8
    }
}

impl NarrowingRange_u8_isize_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u8(value: u8) -> u8 {
        ConditionalNegate_i32(SafeUnsignedAbs_u8(value) as i32 & !((1 << Self::kShift) - 1), IsValueNegative_u8(value))
            as u8
    }
}

impl NarrowingRange_u8_usize_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u8(value: u8) -> u8 {
        ConditionalNegate_i32(SafeUnsignedAbs_u8(value) as i32 & !((1 << Self::kShift) - 1), IsValueNegative_u8(value))
            as u8
    }
}

impl NarrowingRange_u32_f64_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u32(value: u32) -> u32 {
        ConditionalNegate_u32(SafeUnsignedAbs_u32(value) & !((1 << Self::kShift) - 1), IsValueNegative_u32(value))
            as u32
    }
}

impl NarrowingRange_u32_i32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u32(value: u32) -> u32 {
        ConditionalNegate_u32(SafeUnsignedAbs_u32(value) & !((1 << Self::kShift) - 1), IsValueNegative_u32(value))
            as u32
    }
}

impl NarrowingRange_u32_u32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u32(value: u32) -> u32 {
        ConditionalNegate_u32(SafeUnsignedAbs_u32(value) & !((1 << Self::kShift) - 1), IsValueNegative_u32(value))
            as u32
    }
}

impl NarrowingRange_u32_u32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn Adjust_u32(value: u32) -> u32 {
        ConditionalNegate_u32(SafeUnsignedAbs_u32(value) & !((1 << Self::kShift) - 1), IsValueNegative_u32(value))
            as u32
    }
}

impl NarrowingRange_u32_usize_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u32(value: u32) -> u32 {
        ConditionalNegate_u32(SafeUnsignedAbs_u32(value) & !((1 << Self::kShift) - 1), IsValueNegative_u32(value))
            as u32
    }
}

impl NarrowingRange_usize_f64_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_usize(value: usize) -> usize {
        ConditionalNegate_usize(SafeUnsignedAbs_usize(value) & !((1 << Self::kShift) - 1), IsValueNegative_usize(value))
            as usize
    }
}

impl NarrowingRange_usize_f64_8412 {
    #[inline]
    pub unsafe fn Adjust_usize(value: usize) -> usize {
        ConditionalNegate_usize(SafeUnsignedAbs_usize(value) & !((1 << Self::kShift) - 1), IsValueNegative_usize(value))
            as usize
    }
}

impl NarrowingRange_usize_f32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_usize(value: usize) -> usize {
        ConditionalNegate_usize(SafeUnsignedAbs_usize(value) & !((1 << Self::kShift) - 1), IsValueNegative_usize(value))
            as usize
    }
}

impl NarrowingRange_usize_i32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_usize(value: usize) -> usize {
        ConditionalNegate_usize(SafeUnsignedAbs_usize(value) & !((1 << Self::kShift) - 1), IsValueNegative_usize(value))
            as usize
    }
}

impl NarrowingRange_usize_usize_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_usize(value: usize) -> usize {
        ConditionalNegate_usize(SafeUnsignedAbs_usize(value) & !((1 << Self::kShift) - 1), IsValueNegative_usize(value))
            as usize
    }
}

impl NarrowingRange_usize_usize_5fd4 {
    #[inline]
    pub unsafe fn Adjust_usize(value: usize) -> usize {
        ConditionalNegate_usize(SafeUnsignedAbs_usize(value) & !((1 << Self::kShift) - 1), IsValueNegative_usize(value))
            as usize
    }
}

impl NarrowingRange_u16_f64_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u16(value: u16) -> u16 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_u16(value) as i32 & !((1 << Self::kShift) - 1),
            IsValueNegative_u16(value),
        ) as u16
    }
}

impl NarrowingRange_u16_i32_numeric_limits {
    #[inline]
    pub unsafe fn Adjust_u16(value: u16) -> u16 {
        ConditionalNegate_i32(
            SafeUnsignedAbs_u16(value) as i32 & !((1 << Self::kShift) - 1),
            IsValueNegative_u16(value),
        ) as u16
    }
}

impl NarrowingRange_f64_f64_numeric_limits {
    #[inline]
    pub unsafe fn max() -> f64 { Self::Adjust_f64(f64::MAX) }
}

impl NarrowingRange_f32_f64_numeric_limits {
    #[inline]
    pub unsafe fn max() -> f32 { Self::Adjust_f32(f32::MAX) }
}

impl NarrowingRange_i32_f64_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i32 { Self::Adjust_i32(i32::MAX) }
}

impl NarrowingRange_i32_f64_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn max() -> i32 { Self::Adjust_i32(i32::MAX) }
}

impl NarrowingRange_i32_i32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i32 { Self::Adjust_i32(i32::MAX) }
}

impl NarrowingRange_i32_isize_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i32 { Self::Adjust_i32(i32::MAX) }
}

impl NarrowingRange_i32_u32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i32 { Self::Adjust_i32(i32::MAX) }
}

impl NarrowingRange_i32_u32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn max() -> i32 { Self::Adjust_i32(i32::MAX) }
}

impl NarrowingRange_i32_usize_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i32 { Self::Adjust_i32(i32::MAX) }
}

impl NarrowingRange_i32_usize_c663 {
    #[inline]
    pub unsafe fn max() -> i32 { Self::Adjust_i32(i32::MAX) }
}

impl NarrowingRange_isize_f64_numeric_limits {
    #[inline]
    pub unsafe fn max() -> isize { Self::Adjust_isize(isize::MAX) }
}

impl NarrowingRange_isize_f64_bb27 {
    #[inline]
    pub unsafe fn max() -> isize { Self::Adjust_isize(isize::MAX) }
}

impl NarrowingRange_isize_f32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> isize { Self::Adjust_isize(isize::MAX) }
}

impl NarrowingRange_isize_usize_numeric_limits {
    #[inline]
    pub unsafe fn max() -> isize { Self::Adjust_isize(isize::MAX) }
}

impl NarrowingRange_i16_f64_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i16 { Self::Adjust_i16(i16::MAX) }
}

impl NarrowingRange_i8_f64_numeric_limits {
    #[inline]
    pub unsafe fn max() -> i8 { Self::Adjust_i8(i8::MAX) }
}

impl NarrowingRange_u8_f64_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u8 { Self::Adjust_u8(u8::MAX) }
}

impl NarrowingRange_u8_i32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u8 { Self::Adjust_u8(u8::MAX) }
}

impl NarrowingRange_u8_i32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn max() -> u8 { Self::Adjust_u8(u8::MAX) }
}

impl NarrowingRange_u8_isize_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u8 { Self::Adjust_u8(u8::MAX) }
}

impl NarrowingRange_u8_usize_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u8 { Self::Adjust_u8(u8::MAX) }
}

impl NarrowingRange_u32_f64_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u32 { Self::Adjust_u32(u32::MAX) }
}

impl NarrowingRange_u32_i32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u32 { Self::Adjust_u32(u32::MAX) }
}

impl NarrowingRange_u32_u32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u32 { Self::Adjust_u32(u32::MAX) }
}

impl NarrowingRange_u32_u32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn max() -> u32 { Self::Adjust_u32(u32::MAX) }
}

impl NarrowingRange_u32_usize_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u32 { Self::Adjust_u32(u32::MAX) }
}

impl NarrowingRange_usize_f64_numeric_limits {
    #[inline]
    pub unsafe fn max() -> usize { Self::Adjust_usize(usize::MAX) }
}

impl NarrowingRange_usize_f64_8412 {
    #[inline]
    pub unsafe fn max() -> usize { Self::Adjust_usize(usize::MAX) }
}

impl NarrowingRange_usize_f32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> usize { Self::Adjust_usize(usize::MAX) }
}

impl NarrowingRange_usize_i32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> usize { Self::Adjust_usize(usize::MAX) }
}

impl NarrowingRange_usize_usize_numeric_limits {
    #[inline]
    pub unsafe fn max() -> usize { Self::Adjust_usize(usize::MAX) }
}

impl NarrowingRange_usize_usize_5fd4 {
    #[inline]
    pub unsafe fn max() -> usize { Self::Adjust_usize(usize::MAX) }
}

impl NarrowingRange_u16_f64_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u16 { Self::Adjust_u16(u16::MAX) }
}

impl NarrowingRange_u16_i32_numeric_limits {
    #[inline]
    pub unsafe fn max() -> u16 { Self::Adjust_u16(u16::MAX) }
}

impl NarrowingRange_f64_f64_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> f64 { Self::Adjust_f64(f64::MIN) }
}

impl NarrowingRange_f32_f64_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> f32 { Self::Adjust_f32(f32::MIN) }
}

impl NarrowingRange_i32_f64_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i32 { Self::Adjust_i32(i32::MIN) }
}

impl NarrowingRange_i32_f64_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn lowest() -> i32 { Self::Adjust_i32(i32::MIN) }
}

impl NarrowingRange_i32_i32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i32 { Self::Adjust_i32(i32::MIN) }
}

impl NarrowingRange_i32_isize_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i32 { Self::Adjust_i32(i32::MIN) }
}

impl NarrowingRange_i32_u32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i32 { Self::Adjust_i32(i32::MIN) }
}

impl NarrowingRange_i32_u32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn lowest() -> i32 { Self::Adjust_i32(i32::MIN) }
}

impl NarrowingRange_i32_usize_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i32 { Self::Adjust_i32(i32::MIN) }
}

impl NarrowingRange_i32_usize_c663 {
    #[inline]
    pub unsafe fn lowest() -> i32 { Self::Adjust_i32(i32::MIN) }
}

impl NarrowingRange_isize_f64_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> isize { Self::Adjust_isize(isize::MIN) }
}

impl NarrowingRange_isize_f64_bb27 {
    #[inline]
    pub unsafe fn lowest() -> isize { Self::Adjust_isize(isize::MIN) }
}

impl NarrowingRange_isize_f32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> isize { Self::Adjust_isize(isize::MIN) }
}

impl NarrowingRange_isize_usize_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> isize { Self::Adjust_isize(isize::MIN) }
}

impl NarrowingRange_i16_f64_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i16 { Self::Adjust_i16(i16::MIN) }
}

impl NarrowingRange_i8_f64_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> i8 { Self::Adjust_i8(i8::MIN) }
}

impl NarrowingRange_u8_f64_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u8 { Self::Adjust_u8(u8::MIN) }
}

impl NarrowingRange_u8_i32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u8 { Self::Adjust_u8(u8::MIN) }
}

impl NarrowingRange_u8_i32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn lowest() -> u8 { Self::Adjust_u8(u8::MIN) }
}

impl NarrowingRange_u8_isize_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u8 { Self::Adjust_u8(u8::MIN) }
}

impl NarrowingRange_u8_usize_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u8 { Self::Adjust_u8(u8::MIN) }
}

impl NarrowingRange_u32_f64_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u32 { Self::Adjust_u32(u32::MIN) }
}

impl NarrowingRange_u32_i32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u32 { Self::Adjust_u32(u32::MIN) }
}

impl NarrowingRange_u32_u32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u32 { Self::Adjust_u32(u32::MIN) }
}

impl NarrowingRange_u32_u32_SaturationDefaultLimits {
    #[inline]
    pub unsafe fn lowest() -> u32 { Self::Adjust_u32(u32::MIN) }
}

impl NarrowingRange_u32_usize_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u32 { Self::Adjust_u32(u32::MIN) }
}

impl NarrowingRange_usize_f64_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> usize { Self::Adjust_usize(usize::MIN) }
}

impl NarrowingRange_usize_f64_8412 {
    #[inline]
    pub unsafe fn lowest() -> usize { Self::Adjust_usize(usize::MIN) }
}

impl NarrowingRange_usize_f32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> usize { Self::Adjust_usize(usize::MIN) }
}

impl NarrowingRange_usize_i32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> usize { Self::Adjust_usize(usize::MIN) }
}

impl NarrowingRange_usize_usize_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> usize { Self::Adjust_usize(usize::MIN) }
}

impl NarrowingRange_usize_usize_5fd4 {
    #[inline]
    pub unsafe fn lowest() -> usize { Self::Adjust_usize(usize::MIN) }
}

impl NarrowingRange_u16_f64_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u16 { Self::Adjust_u16(u16::MIN) }
}

impl NarrowingRange_u16_i32_numeric_limits {
    #[inline]
    pub unsafe fn lowest() -> u16 { Self::Adjust_u16(u16::MIN) }
}

// Default case, used for same sign narrowing: The range is contained for normal
// limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_f64_f64_numeric_limits_1_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i32_i32_numeric_limits_1_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u32_u32_numeric_limits_0_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u32_u32_4a4f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_usize_usize_numeric_limits_0_0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_usize_usize_f792 {
    pub _empty: u8,
}

impl DstRangeRelationToSrcRangeImpl_f64_f64_numeric_limits_1_1_1 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        RangeCheck::new(
            f64::MIN >= NarrowingRange_f64_f64_numeric_limits::lowest()
                || value >= NarrowingRange_f64_f64_numeric_limits::lowest(),
            f64::MAX <= NarrowingRange_f64_f64_numeric_limits::max()
                || value <= NarrowingRange_f64_f64_numeric_limits::max(),
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i32_i32_numeric_limits_1_1_1 {
    #[inline]
    pub unsafe fn Check(value: i32) -> RangeCheck {
        RangeCheck::new(
            i32::MIN >= NarrowingRange_i32_i32_numeric_limits::lowest()
                || value >= NarrowingRange_i32_i32_numeric_limits::lowest(),
            i32::MAX <= NarrowingRange_i32_i32_numeric_limits::max()
                || value <= NarrowingRange_i32_i32_numeric_limits::max(),
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u32_u32_numeric_limits_0_0_1 {
    #[inline]
    pub unsafe fn Check(value: u32) -> RangeCheck {
        RangeCheck::new(
            u32::MIN >= NarrowingRange_u32_u32_numeric_limits::lowest()
                || value >= NarrowingRange_u32_u32_numeric_limits::lowest(),
            u32::MAX <= NarrowingRange_u32_u32_numeric_limits::max()
                || value <= NarrowingRange_u32_u32_numeric_limits::max(),
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u32_u32_4a4f {
    #[inline]
    pub unsafe fn Check(value: u32) -> RangeCheck {
        RangeCheck::new(
            u32::MIN >= NarrowingRange_u32_u32_SaturationDefaultLimits::lowest()
                || value >= NarrowingRange_u32_u32_SaturationDefaultLimits::lowest(),
            u32::MAX <= NarrowingRange_u32_u32_SaturationDefaultLimits::max()
                || value <= NarrowingRange_u32_u32_SaturationDefaultLimits::max(),
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_usize_usize_numeric_limits_0_0_1 {
    #[inline]
    pub unsafe fn Check(value: usize) -> RangeCheck {
        RangeCheck::new(
            usize::MIN >= NarrowingRange_usize_usize_numeric_limits::lowest()
                || value >= NarrowingRange_usize_usize_numeric_limits::lowest(),
            usize::MAX <= NarrowingRange_usize_usize_numeric_limits::max()
                || value <= NarrowingRange_usize_usize_numeric_limits::max(),
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_usize_usize_f792 {
    #[inline]
    pub unsafe fn Check(value: usize) -> RangeCheck {
        RangeCheck::new(
            usize::MIN >= NarrowingRange_usize_usize_5fd4::lowest()
                || value >= NarrowingRange_usize_usize_5fd4::lowest(),
            usize::MAX <= NarrowingRange_usize_usize_5fd4::max() || value <= NarrowingRange_usize_usize_5fd4::max(),
        )
    }
}

// Signed to signed narrowing: Both the upper and lower boundaries may be
// exceeded for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_f32_f64_numeric_limits_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i32_f64_numeric_limits_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i32_f64_28c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i32_isize_numeric_limits_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_isize_f64_numeric_limits_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_isize_f64_9370 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_isize_f32_numeric_limits_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i16_f64_numeric_limits_1_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i8_f64_numeric_limits_1_1_0 {
    pub _empty: u8,
}

impl DstRangeRelationToSrcRangeImpl_f32_f64_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_f32_f64_numeric_limits::lowest() as f64,
            value <= NarrowingRange_f32_f64_numeric_limits::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i32_f64_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_i32_f64_numeric_limits::lowest() as f64,
            value <= NarrowingRange_i32_f64_numeric_limits::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i32_f64_28c7 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_i32_f64_SaturationDefaultLimits::lowest() as f64,
            value <= NarrowingRange_i32_f64_SaturationDefaultLimits::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i32_isize_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: isize) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_i32_isize_numeric_limits::lowest() as isize,
            value <= NarrowingRange_i32_isize_numeric_limits::max() as isize,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_isize_f64_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_isize_f64_numeric_limits::lowest() as f64,
            value <= NarrowingRange_isize_f64_numeric_limits::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_isize_f64_9370 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_isize_f64_bb27::lowest() as f64,
            value <= NarrowingRange_isize_f64_bb27::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_isize_f32_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: f32) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_isize_f32_numeric_limits::lowest() as f32,
            value <= NarrowingRange_isize_f32_numeric_limits::max() as f32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i16_f64_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_i16_f64_numeric_limits::lowest() as i32 as f64,
            value <= NarrowingRange_i16_f64_numeric_limits::max() as i32 as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i8_f64_numeric_limits_1_1_0 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        RangeCheck::new(
            value >= NarrowingRange_i8_f64_numeric_limits::lowest() as i32 as f64,
            value <= NarrowingRange_i8_f64_numeric_limits::max() as i32 as f64,
        )
    }
}

// Unsigned to unsigned narrowing: Only the upper bound can be exceeded for
// standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u8_usize_numeric_limits_0_0_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u32_usize_numeric_limits_0_0_0 {
    pub _empty: u8,
}

impl DstRangeRelationToSrcRangeImpl_u8_usize_numeric_limits_0_0_0 {
    #[inline]
    pub unsafe fn Check(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange_u8_usize_numeric_limits::lowest() == 0
                || value >= NarrowingRange_u8_usize_numeric_limits::lowest() as usize,
            value <= NarrowingRange_u8_usize_numeric_limits::max() as usize,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u32_usize_numeric_limits_0_0_0 {
    #[inline]
    pub unsafe fn Check(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange_u32_usize_numeric_limits::lowest() == 0
                || value >= NarrowingRange_u32_usize_numeric_limits::lowest() as usize,
            value <= NarrowingRange_u32_usize_numeric_limits::max() as usize,
        )
    }
}

// Unsigned to signed: Only the upper bound can be exceeded for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i32_u32_numeric_limits_1_0_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i32_u32_8c6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i32_usize_numeric_limits_1_0_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_i32_usize_1630 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_isize_usize_numeric_limits_1_0_0 {
    pub _empty: u8,
}

impl DstRangeRelationToSrcRangeImpl_i32_u32_numeric_limits_1_0_0 {
    #[inline]
    pub unsafe fn Check(value: u32) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange_i32_u32_numeric_limits::lowest() <= 0
                || value >= NarrowingRange_i32_u32_numeric_limits::lowest() as u32,
            value <= NarrowingRange_i32_u32_numeric_limits::max() as u32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i32_u32_8c6f {
    #[inline]
    pub unsafe fn Check(value: u32) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange_i32_u32_SaturationDefaultLimits::lowest() <= 0
                || value >= NarrowingRange_i32_u32_SaturationDefaultLimits::lowest() as u32,
            value <= NarrowingRange_i32_u32_SaturationDefaultLimits::max() as u32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i32_usize_numeric_limits_1_0_0 {
    #[inline]
    pub unsafe fn Check(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange_i32_usize_numeric_limits::lowest() <= 0
                || value >= NarrowingRange_i32_usize_numeric_limits::lowest() as usize,
            value <= NarrowingRange_i32_usize_numeric_limits::max() as usize,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_i32_usize_1630 {
    #[inline]
    pub unsafe fn Check(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange_i32_usize_c663::lowest() <= 0 || value >= NarrowingRange_i32_usize_c663::lowest() as usize,
            value <= NarrowingRange_i32_usize_c663::max() as usize,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_isize_usize_numeric_limits_1_0_0 {
    #[inline]
    pub unsafe fn Check(value: usize) -> RangeCheck {
        RangeCheck::new(
            NarrowingRange_isize_usize_numeric_limits::lowest() <= 0
                || value >= NarrowingRange_isize_usize_numeric_limits::lowest() as usize,
            value <= NarrowingRange_isize_usize_numeric_limits::max() as usize,
        )
    }
}

// Signed to unsigned: The upper boundary may be exceeded for a narrower Dst,
// and any negative value exceeds the lower boundary for standard limits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u8_f64_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u8_i32_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u8_i32_7ab1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u8_isize_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u32_f64_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u32_i32_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_usize_f64_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_usize_f64_077e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_usize_f32_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_usize_i32_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u16_f64_numeric_limits_0_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DstRangeRelationToSrcRangeImpl_u16_i32_numeric_limits_0_1_0 {
    pub _empty: u8,
}

impl DstRangeRelationToSrcRangeImpl_u8_f64_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u8_f64_numeric_limits::lowest() == 0
                    || rt::f64_to_u8(value) >= NarrowingRange_u8_f64_numeric_limits::lowest()),
            f64::MAX <= NarrowingRange_u8_f64_numeric_limits::max() as f64
                || value <= NarrowingRange_u8_f64_numeric_limits::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u8_i32_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u8_i32_numeric_limits::lowest() == 0
                    || value as u8 >= NarrowingRange_u8_i32_numeric_limits::lowest()),
            i32::MAX <= NarrowingRange_u8_i32_numeric_limits::max() as i32
                || value <= NarrowingRange_u8_i32_numeric_limits::max() as i32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u8_i32_7ab1 {
    #[inline]
    pub unsafe fn Check(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u8_i32_SaturationDefaultLimits::lowest() == 0
                    || value as u8 >= NarrowingRange_u8_i32_SaturationDefaultLimits::lowest()),
            i32::MAX <= NarrowingRange_u8_i32_SaturationDefaultLimits::max() as i32
                || value <= NarrowingRange_u8_i32_SaturationDefaultLimits::max() as i32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u8_isize_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: isize) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u8_isize_numeric_limits::lowest() == 0
                    || value as u8 >= NarrowingRange_u8_isize_numeric_limits::lowest()),
            isize::MAX <= NarrowingRange_u8_isize_numeric_limits::max() as isize
                || value <= NarrowingRange_u8_isize_numeric_limits::max() as isize,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u32_f64_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u32_f64_numeric_limits::lowest() == 0
                    || rt::f64_to_u32(value) >= NarrowingRange_u32_f64_numeric_limits::lowest()),
            f64::MAX <= NarrowingRange_u32_f64_numeric_limits::max() as f64
                || value <= NarrowingRange_u32_f64_numeric_limits::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u32_i32_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u32_i32_numeric_limits::lowest() == 0
                    || value as u32 >= NarrowingRange_u32_i32_numeric_limits::lowest()),
            i32::MAX as u32 <= NarrowingRange_u32_i32_numeric_limits::max()
                || value as u32 <= NarrowingRange_u32_i32_numeric_limits::max(),
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_usize_f64_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_usize_f64_numeric_limits::lowest() == 0
                    || rt::f64_to_usize(value) >= NarrowingRange_usize_f64_numeric_limits::lowest()),
            f64::MAX <= NarrowingRange_usize_f64_numeric_limits::max() as f64
                || value <= NarrowingRange_usize_f64_numeric_limits::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_usize_f64_077e {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_usize_f64_8412::lowest() == 0
                    || rt::f64_to_usize(value) >= NarrowingRange_usize_f64_8412::lowest()),
            f64::MAX <= NarrowingRange_usize_f64_8412::max() as f64
                || value <= NarrowingRange_usize_f64_8412::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_usize_f32_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: f32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_usize_f32_numeric_limits::lowest() == 0
                    || rt::f32_to_usize(value) >= NarrowingRange_usize_f32_numeric_limits::lowest()),
            f32::MAX <= NarrowingRange_usize_f32_numeric_limits::max() as f32
                || value <= NarrowingRange_usize_f32_numeric_limits::max() as f32,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_usize_i32_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_usize_i32_numeric_limits::lowest() == 0
                    || value as usize >= NarrowingRange_usize_i32_numeric_limits::lowest()),
            i32::MAX as usize <= NarrowingRange_usize_i32_numeric_limits::max()
                || value as usize <= NarrowingRange_usize_i32_numeric_limits::max(),
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u16_f64_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: f64) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value > -1.0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u16_f64_numeric_limits::lowest() == 0
                    || rt::f64_to_u16(value) >= NarrowingRange_u16_f64_numeric_limits::lowest()),
            f64::MAX <= NarrowingRange_u16_f64_numeric_limits::max() as f64
                || value <= NarrowingRange_u16_f64_numeric_limits::max() as f64,
        )
    }
}

impl DstRangeRelationToSrcRangeImpl_u16_i32_numeric_limits_0_1_0 {
    #[inline]
    pub unsafe fn Check(value: i32) -> RangeCheck {
        // Converting floating-point to integer will discard fractional part, so
        // values in (-1.0, -0.0) will truncate to 0 and fit in Dst.
        let ge_zero: bool = value >= 0;
        RangeCheck::new(
            ge_zero
                && (NarrowingRange_u16_i32_numeric_limits::lowest() == 0
                    || value as u16 >= NarrowingRange_u16_i32_numeric_limits::lowest()),
            i32::MAX <= NarrowingRange_u16_i32_numeric_limits::max() as i32
                || value <= NarrowingRange_u16_i32_numeric_limits::max() as i32,
        )
    }
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_f64_numeric_limits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_f64_f64_numeric_limits_1_1_1::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_f32_numeric_limits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_f32_f64_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_numeric_limits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i32_f64_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_numeric_limits_i32(value: i32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i32_i32_numeric_limits_1_1_1::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_numeric_limits_isize(value: isize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i32_isize_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_numeric_limits_u32(value: u32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i32_u32_numeric_limits_1_0_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_numeric_limits_usize(value: usize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i32_usize_numeric_limits_1_0_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_SaturationDefaultLimits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i32_f64_28c7::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_SaturationDefaultLimits_u32(value: u32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i32_u32_8c6f::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i32_aba8(value: usize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i32_usize_1630::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_isize_numeric_limits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_isize_f64_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_isize_numeric_limits_f32(value: f32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_isize_f32_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_isize_numeric_limits_usize(value: usize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_isize_usize_numeric_limits_1_0_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_isize_4b8a(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_isize_f64_9370::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i16_numeric_limits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i16_f64_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_i8_numeric_limits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_i8_f64_numeric_limits_1_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u8_numeric_limits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u8_f64_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u8_numeric_limits_i32(value: i32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u8_i32_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u8_numeric_limits_isize(value: isize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u8_isize_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u8_numeric_limits_usize(value: usize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u8_usize_numeric_limits_0_0_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u8_SaturationDefaultLimits_i32(value: i32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u8_i32_7ab1::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u32_numeric_limits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u32_f64_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u32_numeric_limits_i32(value: i32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u32_i32_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u32_numeric_limits_u32(value: u32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u32_u32_numeric_limits_0_0_1::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u32_numeric_limits_usize(value: usize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u32_usize_numeric_limits_0_0_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u32_SaturationDefaultLimits_u32(value: u32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u32_u32_4a4f::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_usize_numeric_limits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_usize_f64_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_usize_numeric_limits_f32(value: f32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_usize_f32_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_usize_numeric_limits_i32(value: i32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_usize_i32_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_usize_numeric_limits_usize(value: usize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_usize_usize_numeric_limits_0_0_1::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_usize_4aea(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_usize_f64_077e::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_usize_1105(value: usize) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_usize_usize_f792::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u16_numeric_limits_f64(value: f64) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u16_f64_numeric_limits_0_1_0::Check(value)
}

#[inline]
pub unsafe fn DstRangeRelationToSrcRange_u16_numeric_limits_i32(value: i32) -> RangeCheck {
    DstRangeRelationToSrcRangeImpl_u16_i32_numeric_limits_0_1_0::Check(value)
}

// as_unsigned<> returns the supplied integral value (or integral castable
// Numeric template) cast as an unsigned integral of equivalent precision.
// I.e. it's mostly an alias for: static_cast<std::make_unsigned_t<T>>(t)
#[inline]
pub unsafe fn as_unsigned_i32_u32(value: i32) -> u32 { value as u32 }

#[inline]
pub unsafe fn as_unsigned_isize_usize(value: isize) -> usize { value as usize }

pub const kIsMaxInRangeForNumericType_i32_u8: bool = true;

pub const kIsMaxInRangeForNumericType_i32_u32: bool = false;

pub const kIsMaxInRangeForNumericType_i32_usize: bool = false;

pub const kIsMaxInRangeForNumericType_i32_u16: bool = true;

pub const kIsMaxInRangeForNumericType_isize_u8: bool = true;

pub const kIsMaxInRangeForNumericType_u8_i32: bool = false;

pub const kIsMaxInRangeForNumericType_u32_u32: bool = true;

pub const kIsMinInRangeForNumericType_u8_i32: bool = false;

pub const kIsMinInRangeForNumericType_u32_u32: bool = true;

pub const kCommonMax_i32_u8: i32 = if kIsMaxInRangeForNumericType_i32_u8 { u8::MAX as i32 } else { i32::MAX };

pub const kCommonMax_i32_u32: i32 = if kIsMaxInRangeForNumericType_i32_u32 { u32::MAX as i32 } else { i32::MAX };

pub const kCommonMax_i32_usize: i32 = if kIsMaxInRangeForNumericType_i32_usize { usize::MAX as i32 } else { i32::MAX };

pub const kCommonMax_i32_u16: i32 = if kIsMaxInRangeForNumericType_i32_u16 { u16::MAX as i32 } else { i32::MAX };

pub const kCommonMax_isize_u8: isize = if kIsMaxInRangeForNumericType_isize_u8 { u8::MAX as isize } else { isize::MAX };

pub const kCommonMax_u8_i32: u8 = if kIsMaxInRangeForNumericType_u8_i32 { i32::MAX as u8 } else { u8::MAX };

pub const kCommonMax_u32_u32: u32 = if kIsMaxInRangeForNumericType_u32_u32 { u32::MAX } else { u32::MAX };

pub const kCommonMin_u8_i32: u8 = if kIsMinInRangeForNumericType_u8_i32 { i32::MIN as u8 } else { u8::MIN };

pub const kCommonMin_u32_u32: u32 = if kIsMinInRangeForNumericType_u32_u32 { u32::MIN } else { u32::MIN };

// This is a wrapper to generate return the max or min for a supplied type.
// If the argument is false, the returned value is the maximum. If true the
// returned value is the minimum.
#[inline]
pub unsafe fn CommonMaxOrMin_u8_i32(is_min: bool) -> u8 { if is_min { kCommonMin_u8_i32 } else { kCommonMax_u8_i32 } }

#[inline]
pub unsafe fn CommonMaxOrMin_u32_u32(is_min: bool) -> u32 {
    if is_min { kCommonMin_u32_u32 } else { kCommonMax_u32_u32 }
}

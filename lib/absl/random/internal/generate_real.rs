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
// From third_party/abseil-cpp/absl/random/internal/generate_real.h

use crate::lib::bit::countl_zero;
use rt::{Place as _, Ptr, Text as _};

/// generate_real_from_bits generates a single real value from a single 64-bit
/// `bits` with template fields controlling the output.
///
/// The `SignedTag` parameter controls whether positive, negative,
/// or either signed/unsigned may be returned.
///   When SignedTag == GeneratePositiveTag, range is U(0, 1)
///   When SignedTag == GenerateNegativeTag, range is U(-1, 0)
///   When SignedTag == GenerateSignedTag, range is U(-1, 1)
///
/// When the `IncludeZero` parameter is true, the function may return 0 for some
/// inputs, otherwise it never returns 0.
///
/// When a value in U(0,1) is required, use:
///   generate_real_from_bits<double, PositiveValueT, true>;
///
/// When a value in U(-1,1) is required, use:
///   generate_real_from_bits<double, SignedValueT, false>;
///
///   This generates more distinct values than the mathematical equivalent
///   `U(0, 1) * 2.0 - 1.0`.
///
/// Scaling the result by powers of 2 (and avoiding a multiply) is also possible:
///   generate_real_from_bits<double>(..., -1);  => U(0, 0.5)
///   generate_real_from_bits<double>(..., 1);   => U(0, 2)
#[inline]
pub unsafe fn generate_real_from_bits_generate_negative_tag_f64(mut bits: usize, exp_bias: i32) -> f64 {
    let mut exp = exp_bias.wrapping_add(1024 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: usize = 1 << ((size_of::<usize>() * 8) as i32 - 1);
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero(bits);
    bits = bits.wrapping_shl((clz & 63) as u32); // remove 0-bits.
    exp = exp.wrapping_sub(clz); // set the exponent.
    bits = bits.wrapping_shr((63i32 - (53 - 1)) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val = sign
        | (exp as usize).wrapping_shl(GENERATE_REAL_FROM_BITS_EXP_F64 as u32)
        | (bits & GENERATE_REAL_FROM_BITS_MASK_F64);
    // bit_cast to the output-type
    let result: f64 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn generate_real_from_bits_generate_positive_tag_f64_no_include_zero(mut bits: usize, exp_bias: i32) -> f64 {
    let mut exp = exp_bias.wrapping_add(1024 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: usize = 0;
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero(bits);
    bits = bits.wrapping_shl((clz & 63) as u32); // remove 0-bits.
    exp = exp.wrapping_sub(clz); // set the exponent.
    bits = bits.wrapping_shr((63i32 - (53 - 1)) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val = sign
        | (exp as usize).wrapping_shl(GENERATE_REAL_FROM_BITS_EXP_F64 as u32)
        | (bits & GENERATE_REAL_FROM_BITS_MASK_F64);
    // bit_cast to the output-type
    let result: f64 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn generate_real_from_bits_generate_positive_tag_f64_include_zero(mut bits: usize, exp_bias: i32) -> f64 {
    let mut exp = exp_bias.wrapping_add(1024 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: usize = 0;
    if bits == 0 {
        return 0.0;
    }
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero(bits);
    bits = bits.wrapping_shl(clz as u32); // remove 0-bits.
    exp = exp.wrapping_sub(clz); // set the exponent.
    bits = bits.wrapping_shr((63i32 - (53 - 1)) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val = sign
        | (exp as usize).wrapping_shl(GENERATE_REAL_FROM_BITS_EXP_F64 as u32)
        | (bits & GENERATE_REAL_FROM_BITS_MASK_F64);
    // bit_cast to the output-type
    let result: f64 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn generate_real_from_bits_generate_signed_tag(mut bits: usize, exp_bias: i32) -> f64 {
    let mut exp = exp_bias.wrapping_add(1024 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign = bits & 0x8000000000000000;
    // adjust the bits and the exponent to account for removing
    // the leading bit.
    bits = bits & 0x7FFFFFFFFFFFFFFF;
    exp = exp.wrapping_add(1);
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero(bits);
    bits = bits.wrapping_shl((clz & 63) as u32); // remove 0-bits.
    exp = exp.wrapping_sub(clz); // set the exponent.
    bits = bits.wrapping_shr((63i32 - (53 - 1)) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val = sign
        | (exp as usize).wrapping_shl(GENERATE_REAL_FROM_BITS_EXP_F64 as u32)
        | (bits & GENERATE_REAL_FROM_BITS_MASK_F64);
    // bit_cast to the output-type
    let result: f64 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn generate_real_from_bits_generate_negative_tag_f32(mut bits: usize, exp_bias: i32) -> f32 {
    let mut exp = exp_bias.wrapping_add(128 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: u32 = 1 << ((size_of::<u32>() * 8) as i32 - 1);
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero(bits);
    bits = bits.wrapping_shl((clz & 63) as u32); // remove 0-bits.
    exp = exp.wrapping_sub(clz); // set the exponent.
    bits = bits.wrapping_shr((63i32 - (24 - 1)) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val = sign
        | (exp as u32).wrapping_shl(GENERATE_REAL_FROM_BITS_EXP_F32 as u32)
        | (bits as u32 & GENERATE_REAL_FROM_BITS_MASK_F32);
    // bit_cast to the output-type
    let result: f32 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn generate_real_from_bits_generate_positive_tag_f32_no_include_zero(mut bits: usize, exp_bias: i32) -> f32 {
    let mut exp = exp_bias.wrapping_add(128 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: u32 = 0;
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero(bits);
    bits = bits.wrapping_shl((clz & 63) as u32); // remove 0-bits.
    exp = exp.wrapping_sub(clz); // set the exponent.
    bits = bits.wrapping_shr((63i32 - (24 - 1)) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val = sign
        | (exp as u32).wrapping_shl(GENERATE_REAL_FROM_BITS_EXP_F32 as u32)
        | (bits as u32 & GENERATE_REAL_FROM_BITS_MASK_F32);
    // bit_cast to the output-type
    let result: f32 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn generate_real_from_bits_generate_positive_tag_f32_include_zero(mut bits: usize, exp_bias: i32) -> f32 {
    let mut exp = exp_bias.wrapping_add(128 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: u32 = 0;
    if bits == 0 {
        return 0.0;
    }
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero(bits);
    bits = bits.wrapping_shl(clz as u32); // remove 0-bits.
    exp = exp.wrapping_sub(clz); // set the exponent.
    bits = bits.wrapping_shr((63i32 - (24 - 1)) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val = sign
        | (exp as u32).wrapping_shl(GENERATE_REAL_FROM_BITS_EXP_F32 as u32)
        | (bits as u32 & GENERATE_REAL_FROM_BITS_MASK_F32);
    // bit_cast to the output-type
    let result: f32 = rt::bit_cast(val);
    result
}

pub const GENERATE_REAL_FROM_BITS_EXP_F32: i32 = 24 - 1;

pub const GENERATE_REAL_FROM_BITS_EXP_F64: i32 = 53 - 1;

pub const GENERATE_REAL_FROM_BITS_MASK_F32: u32 = (1 << (24i32 - 1)) - 1;

pub const GENERATE_REAL_FROM_BITS_MASK_F64: usize = (1 << (53i32 - 1)) - 1;

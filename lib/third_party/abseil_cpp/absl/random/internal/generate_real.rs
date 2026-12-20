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

use crate::lib::__bit::countl::countl_zero_usize;

// GenerateRealFromBits generates a single real value from a single 64-bit
// `bits` with template fields controlling the output.
//
// The `SignedTag` parameter controls whether positive, negative,
// or either signed/unsigned may be returned.
//   When SignedTag == GeneratePositiveTag, range is U(0, 1)
//   When SignedTag == GenerateNegativeTag, range is U(-1, 0)
//   When SignedTag == GenerateSignedTag, range is U(-1, 1)
//
// When the `IncludeZero` parameter is true, the function may return 0 for some
// inputs, otherwise it never returns 0.
//
// When a value in U(0,1) is required, use:
//   GenerateRealFromBits<double, PositiveValueT, true>;
//
// When a value in U(-1,1) is required, use:
//   GenerateRealFromBits<double, SignedValueT, false>;
//
//   This generates more distinct values than the mathematical equivalent
//   `U(0, 1) * 2.0 - 1.0`.
//
// Scaling the result by powers of 2 (and avoiding a multiply) is also possible:
//   GenerateRealFromBits<double>(..., -1);  => U(0, 0.5)
//   GenerateRealFromBits<double>(..., 1);   => U(0, 2)
//
#[inline]
pub unsafe fn GenerateRealFromBits_f64_GenerateNegativeTag_0(mut bits: usize, exp_bias: i32) -> f64 {
    let mut exp: i32 = exp_bias.wrapping_add(1024 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: usize = 1 << (GenerateRealFromBits_f64_GenerateNegativeTag_0_kUintBits - 1);
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero_usize(bits);
    bits = bits.wrapping_shl((clz & 63) as u32);
    exp = exp.wrapping_sub(clz);
    bits = bits.wrapping_shr((63 - GenerateRealFromBits_f64_GenerateNegativeTag_0_kExp) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val: usize = sign
        | (exp as usize).wrapping_shl(GenerateRealFromBits_f64_GenerateNegativeTag_0_kExp as u32)
        | (bits & GenerateRealFromBits_f64_GenerateNegativeTag_0_kMask);
    // bit_cast to the output-type
    let result: f64 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn GenerateRealFromBits_f64_GeneratePositiveTag_0(mut bits: usize, exp_bias: i32) -> f64 {
    let mut exp: i32 = exp_bias.wrapping_add(1024 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: usize = 0;
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero_usize(bits);
    bits = bits.wrapping_shl((clz & 63) as u32);
    exp = exp.wrapping_sub(clz);
    bits = bits.wrapping_shr((63 - GenerateRealFromBits_f64_GeneratePositiveTag_0_kExp) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val: usize = sign
        | (exp as usize).wrapping_shl(GenerateRealFromBits_f64_GeneratePositiveTag_0_kExp as u32)
        | (bits & GenerateRealFromBits_f64_GeneratePositiveTag_0_kMask);
    // bit_cast to the output-type
    let result: f64 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn GenerateRealFromBits_f64_GeneratePositiveTag_1(mut bits: usize, exp_bias: i32) -> f64 {
    let mut exp: i32 = exp_bias.wrapping_add(1024 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: usize = 0;
    if bits == 0 {
        return 0.0;
    }
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero_usize(bits);
    bits = bits.wrapping_shl(clz as u32);
    exp = exp.wrapping_sub(clz);
    bits = bits.wrapping_shr((63 - GenerateRealFromBits_f64_GeneratePositiveTag_1_kExp) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val: usize = sign
        | (exp as usize).wrapping_shl(GenerateRealFromBits_f64_GeneratePositiveTag_1_kExp as u32)
        | (bits & GenerateRealFromBits_f64_GeneratePositiveTag_1_kMask);
    // bit_cast to the output-type
    let result: f64 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn GenerateRealFromBits_f64_GenerateSignedTag_0(mut bits: usize, exp_bias: i32) -> f64 {
    let mut exp: i32 = exp_bias.wrapping_add(1024 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: usize = bits & 0x8000000000000000;
    // adjust the bits and the exponent to account for removing
    // the leading bit.
    bits = bits & 0x7FFFFFFFFFFFFFFF;
    exp = exp.wrapping_add(1);
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero_usize(bits);
    bits = bits.wrapping_shl((clz & 63) as u32);
    exp = exp.wrapping_sub(clz);
    bits = bits.wrapping_shr((63 - GenerateRealFromBits_f64_GenerateSignedTag_0_kExp) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val: usize = sign
        | (exp as usize).wrapping_shl(GenerateRealFromBits_f64_GenerateSignedTag_0_kExp as u32)
        | (bits & GenerateRealFromBits_f64_GenerateSignedTag_0_kMask);
    // bit_cast to the output-type
    let result: f64 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn GenerateRealFromBits_f32_GenerateNegativeTag_0(mut bits: usize, exp_bias: i32) -> f32 {
    let mut exp: i32 = exp_bias.wrapping_add(128 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: u32 = 1 << (GenerateRealFromBits_f32_GenerateNegativeTag_0_kUintBits - 1);
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero_usize(bits);
    bits = bits.wrapping_shl((clz & 63) as u32);
    exp = exp.wrapping_sub(clz);
    bits = bits.wrapping_shr((63 - GenerateRealFromBits_f32_GenerateNegativeTag_0_kExp) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val: u32 = sign
        | (exp as u32).wrapping_shl(GenerateRealFromBits_f32_GenerateNegativeTag_0_kExp as u32)
        | (bits as u32 & GenerateRealFromBits_f32_GenerateNegativeTag_0_kMask);
    // bit_cast to the output-type
    let result: f32 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn GenerateRealFromBits_f32_GeneratePositiveTag_0(mut bits: usize, exp_bias: i32) -> f32 {
    let mut exp: i32 = exp_bias.wrapping_add(128 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: u32 = 0;
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero_usize(bits);
    bits = bits.wrapping_shl((clz & 63) as u32);
    exp = exp.wrapping_sub(clz);
    bits = bits.wrapping_shr((63 - GenerateRealFromBits_f32_GeneratePositiveTag_0_kExp) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val: u32 = sign
        | (exp as u32).wrapping_shl(GenerateRealFromBits_f32_GeneratePositiveTag_0_kExp as u32)
        | (bits as u32 & GenerateRealFromBits_f32_GeneratePositiveTag_0_kMask);
    // bit_cast to the output-type
    let result: f32 = rt::bit_cast(val);
    result
}

#[inline]
pub unsafe fn GenerateRealFromBits_f32_GeneratePositiveTag_1(mut bits: usize, exp_bias: i32) -> f32 {
    let mut exp: i32 = exp_bias.wrapping_add(128 - 2);
    // Determine the sign bit.
    // Depending on the SignedTag, this may use the left-most bit
    // or it may be a constant value.
    let sign: u32 = 0;
    if bits == 0 {
        return 0.0;
    }
    // Number of leading zeros is mapped to the exponent: 2^-clz
    // bits is 0..01xxxxxx. After shifting, we're left with 1xxx...0..0
    let clz = countl_zero_usize(bits);
    bits = bits.wrapping_shl(clz as u32);
    exp = exp.wrapping_sub(clz);
    bits = bits.wrapping_shr((63 - GenerateRealFromBits_f32_GeneratePositiveTag_1_kExp) as u32);
    // Construct the 32-bit or 64-bit IEEE 754 floating-point value from
    // the individual fields: sign, exp, mantissa(bits).
    let val: u32 = sign
        | (exp as u32).wrapping_shl(GenerateRealFromBits_f32_GeneratePositiveTag_1_kExp as u32)
        | (bits as u32 & GenerateRealFromBits_f32_GeneratePositiveTag_1_kMask);
    // bit_cast to the output-type
    let result: f32 = rt::bit_cast(val);
    result
}

pub const GenerateRealFromBits_f32_GenerateNegativeTag_0_kExp: i32 = 24 - 1;

pub const GenerateRealFromBits_f32_GeneratePositiveTag_0_kExp: i32 = 24 - 1;

pub const GenerateRealFromBits_f32_GeneratePositiveTag_1_kExp: i32 = 24 - 1;

pub const GenerateRealFromBits_f64_GeneratePositiveTag_0_kExp: i32 = 53 - 1;

pub const GenerateRealFromBits_f64_GenerateNegativeTag_0_kExp: i32 = 53 - 1;

pub const GenerateRealFromBits_f64_GenerateSignedTag_0_kExp: i32 = 53 - 1;

pub const GenerateRealFromBits_f64_GeneratePositiveTag_1_kExp: i32 = 53 - 1;

pub const GenerateRealFromBits_f32_GenerateNegativeTag_0_kMask: u32 =
    (1 << GenerateRealFromBits_f32_GenerateNegativeTag_0_kExp) - 1;

pub const GenerateRealFromBits_f32_GeneratePositiveTag_0_kMask: u32 =
    (1 << GenerateRealFromBits_f32_GeneratePositiveTag_0_kExp) - 1;

pub const GenerateRealFromBits_f32_GeneratePositiveTag_1_kMask: u32 =
    (1 << GenerateRealFromBits_f32_GeneratePositiveTag_1_kExp) - 1;

pub const GenerateRealFromBits_f64_GeneratePositiveTag_0_kMask: usize =
    (1 << GenerateRealFromBits_f64_GeneratePositiveTag_0_kExp) - 1;

pub const GenerateRealFromBits_f64_GenerateNegativeTag_0_kMask: usize =
    (1 << GenerateRealFromBits_f64_GenerateNegativeTag_0_kExp) - 1;

pub const GenerateRealFromBits_f64_GenerateSignedTag_0_kMask: usize =
    (1 << GenerateRealFromBits_f64_GenerateSignedTag_0_kExp) - 1;

pub const GenerateRealFromBits_f64_GeneratePositiveTag_1_kMask: usize =
    (1 << GenerateRealFromBits_f64_GeneratePositiveTag_1_kExp) - 1;

pub const GenerateRealFromBits_f32_GenerateNegativeTag_0_kUintBits: i32 = (size_of::<u32>() * 8) as i32;

pub const GenerateRealFromBits_f64_GenerateNegativeTag_0_kUintBits: i32 = (size_of::<usize>() * 8) as i32;

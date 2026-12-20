// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/fixed-dtoa.cc

use crate::lib::span::__Cr_span_af3c9;
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{MakeUint128, op_eq, op_shl, op_shr, uint128};
use crate::src::base::numbers::double::Double;

/// Represents a 128bit type. This class wraps abseil's uint128, which is a
/// native type on platforms that support 128bit integers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt128 {
    pub value_: uint128,
}

impl UInt128 {
    #[inline]
    pub unsafe fn new(high: usize, low: usize) -> Self { Self { value_: MakeUint128(high, low) } }

    #[inline]
    pub unsafe fn Multiply(this: *mut Self, multiplicand: u32) {
        uint128::op_mul_assign(&raw mut (*this).value_, uint128::new_u32(multiplicand));
    }

    #[inline]
    pub unsafe fn Shift(this: *mut Self, shift_amount: i32) {
        uint128::op_shr_assign(&raw mut (*this).value_, shift_amount);
    }

    /// Modifies *this to *this MOD (2^power).
    /// Returns *this DIV (2^power).
    #[inline]
    pub unsafe fn DivModPowerOf2(this: *mut Self, power: i32) -> i32 {
        let result = op_shr((*this).value_, power);
        uint128::op_sub_assign(&raw mut (*this).value_, op_shl(result, power));
        result.to_i32()
    }

    #[inline]
    pub unsafe fn IsZero(self) -> bool { op_eq(self.value_, uint128::new(0)) }

    #[inline]
    pub unsafe fn BitAt(this: *mut Self, position: i32) -> i32 { op_shr((*this).value_, position).to_i32() & 1 }
}

/// Includes the hidden bit.
pub const kDoubleSignificandSize: i32 = 53;

pub unsafe fn FillDigits32FixedLength(
    mut number: u32,
    requested_length: i32,
    buffer: __Cr_span_af3c9<i8, *mut i8>,
    length: *mut i32,
) {
    let mut i = requested_length.wrapping_sub(1);
    while i >= 0 {
        *buffer.__Cr_op_index_usize_const_83f89((*length).wrapping_add(i) as usize) =
            (b'0' as u32).wrapping_add(number % 10) as i8;
        number = number / 10;
        i = i.wrapping_sub(1);
    }
    *length = (*length).wrapping_add(requested_length);
}

pub unsafe fn FillDigits32(mut number: u32, buffer: __Cr_span_af3c9<i8, *mut i8>, length: *mut i32) {
    let mut number_length: i32 = 0;
    // We fill the digits in reverse order and exchange them afterwards.
    while number != 0 {
        let digit = (number % 10) as i32;
        number = number / 10;
        *buffer.__Cr_op_index_usize_const_83f89((*length).wrapping_add(number_length) as usize) =
            (b'0' as i32).wrapping_add(digit) as i8;
        number_length = number_length.wrapping_add(1);
    }
    // Exchange the digits.
    let mut i = *length;
    let mut j = (*length).wrapping_add(number_length).wrapping_sub(1);
    while i < j {
        let tmp = *buffer.__Cr_op_index_usize_const_83f89(i as usize);
        *buffer.__Cr_op_index_usize_const_83f89(i as usize) = *buffer.__Cr_op_index_usize_const_83f89(j as usize);
        *buffer.__Cr_op_index_usize_const_83f89(j as usize) = tmp;
        i = i.wrapping_add(1);
        j = j.wrapping_sub(1);
    }
    *length = (*length).wrapping_add(number_length);
}

pub unsafe fn FillDigits64FixedLength(
    mut number: usize,
    requested_length: i32,
    buffer: __Cr_span_af3c9<i8, *mut i8>,
    length: *mut i32,
) {
    let kTen7: u32 = 10000000;
    // For efficiency cut the number into 3 uint32_t parts, and print those.
    let part2 = (number % kTen7 as usize) as u32;
    number = number / kTen7 as usize;
    let part1 = (number % kTen7 as usize) as u32;
    let part0 = (number / kTen7 as usize) as u32;
    FillDigits32FixedLength(part0, 3, buffer, length);
    FillDigits32FixedLength(part1, 7, buffer, length);
    FillDigits32FixedLength(part2, 7, buffer, length);
}

pub unsafe fn FillDigits64(mut number: usize, buffer: __Cr_span_af3c9<i8, *mut i8>, length: *mut i32) {
    let kTen7: u32 = 10000000;
    // For efficiency cut the number into 3 uint32_t parts, and print those.
    let part2 = (number % kTen7 as usize) as u32;
    number = number / kTen7 as usize;
    let part1 = (number % kTen7 as usize) as u32;
    let part0 = (number / kTen7 as usize) as u32;
    if part0 != 0 {
        FillDigits32(part0, buffer, length);
        FillDigits32FixedLength(part1, 7, buffer, length);
        FillDigits32FixedLength(part2, 7, buffer, length);
    } else if part1 != 0 {
        FillDigits32(part1, buffer, length);
        FillDigits32FixedLength(part2, 7, buffer, length);
    } else {
        FillDigits32(part2, buffer, length);
    }
}

pub unsafe fn DtoaRoundUp(buffer: __Cr_span_af3c9<i8, *mut i8>, length: *mut i32, decimal_point: *mut i32) {
    // An empty buffer represents 0.
    if *length == 0 {
        *buffer.__Cr_op_index_usize_const_83f89(0) = b'1' as i8;
        *decimal_point = 1;
        *length = 1;
        return;
    }
    // Round the last digit until we either have a digit that was not '9' or until
    // we reached the first digit.
    let p_1 = buffer.__Cr_op_index_usize_const_83f89((*length).wrapping_sub(1) as usize);
    *p_1 = (*p_1).wrapping_add(1);
    let mut i = (*length).wrapping_sub(1);
    while i > 0 {
        if *buffer.__Cr_op_index_usize_const_83f89(i as usize) as i32 != b'0' as i32 + 10 {
            return;
        }
        *buffer.__Cr_op_index_usize_const_83f89(i as usize) = b'0' as i8;
        let p_2 = buffer.__Cr_op_index_usize_const_83f89(i.wrapping_sub(1) as usize);
        *p_2 = (*p_2).wrapping_add(1);
        i = i.wrapping_sub(1);
    }
    // If the first digit is now '0' + 10, we would need to set it to '0' and add
    // a '1' in front. However we reach the first digit only if all following
    // digits had been '9' before rounding up. Now all trailing digits are '0' and
    // we simply switch the first digit to '1' and update the decimal-point
    // (indicating that the point is now one digit to the right).
    if *buffer.__Cr_op_index_usize_const_83f89(0) as i32 == b'0' as i32 + 10 {
        *buffer.__Cr_op_index_usize_const_83f89(0) = b'1' as i8;
        *decimal_point = (*decimal_point).wrapping_add(1);
    }
}

/// The given fractionals number represents a fixed-point number with binary
/// point at bit (-exponent).
/// Preconditions:
///   -128 <= exponent <= 0.
///   0 <= fractionals * 2^exponent < 1
///   The buffer holds the result.
/// The function will round its result. During the rounding-process digits not
/// generated by this function might be updated, and the decimal-point variable
/// might be updated. If this function generates the digits 99 and the buffer
/// already contained "199" (thus yielding a buffer of "19999") then a
/// rounding-up will change the contents of the buffer to "20000".
pub unsafe fn FillFractionals(
    mut fractionals: usize,
    exponent: i32,
    fractional_count: i32,
    buffer: __Cr_span_af3c9<i8, *mut i8>,
    length: *mut i32,
    decimal_point: *mut i32,
) {
    // 'fractionals' is a fixed-point number, with binary point at bit
    // (-exponent). Inside the function the non-converted remainder of fractionals
    // is a fixed-point number, with binary point at bit 'point'.
    if exponent.wrapping_neg() <= 64 {
        // One 64 bit number is sufficient.
        let mut point = exponent.wrapping_neg();
        for _ in 0..fractional_count {
            if fractionals == 0 {
                break;
            }
            // Instead of multiplying by 10 we multiply by 5 and adjust the point
            // location. This way the fractionals variable will not overflow.
            // Invariant at the beginning of the loop: fractionals < 2^point.
            // Initially we have: point <= 64 and fractionals < 2^56
            // After each iteration the point is decremented by one.
            // Note that 5^3 = 125 < 128 = 2^7.
            // Therefore three iterations of this loop will not overflow fractionals
            // (even without the subtraction at the end of the loop body). At this
            // time point will satisfy point <= 61 and therefore fractionals < 2^point
            // and any further multiplication of fractionals by 5 will not overflow.
            fractionals = fractionals.wrapping_mul(5);
            point = point.wrapping_sub(1);
            let digit = fractionals.wrapping_shr(point as u32) as i32;
            *buffer.__Cr_op_index_usize_const_83f89(*length as usize) = (b'0' as i32).wrapping_add(digit) as i8;
            *length = (*length).wrapping_add(1);
            fractionals = fractionals.wrapping_sub((digit as usize).wrapping_shl(point as u32));
        }
        // If the first bit after the point is set we have to round up.
        if point > 0 && (fractionals.wrapping_shr(point.wrapping_sub(1) as u32) & 1) == 1 {
            DtoaRoundUp(buffer, length, decimal_point);
        }
    } else {
        // We need 128 bits.
        let mut fractionals128 = UInt128::new(fractionals, 0);
        UInt128::Shift(&raw mut fractionals128, exponent.wrapping_neg().wrapping_sub(64));
        let mut point: i32 = 128;
        for _ in 0..fractional_count {
            if fractionals128.IsZero() {
                break;
            }
            // As before: instead of multiplying by 10 we multiply by 5 and adjust the
            // point location.
            // This multiplication will not overflow for the same reasons as before.
            UInt128::Multiply(&raw mut fractionals128, 5);
            point = point.wrapping_sub(1);
            let digit = UInt128::DivModPowerOf2(&raw mut fractionals128, point);
            *buffer.__Cr_op_index_usize_const_83f89(*length as usize) = (b'0' as i32).wrapping_add(digit) as i8;
            *length = (*length).wrapping_add(1);
        }
        if UInt128::BitAt(&raw mut fractionals128, point.wrapping_sub(1)) == 1 {
            DtoaRoundUp(buffer, length, decimal_point);
        }
    }
}

/// Removes leading and trailing zeros.
/// If leading zeros are removed then the decimal point position is adjusted.
pub unsafe fn TrimZeros(buffer: __Cr_span_af3c9<i8, *mut i8>, length: *mut i32, decimal_point: *mut i32) {
    while *length > 0 && *buffer.__Cr_op_index_usize_const_83f89((*length).wrapping_sub(1) as usize) as u8 == b'0' {
        *length = (*length).wrapping_sub(1);
    }
    let mut first_non_zero: i32 = 0;
    while first_non_zero < *length && *buffer.__Cr_op_index_usize_const_83f89(first_non_zero as usize) as u8 == b'0' {
        first_non_zero = first_non_zero.wrapping_add(1);
    }
    if first_non_zero != 0 {
        let mut i = first_non_zero;
        while i < *length {
            *buffer.__Cr_op_index_usize_const_83f89(i.wrapping_sub(first_non_zero) as usize) =
                *buffer.__Cr_op_index_usize_const_83f89(i as usize);
            i = i.wrapping_add(1);
        }
        *length = (*length).wrapping_sub(first_non_zero);
        *decimal_point = (*decimal_point).wrapping_sub(first_non_zero);
    }
}

pub unsafe fn FastFixedDtoa(
    v: f64,
    fractional_count: i32,
    buffer: __Cr_span_af3c9<i8, *mut i8>,
    length: *mut i32,
    decimal_point: *mut i32,
) -> bool {
    let kMaxUInt32: u32 = 0xFFFFFFFF;
    let mut significand = Double::new(v).Significand();
    let exponent = Double::new(v).Exponent();
    // v = significand * 2^exponent (with significand a 53bit integer).
    // If the exponent is larger than 20 (i.e. we may have a 73bit number) then we
    // don't know how to compute the representation. 2^73 ~= 9.5*10^21.
    // If necessary this limit could probably be increased, but we don't need
    // more.
    if exponent > 20 {
        return false;
    }
    if fractional_count > 20 {
        return false;
    }
    *length = 0;
    // At most kDoubleSignificandSize bits of the significand are non-zero.
    // Given a 64 bit integer we have 11 0s followed by 53 potentially non-zero
    // bits:  0..11*..0xxx..53*..xx
    if exponent.wrapping_add(kDoubleSignificandSize) > 64 {
        // The exponent must be > 11.
        //
        // We know that v = significand * 2^exponent.
        // And the exponent > 11.
        // We simplify the task by dividing v by 10^17.
        // The quotient delivers the first digits, and the remainder fits into a 64
        // bit number.
        // Dividing by 10^17 is equivalent to dividing by 5^17*2^17.
        let kFive17: usize = 0xB1_A2BC_2EC5; // 5^17
        let mut divisor = kFive17;
        let divisor_power: i32 = 17;
        let mut dividend = significand;
        // Let v = f * 2^e with f == significand and e == exponent.
        // Then need q (quotient) and r (remainder) as follows:
        //   v            = q * 10^17       + r
        //   f * 2^e      = q * 10^17       + r
        //   f * 2^e      = q * 5^17 * 2^17 + r
        // If e > 17 then
        //   f * 2^(e-17) = q * 5^17        + r/2^17
        // else
        //   f  = q * 5^17 * 2^(17-e) + r/2^e
        let quotient: u32;
        let remainder: usize;
        if exponent > divisor_power {
            // We only allow exponents of up to 20 and therefore (17 - e) <= 3
            dividend = dividend.wrapping_shl(exponent.wrapping_sub(divisor_power) as u32);
            quotient = rt::div(dividend, divisor) as u32;
            remainder = rt::rem(dividend, divisor).wrapping_shl(divisor_power as u32);
        } else {
            divisor = divisor.wrapping_shl(divisor_power.wrapping_sub(exponent) as u32);
            quotient = rt::div(dividend, divisor) as u32;
            remainder = rt::rem(dividend, divisor).wrapping_shl(exponent as u32);
        }
        FillDigits32(quotient, buffer, length);
        FillDigits64FixedLength(remainder, divisor_power, buffer, length);
        *decimal_point = *length;
    } else if exponent >= 0 {
        // 0 <= exponent <= 11
        significand = significand.wrapping_shl(exponent as u32);
        FillDigits64(significand, buffer, length);
        *decimal_point = *length;
    } else if exponent > -kDoubleSignificandSize {
        // We have to cut the number.
        let integrals = significand.wrapping_shr(exponent.wrapping_neg() as u32);
        let fractionals = significand.wrapping_sub(integrals.wrapping_shl(exponent.wrapping_neg() as u32));
        if integrals > kMaxUInt32 as usize {
            FillDigits64(integrals, buffer, length);
        } else {
            FillDigits32(integrals as u32, buffer, length);
        }
        *decimal_point = *length;
        FillFractionals(fractionals, exponent, fractional_count, buffer, length, decimal_point);
    } else if exponent < -128 {
        // This configuration (with at most 20 digits) means that all digits must be
        // 0.
        *buffer.__Cr_op_index_usize_const_83f89(0) = 0;
        *length = 0;
        *decimal_point = fractional_count.wrapping_neg();
    } else {
        *decimal_point = 0;
        FillFractionals(significand, exponent, fractional_count, buffer, length, decimal_point);
    }
    TrimZeros(buffer, length, decimal_point);
    *buffer.__Cr_op_index_usize_const_83f89(*length as usize) = 0;
    if *length == 0 {
        // The string is empty and the decimal_point thus has no importance. Mimick
        // Gay's dtoa and and set it to -fractional_count.
        *decimal_point = fractional_count.wrapping_neg();
    }
    true
}

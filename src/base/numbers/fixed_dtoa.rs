// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/fixed-dtoa.cc

use crate::lib::absl::numeric::int128::{Uint128, eq, make_uint128, shl, shr};
use crate::lib::span::span;
use crate::src::base::numbers::double::Double;

/// Represents a 128bit type. This class wraps abseil's uint128, which is a
/// native type on platforms that support 128bit integers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt128 {
    pub value: Uint128,
}

impl UInt128 {
    #[inline]
    pub unsafe fn new(high: usize, low: usize) -> Self { Self { value: make_uint128(high, low) } }

    #[inline]
    pub unsafe fn multiply(this: *mut Self, multiplicand: u32) {
        Uint128::mul_assign(&raw mut (*this).value, Uint128::from_u32(multiplicand));
    }

    #[inline]
    pub unsafe fn shift(this: *mut Self, shift_amount: i32) {
        Uint128::shr_assign(&raw mut (*this).value, shift_amount);
    }

    /// Modifies *this to *this MOD (2^power).
    /// Returns *this DIV (2^power).
    #[inline]
    pub unsafe fn div_mod_power_of2(this: *mut Self, power: i32) -> i32 {
        let result = shr((*this).value, power);
        Uint128::sub_assign(&raw mut (*this).value, shl(result, power));
        result.to_i32()
    }

    #[inline]
    pub unsafe fn is_zero(self) -> bool { eq(self.value, Uint128::new(0)) }

    #[inline]
    pub unsafe fn bit_at(this: *mut Self, position: i32) -> i32 { shr((*this).value, position).to_i32() & 1 }
}

/// Includes the hidden bit.
pub const DOUBLE_SIGNIFICAND_SIZE: i32 = 53;

pub unsafe fn fill_digits32_fixed_length(mut number: u32, requested_length: i32, buffer: span<i8>, length: *mut i32) {
    let mut i = requested_length.wrapping_sub(1);
    while i >= 0 {
        *buffer.index((*length).wrapping_add(i) as usize) = (b'0' as u32 + number % 10) as i8;
        number /= 10;
        i -= 1;
    }
    *length = (*length).wrapping_add(requested_length);
}

pub unsafe fn fill_digits32(mut number: u32, buffer: span<i8>, length: *mut i32) {
    let mut number_length: i32 = 0;
    // We fill the digits in reverse order and exchange them afterwards.
    while number != 0 {
        let digit = (number % 10) as i32;
        number /= 10;
        *buffer.index((*length).wrapping_add(number_length) as usize) = (b'0' as i32 + digit) as i8;
        number_length = number_length.wrapping_add(1);
    }
    // Exchange the digits.
    let mut i = *length;
    let mut j = (*length).wrapping_add(number_length).wrapping_sub(1);
    while i < j {
        let tmp = *buffer.index(i as usize);
        *buffer.index(i as usize) = *buffer.index(j as usize);
        *buffer.index(j as usize) = tmp;
        i += 1;
        j -= 1;
    }
    *length = (*length).wrapping_add(number_length);
}

pub unsafe fn fill_digits64_fixed_length(mut number: usize, requested_length: i32, buffer: span<i8>, length: *mut i32) {
    let ten7: u32 = 10000000;
    // For efficiency cut the number into 3 uint32_t parts, and print those.
    let part2 = (number % ten7 as usize) as u32;
    number /= ten7 as usize;
    let part1 = (number % ten7 as usize) as u32;
    let part0 = (number / ten7 as usize) as u32;
    fill_digits32_fixed_length(part0, 3, buffer, length);
    fill_digits32_fixed_length(part1, 7, buffer, length);
    fill_digits32_fixed_length(part2, 7, buffer, length);
}

pub unsafe fn fill_digits64(mut number: usize, buffer: span<i8>, length: *mut i32) {
    let ten7: u32 = 10000000;
    // For efficiency cut the number into 3 uint32_t parts, and print those.
    let part2 = (number % ten7 as usize) as u32;
    number /= ten7 as usize;
    let part1 = (number % ten7 as usize) as u32;
    let part0 = (number / ten7 as usize) as u32;
    if part0 != 0 {
        fill_digits32(part0, buffer, length);
        fill_digits32_fixed_length(part1, 7, buffer, length);
        fill_digits32_fixed_length(part2, 7, buffer, length);
    } else if part1 != 0 {
        fill_digits32(part1, buffer, length);
        fill_digits32_fixed_length(part2, 7, buffer, length);
    } else {
        fill_digits32(part2, buffer, length);
    }
}

pub unsafe fn dtoa_round_up(buffer: span<i8>, length: *mut i32, decimal_point: *mut i32) {
    // An empty buffer represents 0.
    if *length == 0 {
        *buffer.index(0) = b'1' as i8;
        *decimal_point = 1;
        *length = 1;
        return;
    }
    // Round the last digit until we either have a digit that was not '9' or until
    // we reached the first digit.
    let p = buffer.index((*length).wrapping_sub(1) as usize);
    *p = (*p).wrapping_add(1);
    let mut i = (*length).wrapping_sub(1);
    while i > 0 {
        if *buffer.index(i as usize) as i32 != b'0' as i32 + 10 {
            return;
        }
        *buffer.index(i as usize) = b'0' as i8;
        let p_2 = buffer.index((i - 1) as usize);
        *p_2 = (*p_2).wrapping_add(1);
        i -= 1;
    }
    // If the first digit is now '0' + 10, we would need to set it to '0' and add
    // a '1' in front. However we reach the first digit only if all following
    // digits had been '9' before rounding up. Now all trailing digits are '0' and
    // we simply switch the first digit to '1' and update the decimal-point
    // (indicating that the point is now one digit to the right).
    if *buffer.index(0) as i32 == b'0' as i32 + 10 {
        *buffer.index(0) = b'1' as i8;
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
pub unsafe fn fill_fractionals(
    mut fractionals: usize,
    exponent: i32,
    fractional_count: i32,
    buffer: span<i8>,
    length: *mut i32,
    decimal_point: *mut i32,
) {
    rt::dcheck!(-128 <= exponent && exponent <= 0);
    // 'fractionals' is a fixed-point number, with binary point at bit
    // (-exponent). Inside the function the non-converted remainder of fractionals
    // is a fixed-point number, with binary point at bit 'point'.
    if exponent.wrapping_neg() <= 64 {
        // One 64 bit number is sufficient.
        rt::dcheck!(fractionals >> 56 == 0);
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
            *buffer.index(*length as usize) = (b'0' as i32).wrapping_add(digit) as i8;
            *length = (*length).wrapping_add(1);
            fractionals = fractionals.wrapping_sub((digit as usize).wrapping_shl(point as u32));
        }
        // If the first bit after the point is set we have to round up.
        if point > 0 && (fractionals.wrapping_shr((point - 1) as u32) & 1) == 1 {
            dtoa_round_up(buffer, length, decimal_point);
        }
    } else {
        // We need 128 bits.
        rt::dcheck!(64 < exponent.wrapping_neg() && exponent.wrapping_neg() <= 128);
        let mut fractionals128 = UInt128::new(fractionals, 0);
        UInt128::shift(&raw mut fractionals128, exponent.wrapping_neg().wrapping_sub(64));
        let mut point: i32 = 128;
        for _ in 0..fractional_count {
            if fractionals128.is_zero() {
                break;
            }
            // As before: instead of multiplying by 10 we multiply by 5 and adjust the
            // point location.
            // This multiplication will not overflow for the same reasons as before.
            UInt128::multiply(&raw mut fractionals128, 5);
            point = point.wrapping_sub(1);
            let digit = UInt128::div_mod_power_of2(&raw mut fractionals128, point);
            *buffer.index(*length as usize) = (b'0' as i32).wrapping_add(digit) as i8;
            *length = (*length).wrapping_add(1);
        }
        if UInt128::bit_at(&raw mut fractionals128, point.wrapping_sub(1)) == 1 {
            dtoa_round_up(buffer, length, decimal_point);
        }
    }
}

/// Removes leading and trailing zeros.
/// If leading zeros are removed then the decimal point position is adjusted.
pub unsafe fn trim_zeros(buffer: span<i8>, length: *mut i32, decimal_point: *mut i32) {
    while *length > 0 && *buffer.index((*length).wrapping_sub(1) as usize) as u8 == b'0' {
        *length = (*length).wrapping_sub(1);
    }
    let mut first_non_zero: i32 = 0;
    while first_non_zero < *length && *buffer.index(first_non_zero as usize) as u8 == b'0' {
        first_non_zero += 1;
    }
    if first_non_zero != 0 {
        let mut i = first_non_zero;
        while i < *length {
            *buffer.index(i.wrapping_sub(first_non_zero) as usize) = *buffer.index(i as usize);
            i += 1;
        }
        *length = (*length).wrapping_sub(first_non_zero);
        *decimal_point = (*decimal_point).wrapping_sub(first_non_zero);
    }
}

pub unsafe fn fast_fixed_dtoa(
    v: f64,
    fractional_count: i32,
    buffer: span<i8>,
    length: *mut i32,
    decimal_point: *mut i32,
) -> bool {
    let max_uint32: u32 = 0xFFFFFFFF;
    let mut significand = Double::new(v).significand();
    let exponent = Double::new(v).exponent();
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
    // At most DOUBLE_SIGNIFICAND_SIZE bits of the significand are non-zero.
    // Given a 64 bit integer we have 11 0s followed by 53 potentially non-zero
    // bits:  0..11*..0xxx..53*..xx
    if exponent + DOUBLE_SIGNIFICAND_SIZE > 64 {
        // The exponent must be > 11.
        //
        // We know that v = significand * 2^exponent.
        // And the exponent > 11.
        // We simplify the task by dividing v by 10^17.
        // The quotient delivers the first digits, and the remainder fits into a 64
        // bit number.
        // Dividing by 10^17 is equivalent to dividing by 5^17*2^17.
        let five17: usize = 0xB1_A2BC_2EC5; // 5^17
        let mut divisor = five17;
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
            dividend <<= exponent - divisor_power;
            quotient = rt::div(dividend, divisor) as u32;
            remainder = rt::rem(dividend, divisor) << divisor_power;
        } else {
            divisor = divisor.wrapping_shl(divisor_power.wrapping_sub(exponent) as u32);
            quotient = rt::div(dividend, divisor) as u32;
            remainder = rt::rem(dividend, divisor).wrapping_shl(exponent as u32);
        }
        fill_digits32(quotient, buffer, length);
        fill_digits64_fixed_length(remainder, divisor_power, buffer, length);
        *decimal_point = *length;
    } else if exponent >= 0 {
        // 0 <= exponent <= 11
        significand <<= exponent;
        fill_digits64(significand, buffer, length);
        *decimal_point = *length;
    } else if exponent > -DOUBLE_SIGNIFICAND_SIZE {
        // We have to cut the number.
        let integrals = significand >> -exponent;
        let fractionals = significand.wrapping_sub(integrals << -exponent);
        if integrals > max_uint32 as usize {
            fill_digits64(integrals, buffer, length);
        } else {
            fill_digits32(integrals as u32, buffer, length);
        }
        *decimal_point = *length;
        fill_fractionals(fractionals, exponent, fractional_count, buffer, length, decimal_point);
    } else if exponent < -128 {
        // This configuration (with at most 20 digits) means that all digits must be
        // 0.
        rt::dcheck!(fractional_count <= 20);
        *buffer.index(0) = 0;
        *length = 0;
        *decimal_point = fractional_count.wrapping_neg();
    } else {
        *decimal_point = 0;
        fill_fractionals(significand, exponent, fractional_count, buffer, length, decimal_point);
    }
    trim_zeros(buffer, length, decimal_point);
    *buffer.index(*length as usize) = 0;
    if *length == 0 {
        // The string is empty and the decimal_point thus has no importance. Mimick
        // Gay's dtoa and and set it to -fractional_count.
        *decimal_point = fractional_count.wrapping_neg();
    }
    true
}

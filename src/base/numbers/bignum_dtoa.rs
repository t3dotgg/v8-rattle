// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/bignum-dtoa.cc, src/base/numbers/bignum-dtoa.h

use crate::lib::span::span;
use crate::src::base::numbers::bignum::Bignum;
use crate::src::base::numbers::double::Double;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BignumDtoaMode {
    /// Return the shortest correct representation.
    /// For example the output of 0.299999999999999988897 is (the less accurate but
    /// correct) 0.3.
    BIGNUM_DTOA_SHORTEST,
    /// Return a fixed number of digits after the decimal point.
    /// For instance fixed(0.1, 4) becomes 0.1000
    /// If the input number is big, the output will be big.
    BIGNUM_DTOA_FIXED,
    /// Return a fixed number of digits, no matter what the exponent is.
    BIGNUM_DTOA_PRECISION,
}

pub unsafe fn normalized_exponent(mut significand: usize, mut exponent: i32) -> i32 {
    rt::dcheck!(significand != 0);
    while (significand & Double::HIDDEN_BIT) == 0 {
        significand = significand << 1;
        exponent = exponent.wrapping_sub(1);
    }
    exponent
}

pub unsafe fn bignum_dtoa(
    v: f64,
    mode: BignumDtoaMode,
    requested_digits: i32,
    buffer: span<i8>,
    length: *mut i32,
    decimal_point: *mut i32,
) {
    rt::dcheck!(v > 0.0);
    rt::dcheck!(!Double::new(v).is_special());
    let significand = Double::new(v).significand();
    let is_even = (significand & 1) == 0;
    let exponent = Double::new(v).exponent();
    let normalized_exponent = self::normalized_exponent(significand, exponent);
    // estimated_power might be too low by 1.
    let estimated_power = estimate_power(normalized_exponent);
    // Shortcut for Fixed.
    // The requested digits correspond to the digits after the point. If the
    // number is much too small, then there is no need in trying to get any
    // digits.
    if matches!(mode, BignumDtoaMode::BIGNUM_DTOA_FIXED)
        && estimated_power.wrapping_neg().wrapping_sub(1) > requested_digits
    {
        *buffer.index(0) = 0;
        *length = 0;
        // Set decimal-point to -requested_digits. This is what Gay does.
        // Note that it should not have any effect anyways since the string is
        // empty.
        *decimal_point = requested_digits.wrapping_neg();
        return;
    }
    rt::local!(numerator = Bignum::construct());
    rt::local!(denominator = Bignum::construct());
    rt::local!(delta_minus = Bignum::construct());
    rt::local!(delta_plus = Bignum::construct());
    // Make sure the bignum can grow large enough. The smallest double equals
    // 4e-324. In this case the denominator needs fewer than 324*4 binary digits.
    // The maximum double is 1.7976931348623157e308 which needs fewer than
    // 308*4 binary digits.
    rt::dcheck!(Bignum::MAX_SIGNIFICANT_BITS >= 324 * 4);
    let need_boundary_deltas = matches!(mode, BignumDtoaMode::BIGNUM_DTOA_SHORTEST);
    initial_scaled_start_values(
        v,
        estimated_power,
        need_boundary_deltas,
        numerator,
        denominator,
        delta_minus,
        delta_plus,
    );
    // We now have v = (numerator / denominator) * 10^estimated_power.
    fixup_multiply10(estimated_power, is_even, decimal_point, numerator, denominator, delta_minus, delta_plus);
    // We now have v = (numerator / denominator) * 10^(decimal_point-1), and
    //  1 <= (numerator + delta_plus) / denominator < 10
    match mode {
        BignumDtoaMode::BIGNUM_DTOA_SHORTEST => {
            generate_shortest_digits(numerator, denominator, delta_minus, delta_plus, is_even, buffer, length);
        }
        BignumDtoaMode::BIGNUM_DTOA_FIXED => {
            bignum_to_fixed(requested_digits, decimal_point, numerator, denominator, buffer, length);
        }
        BignumDtoaMode::BIGNUM_DTOA_PRECISION => {
            generate_counted_digits(requested_digits, decimal_point, numerator, denominator, buffer, length);
        }
    }
    *buffer.index(*length as usize) = 0;
}

/// Generates digits from the left to the right and stops when the generated
/// digits yield the shortest decimal representation of v.
/// The procedure starts generating digits from the left to the right and stops
/// when the generated digits yield the shortest decimal representation of v. A
/// decimal representation of v is a number lying closer to v than to any other
/// double, so it converts to v when read.
///
/// This is true if d, the decimal representation, is between m- and m+, the
/// upper and lower boundaries. d must be strictly between them if !is_even.
///           m- := (numerator - delta_minus) / denominator
///           m+ := (numerator + delta_plus) / denominator
///
/// Precondition: 0 <= (numerator+delta_plus) / denominator < 10.
///   If 1 <= (numerator+delta_plus) / denominator < 10 then no leading 0 digit
///   will be produced. This should be the standard precondition.
pub unsafe fn generate_shortest_digits(
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    mut delta_plus: *mut Bignum,
    is_even: bool,
    buffer: span<i8>,
    length: *mut i32,
) {
    // Small optimization: if delta_minus and delta_plus are the same just reuse
    // one of the two bignums.
    if Bignum::equal(delta_minus, delta_plus) {
        delta_plus = delta_minus;
    }
    *length = 0;
    loop {
        let digit = Bignum::divide_modulo_int_bignum(numerator, denominator);
        rt::dcheck!(digit <= 9); // digit is a uint16_t and therefore always positive.
        // digit = numerator / denominator (integer division).
        // numerator = numerator % denominator.
        let v = *length;
        *length = v.wrapping_add(1);
        *buffer.index(v as usize) = (digit as i8).wrapping_add(b'0' as i8);
        // Can we stop already?
        // If the remainder of the division is less than the distance to the lower
        // boundary we can stop. In this case we simply round down (discarding the
        // remainder).
        // Similarly we test if we can round up (using the upper boundary).
        let in_delta_room_minus: bool =
            if is_even { Bignum::less_equal(numerator, delta_minus) } else { Bignum::less(numerator, delta_minus) };
        let in_delta_room_plus: bool = if is_even {
            Bignum::plus_compare(numerator, delta_plus, denominator) >= 0
        } else {
            Bignum::plus_compare(numerator, delta_plus, denominator) > 0
        };
        if !in_delta_room_minus && !in_delta_room_plus {
            // Prepare for next iteration.
            Bignum::times10(numerator);
            Bignum::times10(delta_minus);
            // We optimized delta_plus to be equal to delta_minus (if they share the
            // same value). So don't multiply delta_plus if they point to the same
            // object.
            if delta_minus != delta_plus {
                Bignum::times10(delta_plus);
            }
        } else if in_delta_room_minus && in_delta_room_plus {
            // Let's see if 2*numerator < denominator.
            // If yes, then the next digit would be < 5 and we can round down.
            let compare = Bignum::plus_compare(numerator, numerator, denominator);
            if compare < 0 {
                // Remaining digits are less than .5. -> Round down (== do nothing).
            } else if compare > 0 {
                // Remaining digits are more than .5 of denominator. -> Round up.
                // Note that the last digit could not be a '9' as otherwise the whole
                // loop would have stopped earlier.
                // We still have an assert here in case the preconditions were not
                // satisfied.
                // DCHECK_NE(buffer[(*length) - 1], '9');
                let p = buffer.index((*length).wrapping_sub(1) as usize);
                *p = (*p).wrapping_add(1);
            } else {
                // Halfway case.
                // TODO(floitsch): need a way to solve half-way cases.
                //   For now let's round towards even (since this is what Gay seems to
                //   do).

                if (*buffer.index((*length).wrapping_sub(1) as usize) as i32 - b'0' as i32) % 2 == 0 {
                    // Round down => Do nothing.
                } else {
                    // DCHECK_NE(buffer[(*length) - 1], '9');
                    let p = buffer.index((*length).wrapping_sub(1) as usize);
                    *p = (*p).wrapping_add(1);
                }
            }
            return;
        } else if in_delta_room_minus {
            // Round down (== do nothing).
            return;
        } else {
            // in_delta_room_plus
            // Round up.
            // Note again that the last digit could not be '9' since this would have
            // stopped the loop earlier.
            // We still have an DCHECK here, in case the preconditions were not
            // satisfied.
            // DCHECK_NE(buffer[(*length) - 1], '9');
            let p = buffer.index((*length).wrapping_sub(1) as usize);
            *p = (*p).wrapping_add(1);
            return;
        }
    }
}

/// Generates 'count' digits of numerator/denominator.
/// Once 'count' digits have been produced rounds the result depending on the
/// remainder (remainders of exactly .5 round upwards). Might update the
/// decimal_point when rounding up (for example for 0.9999).
/// Let v = numerator / denominator < 10.
/// Then we generate 'count' digits of d = x.xxxxx... (without the decimal point)
/// from left to right. Once 'count' digits have been produced we decide wether
/// to round up or down. Remainders of exactly .5 round upwards. Numbers such
/// as 9.999999 propagate a carry all the way, and change the
/// exponent (decimal_point), when rounding upwards.
pub unsafe fn generate_counted_digits(
    count: i32,
    decimal_point: *mut i32,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    buffer: span<i8>,
    length: *mut i32,
) {
    rt::dcheck!(count >= 0);
    for i in 0..count.wrapping_sub(1) {
        let mut digit = Bignum::divide_modulo_int_bignum(numerator, denominator);
        rt::dcheck!(digit <= 9); // digit is a uint16_t and therefore always positive.
        // digit = numerator / denominator (integer division).
        // numerator = numerator % denominator.
        *buffer.index(i as usize) = (digit as i8).wrapping_add(b'0' as i8);
        // Prepare for next iteration.
        Bignum::times10(numerator);
    }
    // Generate the last digit.
    let mut digit = Bignum::divide_modulo_int_bignum(numerator, denominator);
    if Bignum::plus_compare(numerator, numerator, denominator) >= 0 {
        digit = digit.wrapping_add(1);
    }
    *buffer.index(count.wrapping_sub(1) as usize) = (digit as i8).wrapping_add(b'0' as i8);
    // Correct bad digits (in case we had a sequence of '9's). Propagate the
    // carry until we hat a non-'9' or til we reach the first digit.
    let mut i = count.wrapping_sub(1);
    while i > 0 {
        if *buffer.index(i as usize) as i32 != b'0' as i32 + 10 {
            break;
        }
        *buffer.index(i as usize) = b'0' as i8;
        let p = buffer.index((i - 1) as usize);
        *p = (*p).wrapping_add(1);
        i -= 1;
    }
    if *buffer.index(0) as i32 == b'0' as i32 + 10 {
        // Propagate a carry past the top place.
        *buffer.index(0) = b'1' as i8;
        *decimal_point = (*decimal_point).wrapping_add(1);
    }
    *length = count;
}

/// Generates 'requested_digits' after the decimal point.
/// Generates 'requested_digits' after the decimal point. It might omit
/// trailing '0's. If the input number is too small then no digits at all are
/// generated (ex.: 2 fixed digits for 0.00001).
///
/// Input verifies:  1 <= (numerator + delta) / denominator < 10.
pub unsafe fn bignum_to_fixed(
    requested_digits: i32,
    decimal_point: *mut i32,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    buffer: span<i8>,
    length: *mut i32,
) {
    // Note that we have to look at more than just the requested_digits, since
    // a number could be rounded up. Example: v=0.5 with requested_digits=0.
    // Even though the power of v equals 0 we can't just stop here.
    if (*decimal_point).wrapping_neg() > requested_digits {
        // The number is definitively too small.
        // Ex: 0.001 with requested_digits == 1.
        // Set decimal-point to -requested_digits. This is what Gay does.
        // Note that it should not have any effect anyways since the string is
        // empty.
        *decimal_point = requested_digits.wrapping_neg();
        *length = 0;
    } else if (*decimal_point).wrapping_neg() == requested_digits {
        // We only need to verify if the number rounds down or up.
        // Ex: 0.04 and 0.06 with requested_digits == 1.
        rt::dcheck!(*decimal_point == requested_digits.wrapping_neg());
        // Initially the fraction lies in range (1, 10]. Multiply the denominator
        // by 10 so that we can compare more easily.
        Bignum::times10(denominator);
        if Bignum::plus_compare(numerator, numerator, denominator) >= 0 {
            // If the fraction is >= 0.5 then we have to include the rounded
            // digit.
            *buffer.index(0) = b'1' as i8;
            *length = 1;
            *decimal_point = (*decimal_point).wrapping_add(1);
        } else {
            // Note that we caught most of similar cases earlier.
            *length = 0;
        }
        return;
    } else {
        // The requested digits correspond to the digits after the point.
        // The variable 'needed_digits' includes the digits before the point.
        let needed_digits = (*decimal_point).wrapping_add(requested_digits);
        generate_counted_digits(needed_digits, decimal_point, numerator, denominator, buffer, length);
    }
}

/// Forward declarations:
/// Returns an estimation of k such that 10^(k-1) <= v < 10^k.
/// Returns an estimation of k such that 10^(k-1) <= v < 10^k where
/// v = f * 2^exponent and 2^52 <= f < 2^53.
/// v is hence a normalized double with the given exponent. The output is an
/// approximation for the exponent of the decimal approimation .digits * 10^k.
///
/// The result might undershoot by 1 in which case 10^k <= v < 10^k+1.
/// Note: this property holds for v's upper boundary m+ too.
///    10^k <= m+ < 10^k+1.
///   (see explanation below).
///
/// Examples:
///  estimate_power(0)   => 16
///  estimate_power(-52) => 0
///
/// Note: e >= 0 => EstimatedPower(e) > 0. No similar claim can be made for e<0.
pub unsafe fn estimate_power(exponent: i32) -> i32 {
    // This function estimates log10 of v where v = f*2^e (with e == exponent).
    // Note that 10^floor(log10(v)) <= v, but v <= 10^ceil(log10(v)).
    // Note that f is bounded by its container size. Let p = 53 (the double's
    // significand size). Then 2^(p-1) <= f < 2^p.
    //
    // Given that log10(v) == log2(v)/log2(10) and e+(len(f)-1) is quite close
    // to log2(v) the function is simplified to (e+(len(f)-1)/log2(10)).
    // The computed number undershoots by less than 0.631 (when we compute log3
    // and not log10).
    //
    // Optimization: since we only need an approximated result this computation
    // can be performed on 64 bit integers. On x86/x64 architecture the speedup is
    // not really measurable, though.
    //
    // Since we want to avoid overshooting we decrement by 1e10 so that
    // floating-point imprecisions don't affect us.
    //
    // Explanation for v's boundary m+: the computation takes advantage of
    // the fact that 2^(p-1) <= f < 2^p. Boundaries still satisfy this requirement
    // (even for denormals where the delta can be much more important).

    let _1_log10: f64 = 0.30102999566398114; // 1/lg(10)
    // For doubles len(f) == 53 (don't forget the hidden bit).
    let significand_size: i32 = 53;
    let estimate: f64 =
        rt::math::ceil(exponent.wrapping_add(significand_size).wrapping_sub(1) as f64 * _1_log10 - 1e-10);
    rt::f64_to_i32(estimate)
}

/// See comments for initial_scaled_start_values.
pub unsafe fn initial_scaled_start_values_positive_exponent(
    v: f64,
    estimated_power: i32,
    need_boundary_deltas: bool,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    delta_plus: *mut Bignum,
) {
    // A positive exponent implies a positive power.
    rt::dcheck!(estimated_power >= 0);
    // Since the estimated_power is positive we simply multiply the denominator
    // by 10^estimated_power.

    // numerator = v.
    Bignum::assign_uint64(numerator, Double::new(v).significand());
    Bignum::shift_left(numerator, Double::new(v).exponent());
    // denominator = 10^estimated_power.
    Bignum::assign_power_uint16(denominator, 10, estimated_power);
    if need_boundary_deltas {
        // Introduce a common denominator so that the deltas to the boundaries are
        // integers.
        Bignum::shift_left(denominator, 1);
        Bignum::shift_left(numerator, 1);
        // Let v = f * 2^e, then m+ - v = 1/2 * 2^e; With the common
        // denominator (of 2) delta_plus equals 2^e.
        Bignum::assign_uint16(delta_plus, 1);
        Bignum::shift_left(delta_plus, Double::new(v).exponent());
        // Same for delta_minus (with adjustments below if f == 2^p-1).
        Bignum::assign_uint16(delta_minus, 1);
        Bignum::shift_left(delta_minus, Double::new(v).exponent());
        // If the significand (without the hidden bit) is 0, then the lower
        // boundary is closer than just half a ulp (unit in the last place).
        // There is only one exception: if the next lower number is a denormal then
        // the distance is 1 ulp. This cannot be the case for exponent >= 0 (but we
        // have to test it in the other function where exponent < 0).
        let v_bits = Double::new(v).as_uint64();
        if (v_bits & Double::SIGNIFICAND_MASK) == 0 {
            // The lower boundary is closer at half the distance of "normal" numbers.
            // Increase the common denominator and adapt all but the delta_minus.
            Bignum::shift_left(denominator, 1); // *2
            Bignum::shift_left(numerator, 1); // *2
            Bignum::shift_left(delta_plus, 1); // *2
        }
    }
}

/// See comments for initial_scaled_start_values
pub unsafe fn initial_scaled_start_values_negative_exponent_positive_power(
    v: f64,
    estimated_power: i32,
    need_boundary_deltas: bool,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    delta_plus: *mut Bignum,
) {
    let significand = Double::new(v).significand();
    let exponent = Double::new(v).exponent();
    // v = f * 2^e with e < 0, and with estimated_power >= 0.
    // This means that e is close to 0 (have a look at how estimated_power is
    // computed).

    // numerator = significand
    //  since v = significand * 2^exponent this is equivalent to
    //  numerator = v * / 2^-exponent
    Bignum::assign_uint64(numerator, significand);
    // denominator = 10^estimated_power * 2^-exponent (with exponent < 0)
    Bignum::assign_power_uint16(denominator, 10, estimated_power);
    Bignum::shift_left(denominator, exponent.wrapping_neg());
    if need_boundary_deltas {
        // Introduce a common denominator so that the deltas to the boundaries are
        // integers.
        Bignum::shift_left(denominator, 1);
        Bignum::shift_left(numerator, 1);
        // Let v = f * 2^e, then m+ - v = 1/2 * 2^e; With the common
        // denominator (of 2) delta_plus equals 2^e.
        // Given that the denominator already includes v's exponent the distance
        // to the boundaries is simply 1.
        Bignum::assign_uint16(delta_plus, 1);
        // Same for delta_minus (with adjustments below if f == 2^p-1).
        Bignum::assign_uint16(delta_minus, 1);
        // If the significand (without the hidden bit) is 0, then the lower
        // boundary is closer than just one ulp (unit in the last place).
        // There is only one exception: if the next lower number is a denormal
        // then the distance is 1 ulp. Since the exponent is close to zero
        // (otherwise estimated_power would have been negative) this cannot happen
        // here either.
        let v_bits = Double::new(v).as_uint64();
        if (v_bits & Double::SIGNIFICAND_MASK) == 0 {
            // The lower boundary is closer at half the distance of "normal" numbers.
            // Increase the denominator and adapt all but the delta_minus.
            Bignum::shift_left(denominator, 1); // *2
            Bignum::shift_left(numerator, 1); // *2
            Bignum::shift_left(delta_plus, 1); // *2
        }
    }
}

/// See comments for initial_scaled_start_values
pub unsafe fn initial_scaled_start_values_negative_exponent_negative_power(
    v: f64,
    estimated_power: i32,
    need_boundary_deltas: bool,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    delta_plus: *mut Bignum,
) {
    let minimal_normalized_exponent: usize = 0x0010_0000_0000_0000;
    let significand = Double::new(v).significand();
    let exponent = Double::new(v).exponent();
    // Instead of multiplying the denominator with 10^estimated_power we
    // multiply all values (numerator and deltas) by 10^-estimated_power.

    // Use numerator as temporary container for power_ten.
    let power_ten = numerator;
    Bignum::assign_power_uint16(power_ten, 10, estimated_power.wrapping_neg());
    if need_boundary_deltas {
        // Since power_ten == numerator we must make a copy of 10^estimated_power
        // before we complete the computation of the numerator.
        // delta_plus = delta_minus = 10^estimated_power
        Bignum::assign_bignum(delta_plus, power_ten);
        Bignum::assign_bignum(delta_minus, power_ten);
    }
    // numerator = significand * 2 * 10^-estimated_power
    //  since v = significand * 2^exponent this is equivalent to
    // numerator = v * 10^-estimated_power * 2 * 2^-exponent.
    // Remember: numerator has been abused as power_ten. So no need to assign it
    //  to itself.
    rt::dcheck!(numerator == power_ten);
    Bignum::multiply_by_uint64(numerator, significand);
    // denominator = 2 * 2^-exponent with exponent < 0.
    Bignum::assign_uint16(denominator, 1);
    Bignum::shift_left(denominator, exponent.wrapping_neg());
    if need_boundary_deltas {
        // Introduce a common denominator so that the deltas to the boundaries are
        // integers.
        Bignum::shift_left(numerator, 1);
        Bignum::shift_left(denominator, 1);
        // With this shift the boundaries have their correct value, since
        // delta_plus = 10^-estimated_power, and
        // delta_minus = 10^-estimated_power.
        // These assignments have been done earlier.

        // The special case where the lower boundary is twice as close.
        // This time we have to look out for the exception too.
        let v_bits = Double::new(v).as_uint64();
        // The only exception where a significand == 0 has its boundaries at
        // "normal" distances:
        if (v_bits & Double::SIGNIFICAND_MASK) == 0 && (v_bits & Double::EXPONENT_MASK) != minimal_normalized_exponent {
            Bignum::shift_left(numerator, 1); // *2
            Bignum::shift_left(denominator, 1); // *2
            Bignum::shift_left(delta_plus, 1); // *2
        }
    }
}

/// Computes v / 10^estimated_power exactly, as a ratio of two bignums, numerator
/// and denominator.
/// Let v = significand * 2^exponent.
/// Computes v / 10^estimated_power exactly, as a ratio of two bignums, numerator
/// and denominator. The functions generate_shortest_digits and
/// generate_counted_digits will then convert this ratio to its decimal
/// representation d, with the required accuracy.
/// Then d * 10^estimated_power is the representation of v.
/// (Note: the fraction and the estimated_power might get adjusted before
/// generating the decimal representation.)
///
/// The initial start values consist of:
///  - a scaled numerator: s.t. numerator/denominator == v / 10^estimated_power.
///  - a scaled (common) denominator.
///  optionally (used by generate_shortest_digits to decide if it has the shortest
///  decimal converting back to v):
///  - v - m-: the distance to the lower boundary.
///  - m+ - v: the distance to the upper boundary.
///
/// v, m+, m-, and therefore v - m- and m+ - v all share the same denominator.
///
/// Let ep == estimated_power, then the returned values will satisfy:
///  v / 10^ep = numerator / denominator.
///  v's boundarys m- and m+:
///    m- / 10^ep == v / 10^ep - delta_minus / denominator
///    m+ / 10^ep == v / 10^ep + delta_plus / denominator
///  Or in other words:
///    m- == v - delta_minus * 10^ep / denominator;
///    m+ == v + delta_plus * 10^ep / denominator;
///
/// Since 10^(k-1) <= v < 10^k    (with k == estimated_power)
///  or       10^k <= v < 10^(k+1)
///  we then have 0.1 <= numerator/denominator < 1
///           or    1 <= numerator/denominator < 10
///
/// It is then easy to kickstart the digit-generation routine.
///
/// The boundary-deltas are only filled if need_boundary_deltas is set.
pub unsafe fn initial_scaled_start_values(
    v: f64,
    estimated_power: i32,
    need_boundary_deltas: bool,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    delta_plus: *mut Bignum,
) {
    if Double::new(v).exponent() >= 0 {
        initial_scaled_start_values_positive_exponent(
            v,
            estimated_power,
            need_boundary_deltas,
            numerator,
            denominator,
            delta_minus,
            delta_plus,
        );
    } else if estimated_power >= 0 {
        initial_scaled_start_values_negative_exponent_positive_power(
            v,
            estimated_power,
            need_boundary_deltas,
            numerator,
            denominator,
            delta_minus,
            delta_plus,
        );
    } else {
        initial_scaled_start_values_negative_exponent_negative_power(
            v,
            estimated_power,
            need_boundary_deltas,
            numerator,
            denominator,
            delta_minus,
            delta_plus,
        );
    }
}

/// Multiplies numerator/denominator so that its values lies in the range 1-10.
/// Returns decimal_point s.t.
///  v = numerator'/denominator' * 10^(decimal_point-1)
///     where numerator' and denominator' are the values of numerator and
///     denominator after the call to this function.
/// This routine multiplies numerator/denominator so that its values lies in the
/// range 1-10. That is after a call to this function we have:
///    1 <= (numerator + delta_plus) /denominator < 10.
/// Let numerator the input before modification and numerator' the argument
/// after modification, then the output-parameter decimal_point is such that
///  numerator / denominator * 10^estimated_power ==
///    numerator' / denominator' * 10^(decimal_point - 1)
/// In some cases estimated_power was too low, and this is already the case. We
/// then simply adjust the power so that 10^(k-1) <= v < 10^k (with k ==
/// estimated_power) but do not touch the numerator or denominator.
/// Otherwise the routine multiplies the numerator and the deltas by 10.
pub unsafe fn fixup_multiply10(
    estimated_power: i32,
    is_even: bool,
    decimal_point: *mut i32,
    numerator: *mut Bignum,
    denominator: *mut Bignum,
    delta_minus: *mut Bignum,
    delta_plus: *mut Bignum,
) {
    let in_range: bool = if is_even {
        // For IEEE doubles half-way cases (in decimal system numbers ending with 5)
        // are rounded to the closest floating-point number with even significand.
        Bignum::plus_compare(numerator, delta_plus, denominator) >= 0
    } else {
        Bignum::plus_compare(numerator, delta_plus, denominator) > 0
    };
    if in_range {
        // Since numerator + delta_plus >= denominator we already have
        // 1 <= numerator/denominator < 10. Simply update the estimated_power.
        *decimal_point = estimated_power.wrapping_add(1);
    } else {
        *decimal_point = estimated_power;
        Bignum::times10(numerator);
        if Bignum::equal(delta_minus, delta_plus) {
            Bignum::times10(delta_minus);
            Bignum::assign_bignum(delta_plus, delta_minus);
        } else {
            Bignum::times10(delta_minus);
            Bignum::times10(delta_plus);
        }
    }
}

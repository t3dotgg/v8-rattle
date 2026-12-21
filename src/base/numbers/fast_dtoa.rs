// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/fast-dtoa.cc, src/base/numbers/fast-dtoa.h

use crate::lib::span::span;
use crate::src::base::logging::unreachable;
use crate::src::base::numbers::cached_powers::PowersOfTenCache;
use crate::src::base::numbers::diy_fp::DiyFp;
use crate::src::base::numbers::double::Double;
use rt::{Place as _, Ptr, Text as _};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastDtoaMode {
    /// Computes the shortest representation of the given input. The returned
    /// result will be the most accurate number of this length. Longer
    /// representations might be more accurate.
    FAST_DTOA_SHORTEST,
    /// Computes a representation where the precision (number of digits) is
    /// given as input. The precision is independent of the decimal point.
    FAST_DTOA_PRECISION,
}

/// fast_dtoa will produce at most FAST_DTOA_MAXIMAL_LENGTH digits. This does not
/// include the terminating '\0' character.
pub const FAST_DTOA_MAXIMAL_LENGTH: i32 = 17;

/// The minimal and maximal target exponent define the range of w's binary
/// exponent, where 'w' is the result of multiplying the input by a cached power
/// of ten.
///
/// A different range might be chosen on a different platform, to optimize digit
/// generation, but a smaller range requires more powers of ten to be cached.
pub const MINIMAL_TARGET_EXPONENT: i32 = -60;

pub const MAXIMAL_TARGET_EXPONENT: i32 = -32;

/// Adjusts the last digit of the generated number, and screens out generated
/// solutions that may be inaccurate. A solution may be inaccurate if it is
/// outside the safe interval, or if we ctannot prove that it is closer to the
/// input than a neighboring representation of the same length.
///
/// Input: * buffer containing the digits of too_high / 10^kappa
///        * the buffer's length
///        * distance_too_high_w == (too_high - w).f() * unit
///        * unsafe_interval == (too_high - too_low).f() * unit
///        * rest = (too_high - buffer * 10^kappa).f() * unit
///        * ten_kappa = 10^kappa * unit
///        * unit = the common multiplier
/// Output: returns true if the buffer is guaranteed to contain the closest
///    representable number to the input.
///  Modifies the generated digits in the buffer to approach (round towards) w.
pub unsafe fn round_weed(
    last_digit: Ptr<i8>,
    distance_too_high_w: usize,
    unsafe_interval: usize,
    mut rest: usize,
    ten_kappa: usize,
    unit: usize,
) -> bool {
    let small_distance = distance_too_high_w.wrapping_sub(unit);
    let big_distance = distance_too_high_w.wrapping_add(unit);
    // Let w_low  = too_high - big_distance, and
    //     w_high = too_high - small_distance.
    // Note: w_low < w < w_high
    //
    // The real w (* unit) must lie somewhere inside the interval
    // ]w_low; w_high[ (often written as "(w_low; w_high)")

    // Basically the buffer currently contains a number in the unsafe interval
    // ]too_low; too_high[ with too_low < w < too_high
    //
    //  too_high - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    //                     ^v 1 unit            ^      ^                 ^      ^
    //  boundary_high ---------------------     .      .                 .      .
    //                     ^v 1 unit            .      .                 .      .
    //   - - - - - - - - - - - - - - - - - - -  +  - - + - - - - - -     .      .
    //                                          .      .         ^       .      .
    //                                          .  big_distance  .       .      .
    //                                          .      .         .       .    rest
    //                              small_distance     .         .       .      .
    //                                          v      .         .       .      .
    //  w_high - - - - - - - - - - - - - - - - - -     .         .       .      .
    //                     ^v 1 unit                   .         .       .      .
    //  w ----------------------------------------     .         .       .      .
    //                     ^v 1 unit                   v         .       .      .
    //  w_low  - - - - - - - - - - - - - - - - - - - - -         .       .      .
    //                                                           .       .      v
    //  buffer --------------------------------------------------+-------+--------
    //                                                           .       .
    //                                                  safe_interval    .
    //                                                           v       .
    //   - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -     .
    //                     ^v 1 unit                                     .
    //  boundary_low -------------------------                     unsafe_interval
    //                     ^v 1 unit                                     v
    //  too_low  - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    //
    //
    // Note that the value of buffer could lie anywhere inside the range too_low
    // to too_high.
    //
    // boundary_low, boundary_high and w are approximations of the real boundaries
    // and v (the input number). They are guaranteed to be precise up to one unit.
    // In fact the error is guaranteed to be strictly less than one unit.
    //
    // Anything that lies outside the unsafe interval is guaranteed not to round
    // to v when read again.
    // Anything that lies inside the safe interval is guaranteed to round to v
    // when read again.
    // If the number inside the buffer lies inside the unsafe interval but not
    // inside the safe interval then we simply do not know and bail out (returning
    // false).
    //
    // Similarly we have to take into account the imprecision of 'w' when finding
    // the closest representation of 'w'. If we have two potential
    // representations, and one is closer to both w_low and w_high, then we know
    // it is closer to the actual value v.
    //
    // By generating the digits of too_high we got the largest (closest to
    // too_high) buffer that is still in the unsafe interval. In the case where
    // w_high < buffer < too_high we try to decrement the buffer.
    // This way the buffer approaches (rounds towards) w.
    // There are 3 conditions that stop the decrementation process:
    //   1) the buffer is already below w_high
    //   2) decrementing the buffer would make it leave the unsafe interval
    //   3) decrementing the buffer would yield a number below w_high and farther
    //      away than the current number. In other words:
    //              (buffer{-1} < w_high) && w_high - buffer{-1} > buffer - w_high
    // Instead of using the buffer directly we use its distance to too_high.
    // Conceptually rest ~= too_high - buffer
    // We need to do the following tests in this order to avoid over- and
    // underflows.
    rt::dcheck!(rest <= unsafe_interval);
    // Negated condition 1
    // Negated condition 2
    // buffer{-1} > w_high
    while rest < small_distance
        && unsafe_interval.wrapping_sub(rest) >= ten_kappa
        && (rest.wrapping_add(ten_kappa) < small_distance
            || small_distance.wrapping_sub(rest) >= rest.wrapping_add(ten_kappa).wrapping_sub(small_distance))
    {
        *last_digit.m() = (*last_digit).wrapping_sub(1);
        rest = rest.wrapping_add(ten_kappa);
    }
    // We have approached w+ as much as possible. We now test if approaching w-
    // would require changing the buffer. If yes, then we have two possible
    // representations close to w, but we cannot decide which one is closer.
    if rest < big_distance
        && unsafe_interval.wrapping_sub(rest) >= ten_kappa
        && (rest.wrapping_add(ten_kappa) < big_distance
            || big_distance.wrapping_sub(rest) > rest.wrapping_add(ten_kappa).wrapping_sub(big_distance))
    {
        return false;
    }
    // Weeding test.
    //   The safe interval is [too_low + 2 ulp; too_high - 2 ulp]
    //   Since too_low = too_high - unsafe_interval this is equivalent to
    //      [too_high - unsafe_interval + 4 ulp; too_high - 2 ulp]
    //   Conceptually we have: rest ~= too_high - buffer
    2usize.wrapping_mul(unit) <= rest && rest <= unsafe_interval.wrapping_sub(4usize.wrapping_mul(unit))
}

/// Rounds the buffer upwards if the result is closer to v by possibly adding
/// 1 to the buffer. If the precision of the calculation is not sufficient to
/// round correctly, return false.
/// The rounding might shift the whole buffer in which case the kappa is
/// adjusted. For example "99", kappa = 3 might become "10", kappa = 4.
///
/// If 2*rest > ten_kappa then the buffer needs to be round up.
/// rest can have an error of +/- 1 unit. This function accounts for the
/// imprecision and returns false, if the rounding direction cannot be
/// unambiguously determined.
///
/// Precondition: rest < ten_kappa.
pub unsafe fn round_weed_counted(
    buffer: span<i8>,
    length: i32,
    rest: usize,
    ten_kappa: usize,
    unit: usize,
    kappa: Ptr<i32>,
) -> bool {
    rt::dcheck!(rest < ten_kappa);
    // The following tests are done in a specific order to avoid overflows. They
    // will work correctly with any uint64 values of rest < ten_kappa and unit.
    //
    // If the unit is too big, then we don't know which way to round. For example
    // a unit of 50 means that the real number lies within rest +/- 50. If
    // 10^kappa == 40 then there is no way to tell which way to round.
    if unit >= ten_kappa {
        return false;
    }
    // Even if unit is just half the size of 10^kappa we are already completely
    // lost. (And after the previous test we know that the expression will not
    // over/underflow.)
    if ten_kappa.wrapping_sub(unit) <= unit {
        return false;
    }
    // If 2 * (rest + unit) <= 10^kappa we can safely round down.
    if ten_kappa.wrapping_sub(rest) > rest
        && ten_kappa.wrapping_sub(2usize.wrapping_mul(rest)) >= 2usize.wrapping_mul(unit)
    {
        return true;
    }
    // If 2 * (rest - unit) >= 10^kappa, then we can safely round up.
    if rest > unit && ten_kappa.wrapping_sub(rest.wrapping_sub(unit)) <= rest.wrapping_sub(unit) {
        // Increment the last digit recursively until we find a non '9' digit.
        let p = buffer.index(length.wrapping_sub(1) as usize);
        *p.m() = (*p).wrapping_add(1);
        let mut i = length.wrapping_sub(1);
        while i > 0 {
            if *buffer.index(i as usize) as i32 != b'0' as i32 + 10 {
                break;
            }
            *buffer.index(i as usize).m() = b'0' as i8;
            let p_2 = buffer.index((i - 1) as usize);
            *p_2.m() = (*p_2).wrapping_add(1);
            i -= 1;
        }
        // If the first digit is now '0'+ 10 we had a buffer with all '9's. With the
        // exception of the first digit all digits are now '0'. Simply switch the
        // first digit to '1' and adjust the kappa. Example: "99" becomes "10" and
        // the power (the kappa) is increased.
        if *buffer.index(0) as i32 == b'0' as i32 + 10 {
            *buffer.index(0).m() = b'1' as i8;
            *kappa.m() = (*kappa).wrapping_add(1);
        }
        return true;
    }
    false
}

pub const TEN4: u32 = 10000;

pub const TEN5: u32 = 100000;

pub const TEN6: u32 = 1000000;

pub const TEN7: u32 = 10000000;

pub const TEN8: u32 = 100000000;

pub const TEN9: u32 = 1000000000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivMagic {
    pub mul: u32,
    pub shift: u32,
}

/// This table was computed by libdivide. Essentially, the shift is
/// floor(log2(x)), and the mul is 2^(33 + shift) / x, rounded up and truncated
/// to 32 bits.
pub static DIV: rt::Const<[DivMagic; 9]> = rt::Const::new([
    DivMagic { mul: 0, shift: 0 },
    DivMagic { mul: 0x9999999a, shift: 3 },
    DivMagic { mul: 0x47ae147b, shift: 6 },
    DivMagic { mul: 0x0624dd30, shift: 9 },
    DivMagic { mul: 0xa36e2eb2, shift: 13 },
    DivMagic { mul: 0x4f8b588f, shift: 16 },
    DivMagic { mul: 0x0c6f7a0c, shift: 19 },
    DivMagic { mul: 0xad7f29ac, shift: 23 },
    DivMagic { mul: 0x5798ee24, shift: 26 },
]);

/// Returns *val / divisor, and does *val %= divisor. d must be the DivMagic
/// corresponding to the divisor.
///
/// This algorithm is exactly the same as libdivide's branch-free u32 algorithm,
/// except that we add back a branch anyway to support 1.
///
/// GCC/Clang uses a slightly different algorithm that doesn't need
/// the extra rounding step (and that would allow us to do 1 without
/// a branch), but it requires a pre-shift for the case of 10000,
/// so it ends up slower, at least on x86-64.
///
/// Note that this is actually a small loss for certain CPUs with
/// a very fast divider (e.g. Zen 3), but a significant win for most
/// others (including the entire Skylake family).
#[inline]
pub unsafe fn fast_divmod(val: Ptr<u32>, divisor: u32, d: Ptr<DivMagic>) -> u32 {
    if divisor == 1 {
        let digit = *val;
        *val.m() = 0;
        digit
    } else {
        let q = ((*val as usize * d.mul as usize) >> 32) as u32;
        let t = ((*val).wrapping_sub(q) >> 1).wrapping_add(q);
        let digit = t.wrapping_shr(d.shift);
        *val.m() = (*val).wrapping_sub(digit.wrapping_mul(divisor));
        digit
    }
}

/// Returns the biggest power of ten that is less than or equal than the given
/// number. We furthermore receive the maximum number of bits 'number' has.
/// If number_bits == 0 then 0^-1 is returned
/// The number of bits must be <= 32.
/// Precondition: number < (1 << (number_bits + 1)).
#[inline]
pub unsafe fn biggest_power_ten(number: u32, number_bits: i32, power: Ptr<u32>, exponent: Ptr<u32>) {
    match number_bits {
        32 | 31 | 30 | 29 | 28 | 27 | 26 | 25 | 24 | 23 | 22 | 21 | 20 | 19 | 18 | 17 | 16 | 15 | 14 | 13
        | 12 | 11 | 10 | 9 | 8 | 7 | 6 | 5 | 4 | 3 | 2 | 1 | 0 => 'switch: {
            'case: {
                'case2: {
                    'case3: {
                        'case4: {
                            'case5: {
                                'case6: {
                                    'case7: {
                                        'case8: {
                                            'case9: {
                                                'case10: {
                                                    match number_bits {
                                                        32 | 31 | 30 => {}
                                                        29 | 28 | 27 => break 'case10,
                                                        26 | 25 | 24 => break 'case9,
                                                        23 | 22 | 21 | 20 => break 'case8,
                                                        19 | 18 | 17 => break 'case7,
                                                        16 | 15 | 14 => break 'case6,
                                                        13 | 12 | 11 | 10 => break 'case5,
                                                        9 | 8 | 7 => break 'case4,
                                                        6 | 5 | 4 => break 'case3,
                                                        3 | 2 | 1 => break 'case2,
                                                        _ => break 'case,
                                                    }
                                                    if TEN9 <= number {
                                                        *power.m() = TEN9;
                                                        *exponent.m() = 9;
                                                        break 'switch;
                                                    }
                                                }
                                                if TEN8 <= number {
                                                    *power.m() = TEN8;
                                                    *exponent.m() = 8;
                                                    break 'switch;
                                                }
                                            }
                                            if TEN7 <= number {
                                                *power.m() = TEN7;
                                                *exponent.m() = 7;
                                                break 'switch;
                                            }
                                        }
                                        if TEN6 <= number {
                                            *power.m() = TEN6;
                                            *exponent.m() = 6;
                                            break 'switch;
                                        }
                                    }
                                    if TEN5 <= number {
                                        *power.m() = TEN5;
                                        *exponent.m() = 5;
                                        break 'switch;
                                    }
                                }
                                if TEN4 <= number {
                                    *power.m() = TEN4;
                                    *exponent.m() = 4;
                                    break 'switch;
                                }
                            }
                            if 1000 <= number {
                                *power.m() = 1000;
                                *exponent.m() = 3;
                                break 'switch;
                            }
                        }
                        if 100 <= number {
                            *power.m() = 100;
                            *exponent.m() = 2;
                            break 'switch;
                        }
                    }
                    if 10 <= number {
                        *power.m() = 10;
                        *exponent.m() = 1;
                        break 'switch;
                    }
                }
                if 1 <= number {
                    *power.m() = 1;
                    *exponent.m() = 0;
                    break 'switch;
                }
            }
            *power.m() = 0;
            *exponent.m() = u32::MAX;
        }
        _ => {
            // Following assignments are here to silence compiler warnings.
            *power.m() = 0;
            *exponent.m() = 0;
            unreachable!();
        }
    }
}

/// Generates the digits of input number w.
/// w is a floating-point number (DiyFp), consisting of a significand and an
/// exponent. Its exponent is bounded by MINIMAL_TARGET_EXPONENT and
/// MAXIMAL_TARGET_EXPONENT.
///       Hence -60 <= w.e() <= -32.
///
/// Returns false if it fails, in which case the generated digits in the buffer
/// should not be used.
/// Preconditions:
///  * low, w and high are correct up to 1 ulp (unit in the last place). That
///    is, their error must be less than a unit of their last digits.
///  * low.e() == w.e() == high.e()
///  * low < w < high, and taking into account their error: low~ <= high~
///  * MINIMAL_TARGET_EXPONENT <= w.e() <= MAXIMAL_TARGET_EXPONENT
/// Postconditions: returns false if procedure fails.
///   otherwise:
///     * buffer is not null-terminated, but len contains the number of digits.
///     * buffer contains the shortest possible decimal digit-sequence
///       such that LOW < buffer * 10^kappa < HIGH, where LOW and HIGH are the
///       correct values of low and high (without their error).
///     * if more than one decimal representation gives the minimal number of
///       decimal digits then the one closest to W (where W is the correct value
///       of w) is chosen.
/// Remark: this procedure takes into account the imprecision of its input
///   numbers. If the precision is not enough to guarantee all the postconditions
///   then false is returned. This usually happens rarely (~0.5%).
///
/// Say, for the sake of example, that
///   w.e() == -48, and w.f() == 0x1234567890ABCDEF
/// w's value can be computed by w.f() * 2^w.e()
/// We can obtain w's integral digits by simply shifting w.f() by -w.e().
///  -> w's integral part is 0x1234
///  w's fractional part is therefore 0x567890ABCDEF.
/// Printing w's integral part is easy (simply print 0x1234 in decimal).
/// In order to print its fraction we repeatedly multiply the fraction by 10 and
/// get each digit. Example the first digit after the point would be computed by
///   (0x567890ABCDEF * 10) >> 48. -> 3
/// The whole thing becomes slightly more complicated because we want to stop
/// once we have enough digits. That is, once the digits inside the buffer
/// represent 'w' we can stop. Everything inside the interval low - high
/// represents w. However we have to pay attention to low, high and w's
/// imprecision.
pub unsafe fn digit_gen(low: DiyFp, w: DiyFp, high: DiyFp, outptr: Ptr<Ptr<i8>>, kappa: Ptr<i32>) -> bool {
    rt::dcheck!(low.e() == w.e() && w.e() == high.e());
    rt::dcheck!(low.f().wrapping_add(1) <= high.f().wrapping_sub(1));
    rt::dcheck!(MINIMAL_TARGET_EXPONENT <= w.e() && w.e() <= MAXIMAL_TARGET_EXPONENT);
    // low, w and high are imprecise, but by less than one ulp (unit in the last
    // place).
    // If we remove (resp. add) 1 ulp from low (resp. high) we are certain that
    // the new numbers are outside of the interval we want the final
    // representation to lie in.
    // Inversely adding (resp. removing) 1 ulp from low (resp. high) would yield
    // numbers that are certain to lie in the interval. We will use this fact
    // later on.
    // We will now start by generating the digits within the uncertain
    // interval. Later we will weed out representations that lie outside the safe
    // interval and thus _might_ lie outside the correct interval.
    let mut unit: usize = 1;
    let too_low = DiyFp::with_usize(low.f().wrapping_sub(unit), low.e());
    let too_high = DiyFp::with_usize(high.f().wrapping_add(unit), high.e());
    // too_low and too_high are guaranteed to lie outside the interval we want the
    // generated number in.
    let unsafe_interval = DiyFp::minus(too_high, too_low);
    // We now cut the input number into two parts: the integral digits and the
    // fractionals. We will not write any decimal separator though, but adapt
    // kappa instead.
    // Reminder: we are currently computing the digits (stored inside the buffer)
    // such that:   too_low < buffer * 10^kappa < too_high
    // We use too_high for the digit_generation and stop as soon as possible.
    // If we stop early we effectively round down.
    let one = DiyFp::with_usize(1usize.wrapping_shl(w.e().wrapping_neg() as u32), w.e());
    // Division by one is a shift.
    let mut integrals = too_high.f().wrapping_shr(one.e().wrapping_neg() as u32) as u32;
    // Modulo by one is an and.
    let mut fractionals = too_high.f() & one.f().wrapping_sub(1);
    let mut divisor: u32 = 0;
    let mut divisor_exponent: u32 = 0;
    biggest_power_ten(
        integrals,
        DiyFp::SIGNIFICAND_SIZE.wrapping_sub(one.e().wrapping_neg()),
        divisor.p(),
        divisor_exponent.p(),
    );
    *kappa.m() = divisor_exponent.wrapping_add(1) as i32;
    // Loop invariant: buffer = too_high / 10^kappa  (integer division)
    // The invariant holds for the first iteration: kappa has been initialized
    // with the divisor exponent + 1. And the divisor is the biggest power of ten
    // that is smaller than integrals.
    while *kappa > 0 {
        let digit = fast_divmod(integrals.p(), divisor, DIV.p().cast::<DivMagic>().offset(divisor_exponent as isize));
        *(*outptr).m() = (b'0' as u32).wrapping_add(digit) as i8;
        *outptr.m() = (*outptr).add(1);
        *kappa.m() = (*kappa).wrapping_sub(1);
        // Note that kappa now equals the exponent of the divisor and that the
        // invariant thus holds again.
        let rest = (integrals as usize).wrapping_shl(one.e().wrapping_neg() as u32).wrapping_add(fractionals);
        // Invariant: too_high = buffer * 10^kappa + DiyFp(rest, one.e())
        // Reminder: unsafe_interval.e() == one.e()
        if rest < unsafe_interval.f() {
            // Rounding down (by not emitting the remaining digits) yields a number
            // that lies within the unsafe interval.
            return round_weed(
                (*outptr).sub(1),
                DiyFp::minus(too_high, w).f(),
                unsafe_interval.f(),
                rest,
                (divisor as usize).wrapping_shl(one.e().wrapping_neg() as u32),
                unit,
            );
        }
        if *kappa <= 0 {
            // Don't bother doing the division below. (The compiler ought to
            // figure this out itself, but it doesn't.)
            break;
        }
        divisor /= 10;
        divisor_exponent = divisor_exponent.wrapping_sub(1);
    }
    // The integrals have been generated. We are at the point of the decimal
    // separator. In the following loop we simply multiply the remaining digits by
    // 10 and divide by one. We just need to pay attention to multiply associated
    // data (like the interval or 'unit'), too.
    // Note that the multiplication by 10 does not overflow, because w.e >= -60
    // and thus one.e >= -60.
    rt::dcheck!(one.e() >= -60);
    rt::dcheck!(fractionals < one.f());
    rt::dcheck!(0xFFFF_FFFF_FFFF_FFFF / 10 >= one.f());
    loop {
        fractionals = fractionals.wrapping_mul(10);
        unit = unit.wrapping_mul(10);
        unsafe_interval.set_f(unsafe_interval.f().wrapping_mul(10));
        // Integer division by one.
        let digit = fractionals.wrapping_shr(one.e().wrapping_neg() as u32) as i32;
        *(*outptr).m() = (b'0' as i32).wrapping_add(digit) as i8;
        *outptr.m() = (*outptr).add(1);
        fractionals &= one.f().wrapping_sub(1); // Modulo by one.
        *kappa.m() = (*kappa).wrapping_sub(1);
        if fractionals < unsafe_interval.f() {
            return round_weed(
                (*outptr).sub(1),
                DiyFp::minus(too_high, w).f().wrapping_mul(unit),
                unsafe_interval.f(),
                fractionals,
                one.f(),
                unit,
            );
        }
    }
}

/// Generates (at most) requested_digits of input number w.
/// w is a floating-point number (DiyFp), consisting of a significand and an
/// exponent. Its exponent is bounded by MINIMAL_TARGET_EXPONENT and
/// MAXIMAL_TARGET_EXPONENT.
///       Hence -60 <= w.e() <= -32.
///
/// Returns false if it fails, in which case the generated digits in the buffer
/// should not be used.
/// Preconditions:
///  * w is correct up to 1 ulp (unit in the last place). That
///    is, its error must be strictly less than a unit of its last digit.
///  * MINIMAL_TARGET_EXPONENT <= w.e() <= MAXIMAL_TARGET_EXPONENT
///
/// Postconditions: returns false if procedure fails.
///   otherwise:
///     * buffer is not null-terminated, but length contains the number of
///       digits.
///     * the representation in buffer is the most precise representation of
///       requested_digits digits.
///     * buffer contains at most requested_digits digits of w. If there are less
///       than requested_digits digits then some trailing '0's have been removed.
///     * kappa is such that
///            w = buffer * 10^kappa + eps with |eps| < 10^kappa / 2.
///
/// Remark: This procedure takes into account the imprecision of its input
///   numbers. If the precision is not enough to guarantee all the postconditions
///   then false is returned. This usually happens rarely, but the failure-rate
///   increases with higher requested_digits.
pub unsafe fn digit_gen_counted(
    w: DiyFp,
    mut requested_digits: i32,
    buffer: span<i8>,
    length: Ptr<i32>,
    kappa: Ptr<i32>,
) -> bool {
    rt::dcheck!(MINIMAL_TARGET_EXPONENT <= w.e() && w.e() <= MAXIMAL_TARGET_EXPONENT);
    rt::dcheck!(MINIMAL_TARGET_EXPONENT >= -60);
    rt::dcheck!(MAXIMAL_TARGET_EXPONENT <= -32);
    // w is assumed to have an error less than 1 unit. Whenever w is scaled we
    // also scale its error.
    let mut w_error: usize = 1;
    // We cut the input number into two parts: the integral digits and the
    // fractional digits. We don't emit any decimal separator, but adapt kappa
    // instead. Example: instead of writing "1.2" we put "12" into the buffer and
    // increase kappa by 1.
    let one = DiyFp::with_usize(1usize.wrapping_shl(w.e().wrapping_neg() as u32), w.e());
    // Division by one is a shift.
    let mut integrals = w.f().wrapping_shr(one.e().wrapping_neg() as u32) as u32;
    // Modulo by one is an and.
    let mut fractionals = w.f() & one.f().wrapping_sub(1);
    let mut divisor: u32 = 0;
    let mut divisor_exponent: u32 = 0;
    biggest_power_ten(
        integrals,
        DiyFp::SIGNIFICAND_SIZE.wrapping_sub(one.e().wrapping_neg()),
        divisor.p(),
        divisor_exponent.p(),
    );
    *kappa.m() = divisor_exponent.wrapping_add(1) as i32;
    *length.m() = 0;
    // Loop invariant: buffer = w / 10^kappa  (integer division)
    // The invariant holds for the first iteration: kappa has been initialized
    // with the divisor exponent + 1. And the divisor is the biggest power of ten
    // that is smaller than 'integrals'.
    while *kappa > 0 {
        let digit = fast_divmod(integrals.p(), divisor, DIV.p().cast::<DivMagic>().offset(divisor_exponent as isize));
        *buffer.index(*length as usize).m() = (b'0' as u32).wrapping_add(digit) as i8;
        *length.m() = (*length).wrapping_add(1);
        requested_digits = requested_digits.wrapping_sub(1);
        *kappa.m() = (*kappa).wrapping_sub(1);
        // Note that kappa now equals the exponent of the divisor and that the
        // invariant thus holds again.
        if requested_digits == 0 {
            break;
        }
        divisor /= 10;
        divisor_exponent = divisor_exponent.wrapping_sub(1);
    }
    if requested_digits == 0 {
        let rest = (integrals as usize).wrapping_shl(one.e().wrapping_neg() as u32).wrapping_add(fractionals);
        return round_weed_counted(
            buffer,
            *length,
            rest,
            (divisor as usize).wrapping_shl(one.e().wrapping_neg() as u32),
            w_error,
            kappa,
        );
    }
    // The integrals have been generated. We are at the point of the decimal
    // separator. In the following loop we simply multiply the remaining digits by
    // 10 and divide by one. We just need to pay attention to multiply associated
    // data (the 'unit'), too.
    // Note that the multiplication by 10 does not overflow, because w.e >= -60
    // and thus one.e >= -60.
    rt::dcheck!(one.e() >= -60);
    rt::dcheck!(fractionals < one.f());
    rt::dcheck!(0xFFFF_FFFF_FFFF_FFFF / 10 >= one.f());
    while requested_digits > 0 && fractionals > w_error {
        fractionals = fractionals.wrapping_mul(10);
        w_error = w_error.wrapping_mul(10);
        // Integer division by one.
        let digit = fractionals.wrapping_shr(one.e().wrapping_neg() as u32) as i32;
        *buffer.index(*length as usize).m() = (b'0' as i32).wrapping_add(digit) as i8;
        *length.m() = (*length).wrapping_add(1);
        requested_digits -= 1;
        fractionals &= one.f().wrapping_sub(1); // Modulo by one.
        *kappa.m() = (*kappa).wrapping_sub(1);
    }
    if requested_digits != 0 {
        return false;
    }
    round_weed_counted(buffer, *length, fractionals, one.f(), w_error, kappa)
}

/// Provides a decimal representation of v.
/// Returns true if it succeeds, otherwise the result cannot be trusted.
/// There will be *length digits inside the buffer (not null-terminated).
/// If the function returns true then
///        v == (double) (buffer * 10^decimal_exponent).
/// The digits in the buffer are the shortest representation possible: no
/// 0.09999999999999999 instead of 0.1. The shorter representation will even be
/// chosen even if the longer one would be closer to v.
/// The last digit will be closest to the actual v. That is, even if several
/// digits might correctly yield 'v' when read again, the closest will be
/// computed.
pub unsafe fn grisu3(v: f64, outptr: Ptr<Ptr<i8>>, decimal_exponent: Ptr<i32>) -> bool {
    let w = Double::new(v).as_normalized_diy_fp();
    // boundary_minus and boundary_plus are the boundaries between v and its
    // closest floating-point neighbors. Any number strictly between
    // boundary_minus and boundary_plus will round to v when convert to a double.
    // Grisu3 will never output representations that lie exactly on a boundary.
    let mut boundary_minus = DiyFp::new();
    let mut boundary_plus = DiyFp::new();
    Double::new(v).normalized_boundaries(boundary_minus.p(), boundary_plus.p());
    rt::dcheck!(boundary_plus.e() == w.e());
    let mut ten_mk = DiyFp::new(); // Cached power of ten: 10^-k
    let mut mk: i32 = 0; // -k
    let ten_mk_minimal_binary_exponent =
        MINIMAL_TARGET_EXPONENT.wrapping_sub(w.e().wrapping_add(DiyFp::SIGNIFICAND_SIZE));
    let ten_mk_maximal_binary_exponent =
        MAXIMAL_TARGET_EXPONENT.wrapping_sub(w.e().wrapping_add(DiyFp::SIGNIFICAND_SIZE));
    PowersOfTenCache::get_cached_power_for_binary_exponent_range(
        ten_mk_minimal_binary_exponent,
        ten_mk_maximal_binary_exponent,
        ten_mk.p(),
        mk.p(),
    );
    rt::dcheck!(
        MINIMAL_TARGET_EXPONENT <= w.e().wrapping_add(ten_mk.e()).wrapping_add(DiyFp::SIGNIFICAND_SIZE)
            && MAXIMAL_TARGET_EXPONENT >= w.e().wrapping_add(ten_mk.e()).wrapping_add(DiyFp::SIGNIFICAND_SIZE)
    );
    // Note that ten_mk is only an approximation of 10^-k. A DiyFp only contains a
    // 64 bit significand and ten_mk is thus only precise up to 64 bits.

    // The DiyFp::times procedure rounds its result, and ten_mk is approximated
    // too. The variable scaled_w (as well as scaled_boundary_minus/plus) are now
    // off by a small amount.
    // In fact: scaled_w - w*10^k < 1ulp (unit in the last place) of scaled_w.
    // In other words: let f = scaled_w.f() and e = scaled_w.e(), then
    //           (f-1) * 2^e < w*10^k < (f+1) * 2^e
    let scaled_w = DiyFp::times(w, ten_mk);
    rt::dcheck!(scaled_w.e() == boundary_plus.e().wrapping_add(ten_mk.e()).wrapping_add(DiyFp::SIGNIFICAND_SIZE));
    // In theory it would be possible to avoid some recomputations by computing
    // the difference between w and boundary_minus/plus (a power of 2) and to
    // compute scaled_boundary_minus/plus by subtracting/adding from
    // scaled_w. However the code becomes much less readable and the speed
    // enhancements are not terriffic.
    let scaled_boundary_minus = DiyFp::times(boundary_minus, ten_mk);
    let scaled_boundary_plus = DiyFp::times(boundary_plus, ten_mk);
    // digit_gen will generate the digits of scaled_w. Therefore we have
    // v == (double) (scaled_w * 10^-mk).
    // Set decimal_exponent == -mk and pass it to digit_gen. If scaled_w is not an
    // integer than it will be updated. For instance if scaled_w == 1.23 then
    // the buffer will be filled with "123" und the decimal_exponent will be
    // decreased by 2.
    let mut kappa: i32 = 0;
    let result = digit_gen(scaled_boundary_minus, scaled_w, scaled_boundary_plus, outptr, kappa.p());
    *decimal_exponent.m() = mk.wrapping_neg().wrapping_add(kappa);
    result
}

/// The "counted" version of grisu3 (see above) only generates requested_digits
/// number of digits. This version does not generate the shortest representation,
/// and with enough requested digits 0.1 will at some point print as 0.9999999...
/// Grisu3 is too imprecise for real halfway cases (1.5 will not work) and
/// therefore the rounding strategy for halfway cases is irrelevant.
pub unsafe fn grisu3_counted(
    v: f64,
    requested_digits: i32,
    buffer: span<i8>,
    length: Ptr<i32>,
    decimal_exponent: Ptr<i32>,
) -> bool {
    let w = Double::new(v).as_normalized_diy_fp();
    let mut ten_mk = DiyFp::new(); // Cached power of ten: 10^-k
    let mut mk: i32 = 0; // -k
    let ten_mk_minimal_binary_exponent =
        MINIMAL_TARGET_EXPONENT.wrapping_sub(w.e().wrapping_add(DiyFp::SIGNIFICAND_SIZE));
    let ten_mk_maximal_binary_exponent =
        MAXIMAL_TARGET_EXPONENT.wrapping_sub(w.e().wrapping_add(DiyFp::SIGNIFICAND_SIZE));
    PowersOfTenCache::get_cached_power_for_binary_exponent_range(
        ten_mk_minimal_binary_exponent,
        ten_mk_maximal_binary_exponent,
        ten_mk.p(),
        mk.p(),
    );
    rt::dcheck!(
        MINIMAL_TARGET_EXPONENT <= w.e().wrapping_add(ten_mk.e()).wrapping_add(DiyFp::SIGNIFICAND_SIZE)
            && MAXIMAL_TARGET_EXPONENT >= w.e().wrapping_add(ten_mk.e()).wrapping_add(DiyFp::SIGNIFICAND_SIZE)
    );
    // Note that ten_mk is only an approximation of 10^-k. A DiyFp only contains a
    // 64 bit significand and ten_mk is thus only precise up to 64 bits.

    // The DiyFp::times procedure rounds its result, and ten_mk is approximated
    // too. The variable scaled_w (as well as scaled_boundary_minus/plus) are now
    // off by a small amount.
    // In fact: scaled_w - w*10^k < 1ulp (unit in the last place) of scaled_w.
    // In other words: let f = scaled_w.f() and e = scaled_w.e(), then
    //           (f-1) * 2^e < w*10^k < (f+1) * 2^e
    let scaled_w = DiyFp::times(w, ten_mk);
    // We now have (double) (scaled_w * 10^-mk).
    // digit_gen will generate the first requested_digits digits of scaled_w and
    // return together with a kappa such that scaled_w ~= buffer * 10^kappa. (It
    // will not always be exactly the same since digit_gen_counted only produces a
    // limited number of digits.)
    let mut kappa: i32 = 0;
    let result = digit_gen_counted(scaled_w, requested_digits, buffer, length, kappa.p());
    *decimal_exponent.m() = mk.wrapping_neg().wrapping_add(kappa);
    result
}

pub unsafe fn fast_dtoa(
    v: f64,
    mode: FastDtoaMode,
    requested_digits: i32,
    buffer: span<i8>,
    length: Ptr<i32>,
    decimal_point: Ptr<i32>,
) -> bool {
    rt::dcheck!(v > 0.0);
    rt::dcheck!(!Double::new(v).is_special());
    let mut outptr = buffer.data();
    let mut decimal_exponent: i32 = 0;
    let result: bool;
    match mode {
        FastDtoaMode::FAST_DTOA_SHORTEST => {
            result = grisu3(v, outptr.p(), decimal_exponent.p());
            *length.m() = rt::ptr_diff(outptr, buffer.data()) as i32;
        }
        FastDtoaMode::FAST_DTOA_PRECISION => {
            let mut local_length: i32 = 0;
            result = grisu3_counted(v, requested_digits, buffer, local_length.p(), decimal_exponent.p());
            *length.m() = local_length;
        }
    }
    if result {
        *decimal_point.m() = (*length).wrapping_add(decimal_exponent);
        *buffer.index(*length as usize).m() = 0;
    }
    result
}

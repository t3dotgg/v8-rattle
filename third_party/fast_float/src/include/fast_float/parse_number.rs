// From third_party/fast_float/src/include/fast_float/parse_number.h

use crate::lib::__system_error::errc::errc_;
use crate::third_party::fast_float::src::include::fast_float::ascii_number::{
    parse_number_string_impl_0_0_i8, parse_number_string_impl_0_0_u16, parse_number_string_impl_1_0_i8,
    parse_number_string_impl_1_0_u16, parse_number_string_javascript_i8, parse_number_string_javascript_u16,
    parsed_number_string_t,
};
use crate::third_party::fast_float::src::include::fast_float::decimal_to_binary::{
    compute_error_binary_format_f64, compute_float_binary_format_f64,
};
use crate::third_party::fast_float::src::include::fast_float::digit_comparison::{digit_comp_f64_i8, digit_comp_f64_u16};
use crate::third_party::fast_float::src::include::fast_float::float_common::{
    basic_javascript_fmt, basic_json_fmt, binary_format_f64, chars_format, chars_format_, cpp20_and_in_constexpr,
    fastfloat_strncasecmp_i8, fastfloat_strncasecmp_u16, from_chars_result_t, is_space_i8, is_space_u16, op_and,
    parse_options_t, str_const_inf_i8, str_const_inf_u16, str_const_nan_i8, str_const_nan_u16, to_float_f64,
};

/// *
/// Special case +inf, -inf, nan, infinity, -infinity.
/// The case comparisons could be made much faster given that we know that the
/// strings a null-free and fixed.
#[inline]
pub unsafe fn parse_infnan_f64_u16(
    mut first: *const u16,
    last: *const u16,
    value: *mut f64,
    fmt: chars_format,
) -> from_chars_result_t<u16> {
    let mut answer = from_chars_result_t::<u16> { ptr: std::ptr::null::<u16>(), ec: 0 };
    answer.ptr = first;
    answer.ec = 0; // be optimistic
    // assume first < last, so dereference without checks;
    let minusSign = *first == b'-' as u16;
    // C++17 20.19.3.(7.1) explicitly forbids '+' sign here
    if *first == b'-' as u16 || (op_and(fmt, chars_format_::allow_leading_plus) != 0 && *first == b'+' as u16) {
        first = first.add(1);
    }
    if rt::ptr_diff(last, first) >= 3 {
        if fastfloat_strncasecmp_u16(first, str_const_nan_u16(), 3) {
            first = first.add(3);
            answer.ptr = first;
            *value = if minusSign { -f64::NAN } else { f64::NAN };
            // Check for possible nan(n-char-seq-opt), C++17 20.19.3.7,
            // C11 7.20.1.3.3. At least MSVC produces nan(ind) and nan(snan).
            if first != last && *first == b'(' as u16 {
                let mut ptr = first.add(1);
                while ptr != last {
                    if *ptr == b')' as u16 {
                        answer.ptr = ptr.add(1); // valid nan(n-char-seq-opt)
                        break;
                    } else if !((b'a' as u16 <= *ptr && *ptr <= b'z' as u16)
                        || (b'A' as u16 <= *ptr && *ptr <= b'Z' as u16)
                        || (b'0' as u16 <= *ptr && *ptr <= b'9' as u16)
                        || *ptr == b'_' as u16)
                    {
                        // forbidden char, not nan(n-char-seq-opt)
                        break;
                    }
                    ptr = ptr.add(1);
                }
            }
            return answer;
        }
        if fastfloat_strncasecmp_u16(first, str_const_inf_u16(), 3) {
            if rt::ptr_diff(last, first) >= 8 && fastfloat_strncasecmp_u16(first.add(3), str_const_inf_u16().add(3), 5)
            {
                answer.ptr = first.add(8);
            } else {
                answer.ptr = first.add(3);
            }
            *value = if minusSign { -f64::INFINITY } else { f64::INFINITY };
            return answer;
        }
    }
    answer.ec = errc_::invalid_argument;
    answer
}

#[inline]
pub unsafe fn parse_infnan_f64_i8(
    mut first: *const i8,
    last: *const i8,
    value: *mut f64,
    fmt: chars_format,
) -> from_chars_result_t<i8> {
    let mut answer = from_chars_result_t::<i8> { ptr: std::ptr::null::<i8>(), ec: 0 };
    answer.ptr = first;
    answer.ec = 0; // be optimistic
    // assume first < last, so dereference without checks;
    let minusSign = *first as u8 == b'-';
    // C++17 20.19.3.(7.1) explicitly forbids '+' sign here
    if *first as u8 == b'-' || (op_and(fmt, chars_format_::allow_leading_plus) != 0 && *first as u8 == b'+') {
        first = first.add(1);
    }
    if rt::ptr_diff(last, first) >= 3 {
        if fastfloat_strncasecmp_i8(first, str_const_nan_i8(), 3) {
            first = first.add(3);
            answer.ptr = first;
            *value = if minusSign { -f64::NAN } else { f64::NAN };
            // Check for possible nan(n-char-seq-opt), C++17 20.19.3.7,
            // C11 7.20.1.3.3. At least MSVC produces nan(ind) and nan(snan).
            if first != last && *first as u8 == b'(' {
                let mut ptr = first.add(1);
                while ptr != last {
                    if *ptr as u8 == b')' {
                        answer.ptr = ptr.add(1); // valid nan(n-char-seq-opt)
                        break;
                    } else if !((b'a' as i8 <= *ptr && *ptr <= b'z' as i8)
                        || (b'A' as i8 <= *ptr && *ptr <= b'Z' as i8)
                        || (b'0' as i8 <= *ptr && *ptr <= b'9' as i8)
                        || *ptr as u8 == b'_')
                    {
                        // forbidden char, not nan(n-char-seq-opt)
                        break;
                    }
                    ptr = ptr.add(1);
                }
            }
            return answer;
        }
        if fastfloat_strncasecmp_i8(first, str_const_inf_i8(), 3) {
            if rt::ptr_diff(last, first) >= 8 && fastfloat_strncasecmp_i8(first.add(3), str_const_inf_i8().add(3), 5) {
                answer.ptr = first.add(8);
            } else {
                answer.ptr = first.add(3);
            }
            *value = if minusSign { -f64::INFINITY } else { f64::INFINITY };
            return answer;
        }
    }
    answer.ec = errc_::invalid_argument;
    answer
}

/// *
/// Returns true if the floating-pointing rounding mode is to 'nearest'.
/// It is the default on most system. This function is meant to be inexpensive.
/// Credit : @mwalcott3
#[inline(always)]
pub unsafe fn rounds_to_nearest() -> bool {
    // See
    // A fast function to check your floating-point rounding mode
    // https://lemire.me/blog/2022/11/16/a-fast-function-to-check-your-floating-point-rounding-mode/
    //
    // This function is meant to be equivalent to :
    // prior: #include <cfenv>
    //  return fegetround() == FE_TONEAREST;
    // However, it is expected to be much faster than the fegetround()
    // function call.
    //
    // The volatile keyword prevents the compiler from computing the function
    // at compile-time.
    // There might be other ways to prevent compile-time optimizations (e.g.,
    // asm). The value does not need to be std::numeric_limits<float>::min(), any
    // small value so that 1 + x should round to 1 would do (after accounting for
    // excess precision, as in 387 instructions).
    let fmini: f32 = rt::load_volatile(rounds_to_nearest_fmin.p()); // we copy it so that it gets loaded at most once.
    //
    // Explanation:
    // Only when fegetround() == FE_TONEAREST do we have that
    // fmin + 1.0f == 1.0f - fmin.
    //
    // FE_UPWARD:
    //  fmin + 1.0f > 1
    //  1.0f - fmin == 1
    //
    // FE_DOWNWARD or  FE_TOWARDZERO:
    //  fmin + 1.0f == 1
    //  1.0f - fmin < 1
    //
    // Note: This may fail to be accurate if fast-math has been
    // enabled, as rounding conventions may not apply.

    //  todo: is there a VS warning?
    //  see
    //  https://stackoverflow.com/questions/46079446/is-there-a-warning-for-floating-point-equality-checking-in-visual-studio-2013

    fmini + 1.0 == 1.0 - fmini
}

/// See
/// A fast function to check your floating-point rounding mode
/// https://lemire.me/blog/2022/11/16/a-fast-function-to-check-your-floating-point-rounding-mode/
///
/// This function is meant to be equivalent to :
/// prior: #include <cfenv>
///  return fegetround() == FE_TONEAREST;
/// However, it is expected to be much faster than the fegetround()
/// function call.
///
/// The volatile keyword prevents the compiler from computing the function
/// at compile-time.
/// There might be other ways to prevent compile-time optimizations (e.g.,
/// asm). The value does not need to be std::numeric_limits<float>::min(), any
/// small value so that 1 + x should round to 1 would do (after accounting for
/// excess precision, as in 387 instructions).
pub static rounds_to_nearest_fmin: rt::Global<f32> = rt::Global::new(f32::MIN_POSITIVE);

#[inline(always)]
pub unsafe fn clinger_fast_path_impl_f64(mantissa: usize, exponent: isize, is_negative: bool, value: *mut f64) -> bool {
    // The implementation of the Clinger's fast path is convoluted because
    // we want round-to-nearest in all cases, irrespective of the rounding mode
    // selected on the thread.
    // We proceed optimistically, assuming that detail::rounds_to_nearest()
    // returns true.
    if binary_format_f64::min_exponent_fast_path() as isize <= exponent
        && exponent <= binary_format_f64::max_exponent_fast_path() as isize
        && mantissa <= binary_format_f64::max_mantissa_fast_path()
    {
        // The mantissa bound above is a necessary condition for BOTH branches
        // below: the rounding-mode-dependent branch checks the tighter
        // max_mantissa_fast_path(exponent) <= max_mantissa_fast_path(). Testing
        // it before detail::rounds_to_nearest() spares long-mantissa inputs
        // (which can never take the fast path) the volatile-float probe.
        //
        // Unfortunately, the conventional Clinger's fast path is only possible
        // when the system rounds to the nearest float.
        //
        // We expect the next branch to almost always be selected.
        // We could check it first (before the previous branch), but
        // there might be performance advantages at having the check
        // be last.
        if !cpp20_and_in_constexpr() && rounds_to_nearest() {
            // We have that fegetround() == FE_TONEAREST.
            // Next is Clinger's fast path.
            *value = mantissa as f64;
            if exponent < 0 {
                *value = *value / binary_format_f64::exact_power_of_ten(exponent.wrapping_neg());
            } else {
                *value = *value * binary_format_f64::exact_power_of_ten(exponent);
                // Only std::float16_t can overflow here (e.g., "656e2"); let the
                // slow path report result_out_of_range.
                if binary_format_f64::fast_path_can_overflow() && *value > f64::MAX {
                    return false;
                }
            }
            if is_negative {
                *value = -*value;
            }
            return true;
        } else {
            // We do not have that fegetround() == FE_TONEAREST.
            // Next is a modified Clinger's fast path, inspired by Jakub Jelínek's
            // proposal
            if exponent >= 0 && mantissa <= binary_format_f64::max_mantissa_fast_path_isize(exponent) {
                // Clang may map 0 to -0.0 when fegetround() == FE_DOWNWARD
                if mantissa == 0 {
                    *value = if is_negative { -0.0 } else { 0.0 };
                    return true;
                }
                *value = mantissa as f64 * binary_format_f64::exact_power_of_ten(exponent);
                if is_negative {
                    *value = -*value;
                }
                return true;
            }
        }
    }
    false
}

/// *
/// This function overload takes parsed_number_string_t structure that is created
/// and populated either by from_chars_advanced function taking chars range and
/// parsing options or other parsing custom function implemented by user.
#[inline(always)]
pub unsafe fn from_chars_advanced_f64_u16(
    pns: *mut parsed_number_string_t<u16>,
    value: *mut f64,
) -> from_chars_result_t<u16> {
    let mut answer = rt::room!(from_chars_result_t<u16>);
    answer.ec = 0; // be optimistic
    answer.ptr = (*pns).lastmatch;
    if !(*pns).too_many_digits && clinger_fast_path_impl_f64((*pns).mantissa, (*pns).exponent, (*pns).negative, value) {
        return answer;
    }
    let mut am = compute_float_binary_format_f64((*pns).exponent, (*pns).mantissa);
    if (*pns).too_many_digits && am.power2 >= 0 {
        if am.op_ne(compute_float_binary_format_f64((*pns).exponent, (*pns).mantissa.wrapping_add(1))) {
            am = compute_error_binary_format_f64((*pns).exponent, (*pns).mantissa);
        }
    }
    // If we called compute_float<binary_format<T>>(pns.exponent, pns.mantissa)
    // and we have an invalid power (am.power2 < 0), then we need to go the long
    // way around again. This is very uncommon.
    if am.power2 < 0 {
        am = digit_comp_f64_u16(pns, am);
    }
    to_float_f64((*pns).negative, am, value);
    // Test for over/underflow.
    if ((*pns).mantissa != 0 && am.mantissa == 0 && am.power2 == 0) || am.power2 == binary_format_f64::infinite_power()
    {
        answer.ec = errc_::result_out_of_range;
    }
    answer
}

#[inline(always)]
pub unsafe fn from_chars_advanced_f64_i8(
    pns: *mut parsed_number_string_t<i8>,
    value: *mut f64,
) -> from_chars_result_t<i8> {
    let mut answer = rt::room!(from_chars_result_t<i8>);
    answer.ec = 0; // be optimistic
    answer.ptr = (*pns).lastmatch;
    if !(*pns).too_many_digits && clinger_fast_path_impl_f64((*pns).mantissa, (*pns).exponent, (*pns).negative, value) {
        return answer;
    }
    let mut am = compute_float_binary_format_f64((*pns).exponent, (*pns).mantissa);
    if (*pns).too_many_digits && am.power2 >= 0 {
        if am.op_ne(compute_float_binary_format_f64((*pns).exponent, (*pns).mantissa.wrapping_add(1))) {
            am = compute_error_binary_format_f64((*pns).exponent, (*pns).mantissa);
        }
    }
    // If we called compute_float<binary_format<T>>(pns.exponent, pns.mantissa)
    // and we have an invalid power (am.power2 < 0), then we need to go the long
    // way around again. This is very uncommon.
    if am.power2 < 0 {
        am = digit_comp_f64_i8(pns, am);
    }
    to_float_f64((*pns).negative, am, value);
    // Test for over/underflow.
    if ((*pns).mantissa != 0 && am.mantissa == 0 && am.power2 == 0) || am.power2 == binary_format_f64::infinite_power()
    {
        answer.ec = errc_::result_out_of_range;
    }
    answer
}

/// Slow path: re-parse materializing the integer/fraction spans the hot no-span
/// parse skipped, then run the full algorithm. The two callers reach it only
/// through a fastfloat_unlikely branch, so the optimizer keeps this re-parse off
/// the hot path on its own (no function-level noinline needed).
/// from_chars_advanced already handles both the too_many_digits disambiguation
/// and the am.power2<0 digit_comp recompute, so both slow branches collapse to
/// one helper call.
#[inline]
pub unsafe fn parse_number_slow_path_f64_u16(
    first: *const u16,
    last: *const u16,
    value: *mut f64,
    options: parse_options_t<u16>,
    bjf: bool,
) -> from_chars_result_t<u16> {
    let mut pns: parsed_number_string_t<u16> = if bjf {
        parse_number_string_impl_1_0_u16(first, last, options, true)
    } else {
        parse_number_string_impl_0_0_u16(first, last, options, true)
    };
    from_chars_advanced_f64_u16(&raw mut pns, value)
}

#[inline]
pub unsafe fn parse_number_slow_path_f64_i8(
    first: *const i8,
    last: *const i8,
    value: *mut f64,
    options: parse_options_t<i8>,
    bjf: bool,
) -> from_chars_result_t<i8> {
    let mut pns: parsed_number_string_t<i8> = if bjf {
        parse_number_string_impl_1_0_i8(first, last, options, true)
    } else {
        parse_number_string_impl_0_0_i8(first, last, options, true)
    };
    from_chars_advanced_f64_i8(&raw mut pns, value)
}

/// Cold: the whole chars_format::javascript conversion. Kept out of line and out
/// of from_chars_float_advanced so the common frame holds neither the javascript
/// parser body nor a call that would force the parsed number string onto the
/// stack. Mirrors the main path, only with the javascript parser.
#[inline(never)]
pub unsafe fn from_chars_float_javascript_f64_u16(
    mut first: *const u16,
    last: *const u16,
    value: *mut f64,
    options: parse_options_t<u16>,
) -> from_chars_result_t<u16> {
    let fmt = options.format;
    if op_and(fmt, chars_format_::skip_white_space) != 0 {
        while first != last && is_space_u16(*first) {
            first = first.add(1);
        }
    }
    let mut answer = rt::room!(from_chars_result_t<u16>);
    answer.ec = errc_::invalid_argument;
    answer.ptr = first;
    if first == last {
        return answer;
    }
    let mut pns = parse_number_string_javascript_u16(first, last, options, true);
    if !pns.valid {
        if op_and(fmt, chars_format_::no_infnan) != 0 {
            return answer;
        }
        return parse_infnan_f64_u16(first, last, value, fmt);
    }
    from_chars_advanced_f64_u16(&raw mut pns, value)
}

#[inline(never)]
pub unsafe fn from_chars_float_javascript_f64_i8(
    mut first: *const i8,
    last: *const i8,
    value: *mut f64,
    options: parse_options_t<i8>,
) -> from_chars_result_t<i8> {
    let fmt = options.format;
    if op_and(fmt, chars_format_::skip_white_space) != 0 {
        while first != last && is_space_i8(*first) {
            first = first.add(1);
        }
    }
    let mut answer = rt::room!(from_chars_result_t<i8>);
    answer.ec = errc_::invalid_argument;
    answer.ptr = first;
    if first == last {
        return answer;
    }
    let mut pns = parse_number_string_javascript_i8(first, last, options, true);
    if !pns.valid {
        if op_and(fmt, chars_format_::no_infnan) != 0 {
            return answer;
        }
        return parse_infnan_f64_i8(first, last, value, fmt);
    }
    from_chars_advanced_f64_i8(&raw mut pns, value)
}

#[inline(always)]
pub unsafe fn from_chars_float_advanced_f64_u16(
    mut first: *const u16,
    last: *const u16,
    value: *mut f64,
    options: parse_options_t<u16>,
) -> from_chars_result_t<u16> {
    let fmt = options.format;
    // Leave for the javascript conversion before anything else is live, so this
    // compiles to a tail call and the common path keeps its registers. The cold
    // function repeats the leading-whitespace and empty-input handling below.
    // See the comment on -Wc++20-extensions further down in this function.

    if op_and(fmt, basic_javascript_fmt) != 0 {
        return from_chars_float_javascript_f64_u16(first, last, value, options);
    }
    let mut answer = rt::room!(from_chars_result_t<u16>);
    if op_and(fmt, chars_format_::skip_white_space) != 0 {
        while first != last && is_space_u16(*first) {
            first = first.add(1);
        }
    }
    if first == last {
        answer.ec = errc_::invalid_argument;
        answer.ptr = first;
        return answer;
    }
    let bjf = op_and(fmt, basic_json_fmt) != 0;
    // Fast path: parse WITHOUT materializing the integer/fraction spans (read
    // only by the rare slow paths). Skipping their stores keeps the fat
    // parsed_number_string_t off the hot path. store_spans is a runtime argument,
    // so this reuses the single parse_number_string_impl instantiation.
    let pns: parsed_number_string_t<u16> = if bjf {
        parse_number_string_impl_1_0_u16(first, last, options, false)
    } else {
        parse_number_string_impl_0_0_u16(first, last, options, false)
    };
    if !pns.valid {
        if op_and(fmt, chars_format_::no_infnan) != 0 {
            answer.ec = errc_::invalid_argument;
            answer.ptr = first;
            return answer;
        } else {
            return parse_infnan_f64_u16(first, last, value, fmt);
        }
    }
    // Slow path A (rare): > 19 significant digits. The no-span parse left the
    // mantissa un-truncated and skipped the span-based recompute; the cold helper
    // re-parses with spans and runs the full algorithm.
    //
    // We have to disable -Wc++20-extensions for the [[unlikely]] attribute
    // See comment for @jwakely at
    // https://github.com/fastfloat/fast_float/pull/387#discussion_r3366943539
    // This is unfortunate.

    if pns.too_many_digits {
        return parse_number_slow_path_f64_u16(first, last, value, options, bjf);
    }
    answer.ec = 0; // be optimistic
    answer.ptr = pns.lastmatch;
    if clinger_fast_path_impl_f64(pns.mantissa, pns.exponent, pns.negative, value) {
        return answer;
    }
    let am = compute_float_binary_format_f64(pns.exponent, pns.mantissa);
    // Slow path B (rare): Eisel-Lemire could not resolve; digit_comp needs the
    // integer/fraction spans. Route to the cold helper (clinger there is a
    // dead-effect since it already failed here; the cold re-parse + digit_comp
    // via from_chars_advanced reproduces this branch).
    if am.power2 < 0 {
        return parse_number_slow_path_f64_u16(first, last, value, options, bjf);
    }
    to_float_f64(pns.negative, am, value);
    // Test for over/underflow. Marked unlikely so that clang keeps it as a
    // branch instead of folding it into a chain of conditional moves that
    // every conversion pays for.
    if (pns.mantissa != 0 && am.mantissa == 0 && am.power2 == 0) || am.power2 == binary_format_f64::infinite_power() {
        answer.ec = errc_::result_out_of_range;
    }
    answer
}

#[inline(always)]
pub unsafe fn from_chars_float_advanced_f64_i8(
    mut first: *const i8,
    last: *const i8,
    value: *mut f64,
    options: parse_options_t<i8>,
) -> from_chars_result_t<i8> {
    let fmt = options.format;
    // Leave for the javascript conversion before anything else is live, so this
    // compiles to a tail call and the common path keeps its registers. The cold
    // function repeats the leading-whitespace and empty-input handling below.
    // See the comment on -Wc++20-extensions further down in this function.

    if op_and(fmt, basic_javascript_fmt) != 0 {
        return from_chars_float_javascript_f64_i8(first, last, value, options);
    }
    let mut answer = rt::room!(from_chars_result_t<i8>);
    if op_and(fmt, chars_format_::skip_white_space) != 0 {
        while first != last && is_space_i8(*first) {
            first = first.add(1);
        }
    }
    if first == last {
        answer.ec = errc_::invalid_argument;
        answer.ptr = first;
        return answer;
    }
    let bjf = op_and(fmt, basic_json_fmt) != 0;
    // Fast path: parse WITHOUT materializing the integer/fraction spans (read
    // only by the rare slow paths). Skipping their stores keeps the fat
    // parsed_number_string_t off the hot path. store_spans is a runtime argument,
    // so this reuses the single parse_number_string_impl instantiation.
    let pns: parsed_number_string_t<i8> = if bjf {
        parse_number_string_impl_1_0_i8(first, last, options, false)
    } else {
        parse_number_string_impl_0_0_i8(first, last, options, false)
    };
    if !pns.valid {
        if op_and(fmt, chars_format_::no_infnan) != 0 {
            answer.ec = errc_::invalid_argument;
            answer.ptr = first;
            return answer;
        } else {
            return parse_infnan_f64_i8(first, last, value, fmt);
        }
    }
    // Slow path A (rare): > 19 significant digits. The no-span parse left the
    // mantissa un-truncated and skipped the span-based recompute; the cold helper
    // re-parses with spans and runs the full algorithm.
    //
    // We have to disable -Wc++20-extensions for the [[unlikely]] attribute
    // See comment for @jwakely at
    // https://github.com/fastfloat/fast_float/pull/387#discussion_r3366943539
    // This is unfortunate.

    if pns.too_many_digits {
        return parse_number_slow_path_f64_i8(first, last, value, options, bjf);
    }
    answer.ec = 0; // be optimistic
    answer.ptr = pns.lastmatch;
    if clinger_fast_path_impl_f64(pns.mantissa, pns.exponent, pns.negative, value) {
        return answer;
    }
    let am = compute_float_binary_format_f64(pns.exponent, pns.mantissa);
    // Slow path B (rare): Eisel-Lemire could not resolve; digit_comp needs the
    // integer/fraction spans. Route to the cold helper (clinger there is a
    // dead-effect since it already failed here; the cold re-parse + digit_comp
    // via from_chars_advanced reproduces this branch).
    if am.power2 < 0 {
        return parse_number_slow_path_f64_i8(first, last, value, options, bjf);
    }
    to_float_f64(pns.negative, am, value);
    // Test for over/underflow. Marked unlikely so that clang keeps it as a
    // branch instead of folding it into a chain of conditional moves that
    // every conversion pays for.
    if (pns.mantissa != 0 && am.mantissa == 0 && am.power2 == 0) || am.power2 == binary_format_f64::infinite_power() {
        answer.ec = errc_::result_out_of_range;
    }
    answer
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct from_chars_advanced_caller_1 {
    pub _empty: u8,
}

impl from_chars_advanced_caller_1 {
    #[inline(always)]
    pub unsafe fn call_f64_u16(
        first: *const u16,
        last: *const u16,
        value: *mut f64,
        options: parse_options_t<u16>,
    ) -> from_chars_result_t<u16> {
        from_chars_float_advanced_f64_u16(first, last, value, options)
    }

    #[inline(always)]
    pub unsafe fn call_f64_i8(
        first: *const i8,
        last: *const i8,
        value: *mut f64,
        options: parse_options_t<i8>,
    ) -> from_chars_result_t<i8> {
        from_chars_float_advanced_f64_i8(first, last, value, options)
    }
}

/// *
/// Like from_chars, but accepts an `options` argument to govern number parsing.
/// Both for floating-point types and integer types.
#[inline(always)]
pub unsafe fn from_chars_advanced_f64_u16_u16_ptr(
    first: *const u16,
    last: *const u16,
    value: *mut f64,
    options: parse_options_t<u16>,
) -> from_chars_result_t<u16> {
    from_chars_advanced_caller_1::call_f64_u16(first, last, value, options)
}

#[inline(always)]
pub unsafe fn from_chars_advanced_f64_i8_i8_ptr(
    first: *const i8,
    last: *const i8,
    value: *mut f64,
    options: parse_options_t<i8>,
) -> from_chars_result_t<i8> {
    from_chars_advanced_caller_1::call_f64_i8(first, last, value, options)
}

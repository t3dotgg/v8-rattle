// From third_party/fast_float/src/include/fast_float/ascii_number.h

use crate::lib::iterator::distance;
use crate::third_party::fast_float::src::include::fast_float::float_common::{
    BASIC_FORTRAN_FMT, BASIC_JAVASCRIPT_SLOPPY_FMT, bitand, chars_format_, cpp20_and_in_constexpr, parse_options_t,
    span,
};

#[inline(always)]
pub unsafe fn has_simd_opt<const N: bool>() -> bool { N }

/// Next function can be micro-optimized, but compilers are entirely
/// able to optimize it well.
#[inline(always)]
pub unsafe fn is_integer_u16(c: u16) -> bool {
    // UC can be signed (wchar_t is a signed int on Linux and macOS), and the
    // subtraction is then promoted to int and overflows for code units near the
    // bottom of the range. Subtracting in the unsigned type wraps instead, which
    // selects the same code units, as ch_to_digit already does.
    c.wrapping_sub(b'0' as u16) <= 9
}

#[inline(always)]
pub unsafe fn is_integer_i8(c: i8) -> bool {
    // UC can be signed (wchar_t is a signed int on Linux and macOS), and the
    // subtraction is then promoted to int and overflows for code units near the
    // bottom of the range. Subtracting in the unsigned type wraps instead, which
    // selects the same code units, as ch_to_digit already does.
    (c as u8).wrapping_sub(b'0') <= 9
}

/// Read 8 UC into a u64. Truncates UC if not char.
#[inline(always)]
pub unsafe fn read8_to_u64_u16(mut chars: *const u16) -> usize {
    let mut val: usize = 0;
    for i in 0..8i32 {
        val |= (*chars as u8 as usize) << (i * 8);
        chars = chars.add(1);
    }
    val
}

#[inline(always)]
pub unsafe fn read8_to_u64_i8(mut chars: *const i8) -> usize {
    if cpp20_and_in_constexpr() {
        let mut val: usize = 0;
        for i in 0..8i32 {
            val |= (*chars as u8 as usize) << (i * 8);
            chars = chars.add(1);
        }
        return val;
    }
    let mut val: usize = (chars as *const usize).read_unaligned();
    val
}

/// Read 4 UC into a u32. Truncates UC if not char.
#[inline(always)]
pub unsafe fn read4_to_u32(mut chars: *const i8) -> u32 {
    if cpp20_and_in_constexpr() {
        let mut val: u32 = 0;
        for i in 0..4i32 {
            val |= (*chars as u8 as u32) << (i * 8);
            chars = chars.add(1);
        }
        return val;
    }
    let mut val: u32 = (chars as *const u32).read_unaligned();
    val
}

#[inline(always)]
pub unsafe fn simd_read8_to_u64(data: rt::x86::__m128i) -> usize {
    let packed: rt::x86::__m128i = rt::x86::_mm_packus_epi16(data, data);
    rt::x86::_mm_cvtsi128_si64(packed) as usize
}

#[inline(always)]
pub unsafe fn simd_read8_to_u64_u16(chars: *const u16) -> usize {
    simd_read8_to_u64(rt::x86::_mm_loadu_si128(chars as *const rt::x86::__m128i))
}

pub unsafe fn simd_read8_to_u64_str(p1: *const i8) -> usize { 0 }

/// credit  @aqrit
#[inline(always)]
pub unsafe fn parse_eight_digits_unrolled(mut val: usize) -> u32 {
    let mask: usize = 0x000000FF000000FF;
    let mul1: usize = 0x000F424000000064; // 100 + (1000000ULL << 32)
    let mul2: usize = 0x0000271000000001; // 1 + (10000ULL << 32)
    val = val.wrapping_sub(0x3030303030303030);
    val = val.wrapping_mul(10).wrapping_add(val >> 8); // val = (val * 2561) >> 8;
    val = (val & mask).wrapping_mul(mul1).wrapping_add(((val >> 16) & mask).wrapping_mul(mul2)) >> 32;
    val as u32
}

pub trait ParseEightDigitsUnrolled: Sized {
    unsafe fn parse_eight_digits_unrolled(chars: Self) -> u32;
}

/// Call this if chars are definitely 8 digits.
#[inline(always)]
pub unsafe fn parse_eight_digits_unrolled_chars_u16(chars: *const u16) -> u32 {
    if cpp20_and_in_constexpr() || !has_simd_opt::<true>() {
        // truncation okay
        return parse_eight_digits_unrolled(read8_to_u64_u16(chars));
    }
    parse_eight_digits_unrolled(simd_read8_to_u64_u16(chars))
}

#[inline(always)]
pub unsafe fn parse_eight_digits_unrolled_chars_i8(chars: *const i8) -> u32 {
    if cpp20_and_in_constexpr() || !has_simd_opt::<false>() {
        // truncation okay
        return parse_eight_digits_unrolled(read8_to_u64_i8(chars));
    }
    parse_eight_digits_unrolled(simd_read8_to_u64_str(chars))
}

impl ParseEightDigitsUnrolled for *const u16 {
    #[inline(always)]
    unsafe fn parse_eight_digits_unrolled(chars: Self) -> u32 { parse_eight_digits_unrolled_chars_u16(chars) }
}

impl ParseEightDigitsUnrolled for *const i8 {
    #[inline(always)]
    unsafe fn parse_eight_digits_unrolled(chars: Self) -> u32 { parse_eight_digits_unrolled_chars_i8(chars) }
}

/// credit @aqrit
#[inline(always)]
pub unsafe fn is_made_of_eight_digits_fast(val: usize) -> bool {
    ((val.wrapping_add(0x4646464646464646) | val.wrapping_sub(0x3030303030303030)) & 0x8080808080808080) == 0
}

#[inline(always)]
pub unsafe fn is_made_of_four_digits_fast(val: u32) -> bool {
    ((val.wrapping_add(0x46464646) | val.wrapping_sub(0x30303030)) & 0x80808080) == 0
}

#[inline(always)]
pub unsafe fn parse_four_digits_unrolled(mut val: u32) -> u32 {
    val = val.wrapping_sub(0x30303030);
    val = val.wrapping_mul(10).wrapping_add(val >> 8);
    ((val & 0x00FF00FF).wrapping_mul(0x00640001) >> 16) & 0xFFFF
}

/// Call this if chars might not be 8 digits.
/// Using this style (instead of is_made_of_eight_digits_fast() then
/// parse_eight_digits_unrolled()) ensures we don't load SIMD registers twice.
#[inline(always)]
pub unsafe fn simd_parse_if_eight_digits_unrolled(chars: *const u16, i: *mut usize) -> bool {
    if cpp20_and_in_constexpr() {
        return false;
    }
    let data: rt::x86::__m128i = rt::x86::_mm_loadu_si128(chars as *const rt::x86::__m128i);
    // (x - '0') <= 9
    // http://0x80.pl/articles/simd-parsing-int-sequences.html
    let t0: rt::x86::__m128i = rt::x86::_mm_add_epi16(data, rt::x86::_mm_set1_epi16(32720i16));
    let t1: rt::x86::__m128i = rt::x86::_mm_cmpgt_epi16(t0, rt::x86::_mm_set1_epi16(-32759i16));
    if rt::x86::_mm_movemask_epi8(t1) == 0 {
        *i = (*i).wrapping_mul(100000000).wrapping_add(parse_eight_digits_unrolled(simd_read8_to_u64(data)) as usize);
        true
    } else {
        false
    }
}

#[inline(always)]
pub unsafe fn loop_parse_if_eight_digits(p: *mut *const u16, pend: *const u16, i: *mut usize) {
    if !has_simd_opt::<true>() {
        return;
    }
    while distance::<*const u16>(*p, pend) >= 8 && simd_parse_if_eight_digits_unrolled(*p, i) {
        // in rare cases, this will overflow, but that's ok
        *p = (*p).add(8);
    }
}

#[inline(always)]
pub unsafe fn loop_parse_if_eight_digits_str(p: *mut *const i8, pend: *const i8, i: *mut usize) {
    // optimizes better than parse_if_eight_digits_unrolled() for UC = char.
    while distance::<*const i8>(*p, pend) >= 8 && is_made_of_eight_digits_fast(read8_to_u64_i8(*p)) {
        *i = (*i).wrapping_mul(100000000).wrapping_add(parse_eight_digits_unrolled(read8_to_u64_i8(*p)) as usize); // in rare cases, this will overflow, but that's ok
        *p = (*p).add(8);
    }
    // Consume a remaining 4-7 digit run in a single SWAR step instead of
    // byte-by-byte (reuses the existing 4-digit helpers). The parsed result is
    // identical either way. Historically gated to clang because gcc regressed on
    // short remainders, but that verdict predates the span-elision restructure;
    // with the leaner hot path the 4-digit step now wins on gcc as well.
    if rt::ptr_diff(pend, *p) >= 4 {
        let val4 = read4_to_u32(*p);
        if is_made_of_four_digits_fast(val4) {
            *i = (*i).wrapping_mul(10000).wrapping_add(parse_four_digits_unrolled(val4) as usize); // may overflow, that's ok
            *p = (*p).add(4);
        }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum parse_error {
    no_error,
    /// [JSON-only] The minus sign must be followed by an integer.
    missing_integer_after_sign,
    /// A sign must be followed by an integer or dot.
    missing_integer_or_dot_after_sign,
    /// [JSON/JavaScript-only] The integer part must not have leading zeros.
    leading_zeros_in_integer_part,
    /// [JSON-only] The integer part must have at least one digit.
    no_digits_in_integer_part,
    /// [JSON-only] If there is a decimal point, there must be digits in the
    /// fractional part.
    no_digits_in_fractional_part,
    /// The mantissa must have at least one digit.
    no_digits_in_mantissa,
    /// Scientific notation requires an exponential part.
    missing_exponential_part,
    /// [JavaScript-only, sloppy mode] The integer part is a legacy octal literal
    /// (a leading zero followed by octal digits only), which is not a decimal
    /// number. Parse it in base 8 instead.
    legacy_octal_integer_part,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct parsed_number_string_t<UC> {
    pub exponent: isize,
    pub mantissa: usize,
    pub lastmatch: *const UC,
    /// The field order matters: placing 'error' next to the booleans avoids
    /// padding, keeping the struct at 64 bytes on 64-bit systems instead of 72.
    /// See https://github.com/fastfloat/fast_float/issues/418
    pub error: parse_error,
    pub negative: bool,
    pub valid: bool,
    pub too_many_digits: bool,
    /// contains the range of the significant digits
    /// non-nullable
    pub integer: span<UC>,
    /// nullable
    pub fraction: span<UC>,
}

impl<UC: Copy> parsed_number_string_t<UC> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            exponent: 0,
            mantissa: 0,
            lastmatch: std::ptr::null::<UC>(),
            error: parse_error::no_error,
            negative: false,
            valid: false,
            too_many_digits: false,
            integer: span::<UC>::new(),
            fraction: span::<UC>::new(),
        }
    }
}

#[inline(always)]
pub unsafe fn report_parse_error<UC: Copy>(p: *const UC, error: parse_error) -> parsed_number_string_t<UC> {
    let mut answer = parsed_number_string_t::<UC>::new();
    answer.valid = false;
    answer.lastmatch = p;
    answer.error = error;
    answer
}

pub trait ParseNumberStringImpl<UC>: Sized {
    unsafe fn parse_number_string_impl(
        p: Self,
        pend: Self,
        options: parse_options_t<UC>,
        store_spans: bool,
    ) -> parsed_number_string_t<UC>;
}

/// Assuming that you use no more than 19 digits, this will
/// parse an ASCII string.
///
/// store_spans is a *runtime* flag (not a template parameter, deliberately: a
/// template would create a second instantiation of this whole function and the
/// extra icache pressure wipes out the gain). When false, the integer/fraction
/// spans (read only by the rare digit_comp slow path) are not materialized,
/// which keeps the fat parsed_number_string_t off the hot path. The caller
/// re-parses with store_spans=true if the slow path is actually reached.
#[inline(always)]
pub unsafe fn parse_number_string_impl_no_basic_json_fmt_no_basic_javascript_fmt_u16(
    mut p: *const u16,
    pend: *const u16,
    options: parse_options_t<u16>,
    store_spans: bool,
) -> parsed_number_string_t<u16> {
    let fmt = options.format;
    let decimal_point = options.decimal_point;
    let mut answer = parsed_number_string_t::<u16>::new();
    answer.valid = false;
    answer.too_many_digits = false;
    // assume p < pend, so dereference without checks;
    answer.negative = *p == b'-' as u16;
    // C++17 20.19.3.(7.1) explicitly forbids '+' sign here
    if *p == b'-' as u16 || (bitand(fmt, chars_format_::ALLOW_LEADING_PLUS) != 0 && *p == b'+' as u16) {
        p = p.add(1);
        if p == pend {
            return report_parse_error::<u16>(p, parse_error::missing_integer_or_dot_after_sign);
        }
        if !is_integer_u16(*p) && *p != decimal_point {
            // a sign must be followed by an integer or the dot
            return report_parse_error::<u16>(p, parse_error::missing_integer_or_dot_after_sign);
        }
    }
    let start_digits = p;
    let mut i: usize = 0; // an unsigned int avoids signed overflows (which are bad)
    // Straight-line unroll of the integer-part scan: most integer parts are
    // 1-5 digits, so peeling the first iterations eliminates the loop back-edge
    // for the common case. Semantics are identical to the original `while` loop:
    // i = 10*i + digit, advancing p.
    if p != pend && is_integer_u16(*p) {
        i = (*p as i32 - b'0' as i32) as usize;
        p = p.add(1);
        if p != pend && is_integer_u16(*p) {
            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
            p = p.add(1);
            if p != pend && is_integer_u16(*p) {
                i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                p = p.add(1);
                if p != pend && is_integer_u16(*p) {
                    i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                    if p != pend && is_integer_u16(*p) {
                        i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                        while p != pend && is_integer_u16(*p) {
                            // a multiplication by 10 is cheaper than an arbitrary integer
                            // multiplication
                            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize); // might overflow, handled later
                            p = p.add(1);
                        }
                    }
                }
            }
        }
    }
    let end_of_integer_part = p;
    let mut digit_count: isize = rt::ptr_diff(end_of_integer_part, start_digits);
    if store_spans {
        answer.integer = span::<u16>::with_ptr(start_digits, digit_count as usize);
    }
    let mut exponent: isize = 0;
    let has_decimal_point = p != pend && *p == decimal_point;
    if has_decimal_point {
        p = p.add(1);
        let before = p;
        // can occur at most twice without overflowing, but let it occur more, since
        // for integers with many digits, digit parsing is the primary bottleneck.
        loop_parse_if_eight_digits(&raw mut p, pend, &raw mut i);
        while p != pend && is_integer_u16(*p) {
            let digit = (*p as u8).wrapping_sub(b'0');
            p = p.add(1);
            i = i.wrapping_mul(10).wrapping_add(digit as usize); // in rare cases, this will overflow, but that's ok
        }
        exponent = rt::ptr_diff(before, p);
        if store_spans {
            answer.fraction = span::<u16>::with_ptr(before, rt::ptr_diff(p, before) as usize);
        }
        digit_count = digit_count.wrapping_sub(exponent);
    }
    if digit_count == 0 {
        // we must have encountered at least one integer!
        return report_parse_error::<u16>(p, parse_error::no_digits_in_mantissa);
    }
    let mut exp_number: isize = 0; // explicit exponential part
    if (bitand(fmt, chars_format_::SCIENTIFIC) != 0 && p != pend && (b'e' as u16 == *p || b'E' as u16 == *p))
        || (bitand(fmt, BASIC_FORTRAN_FMT) != 0
            && p != pend
            && (b'+' as u16 == *p || b'-' as u16 == *p || b'd' as u16 == *p || b'D' as u16 == *p))
    {
        let location_of_e = p;
        if b'e' as u16 == *p || b'E' as u16 == *p || b'd' as u16 == *p || b'D' as u16 == *p {
            p = p.add(1);
        }
        let mut neg_exp = false;
        if p != pend && b'-' as u16 == *p {
            neg_exp = true;
            p = p.add(1);
        } else if p != pend && b'+' as u16 == *p {
            // '+' on exponent is allowed by C++17 20.19.3.(7.1)
            p = p.add(1);
        }
        if p == pend || !is_integer_u16(*p) {
            if bitand(fmt, chars_format_::FIXED) == 0 {
                // The exponential part is invalid for scientific notation, so it must
                // be a trailing token for fixed notation. However, fixed notation is
                // disabled, so report a scientific notation error.
                return report_parse_error::<u16>(p, parse_error::missing_exponential_part);
            }
            // Otherwise, we will be ignoring the 'e'.
            p = location_of_e;
        } else {
            while p != pend && is_integer_u16(*p) {
                let digit = (*p as u8).wrapping_sub(b'0');
                if exp_number < 0x10000000 {
                    exp_number = 10isize.wrapping_mul(exp_number).wrapping_add(digit as isize);
                }
                p = p.add(1);
            }
            if neg_exp {
                exp_number = exp_number.wrapping_neg();
            }
            exponent = exponent.wrapping_add(exp_number);
        }
    } else {
        // If it scientific and not fixed, we have to bail out.
        if bitand(fmt, chars_format_::SCIENTIFIC) != 0 && bitand(fmt, chars_format_::FIXED) == 0 {
            return report_parse_error::<u16>(p, parse_error::missing_exponential_part);
        }
    }
    answer.lastmatch = p;
    answer.valid = true;
    // If we frequently had to deal with long strings of digits,
    // we could extend our code by using a 128-bit integer instead
    // of a 64-bit integer. However, this is uncommon.
    //
    // We can deal with up to 19 digits.
    if digit_count > 19 {
        // this is uncommon
        // It is possible that the integer had an overflow.
        // We have to handle the case where we have 0.0000somenumber.
        // We need to be mindful of the case where we only have zeroes...
        // E.g., 0.000000000...000.
        let mut start = start_digits;
        while start != pend && (*start == b'0' as u16 || *start == decimal_point) {
            if *start == b'0' as u16 {
                digit_count = digit_count.wrapping_sub(1);
            }
            start = start.add(1);
        }
        if digit_count > 19 {
            answer.too_many_digits = true;
            // The truncation recompute below reads the integer/fraction spans. When
            // store_spans is false we didn't materialize them, so just flag
            // too_many_digits; the caller re-parses with store_spans=true to obtain
            // the corrected mantissa/exponent before taking the slow path.
            if store_spans {
                // Let us start again, this time, avoiding overflows.
                // We don't need to call if is_integer, since we use the
                // pre-tokenized spans from above.
                i = 0;
                p = answer.integer.ptr;
                let int_end = p.add(answer.integer.len());
                let minimal_nineteen_digit_integer: usize = 1000000000000000000;
                while i < minimal_nineteen_digit_integer && p != int_end {
                    i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                }
                if i >= minimal_nineteen_digit_integer {
                    // We have a big integer
                    exponent = rt::ptr_diff(end_of_integer_part, p).wrapping_add(exp_number);
                } else {
                    // We have a value with a fractional component.
                    p = answer.fraction.ptr;
                    let frac_end = p.add(answer.fraction.len());
                    while i < minimal_nineteen_digit_integer && p != frac_end {
                        i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                    }
                    exponent = rt::ptr_diff(answer.fraction.ptr, p).wrapping_add(exp_number);
                }
                // We have now corrected both exponent and i, to a truncated value
            }
        }
    }
    answer.exponent = exponent;
    answer.mantissa = i;
    answer
}

#[inline(always)]
pub unsafe fn parse_number_string_impl_no_basic_json_fmt_no_basic_javascript_fmt_i8(
    mut p: *const i8,
    pend: *const i8,
    options: parse_options_t<i8>,
    store_spans: bool,
) -> parsed_number_string_t<i8> {
    let fmt = options.format;
    let decimal_point = options.decimal_point;
    let mut answer = parsed_number_string_t::<i8>::new();
    answer.valid = false;
    answer.too_many_digits = false;
    // assume p < pend, so dereference without checks;
    answer.negative = *p as u8 == b'-';
    // C++17 20.19.3.(7.1) explicitly forbids '+' sign here
    if *p as u8 == b'-' || (bitand(fmt, chars_format_::ALLOW_LEADING_PLUS) != 0 && *p as u8 == b'+') {
        p = p.add(1);
        if p == pend {
            return report_parse_error::<i8>(p, parse_error::missing_integer_or_dot_after_sign);
        }
        if !is_integer_i8(*p) && *p != decimal_point {
            // a sign must be followed by an integer or the dot
            return report_parse_error::<i8>(p, parse_error::missing_integer_or_dot_after_sign);
        }
    }
    let start_digits = p;
    let mut i: usize = 0; // an unsigned int avoids signed overflows (which are bad)
    // Straight-line unroll of the integer-part scan: most integer parts are
    // 1-5 digits, so peeling the first iterations eliminates the loop back-edge
    // for the common case. Semantics are identical to the original `while` loop:
    // i = 10*i + digit, advancing p.
    if p != pend && is_integer_i8(*p) {
        i = (*p as i32 - b'0' as i32) as usize;
        p = p.add(1);
        if p != pend && is_integer_i8(*p) {
            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
            p = p.add(1);
            if p != pend && is_integer_i8(*p) {
                i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                p = p.add(1);
                if p != pend && is_integer_i8(*p) {
                    i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                    if p != pend && is_integer_i8(*p) {
                        i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                        while p != pend && is_integer_i8(*p) {
                            // a multiplication by 10 is cheaper than an arbitrary integer
                            // multiplication
                            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize); // might overflow, handled later
                            p = p.add(1);
                        }
                    }
                }
            }
        }
    }
    let end_of_integer_part = p;
    let mut digit_count: isize = rt::ptr_diff(end_of_integer_part, start_digits);
    if store_spans {
        answer.integer = span::<i8>::with_ptr(start_digits, digit_count as usize);
    }
    let mut exponent: isize = 0;
    let has_decimal_point = p != pend && *p == decimal_point;
    if has_decimal_point {
        p = p.add(1);
        let before = p;
        // can occur at most twice without overflowing, but let it occur more, since
        // for integers with many digits, digit parsing is the primary bottleneck.
        loop_parse_if_eight_digits_str(&raw mut p, pend, &raw mut i);
        while p != pend && is_integer_i8(*p) {
            let digit = (*p as u8).wrapping_sub(b'0');
            p = p.add(1);
            i = i.wrapping_mul(10).wrapping_add(digit as usize); // in rare cases, this will overflow, but that's ok
        }
        exponent = rt::ptr_diff(before, p);
        if store_spans {
            answer.fraction = span::<i8>::with_ptr(before, rt::ptr_diff(p, before) as usize);
        }
        digit_count = digit_count.wrapping_sub(exponent);
    }
    if digit_count == 0 {
        // we must have encountered at least one integer!
        return report_parse_error::<i8>(p, parse_error::no_digits_in_mantissa);
    }
    let mut exp_number: isize = 0; // explicit exponential part
    if (bitand(fmt, chars_format_::SCIENTIFIC) != 0 && p != pend && (b'e' == *p as u8 || b'E' == *p as u8))
        || (bitand(fmt, BASIC_FORTRAN_FMT) != 0
            && p != pend
            && (b'+' == *p as u8 || b'-' == *p as u8 || b'd' == *p as u8 || b'D' == *p as u8))
    {
        let location_of_e = p;
        if b'e' == *p as u8 || b'E' == *p as u8 || b'd' == *p as u8 || b'D' == *p as u8 {
            p = p.add(1);
        }
        let mut neg_exp = false;
        if p != pend && b'-' == *p as u8 {
            neg_exp = true;
            p = p.add(1);
        } else if p != pend && b'+' == *p as u8 {
            // '+' on exponent is allowed by C++17 20.19.3.(7.1)
            p = p.add(1);
        }
        if p == pend || !is_integer_i8(*p) {
            if bitand(fmt, chars_format_::FIXED) == 0 {
                // The exponential part is invalid for scientific notation, so it must
                // be a trailing token for fixed notation. However, fixed notation is
                // disabled, so report a scientific notation error.
                return report_parse_error::<i8>(p, parse_error::missing_exponential_part);
            }
            // Otherwise, we will be ignoring the 'e'.
            p = location_of_e;
        } else {
            while p != pend && is_integer_i8(*p) {
                let digit = (*p as u8).wrapping_sub(b'0');
                if exp_number < 0x10000000 {
                    exp_number = 10isize.wrapping_mul(exp_number).wrapping_add(digit as isize);
                }
                p = p.add(1);
            }
            if neg_exp {
                exp_number = exp_number.wrapping_neg();
            }
            exponent = exponent.wrapping_add(exp_number);
        }
    } else {
        // If it scientific and not fixed, we have to bail out.
        if bitand(fmt, chars_format_::SCIENTIFIC) != 0 && bitand(fmt, chars_format_::FIXED) == 0 {
            return report_parse_error::<i8>(p, parse_error::missing_exponential_part);
        }
    }
    answer.lastmatch = p;
    answer.valid = true;
    // If we frequently had to deal with long strings of digits,
    // we could extend our code by using a 128-bit integer instead
    // of a 64-bit integer. However, this is uncommon.
    //
    // We can deal with up to 19 digits.
    if digit_count > 19 {
        // this is uncommon
        // It is possible that the integer had an overflow.
        // We have to handle the case where we have 0.0000somenumber.
        // We need to be mindful of the case where we only have zeroes...
        // E.g., 0.000000000...000.
        let mut start = start_digits;
        while start != pend && (*start as u8 == b'0' || *start == decimal_point) {
            if *start as u8 == b'0' {
                digit_count = digit_count.wrapping_sub(1);
            }
            start = start.add(1);
        }
        if digit_count > 19 {
            answer.too_many_digits = true;
            // The truncation recompute below reads the integer/fraction spans. When
            // store_spans is false we didn't materialize them, so just flag
            // too_many_digits; the caller re-parses with store_spans=true to obtain
            // the corrected mantissa/exponent before taking the slow path.
            if store_spans {
                // Let us start again, this time, avoiding overflows.
                // We don't need to call if is_integer, since we use the
                // pre-tokenized spans from above.
                i = 0;
                p = answer.integer.ptr;
                let int_end = p.add(answer.integer.len());
                let minimal_nineteen_digit_integer: usize = 1000000000000000000;
                while i < minimal_nineteen_digit_integer && p != int_end {
                    i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                }
                if i >= minimal_nineteen_digit_integer {
                    // We have a big integer
                    exponent = rt::ptr_diff(end_of_integer_part, p).wrapping_add(exp_number);
                } else {
                    // We have a value with a fractional component.
                    p = answer.fraction.ptr;
                    let frac_end = p.add(answer.fraction.len());
                    while i < minimal_nineteen_digit_integer && p != frac_end {
                        i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                    }
                    exponent = rt::ptr_diff(answer.fraction.ptr, p).wrapping_add(exp_number);
                }
                // We have now corrected both exponent and i, to a truncated value
            }
        }
    }
    answer.exponent = exponent;
    answer.mantissa = i;
    answer
}

pub trait ParseNumberStringImpl_2<UC>: Sized {
    unsafe fn parse_number_string_impl(
        p: Self,
        pend: Self,
        options: parse_options_t<UC>,
        store_spans: bool,
    ) -> parsed_number_string_t<UC>;
}

#[inline(always)]
pub unsafe fn parse_number_string_impl_no_basic_json_fmt_basic_javascript_fmt_u16(
    mut p: *const u16,
    pend: *const u16,
    options: parse_options_t<u16>,
    store_spans: bool,
) -> parsed_number_string_t<u16> {
    let fmt = options.format;
    let decimal_point = options.decimal_point;
    let mut answer = parsed_number_string_t::<u16>::new();
    answer.valid = false;
    answer.too_many_digits = false;
    // assume p < pend, so dereference without checks;
    answer.negative = *p == b'-' as u16;
    // C++17 20.19.3.(7.1) explicitly forbids '+' sign here
    if *p == b'-' as u16 || (bitand(fmt, chars_format_::ALLOW_LEADING_PLUS) != 0 && *p == b'+' as u16) {
        p = p.add(1);
        if p == pend {
            return report_parse_error::<u16>(p, parse_error::missing_integer_or_dot_after_sign);
        }
        if !is_integer_u16(*p) && *p != decimal_point {
            // a sign must be followed by an integer or the dot
            return report_parse_error::<u16>(p, parse_error::missing_integer_or_dot_after_sign);
        }
    }
    let start_digits = p;
    let mut i: usize = 0; // an unsigned int avoids signed overflows (which are bad)
    // Straight-line unroll of the integer-part scan: most integer parts are
    // 1-5 digits, so peeling the first iterations eliminates the loop back-edge
    // for the common case. Semantics are identical to the original `while` loop:
    // i = 10*i + digit, advancing p.
    if p != pend && is_integer_u16(*p) {
        i = (*p as i32 - b'0' as i32) as usize;
        p = p.add(1);
        if p != pend && is_integer_u16(*p) {
            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
            p = p.add(1);
            if p != pend && is_integer_u16(*p) {
                i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                p = p.add(1);
                if p != pend && is_integer_u16(*p) {
                    i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                    if p != pend && is_integer_u16(*p) {
                        i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                        while p != pend && is_integer_u16(*p) {
                            // a multiplication by 10 is cheaper than an arbitrary integer
                            // multiplication
                            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize); // might overflow, handled later
                            p = p.add(1);
                        }
                    }
                }
            }
        }
    }
    let end_of_integer_part = p;
    let mut digit_count: isize = rt::ptr_diff(end_of_integer_part, start_digits);
    if store_spans {
        answer.integer = span::<u16>::with_ptr(start_digits, digit_count as usize);
    }
    // ECMA_SCRIPT DecimalIntegerLiteral is "0" or a non-zero digit followed by
    // digits: no leading zeros. Unlike JSON, the integer part may be empty
    // (".5"); the no_digits_in_mantissa check below still rejects ".".
    if digit_count > 1 && *start_digits.add(0) == b'0' as u16 {
        if bitand(fmt, BASIC_JAVASCRIPT_SLOPPY_FMT) == 0 {
            return report_parse_error::<u16>(start_digits, parse_error::leading_zeros_in_integer_part);
        }
        // Sloppy mode (Annex B): a NonOctalDecimalIntegerLiteral has a leading
        // zero and at least one digit that is 8 or 9 ("08.5" is 8.5). With
        // octal digits only, it is a LegacyOctalIntegerLiteral ("0775"), which
        // is not a decimal number: report it so the caller can parse it in
        // base 8.
        let mut has_non_octal_digit = false;
        let mut q = start_digits;
        while q != end_of_integer_part {
            has_non_octal_digit |= *q >= b'8' as u16;
            q = q.add(1);
        }
        if !has_non_octal_digit {
            return report_parse_error::<u16>(start_digits, parse_error::legacy_octal_integer_part);
        }
    }
    let mut exponent: isize = 0;
    let has_decimal_point = p != pend && *p == decimal_point;
    if has_decimal_point {
        p = p.add(1);
        let before = p;
        // can occur at most twice without overflowing, but let it occur more, since
        // for integers with many digits, digit parsing is the primary bottleneck.
        loop_parse_if_eight_digits(&raw mut p, pend, &raw mut i);
        while p != pend && is_integer_u16(*p) {
            let digit = (*p as u8).wrapping_sub(b'0');
            p = p.add(1);
            i = i.wrapping_mul(10).wrapping_add(digit as usize); // in rare cases, this will overflow, but that's ok
        }
        exponent = rt::ptr_diff(before, p);
        if store_spans {
            answer.fraction = span::<u16>::with_ptr(before, rt::ptr_diff(p, before) as usize);
        }
        digit_count = digit_count.wrapping_sub(exponent);
    }
    if digit_count == 0 {
        // we must have encountered at least one integer!
        return report_parse_error::<u16>(p, parse_error::no_digits_in_mantissa);
    }
    let mut exp_number: isize = 0; // explicit exponential part
    if (bitand(fmt, chars_format_::SCIENTIFIC) != 0 && p != pend && (b'e' as u16 == *p || b'E' as u16 == *p))
        || (bitand(fmt, BASIC_FORTRAN_FMT) != 0
            && p != pend
            && (b'+' as u16 == *p || b'-' as u16 == *p || b'd' as u16 == *p || b'D' as u16 == *p))
    {
        let location_of_e = p;
        if b'e' as u16 == *p || b'E' as u16 == *p || b'd' as u16 == *p || b'D' as u16 == *p {
            p = p.add(1);
        }
        let mut neg_exp = false;
        if p != pend && b'-' as u16 == *p {
            neg_exp = true;
            p = p.add(1);
        } else if p != pend && b'+' as u16 == *p {
            // '+' on exponent is allowed by C++17 20.19.3.(7.1)
            p = p.add(1);
        }
        if p == pend || !is_integer_u16(*p) {
            if bitand(fmt, chars_format_::FIXED) == 0 {
                // The exponential part is invalid for scientific notation, so it must
                // be a trailing token for fixed notation. However, fixed notation is
                // disabled, so report a scientific notation error.
                return report_parse_error::<u16>(p, parse_error::missing_exponential_part);
            }
            // Otherwise, we will be ignoring the 'e'.
            p = location_of_e;
        } else {
            while p != pend && is_integer_u16(*p) {
                let digit = (*p as u8).wrapping_sub(b'0');
                if exp_number < 0x10000000 {
                    exp_number = 10isize.wrapping_mul(exp_number).wrapping_add(digit as isize);
                }
                p = p.add(1);
            }
            if neg_exp {
                exp_number = exp_number.wrapping_neg();
            }
            exponent = exponent.wrapping_add(exp_number);
        }
    } else {
        // If it scientific and not fixed, we have to bail out.
        if bitand(fmt, chars_format_::SCIENTIFIC) != 0 && bitand(fmt, chars_format_::FIXED) == 0 {
            return report_parse_error::<u16>(p, parse_error::missing_exponential_part);
        }
    }
    answer.lastmatch = p;
    answer.valid = true;
    // If we frequently had to deal with long strings of digits,
    // we could extend our code by using a 128-bit integer instead
    // of a 64-bit integer. However, this is uncommon.
    //
    // We can deal with up to 19 digits.
    if digit_count > 19 {
        // this is uncommon
        // It is possible that the integer had an overflow.
        // We have to handle the case where we have 0.0000somenumber.
        // We need to be mindful of the case where we only have zeroes...
        // E.g., 0.000000000...000.
        let mut start = start_digits;
        while start != pend && (*start == b'0' as u16 || *start == decimal_point) {
            if *start == b'0' as u16 {
                digit_count = digit_count.wrapping_sub(1);
            }
            start = start.add(1);
        }
        if digit_count > 19 {
            answer.too_many_digits = true;
            // The truncation recompute below reads the integer/fraction spans. When
            // store_spans is false we didn't materialize them, so just flag
            // too_many_digits; the caller re-parses with store_spans=true to obtain
            // the corrected mantissa/exponent before taking the slow path.
            if store_spans {
                // Let us start again, this time, avoiding overflows.
                // We don't need to call if is_integer, since we use the
                // pre-tokenized spans from above.
                i = 0;
                p = answer.integer.ptr;
                let int_end = p.add(answer.integer.len());
                let minimal_nineteen_digit_integer: usize = 1000000000000000000;
                while i < minimal_nineteen_digit_integer && p != int_end {
                    i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                }
                if i >= minimal_nineteen_digit_integer {
                    // We have a big integer
                    exponent = rt::ptr_diff(end_of_integer_part, p).wrapping_add(exp_number);
                } else {
                    // We have a value with a fractional component.
                    p = answer.fraction.ptr;
                    let frac_end = p.add(answer.fraction.len());
                    while i < minimal_nineteen_digit_integer && p != frac_end {
                        i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                    }
                    exponent = rt::ptr_diff(answer.fraction.ptr, p).wrapping_add(exp_number);
                }
                // We have now corrected both exponent and i, to a truncated value
            }
        }
    }
    answer.exponent = exponent;
    answer.mantissa = i;
    answer
}

#[inline(always)]
pub unsafe fn parse_number_string_impl_no_basic_json_fmt_basic_javascript_fmt_i8(
    mut p: *const i8,
    pend: *const i8,
    options: parse_options_t<i8>,
    store_spans: bool,
) -> parsed_number_string_t<i8> {
    let fmt = options.format;
    let decimal_point = options.decimal_point;
    let mut answer = parsed_number_string_t::<i8>::new();
    answer.valid = false;
    answer.too_many_digits = false;
    // assume p < pend, so dereference without checks;
    answer.negative = *p as u8 == b'-';
    // C++17 20.19.3.(7.1) explicitly forbids '+' sign here
    if *p as u8 == b'-' || (bitand(fmt, chars_format_::ALLOW_LEADING_PLUS) != 0 && *p as u8 == b'+') {
        p = p.add(1);
        if p == pend {
            return report_parse_error::<i8>(p, parse_error::missing_integer_or_dot_after_sign);
        }
        if !is_integer_i8(*p) && *p != decimal_point {
            // a sign must be followed by an integer or the dot
            return report_parse_error::<i8>(p, parse_error::missing_integer_or_dot_after_sign);
        }
    }
    let start_digits = p;
    let mut i: usize = 0; // an unsigned int avoids signed overflows (which are bad)
    // Straight-line unroll of the integer-part scan: most integer parts are
    // 1-5 digits, so peeling the first iterations eliminates the loop back-edge
    // for the common case. Semantics are identical to the original `while` loop:
    // i = 10*i + digit, advancing p.
    if p != pend && is_integer_i8(*p) {
        i = (*p as i32 - b'0' as i32) as usize;
        p = p.add(1);
        if p != pend && is_integer_i8(*p) {
            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
            p = p.add(1);
            if p != pend && is_integer_i8(*p) {
                i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                p = p.add(1);
                if p != pend && is_integer_i8(*p) {
                    i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                    if p != pend && is_integer_i8(*p) {
                        i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                        while p != pend && is_integer_i8(*p) {
                            // a multiplication by 10 is cheaper than an arbitrary integer
                            // multiplication
                            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize); // might overflow, handled later
                            p = p.add(1);
                        }
                    }
                }
            }
        }
    }
    let end_of_integer_part = p;
    let mut digit_count: isize = rt::ptr_diff(end_of_integer_part, start_digits);
    if store_spans {
        answer.integer = span::<i8>::with_ptr(start_digits, digit_count as usize);
    }
    // ECMA_SCRIPT DecimalIntegerLiteral is "0" or a non-zero digit followed by
    // digits: no leading zeros. Unlike JSON, the integer part may be empty
    // (".5"); the no_digits_in_mantissa check below still rejects ".".
    if digit_count > 1 && *start_digits.add(0) as u8 == b'0' {
        if bitand(fmt, BASIC_JAVASCRIPT_SLOPPY_FMT) == 0 {
            return report_parse_error::<i8>(start_digits, parse_error::leading_zeros_in_integer_part);
        }
        // Sloppy mode (Annex B): a NonOctalDecimalIntegerLiteral has a leading
        // zero and at least one digit that is 8 or 9 ("08.5" is 8.5). With
        // octal digits only, it is a LegacyOctalIntegerLiteral ("0775"), which
        // is not a decimal number: report it so the caller can parse it in
        // base 8.
        let mut has_non_octal_digit = false;
        let mut q = start_digits;
        while q != end_of_integer_part {
            has_non_octal_digit |= *q >= b'8' as i8;
            q = q.add(1);
        }
        if !has_non_octal_digit {
            return report_parse_error::<i8>(start_digits, parse_error::legacy_octal_integer_part);
        }
    }
    let mut exponent: isize = 0;
    let has_decimal_point = p != pend && *p == decimal_point;
    if has_decimal_point {
        p = p.add(1);
        let before = p;
        // can occur at most twice without overflowing, but let it occur more, since
        // for integers with many digits, digit parsing is the primary bottleneck.
        loop_parse_if_eight_digits_str(&raw mut p, pend, &raw mut i);
        while p != pend && is_integer_i8(*p) {
            let digit = (*p as u8).wrapping_sub(b'0');
            p = p.add(1);
            i = i.wrapping_mul(10).wrapping_add(digit as usize); // in rare cases, this will overflow, but that's ok
        }
        exponent = rt::ptr_diff(before, p);
        if store_spans {
            answer.fraction = span::<i8>::with_ptr(before, rt::ptr_diff(p, before) as usize);
        }
        digit_count = digit_count.wrapping_sub(exponent);
    }
    if digit_count == 0 {
        // we must have encountered at least one integer!
        return report_parse_error::<i8>(p, parse_error::no_digits_in_mantissa);
    }
    let mut exp_number: isize = 0; // explicit exponential part
    if (bitand(fmt, chars_format_::SCIENTIFIC) != 0 && p != pend && (b'e' == *p as u8 || b'E' == *p as u8))
        || (bitand(fmt, BASIC_FORTRAN_FMT) != 0
            && p != pend
            && (b'+' == *p as u8 || b'-' == *p as u8 || b'd' == *p as u8 || b'D' == *p as u8))
    {
        let location_of_e = p;
        if b'e' == *p as u8 || b'E' == *p as u8 || b'd' == *p as u8 || b'D' == *p as u8 {
            p = p.add(1);
        }
        let mut neg_exp = false;
        if p != pend && b'-' == *p as u8 {
            neg_exp = true;
            p = p.add(1);
        } else if p != pend && b'+' == *p as u8 {
            // '+' on exponent is allowed by C++17 20.19.3.(7.1)
            p = p.add(1);
        }
        if p == pend || !is_integer_i8(*p) {
            if bitand(fmt, chars_format_::FIXED) == 0 {
                // The exponential part is invalid for scientific notation, so it must
                // be a trailing token for fixed notation. However, fixed notation is
                // disabled, so report a scientific notation error.
                return report_parse_error::<i8>(p, parse_error::missing_exponential_part);
            }
            // Otherwise, we will be ignoring the 'e'.
            p = location_of_e;
        } else {
            while p != pend && is_integer_i8(*p) {
                let digit = (*p as u8).wrapping_sub(b'0');
                if exp_number < 0x10000000 {
                    exp_number = 10isize.wrapping_mul(exp_number).wrapping_add(digit as isize);
                }
                p = p.add(1);
            }
            if neg_exp {
                exp_number = exp_number.wrapping_neg();
            }
            exponent = exponent.wrapping_add(exp_number);
        }
    } else {
        // If it scientific and not fixed, we have to bail out.
        if bitand(fmt, chars_format_::SCIENTIFIC) != 0 && bitand(fmt, chars_format_::FIXED) == 0 {
            return report_parse_error::<i8>(p, parse_error::missing_exponential_part);
        }
    }
    answer.lastmatch = p;
    answer.valid = true;
    // If we frequently had to deal with long strings of digits,
    // we could extend our code by using a 128-bit integer instead
    // of a 64-bit integer. However, this is uncommon.
    //
    // We can deal with up to 19 digits.
    if digit_count > 19 {
        // this is uncommon
        // It is possible that the integer had an overflow.
        // We have to handle the case where we have 0.0000somenumber.
        // We need to be mindful of the case where we only have zeroes...
        // E.g., 0.000000000...000.
        let mut start = start_digits;
        while start != pend && (*start as u8 == b'0' || *start == decimal_point) {
            if *start as u8 == b'0' {
                digit_count = digit_count.wrapping_sub(1);
            }
            start = start.add(1);
        }
        if digit_count > 19 {
            answer.too_many_digits = true;
            // The truncation recompute below reads the integer/fraction spans. When
            // store_spans is false we didn't materialize them, so just flag
            // too_many_digits; the caller re-parses with store_spans=true to obtain
            // the corrected mantissa/exponent before taking the slow path.
            if store_spans {
                // Let us start again, this time, avoiding overflows.
                // We don't need to call if is_integer, since we use the
                // pre-tokenized spans from above.
                i = 0;
                p = answer.integer.ptr;
                let int_end = p.add(answer.integer.len());
                let minimal_nineteen_digit_integer: usize = 1000000000000000000;
                while i < minimal_nineteen_digit_integer && p != int_end {
                    i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                }
                if i >= minimal_nineteen_digit_integer {
                    // We have a big integer
                    exponent = rt::ptr_diff(end_of_integer_part, p).wrapping_add(exp_number);
                } else {
                    // We have a value with a fractional component.
                    p = answer.fraction.ptr;
                    let frac_end = p.add(answer.fraction.len());
                    while i < minimal_nineteen_digit_integer && p != frac_end {
                        i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                    }
                    exponent = rt::ptr_diff(answer.fraction.ptr, p).wrapping_add(exp_number);
                }
                // We have now corrected both exponent and i, to a truncated value
            }
        }
    }
    answer.exponent = exponent;
    answer.mantissa = i;
    answer
}

pub trait ParseNumberStringImpl_3<UC>: Sized {
    unsafe fn parse_number_string_impl(
        p: Self,
        pend: Self,
        options: parse_options_t<UC>,
        store_spans: bool,
    ) -> parsed_number_string_t<UC>;
}

#[inline(always)]
pub unsafe fn parse_number_string_impl_basic_json_fmt_u16(
    mut p: *const u16,
    pend: *const u16,
    options: parse_options_t<u16>,
    store_spans: bool,
) -> parsed_number_string_t<u16> {
    let fmt = options.format;
    let decimal_point = options.decimal_point;
    let mut answer = parsed_number_string_t::<u16>::new();
    answer.valid = false;
    answer.too_many_digits = false;
    // assume p < pend, so dereference without checks;
    answer.negative = *p == b'-' as u16;
    // C++17 20.19.3.(7.1) explicitly forbids '+' sign here
    if *p == b'-' as u16 || (bitand(fmt, chars_format_::ALLOW_LEADING_PLUS) != 0 && false && *p == b'+' as u16) {
        p = p.add(1);
        if p == pend {
            return report_parse_error::<u16>(p, parse_error::missing_integer_or_dot_after_sign);
        }
        if !is_integer_u16(*p) {
            // a sign must be followed by an integer
            return report_parse_error::<u16>(p, parse_error::missing_integer_after_sign);
        }
    }
    let start_digits = p;
    let mut i: usize = 0; // an unsigned int avoids signed overflows (which are bad)
    // Straight-line unroll of the integer-part scan: most integer parts are
    // 1-5 digits, so peeling the first iterations eliminates the loop back-edge
    // for the common case. Semantics are identical to the original `while` loop:
    // i = 10*i + digit, advancing p.
    if p != pend && is_integer_u16(*p) {
        i = (*p as i32 - b'0' as i32) as usize;
        p = p.add(1);
        if p != pend && is_integer_u16(*p) {
            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
            p = p.add(1);
            if p != pend && is_integer_u16(*p) {
                i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                p = p.add(1);
                if p != pend && is_integer_u16(*p) {
                    i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                    if p != pend && is_integer_u16(*p) {
                        i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                        while p != pend && is_integer_u16(*p) {
                            // a multiplication by 10 is cheaper than an arbitrary integer
                            // multiplication
                            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize); // might overflow, handled later
                            p = p.add(1);
                        }
                    }
                }
            }
        }
    }
    let end_of_integer_part = p;
    let mut digit_count: isize = rt::ptr_diff(end_of_integer_part, start_digits);
    if store_spans {
        answer.integer = span::<u16>::with_ptr(start_digits, digit_count as usize);
    }
    // at least 1 digit in integer part, without leading zeros
    if digit_count == 0 {
        return report_parse_error::<u16>(p, parse_error::no_digits_in_integer_part);
    }
    if *start_digits.add(0) == b'0' as u16 && digit_count > 1 {
        return report_parse_error::<u16>(start_digits, parse_error::leading_zeros_in_integer_part);
    }
    let mut exponent: isize = 0;
    let has_decimal_point = p != pend && *p == decimal_point;
    if has_decimal_point {
        p = p.add(1);
        let before = p;
        // can occur at most twice without overflowing, but let it occur more, since
        // for integers with many digits, digit parsing is the primary bottleneck.
        loop_parse_if_eight_digits(&raw mut p, pend, &raw mut i);
        while p != pend && is_integer_u16(*p) {
            let digit = (*p as u8).wrapping_sub(b'0');
            p = p.add(1);
            i = i.wrapping_mul(10).wrapping_add(digit as usize); // in rare cases, this will overflow, but that's ok
        }
        exponent = rt::ptr_diff(before, p);
        if store_spans {
            answer.fraction = span::<u16>::with_ptr(before, rt::ptr_diff(p, before) as usize);
        }
        digit_count = digit_count.wrapping_sub(exponent);
    }
    // at least 1 digit in fractional part
    if has_decimal_point && exponent == 0 {
        return report_parse_error::<u16>(p, parse_error::no_digits_in_fractional_part);
    }
    let mut exp_number: isize = 0; // explicit exponential part
    if (bitand(fmt, chars_format_::SCIENTIFIC) != 0 && p != pend && (b'e' as u16 == *p || b'E' as u16 == *p))
        || (bitand(fmt, BASIC_FORTRAN_FMT) != 0
            && p != pend
            && (b'+' as u16 == *p || b'-' as u16 == *p || b'd' as u16 == *p || b'D' as u16 == *p))
    {
        let location_of_e = p;
        if b'e' as u16 == *p || b'E' as u16 == *p || b'd' as u16 == *p || b'D' as u16 == *p {
            p = p.add(1);
        }
        let mut neg_exp = false;
        if p != pend && b'-' as u16 == *p {
            neg_exp = true;
            p = p.add(1);
        } else if p != pend && b'+' as u16 == *p {
            // '+' on exponent is allowed by C++17 20.19.3.(7.1)
            p = p.add(1);
        }
        if p == pend || !is_integer_u16(*p) {
            if bitand(fmt, chars_format_::FIXED) == 0 {
                // The exponential part is invalid for scientific notation, so it must
                // be a trailing token for fixed notation. However, fixed notation is
                // disabled, so report a scientific notation error.
                return report_parse_error::<u16>(p, parse_error::missing_exponential_part);
            }
            // Otherwise, we will be ignoring the 'e'.
            p = location_of_e;
        } else {
            while p != pend && is_integer_u16(*p) {
                let digit = (*p as u8).wrapping_sub(b'0');
                if exp_number < 0x10000000 {
                    exp_number = 10isize.wrapping_mul(exp_number).wrapping_add(digit as isize);
                }
                p = p.add(1);
            }
            if neg_exp {
                exp_number = exp_number.wrapping_neg();
            }
            exponent = exponent.wrapping_add(exp_number);
        }
    } else {
        // If it scientific and not fixed, we have to bail out.
        if bitand(fmt, chars_format_::SCIENTIFIC) != 0 && bitand(fmt, chars_format_::FIXED) == 0 {
            return report_parse_error::<u16>(p, parse_error::missing_exponential_part);
        }
    }
    answer.lastmatch = p;
    answer.valid = true;
    // If we frequently had to deal with long strings of digits,
    // we could extend our code by using a 128-bit integer instead
    // of a 64-bit integer. However, this is uncommon.
    //
    // We can deal with up to 19 digits.
    if digit_count > 19 {
        // this is uncommon
        // It is possible that the integer had an overflow.
        // We have to handle the case where we have 0.0000somenumber.
        // We need to be mindful of the case where we only have zeroes...
        // E.g., 0.000000000...000.
        let mut start = start_digits;
        while start != pend && (*start == b'0' as u16 || *start == decimal_point) {
            if *start == b'0' as u16 {
                digit_count = digit_count.wrapping_sub(1);
            }
            start = start.add(1);
        }
        if digit_count > 19 {
            answer.too_many_digits = true;
            // The truncation recompute below reads the integer/fraction spans. When
            // store_spans is false we didn't materialize them, so just flag
            // too_many_digits; the caller re-parses with store_spans=true to obtain
            // the corrected mantissa/exponent before taking the slow path.
            if store_spans {
                // Let us start again, this time, avoiding overflows.
                // We don't need to call if is_integer, since we use the
                // pre-tokenized spans from above.
                i = 0;
                p = answer.integer.ptr;
                let int_end = p.add(answer.integer.len());
                let minimal_nineteen_digit_integer: usize = 1000000000000000000;
                while i < minimal_nineteen_digit_integer && p != int_end {
                    i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                }
                if i >= minimal_nineteen_digit_integer {
                    // We have a big integer
                    exponent = rt::ptr_diff(end_of_integer_part, p).wrapping_add(exp_number);
                } else {
                    // We have a value with a fractional component.
                    p = answer.fraction.ptr;
                    let frac_end = p.add(answer.fraction.len());
                    while i < minimal_nineteen_digit_integer && p != frac_end {
                        i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                    }
                    exponent = rt::ptr_diff(answer.fraction.ptr, p).wrapping_add(exp_number);
                }
                // We have now corrected both exponent and i, to a truncated value
            }
        }
    }
    answer.exponent = exponent;
    answer.mantissa = i;
    answer
}

#[inline(always)]
pub unsafe fn parse_number_string_impl_basic_json_fmt_i8(
    mut p: *const i8,
    pend: *const i8,
    options: parse_options_t<i8>,
    store_spans: bool,
) -> parsed_number_string_t<i8> {
    let fmt = options.format;
    let decimal_point = options.decimal_point;
    let mut answer = parsed_number_string_t::<i8>::new();
    answer.valid = false;
    answer.too_many_digits = false;
    // assume p < pend, so dereference without checks;
    answer.negative = *p as u8 == b'-';
    // C++17 20.19.3.(7.1) explicitly forbids '+' sign here
    if *p as u8 == b'-' || (bitand(fmt, chars_format_::ALLOW_LEADING_PLUS) != 0 && false && *p as u8 == b'+') {
        p = p.add(1);
        if p == pend {
            return report_parse_error::<i8>(p, parse_error::missing_integer_or_dot_after_sign);
        }
        if !is_integer_i8(*p) {
            // a sign must be followed by an integer
            return report_parse_error::<i8>(p, parse_error::missing_integer_after_sign);
        }
    }
    let start_digits = p;
    let mut i: usize = 0; // an unsigned int avoids signed overflows (which are bad)
    // Straight-line unroll of the integer-part scan: most integer parts are
    // 1-5 digits, so peeling the first iterations eliminates the loop back-edge
    // for the common case. Semantics are identical to the original `while` loop:
    // i = 10*i + digit, advancing p.
    if p != pend && is_integer_i8(*p) {
        i = (*p as i32 - b'0' as i32) as usize;
        p = p.add(1);
        if p != pend && is_integer_i8(*p) {
            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
            p = p.add(1);
            if p != pend && is_integer_i8(*p) {
                i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                p = p.add(1);
                if p != pend && is_integer_i8(*p) {
                    i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                    if p != pend && is_integer_i8(*p) {
                        i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                        while p != pend && is_integer_i8(*p) {
                            // a multiplication by 10 is cheaper than an arbitrary integer
                            // multiplication
                            i = 10usize.wrapping_mul(i).wrapping_add((*p as i32 - b'0' as i32) as usize); // might overflow, handled later
                            p = p.add(1);
                        }
                    }
                }
            }
        }
    }
    let end_of_integer_part = p;
    let mut digit_count: isize = rt::ptr_diff(end_of_integer_part, start_digits);
    if store_spans {
        answer.integer = span::<i8>::with_ptr(start_digits, digit_count as usize);
    }
    // at least 1 digit in integer part, without leading zeros
    if digit_count == 0 {
        return report_parse_error::<i8>(p, parse_error::no_digits_in_integer_part);
    }
    if *start_digits.add(0) as u8 == b'0' && digit_count > 1 {
        return report_parse_error::<i8>(start_digits, parse_error::leading_zeros_in_integer_part);
    }
    let mut exponent: isize = 0;
    let has_decimal_point = p != pend && *p == decimal_point;
    if has_decimal_point {
        p = p.add(1);
        let before = p;
        // can occur at most twice without overflowing, but let it occur more, since
        // for integers with many digits, digit parsing is the primary bottleneck.
        loop_parse_if_eight_digits_str(&raw mut p, pend, &raw mut i);
        while p != pend && is_integer_i8(*p) {
            let digit = (*p as u8).wrapping_sub(b'0');
            p = p.add(1);
            i = i.wrapping_mul(10).wrapping_add(digit as usize); // in rare cases, this will overflow, but that's ok
        }
        exponent = rt::ptr_diff(before, p);
        if store_spans {
            answer.fraction = span::<i8>::with_ptr(before, rt::ptr_diff(p, before) as usize);
        }
        digit_count = digit_count.wrapping_sub(exponent);
    }
    // at least 1 digit in fractional part
    if has_decimal_point && exponent == 0 {
        return report_parse_error::<i8>(p, parse_error::no_digits_in_fractional_part);
    }
    let mut exp_number: isize = 0; // explicit exponential part
    if (bitand(fmt, chars_format_::SCIENTIFIC) != 0 && p != pend && (b'e' == *p as u8 || b'E' == *p as u8))
        || (bitand(fmt, BASIC_FORTRAN_FMT) != 0
            && p != pend
            && (b'+' == *p as u8 || b'-' == *p as u8 || b'd' == *p as u8 || b'D' == *p as u8))
    {
        let location_of_e = p;
        if b'e' == *p as u8 || b'E' == *p as u8 || b'd' == *p as u8 || b'D' == *p as u8 {
            p = p.add(1);
        }
        let mut neg_exp = false;
        if p != pend && b'-' == *p as u8 {
            neg_exp = true;
            p = p.add(1);
        } else if p != pend && b'+' == *p as u8 {
            // '+' on exponent is allowed by C++17 20.19.3.(7.1)
            p = p.add(1);
        }
        if p == pend || !is_integer_i8(*p) {
            if bitand(fmt, chars_format_::FIXED) == 0 {
                // The exponential part is invalid for scientific notation, so it must
                // be a trailing token for fixed notation. However, fixed notation is
                // disabled, so report a scientific notation error.
                return report_parse_error::<i8>(p, parse_error::missing_exponential_part);
            }
            // Otherwise, we will be ignoring the 'e'.
            p = location_of_e;
        } else {
            while p != pend && is_integer_i8(*p) {
                let digit = (*p as u8).wrapping_sub(b'0');
                if exp_number < 0x10000000 {
                    exp_number = 10isize.wrapping_mul(exp_number).wrapping_add(digit as isize);
                }
                p = p.add(1);
            }
            if neg_exp {
                exp_number = exp_number.wrapping_neg();
            }
            exponent = exponent.wrapping_add(exp_number);
        }
    } else {
        // If it scientific and not fixed, we have to bail out.
        if bitand(fmt, chars_format_::SCIENTIFIC) != 0 && bitand(fmt, chars_format_::FIXED) == 0 {
            return report_parse_error::<i8>(p, parse_error::missing_exponential_part);
        }
    }
    answer.lastmatch = p;
    answer.valid = true;
    // If we frequently had to deal with long strings of digits,
    // we could extend our code by using a 128-bit integer instead
    // of a 64-bit integer. However, this is uncommon.
    //
    // We can deal with up to 19 digits.
    if digit_count > 19 {
        // this is uncommon
        // It is possible that the integer had an overflow.
        // We have to handle the case where we have 0.0000somenumber.
        // We need to be mindful of the case where we only have zeroes...
        // E.g., 0.000000000...000.
        let mut start = start_digits;
        while start != pend && (*start as u8 == b'0' || *start == decimal_point) {
            if *start as u8 == b'0' {
                digit_count = digit_count.wrapping_sub(1);
            }
            start = start.add(1);
        }
        if digit_count > 19 {
            answer.too_many_digits = true;
            // The truncation recompute below reads the integer/fraction spans. When
            // store_spans is false we didn't materialize them, so just flag
            // too_many_digits; the caller re-parses with store_spans=true to obtain
            // the corrected mantissa/exponent before taking the slow path.
            if store_spans {
                // Let us start again, this time, avoiding overflows.
                // We don't need to call if is_integer, since we use the
                // pre-tokenized spans from above.
                i = 0;
                p = answer.integer.ptr;
                let int_end = p.add(answer.integer.len());
                let minimal_nineteen_digit_integer: usize = 1000000000000000000;
                while i < minimal_nineteen_digit_integer && p != int_end {
                    i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                    p = p.add(1);
                }
                if i >= minimal_nineteen_digit_integer {
                    // We have a big integer
                    exponent = rt::ptr_diff(end_of_integer_part, p).wrapping_add(exp_number);
                } else {
                    // We have a value with a fractional component.
                    p = answer.fraction.ptr;
                    let frac_end = p.add(answer.fraction.len());
                    while i < minimal_nineteen_digit_integer && p != frac_end {
                        i = i.wrapping_mul(10).wrapping_add((*p as i32 - b'0' as i32) as usize);
                        p = p.add(1);
                    }
                    exponent = rt::ptr_diff(answer.fraction.ptr, p).wrapping_add(exp_number);
                }
                // We have now corrected both exponent and i, to a truncated value
            }
        }
    }
    answer.exponent = exponent;
    answer.mantissa = i;
    answer
}

impl ParseNumberStringImpl<u16> for *const u16 {
    #[inline(always)]
    unsafe fn parse_number_string_impl(
        p: Self,
        pend: Self,
        options: parse_options_t<u16>,
        store_spans: bool,
    ) -> parsed_number_string_t<u16> {
        parse_number_string_impl_no_basic_json_fmt_no_basic_javascript_fmt_u16(p, pend, options, store_spans)
    }
}

impl ParseNumberStringImpl<i8> for *const i8 {
    #[inline(always)]
    unsafe fn parse_number_string_impl(
        p: Self,
        pend: Self,
        options: parse_options_t<i8>,
        store_spans: bool,
    ) -> parsed_number_string_t<i8> {
        parse_number_string_impl_no_basic_json_fmt_no_basic_javascript_fmt_i8(p, pend, options, store_spans)
    }
}

impl ParseNumberStringImpl_2<u16> for *const u16 {
    #[inline(always)]
    unsafe fn parse_number_string_impl(
        p: Self,
        pend: Self,
        options: parse_options_t<u16>,
        store_spans: bool,
    ) -> parsed_number_string_t<u16> {
        parse_number_string_impl_no_basic_json_fmt_basic_javascript_fmt_u16(p, pend, options, store_spans)
    }
}

impl ParseNumberStringImpl_2<i8> for *const i8 {
    #[inline(always)]
    unsafe fn parse_number_string_impl(
        p: Self,
        pend: Self,
        options: parse_options_t<i8>,
        store_spans: bool,
    ) -> parsed_number_string_t<i8> {
        parse_number_string_impl_no_basic_json_fmt_basic_javascript_fmt_i8(p, pend, options, store_spans)
    }
}

impl ParseNumberStringImpl_3<u16> for *const u16 {
    #[inline(always)]
    unsafe fn parse_number_string_impl(
        p: Self,
        pend: Self,
        options: parse_options_t<u16>,
        store_spans: bool,
    ) -> parsed_number_string_t<u16> {
        parse_number_string_impl_basic_json_fmt_u16(p, pend, options, store_spans)
    }
}

impl ParseNumberStringImpl_3<i8> for *const i8 {
    #[inline(always)]
    unsafe fn parse_number_string_impl(
        p: Self,
        pend: Self,
        options: parse_options_t<i8>,
        store_spans: bool,
    ) -> parsed_number_string_t<i8> {
        parse_number_string_impl_basic_json_fmt_i8(p, pend, options, store_spans)
    }
}

/// Cold instantiation of the parser: the ECMA_SCRIPT integer-part rule costs two
/// error returns plus the Annex B octal scan, and parse_number_string_impl is
/// force-inlined, so an inlined javascript body would enlarge the frame of every
/// caller that never asks for it. Out of line, it costs those callers nothing.
#[inline(never)]
pub unsafe fn parse_number_string_javascript<UC: Copy>(
    p: *const UC,
    pend: *const UC,
    options: parse_options_t<UC>,
    store_spans: bool,
) -> parsed_number_string_t<UC>
where
    *const UC: ParseNumberStringImpl_2<UC>,
{
    <*const UC as ParseNumberStringImpl_2<UC>>::parse_number_string_impl(p, pend, options, store_spans)
}

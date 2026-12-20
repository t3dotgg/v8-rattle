// From third_party/fast_float/src/include/fast_float/float_common.h

use crate::lib::__bit::bit_cast::bit_cast_f64_usize;
use crate::lib::__system_error::errc::errc;

pub const basic_json_fmt: chars_format = 1 << 5;

pub const basic_fortran_fmt: chars_format = 1 << 6;

pub const basic_javascript_fmt: chars_format = 1 << 9;

pub const basic_javascript_sloppy_fmt: chars_format = 1 << 10;

pub type chars_format = usize;
pub mod chars_format_ {
    pub const scientific: usize = 1 << 0;
    pub const fixed: usize = 1 << 2;
    pub const hex: usize = 1 << 3;
    pub const no_infnan: usize = 1 << 4;
    pub const json: usize = 53;
    pub const json_or_infnan: usize = 37;
    pub const fortran: usize = 69;
    pub const general: usize = fixed | scientific;
    pub const allow_leading_plus: usize = 1 << 7;
    pub const skip_white_space: usize = 1 << 8;
    pub const javascript: usize = 533;
    pub const javascript_sloppy: usize = 1557;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct from_chars_result_t_u16 {
    pub ptr: *const u16,
    pub ec: errc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct from_chars_result {
    pub ptr: *const i8,
    pub ec: errc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct parse_options_t_u16 {
    // * Which number formats are accepted
    pub format: chars_format,
    // * The character used as decimal point
    pub decimal_point: u16,
    // * The base used for integers
    pub base: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct parse_options {
    // * Which number formats are accepted
    pub format: chars_format,
    // * The character used as decimal point
    pub decimal_point: i8,
    // * The base used for integers
    pub base: i32,
}

#[inline(always)]
pub unsafe fn cpp20_and_in_constexpr() -> bool { false }

// Compares two ASCII strings in a case insensitive manner. The expected
// string is lowercase ASCII, so OR-ing 0x20 into each actual character maps
// 'A'..'Z' onto 'a'..'z' and leaves everything else mismatched. The lengths
// used are tiny constants (3 and 5), so the compiler unrolls this loop; keep
// it small so that the (rarely executed) inf/nan path does not bloat the hot
// parser it is inlined into.
#[inline]
pub unsafe fn fastfloat_strncasecmp_u16(
    actual_mixedcase: *const u16,
    expected_lowercase: *const u16,
    length: usize,
) -> bool {
    for i in 0..length {
        if (*actual_mixedcase.add(i) | 32) != *expected_lowercase.add(i) {
            return false;
        }
    }
    true
}

#[inline]
pub unsafe fn fastfloat_strncasecmp_i8(
    actual_mixedcase: *const i8,
    expected_lowercase: *const i8,
    length: usize,
) -> bool {
    for i in 0..length {
        if (*actual_mixedcase.add(i) | 32) != *expected_lowercase.add(i) {
            return false;
        }
    }
    true
}

// a pointer and a length to a contiguous block of memory
#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_u16 {
    pub ptr: *const u16,
    pub length: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i8 {
    pub ptr: *const i8,
    pub length: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_usize {
    pub ptr: *const usize,
    pub length: usize,
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn new_u16_ptr(_ptr: *const u16, _length: usize) -> Self { Self { ptr: _ptr, length: _length } }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn new_i8_ptr(_ptr: *const i8, _length: usize) -> Self { Self { ptr: _ptr, length: _length } }
}

impl span_usize {
    #[inline]
    pub unsafe fn new(_ptr: *const usize, _length: usize) -> Self { Self { ptr: _ptr, length: _length } }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: std::ptr::null::<u16>(), length: 0 } }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: std::ptr::null::<i8>(), length: 0 } }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn len(self) -> usize { self.length }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn len(self) -> usize { self.length }
}

impl span_usize {
    #[inline]
    pub unsafe fn len(self) -> usize { self.length }

    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const usize { self.ptr.add(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct value128 {
    pub low: usize,
    pub high: usize,
}

impl value128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { low: 0, high: 0 } }
}

#[inline(always)]
pub unsafe fn leading_zeroes_generic(mut input_num: usize, mut last_bit: i32) -> i32 {
    if (input_num & 0xffffffff00000000) != 0 {
        input_num >>= 32;
        last_bit |= 32;
    }
    if (input_num & 0xffff0000) != 0 {
        input_num >>= 16;
        last_bit |= 16;
    }
    if (input_num & 0xff00) != 0 {
        input_num >>= 8;
        last_bit |= 8;
    }
    if (input_num & 0xf0) != 0 {
        input_num >>= 4;
        last_bit |= 4;
    }
    if (input_num & 0xc) != 0 {
        input_num >>= 2;
        last_bit |= 2;
    }
    if (input_num & 2) != 0 {
        last_bit |= 1;
    }
    63i32.wrapping_sub(last_bit)
}

#[inline(always)]
pub unsafe fn leading_zeroes(input_num: usize) -> i32 {
    if cpp20_and_in_constexpr() {
        return leading_zeroes_generic(input_num, 0);
    }
    rt::clzll(input_num as u64)
}

#[inline(always)]
pub unsafe fn emulu(x: u32, y: u32) -> usize { (x as usize).wrapping_mul(y as usize) }

#[inline(always)]
pub unsafe fn umul128_generic(ab: usize, cd: usize, hi: *mut usize) -> usize {
    let ad = emulu((ab >> 32) as u32, cd as u32);
    let bd = emulu(ab as u32, cd as u32);
    let adbc: usize = ad.wrapping_add(emulu(ab as u32, (cd >> 32) as u32));
    let adbc_carry = (adbc < ad) as usize;
    let lo: usize = bd.wrapping_add(adbc << 32);
    *hi = emulu((ab >> 32) as u32, (cd >> 32) as u32)
        .wrapping_add(adbc >> 32)
        .wrapping_add(adbc_carry << 32)
        .wrapping_add((lo < bd) as usize);
    lo
}

#[inline(always)]
pub unsafe fn full_multiplication(a: usize, b: usize) -> value128 {
    if cpp20_and_in_constexpr() {
        let mut answer = value128::new();
        answer.low = umul128_generic(a, b, &raw mut answer.high);
        return answer;
    }
    let mut answer = value128::new();
    let r: u128 = (a as u128).wrapping_mul(b as u128);
    answer.low = r as usize;
    answer.high = (r >> 64) as usize;
    answer
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct adjusted_mantissa {
    pub mantissa: usize,
    pub power2: i32,
}

impl adjusted_mantissa {
    #[inline]
    pub unsafe fn new() -> Self { Self { mantissa: 0, power2: 0 } }

    #[inline]
    pub unsafe fn op_ne(self, o: Self) -> bool { self.mantissa != o.mantissa || self.power2 != o.power2 }
}

// Bias so we can get the real exponent with an invalid adjusted_mantissa.
pub const invalid_am_bias: i32 = -0x8000;

// used for binary_format_lookup_tables<T>::max_mantissa
pub const constant_55555: usize = 5 * 5 * 5 * 5 * 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct binary_format_f64 {
    pub _empty: u8,
}

pub static binary_format_lookup_tables_f64_powers_of_ten: rt::Const<[f64; 23]> = rt::Const::new([
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20,
    1e21, 1e22,
]);

// Largest integer value v so that (5**index * v) <= 1<<53.
// 0x20000000000000 == 1 << 53
pub static binary_format_lookup_tables_f64_max_mantissa: rt::Const<[usize; 24]> = rt::Const::new([
    0x20000000000000,
    0x20000000000000 / 5,
    0x20000000000000 / (5 * 5),
    0x20000000000000 / (5 * 5 * 5),
    0x20000000000000 / (5 * 5 * 5 * 5),
    0x20000000000000 / constant_55555,
    0x20000000000000 / (constant_55555 * 5),
    0x20000000000000 / (constant_55555 * 5 * 5),
    0x20000000000000 / (constant_55555 * 5 * 5 * 5),
    0x20000000000000 / (constant_55555 * 5 * 5 * 5 * 5),
    0x20000000000000 / (constant_55555 * constant_55555),
    0x20000000000000 / (constant_55555 * constant_55555 * 5),
    0x20000000000000 / (constant_55555 * constant_55555 * 5 * 5),
    0x20000000000000 / (constant_55555 * constant_55555 * 5 * 5 * 5),
    0x20000000000000 / (constant_55555 * constant_55555 * 5 * 5 * 5 * 5),
    0x20000000000000 / (constant_55555 * constant_55555 * constant_55555),
    0x20000000000000 / (constant_55555 * constant_55555 * constant_55555 * 5),
    0x20000000000000 / (constant_55555 * constant_55555 * constant_55555 * 5 * 5),
    0x20000000000000 / (constant_55555 * constant_55555 * constant_55555 * 5 * 5 * 5),
    0x20000000000000 / (constant_55555 * constant_55555 * constant_55555 * 5 * 5 * 5 * 5),
    0x20000000000000 / (constant_55555 * constant_55555 * constant_55555 * constant_55555),
    0x20000000000000 / (constant_55555 * constant_55555 * constant_55555 * constant_55555 * 5),
    0x20000000000000 / (constant_55555 * constant_55555 * constant_55555 * constant_55555 * 5 * 5),
    0x20000000000000 / (constant_55555 * constant_55555 * constant_55555 * constant_55555 * 5 * 5 * 5),
]);

impl binary_format_f64 {
    #[inline]
    pub unsafe fn min_exponent_fast_path() -> i32 { -22 }

    #[inline]
    pub unsafe fn mantissa_explicit_bits() -> i32 { 52 }

    #[inline]
    pub unsafe fn max_exponent_round_to_even() -> i32 { 23 }

    #[inline]
    pub unsafe fn min_exponent_round_to_even() -> i32 { -4 }

    #[inline]
    pub unsafe fn minimum_exponent() -> i32 { -1023 }

    #[inline]
    pub unsafe fn infinite_power() -> i32 { 0x7FF }

    #[inline]
    pub unsafe fn sign_index() -> i32 { 63 }

    #[inline]
    pub unsafe fn max_exponent_fast_path() -> i32 { 22 }

    #[inline]
    pub unsafe fn max_mantissa_fast_path() -> usize { 2usize.wrapping_shl(Self::mantissa_explicit_bits() as u32) }

    // Whether Clinger's fast path can overflow: only for std::float16_t, where
    // 2^11 * 10^4 > 65504.
    #[inline]
    pub unsafe fn fast_path_can_overflow() -> bool {
        Self::max_mantissa_fast_path() as f64 * Self::exact_power_of_ten(Self::max_exponent_fast_path() as isize)
            > f64::MAX
    }

    // A subnormal needs w * 10^q < 2^(minimum_exponent() + 1), so q is at most
    // (minimum_exponent() + 1) * log10(2), with 1233/4096 < log10(2). Only
    // std::float16_t has such q in its round-to-even range. We compare
    // 4096 * q with (minimum_exponent() + 1) * 1233 to avoid right-shifting a
    // negative value (implementation-defined before C++20).
    #[inline]
    pub unsafe fn subnormal_ties_possible() -> bool {
        Self::min_exponent_round_to_even().wrapping_mul(4096)
            <= Self::minimum_exponent().wrapping_add(1).wrapping_mul(1233)
    }

    #[inline]
    pub unsafe fn max_mantissa_fast_path_isize(power: isize) -> usize {
        // caller is responsible to ensure that
        // power >= 0 && power <= 22
        //
        // Work around clang bug https://godbolt.org/z/zedh7rrhc
        *(binary_format_lookup_tables_f64_max_mantissa.p() as *const usize).offset(power)
    }

    #[inline]
    pub unsafe fn exact_power_of_ten(power: isize) -> f64 {
        // Work around clang bug https://godbolt.org/z/zedh7rrhc
        *(binary_format_lookup_tables_f64_powers_of_ten.p() as *const f64).offset(power)
    }

    #[inline]
    pub unsafe fn largest_power_of_ten() -> i32 { 308 }

    #[inline]
    pub unsafe fn smallest_power_of_ten() -> i32 { -342 }

    #[inline]
    pub unsafe fn max_digits() -> usize { 769 }
}

#[inline(always)]
pub unsafe fn to_float_f64(negative: bool, am: adjusted_mantissa, value: *mut f64) {
    let mut word = am.mantissa;
    word = word | (am.power2 as usize).wrapping_shl(binary_format_f64::mantissa_explicit_bits() as u32);
    word = word | (negative as usize).wrapping_shl(binary_format_f64::sign_index() as u32);
    *value = bit_cast_f64_usize(&raw const word);
}

pub static space_lut_value: rt::Const<[bool; 256]> = rt::Const::new([
    false, false, false, false, false, false, false, false, false, true, true, true, true, true, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
]);

#[inline]
pub unsafe fn is_space_u16(c: u16) -> bool {
    // wchar_t and char can be signed, so a negative code unit slips past a plain
    // `c < 256` and then indexes the table by its truncated low byte. Compare as
    // unsigned, matching the care taken in ch_to_digit.
    c < 256 && *(space_lut_value.p() as *const bool).offset(c as u8 as isize)
}

#[inline]
pub unsafe fn is_space_i8(c: i8) -> bool {
    // wchar_t and char can be signed, so a negative code unit slips past a plain
    // `c < 256` and then indexes the table by its truncated low byte. Compare as
    // unsigned, matching the care taken in ch_to_digit.
    (c as u8 as i32) < 256 && *(space_lut_value.p() as *const bool).offset(c as u8 as isize)
}

#[inline]
pub unsafe fn int_cmp_zeros_u16() -> usize {
    if size_of::<u16>() == 1 {
        0x3030303030303030
    } else if size_of::<u16>() == 2 {
        ((b'0' as usize) << 48) | ((b'0' as usize) << 32) | ((b'0' as usize) << 16) | b'0' as usize
    } else {
        ((b'0' as usize) << 32) | b'0' as usize
    }
}

#[inline]
pub unsafe fn int_cmp_zeros_i8() -> usize {
    if size_of::<i8>() == 1 {
        0x3030303030303030
    } else if size_of::<i8>() == 2 {
        ((b'0' as usize) << 48) | ((b'0' as usize) << 32) | ((b'0' as usize) << 16) | b'0' as usize
    } else {
        ((b'0' as usize) << 32) | b'0' as usize
    }
}

#[inline]
pub unsafe fn int_cmp_len_u16() -> i32 { (size_of::<usize>() / size_of::<u16>()) as i32 }

#[inline]
pub unsafe fn int_cmp_len_i8() -> i32 { (size_of::<usize>() / size_of::<i8>()) as i32 }

#[inline]
pub unsafe fn str_const_nan_i8() -> *const i8 { c"nan".as_ptr() }

#[inline]
pub unsafe fn str_const_nan_u16() -> *const u16 { (const { &rt::utf16::<4>("nan") }).as_ptr() }

#[inline]
pub unsafe fn str_const_inf_i8() -> *const i8 { c"infinity".as_ptr() }

#[inline]
pub unsafe fn str_const_inf_u16() -> *const u16 { (const { &rt::utf16::<9>("infinity") }).as_ptr() }

#[inline]
pub unsafe fn op_and(lhs: chars_format, rhs: chars_format) -> chars_format { lhs & rhs }

// adjust for deprecated feature macros
#[inline]
pub unsafe fn adjust_for_feature_macros(fmt: chars_format) -> chars_format { fmt }

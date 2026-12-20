// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/formatter_floating_point.h

use crate::imports::{
    to_chars, to_chars_i8_ptr_i8_ptr_f32_chars_format, to_chars_i8_ptr_i8_ptr_f32_chars_format_i32,
    to_chars_i8_ptr_i8_ptr_f64, to_chars_i8_ptr_i8_ptr_f64_chars_format, to_chars_i8_ptr_i8_ptr_f64_chars_format_i32,
    to_chars_i8_ptr_i8_ptr_rtf80, to_chars_i8_ptr_i8_ptr_rtf80_chars_format,
    to_chars_i8_ptr_i8_ptr_rtf80_chars_format_i32,
};
use crate::lib::__charconv::chars_format::{chars_format, chars_format_};
use crate::lib::__charconv::to_chars_integral::__hex_to_upper;
use crate::lib::__format::format_context::format_context;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__format::formatter_integral::{__determine_grouping, __insert_sign_i8_ptr};
use crate::lib::__format::formatter_output::{
    __copy_const_i8_ptr_i8_7c9b, __copy_i8_ptr_i8_i8_51d3, __copy_i8_ptr_i8_i8_fb84, __fill_i8_4a1f, __fill_i8_6e8a,
    __padding_size, __padding_size_result, __write_i8_ptr_i8_3f3f, __write_i8_ptr_i8_a284,
};
use crate::lib::__format::parser_std_format_spec::{
    __fields_floating_point, __parsed_specifications_i8, __parser_i8, __process_parsed_floating_point_i8,
};
use crate::lib::__format::parser_std_format_spec_data::{__alignment_, __sign, __type, __type_};
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__locale_dir::num::numpunct_i8;
use crate::lib::__math::traits::{isfinite, isfinite_f64, isfinite_rtf80, isnan, isnan_f64, isnan_rtf80};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__utility::unreachable::__libcpp_unreachable;
use crate::lib::string::string;
use crate::src::copies::lib::__algorithm::copy_n::copy_n_const_i8_ptr_i32_i8_ptr_0;
use crate::src::copies::lib::__math::traits::{signbit_void, signbit_void_f64};
use crate::test_::shared::copies::lib::__algorithm::find::find_i8_ptr_i8;
use crate::test_::shared::copies::lib::__algorithm::rotate::rotate_i8_ptr;
use crate::test_::shared::copies::lib::__algorithm::transform::transform_i8_ptr_i8_ptr_fn;
use crate::test_::shared::copies::lib::__iterator::back_insert_iterator::back_insert_iterator___output_buffer_i8;
use crate::test_::shared::copies::lib::__iterator::reverse_iterator::{op_eq_2d6a, reverse_iterator___wrap_iter_i8_ptr};
use crate::test_::shared::copies::lib::__locale_dir::locale::use_facet_numpunct_i8;

pub unsafe fn __to_buffer_f64(__first: *mut i8, __last: *mut i8, __value: f64) -> *mut i8 {
    let r = to_chars_i8_ptr_i8_ptr_f64(__first, __last, __value);
    r.ptr
}

pub unsafe fn __to_buffer_f32(__first: *mut i8, __last: *mut i8, __value: f32) -> *mut i8 {
    let r = to_chars(__first, __last, __value);
    r.ptr
}

pub unsafe fn __to_buffer_rtf80(__first: *mut i8, __last: *mut i8, __value: rt::f80) -> *mut i8 {
    let r = to_chars_i8_ptr_i8_ptr_rtf80(__first, __last, rt::same_bytes(__value));
    r.ptr
}

pub unsafe fn __to_buffer_f64_i8_ptr_i8_ptr_f64_chars_format_68(
    __first: *mut i8,
    __last: *mut i8,
    __value: f64,
    __fmt: chars_format,
) -> *mut i8 {
    let r = to_chars_i8_ptr_i8_ptr_f64_chars_format(__first, __last, __value, __fmt);
    r.ptr
}

pub unsafe fn __to_buffer_f32_i8_ptr_i8_ptr_f32_chars_format_68(
    __first: *mut i8,
    __last: *mut i8,
    __value: f32,
    __fmt: chars_format,
) -> *mut i8 {
    let r = to_chars_i8_ptr_i8_ptr_f32_chars_format(__first, __last, __value, __fmt);
    r.ptr
}

pub unsafe fn __to_buffer_rtf80_i8_ptr_i8_ptr_rtf80_chars_format_68(
    __first: *mut i8,
    __last: *mut i8,
    __value: rt::f80,
    __fmt: chars_format,
) -> *mut i8 {
    let r = to_chars_i8_ptr_i8_ptr_rtf80_chars_format(__first, __last, rt::same_bytes(__value), __fmt);
    r.ptr
}

pub unsafe fn __to_buffer_f64_i8_ptr_i8_ptr_f64_chars_format_i32_75(
    __first: *mut i8,
    __last: *mut i8,
    __value: f64,
    __fmt: chars_format,
    __precision: i32,
) -> *mut i8 {
    let r = to_chars_i8_ptr_i8_ptr_f64_chars_format_i32(__first, __last, __value, __fmt, __precision);
    r.ptr
}

pub unsafe fn __to_buffer_f32_i8_ptr_i8_ptr_f32_chars_format_i32_75(
    __first: *mut i8,
    __last: *mut i8,
    __value: f32,
    __fmt: chars_format,
    __precision: i32,
) -> *mut i8 {
    let r = to_chars_i8_ptr_i8_ptr_f32_chars_format_i32(__first, __last, __value, __fmt, __precision);
    r.ptr
}

pub unsafe fn __to_buffer_rtf80_i8_ptr_i8_ptr_rtf80_chars_format_i32_75(
    __first: *mut i8,
    __last: *mut i8,
    __value: rt::f80,
    __fmt: chars_format,
    __precision: i32,
) -> *mut i8 {
    let r = to_chars_i8_ptr_i8_ptr_rtf80_chars_format_i32(__first, __last, rt::same_bytes(__value), __fmt, __precision);
    r.ptr
}

#[inline]
pub unsafe fn __float_buffer_size_f64(__precision: i32) -> usize {
    (4 + __traits_f64::__max_integral).wrapping_add(__precision).wrapping_add(__traits_f64::__max_fractional_value)
        as usize
}

#[inline]
pub unsafe fn __float_buffer_size_f32(__precision: i32) -> usize {
    (4 + __traits_f32::__max_integral).wrapping_add(__precision).wrapping_add(__traits_f32::__max_fractional_value)
        as usize
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_f32 {
    pub _empty: u8,
}

impl __traits_f32 {
    pub const __max_integral: i32 = 38;

    pub const __max_fractional: i32 = 149;

    pub const __max_fractional_value: i32 = 3;

    pub const __stack_buffer_size: usize = 256;

    pub const __hex_precision_digits: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __traits_f64 {
    pub _empty: u8,
}

impl __traits_f64 {
    pub const __max_integral: i32 = 308;

    pub const __max_fractional: i32 = 1074;

    pub const __max_fractional_value: i32 = 4;

    pub const __stack_buffer_size: usize = 1024;

    pub const __hex_precision_digits: i32 = 4;
}

// Helper class to store the conversion buffer.
//
// Depending on the maximum size required for a value, the buffer is allocated
// on the stack or the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __float_buffer_f64 {
    pub __precision_: i32,
    pub __num_trailing_zeros_: i32,
    pub __size_: usize,
    pub __begin_: *mut i8,
    pub __buffer_: [i8; 1024],
}

impl rt::Destroy for __float_buffer_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __float_buffer_f64) { __float_buffer_f64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __float_buffer_f32 {
    pub __precision_: i32,
    pub __num_trailing_zeros_: i32,
    pub __size_: usize,
    pub __begin_: *mut i8,
    pub __buffer_: [i8; 256],
}

impl rt::Destroy for __float_buffer_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __float_buffer_f32) { __float_buffer_f32::dtor(this) }
}

impl __float_buffer_f64 {
    // TODO FMT Improve this constructor to do a better estimate.
    // When using a scientific formatting with a precision of 6 a stack buffer
    // will always suffice. At the moment that isn't important since floats and
    // doubles use a stack buffer, unless the precision used in the format string
    // is large.
    // When supporting long doubles the __max_integral part becomes 4932 which
    // may be too much for some platforms. For these cases a better estimate is
    // required.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __precision: i32) {
        (*this).__precision_ = if __precision != -1 { __precision } else { __traits_f64::__max_fractional };
        (*this).__num_trailing_zeros_ = 0;
        // When the precision is larger than _Traits::__max_fractional the digits in
        // the range (_Traits::__max_fractional, precision] will contain the value
        // zero. There's no need to request to_chars to write these zeros:
        // - When the value is large a temporary heap buffer needs to be allocated.
        // - When to_chars writes the values they need to be "copied" to the output:
        //   - char: std::fill on the output iterator is faster than std::copy.
        //   - wchar_t: same argument as char, but additional std::copy won't work.
        //     The input is always a char buffer, so every char in the buffer needs
        //     to be converted from a char to a wchar_t.
        if (*this).__precision_ > __traits_f64::__max_fractional {
            (*this).__num_trailing_zeros_ = (*this).__precision_.wrapping_sub(__traits_f64::__max_fractional);
            (*this).__precision_ = __traits_f64::__max_fractional;
        }
        (*this).__size_ = __float_buffer_size_f64((*this).__precision_);
        if (*this).__size_ > __traits_f64::__stack_buffer_size {
            // The allocated buffer's contents don't need initialization.
            (*this).__begin_ = allocator_i8::__Cr_allocate_usize_c8ef6(&mut rt::zeroed!(allocator_i8), (*this).__size_);
        } else {
            (*this).__begin_ = &raw mut (*this).__buffer_ as *mut i8;
        }
    }
}

impl __float_buffer_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __precision: i32) {
        (*this).__precision_ = if __precision != -1 { __precision } else { __traits_f32::__max_fractional };
        (*this).__num_trailing_zeros_ = 0;
        // When the precision is larger than _Traits::__max_fractional the digits in
        // the range (_Traits::__max_fractional, precision] will contain the value
        // zero. There's no need to request to_chars to write these zeros:
        // - When the value is large a temporary heap buffer needs to be allocated.
        // - When to_chars writes the values they need to be "copied" to the output:
        //   - char: std::fill on the output iterator is faster than std::copy.
        //   - wchar_t: same argument as char, but additional std::copy won't work.
        //     The input is always a char buffer, so every char in the buffer needs
        //     to be converted from a char to a wchar_t.
        if (*this).__precision_ > __traits_f32::__max_fractional {
            (*this).__num_trailing_zeros_ = (*this).__precision_.wrapping_sub(__traits_f32::__max_fractional);
            (*this).__precision_ = __traits_f32::__max_fractional;
        }
        (*this).__size_ = __float_buffer_size_f32((*this).__precision_);
        if (*this).__size_ > __traits_f32::__stack_buffer_size {
            // The allocated buffer's contents don't need initialization.
            (*this).__begin_ = allocator_i8::__Cr_allocate_usize_c8ef6(&mut rt::zeroed!(allocator_i8), (*this).__size_);
        } else {
            (*this).__begin_ = &raw mut (*this).__buffer_ as *mut i8;
        }
    }
}

impl __float_buffer_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__size_ > __traits_f64::__stack_buffer_size {
            allocator_i8::__Cr_deallocate_i8_ptr_usize_6dfd0(
                &mut rt::zeroed!(allocator_i8),
                (*this).__begin_,
                (*this).__size_,
            );
        }
    }
}

impl __float_buffer_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__size_ > __traits_f32::__stack_buffer_size {
            allocator_i8::__Cr_deallocate_i8_ptr_usize_6dfd0(
                &mut rt::zeroed!(allocator_i8),
                (*this).__begin_,
                (*this).__size_,
            );
        }
    }
}

impl __float_buffer_f64 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut i8 { (*this).__begin_ }
}

impl __float_buffer_f32 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut i8 { (*this).__begin_ }
}

impl __float_buffer_f64 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut i8 { (*this).__begin_.add((*this).__size_) }
}

impl __float_buffer_f32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut i8 { (*this).__begin_.add((*this).__size_) }
}

impl __float_buffer_f64 {
    #[inline]
    pub unsafe fn __precision(this: *const Self) -> i32 { (*this).__precision_ }
}

impl __float_buffer_f32 {
    #[inline]
    pub unsafe fn __precision(this: *const Self) -> i32 { (*this).__precision_ }
}

impl __float_buffer_f64 {
    #[inline]
    pub unsafe fn __num_trailing_zeros(this: *const Self) -> i32 { (*this).__num_trailing_zeros_ }
}

impl __float_buffer_f32 {
    #[inline]
    pub unsafe fn __num_trailing_zeros(this: *const Self) -> i32 { (*this).__num_trailing_zeros_ }
}

impl __float_buffer_f64 {
    #[inline]
    pub unsafe fn __remove_trailing_zeros(this: *mut Self) { (*this).__num_trailing_zeros_ = 0; }
}

impl __float_buffer_f32 {
    #[inline]
    pub unsafe fn __remove_trailing_zeros(this: *mut Self) { (*this).__num_trailing_zeros_ = 0; }
}

impl __float_buffer_f64 {
    #[inline]
    pub unsafe fn __add_trailing_zeros(this: *mut Self, __zeros: i32) {
        (*this).__num_trailing_zeros_ = (*this).__num_trailing_zeros_.wrapping_add(__zeros);
    }
}

impl __float_buffer_f32 {
    #[inline]
    pub unsafe fn __add_trailing_zeros(this: *mut Self, __zeros: i32) {
        (*this).__num_trailing_zeros_ = (*this).__num_trailing_zeros_.wrapping_add(__zeros);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __float_result {
    // Points at the beginning of the integral part in the buffer.
    //
    // When there's no sign character this points at the start of the buffer.
    pub __integral: *mut i8,
    // Points at the radix point, when not present it's the same as \ref __last.
    pub __radix_point: *mut i8,
    // Points at the exponent character, when not present it's the same as \ref __last.
    pub __exponent: *mut i8,
    // Points beyond the last written element in the buffer.
    pub __last: *mut i8,
}

// Finds the position of the exponent character 'e' at the end of the buffer.
//
// Assuming there is an exponent the input will terminate with
// eSdd and eSdddd (S = sign, d = digit)
//
// \returns a pointer to the exponent or __last when not found.
#[inline]
pub unsafe fn __find_exponent(mut __first: *mut i8, __last: *mut i8) -> *mut i8 {
    let size: isize = rt::ptr_diff(__last, __first);
    if size >= 4 {
        __first = __last.offset(size.min(6).wrapping_neg());
        while __first != __last.sub(3) {
            if *__first as u8 == b'e' {
                return __first;
            }
            __first = __first.add(1);
        }
    }
    __last
}

pub unsafe fn __format_buffer_default_f64_f64(
    __buffer: *const __float_buffer_f64,
    __value: f64,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_f64(__integral, __float_buffer_f64::end(__buffer), __value);
    result.__exponent = __find_exponent(result.__integral, result.__last);
    // Constrains:
    // - There's at least one decimal digit before the radix point.
    // - The radix point, when present, is placed before the exponent.
    result.__radix_point = find_i8_ptr_i8(result.__integral.add(1), result.__exponent, b'.' as i8);
    // When the radix point isn't found its position is the exponent instead of
    // __result.__last.
    if result.__radix_point == result.__exponent {
        result.__radix_point = result.__last;
    }
    result
}

pub unsafe fn __format_buffer_default_f64_rtf80(
    __buffer: *const __float_buffer_f64,
    __value: rt::f80,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_rtf80(__integral, __float_buffer_f64::end(__buffer), __value);
    result.__exponent = __find_exponent(result.__integral, result.__last);
    // Constrains:
    // - There's at least one decimal digit before the radix point.
    // - The radix point, when present, is placed before the exponent.
    result.__radix_point = find_i8_ptr_i8(result.__integral.add(1), result.__exponent, b'.' as i8);
    // When the radix point isn't found its position is the exponent instead of
    // __result.__last.
    if result.__radix_point == result.__exponent {
        result.__radix_point = result.__last;
    }
    result
}

pub unsafe fn __format_buffer_default_f32_f32(
    __buffer: *const __float_buffer_f32,
    __value: f32,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_f32(__integral, __float_buffer_f32::end(__buffer), __value);
    result.__exponent = __find_exponent(result.__integral, result.__last);
    // Constrains:
    // - There's at least one decimal digit before the radix point.
    // - The radix point, when present, is placed before the exponent.
    result.__radix_point = find_i8_ptr_i8(result.__integral.add(1), result.__exponent, b'.' as i8);
    // When the radix point isn't found its position is the exponent instead of
    // __result.__last.
    if result.__radix_point == result.__exponent {
        result.__radix_point = result.__last;
    }
    result
}

pub unsafe fn __format_buffer_hexadecimal_lower_case_f64_f64(
    __buffer: *const __float_buffer_f64,
    __value: f64,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    if __precision == -1 {
        result.__last = __to_buffer_f64_i8_ptr_i8_ptr_f64_chars_format_68(
            __integral,
            __float_buffer_f64::end(__buffer),
            __value,
            chars_format_::hex,
        );
    } else {
        result.__last = __to_buffer_f64_i8_ptr_i8_ptr_f64_chars_format_i32_75(
            __integral,
            __float_buffer_f64::end(__buffer),
            __value,
            chars_format_::hex,
            __precision,
        );
    }
    // H = one or more hex-digits
    // S = sign
    // D = one or more decimal-digits
    // When the fractional part is zero and no precision the output is 0p+0
    // else the output is                                              0.HpSD
    // So testing the second position can differentiate between these two cases.
    let mut first: *mut i8 = __integral.add(1);
    if *first as u8 == b'.' {
        result.__radix_point = first;
        // One digit is the minimum
        // 0.hpSd
        //       ^-- last
        //     ^---- integral = end of search
        // ^-------- start of search
        // 0123456
        //
        // Four digits is the maximum
        // 0.hpSdddd
        //          ^-- last
        //        ^---- integral = end of search
        //    ^-------- start of search
        // 0123456789
        let last: *mut i8 = result.__last.sub(2);
        first = last.offset((__traits_f64::__hex_precision_digits as isize).wrapping_neg());
        result.__exponent = find_i8_ptr_i8(first, last, b'p' as i8);
    } else {
        result.__radix_point = result.__last;
        result.__exponent = first;
    }
    result
}

pub unsafe fn __format_buffer_hexadecimal_lower_case_f64_rtf80(
    __buffer: *const __float_buffer_f64,
    __value: rt::f80,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    if __precision == -1 {
        result.__last = __to_buffer_rtf80_i8_ptr_i8_ptr_rtf80_chars_format_68(
            __integral,
            __float_buffer_f64::end(__buffer),
            __value,
            chars_format_::hex,
        );
    } else {
        result.__last = __to_buffer_rtf80_i8_ptr_i8_ptr_rtf80_chars_format_i32_75(
            __integral,
            __float_buffer_f64::end(__buffer),
            __value,
            chars_format_::hex,
            __precision,
        );
    }
    // H = one or more hex-digits
    // S = sign
    // D = one or more decimal-digits
    // When the fractional part is zero and no precision the output is 0p+0
    // else the output is                                              0.HpSD
    // So testing the second position can differentiate between these two cases.
    let mut first: *mut i8 = __integral.add(1);
    if *first as u8 == b'.' {
        result.__radix_point = first;
        // One digit is the minimum
        // 0.hpSd
        //       ^-- last
        //     ^---- integral = end of search
        // ^-------- start of search
        // 0123456
        //
        // Four digits is the maximum
        // 0.hpSdddd
        //          ^-- last
        //        ^---- integral = end of search
        //    ^-------- start of search
        // 0123456789
        let last: *mut i8 = result.__last.sub(2);
        first = last.offset((__traits_f64::__hex_precision_digits as isize).wrapping_neg());
        result.__exponent = find_i8_ptr_i8(first, last, b'p' as i8);
    } else {
        result.__radix_point = result.__last;
        result.__exponent = first;
    }
    result
}

pub unsafe fn __format_buffer_hexadecimal_lower_case_f32_f32(
    __buffer: *const __float_buffer_f32,
    __value: f32,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    if __precision == -1 {
        result.__last = __to_buffer_f32_i8_ptr_i8_ptr_f32_chars_format_68(
            __integral,
            __float_buffer_f32::end(__buffer),
            __value,
            chars_format_::hex,
        );
    } else {
        result.__last = __to_buffer_f32_i8_ptr_i8_ptr_f32_chars_format_i32_75(
            __integral,
            __float_buffer_f32::end(__buffer),
            __value,
            chars_format_::hex,
            __precision,
        );
    }
    // H = one or more hex-digits
    // S = sign
    // D = one or more decimal-digits
    // When the fractional part is zero and no precision the output is 0p+0
    // else the output is                                              0.HpSD
    // So testing the second position can differentiate between these two cases.
    let mut first: *mut i8 = __integral.add(1);
    if *first as u8 == b'.' {
        result.__radix_point = first;
        // One digit is the minimum
        // 0.hpSd
        //       ^-- last
        //     ^---- integral = end of search
        // ^-------- start of search
        // 0123456
        //
        // Four digits is the maximum
        // 0.hpSdddd
        //          ^-- last
        //        ^---- integral = end of search
        //    ^-------- start of search
        // 0123456789
        let last: *mut i8 = result.__last.sub(2);
        first = last.offset((__traits_f32::__hex_precision_digits as isize).wrapping_neg());
        result.__exponent = find_i8_ptr_i8(first, last, b'p' as i8);
    } else {
        result.__radix_point = result.__last;
        result.__exponent = first;
    }
    result
}

pub unsafe fn __format_buffer_hexadecimal_upper_case_f64_f64(
    __buffer: *const __float_buffer_f64,
    __value: f64,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let result = __format_buffer_hexadecimal_lower_case_f64_f64(__buffer, __value, __precision, __integral);
    transform_i8_ptr_i8_ptr_fn(result.__integral, result.__exponent, result.__integral, Some(__hex_to_upper));
    *result.__exponent = b'P' as i8;
    result
}

pub unsafe fn __format_buffer_hexadecimal_upper_case_f64_rtf80(
    __buffer: *const __float_buffer_f64,
    __value: rt::f80,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let result = __format_buffer_hexadecimal_lower_case_f64_rtf80(__buffer, __value, __precision, __integral);
    transform_i8_ptr_i8_ptr_fn(result.__integral, result.__exponent, result.__integral, Some(__hex_to_upper));
    *result.__exponent = b'P' as i8;
    result
}

pub unsafe fn __format_buffer_hexadecimal_upper_case_f32_f32(
    __buffer: *const __float_buffer_f32,
    __value: f32,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let result = __format_buffer_hexadecimal_lower_case_f32_f32(__buffer, __value, __precision, __integral);
    transform_i8_ptr_i8_ptr_fn(result.__integral, result.__exponent, result.__integral, Some(__hex_to_upper));
    *result.__exponent = b'P' as i8;
    result
}

pub unsafe fn __format_buffer_scientific_lower_case_f64_f64(
    __buffer: *const __float_buffer_f64,
    __value: f64,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_f64_i8_ptr_i8_ptr_f64_chars_format_i32_75(
        __integral,
        __float_buffer_f64::end(__buffer),
        __value,
        chars_format_::scientific,
        __precision,
    );
    let first: *mut i8 = __integral.add(1);
    if *first as u8 == b'.' {
        result.__radix_point = first;
        result.__exponent = __find_exponent(first.add(1), result.__last);
    } else {
        result.__radix_point = result.__last;
        result.__exponent = first;
    }
    // clang-format on
    result
}

pub unsafe fn __format_buffer_scientific_lower_case_f64_rtf80(
    __buffer: *const __float_buffer_f64,
    __value: rt::f80,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_rtf80_i8_ptr_i8_ptr_rtf80_chars_format_i32_75(
        __integral,
        __float_buffer_f64::end(__buffer),
        __value,
        chars_format_::scientific,
        __precision,
    );
    let first: *mut i8 = __integral.add(1);
    if *first as u8 == b'.' {
        result.__radix_point = first;
        result.__exponent = __find_exponent(first.add(1), result.__last);
    } else {
        result.__radix_point = result.__last;
        result.__exponent = first;
    }
    // clang-format on
    result
}

pub unsafe fn __format_buffer_scientific_lower_case_f32_f32(
    __buffer: *const __float_buffer_f32,
    __value: f32,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_f32_i8_ptr_i8_ptr_f32_chars_format_i32_75(
        __integral,
        __float_buffer_f32::end(__buffer),
        __value,
        chars_format_::scientific,
        __precision,
    );
    let first: *mut i8 = __integral.add(1);
    if *first as u8 == b'.' {
        result.__radix_point = first;
        result.__exponent = __find_exponent(first.add(1), result.__last);
    } else {
        result.__radix_point = result.__last;
        result.__exponent = first;
    }
    // clang-format on
    result
}

pub unsafe fn __format_buffer_scientific_upper_case_f64_f64(
    __buffer: *const __float_buffer_f64,
    __value: f64,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let result = __format_buffer_scientific_lower_case_f64_f64(__buffer, __value, __precision, __integral);
    *result.__exponent = b'E' as i8;
    result
}

pub unsafe fn __format_buffer_scientific_upper_case_f64_rtf80(
    __buffer: *const __float_buffer_f64,
    __value: rt::f80,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let result = __format_buffer_scientific_lower_case_f64_rtf80(__buffer, __value, __precision, __integral);
    *result.__exponent = b'E' as i8;
    result
}

pub unsafe fn __format_buffer_scientific_upper_case_f32_f32(
    __buffer: *const __float_buffer_f32,
    __value: f32,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let result = __format_buffer_scientific_lower_case_f32_f32(__buffer, __value, __precision, __integral);
    *result.__exponent = b'E' as i8;
    result
}

pub unsafe fn __format_buffer_fixed_f64_f64(
    __buffer: *const __float_buffer_f64,
    __value: f64,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_f64_i8_ptr_i8_ptr_f64_chars_format_i32_75(
        __integral,
        __float_buffer_f64::end(__buffer),
        __value,
        chars_format_::fixed,
        __precision,
    );
    // When there's no precision there's no radix point.
    // Else the radix point is placed at __precision + 1 from the end.
    // By converting __precision to a bool the subtraction can be done
    // unconditionally.
    result.__radix_point =
        result.__last.offset((__precision.wrapping_add((__precision != 0) as i32) as isize).wrapping_neg());
    result.__exponent = result.__last;
    // clang-format on
    result
}

pub unsafe fn __format_buffer_fixed_f64_rtf80(
    __buffer: *const __float_buffer_f64,
    __value: rt::f80,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_rtf80_i8_ptr_i8_ptr_rtf80_chars_format_i32_75(
        __integral,
        __float_buffer_f64::end(__buffer),
        __value,
        chars_format_::fixed,
        __precision,
    );
    // When there's no precision there's no radix point.
    // Else the radix point is placed at __precision + 1 from the end.
    // By converting __precision to a bool the subtraction can be done
    // unconditionally.
    result.__radix_point =
        result.__last.offset((__precision.wrapping_add((__precision != 0) as i32) as isize).wrapping_neg());
    result.__exponent = result.__last;
    // clang-format on
    result
}

pub unsafe fn __format_buffer_fixed_f32_f32(
    __buffer: *const __float_buffer_f32,
    __value: f32,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_f32_i8_ptr_i8_ptr_f32_chars_format_i32_75(
        __integral,
        __float_buffer_f32::end(__buffer),
        __value,
        chars_format_::fixed,
        __precision,
    );
    // When there's no precision there's no radix point.
    // Else the radix point is placed at __precision + 1 from the end.
    // By converting __precision to a bool the subtraction can be done
    // unconditionally.
    result.__radix_point =
        result.__last.offset((__precision.wrapping_add((__precision != 0) as i32) as isize).wrapping_neg());
    result.__exponent = result.__last;
    // clang-format on
    result
}

pub unsafe fn __format_buffer_general_lower_case_f64_f64(
    __buffer: *mut __float_buffer_f64,
    __value: f64,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    __float_buffer_f64::__remove_trailing_zeros(__buffer);
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_f64_i8_ptr_i8_ptr_f64_chars_format_i32_75(
        __integral,
        __float_buffer_f64::end(__buffer),
        __value,
        chars_format_::general,
        __precision,
    );
    let first: *mut i8 = __integral.add(1);
    if first == result.__last {
        result.__radix_point = result.__last;
        result.__exponent = result.__last;
    } else {
        result.__exponent = __find_exponent(first, result.__last);
        if result.__exponent != result.__last {
            // In scientific mode if there's a radix point it will always be after
            // the first digit. (This is the position __first points at).
            result.__radix_point = if *first as u8 == b'.' { first } else { result.__last };
        } else {
            // In fixed mode the algorithm truncates trailing spaces and possibly the
            // radix point. There's no good guess for the position of the radix point
            // therefore scan the output after the first digit.
            result.__radix_point = find_i8_ptr_i8(first, result.__last, b'.' as i8);
        }
    }
    result
}

pub unsafe fn __format_buffer_general_lower_case_f64_rtf80(
    __buffer: *mut __float_buffer_f64,
    __value: rt::f80,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    __float_buffer_f64::__remove_trailing_zeros(__buffer);
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_rtf80_i8_ptr_i8_ptr_rtf80_chars_format_i32_75(
        __integral,
        __float_buffer_f64::end(__buffer),
        __value,
        chars_format_::general,
        __precision,
    );
    let first: *mut i8 = __integral.add(1);
    if first == result.__last {
        result.__radix_point = result.__last;
        result.__exponent = result.__last;
    } else {
        result.__exponent = __find_exponent(first, result.__last);
        if result.__exponent != result.__last {
            // In scientific mode if there's a radix point it will always be after
            // the first digit. (This is the position __first points at).
            result.__radix_point = if *first as u8 == b'.' { first } else { result.__last };
        } else {
            // In fixed mode the algorithm truncates trailing spaces and possibly the
            // radix point. There's no good guess for the position of the radix point
            // therefore scan the output after the first digit.
            result.__radix_point = find_i8_ptr_i8(first, result.__last, b'.' as i8);
        }
    }
    result
}

pub unsafe fn __format_buffer_general_lower_case_f32_f32(
    __buffer: *mut __float_buffer_f32,
    __value: f32,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    __float_buffer_f32::__remove_trailing_zeros(__buffer);
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = __to_buffer_f32_i8_ptr_i8_ptr_f32_chars_format_i32_75(
        __integral,
        __float_buffer_f32::end(__buffer),
        __value,
        chars_format_::general,
        __precision,
    );
    let first: *mut i8 = __integral.add(1);
    if first == result.__last {
        result.__radix_point = result.__last;
        result.__exponent = result.__last;
    } else {
        result.__exponent = __find_exponent(first, result.__last);
        if result.__exponent != result.__last {
            // In scientific mode if there's a radix point it will always be after
            // the first digit. (This is the position __first points at).
            result.__radix_point = if *first as u8 == b'.' { first } else { result.__last };
        } else {
            // In fixed mode the algorithm truncates trailing spaces and possibly the
            // radix point. There's no good guess for the position of the radix point
            // therefore scan the output after the first digit.
            result.__radix_point = find_i8_ptr_i8(first, result.__last, b'.' as i8);
        }
    }
    result
}

pub unsafe fn __format_buffer_general_upper_case_f64_f64(
    __buffer: *mut __float_buffer_f64,
    __value: f64,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let result = __format_buffer_general_lower_case_f64_f64(__buffer, __value, __precision, __integral);
    if result.__exponent != result.__last {
        *result.__exponent = b'E' as i8;
    }
    result
}

pub unsafe fn __format_buffer_general_upper_case_f64_rtf80(
    __buffer: *mut __float_buffer_f64,
    __value: rt::f80,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let result = __format_buffer_general_lower_case_f64_rtf80(__buffer, __value, __precision, __integral);
    if result.__exponent != result.__last {
        *result.__exponent = b'E' as i8;
    }
    result
}

pub unsafe fn __format_buffer_general_upper_case_f32_f32(
    __buffer: *mut __float_buffer_f32,
    __value: f32,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result {
    let result = __format_buffer_general_lower_case_f32_f32(__buffer, __value, __precision, __integral);
    if result.__exponent != result.__last {
        *result.__exponent = b'E' as i8;
    }
    result
}

// Fills the buffer with the data based on the requested formatting.
//
// This function, when needed, turns the characters to upper case and
// determines the "interesting" locations which are returned to the caller.
//
// This means the caller never has to convert the contents of the buffer to
// upper case or search for radix points and the location of the exponent.
// This gives a bit of overhead. The original code didn't do that, but due
// to the number of possible additional work needed to turn this number to
// the proper output the code was littered with tests for upper cases and
// searches for radix points and exponents.
// - When a precision larger than the type's precision is selected
//   additional zero characters need to be written before the exponent.
// - alternate form needs to add a radix point when not present.
// - localization needs to do grouping in the integral part.
pub unsafe fn __format_buffer_f64_f64(
    __buffer: *mut __float_buffer_f64,
    __value: f64,
    __negative: bool,
    __has_precision: bool,
    __sign: __sign,
    __type: __type,
) -> __float_result {
    let first = __insert_sign_i8_ptr(__float_buffer_f64::begin(__buffer), __negative, __sign);
    match __type {
        __type_::__default => {
            if __has_precision {
                __format_buffer_general_lower_case_f64_f64(
                    __buffer,
                    __value,
                    __float_buffer_f64::__precision(__buffer),
                    first,
                )
            } else {
                __format_buffer_default_f64_f64(__buffer, __value, first)
            }
        }
        __type_::__hexfloat_lower_case => __format_buffer_hexadecimal_lower_case_f64_f64(
            __buffer,
            __value,
            if __has_precision { __float_buffer_f64::__precision(__buffer) } else { -1 },
            first,
        ),
        __type_::__hexfloat_upper_case => __format_buffer_hexadecimal_upper_case_f64_f64(
            __buffer,
            __value,
            if __has_precision { __float_buffer_f64::__precision(__buffer) } else { -1 },
            first,
        ),
        __type_::__scientific_lower_case => __format_buffer_scientific_lower_case_f64_f64(
            __buffer,
            __value,
            __float_buffer_f64::__precision(__buffer),
            first,
        ),
        __type_::__scientific_upper_case => __format_buffer_scientific_upper_case_f64_f64(
            __buffer,
            __value,
            __float_buffer_f64::__precision(__buffer),
            first,
        ),
        __type_::__fixed_lower_case | __type_::__fixed_upper_case => {
            __format_buffer_fixed_f64_f64(__buffer, __value, __float_buffer_f64::__precision(__buffer), first)
        }
        __type_::__general_lower_case => __format_buffer_general_lower_case_f64_f64(
            __buffer,
            __value,
            __float_buffer_f64::__precision(__buffer),
            first,
        ),
        __type_::__general_upper_case => __format_buffer_general_upper_case_f64_f64(
            __buffer,
            __value,
            __float_buffer_f64::__precision(__buffer),
            first,
        ),
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_buffer_f64_rtf80(
    __buffer: *mut __float_buffer_f64,
    __value: rt::f80,
    __negative: bool,
    __has_precision: bool,
    __sign: __sign,
    __type: __type,
) -> __float_result {
    let first = __insert_sign_i8_ptr(__float_buffer_f64::begin(__buffer), __negative, __sign);
    match __type {
        __type_::__default => {
            if __has_precision {
                __format_buffer_general_lower_case_f64_rtf80(
                    __buffer,
                    __value,
                    __float_buffer_f64::__precision(__buffer),
                    first,
                )
            } else {
                __format_buffer_default_f64_rtf80(__buffer, __value, first)
            }
        }
        __type_::__hexfloat_lower_case => __format_buffer_hexadecimal_lower_case_f64_rtf80(
            __buffer,
            __value,
            if __has_precision { __float_buffer_f64::__precision(__buffer) } else { -1 },
            first,
        ),
        __type_::__hexfloat_upper_case => __format_buffer_hexadecimal_upper_case_f64_rtf80(
            __buffer,
            __value,
            if __has_precision { __float_buffer_f64::__precision(__buffer) } else { -1 },
            first,
        ),
        __type_::__scientific_lower_case => __format_buffer_scientific_lower_case_f64_rtf80(
            __buffer,
            __value,
            __float_buffer_f64::__precision(__buffer),
            first,
        ),
        __type_::__scientific_upper_case => __format_buffer_scientific_upper_case_f64_rtf80(
            __buffer,
            __value,
            __float_buffer_f64::__precision(__buffer),
            first,
        ),
        __type_::__fixed_lower_case | __type_::__fixed_upper_case => {
            __format_buffer_fixed_f64_rtf80(__buffer, __value, __float_buffer_f64::__precision(__buffer), first)
        }
        __type_::__general_lower_case => __format_buffer_general_lower_case_f64_rtf80(
            __buffer,
            __value,
            __float_buffer_f64::__precision(__buffer),
            first,
        ),
        __type_::__general_upper_case => __format_buffer_general_upper_case_f64_rtf80(
            __buffer,
            __value,
            __float_buffer_f64::__precision(__buffer),
            first,
        ),
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_buffer_f32_f32(
    __buffer: *mut __float_buffer_f32,
    __value: f32,
    __negative: bool,
    __has_precision: bool,
    __sign: __sign,
    __type: __type,
) -> __float_result {
    let first = __insert_sign_i8_ptr(__float_buffer_f32::begin(__buffer), __negative, __sign);
    match __type {
        __type_::__default => {
            if __has_precision {
                __format_buffer_general_lower_case_f32_f32(
                    __buffer,
                    __value,
                    __float_buffer_f32::__precision(__buffer),
                    first,
                )
            } else {
                __format_buffer_default_f32_f32(__buffer, __value, first)
            }
        }
        __type_::__hexfloat_lower_case => __format_buffer_hexadecimal_lower_case_f32_f32(
            __buffer,
            __value,
            if __has_precision { __float_buffer_f32::__precision(__buffer) } else { -1 },
            first,
        ),
        __type_::__hexfloat_upper_case => __format_buffer_hexadecimal_upper_case_f32_f32(
            __buffer,
            __value,
            if __has_precision { __float_buffer_f32::__precision(__buffer) } else { -1 },
            first,
        ),
        __type_::__scientific_lower_case => __format_buffer_scientific_lower_case_f32_f32(
            __buffer,
            __value,
            __float_buffer_f32::__precision(__buffer),
            first,
        ),
        __type_::__scientific_upper_case => __format_buffer_scientific_upper_case_f32_f32(
            __buffer,
            __value,
            __float_buffer_f32::__precision(__buffer),
            first,
        ),
        __type_::__fixed_lower_case | __type_::__fixed_upper_case => {
            __format_buffer_fixed_f32_f32(__buffer, __value, __float_buffer_f32::__precision(__buffer), first)
        }
        __type_::__general_lower_case => __format_buffer_general_lower_case_f32_f32(
            __buffer,
            __value,
            __float_buffer_f32::__precision(__buffer),
            first,
        ),
        __type_::__general_upper_case => __format_buffer_general_upper_case_f32_f32(
            __buffer,
            __value,
            __float_buffer_f32::__precision(__buffer),
            first,
        ),
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_locale_specific_form_1f94(
    mut __out_it: back_insert_iterator___output_buffer_i8,
    __buffer: *const __float_buffer_f64,
    __result: *const __float_result,
    __loc: *mut locale,
    mut __specs: __parsed_specifications_i8,
) -> back_insert_iterator___output_buffer_i8 {
    let np: *const numpunct_i8 = use_facet_numpunct_i8(__loc);
    let mut grouping = rt::room!(string);
    numpunct_i8::grouping(&raw mut grouping, np);
    let ___grouping = rt::guard(&raw mut grouping);
    let mut first = (*__result).__integral;
    // When no radix point or exponent are present __last will be __result.__last.
    let last: *mut i8 = rt::min((*__result).__radix_point, (*__result).__exponent);
    let digits: isize = rt::ptr_diff(last, first);
    if !string::empty(&raw const grouping) {
        if digits <= *string::op_index(&raw mut grouping, 0) as isize {
            string::clear(&raw mut grouping);
        } else {
            {
                rt::temp!(t_1, string);
                __determine_grouping(t_1.p(), digits, &raw const grouping);
                string::__Cr_op_assign_string_ref_7549b(&raw mut grouping, t_1.live());
            }
        }
    }
    let size = (rt::ptr_diff((*__result).__last, __float_buffer_f64::begin(__buffer))
        .wrapping_add(__float_buffer_f64::__num_trailing_zeros(__buffer) as isize) as usize)
        .wrapping_add(string::size(&raw const grouping))
        .wrapping_sub(!string::empty(&raw const grouping) as usize) as isize;
    let mut padding = __padding_size_result { __before_: 0, __after_: 0 };
    let zero_padding: bool = __specs.__alignment_() == __alignment_::__zero_padding;
    if size < __specs.__width_ as isize {
        if zero_padding {
            __specs.set___alignment_(__alignment_::__right);
            __specs.__fill_.__data[0] = b'0' as i8;
        }
        padding = __padding_size(size as usize, __specs.__width_ as usize, __specs.__alignment_());
    }
    // sign and (zero padding or alignment)
    if zero_padding && first != __float_buffer_f64::begin(__buffer) {
        back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_af69e(
            back_insert_iterator___output_buffer_i8::op_deref(
                &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut __out_it, 0),
            ),
            *__float_buffer_f64::begin(__buffer),
        );
    }
    __out_it = __fill_i8_4a1f(__out_it, padding.__before_, __specs.__fill_);
    if !zero_padding && first != __float_buffer_f64::begin(__buffer) {
        back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_af69e(
            back_insert_iterator___output_buffer_i8::op_deref(
                &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut __out_it, 0),
            ),
            *__float_buffer_f64::begin(__buffer),
        );
    }
    // integral part
    if string::empty(&raw const grouping) {
        __out_it = __copy_i8_ptr_i8_i8_51d3(first, digits as usize, __out_it);
    } else {
        let mut r = string::rbegin(&raw mut grouping);
        let e: reverse_iterator___wrap_iter_i8_ptr = string::rend(&raw mut grouping).op_sub(1);
        let sep = numpunct_i8::thousands_sep(np);
        // The output is divided in small groups of numbers to write:
        // - A group before the first separator.
        // - A separator and a group, repeated for the number of separators.
        // - A group after the last separator.
        // This loop achieves that process by testing the termination condition
        // midway in the loop.
        loop {
            __out_it = __copy_i8_ptr_i8_i8_51d3(first, *r.op_deref() as usize, __out_it);
            first = first.offset(*r.op_deref() as isize);
            if op_eq_2d6a(r, e) {
                break;
            }
            reverse_iterator___wrap_iter_i8_ptr::op_inc(&raw mut r);
            back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_af69e(
                back_insert_iterator___output_buffer_i8::op_deref(
                    &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut __out_it, 0),
                ),
                sep,
            );
        }
    }
    // fractional part
    if (*__result).__radix_point != (*__result).__last {
        let a_4 = numpunct_i8::decimal_point(np);
        back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_4f3fa(
            back_insert_iterator___output_buffer_i8::op_deref(
                &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut __out_it, 0),
            ),
            a_4,
        );
        __out_it = __copy_i8_ptr_i8_i8_fb84((*__result).__radix_point.add(1), (*__result).__exponent, __out_it);
        __out_it = __fill_i8_6e8a(__out_it, __float_buffer_f64::__num_trailing_zeros(__buffer) as usize, b'0' as i8);
    }
    // exponent
    if (*__result).__exponent != (*__result).__last {
        __out_it = __copy_i8_ptr_i8_i8_fb84((*__result).__exponent, (*__result).__last, __out_it);
    }
    // alignment
    __fill_i8_4a1f(__out_it, padding.__after_, __specs.__fill_)
}

pub unsafe fn __format_locale_specific_form_f80c(
    mut __out_it: back_insert_iterator___output_buffer_i8,
    __buffer: *const __float_buffer_f32,
    __result: *const __float_result,
    __loc: *mut locale,
    mut __specs: __parsed_specifications_i8,
) -> back_insert_iterator___output_buffer_i8 {
    let np: *const numpunct_i8 = use_facet_numpunct_i8(__loc);
    let mut grouping = rt::room!(string);
    numpunct_i8::grouping(&raw mut grouping, np);
    let ___grouping = rt::guard(&raw mut grouping);
    let mut first = (*__result).__integral;
    // When no radix point or exponent are present __last will be __result.__last.
    let last: *mut i8 = rt::min((*__result).__radix_point, (*__result).__exponent);
    let digits: isize = rt::ptr_diff(last, first);
    if !string::empty(&raw const grouping) {
        if digits <= *string::op_index(&raw mut grouping, 0) as isize {
            string::clear(&raw mut grouping);
        } else {
            {
                rt::temp!(t_1, string);
                __determine_grouping(t_1.p(), digits, &raw const grouping);
                string::__Cr_op_assign_string_ref_7549b(&raw mut grouping, t_1.live());
            }
        }
    }
    let size = (rt::ptr_diff((*__result).__last, __float_buffer_f32::begin(__buffer))
        .wrapping_add(__float_buffer_f32::__num_trailing_zeros(__buffer) as isize) as usize)
        .wrapping_add(string::size(&raw const grouping))
        .wrapping_sub(!string::empty(&raw const grouping) as usize) as isize;
    let mut padding = __padding_size_result { __before_: 0, __after_: 0 };
    let zero_padding: bool = __specs.__alignment_() == __alignment_::__zero_padding;
    if size < __specs.__width_ as isize {
        if zero_padding {
            __specs.set___alignment_(__alignment_::__right);
            __specs.__fill_.__data[0] = b'0' as i8;
        }
        padding = __padding_size(size as usize, __specs.__width_ as usize, __specs.__alignment_());
    }
    // sign and (zero padding or alignment)
    if zero_padding && first != __float_buffer_f32::begin(__buffer) {
        back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_af69e(
            back_insert_iterator___output_buffer_i8::op_deref(
                &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut __out_it, 0),
            ),
            *__float_buffer_f32::begin(__buffer),
        );
    }
    __out_it = __fill_i8_4a1f(__out_it, padding.__before_, __specs.__fill_);
    if !zero_padding && first != __float_buffer_f32::begin(__buffer) {
        back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_af69e(
            back_insert_iterator___output_buffer_i8::op_deref(
                &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut __out_it, 0),
            ),
            *__float_buffer_f32::begin(__buffer),
        );
    }
    // integral part
    if string::empty(&raw const grouping) {
        __out_it = __copy_i8_ptr_i8_i8_51d3(first, digits as usize, __out_it);
    } else {
        let mut r = string::rbegin(&raw mut grouping);
        let e: reverse_iterator___wrap_iter_i8_ptr = string::rend(&raw mut grouping).op_sub(1);
        let sep = numpunct_i8::thousands_sep(np);
        // The output is divided in small groups of numbers to write:
        // - A group before the first separator.
        // - A separator and a group, repeated for the number of separators.
        // - A group after the last separator.
        // This loop achieves that process by testing the termination condition
        // midway in the loop.
        loop {
            __out_it = __copy_i8_ptr_i8_i8_51d3(first, *r.op_deref() as usize, __out_it);
            first = first.offset(*r.op_deref() as isize);
            if op_eq_2d6a(r, e) {
                break;
            }
            reverse_iterator___wrap_iter_i8_ptr::op_inc(&raw mut r);
            back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_af69e(
                back_insert_iterator___output_buffer_i8::op_deref(
                    &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut __out_it, 0),
                ),
                sep,
            );
        }
    }
    // fractional part
    if (*__result).__radix_point != (*__result).__last {
        let a_4 = numpunct_i8::decimal_point(np);
        back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_4f3fa(
            back_insert_iterator___output_buffer_i8::op_deref(
                &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut __out_it, 0),
            ),
            a_4,
        );
        __out_it = __copy_i8_ptr_i8_i8_fb84((*__result).__radix_point.add(1), (*__result).__exponent, __out_it);
        __out_it = __fill_i8_6e8a(__out_it, __float_buffer_f32::__num_trailing_zeros(__buffer) as usize, b'0' as i8);
    }
    // exponent
    if (*__result).__exponent != (*__result).__last {
        __out_it = __copy_i8_ptr_i8_i8_fb84((*__result).__exponent, (*__result).__last, __out_it);
    }
    // alignment
    __fill_i8_4a1f(__out_it, padding.__after_, __specs.__fill_)
}

pub unsafe fn __format_floating_point_non_finite_6258(
    __out_it: back_insert_iterator___output_buffer_i8,
    mut __specs: __parsed_specifications_i8,
    __negative: bool,
    __isnan: bool,
) -> back_insert_iterator___output_buffer_i8 {
    let mut buffer = rt::room!([i8; 4]);
    let mut last = __insert_sign_i8_ptr(&raw mut buffer as *mut i8, __negative, __specs.__std_.__sign_());
    // to_chars can return inf, infinity, nan, and nan(n-char-sequence).
    // The format library requires inf and nan.
    // All in one expression to avoid dangling references.
    let upper_case: bool = __specs.__std_.__type_ == __type_::__hexfloat_upper_case
        || __specs.__std_.__type_ == __type_::__scientific_upper_case
        || __specs.__std_.__type_ == __type_::__fixed_upper_case
        || __specs.__std_.__type_ == __type_::__general_upper_case;
    last = copy_n_const_i8_ptr_i32_i8_ptr_0(
        c"infnanINFNAN"
            .as_ptr()
            .offset(6i32.wrapping_mul(upper_case as i32).wrapping_add(3i32.wrapping_mul(__isnan as i32)) as isize),
        3,
        last,
    );
    // [format.string.std]/13
    // A zero (0) character preceding the width field pads the field with
    // leading zeros (following any indication of sign or base) to the field
    // width, except when applied to an infinity or NaN.
    if __specs.__alignment_() == __alignment_::__zero_padding {
        __specs.set___alignment_(__alignment_::__right);
    }
    __write_i8_ptr_i8_3f3f(&raw mut buffer as *mut i8, last, __out_it, __specs)
}

// Writes additional zero's for the precision before the exponent.
// This is used when the precision requested in the format string is larger
// than the maximum precision of the floating-point type. These precision
// digits are always 0.
//
// \param __exponent           The location of the exponent character.
// \param __num_trailing_zeros The number of 0's to write before the exponent
//                             character.
pub unsafe fn __write_using_trailing_zeros_i8_i8_53db(
    __first: *const i8,
    __last: *const i8,
    mut __out_it: back_insert_iterator___output_buffer_i8,
    __specs: __parsed_specifications_i8,
    __size: usize,
    __exponent: *const i8,
    __num_trailing_zeros: usize,
) -> back_insert_iterator___output_buffer_i8 {
    let padding =
        __padding_size(__size.wrapping_add(__num_trailing_zeros), __specs.__width_ as usize, __specs.__alignment_());
    __out_it = __fill_i8_4a1f(__out_it, padding.__before_, __specs.__fill_);
    __out_it = __copy_const_i8_ptr_i8_7c9b(__first, __exponent, __out_it);
    __out_it = __fill_i8_6e8a(__out_it, __num_trailing_zeros, b'0' as i8);
    __out_it = __copy_const_i8_ptr_i8_7c9b(__exponent, __last, __out_it);
    __fill_i8_4a1f(__out_it, padding.__after_, __specs.__fill_)
}

pub unsafe fn __format_floating_point_f64_i8_format_context(
    mut __value: f64,
    __ctx: *mut format_context,
    mut __specs: __parsed_specifications_i8,
) -> back_insert_iterator___output_buffer_i8 {
    let negative = signbit_void_f64(__value);
    if !isfinite_f64(__value) {
        return __format_floating_point_non_finite_6258(
            format_context::out(__ctx),
            __specs,
            negative,
            isnan_f64(__value),
        );
    }
    if negative {
        __value = -__value;
    }
    // TODO FMT _Fp should just be _Tp when to_chars has proper long double support.
    // Force the type of the precision to avoid -1 to become an unsigned value.
    rt::local!(buffer, __float_buffer_f64);
    __float_buffer_f64::ctor(buffer, __specs.__precision_);
    let ___buffer = rt::guard(buffer);
    let mut result = __format_buffer_f64_f64(
        buffer,
        __value,
        negative,
        __specs.__has_precision(),
        __specs.__std_.__sign_(),
        __specs.__std_.__type_,
    );
    if __specs.__std_.__alternate_form_() {
        if result.__radix_point == result.__last {
            let v_1 = result.__last;
            result.__last = v_1.add(1);
            *v_1 = b'.' as i8;
            // When there is an exponent the point needs to be moved before the
            // exponent. When there's no exponent the rotate does nothing. Since
            // rotate tests whether the operation is a nop, call it unconditionally.
            rotate_i8_ptr(result.__exponent, result.__last.sub(1), result.__last);
            result.__radix_point = result.__exponent;
            // The radix point is always placed before the exponent.
            // - No exponent needs to point to the new last.
            // - An exponent needs to move one position to the right.
            // So it's safe to increment the value unconditionally.
            result.__exponent = result.__exponent.add(1);
        }
        // [format.string.std]/6
        //   In addition, for g and G conversions, trailing zeros are not removed
        //   from the result.
        //
        // If the type option for a floating-point type is none it may use the
        // general formatting, but it's not a g or G conversion. So in that case
        // the formatting should not append trailing zeros.
        let is_general: bool = __specs.__std_.__type_ == __type_::__general_lower_case
            || __specs.__std_.__type_ == __type_::__general_upper_case;
        if is_general {
            // https://en.cppreference.com/w/c/io/fprintf
            // Let P equal the precision if nonzero, 6 if the precision is not
            // specified, or 1 if the precision is 0. Then, if a conversion with
            // style E would have an exponent of X:
            let mut p: i32 = (if __specs.__has_precision() { __specs.__precision_ } else { 6i32 }).max(1);
            if result.__exponent == result.__last {
                // if P > X >= -4, the conversion is with style f or F and precision P - 1 - X.
                // By including the radix point it calculates P - (1 + X)
                p = p.wrapping_sub(rt::ptr_diff(result.__radix_point, result.__integral) as i32);
            } else {
                // otherwise, the conversion is with style e or E and precision P - 1.
                p = p.wrapping_sub(1);
            }
            let precision: isize = rt::ptr_diff(result.__exponent, result.__radix_point).wrapping_sub(1);
            if precision < p as isize {
                __float_buffer_f64::__add_trailing_zeros(buffer, p.wrapping_sub(precision as i32));
            }
        }
    }
    if __specs.__std_.__locale_specific_form_() {
        return {
            rt::temp!(t_2, locale);
            __format_locale_specific_form_1f94(
                format_context::out(__ctx),
                buffer,
                &raw const result,
                {
                    format_context::locale(t_2.p(), __ctx);
                    t_2.live()
                },
                __specs,
            )
        };
    }
    let size: isize = rt::ptr_diff(result.__last, __float_buffer_f64::begin(buffer));
    let num_trailing_zeros = __float_buffer_f64::__num_trailing_zeros(buffer);
    if size.wrapping_add(num_trailing_zeros as isize) >= __specs.__width_ as isize {
        if num_trailing_zeros != 0 && result.__exponent != result.__last {
            // Insert trailing zeros before exponent character.
            return __copy_i8_ptr_i8_i8_fb84(
                result.__exponent,
                result.__last,
                __fill_i8_6e8a(
                    __copy_i8_ptr_i8_i8_fb84(
                        __float_buffer_f64::begin(buffer),
                        result.__exponent,
                        format_context::out(__ctx),
                    ),
                    num_trailing_zeros as usize,
                    b'0' as i8,
                ),
            );
        }
        return __fill_i8_6e8a(
            __copy_i8_ptr_i8_i8_fb84(__float_buffer_f64::begin(buffer), result.__last, format_context::out(__ctx)),
            num_trailing_zeros as usize,
            b'0' as i8,
        );
    }
    let mut out_it = format_context::out(__ctx);
    let mut first = __float_buffer_f64::begin(buffer);
    if __specs.__alignment_() == __alignment_::__zero_padding {
        // When there is a sign output it before the padding. Note the __size
        // doesn't need any adjustment, regardless whether the sign is written
        // here or in __formatter::__write.
        if first != result.__integral {
            back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_af69e(
                back_insert_iterator___output_buffer_i8::op_deref(
                    &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut out_it, 0),
                ),
                *first,
            );
            first = first.add(1);
        }
        // After the sign is written, zero padding is the same a right alignment
        // with '0'.
        __specs.set___alignment_(__alignment_::__right);
        __specs.__fill_.__data[0] = b'0' as i8;
    }
    if num_trailing_zeros != 0 {
        return __write_using_trailing_zeros_i8_i8_53db(
            first,
            result.__last,
            out_it,
            __specs,
            size as usize,
            result.__exponent,
            num_trailing_zeros as usize,
        );
    }
    __write_i8_ptr_i8_a284(first, result.__last, out_it, __specs, size)
}

pub unsafe fn __format_floating_point_f32_i8_format_context(
    mut __value: f32,
    __ctx: *mut format_context,
    mut __specs: __parsed_specifications_i8,
) -> back_insert_iterator___output_buffer_i8 {
    let negative = signbit_void(__value);
    if !isfinite(__value) {
        return __format_floating_point_non_finite_6258(format_context::out(__ctx), __specs, negative, isnan(__value));
    }
    if negative {
        __value = -__value;
    }
    // TODO FMT _Fp should just be _Tp when to_chars has proper long double support.
    // Force the type of the precision to avoid -1 to become an unsigned value.
    rt::local!(buffer, __float_buffer_f32);
    __float_buffer_f32::ctor(buffer, __specs.__precision_);
    let ___buffer = rt::guard(buffer);
    let mut result = __format_buffer_f32_f32(
        buffer,
        __value,
        negative,
        __specs.__has_precision(),
        __specs.__std_.__sign_(),
        __specs.__std_.__type_,
    );
    if __specs.__std_.__alternate_form_() {
        if result.__radix_point == result.__last {
            let v_1 = result.__last;
            result.__last = v_1.add(1);
            *v_1 = b'.' as i8;
            // When there is an exponent the point needs to be moved before the
            // exponent. When there's no exponent the rotate does nothing. Since
            // rotate tests whether the operation is a nop, call it unconditionally.
            rotate_i8_ptr(result.__exponent, result.__last.sub(1), result.__last);
            result.__radix_point = result.__exponent;
            // The radix point is always placed before the exponent.
            // - No exponent needs to point to the new last.
            // - An exponent needs to move one position to the right.
            // So it's safe to increment the value unconditionally.
            result.__exponent = result.__exponent.add(1);
        }
        // [format.string.std]/6
        //   In addition, for g and G conversions, trailing zeros are not removed
        //   from the result.
        //
        // If the type option for a floating-point type is none it may use the
        // general formatting, but it's not a g or G conversion. So in that case
        // the formatting should not append trailing zeros.
        let is_general: bool = __specs.__std_.__type_ == __type_::__general_lower_case
            || __specs.__std_.__type_ == __type_::__general_upper_case;
        if is_general {
            // https://en.cppreference.com/w/c/io/fprintf
            // Let P equal the precision if nonzero, 6 if the precision is not
            // specified, or 1 if the precision is 0. Then, if a conversion with
            // style E would have an exponent of X:
            let mut p: i32 = (if __specs.__has_precision() { __specs.__precision_ } else { 6i32 }).max(1);
            if result.__exponent == result.__last {
                // if P > X >= -4, the conversion is with style f or F and precision P - 1 - X.
                // By including the radix point it calculates P - (1 + X)
                p = p.wrapping_sub(rt::ptr_diff(result.__radix_point, result.__integral) as i32);
            } else {
                // otherwise, the conversion is with style e or E and precision P - 1.
                p = p.wrapping_sub(1);
            }
            let precision: isize = rt::ptr_diff(result.__exponent, result.__radix_point).wrapping_sub(1);
            if precision < p as isize {
                __float_buffer_f32::__add_trailing_zeros(buffer, p.wrapping_sub(precision as i32));
            }
        }
    }
    if __specs.__std_.__locale_specific_form_() {
        return {
            rt::temp!(t_2, locale);
            __format_locale_specific_form_f80c(
                format_context::out(__ctx),
                buffer,
                &raw const result,
                {
                    format_context::locale(t_2.p(), __ctx);
                    t_2.live()
                },
                __specs,
            )
        };
    }
    let size: isize = rt::ptr_diff(result.__last, __float_buffer_f32::begin(buffer));
    let num_trailing_zeros = __float_buffer_f32::__num_trailing_zeros(buffer);
    if size.wrapping_add(num_trailing_zeros as isize) >= __specs.__width_ as isize {
        if num_trailing_zeros != 0 && result.__exponent != result.__last {
            // Insert trailing zeros before exponent character.
            return __copy_i8_ptr_i8_i8_fb84(
                result.__exponent,
                result.__last,
                __fill_i8_6e8a(
                    __copy_i8_ptr_i8_i8_fb84(
                        __float_buffer_f32::begin(buffer),
                        result.__exponent,
                        format_context::out(__ctx),
                    ),
                    num_trailing_zeros as usize,
                    b'0' as i8,
                ),
            );
        }
        return __fill_i8_6e8a(
            __copy_i8_ptr_i8_i8_fb84(__float_buffer_f32::begin(buffer), result.__last, format_context::out(__ctx)),
            num_trailing_zeros as usize,
            b'0' as i8,
        );
    }
    let mut out_it = format_context::out(__ctx);
    let mut first = __float_buffer_f32::begin(buffer);
    if __specs.__alignment_() == __alignment_::__zero_padding {
        // When there is a sign output it before the padding. Note the __size
        // doesn't need any adjustment, regardless whether the sign is written
        // here or in __formatter::__write.
        if first != result.__integral {
            back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_af69e(
                back_insert_iterator___output_buffer_i8::op_deref(
                    &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut out_it, 0),
                ),
                *first,
            );
            first = first.add(1);
        }
        // After the sign is written, zero padding is the same a right alignment
        // with '0'.
        __specs.set___alignment_(__alignment_::__right);
        __specs.__fill_.__data[0] = b'0' as i8;
    }
    if num_trailing_zeros != 0 {
        return __write_using_trailing_zeros_i8_i8_53db(
            first,
            result.__last,
            out_it,
            __specs,
            size as usize,
            result.__exponent,
            num_trailing_zeros as usize,
        );
    }
    __write_i8_ptr_i8_a284(first, result.__last, out_it, __specs, size)
}

pub unsafe fn __format_floating_point_rtf80_i8_format_context(
    mut __value: rt::f80,
    __ctx: *mut format_context,
    mut __specs: __parsed_specifications_i8,
) -> back_insert_iterator___output_buffer_i8 {
    let negative = crate::test_::shared::copies::lib::__math::traits::signbit_void(__value);
    if !isfinite_rtf80(__value) {
        return __format_floating_point_non_finite_6258(
            format_context::out(__ctx),
            __specs,
            negative,
            isnan_rtf80(__value),
        );
    }
    if negative {
        __value = rt::f80_neg(__value);
    }
    // TODO FMT _Fp should just be _Tp when to_chars has proper long double support.
    // Force the type of the precision to avoid -1 to become an unsigned value.
    rt::local!(buffer, __float_buffer_f64);
    __float_buffer_f64::ctor(buffer, __specs.__precision_);
    let ___buffer = rt::guard(buffer);
    let mut result = __format_buffer_f64_rtf80(
        buffer,
        __value,
        negative,
        __specs.__has_precision(),
        __specs.__std_.__sign_(),
        __specs.__std_.__type_,
    );
    if __specs.__std_.__alternate_form_() {
        if result.__radix_point == result.__last {
            let v_1 = result.__last;
            result.__last = v_1.add(1);
            *v_1 = b'.' as i8;
            // When there is an exponent the point needs to be moved before the
            // exponent. When there's no exponent the rotate does nothing. Since
            // rotate tests whether the operation is a nop, call it unconditionally.
            rotate_i8_ptr(result.__exponent, result.__last.sub(1), result.__last);
            result.__radix_point = result.__exponent;
            // The radix point is always placed before the exponent.
            // - No exponent needs to point to the new last.
            // - An exponent needs to move one position to the right.
            // So it's safe to increment the value unconditionally.
            result.__exponent = result.__exponent.add(1);
        }
        // [format.string.std]/6
        //   In addition, for g and G conversions, trailing zeros are not removed
        //   from the result.
        //
        // If the type option for a floating-point type is none it may use the
        // general formatting, but it's not a g or G conversion. So in that case
        // the formatting should not append trailing zeros.
        let is_general: bool = __specs.__std_.__type_ == __type_::__general_lower_case
            || __specs.__std_.__type_ == __type_::__general_upper_case;
        if is_general {
            // https://en.cppreference.com/w/c/io/fprintf
            // Let P equal the precision if nonzero, 6 if the precision is not
            // specified, or 1 if the precision is 0. Then, if a conversion with
            // style E would have an exponent of X:
            let mut p: i32 = (if __specs.__has_precision() { __specs.__precision_ } else { 6i32 }).max(1);
            if result.__exponent == result.__last {
                // if P > X >= -4, the conversion is with style f or F and precision P - 1 - X.
                // By including the radix point it calculates P - (1 + X)
                p = p.wrapping_sub(rt::ptr_diff(result.__radix_point, result.__integral) as i32);
            } else {
                // otherwise, the conversion is with style e or E and precision P - 1.
                p = p.wrapping_sub(1);
            }
            let precision: isize = rt::ptr_diff(result.__exponent, result.__radix_point).wrapping_sub(1);
            if precision < p as isize {
                __float_buffer_f64::__add_trailing_zeros(buffer, p.wrapping_sub(precision as i32));
            }
        }
    }
    if __specs.__std_.__locale_specific_form_() {
        return {
            rt::temp!(t_2, locale);
            __format_locale_specific_form_1f94(
                format_context::out(__ctx),
                buffer,
                &raw const result,
                {
                    format_context::locale(t_2.p(), __ctx);
                    t_2.live()
                },
                __specs,
            )
        };
    }
    let size: isize = rt::ptr_diff(result.__last, __float_buffer_f64::begin(buffer));
    let num_trailing_zeros = __float_buffer_f64::__num_trailing_zeros(buffer);
    if size.wrapping_add(num_trailing_zeros as isize) >= __specs.__width_ as isize {
        if num_trailing_zeros != 0 && result.__exponent != result.__last {
            // Insert trailing zeros before exponent character.
            return __copy_i8_ptr_i8_i8_fb84(
                result.__exponent,
                result.__last,
                __fill_i8_6e8a(
                    __copy_i8_ptr_i8_i8_fb84(
                        __float_buffer_f64::begin(buffer),
                        result.__exponent,
                        format_context::out(__ctx),
                    ),
                    num_trailing_zeros as usize,
                    b'0' as i8,
                ),
            );
        }
        return __fill_i8_6e8a(
            __copy_i8_ptr_i8_i8_fb84(__float_buffer_f64::begin(buffer), result.__last, format_context::out(__ctx)),
            num_trailing_zeros as usize,
            b'0' as i8,
        );
    }
    let mut out_it = format_context::out(__ctx);
    let mut first = __float_buffer_f64::begin(buffer);
    if __specs.__alignment_() == __alignment_::__zero_padding {
        // When there is a sign output it before the padding. Note the __size
        // doesn't need any adjustment, regardless whether the sign is written
        // here or in __formatter::__write.
        if first != result.__integral {
            back_insert_iterator___output_buffer_i8::__Cr_op_assign_i8_ref_af69e(
                back_insert_iterator___output_buffer_i8::op_deref(
                    &mut back_insert_iterator___output_buffer_i8::op_post_inc(&raw mut out_it, 0),
                ),
                *first,
            );
            first = first.add(1);
        }
        // After the sign is written, zero padding is the same a right alignment
        // with '0'.
        __specs.set___alignment_(__alignment_::__right);
        __specs.__fill_.__data[0] = b'0' as i8;
    }
    if num_trailing_zeros != 0 {
        return __write_using_trailing_zeros_i8_i8_53db(
            first,
            result.__last,
            out_it,
            __specs,
            size as usize,
            result.__exponent,
            num_trailing_zeros as usize,
        );
    }
    __write_i8_ptr_i8_a284(first, result.__last, out_it, __specs, size)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_floating_point_i8 {
    pub __parser_: __parser_i8,
}

impl __formatter_floating_point_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser_: __parser_i8::new() } }

    #[inline]
    pub unsafe fn parse_format_parse_context(
        this: *mut Self,
        __ctx: *mut format_parse_context,
    ) -> __wrap_iter_const_i8_ptr {
        let result =
            __parser_i8::__parse_format_parse_context(&raw mut (*this).__parser_, __ctx, __fields_floating_point);
        __process_parsed_floating_point_i8(&raw mut (*this).__parser_, c"a floating-point".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format_f64_format_context(
        self,
        __value: f64,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        __format_floating_point_f64_i8_format_context(
            __value,
            __ctx,
            self.__parser_.__get_parsed_std_specifications_format_context(__ctx),
        )
    }

    #[inline]
    pub unsafe fn format_f32_format_context(
        self,
        __value: f32,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        __format_floating_point_f32_i8_format_context(
            __value,
            __ctx,
            self.__parser_.__get_parsed_std_specifications_format_context(__ctx),
        )
    }

    #[inline]
    pub unsafe fn format_rtf80_format_context(
        self,
        __value: rt::f80,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        __format_floating_point_rtf80_i8_format_context(
            __value,
            __ctx,
            self.__parser_.__get_parsed_std_specifications_format_context(__ctx),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_f32 {
    pub base: __formatter_floating_point_i8,
}

impl formatter_f32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_floating_point_i8::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_f64 {
    pub base: __formatter_floating_point_i8,
}

impl formatter_f64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_floating_point_i8::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_rtf80 {
    pub base: __formatter_floating_point_i8,
}

impl formatter_rtf80 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_floating_point_i8::new() } }
}

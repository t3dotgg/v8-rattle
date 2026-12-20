// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__charconv/to_chars_integral.h

use crate::lib::__charconv::to_chars_result::{__to_chars_result, to_chars_result};
use crate::lib::__charconv::traits::{__complement_u32, __complement_usize, __traits_base_u32, __traits_base_usize};
use crate::lib::__system_error::errc::errc_;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__type_traits::is_signed::{
    is_signed_i32, is_signed_i64, is_signed_isize, is_signed_u32, is_signed_u64, is_signed_usize,
};
use crate::lib::__type_traits::make_unsigned::{__to_unsigned_like_i32, __to_unsigned_like_isize};

#[inline]
pub unsafe fn __to_chars_itoa_i32(
    mut __first: *mut i8,
    __last: *mut i8,
    __value: i32,
    p4: true_type,
) -> __to_chars_result {
    let mut x = __to_unsigned_like_i32(__value);
    if __value < 0 && __first != __last {
        let v_1 = __first;
        __first = v_1.add(1);
        *v_1 = b'-' as i8;
        x = __complement_u32(x);
    }
    __to_chars_itoa_u32(__first, __last, x, rt::zeroed!(false_type))
}

#[inline]
pub unsafe fn __to_chars_itoa_isize(
    mut __first: *mut i8,
    __last: *mut i8,
    __value: isize,
    p4: true_type,
) -> __to_chars_result {
    let mut x = __to_unsigned_like_isize(__value);
    if __value < 0 && __first != __last {
        let v_1 = __first;
        __first = v_1.add(1);
        *v_1 = b'-' as i8;
        x = __complement_usize(x);
    }
    __to_chars_itoa_usize(__first, __last, x, rt::zeroed!(false_type))
}

#[inline]
pub unsafe fn __to_chars_itoa_u32(
    __first: *mut i8,
    __last: *mut i8,
    __value: u32,
    p4: false_type,
) -> __to_chars_result {
    let diff: isize = rt::ptr_diff(__last, __first);
    if 10 <= diff || __traits_base_u32::__itoa___width_u32_0d587(__value) as isize <= diff {
        __to_chars_result { __ptr: __traits_base_u32::__itoa___convert_i8_ptr_u32_517c9(__first, __value), __ec: 0 }
    } else {
        __to_chars_result { __ptr: __last, __ec: errc_::value_too_large }
    }
}

#[inline]
pub unsafe fn __to_chars_itoa_usize(
    __first: *mut i8,
    __last: *mut i8,
    __value: usize,
    p4: false_type,
) -> __to_chars_result {
    let diff: isize = rt::ptr_diff(__last, __first);
    if 20 <= diff || __traits_base_usize::__itoa___width_usize_38089(__value) as isize <= diff {
        __to_chars_result { __ptr: __traits_base_usize::__itoa___convert_i8_ptr_usize_f2a47(__first, __value), __ec: 0 }
    } else {
        __to_chars_result { __ptr: __last, __ec: errc_::value_too_large }
    }
}

#[inline]
pub unsafe fn to_chars_i32_0(__first: *mut i8, __last: *mut i8, __value: i32) -> to_chars_result {
    __to_chars_result::__Cr_to_to_chars_result_72f72(&mut __to_chars_itoa_i32(
        __first,
        __last,
        __value,
        *(&mut rt::zeroed!(is_signed_i32) as *mut is_signed_i32 as *mut true_type),
    ))
}

#[inline]
pub unsafe fn to_chars_i64_0(__first: *mut i8, __last: *mut i8, __value: i64) -> to_chars_result {
    __to_chars_result::__Cr_to_to_chars_result_72f72(&mut __to_chars_itoa_isize(
        __first,
        __last,
        __value as isize,
        *(&mut rt::zeroed!(is_signed_i64) as *mut is_signed_i64 as *mut true_type),
    ))
}

#[inline]
pub unsafe fn to_chars_isize_0(__first: *mut i8, __last: *mut i8, __value: isize) -> to_chars_result {
    __to_chars_result::__Cr_to_to_chars_result_72f72(&mut __to_chars_itoa_isize(
        __first,
        __last,
        __value,
        *(&mut rt::zeroed!(is_signed_isize) as *mut is_signed_isize as *mut true_type),
    ))
}

#[inline]
pub unsafe fn to_chars_u32_0(__first: *mut i8, __last: *mut i8, __value: u32) -> to_chars_result {
    __to_chars_result::__Cr_to_to_chars_result_72f72(&mut __to_chars_itoa_u32(
        __first,
        __last,
        __value,
        *(&mut rt::zeroed!(is_signed_u32) as *mut is_signed_u32 as *mut false_type),
    ))
}

#[inline]
pub unsafe fn to_chars_u64_0(__first: *mut i8, __last: *mut i8, __value: u64) -> to_chars_result {
    __to_chars_result::__Cr_to_to_chars_result_72f72(&mut __to_chars_itoa_usize(
        __first,
        __last,
        __value as usize,
        *(&mut rt::zeroed!(is_signed_u64) as *mut is_signed_u64 as *mut false_type),
    ))
}

#[inline]
pub unsafe fn to_chars_usize_0(__first: *mut i8, __last: *mut i8, __value: usize) -> to_chars_result {
    __to_chars_result::__Cr_to_to_chars_result_72f72(&mut __to_chars_itoa_usize(
        __first,
        __last,
        __value,
        *(&mut rt::zeroed!(is_signed_usize) as *mut is_signed_usize as *mut false_type),
    ))
}

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__charconv/to_chars_base_10.h, third_party/libc++/src/include/__charconv/to_chars_integral.h, third_party/libc++/src/include/__charconv/traits.h

use crate::lib::charconv::{
    TraitsBaseU32, TraitsBaseUsize, __append2_2, __append8_2, __base_10_u32_2, __base_10_u64_2, __complement,
    __complement_usize, __to_chars_result, to_chars_result,
};
use crate::lib::system_error::errc_;
use crate::lib::type_traits::{__to_unsigned_like, __to_unsigned_like_i32, integral_constant};

pub unsafe fn __append10_u32(__first: *mut i8, __value: u32) -> *mut i8 {
    __append8_2(__append2_2(__first, __value / 100000000), __value % 100000000)
}

pub unsafe fn __append10_usize(__first: *mut i8, __value: usize) -> *mut i8 {
    __append8_2(__append2_2(__first, (__value / 100000000) as u32), (__value % 100000000) as u32)
}

#[inline]
pub unsafe fn __to_chars_itoa_i32(
    mut __first: *mut i8,
    __last: *mut i8,
    __value: i32,
    p4: integral_constant<bool>,
) -> __to_chars_result {
    let mut x = __to_unsigned_like_i32(__value);
    if __value < 0 && __first != __last {
        let v = __first;
        __first = v.add(1);
        *v = b'-' as i8;
        x = __complement(x);
    }
    __to_chars_itoa_false_type_u32(__first, __last, x, rt::zeroed!(integral_constant<bool>))
}

#[inline]
pub unsafe fn __to_chars_itoa_isize(
    mut __first: *mut i8,
    __last: *mut i8,
    __value: isize,
    p4: integral_constant<bool>,
) -> __to_chars_result {
    let mut x = __to_unsigned_like(__value);
    if __value < 0 && __first != __last {
        let v = __first;
        __first = v.add(1);
        *v = b'-' as i8;
        x = __complement_usize(x);
    }
    __to_chars_itoa_false_type_usize(__first, __last, x, rt::zeroed!(integral_constant<bool>))
}

#[inline]
pub unsafe fn __to_chars_itoa_false_type_u32(
    __first: *mut i8,
    __last: *mut i8,
    __value: u32,
    p4: integral_constant<bool>,
) -> __to_chars_result {
    let diff: isize = rt::ptr_diff(__last, __first);
    if 10 <= diff || TraitsBaseU32::__width(__value) as isize <= diff {
        __to_chars_result { __ptr: TraitsBaseU32::__convert_2(__first, __value), __ec: 0 }
    } else {
        __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE }
    }
}

#[inline]
pub unsafe fn __to_chars_itoa_false_type_usize(
    __first: *mut i8,
    __last: *mut i8,
    __value: usize,
    p4: integral_constant<bool>,
) -> __to_chars_result {
    let diff: isize = rt::ptr_diff(__last, __first);
    if 20 <= diff || TraitsBaseUsize::__width(__value) as isize <= diff {
        __to_chars_result { __ptr: TraitsBaseUsize::__convert_2(__first, __value), __ec: 0 }
    } else {
        __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE }
    }
}

#[inline]
pub unsafe fn to_chars_i32(__first: *mut i8, __last: *mut i8, __value: i32) -> to_chars_result {
    __to_chars_result::to_to_chars_result_2(&mut __to_chars_itoa_i32(
        __first,
        __last,
        __value,
        integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
    ))
}

#[inline]
pub unsafe fn to_chars_isize(__first: *mut i8, __last: *mut i8, __value: isize) -> to_chars_result {
    __to_chars_result::to_to_chars_result_2(&mut __to_chars_itoa_isize(
        __first,
        __last,
        __value,
        integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
    ))
}

#[inline]
pub unsafe fn to_chars_u8(__first: *mut i8, __last: *mut i8, __value: u8) -> to_chars_result {
    __to_chars_result::to_to_chars_result_2(&mut __to_chars_itoa_false_type_u32(
        __first,
        __last,
        __value as u32,
        integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
    ))
}

impl TraitsBaseU32 {
    #[inline]
    pub unsafe fn __convert_2(__p: *mut i8, __v: u32) -> *mut i8 { __base_10_u32_2(__p, __v) }
}

impl TraitsBaseUsize {
    #[inline]
    pub unsafe fn __convert_2(__p: *mut i8, __v: usize) -> *mut i8 { __base_10_u64_2(__p, __v) }
}

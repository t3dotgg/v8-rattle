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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__bit::countl::{__Cr___countl_zero_u32_u32_26_4a4fe, __Cr___countl_zero_usize_usize_26_b0cf0};
use crate::lib::__charconv::tables::{__base_16_lut, __base_2_lut, __base_8_lut};
use crate::lib::__charconv::to_chars_result::{__to_chars_result, to_chars_result};
use crate::lib::__system_error::errc::errc_;
use crate::lib::__type_traits::integral_constant::false_type;
use crate::src::copies::lib::__algorithm::copy_n::copy_n_const_i8_ptr_i32_i8_ptr_0;
use crate::src::copies::lib::__charconv::to_chars_integral::{__to_chars_itoa_u32, __to_chars_itoa_usize};
use crate::test_::shared::copies::lib::__bit::countl::__countl_zero_u128;
use crate::test_::shared::copies::lib::__charconv::traits::__traits_base_u128;

#[inline]
pub unsafe fn __to_chars_itoa_u128(
    __first: *mut i8,
    __last: *mut i8,
    __value: u128,
    p4: false_type,
) -> __to_chars_result {
    // When the value fits in 64-bits use the 64-bit code path. This reduces
    // the number of expensive calculations on 128-bit values.
    //
    // NOTE the 128-bit code path requires this optimization.
    if __value <= usize::MAX as u128 {
        return __to_chars_itoa_usize(__first, __last, __value as usize, rt::zeroed!(false_type));
    }
    let diff: isize = rt::ptr_diff(__last, __first);
    if 39 <= diff || __traits_base_u128::__width(__value) as isize <= diff {
        __to_chars_result { __ptr: __traits_base_u128::__convert(__first, __value), __ec: 0 }
    } else {
        __to_chars_result { __ptr: __last, __ec: errc_::value_too_large }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integral_2 {
    pub _empty: u8,
}

impl __integral_2 {
    #[inline]
    pub unsafe fn __width_u128(__value: u128) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significant bit set.
        128i32.wrapping_sub(__countl_zero_u128(__value | 1))
    }

    #[inline]
    pub unsafe fn __width_u32(__value: u32) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significant bit set.
        32i32.wrapping_sub(__Cr___countl_zero_u32_u32_26_4a4fe(__value | 1))
    }

    #[inline]
    pub unsafe fn __width_usize(__value: usize) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significant bit set.
        64i32.wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0(__value | 1))
    }

    #[inline]
    pub unsafe fn __to_chars_u128(__first: *mut i8, mut __last: *mut i8, mut __value: u128) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_u128(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 16;
        while __value > divisor as u128 {
            let c = (__value % divisor as u128) as u32;
            __value = __value / divisor as u128;
            p = p.sub(4);
            copy_n_const_i8_ptr_i32_i8_ptr_0(
                (__base_2_lut.p() as *const i8).offset(4u32.wrapping_mul(c) as isize),
                4,
                p,
            );
        }
        loop {
            let c_2 = (__value % 2) as u32;
            __value = __value / 2;
            p = p.sub(1);
            *p = *c"01".as_ptr().offset(c_2 as isize);
            if __value == 0 {
                break;
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }

    #[inline]
    pub unsafe fn __to_chars_u32(__first: *mut i8, mut __last: *mut i8, mut __value: u32) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_u32(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 16;
        while __value > divisor {
            let c: u32 = __value % divisor;
            __value = __value / divisor;
            p = p.sub(4);
            copy_n_const_i8_ptr_i32_i8_ptr_0(
                (__base_2_lut.p() as *const i8).offset(4u32.wrapping_mul(c) as isize),
                4,
                p,
            );
        }
        loop {
            let c_2: u32 = __value % 2;
            __value = __value / 2;
            p = p.sub(1);
            *p = *c"01".as_ptr().offset(c_2 as isize);
            if __value == 0 {
                break;
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }

    #[inline]
    pub unsafe fn __to_chars_usize(__first: *mut i8, mut __last: *mut i8, mut __value: usize) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_usize(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 16;
        while __value > divisor as usize {
            let c = (__value % divisor as usize) as u32;
            __value = __value / divisor as usize;
            p = p.sub(4);
            copy_n_const_i8_ptr_i32_i8_ptr_0(
                (__base_2_lut.p() as *const i8).offset(4u32.wrapping_mul(c) as isize),
                4,
                p,
            );
        }
        loop {
            let c_2 = (__value % 2) as u32;
            __value = __value / 2;
            p = p.sub(1);
            *p = *c"01".as_ptr().offset(c_2 as isize);
            if __value == 0 {
                break;
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integral_8 {
    pub _empty: u8,
}

impl __integral_8 {
    #[inline]
    pub unsafe fn __width_u128(__value: u128) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        128i32.wrapping_sub(__countl_zero_u128(__value | 1)).wrapping_add(2) / 3
    }

    #[inline]
    pub unsafe fn __width_u32(__value: u32) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        32i32.wrapping_sub(__Cr___countl_zero_u32_u32_26_4a4fe(__value | 1)).wrapping_add(2) / 3
    }

    #[inline]
    pub unsafe fn __width_usize(__value: usize) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        64i32.wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0(__value | 1)).wrapping_add(2) / 3
    }

    #[inline]
    pub unsafe fn __to_chars_u128(__first: *mut i8, mut __last: *mut i8, mut __value: u128) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_u128(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 64;
        while __value > divisor as u128 {
            let c = rt::rem(__value, divisor as u128) as u32;
            __value = rt::div(__value, divisor as u128);
            p = p.sub(2);
            copy_n_const_i8_ptr_i32_i8_ptr_0(
                (__base_8_lut.p() as *const i8).offset(2u32.wrapping_mul(c) as isize),
                2,
                p,
            );
        }
        loop {
            let c_2 = (__value % 8) as u32;
            __value = __value / 8;
            p = p.sub(1);
            *p = *c"01234567".as_ptr().offset(c_2 as isize);
            if __value == 0 {
                break;
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }

    #[inline]
    pub unsafe fn __to_chars_u32(__first: *mut i8, mut __last: *mut i8, mut __value: u32) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_u32(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 64;
        while __value > divisor {
            let c: u32 = rt::rem(__value, divisor);
            __value = rt::div(__value, divisor);
            p = p.sub(2);
            copy_n_const_i8_ptr_i32_i8_ptr_0(
                (__base_8_lut.p() as *const i8).offset(2u32.wrapping_mul(c) as isize),
                2,
                p,
            );
        }
        loop {
            let c_2: u32 = __value % 8;
            __value = __value / 8;
            p = p.sub(1);
            *p = *c"01234567".as_ptr().offset(c_2 as isize);
            if __value == 0 {
                break;
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }

    #[inline]
    pub unsafe fn __to_chars_usize(__first: *mut i8, mut __last: *mut i8, mut __value: usize) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_usize(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 64;
        while __value > divisor as usize {
            let c = rt::rem(__value, divisor as usize) as u32;
            __value = rt::div(__value, divisor as usize);
            p = p.sub(2);
            copy_n_const_i8_ptr_i32_i8_ptr_0(
                (__base_8_lut.p() as *const i8).offset(2u32.wrapping_mul(c) as isize),
                2,
                p,
            );
        }
        loop {
            let c_2 = (__value % 8) as u32;
            __value = __value / 8;
            p = p.sub(1);
            *p = *c"01234567".as_ptr().offset(c_2 as isize);
            if __value == 0 {
                break;
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integral_16 {
    pub _empty: u8,
}

impl __integral_16 {
    #[inline]
    pub unsafe fn __width_u128(__value: u128) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        128i32.wrapping_sub(__countl_zero_u128(__value | 1)).wrapping_add(3) / 4
    }

    #[inline]
    pub unsafe fn __width_u32(__value: u32) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        32i32.wrapping_sub(__Cr___countl_zero_u32_u32_26_4a4fe(__value | 1)).wrapping_add(3) / 4
    }

    #[inline]
    pub unsafe fn __width_usize(__value: usize) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        64i32.wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0(__value | 1)).wrapping_add(3) / 4
    }

    #[inline]
    pub unsafe fn __to_chars_u128(__first: *mut i8, mut __last: *mut i8, mut __value: u128) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_u128(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 256;
        while __value > divisor as u128 {
            let c = rt::rem(__value, divisor as u128) as u32;
            __value = rt::div(__value, divisor as u128);
            p = p.sub(2);
            copy_n_const_i8_ptr_i32_i8_ptr_0(
                (__base_16_lut.p() as *const i8).offset(2u32.wrapping_mul(c) as isize),
                2,
                p,
            );
        }
        if __first != __last {
            loop {
                let c_2 = (__value % 16) as u32;
                __value = __value / 16;
                p = p.sub(1);
                *p = *c"0123456789abcdef".as_ptr().offset(c_2 as isize);
                if __value == 0 {
                    break;
                }
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }

    #[inline]
    pub unsafe fn __to_chars_u32(__first: *mut i8, mut __last: *mut i8, mut __value: u32) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_u32(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 256;
        while __value > divisor {
            let c: u32 = rt::rem(__value, divisor);
            __value = rt::div(__value, divisor);
            p = p.sub(2);
            copy_n_const_i8_ptr_i32_i8_ptr_0(
                (__base_16_lut.p() as *const i8).offset(2u32.wrapping_mul(c) as isize),
                2,
                p,
            );
        }
        if __first != __last {
            loop {
                let c_2: u32 = __value % 16;
                __value = __value / 16;
                p = p.sub(1);
                *p = *c"0123456789abcdef".as_ptr().offset(c_2 as isize);
                if __value == 0 {
                    break;
                }
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }

    #[inline]
    pub unsafe fn __to_chars_usize(__first: *mut i8, mut __last: *mut i8, mut __value: usize) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_usize(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 256;
        while __value > divisor as usize {
            let c = rt::rem(__value, divisor as usize) as u32;
            __value = rt::div(__value, divisor as usize);
            p = p.sub(2);
            copy_n_const_i8_ptr_i32_i8_ptr_0(
                (__base_16_lut.p() as *const i8).offset(2u32.wrapping_mul(c) as isize),
                2,
                p,
            );
        }
        if __first != __last {
            loop {
                let c_2 = (__value % 16) as u32;
                __value = __value / 16;
                p = p.sub(1);
                *p = *c"0123456789abcdef".as_ptr().offset(c_2 as isize);
                if __value == 0 {
                    break;
                }
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }
}

pub unsafe fn __to_chars_integral_16_u128_0(__first: *mut i8, __last: *mut i8, __value: u128) -> __to_chars_result {
    __integral_16::__to_chars_u128(__first, __last, __value)
}

pub unsafe fn __to_chars_integral_16_u32_0(__first: *mut i8, __last: *mut i8, __value: u32) -> __to_chars_result {
    __integral_16::__to_chars_u32(__first, __last, __value)
}

pub unsafe fn __to_chars_integral_16_usize_0(__first: *mut i8, __last: *mut i8, __value: usize) -> __to_chars_result {
    __integral_16::__to_chars_usize(__first, __last, __value)
}

pub unsafe fn __to_chars_integral_2_u128_0(__first: *mut i8, __last: *mut i8, __value: u128) -> __to_chars_result {
    __integral_2::__to_chars_u128(__first, __last, __value)
}

pub unsafe fn __to_chars_integral_2_u32_0(__first: *mut i8, __last: *mut i8, __value: u32) -> __to_chars_result {
    __integral_2::__to_chars_u32(__first, __last, __value)
}

pub unsafe fn __to_chars_integral_2_usize_0(__first: *mut i8, __last: *mut i8, __value: usize) -> __to_chars_result {
    __integral_2::__to_chars_usize(__first, __last, __value)
}

pub unsafe fn __to_chars_integral_8_u128_0(__first: *mut i8, __last: *mut i8, __value: u128) -> __to_chars_result {
    __integral_8::__to_chars_u128(__first, __last, __value)
}

pub unsafe fn __to_chars_integral_8_u32_0(__first: *mut i8, __last: *mut i8, __value: u32) -> __to_chars_result {
    __integral_8::__to_chars_u32(__first, __last, __value)
}

pub unsafe fn __to_chars_integral_8_usize_0(__first: *mut i8, __last: *mut i8, __value: usize) -> __to_chars_result {
    __integral_8::__to_chars_usize(__first, __last, __value)
}

pub unsafe fn __to_chars_integral_width_u128(mut __value: u128, __base: u32) -> i32 {
    let base_2: u32 = __base.wrapping_mul(__base);
    let base_3: u32 = base_2.wrapping_mul(__base);
    let base_4: u32 = base_2.wrapping_mul(base_2);
    let mut r: i32 = 0;
    loop {
        if __value < __base as u128 {
            return r.wrapping_add(1);
        }
        if __value < base_2 as u128 {
            return r.wrapping_add(2);
        }
        if __value < base_3 as u128 {
            return r.wrapping_add(3);
        }
        if __value < base_4 as u128 {
            return r.wrapping_add(4);
        }
        __value = rt::div(__value, base_4 as u128);
        r = r.wrapping_add(4);
    }
}

pub unsafe fn __to_chars_integral_width_u32(mut __value: u32, __base: u32) -> i32 {
    let base_2: u32 = __base.wrapping_mul(__base);
    let base_3: u32 = base_2.wrapping_mul(__base);
    let base_4: u32 = base_2.wrapping_mul(base_2);
    let mut r: i32 = 0;
    loop {
        if __value < __base {
            return r.wrapping_add(1);
        }
        if __value < base_2 {
            return r.wrapping_add(2);
        }
        if __value < base_3 {
            return r.wrapping_add(3);
        }
        if __value < base_4 {
            return r.wrapping_add(4);
        }
        __value = rt::div(__value, base_4);
        r = r.wrapping_add(4);
    }
}

pub unsafe fn __to_chars_integral_width_usize(mut __value: usize, __base: u32) -> i32 {
    let base_2: u32 = __base.wrapping_mul(__base);
    let base_3: u32 = base_2.wrapping_mul(__base);
    let base_4: u32 = base_2.wrapping_mul(base_2);
    let mut r: i32 = 0;
    loop {
        if __value < __base as usize {
            return r.wrapping_add(1);
        }
        if __value < base_2 as usize {
            return r.wrapping_add(2);
        }
        if __value < base_3 as usize {
            return r.wrapping_add(3);
        }
        if __value < base_4 as usize {
            return r.wrapping_add(4);
        }
        __value = rt::div(__value, base_4 as usize);
        r = r.wrapping_add(4);
    }
}

#[inline]
pub unsafe fn __to_chars_integral_u128_0(
    __first: *mut i8,
    mut __last: *mut i8,
    mut __value: u128,
    __base: i32,
) -> __to_chars_result {
    if __base == 10 {
        return __to_chars_itoa_u128(__first, __last, __value, rt::zeroed!(false_type));
    }
    match __base {
        2 => return __to_chars_integral_2_u128_0(__first, __last, __value),
        8 => return __to_chars_integral_8_u128_0(__first, __last, __value),
        16 => return __to_chars_integral_16_u128_0(__first, __last, __value),
        _ => {}
    }
    let cap: isize = rt::ptr_diff(__last, __first);
    let n = __to_chars_integral_width_u128(__value, __base as u32);
    if n as isize > cap {
        return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
    }
    __last = __first.offset(n as isize);
    let mut p = __last;
    loop {
        let c = rt::rem(__value, __base as u128) as u32;
        __value = rt::div(__value, __base as u128);
        p = p.sub(1);
        *p = *c"0123456789abcdefghijklmnopqrstuvwxyz".as_ptr().offset(c as isize);
        if __value == 0 {
            break;
        }
    }
    __to_chars_result { __ptr: __last, __ec: 0 }
}

#[inline]
pub unsafe fn __to_chars_integral_u32_0(
    __first: *mut i8,
    mut __last: *mut i8,
    mut __value: u32,
    __base: i32,
) -> __to_chars_result {
    if __base == 10 {
        return __to_chars_itoa_u32(__first, __last, __value, rt::zeroed!(false_type));
    }
    match __base {
        2 => return __to_chars_integral_2_u32_0(__first, __last, __value),
        8 => return __to_chars_integral_8_u32_0(__first, __last, __value),
        16 => return __to_chars_integral_16_u32_0(__first, __last, __value),
        _ => {}
    }
    let cap: isize = rt::ptr_diff(__last, __first);
    let n = __to_chars_integral_width_u32(__value, __base as u32);
    if n as isize > cap {
        return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
    }
    __last = __first.offset(n as isize);
    let mut p = __last;
    loop {
        let c: u32 = rt::rem(__value, __base as u32);
        __value = rt::div(__value, __base as u32);
        p = p.sub(1);
        *p = *c"0123456789abcdefghijklmnopqrstuvwxyz".as_ptr().offset(c as isize);
        if __value == 0 {
            break;
        }
    }
    __to_chars_result { __ptr: __last, __ec: 0 }
}

#[inline]
pub unsafe fn __to_chars_integral_usize_0(
    __first: *mut i8,
    mut __last: *mut i8,
    mut __value: usize,
    __base: i32,
) -> __to_chars_result {
    if __base == 10 {
        return __to_chars_itoa_usize(__first, __last, __value, rt::zeroed!(false_type));
    }
    match __base {
        2 => return __to_chars_integral_2_usize_0(__first, __last, __value),
        8 => return __to_chars_integral_8_usize_0(__first, __last, __value),
        16 => return __to_chars_integral_16_usize_0(__first, __last, __value),
        _ => {}
    }
    let cap: isize = rt::ptr_diff(__last, __first);
    let n = __to_chars_integral_width_usize(__value, __base as u32);
    if n as isize > cap {
        return __to_chars_result { __ptr: __last, __ec: errc_::value_too_large };
    }
    __last = __first.offset(n as isize);
    let mut p = __last;
    loop {
        let c = rt::rem(__value, __base as usize) as u32;
        __value = rt::div(__value, __base as usize);
        p = p.sub(1);
        *p = *c"0123456789abcdefghijklmnopqrstuvwxyz".as_ptr().offset(c as isize);
        if __value == 0 {
            break;
        }
    }
    __to_chars_result { __ptr: __last, __ec: 0 }
}

#[inline]
pub unsafe fn __hex_to_upper(__c: i8) -> i8 {
    match __c as u8 {
        b'a' => return b'A' as i8,
        b'b' => return b'B' as i8,
        b'c' => return b'C' as i8,
        b'd' => return b'D' as i8,
        b'e' => return b'E' as i8,
        b'f' => return b'F' as i8,
        _ => {}
    }
    __c
}

#[inline]
pub unsafe fn to_chars_u128_0(__first: *mut i8, __last: *mut i8, __value: u128, __base: i32) -> to_chars_result {
    rt::check!(2 <= __base && __base <= 36, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"to_chars_integral.h:332: libc++ Hardening assertion 2 <= __base && __base <= 36 failed: base not in [2, 36]\n".as_ptr()));
    __to_chars_result::__Cr_to_to_chars_result_e0ac9(&mut __to_chars_integral_u128_0(__first, __last, __value, __base))
}

#[inline]
pub unsafe fn to_chars_u32_0(__first: *mut i8, __last: *mut i8, __value: u32, __base: i32) -> to_chars_result {
    rt::check!(2 <= __base && __base <= 36, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"to_chars_integral.h:332: libc++ Hardening assertion 2 <= __base && __base <= 36 failed: base not in [2, 36]\n".as_ptr()));
    __to_chars_result::__Cr_to_to_chars_result_e0ac9(&mut __to_chars_integral_u32_0(__first, __last, __value, __base))
}

#[inline]
pub unsafe fn to_chars_usize_0(__first: *mut i8, __last: *mut i8, __value: usize, __base: i32) -> to_chars_result {
    rt::check!(2 <= __base && __base <= 36, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"to_chars_integral.h:332: libc++ Hardening assertion 2 <= __base && __base <= 36 failed: base not in [2, 36]\n".as_ptr()));
    __to_chars_result::__Cr_to_to_chars_result_e0ac9(&mut __to_chars_integral_usize_0(__first, __last, __value, __base))
}

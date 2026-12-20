// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__charconv/to_chars_integral.h, third_party/libc++/src/include/__charconv/traits.h

use crate::lib::bit;
use crate::lib::bit::__countl_zero_u32;
use crate::lib::charconv::{
    BASE_16_LUT, BASE_2_LUT, BASE_8_LUT, Integral16, Integral2, Integral8, POW10_128, POW10_128_OFFSET, __base_10_u128,
    __to_chars_integral, __to_chars_itoa_u128, __to_chars_result,
};
use crate::lib::system_error::errc_;
use crate::lib::type_traits::integral_constant;
use crate::src::copies::lib::charconv::{__to_chars_itoa_false_type_u32, __to_chars_itoa_false_type_usize};
use crate::test_::shared::copies::lib::bit::__countl_zero;

impl Integral2 {
    #[inline]
    pub unsafe fn __width_u128(__value: u128) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significant bit set.
        128i32.wrapping_sub(__countl_zero(__value | 1))
    }

    #[inline]
    pub unsafe fn __width_u32(__value: u32) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significant bit set.
        32i32.wrapping_sub(__countl_zero_u32(__value | 1))
    }

    #[inline]
    pub unsafe fn __width_usize(__value: usize) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significant bit set.
        64i32.wrapping_sub(bit::__countl_zero(__value | 1))
    }

    #[inline]
    pub unsafe fn __to_chars_u128(__first: *mut i8, mut __last: *mut i8, mut __value: u128) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_u128(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 16;
        while __value > divisor as u128 {
            let c = (__value % divisor as u128) as u32;
            __value = __value / divisor as u128;
            p = p.sub(4);
            rt::memmove_inline(p, (BASE_2_LUT.p() as *const i8).offset(4u32.wrapping_mul(c) as isize), 4usize);
        }
        loop {
            let c = (__value % 2) as u32;
            __value = __value / 2;
            p = p.sub(1);
            *p = *c"01".as_ptr().offset(c as isize);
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
            return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 16;
        while __value > divisor {
            let c = __value % divisor;
            __value /= divisor;
            p = p.sub(4);
            rt::memmove_inline(p, (BASE_2_LUT.p() as *const i8).offset((4 * c) as isize), 4usize);
        }
        loop {
            let c = __value % 2;
            __value /= 2;
            p = p.sub(1);
            *p = *c"01".as_ptr().offset(c as isize);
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
            return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 16;
        while __value > divisor as usize {
            let c = (__value % divisor as usize) as u32;
            __value /= divisor as usize;
            p = p.sub(4);
            rt::memmove_inline(p, (BASE_2_LUT.p() as *const i8).offset((4 * c) as isize), 4usize);
        }
        loop {
            let c = (__value % 2) as u32;
            __value /= 2;
            p = p.sub(1);
            *p = *c"01".as_ptr().offset(c as isize);
            if __value == 0 {
                break;
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }
}

impl Integral8 {
    #[inline]
    pub unsafe fn __width_u128(__value: u128) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        128i32.wrapping_sub(__countl_zero(__value | 1)).wrapping_add(2) / 3
    }

    #[inline]
    pub unsafe fn __width_u32(__value: u32) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        32i32.wrapping_sub(__countl_zero_u32(__value | 1)).wrapping_add(2) / 3
    }

    #[inline]
    pub unsafe fn __width_usize(__value: usize) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        64i32.wrapping_sub(bit::__countl_zero(__value | 1)).wrapping_add(2) / 3
    }

    #[inline]
    pub unsafe fn __to_chars_u128(__first: *mut i8, mut __last: *mut i8, mut __value: u128) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_u128(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 64;
        while __value > divisor as u128 {
            let c = rt::rem(__value, divisor as u128) as u32;
            __value = rt::div(__value, divisor as u128);
            p = p.sub(2);
            rt::memmove_inline(p, (BASE_8_LUT.p() as *const i8).offset(2u32.wrapping_mul(c) as isize), 2usize);
        }
        loop {
            let c = (__value % 8) as u32;
            __value = __value / 8;
            p = p.sub(1);
            *p = *c"01234567".as_ptr().offset(c as isize);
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
            return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 64;
        while __value > divisor {
            let c = __value % divisor;
            __value /= divisor;
            p = p.sub(2);
            rt::memmove_inline(p, (BASE_8_LUT.p() as *const i8).offset((2 * c) as isize), 2usize);
        }
        loop {
            let c = __value % 8;
            __value /= 8;
            p = p.sub(1);
            *p = *c"01234567".as_ptr().offset(c as isize);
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
            return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 64;
        while __value > divisor as usize {
            let c = (__value % divisor as usize) as u32;
            __value /= divisor as usize;
            p = p.sub(2);
            rt::memmove_inline(p, (BASE_8_LUT.p() as *const i8).offset((2 * c) as isize), 2usize);
        }
        loop {
            let c = (__value % 8) as u32;
            __value /= 8;
            p = p.sub(1);
            *p = *c"01234567".as_ptr().offset(c as isize);
            if __value == 0 {
                break;
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }
}

impl Integral16 {
    #[inline]
    pub unsafe fn __width_u128(__value: u128) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        128i32.wrapping_sub(__countl_zero(__value | 1)).wrapping_add(3) / 4
    }

    #[inline]
    pub unsafe fn __width_u32(__value: u32) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        32i32.wrapping_sub(__countl_zero_u32(__value | 1)).wrapping_add(3) / 4
    }

    #[inline]
    pub unsafe fn __width_usize(__value: usize) -> i32 {
        // If value == 0 still need one digit. If the value != this has no
        // effect since the code scans for the most significat bit set.
        64i32.wrapping_sub(bit::__countl_zero(__value | 1)).wrapping_add(3) / 4
    }

    #[inline]
    pub unsafe fn __to_chars_u128(__first: *mut i8, mut __last: *mut i8, mut __value: u128) -> __to_chars_result {
        let cap: isize = rt::ptr_diff(__last, __first);
        let n = Self::__width_u128(__value);
        if n as isize > cap {
            return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 256;
        while __value > divisor as u128 {
            let c = rt::rem(__value, divisor as u128) as u32;
            __value = rt::div(__value, divisor as u128);
            p = p.sub(2);
            rt::memmove_inline(p, (BASE_16_LUT.p() as *const i8).offset(2u32.wrapping_mul(c) as isize), 2usize);
        }
        if __first != __last {
            loop {
                let c = (__value % 16) as u32;
                __value = __value / 16;
                p = p.sub(1);
                *p = *c"0123456789abcdef".as_ptr().offset(c as isize);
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
            return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 256;
        while __value > divisor {
            let c = __value % divisor;
            __value /= divisor;
            p = p.sub(2);
            rt::memmove_inline(p, (BASE_16_LUT.p() as *const i8).offset((2 * c) as isize), 2usize);
        }
        if __first != __last {
            loop {
                let c = __value % 16;
                __value /= 16;
                p = p.sub(1);
                *p = *c"0123456789abcdef".as_ptr().offset(c as isize);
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
            return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
        }
        __last = __first.offset(n as isize);
        let mut p = __last;
        let divisor: u32 = 256;
        while __value > divisor as usize {
            let c = (__value % divisor as usize) as u32;
            __value /= divisor as usize;
            p = p.sub(2);
            rt::memmove_inline(p, (BASE_16_LUT.p() as *const i8).offset((2 * c) as isize), 2usize);
        }
        if __first != __last {
            loop {
                let c = (__value % 16) as u32;
                __value /= 16;
                p = p.sub(1);
                *p = *c"0123456789abcdef".as_ptr().offset(c as isize);
                if __value == 0 {
                    break;
                }
            }
        }
        __to_chars_result { __ptr: __last, __ec: 0 }
    }
}

pub unsafe fn __to_chars_integral_width_u128(mut __value: u128, __base: u32) -> i32 {
    let base_2 = __base.wrapping_mul(__base);
    let base_3 = base_2.wrapping_mul(__base);
    let base_4 = base_2.wrapping_mul(base_2);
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
    let base_2 = __base.wrapping_mul(__base);
    let base_3 = base_2.wrapping_mul(__base);
    let base_4 = base_2.wrapping_mul(base_2);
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
    let base_2 = __base.wrapping_mul(__base);
    let base_3 = base_2.wrapping_mul(__base);
    let base_4 = base_2.wrapping_mul(base_2);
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
pub unsafe fn __to_chars_integral_u128(
    __first: *mut i8,
    mut __last: *mut i8,
    mut __value: u128,
    __base: i32,
) -> __to_chars_result {
    if __base == 10 {
        return __to_chars_itoa_u128(__first, __last, __value, rt::zeroed!(integral_constant<bool>));
    }
    match __base {
        2 => return __to_chars_integral::<u128, Integral2>(__first, __last, __value),
        8 => return __to_chars_integral::<u128, Integral8>(__first, __last, __value),
        16 => return __to_chars_integral::<u128, Integral16>(__first, __last, __value),
        _ => {}
    }
    let cap: isize = rt::ptr_diff(__last, __first);
    let n = __to_chars_integral_width_u128(__value, __base as u32);
    if n as isize > cap {
        return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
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
pub unsafe fn __to_chars_integral_u32(
    __first: *mut i8,
    mut __last: *mut i8,
    mut __value: u32,
    __base: i32,
) -> __to_chars_result {
    if __base == 10 {
        return __to_chars_itoa_false_type_u32(__first, __last, __value, rt::zeroed!(integral_constant<bool>));
    }
    match __base {
        2 => return __to_chars_integral::<u32, Integral2>(__first, __last, __value),
        8 => return __to_chars_integral::<u32, Integral8>(__first, __last, __value),
        16 => return __to_chars_integral::<u32, Integral16>(__first, __last, __value),
        _ => {}
    }
    let cap: isize = rt::ptr_diff(__last, __first);
    let n = __to_chars_integral_width_u32(__value, __base as u32);
    if n as isize > cap {
        return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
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
pub unsafe fn __to_chars_integral_usize(
    __first: *mut i8,
    mut __last: *mut i8,
    mut __value: usize,
    __base: i32,
) -> __to_chars_result {
    if __base == 10 {
        return __to_chars_itoa_false_type_usize(__first, __last, __value, rt::zeroed!(integral_constant<bool>));
    }
    match __base {
        2 => return __to_chars_integral::<usize, Integral2>(__first, __last, __value),
        8 => return __to_chars_integral::<usize, Integral8>(__first, __last, __value),
        16 => return __to_chars_integral::<usize, Integral16>(__first, __last, __value),
        _ => {}
    }
    let cap: isize = rt::ptr_diff(__last, __first);
    let n = __to_chars_integral_width_usize(__value, __base as u32);
    if n as isize > cap {
        return __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE };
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraitsBaseU128 {
    pub _empty: u8,
}

impl TraitsBaseU128 {
    /// The width estimation using a log10 algorithm.
    ///
    /// The algorithm is based on
    /// http://graphics.stanford.edu/~seander/bithacks.html#IntegerLog10
    /// Instead of using IntegerLogBase2 it uses __countl_zero.
    #[inline]
    pub unsafe fn __width(__v: u128) -> i32 {
        // There's always a bit set in the upper 64-bits.
        let t: i32 = 128i32.wrapping_sub(bit::__countl_zero((__v >> 64) as usize)).wrapping_mul(1233) >> 12;
        // __t is adjusted since the lookup table misses the lower entries.
        t - (__v < *(POW10_128.p() as *const u128).offset((t - POW10_128_OFFSET) as isize)) as i32 + 1
    }

    #[inline]
    pub unsafe fn __convert(__p: *mut i8, __v: u128) -> *mut i8 { __base_10_u128(__p, __v) }
}

#[inline]
pub unsafe fn __complement(__x: u128) -> u128 { (!__x).wrapping_add(1) }

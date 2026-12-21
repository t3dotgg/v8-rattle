// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__charconv/chars_format.h, third_party/libc++/src/include/__charconv/tables.h, third_party/libc++/src/include/__charconv/to_chars_base_10.h, third_party/libc++/src/include/__charconv/to_chars_integral.h, third_party/libc++/src/include/__charconv/to_chars_result.h, third_party/libc++/src/include/__charconv/traits.h

use std::marker::PhantomData;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::bit::{__countl_zero, __countl_zero_u32};
use crate::lib::system_error::{errc, errc_};
use crate::lib::type_traits::{__to_unsigned_like, __to_unsigned_like_i32, false_type};
use crate::third_party::libc__::src::src::string;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::charconv::{
    TraitsBaseU128, __to_chars_integral_u128, __to_chars_integral_u32, __to_chars_integral_usize,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::charconv;
#[cfg(feature = "v8")]
use crate::src::copies::lib::charconv::{
    __to_chars_itoa_false_type_u32, __to_chars_itoa_false_type_usize, to_chars_i32, to_chars_isize, to_chars_u8,
};
#[cfg(feature = "v8")]
use crate::src::profiler::output_stream_writer;
use rt::{Place as _, Ptr, Text as _};

pub type chars_format = i32;
pub mod chars_format_ {
    pub const SCIENTIFIC: i32 = 1;
    pub const FIXED: i32 = 2;
    pub const HEX: i32 = 4;
    pub const GENERAL: i32 = FIXED | SCIENTIFIC;
}

pub static BASE_2_LUT: rt::Const<[i8; 64]> =
    rt::Const::new(rt::chars(b"0000000100100011010001010110011110001001101010111100110111101111"));

pub static BASE_8_LUT: rt::Const<[i8; 128]> = rt::Const::new(rt::chars(b"00010203040506071011121314151617202122232425262730313233343536374041424344454647505152535455565760616263646566677071727374757677"));

pub static BASE_16_LUT: rt::Const<[i8; 512]> = rt::Const::new(rt::chars(b"000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedfe0e1e2e3e4e5e6e7e8e9eaebecedeeeff0f1f2f3f4f5f6f7f8f9fafbfcfdfeff"));

pub static POW10_32: rt::Const<[u32; 10]> =
    rt::Const::new([0, 10, 100, 1000, 10000, 100000, 1000000, 10000000, 100000000, 1000000000]);

pub static POW10_64: rt::Const<[usize; 20]> = rt::Const::new([
    0,
    10,
    100,
    1000,
    10000,
    100000,
    1000000,
    10000000,
    100000000,
    1000000000,
    10000000000,
    100000000000,
    1000000000000,
    10000000000000,
    100000000000000,
    1000000000000000,
    10000000000000000,
    100000000000000000,
    1000000000000000000,
    10000000000000000000,
]);

pub const POW10_128_OFFSET: i32 = 0;

pub static POW10_128: rt::Const<[u128; 40]> = rt::Const::new([
    0,
    10,
    100,
    1000,
    10000,
    100000,
    1000000,
    10000000,
    100000000,
    1000000000,
    10000000000,
    100000000000,
    1000000000000,
    10000000000000,
    100000000000000,
    1000000000000000,
    10000000000000000,
    100000000000000000,
    1000000000000000000,
    10000000000000000000,
    10000000000000000000 * 10,
    10000000000000000000 * 100,
    10000000000000000000 * 1000,
    10000000000000000000 * 10000,
    10000000000000000000 * 100000,
    10000000000000000000 * 1000000,
    10000000000000000000 * 10000000,
    10000000000000000000 * 100000000,
    10000000000000000000 * 1000000000,
    10000000000000000000 * 10000000000,
    10000000000000000000 * 100000000000,
    10000000000000000000 * 1000000000000,
    10000000000000000000 * 10000000000000,
    10000000000000000000 * 100000000000000,
    10000000000000000000 * 1000000000000000,
    10000000000000000000 * 10000000000000000,
    10000000000000000000 * 100000000000000000,
    10000000000000000000 * 1000000000000000000,
    10000000000000000000 * 10000000000000000000,
    319435266158123073073250785136463577088,
]);

pub static DIGITS_BASE_10: rt::Const<[i8; 200]> = rt::Const::new(rt::chars(b"00010203040506070809101112131415161718192021222324252627282930313233343536373839404142434445464748495051525354555657585960616263646566676869707172737475767778798081828384858687888990919293949596979899"));

#[inline]
pub unsafe fn __append1(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    *__first.m() = (b'0' as i8).wrapping_add(__value as i8);
    __first.add(1)
}

#[inline]
pub unsafe fn __append1_2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    *__first.m() = (b'0' as i8).wrapping_add(__value as i8);
    __first.add(1)
}

#[inline]
pub unsafe fn __append2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    rt::memmove_inline(__first, DIGITS_BASE_10.p().cast::<i8>().offset(__value.wrapping_mul(2) as isize), 2usize).add(2)
}

#[inline]
pub unsafe fn __append2_2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    rt::memmove_inline(__first, DIGITS_BASE_10.p().cast::<i8>().offset(__value.wrapping_mul(2) as isize), 2usize).add(2)
}

#[inline]
pub unsafe fn __append3(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append2(__append1(__first, __value / 100), __value % 100)
}

#[inline]
pub unsafe fn __append3_2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append2_2(__append1_2(__first, __value / 100), __value % 100)
}

#[inline]
pub unsafe fn __append4(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append2(__append2(__first, __value / 100), __value % 100)
}

#[inline]
pub unsafe fn __append4_2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append2_2(__append2_2(__first, __value / 100), __value % 100)
}

#[inline]
pub unsafe fn __append5(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append4(__append1(__first, __value / 10000), __value % 10000)
}

#[inline]
pub unsafe fn __append5_2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append4_2(__append1_2(__first, __value / 10000), __value % 10000)
}

#[inline]
pub unsafe fn __append6(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append4(__append2(__first, __value / 10000), __value % 10000)
}

#[inline]
pub unsafe fn __append6_2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append4_2(__append2_2(__first, __value / 10000), __value % 10000)
}

#[inline]
pub unsafe fn __append7(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append6(__append1(__first, __value / 1000000), __value % 1000000)
}

#[inline]
pub unsafe fn __append7_2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append6_2(__append1_2(__first, __value / 1000000), __value % 1000000)
}

#[inline]
pub unsafe fn __append8(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append6(__append2(__first, __value / 1000000), __value % 1000000)
}

#[inline]
pub unsafe fn __append8_2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append6_2(__append2_2(__first, __value / 1000000), __value % 1000000)
}

#[inline]
pub unsafe fn __append9(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append8(__append1(__first, __value / 100000000), __value % 100000000)
}

#[inline]
pub unsafe fn __append9_2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append8_2(__append1_2(__first, __value / 100000000), __value % 100000000)
}

#[inline]
pub unsafe fn __append10_u32(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    __append8(__append2(__first, __value / 100000000), __value % 100000000)
}

#[inline]
pub unsafe fn __append10_usize(__first: Ptr<i8>, __value: usize) -> Ptr<i8> {
    __append8(__append2(__first, (__value / 100000000) as u32), (__value % 100000000) as u32)
}

#[inline]
pub unsafe fn __base_10_u32(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    if __value < 1000000 {
        if __value < 10000 {
            if __value < 100 {
                // 0 <= __value < 100
                if __value < 10 {
                    return __append1(__first, __value);
                }
                return __append2(__first, __value);
            }
            // 100 <= __value < 10'000
            if __value < 1000 {
                return __append3(__first, __value);
            }
            return __append4(__first, __value);
        }
        // 10'000 <= __value < 1'000'000
        if __value < 100000 {
            return __append5(__first, __value);
        }
        return __append6(__first, __value);
    }
    // __value => 1'000'000
    if __value < 100000000 {
        // 1'000'000 <= __value < 100'000'000
        if __value < 10000000 {
            return __append7(__first, __value);
        }
        return __append8(__first, __value);
    }
    // 100'000'000 <= __value < max
    if __value < 1000000000 {
        return __append9(__first, __value);
    }
    __append10_u32(__first, __value)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __base_10_u32_2(__first: Ptr<i8>, __value: u32) -> Ptr<i8> {
    if __value < 1000000 {
        if __value < 10000 {
            if __value < 100 {
                // 0 <= __value < 100
                if __value < 10 {
                    return __append1_2(__first, __value);
                }
                return __append2_2(__first, __value);
            }
            // 100 <= __value < 10'000
            if __value < 1000 {
                return __append3_2(__first, __value);
            }
            return __append4_2(__first, __value);
        }
        // 10'000 <= __value < 1'000'000
        if __value < 100000 {
            return __append5_2(__first, __value);
        }
        return __append6_2(__first, __value);
    }
    // __value => 1'000'000
    if __value < 100000000 {
        // 1'000'000 <= __value < 100'000'000
        if __value < 10000000 {
            return __append7_2(__first, __value);
        }
        return __append8_2(__first, __value);
    }
    // 100'000'000 <= __value < max
    if __value < 1000000000 {
        return __append9_2(__first, __value);
    }
    charconv::__append10_u32(__first, __value)
}

#[inline]
pub unsafe fn __base_10_u64(mut __buffer: Ptr<i8>, mut __value: usize) -> Ptr<i8> {
    if __value <= 4294967295 {
        return __base_10_u32(__buffer, __value as u32);
    }
    // Numbers in the range UINT32_MAX <= val < 10'000'000'000 always contain 10
    // digits and are outputted after this if statement.
    if __value >= 10000000000 {
        // This function properly deterimines the first non-zero leading digit.
        __buffer = __base_10_u32(__buffer, (__value / 10000000000) as u32);
        __value %= 10000000000;
    }
    __append10_usize(__buffer, __value)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __base_10_u64_2(mut __buffer: Ptr<i8>, mut __value: usize) -> Ptr<i8> {
    if __value <= 4294967295 {
        return __base_10_u32_2(__buffer, __value as u32);
    }
    // Numbers in the range UINT32_MAX <= val < 10'000'000'000 always contain 10
    // digits and are outputted after this if statement.
    if __value >= 10000000000 {
        // This function properly deterimines the first non-zero leading digit.
        __buffer = __base_10_u32_2(__buffer, (__value / 10000000000) as u32);
        __value %= 10000000000;
    }
    charconv::__append10_usize(__buffer, __value)
}

#[inline]
pub unsafe fn __pow_10(__exp: i32) -> u128 { *POW10_128.p().cast::<u128>().offset((__exp - POW10_128_OFFSET) as isize) }

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __base_10_u128(mut __buffer: Ptr<i8>, mut __value: u128) -> Ptr<i8> {
    // Unlike the 64 to 32 bit case the 128 bit case the "upper half" can't be
    // stored in the "lower half". Instead we first need to handle the top most
    // digits separately.
    //
    // Maximum unsigned values
    // 64  bit                             18'446'744'073'709'551'615 (20 digits)
    // 128 bit    340'282'366'920'938'463'463'374'607'431'768'211'455 (39 digits)
    // step 1     ^                                                   ([0-1] digits)
    // step 2      ^^^^^^^^^^^^^^^^^^^^^^^^^                          ([0-19] digits)
    // step 3                               ^^^^^^^^^^^^^^^^^^^^^^^^^ (19 digits)
    if __value >= __pow_10(38) {
        // step 1
        __buffer = __append1_2(__buffer, rt::div(__value, __pow_10(38)) as u32);
        __value = rt::rem(__value, __pow_10(38));
        // step 2 always 19 digits.
        // They are handled here since leading zeros need to be appended to the buffer,
        __buffer = __append9_2(__buffer, rt::div(__value, __pow_10(29)) as u32);
        __value = rt::rem(__value, __pow_10(29));
        __buffer = charconv::__append10_usize(__buffer, rt::div(__value, __pow_10(19)) as usize);
        __value = rt::rem(__value, __pow_10(19));
    } else {
        // step 2
        // This version needs to determine the position of the leading non-zero digit.
        __buffer = __base_10_u64_2(__buffer, rt::div(__value, __pow_10(19)) as usize);
        __value = rt::rem(__value, __pow_10(19));
    }
    // Step 3
    __buffer = __append9_2(__buffer, (__value / 10000000000) as u32);
    __buffer = charconv::__append10_usize(__buffer, (__value % 10000000000) as usize);
    __buffer
}

#[inline]
pub unsafe fn __to_chars_itoa_i32(
    mut __first: Ptr<i8>,
    __last: Ptr<i8>,
    __value: i32,
    p4: false_type,
) -> __to_chars_result {
    let mut x: u32 = __to_unsigned_like_i32(__value);
    if __value < 0 && __first != __last {
        let v = __first;
        __first = v.add(1);
        *v.m() = b'-' as i8;
        x = __complement(x);
    }
    __to_chars_itoa_false_type::<_, 10, TraitsBaseU32>(__first, __last, x, rt::zeroed!(false_type))
}

#[inline]
pub unsafe fn __to_chars_itoa_isize(
    mut __first: Ptr<i8>,
    __last: Ptr<i8>,
    __value: isize,
    p4: false_type,
) -> __to_chars_result {
    let mut x: usize = __to_unsigned_like(__value);
    if __value < 0 && __first != __last {
        let v = __first;
        __first = v.add(1);
        *v.m() = b'-' as i8;
        x = __complement_usize(x);
    }
    __to_chars_itoa_false_type::<_, 20, TraitsBaseUsize>(__first, __last, x, rt::zeroed!(false_type))
}

rt::forward!(Ptr<i8> as ToCharsItoa<i32>: __to_chars_itoa(__first: Self, __last: Self, __value: i32, p4: false_type) -> __to_chars_result = __to_chars_itoa_i32);
rt::forward!(Ptr<i8> as ToCharsItoa<isize>: __to_chars_itoa(__first: Self, __last: Self, __value: isize, p4: false_type) -> __to_chars_result = __to_chars_itoa_isize);

#[inline]
pub unsafe fn __to_chars_itoa_false_type<_Tp: Copy, const N: isize, T: Copy>(
    __first: Ptr<i8>,
    __last: Ptr<i8>,
    __value: _Tp,
    p4: false_type,
) -> __to_chars_result
where
    T: Width<_Tp> + Convert<_Tp>,
{
    let diff: isize = rt::ptr_diff(__last, __first);
    if N <= diff || <T as Width<_Tp>>::__width(__value) as isize <= diff {
        __to_chars_result { __ptr: <T as Convert<_Tp>>::__convert(__first, __value), __ec: 0 }
    } else {
        __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE }
    }
}

pub trait Width<_Tp>: Sized {
    unsafe fn __width(__v: _Tp) -> i32;
}

pub trait Convert<_Tp>: Sized {
    unsafe fn __convert(__p: Ptr<i8>, __v: _Tp) -> Ptr<i8>;
}

rt::forward!(Ptr<i8> as ToCharsItoa<u32>: __to_chars_itoa(__first: Self, __last: Self, __value: u32, p4: false_type) -> __to_chars_result = __to_chars_itoa_false_type::<u32, 10, TraitsBaseU32>);
rt::forward!(Ptr<i8> as ToCharsItoa<usize>: __to_chars_itoa(__first: Self, __last: Self, __value: usize, p4: false_type) -> __to_chars_result = __to_chars_itoa_false_type::<usize, 20, TraitsBaseUsize>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as ToCharsItoa_2<u32>: __to_chars_itoa(__first: Self, __last: Self, __value: u32, p4: false_type) -> __to_chars_result = __to_chars_itoa_false_type_u32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as ToCharsItoa_2<usize>: __to_chars_itoa(__first: Self, __last: Self, __value: usize, p4: false_type) -> __to_chars_result = __to_chars_itoa_false_type_usize);

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __to_chars_itoa_u128(
    __first: Ptr<i8>,
    __last: Ptr<i8>,
    __value: u128,
    p4: false_type,
) -> __to_chars_result {
    // When the value fits in 64-bits use the 64-bit code path. This reduces
    // the number of expensive calculations on 128-bit values.
    //
    // NOTE the 128-bit code path requires this optimization.
    if __value <= usize::MAX as u128 {
        return __to_chars_itoa_false_type_usize(__first, __last, __value as usize, rt::zeroed!(false_type));
    }
    let diff: isize = rt::ptr_diff(__last, __first);
    if 39 <= diff || TraitsBaseU128::__width(__value) as isize <= diff {
        __to_chars_result { __ptr: TraitsBaseU128::__convert(__first, __value), __ec: 0 }
    } else {
        __to_chars_result { __ptr: __last, __ec: errc_::VALUE_TOO_LARGE }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integral_2 {
    pub _empty: u8,
}

#[cfg(feature = "tests")]
rt::forward!(__integral_2 as ToChars<u128>: __to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: u128) -> __to_chars_result = Self::__to_chars_u128);
#[cfg(feature = "tests")]
rt::forward!(__integral_2 as ToChars<u32>: __to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: u32) -> __to_chars_result = Self::__to_chars_u32);
#[cfg(feature = "tests")]
rt::forward!(__integral_2 as ToChars<usize>: __to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: usize) -> __to_chars_result = Self::__to_chars_usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integral_8 {
    pub _empty: u8,
}

#[cfg(feature = "tests")]
rt::forward!(__integral_8 as ToChars<u128>: __to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: u128) -> __to_chars_result = Self::__to_chars_u128);
#[cfg(feature = "tests")]
rt::forward!(__integral_8 as ToChars<u32>: __to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: u32) -> __to_chars_result = Self::__to_chars_u32);
#[cfg(feature = "tests")]
rt::forward!(__integral_8 as ToChars<usize>: __to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: usize) -> __to_chars_result = Self::__to_chars_usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integral_16 {
    pub _empty: u8,
}

#[cfg(feature = "tests")]
rt::forward!(__integral_16 as ToChars<u128>: __to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: u128) -> __to_chars_result = Self::__to_chars_u128);
#[cfg(feature = "tests")]
rt::forward!(__integral_16 as ToChars<u32>: __to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: u32) -> __to_chars_result = Self::__to_chars_u32);
#[cfg(feature = "tests")]
rt::forward!(__integral_16 as ToChars<usize>: __to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: usize) -> __to_chars_result = Self::__to_chars_usize);

pub trait ToChars<_Tp>: Sized {
    unsafe fn __to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: _Tp) -> __to_chars_result;
}

pub unsafe fn __to_chars_integral<_Tp: Copy, T: Copy>(
    __first: Ptr<i8>,
    __last: Ptr<i8>,
    __value: _Tp,
) -> __to_chars_result
where
    T: ToChars<_Tp>,
{
    <T as ToChars<_Tp>>::__to_chars(__first, __last, __value)
}

#[cfg(feature = "tests")]
rt::forward!(Ptr<i8> as ToCharsIntegral<u128>: __to_chars_integral(__first: Self, __last: Self, __value: u128, __base: i32) -> __to_chars_result = __to_chars_integral_u128);
#[cfg(feature = "tests")]
rt::forward!(Ptr<i8> as ToCharsIntegral<u32>: __to_chars_integral(__first: Self, __last: Self, __value: u32, __base: i32) -> __to_chars_result = __to_chars_integral_u32);
#[cfg(feature = "tests")]
rt::forward!(Ptr<i8> as ToCharsIntegral<usize>: __to_chars_integral(__first: Self, __last: Self, __value: usize, __base: i32) -> __to_chars_result = __to_chars_integral_usize);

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

pub trait ToCharsItoa<_Tp>: Sized {
    unsafe fn __to_chars_itoa(__first: Ptr<i8>, __last: Ptr<i8>, __value: _Tp, p4: false_type) -> __to_chars_result;
}

pub trait ToCharsItoa_2<_Tp>: Sized {
    unsafe fn __to_chars_itoa(__first: Ptr<i8>, __last: Ptr<i8>, __value: _Tp, p4: false_type) -> __to_chars_result;
}

#[inline]
pub unsafe fn to_chars<_Tp: Copy>(__first: Ptr<i8>, __last: Ptr<i8>, __value: _Tp) -> to_chars_result
where
    Ptr<i8>: ToCharsItoa<_Tp>,
{
    Ptr::to(&mut <Ptr<i8> as ToCharsItoa<_Tp>>::__to_chars_itoa(
        __first,
        __last,
        __value,
        false_type { _empty: 0, _of: PhantomData },
    ))
    .to_to_chars_result()
}

#[inline]
pub unsafe fn to_chars_i64(__first: Ptr<i8>, __last: Ptr<i8>, __value: i64) -> to_chars_result {
    Ptr::to(&mut __to_chars_itoa_isize(__first, __last, __value as isize, false_type { _empty: 0, _of: PhantomData }))
        .to_to_chars_result()
}

#[inline]
pub unsafe fn to_chars_2<_Tp: Copy>(__first: Ptr<i8>, __last: Ptr<i8>, __value: _Tp) -> to_chars_result
where
    Ptr<i8>: ToCharsItoa_2<_Tp>,
{
    Ptr::to(&mut <Ptr<i8> as ToCharsItoa_2<_Tp>>::__to_chars_itoa(
        __first,
        __last,
        __value,
        false_type { _empty: 0, _of: PhantomData },
    ))
    .to_to_chars_result_2()
}

#[inline]
pub unsafe fn to_chars_u64(__first: Ptr<i8>, __last: Ptr<i8>, __value: u64) -> to_chars_result {
    Ptr::to(&mut __to_chars_itoa_false_type::<_, 20, TraitsBaseUsize>(
        __first,
        __last,
        __value as usize,
        false_type { _empty: 0, _of: PhantomData },
    ))
    .to_to_chars_result()
}

rt::forward!(Ptr<i8> as string::ToChars<i32>: to_chars(__first: Self, __last: Self, __value: i32) -> to_chars_result = to_chars::<i32>);
rt::forward!(Ptr<i8> as string::ToChars<isize>: to_chars(__first: Self, __last: Self, __value: isize) -> to_chars_result = to_chars::<isize>);
rt::forward!(Ptr<i8> as string::ToChars<u32>: to_chars(__first: Self, __last: Self, __value: u32) -> to_chars_result = to_chars::<u32>);
rt::forward!(Ptr<i8> as string::ToChars<usize>: to_chars(__first: Self, __last: Self, __value: usize) -> to_chars_result = to_chars::<usize>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as output_stream_writer::ToChars<i32>: to_chars(__first: Self, __last: Self, __value: i32) -> to_chars_result = to_chars_i32);
rt::forward!(Ptr<i8> as string::ToChars<i64>: to_chars(__first: Self, __last: Self, __value: i64) -> to_chars_result = to_chars_i64);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as output_stream_writer::ToChars<isize>: to_chars(__first: Self, __last: Self, __value: isize) -> to_chars_result = to_chars_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as output_stream_writer::ToChars<u8>: to_chars(__first: Self, __last: Self, __value: u8) -> to_chars_result = to_chars_u8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as output_stream_writer::ToChars<u32>: to_chars(__first: Self, __last: Self, __value: u32) -> to_chars_result = to_chars_2::<u32>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as output_stream_writer::ToChars<usize>: to_chars(__first: Self, __last: Self, __value: usize) -> to_chars_result = to_chars_2::<usize>);
rt::forward!(Ptr<i8> as string::ToChars<u64>: to_chars(__first: Self, __last: Self, __value: u64) -> to_chars_result = to_chars_u64);

pub trait ToCharsIntegral<_Tp>: Sized {
    unsafe fn __to_chars_integral(__first: Ptr<i8>, __last: Ptr<i8>, __value: _Tp, __base: i32) -> __to_chars_result;
}

#[inline]
pub unsafe fn to_chars_with_base<_Tp: Copy>(
    __first: Ptr<i8>,
    __last: Ptr<i8>,
    __value: _Tp,
    __base: i32,
) -> to_chars_result
where
    Ptr<i8>: ToCharsIntegral<_Tp>,
{
    rt::check!(2 <= __base && __base <= 36, __libcpp_verbose_abort(c"%s".as_ptr(), c"to_chars_integral.h:332: libc++ Hardening assertion 2 <= __base && __base <= 36 failed: base not in [2, 36]\n".as_ptr() as *mut i8));
    Ptr::to(&mut <Ptr<i8> as ToCharsIntegral<_Tp>>::__to_chars_integral(__first, __last, __value, __base))
        .to_to_chars_result_2()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct to_chars_result {
    pub ptr: Ptr<i8>,
    pub ec: errc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __to_chars_result {
    pub __ptr: Ptr<i8>,
    pub __ec: errc,
}

impl __to_chars_result {
    #[inline]
    pub unsafe fn to_to_chars_result_2(&self) -> to_chars_result { to_chars_result { ptr: self.__ptr, ec: self.__ec } }

    #[inline]
    pub unsafe fn to_to_chars_result(&self) -> to_chars_result { to_chars_result { ptr: self.__ptr, ec: self.__ec } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraitsBaseU32 {
    pub _empty: u8,
}

impl TraitsBaseU32 {
    /// The width estimation using a log10 algorithm.
    ///
    /// The algorithm is based on
    /// http://graphics.stanford.edu/~seander/bithacks.html#IntegerLog10
    /// Instead of using IntegerLogBase2 it uses __countl_zero.
    #[inline]
    pub unsafe fn __width(__v: u32) -> i32 {
        let t: i32 = 32i32.wrapping_sub(__countl_zero_u32(__v | 1)).wrapping_mul(1233) >> 12;
        t - (__v < *POW10_32.p().cast::<u32>().offset(t as isize)) as i32 + 1
    }

    #[inline]
    pub unsafe fn __convert(__p: Ptr<i8>, __v: u32) -> Ptr<i8> { __base_10_u32(__p, __v) }
}

impl Width<u32> for TraitsBaseU32 {
    #[inline(always)]
    unsafe fn __width(__v: u32) -> i32 { TraitsBaseU32::__width(__v) }
}

rt::forward!(TraitsBaseU32 as Convert<u32>: __convert(__p: Ptr<i8>, __v: u32) -> Ptr<i8> = Self::__convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraitsBaseUsize {
    pub _empty: u8,
}

impl TraitsBaseUsize {
    /// The width estimation using a log10 algorithm.
    ///
    /// The algorithm is based on
    /// http://graphics.stanford.edu/~seander/bithacks.html#IntegerLog10
    /// Instead of using IntegerLogBase2 it uses __countl_zero.
    #[inline]
    pub unsafe fn __width(__v: usize) -> i32 {
        let t: i32 = 64i32.wrapping_sub(__countl_zero(__v | 1)).wrapping_mul(1233) >> 12;
        t - (__v < *POW10_64.p().cast::<usize>().offset(t as isize)) as i32 + 1
    }

    #[inline]
    pub unsafe fn __convert(__p: Ptr<i8>, __v: usize) -> Ptr<i8> { __base_10_u64(__p, __v) }
}

impl Width<usize> for TraitsBaseUsize {
    #[inline(always)]
    unsafe fn __width(__v: usize) -> i32 { TraitsBaseUsize::__width(__v) }
}

rt::forward!(TraitsBaseUsize as Convert<usize>: __convert(__p: Ptr<i8>, __v: usize) -> Ptr<i8> = Self::__convert);

#[inline]
pub unsafe fn __complement(__x: u32) -> u32 { (!__x).wrapping_add(1) }

#[inline]
pub unsafe fn __complement_usize(__x: usize) -> usize { (!__x).wrapping_add(1) }

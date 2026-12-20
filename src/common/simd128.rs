// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/simd128.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::lib::absl::strings::str_format::FormatSink;
use crate::lib::array::{array, eq};
use crate::lib::ostream::{basic_ostream, print_string};
use crate::lib::string::basic_string;
use crate::src::base::macros::bit_cast;
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::str_format::str_format;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::common::simd128::absl_stringify;

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Simd128 {
    pub val: array<u8, 16>,
}

impl Simd128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { val: array::<u8, 16> { __elems: [0; 16] } } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_val(val: array<f32, 4>) -> Self {
        Self { val: bit_cast::<array<f32, 4>, array<u8, 16>>(&raw const val) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_val_i32(val: array<i32, 4>) -> Self {
        Self { val: bit_cast::<array<i32, 4>, array<u8, 16>>(&raw const val) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_val_i16(val: array<i16, 8>) -> Self {
        Self { val: bit_cast::<array<i16, 8>, array<u8, 16>>(&raw const val) }
    }

    #[inline]
    pub unsafe fn with_val_i8(val: array<i8, 16>) -> Self {
        Self { val: bit_cast::<array<i8, 16>, array<u8, 16>>(&raw const val) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_f32x4(this: *const Self) -> array<f32, 4> {
        bit_cast::<array<u8, 16>, array<f32, 4>>(&raw const (*this).val)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_f64x2(this: *const Self) -> array<f64, 2> {
        bit_cast::<array<u8, 16>, array<f64, 2>>(&raw const (*this).val)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_i16x8(this: *const Self) -> array<i16, 8> {
        bit_cast::<array<u8, 16>, array<i16, 8>>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn to_i32x4(this: *const Self) -> array<i32, 4> {
        bit_cast::<array<u8, 16>, array<i32, 4>>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn to_i64x2(this: *const Self) -> array<isize, 2> {
        bit_cast::<array<u8, 16>, array<isize, 2>>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn to_i8x16(this: *const Self) -> array<i8, 16> {
        bit_cast::<array<u8, 16>, array<i8, 16>>(&raw const (*this).val)
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, p1: *const Self) -> bool {
        eq::<u8, 16>(&raw const (*this).val, &raw const (*p1).val)
    }

    #[inline]
    pub unsafe fn bytes(this: *const Self) -> *const u8 { array::<u8, 16>::data_const(&raw const (*this).val) }
}

impl New for Simd128 {
    #[inline(always)]
    unsafe fn new() -> Self { Simd128::new() }
}

pub trait AbslStringify<T>: Sized {
    unsafe fn absl_stringify(sink: *mut FormatSink, value: T);
}

#[cfg(feature = "unittests")]
impl AbslStringify<Simd128> for *mut FormatSink {
    #[inline(always)]
    unsafe fn absl_stringify(sink: Self, value: Simd128) { absl_stringify(sink, value) }
}

pub trait PrintSimd128<T>: Sized {
    unsafe fn print_simd128(os: *mut basic_ostream, simd: *const T) -> *mut basic_ostream;
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_simd128(os: *mut basic_ostream, simd: *const Simd128) -> *mut basic_ostream {
    let mut t = rt::room!(FormatSpecTemplate<524288>);
    rt::temp!(t_2, basic_string<i8>);
    str_format::<524288, *const Simd128, Simd128>(
        t_2.p(),
        {
            t = FormatSpecTemplate::<524288>::new(c"%v".as_ptr());
            &raw const t
        },
        simd,
    );
    print_string(os, t_2.live())
}

#[cfg(feature = "unittests")]
impl PrintSimd128<Simd128> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_simd128(os: Self, simd: *const Simd128) -> Self { print_simd128(os, simd) }
}

// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/value-helper.h

use crate::src::base::flags::Eq;
use crate::src::base::vector::{ConstVector, array_vector_const};
use crate::test_::unittests::wasm::run_wasm_relaxed_simd_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::GetVector;

/// A collection of utilities related to numerical and heap values, including
/// example input values of various types, including int32_t, uint32_t, double,
/// etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueHelper {
    pub _empty: u8,
}

pub static FLOAT32_ARRAY: rt::Const<[f32; 116]> = rt::Const::new([
    f32::NEG_INFINITY,
    -2.70497e+38,
    -1.4698e+37,
    -1.22813e+35,
    -1.20555e+35,
    -1.34584e+34,
    -1.0079e+32,
    -6.49364e+26,
    -3.06077e+25,
    -1.46821e+25,
    -1.17658e+23,
    -1.9617e+22,
    -2.7357e+20,
    -9223372036854775808.0,
    -1.48708e+13,
    -1.89633e+12,
    -4.66622e+11,
    -2.22581e+11,
    -1.45381e+10,
    -2147483904.0,
    -2147483648.0,
    -2147483520.0,
    -1.3956e+09,
    -1.32951e+09,
    -1.30721e+09,
    -1.19756e+09,
    -9.26822e+08,
    -6.35647e+08,
    -4.00037e+08,
    -1.81227e+08,
    -5.09256e+07,
    -964300.0,
    -192446.0,
    -28455.0,
    -27194.0,
    -26401.0,
    -20575.0,
    -17069.0,
    -9167.0,
    -960.178,
    -113.0,
    -62.0,
    -15.0,
    -7.0,
    -1.0,
    -0.0256635,
    -4.60374e-07,
    -3.63759e-10,
    -4.30175e-14,
    -5.27385e-15,
    -1.5707963267948966,
    -1.48084e-15,
    -2.220446049250313e-16,
    -1.05755e-19,
    -3.2995e-21,
    -1.67354e-23,
    -1.11885e-23,
    -1.78506e-30,
    -5.07594e-31,
    -3.65799e-31,
    -1.43718e-34,
    -1.27126e-38,
    -0.0,
    0.0,
    1.17549e-38,
    1.56657e-37,
    4.08512e-29,
    3.31357e-28,
    6.25073e-22,
    4.1723e-13,
    1.44343e-09,
    1.5707963267948966,
    5.27004e-08,
    9.48298e-08,
    5.57888e-07,
    4.89988e-05,
    0.244326,
    1.0,
    12.4895,
    19.0,
    47.0,
    106.0,
    538.324,
    564.536,
    819.124,
    7048.0,
    12611.0,
    19878.0,
    20309.0,
    797056.0,
    1.77219e+09,
    2147483648.0,
    2147483904.0,
    4294967296.0,
    1.51116e+11,
    4.18193e+13,
    3.59167e+16,
    9223372036854775808.0,
    18446744073709551616.0,
    3.38211e+19,
    2.67488e+20,
    1.78831e+21,
    9.20914e+21,
    8.35654e+23,
    1.4495e+24,
    5.94015e+25,
    4.43608e+30,
    2.44502e+33,
    2.61152e+33,
    1.38178e+37,
    1.71306e+37,
    3.31899e+38,
    3.40282e+38,
    f32::INFINITY,
    f32::NAN,
    f32::from_bits(0xFFC00000),
]);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn float32_vector() -> ConstVector<f32> { array_vector_const::<_, 116>(FLOAT32_ARRAY.p()) }
}

pub static FLOAT64_ARRAY: rt::Const<[f64; 49]> = rt::Const::new([
    -2e66,
    -2.220446049250313e-16,
    -9223373136366403584.0,
    -9223372036854775808.0,
    -2147483649.5,
    -2147483648.25,
    -2147483648.0,
    -2147483647.875,
    -2147483647.125,
    -2147483647.0,
    -999.75,
    -2e66,
    -1.75,
    -1.5707963267948966,
    -1.0,
    -0.5,
    -0.0,
    0.0,
    3e-88,
    0.125,
    0.25,
    0.375,
    0.5,
    1.0,
    1.17549e-38,
    1.56657e-37,
    1.0000001,
    1.25,
    1.5707963267948966,
    2.0,
    3.1e7,
    5.125,
    6.25,
    888.0,
    982983.25,
    2147483647.0,
    2147483647.375,
    2147483647.75,
    2147483648.0,
    2147483648.25,
    2147483649.25,
    9223372036854775808.0,
    9223373136366403584.0,
    18446744073709551616.0,
    2e66,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    f64::from_bits(0xFFF8000000000000),
]);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn float64_vector() -> ConstVector<f64> { array_vector_const::<_, 49>(FLOAT64_ARRAY.p()) }
}

pub static UINT32_ARRAY: rt::Const<[u32; 60]> = rt::Const::new([
    0, 1, 0xFFFFFFFF, 0x1B09788B, 0x04C5FCE8, 0xCC0DE5BF, 2, 3, 4, 5, 8, 9, 0x273A798E, 0x187937A3, 0xECE3AF83,
    0x5495A16B, 0x0B668ECC, 0x11223344, 0x0000009E, 0x00000043, 0x0000AF73, 0x0000116B, 0x00658ECC, 0x002B3B4C,
    0x88776655, 0x70000000, 0x07200000, 0x7FFFFFFF, 0x56123761, 0x7FFFFF00, 0x761C4761, 0x80000000, 0x88888888,
    0xA0000000, 0xDDDDDDDD, 0xE0000000, 0xEEEEEEEE, 0xFFFFFFFD, 0xF0000000, 0x007FFFFF, 0x003FFFFF, 0x001FFFFF,
    0x000FFFFF, 0x0007FFFF, 0x0003FFFF, 0x0001FFFF, 0x0000FFFF, 0x00007FFF, 0x00003FFF, 0x00001FFF, 0x00000FFF,
    0x000007FF, 0x000003FF, 0x000001FF, 0x7F800001, 0x7F800100, 0x7FC00000, 0x7FC01234, 0x7F800000, 0xFF800000,
]);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uint32_vector() -> ConstVector<u32> { array_vector_const::<_, 60>(UINT32_ARRAY.p()) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn int32_vector() -> ConstVector<i32> { ConstVector::cast_const(Self::uint32_vector()) }
}

pub static UINT64_ARRAY: rt::Const<[usize; 83]> = rt::Const::new([
    0,
    1,
    0xFFFFFFFF,
    0x1B09788B,
    0x04C5FCE8,
    0xCC0DE5BF,
    2,
    3,
    4,
    5,
    8,
    9,
    0xFFFFFFFFFFFFFFFF,
    0xFFFFFFFFFFFFFFFE,
    0xFFFFFFFFFFFFFFFD,
    0,
    0x0000000100000000,
    0xFFFFFFFF00000000,
    0x1B09788B00000000,
    0x04C5FCE800000000,
    0xCC0DE5BF00000000,
    0x0000000200000000,
    0x0000000300000000,
    0x0000000400000000,
    0x0000000500000000,
    0x0000000800000000,
    0x0000000900000000,
    0x273A798E187937A3,
    0xECE3AF835495A16B,
    0x0B668ECC11223344,
    0x0000009E,
    0x00000043,
    0x0000AF73,
    0x0000116B,
    0x00658ECC,
    0x002B3B4C,
    0x88776655,
    0x70000000,
    0x07200000,
    0x7FFFFFFF,
    0x56123761,
    0x7FFFFF00,
    0x761C4761EEEEEEEE,
    0x80000000EEEEEEEE,
    0x88888888DDDDDDDD,
    0xA0000000DDDDDDDD,
    0xDDDDDDDDAAAAAAAA,
    0xE0000000AAAAAAAA,
    0xEEEEEEEEEEEEEEEE,
    0xFFFFFFFDEEEEEEEE,
    0xF0000000DDDDDDDD,
    0x007FFFFFDDDDDDDD,
    0x003FFFFFAAAAAAAA,
    0x001FFFFFAAAAAAAA,
    0x000FFFFF,
    0x0007FFFF,
    0x0003FFFF,
    0x0001FFFF,
    0x0000FFFF,
    0x00007FFF,
    0x00003FFF,
    0x00001FFF,
    0x00000FFF,
    0x000007FF,
    0x000003FF,
    0x000001FF,
    0x00003FFFFFFFFFFF,
    0x00001FFFFFFFFFFF,
    0x00000FFFFFFFFFFF,
    0x000007FFFFFFFFFF,
    0x000003FFFFFFFFFF,
    0x000001FFFFFFFFFF,
    0x8000008000000000,
    0x8000008000000001,
    0x8000000000000400,
    0x8000000000000401,
    0x0000000000000020,
    0x8000000000000000,
    0x7FFFFFFFFFFFFFFF,
    0x7FF8000000000000,
    0x7FF0000000000000,
    0x7FF8123456789ABC,
    0x7FF7654321FEDCBA,
]);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uint64_vector() -> ConstVector<usize> { array_vector_const::<_, 83>(UINT64_ARRAY.p()) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn int64_vector() -> ConstVector<isize> { ConstVector::cast_const(Self::uint64_vector()) }
}

pub static INT16_ARRAY: rt::Const<[i16; 9]> =
    rt::Const::new([0, 1, 2, 32767 - 1, 32767, -32767 - 1, (-32767i32 - 1 + 1) as i16, -2, -1]);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn int16_vector() -> ConstVector<i16> { array_vector_const::<_, 9>(INT16_ARRAY.p()) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uint16_vector() -> ConstVector<u16> { ConstVector::cast_const(Self::int16_vector()) }
}

pub static INT8_ARRAY: rt::Const<[i8; 9]> = rt::Const::new([0, 1, 2, 127 - 1, 127, -128, -128 + 1, -2, -1]);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn int8_vector() -> ConstVector<i8> { array_vector_const::<_, 9>(INT8_ARRAY.p()) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uint8_vector() -> ConstVector<u8> { ConstVector::cast(array_vector_const::<i8, 9>(INT8_ARRAY.p())) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_vector() -> ConstVector<i8> { Self::int8_vector() }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueHelper as GetVector<i8>: get_vector() -> ConstVector<i8> = Self::get_vector);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_vector_u8() -> ConstVector<u8> { Self::uint8_vector() }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueHelper as GetVector<u8>: get_vector() -> ConstVector<u8> = Self::get_vector_u8);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_vector_i16() -> ConstVector<i16> { Self::int16_vector() }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueHelper as GetVector<i16>: get_vector() -> ConstVector<i16> = Self::get_vector_i16);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_vector_u16() -> ConstVector<u16> { Self::uint16_vector() }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueHelper as GetVector<u16>: get_vector() -> ConstVector<u16> = Self::get_vector_u16);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_vector_i32() -> ConstVector<i32> { Self::int32_vector() }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueHelper as GetVector<i32>: get_vector() -> ConstVector<i32> = Self::get_vector_i32);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_vector_u32() -> ConstVector<u32> { Self::uint32_vector() }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueHelper as GetVector<u32>: get_vector() -> ConstVector<u32> = Self::get_vector_u32);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_vector_isize() -> ConstVector<isize> { Self::int64_vector() }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueHelper as GetVector<isize>: get_vector() -> ConstVector<isize> = Self::get_vector_isize);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_vector_f32() -> ConstVector<f32> { Self::float32_vector() }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueHelper as run_wasm_relaxed_simd_unittest::GetVector<f32>: get_vector() -> ConstVector<f32> = Self::get_vector_f32);

impl ValueHelper {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_vector_f64() -> ConstVector<f64> { Self::float64_vector() }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueHelper as run_wasm_relaxed_simd_unittest::GetVector<f64>: get_vector() -> ConstVector<f64> = Self::get_vector_f64);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatCompareWrapper<type_> {
    pub value: type_,
}

impl<type_: Copy> FloatCompareWrapper<type_> {
    #[inline]
    pub unsafe fn new(x: type_) -> Self { Self { value: x } }
}

#[cfg(feature = "unittests")]
rt::forward!(FloatCompareWrapper<f64> as Eq<FloatCompareWrapper<f64>>: eq(this: Self, other: Self) -> bool = Self::eq);
#[cfg(feature = "unittests")]
rt::forward!(FloatCompareWrapper<f32> as Eq<FloatCompareWrapper<f32>>: eq(this: Self, other: Self) -> bool = Self::eq);

macro_rules! check_float_eq {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_4(
            crate::test_::common::value_helper::FloatCompareWrapper::new($lhs),
            crate::test_::common::value_helper::FloatCompareWrapper::new($rhs),
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_float_eq;

macro_rules! check_float_eq_2 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_4(
            crate::test_::common::value_helper::FloatCompareWrapper::<f32>::new($lhs),
            crate::test_::common::value_helper::FloatCompareWrapper::new($rhs),
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_float_eq_2;

macro_rules! check_double_eq {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_4(
            crate::test_::common::value_helper::FloatCompareWrapper::new($lhs),
            crate::test_::common::value_helper::FloatCompareWrapper::new($rhs),
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_double_eq;

macro_rules! check_double_eq_2 {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_4(
            crate::test_::common::value_helper::FloatCompareWrapper::<f64>::new($lhs),
            crate::test_::common::value_helper::FloatCompareWrapper::new($rhs),
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_double_eq_2;

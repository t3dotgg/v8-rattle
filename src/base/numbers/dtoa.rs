// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/dtoa.cc, src/base/numbers/dtoa.h

use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numbers::bignum_dtoa::{
    BIGNUM_DTOA_FIXED, BIGNUM_DTOA_PRECISION, BIGNUM_DTOA_SHORTEST, BignumDtoa, BignumDtoaMode,
};
use crate::src::base::numbers::double::Double;
use crate::src::base::numbers::fast_dtoa::{FAST_DTOA_PRECISION, FAST_DTOA_SHORTEST, FastDtoa};
use crate::src::base::numbers::fixed_dtoa::FastFixedDtoa;

pub unsafe fn DtoaToBignumDtoaMode(dtoa_mode: DtoaMode) -> BignumDtoaMode {
    match dtoa_mode {
        DTOA_SHORTEST => BIGNUM_DTOA_SHORTEST,
        DTOA_FIXED => BIGNUM_DTOA_FIXED,
        DTOA_PRECISION => BIGNUM_DTOA_PRECISION,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn DoubleToAscii(
    mut v: f64,
    mode: DtoaMode,
    requested_digits: i32,
    buffer: __Cr_span_af3c9<i8, *mut i8>,
    sign: *mut i32,
    length: *mut i32,
    point: *mut i32,
) {
    if Double::new(v).Sign() < 0 {
        *sign = 1;
        v = -v;
    } else {
        *sign = 0;
    }
    if v == 0.0 {
        *buffer.__Cr_op_index_usize_const_83f89(0) = b'0' as i8;
        *buffer.__Cr_op_index_usize_const_83f89(1) = 0;
        *length = 1;
        *point = 1;
        return;
    }
    if mode == DTOA_PRECISION && requested_digits == 0 {
        *buffer.__Cr_op_index_usize_const_83f89(0) = 0;
        *length = 0;
        return;
    }
    let fast_worked: bool = match mode {
        DTOA_SHORTEST => FastDtoa(v, FAST_DTOA_SHORTEST, 0, buffer, length, point),
        DTOA_FIXED => FastFixedDtoa(v, requested_digits, buffer, length, point),
        DTOA_PRECISION => FastDtoa(v, FAST_DTOA_PRECISION, requested_digits, buffer, length, point),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    };
    if fast_worked {
        return;
    }
    // If the fast dtoa didn't succeed use the slower bignum version.
    let bignum_mode = DtoaToBignumDtoaMode(mode);
    BignumDtoa(v, bignum_mode, requested_digits, buffer, length, point);
    *buffer.__Cr_op_index_usize_const_83f89(*length as usize) = 0;
}

pub type DtoaMode = u32;
/// Return the shortest correct representation.
/// For example the output of 0.299999999999999988897 is (the less accurate but
/// correct) 0.3.
pub const DTOA_SHORTEST: DtoaMode = 0;
/// Return a fixed number of digits after the decimal point.
/// For instance fixed(0.1, 4) becomes 0.1000
/// If the input number is big, the output will be big.
pub const DTOA_FIXED: DtoaMode = 1;
/// Return a fixed number of digits, no matter what the exponent is.
pub const DTOA_PRECISION: DtoaMode = 2;

/// The maximal length of digits a double can have in base 10 as returned by
/// 'DoubleToAscii'. This does neither include sign, decimal point nor exponent.
/// For example DoubleToAscii(-3.5844466002796428e+298, ..., buffer, ...) will
/// fill buffer with the string "35844466002796428", while sign and decimal point
/// position will be provided through additional output arguments.
/// kBase10MaximalLength refers to the maximal length of this string. Note that
/// DoubleToAscii null-terminates its input. So the given buffer should be at
/// least kBase10MaximalLength + 1 characters long.
pub const kBase10MaximalLength: i32 = 17;

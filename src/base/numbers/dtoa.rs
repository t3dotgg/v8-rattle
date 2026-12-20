// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/dtoa.cc, src/base/numbers/dtoa.h

use crate::lib::span::span_i8;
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
    buffer: span_i8,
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
        *buffer.op_index(0) = b'0' as i8;
        *buffer.op_index(1) = 0;
        *length = 1;
        *point = 1;
        return;
    }
    if mode as i32 == DTOA_PRECISION as i32 && requested_digits == 0 {
        *buffer.op_index(0) = 0;
        *length = 0;
        return;
    }
    let mut fast_worked = false;
    match mode {
        DTOA_SHORTEST => {
            fast_worked = FastDtoa(v, FAST_DTOA_SHORTEST, 0, buffer, length, point);
        }
        DTOA_FIXED => {
            fast_worked = FastFixedDtoa(v, requested_digits, buffer, length, point);
        }
        DTOA_PRECISION => {
            fast_worked = FastDtoa(v, FAST_DTOA_PRECISION, requested_digits, buffer, length, point);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    if fast_worked {
        return;
    }
    // If the fast dtoa didn't succeed use the slower bignum version.
    let bignum_mode = DtoaToBignumDtoaMode(mode);
    BignumDtoa(v, bignum_mode, requested_digits, buffer, length, point);
    *buffer.op_index(*length as usize) = 0;
}

pub type DtoaMode = u32;
pub const DTOA_SHORTEST: DtoaMode = 0;
pub const DTOA_FIXED: DtoaMode = 1;
pub const DTOA_PRECISION: DtoaMode = 2;

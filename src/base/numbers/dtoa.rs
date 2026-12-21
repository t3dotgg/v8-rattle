// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/dtoa.cc, src/base/numbers/dtoa.h

use crate::lib::span::span;
use crate::src::base::numbers::bignum_dtoa::{BignumDtoaMode, bignum_dtoa};
use crate::src::base::numbers::double::Double;
use crate::src::base::numbers::fast_dtoa::{FastDtoaMode, fast_dtoa};
use crate::src::base::numbers::fixed_dtoa::fast_fixed_dtoa;
use rt::{Place as _, Ptr, Text as _};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DtoaMode {
    /// Return the shortest correct representation.
    /// For example the output of 0.299999999999999988897 is (the less accurate but
    /// correct) 0.3.
    DTOA_SHORTEST,
    /// Return a fixed number of digits after the decimal point.
    /// For instance fixed(0.1, 4) becomes 0.1000
    /// If the input number is big, the output will be big.
    DTOA_FIXED,
    /// Return a fixed number of digits, no matter what the exponent is.
    DTOA_PRECISION,
}

pub unsafe fn dtoa_to_bignum_dtoa_mode(dtoa_mode: DtoaMode) -> BignumDtoaMode {
    match dtoa_mode {
        DtoaMode::DTOA_SHORTEST => BignumDtoaMode::BIGNUM_DTOA_SHORTEST,
        DtoaMode::DTOA_FIXED => BignumDtoaMode::BIGNUM_DTOA_FIXED,
        DtoaMode::DTOA_PRECISION => BignumDtoaMode::BIGNUM_DTOA_PRECISION,
    }
}

pub unsafe fn double_to_ascii(
    mut v: f64,
    mode: DtoaMode,
    requested_digits: i32,
    buffer: span<i8>,
    sign: Ptr<i32>,
    length: Ptr<i32>,
    point: Ptr<i32>,
) {
    rt::dcheck!(!Double::new(v).is_special());
    rt::dcheck!(matches!(mode, DtoaMode::DTOA_SHORTEST) || requested_digits >= 0);
    if Double::new(v).sign() < 0 {
        *sign.m() = 1;
        v = -v;
    } else {
        *sign.m() = 0;
    }
    if v == 0.0 {
        *buffer.index(0).m() = b'0' as i8;
        *buffer.index(1).m() = 0;
        *length.m() = 1;
        *point.m() = 1;
        return;
    }
    if matches!(mode, DtoaMode::DTOA_PRECISION) && requested_digits == 0 {
        *buffer.index(0).m() = 0;
        *length.m() = 0;
        return;
    }
    let fast_worked: bool = match mode {
        DtoaMode::DTOA_SHORTEST => fast_dtoa(v, FastDtoaMode::FAST_DTOA_SHORTEST, 0, buffer, length, point),
        DtoaMode::DTOA_FIXED => fast_fixed_dtoa(v, requested_digits, buffer, length, point),
        DtoaMode::DTOA_PRECISION => {
            fast_dtoa(v, FastDtoaMode::FAST_DTOA_PRECISION, requested_digits, buffer, length, point)
        }
    };
    if fast_worked {
        return;
    }
    // If the fast dtoa didn't succeed use the slower bignum version.
    let bignum_mode = dtoa_to_bignum_dtoa_mode(mode);
    bignum_dtoa(v, bignum_mode, requested_digits, buffer, length, point);
    *buffer.index(*length as usize).m() = 0;
}

// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/overflowing-math.h

#[inline]
pub unsafe fn AddWithWraparound_i16(a: i16, b: i16) -> i16 {
    let a_unsigned = a as u16;
    let b_unsigned = b as u16;
    let result: u16 = a_unsigned.wrapping_add(b_unsigned);
    result as i16
}

#[inline]
pub unsafe fn AddWithWraparound_i8(a: i8, b: i8) -> i8 {
    let a_unsigned = a as u8;
    let b_unsigned = b as u8;
    let result: u8 = a_unsigned.wrapping_add(b_unsigned);
    result as i8
}

#[inline]
pub unsafe fn SubWithWraparound_i16(a: i16, b: i16) -> i16 {
    let a_unsigned = a as u16;
    let b_unsigned = b as u16;
    let result: u16 = a_unsigned.wrapping_sub(b_unsigned);
    result as i16
}

#[inline]
pub unsafe fn SubWithWraparound_i8(a: i8, b: i8) -> i8 {
    let a_unsigned = a as u8;
    let b_unsigned = b as u8;
    let result: u8 = a_unsigned.wrapping_sub(b_unsigned);
    result as i8
}

// 16-bit integers are special due to C++'s implicit conversion rules.
// See https://bugs.llvm.org/show_bug.cgi?id=25580.
#[inline]
pub unsafe fn MulWithWraparound_i16(a: i16, b: i16) -> i16 {
    let a_unsigned = a as u32;
    let b_unsigned = b as u32;
    let result: u32 = a_unsigned.wrapping_mul(b_unsigned);
    result as i16
}

#[inline]
pub unsafe fn NegateWithWraparound_i16(a: i16) -> i16 {
    if a == i16::MIN {
        return a;
    }
    (a as i32).wrapping_neg() as i16
}

#[inline]
pub unsafe fn NegateWithWraparound_i8(a: i8) -> i8 {
    if a == i8::MIN {
        return a;
    }
    (a as i32).wrapping_neg() as i8
}

//===-- User literal for unsigned integers ----------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
// This set of user defined literals allows uniform constructions of constants
// up to 256 bits and also help with unit tests (EXPECT_EQ requires the same
// type for LHS and RHS).
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/integer_literals.h

use crate::third_party::llvm_libc::src::src::__support::ctype_utils::b36_char_to_int;

// Creates a T by reading digits from an array.
#[inline]
pub unsafe fn accumulate_u128(base: i32, mut digits: *const u8, mut size: usize) -> u128 {
    let mut value: u128 = 0;
    while size != 0 {
        value = value.wrapping_mul(base as u32 as u128);
        value = value.wrapping_add(*digits as u128);
        digits = digits.add(1);
        size = size.wrapping_sub(1);
    }
    value
}

// A static buffer to hold the digits for a T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DigitBuffer_u128_10 {
    pub digits: [u8; 42],
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DigitBuffer_u128_16 {
    pub digits: [u8; 32],
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DigitBuffer_u128_2 {
    pub digits: [u8; 128],
    pub size: usize,
}

impl DigitBuffer_u128_10 {
    pub const BITS_PER_DIGIT: usize = 3;
}

impl DigitBuffer_u128_16 {
    pub const BITS_PER_DIGIT: usize = 4;
}

impl DigitBuffer_u128_2 {
    pub const BITS_PER_DIGIT: usize = 1;
}

impl DigitBuffer_u128_10 {
    pub const MAX_DIGITS: usize = size_of::<u128>() * 8 / Self::BITS_PER_DIGIT;
}

impl DigitBuffer_u128_16 {
    pub const MAX_DIGITS: usize = size_of::<u128>() * 8 / Self::BITS_PER_DIGIT;
}

impl DigitBuffer_u128_2 {
    pub const MAX_DIGITS: usize = size_of::<u128>() * 8 / Self::BITS_PER_DIGIT;
}

impl DigitBuffer_u128_10 {
    pub const INVALID_DIGIT: u8 = 255;
}

impl DigitBuffer_u128_16 {
    pub const INVALID_DIGIT: u8 = 255;
}

impl DigitBuffer_u128_2 {
    pub const INVALID_DIGIT: u8 = 255;
}

impl DigitBuffer_u128_10 {
    #[inline]
    pub unsafe fn new(mut str_: *const i8) -> Self {
        let mut this = Self { digits: [0; 42], size: 0 };
        while *str_ != 0 {
            Self::push(&raw mut this, *str_);
            str_ = str_.add(1);
        }
        this
    }
}

impl DigitBuffer_u128_16 {
    #[inline]
    pub unsafe fn new(mut str_: *const i8) -> Self {
        let mut this = Self { digits: [0; 32], size: 0 };
        while *str_ != 0 {
            Self::push(&raw mut this, *str_);
            str_ = str_.add(1);
        }
        this
    }
}

impl DigitBuffer_u128_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut str_: *const i8) {
        (*this).digits = [0; 128];
        (*this).size = 0;
        while *str_ != 0 {
            Self::push(this, *str_);
            str_ = str_.add(1);
        }
    }
}

impl DigitBuffer_u128_10 {
    #[inline]
    pub unsafe fn push(this: *mut Self, c: i8) {
        if c == 39 {
            return;
        }
        let b36_val = b36_char_to_int(c);
        let value =
            if b36_val < 10 && (b36_val != 0 || c as u8 == b'0') { b36_val } else { Self::INVALID_DIGIT as i32 } as u8;
        if value == Self::INVALID_DIGIT || (*this).size >= Self::MAX_DIGITS {
            // During constant evaluation `__builtin_unreachable` will halt the
            // compiler as it is not executable. This is preferable over `assert` that
            // will only trigger in debug mode. Also we can't use `static_assert`
            // because `value` and `size` are not constant.
            rt::unreachable();
        }
        *(&raw mut (*this).digits as *mut u8).add((*this).size) = value;
        (*this).size = (*this).size.wrapping_add(1);
    }
}

impl DigitBuffer_u128_16 {
    #[inline]
    pub unsafe fn push(this: *mut Self, c: i8) {
        if c == 39 {
            return;
        }
        let b36_val = b36_char_to_int(c);
        let value =
            if b36_val < 16 && (b36_val != 0 || c as u8 == b'0') { b36_val } else { Self::INVALID_DIGIT as i32 } as u8;
        if value == Self::INVALID_DIGIT || (*this).size >= Self::MAX_DIGITS {
            // During constant evaluation `__builtin_unreachable` will halt the
            // compiler as it is not executable. This is preferable over `assert` that
            // will only trigger in debug mode. Also we can't use `static_assert`
            // because `value` and `size` are not constant.
            rt::unreachable();
        }
        *(&raw mut (*this).digits as *mut u8).add((*this).size) = value;
        (*this).size = (*this).size.wrapping_add(1);
    }
}

impl DigitBuffer_u128_2 {
    #[inline]
    pub unsafe fn push(this: *mut Self, c: i8) {
        if c == 39 {
            return;
        }
        let b36_val = b36_char_to_int(c);
        let value =
            if b36_val < 2 && (b36_val != 0 || c as u8 == b'0') { b36_val } else { Self::INVALID_DIGIT as i32 } as u8;
        if value == Self::INVALID_DIGIT || (*this).size >= Self::MAX_DIGITS {
            // During constant evaluation `__builtin_unreachable` will halt the
            // compiler as it is not executable. This is preferable over `assert` that
            // will only trigger in debug mode. Also we can't use `static_assert`
            // because `value` and `size` are not constant.
            rt::unreachable();
        }
        *(&raw mut (*this).digits as *mut u8).add((*this).size) = value;
        (*this).size = (*this).size.wrapping_add(1);
    }
}

// Generic implementation for native types (including __uint128_t or ExtInt
// where available).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser_u128 {
    pub _empty: u8,
}

impl Parser_u128 {
    #[inline]
    pub unsafe fn parse_10(str_: *const i8) -> u128 {
        let buffer = DigitBuffer_u128_10::new(str_);
        accumulate_u128(10, &raw const buffer.digits as *const u8, buffer.size)
    }

    #[inline]
    pub unsafe fn parse_16(str_: *const i8) -> u128 {
        let buffer = DigitBuffer_u128_16::new(str_);
        accumulate_u128(16, &raw const buffer.digits as *const u8, buffer.size)
    }

    #[inline]
    pub unsafe fn parse_2(str_: *const i8) -> u128 {
        rt::local!(buffer, DigitBuffer_u128_2);
        DigitBuffer_u128_2::ctor(buffer, str_);
        accumulate_u128(2, &raw const (*buffer).digits as *const u8, (*buffer).size)
    }
}

// Detects the base of the number and dispatches to the right implementation.
#[inline]
pub unsafe fn parse_with_prefix_u128(ptr: *const i8) -> u128 {
    if ptr.is_null() {
        return 0;
    }
    if *ptr.add(0) as u8 == b'0' {
        if *ptr.add(1) as u8 == b'b' {
            return Parser_u128::parse_2(ptr.add(2));
        }
        if *ptr.add(1) as u8 == b'x' {
            return Parser_u128::parse_16(ptr.add(2));
        }
    }
    Parser_u128::parse_10(ptr)
}

#[inline]
pub unsafe fn lit_u128(x: *const i8) -> u128 { parse_with_prefix_u128(x) }

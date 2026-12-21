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
use rt::{Place as _, Ptr, Text as _};

/// Creates a T by reading digits from an array.
#[inline]
pub unsafe fn accumulate(base: i32, mut digits: Ptr<u8>, mut size: usize) -> u128 {
    let mut value: u128 = 0;
    while size != 0 {
        value = value.wrapping_mul(base as u32 as u128);
        value = value.wrapping_add(*digits as u128);
        digits = digits.add(1);
        size -= 1;
    }
    value
}

/// A static buffer to hold the digits for a T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DigitBuffer<const BASE: i32, const N: usize> {
    pub digits: [u8; N],
    pub size: usize,
}

impl DigitBuffer<10, 42> {
    /// One character provides log2(base) bits.
    /// Base 2 and 16 provide exactly one and four bits per character respectively.
    /// For base 10, a character provides log2(10) ≈ 3.32... which we round to 3
    /// for the purpose of buffer allocation.
    pub const BITS_PER_DIGIT: usize = 3;

    pub const MAX_DIGITS: usize = size_of::<u128>() * 8 / Self::BITS_PER_DIGIT;
}

impl DigitBuffer<16, 32> {
    pub const BITS_PER_DIGIT: usize = 4;

    pub const MAX_DIGITS: usize = size_of::<u128>() * 8 / Self::BITS_PER_DIGIT;
}

impl DigitBuffer<2, 128> {
    pub const BITS_PER_DIGIT: usize = 1;

    pub const MAX_DIGITS: usize = size_of::<u128>() * 8 / Self::BITS_PER_DIGIT;

    #[inline]
    pub unsafe fn construct(&self, mut str_: Ptr<i8>) {
        self.m().digits = [0; 128];
        self.m().size = 0;
        while *str_ != 0 {
            self.push::<{ Self::MAX_DIGITS }>(*str_);
            str_ = str_.add(1);
        }
    }
}

pub const INVALID_DIGIT: u8 = 255;

impl<const BASE: i32, const N: usize> DigitBuffer<BASE, N> {
    #[inline]
    pub unsafe fn new<const M: usize>(mut str_: Ptr<i8>) -> Self {
        let this = Self { digits: [0; N], size: 0 };
        while *str_ != 0 {
            this.push::<M>(*str_);
            str_ = str_.add(1);
        }
        this
    }

    /// Adds a single character to this buffer.
    #[inline]
    pub unsafe fn push<const M: usize>(&self, c: i8) {
        if c == 39 {
            // ' is valid but not taken into account.
            return;
        }
        let b36_val = b36_char_to_int(c);
        let value =
            if b36_val < BASE && (b36_val != 0 || c as u8 == b'0') { b36_val } else { INVALID_DIGIT as i32 } as u8;
        if value == INVALID_DIGIT || self.size >= M {
            // During constant evaluation `__builtin_unreachable` will halt the
            // compiler as it is not executable. This is preferable over `assert` that
            // will only trigger in debug mode. Also we can't use `static_assert`
            // because `value` and `size` are not constant.
            // invalid or too many characters.
            rt::unreachable();
        }
        *self.digits.p().cast::<u8>().add(self.size).m() = value;
        self.m().size = self.size.wrapping_add(1);
    }
}

/// Generic implementation for native types (including __uint128_t or ExtInt
/// where available).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser {
    pub _empty: u8,
}

impl Parser {
    #[inline]
    pub unsafe fn parse<const BASE: i32, const N: usize, const M: usize>(str_: Ptr<i8>) -> u128 {
        let buffer = DigitBuffer::<BASE, N>::new::<M>(str_);
        accumulate(BASE, buffer.digits.p().cast(), buffer.size)
    }

    #[inline]
    pub unsafe fn parse_2(str_: Ptr<i8>) -> u128 {
        rt::local!(buffer = DigitBuffer::<2, 128>::construct(str_));
        accumulate(2, buffer.digits.p().cast(), buffer.size)
    }
}

/// Detects the base of the number and dispatches to the right implementation.
#[inline]
pub unsafe fn parse_with_prefix(ptr: Ptr<i8>) -> u128 {
    if ptr.is_null() {
        return 0;
    }
    if *ptr.add(0) as u8 == b'0' {
        if *ptr.add(1) as u8 == b'b' {
            return Parser::parse_2(ptr.add(2));
        }
        if *ptr.add(1) as u8 == b'x' {
            return Parser::parse::<16, 32, { DigitBuffer::<16, 32>::MAX_DIGITS }>(ptr.add(2));
        }
    }
    Parser::parse::<10, 42, { DigitBuffer::<10, 42>::MAX_DIGITS }>(ptr)
}

#[inline]
pub unsafe fn lit_u128(x: Ptr<i8>) -> u128 { parse_with_prefix(x) }

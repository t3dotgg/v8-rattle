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

/// Creates a T by reading digits from an array.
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
    pub const internal_BITS_PER_DIGIT_66800: usize = 3;

    pub const internal_MAX_DIGITS_ed9c5: usize = size_of::<u128>() * 8 / Self::internal_BITS_PER_DIGIT_66800;
}

impl DigitBuffer<16, 32> {
    pub const internal_BITS_PER_DIGIT_84aeb: usize = 4;

    pub const internal_MAX_DIGITS_e1e1c: usize = size_of::<u128>() * 8 / Self::internal_BITS_PER_DIGIT_84aeb;
}

impl DigitBuffer<2, 128> {
    pub const internal_BITS_PER_DIGIT_9bb46: usize = 1;

    pub const internal_MAX_DIGITS_d49e4: usize = size_of::<u128>() * 8 / Self::internal_BITS_PER_DIGIT_9bb46;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut str_: *const i8) {
        (*this).digits = [0; 128];
        (*this).size = 0;
        while *str_ != 0 {
            Self::push::<{ Self::internal_MAX_DIGITS_d49e4 }>(this, *str_);
            str_ = str_.add(1);
        }
    }
}

pub const INVALID_DIGIT: u8 = 255;

impl<const BASE: i32, const N: usize> DigitBuffer<BASE, N> {
    #[inline]
    pub unsafe fn new<const M: usize>(mut str_: *const i8) -> Self {
        let mut this = Self { digits: [0; N], size: 0 };
        while *str_ != 0 {
            Self::push::<M>(&raw mut this, *str_);
            str_ = str_.add(1);
        }
        this
    }

    /// Adds a single character to this buffer.
    #[inline]
    pub unsafe fn push<const M: usize>(this: *mut Self, c: i8) {
        if c == 39 {
            // ' is valid but not taken into account.
            return;
        }
        let b36_val = b36_char_to_int(c);
        let value =
            if b36_val < BASE && (b36_val != 0 || c as u8 == b'0') { b36_val } else { INVALID_DIGIT as i32 } as u8;
        if value == INVALID_DIGIT || (*this).size >= M {
            // During constant evaluation `__builtin_unreachable` will halt the
            // compiler as it is not executable. This is preferable over `assert` that
            // will only trigger in debug mode. Also we can't use `static_assert`
            // because `value` and `size` are not constant.
            // invalid or too many characters.
            rt::unreachable();
        }
        *(&raw mut (*this).digits as *mut u8).add((*this).size) = value;
        (*this).size = (*this).size.wrapping_add(1);
    }
}

/// Generic implementation for native types (including __uint128_t or ExtInt
/// where available).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser_u128 {
    pub _empty: u8,
}

impl Parser_u128 {
    #[inline]
    pub unsafe fn parse<const BASE: i32, const N: usize, const M: usize>(str_: *const i8) -> u128 {
        let buffer = DigitBuffer::<BASE, N>::new::<M>(str_);
        accumulate_u128(BASE, &raw const buffer.digits as *const u8, buffer.size)
    }

    #[inline]
    pub unsafe fn parse_2(str_: *const i8) -> u128 {
        rt::local!(buffer, DigitBuffer<2, 128>);
        DigitBuffer::<2, 128>::ctor(buffer, str_);
        accumulate_u128(2, &raw const (*buffer).digits as *const u8, (*buffer).size)
    }
}

/// Detects the base of the number and dispatches to the right implementation.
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
            return Parser_u128::parse::<16, 32, { DigitBuffer::<16, 32>::internal_MAX_DIGITS_e1e1c }>(ptr.add(2));
        }
    }
    Parser_u128::parse::<10, 42, { DigitBuffer::<10, 42>::internal_MAX_DIGITS_ed9c5 }>(ptr)
}

#[inline]
pub unsafe fn lit_u128(x: *const i8) -> u128 { parse_with_prefix_u128(x) }

//===-- Collection of utils for implementing ctype functions-------*-C++-*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/ctype_utils.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[inline]
pub unsafe fn b36_char_to_int(ch: i8) -> i32 {
    match ch as u8 {
        b'0' => 0,
        b'1' => 1,
        b'2' => 2,
        b'3' => 3,
        b'4' => 4,
        b'5' => 5,
        b'6' => 6,
        b'7' => 7,
        b'8' => 8,
        b'9' => 9,
        b'a' | b'A' => 10,
        b'b' | b'B' => 11,
        b'c' | b'C' => 12,
        b'd' | b'D' => 13,
        b'e' | b'E' => 14,
        b'f' | b'F' => 15,
        b'g' | b'G' => 16,
        b'h' | b'H' => 17,
        b'i' | b'I' => 18,
        b'j' | b'J' => 19,
        b'k' | b'K' => 20,
        b'l' | b'L' => 21,
        b'm' | b'M' => 22,
        b'n' | b'N' => 23,
        b'o' | b'O' => 24,
        b'p' | b'P' => 25,
        b'q' | b'Q' => 26,
        b'r' | b'R' => 27,
        b's' | b'S' => 28,
        b't' | b'T' => 29,
        b'u' | b'U' => 30,
        b'v' | b'V' => 31,
        b'w' | b'W' => 32,
        b'x' | b'X' => 33,
        b'y' | b'Y' => 34,
        b'z' | b'Z' => 35,
        _ => 0,
    }
}
